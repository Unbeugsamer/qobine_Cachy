use controls_module::models::{PlaylistSimple, Track};

mod fusion;
pub(super) use fusion::exercise_fusion;

use super::{rendered::*, *};
use crate::ui::{
    DetailPage,
    album_detail_page::AlbumDetailPage,
    appearance::{
        rotation_fixture, set_fixture_accent, set_fixture_automatic_album_size,
        set_fixture_background_angle, set_fixture_colors, set_fixture_layout, set_fixture_material,
        set_fixture_metadata_scroll, set_fixture_rotation,
    },
    artist_detail_page::ArtistDetailPage,
    design::{
        EffectStrength, FROSTED_ID, GLASS_HIGH, GLASS_MAX, GLASS_MIN, MetadataScroll, Motion,
    },
    now_playing_bar::{
        check_frosted_metadata, fixture_inline_volume_width, fixture_metadata,
        show_windowed_fixture, transport_geometry,
    },
    playlist_detail_page::PlaylistDetailPage,
};

pub(super) fn exercise(
    window: &adw::ApplicationWindow,
    navigation: &adw::NavigationView,
    appearance: &Appearance,
    shell: &AppShell,
    player: &NowPlayingBar,
    opened_playlist: &Cell<Option<u32>>,
    controls: &Controls,
) {
    let save = |name: &str| {
        if let Some(output) = capture_directory(name) {
            pump_for(Duration::from_millis(100));
            save_window_capture(window, &output.join(format!("{name}.png")));
        }
    };
    resize_fixture(window, 1120, 710);
    set_fixture_metadata_scroll(appearance, MetadataScroll::Off);
    let fixture_albums = fixture_albums();
    shell.albums_page.borrow_mut().load(fixture_albums.clone());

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
    shell.favorite_tracks_page.load(
        tracks
            .queue()
            .into_iter()
            .map(|item| item.track.clone())
            .chain((1..=16).map(|number| Track {
                id: 1000 + number,
                title: format!("Soundings {number:02}"),
                artist_name: Some("North Sea Ensemble".into()),
                album_title: Some("Soundings".into()),
                duration_seconds: 185 + number * 4,
                ..Track::default()
            }))
            .collect(),
        &[PlaylistSimple {
            id: 73,
            title: "Synthetic collection".into(),
            is_owned: true,
            ..PlaylistSimple::default()
        }],
    );
    player.update(&tracks);
    shell.tracklist_updated(&tracks);
    player.update_progress(&Duration::from_secs(102));
    let fixture_cover = fixture_art(0);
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
    set_fixture_colors(appearance, ColorMode::Dark, EffectStrength::Off);
    pump_for(Duration::from_millis(100));
    assert!(window.has_css_class("frosted-style"));
    let settings = gtk4::Settings::for_display(&WidgetExt::display(window));
    let layout = settings.gtk_decoration_layout();
    settings.set_gtk_decoration_layout(Some("menu,icon:minimize,maximize,close"));
    let header = visible_header(window).downcast::<adw::HeaderBar>().unwrap();
    assert_eq!(
        header.decoration_layout().as_deref(),
        Some(":minimize,maximize,close")
    );
    settings.set_gtk_decoration_layout(layout.as_deref());
    let theme = gtk4::IconTheme::for_display(&WidgetExt::display(window));
    assert!(theme.has_icon("qobine-frosted-wave-symbolic"));
    for (name, _, _) in navigation::DESTINATIONS {
        let icon = format!(
            "qobine-frosted-{}-symbolic",
            if name == "tracks" { "favorites" } else { name }
        );
        assert!(theme.has_icon(&icon), "{icon}");
    }
    assert!(visible_album_columns(window) >= 4);
    check_header(window, "Albums", true);
    assert!(!shell.content.is_extend_content_to_top_edge());
    check_dock(shell, window, true);
    check_steady_transport(player, &tracks, window, FROSTED_ID, PlayerSize::Compact);
    set_fixture_cover(player, &fixture_cover);
    player.update_progress(&Duration::from_secs(102));
    save("frosted-albums-off-comparison");
    set_fixture_colors(appearance, ColorMode::Dark, EffectStrength::Subtle);
    assert!(window.has_css_class("design-effects-subtle"));
    save("frosted-albums-dark-subtle");
    set_fixture_material(appearance, GLASS_MIN, Motion::Off);
    save("frosted-albums-glass-min");
    set_fixture_material(appearance, GLASS_MAX, Motion::Off);
    save("frosted-albums-glass-max");
    let native = window.has_css_class("native-glass");
    window.remove_css_class("native-glass");
    save("frosted-glass-renderer-fallback");
    if native {
        window.add_css_class("native-glass");
    }
    check_player_accent(window, appearance);
    set_fixture_accent(appearance, Some(gdk::RGBA::parse("#69d6db").unwrap()));
    check_scroll_under_glass(window, shell, &fixture_albums, &save);
    check_preferences(window, shell, &save);
    let inactive = window.state_flags().contains(gtk4::StateFlags::BACKDROP);
    window.set_state_flags(gtk4::StateFlags::BACKDROP, false);
    pump_for(Duration::from_millis(100));
    assert_eq!(native, window.has_css_class("native-glass"));
    check_header(window, "Albums", true);
    assert_mapped_in(&player.revealer, window);
    save("frosted-glass-inactive");
    if !inactive {
        window.unset_state_flags(gtk4::StateFlags::BACKDROP);
    }
    check_motion(window, appearance, shell, player);
    check_collection_views(window, shell, &fixture_albums, &|view| {
        save(&view.replace("classic-", "frosted-"));
        let (heading, tools) = match view {
            "classic-discover" => ("Discover", false),
            "classic-artists" => ("Artists", true),
            "classic-playlists" => ("Playlists", true),
            _ => unreachable!(),
        };
        check_header(window, heading, tools);
        if view == "classic-playlists" {
            save("playlist-create");
        }
        if view == "classic-discover" {
            resize_fixture(window, 640, 500);
            let carousel = widgets_with_class(window, "discover-album-shelf")
                .remove(0)
                .downcast::<gtk4::ScrolledWindow>()
                .unwrap();
            let cover = descendants(carousel.upcast_ref())
                .into_iter()
                .find(|widget| widget.has_css_class("library-cover"))
                .unwrap();
            let title = cover.next_sibling().and_downcast::<gtk4::Label>().unwrap();
            assert!(title.wraps());
            assert_eq!(title.lines(), 2);
            let horizontal = carousel.hadjustment();
            horizontal.set_value(horizontal.lower());
            wait_for_window_paint(window);
            let first_x = cover.compute_bounds(&carousel).unwrap().x();
            assert!(
                first_x >= 0.0,
                "first Discover cover clipped at scroll origin"
            );
            let end = horizontal.upper() - horizontal.page_size();
            assert!(end > f64::from(first_x));
            let controls = widgets_with_class(window, "discover-shelf-controls").remove(0);
            let heading = controls
                .prev_sibling()
                .and_downcast::<gtk4::Label>()
                .unwrap();
            assert_eq!(heading.label(), "New releases");
            let title_bounds = heading.compute_bounds(window).unwrap();
            let arrows_bounds = controls.compute_bounds(window).unwrap();
            assert!((arrows_bounds.x() - title_bounds.x() - title_bounds.width()).abs() <= 9.0);
            let button =
                |widget: Option<gtk4::Widget>| widget.and_downcast::<gtk4::Button>().unwrap();
            let next = button(controls.last_child());
            let previous = button(controls.first_child());
            assert!(next.is_sensitive() && !previous.is_sensitive());
            let row = carousel
                .child()
                .and_downcast::<gtk4::Viewport>()
                .unwrap()
                .child()
                .unwrap();
            let starts: Vec<_> =
                std::iter::successors(row.first_child(), gtk4::Widget::next_sibling)
                    .filter_map(|card| card.compute_bounds(&row))
                    .map(|card| f64::from(card.x()))
                    .collect();
            let target = starts
                .iter()
                .copied()
                .filter(|edge| {
                    *edge > horizontal.lower()
                        && *edge < end
                        && *edge <= horizontal.lower() + horizontal.page_size()
                })
                .next_back()
                .unwrap();
            next.emit_clicked();
            wait_for("Discover arrow settles on its card edge", || {
                (horizontal.value() - target).abs() <= 1.0
            });
            previous.emit_clicked();
            wait_for("Discover returns to first card", || {
                horizontal.value() == horizontal.lower()
            });
            horizontal.set_value(end);
            assert!(!next.is_sensitive());
            assert!(previous.is_sensitive());
            wait_for_window_paint(window);
            assert!(cover.compute_bounds(&carousel).unwrap().x() < 0.0);
            let settings = window.settings();
            let system_motion = settings.is_gtk_enable_animations();
            settings.set_gtk_enable_animations(false);
            previous.emit_clicked();
            assert!(horizontal.value() < end);
            settings.set_gtk_enable_animations(system_motion);
            horizontal.set_value(horizontal.lower());
            save("frosted-discover-arrows");

            let scroller = shell
                .discover_page
                .view_stack()
                .visible_child()
                .and_downcast::<gtk4::ScrolledWindow>()
                .unwrap();
            check_discover_scrollbar(window, &carousel, &scroller);
            resize_fixture(window, 1120, 545);
            let toolbar = widgets_with_class(window, "discover-tools").remove(0);
            let menu = descendants(&toolbar)
                .into_iter()
                .filter_map(|widget| widget.downcast::<gtk4::MenuButton>().ok())
                .find(|menu| menu.label().as_deref() == Some("All genres"))
                .unwrap();
            assert_mapped_in(&menu, window);
            let before = toolbar.compute_bounds(window).unwrap();
            let scroll = scroller.vadjustment();
            let max = scroll.upper() - scroll.page_size();
            assert!(max > 0.0, "Discover fixture must scroll");
            scroll.set_value(max * 0.68);
            pump_for(Duration::from_millis(100));
            assert!(scroll.value() > 0.0);
            assert_eq!(toolbar.compute_bounds(window).unwrap(), before);
            assert_mapped_in(&menu, window);
            save("frosted-discover-fixed");
            let tabs = widgets_with_class(window, "discover-tabs").remove(0);
            assert_mapped_in(&tabs, window);
            let tab_bounds = tabs.compute_bounds(window).unwrap();
            let views = shell.discover_page.view_stack();
            for id in ["discover-home", "discover-for-you", "discover-selection"] {
                views.set_visible_child_name(id);
                wait_for_window_paint(window);
                assert_mapped_in(&tabs, window);
                assert_eq!(tabs.compute_bounds(window).unwrap(), tab_bounds);
                assert!(views.visible_child().unwrap().is_mapped());
            }
            assert!((scroll.value() - max * 0.68).abs() <= 1.0);
            scroll.set_value(scroll.lower());
            resize_fixture(window, 1120, 710);
        }
    });
    check_discover_dashboard(window, shell, appearance, &fixture_albums, &save);
    resize_fixture(window, 1120, 710);
    check_album_track_filter(window, shell, &fixture_albums, &save);
    collection_variants(window, shell, opened_playlist, &save);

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
    check_dock(shell, window, false);
    check_header(window, "Favorite Tracks", true);
    check_steady_transport(player, &tracks, window, FROSTED_ID, PlayerSize::Standard);
    set_fixture_cover(player, &fixture_cover);
    player.update_progress(&Duration::from_secs(102));
    paint_track_rows(window);
    save("frosted-favorites-light-off");
    set_fixture_colors(appearance, ColorMode::Dark, EffectStrength::Strong);
    check_inline_volume(
        window,
        player,
        controls,
        tracks.current_track().unwrap().id,
        &save,
    );
    check_atmosphere(window, appearance, player, &save);
    set_fixture_cover(player, &fixture_cover);
    check_wide_library(window, appearance, shell, &save);
    shell.stack.set_visible_child_name("albums");
    visible_album_columns(window);
    set_fixture_colors(appearance, ColorMode::Dark, EffectStrength::Off);
    save("frosted-albums-off-standard");
    resize_fixture(window, 1240, 740);
    check_floating_player(window);
    save("frosted-player-bounded-wide");
    resize_fixture(window, 1120, 710);
    set_fixture_colors(appearance, ColorMode::Light, EffectStrength::Off);
    shell.stack.set_visible_child_name("queue");
    wait_for("queue renders in Frosted", || {
        shell.queue_page.rendered_rows() == 8
    });
    check_header(window, "Queue", true);
    paint_track_rows(window);
    let icons = widgets_with_class(window, "queue-current-icon");
    assert_eq!(icons.len(), 1);
    let row = icons[0].ancestor(gtk4::ListBoxRow::static_type()).unwrap();
    assert!(row.has_css_class("current-track"));
    assert!(!row.state_flags().contains(gtk4::StateFlags::SELECTED));
    save("frosted-queue-light-off");
    check_regular_queue_position(window, shell, &tracks);

    set_fixture_colors(appearance, ColorMode::Dark, EffectStrength::Strong);
    detail_views(window, navigation, appearance, shell, &tracks, &save);

    let root_switches = Rc::new(Cell::new(0_u32));
    let active_header = visible_header(window);
    for widget in [
        shell.sidebar.upcast_ref::<gtk4::Widget>(),
        shell.header_search.upcast_ref(),
        &active_header,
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
    check_dock_scroll(shell);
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
    check_header(window, "Search", true);
    save("frosted-search-minimum");
    assert!(WidgetExt::activate_action(window, "win.library-search", None).is_ok());
    wait_for("personal search with the same header", || {
        is_mapped_in(shell.library_search.search_entry(), window)
    });
    pump_for(Duration::from_millis(350));
    check_header(window, "My Music", true);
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
    set_fixture_accent(appearance, Some(gdk::RGBA::parse("#db99ee").unwrap()));

    show_windowed_fixture(player);
    let layer = artwork_layer(window);
    set_fixture_cover(player, &cover_motif(0));
    wait_for("windowed Frosted artwork appears", || {
        layer.paintable().is_some()
    });
    let windowed_cover = fixture_cover_width(player);
    save("frosted-now-playing-windowed-dark");
    let mut long_title = Tracklist::default();
    long_title.push_track(Track {
        title:
            "Twilight on the Water Between the Harbors and the Long Way Back to the Northern Coast"
                .into(),
        artist_name: Some("Northern Lights with the Uninterrupted Horizon Chamber Ensemble".into()),
        album_title: Some("Field Sessions from the North Sea Coast · Extended Edition".into()),
        ..fixture_tracks().remove(0)
    });
    for item in tracks.queue().into_iter().skip(1) {
        long_title.push_track(item.track.clone());
    }
    long_title.skip_to_track(0);
    player.update(&long_title);
    set_fixture_cover(player, &cover_motif(0));
    pump_for(Duration::from_millis(220));
    check_frosted_metadata(player);
    save("frosted-now-playing-long-metadata");
    check_now_playing_motion(window, player);
    player.update(&tracks);
    player.update_favorites(&std::collections::HashSet::new());
    set_fixture_cover(player, &cover_motif(0));
    set_fixture_cover(player, &fixture_art(0));
    check_stage_controls(window, player, &tracks, &long_title, &save);
    check_queue_position(window, player, &tracks, &save);
    player.update(&long_title);
    set_fixture_cover(player, &cover_motif(3));
    check_wide_stage(window, player, &save);
    resize_fixture(window, 640, 500);
    wait_for_window_paint(window);
    check_centered_stage(window);
    save("frosted-now-playing-minimum");
    set_fixture_material(appearance, GLASS_HIGH, Motion::Reduced);
    set_fixture_colors(appearance, ColorMode::Dark, EffectStrength::Off);
    assert!(artwork_layer(window).paintable().is_none());
    check_minimum_stage_queue(window, player, &long_title);
    player.update(&tracks);
    set_fixture_material(appearance, GLASS_HIGH, Motion::Normal);
    set_fixture_colors(appearance, ColorMode::Dark, EffectStrength::Strong);
    assert!(WidgetExt::activate_action(window, "win.leave-player-fullscreen", None).is_ok());
    resize_fixture(window, 1120, 710);
    assert!(WidgetExt::activate_action(window, "win.player-fullscreen", None).is_ok());
    wait_for("Frosted Now Playing enters fullscreen", || {
        window.is_fullscreen()
    });
    let layer = artwork_layer(window);
    wait_for("cached blur available", || layer.paintable().is_some());
    assert!(fixture_cover_width(player) >= windowed_cover);
    assert!(!layer.can_target());
    eprintln!(
        "Frosted mask renderer {}",
        window.renderer().unwrap().type_().name()
    );
    check_mask(&layer);
    if std::env::var_os("QOBINE_COVER_BENCH").is_some() {
        let covers: Vec<_> = (0..15).map(|i| cover_motif(i % 3)).collect();
        let mut time = Vec::new();
        for cover in covers {
            let start = Instant::now();
            set_fixture_cover(player, &cover);
            time.push(start.elapsed());
        }
        time.sort();
        eprintln!(
            "Cover generation median {:?}, range {:?}–{:?}",
            time[7], time[0], time[14]
        );
    }
    let first = layer.paintable();
    player.update_progress(&Duration::from_secs(103));
    pump_for(Duration::from_millis(100));
    assert_eq!(layer.paintable(), first);
    for index in 0..5 {
        set_fixture_cover(player, &fixture_art(index));
    }
    assert_ne!(layer.paintable(), first);
    set_fixture_cover(player, &cover_motif(0));
    record_motion(window, "cover", || {
        set_fixture_cover(player, &cover_motif(2))
    });
    set_fixture_cover(player, &cover_motif(0));
    pump_for(Duration::from_millis(280));
    player.update(&long_title);
    set_fixture_cover(player, &fixture_art(0));
    pump_for(Duration::from_millis(360));
    check_frosted_metadata(player);
    save("frosted-now-playing-dark-strong");
    player.update(&tracks);
    set_fixture_cover(player, &cover_motif(1));
    set_fixture_colors(appearance, ColorMode::Light, EffectStrength::Strong);
    save("frosted-now-playing-light-strong");
    set_fixture_cover(player, &cover_motif(2));
    save("frosted-now-playing-contrasting-strong");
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
    assert!(layer.paintable().is_none());

    // Exercise menu focus separately from the navigation and fullscreen scenarios.
    shell.stack.set_visible_child_name("tracks");
    wait_for("favorite tracks are mapped for menu testing", || {
        shell.favorite_tracks_page.widget().is_mapped()
    });
    check_lazy_track_menu(window);
    shell.stack.set_visible_child_name("albums");

    if std::env::var_os("QOBINE_FROSTED_BENCH").is_some() {
        benchmark(window, appearance, shell, player, &fixture_albums);
    }
    check_metadata_scroll(window, appearance, player, &save);
}

fn check_wide_library(
    window: &adw::ApplicationWindow,
    appearance: &Appearance,
    shell: &AppShell,
    save: &impl Fn(&str),
) {
    let standard_dock = shell
        .sidebar
        .ancestor(adw::ToolbarView::static_type())
        .unwrap();
    let roots = Rc::new(Cell::new(0));
    shell.sidebar.connect_root_notify({
        let roots = roots.clone();
        move |_| roots.set(roots.get() + 1)
    });
    wait_for_window_paint(window);
    let normal_dock = standard_dock.width();
    let normal_toolbar = shell.content.width();
    save("frosted-favorites-normal");
    resize_fixture(window, 1920, 1080);
    wait_for_window_paint(window);
    let wide_toolbar = shell.content.width();
    assert!(normal_toolbar < wide_toolbar);
    assert!(wide_toolbar <= crate::ui::frosted::TRACK_PANE_MAX);
    assert!(standard_dock.width() > normal_dock + 20);
    let content = shell.root.content().unwrap();
    let pane = content.compute_bounds(window).unwrap();
    let toolbar = shell.content.compute_bounds(window).unwrap();
    assert!((pane.x() * 2.0 + pane.width() - toolbar.x() * 2.0 - toolbar.width()).abs() <= 2.0);
    let list = widgets_with_class(window, "favorite-track-list").remove(0);
    let list_bounds = list.compute_bounds(window).unwrap();
    let filter = shell.filter_entry.compute_bounds(window).unwrap();
    let title = widgets_with_class(window, "design-page-title")
        .into_iter()
        .find(|widget| {
            widget
                .downcast_ref::<gtk4::Label>()
                .is_some_and(|label| label.label() == "Favorite Tracks")
        })
        .unwrap()
        .compute_bounds(window)
        .unwrap();
    assert!(
        (list_bounds.x() - title.x()).abs() < 12.0 && filter.x() >= title.x() + title.width(),
        "{list_bounds:?} {title:?} {filter:?}"
    );
    eprintln!(
        "Frosted track pane {normal_toolbar} → {wide_toolbar}; dock {normal_dock} → {}",
        standard_dock.width()
    );
    paint_track_rows(window);
    save("frosted-favorites-wide");

    shell.stack.set_visible_child_name("albums");
    wait_for_window_paint(window);
    assert!(shell.content.width() > wide_toolbar + 200);
    set_fixture_layout(
        appearance,
        FROSTED_ID,
        NavigationMode::Compact,
        PlayerSize::Standard,
        false,
    );
    wait_for_window_paint(window);
    assert!(standard_dock.width() < 88);
    set_fixture_layout(
        appearance,
        FROSTED_ID,
        NavigationMode::Standard,
        PlayerSize::Standard,
        false,
    );
    resize_fixture(window, 1120, 710);
    wait_for_window_paint(window);
    assert_eq!(roots.get(), 0);
}

fn check_centered_stage(window: &adw::ApplicationWindow) {
    let viewport = widgets_with_class(window, "stage-artwork-viewport").remove(0);
    let cover = widgets_with_class(window, "player-cover").remove(0);
    let viewport = viewport.compute_bounds(window).unwrap();
    let cover = cover.compute_bounds(window).unwrap();
    let center_offset =
        (cover.y() + cover.height() / 2.0) - (viewport.y() + viewport.height() / 2.0);
    assert!(
        center_offset.abs() <= 6.0,
        "cover {cover:?}, viewport {viewport:?}"
    );
}

fn check_wide_stage(window: &adw::ApplicationWindow, player: &NowPlayingBar, save: &impl Fn(&str)) {
    let columns = widgets_with_class(window, "stage-columns").remove(0);
    let normal_cover = fixture_cover_width(player);
    let roots = Rc::new(Cell::new(0));
    columns.connect_root_notify({
        let roots = roots.clone();
        move |_| roots.set(roots.get() + 1)
    });
    for (width, height) in [(1500, 800), (1600, 850), (1920, 1080)] {
        resize_fixture(window, width, height);
        wait_for_window_paint(window);
        check_centered_stage(window);
    }
    let wide_cover = fixture_cover_width(player);
    assert!(
        wide_cover > crate::ui::frosted::STAGE_SIZES.2,
        "wide cover {wide_cover}"
    );
    let cover = widgets_with_class(window, "player-cover").remove(0);
    let footer = widgets_with_class(window, "now-playing-footer").remove(0);
    let metadata = widgets_with_class(window, "stage-metadata-viewport").remove(0);
    let title = descendants(&metadata)
        .into_iter()
        .filter_map(|widget| widget.downcast::<gtk4::Label>().ok())
        .find(|widget| widget.has_css_class("title-1"))
        .unwrap();
    let queue_button = widgets_with_class(window, "stage-queue-toggle")
        .remove(0)
        .downcast::<gtk4::ToggleButton>()
        .unwrap();
    let reveal = widgets_with_class(window, "stage-queue-slot")
        .remove(0)
        .first_child()
        .and_downcast::<gtk4::Revealer>()
        .unwrap();
    // 1536x864 is the logical size of a 1080p output at 125% scaling.
    for (width, height) in [(640, 500), (1120, 710), (1536, 864), (1920, 1080)] {
        resize_fixture(window, width, height);
        wait_for_window_paint(window);
        let bounds = || cover.compute_bounds(window).unwrap();
        let closed = bounds();
        let controls = footer.compute_bounds(window).unwrap();
        if width == 1920 {
            save("frosted-stage-wide-idle");
        }

        let closed_wrap = title.layout().line_count();
        let frames = Rc::new(RefCell::new(Vec::new()));
        let tick = window.add_tick_callback({
            let frames = frames.clone();
            let cover = cover.clone();
            let title = title.clone();
            move |window, _| {
                frames.borrow_mut().push((
                    cover.compute_bounds(window).unwrap(),
                    title.layout().line_count(),
                ));
                glib::ControlFlow::Continue
            }
        });
        stage_key(window, gdk::Key::Tab);
        queue_button.grab_focus();
        if width == 1920 {
            record_motion(window, "stage-queue-transition", || {
                queue_button.emit_clicked()
            });
        } else {
            queue_button.emit_clicked();
        }
        wait_for("stage queue finishes opening", || {
            reveal.is_child_revealed()
        });
        wait_for_window_paint(window);
        check_centered_stage(window);
        let opened = bounds();
        let open_wrap = title.layout().line_count();
        let panel = widgets_with_class(window, "stage-queue").remove(0);
        let panel = panel.compute_bounds(window).unwrap();
        let text = metadata.compute_bounds(window).unwrap();
        assert!(
            text.x() + text.width() <= panel.x() + 1.0,
            "{text:?} overlaps {panel:?}"
        );
        assert!(opened.x() + opened.width() <= text.x());
        assert_eq!(footer.compute_bounds(window).unwrap(), controls);
        eprintln!(
            "Stage {}x{} cover {closed:?} -> {opened:?}",
            window.width(),
            window.height()
        );

        if width == 1920 {
            save("frosted-stage-queue");
        }
        assert!(stage_escape(window));
        wait_for(
            "stage queue finishes closing and restores the stage",
            || widgets_with_class(window, "stage-queue").is_empty() && closed == bounds(),
        );
        wait_for_window_paint(window);
        tick.remove();
        assert_eq!(closed, bounds());
        let frames = frames.borrow();
        assert!(frames.len() >= 3);
        assert!(
            frames
                .iter()
                .all(|(_, lines)| *lines == closed_wrap || *lines == open_wrap)
        );
        let wrap_changes = frames
            .windows(2)
            .filter(|pair| pair[0].1 != pair[1].1)
            .count();
        assert!(wrap_changes <= 2, "{width}px: {wrap_changes} wrap changes");
        if width >= 1536 {
            for (frame, _) in frames.iter() {
                assert!(
                    (frame.x() - closed.x()).abs() <= 1.0,
                    "{closed:?} -> {frame:?}"
                );
                assert!(
                    (frame.width() - closed.width()).abs() <= 1.0,
                    "{closed:?} -> {frame:?}"
                );
            }
        }
    }
    assert_eq!(roots.get(), 0);
    eprintln!("Frosted cover {normal_cover} → {wide_cover}");
}

fn check_metadata_scroll(
    window: &adw::ApplicationWindow,
    appearance: &Appearance,
    player: &NowPlayingBar,
    save: &impl Fn(&str),
) {
    set_fixture_layout(
        appearance,
        FROSTED_ID,
        NavigationMode::Compact,
        PlayerSize::Standard,
        false,
    );
    set_fixture_colors(appearance, ColorMode::Dark, EffectStrength::Strong);
    set_fixture_material(appearance, GLASS_HIGH, Motion::Normal);
    resize_fixture(window, 1000, 660);
    let mut tracks = Tracklist::default();
    tracks.push_track(Track {
        title: "Twilight on the Water Between the Harbors and the Long Way Back".into(),
        artist_name: Some("The Uninterrupted Horizon Chamber Ensemble".into()),
        artist_id: Some(51),
        album_title: Some("Field Sessions from the North Sea Coast · Extended Edition".into()),
        album_id: Some("fixture-album".into()),
        ..fixture_tracks().remove(0)
    });
    tracks.skip_to_track(0);
    player.update(&tracks);
    set_fixture_cover(player, &cover_motif(0));
    player.update_progress(&Duration::from_secs(24));
    pump_for(Duration::from_millis(100));
    let labels = fixture_metadata(player);
    assert_eq!(labels.len(), 3);
    for label in &labels {
        assert_mapped_in(label, window);
        assert!(
            label
                .first_child()
                .and_downcast::<gtk4::Label>()
                .unwrap()
                .layout()
                .is_ellipsized()
        );
        assert!(label.fixture_offset().is_none());
    }
    save("frosted-metadata-idle");
    let initial = transport_geometry(player);
    set_fixture_metadata_scroll(appearance, MetadataScroll::Once);
    wait_for("long metadata starts after its pause", || {
        labels
            .iter()
            .all(|label| label.fixture_offset().is_some_and(|offset| offset < -4.0))
    });
    let title = &labels[0];
    let offset = title.fixture_offset().unwrap();
    player.update_progress(&Duration::from_secs(25));
    player.update(&tracks);
    pump_for(Duration::from_millis(130));
    assert!(
        title
            .fixture_offset()
            .is_some_and(|position| position < offset)
    );
    assert_eq!(fixture_metadata(player), labels);
    assert_eq!(transport_geometry(player), initial);
    let settings = gtk4::Settings::for_display(&WidgetExt::display(window));
    let system_motion = settings.is_gtk_enable_animations();
    settings.set_gtk_enable_animations(false);
    assert!(labels.iter().all(|label| label.fixture_offset().is_none()));
    settings.set_gtk_enable_animations(system_motion);
    set_fixture_metadata_scroll(appearance, MetadataScroll::Repeat);
    title.hover();
    wait_for("hover starts long metadata", || {
        title.fixture_offset().is_some_and(|offset| offset < -2.0)
    });
    show_windowed_fixture(player);
    assert!(labels.iter().all(|label| label.fixture_offset().is_none()));
    assert!(WidgetExt::activate_action(window, "win.leave-player-fullscreen", None).is_ok());
    set_fixture_material(appearance, GLASS_HIGH, Motion::Reduced);
    title.hover();
    pump_for(Duration::from_millis(230));
    assert!(title.fixture_offset().is_none());

    let mut short = Tracklist::default();
    short.push_track(Track {
        title: "Home".into(),
        ..fixture_tracks().remove(1)
    });
    short.skip_to_track(0);
    player.update(&short);
    set_fixture_material(appearance, GLASS_HIGH, Motion::Normal);
    title.hover();
    pump_for(Duration::from_millis(230));
    assert!(title.fixture_offset().is_none());

    // Generate a small overflow to check the actual endpoint and reset
    // without waiting for the whole long-title capture to finish.
    let label = title.first_child().and_downcast::<gtk4::Label>().unwrap();
    let mut text = String::new();
    for word in "Field Sessions from the North Sea Coast and Beyond the Highland Harbors"
        .split_whitespace()
        .cycle()
        .take(30)
    {
        if !text.is_empty() {
            text.push(' ');
        }
        text.push_str(word);
        if label.create_pango_layout(Some(&text)).pixel_size().0 >= label.width() + 43 {
            break;
        }
    }
    let mut tracks = Tracklist::default();
    tracks.push_track(Track {
        title: text,
        ..fixture_tracks().remove(0)
    });
    tracks.skip_to_track(0);
    set_fixture_metadata_scroll(appearance, MetadataScroll::Once);
    player.update(&tracks);
    pump_for(Duration::from_millis(100));
    let full = label.layout().copy();
    full.set_width(-1);
    let overflow: f32 = num_traits::cast(full.pixel_size().0 - title.width()).unwrap();
    assert!(overflow > 0.0);
    title.hover();
    wait_for("the end of the short overflow is visible", || {
        title
            .fixture_offset()
            .is_some_and(|offset| (offset + overflow).abs() < 0.1)
    });
    pump_for(Duration::from_millis(200));
    assert!(
        title
            .fixture_offset()
            .is_some_and(|offset| (offset + overflow).abs() < 0.1)
    );
    wait_for("text moves back through an intermediate position", || {
        title
            .fixture_offset()
            .is_some_and(|offset| offset > -overflow + 0.5 && offset < -2.0)
    });
    record_motion_steps(window, "metadata-motion", |_| {
        pump_for(Duration::from_millis(65));
    });
    wait_for("once returns to its static position", || {
        title.fixture_offset().is_none()
    });
    pump_for(Duration::from_millis(200));
    assert!(title.fixture_offset().is_none());
}

fn check_motion(
    window: &adw::ApplicationWindow,
    appearance: &Appearance,
    shell: &AppShell,
    player: &NowPlayingBar,
) {
    let settings = gtk4::Settings::for_display(&WidgetExt::display(window));
    let originally_allowed = settings.is_gtk_enable_animations();
    let previous_reduced_motion = settings.gtk_interface_reduced_motion();
    settings.set_gtk_enable_animations(true);
    settings.set_gtk_interface_reduced_motion(gtk4::ReducedMotion::NoPreference);
    for (level, class) in [
        (Motion::Reduced, "motion-reduced"),
        (Motion::Normal, "motion-normal"),
        (Motion::Enhanced, "motion-enhanced"),
    ] {
        set_fixture_material(appearance, GLASS_HIGH, level);
        assert!(window.has_css_class(class));
    }
    for system_disables in [false, true] {
        settings.set_gtk_enable_animations(!system_disables);
        settings.set_gtk_interface_reduced_motion(if system_disables {
            gtk4::ReducedMotion::NoPreference
        } else {
            gtk4::ReducedMotion::Reduce
        });
        assert!(!window.has_css_class("motion-enhanced"));
        shell.stack.set_visible_child_name("queue");
        assert_eq!(shell.stack.opacity().to_bits(), 1_f64.to_bits());
        shell.stack.set_visible_child_name("albums");
    }
    settings.set_gtk_enable_animations(true);
    settings.set_gtk_interface_reduced_motion(gtk4::ReducedMotion::NoPreference);
    set_fixture_material(appearance, GLASS_HIGH, Motion::Normal);
    check_control_motion(window, player);
    let albums = navigation::destination_row(&shell.sidebar, "albums").unwrap();
    let card = widgets_with_class(window, "library-cover")[0].clone();
    let mut tile = card.parent().unwrap();
    while tile.css_name() != "child" {
        tile = tile.parent().unwrap();
    }
    for (motion, name) in [
        (Motion::Off, "off"),
        (Motion::Reduced, "reduced"),
        (Motion::Normal, "normal"),
        (Motion::Enhanced, "enhanced"),
    ] {
        set_fixture_material(appearance, GLASS_HIGH, motion);
        record_motion_steps(window, &format!("hover-and-press-{name}"), |frame| {
            if frame == 1 {
                albums.set_state_flags(gtk4::StateFlags::PRELIGHT, false);
                tile.set_state_flags(gtk4::StateFlags::PRELIGHT, false);
            } else if frame == 7 {
                albums.set_state_flags(gtk4::StateFlags::ACTIVE, false);
            }
        });
        albums.unset_state_flags(gtk4::StateFlags::PRELIGHT | gtk4::StateFlags::ACTIVE);
        tile.unset_state_flags(gtk4::StateFlags::PRELIGHT);
        pump_for(Duration::from_millis(220));
        record_motion(window, &format!("page-and-play-{name}"), || {
            shell.stack.set_visible_child_name("queue");
            player.update_now_playing_button_icon(Status::Paused);
        });
        if motion != Motion::Enhanced {
            shell.stack.set_visible_child_name("albums");
            player.update_now_playing_button_icon(Status::Playing);
            pump_for(Duration::from_millis(240));
        }
    }
    shell.stack.set_visible_child_name("albums");
    assert!(shell.stack.opacity() < 1.0);
    player.update_now_playing_button_icon(Status::Playing);
    set_fixture_material(appearance, GLASS_HIGH, Motion::Off);
    assert_eq!(shell.stack.opacity().to_bits(), 1_f64.to_bits());
    pump_for(Duration::from_millis(320));
    let frame = window.frame_clock().unwrap();
    let paints = Rc::new(Cell::new(0_u32));
    let observer = frame.connect_after_paint({
        let paints = paints.clone();
        move |_| paints.set(paints.get().saturating_add(1))
    });
    wait_for("the completed transition leaves no paint loop", || {
        let before = paints.get();
        pump_for(Duration::from_millis(350));
        paints.get() == before
    });
    frame.disconnect(observer);
    set_fixture_material(appearance, GLASS_HIGH, Motion::Normal);
    settings.set_gtk_interface_reduced_motion(previous_reduced_motion);
    settings.set_gtk_enable_animations(originally_allowed);
}

fn check_control_motion(window: &adw::ApplicationWindow, player: &NowPlayingBar) {
    let preferences = widgets_with_class(window, "preferences-trigger").remove(0);
    let play_button = widgets_with_class(window, "player-primary")
        .into_iter()
        .find(|button| button.is_mapped())
        .unwrap();
    check_button_motion(
        window,
        player,
        "header-and-player-motion",
        &[preferences, play_button],
    );
}

fn check_player_accent(window: &adw::ApplicationWindow, appearance: &Appearance) {
    let primary = widgets_with_class(window, "player-primary")
        .into_iter()
        .find(|button| button.is_mapped())
        .unwrap();
    let fill = || {
        pump_for(Duration::from_millis(220));
        let bounds = primary.compute_bounds(window).unwrap();
        let x: usize = num_traits::cast(bounds.x() + 8.0).unwrap();
        let y: usize = num_traits::cast(bounds.y() + bounds.height() / 2.0).unwrap();
        let (pixels, stride) = rgba_pixels(&capture_window(window));
        let offset = y * stride + x * 4;
        std::array::from_fn::<_, 3, _>(|channel| f64::from(pixels[offset + channel]) / 255.0)
    };
    for mode in [ColorMode::Light, ColorMode::Dark] {
        set_fixture_colors(appearance, mode, EffectStrength::Strong);
        let mut fills = Vec::new();
        for accent in ["#ffdf1c", "#140742"] {
            set_fixture_accent(appearance, Some(gdk::RGBA::parse(accent).unwrap()));
            let ink = primary.color();
            let foreground = luminance([ink.red(), ink.green(), ink.blue()].map(f64::from));
            let background = fill();
            let bg = luminance(background);
            let contrast = (foreground.max(bg) + 0.05) / (foreground.min(bg) + 0.05);
            assert!(contrast >= 3.0, "{mode:?} accent {accent}: {contrast:.2}");
            fills.push(background);
        }
        assert!(
            fills[0]
                .iter()
                .zip(fills[1])
                .any(|(before, after)| (before - after).abs() > 0.08),
            "The rendered transport material must react to the accent"
        );
    }
}

fn luminance(rgb: [f64; 3]) -> f64 {
    let [red, green, blue] = rgb.map(|channel| {
        if channel <= 0.04045 {
            channel / 12.92
        } else {
            ((channel + 0.055) / 1.055).powf(2.4)
        }
    });
    0.2126 * red + 0.7152 * green + 0.0722 * blue
}

fn check_now_playing_motion(window: &adw::ApplicationWindow, player: &NowPlayingBar) {
    let view = widgets_with_class(window, "now-playing-view").remove(0);
    player.update_favorites(&std::collections::HashSet::from([fixture_tracks()[0].id]));
    let buttons: Vec<_> = descendants(&view)
        .into_iter()
        .filter(|widget| widget.is::<gtk4::Button>() && widget.is_mapped() && widget.is_sensitive())
        .collect();
    for class in ["now-playing-back", "player-selected", "player-primary"] {
        assert!(buttons.iter().any(|button| button.has_css_class(class)));
    }
    check_button_motion(window, player, "now-playing-controls-motion", &buttons);
}

fn check_button_motion(
    window: &adw::ApplicationWindow,
    player: &NowPlayingBar,
    name: &str,
    controls: &[gtk4::Widget],
) {
    let hit_regions = || {
        controls
            .iter()
            .map(|button| {
                let bounds = button.compute_bounds(window).unwrap();
                (bounds.x(), bounds.y(), bounds.width(), bounds.height())
            })
            .collect::<Vec<_>>()
    };
    let initial = hit_regions();
    let change_state = |frame| {
        for button in controls {
            match frame {
                1 => button.set_state_flags(gtk4::StateFlags::PRELIGHT, false),
                5 => button.set_state_flags(gtk4::StateFlags::ACTIVE, false),
                8 => {
                    button.unset_state_flags(gtk4::StateFlags::ACTIVE | gtk4::StateFlags::PRELIGHT)
                }
                _ => {}
            }
        }
        assert_eq!(hit_regions(), initial);
        if frame == 8 {
            player.update_now_playing_button_icon(Status::Paused);
        }
    };
    if capture_directory(name).is_some() {
        record_motion_steps(window, name, change_state);
    } else {
        for frame in [1, 5, 8] {
            change_state(frame);
            pump_for(Duration::from_millis(50));
        }
    }
    for button in controls {
        button.unset_state_flags(gtk4::StateFlags::PRELIGHT | gtk4::StateFlags::ACTIVE);
    }
    assert_eq!(hit_regions(), initial);
    player.update_now_playing_button_icon(Status::Playing);
}

fn record_motion(window: &adw::ApplicationWindow, name: &str, advance: impl FnOnce()) {
    let mut advance = Some(advance);
    record_motion_steps(window, name, |_| {
        if let Some(advance) = advance.take() {
            advance();
        }
    });
}

fn record_motion_steps(window: &adw::ApplicationWindow, name: &str, mut advance: impl FnMut(u32)) {
    let Some(output) = capture_directory(name) else {
        advance(1);
        return;
    };
    let folder = output.join("motion");
    std::fs::create_dir_all(&folder).unwrap();
    pump_for(Duration::from_millis(55));
    let mut frames = vec![capture_window(window)];
    for frame in 1..=12 {
        advance(frame);
        pump_for(Duration::from_millis(12));
        frames.push(capture_window(window));
    }
    for (frame, texture) in frames.iter().enumerate() {
        texture
            .save_to_png(folder.join(format!("{name}-{frame:02}.png")))
            .unwrap();
    }
}

fn check_scroll_under_glass(
    window: &adw::ApplicationWindow,
    shell: &AppShell,
    albums: &[AlbumSimple],
    save: &impl Fn(&str),
) {
    shell.albums_page.borrow_mut().load(
        (0..5)
            .flat_map(|group| {
                albums.iter().cloned().map(move |mut album| {
                    album.id = format!("{group}-{}", album.id);
                    album.title = format!("{} · {}", album.title, group + 1);
                    album
                })
            })
            .collect(),
    );
    pump_for(Duration::from_millis(100));
    let toolbar = &shell.content;
    let grid = descendants(shell.stack.upcast_ref())
        .into_iter()
        .find(|widget| widget.is_mapped() && widget.is::<gtk4::GridView>())
        .and_downcast::<gtk4::GridView>()
        .unwrap();
    assert!(toolbar.is_extend_content_to_top_edge());
    let bounds = grid.compute_bounds(window).unwrap();
    let global = visible_header(window).compute_bounds(window).unwrap();
    let header_glass = widgets_with_class(window, "library-header-surface").remove(0);
    let header = header_glass.compute_bounds(window).unwrap();
    assert!(bounds.y() >= global.y() + global.height() - 1.0);
    assert!(bounds.y() < header.y() + header.height());
    #[allow(deprecated)]
    let padding = grid.style_context().padding();
    assert!(
        i32::from(padding.top()) >= toolbar.top_bar_height(),
        "{padding:?}"
    );
    assert!(padding.bottom() > 0, "{padding:?}");

    let scroll = grid.vadjustment().unwrap();
    scroll.set_value(scroll.lower());
    pump_for(Duration::from_millis(60));
    assert!(!header_glass.has_css_class("scrolled-tools"));
    let last = scroll.upper() - scroll.page_size();
    assert!(
        last > 400.0,
        "fixture must have more than one view of albums"
    );
    let player = widgets_with_class(window, "player-bar").remove(0);
    // The global bar is outside the scroll area. Probe the local material
    // both under the title and under the filter/sort controls.
    let gap = gtk4::graphene::Rect::new(
        header.x(),
        header.y(),
        header.width() * 0.32,
        header.height(),
    );
    let player_bounds = player.compute_bounds(window).unwrap();
    assert!(player_bounds.y() < bounds.y() + bounds.height());
    let covers = || widgets_with_class(window, "library-cover");
    let first = covers()[0].compute_bounds(window).unwrap();
    let top = bounds.y() + f32::from(padding.top());
    assert!(first.y() >= top - 1.0, "{first:?} above scroll start {top}");
    visible_album_columns(window);
    save("frosted-scroll-start");
    record_motion_steps(window, "scroll-under-glass", |frame| {
        scroll.set_value(f64::from(frame) * 17.0);
        pump_for(Duration::from_millis(10));
        visible_album_columns(window);
    });
    let heading_bounds = shell.filter_entry.compute_bounds(window).unwrap();
    // Sample the part of the player above the edge fade, where a cover must
    // still contribute to the backdrop instead of only crossing the veil.
    let player_sample = gtk4::graphene::Rect::new(
        player_bounds.x(),
        player_bounds.y(),
        player_bounds.width(),
        player_bounds.height() * 0.48,
    );
    let find_probe = |surface| {
        (-80..=240).step_by(10).find_map(|shift| {
            scroll.set_value(f64::from(first.y() - header.y()) + f64::from(shift));
            pump_for(Duration::from_millis(32));
            let covers = covers();
            let regions = probe_regions(window, surface, &covers);
            (!regions.is_empty()).then_some((covers, regions))
        })
    };
    assert!(find_probe(gap).is_some());
    assert!(header_glass.has_css_class("scrolled-tools"));
    visible_album_columns(window);
    save("frosted-scroll-overlapping-glass");
    if window.state_flags().contains(gtk4::StateFlags::BACKDROP) {
        save("frosted-inactive");
    } else {
        window.set_state_flags(gtk4::StateFlags::BACKDROP, false);
        save("frosted-inactive");
        window.unset_state_flags(gtk4::StateFlags::BACKDROP);
    }
    for (name, surface, sample) in [
        ("local title", &header_glass, gap),
        ("library tools", &header_glass, heading_bounds),
        ("player", &player, player_sample),
    ] {
        let (covers, regions) =
            find_probe(sample).unwrap_or_else(|| panic!("a visible cover must intersect {name}"));
        check_live_blur(window, &covers, &regions, surface, name);
    }
    let last_title = format!("{} · 5", albums.last().unwrap().title);
    wait_for("last album is visible above the floating player", || {
        // GridView can revise its estimated scroll extent after rebinding tiles.
        let end = scroll.upper() - scroll.page_size();
        if (scroll.value() - end).abs() > 0.5 {
            scroll.set_value(end);
            return false;
        }
        let player_top = player.compute_bounds(window).unwrap().y();
        covers().iter().any(|cover| {
            cover
                .next_sibling()
                .and_downcast::<gtk4::Label>()
                .filter(|title| title.label() == last_title.as_str())
                .and_then(|title| title.next_sibling()?.compute_bounds(window))
                .is_some_and(|bounds| {
                    bounds.height() > 0.0
                        && bounds.y() >= top
                        && bounds.y() + bounds.height() <= player_top + 1.0
                })
        })
    });
    visible_album_columns(window);
    save("frosted-scroll-end");
    shell.albums_page.borrow_mut().load(albums.to_vec());
    pump_for(Duration::from_millis(60));
    visible_album_columns(window);
}

fn probe_regions(
    window: &adw::ApplicationWindow,
    surface: gtk4::graphene::Rect,
    covers: &[gtk4::Widget],
) -> Vec<(f32, f32, f32, f32)> {
    covers
        .iter()
        .filter_map(|cover| {
            let cover = cover.compute_bounds(window)?;
            let left = cover.x().max(surface.x() + 16.0) + 2.0;
            let right = (cover.x() + cover.width()).min(surface.x() + surface.width() - 16.0) - 2.0;
            let top = cover.y().max(surface.y() + 4.0) + 2.0;
            let bottom =
                (cover.y() + cover.height()).min(surface.y() + surface.height() - 4.0) - 2.0;
            (right - left >= 38.0 && bottom - top >= 7.0).then_some((left, right, top, bottom))
        })
        .collect()
}

fn check_live_blur(
    window: &adw::ApplicationWindow,
    covers: &[gtk4::Widget],
    regions: &[(f32, f32, f32, f32)],
    surface: &gtk4::Widget,
    area: &str,
) {
    let bounds = surface.compute_bounds(window).unwrap();
    let header = surface.has_css_class("design-header-surface");
    // WidgetPaintable includes the X11 decoration in a window snapshot.
    // Probe at 1:1 in the client coordinates used by compute_bounds instead.
    let client = window.content().unwrap();
    assert_eq!(
        (client.width(), client.height()),
        (window.width(), window.height())
    );
    let before_artwork = capture_widget(&client);
    let stripes = (0..64)
        .flat_map(|y| {
            (0..64).flat_map(move |x| {
                let light = (x / 4) % 2 == 0;
                let (r, g, b) = match (light, y < 32) {
                    (true, true) => (252, 245, 111),
                    (true, false) => (97, 234, 246),
                    (false, _) => (2, 8, 24),
                };
                [r, g, b, 255]
            })
        })
        .collect::<Vec<_>>();
    let artwork = gdk::MemoryTexture::new(
        64,
        64,
        gdk::MemoryFormat::R8g8b8a8,
        &glib::Bytes::from_owned(stripes),
        64 * 4,
    );
    for cover in covers {
        cover
            .first_child()
            .unwrap()
            .last_child()
            .and_downcast::<gtk4::Picture>()
            .unwrap()
            .set_paintable(Some(&artwork));
    }
    wait_for_window_paint(window);
    let native = window.has_css_class("native-glass");
    if native {
        let filtered = capture_widget(&client);
        if area == "local title" {
            let was_inactive = window.state_flags().contains(gtk4::StateFlags::BACKDROP);
            if was_inactive {
                window.unset_state_flags(gtk4::StateFlags::BACKDROP);
            } else {
                window.set_state_flags(gtk4::StateFlags::BACKDROP, false);
            }
            assert_ne!(
                surface.state_flags().contains(gtk4::StateFlags::BACKDROP),
                was_inactive
            );
            wait_for_window_paint(window);
            let opposite = stripe_contrast(&capture_widget(&client), regions);
            let initial = stripe_contrast(&filtered, regions);
            eprintln!("Frosted backdrop stripe contrast: {initial} and {opposite}");
            assert!(
                (initial - opposite).abs() < 0.25,
                "blur changed with window focus"
            );
            if was_inactive {
                window.set_state_flags(gtk4::StateFlags::BACKDROP, false);
            } else {
                window.unset_state_flags(gtk4::StateFlags::BACKDROP);
            }
        }
        // Keep the material, clip and layout identical while isolating the filter.
        let comparison = gtk4::CssProvider::new();
        comparison.load_from_string(".probe-unfiltered { backdrop-filter: none; }");
        let display = WidgetExt::display(window);
        gtk4::style_context_add_provider_for_display(
            &display,
            &comparison,
            gtk4::STYLE_PROVIDER_PRIORITY_APPLICATION + 2,
        );
        surface.add_css_class("probe-unfiltered");
        wait_for_window_paint(window);
        let fallback = capture_widget(&client);
        surface.remove_css_class("probe-unfiltered");
        gtk4::style_context_remove_provider_for_display(&display, &comparison);
        check_glass_clip(&filtered, &fallback, bounds, header);
        check_bottom_edge(&before_artwork, &filtered);
        if area == "local title" {
            window.remove_css_class("native-glass");
            wait_for("opaque fallback after its material transition", || {
                wait_for_window_paint(window);
                stripe_contrast(&capture_widget(&client), regions) < 0.5
            });
            window.add_css_class("native-glass");
        }
        let filtered = stripe_contrast(&filtered, regions);
        let fallback = stripe_contrast(&fallback, regions);
        eprintln!(
            "Rendered Frosted {area} stripe contrast, filtered {filtered} versus fallback {fallback}"
        );
        assert!(
            filtered < fallback * if header { 0.80 } else { 0.92 },
            "{area}: {filtered} vs {fallback}"
        );
    }
}

fn check_glass_clip(
    filtered: &gdk::Texture,
    fallback: &gdk::Texture,
    surface: gtk4::graphene::Rect,
    top_only: bool,
) {
    let (filtered_pixels, filtered_stride) = rgba_pixels(filtered);
    let (fallback_pixels, fallback_stride) = rgba_pixels(fallback);
    let corners = [surface.y() + 2.0, surface.y() + surface.height() - 4.0];
    // The top material meets the content along its full bottom edge.
    let corners = if top_only {
        &corners[..1]
    } else {
        &corners[..]
    };
    for x in [surface.x() + 2.0, surface.x() + surface.width() - 4.0] {
        for &y in corners {
            let [x, y] = [x, y].map(|coord| num_traits::cast::<_, usize>(coord).unwrap());
            for row in y..y + 3 {
                for column in x..x + 3 {
                    let before = row * filtered_stride + column * 4;
                    let after = row * fallback_stride + column * 4;
                    assert!(
                        filtered_pixels[before].abs_diff(fallback_pixels[after]) <= 2,
                        "blur extends outside the rounded corner at ({column}, {row})"
                    );
                }
            }
        }
    }
}

fn check_bottom_edge(before: &gdk::Texture, after: &gdk::Texture) {
    let (before_pixels, before_stride) = rgba_pixels(before);
    let (after_pixels, after_stride) = rgba_pixels(after);
    let width = usize::try_from(after.width()).unwrap();
    let height = usize::try_from(after.height()).unwrap();
    // Measure the artwork's influence at the edge, including on renderers
    // whose dithering produces horizontal differences in a neutral gradient.
    let left = width / 4;
    let right = width - left;
    let mut difference = 0_u32;
    for row in height - 6..height - 2 {
        for column in left..right {
            for channel in 0..3 {
                let before = before_pixels[row * before_stride + column * 4 + channel];
                let after = after_pixels[row * after_stride + column * 4 + channel];
                difference += u32::from(before.abs_diff(after));
            }
        }
    }
    let samples = 12 * (right - left);
    assert!(
        usize::try_from(difference).unwrap() <= samples,
        "artwork changed the bottom edge ({difference}/{samples})"
    );
}

fn rgba_pixels(texture: &gdk::Texture) -> (glib::Bytes, usize) {
    let mut downloader = gdk::TextureDownloader::new(texture);
    downloader.set_format(gdk::MemoryFormat::R8g8b8a8);
    downloader.download_bytes()
}

fn stripe_contrast(texture: &gdk::Texture, rectangles: &[(f32, f32, f32, f32)]) -> f64 {
    let (pixels, stride) = rgba_pixels(texture);
    let pixels = pixels.as_ref();
    let mut contrast = 0_u64;
    let mut edges = 0_u32;
    for &(left, right, top, bottom) in rectangles {
        let [left, right, top, bottom] =
            [left, right, top, bottom].map(|coord| num_traits::cast::<_, usize>(coord).unwrap());
        for y in top..bottom {
            for x in left..right {
                let pixel = y * stride + x * 4;
                contrast += u64::from(pixels[pixel].abs_diff(pixels[pixel + 4]));
                edges += 1;
            }
        }
    }
    num_traits::cast::<_, f64>(contrast).unwrap() / f64::from(edges)
}

fn check_preferences(window: &adw::ApplicationWindow, shell: &AppShell, save: &impl Fn(&str)) {
    let (width, height) = (window.width(), window.height());
    resize_fixture(window, 640, 500);
    assert!(WidgetExt::activate_action(window, "app.preferences", None).is_ok());
    let dialog = || {
        window
            .visible_dialog()
            .and_downcast::<adw::PreferencesDialog>()
    };
    wait_for("Frosted preferences mapped", || {
        dialog().is_some_and(|dialog| is_mapped_in(&dialog, window))
    });
    let dialog = dialog().unwrap();
    assert_mapped_in(&dialog, window);
    dialog.set_visible_page_name("general");
    wait_for("general application actions", || {
        descendants(dialog.upcast_ref()).iter().any(|widget| {
            widget
                .downcast_ref::<adw::ActionRow>()
                .is_some_and(|row| row.title() == "Quit")
        })
    });
    let rows = descendants(dialog.upcast_ref());
    for title in [
        "General",
        "Appearance",
        "Layout",
        "Playback",
        "Storage",
        "Graphics",
    ] {
        assert!(
            rows.iter().any(|widget| {
                widget
                    .downcast_ref::<gtk4::Label>()
                    .is_some_and(|label| label.text() == title && is_mapped_in(label, window))
            }),
            "Preferences category {title} is clipped or absent"
        );
    }
    for (title, action) in [
        ("Qobuz Account", "app.account"),
        ("About Qobine Plasma", "app.about"),
        ("Keyboard Shortcuts", "app.shortcuts"),
        ("Quit", "app.exit"),
    ] {
        assert!(rows.iter().any(|widget| {
            widget.downcast_ref::<adw::ActionRow>().is_some_and(|row| {
                row.title() == title
                    && row.action_name().as_deref() == Some(action)
                    && is_mapped_in(row, window)
            })
        }));
    }
    for name in ["appearance", "layout", "playback", "storage", "graphics"] {
        dialog.set_visible_page_name(name);
        assert_eq!(dialog.visible_page_name().as_deref(), Some(name));
    }
    dialog.set_visible_page_name("layout");
    pump_for(Duration::from_millis(450));
    save("frosted-preferences");
    dialog.close();
    wait_for("preferences closed", || !dialog.is_mapped());
    resize_fixture(window, width, height);

    assert!(
        !descendants(shell.root.upcast_ref())
            .iter()
            .any(|widget| widget.has_css_class("navigation-menu"))
    );
}

fn artwork_layer(window: &adw::ApplicationWindow) -> gtk4::Picture {
    descendants(window.upcast_ref())
        .into_iter()
        .find(|widget| widget.has_css_class("now-playing-artwork-blur"))
        .and_downcast()
        .unwrap()
}

fn check_stage_controls(
    window: &adw::ApplicationWindow,
    player: &NowPlayingBar,
    tracks: &Tracklist,
    long_title: &Tracklist,
    save: &impl Fn(&str),
) {
    let shell = widgets_with_class(window, "stage-player-shell").remove(0);
    let footer = widgets_with_class(window, "now-playing-footer").remove(0);
    let back = widgets_with_class(window, "now-playing-back").remove(0);
    let queue_button = widgets_with_class(window, "stage-queue-toggle")
        .remove(0)
        .downcast::<gtk4::ToggleButton>()
        .unwrap();
    let panel_open = || !widgets_with_class(window, "stage-queue").is_empty();
    let columns = widgets_with_class(window, "stage-columns").remove(0);
    let cover = columns.first_child().unwrap();
    let title = descendants(&columns)
        .into_iter()
        .find(|widget| widget.has_css_class("title-1"))
        .and_downcast::<gtk4::Label>()
        .unwrap();
    assert!(
        !descendants(&columns)
            .iter()
            .any(|widget| widget.has_css_class("detail-kind"))
    );
    let anchors = || {
        let rect = cover.compute_bounds(window).unwrap();
        let text = title.compute_bounds(window).unwrap();
        (rect, text.x(), text.y())
    };
    let before = footer.compute_bounds(window).unwrap();
    check_centered_stage(window);
    let original_anchors = anchors();
    assert_mapped_in(&footer, window);
    let was_inactive = window.state_flags().contains(gtk4::StateFlags::BACKDROP);
    window.unset_state_flags(gtk4::StateFlags::BACKDROP);
    window.set_focus_visible(false);
    back.grab_focus();
    wait_for("stage player becomes idle", || {
        !shell.has_css_class("stage-player-active")
    });
    pump_for(Duration::from_millis(280));
    save("frosted-stage-idle");
    player.update(long_title);
    set_fixture_cover(player, &fixture_art(0));
    wait_for_window_paint(window);
    assert_eq!(anchors(), original_anchors);
    assert!(title.layout().line_count() > 1);
    assert!(title.text().starts_with("Twilight"));
    save("frosted-stage-long");

    let before_frames = window.frame_clock().map(|clock| clock.frame_counter());
    pump_for(Duration::from_millis(500));
    if let Some((before, after)) =
        before_frames.zip(window.frame_clock().map(|clock| clock.frame_counter()))
    {
        eprintln!("Immersive stage idle: {} frames in 500 ms", after - before);
    }
    stage_key(window, gdk::Key::Tab);
    window.set_focus_visible(true);
    assert!(queue_button.grab_focus());
    wait_for("stage player responds to keyboard focus", || {
        shell.has_css_class("stage-player-active")
    });
    pump_for(Duration::from_millis(280));
    save("frosted-stage-focus");
    assert_eq!(footer.compute_bounds(window).unwrap(), before);
    // GTK keeps focus after mouse use even when the focus ring is no longer visible.
    // The same focused player control must nevertheless stop holding the material.
    stage_pointer_press(window);
    assert!(
        window.gets_focus_visible(),
        "retained GTK keyboard focus hint"
    );
    wait_for("player returns to idle with retained mouse focus", || {
        !shell.has_css_class("stage-player-active")
    });
    assert!(GtkWindowExt::focus(window).as_ref() == Some(queue_button.upcast_ref()));
    back.grab_focus();

    let slot = widgets_with_class(window, "stage-queue-slot").remove(0);
    let motion = slot
        .observe_controllers()
        .iter::<glib::Object>()
        .filter_map(Result::ok)
        .find_map(|controller| controller.downcast::<gtk4::EventControllerMotion>().ok())
        .unwrap();
    let enter = || motion.emit_by_name::<()>("enter", &[&4.0, &6.0]);
    let leave = || motion.emit_by_name::<()>("leave", &[]);
    enter();
    wait_for("queue opens after hover", panel_open);
    let hint = widgets_with_class(window, "stage-queue-hint").remove(0);
    assert_eq!(hint.tooltip_text().as_deref(), Some("Close playback queue"));
    assert!(stage_escape(window));
    wait_for("Escape closes hovered queue", || !panel_open());
    pump_for(Duration::from_millis(330));
    assert!(
        !panel_open(),
        "hover must not immediately reopen the dismissed panel"
    );
    leave();
    enter();
    wait_for("queue reopens after leaving and re-entering", panel_open);
    leave();
    wait_for("queue hides after pointer leaves", || !panel_open());
    assert_eq!(hint.tooltip_text().as_deref(), Some("Show playback queue"));

    let hint = widgets_with_class(window, "stage-queue-hint")
        .remove(0)
        .downcast::<gtk4::Button>()
        .unwrap();
    stage_pointer_press(window);
    assert!(hint.grab_focus());
    hint.emit_clicked();
    wait_for("queue opens from the pointer hint", panel_open);
    assert!(GtkWindowExt::focus(window).as_ref() == Some(hint.upcast_ref()));
    wait_for("hint click does not pin the queue", || !panel_open());

    stage_key(window, gdk::Key::Tab);
    assert!(queue_button.grab_focus());
    queue_button.emit_clicked();
    wait_for("queue opens by button", panel_open);
    let panel = widgets_with_class(window, "stage-queue").remove(0);
    let pin = widgets_with_class(window, "stage-queue-pin")
        .remove(0)
        .downcast::<gtk4::ToggleButton>()
        .unwrap();
    wait_for("queue animation settles within window", || {
        is_mapped_in(&panel, window)
            && panel
                .compute_bounds(window)
                .is_some_and(|bounds| bounds.width() >= 269.0)
    });
    pump_for(Duration::from_millis(900));
    assert!(panel_open(), "keyboard focus holds the queue");
    let reserved_anchors = anchors();
    check_centered_stage(window);
    let panel_x = panel.compute_bounds(window).unwrap().x();
    let text = title.compute_bounds(window).unwrap();
    assert!(
        text.x() + text.width() <= panel_x + 1.0,
        "{text:?} intersects queue at {panel_x}"
    );
    assert!(reserved_anchors.0.x() + reserved_anchors.0.width() <= panel_x);
    let duration = descendants(&panel)
        .into_iter()
        .find(|widget| widget.has_css_class("stage-queue-duration"))
        .and_downcast::<gtk4::Label>()
        .unwrap();
    assert_mapped_in(&duration, window);
    assert!(!duration.layout().is_ellipsized());
    let mut switched = tracks.clone();
    switched.skip_to_track(1);
    player.update_progress(&Duration::from_secs(31));
    player.update(&switched);
    assert_eq!(
        super::super::super::now_playing_bar::fixture_progress(player),
        0.0
    );
    wait_for("queue marks the new title", || {
        let icons = widgets_with_class(window, "queue-current-icon");
        icons.len() == 1
            && icons[0]
                .parent()
                .and_then(|row| row.last_child())
                .and_downcast::<gtk4::Label>()
                .zip(switched.current_track())
                .is_some_and(|(label, track)| {
                    label.text() == track.title && title.text() == track.title
                })
    });
    player.update(tracks);
    set_fixture_cover(player, &fixture_art(0));
    wait_for_window_paint(window);
    assert_eq!(anchors(), reserved_anchors);
    pin.set_active(true);
    back.grab_focus();
    pump_for(Duration::from_millis(900));
    assert!(panel_open());
    assert_eq!(footer.compute_bounds(window).unwrap(), before);
    assert!(!stage_escape(window));
    pin.set_active(false);
    wait_for("unpinned queue closes and restores the stage", || {
        !panel_open() && anchors() == original_anchors
    });
    if was_inactive {
        window.set_state_flags(gtk4::StateFlags::BACKDROP, false);
    }
}

fn stage_escape(window: &adw::ApplicationWindow) -> bool {
    stage_key(window, gdk::Key::Escape)
}

fn stage_controller<T: IsA<gtk4::EventController> + IsA<glib::Object>>(
    window: &adw::ApplicationWindow,
) -> T {
    let view = widgets_with_class(window, "stage-view").remove(0);
    view.observe_controllers()
        .iter::<glib::Object>()
        .filter_map(Result::ok)
        .find_map(|controller| controller.downcast::<T>().ok())
        .unwrap()
}

fn stage_pointer_press(window: &adw::ApplicationWindow) {
    stage_controller::<gtk4::GestureClick>(window)
        .emit_by_name::<()>("pressed", &[&1i32, &4.0, &6.0]);
}

fn stage_key(window: &adw::ApplicationWindow, key: gdk::Key) -> bool {
    let controller = stage_controller::<gtk4::EventControllerKey>(window);
    controller.emit_by_name("key-pressed", &[&key, &0u32, &gdk::ModifierType::empty()])
}

fn queue_fixture() -> Tracklist {
    let mut tracks = Tracklist::default();
    for index in 0..64 {
        tracks.push_track(Track {
            id: index + 100,
            title: format!("North Sea Archive · Recording {index:02}"),
            artist_name: Some("Northern Lights".into()),
            duration_seconds: 210,
            ..Default::default()
        });
    }
    tracks.skip_to_track(27);
    tracks
}

fn check_regular_queue_position(
    window: &adw::ApplicationWindow,
    shell: &AppShell,
    original: &Tracklist,
) {
    let mut tracks = queue_fixture();
    shell.queue_page.load(&tracks);
    let regular = shell.queue_page.widget();
    wait_for("regular queue shows the longer list", || {
        regular.is_mapped() && shell.queue_page.rendered_rows() == 64
    });
    let scroller = regular
        .first_child()
        .and_downcast::<gtk4::ScrolledWindow>()
        .unwrap();
    let list = scroller
        .child()
        .and_downcast::<gtk4::Viewport>()
        .unwrap()
        .child()
        .and_downcast::<gtk4::ListBox>()
        .unwrap();
    let row = list.row_at_index(28).unwrap();
    let scroll = scroller.vadjustment();
    wait_for("regular queue gets a scroll range for 64 items", || {
        scroll.upper() - scroll.page_size() > 900.0
    });
    scroll.set_value((scroll.upper() - scroll.page_size()) * 0.43);
    wait_for_window_paint(window);
    let before = scroll.value();
    assert!(before > 400.0);
    tracks.skip_to_track(28);
    shell.queue_page.load(&tracks);
    let next = tracks.next_position(true).unwrap();
    tracks.skip_to_track(next);
    shell.queue_page.load(&tracks);
    wait_for_window_paint(window);
    assert_eq!(scroll.value(), before);
    assert_eq!(list.row_at_index(28).as_ref(), Some(&row));
    assert!(
        list.row_at_index(29)
            .unwrap()
            .has_css_class("current-track")
    );
    shell.queue_page.load(original);
    assert!(row.parent().is_none());
}

fn check_queue_position(
    window: &adw::ApplicationWindow,
    player: &NowPlayingBar,
    original: &Tracklist,
    save: &impl Fn(&str),
) {
    let tracks = queue_fixture();
    player.update(&tracks);
    set_fixture_cover(player, &fixture_art(0));
    let hint = widgets_with_class(window, "stage-queue-hint")
        .remove(0)
        .downcast::<gtk4::Button>()
        .unwrap();
    assert_mapped_in(&hint, window);
    let star = widgets_with_class(window, "stage-favorite")
        .remove(0)
        .downcast::<gtk4::Button>()
        .unwrap();
    assert_mapped_in(&star, window);
    assert_eq!(
        star.icon_name().as_deref(),
        Some("qobine-frosted-star-outline-symbolic")
    );
    let theme = gtk4::IconTheme::for_display(&WidgetExt::display(window));
    assert!(theme.has_icon("qobine-frosted-star-outline-symbolic"));
    assert_eq!(hint.tooltip_text().as_deref(), Some("Show playback queue"));
    save("now-playing-queue-edge");
    hint.emit_clicked();
    wait_for("the queue finishes opening before scrolling", || {
        let slot = hint.parent().unwrap();
        slot.first_child()
            .and_downcast::<gtk4::Revealer>()
            .is_some_and(|reveal| reveal.is_child_revealed())
    });
    let pin = widgets_with_class(window, "stage-queue-pin")
        .remove(0)
        .downcast::<gtk4::ToggleButton>()
        .unwrap();
    pin.set_active(true);
    wait_for_window_paint(window);
    let panel = widgets_with_class(window, "stage-queue").remove(0);
    let list = descendants(&panel)
        .into_iter()
        .find_map(|widget| widget.downcast::<gtk4::ListView>().ok())
        .unwrap();
    let scroll = list
        .ancestor(gtk4::ScrolledWindow::static_type())
        .and_downcast::<gtk4::ScrolledWindow>()
        .unwrap()
        .vadjustment();
    wait_for("Now Playing queue gets a scroll range for 64 items", || {
        scroll.upper() - scroll.page_size() > 900.0
    });
    let model = list
        .model()
        .and_downcast::<gtk4::SingleSelection>()
        .unwrap();
    assert!(list.grab_focus());
    list.scroll_to(
        28,
        gtk4::ListScrollFlags::FOCUS | gtk4::ListScrollFlags::SELECT,
        None,
    );
    wait_for_window_paint(window);
    list.scroll_to(30, gtk4::ListScrollFlags::NONE, None);
    wait_for_window_paint(window);
    let focus = gtk4::prelude::RootExt::focus(window).unwrap();
    let before = scroll.value();
    assert!(before > 400.0);
    assert!(focus == *list.upcast_ref::<gtk4::Widget>() || focus.is_ancestor(&list));
    let marked = || {
        widgets_with_class(window, "stage-queue-row")
            .into_iter()
            .find(|row| row.has_css_class("current-track"))
            .and_then(|row| row.first_child())
            .and_then(|headline| headline.last_child())
            .and_downcast::<gtk4::Label>()
            .map(|label| label.text())
    };
    let selected = model.selected_item().unwrap();
    let inserts = Rc::new(Cell::new(0));
    model.connect_items_changed({
        let inserts = inserts.clone();
        move |_, _, _, _| inserts.set(inserts.get() + 1)
    });
    let mut pressed = tracks.clone();
    record_queue_clip(window, |frame| {
        if frame == 5 {
            pressed.skip_to_track(28);
        } else if frame == 13 {
            let next = pressed.next_position(true).unwrap();
            pressed.skip_to_track(next);
        } else if frame == 24 {
            pin.set_active(false);
            hint.emit_clicked();
            return;
        } else {
            return;
        }
        player.update(&pressed);
        wait_for_window_paint(window);
        assert_eq!(scroll.value(), before);
        assert_eq!(
            marked().as_deref(),
            pressed.current_track().map(|track| track.title.as_str())
        );
        assert_eq!(model.selected_item().as_ref(), Some(&selected));
        assert_eq!(gtk4::prelude::RootExt::focus(window).as_ref(), Some(&focus));
        if frame == 13 {
            save("now-playing-queue-scrolled");
        }
    });
    assert_eq!(inserts.get(), 0);
    wait_for("the queue closes after the title change", || {
        !pin.is_mapped()
    });
    player.update(original);
    assert!(
        inserts.get() > 0,
        "queue replacement must update the list model"
    );
}

fn record_queue_clip(window: &adw::ApplicationWindow, mut change: impl FnMut(u32)) {
    let Some(output) = capture_directory("queue-corrections") else {
        for frame in [5, 13, 24] {
            change(frame);
        }
        return;
    };
    let file = std::fs::File::create(output.join("queue-corrections.gif")).unwrap();
    let mut encoder = image::codecs::gif::GifEncoder::new_with_speed(file, 15);
    encoder
        .set_repeat(image::codecs::gif::Repeat::Infinite)
        .unwrap();
    let frames: Vec<_> = (0..34)
        .map(|frame| {
            change(frame);
            pump_for(Duration::from_millis(32));
            capture_window(window)
        })
        .collect();
    for texture in frames {
        let width = u32::try_from(texture.width()).unwrap();
        let height = u32::try_from(texture.height()).unwrap();
        let mut downloader = gdk::TextureDownloader::new(&texture);
        downloader.set_format(gdk::MemoryFormat::R8g8b8a8);
        let (bytes, stride) = downloader.download_bytes();
        let row_length = usize::try_from(width).unwrap() * 4;
        let pixels = bytes
            .as_ref()
            .chunks(stride)
            .flat_map(|row| row.iter().take(row_length).copied())
            .collect();
        let frame = image::RgbaImage::from_raw(width, height, pixels).unwrap();
        let frame = image::imageops::resize(
            &frame,
            width * 3 / 4,
            height * 3 / 4,
            image::imageops::FilterType::Triangle,
        );
        encoder
            .encode_frame(image::Frame::from_parts(
                frame,
                0,
                0,
                image::Delay::from_numer_denom_ms(90, 1),
            ))
            .unwrap();
    }
}

fn check_minimum_stage_queue(
    window: &adw::ApplicationWindow,
    player: &NowPlayingBar,
    long_title: &Tracklist,
) {
    let footer = widgets_with_class(window, "now-playing-footer").remove(0);
    let bounds = footer.compute_bounds(window).unwrap();
    let queue_button = widgets_with_class(window, "stage-queue-toggle")
        .remove(0)
        .downcast::<gtk4::ToggleButton>()
        .unwrap();
    queue_button.emit_clicked();
    wait_for("narrow queue and footer are usable", || {
        widgets_with_class(window, "stage-queue")
            .iter()
            .any(|panel| {
                is_mapped_in(panel, window)
                    && panel
                        .compute_bounds(window)
                        .is_some_and(|bounds| bounds.width() >= 269.0)
                    && panel.compute_bounds(window).unwrap().y()
                        + num_traits::cast::<_, f32>(panel.height()).unwrap()
                        <= bounds.y()
            })
    });
    let panel = widgets_with_class(window, "stage-queue").remove(0);
    let fade = panel
        .ancestor(gtk4::Revealer::static_type())
        .and_downcast::<gtk4::Revealer>()
        .unwrap();
    let slide = fade
        .ancestor(gtk4::Revealer::static_type())
        .and_downcast::<gtk4::Revealer>()
        .unwrap();
    assert_eq!(fade.transition_duration(), 0);
    assert_eq!(slide.transition_duration(), 0);
    let metadata = widgets_with_class(window, "stage-metadata-viewport").remove(0);
    let bounds_columns = metadata.compute_bounds(window).unwrap();
    assert!(
        bounds_columns.x() + bounds_columns.width() <= panel.compute_bounds(window).unwrap().x()
    );
    check_centered_stage(window);
    let artwork = widgets_with_class(window, "player-cover").remove(0);
    let before = artwork.compute_bounds(window).unwrap();
    player.update(long_title);
    wait_for_window_paint(window);
    let metadata = widgets_with_class(window, "stage-metadata-viewport")
        .remove(0)
        .downcast::<gtk4::ScrolledWindow>()
        .unwrap();
    let scroll = metadata.vadjustment();
    let end = scroll.upper() - scroll.page_size();
    assert!(
        end > scroll.lower(),
        "long metadata needs vertical scrolling"
    );
    scroll.set_value(end);
    wait_for_window_paint(window);
    assert!((scroll.value() - end).abs() <= 1.0);
    assert_eq!(artwork.compute_bounds(window).unwrap(), before);
    assert!(stage_escape(window));
    wait_for("Escape closes the narrow queue", || {
        widgets_with_class(window, "stage-queue").is_empty()
    });
    assert_eq!(footer.compute_bounds(window).unwrap(), bounds);
}

fn check_mask(layer: &gtk4::Picture) {
    let texture = layer.paintable().and_downcast::<gdk::Texture>().unwrap();
    assert_eq!((texture.width(), texture.height()), (768, 432));
    let mut downloader = gdk::TextureDownloader::new(&texture);
    downloader.set_format(gdk::MemoryFormat::R8g8b8a8);
    let (pixels, stride) = downloader.download_bytes();
    let alpha = |x: usize, y: usize| pixels.as_ref()[y * stride + x * 4 + 3];
    assert_eq!(alpha(0, 0), 0);
    assert_eq!(alpha(767, 431), 0);
    assert!(alpha(384, 216) > alpha(590, 216));
    assert!(alpha(590, 216) > alpha(758, 216));
    assert!(alpha(180, 95) > 40, "cover still reaches the diagonal");
    assert!(alpha(384, 416) < 30, "cover fades into the lower edge");
    assert_ne!(
        alpha(180, 216),
        alpha(587, 216),
        "horizontal fade is asymmetric"
    );
}

fn check_dock(shell: &AppShell, window: &adw::ApplicationWindow, compact: bool) {
    let dock = shell
        .sidebar
        .ancestor(adw::ToolbarView::static_type())
        .unwrap();
    let bounds = dock.compute_bounds(window).unwrap();
    let workspace = shell.root.compute_bounds(window).unwrap();
    assert!(bounds.height() + 80.0 < workspace.height(), "{bounds:?}");
    assert!((bounds.y() - workspace.y() - 12.0).abs() <= 2.0);
    eprintln!("Frosted dock compact={compact}: {bounds:?} in {workspace:?}");
    assert_eq!(bounds.width() < 88.0, compact);
    if !compact {
        let available: f32 = num_traits::cast(window.width()).unwrap();
        assert!(
            bounds.width() <= (available * 0.145).clamp(152.0, 252.0),
            "{bounds:?}"
        );
        let tracks = navigation::destination_row(&shell.sidebar, "tracks").unwrap();
        assert_eq!(tracks.tooltip_text().as_deref(), Some("Favorite Tracks"));
        let caption = descendants(tracks.upcast_ref())
            .into_iter()
            .filter_map(|widget| widget.downcast::<gtk4::Label>().ok())
            .find(|label| label.label() == "Favorites")
            .unwrap();
        assert_eq!(caption.layout().line_count(), 1);
        assert!(
            !caption.layout().is_ellipsized(),
            "favorite tracks label at {}px",
            caption.width()
        );
    }
}

fn check_dock_scroll(shell: &AppShell) {
    let scroller = shell
        .sidebar
        .ancestor(gtk4::ScrolledWindow::static_type())
        .and_downcast::<gtk4::ScrolledWindow>()
        .unwrap();
    let queue = navigation::destination_row(&shell.sidebar, "queue").unwrap();
    let scroll = scroller.vadjustment();
    scroll.set_value(scroll.upper());
    pump_for(Duration::from_millis(100));
    let bounds = queue.compute_bounds(&scroller).unwrap();
    let height: f32 = num_traits::cast(scroller.height()).unwrap();
    assert!(bounds.y() >= -1.0 && bounds.y() + bounds.height() <= height + 1.0);
    scroll.set_value(scroll.lower());
}

fn check_floating_player(window: &adw::ApplicationWindow) {
    let bar = descendants(window.upcast_ref())
        .into_iter()
        .find(|widget| widget.has_css_class("player-bar"))
        .unwrap();
    let bounds = bar.compute_bounds(window).unwrap();
    let width: f32 = num_traits::cast(window.width()).unwrap();
    assert!((12.0..=20.0).contains(&bounds.x()), "{bounds:?}");
    assert!((width - bounds.width() - 2.0 * bounds.x()).abs() < 5.0);
}

fn paint_track_rows(window: &adw::ApplicationWindow) {
    let rows = widgets_with_class(window, "current-track");
    assert_eq!(rows.len(), 1);
    let list = rows[0]
        .ancestor(gtk4::ScrolledWindow::static_type())
        .and_downcast::<gtk4::ScrolledWindow>()
        .unwrap();
    list.vadjustment().set_value(list.vadjustment().lower());
    pump_for(Duration::from_millis(100));
    paint_track_covers(&list);
}

fn paint_track_covers(list: &impl IsA<gtk4::Widget>) {
    let artwork = (0..8).map(fixture_art).collect::<Vec<_>>();
    for (index, frame) in descendants(list.upcast_ref())
        .into_iter()
        .filter(|widget| widget.has_css_class("track-list-cover"))
        .enumerate()
    {
        frame
            .last_child()
            .and_downcast::<gtk4::Picture>()
            .unwrap()
            .set_paintable(Some(&artwork[index % artwork.len()]));
    }
}

fn check_discover_dashboard(
    window: &adw::ApplicationWindow,
    shell: &AppShell,
    appearance: &Appearance,
    albums: &[controls_module::models::AlbumSimple],
    save: &impl Fn(&str),
) {
    shell.stack.set_visible_child_name("discover");
    set_fixture_layout(
        appearance,
        FROSTED_ID,
        NavigationMode::Standard,
        PlayerSize::Compact,
        false,
    );
    set_fixture_automatic_album_size(appearance);
    set_fixture_colors(appearance, ColorMode::Dark, EffectStrength::Strong);
    set_fixture_accent(appearance, Some(gdk::RGBA::parse("#86eed3").unwrap()));
    shell.discover_page.fixture_dashboard(&albums[..6]);
    let views = shell.discover_page.view_stack();
    let tabs = widgets_with_class(window, "discover-tabs").remove(0);
    let roots = Rc::new(Cell::new(0));
    let handler = tabs.connect_root_notify({
        let roots = roots.clone();
        move |_| roots.set(roots.get() + 1)
    });
    for (width, height, id, label, name) in [
        (640, 500, "discover-home", "Home", "phase4b-minimum"),
        (800, 600, "discover-home", "Home", "fusion-800"),
        (
            1024,
            768,
            "discover-selection",
            "Qobuz Selection",
            "fusion-1024",
        ),
        (
            1280,
            720,
            "discover-selection",
            "Qobuz Selection",
            "phase4b-qobuz-selection",
        ),
        (1536, 864, "discover-for-you", "For You", "phase4b-for-you"),
        (1920, 1080, "discover-home", "Home", "phase4b-home"),
    ] {
        resize_fixture(window, width, height);
        views.set_visible_child_name(id);
        let pane = views
            .visible_child()
            .and_downcast::<gtk4::ScrolledWindow>()
            .unwrap();
        pane.vadjustment().set_value(pane.vadjustment().lower());
        wait_for_window_paint(window);
        assert_mapped_in(&tabs, window);
        let selected: Vec<_> = descendants(&tabs)
            .into_iter()
            .filter_map(|widget| widget.downcast::<gtk4::ToggleButton>().ok())
            .filter(|button| button.is_active())
            .collect();
        assert_eq!(selected.len(), 1);
        assert!(
            descendants(selected[0].upcast_ref())
                .into_iter()
                .filter_map(|widget| widget.downcast::<gtk4::Label>().ok())
                .any(|title| title.label() == label)
        );

        match id {
            "discover-home" => {
                let playlist_row = widgets_with_class(window, "discover-home-playlists").remove(0);
                let scrollbar = playlist_row.last_child().unwrap();
                let carousel = scrollbar
                    .prev_sibling()
                    .and_downcast::<gtk4::ScrolledWindow>()
                    .unwrap();
                let cards = widgets_with_class(window, "discover-playlist-shortcut");
                let card = &cards[0];
                assert_mapped_in(card, window);
                let widths: Vec<_> = cards.iter().map(gtk4::Widget::width).collect();
                assert!(
                    widths.iter().all(|width| width.abs_diff(card.width()) <= 1),
                    "playlist card widths: {widths:?}"
                );
                let bounds = card.compute_bounds(&carousel).unwrap();
                assert!(
                    bounds.y() >= 0.0
                        && bounds.y() + bounds.height() + 5.0 <= carousel.height() as f32,
                    "playlist card must clear the bottom scroll strip: {bounds:?}"
                );
                if scrollbar.is_mapped() {
                    let bar = scrollbar.compute_bounds(&carousel).unwrap();
                    assert!(
                        bounds.y() + bounds.height() <= bar.y(),
                        "playlist card {bounds:?} overlaps horizontal scrollbar {bar:?}"
                    );
                }
                assert!(
                    descendants(&pane.clone().upcast())
                        .into_iter()
                        .filter_map(|widget| widget.downcast::<gtk4::Label>().ok())
                        .all(|label| label.label() != "Your library")
                );
                assert!(!widgets_with_class(window, "discover-artist-tile").is_empty());
                for portrait in widgets_with_class(window, "gallery-portrait") {
                    assert_eq!(portrait.width(), portrait.height());
                }
                for cover in widgets_with_class(window, "library-cover") {
                    assert_eq!(cover.width(), cover.height());
                }
            }
            "discover-for-you" => {
                let preferences = descendants(window.upcast_ref())
                    .into_iter()
                    .filter_map(|widget| widget.downcast::<gtk4::MenuButton>().ok())
                    .find(|button| button.icon_name().as_deref() == Some("qobine-filter-symbolic"))
                    .unwrap();
                assert_mapped_in(&preferences, window);
                assert_eq!(
                    preferences.tooltip_text().as_deref(),
                    Some("Preferred genres")
                );
                assert!(preferences.is_sensitive());
                assert!(gtk4::test_accessible_has_property(
                    &preferences,
                    gtk4::AccessibleProperty::Label
                ));
                assert!(!widgets_with_class(window, "discover-similar-albums").is_empty());
                assert!(!widgets_with_class(window, "discover-similar-artists").is_empty());
                assert!(widgets_with_class(window, "discover-empty").is_empty());
            }
            _ if width == 1024 => {
                set_fixture_colors(appearance, ColorMode::Light, EffectStrength::Strong);
                set_fixture_accent(appearance, Some(gdk::RGBA::parse("#405597").unwrap()));
            }
            _ => {
                set_fixture_colors(appearance, ColorMode::Dark, EffectStrength::Strong);
                set_fixture_accent(appearance, Some(gdk::RGBA::parse("#86eed3").unwrap()));
            }
        }

        if id != "discover-selection" {
            for (index, picture) in descendants(&pane.upcast())
                .into_iter()
                .filter_map(|widget| widget.downcast::<gtk4::Picture>().ok())
                .enumerate()
            {
                picture.set_paintable(Some(&fixture_art(index)));
            }
        }
        wait_for_window_paint(window);
        let expected = match width {
            1920 => 224,
            1536 => 184,
            _ => 150,
        };
        let pane = views.visible_child().unwrap();
        let cover = descendants(&pane)
            .into_iter()
            .find(|widget| widget.has_css_class("library-cover") && widget.is_mapped())
            .unwrap();
        assert_eq!(cover.width(), expected, "Discover cover at {width} px");
        assert_eq!(cover.height(), expected, "Discover cover at {width} px");
        eprintln!(
            "Discover {label}: {}×{} logical, scale {}",
            window.width(),
            window.height(),
            window.scale_factor()
        );
        save(name);
        if id == "discover-selection" {
            set_fixture_colors(appearance, ColorMode::Dark, EffectStrength::Strong);
            set_fixture_accent(appearance, Some(gdk::RGBA::parse("#69d6db").unwrap()));
        }
    }
    assert_eq!(roots.get(), 0);
    tabs.disconnect(handler);
    views.set_visible_child_name("discover-selection");
    set_fixture_layout(
        appearance,
        FROSTED_ID,
        NavigationMode::Compact,
        PlayerSize::Compact,
        false,
    );
}

fn check_album_track_filter(
    window: &adw::ApplicationWindow,
    shell: &AppShell,
    albums: &[AlbumSimple],
    save: &impl Fn(&str),
) {
    shell.stack.set_visible_child_name("albums");
    shell.albums_page.borrow().load_library(
        albums.to_vec(),
        &[Track {
            album_id: Some(albums[0].id.clone()),
            title: "Solstice Signal".into(),
            ..Track::default()
        }],
    );
    wait_for_window_paint(window);
    let scope = widgets_with_class(window, "album-search-scope")
        .remove(0)
        .downcast::<gtk4::DropDown>()
        .unwrap();
    scope.set_selected(3);
    shell.filter_entry.set_text("solstice");
    wait_for("the album shows the matching track", || {
        widgets_with_class(window, "album-search-hint")
            .into_iter()
            .any(|hint| {
                hint.downcast::<gtk4::Label>()
                    .is_ok_and(|label| label.label() == "Track · Solstice Signal")
            })
    });
    assert!(
        shell
            .albums_page
            .borrow()
            .status()
            .label()
            .contains("Partial track search")
    );
    save("frosted-albums-track-filter");
    let grid = shell
        .albums_page
        .borrow()
        .widget()
        .child()
        .and_downcast::<gtk4::GridView>()
        .unwrap();
    let model = grid.model().unwrap();
    let match_item = model.item(0).unwrap();
    shell.stack.set_visible_child_name("tracks");
    shell.filter_entry.set_text("north");
    shell.stack.set_visible_child_name("albums");
    assert_eq!(shell.filter_entry.text(), "solstice");
    assert_eq!(scope.selected(), 3);
    assert_eq!(model.item(0).as_ref(), Some(&match_item));
    shell.stack.set_visible_child_name("tracks");
    shell.filter_entry.set_text("");
    shell.stack.set_visible_child_name("albums");
    shell.filter_entry.set_text("");
    scope.set_selected(0);
    shell.albums_page.borrow().load(albums.to_vec());
}

fn collection_variants(
    window: &adw::ApplicationWindow,
    shell: &AppShell,
    opened_playlist: &Cell<Option<u32>>,
    save: &impl Fn(&str),
) {
    let artists = [
        "Northline",
        "The Quiet Hours",
        "Wild Coast",
        "Hinterland",
        "Open Water",
        "Narrow Sound",
        "Night Transit",
        "Aurora Club",
    ];
    shell.artists_page.borrow_mut().load(
        artists
            .into_iter()
            .zip(21..)
            .map(|(name, id)| Artist {
                id,
                name: name.into(),
                ..Default::default()
            })
            .collect(),
    );
    shell.stack.set_visible_child_name("artists");
    pump_for(Duration::from_millis(100));
    let portraits = widgets_with_class(window, "gallery-portrait");
    assert_eq!(portraits.len(), artists.len());
    let first_y = portraits[0].compute_bounds(window).unwrap().y();
    assert!(
        portraits
            .iter()
            .filter(|portrait| {
                (portrait.compute_bounds(window).unwrap().y() - first_y).abs() <= 1.0
            })
            .count()
            >= 5
    );
    for (index, portrait) in portraits.iter().enumerate() {
        assert_eq!(portrait.width(), portrait.height());
        if index != 2 {
            let picture = portrait
                .first_child()
                .unwrap()
                .last_child()
                .and_downcast::<gtk4::Picture>()
                .unwrap();
            picture.set_paintable(Some(&fixture_art_sized(index, 146, 104)));
        }
    }
    save("frosted-artists-gallery");
    shell.filter_entry.set_text("wild");
    wait_for("filtered artist portrait", || {
        widgets_with_class(window, "gallery-portrait").len() == 1
    });
    shell.filter_entry.set_text("");

    let playlists = [
        "Slow Mornings",
        "Late Train Home",
        "Day Shapes",
        "Harbor Radio",
        "Blue Hour",
        "After the Tide",
        "Evening Light",
        "Uncategorized",
    ];
    shell.playlists_page.borrow_mut().load(
        playlists
            .into_iter()
            .enumerate()
            .map(|(index, title)| PlaylistSimple {
                id: u32::try_from(index).unwrap() + 24,
                title: title.into(),
                tracks_count: 7 + index * 6,
                is_owned: true,
                ..Default::default()
            })
            .collect(),
    );
    shell.stack.set_visible_child_name("playlists");
    pump_for(Duration::from_millis(100));
    let cards = widgets_with_class(window, "gallery-playlist");
    assert_eq!(cards.len(), playlists.len());
    for (index, card) in cards.iter().enumerate() {
        assert!(card.width() > 2 * card.height());
        let cover = card.first_child().unwrap();
        let picture = cover
            .first_child()
            .unwrap()
            .last_child()
            .and_downcast::<gtk4::Picture>()
            .unwrap();
        if index != 2 {
            picture.set_paintable(Some(&fixture_art(index)));
        }
    }
    let single_word = cards
        .iter()
        .flat_map(descendants)
        .find_map(|widget| {
            widget
                .downcast::<gtk4::Label>()
                .ok()
                .filter(|label| label.label() == "Uncategorized")
        })
        .unwrap();
    assert_eq!(single_word.wrap_mode(), gtk4::pango::WrapMode::Word);
    assert_eq!(single_word.tooltip_text().as_deref(), Some("Uncategorized"));
    let slow_mornings = cards
        .iter()
        .find(|card| {
            descendants(card)
                .iter()
                .filter_map(|widget| widget.downcast_ref::<gtk4::Label>())
                .any(|label| label.label() == "Slow Mornings")
        })
        .unwrap();
    let button = slow_mornings
        .last_child()
        .and_downcast::<gtk4::Button>()
        .unwrap();
    assert_mapped_in(&button, window);
    assert!(button.is_focusable());
    button.emit_clicked();
    assert_eq!(opened_playlist.get(), Some(24));
    save("frosted-playlists-gallery");
}

fn visible_header(window: &adw::ApplicationWindow) -> gtk4::Widget {
    let style = if window.has_css_class("fusion-style") {
        "fusion-command-bar"
    } else {
        "editorial-header"
    };
    widgets_with_class(window, style)
        .into_iter()
        .find(gtk4::prelude::WidgetExt::is_mapped)
        .unwrap()
}

fn check_lazy_track_menu(window: &adw::ApplicationWindow) {
    let rows = widgets_with_class(window, "media-track-row");
    let button = rows
        .iter()
        .find(|row| row.is_mapped())
        .into_iter()
        .flat_map(descendants)
        .find_map(|widget| widget.downcast::<gtk4::MenuButton>().ok())
        .unwrap();
    // The headless compositor has no input serial for the implicit popup grab.
    let synthetic_open = button.connect_popover_notify(|button| {
        if let Some(popover) = button.popover() {
            popover.set_autohide(false);
        }
    });
    for _ in 0..2 {
        assert!(button.popover().is_none());
        button.popup();
        wait_for("track menu opens on request", || {
            button.popover().is_some_and(|p| p.is_mapped())
        });
        let menu = button
            .popover()
            .and_downcast::<gtk4::PopoverMenu>()
            .unwrap()
            .menu_model()
            .unwrap();
        let section = menu.item_link(2, "section").unwrap();
        let playlists = section.item_link(1, "submenu").unwrap();
        assert_eq!(
            playlists
                .item_attribute_value(0, "target", None)
                .and_then(|v| v.get::<u32>()),
            Some(73)
        );
        button.popdown();
        wait_for("closed track menu is released", || {
            button.popover().is_none()
        });
    }
    button.disconnect(synthetic_open);
}

fn check_header(window: &adw::ApplicationWindow, title: &str, has_tools: bool) {
    wait_for_window_paint(window);
    let fusion = window.has_css_class("fusion-style");
    let header = visible_header(window);
    let children = descendants(&header);
    let brand = children
        .iter()
        .find(|widget| {
            widget
                .downcast_ref::<gtk4::Label>()
                .is_some_and(|label| label.text() == crate::APP_NAME)
        })
        .unwrap();
    assert_mapped_in(brand, window);
    assert!(
        fusion
            || !children.iter().any(|widget| {
                widget
                    .downcast_ref::<gtk4::Button>()
                    .is_some_and(|button| button.action_name().as_deref() == Some("app.account"))
            })
    );
    assert_eq!(
        children
            .iter()
            .filter(|widget| widget.has_css_class("brand-mark"))
            .count(),
        1
    );
    let entry = children
        .iter()
        .find(|widget| widget.is::<gtk4::SearchEntry>())
        .unwrap();
    assert_mapped_in(entry, window);
    assert!(entry.width() <= if fusion { 550 } else { 410 });
    assert!(header.width() >= window.width() - 64);
    let brand_bounds = brand.compute_bounds(window).unwrap();
    let entry_bounds = entry.compute_bounds(window).unwrap();
    assert!(brand_bounds.x() + brand_bounds.width() <= entry_bounds.x() + 1.0);
    assert!(
        !children
            .iter()
            .any(|widget| widget.has_css_class("design-header-tools"))
    );
    let workspace = widgets_with_class(window, "glass-top-toolbar").remove(0);
    let local = descendants(&workspace);
    assert!(
        local.iter().any(|widget| widget
            .downcast_ref::<gtk4::Label>()
            .is_some_and(|label| label.label() == title && is_mapped_in(label, window))),
        "missing page title {title}"
    );
    assert_eq!(
        local
            .iter()
            .any(|widget| widget.has_css_class("design-header-tools")
                || widget.has_css_class("search-tools")),
        has_tools
    );
    assert!(
        children
            .iter()
            .any(|widget| widget.has_css_class("design-toolbar-actions") && widget.is_mapped())
    );
}

fn widgets_with_class(window: &adw::ApplicationWindow, class: &str) -> Vec<gtk4::Widget> {
    descendants(window.upcast_ref())
        .into_iter()
        .filter(|widget| widget.has_css_class(class))
        .collect()
}

fn cover_motif(variant: usize) -> gdk::MemoryTexture {
    const SIZE: usize = 192;
    let palette = [
        [
            [14, 43, 74],
            [36, 98, 132],
            [113, 181, 190],
            [235, 205, 137],
        ],
        [
            [212, 233, 239],
            [156, 196, 212],
            [249, 218, 183],
            [255, 249, 224],
        ],
        [[91, 4, 17], [164, 13, 30], [238, 40, 35], [255, 195, 160]],
        [[35, 2, 20], [155, 2, 18], [230, 15, 21], [254, 113, 90]],
    ][variant];
    let pixels = (0..SIZE)
        .flat_map(|y| {
            (0..SIZE).flat_map(move |x| {
                let highlight = if variant == 3 {
                    // The saturated background reference uses an angled motif
                    // so the artwork itself cannot be mistaken for a light halo.
                    x.abs_diff(126) + y.abs_diff(67) < 39
                } else {
                    x.abs_diff(126).pow(2) + y.abs_diff(67).pow(2) < 33 * 33
                };
                let color = if highlight {
                    palette[3]
                } else if y > 114 + x.abs_diff(62) / 3 {
                    palette[0]
                } else if y > 80 + x.abs_diff(35) / 4 {
                    palette[1]
                } else {
                    palette[2]
                };
                [color[0], color[1], color[2], 255]
            })
        })
        .collect::<Vec<_>>();
    gdk::MemoryTexture::new(
        192,
        192,
        gdk::MemoryFormat::R8g8b8a8,
        &glib::Bytes::from_owned(pixels),
        SIZE * 4,
    )
}

fn detail_views(
    window: &adw::ApplicationWindow,
    navigation: &adw::NavigationView,
    appearance: &Appearance,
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
    album.fixture_render(fixture_art(0).upcast_ref());
    playlist.fixture_render(fixture_art_sized(3, 180, 180).upcast_ref());
    let portrait = fixture_art_sized(4, 180, 180);
    let artist_tracks: Vec<_> = (0..23)
        .map(|index| Track {
            id: 7000 + index,
            title: format!("Soundings {:02}", index + 1),
            album_title: Some("Atlantic Sessions".into()),
            available: true,
            duration_seconds: 179 + index,
            ..Track::default()
        })
        .collect();
    artist.fixture_render(
        portrait.upcast_ref(),
        artist_tracks.iter().take(7).cloned().collect(),
    );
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
        let start = Instant::now();
        navigation.push(page);
        // Software Vulkan may compile the first transition's shaders here.
        // Require the actual "shown" signal before measuring either pane.
        while !shown.get() {
            assert!(
                start.elapsed() < Duration::from_secs(10),
                "{name} did not finish opening"
            );
            pump_for(Duration::from_millis(8));
        }
        eprintln!("{name} detail shown after {:?}", start.elapsed());
        page.disconnect(handler);
        let widgets = descendants(page.upcast_ref());
        let hero = widgets
            .iter()
            .find(|widget| widget.has_css_class("design-detail-hero"))
            .unwrap();
        wait_for("detail header is fully allocated", || {
            is_mapped_in(hero, window)
        });
        check_header(
            window,
            match name {
                "album" => "Beyond the Breakwater",
                "playlist" => "Sea Glass Sessions",
                _ => "Northern Lights",
            },
            name == "playlist",
        );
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
        let search = shell.header_search.clone();
        assert_mapped_in(&search, window);
        let list = widgets
            .iter()
            .find(|widget| widget.is::<gtk4::ListBox>())
            .cloned()
            .and_downcast::<gtk4::ListBox>()
            .unwrap();
        if name == "artist" {
            check_artist_tracks(
                window,
                appearance,
                &artist,
                &portrait,
                &list,
                &controls,
                artist_tracks.clone(),
                save,
            );
        } else {
            let mut rows = fixture_tracks();
            if name == "playlist" && window.has_css_class("fusion-style") {
                rows = (0..5)
                    .flat_map(|group| {
                        rows.iter().cloned().map(move |mut track| {
                            track.id += group * 100;
                            track.title = format!("{} · {}", track.title, group + 1);
                            track
                        })
                    })
                    .collect();
                playlist.fixture_tracks(rows.clone());
            } else {
                rows.truncate(6);
            }
            for (index, mut track) in rows.into_iter().enumerate() {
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
                    &crate::ui::playlist_submenu(&[]),
                ));
            }
        }
        if name == "album" {
            resize_fixture(window, 1260, 770);
            let facts = || widgets_with_class(window, "album-facts");
            wait_for("wide album details mapped", || !facts().is_empty());
            let panel = facts().remove(0);
            let roots = Rc::new(Cell::new(0));
            let count = roots.clone();
            panel.connect_root_notify(move |_| count.set(count.get() + 1));
            assert_mapped_in(&panel, window);
            let nav = widgets_with_class(window, "design-navigation").remove(0);
            let player = widgets_with_class(window, "player-bar").remove(0);
            let title = descendants(metadata)
                .into_iter()
                .find_map(|widget| {
                    let is_title = widget.has_css_class("title-1");
                    widget.downcast::<gtk4::Label>().ok().filter(|_| is_title)
                })
                .unwrap();
            let row = list.row_at_index(0).unwrap();
            let fusion = window.has_css_class("fusion-style");
            let maximum_cover = if fusion { 238 } else { 212 };
            assert!(cover.width() <= maximum_cover && (cover.width() - cover.height()).abs() <= 1);
            assert!(
                player.height() <= if fusion { 88 } else { 78 },
                "player height {}",
                player.height()
            );
            assert!(row.height() <= 43, "plain row height {}", row.height());
            eprintln!(
                "Fusion editorial at {} × {}: dock {} × {}, cover {} × {}, title line {}, player {}, track row {}",
                window.width(),
                window.height(),
                nav.width(),
                nav.height(),
                cover.width(),
                cover.height(),
                title.layout().pixel_size().1,
                player.height(),
                row.height(),
            );
            save("frosted-album-detail");
            resize_fixture(window, 650, 510);
            wait_for("album details collapse into More info", || {
                !panel.is_mapped()
            });
            assert_eq!(roots.get(), 0);
            resize_fixture(window, 1120, 710);

            use crate::ui::album_detail_page::{mark_matching_track, reveal_matching_track};
            let songs = fixture_tracks();
            let make_row = |track: &Track| {
                if fusion {
                    crate::ui::build_track_row(
                        track,
                        false,
                        true,
                        false,
                        controls.clone(),
                        shell.client.clone(),
                        events_tx.clone(),
                        &Default::default(),
                        &crate::ui::playlist_submenu(&[]),
                    )
                } else {
                    let row = gtk4::ListBoxRow::new();
                    row.set_child(Some(&gtk4::Label::new(Some(&track.title))));
                    row.set_height_request(40);
                    row
                }
            };
            for index in 0..28 {
                let mut track = songs[index % songs.len()].clone();
                track.number = u32::try_from(index + 7).unwrap();
                track.id += track.number * 100;
                let row = make_row(&track);
                assert!(!mark_matching_track(&row, &track.title, Some("solstice")));
                list.append(&row);
            }
            let hit = make_row(&Track {
                id: 9300,
                number: 35,
                title: "Solstice Signal".into(),
                available: true,
                duration_seconds: 236,
                ..Default::default()
            });
            assert!(mark_matching_track(
                &hit,
                "Solstice Signal",
                Some("solstice")
            ));
            list.append(&hit);
            let viewport = list
                .ancestor(gtk4::Viewport::static_type())
                .and_downcast::<gtk4::Viewport>()
                .unwrap();
            let scroll = viewport.vadjustment().unwrap();
            assert_eq!(scroll.value(), scroll.lower());
            reveal_matching_track(&hit);
            wait_for("the first album track match scrolls into view", || {
                scroll.value() > scroll.lower()
                    && hit.compute_bounds(&viewport).is_some_and(|bounds| {
                        bounds.y() >= -1.0
                            && bounds.y() + bounds.height()
                                <= num_traits::cast::<_, f32>(viewport.height()).unwrap() + 1.0
                    })
            });
            assert!(hit.has_css_class("album-search-match"));
        } else {
            save(&format!("frosted-{name}-detail"));
        }
        if name == "playlist" {
            let changes = Rc::new(Cell::new(0));
            let count = changes.clone();
            hero.connect_root_notify(move |_| count.set(count.get() + 1));
            resize_fixture(window, 650, 510);
            wait_for("narrow detail allocation", || {
                metadata.is_mapped() && hero.width() < 680
            });
            assert_eq!(changes.get(), 0);
            let heading = descendants(metadata)
                .into_iter()
                .find(|widget| widget.has_css_class("title-1"))
                .and_downcast::<gtk4::Label>()
                .unwrap();
            let long =
                "Sea Glass Sessions from the North Sea Coast and Beyond the Highland Harbors";
            heading.set_label(long);
            wait_for("detail title wraps", || heading.layout().line_count() > 1);
            pump_for(Duration::from_millis(100));
            assert!((2..=3).contains(&heading.layout().line_count()));
            assert_eq!(heading.tooltip_text().as_deref(), Some(long));
            check_header(window, long, true);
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
            search.set_text("Beyond the Breakwater");
            wait_for("search opens from the detail toolbar", || {
                navigation
                    .visible_page()
                    .and_then(|page| page.tag())
                    .as_deref()
                    == Some("search")
            });
            assert_eq!(shell.search_page.query(), "Beyond the Breakwater");
            navigation.pop();
            wait_for("search returns to the album", || {
                navigation.visible_page().as_ref() == Some(page)
            });
            pump_for(Duration::from_millis(350));
        }
        if window.has_css_class("fusion-style") {
            if name == "artist" {
                widgets_with_class(window, "artist-top-tracks-more")
                    .remove(0)
                    .downcast::<gtk4::Button>()
                    .unwrap()
                    .emit_clicked();
            }
            if name == "playlist" {
                let viewport = list
                    .ancestor(gtk4::Viewport::static_type())
                    .and_downcast::<gtk4::Viewport>()
                    .unwrap();
                let scroll = viewport.vadjustment().unwrap();
                scroll.set_value(scroll.lower());
                wait_for_window_paint(window);
                descendants(metadata)
                    .into_iter()
                    .find(|widget| widget.has_css_class("title-1"))
                    .and_downcast::<gtk4::Label>()
                    .unwrap()
                    .set_label("Sea Glass Sessions");
            }
            if std::env::var_os("QOBINE_UI_CAPTURE").is_some() {
                paint_track_covers(&list);
            }
            fusion::check_sticky_detail(
                window, navigation, appearance, page, &list, &controls, save,
            );
        }
        let back = widgets_with_class(window, "editorial-back")
            .remove(0)
            .downcast::<gtk4::Button>()
            .unwrap();
        back.emit_clicked();
        wait_for("return from detail", || shell.content.is_mapped());
        pump_for(Duration::from_millis(350));
    }
}

