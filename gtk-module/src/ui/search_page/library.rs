use std::{
    collections::{HashMap, HashSet},
    sync::Arc,
    time::{Duration, Instant},
};

use controls_module::models::{PlaylistSimple, SearchResults, Track};
use futures_util::{StreamExt, stream};
use gtk4::glib;
use player_module::client::{LibraryCatalog, StreamClient};

use super::Category;

const PAGE_SIZE: usize = 24;
const MAX_RELATIONS: usize = 40_000;
const MAX_DETAIL_REQUESTS: usize = 500;
pub(super) const MAX_AGE: Duration = Duration::from_secs(300);

#[derive(Clone, Default)]
pub(super) struct Changes {
    pub(super) membership: bool,
    pub(super) playlists: HashSet<u32>,
}

#[derive(Default)]
pub(super) struct Locations {
    pub(super) playlists: Vec<(u32, String)>,
    pub(super) favorite: bool,
}

struct IndexedTrack {
    track: Track,
    playlists: Vec<u32>,
    text: String,
}

pub(super) struct Snapshot {
    catalog: LibraryCatalog,
    albums: HashMap<String, Arc<Vec<Track>>>,
    playlists: HashMap<u32, Arc<Vec<Track>>>,
    tracks: Vec<Arc<IndexedTrack>>,
    playlist_positions: HashMap<u32, usize>,
    favorites: HashSet<u32>,
    normalized_albums: Vec<String>,
    normalized_artists: Vec<String>,
    normalized_playlists: Vec<String>,
    membership_checked: Instant,
    pub(super) complete: bool,
}

enum Detail {
    Album(String),
    Playlist(u32),
}

enum Contents {
    Album(String, Vec<Track>),
    Playlist(u32, Vec<Track>),
}

pub(super) async fn refresh(
    client: Arc<StreamClient>,
    previous: Option<Arc<Snapshot>>,
    all: bool,
    changes: Changes,
) -> Result<Snapshot, ()> {
    let membership = all || changes.membership || previous.is_none();
    let (mut catalog, membership_checked) = if membership {
        (
            tokio::time::timeout(Duration::from_secs(25), client.library_catalog())
                .await
                .map_err(|_| ())?
                .map_err(|_| ())?,
            Instant::now(),
        )
    } else {
        let previous = previous.as_ref().ok_or(())?;
        (previous.catalog.clone(), previous.membership_checked)
    };

    let mut albums = HashMap::new();
    let mut playlists = HashMap::new();
    let mut details = Vec::new();
    let mut entries = 0_usize;

    for album in &mut catalog.albums {
        let embedded = std::mem::take(&mut album.tracks);
        let cached = previous
            .as_ref()
            .filter(|_| !all)
            .and_then(|snapshot| snapshot.albums.get(&album.id))
            .filter(|tracks| usize::try_from(album.total_tracks).ok() == Some(tracks.len()));
        let verified = if usize::try_from(album.total_tracks).ok() == Some(embedded.len()) {
            Some(Arc::new(embedded))
        } else {
            cached.cloned()
        };
        if let Some(tracks) = verified {
            keep(&mut albums, album.id.clone(), tracks, &mut entries);
        } else if membership {
            details.push(Detail::Album(album.id.clone()));
        }
    }

    for playlist in &catalog.playlists {
        let cached = previous
            .as_ref()
            .filter(|_| !all && !changes.playlists.contains(&playlist.id))
            .and_then(|snapshot| snapshot.playlists.get(&playlist.id))
            .filter(|tracks| tracks.len() == playlist.tracks_count);
        if let Some(tracks) = cached {
            keep(&mut playlists, playlist.id, tracks.clone(), &mut entries);
        } else if membership || changes.playlists.contains(&playlist.id) {
            details.push(Detail::Playlist(playlist.id));
        }
    }

    let requests = stream::iter(details.into_iter().take(MAX_DETAIL_REQUESTS))
        .map(|detail| {
            let client = client.clone();
            async move {
                match detail {
                    Detail::Album(id) => {
                        let tracks = tokio::time::timeout(
                            Duration::from_secs(15),
                            client.library_album_tracks(&id),
                        )
                        .await
                        .ok()?
                        .ok()?;
                        Some(Contents::Album(id, tracks))
                    }
                    Detail::Playlist(id) => {
                        let playlist = client.complete_playlist(id).await.ok()?;
                        Some(Contents::Playlist(id, playlist.tracks))
                    }
                }
            }
        })
        .buffer_unordered(4)
        .take_until(tokio::time::sleep(Duration::from_secs(60)));
    futures_util::pin_mut!(requests);
    while let Some(contents) = requests.next().await {
        match contents {
            Some(Contents::Album(id, tracks)) => {
                keep(&mut albums, id, Arc::new(tracks), &mut entries);
            }
            Some(Contents::Playlist(id, tracks)) => {
                keep(&mut playlists, id, Arc::new(tracks), &mut entries);
            }
            None => (),
        }
    }
    for playlist in &mut catalog.playlists {
        if let Some(tracks) = playlists.get(&playlist.id) {
            playlist.tracks_count = tracks.len();
        }
    }
    Ok(Snapshot::new(
        catalog,
        albums,
        playlists,
        membership_checked,
        previous
            .as_deref()
            .filter(|_| !membership)
            .map(|previous| (previous, &changes.playlists)),
    ))
}

