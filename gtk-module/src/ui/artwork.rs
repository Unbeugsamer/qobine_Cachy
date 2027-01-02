use std::{
    fs::{self, File},
    io::{Cursor, Read, Write},
    path::{Path, PathBuf},
    sync::{Arc, LazyLock, Mutex, OnceLock},
    time::Duration,
};

use gtk4::{gdk, gio, glib, prelude::*};
use image::{ImageReader, Limits};
use moka::future::Cache;
use reqwest::{Client, Url};
use tokio::sync::Semaphore;

const MAX_TRANSFER: u32 = 8 * 1024 * 1024;
const MEMORY_CACHE: u64 = 48 * 1024 * 1024;
const DISK_CACHE: u64 = 96 * 1024 * 1024;
const MAX_DISK_ENTRIES: usize = 1024;
const MAX_EDGE: u32 = 1024;

#[derive(Clone, Copy)]
pub(super) enum ArtworkSize {
    Track,
    Tile,
    Full,
}

impl ArtworkSize {
    fn target(self, picture: &gtk4::Picture) -> u32 {
        let logical_size: u32 = match self {
            Self::Track => 64,
            Self::Tile => 240,
            Self::Full => return MAX_EDGE,
        };
        // Grid factories bind before the picture is rooted. Reserve at least
        // 2x and account for high-density monitors already on this display.
        let monitors = gtk4::prelude::WidgetExt::display(picture).monitors();
        let scale = monitors
            .iter::<gdk::Monitor>()
            .filter_map(Result::ok)
            .map(|monitor| monitor.scale_factor())
            .max()
            .unwrap_or(2)
            .max(picture.scale_factor())
            .max(2);
        logical_size
            .saturating_mul(u32::try_from(scale).unwrap_or(2))
            .min(MAX_EDGE)
    }
}

struct Artwork {
    width: i32,
    height: i32,
    pixels: glib::Bytes,
    texture: OnceLock<gdk::MemoryTexture>,
}

impl Artwork {
    // GTK constructs the texture on its main thread. All pictures sharing
    // these decoded pixels also share the texture and its render-cache key.
    fn texture(&self) -> &gdk::MemoryTexture {
        self.texture.get_or_init(|| {
            let stride = usize::try_from(self.width)
                .unwrap_or_default()
                .saturating_mul(4);
            gdk::MemoryTexture::new(
                self.width,
                self.height,
                gdk::MemoryFormat::R8g8b8a8,
                &self.pixels,
                stride,
            )
        })
    }
}

// This client has no cookies, account headers or referer, even on redirects.
static CLIENT: LazyLock<Result<Client, reqwest::Error>> = LazyLock::new(|| {
    Client::builder()
        .referer(false)
        .connect_timeout(Duration::from_secs(5))
        .timeout(Duration::from_secs(15))
        .redirect(reqwest::redirect::Policy::custom(|attempt| {
            if attempt.previous().len() < 4 && secure(attempt.url()) {
                attempt.follow()
            } else {
                attempt.stop()
            }
        }))
        .build()
});
static MEMORY: LazyLock<Cache<(String, u32), Arc<Artwork>>> = LazyLock::new(|| {
    Cache::builder()
        .weigher(|_: &(String, u32), artwork: &Arc<Artwork>| {
            u32::try_from(artwork.pixels.len()).unwrap_or(u32::MAX)
        })
        .max_capacity(MEMORY_CACHE)
        .build()
});
static SLOTS: Semaphore = Semaphore::const_new(4);
static SOURCE_LOCKS: [tokio::sync::Mutex<()>; 16] =
    [const { tokio::sync::Mutex::const_new(()) }; 16];
static DISK_LOCK: Mutex<()> = Mutex::new(());

fn secure(url: &Url) -> bool {
    url.scheme() == "https"
        && url.host().is_some()
        && url.username().is_empty()
        && url.password().is_none()
}

fn artwork_url(value: &str) -> Option<Url> {
    let mut url = Url::parse(value).ok()?;
    if url.scheme() == "http" {
        url.set_scheme("https").ok()?;
    }
    if !secure(&url) {
        return None;
    }
    url.set_fragment(None);
    Some(url)
}

