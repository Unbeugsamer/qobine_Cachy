use std::{fmt, time::Instant};

use super::*;

fn track(id: u32) -> Track {
    let image =
        format!("https://artwork-fixture.invalid/library/example-edition/cover-{id:08}-600.png");
    Track {
        id,
        title: format!("Synthetische Aufnahme {id:08} aus dem Archiv"),
        image: Some(image.clone()),
        image_thumbnail: Some(image),
        artist_name: Some(format!("Synthetisches Ensemble {id:08}")),
        album_title: Some(format!("Synthetisches Archiv {id:08} – Sammlung")),
        album_id: Some(format!("{id:013}")),
        release_date: Some("2025-11-20".into()),
        performers: Some("Ensemble, Sample Artist – piano and vocals".into()),
        copyright: Some("Artwork and music represented by synthetic fixtures only".into()),
        available: true,
        ..Track::default()
    }
}

fn tracks(id: u32, length: u32) -> Vec<Track> {
    (0..length).map(|offset| track(id * 500 + offset)).collect()
}

fn playlist(id: u32, length: u32) -> Playlist {
    Playlist {
        id,
        title: format!("Synthetische Playlist {id:08}"),
        tracks_count: length as usize,
        tracks: tracks(id, length),
        ..Playlist::default()
    }
}

#[tokio::test]
async fn metadata_cache_bounds_large_playlists_and_supports_invalidation() {
    let cache = MetadataCaches::new().playlists;
    let small = playlist(0, 5);
    let large = playlist(1, 500);
    assert!(playlist_heap(&large) > 50 * playlist_heap(&small));
    cache.insert(0, small).await;
    cache.run_pending_tasks().await;
    for id in 0..8 {
        assert!(cache.get(&0).await.is_some());
        cache.insert(id + 1, playlist(id + 1, 500)).await;
        cache.run_pending_tasks().await;
    }
    let initial_weight = cache.weighted_size();
    for id in 9..160 {
        if id % 8 == 0 {
            assert!(cache.get(&0).await.is_some());
        }
        cache.insert(id, playlist(id, 500)).await;
        cache.run_pending_tasks().await;
    }
    assert!(cache.weighted_size() > initial_weight);
    assert!(cache.weighted_size() <= PLAYLIST_BUDGET);
    assert!(cache.entry_count() < 160);
    assert!(cache.get(&0).await.is_some());
    assert!(cache.get(&159).await.is_some());
    cache.invalidate(&0).await;
    assert!(cache.get(&0).await.is_none());
}

#[tokio::test]
async fn metadata_cache_preserves_the_ceiling_for_small_entries() {
    let cache = MetadataCaches::new().suggestions;
    for id in 0..1100 {
        cache.insert((17, id.to_string()), Vec::new()).await;
    }
    cache.run_pending_tasks().await;
    assert!(cache.entry_count() > 900);
    assert!(cache.entry_count() <= MAX_ENTRIES);
    assert!(cache.weighted_size() <= SUGGESTION_BUDGET);
    let sample_key = (17, "favorite-album".to_owned());
    assert!(cache.get(&sample_key).await.is_none());
    cache.insert(sample_key.clone(), suggested(1)).await;
    assert!(cache.get(&sample_key).await.is_some());
    assert!(cache.get(&(28, sample_key.1)).await.is_none());
}

fn album_summary(id: u32) -> AlbumSimple {
    AlbumSimple {
        id: format!("{id:013}"),
        title: format!("Synthetisches Archiv {id:08} – Sammlung"),
        image: format!(
            "https://artwork-fixture.invalid/library/example-edition/cover-{id:08}-600.png"
        ),
        artist: Artist {
            name: format!("Synthetisches Ensemble {id:08}"),
            ..Artist::default()
        },
        ..AlbumSimple::default()
    }
}

fn album(id: u32) -> Album {
    let summary = album_summary(id);
    Album {
        id: summary.id,
        title: summary.title,
        artist: summary.artist,
        image_thumbnail: summary.image.clone(),
        image: summary.image,
        tracks: tracks(id, if id % 20 == 0 { 180 } else { 14 }),
        description: Some("An abstract synthetic music catalog description. ".repeat(9)),
        ..Album::default()
    }
}

fn artist(id: u32) -> ArtistPage {
    let releases = |count| {
        (0..count)
            .map(|offset| album_summary(id * 500 + offset))
            .collect()
    };
    ArtistPage {
        id,
        name: format!("Synthetic artist {id:08}"),
        top_tracks: tracks(id, 10),
        albums: releases(if id % 20 == 0 { 100 } else { 15 }),
        singles: releases(22),
        live: releases(6),
        compilations: releases(4),
        ..ArtistPage::default()
    }
}

fn suggested(id: u32) -> Vec<AlbumSimple> {
    (0..24)
        .map(|offset| album_summary(id * 500 + offset))
        .collect()
}

fn original<K, V>(ttl_days: u64) -> Cache<K, V>
where
    K: Hash + Eq + Send + Sync + 'static,
    V: Clone + Send + Sync + 'static,
{
    Cache::builder()
        .max_capacity(MAX_ENTRIES)
        .time_to_live(Duration::from_hours(ttl_days * 24))
        .build()
}