fn keep<K: std::hash::Hash + Eq>(
    output: &mut HashMap<K, Arc<Vec<Track>>>,
    key: K,
    tracks: Arc<Vec<Track>>,
    entries: &mut usize,
) {
    if entries.saturating_add(tracks.len()) <= MAX_RELATIONS {
        *entries = entries.saturating_add(tracks.len());
        output.insert(key, tracks);
    }
}

impl Snapshot {
    fn new(
        mut catalog: LibraryCatalog,
        albums: HashMap<String, Arc<Vec<Track>>>,
        playlists: HashMap<u32, Arc<Vec<Track>>>,
        membership_checked: Instant,
        incremental: Option<(&Self, &HashSet<u32>)>,
    ) -> Self {
        let playlist_positions: HashMap<_, _> = catalog
            .playlists
            .iter()
            .enumerate()
            .map(|(index, playlist)| (playlist.id, index))
            .collect();
        let complete = catalog.complete
            && catalog.tracks.iter().all(|track| track.id != 0)
            && albums
                .values()
                .chain(playlists.values())
                .all(|tracks| tracks.iter().all(|track| track.id != 0))
            && catalog
                .albums
                .iter()
                .all(|album| albums.contains_key(&album.id))
            && catalog
                .playlists
                .iter()
                .all(|playlist| playlists.contains_key(&playlist.id));
        let favorites = catalog.tracks.iter().map(|track| track.id).collect();
        let affected: Option<HashSet<_>> = incremental.map(|(previous, changed)| {
            changed
                .iter()
                .flat_map(|id| {
                    previous
                        .playlists
                        .get(id)
                        .into_iter()
                        .chain(playlists.get(id))
                        .flat_map(|tracks| tracks.iter().map(|track| track.id))
                })
                .collect()
        });
        let index_this =
            |track: &Track| affected.as_ref().is_none_or(|ids| ids.contains(&track.id));
        let mut tracks = Vec::new();
        let mut positions = HashMap::new();
        for track in catalog.tracks.iter().filter(|track| index_this(track)) {
            add_track(track, None, &mut tracks, &mut positions);
        }
        for playlist in &mut catalog.playlists {
            playlist.tracks.clear();
            if let Some(items) = playlists.get(&playlist.id) {
                for track in items.iter().filter(|track| index_this(track)) {
                    add_track(track, Some(playlist.id), &mut tracks, &mut positions);
                }
            }
        }
        for album in &mut catalog.albums {
            album.tracks.clear();
            if let Some(items) = albums.get(&album.id) {
                for track in items.iter().filter(|track| index_this(track)) {
                    add_track(track, None, &mut tracks, &mut positions);
                }
            }
        }
        let normalized_playlists: Vec<_> = catalog
            .playlists
            .iter()
            .map(|playlist| fold(&playlist.title))
            .collect();
        let normalized_albums = catalog
            .albums
            .iter()
            .map(|album| fold(&format!("{} {}", album.title, album.artist.name)))
            .collect();
        let normalized_artists = catalog
            .artists
            .iter()
            .map(|artist| fold(&artist.name))
            .collect();
        for hit in &mut tracks {
            hit.text = fold(&format!(
                "{} {} {}",
                hit.track.title,
                hit.track.artist_name.as_deref().unwrap_or_default(),
                hit.track.album_title.as_deref().unwrap_or_default(),
            ));
        }
        let mut indexed = incremental
            .into_iter()
            .flat_map(|(previous, _)| {
                previous
                    .tracks
                    .iter()
                    .filter(|hit| !index_this(&hit.track))
                    .cloned()
            })
            .collect::<Vec<_>>();
        indexed.extend(tracks.into_iter().map(Arc::new));
        Self {
            catalog,
            albums,
            playlists,
            tracks: indexed,
            playlist_positions,
            favorites,
            normalized_albums,
            normalized_artists,
            normalized_playlists,
            membership_checked,
            complete,
        }
    }

