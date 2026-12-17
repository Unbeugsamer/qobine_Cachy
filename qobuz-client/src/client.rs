mod library;
use crate::{
    Error, Result,
    qobuz_models::{
        TrackInfo, TrackUrl,
        album::Album,
        album_suggestion::{AlbumSuggestionResponse, ReleaseQuery},
        artist::ArtistsResponse,
        artist_page::ArtistPage,
        discover::Discover,
        favorites::Favorites,
        genre::{GenreFeaturedPlaylists, GenreResponse},
        playlist::{Playlist, UserPlaylistsResult},
        search_results::SearchAllResults,
        track::{
            SuggestTrackInput, SuggestTrackRequest, Track, TrackListRequest, TrackListResponse,
            TrackSuggestionResponse,
        },
    },
    stream::{
        cmaf, crypto, fetch_segment, file_based,
        flac_source_stream::{
            FlacSourceParams, SeekableStreamReader, SegmentByteInfo, SegmentReader,
        },
    },
};
use axum::{extract::Query, response::Html, routing::get};
use num_traits::ToPrimitive;
use regex::Regex;
use reqwest::{
    Method, Response,
    header::{HeaderMap, HeaderValue},
};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::{
    collections::{BTreeMap, HashMap},
    fmt::Display,
    net::TcpListener,
    path::PathBuf,
    time::{Duration, SystemTime, UNIX_EPOCH},
};
use tokio::io::{AsyncBufReadExt, AsyncWriteExt};

const RNG_INIT: &str = "abb21364945c0583309667d13ca3d93a";
const API_URL: &str = "https://www.qobuz.com/api.json/0.2/";
const PLAY_URL: &str = "https://play.qobuz.com";

enum StreamingBackend {
    Session { session: Option<StartResponse> },
    FileBased { active_secret: String },
}

enum StreamingInfoInner {
    Session(TrackInfo),
    FileBased(TrackUrl),
}

pub struct StreamingInfo {
    inner: StreamingInfoInner,
}

impl StreamingInfo {
    #[must_use]
    pub fn blob(&self) -> Option<&str> {
        match &self.inner {
            StreamingInfoInner::Session(info) => info.blob.as_deref(),
            StreamingInfoInner::FileBased(info) => info.blob.as_deref(),
        }
    }

    #[must_use]
    pub const fn format_id(&self) -> Option<i32> {
        match &self.inner {
            StreamingInfoInner::Session(info) => info.format_id,
            StreamingInfoInner::FileBased(info) => Some(info.format_id),
        }
    }

    #[must_use]
    pub fn mime_type(&self) -> &str {
        match &self.inner {
            StreamingInfoInner::Session(info) => &info.mime_type,
            StreamingInfoInner::FileBased(info) => &info.mime_type,
        }
    }

    #[must_use]
    pub fn bit_depth(&self) -> Option<u32> {
        match &self.inner {
            StreamingInfoInner::Session(_) => None,
            StreamingInfoInner::FileBased(info) => u32::try_from(info.bit_depth)
                .ok()
                .filter(|depth| *depth > 0),
        }
    }

    #[must_use]
    pub const fn file_based(&self) -> bool {
        matches!(self.inner, StreamingInfoInner::FileBased(_))
    }

    #[must_use]
    pub fn sampling_rate(&self) -> Option<u32> {
        match &self.inner {
            StreamingInfoInner::Session(info) => info.sampling_rate,
            StreamingInfoInner::FileBased(info) => (info.sampling_rate * 1000.0).round().to_u32(),
        }
    }
}

pub struct QobuzClient {
    backend: StreamingBackend,
    app_id: String,
    base_url: String,
    http_client: reqwest::Client,
    user_token: String,
    user_id: i64,
}

#[derive(
    Default,
    Clone,
    Copy,
    Debug,
    clap::ValueEnum,
    serde::Deserialize,
    serde::Serialize,
    PartialEq,
    Eq,
    PartialOrd,
    Ord,
)]
pub enum AudioQuality {
    Mp3,
    CD,
    HIFI96,
    #[default]
    HIFI192,
}

impl AudioQuality {
    #[must_use]
    pub const fn id(self) -> i32 {
        match self {
            Self::Mp3 => 5,
            Self::CD => 6,
            Self::HIFI96 => 7,
            Self::HIFI192 => 27,
        }
    }

    #[must_use]
    pub const fn to_label_str(&self) -> &str {
        match self {
            Self::Mp3 => "mp3",
            Self::CD => "cd",
            Self::HIFI96 => "hifi 96",
            Self::HIFI192 => "hifi 192",
        }
    }
}

impl Display for AudioQuality {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::Mp3 => "5",
            Self::CD => "6",
            Self::HIFI96 => "7",
            Self::HIFI192 => "27",
        })
    }
}

impl From<Option<i64>> for AudioQuality {
    fn from(value: Option<i64>) -> Self {
        let default = Self::HIFI192;

        value.map_or(default, |value| match value {
            5 => Self::Mp3,
            6 => Self::CD,
            7 => Self::HIFI96,
            27 => Self::HIFI192,
            _ => default,
        })
    }
}

pub enum ReleaseType {
    Albums,
    EPsAndSingles,
    Live,
    Compilations,
    // Other,
}

impl ReleaseType {
    const fn as_str(&self) -> &'static str {
        match self {
            Self::Albums => "album",
            Self::EPsAndSingles => "epSingle",
            Self::Live => "live",
            Self::Compilations => "compilation",
            // ReleaseType::Other => "other",
        }
    }
}

enum Endpoint {
    Album,
    ArtistPage,
    SimilarArtists,
    ArtistReleases,
    UserPlaylist,
    Track,
    TrackList,
    File,
    TrackURL,
    Playlist,
    PlaylistCreate,
    PlaylistDelete,
    PlaylistAddTracks,
    PlaylistDeleteTracks,
    PlaylistUpdatePosition,
    Search,
    SessionStart,
    Favorites,
    FavoriteAdd,
    FavoriteRemove,
    FavoritePlaylistAdd,
    FavoritePlaylistRemove,
    AlbumSuggest,
    GenreList,
    GenrePlaylists,
    DiscoverIndex,
    Suggest,
    ReportStreamingStart,
    ReportStreamingEnd,
}

impl Display for Endpoint {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let endpoint = match self {
            Self::Album => "album/get",
            Self::ArtistPage => "artist/page",
            Self::ArtistReleases => "artist/getReleasesList",
            Self::SimilarArtists => "artist/getSimilarArtists",
            Self::Playlist => "playlist/get",
            Self::PlaylistCreate => "playlist/create",
            Self::PlaylistDelete => "playlist/delete",
            Self::PlaylistAddTracks => "playlist/addTracks",
            Self::PlaylistDeleteTracks => "playlist/deleteTracks",
            Self::PlaylistUpdatePosition => "playlist/updateTracksPosition",
            Self::Search => "catalog/search",
            Self::SessionStart => "session/start",
            Self::Track => "track/get",
            Self::TrackList => "track/getList",
            Self::File => "file/url",
            Self::TrackURL => "track/getFileUrl",
            Self::UserPlaylist => "playlist/getUserPlaylists",
            Self::Favorites => "favorite/getUserFavorites",
            Self::FavoriteAdd => "favorite/create",
            Self::FavoriteRemove => "favorite/delete",
            Self::FavoritePlaylistAdd => "playlist/subscribe",
            Self::FavoritePlaylistRemove => "playlist/unsubscribe",
            Self::AlbumSuggest => "album/suggest",
            Self::GenreList => "genre/list",
            Self::GenrePlaylists => "discover/playlists",
            Self::DiscoverIndex => "discover/index",
            Self::Suggest => "dynamic/suggest",
            Self::ReportStreamingStart => "track/reportStreamingStart",
            Self::ReportStreamingEnd => "track/reportStreamingEndJson",
        };

        f.write_str(endpoint)
    }
}

