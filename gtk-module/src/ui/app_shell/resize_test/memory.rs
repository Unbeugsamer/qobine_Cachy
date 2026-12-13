use std::{
    fs,
    path::Path,
    time::{Duration, Instant},
};

use controls_module::models::PlaylistSimple;
use gtk4::Widget;

use super::*;
use crate::ui::{
    appearance::{set_fixture_colors, set_fixture_layout, set_fixture_material},
    design::{EffectStrength, FROSTED_ID, Motion},
};

mod navigation;
pub(super) use navigation::{check_lifetimes, measure_navigation};

pub(super) fn measure(
    window: &adw::ApplicationWindow,
    appearance: &Appearance,
    shell: &AppShell,
    player: &NowPlayingBar,
    count: u32,
) {
    prepare_images(count.div_ceil(2));
    let apply = |profile, navigation, player_size| {
        set_fixture_layout(appearance, profile, navigation, player_size, true);
        set_fixture_colors(appearance, ColorMode::Dark, EffectStrength::Strong);
        set_fixture_material(appearance, 60, Motion::Normal);
    };
    apply(FROSTED_ID, NavigationMode::Standard, PlayerSize::Standard);
    window.set_default_size(1100, 720);
    window.present();
    pump_for(Duration::from_secs(2));
    sample(window, "startup");

    let tracks = seed_library(shell, count);
    sample(window, "library-built");
    pump_for(Duration::from_secs(10));
    sample(window, "library-settled");
    measure_favorites(window, shell);

    seed_playback(shell, player, tracks);
    player.update_now_playing_button_icon(Status::Playing);
    for pass in 1..=3 {
        for page in [
            "artists",
            "playlists",
            "tracks",
            "queue",
            "discover",
            "albums",
        ] {
            shell.stack.set_visible_child_name(page);
            pump_for(Duration::from_millis(300));
            sample(window, &format!("views-{pass}-{page}"));
        }
    }

    shell.stack.set_visible_child_name("tracks");
    for switch in 1..=24 {
        let profile = if switch % 2 == 0 {
            FROSTED_ID
        } else {
            CLASSIC_ID
        };
        apply(profile, NavigationMode::Standard, PlayerSize::Standard);
        pump_for(Duration::from_millis(300));
        sample(window, &format!("profile-{switch:02}-{profile}"));
    }
    for switch in 1..=12 {
        let (navigation, player_size) = if switch % 2 == 0 {
            (NavigationMode::Standard, PlayerSize::Standard)
        } else {
            (NavigationMode::Compact, PlayerSize::Compact)
        };
        apply(FROSTED_ID, navigation, player_size);
        pump_for(Duration::from_millis(300));
        sample(window, &format!("layout-{switch:02}"));
    }
    WidgetExt::activate_action(window, "win.player-fullscreen", None).unwrap();
    pump_for(Duration::from_secs(2));
    sample(window, "now-playing");
    for second in 0..30 {
        player.update_progress(&Duration::from_secs(second));
        pump_for(Duration::from_secs(1));
    }
    sample(window, "now-playing-progress-30s");
    crate::ui::now_playing_bar::close_fixture_view(player);
    pump_for(Duration::from_secs(5));
    sample(window, "idle-5s");
    pump_for(Duration::from_secs(25));
    sample(window, "idle-30s");
    shell.favorite_tracks_page.load(Vec::new(), &[]);
    shell.albums_page.borrow_mut().load(Vec::new());
    shell.artists_page.borrow_mut().load(Vec::new());
    shell.playlists_page.borrow_mut().load(Vec::new());
    shell.tracklist_updated(&Tracklist::default());
    player.update(&Tracklist::default());
    pump_for(Duration::from_secs(5));
    sample(window, "cleared-5s");
    window.close();
}

