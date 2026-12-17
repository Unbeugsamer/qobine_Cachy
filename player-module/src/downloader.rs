use std::{
    path::{Path, PathBuf},
    sync::Arc,
};

use controls_module::{controls::StreamFormat, models::Track};
use qobuz_client::client::AudioQuality;
use qobuz_client::stream::flac_source_stream::SeekableStreamReader;

use crate::{AppResult, client::StreamClient, database::Database};

pub enum DownloadResult {
    Cached(PathBuf),
    Streaming(SeekableStreamReader),
}

pub struct Downloader {
    audio_cache_directory: PathBuf,
    database: Arc<Database>,
    client: Arc<StreamClient>,
}

impl Downloader {
    pub fn new(
        audio_cache_directory: &Path,
        database: Arc<Database>,
        client: Arc<StreamClient>,
    ) -> Self {
        Self {
            audio_cache_directory: audio_cache_directory.to_path_buf(),
            database,
            client,
        }
    }

    pub async fn ensure_track_is_downloaded(
        &mut self,
        track: &Track,
    ) -> AppResult<(DownloadResult, StreamFormat)> {
        let (requested, info) = self.client.get_streaming_info(track.id).await?;
        let mut format = StreamFormat {
            track_id: track.id,
            mime_type: info.mime_type().to_owned(),
            bit_depth: info.bit_depth(),
            sample_rate: info.sampling_rate().filter(|rate| *rate > 0),
        };
        let file_based = info.file_based();
        let cache_path = cache_path(
            track,
            requested,
            file_based,
            info.format_id(),
            &format,
            &self.audio_cache_directory,
        );
        if !file_based {
            // The session reader validates and unwraps a FLAC header. A session
            // cache hit contains that same decoded container, regardless of the
            // server's outer MIME type. Player only publishes after sink acceptance.
            format.mime_type = "audio/flac".into();
        }

        self.database.set_cache_entry(cache_path.as_path()).await?;
        if cache_path.exists() {
            tracing::debug!("Playing from the media cache");
            return Ok((DownloadResult::Cached(cache_path), format));
        }
        let stream = self.client.stream_track(cache_path, info).await?;
        Ok((DownloadResult::Streaming(stream), format))
    }

    pub fn set_audio_cache_dir(&mut self, new_directory: PathBuf) {
        self.audio_cache_directory = new_directory;
    }
}

fn cache_path(
    track: &Track,
    requested: AudioQuality,
    file_based: bool,
    format_id: Option<i32>,
    format: &StreamFormat,
    audio_cache_dir: &Path,
) -> PathBuf {
    let artist_name = track.artist_name.as_deref().unwrap_or("unknown");
    let artist_id = track
        .artist_id
        .map_or_else(|| "unknown".to_string(), |id| id.to_string());
    let album_title = track.album_title.as_deref().unwrap_or("unknown");
    let album_id = track.album_id.as_deref().unwrap_or("unknown");
    let track_title = &track.title;

    let artist_dir = format!(
        "{} ({})",
        sanitize_name(artist_name),
        sanitize_name(&artist_id),
    );
    let album_dir = format!(
        "{} ({})",
        sanitize_name(album_title),
        sanitize_name(album_id),
    );
    let extension = guess_extension(&format.mime_type);
    let backend = if file_based { "file" } else { "session" };
    let track_title: String = sanitize_name(track_title).chars().take(40).collect();
    let track_file = format!(
        "{}_{}_{}.{}",
        track.number, track.id, track_title, extension
    );

    audio_cache_dir
        .join("quality-v2")
        .join(format!(
            "{backend}-{}-{}-{}-{}",
            requested.id(),
            format_id.map_or_else(|| "unknown".into(), |id| id.to_string()),
            format.sample_rate.unwrap_or_default(),
            format.bit_depth.unwrap_or_default(),
        ))
        .join(artist_dir)
        .join(album_dir)
        .join(track_file)
}

fn sanitize_name(input: &str) -> String {
    let mut s: String = input
        .chars()
        .map(|c| match c {
            '/' | '\\' | ':' | '*' | '?' | '"' | '<' | '>' | '|' | '\0' => '_',
            c if c.is_control() => '_',
            _ => c,
        })
        .collect();

    s = s.trim_matches([' ', '.']).to_string();

    let mut out = String::with_capacity(s.len());
    let mut prev_underscore = false;
    for ch in s.chars() {
        let ch2 = if ch == ' ' { '_' } else { ch };
        if ch2 == '_' {
            if prev_underscore {
                continue;
            }
            prev_underscore = true;
        } else {
            prev_underscore = false;
        }
        out.push(ch2);
    }

    if out.is_empty() {
        return "unknown".to_string();
    }

    out.chars().take(100).collect()
}

fn guess_extension(mime: &str) -> String {
    match mime {
        m if m.contains("flac") => "flac".to_string(),
        m if m.contains("mpeg") => "mp3".to_string(),
        m if m.contains("mp3") => "mp3".to_string(),
        _ => "unknown".to_string(),
    }
}

#[test]
fn cache_distinguishes_requests_with_identical_reported_media() {
    let track = Track {
        id: 21,
        ..Track::default()
    };
    let format = StreamFormat {
        track_id: track.id,
        mime_type: "audio/flac".into(),
        sample_rate: Some(44_100),
        bit_depth: Some(16),
    };
    let path = |requested, file, returned, format: &StreamFormat| {
        cache_path(&track, requested, file, returned, format, Path::new("root"))
    };
    let cd = path(AudioQuality::CD, false, Some(6), &format);
    assert_ne!(cd, path(AudioQuality::HIFI96, false, Some(6), &format));
    assert_ne!(cd, path(AudioQuality::CD, true, Some(6), &format));
    assert_ne!(cd, path(AudioQuality::CD, false, None, &format));
    let hi_res = StreamFormat {
        bit_depth: Some(24),
        ..format
    };
    assert_ne!(cd, path(AudioQuality::CD, false, Some(6), &hi_res));
}