pub async fn browser_oauth_login(headless: bool, app_id: &str) -> Result<OAuthResult> {
    let bind = if headless { "0.0.0.0:0" } else { "127.0.0.1:0" };
    let listener = TcpListener::bind(bind).map_err(|_| Error::Login)?;
    let local_addr = listener.local_addr().map_err(|_| Error::Login)?;
    listener.set_nonblocking(true).map_err(|_| Error::Login)?;
    let listener = tokio::net::TcpListener::from_std(listener).map_err(|_| Error::Login)?;

    let oauth_url = build_oauth_url(app_id, local_addr.port());

    let (tx, mut rx) = tokio::sync::mpsc::channel::<String>(1);

    let app = axum::Router::new().route(
        "/",
        get(move |Query(params): Query<HashMap<String, String>>| {
            let tx = tx.clone();
            async move {
                if let Some(code) = params.get("code_autorisation") {
                    let _ = tx.send(code.clone()).await;
                    Html("<html><body><h2>Login successful!</h2><p>You can close this tab and return to the player.</p></body></html>".to_string())
                } else {
                    Html("<html><body><h2>Login failed</h2><p>No authorization code received.</p></body></html>".to_string())
                }
            }
        }),
    );

    println!("Login to Qobuz in browser...");
    if headless {
        let manual_oauth_url = format!(
            "https://www.qobuz.com/signin/oauth?ext_app_id={app_id}&redirect_url=http%3A%2F%2F{}:{}",
            hostname::get().map_err(|_| Error::Login)?.display(),
            local_addr.port(),
        );

        println!("Headless? Open this URL on another device instead:");
        println!();
        println!("  {manual_oauth_url}");
        println!();
        println!(
            "After login, copy the code_autorisation value from the URL bar and paste it here."
        );
        println!("Or if on the same network, the redirect will be captured automatically.");
        println!();
    }
    let server = tokio::spawn(async move {
        axum::serve(listener, app).await.ok();
    });
    let _ = open::that(&oauth_url);

    let code: Result<String> = async {
        let code = if headless {
            let mut stdin_task = Some(tokio::spawn(read_code_from_stdin()));

            tokio::select! {
                result = async {
                    tokio::time::timeout(Duration::from_mins(5), rx.recv())
                        .await
                        .ok()
                        .flatten()
                } => {
                    if let Some(task) = stdin_task.take() {
                        task.abort();
                    }
                    result.ok_or(Error::Login)?
                }

                result = stdin_task.as_mut().ok_or(Error::Login)? => {
                    // stdin path won → task already completed
                    result.map_err(|_| Error::Login)??
                }
            }
        } else {
            tokio::time::timeout(Duration::from_mins(5), rx.recv())
                .await
                .ok()
                .flatten()
                .ok_or(Error::Login)?
        };
        Ok(code)
    }
    .await;
    server.abort();

    let result = exchange_oauth_code(&code?, app_id).await?;

    Ok(result)
}

async fn read_code_from_stdin() -> Result<String, Error> {
    print!("Paste code: ");
    let mut reader = tokio::io::BufReader::new(tokio::io::stdin());
    let mut out = tokio::io::stdout();
    out.flush().await.map_err(|_| Error::Login)?;
    let mut input = String::new();

    while input.trim().is_empty() {
        input.clear();
        let read = reader
            .read_line(&mut input)
            .await
            .map_err(|_| Error::Login)?;
        if read == 0 {
            return std::future::pending().await;
        }
    }

    let input = input.trim();
    // Accept either raw code or full URL containing code_autorisation=
    if let Some((_, code)) = input.split_once("code_autorisation=") {
        let code = code.split(['&', ' ', '#']).next().unwrap_or(code);
        Ok(code.to_string())
    } else {
        Ok(input.to_string())
    }
}

// Requests in this client carry Qobuz-specific headers or OAuth query credentials.
fn api_client_builder() -> reqwest::ClientBuilder {
    reqwest::Client::builder()
        .https_only(true)
        .redirect(reqwest::redirect::Policy::none())
        .referer(false)
}

async fn collect_playlist<F>(id: u32, mut page: impl FnMut(usize) -> F) -> Result<Playlist>
where
    F: std::future::Future<Output = Result<Playlist>>,
{
    const MAX_ENTRIES: usize = 10_000;
    const MAX_PAGES: usize = 100;
    let invalid = || Error::Api {
        message: "Could not verify the complete playlist.".into(),
    };
    let mut result = page(0).await?;
    let total = result.tracks_count;
    if total > MAX_ENTRIES {
        return Err(Error::Api {
            message: "Playlist exceeds the playback limit.".into(),
        });
    }

    if result.id == id && total == 0 && result.tracks.is_none() {
        return Ok(result);
    }
    let mut tracks = result.tracks.take().ok_or_else(invalid)?;
    let mut entry_ids = std::collections::HashSet::new();
    for request in 0..MAX_PAGES {
        let mut batch = if request == 0 {
            std::mem::take(&mut tracks)
        } else {
            let response = page(tracks.items.len()).await?;
            if response.id != id || response.tracks_count != total {
                return Err(invalid());
            }
            response.tracks.ok_or_else(invalid)?
        };
        if result.id != id
            || usize::try_from(batch.total).ok() != Some(total)
            || usize::try_from(batch.offset).ok() != Some(tracks.items.len())
            || batch.items.len() > total.saturating_sub(tracks.items.len())
            || batch.items.is_empty() && tracks.items.len() != total
            || batch.items.iter().any(|entry| {
                entry
                    .playlist_track_id
                    .is_some_and(|id| !entry_ids.insert(id))
            })
        {
            return Err(invalid());
        }
        tracks.items.append(&mut batch.items);
        if tracks.items.len() == total {
            tracks.total = i64::try_from(total)?;
            tracks.limit = tracks.total;
            result.tracks = Some(tracks);
            return Ok(result);
        }
    }
    Err(invalid())
}

#[cfg(test)]
mod playlist_pages {
    use super::*;
    use crate::qobuz_models::track::{Track, Tracks};

    fn fixture(total: usize, offset: usize, length: usize) -> Playlist {
        Playlist {
            id: 8,
            tracks_count: total,
            tracks: Some(Tracks {
                total: i64::try_from(total).unwrap_or_default(),
                offset: i64::try_from(offset).unwrap_or_default(),
                limit: 200,
                items: (offset..offset.saturating_add(length))
                    .map(|index| Track {
                        id: 99,
                        playlist_track_id: u64::try_from(index).ok(),
                        ..Track::default()
                    })
                    .collect(),
            }),
            ..Playlist::default()
        }
    }

    #[tokio::test]
    async fn collects_every_entry_even_if_all_titles_have_the_same_id() -> Result<()> {
        let mut offsets = Vec::new();
        let response = collect_playlist(8, |offset| {
            offsets.push(offset);
            std::future::ready(Ok(fixture(
                627,
                offset,
                200.min(627_usize.saturating_sub(offset)),
            )))
        })
        .await?;
        assert_eq!(offsets, [0, 200, 400, 600]);
        let tracks = response.tracks.unwrap_or_default();
        assert_eq!(tracks.items.len(), 627);
        assert!(
            tracks
                .items
                .iter()
                .filter_map(|track| track.playlist_track_id)
                .eq(0..627)
        );
        Ok(())
    }

    #[tokio::test]
    async fn empty_and_single_playlists_are_complete() -> Result<()> {
        for count in [0, 1] {
            let response = collect_playlist(8, |offset| {
                std::future::ready(Ok(fixture(count, offset, count)))
            })
            .await?;
            assert_eq!(response.tracks.unwrap_or_default().items.len(), count);
        }
        Ok(())
    }

    #[tokio::test]
    async fn rejects_failed_mismatched_and_repeated_pages() {
        for response in [
            Err(Error::Api {
                message: "Synthetic network failure".into(),
            }),
            Ok(fixture(4, 2, 0)),
            Ok(fixture(5, 2, 2)),
            Ok(fixture(4, 0, 2)),
            Ok(Playlist {
                tracks: Some(Tracks {
                    offset: 2,
                    ..fixture(4, 0, 2).tracks.unwrap_or_default()
                }),
                ..fixture(4, 2, 0)
            }),
        ] {
            let mut responses = [Ok(fixture(4, 0, 2)), response].into_iter();
            assert!(
                collect_playlist(8, |_| std::future::ready(
                    responses.next().unwrap_or_else(|| Err(Error::Login))
                ))
                .await
                .is_err()
            );
        }
    }