fn check_artist_tracks(
    window: &adw::ApplicationWindow,
    appearance: &Appearance,
    artist: &ArtistDetailPage,
    portrait: &gdk::MemoryTexture,
    list: &gtk4::ListBox,
    controls: &Controls,
    tracks: Vec<Track>,
    save: &impl Fn(&str),
) {
    use controls_module::controls::ControlCommand;

    assert_eq!(list.observe_children().n_items(), 7);
    assert!(widgets_with_class(window, "artist-top-tracks-more").is_empty());
    artist.fixture_render(portrait.upcast_ref(), tracks);
    assert_eq!(list.observe_children().n_items(), 10);
    let more = widgets_with_class(window, "artist-top-tracks-more")
        .remove(0)
        .downcast::<gtk4::Button>()
        .unwrap();
    let less = more.next_sibling().and_downcast::<gtk4::Button>().unwrap();
    assert!(less.has_css_class("artist-top-tracks-less"));
    assert!(!less.is_visible());
    let section = list.parent().unwrap();
    assert_eq!(
        section
            .first_child()
            .and_downcast::<gtk4::Label>()
            .unwrap()
            .label(),
        "Top Tracks"
    );
    resize_fixture(window, 1120, 1130);
    set_fixture_colors(appearance, ColorMode::Light, EffectStrength::Strong);
    wait_for_window_paint(window);
    let player = widgets_with_class(window, "player-bar").remove(0);
    let button = more.compute_bounds(window).unwrap();
    let player = player.compute_bounds(window).unwrap();
    assert!(button.y() + button.height() <= player.y());
    save("frosted-artist-top-tracks");
    more.emit_clicked();
    assert_eq!(list.observe_children().n_items(), 20);
    assert!(more.is_visible() && less.is_visible());
    more.emit_clicked();
    assert_eq!(list.observe_children().n_items(), 23);
    assert!(!more.is_visible() && less.is_visible());
    let row = list.row_at_index(22).unwrap();
    assert!(descendants(row.upcast_ref()).into_iter().any(|widget| {
        widget
            .downcast::<gtk4::Label>()
            .is_ok_and(|label| label.label() == "Soundings 23")
    }));
    let mut commands = controls.subscribe();
    list.emit_by_name::<()>("row-activated", &[&row]);
    assert!(matches!(
        commands.try_recv().unwrap(),
        ControlCommand::ArtistTopTracks {
            artist_id: 22,
            index: 22
        }
    ));
    let menu = descendants(row.upcast_ref())
        .into_iter()
        .find(|widget| widget.is::<gtk4::MenuButton>())
        .unwrap();
    WidgetExt::activate_action(&menu, "track.add-to-queue", None).unwrap();
    assert!(
        matches!(commands.try_recv().unwrap(), ControlCommand::AddTracksToQueue { tracks } if tracks.len() == 1 && tracks[0].id == 7022)
    );
    less.emit_clicked();
    assert_eq!(list.observe_children().n_items(), 10);
    assert!(more.is_visible() && !less.is_visible());
    resize_fixture(window, 1120, 710);
    set_fixture_colors(appearance, ColorMode::Dark, EffectStrength::Strong);
}

