use std::path::Path;

use controls_module::models::Track;

use super::{rendered::*, *};
use crate::ui::{
    DetailPage,
    album_detail_page::AlbumDetailPage,
    appearance::{set_fixture_colors, set_fixture_layout},
    artist_detail_page::ArtistDetailPage,
    design::{EffectStrength, FROSTED_ID},
    playlist_detail_page::PlaylistDetailPage,
};

pub(super) fn exercise(
    window: &adw::ApplicationWindow,
    navigation: &adw::NavigationView,
    appearance: &Appearance,
    shell: &AppShell,
    player: &NowPlayingBar,
) {
    let output = std::env::var_os("QOBINE_UI_SCREENSHOTS");
    let save = |name: &str| {
        if let Some(output) = &output {
            pump_for(Duration::from_millis(100));
            save_window_capture(window, &Path::new(output).join(format!("{name}.png")));
        }
    };
    resize_fixture(window, 1120, 710);
    let fixture_albums = fixture_albums();
    shell.albums_page.borrow_mut().load(fixture_albums.clone());
    shell.favorite_tracks_page.load(fixture_tracks(), &[]);

    let mut tracks = Tracklist::default();
    for (index, track) in fixture_tracks().into_iter().enumerate() {
        tracks.push_track(Track {
            title: if index == 0 {
                "Blue Horizon".into()
            } else {
                track.title
            },
            artist_name: Some("Northern Lights".into()),
            album_title: Some("North Sea Tapes".into()),
            duration_seconds: 238,
            bit_depth: Some(24),
            sampling_rate: Some(48.0),
            ..track
        });
    }
    tracks.skip_to_track(0);
    player.update(&tracks);
    shell.tracklist_updated(&tracks);
    player.update_progress(&Duration::from_secs(102));
    let fixture_cover = fixture_art(2);
    set_fixture_cover(player, &fixture_cover);
    player.update_progress(&Duration::from_secs(102));

    set_fixture_layout(
        appearance,
        CLASSIC_ID,
        NavigationMode::Compact,
        PlayerSize::Compact,
        false,
    );
    set_fixture_colors(appearance, ColorMode::Dark, EffectStrength::Off);
    shell.stack.set_visible_child_name("albums");
    pump_for(Duration::from_millis(100));
    visible_album_columns(window);
    save("classic-albums-comparison");

    set_fixture_layout(
        appearance,
        FROSTED_ID,
        NavigationMode::Compact,
        PlayerSize::Compact,
        false,
    );
    set_fixture_colors(appearance, ColorMode::Dark, EffectStrength::Subtle);
    pump_for(Duration::from_millis(100));
    assert!(window.has_css_class("frosted-style"));
    assert!(window.has_css_class("design-effects-subtle"));
    assert!(visible_album_columns(window) >= 4);
    check_steady_transport(player, &tracks, window, FROSTED_ID, PlayerSize::Compact);
    set_fixture_cover(player, &fixture_cover);
    player.update_progress(&Duration::from_secs(102));
    save("frosted-albums-dark-subtle");
    check_collection_views(window, shell, &fixture_albums, &|view| {
        save(&view.replace("classic-", "frosted-"));
    });

    set_fixture_layout(
        appearance,
        FROSTED_ID,
        NavigationMode::Standard,
        PlayerSize::Standard,
        false,
    );
    set_fixture_colors(appearance, ColorMode::Light, EffectStrength::Off);
    shell.stack.set_visible_child_name("tracks");
    wait_for("floating library layout is allocated", || {
        is_mapped_in(&shell.filter_entry, window)
    });
    pump_for(Duration::from_millis(150));
    check_steady_transport(player, &tracks, window, FROSTED_ID, PlayerSize::Standard);
    set_fixture_cover(player, &fixture_cover);
    player.update_progress(&Duration::from_secs(102));
    save("frosted-favorites-light-off");
    shell.stack.set_visible_child_name("queue");
    wait_for("queue renders in Frosted", || {
        shell.queue_page.rendered_rows() == 8
    });
    save("frosted-queue-light-off");

    set_fixture_colors(appearance, ColorMode::Dark, EffectStrength::Strong);
    detail_views(window, navigation, shell, &tracks, &save);

    let root_switches = Rc::new(Cell::new(0_u32));
    for widget in [
        shell.sidebar.upcast_ref::<gtk4::Widget>(),
        shell.header_search.upcast_ref(),
    ] {
        let changes = root_switches.clone();
        widget.connect_root_notify(move |_| changes.set(changes.get().saturating_add(1)));
    }
    shell.stack.set_visible_child_name("albums");
    settle_narrow_resize(window, player.widget(), 340);
    assert!(shell.header_search.is_mapped());
    assert_mapped_in(&shell.header_search, window);
    assert_mapped_in(&shell.filter_entry, window);
    assert_mapped_in(&player.revealer, window);
    assert_eq!(root_switches.get(), 0);
    assert!(!shell.root.is_collapsed());
    check_steady_transport(player, &tracks, window, FROSTED_ID, PlayerSize::Standard);
    set_fixture_cover(player, &fixture_cover);
    player.update_progress(&Duration::from_secs(102));
    save("frosted-albums-minimum-standard");

    assert!(WidgetExt::activate_action(window, "win.catalog-search", None).is_ok());
    shell.search_page.set_query("Horizon");
    shell
        .search_page
        .fixture_results(controls_module::models::SearchResults {
            tracks: fixture_tracks(),
            ..Default::default()
        });
    wait_for("Frosted search fits at minimum", || {
        is_mapped_in(shell.search_page.search_entry(), window)
    });
    pump_for(Duration::from_millis(350));
    save("frosted-search-minimum");
    navigation.pop();
    wait_for("return from search", || shell.header_search.is_mapped());
    set_fixture_layout(
        appearance,
        FROSTED_ID,
        NavigationMode::Compact,
        PlayerSize::Compact,
        false,
    );
    set_fixture_colors(appearance, ColorMode::Amoled, EffectStrength::Off);
    pump_for(Duration::from_millis(150));
    check_steady_transport(player, &tracks, window, FROSTED_ID, PlayerSize::Compact);
    set_fixture_cover(player, &fixture_cover);
    player.update_progress(&Duration::from_secs(102));
    save("frosted-albums-minimum-compact");
    resize_fixture(window, 1120, 710);
    set_fixture_colors(appearance, ColorMode::Dark, EffectStrength::Strong);

    assert!(WidgetExt::activate_action(window, "win.player-fullscreen", None).is_ok());
    wait_for("Frosted Now Playing enters fullscreen", || {
        window.is_fullscreen()
    });
    let layer = descendants(window.upcast_ref())
        .into_iter()
        .find(|widget| widget.has_css_class("now-playing-artwork-blur"))
        .and_downcast::<gtk4::Picture>()
        .unwrap();
    wait_for("cached blur available", || layer.paintable().is_some());
    let first = layer.paintable();
    player.update_progress(&Duration::from_secs(103));
    pump_for(Duration::from_millis(100));
    assert_eq!(layer.paintable(), first);
    for index in 0..5 {
        set_fixture_cover(player, &fixture_art(index));
    }
    assert_ne!(layer.paintable(), first);
    save("frosted-now-playing-dark-strong");
    set_fixture_colors(appearance, ColorMode::Amoled, EffectStrength::Off);
    assert!(layer.paintable().is_none());
    save("frosted-now-playing-amoled-off");
    set_fixture_colors(appearance, ColorMode::Amoled, EffectStrength::Strong);
    assert!(layer.paintable().is_some());
    save("frosted-now-playing-amoled-strong");
    assert!(WidgetExt::activate_action(window, "win.leave-player-fullscreen", None).is_ok());
    wait_for("return to the library", || {
        !window.is_fullscreen() && shell.header_search.is_mapped()
    });

    if std::env::var_os("QOBINE_FROSTED_BENCH").is_some() {
        benchmark(window, appearance, shell, player, &fixture_albums);
    }
}

