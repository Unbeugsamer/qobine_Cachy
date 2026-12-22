use std::{hash::Hash, mem::size_of, time::Duration};

use controls_module::models::{Album, AlbumSimple, Artist, ArtistPage, Playlist, Track};
use moka::future::Cache;

const MIB: u64 = 1024 * 1024;
const ALBUM_BUDGET: u64 = 16 * MIB;
const ARTIST_BUDGET: u64 = 16 * MIB;
const PLAYLIST_BUDGET: u64 = 24 * MIB;
const SUGGESTION_BUDGET: u64 = 8 * MIB;
const MAX_ENTRIES: u64 = 1000;

pub(super) struct MetadataCaches {
    pub albums: Cache<(i64, String), Album>,
    pub artists: Cache<u32, ArtistPage>,
    pub playlists: Cache<u32, Playlist>,
    pub suggestions: Cache<(i64, String), Vec<AlbumSimple>>,
}

impl MetadataCaches {
    pub fn new() -> Self {
        let day = Duration::from_hours(24);
        let week = Duration::from_hours(24 * 7);
        Self {
            albums: weighted(ALBUM_BUDGET, week, |(_, id): &(i64, String), album| {
                id.capacity().saturating_add(album_heap(album))
            }),
            artists: weighted(ARTIST_BUDGET, day, |_, artist| artist_page_heap(artist)),
            playlists: weighted(PLAYLIST_BUDGET, day, |_, playlist| playlist_heap(playlist)),
            suggestions: weighted(
                SUGGESTION_BUDGET,
                week,
                |(_, id): &(i64, String), albums: &Vec<AlbumSimple>| {
                    id.capacity()
                        .saturating_add(vec_heap(albums, album_summary_heap))
                },
            ),
        }
    }
}

fn weighted<K, V>(
    budget: u64,
    ttl: Duration,
    heap_bytes: impl Fn(&K, &V) -> usize + Send + Sync + 'static,
) -> Cache<K, V>
where
    K: Hash + Eq + Send + Sync + 'static,
    V: Clone + Send + Sync + 'static,
{
    let minimum = u32::try_from(budget.div_ceil(MAX_ENTRIES)).unwrap_or(u32::MAX);
    Cache::builder()
        .max_capacity(budget)
        .time_to_live(ttl)
        // A newly visited page should be available on Back/Forward even
        // when the cache is full. Repeatedly used pages stay recent.
        .eviction_policy(moka::policy::EvictionPolicy::lru())
        .weigher(move |key, value| {
            // Inline key/value storage plus a small allowance for the cache's
            // indexes. The floor retains the former ceiling on item count.
            let bytes = sum_bytes([heap_bytes(key, value), size_of::<K>(), size_of::<V>(), 128]);
            u32::try_from(bytes).unwrap_or(u32::MAX).max(minimum)
        })
        .build()
}

fn sum_bytes(bytes: impl IntoIterator<Item = usize>) -> usize {
    bytes.into_iter().fold(0, usize::saturating_add)
}

fn optional_string(value: Option<&String>) -> usize {
    value.map_or(0, String::capacity)
}

fn vec_heap<T>(values: &Vec<T>, nested: impl Fn(&T) -> usize) -> usize {
    values.iter().map(nested).fold(
        values.capacity().saturating_mul(size_of::<T>()),
        usize::saturating_add,
    )
}

fn artist_heap(artist: &Artist) -> usize {
    artist
        .name
        .capacity()
        .saturating_add(optional_string(artist.image.as_ref()))
}

fn album_summary_heap(album: &AlbumSimple) -> usize {
    sum_bytes([
        album.id.capacity(),
        album.title.capacity(),
        album.image.capacity(),
        artist_heap(&album.artist),
    ])
}

fn track_heap(track: &Track) -> usize {
    [
        track.image.as_ref(),
        track.image_thumbnail.as_ref(),
        track.artist_name.as_ref(),
        track.album_title.as_ref(),
        track.album_id.as_ref(),
        track.release_date.as_ref(),
        track.performers.as_ref(),
        track.copyright.as_ref(),
    ]
    .into_iter()
    .map(optional_string)
    .fold(track.title.capacity(), usize::saturating_add)
}

fn album_heap(album: &Album) -> usize {
    sum_bytes([
        album.id.capacity(),
        album.title.capacity(),
        artist_heap(&album.artist),
        album.image.capacity(),
        album.image_thumbnail.capacity(),
        optional_string(album.description.as_ref()),
        optional_string(album.label.as_ref()),
        vec_heap(&album.awards, String::capacity),
        vec_heap(&album.tracks, track_heap),
    ])
}

fn artist_page_heap(artist: &ArtistPage) -> usize {
    sum_bytes([
        artist.name.capacity(),
        optional_string(artist.image.as_ref()),
        optional_string(artist.description.as_ref()),
        vec_heap(&artist.top_tracks, track_heap),
        vec_heap(&artist.similar_artists, artist_heap),
        vec_heap(&artist.albums, album_summary_heap),
        vec_heap(&artist.singles, album_summary_heap),
        vec_heap(&artist.live, album_summary_heap),
        vec_heap(&artist.compilations, album_summary_heap),
    ])
}

fn playlist_heap(playlist: &Playlist) -> usize {
    sum_bytes([
        playlist.title.capacity(),
        optional_string(playlist.image.as_ref()),
        playlist.owner.name.capacity(),
        vec_heap(&playlist.tracks, track_heap),
    ])
}

#[cfg(test)]
mod tests;
