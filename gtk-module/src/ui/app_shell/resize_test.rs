use std::cell::Cell;
use std::time::{Duration, Instant};

use controls_module::models::{AlbumSimple, Artist, Track};
use controls_module::{Status, tracklist::RepeatMode};
use gtk4::gdk;

use super::*;

mod frosted_rendered;
mod memory;
mod rendered;
use crate::ui::{
    design::{AccentMode, CLASSIC_ID, ColorMode, Density, NavigationMode, ORIGINAL_ID, PlayerSize},
    now_playing_bar::{
        MAIN_WINDOW_MIN_HEIGHT, MAIN_WINDOW_MIN_WIDTH, NowPlayingBar, check_compact_player,
        fixture_cover_width, player_resize_widgets, set_fixture_cover,
    },
};

pub(in crate::ui) fn exercise(
    apply: impl Fn(&Appearance, &str, Density, ColorMode, AccentMode, NavigationMode, PlayerSize),
) {
    let directory = tempfile::tempdir().unwrap();
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .worker_threads(1)
        .enable_all()
        .build()
        .unwrap();
    let _runtime_context = runtime.enter();
    let database = Arc::new(
        runtime
            .block_on(crate::credential_store::fixture_database(directory.path()))
            .unwrap(),
    );
    let client = Arc::new(StreamClient::new(
        None,
        player_module::AudioQuality::Mp3,
        false,
        database.clone(),
    ));
    let request_checks = Rc::new(Cell::new(false));
    glib::MainContext::default().spawn_local({
        let database = database.clone();
        let request_checks = request_checks.clone();
        async move {
            crate::ui::discover_page::check_request_lifecycle(database).await;
            request_checks.set(true);
        }
    });
    wait_for("Discover request lifecycle", || request_checks.get());
    let app = adw::Application::builder()
        .application_id("io.github.unbeugsamer.QobinePlasma.ResizeTest")
        .flags(gio::ApplicationFlags::NON_UNIQUE)
        .build();
    app.register(None::<&gio::Cancellable>).unwrap();
    let window = adw::ApplicationWindow::builder()
        .application(&app)
        .default_width(360)
        .default_height(280)
        .hide_on_close(true)
        .build();
    let appearance = Appearance::install_at(&window, directory.path().join("appearance.ini"));
    let controls = Controls::new();
    let mut commands = controls.subscribe();
    let favorite_requests = Rc::new(RefCell::new(Vec::new()));
    let (cache_ttl_tx, _cache_ttl_rx) = mpsc::unbounded_channel();
    let (device_tx, _device_rx) = mpsc::unbounded_channel();
    let (events, _receiver) = mpsc::unbounded_channel();
    let album: Rc<dyn Fn(AlbumHeaderInfo)> = Rc::new(|_| {});
    let artist: Rc<dyn Fn(ArtistHeaderInfo)> = Rc::new(|_| {});
    let opened_playlist = Rc::new(Cell::new(None));
    let playlist: Rc<dyn Fn(PlaylistHeaderInfo)> = Rc::new({
        let opened_playlist = opened_playlist.clone();
        move |header| opened_playlist.set(Some(header.id))
    });
    let shell = AppShell::new(
        &app,
        &appearance,
        client,
        &controls,
        database,
        &cache_ttl_tx,
        &album,
        &artist,
        &playlist,
        &events,
    );
    let navigation = adw::NavigationView::new();
    let page = shell.attach_navigation(&app, &window, &navigation);
    let player = NowPlayingBar::new(
        &window,
        shell.widget(),
        &appearance,
        &controls,
        device_tx,
        album,
        artist,
        playlist,
        0.5,
        {
            let requests = favorite_requests.clone();
            move |id, favorite| {
                let mut requests = requests.borrow_mut();
                requests.push((id, favorite));
                std::future::ready(requests.len() < 3)
            }
        },
    );
    let content = player.widget();
    let overlay = adw::ToastOverlay::new();
    overlay.set_child(Some(content));
    window.set_content(Some(&overlay));

    if std::env::var_os("QOBINE_FUSION_VISUAL_ONLY").is_some() {
        window.present();
        frosted_rendered::exercise_fusion(&window, &appearance, &shell, &player, &controls);
        window.close();
        return;
    }

    if let Ok(profile) = std::env::var("QOBINE_MEMORY_NAVIGATION") {
        memory::measure_navigation(&window, &navigation, &appearance, &shell, &player, &profile);
        return;
    }

    if let Ok(count) = std::env::var("QOBINE_MEMORY_LIBRARY") {
        memory::measure(
            &window,
            &appearance,
            &shell,
            &player,
            count.parse().unwrap(),
        );
        return;
    }

    memory::check_lifetimes(&shell.client, &events);

    let name = "Lange untrennbare Zeichen: ".to_owned() + &"W".repeat(160);
    let albums = (0..240)
        .map(|id| AlbumSimple {
            id: id.to_string(),
            title: name.clone(),
            artist: Artist {
                id,
                name: name.clone(),
                ..Artist::default()
            },
            ..AlbumSimple::default()
        })
        .collect();
    shell.albums_page.borrow_mut().load(albums);
    shell.artists_page.borrow_mut().load(vec![Artist {
        id: 12,
        name: name.clone(),
        ..Artist::default()
    }]);
    shell.playlists_page.borrow_mut().load(vec![PlaylistSimple {
        id: 13,
        title: name.clone(),
        is_owned: true,
        ..PlaylistSimple::default()
    }]);
    shell.waiting_label.set_visible(false);
    let mut tracks = Tracklist::default();
    tracks.push_track(Track {
        id: 42,
        title: name.clone(),
        duration_seconds: 1440,
        album_title: Some(name.clone()),
        album_id: Some("test-album".into()),
        artist_name: Some(name),
        artist_id: Some(12),
        bit_depth: Some(24),
        sampling_rate: Some(96.0),
        ..Track::default()
    });
    tracks.push_track(Track {
        id: 43,
        title: "Next fixture track".to_owned(),
        ..Track::default()
    });
    assert!(tracks.skip_to_track(0).is_some());
    tracks.set_shuffle(true, <[_]>::reverse);
    tracks.set_repeat(RepeatMode::One);
    player.update(&tracks);
    player.update_now_playing_button_icon(Status::Playing);
    player.set_output_devices(vec![cli_module::SharedPlaybackDevice {
        id: cli_module::SharedPlaybackDeviceId::Connect(1),
        name: "Test output".into(),
        active: true,
        is_self: true,
    }]);

    window.present();
    wait_for(
        "small startup size is raised to the main window minimum",
        || {
            let main = content.visible_child().unwrap();
            main.width() >= MAIN_WINDOW_MIN_WIDTH && main.height() >= MAIN_WINDOW_MIN_HEIGHT
        },
    );
    window.set_default_size(980, 640);
    wait_for("initial window allocation", || window.width() >= 900);
    let (closing, mut closing_events) = mpsc::unbounded_channel();
    crate::connect_window_close(&window, &appearance, &closing);
    window.close();
    assert!(!window.is_visible());
    assert!(closing_events.try_recv().is_err());
    window.present();
    wait_for("backgrounded window is presented again", || {
        window.is_mapped()
    });
    assert!(appearance.set_quit_on_close(true));
    window.close();
    assert!(matches!(
        closing_events.try_recv(),
        Ok(crate::UiEvent::Exit)
    ));
    assert!(window.is_visible());
    let saved = glib::KeyFile::new();
    saved
        .load_from_file(
            directory.path().join("appearance.ini"),
            glib::KeyFileFlags::NONE,
        )
        .unwrap();
    assert!(saved.boolean("General", "quit-on-close").unwrap());
    assert!(appearance.set_quit_on_close(false));
    assert_eq!(app.accels_for_action("app.exit"), ["<Control>q"]);
    assert_eq!(app.accels_for_action("app.preferences"), ["<Control>comma"]);
    assert!(app.lookup_action("preferences").is_some());
    assert!(app.lookup_action("shortcuts").is_some());
    app.activate_action("shortcuts", None);
    wait_for("keyboard shortcuts dialog", || {
        window.visible_dialog().is_some()
    });
    let shortcuts = window.visible_dialog().unwrap();
    assert!(shortcuts.is::<adw::ShortcutsDialog>());
    assert!(shortcuts.close());
    wait_for("keyboard shortcuts dialog closed", || {
        window.visible_dialog().is_none()
    });
    shell.stack.set_visible_child_name("tracks");
    shell.tracklist_updated(&tracks);
    assert_eq!(shell.queue_page.rendered_rows(), 0);
    shell.stack.set_visible_child_name("queue");
    wait_for("deferred queue renders when selected", || {
        shell.queue_page.rendered_rows() == 2
    });
    shell.stack.set_visible_child_name("tracks");
    wait_for("queue is hidden", || !shell.queue_page.widget().is_mapped());
    shell.queue_page.load(&Tracklist::default());
    assert_eq!(shell.queue_page.rendered_rows(), 0);
    shell.tracklist_updated(&tracks);
    shell.stack.set_visible_child_name("queue");
    wait_for("deferred queue rebuilds", || {
        shell.queue_page.rendered_rows() == 2
    });
    let heartbeat = Rc::new(Cell::new(0_u32));
    let timer = glib::timeout_add_local(Duration::from_millis(12), {
        let heartbeat = heartbeat.clone();
        let player = player.clone();
        move || {
            let tick = heartbeat.get().saturating_add(1);
            heartbeat.set(tick);
            player.update_progress(&Duration::from_millis(u64::from(tick) * 12));
            glib::ControlFlow::Continue
        }
    });
    let sidebar_page = shell.root.sidebar().unwrap();
    let content_page = shell.root.content().unwrap();
    let sidebar = sidebar_page
        .child()
        .and_downcast::<adw::ToolbarView>()
        .unwrap()
        .content()
        .and_downcast::<gtk4::ScrolledWindow>()
        .unwrap();
    let sidebar_scroll = sidebar;
    let sidebar = sidebar_scroll
        .child()
        .and_downcast::<gtk4::Viewport>()
        .unwrap()
        .child()
        .and_downcast::<gtk4::ListBox>()
        .unwrap();
    let sort = &shell.sort_button;
    let root_changes = Rc::new(Cell::new(0_u32));
    for widget in [
        sidebar_page.upcast_ref::<gtk4::Widget>(),
        content_page.upcast_ref(),
        sort.upcast_ref(),
    ] {
        let changes = root_changes.clone();
        widget.connect_root_notify(move |_| changes.set(changes.get().saturating_add(1)));
    }
    if std::env::var("GTK_A11Y").as_deref() == Ok("atspi") {
        assert_eq!(sort.at_context().type_().name(), "GtkAtSpiContext");
    }

    for (index, (view, _, _)) in DESTINATIONS.into_iter().enumerate() {
        let row = sidebar.row_at_index(i32::try_from(index).unwrap()).unwrap();
        assert_eq!(row.widget_name(), view);
        sidebar.select_row(Some(&row));
        assert_eq!(shell.stack.visible_child_name().as_deref(), Some(view));
    }

    let player_roots = Rc::new(Cell::new(0_u32));
    for widget in player_resize_widgets(&player) {
        let changes = player_roots.clone();
        widget.connect_root_notify(move |_| changes.set(changes.get().saturating_add(1)));
    }

    let initial_player_roots = player_roots.get();
    let started = Instant::now();
    let cpu_before = cpu_ticks("/proc/self/stat");
    let gtk_cpu_before = cpu_ticks("/proc/thread-self/stat");
    let mut narrowest = i32::MAX;
    let mut widest_minimum = 0;
    for (item, page, id, density, color, accent, mode) in [
        (
            2,
            "albums",
            CLASSIC_ID,
            Density::Normal,
            ColorMode::Light,
            AccentMode::Cover,
            NavigationMode::Standard,
        ),
        (
            3,
            "artists",
            CLASSIC_ID,
            Density::Compact,
            ColorMode::Amoled,
            AccentMode::Cover,
            NavigationMode::Compact,
        ),
        (
            4,
            "playlists",
            ORIGINAL_ID,
            Density::Normal,
            ColorMode::System,
            AccentMode::System,
            NavigationMode::Compact,
        ),
        (
            1,
            "tracks",
            ORIGINAL_ID,
            Density::Compact,
            ColorMode::Dark,
            AccentMode::Manual,
            NavigationMode::Standard,
        ),
    ] {
        for mode in [NavigationMode::Standard, NavigationMode::Compact, mode] {
            apply(
                &appearance,
                id,
                density,
                color,
                accent,
                mode,
                PlayerSize::Standard,
            );
            for (index, (_, title, icon)) in DESTINATIONS.iter().enumerate() {
                let row = sidebar.row_at_index(i32::try_from(index).unwrap()).unwrap();
                assert_eq!(row.tooltip_text().as_deref(), Some(*title));
                assert!(gtk4::test_accessible_has_property(
                    &row,
                    gtk4::AccessibleProperty::Label
                ));
                let content = row.child().unwrap();
                let image = content.first_child().and_downcast::<gtk4::Image>().unwrap();
                assert_eq!(image.icon_name().as_deref(), Some(*icon));
                assert!(gtk4::IconTheme::for_display(&row.display()).has_icon(icon));
                let label = content.last_child().unwrap();
                assert_eq!(label.is_visible(), mode == NavigationMode::Standard);
            }
        }
        let player_heights = [PlayerSize::Standard, PlayerSize::Compact].map(|size| {
            apply(&appearance, id, density, color, accent, mode, size);
            pump_for(Duration::from_millis(75));
            check_compact_player(&player, size == PlayerSize::Compact);
            check_steady_transport(&player, &tracks, &window, id, size);
            player.revealer.height()
        });
        eprintln!(
            "{id} at {}px: Standard / Compact heights = {player_heights:?}",
            window.width()
        );
        assert!(player_heights[1] < player_heights[0], "{player_heights:?}");
        let size = if item % 2 == 0 {
            PlayerSize::Standard
        } else {
            PlayerSize::Compact
        };
        apply(&appearance, id, density, color, accent, mode, size);
        let player_changes = player_roots.get();
        sidebar.select_row(sidebar.row_at_index(item).as_ref());
        assert_eq!(shell.stack.visible_child_name().as_deref(), Some(page));
        assert!(
            gtk4::prelude::WidgetExt::activate_action(&window, "win.library-filter", None).is_ok()
        );
        assert!(shell.filter_entry.is_visible());
        assert_eq!(
            shell.filter_entry.placeholder_text().as_deref(),
            Some(
                if page == "tracks" {
                    "Filter favorite tracks…".to_owned()
                } else {
                    format!("Filter {page}…")
                }
                .as_str()
            ),
        );
        wait_for("sort button maps", || sort.is_mapped());
        let popover = sort.popover().unwrap();
        // The headless test has no input event to authorize a Wayland grab.
        popover.set_autohide(false);
        sort.popup();
        wait_for("sort menu opens", || popover.is_mapped());
        if std::env::var("GTK_A11Y").as_deref() == Ok("atspi") {
            assert_eq!(popover.at_context().type_().name(), "GtkAtSpiContext");
        }

        if accent == AccentMode::Cover {
            for pixel in [[255, 40, 10, 255], [20, 60, 240, 255]] {
                let texture = gdk::MemoryTexture::new(
                    1,
                    1,
                    gdk::MemoryFormat::R8g8b8a8,
                    &glib::Bytes::from_owned(pixel),
                    4,
                );
                set_fixture_cover(&player, &texture);
                assert!(window.has_css_class("design-custom-accent"));
            }
        }
        let before = heartbeat.get();
        let widths = (340..941).step_by(25);
        for width in widths.clone().rev().chain(widths) {
            window.set_default_size(width, 310);
            pump_for(Duration::from_millis(24));
        }
        wait_for("wide window", || window.width() >= 900);
        settle_narrow_resize(&window, content, 340);
        narrowest = narrowest.min(window.width());
        widest_minimum = widest_minimum.max(window.width());
        assert!(!shell.root.is_collapsed());
        assert!(sidebar.is_mapped(), "sidebar disappeared during resize");
        assert_eq!(sidebar.selected_row().unwrap().index(), item);
        assert_eq!(
            root_changes.get(),
            0,
            "navigation was re-rooted during resize"
        );
        assert_eq!(
            player_roots.get(),
            player_changes,
            "window resize re-rooted the player"
        );
        sort.popdown();
        wait_for("sort menu closes", || !popover.is_mapped());
        let narrow_player_heights = [PlayerSize::Standard, PlayerSize::Compact].map(|size| {
            apply(&appearance, id, density, color, accent, mode, size);
            pump_for(Duration::from_millis(75));
            check_steady_transport(&player, &tracks, &window, id, size);
            player.revealer.height()
        });
        eprintln!(
            "{id} at {}px: Standard / Compact heights = {narrow_player_heights:?}",
            window.width()
        );
        apply(&appearance, id, density, color, accent, mode, size);
        assert!(
            sort.activate_action("library.sort", Some(&"alphabetical".to_variant()))
                .is_ok()
        );
        assert_eq!(sort.label().as_deref(), Some("Alphabetical"));
        assert!(
            heartbeat.get().saturating_sub(before) >= 4,
            "GTK event loop stalled"
        );
        let (minimum, _, _, _) = content.measure(gtk4::Orientation::Horizontal, -1);
        assert!(
            minimum <= window.width(),
            "Minimum {minimum} exceeds allocated window width {}",
            window.width()
        );
        assert_eq!(
            content_page.width(),
            navigation.width(),
            "navigation overflowed its allocation"
        );
        assert!(
            shell.filter_entry.is_mapped(),
            "library filter is inaccessible"
        );
        assert!(player.revealer.reveals_child());
        let width = window.width();
        window.set_default_size(width, 170);
        pump_for(Duration::from_millis(100));
        let adjustment = sidebar_scroll.vadjustment();
        if adjustment.upper() > adjustment.page_size() {
            adjustment.set_value(adjustment.upper() - adjustment.page_size());
            assert!(adjustment.value() > 0.0);
        }
        let last = sidebar.row_at_index(5).unwrap();
        assert!(
            last.grab_focus(),
            "last destination must remain keyboard reachable"
        );
        assert_eq!(
            sidebar_scroll
                .child()
                .and_downcast::<gtk4::Viewport>()
                .unwrap()
                .child()
                .as_ref(),
            Some(sidebar.upcast_ref())
        );

        window.set_default_size(940, 640);
        wait_for("restored wide window", || window.width() >= 900);
    }
    eprintln!(
        "Player root changes during profile or player-size switches: {}. Zero during window resize.",
        player_roots.get().saturating_sub(initial_player_roots)
    );
    eprintln!(
        "Resize workload: {:.2}s, {} heartbeat callbacks, {} root changes,          {narrowest}–{widest_minimum} px narrow widths, {:?} process and {:?} GTK thread CPU ticks",
        started.elapsed().as_secs_f64(),
        heartbeat.get(),
        root_changes.get(),
        cpu_ticks("/proc/self/stat")
            .zip(cpu_before)
            .map(|(end, start)| end.saturating_sub(start)),
        cpu_ticks("/proc/thread-self/stat")
            .zip(gtk_cpu_before)
            .map(|(end, start)| end.saturating_sub(start)),
    );

    assert!(gtk4::prelude::WidgetExt::activate_action(&window, "win.catalog-search", None).is_ok());
    assert_eq!(
        navigation
            .visible_page()
            .and_then(|page| page.tag())
            .as_deref(),
        Some("search")
    );
    assert!(gtk4::prelude::WidgetExt::activate_action(&window, "win.library-filter", None).is_ok());
    assert_eq!(navigation.visible_page().as_ref(), Some(&page));
    assert!(shell.filter_entry.is_visible());

    assert_eq!(
        app.accels_for_action("win.library-search"),
        ["<Shift><Control>f"]
    );
    assert!(gtk4::prelude::WidgetExt::activate_action(&window, "win.library-search", None).is_ok());
    let search = navigation.visible_page().unwrap();
    let scopes = search.child().and_downcast::<gtk4::Stack>().unwrap();
    assert_eq!(search.tag().as_deref(), Some("search"));
    assert_eq!(scopes.visible_child_name().as_deref(), Some("library"));
    shell.library_search.set_query("synthetic query");
    assert!(gtk4::prelude::WidgetExt::activate_action(&window, "win.catalog-search", None).is_ok());
    assert_eq!(navigation.visible_page().as_ref(), Some(&search));
    assert_eq!(scopes.visible_child_name().as_deref(), Some("catalog"));
    assert_eq!(shell.search_page.query(), "synthetic query");
    assert!(gtk4::prelude::WidgetExt::activate_action(&window, "win.library-search", None).is_ok());
    assert_eq!(navigation.visible_page().as_ref(), Some(&search));
    assert_eq!(scopes.visible_child_name().as_deref(), Some("library"));
    assert!(gtk4::prelude::WidgetExt::activate_action(&window, "win.library-filter", None).is_ok());
    assert_eq!(navigation.visible_page().as_ref(), Some(&page));
    assert!(shell.filter_entry.is_visible());
    assert!(commands.try_recv().is_err(), "search changed playback");

    let detail = adw::NavigationPage::builder()
        .title("Synthetic detail")
        .child(&gtk4::Label::new(Some("Synthetic detail")))
        .build();
    navigation.push(&detail);
    assert_eq!(navigation.visible_page().as_ref(), Some(&detail));
    assert!(gtk4::prelude::WidgetExt::activate_action(&window, "win.catalog-search", None).is_ok());
    let catalog = navigation.visible_page().unwrap();
    assert!(sidebar.is_mapped());
    assert_eq!(catalog.tag().as_deref(), Some("search"));
    let result_detail = adw::NavigationPage::builder()
        .title("Synthetic result")
        .child(&gtk4::Label::new(Some("Synthetic result")))
        .build();
    navigation.push(&result_detail);
    assert!(gtk4::prelude::WidgetExt::activate_action(&window, "win.catalog-search", None).is_ok());
    assert_eq!(navigation.visible_page().as_ref(), Some(&catalog));
    assert!(
        gtk4::prelude::WidgetExt::activate_action(&window, "win.close-catalog-search", None)
            .is_ok()
    );
    assert_eq!(navigation.visible_page().as_ref(), Some(&detail));
    navigation.pop();
    assert_eq!(app.accels_for_action("win.player-fullscreen"), ["F11"]);
    assert_eq!(
        app.accels_for_action("win.leave-player-fullscreen"),
        ["Escape"]
    );
    timer.remove();
    settle_narrow_resize(&window, content, 360);
    let mut exits = 0;
    for (profile, size) in [
        (CLASSIC_ID, PlayerSize::Compact),
        (ORIGINAL_ID, PlayerSize::Standard),
    ] {
        apply(
            &appearance,
            profile,
            Density::Normal,
            ColorMode::System,
            AccentMode::System,
            NavigationMode::Compact,
            size,
        );
        sidebar.select_row(navigation::destination_row(&sidebar, "tracks").as_ref());
        assert!(
            gtk4::prelude::WidgetExt::activate_action(&window, "win.catalog-search", None).is_ok()
        );
        let return_page = navigation.visible_page().unwrap();
        wait_for("catalog is visible", || return_page.is_mapped());
        pump_for(Duration::from_millis(220));
        shell.search_page.focus();
        let previous_focus = gtk4::prelude::RootExt::focus(&window);
        let texture = gdk::MemoryTexture::new(
            448,
            448,
            gdk::MemoryFormat::R8g8b8a8,
            &glib::Bytes::from_owned(vec![100; 448 * 448 * 4]),
            448 * 4,
        );
        set_fixture_cover(&player, &texture);
        player.update_progress(&Duration::from_secs(31));
        player.set_volume(0.25);

        for pass in 0..2 {
            assert!(
                gtk4::prelude::WidgetExt::activate_action(&window, "win.player-fullscreen", None)
                    .is_ok()
            );
            wait_for("Now Playing page", || !shell.widget().is_mapped());
            if std::env::var_os("QOBINE_TEST_FULLSCREEN").is_some() {
                wait_for("F11 fullscreen", || window.is_fullscreen());
            }
            if window.is_fullscreen() {
                wait_for("adaptive artwork allocation", || {
                    fixture_cover_width(&player) > 200
                });
            }
            super::super::now_playing_bar::check_now_playing(&player);
            if exits == 0 && pass == 0 {
                player.update_favorites(&HashSet::new());
                super::super::now_playing_bar::exercise_now_playing_controls(
                    &player,
                    |test| {
                        wait_for("Now Playing control", test);
                    },
                    &mut commands,
                );
                assert_eq!(
                    *favorite_requests.borrow(),
                    vec![(42, true), (42, false), (42, true)]
                );
            }
            assert!(
                commands.try_recv().is_err(),
                "view switch sent a playback command"
            );
            if pass == 0 {
                super::super::now_playing_bar::close_fixture_view(&player);
            } else {
                assert!(
                    gtk4::prelude::WidgetExt::activate_action(
                        &window,
                        "win.leave-player-fullscreen",
                        None
                    )
                    .is_ok()
                );
            }
            wait_for("return from Now Playing", || {
                !window.is_fullscreen() && shell.widget().is_mapped()
            });
            assert_eq!(navigation.visible_page().as_ref(), Some(&return_page));
            if let Some(previous_focus) = previous_focus.as_ref() {
                assert_eq!(
                    gtk4::prelude::RootExt::focus(&window).as_ref(),
                    Some(previous_focus)
                );
            }
            assert_eq!(shell.stack.visible_child_name().as_deref(), Some("tracks"));
            check_compact_player(&player, size == PlayerSize::Compact);
            exits += 1;
        }
    }
    rendered::exercise_rendered_ui(&window, &navigation, &appearance, &shell, &player);
    frosted_rendered::exercise(
        &window,
        &navigation,
        &appearance,
        &shell,
        &player,
        &opened_playlist,
        &controls,
    );
    frosted_rendered::exercise_fusion(&window, &appearance, &shell, &player, &controls);
    assert!(
        commands.try_recv().is_err(),
        "search or layout changed playback"
    );
    check_virtual_favorites(&shell, &mut commands);
    assert!(
        gtk4::prelude::WidgetExt::activate_action(&window, "win.player-fullscreen", None).is_ok()
    );
    wait_for("Now Playing before logout", || !shell.widget().is_mapped());
    player.update(&Tracklist::default());
    wait_for("logout leaves Now Playing", || {
        !window.is_fullscreen() && shell.widget().is_mapped()
    });
    assert!(!player.revealer.reveals_child());
    let before = root_changes.get();
    let idle_cpu = cpu_ticks("/proc/thread-self/stat");
    pump_for(Duration::from_millis(500));
    assert_eq!(
        root_changes.get(),
        before,
        "navigation kept re-rooting at rest"
    );
    eprintln!(
        "Settled for 500 ms. {:?} GTK thread CPU ticks.",
        cpu_ticks("/proc/thread-self/stat")
            .zip(idle_cpu)
            .map(|(end, start)| end.saturating_sub(start)),
    );
    window.close();
}