fn measure_favorites(window: &adw::ApplicationWindow, shell: &AppShell) {
    use crate::ui::grid_page::FavoriteSort;

    shell.stack.set_visible_child_name("tracks");
    let page = shell.favorite_tracks_page.widget();
    let scroll = page
        .first_child()
        .and_downcast::<gtk4::ScrolledWindow>()
        .unwrap();
    let ready = || {
        let start = Instant::now();
        loop {
            let mut work = vec![scroll.clone().upcast::<Widget>()];
            while let Some(widget) = work.pop() {
                if widget.is_mapped()
                    && let Some(picture) = widget.downcast_ref::<gtk4::Picture>()
                    && picture.paintable().is_some()
                    && picture.compute_bounds(&scroll).is_some_and(|bounds| {
                        bounds.y() >= 0.0 && bounds.y() < scroll.height() as f32
                    })
                {
                    return Some(start.elapsed().as_millis());
                }
                let mut child = widget.first_child();
                while let Some(current) = child {
                    child = current.next_sibling();
                    work.push(current);
                }
            }
            if start.elapsed() >= Duration::from_secs(3) {
                return None;
            }
            pump_for(Duration::from_millis(5));
        }
    };
    let cold = ready();
    let adjustment = scroll.vadjustment();
    let clock = window.frame_clock().unwrap();
    let frames = Rc::new(RefCell::new(Vec::new()));
    let listener = clock.connect_after_paint({
        let frames = frames.clone();
        move |clock| frames.borrow_mut().push(clock.frame_time())
    });
    for step in (0..=90).chain((0..90).rev()) {
        let end = adjustment.upper() - adjustment.page_size();
        adjustment.set_value((f64::from(step) / 90.0) * end.max(0.0));
        pump_for(Duration::from_millis(12));
    }
    clock.disconnect(listener);
    let warm = ready();
    let mut intervals: Vec<_> = frames
        .borrow()
        .windows(2)
        .map(|pair| pair[1] - pair[0])
        .collect();
    intervals.sort_unstable();
    let percentile = |p| {
        intervals
            .get(intervals.len() * p / 100)
            .copied()
            .unwrap_or(0)
    };
    eprintln!(
        "FAVORITES,scroll,{},{},{},{},{},{},cold-ms={cold:?},warm-ms={warm:?}",
        intervals.len(),
        percentile(50),
        percentile(95),
        intervals.last().copied().unwrap_or(0),
        intervals.iter().filter(|&&us| us >= 17_000).count(),
        intervals.iter().filter(|&&us| us >= 8_500).count(),
    );
    let actions: [(&str, &dyn Fn()); 3] = [
        ("filter", &|| {
            shell.favorite_tracks_page.filter("Archiv 0000")
        }),
        ("unfilter", &|| shell.favorite_tracks_page.filter("")),
        ("sort", &|| {
            shell
                .favorite_tracks_page
                .set_sort(FavoriteSort::Alphabetical)
        }),
    ];
    for (stage, action) in actions {
        let start = Instant::now();
        action();
        pump_for(Duration::ZERO);
        eprintln!("FAVORITES,{stage},{}", start.elapsed().as_micros());
    }
    sample(window, "favorites-scrolled");
}

fn seed_library(shell: &AppShell, count: u32) -> Vec<Track> {
    let playlists: Vec<_> = (0..60)
        .map(|id| PlaylistSimple {
            id,
            title: format!("Synthetische Sammlung {id:02}"),
            image: Some(url(id % count.div_ceil(2))),
            is_owned: true,
            ..PlaylistSimple::default()
        })
        .collect();
    shell.waiting_label.set_visible(false);
    shell.albums_page.borrow_mut().load(
        (0..count.div_ceil(2))
            .map(|id| AlbumSimple {
                id: id.to_string(),
                title: format!("Archiv {id:04}"),
                artist: Artist {
                    id: id / 5,
                    name: format!("Ensemble {}", id / 5),
                    ..Artist::default()
                },
                image: url(id),
                ..AlbumSimple::default()
            })
            .collect(),
    );
    shell.artists_page.borrow_mut().load(
        (0..count.div_ceil(10))
            .map(|id| Artist {
                id,
                name: format!("Ensemble {id}"),
                image: Some(url(id)),
                ..Artist::default()
            })
            .collect(),
    );
    shell.playlists_page.borrow_mut().load(playlists.clone());
    let tracks: Vec<_> = (0..count)
        .map(|id| Track {
            id,
            title: format!("Aufnahme {id:04}"),
            artist_name: Some(format!("Ensemble {}", id / 25)),
            album_title: Some(format!("Archiv {:04}", id / 5)),
            image: Some(url(id / 5)),
            duration_seconds: 240,
            available: true,
            ..Track::default()
        })
        .collect();
    shell.favorite_tracks_page.load(tracks.clone(), &playlists);
    tracks
}