    #[tokio::test]
    async fn dropping_the_collector_drops_its_in_flight_page() {
        use std::{
            cell::Cell,
            future::{pending, poll_fn},
            task::Poll,
        };
        struct Request<'a>(&'a Cell<bool>);
        impl Drop for Request<'_> {
            fn drop(&mut self) {
                self.0.set(true);
            }
        }
        let dropped = Cell::new(false);
        let mut collector = Box::pin(collect_playlist(8, |offset| {
            let dropped = &dropped;
            async move {
                if offset == 0 {
                    return Ok(fixture(2, 0, 1));
                }
                let _request = Request(dropped);
                pending().await
            }
        }));
        poll_fn(|context| {
            assert!(std::future::Future::poll(collector.as_mut(), context).is_pending());
            Poll::Ready(())
        })
        .await;
        assert!(!dropped.get());
        drop(collector);
        assert!(dropped.get());
    }
}

impl QobuzClient {
    pub fn new_session(user_auth_token: &str, user_id: i64, app_id: &str) -> Result<Self> {
        Self::new(
            user_auth_token,
            user_id,
            app_id,
            StreamingBackend::Session { session: None },
        )
    }

    pub fn new_file_based(
        user_auth_token: &str,
        user_id: i64,
        app_id: &str,
        active_secret: String,
    ) -> Result<Self> {
        Self::new(
            user_auth_token,
            user_id,
            app_id,
            StreamingBackend::FileBased { active_secret },
        )
    }

    fn new(
        user_auth_token: &str,
        user_id: i64,
        app_id: &str,
        backend: StreamingBackend,
    ) -> Result<Self> {
        let http_client = api_client_builder().cookie_store(true).build()?;

        Ok(Self {
            backend,
            http_client,
            user_token: user_auth_token.to_string(),
            user_id,
            app_id: app_id.to_string(),
            base_url: API_URL.to_string(),
        })
    }

    #[must_use]
    pub fn app_id(&self) -> &str {
        &self.app_id
    }

    /// The response of `qws/createToken`, which carries the token and endpoint of the Qobuz Connect cloud socket.
    pub async fn connect_token(&self) -> Result<String> {
        let endpoint = format!("{}qws/createToken", self.base_url);
        self.make_post_call(&endpoint, HashMap::from([("jwt", "jwt_qws")]))
            .await
    }

    /// Renews the token delegated by a Qobuz app over the LAN; Qobuz answers with the new token and its expiry.
    pub async fn refresh_token(&self) -> Result<DelegatedToken> {
        let endpoint = format!("{}qws/refreshToken", self.base_url);
        let response: RefreshResponse = self
            .post(&endpoint, HashMap::from([("jwt", "jwt_api")]))
            .await?;
        Ok(response.jwt_api)
    }

    /// Tells Qobuz a track started streaming, as the web player does once per track.
    pub async fn report_streaming_start(&self, track_id: u32, format_id: i32) -> Result<()> {
        let event = StreamingStart {
            track_id,
            date: time::OffsetDateTime::now_utc().unix_timestamp(),
            user_id: self.user_id,
            format_id,
        };
        let events = serde_json::to_string(&[event]).map_err(|error| Error::Api {
            message: error.to_string(),
        })?;
        let endpoint = format!("{}{}", self.base_url, Endpoint::ReportStreamingStart);
        self.make_post_call(&endpoint, HashMap::from([("events", events.as_str())]))
            .await?;
        Ok(())
    }

    /// Tells Qobuz how long tracks were streamed, which is what pays the artists.
    pub async fn report_streaming_end(
        &self,
        events: &[StreamingEnd],
        software_version: &str,
    ) -> Result<()> {
        let endpoint = format!("{}{}", self.base_url, Endpoint::ReportStreamingEnd);
        let report = StreamingEndReport {
            events,
            renderer_context: RendererContext { software_version },
        };
        let response: StatusResponse = self.post_json(&endpoint, &report).await?;
        if response.status == "success" {
            Ok(())
        } else {
            Err(Error::Api {
                message: response.status,
            })
        }
    }

    pub fn set_credentials(&mut self, user_auth_token: &str, user_id: i64) {
        self.user_token = user_auth_token.to_string();
        self.user_id = user_id;
    }

    #[must_use]
    pub const fn user_id(&self) -> i64 {
        self.user_id
    }

    pub async fn genres(&self) -> Result<GenreResponse> {
        let endpoint = format!("{}{}", self.base_url, Endpoint::GenreList);
        self.get(&endpoint, None).await
    }

    pub async fn genre_playlists(
        &self,
        genre_id: Option<u32>,
        tag: Option<&str>,
    ) -> Result<GenreFeaturedPlaylists> {
        let endpoint = format!("{}{}", self.base_url, Endpoint::GenrePlaylists);
        let genre_id = genre_id.map_or_default(|x| x.to_string());
        let tag = tag.map_or_default(std::string::ToString::to_string);

        let params = vec![
            ("genre_ids", genre_id.as_str()),
            ("tags", tag.as_str()),
            ("offset", "0"),
            ("limit", "20"),
        ];

        self.get(&endpoint, Some(&params)).await
    }

    pub async fn discover_index(&self, genre_id: Option<u32>) -> Result<Discover> {
        let endpoint = format!("{}{}", self.base_url, Endpoint::DiscoverIndex);
        let genre_id = genre_id.map_or_default(|x| x.to_string());

        let params = vec![("genre_ids", genre_id.as_str())];

        self.get(&endpoint, Some(&params)).await
    }

    pub async fn user_playlists(&self) -> Result<UserPlaylistsResult> {
        let endpoint = format!("{}{}", self.base_url, Endpoint::UserPlaylist);
        let params = vec![("limit", "500"), ("extra", "tracks"), ("offset", "0")];

        self.get(&endpoint, Some(&params)).await
    }

    pub async fn playlist(&self, playlist_id: u32) -> Result<Playlist> {
        self.playlist_page(playlist_id, 0, "500").await
    }

    async fn playlist_page(
        &self,
        playlist_id: u32,
        offset: usize,
        limit: &str,
    ) -> Result<Playlist> {
        let endpoint = format!("{}{}", self.base_url, Endpoint::Playlist);
        let id = playlist_id.to_string();
        let offset = offset.to_string();
        let params = [
            ("limit", limit),
            ("extra", "tracks"),
            ("playlist_id", id.as_str()),
            ("offset", offset.as_str()),
        ];

        self.get(&endpoint, Some(&params)).await
    }

    /// Fetch a verified, complete playlist without modifying its server order.
    /// Dropping the future cancels the outstanding page request.
    pub async fn complete_playlist(&self, id: u32) -> Result<Playlist> {
        tokio::time::timeout(
            std::time::Duration::from_secs(30),
            collect_playlist(id, |offset| self.playlist_page(id, offset, "200")),
        )
        .await
        .map_err(|_| Error::Api {
            message: "Playlist loading timed out.".into(),
        })?
    }

    pub async fn create_playlist(
        &self,
        name: String,
        is_public: bool,
        description: String,
        is_collaborative: Option<bool>,
    ) -> Result<Playlist> {
        let endpoint = format!("{}{}", self.base_url, Endpoint::PlaylistCreate);

        let mut form_data = HashMap::new();
        form_data.insert("name", name.as_str());

        let is_collaborative = is_collaborative.unwrap_or(false);

        let is_collaborative = if is_public {
            is_collaborative.to_string()
        } else {
            false.to_string()
        };

        form_data.insert("is_collaborative", is_collaborative.as_str());

        let is_public = is_public.to_string();
        form_data.insert("is_public", is_public.as_str());
        form_data.insert("description", description.as_str());

        self.post(&endpoint, form_data).await
    }