pub(super) fn load_picture(
    url: &str,
    picture: &gtk4::Picture,
    request: &gio::Cancellable,
    size: ArtworkSize,
) {
    let (Some(url), Ok(runtime)) = (artwork_url(url), tokio::runtime::Handle::try_current()) else {
        request.cancel();
        return;
    };
    let directory = glib::user_cache_dir()
        .join(crate::PROFILE_NAME)
        .join("artwork-v1");
    let target = size.target(picture);
    let task = runtime.spawn(async move {
        let key =
            glib::compute_checksum_for_data(glib::ChecksumType::Sha256, url.as_str().as_bytes())?
                .to_string();
        MEMORY
            .try_get_with((key.clone(), target), fetch(url, directory, key, target))
            .await
            .ok()
    });

    let abort = task.abort_handle();
    let cancelled = request.connect_cancelled(move |_| abort.abort());
    let destroy = picture.connect_destroy({
        let request = request.clone();
        move |_| request.cancel()
    });
    let picture = picture.downgrade();
    let request = request.clone();
    glib::MainContext::default().spawn_local(async move {
        let artwork = task.await.ok().flatten();
        if let Some(id) = cancelled {
            request.disconnect_cancelled(id);
        }
        let Some(picture) = picture.upgrade() else {
            return;
        };
        picture.disconnect(destroy);
        if request.is_cancelled() {
            return;
        }
        if let Some(artwork) = artwork {
            picture.set_paintable(Some(artwork.texture()));
        } else {
            // Failed requests remain eligible for retry by the caller.
            request.cancel();
        }
    });
}

async fn fetch(url: Url, directory: PathBuf, key: String, target: u32) -> Result<Arc<Artwork>, ()> {
    // The disk entry is shared by all sizes. Serialize misses for the same
    // source without keeping compressed copies in a second RAM cache.
    let shard = usize::from_str_radix(key.get(..1).ok_or(())?, 16).map_err(|_| ())?;
    let source = SOURCE_LOCKS.get(shard).ok_or(())?.lock().await;
    let permit = SLOTS.acquire().await.map_err(|_| ())?;
    let path = directory.join(key);
    let (permit, cached) = tokio::task::spawn_blocking({
        let path = path.clone();
        move || {
            let result = read_cached(&path, target);
            (permit, result)
        }
    })
    .await
    .map_err(|_| ())?;
    if let Some(image) = cached {
        return Ok(Arc::new(image));
    }

    let bytes = download(CLIENT.as_ref().map_err(|_| ())?, url).await?;
    tokio::task::spawn_blocking(move || {
        let _guards = (permit, source);
        let artwork = decode(&bytes, target).ok_or(())?;
        write_cached(&path, &bytes);
        Ok(Arc::new(artwork))
    })
    .await
    .map_err(|_| ())?
}

async fn download(client: &Client, url: Url) -> Result<Vec<u8>, ()> {
    let mut response = client.get(url).send().await.map_err(|_| ())?;
    if !response.status().is_success()
        || response
            .content_length()
            .is_some_and(|len| len > u64::from(MAX_TRANSFER))
    {
        return Err(());
    }
    let limit = usize::try_from(MAX_TRANSFER).map_err(|_| ())?;
    let mut bytes = Vec::new();
    while let Some(chunk) = response.chunk().await.map_err(|_| ())? {
        if chunk.len() > limit.saturating_sub(bytes.len()) {
            return Err(());
        }
        bytes.extend_from_slice(&chunk);
    }
    Ok(bytes)
}

fn decode(bytes: &[u8], target: u32) -> Option<Artwork> {
    let mut reader = ImageReader::new(Cursor::new(bytes))
        .with_guessed_format()
        .ok()?;
    let mut limits = Limits::default();
    limits.max_image_width = Some(4096);
    limits.max_image_height = Some(4096);
    limits.max_alloc = Some(64 * 1024 * 1024);
    reader.limits(limits);
    // Restrict the accepted formats to the static artwork formats in use.
    if !matches!(
        reader.format(),
        Some(
            image::ImageFormat::Jpeg
                | image::ImageFormat::Png
                | image::ImageFormat::WebP
                | image::ImageFormat::Gif
        )
    ) {
        return None;
    }
    let image = reader.decode().ok()?;
    let shorter = image.width().min(image.height());
    if shorter == 0 {
        return None;
    }
    let longer = image.width().max(image.height());
    // Preserve resolution on the short side for ContentFit::Cover and keep
    // the existing hard limit for unusually wide or tall source images.
    let edge = longer
        .saturating_mul(target)
        .div_ceil(shorter)
        .min(MAX_EDGE);
    let image = if longer > edge {
        image.thumbnail(edge, edge)
    } else {
        image
    }
    .into_rgba8();
    let width = i32::try_from(image.width()).ok()?;
    let height = i32::try_from(image.height()).ok()?;
    if width == 0 || height == 0 {
        return None;
    }
    Some(Artwork {
        width,
        height,
        pixels: glib::Bytes::from_owned(image.into_raw()),
        texture: OnceLock::new(),
    })
}

