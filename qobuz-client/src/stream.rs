use std::{io, path::Path, sync::LazyLock};

use crate::Error;

pub mod cmaf;
pub mod crypto;
pub mod file_based;
pub mod flac_source_stream;
pub mod passthrough_storage;

static MEDIA_CLIENT: LazyLock<Result<reqwest::Client, reqwest::Error>> = LazyLock::new(|| {
    reqwest::Client::builder()
        .https_only(true)
        .referer(false)
        .build()
});

fn media_error(message: &str) -> Error {
    Error::Stream {
        message: message.into(),
    }
}

fn media_url(value: &str) -> Result<url::Url, Error> {
    let url = url::Url::parse(value).map_err(|_| media_error("Invalid media URL"))?;
    if url.scheme() != "https"
        || !url.has_host()
        || !url.username().is_empty()
        || url.password().is_some()
    {
        return Err(media_error(
            "Media URL requires HTTPS without embedded credentials",
        ));
    }
    Ok(url)
}

async fn media_response(value: &str) -> Result<reqwest::Response, Error> {
    let url = media_url(value)?;
    let client = MEDIA_CLIENT
        .as_ref()
        .map_err(|_| media_error("Could not configure media HTTPS"))?;
    let response = client
        .get(url)
        .send()
        .await
        .map_err(|_| media_error("Could not fetch the media segment"))?;
    response
        .error_for_status()
        .map_err(|error| Error::from(error.without_url()))
}

pub async fn fetch_segment(url: &str) -> Result<Vec<u8>, Error> {
    let bytes = media_response(url)
        .await?
        .bytes()
        .await
        .map_err(|_| media_error("Could not read the media segment"))?;
    Ok(bytes.to_vec())
}

fn cache_temporary_file(destination: &Path) -> io::Result<tempfile::NamedTempFile> {
    let directory = destination.parent().ok_or(io::ErrorKind::InvalidInput)?;
    std::fs::create_dir_all(directory)?;
    tempfile::NamedTempFile::new_in(directory)
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn rejects_unsafe_media_urls_without_echoing_their_values() {
        for url in [
            "http://127.0.0.1/?ticket=synthetic-token",
            "https://synthetic-user:synthetic-token@example.test/",
        ] {
            let result = media_response(url).await.unwrap_err();
            assert!(!format!("{result:?}").contains("synthetic"));
            assert!(!result.to_string().contains("synthetic"));
        }
    }

    #[cfg(unix)]
    #[test]
    fn cache_uses_private_unique_files_instead_of_following_links() {
        use std::{
            fs,
            io::Write,
            os::unix::fs::{PermissionsExt, symlink},
        };

        let directory = tempfile::tempdir().unwrap();
        let destination = directory.path().join("cache.flac");
        let other_file = directory.path().join("unrelated");
        fs::write(&other_file, b"synthetic other content").unwrap();
        symlink(&other_file, destination.with_extension("partial")).unwrap();
        symlink(&other_file, &destination).unwrap();

        let mut temporary = cache_temporary_file(&destination).unwrap();
        let other = cache_temporary_file(&destination).unwrap();
        assert_ne!(temporary.path(), other.path());
        assert_eq!(
            temporary.as_file().metadata().unwrap().permissions().mode() & 0o777,
            0o600
        );
        temporary.write_all(b"synthetic audio").unwrap();
        temporary.persist(&destination).unwrap();
        assert_eq!(fs::read(&destination).unwrap(), b"synthetic audio");
        assert_eq!(fs::read(&other_file).unwrap(), b"synthetic other content");
    }
}
