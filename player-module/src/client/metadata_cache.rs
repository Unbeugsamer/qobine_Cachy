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
    pub albums: Cache<String, Album>,
    pub artists: Cache<u32, ArtistPage>,
    pub playlists: Cache<u32, Playlist>,
    pub suggestions: Cache<String, Vec<AlbumSimple>>,
}

impl MetadataCaches {
    pub fn new() -> Self {
        Self {
            albums: weighted(ALBUM_BUDGET, 7, |id: &String, album| {
                id.capacity() + album_heap(album)
            }),
            artists: weighted(ARTIST_BUDGET, 1, |_, artist| artist_page_heap(artist)),
            playlists: weighted(PLAYLIST_BUDGET, 1, |_, playlist| playlist_heap(playlist)),
            suggestions: weighted(
                SUGGESTION_BUDGET,
                7,
                |id: &String, albums: &Vec<AlbumSimple>| {
                    id.capacity() + vec_heap(albums, album_summary_heap)
                },
            ),
        }
    }
}

fn weighted<K, V>(
    budget: u64,
    ttl_days: u64,
    heap_bytes: impl Fn(&K, &V) -> usize + Send + Sync + 'static,
) -> Cache<K, V>
where
    K: Hash + Eq + Send + Sync + 'static,
    V: Clone + Send + Sync + 'static,
{
    let minimum = u32::try_from(budget.div_ceil(MAX_ENTRIES)).unwrap_or(u32::MAX);
    Cache::builder()
        .max_capacity(budget)
        .time_to_live(Duration::from_hours(ttl_days * 24))
        // A newly visited page should be available on Back/Forward even
        // when the cache is full. Repeatedly used pages stay recent.
        .eviction_policy(moka::policy::EvictionPolicy::lru())
        .weigher(move |key, value| {
            // Inline key/value storage plus a small allowance for the cache's
            // indexes. The floor retains the former ceiling on item count.
            let bytes =
                heap_bytes(key, value).saturating_add(size_of::<K>() + size_of::<V>() + 128);
            u32::try_from(bytes).unwrap_or(u32::MAX).max(minimum)
        })
        .build()
}

fn optional_string(value: &Option<String>) -> usize {
    value.as_ref().map_or(0, String::capacity)
}

fn vec_heap<T>(values: &Vec<T>, nested: impl Fn(&T) -> usize) -> usize {
    values.capacity() * size_of::<T>() + values.iter().map(nested).sum::<usize>()
}

fn artist_heap(artist: &Artist) -> usize {
    artist.name.capacity() + optional_string(&artist.image)
}

fn album_summary_heap(album: &AlbumSimple) -> usize {
    album.id.capacity()
        + album.title.capacity()
        + album.image.capacity()
        + artist_heap(&album.artist)
}

fn track_heap(track: &Track) -> usize {
    track.title.capacity()
        + [
            &track.image,
            &track.image_thumbnail,
            &track.artist_name,
            &track.album_title,
            &track.album_id,
            &track.release_date,
            &track.performers,
            &track.copyright,
        ]
        .into_iter()
        .map(optional_string)
        .sum::<usize>()
}

fn album_heap(album: &Album) -> usize {
    album.id.capacity()
        + album.title.capacity()
        + artist_heap(&album.artist)
        + album.image.capacity()
        + album.image_thumbnail.capacity()
        + optional_string(&album.description)
        + optional_string(&album.label)
        + vec_heap(&album.awards, String::capacity)
        + vec_heap(&album.tracks, track_heap)
}

fn artist_page_heap(artist: &ArtistPage) -> usize {
    artist.name.capacity()
        + optional_string(&artist.image)
        + optional_string(&artist.description)
        + vec_heap(&artist.top_tracks, track_heap)
        + vec_heap(&artist.similar_artists, artist_heap)
        + [
            &artist.albums,
            &artist.singles,
            &artist.live,
            &artist.compilations,
        ]
        .into_iter()
        .map(|albums| vec_heap(albums, album_summary_heap))
        .sum::<usize>()
}

fn playlist_heap(playlist: &Playlist) -> usize {
    playlist.title.capacity()
        + optional_string(&playlist.image)
        + playlist.owner.name.capacity()
        + vec_heap(&playlist.tracks, track_heap)
}

#[cfg(test)]
mod tests;