    pub(super) fn expired(&self) -> bool {
        self.membership_checked.elapsed() >= MAX_AGE
    }

    pub(super) fn actions(&self) -> (HashSet<u32>, Vec<PlaylistSimple>) {
        (
            self.favorites.clone(),
            self.catalog
                .playlists
                .iter()
                .filter(|playlist| playlist.is_owned)
                .cloned()
                .map(Into::into)
                .collect(),
        )
    }

    pub(super) fn search(
        &self,
        query: &str,
        category: Category,
        page: usize,
    ) -> (SearchResults, HashMap<u32, Locations>, bool) {
        let query = fold(query);
        let terms: Vec<_> = query.split_whitespace().collect();
        let mut results = SearchResults::default();
        let mut locations = HashMap::new();
        let mut more = false;
        if terms.is_empty() {
            return (results, locations, more);
        }
        let matches = |text: &str| terms.iter().all(|term| text.contains(term));
        let skip = page.saturating_mul(PAGE_SIZE);
        if category.includes(Category::Tracks) {
            let matching = self.tracks.iter().filter(|hit| {
                terms.iter().all(|term| {
                    hit.text.contains(term)
                        || hit.playlists.iter().any(|id| {
                            self.playlist_positions
                                .get(id)
                                .and_then(|position| self.normalized_playlists.get(*position))
                                .is_some_and(|text| text.contains(term))
                        })
                })
            });
            for hit in view_page(matching, skip, &mut more) {
                results.tracks.push(hit.track.clone());
                locations.insert(
                    hit.track.id,
                    Locations {
                        playlists: hit
                            .playlists
                            .iter()
                            .filter_map(|id| {
                                let position = self.playlist_positions.get(id)?;
                                self.catalog
                                    .playlists
                                    .get(*position)
                                    .map(|p| (p.id, p.title.clone()))
                            })
                            .collect(),
                        favorite: self.favorites.contains(&hit.track.id),
                    },
                );
            }
        }
        if category.includes(Category::Albums) {
            results.albums = view_page(
                matches_text(&self.catalog.albums, &self.normalized_albums, matches),
                skip,
                &mut more,
            )
            .into_iter()
            .cloned()
            .collect();
        }
        if category.includes(Category::Artists) {
            results.artists = view_page(
                matches_text(&self.catalog.artists, &self.normalized_artists, matches),
                skip,
                &mut more,
            )
            .into_iter()
            .cloned()
            .collect();
        }
        if category.includes(Category::Playlists) {
            results.playlists = view_page(
                matches_text(&self.catalog.playlists, &self.normalized_playlists, matches),
                skip,
                &mut more,
            )
            .into_iter()
            .cloned()
            .collect();
        }
        (results, locations, more)
    }
}