/// Original synthetic cover art from the design study. Only linked into
/// the GTK test binary, decoded once and only for requested captures.
#[cfg(test)]
pub(super) fn study_cover(index: usize) -> gdk::MemoryTexture {
    thread_local! {
        static COVERS: [gdk::MemoryTexture; 4] = [
            include_bytes!("../../qa/fusion/cover0.jpg").as_slice(),
            include_bytes!("../../qa/fusion/cover1.jpg").as_slice(),
            include_bytes!("../../qa/fusion/cover2.jpg").as_slice(),
            include_bytes!("../../qa/fusion/cover3.jpg").as_slice(),
        ].map(|bytes| decode(bytes, 640).unwrap().texture().clone());
    }
    COVERS.with(|covers| covers[index % covers.len()].clone())
}

fn read_cached(path: &Path, target: u32) -> Option<Artwork> {
    if !path.symlink_metadata().ok()?.is_file() {
        return None;
    }
    let mut bytes = Vec::new();
    File::open(path)
        .ok()?
        .take(u64::from(MAX_TRANSFER) + 1)
        .read_to_end(&mut bytes)
        .ok()?;
    if u32::try_from(bytes.len()).ok()? <= MAX_TRANSFER {
        return decode(&bytes, target);
    }
    None
}

fn write_cached(path: &Path, bytes: &[u8]) {
    let (Some(directory), Ok(_lock)) = (path.parent(), DISK_LOCK.lock()) else {
        return;
    };
    let mut builder = fs::DirBuilder::new();
    builder.recursive(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::DirBuilderExt;
        builder.mode(0o700);
    }
    let Ok(size) = u64::try_from(bytes.len()) else {
        return;
    };
    if builder.create(directory).is_err() || !prune(directory, DISK_CACHE.saturating_sub(size)) {
        return;
    }
    let temp = path.with_extension(format!("{}.tmp", std::process::id()));
    let mut options = fs::OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    if let Ok(mut file) = options.open(&temp) {
        let complete = file.write_all(bytes).is_ok();
        drop(file);
        if !complete || fs::rename(&temp, path).is_err() {
            _ = fs::remove_file(&temp);
        }
    }
}

fn prune(directory: &Path, target: u64) -> bool {
    let Ok(files) = fs::read_dir(directory) else {
        return false;
    };
    let mut files = files
        .filter_map(Result::ok)
        .filter_map(|entry| {
            let name = entry.file_name();
            let name = name.to_str()?;
            // Include incomplete files from previous runs in the same budget.
            let key = name
                .strip_suffix(".tmp")
                .and_then(|name| name.rsplit_once('.'))
                .filter(|(_, pid)| pid.parse::<u32>().is_ok())
                .map_or(name, |(key, _)| key);
            if key.len() != 64 || !key.bytes().all(|byte| byte.is_ascii_hexdigit()) {
                return None;
            }
            if !entry.file_type().ok()?.is_file() {
                return None;
            }
            let meta = entry.metadata().ok()?;
            Some((meta.modified().ok()?, meta.len(), entry.path()))
        })
        .collect::<Vec<_>>();
    let mut total = files
        .iter()
        .map(|(_, size, _)| size)
        .fold(0u64, |total, size| total.saturating_add(*size));
    let mut count = files.len();
    if total <= target && count < MAX_DISK_ENTRIES {
        return true;
    }
    files.sort_unstable();
    for (_, size, path) in files {
        if fs::remove_file(path).is_ok() {
            total = total.saturating_sub(size);
            count = count.saturating_sub(1);
        }
        if total <= target && count < MAX_DISK_ENTRIES {
            return true;
        }
    }
    false
}