fn stats<K, V>(cache: &Cache<K, V>) -> impl fmt::Display
where
    K: Hash + Eq + Send + Sync + 'static,
    V: Clone + Send + Sync + 'static,
{
    format!("{}:{}", cache.entry_count(), cache.weighted_size())
}

fn sample(caches: &MetadataCaches, label: &str) {
    let rollup = std::fs::read_to_string("/proc/self/smaps_rollup").unwrap_or_default();
    let get = |field| {
        rollup
            .lines()
            .find_map(|line| line.strip_prefix(field))
            .unwrap_or_default()
            .split_ascii_whitespace()
            .next()
            .unwrap_or("-")
    };
    eprintln!(
        "CATALOG,{label},{},{},{},{},{},{},{}",
        get("Pss:"),
        get("Anonymous:"),
        get("Private_Dirty:"),
        stats(&caches.albums),
        stats(&caches.artists),
        stats(&caches.playlists),
        stats(&caches.suggestions)
    );
}

#[cfg(target_os = "linux")]
#[tokio::test]
#[ignore = "opt-in synthetic metadata cache measurement"]
async fn catalog_cache_measurement() {
    let caches = if std::env::var_os("QOBINE_CATALOG_LEGACY").is_some() {
        MetadataCaches {
            albums: original(7),
            artists: original(1),
            playlists: original(1),
            suggestions: original(7),
        }
    } else {
        MetadataCaches::new()
    };

    let lengths = [20, 72, 120, 500, 60, 36, 76, 80];
    for length in [20, 120, 500] {
        eprintln!(
            "CATALOG,playlist-bytes,{length},{}",
            size_of::<Playlist>() + playlist_heap(&playlist(0, length))
        );
    }
    for id in [0, 1] {
        eprintln!(
            "CATALOG,model-bytes,{id},{},{},{}",
            size_of::<Album>() + album_heap(&album(id)),
            size_of::<ArtistPage>() + artist_page_heap(&artist(id)),
            size_of::<Vec<AlbumSimple>>() + vec_heap(&suggested(id), album_summary_heap),
        );
    }

    sample(&caches, "empty");
    let start = Instant::now();
    for id in 0..1200 {
        let key = id.to_string();
        // The client looks up the key before it inserts a fetched response.
        assert!(caches.albums.get(&(17, key.clone())).await.is_none());
        assert!(caches.artists.get(&id).await.is_none());
        assert!(caches.playlists.get(&id).await.is_none());
        assert!(caches.suggestions.get(&(17, key.clone())).await.is_none());
        caches.albums.insert((17, key.clone()), album(id)).await;
        caches.artists.insert(id, artist(id)).await;
        caches
            .playlists
            .insert(id, playlist(id, lengths[id as usize % lengths.len()]))
            .await;
        caches.suggestions.insert((17, key), suggested(id)).await;
        for hot in 0..id.min(12) {
            let key = hot.to_string();
            std::hint::black_box(caches.albums.get(&(17, key.clone())).await);
            std::hint::black_box(caches.artists.get(&hot).await);
            std::hint::black_box(caches.playlists.get(&hot).await);
            std::hint::black_box(caches.suggestions.get(&(17, key.clone())).await);
        }
        if matches!(id, 199 | 599 | 1199) {
            caches.albums.run_pending_tasks().await;
            caches.artists.run_pending_tasks().await;
            caches.playlists.run_pending_tasks().await;
            caches.suggestions.run_pending_tasks().await;
            sample(&caches, &(id + 1).to_string());
        }
    }
    eprintln!("CATALOG,admission-ms,{}", start.elapsed().as_millis());
    for (name, ids) in [
        ("hot", 0..12),
        ("recent", 1150..1200),
        ("earlier", 600..650),
    ] {
        let start = Instant::now();
        let mut hits = [0; 4];
        for id in ids {
            let key = id.to_string();
            hits[0] += usize::from(caches.albums.get(&(17, key.clone())).await.is_some());
            hits[1] += usize::from(caches.artists.get(&id).await.is_some());
            hits[2] += usize::from(caches.playlists.get(&id).await.is_some());
            hits[3] += usize::from(caches.suggestions.get(&(17, key.clone())).await.is_some());
        }
        eprintln!(
            "CATALOG,hits,{name},{hits:?},microseconds={}",
            start.elapsed().as_micros()
        );
    }
    tokio::time::sleep(Duration::from_secs(5)).await;
    sample(&caches, "idle-5s");
}

#[tokio::test]
async fn album_cache_keeps_same_catalog_id_separate_by_account() {
    let cache = MetadataCaches::new().albums;
    cache.insert((17, "shared".into()), album(17)).await;
    cache.insert((28, "shared".into()), album(28)).await;
    assert_eq!(
        cache.get(&(17, "shared".into())).await.unwrap().id,
        album(17).id
    );
    assert_eq!(
        cache.get(&(28, "shared".into())).await.unwrap().id,
        album(28).id
    );
    assert!(cache.get(&(29, "shared".into())).await.is_none());
}