    pub async fn delete_playlist(&self, playlist_id: u32) -> Result<SuccessfulResponse> {
        let endpoint = format!("{}{}", self.base_url, Endpoint::PlaylistDelete);

        let mut form_data = HashMap::new();
        let playlist_id = playlist_id.to_string();
        form_data.insert("playlist_id", playlist_id.as_str());

        self.post(&endpoint, form_data).await
    }

    pub async fn playlist_add_track(
        &self,
        playlist_id: u32,
        playlist_track_ids: &[u32],
    ) -> Result<Playlist> {
        let endpoint = format!("{}{}", self.base_url, Endpoint::PlaylistAddTracks);

        let track_ids = playlist_track_ids
            .iter()
            .map(std::string::ToString::to_string)
            .collect::<Vec<_>>()
            .join(",");

        let playlist_id = playlist_id.to_string();

        let mut form_data = HashMap::new();
        form_data.insert("playlist_id", playlist_id.as_str());
        form_data.insert("track_ids", track_ids.as_str());
        // form_data.insert("no_duplicate", "true");

        self.post(&endpoint, form_data).await
    }

    pub async fn playlist_delete_track(
        &self,
        playlist_id: u32,
        playlist_track_ids: &[u64],
    ) -> Result<Playlist> {
        let endpoint = format!("{}{}", self.base_url, Endpoint::PlaylistDeleteTracks);

        let track_ids = playlist_track_ids
            .iter()
            .map(std::string::ToString::to_string)
            .collect::<Vec<_>>()
            .join(",");
        let playlist_id = playlist_id.to_string();

        let mut form_data = HashMap::new();
        form_data.insert("playlist_id", playlist_id.as_str());
        form_data.insert("playlist_track_ids", track_ids.as_str());

        self.post(&endpoint, form_data).await
    }

    pub async fn update_playlist_track_position(
        &self,
        index: usize,
        playlist_id: u32,
        playlist_track_id: u64,
    ) -> Result<Playlist> {
        let endpoint = format!("{}{}", self.base_url, Endpoint::PlaylistUpdatePosition);

        let index = index.to_string();
        let playlist_id = playlist_id.to_string();
        let track_id = playlist_track_id.to_string();

        let mut form_data = HashMap::new();
        form_data.insert("playlist_id", playlist_id.as_str());
        form_data.insert("playlist_track_ids", track_id.as_str());
        form_data.insert("insert_before", index.as_str());

        self.post(&endpoint, form_data).await
    }

    async fn renew_session(&mut self) -> Result<()> {
        tracing::info!("Renewing session");

        if !matches!(self.backend, StreamingBackend::Session { .. }) {
            return Err(Error::Stream {
                message: "Session streaming is not enabled".to_string(),
            });
        }

        let endpoint = format!("{}{}", self.base_url, Endpoint::SessionStart);
        let now = time::OffsetDateTime::now_utc().unix_timestamp().to_string();

        let mut args = BTreeMap::<&str, String>::new();
        args.insert("profile", "qbz-1".to_string());

        let request_sig = get_request_sig("sessionstart", &args, &now);

        let form_data = HashMap::from([
            ("profile", "qbz-1"),
            ("request_ts", now.as_str()),
            ("request_sig", request_sig.as_str()),
        ]);

        let result: StartResponse = self.post(&endpoint, form_data).await?;

        tracing::info!("Qobuz session renewed");

        if let StreamingBackend::Session { session } = &mut self.backend {
            *session = Some(result);
            Ok(())
        } else {
            Err(Error::Stream {
                message: "Streaming backend changed while renewing session".to_string(),
            })
        }
    }

    async fn ensure_valid_session(&mut self) -> Result<&StartResponse> {
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_err(|error| Error::Time {
                message: error.to_string(),
            })?
            .as_secs();

        let need_new_session = match &self.backend {
            StreamingBackend::Session { session } => session
                .as_ref()
                .is_none_or(|session| u64::from(session.expires_at) <= now),
            StreamingBackend::FileBased { .. } => {
                return Err(Error::Stream {
                    message: "Session streaming is not enabled".to_string(),
                });
            }
        };

        if need_new_session {
            self.renew_session().await?;
        }

        match &self.backend {
            StreamingBackend::Session {
                session: Some(session),
            } => Ok(session),
            StreamingBackend::Session { session: None } => Err(Error::Api {
                message: "Failed to obtain a valid session".to_string(),
            }),
            StreamingBackend::FileBased { .. } => Err(Error::Stream {
                message: "Session streaming is not enabled".to_string(),
            }),
        }
    }

    fn session_infos(&self) -> Option<&str> {
        match &self.backend {
            StreamingBackend::Session { session } => session
                .as_ref()
                .and_then(|session| session.infos.as_deref()),
            StreamingBackend::FileBased { .. } => None,
        }
    }

    pub async fn get_streaming_info(
        &mut self,
        track_id: u32,
        max_audio_quality: AudioQuality,
    ) -> Result<StreamingInfo> {
        match &self.backend {
            StreamingBackend::Session { .. } => {
                let session_id = self.ensure_valid_session().await?.session_id.clone();

                let endpoint = format!("{}{}", self.base_url, Endpoint::File);
                let now = time::OffsetDateTime::now_utc().unix_timestamp().to_string();
                let quality = max_audio_quality.to_string();
                let track_id = track_id.to_string();

                let mut args = BTreeMap::<&str, String>::new();
                args.insert("format_id", quality.clone());
                args.insert("intent", "stream".to_string());
                args.insert("track_id", track_id.clone());

                let request_sig = get_request_sig("fileurl", &args, &now);

                let params = [
                    ("request_ts", now.as_str()),
                    ("request_sig", request_sig.as_str()),
                    ("track_id", track_id.as_str()),
                    ("format_id", quality.as_str()),
                    ("intent", "stream"),
                ];

                let response = make_get_call(
                    &endpoint,
                    Some(&params),
                    &self.http_client,
                    &self.app_id,
                    Some(&self.user_token),
                    Some(&session_id),
                )
                .await?;

                let info: TrackInfo = decode_response(&response)?;

                Ok(StreamingInfo {
                    inner: StreamingInfoInner::Session(info),
                })
            }

            StreamingBackend::FileBased { active_secret } => {
                let info = track_url(
                    track_id,
                    active_secret,
                    &self.base_url,
                    &self.http_client,
                    &self.app_id,
                    &self.user_token,
                    max_audio_quality,
                )
                .await?;

                Ok(StreamingInfo {
                    inner: StreamingInfoInner::FileBased(info),
                })
            }
        }
    }

    pub async fn stream_track(
        &mut self,
        streaming_info: StreamingInfo,
        cache_path: PathBuf,
    ) -> Result<SeekableStreamReader> {
        match (&self.backend, streaming_info.inner) {
            (StreamingBackend::Session { .. }, StreamingInfoInner::Session(track_info)) => {
                self.stream_session_track(track_info, cache_path).await
            }

            (StreamingBackend::FileBased { .. }, StreamingInfoInner::FileBased(track_info)) => {
                file_based::stream_track_file_based(&track_info.url, &cache_path).await
            }

            _ => Err(Error::Stream {
                message: "Streaming information does not match the active backend".to_string(),
            }),
        }
    }