fn check_inline_volume(
    window: &adw::ApplicationWindow,
    player: &NowPlayingBar,
    controls: &Controls,
    track_id: u32,
    save: &impl Fn(&str),
) {
    resize_fixture(window, 640, 500);
    wait_for_window_paint(window);
    let narrow = fixture_inline_volume_width(player);
    assert!((30..=65).contains(&narrow), "narrow volume width: {narrow}");
    resize_fixture(window, 1360, 800);
    wait_for_window_paint(window);
    let wide = fixture_inline_volume_width(player);
    assert!((120..=140).contains(&wide), "wide volume width: {wide}");
    controls.confirm_max_quality(player_module::AudioQuality::CD);
    controls.publish_stream_format(Some(controls_module::controls::StreamFormat {
        track_id,
        mime_type: "audio/flac".into(),
        bit_depth: None,
        sample_rate: Some(44_100),
    }));
    save("frosted-quality-standard");
    resize_fixture(window, 1120, 710);
    eprintln!("Inline volume width: {narrow} px at 640, {wide} px at 1360");
}

fn check_atmosphere(
    window: &adw::ApplicationWindow,
    appearance: &Appearance,
    player: &NowPlayingBar,
    save: &impl Fn(&str),
) {
    let backdrop = widgets_with_class(window, "design-backdrop").remove(0);
    let samples = || {
        wait_for_window_paint(window);
        let texture = capture_widget(&backdrop);
        let (bytes, stride) = rgba_pixels(&texture);
        let width = usize::try_from(texture.width()).unwrap();
        let height = usize::try_from(texture.height()).unwrap();
        [
            (width / 12, height / 12),
            (width * 11 / 12, height * 11 / 12),
        ]
        .map(|(x, y)| {
            let at = y * stride + x * 4;
            [bytes[at], bytes[at + 1], bytes[at + 2]]
        })
    };
    let delta = |a: [u8; 3], b: [u8; 3]| {
        a.into_iter()
            .zip(b)
            .map(|(a, b)| u32::from(a.abs_diff(b)))
            .sum::<u32>()
    };
    let accent = |value| set_fixture_accent(appearance, Some(gdk::RGBA::parse(value).unwrap()));
    set_fixture_material(appearance, GLASS_HIGH, Motion::Off);
    accent("#54e954");
    set_fixture_cover(player, &cover_motif(3));
    let red = samples();
    set_fixture_cover(player, &cover_motif(0));
    let blue = samples();
    assert!(delta(red[0], blue[0]) > 12);
    assert!(delta(red[0], blue[0]) > delta(red[1], blue[1]));
    accent("#f55bd4");
    let pink = samples();
    assert!(delta(pink[1], blue[1]) > 12);
    assert!(delta(pink[1], blue[1]) > delta(pink[0], blue[0]));
    let backdrop = backdrop.clone().downcast::<gtk4::Picture>().unwrap();
    let original = backdrop.paintable().unwrap();
    player.update_progress(&Duration::from_secs(17));
    assert_eq!(backdrop.paintable().as_ref(), Some(&original));
    let start = Instant::now();
    set_fixture_background_angle(appearance, 316);
    eprintln!(
        "Frosted angle update and texture creation: {:?}",
        start.elapsed()
    );
    let reversed = samples();
    assert!(delta(pink[0], reversed[1]) < delta(pink[0], reversed[0]));
    assert!(delta(pink[1], reversed[0]) < delta(pink[1], reversed[1]));
    set_fixture_background_angle(appearance, 0);
    let zero = backdrop.paintable();
    set_fixture_background_angle(appearance, 360);
    assert_eq!(backdrop.paintable(), zero);
    set_fixture_background_angle(appearance, 136);
    set_fixture_colors(appearance, ColorMode::Amoled, EffectStrength::Strong);
    let amoled = samples();
    for pixel in amoled {
        assert!(pixel.into_iter().max().unwrap() < 45, "{amoled:?}");
    }
    save("frosted-atmosphere-library");
    check_rotation(window, appearance, player, &backdrop, save);
    set_fixture_accent(appearance, Some(gdk::RGBA::parse("#69d6db").unwrap()));
    set_fixture_colors(appearance, ColorMode::Dark, EffectStrength::Strong);
    set_fixture_material(appearance, GLASS_HIGH, Motion::Normal);
}