fn seed_playback(shell: &AppShell, player: &NowPlayingBar, tracks: Vec<Track>) {
    let mut queue = Tracklist::default();
    for track in tracks.into_iter().take(24) {
        queue.push_track(track);
    }
    queue.skip_to_track(0);
    shell.tracklist_updated(&queue);
    player.update(&queue);
}

fn url(id: u32) -> String {
    format!("https://artwork-fixture.invalid/cover/{id}.png")
}

fn prepare_images(count: u32) {
    let cache_home = std::env::var_os("XDG_CACHE_HOME").expect("Use an isolated XDG_CACHE_HOME");
    let cache = Path::new(&cache_home)
        .join(crate::PROFILE_NAME)
        .join("artwork-v1");
    assert_eq!(Path::new(&cache_home), glib::user_cache_dir());
    fs::create_dir_all(cache.parent().unwrap()).unwrap();
    fs::create_dir(&cache).expect("The synthetic cache must start empty");
    let source = cache.join("synthetic-fixture.png");
    image::RgbImage::from_fn(600, 600, |x, y| {
        if (x + y) % 120 < 60 {
            image::Rgb([251, 125, 22])
        } else {
            image::Rgb([33, 75, 120])
        }
    })
    .save(&source)
    .unwrap();
    for id in 0..count {
        let key = glib::compute_checksum_for_data(glib::ChecksumType::Sha256, url(id).as_bytes())
            .unwrap();
        fs::hard_link(&source, cache.join(key.as_str())).unwrap();
    }
}

fn sample(window: &adw::ApplicationWindow, stage: &str) {
    let metrics = fs::read_to_string("/proc/self/smaps_rollup").unwrap();
    let value = |field: &str| {
        metrics
            .lines()
            .find_map(|line| line.strip_prefix(field))
            .unwrap()
            .split_ascii_whitespace()
            .next()
            .unwrap()
            .parse::<u64>()
            .unwrap()
    };
    let mut rows = 0;
    let mut menus = 0;
    let mut textures = HashMap::new();
    let mut work = vec![window.clone().upcast::<Widget>()];
    while let Some(widget) = work.pop() {
        rows += usize::from(widget.has_css_class("media-track-row"));
        menus += usize::from(widget.is::<gtk4::PopoverMenu>());
        if let Some(texture) = widget
            .downcast_ref::<gtk4::Picture>()
            .and_then(gtk4::Picture::paintable)
            .and_downcast::<gdk::Texture>()
        {
            textures.insert(
                texture.as_ptr(),
                u64::try_from(texture.width()).unwrap()
                    * u64::try_from(texture.height()).unwrap()
                    * 4,
            );
        }
        let mut child = widget.first_child();
        while let Some(current) = child {
            child = current.next_sibling();
            work.push(current);
        }
    }
    eprintln!(
        "MEMORY,{stage},{},{},{},{},{rows},{menus},{},{}",
        value("Rss:"),
        value("Pss:"),
        value("Anonymous:"),
        value("Private_Dirty:"),
        textures.len(),
        textures.values().sum::<u64>()
    );
}