    async fn stream_session_track(
        &self,
        track_info: TrackInfo,
        cache_path: PathBuf,
    ) -> Result<SeekableStreamReader> {
        let session_infos = self.session_infos().map(std::string::ToString::to_string);

        let content_key = if let (Some(key_str), Some(infos)) = (&track_info.key, session_infos) {
            let session_key = crypto::derive_session_key(&infos)?;
            let content_key = crypto::unwrap_content_key(&session_key, key_str)?;

            Some(content_key)
        } else {
            tracing::warn!("No encryption key available");
            None
        };

        let seg0_url = track_info.url_template.replace("$SEGMENT$", "0");
        let init_bytes = fetch_segment(&seg0_url).await?;
        let init_info = cmaf::parse_init_segment(&init_bytes)?;

        let audio_segments = init_info.segment_table.len();

        if audio_segments == 0 {
            return Err(Error::Stream {
                message: "Track has no audio segments".to_string(),
            });
        }

        let flac_header_len = u64::try_from(init_info.flac_header.len())?;
        let mut segment_map = Vec::new();
        let mut cumulative_offset = 0_u64;

        for entry in &init_info.segment_table {
            segment_map.push(SegmentByteInfo {
                byte_offset: cumulative_offset,
                byte_len: u64::from(entry.byte_len),
            });

            cumulative_offset = cumulative_offset
                .checked_add(u64::from(entry.byte_len))
                .ok_or_else(|| Error::Stream {
                    message: "cumulative segment size overflow".to_string(),
                })?;
        }

        let total_byte_len = flac_header_len
            .checked_add(cumulative_offset)
            .ok_or_else(|| Error::Stream {
                message: "total FLAC size overflow".to_string(),
            })?;

        let params = FlacSourceParams {
            url_template: track_info.url_template,
            content_key,
            flac_header: init_info.flac_header,
            cache_path,
            segment_map,
        };

        Ok(SeekableStreamReader::new(
            SegmentReader::new(params),
            total_byte_len,
        ))
    }

    pub async fn favorites(&self, limit: i32) -> Result<Favorites> {
        let endpoint = format!("{}{}", self.base_url, Endpoint::Favorites);

        let limit = limit.to_string();
        let params = vec![("limit", limit.as_str())];

        self.get(&endpoint, Some(&params)).await
    }

    pub async fn add_favorite_track(&self, id: u32) -> Result<SuccessfulResponse> {
        let endpoint = format!("{}{}", self.base_url, Endpoint::FavoriteAdd);
        let mut form_data = HashMap::new();
        let id = id.to_string();
        form_data.insert("track_ids", id.as_str());

        self.post(&endpoint, form_data).await
    }

    pub async fn remove_favorite_track(&self, id: u32) -> Result<SuccessfulResponse> {
        let endpoint = format!("{}{}", self.base_url, Endpoint::FavoriteRemove);
        let mut form_data = HashMap::new();
        let id = id.to_string();
        form_data.insert("track_ids", id.as_str());

        self.post(&endpoint, form_data).await
    }

    pub async fn add_favorite_album(&self, id: &str) -> Result<SuccessfulResponse> {
        let endpoint = format!("{}{}", self.base_url, Endpoint::FavoriteAdd);
        let mut form_data = HashMap::new();
        form_data.insert("album_ids", id);

        self.post(&endpoint, form_data).await
    }

    pub async fn remove_favorite_album(&self, id: &str) -> Result<SuccessfulResponse> {
        let endpoint = format!("{}{}", self.base_url, Endpoint::FavoriteRemove);
        let mut form_data = HashMap::new();
        form_data.insert("album_ids", id);

        self.post(&endpoint, form_data).await
    }

    pub async fn add_favorite_artist(&self, id: u32) -> Result<SuccessfulResponse> {
        let id = id.to_string();
        let endpoint = format!("{}{}", self.base_url, Endpoint::FavoriteAdd);
        let mut form_data = HashMap::new();
        form_data.insert("artist_ids", id.as_str());

        self.post(&endpoint, form_data).await
    }

    pub async fn remove_favorite_artist(&self, id: u32) -> Result<SuccessfulResponse> {
        let id = id.to_string();
        let endpoint = format!("{}{}", self.base_url, Endpoint::FavoriteRemove);
        let mut form_data = HashMap::new();
        form_data.insert("artist_ids", id.as_str());

        self.post(&endpoint, form_data).await
    }

    pub async fn add_favorite_playlist(&self, id: u32) -> Result<SuccessfulResponse> {
        let id = id.to_string();
        let endpoint = format!("{}{}", self.base_url, Endpoint::FavoritePlaylistAdd);
        let mut form_data = HashMap::new();
        form_data.insert("playlist_id", id.as_str());

        self.post(&endpoint, form_data).await
    }

    pub async fn remove_favorite_playlist(&self, id: u32) -> Result<SuccessfulResponse> {
        let id = id.to_string();
        let endpoint = format!("{}{}", self.base_url, Endpoint::FavoritePlaylistRemove);
        let mut form_data = HashMap::new();
        form_data.insert("playlist_id", id.as_str());

        self.post(&endpoint, form_data).await
    }

    pub async fn search_all(&self, query: &str, limit: i32) -> Result<SearchAllResults> {
        let endpoint = format!("{}{}", self.base_url, Endpoint::Search);
        let limit = limit.to_string();
        let params = vec![("query", query), ("limit", &limit)];

        self.get(&endpoint, Some(&params)).await
    }

    pub async fn album(&self, album_id: &str) -> Result<Album> {
        let endpoint = format!("{}{}", self.base_url, Endpoint::Album);
        let params = vec![
            ("album_id", album_id),
            ("extra", "track_ids"),
            ("offset", "0"),
            ("limit", "500"),
        ];

        self.get(&endpoint, Some(&params)).await
    }

    pub async fn track(&self, track_id: u32) -> Result<Track> {
        let endpoint = format!("{}{}", self.base_url, Endpoint::Track);
        let track_id_string = track_id.to_string();
        let params = vec![("track_id", track_id_string.as_str())];

        self.get(&endpoint, Some(&params)).await
    }

    /// The tracks behind the given ids, 50 per request like the web player; ids the catalog no longer serves are left out.
    pub async fn tracks(&self, track_ids: &[u32]) -> Result<Vec<Track>> {
        let endpoint = format!("{}{}", self.base_url, Endpoint::TrackList);
        let mut tracks = Vec::with_capacity(track_ids.len());
        for chunk in track_ids.chunks(50) {
            let body = TrackListRequest { tracks_id: chunk };
            let response: TrackListResponse = self.post_json(&endpoint, &body).await?;
            tracks.extend(response.tracks.items);
        }
        Ok(tracks)
    }

    pub async fn suggested_albums(&self, album_id: &str) -> Result<AlbumSuggestionResponse> {
        let endpoint = format!("{}{}", self.base_url, Endpoint::AlbumSuggest);
        let params = vec![("album_id", album_id)];

        self.get(&endpoint, Some(&params)).await
    }

    pub async fn suggest_track(
        &self,
        queue_track_ids: Vec<u32>,
        genre_id: Option<u32>,
        label_id: Option<u32>,
    ) -> Result<Track> {
        let endpoint = format!("{}{}", self.base_url, Endpoint::Suggest);

        let listened_tracks_ids = queue_track_ids.clone();

        let start_index = queue_track_ids.len().saturating_sub(5);

        let last_track_ids = queue_track_ids
            .get(start_index..)
            .unwrap_or_default()
            .to_vec();

        let mut track_to_analysed = Vec::with_capacity(last_track_ids.len());

        for track_id in last_track_ids {
            let track = self.track(track_id).await?;

            track_to_analysed.push(SuggestTrackInput {
                track_id: track.id,
                artist_id: track.performer.map(|x| x.id),
                genre_id,
                label_id,
            });
        }

        let body = SuggestTrackRequest {
            limit: 50,
            listened_tracks_ids,
            track_to_analysed,
        };

        let suggestions: TrackSuggestionResponse = self.post_json(&endpoint, &body).await?;

        suggestions
            .tracks
            .items
            .into_iter()
            .next()
            .ok_or_else(|| Error::Api {
                message: "No track suggestions returned".to_string(),
            })
    }

    pub async fn artist(&self, artist_id: u32) -> Result<ArtistPage> {
        let app_id = &self.app_id;

        let endpoint = format!("{}{}", self.base_url, Endpoint::ArtistPage);

        let artistid_string = artist_id.to_string();

        let params = vec![
            ("artist_id", artistid_string.as_str()),
            ("app_id", app_id),
            ("sort", "relevant"),
        ];

        self.get(&endpoint, Some(&params)).await
    }