fn check_rotation(
    window: &adw::ApplicationWindow,
    appearance: &Appearance,
    player: &NowPlayingBar,
    backdrop: &gtk4::Picture,
    save: &impl Fn(&str),
) {
    let gtk_settings = gtk4::Settings::for_display(&WidgetExt::display(window));
    let (animations, reduced) = (
        gtk_settings.is_gtk_enable_animations(),
        gtk_settings.gtk_interface_reduced_motion(),
    );
    gtk_settings.set_gtk_enable_animations(true);
    gtk_settings.set_gtk_interface_reduced_motion(gtk4::ReducedMotion::NoPreference);
    set_fixture_material(appearance, GLASS_HIGH, Motion::Normal);
    set_fixture_background_angle(appearance, 359);
    let stats = |name| {
        let frames = Rc::new(Cell::new(0));
        let clock = window.frame_clock().unwrap();
        let handler = clock.connect_after_paint({
            let frames = frames.clone();
            move |_| frames.set(frames.get() + 1)
        });
        let before = cpu_ticks("/proc/self/stat");
        pump_for(Duration::from_secs(1));
        clock.disconnect(handler);
        let elapsed = cpu_ticks("/proc/self/stat")
            .zip(before)
            .map(|(after, before)| after - before);
        let memory = std::fs::read_to_string("/proc/self/smaps_rollup").unwrap_or_default();
        let pss = memory
            .lines()
            .find(|line| line.starts_with("Pss:"))
            .unwrap_or("");
        eprintln!(
            "Background rotation {name}: {} paints, {elapsed:?} process ticks, {pss}",
            frames.get()
        );
    };
    assert!(!rotation_fixture(appearance).0);
    pump_for(Duration::from_millis(220));
    stats("off");
    set_fixture_rotation(appearance, Some(60));
    let (running, _, texture) = rotation_fixture(appearance);
    assert!(running);
    let paintable = backdrop.paintable().unwrap();
    let redraws = Rc::new(Cell::new(0_u32));
    let invalidated = paintable.connect_invalidate_contents({
        let redraws = redraws.clone();
        move |_| redraws.set(redraws.get().saturating_add(1))
    });
    let geometry = transport_geometry(player);
    stats("on");
    wait_for(
        "the backdrop crosses zero degrees at one minute per turn",
        || rotation_fixture(appearance).1 < 20.0,
    );
    paintable.disconnect(invalidated);
    assert!(redraws.get() >= 2);
    let (_, angle, after) = rotation_fixture(appearance);
    assert!(angle < 20.0, "rotation did not cross 360 degrees: {angle}");
    assert_eq!(texture, after);
    assert_eq!(backdrop.paintable().as_ref(), Some(&paintable));
    assert_eq!(transport_geometry(player), geometry);
    let image = capture_widget(backdrop);
    let (pixels, stride) = rgba_pixels(&image);
    let row_end = usize::try_from(image.width())
        .unwrap()
        .saturating_mul(4)
        .saturating_sub(1);
    assert!(
        pixels
            .chunks_exact(stride)
            .all(|row| row[3] == 255 && row[row_end] == 255)
    );
    save("frosted-rotation");
    if let Some(output) = capture_directory("background-rotation-motion") {
        let folder = output.join("motion");
        std::fs::create_dir_all(&folder).unwrap();
        for frame in 0..16 {
            capture_window(window)
                .save_to_png(folder.join(format!("rotation-{frame:02}.png")))
                .unwrap();
            pump_for(Duration::from_millis(200));
        }
    }

    let (_, angle, _) = rotation_fixture(appearance);
    set_fixture_rotation(appearance, Some(900));
    let (_, after_change, same_texture) = rotation_fixture(appearance);
    assert!((after_change - angle).abs() < 0.01);
    assert_eq!(texture, same_texture);
    window.set_visible(false);
    assert!(!rotation_fixture(appearance).0);
    let paused = rotation_fixture(appearance).1;
    pump_for(Duration::from_millis(100));
    assert!((rotation_fixture(appearance).1 - paused).abs() < 0.01);
    window.present();
    wait_for("the backdrop resumes after mapping", || {
        rotation_fixture(appearance).0
    });
    gtk_settings.set_gtk_interface_reduced_motion(gtk4::ReducedMotion::Reduce);
    let (running, _, texture) = rotation_fixture(appearance);
    assert!(!running && texture.is_none());
    assert!(backdrop.paintable().unwrap().is::<gdk::Texture>());
    set_fixture_rotation(appearance, None);
    gtk_settings.set_gtk_enable_animations(animations);
    gtk_settings.set_gtk_interface_reduced_motion(reduced);
    set_fixture_background_angle(appearance, 136);
}