fn matches_text<'a, T>(
    items: &'a [T],
    text: &'a [String],
    matches: impl Fn(&str) -> bool + 'a,
) -> impl Iterator<Item = &'a T> {
    items
        .iter()
        .zip(text)
        .filter(move |(_, text)| matches(text))
        .map(|(item, _)| item)
}

fn view_page<T>(items: impl Iterator<Item = T>, skip: usize, more: &mut bool) -> Vec<T> {
    let mut items = items.skip(skip);
    let page = items.by_ref().take(PAGE_SIZE).collect();
    *more |= items.next().is_some();
    page
}

fn add_track(
    track: &Track,
    playlist: Option<u32>,
    tracks: &mut Vec<IndexedTrack>,
    positions: &mut HashMap<u32, usize>,
) {
    if track.id == 0 {
        return;
    }
    let position = *positions.entry(track.id).or_insert_with(|| {
        let position = tracks.len();
        let mut track = track.clone();
        track.playlist_track_id = None;
        tracks.push(IndexedTrack {
            track,
            playlists: Vec::new(),
            text: String::new(),
        });
        position
    });
    if let Some(hit) = tracks.get_mut(position) {
        if hit.track.artist_name.is_none() {
            hit.track.artist_name.clone_from(&track.artist_name);
            hit.track.artist_id = track.artist_id;
        }
        if hit.track.album_title.is_none() {
            hit.track.album_title.clone_from(&track.album_title);
            hit.track.album_id.clone_from(&track.album_id);
        }
        if let Some(playlist) = playlist
            && hit.playlists.last() != Some(&playlist)
        {
            hit.playlists.push(playlist);
        }
    }
}

fn fold(text: &str) -> String {
    glib::normalize(glib::casefold(text), glib::NormalizeMode::AllCompose).to_string()
}