fn check_virtual_favorites(
    shell: &AppShell,
    commands: &mut tokio::sync::broadcast::Receiver<controls_module::controls::ControlCommand>,
) {
    use controls_module::controls::ControlCommand;
    use gtk4::{ListScrollFlags, ListView, ScrolledWindow};

    let page = &shell.favorite_tracks_page;
    let tracks: Vec<_> = (0..1200)
        .rev()
        .map(|id| Track {
            id,
            title: format!("Fixture {id:04}"),
            artist_name: Some("Synthetic artist".into()),
            album_title: Some(
                if id % 2 == 0 {
                    "Even album"
                } else {
                    "Odd album"
                }
                .into(),
            ),
            available: true,
            ..Track::default()
        })
        .collect();
    page.load(tracks, &[]);
    shell.stack.set_visible_child_name("tracks");
    let list = page
        .widget()
        .first_child()
        .and_downcast::<ScrolledWindow>()
        .unwrap()
        .child()
        .and_downcast::<ListView>()
        .unwrap();
    wait_for("virtual favorites mapped", || list.is_mapped());
    let model = list.model().unwrap();
    assert_eq!(model.n_items(), 1200);
    let materialized = || {
        let mut count = 0;
        let mut child = list.first_child();
        while let Some(row) = child {
            count += usize::from(row.first_child().is_some());
            child = row.next_sibling();
        }
        count
    };
    assert!(materialized() < 500, "GTK built too many favorite rows");
    page.set_sort(FavoriteSort::Alphabetical);
    page.filter("EVEN ALBUM");
    assert_eq!(model.n_items(), 600);
    page.set_current_track(Some(1198));
    list.scroll_to(599, ListScrollFlags::FOCUS | ListScrollFlags::SELECT, None);
    let current = || {
        let mut child = list.first_child();
        while let Some(list_row) = child {
            child = list_row.next_sibling();
            if let Some(row) = list_row.first_child()
                && row.has_css_class("current-track")
                && row.is_mapped()
            {
                return row.last_child().and_downcast::<gtk4::MenuButton>();
            }
        }
        None
    };
    wait_for("last filtered favorite is materialized", || {
        current().is_some()
    });
    assert!(model.is_selected(599));
    assert!(materialized() < 500);
    gtk4::prelude::WidgetExt::activate_action(&current().unwrap(), "track.play-next", None)
        .unwrap();
    let Ok(ControlCommand::PlayTracksNext { tracks }) = commands.try_recv() else {
        panic!("recycled row has no play-next action");
    };
    assert_eq!(tracks[0].id, 1198);
    list.emit_by_name::<()>("activate", &[&599_u32]);
    let Ok(ControlCommand::Tracks {
        tracks,
        shuffle: false,
        index: 599,
    }) = commands.try_recv()
    else {
        panic!("activating a filtered favorite did not preserve its position");
    };
    assert_eq!(
        tracks.iter().map(|track| track.id).collect::<Vec<_>>(),
        (0..1200).step_by(2).collect::<Vec<_>>()
    );
    page.filter("no match");
    assert_eq!(model.n_items(), 0);
    page.filter("");
    page.set_sort(FavoriteSort::DateAdded);
    list.emit_by_name::<()>("activate", &[&0_u32]);
    let Ok(ControlCommand::Tracks {
        tracks,
        shuffle: false,
        index: 0,
    }) = commands.try_recv()
    else {
        panic!("unfiltered favorites are not playable");
    };
    assert_eq!(tracks.first().map(|track| track.id), Some(1199));
    assert_eq!(tracks.last().map(|track| track.id), Some(0));
    page.load(Vec::new(), &[]);
    page.set_current_track(None);
}