#[cfg(test)]
#[allow(clippy::panic_in_result_fn)]
mod tests {
    use super::*;
    use tokio::io::{AsyncReadExt, AsyncWriteExt};

    #[test]
    fn artwork_urls_never_send_userinfo_or_plain_http() {
        assert_eq!(
            artwork_url("http://cdn.example.test/album.png#unused")
                .map(|url| url.to_string())
                .as_deref(),
            Some("https://cdn.example.test/album.png")
        );
        assert!(artwork_url("https://user@cdn.example.test/album").is_none());
        assert!(artwork_url("file:///tmp/local.png").is_none());
    }

    #[test]
    fn decode_checks_format_and_dimensions() -> Result<(), image::ImageError> {
        let bytes = |width| {
            let mut bytes = Cursor::new(Vec::new());
            image::DynamicImage::new_rgba8(width, 1)
                .write_to(&mut bytes, image::ImageFormat::Png)?;
            Ok::<_, image::ImageError>(bytes.into_inner())
        };
        assert!(decode(b"this is not an image", MAX_EDGE).is_none());
        assert!(decode(&bytes(4097)?, MAX_EDGE).is_none());
        assert_eq!(
            decode(&bytes(2048)?, MAX_EDGE).map(|artwork| artwork.width),
            Some(1024)
        );
        Ok(())
    }

    #[test]
    fn smaller_artwork_preserves_aspect_ratio_and_does_not_replace_the_full_size()
    -> Result<(), image::ImageError> {
        let mut bytes = Cursor::new(Vec::new());
        image::DynamicImage::new_rgb8(600, 300).write_to(&mut bytes, image::ImageFormat::Png)?;
        let dimensions = |target| {
            decode(bytes.get_ref(), target).map(|art| (art.width, art.height, art.pixels.len()))
        };
        assert_eq!(dimensions(128), Some((256, 128, 256 * 128 * 4)));
        assert_eq!(dimensions(480), Some((600, 300, 600 * 300 * 4)));
        assert_eq!(dimensions(MAX_EDGE), dimensions(480));
        Ok(())
    }

    #[test]
    fn persistent_cache_round_trip_and_pruning() -> Result<(), Box<dyn std::error::Error>> {
        let temporary = tempfile::tempdir()?;
        let directory = temporary.path();
        let entry = directory.join("a".repeat(64));
        let orphan = directory.join(format!("{}.123.tmp", "b".repeat(64)));
        let unrelated = directory.join("unrelated");
        let mut png = Cursor::new(Vec::new());
        image::DynamicImage::new_rgba8(2, 1).write_to(&mut png, image::ImageFormat::Png)?;
        write_cached(&entry, png.get_ref());
        assert_eq!(
            read_cached(&entry, MAX_EDGE).map(|artwork| artwork.width),
            Some(2)
        );
        fs::write(&orphan, b"partial data")?;
        fs::write(&unrelated, b"not an artwork file")?;
        assert!(prune(directory, 0));
        assert!(!entry.exists() && !orphan.exists() && unrelated.is_file());
        Ok(())
    }

    #[tokio::test]
    async fn transfer_limit_applies_to_chunked_responses() -> Result<(), Box<dyn std::error::Error>>
    {
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await?;
        let addr = listener.local_addr()?;
        let server = tokio::spawn(async move {
            let (mut socket, _) = listener.accept().await?;
            let mut request = [0; 2048];
            let _ = socket.read(&mut request).await?;
            socket
                .write_all(
                    b"HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\nConnection: close\r\n\r\n",
                )
                .await?;
            let chunk = vec![0; 1024 * 1024];
            for _ in 0..9 {
                if socket.write_all(b"100000\r\n").await.is_err()
                    || socket.write_all(&chunk).await.is_err()
                    || socket.write_all(b"\r\n").await.is_err()
                {
                    break;
                }
            }
            _ = socket.write_all(b"0\r\n\r\n").await;
            Ok::<_, std::io::Error>(())
        });
        let client = Client::builder()
            .no_proxy()
            .timeout(Duration::from_secs(5))
            .build()?;
        let transfer = download(&client, Url::parse(&format!("http://{addr}/cover"))?).await;
        server.await??;
        assert!(transfer.is_err());
        Ok(())
    }
}