#[cfg(test)]
pub(super) fn fixture() -> Snapshot {
    use controls_module::models::{Album, Artist, Playlist};

    let shared = Track {
        id: 1,
        title: "Straße 東京".into(),
        artist_name: Some("Björk".into()),
        available: true,
        ..Track::default()
    };
    let other_version = Track {
        id: 2,
        ..shared.clone()
    };
    let playlist_only = Track {
        id: 3,
        title: "Playlist rarity".into(),
        ..Track::default()
    };
    let album_only = Track {
        id: 4,
        title: "Album rarity".into(),
        album_id: Some("saved".into()),
        album_title: Some("L'été".into()),
        ..Track::default()
    };

    let catalog = LibraryCatalog {
        tracks: vec![shared.clone(), other_version],
        albums: vec![Album {
            id: "saved".into(),
            title: "L'été".into(),
            ..Album::default()
        }],
        artists: vec![Artist {
            id: 20,
            name: "Björk".into(),
            ..Artist::default()
        }],
        playlists: vec![
            Playlist {
                id: 30,
                title: "Late Night".into(),
                ..Playlist::default()
            },
            Playlist {
                id: 31,
                title: "Early Morning".into(),
                ..Playlist::default()
            },
        ],
        complete: true,
    };
    Snapshot::new(
        catalog,
        HashMap::from([("saved".to_owned(), Arc::new(vec![album_only]))]),
        HashMap::from([
            (
                30,
                Arc::new(vec![shared.clone(), shared.clone(), playlist_only]),
            ),
            (31, Arc::new(vec![shared])),
        ]),
        Instant::now(),
        None,
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use controls_module::models::Playlist;

    #[test]
    fn library_matches_unicode_terms_and_groups_by_id_without_mutating_sources() {
        let index = fixture();
        assert!(index.complete);
        let (same_names, relation, _) = index.search("STRASSE BJO\u{308}RK 東京", Category::All, 0);
        assert!(same_names.tracks.iter().map(|track| track.id).eq([1, 2]));
        assert!(
            relation
                .get(&1)
                .is_some_and(|item| item.favorite && item.playlists.len() == 2)
        );
        assert_eq!(index.playlists.get(&30).map(|tracks| tracks.len()), Some(3));
        let (by_playlist, _, _) = index.search("late rarity", Category::Tracks, 0);
        assert!(by_playlist.tracks.iter().map(|track| track.id).eq([3]));
        let (by_album, _, _) = index.search("L'ÉTÉ rarity", Category::Tracks, 0);
        assert!(by_album.tracks.iter().map(|track| track.id).eq([4]));
        assert!(
            index
                .search("unowned discography", Category::All, 0)
                .0
                .tracks
                .is_empty()
        );
    }

    #[test]
    fn empty_and_incomplete_snapshots_remain_distinguishable() {
        let known_empty = LibraryCatalog {
            complete: true,
            ..Default::default()
        };
        let empty = Snapshot::new(
            known_empty.clone(),
            HashMap::new(),
            HashMap::new(),
            Instant::now(),
            None,
        );
        assert!(empty.complete);
        assert!(
            empty
                .search("anything", Category::All, 0)
                .0
                .tracks
                .is_empty()
        );
        let index = Snapshot::new(
            LibraryCatalog {
                playlists: vec![Playlist {
                    id: 1,
                    title: "Still searchable".into(),
                    ..Default::default()
                }],
                ..known_empty
            },
            HashMap::new(),
            HashMap::new(),
            Instant::now(),
            None,
        );
        assert!(!index.complete);
        assert_eq!(
            index
                .search("searchable", Category::Playlists, 0)
                .0
                .playlists
                .len(),
            1
        );
    }

    #[test]
    fn playlist_edits_rebuild_only_affected_title_projections() {
        let before = fixture();
        let mut playlists = before.playlists.clone();
        playlists.insert(
            30,
            Arc::new(vec![Track {
                id: 8,
                title: "New entry".into(),
                ..Track::default()
            }]),
        );
        let after = Snapshot::new(
            before.catalog.clone(),
            before.albums.clone(),
            playlists,
            Instant::now(),
            Some((&before, &HashSet::from([30]))),
        );
        assert!(after.complete);
        assert!(
            after
                .search("Playlist rarity", Category::Tracks, 0)
                .0
                .tracks
                .is_empty()
        );
        let (result, _, _) = after.search("late new", Category::Tracks, 0);
        assert_eq!(result.tracks.first().map(|track| track.id), Some(8));
        let (_, locations, _) = after.search("Straße", Category::Tracks, 0);
        assert_eq!(
            locations.get(&1).map(|location| location.playlists.len()),
            Some(1)
        );
        assert!(
            after
                .tracks
                .iter()
                .filter(|hit| hit.track.id == 2)
                .all(|hit| {
                    before
                        .tracks
                        .iter()
                        .any(|previous| Arc::ptr_eq(previous, hit))
                })
        );
    }

    #[test]
    fn large_library_result_pages_remain_bounded() {
        let tracks = (1..=35_000)
            .map(|id| Track {
                id,
                title: format!("Synthetic track {id} 世界"),
                artist_name: Some("Test artist".to_owned()),
                ..Track::default()
            })
            .collect();
        let start = Instant::now();
        let index = Snapshot::new(
            LibraryCatalog {
                tracks,
                complete: true,
                ..Default::default()
            },
            HashMap::new(),
            HashMap::new(),
            Instant::now(),
            None,
        );
        let build_time = start.elapsed();
        let start = Instant::now();
        let (first, _, more) = index.search("artist 世界", Category::Tracks, 0);
        let (second, _, _) = index.search("artist 世界", Category::Tracks, 1);
        assert!(more);
        assert_eq!(first.tracks.len(), PAGE_SIZE);
        assert_eq!(second.tracks.len(), PAGE_SIZE);
        assert_eq!(second.tracks.first().map(|track| track.id), Some(25));
        assert_eq!(index.search("no match", Category::All, 0).0.tracks.len(), 0);
        let searchable_bytes = index
            .tracks
            .iter()
            .map(|track| track.text.capacity())
            .sum::<usize>();
        eprintln!(
            "Library fixture: 35,000 synthetic tracks, index {build_time:?}, three queries {:?}, normalized text {searchable_bytes} bytes",
            start.elapsed()
        );
    }
}