// A mapped widget can still carry the previous frame's geometry.
fn wait_for_window_paint(window: &adw::ApplicationWindow) {
    let clock = window.frame_clock().unwrap();
    let painted = Rc::new(Cell::new(false));
    let handler = clock.connect_after_paint({
        let painted = painted.clone();
        move |_| painted.set(true)
    });
    window.queue_draw();
    wait_for("window frame drawn", || painted.get());
    clock.disconnect(handler);
}

fn check_steady_transport(
    player: &NowPlayingBar,
    tracks: &Tracklist,
    window: &adw::ApplicationWindow,
    profile: &str,
    size: PlayerSize,
) {
    use super::super::now_playing_bar::transport_geometry;

    wait_for_window_paint(window);
    let geometry = transport_geometry(player);
    let width = window.width();
    let mut short = Tracklist::default();
    short.push_track(Track {
        id: 5,
        title: "Short".into(),
        duration_seconds: 97_200,
        ..Track::default()
    });
    short.skip_to_track(0);
    player.update(&short);
    player.update_now_playing_button_icon(Status::Buffering);
    player.update_progress(&Duration::from_secs(96_000));
    wait_for_window_paint(window);
    assert_eq!(window.width(), width);
    assert_eq!(transport_geometry(player), geometry);
    player.update(tracks);
    player.update_now_playing_button_icon(Status::Playing);
    wait_for_window_paint(window);
    assert_eq!(window.width(), width);
    assert_eq!(transport_geometry(player), geometry);
    eprintln!("{profile} {size:?} at {width}px transport and timeline (x, width): {geometry:?}");
}