fn detail_views(
    window: &adw::ApplicationWindow,
    navigation: &adw::NavigationView,
    shell: &AppShell,
    tracks: &Tracklist,
    save: &impl Fn(&str),
) {
    let controls = Controls::new();
    let (events_tx, _events_rx) = mpsc::unbounded_channel();
    let (_state, playback) = tokio::sync::watch::channel(tracks.clone());
    let album = AlbumDetailPage::new(
        "fixture".into(),
        controls.clone(),
        shell.client.clone(),
        playback.clone(),
        events_tx.clone(),
        Rc::new(|_| {}),
        Rc::new(|_| {}),
    );
    let playlist = PlaylistDetailPage::new(
        71,
        controls.clone(),
        shell.client.clone(),
        playback.clone(),
        events_tx.clone(),
    );
    let artist = ArtistDetailPage::new(
        22,
        controls.clone(),
        shell.client.clone(),
        playback,
        Rc::new(|_| {}),
        Rc::new(|_| {}),
        events_tx.clone(),
    );
    album.fixture_render(fixture_art_sized(0, 180, 180).upcast_ref());
    playlist.fixture_render(fixture_art_sized(3, 180, 180).upcast_ref());
    artist.fixture_render(fixture_art_sized(4, 180, 180).upcast_ref());
    for (name, collection, page) in [
        ("album", "albums", album.page()),
        ("playlist", "playlists", playlist.page()),
        ("artist", "artists", artist.page()),
    ] {
        shell.stack.set_visible_child_name(collection);
        let shown = Rc::new(Cell::new(false));
        let handler = page.connect_shown({
            let shown = shown.clone();
            move |_| shown.set(true)
        });
        navigation.push(page);
        wait_for("detail navigation animates in", || shown.get());
        page.disconnect(handler);
        let widgets = descendants(page.upcast_ref());
        let hero = widgets
            .iter()
            .find(|widget| widget.has_css_class("design-detail-hero"))
            .unwrap();
        wait_for("detail header is fully allocated", || {
            is_mapped_in(hero, window)
        });
        let metadata = widgets
            .iter()
            .find(|widget| widget.has_css_class("design-detail-metadata"))
            .unwrap();
        let cover = widgets
            .iter()
            .find(|widget| widget.has_css_class("design-detail-cover"))
            .unwrap();
        for component in [metadata, cover] {
            let bounds = component.compute_bounds(hero).unwrap();
            assert!(
                bounds.y() >= 0.0
                    && bounds.y() + bounds.height()
                        <= num_traits::cast::<_, f32>(hero.height()).unwrap()
            );
        }
        assert!(hero.has_css_class("has-detail-tint"));
        let search = widgets
            .iter()
            .find_map(|widget| widget.downcast_ref::<gtk4::SearchEntry>().cloned())
            .unwrap();
        assert_mapped_in(&search, window);
        let list = widgets
            .into_iter()
            .find(|widget| widget.is::<gtk4::ListBox>())
            .and_downcast::<gtk4::ListBox>()
            .unwrap();
        for (index, mut track) in fixture_tracks().into_iter().take(6).enumerate() {
            track.number = u32::try_from(index + 1).unwrap();
            list.append(&crate::ui::build_track_row(
                &track,
                false,
                true,
                false,
                controls.clone(),
                shell.client.clone(),
                events_tx.clone(),
                &Default::default(),
                &Default::default(),
            ));
        }
        save(&format!("frosted-{name}-detail"));
        if name == "playlist" {
            resize_fixture(window, 650, 510);
            let action = descendants(page.upcast_ref())
                .into_iter()
                .filter_map(|widget| widget.downcast::<gtk4::Button>().ok())
                .find(|button| button.label().as_deref() == Some("Shuffle Play"))
                .unwrap();
            assert_mapped_in(&action, window);
            assert_mapped_in(&search, window);
            save("frosted-playlist-minimum");
            resize_fixture(window, 1120, 710);
        }
        if name == "album" {
            search.set_text("Blue Horizon");
            wait_for("search opens from the detail toolbar", || {
                navigation
                    .visible_page()
                    .and_then(|page| page.tag())
                    .as_deref()
                    == Some("search")
            });
            assert_eq!(shell.search_page.query(), "Blue Horizon");
            navigation.pop();
            wait_for("search returns to the album", || {
                navigation.visible_page().as_ref() == Some(page)
            });
            pump_for(Duration::from_millis(350));
        }
        navigation.pop();
        wait_for("return from detail", || shell.header_search.is_mapped());
        pump_for(Duration::from_millis(350));
    }
}