fn check_discover_scrollbar(
    window: &adw::ApplicationWindow,
    carousel: &gtk4::ScrolledWindow,
    page: &gtk4::ScrolledWindow,
) {
    let scrollbar = carousel
        .next_sibling()
        .and_downcast::<gtk4::Scrollbar>()
        .unwrap();
    let route = scrollbar
        .observe_controllers()
        .iter::<glib::Object>()
        .filter_map(Result::ok)
        .filter_map(|controller| controller.downcast::<gtk4::EventControllerScroll>().ok())
        .find(|controller| controller.name().as_deref() == Some("discover-scrollbar-wheel"))
        .unwrap();
    let horizontal = carousel.hadjustment();
    let vertical = page.vadjustment();
    vertical.set_value(vertical.lower());
    horizontal.set_value(horizontal.lower());
    wait_for_window_paint(window);
    let initial = vertical.value();
    let handled = route.emit_by_name::<bool>("scroll", &[&0.0, &1.0]);
    assert!(handled);
    assert!(vertical.value() > initial);
    assert_eq!(horizontal.value(), horizontal.lower());
    assert!(!route.emit_by_name::<bool>("scroll", &[&1.0, &0.0]));
    vertical.set_value(initial);
    wait_for_window_paint(window);

    // Optional real X11 wheel events. The pointer stays at the same
    // coordinates while the first event scrolls the scrollbar underneath it.
    if let Some(helper) = std::env::var_os("QOBINE_X11_DISCOVER_WHEEL") {
        let run = |arguments: &[&str]| {
            assert!(
                std::process::Command::new(&helper)
                    .args(arguments)
                    .status()
                    .unwrap()
                    .success()
            );
        };
        let bounds = scrollbar.compute_bounds(window).unwrap();
        let step = num_traits::cast::<_, f32>(vertical.page_size().powf(2.0 / 3.0)).unwrap();
        let x = bounds.x() + bounds.width() * 0.25;
        let y = bounds.y() + bounds.height() / 2.0 - step;
        let point = |value: f32| {
            num_traits::cast::<_, i32>(value.round())
                .unwrap()
                .to_string()
        };
        run(&["move", &point(x), &point(y)]);
        let over_rail = || {
            window
                .pick(f64::from(x), f64::from(y), gtk4::PickFlags::DEFAULT)
                .is_some_and(|target| {
                    target == *scrollbar.upcast_ref::<gtk4::Widget>()
                        || target.is_ancestor(&scrollbar)
                })
        };
        wait_for_window_paint(window);
        assert!(!over_rail());
        run(&["down"]);
        wait_for("the rail moves under the stationary pointer", over_rail);
        let before = vertical.value();
        run(&["shift-down"]);
        wait_for("Shift wheel scrolls the rail", || {
            horizontal.value() > horizontal.lower()
        });
        assert_eq!(vertical.value(), before);
        horizontal.set_value(horizontal.lower());
        run(&["down"]);
        wait_for("vertical wheel scrolls through the rail", || {
            vertical.value() > before
        });
        assert_eq!(horizontal.value(), horizontal.lower());
        eprintln!("Discover X11 stationary-pointer wheel and Shift-wheel passed");
        run(&["leave"]);
        vertical.set_value(initial);
        wait_for_window_paint(window);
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
        let frame_times = frame_intervals(window, || {
            for index in 0..24 {
                scroll.set_value(scroll.upper() * f64::from(index) / 24.0);
                window.set_default_size(850 + index % 6 * 30, 620 + index % 4 * 25);
                set_fixture_cover(player, &fixture_art(index.try_into().unwrap()));
                pump_for(Duration::from_millis(38));
            }
        });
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
            "5A benchmark {id} {effect:?}: apply {applied:?}, workload {elapsed:?}, {frame_times}, CPU ticks {:?}, 8s playback CPU ticks {:?}, 2s static CPU ticks {:?}, frames {frames:?}, {rss:?}",
            worked
                .zip(cpu)
                .map(|(end, start)| end.saturating_sub(start)),
            resting
                .zip(worked)
                .map(|(end, start)| end.saturating_sub(start)),
            idle.zip(resting)
                .map(|(end, start)| end.saturating_sub(start))
        );
        let scroll_times = frame_intervals(window, || {
            for index in 0..48 {
                scroll.set_value(scroll.upper() * f64::from(index) / 52.0);
                pump_for(Duration::from_millis(18));
            }
        });
        eprintln!("5A scroll-only benchmark {id} {effect:?}: {scroll_times}");
    }
    for (profile, motion) in [
        (CLASSIC_ID, Motion::Off),
        (FROSTED_ID, Motion::Off),
        (FROSTED_ID, Motion::Normal),
        (FROSTED_ID, Motion::Enhanced),
    ] {
        set_fixture_layout(
            appearance,
            profile,
            NavigationMode::Standard,
            PlayerSize::Standard,
            false,
        );
        set_fixture_material(appearance, GLASS_HIGH, motion);
        pump_for(Duration::from_millis(250));
        let before = cpu_ticks("/proc/self/stat");
        for _ in 0..5 {
            player.update_now_playing_button_icon(Status::Paused);
            pump_for(Duration::from_millis(250));
            player.update_now_playing_button_icon(Status::Playing);
            pump_for(Duration::from_millis(250));
        }
        let elapsed = cpu_ticks("/proc/self/stat")
            .zip(before)
            .map(|(last, first)| last - first);
        eprintln!(
            "5A animation benchmark {profile} {motion:?}: ten icon changes, CPU ticks {elapsed:?}"
        );
    }
}

fn frame_intervals(window: &adw::ApplicationWindow, work: impl FnOnce()) -> String {
    let frame_clock = window.frame_clock().unwrap();
    let samples = Rc::new(RefCell::new(Vec::new()));
    let record = frame_clock.connect_after_paint({
        let samples = samples.clone();
        move |clock| samples.borrow_mut().push(clock.frame_time())
    });
    work();
    frame_clock.disconnect(record);
    let mut intervals: Vec<_> = samples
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
    format!(
        "{} intervals, p50/p95/max {}/{}/{} µs, >16.7 ms {}, >8.4 ms {}",
        intervals.len(),
        percentile(50),
        percentile(95),
        intervals.last().copied().unwrap_or(0),
        intervals.iter().filter(|&&us| us > 16_700).count(),
        intervals.iter().filter(|&&us| us > 8_400).count(),
    )
}