fn pump_for(duration: Duration) {
    let started = Instant::now();
    let context = glib::MainContext::default();
    while started.elapsed() < duration {
        context.iteration(false);
        std::thread::sleep(Duration::from_millis(2));
    }
}

fn settle_narrow_resize(window: &adw::ApplicationWindow, content: &gtk4::Stack, width: i32) {
    // The test compositors can coalesce the final request in the rapid sweep.
    let main = content.visible_child().unwrap();
    for offset in 0..4 {
        window.set_default_size(width + offset, 300 + offset);
        pump_for(Duration::from_millis(100));
        if main.width() == MAIN_WINDOW_MIN_WIDTH && main.height() == MAIN_WINDOW_MIN_HEIGHT {
            return;
        }
    }
    assert_eq!(
        (main.width(), main.height()),
        (MAIN_WINDOW_MIN_WIDTH, MAIN_WINDOW_MIN_HEIGHT),
        "Expected both axes to settle at the content minimum",
    );
}

fn wait_for(label: &str, condition: impl Fn() -> bool) {
    let started = Instant::now();
    while !condition() {
        assert!(
            started.elapsed() < Duration::from_secs(3),
            "{label} did not settle"
        );
        pump_for(Duration::from_millis(8));
    }
}

// Linux exposes process and thread CPU time in clock ticks.
fn cpu_ticks(path: &str) -> Option<u64> {
    let stat = std::fs::read_to_string(path).ok()?;
    let (_, tail) = stat.rsplit_once(')')?;
    let mut fields = tail.split_whitespace();
    let user: u64 = fields.nth(11)?.parse().ok()?;
    let system = fields.next()?.parse().ok()?;
    user.checked_add(system)
}
