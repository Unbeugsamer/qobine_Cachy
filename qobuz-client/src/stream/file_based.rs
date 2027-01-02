use std::path::Path;

use crate::{
    Error, Result,
    stream::{flac_source_stream::SeekableStreamReader, media_url},
};
use stream_download::http::HttpStream;
use stream_download::http::reqwest::Client as SdClient;
use stream_download::source::SourceStream;
use stream_download::{Settings, StreamDownload};

use crate::stream::passthrough_storage::PassthroughStorageProvider;

pub async fn stream_track_file_based(url: &str, cache_path: &Path) -> Result<SeekableStreamReader> {
    let url = media_url(url)?;
    let client = SdClient::builder()
        .https_only(true)
        .referer(false)
        .build()
        .map_err(|_| cache_error("Could not configure media HTTPS"))?;
    let stream = HttpStream::new(client, url)
        .await
        .map_err(|_| cache_error("Could not open the HTTPS media stream"))?;

    let content_length = stream.content_length().unwrap_or(0);
    let temporary = super::cache_temporary_file(cache_path)
        .map_err(|_| cache_error("Could not create the media cache file"))?;
    // Separate OS handles allow the downloader and playback to seek independently.
    let reader = temporary
        .reopen()
        .map_err(|_| cache_error("Could not reopen the media cache file"))?;
    let (writer, partial) = temporary.into_parts();
    let download = StreamDownload::from_stream(
        stream,
        PassthroughStorageProvider { reader, writer },
        Settings::default().prefetch_bytes(64 * 1024),
    )
    .await
    .map_err(|_| cache_error("Could not initialize the media download"))?;

    let handle = download.handle();
    let final_path = cache_path.to_owned();
    tokio::spawn(async move {
        handle.wait_for_completion().await;
        if content_length > 0
            && std::fs::metadata(&partial).is_ok_and(|info| info.len() == content_length)
            && partial.persist(&final_path).is_err()
        {
            tracing::warn!("Could not finalize the media cache");
        }
    });

    Ok(SeekableStreamReader::new(download, content_length))
}

fn cache_error(message: &str) -> Error {
    Error::Stream {
        message: message.into(),
    }
}