fn benchmark(
    window: &adw::ApplicationWindow,
    appearance: &Appearance,
    shell: &AppShell,
    player: &NowPlayingBar,
    albums: &[AlbumSimple],
) {
    shell.stack.set_visible_child_name("albums");
    shell
        .albums_page
        .borrow_mut()
        .load(albums.iter().cycle().take(1200).cloned().collect());
    resize_fixture(window, 1040, 680);
    for (id, effect) in [
        (CLASSIC_ID, EffectStrength::Off),
        (FROSTED_ID, EffectStrength::Off),
        (FROSTED_ID, EffectStrength::Subtle),
        (FROSTED_ID, EffectStrength::Strong),
    ] {
        let start = Instant::now();
        set_fixture_layout(
            appearance,
            id,
            NavigationMode::Standard,
            PlayerSize::Standard,
            false,
        );
        set_fixture_colors(appearance, ColorMode::Dark, effect);
        let applied = start.elapsed();
        pump_for(Duration::from_millis(250));
        let cpu = cpu_ticks("/proc/self/stat");
        let benchmark = Instant::now();
        let scroll = shell.albums_page.borrow().widget().vadjustment();
        for index in 0..24 {
            scroll.set_value(scroll.upper() * f64::from(index) / 24.0);
            window.set_default_size(850 + index % 6 * 30, 620 + index % 4 * 25);
            set_fixture_cover(player, &fixture_art(index.try_into().unwrap()));
            pump_for(Duration::from_millis(38));
        }
        let worked = cpu_ticks("/proc/self/stat");
        let elapsed = benchmark.elapsed();
        for second in 0..8 {
            player.update_progress(&Duration::from_secs(102 + second));
            pump_for(Duration::from_secs(1));
        }
        let resting = cpu_ticks("/proc/self/stat");
        let frame = window.frame_clock().map(|clock| clock.frame_counter());
        pump_for(Duration::from_secs(2));
        let idle = cpu_ticks("/proc/self/stat");
        let frames = window
            .frame_clock()
            .map(|clock| clock.frame_counter())
            .zip(frame)
            .map(|(end, start)| end.saturating_sub(start));
        let rss = std::fs::read_to_string("/proc/self/status")
            .ok()
            .and_then(|status| {
                status
                    .lines()
                    .find(|line| line.starts_with("VmRSS:"))
                    .map(str::to_owned)
            });
        eprintln!(
            "5A benchmark {id} {effect:?}: apply {applied:?}, workload {elapsed:?}, CPU ticks {:?}, 8s playback CPU ticks {:?}, 2s static CPU ticks {:?}, frames {frames:?}, {rss:?}",
            worked
                .zip(cpu)
                .map(|(end, start)| end.saturating_sub(start)),
            resting
                .zip(worked)
                .map(|(end, start)| end.saturating_sub(start)),
            idle.zip(resting)
                .map(|(end, start)| end.saturating_sub(start))
        );
    }
}