    async fn get<T>(&self, endpoint: &str, params: Option<&[(&str, &str)]>) -> Result<T>
    where
        T: serde::de::DeserializeOwned,
    {
        let response = self
            .make_get_call(endpoint, params)
            .await
            .map_err(|error| Error::Api {
                message: error.to_string(),
            })?;

        decode_response(&response)
    }

    async fn post<T>(&self, endpoint: &str, params: HashMap<&str, &str>) -> Result<T>
    where
        T: serde::de::DeserializeOwned,
    {
        let response = self
            .make_post_call(endpoint, params)
            .await
            .map_err(|error| Error::Api {
                message: error.to_string(),
            })?;

        decode_response(&response)
    }

    async fn post_json<TResponse, TBody>(&self, endpoint: &str, body: &TBody) -> Result<TResponse>
    where
        TResponse: serde::de::DeserializeOwned,
        TBody: serde::Serialize + Sync + ?Sized,
    {
        let response = self
            .make_post_json_call(endpoint, body)
            .await
            .map_err(|error| Error::Api {
                message: error.to_string(),
            })?;

        decode_response(&response)
    }

    pub async fn similar_artists(
        &self,
        artist_id: u32,
        limit: Option<i32>,
    ) -> Result<ArtistsResponse> {
        let limit = limit.unwrap_or(10).to_string();

        let endpoint = format!("{}{}", self.base_url, Endpoint::SimilarArtists);
        let artistid_string = artist_id.to_string();

        let params = vec![
            ("artist_id", artistid_string.as_str()),
            ("limit", &limit),
            ("offset", "0"),
        ];

        self.get(&endpoint, Some(&params)).await
    }

    pub async fn artist_releases(
        &self,
        artist_id: u32,
        release_type: ReleaseType,
        limit: Option<i32>,
    ) -> Result<ReleaseQuery> {
        let endpoint = format!("{}{}", self.base_url, Endpoint::ArtistReleases);
        let limit = limit.unwrap_or(100).to_string();

        let artistid_string = artist_id.to_string();

        let params = vec![
            ("artist_id", artistid_string.as_str()),
            ("limit", &limit),
            ("release_type", release_type.as_str()),
            ("sort", "release_date"),
            ("offset", "0"),
            ("track_size", "1"),
        ];

        self.get(&endpoint, Some(&params)).await
    }

    async fn make_get_call(
        &self,
        endpoint: &str,
        params: Option<&[(&str, &str)]>,
    ) -> Result<String> {
        make_get_call(
            endpoint,
            params,
            &self.http_client,
            &self.app_id,
            Some(&self.user_token),
            None,
        )
        .await
    }

    async fn make_post_call(&self, endpoint: &str, params: HashMap<&str, &str>) -> Result<String> {
        let headers = client_headers(&self.app_id, Some(&self.user_token))?;

        tracing::debug!("Calling the Qobuz API");
        let response = self
            .http_client
            .request(Method::POST, endpoint)
            .headers(headers)
            .form(&params)
            .send()
            .await?;

        handle_response(response).await
    }

    async fn make_post_json_call<TBody>(&self, endpoint: &str, body: &TBody) -> Result<String>
    where
        TBody: serde::Serialize + Sync + ?Sized,
    {
        let headers = client_headers(&self.app_id, Some(&self.user_token))?;

        tracing::debug!("Sending a JSON request to the Qobuz API");

        let response = self
            .http_client
            .request(Method::POST, endpoint)
            .headers(headers)
            .json(body)
            .send()
            .await?;

        handle_response(response).await
    }
}

fn get_request_sig(method: &str, args: &BTreeMap<&str, String>, now_string: &str) -> String {
    let mut n = String::new();
    for (k, v) in args {
        n.push_str(k);
        n.push_str(v);
    }

    let req_id = format!("{method}{n}{now_string}{RNG_INIT}");
    format!("{:x}", md5::compute(req_id.as_bytes()))
}

#[derive(Default, Debug, Clone, Serialize, Deserialize)]
struct StartResponse {
    session_id: String,
    expires_at: u32,
    #[serde(default)]
    infos: Option<String>,
}

fn decode_response<T: serde::de::DeserializeOwned>(response: &str) -> Result<T> {
    serde_json::from_str(response).map_err(|err| Error::DeserializeJSON {
        message: format!(
            "Invalid Qobuz response at line {}, column {}",
            err.line(),
            err.column()
        ),
    })
}

async fn handle_response(response: Response) -> Result<String> {
    if response.status().is_success() {
        Ok(response.text().await?)
    } else {
        Err(Error::Api {
            message: format!("Qobuz HTTP status {}", response.status()),
        })
    }
}

async fn make_get_call(
    endpoint: &str,
    params: Option<&[(&str, &str)]>,
    client: &reqwest::Client,
    app_id: &str,
    user_token: Option<&str>,
    session: Option<&str>,
) -> Result<String> {
    let mut headers = client_headers(app_id, user_token)?;

    if let Some(session_id) = session {
        let mut value = HeaderValue::from_str(session_id)?;
        value.set_sensitive(true);
        headers.insert("X-Session-Id", value);
    }

    tracing::debug!("Calling the Qobuz API");
    let request = client.request(Method::GET, endpoint).headers(headers);

    if let Some(p) = params {
        let response = request
            .query(&p)
            .send()
            .await
            .map_err(reqwest::Error::without_url)?;
        handle_response(response).await
    } else {
        let response = request.send().await.map_err(reqwest::Error::without_url)?;
        handle_response(response).await
    }
}

fn client_headers(app_id: &str, user_token: Option<&str>) -> Result<HeaderMap> {
    let mut headers = HeaderMap::new();

    headers.insert("X-App-Id", HeaderValue::from_str(app_id)?);

    if let Some(token) = user_token {
        let (name, mut value) = if is_delegated(token) {
            (
                "Authorization",
                HeaderValue::from_str(&format!("Bearer {token}"))?,
            )
        } else {
            ("X-User-Auth-Token", HeaderValue::from_str(token)?)
        };
        value.set_sensitive(true);
        headers.insert(name, value);
    }

    headers.insert(
        "Access-Control-Request-Headers",
        HeaderValue::from_str("x-app-id,x-user-auth-token")?,
    );

    headers.insert(
        "Accept-Language",
        HeaderValue::from_str("en,en-US;q=0.8,ko;q=0.6,zh;q=0.4,zh-CN;q=0.2")?,
    );

    Ok(headers)
}

/// Tokens delegated by a Qobuz app over the LAN are JWTs, which Qobuz takes as bearer tokens.
fn is_delegated(token: &str) -> bool {
    token.matches('.').count() == 2
}

/// The user a delegated token was minted for, from its `quid` claim.
#[must_use]
pub fn delegated_user_id(token: &str) -> Option<i64> {
    use base64::{Engine, engine::general_purpose};
    let claims = general_purpose::URL_SAFE_NO_PAD
        .decode(token.split('.').nth(1)?)
        .ok()?;
    serde_json::from_slice::<Value>(&claims)
        .ok()?
        .get("quid")?
        .as_i64()
}

const OAUTH_PRIVATE_KEY: &str = "6lz8C03UDIC7";

#[derive(Clone)]
pub struct OAuthResult {
    pub user_auth_token: String,
    pub user_id: i64,
}

#[derive(Deserialize)]
struct RefreshResponse {
    jwt_api: DelegatedToken,
}

#[derive(Clone, Deserialize)]
pub struct DelegatedToken {
    pub jwt: String,
    /// Unix time.
    pub exp: u64,
}

#[derive(Serialize)]
struct StreamingStart {
    track_id: u32,
    date: i64,
    user_id: i64,
    format_id: i32,
}

/// A stretch of a track streamed without interruption, as the web player reports it: `blob` is the token `file/url` answered with.
#[derive(Debug, Clone, Serialize)]
pub struct StreamingEnd {
    pub blob: String,
    pub track_context_uuid: String,
    pub start_stream: String,
    pub online: bool,
    pub local: bool,
    pub duration: u64,
}

#[derive(Serialize)]
struct StreamingEndReport<'a> {
    events: &'a [StreamingEnd],
    renderer_context: RendererContext<'a>,
}

#[derive(Serialize)]
struct RendererContext<'a> {
    software_version: &'a str,
}

#[derive(Deserialize)]
struct StatusResponse {
    status: String,
}

/// Exchange an OAuth authorization code for a `user_auth_token`.
pub async fn exchange_oauth_code(code: &str, app_id: &str) -> Result<OAuthResult> {
    let http_client = api_client_builder().build().map_err(|_| Error::Login)?;
    let endpoint = format!("{API_URL}oauth/callback");
    let params = vec![("code", code), ("private_key", OAUTH_PRIVATE_KEY)];

    let response = make_get_call(&endpoint, Some(&params), &http_client, app_id, None, None)
        .await
        .map_err(|_| Error::Login)?;
    let json: Value = serde_json::from_str(&response).map_err(|_| Error::Login)?;

    let user_auth_token = json
        .get("token")
        .and_then(Value::as_str)
        .or_else(|| json.get("user_auth_token").and_then(Value::as_str))
        .ok_or(Error::Login)?
        .to_string();

    let user_id = json
        .get("user_id")
        .and_then(|value| {
            value
                .as_i64()
                .or_else(|| value.as_str().and_then(|s| s.parse().ok()))
        })
        .ok_or(Error::Login)?;

    Ok(OAuthResult {
        user_auth_token,
        user_id,
    })
}

/// Build the OAuth URL that the user should open in their browser.
fn build_oauth_url(app_id: &str, redirect_port: u16) -> String {
    let redirect = format!("http://localhost:{redirect_port}");
    format!("https://www.qobuz.com/signin/oauth?ext_app_id={app_id}&redirect_url={redirect}")
}

/// What the web player bundle holds: the app id and the per-timezone secrets that sign file based streaming requests, with the path of the bundle they were read from.
#[derive(Clone, PartialEq, Eq)]
pub struct Secrets {
    pub bundle: String,
    pub app_id: String,
    pub timezone_secrets: HashMap<String, String>,
}

impl std::fmt::Debug for Secrets {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.debug_struct("Secrets").finish_non_exhaustive()
    }
}

/// The web player secrets: `cached` while the login page still names its bundle or cannot be read, otherwise read from the bundle it names.
pub async fn secrets(cached: Option<&Secrets>) -> Result<Secrets> {
    match read_secrets(cached).await {
        Ok(secrets) => Ok(secrets),
        Err(err) => {
            let Some(cached) = cached else {
                return Err(err);
            };
            tracing::warn!("Keeping cached Qobuz web player settings after a refresh failure");
            Ok(cached.clone())
        }
    }
}

async fn read_secrets(cached: Option<&Secrets>) -> Result<Secrets> {
    let http_client = reqwest::Client::builder()
        .https_only(true)
        .referer(false)
        .build()?;
    let bundle = bundle_path(&http_client).await?;
    if let Some(cached) = cached.filter(|cached| cached.bundle == bundle) {
        return Ok(cached.clone());
    }
    tracing::debug!("Reading the Qobuz web player bundle");
    let script = http_client
        .get(format!("{PLAY_URL}{bundle}"))
        .send()
        .await?
        .error_for_status()?
        .text()
        .await
        .map_err(|_| Error::AppID)?;
    Ok(Secrets {
        app_id: app_id(&script)?,
        timezone_secrets: timezone_secrets(&script)?,
        bundle,
    })
}

/// The one of the per-timezone secrets that signs requests from the user's region, found by trying them.
pub async fn active_secret(secrets: &Secrets, user_token: &str) -> Result<String> {
    let http_client = api_client_builder().build()?;
    find_active_secret(
        &secrets.timezone_secrets,
        API_URL,
        &http_client,
        &secrets.app_id,
        user_token,
    )
    .await
}

/// The path of the bundle the login page loads, which changes with every release of the web player.
async fn bundle_path(client: &reqwest::Client) -> Result<String> {
    let login_html = client
        .get(format!("{PLAY_URL}/login"))
        .send()
        .await?
        .error_for_status()?
        .text()
        .await
        .map_err(|_| Error::Login)?;

    let bundle_regex = Regex::new(
        r#"<script src="(/resources/\d+\.\d+\.\d+-[a-z0-9]\d{3}/bundle\.js)"></script>"#,
    )
    .map_err(|_| Error::Login)?;

    Ok(bundle_regex
        .captures(&login_html)
        .and_then(|c| c.get(1))
        .ok_or(Error::AppID)?
        .as_str()
        .to_owned())
}

fn app_id(script: &str) -> Result<String> {
    let app_id_regex = Regex::new(
        r#"production:\{api:\{appId:"(?P<app_id>\d{9})",appSecret:"(?P<app_secret>\w{32})""#,
    )
    .map_err(|_| Error::AppID)?;

    Ok(app_id_regex
        .captures(script)
        .and_then(|c| c.name("app_id"))
        .ok_or(Error::AppID)?
        .as_str()
        .to_owned())
}

/// The per-timezone secrets, decoded the way 8cd4d7a did.
fn timezone_secrets(script: &str) -> Result<HashMap<String, String>> {
    use base64::{Engine, engine::general_purpose};

    let seed_regex = Regex::new(
        r#"[a-z]\.initialSeed\("(?P<seed>[\w=]+)",window\.utimezone\.(?P<timezone>[a-z]+)\)"#,
    )
    .map_err(|_| Error::Login)?;

    let mut secrets = HashMap::new();

    for seed_cap in seed_regex.captures_iter(script) {
        let seed = seed_cap.name("seed").ok_or(Error::Login)?.as_str();
        let mut timezone = seed_cap
            .name("timezone")
            .ok_or(Error::Login)?
            .as_str()
            .to_owned();

        capitalize(timezone.as_mut_str());

        let info_re_str = format!(
            r#"name:"\w+/(?P<timezone>{timezone}([a-z]?))",info:"(?P<info>[\w=]+)",extras:"(?P<extras>[\w=]+)""#
        );
        let info_re = Regex::new(&info_re_str).map_err(|_| Error::Login)?;

        for c in info_re.captures_iter(script) {
            let tz_full = c.name("timezone").ok_or(Error::Login)?.as_str().to_owned();
            let info = c.name("info").ok_or(Error::Login)?.as_str();
            let extras = c.name("extras").ok_or(Error::Login)?.as_str();

            let chars = format!("{seed}{info}{extras}");

            if chars.len() <= 44 {
                continue;
            }

            let encoded_secret = chars
                .get(..chars.len().saturating_sub(44))
                .ok_or(Error::Login)?;

            let decoded = general_purpose::URL_SAFE
                .decode(encoded_secret)
                .map_err(|_| Error::Login)?;
            let secret = std::str::from_utf8(&decoded)
                .map_err(|_| Error::Login)?
                .to_owned();

            secrets.insert(tz_full, secret);
        }
    }

    if secrets.is_empty() {
        return Err(Error::ActiveSecret);
    }

    Ok(secrets)
}

/// Probe each per-timezone secret with a known-good track id; the first one
/// that returns a valid response is the active secret for our request region
async fn find_active_secret(
    secrets: &HashMap<String, String>,
    base_url: &str,
    client: &reqwest::Client,
    app_id: &str,
    user_token: &str,
) -> Result<String> {
    tracing::debug!("probing {} timezone secrets", secrets.len());
    let audio_quality = AudioQuality::Mp3;

    for secret in secrets.values() {
        let response = track_url(
            64_868_955,
            secret,
            base_url,
            client,
            app_id,
            user_token,
            audio_quality,
        )
        .await;

        if response.is_ok() {
            return Ok(secret.clone());
        }
    }

    Err(Error::ActiveSecret)
}

/// MD5 signature endpoint + sorted(param k+v concatenated) + ts + secret
async fn track_url(
    track_id: u32,
    secret: &str,
    base_url: &str,
    client: &reqwest::Client,
    app_id: &str,
    user_token: &str,
    max_audio_quality: AudioQuality,
) -> Result<TrackUrl> {
    let endpoint = format!("{}{}", base_url, Endpoint::TrackURL);
    let now = format!("{}", time::OffsetDateTime::now_utc().unix_timestamp());
    let quality = max_audio_quality.to_string();
    let track_id_str = track_id.to_string();

    let sig =
        format!("trackgetFileUrlformat_id{quality}intentstreamtrack_id{track_id_str}{now}{secret}");
    let request_sig = format!("{:x}", md5::compute(sig.as_str()));

    let params = vec![
        ("request_ts", now.as_str()),
        ("request_sig", request_sig.as_str()),
        ("track_id", track_id_str.as_str()),
        ("format_id", quality.as_str()),
        ("intent", "stream"),
    ];

    let response = make_get_call(
        &endpoint,
        Some(&params),
        client,
        app_id,
        Some(user_token),
        None,
    )
    .await?;
    serde_json::from_str(&response).map_err(|_| Error::DeserializeJSON {
        message: "Invalid Qobuz streaming response".to_string(),
    })
}

fn capitalize(s: &mut str) {
    if let Some(r) = s.get_mut(0..1) {
        r.make_ascii_uppercase();
    }
}

#[derive(Default, Debug, Clone, Serialize, Deserialize)]
pub struct SuccessfulResponse {
    status: String,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn invalid_response_errors_do_not_include_response_values() {
        let result = decode_response::<u32>(r#""private-test-value""#);
        assert!(matches!(result, Err(Error::DeserializeJSON { ref message })
            if message.contains("line 1") && !message.contains("private-test-value")));
    }

    #[test]
    #[allow(clippy::unwrap_used)]
    fn authentication_headers_are_sensitive() {
        for (token, header) in [
            ("test-placeholder", "X-User-Auth-Token"),
            ("mock.payload.signature", "Authorization"),
        ] {
            let headers = client_headers("test-app", Some(token)).unwrap();
            assert!(headers.get(header).is_some_and(HeaderValue::is_sensitive));
            assert!(!format!("{headers:?}").contains(token));
        }
    }

    #[tokio::test]
    #[allow(clippy::unwrap_used)]
    async fn qobuz_api_rejects_plaintext_and_does_not_follow_redirects() {
        use tokio::io::{AsyncReadExt, AsyncWriteExt};
        use tokio::net::TcpListener;

        let entry = TcpListener::bind(("127.0.0.1", 0)).await.unwrap();
        let destination = TcpListener::bind(("127.0.0.1", 0)).await.unwrap();
        let endpoint = format!("http://{}/oauth", entry.local_addr().unwrap());
        let target = destination.local_addr().unwrap();
        let production = api_client_builder().no_proxy().build().unwrap();
        assert!(production.get(&endpoint).send().await.is_err());
        assert!(
            tokio::time::timeout(Duration::from_millis(60), entry.accept())
                .await
                .is_err()
        );

        let serve = tokio::spawn(async move {
            let (mut stream, _) = entry.accept().await.unwrap();
            let mut buf = vec![0; 4096];
            let _ = stream.read(&mut buf).await.unwrap();
            let response = format!(
                "HTTP/1.1 307 Temporary Redirect\r\nLocation: http://{target}/\r\nContent-Length: 0\r\nConnection: close\r\n\r\n"
            );
            stream.write_all(response.as_bytes()).await.unwrap();
        });
        // Exercise just the redirect rule locally without a real account or external TLS.
        let client = api_client_builder()
            .https_only(false)
            .no_proxy()
            .timeout(Duration::from_secs(2))
            .build()
            .unwrap();
        let result = make_get_call(
            &endpoint,
            Some(&[("code", "synthetic-code")]),
            &client,
            "fixture-app",
            Some("synthetic-token"),
            Some("synthetic-session"),
        )
        .await;
        assert!(matches!(result, Err(Error::Api { message }) if message.contains("307")));
        serve.await.unwrap();
        assert!(
            tokio::time::timeout(Duration::from_millis(60), destination.accept())
                .await
                .is_err()
        );
    }

    #[test]
    fn a_delegated_token_names_its_user() {
        use base64::{Engine, engine::general_purpose};
        let claims = general_purpose::URL_SAFE_NO_PAD.encode(r#"{"quid":1408119}"#);
        assert_eq!(
            delegated_user_id(&format!("header.{claims}.signature")),
            Some(1_408_119)
        );
        assert_eq!(delegated_user_id("not a token"), None);
    }

    #[tokio::test]
    #[allow(clippy::unwrap_used)]
    async fn both_streaming_backends_send_the_quality_id_and_read_the_returned_format() {
        use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
        use tokio::net::TcpListener;

        for file_based in [false, true] {
            let listener = TcpListener::bind(("127.0.0.1", 0)).await.unwrap();
            let base_url = format!("http://{}/", listener.local_addr().unwrap());
            let backend = if file_based {
                StreamingBackend::FileBased {
                    active_secret: "test-secret".into(),
                }
            } else {
                StreamingBackend::Session {
                    session: Some(StartResponse {
                        session_id: "test-session".into(),
                        expires_at: u32::MAX,
                        infos: None,
                    }),
                }
            };
            let mut client = QobuzClient {
                backend,
                app_id: "test-app".into(),
                base_url: base_url.clone(),
                http_client: api_client_builder()
                    .https_only(false)
                    .no_proxy()
                    .timeout(Duration::from_secs(2))
                    .build()
                    .unwrap(),
                user_token: "test-token".into(),
                user_id: 1,
            };
            let formats = [
                (AudioQuality::Mp3, "5", 5, "audio/mpeg", 44_100, 0),
                (AudioQuality::CD, "6", 6, "audio/flac", 44_100, 16),
                (AudioQuality::HIFI96, "7", 7, "audio/flac", 48_000, 24),
                // A fixture server may return a lower format for a Max request.
                (AudioQuality::HIFI192, "27", 6, "audio/flac", 44_100, 16),
            ];
            let serve = tokio::spawn(async move {
                for (_, requested, delivered, mime, hz, bits) in formats {
                    let (mut stream, _) = listener.accept().await.unwrap();
                    let mut line = String::new();
                    BufReader::new(&mut stream)
                        .read_line(&mut line)
                        .await
                        .unwrap();
                    let uri = line.split_ascii_whitespace().nth(1).unwrap();
                    let url = url::Url::parse(&format!("http://localhost{uri}")).unwrap();
                    let path = if file_based {
                        "/track/getFileUrl"
                    } else {
                        "/file/url"
                    };
                    assert_eq!(url.path(), path);
                    let ids: Vec<_> = url
                        .query_pairs()
                        .filter_map(|(key, value)| (key == "format_id").then_some(value))
                        .collect();
                    assert_eq!(ids, [requested]);
                    let body = if file_based {
                        serde_json::json!({
                            "url": "https://fixture.invalid/audio",
                            "mime_type": mime,
                            "format_id": delivered,
                            "sampling_rate": f64::from(hz) / 1000.0,
                            "bit_depth": bits,
                        })
                    } else {
                        serde_json::json!({
                            "url_template": "https://fixture.invalid/segments/$SEGMENT$",
                            "n_segments": 2,
                            "mime_type": mime,
                            "format_id": delivered,
                            "sampling_rate": hz,
                        })
                    }
                    .to_string();
                    let response = format!(
                        "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                        body.len()
                    );
                    stream.write_all(response.as_bytes()).await.unwrap();
                }
            });
            for (quality, _, delivered, mime, hz, bits) in formats {
                let info = client.get_streaming_info(4321, quality).await.unwrap();
                assert_eq!(info.file_based(), file_based);
                assert_eq!(info.format_id(), Some(delivered));
                assert_eq!(info.mime_type(), mime);
                assert_eq!(info.sampling_rate(), Some(hz));
                assert_eq!(info.bit_depth(), (file_based && bits > 0).then_some(bits));
            }
            serve.await.unwrap();
        }
    }
}
