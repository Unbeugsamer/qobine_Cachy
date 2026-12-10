use std::path::Path;

use controls_module::models::{PlaylistSimple, Track};

use super::{rendered::*, *};
use crate::ui::{
    DetailPage,
    album_detail_page::AlbumDetailPage,
    appearance::{set_fixture_colors, set_fixture_layout, set_fixture_material},
    artist_detail_page::ArtistDetailPage,
    design::{EffectStrength, FROSTED_ID, GLASS_HIGH, GLASS_MAX, GLASS_MIN, Motion},
    now_playing_bar::{check_frosted_metadata, show_windowed_fixture},
    playlist_detail_page::PlaylistDetailPage,
};

pub(super) fn exercise(
    window: &adw::ApplicationWindow,
    navigation: &adw::NavigationView,
    appearance: &Appearance,
    shell: &AppShell,
    player: &NowPlayingBar,
    opened_playlist: &Cell<Option<u32>>,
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
            .collect(),
        &[],
    );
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
    set_fixture_colors(appearance, ColorMode::Dark, EffectStrength::Off);
    pump_for(Duration::from_millis(100));
    assert!(window.has_css_class("frosted-style"));
    let theme = gtk4::IconTheme::for_display(&WidgetExt::display(window));
    for (name, _, _) in navigation::DESTINATIONS {
        let icon = format!(
            "qobine-frosted-{}-symbolic",
            if name == "tracks" { "favorites" } else { name }
        );
        assert!(theme.has_icon(&icon), "{icon}");
    }
    assert!(visible_album_columns(window) >= 4);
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
    let inactive = window.state_flags().contains(gtk4::StateFlags::BACKDROP);
    window.set_state_flags(gtk4::StateFlags::BACKDROP, false);
    save("frosted-glass-inactive");
    if !inactive {
        window.unset_state_flags(gtk4::StateFlags::BACKDROP);
    }
    check_motion(window, appearance, shell, player);
    check_collection_views(window, shell, &fixture_albums, &|view| {
        save(&view.replace("classic-", "frosted-"));
    });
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
    check_steady_transport(player, &tracks, window, FROSTED_ID, PlayerSize::Standard);
    set_fixture_cover(player, &fixture_cover);
    player.update_progress(&Duration::from_secs(102));
    paint_track_rows(window);
    save("frosted-favorites-light-off");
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
    paint_track_rows(window);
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
    long_title.skip_to_track(0);
    player.update(&long_title);
    set_fixture_cover(player, &cover_motif(0));
    pump_for(Duration::from_millis(220));
    check_frosted_metadata(player);
    save("frosted-now-playing-long-metadata");
    player.update(&tracks);
    set_fixture_cover(player, &cover_motif(0));
    resize_fixture(window, 640, 500);
    save("frosted-now-playing-minimum");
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
    save("frosted-now-playing-dark-strong");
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

    if std::env::var_os("QOBINE_FROSTED_BENCH").is_some() {
        benchmark(window, appearance, shell, player, &fixture_albums);
    }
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
    record_motion(window, "page-and-play", || {
        shell.stack.set_visible_child_name("queue");
        player.update_now_playing_button_icon(Status::Paused);
    });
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

fn record_motion(window: &adw::ApplicationWindow, name: &str, advance: impl FnOnce()) {
    let Some(output) = std::env::var_os("QOBINE_UI_SCREENSHOTS") else {
        advance();
        return;
    };
    let folder = Path::new(&output).join("motion");
    std::fs::create_dir_all(&folder).unwrap();
    pump_for(Duration::from_millis(55));
    let mut frames = vec![capture_window(window)];
    advance();
    for _ in 1..=12 {
        pump_for(Duration::from_millis(12));
        frames.push(capture_window(window));
    }
    for (frame, texture) in frames.iter().enumerate() {
        texture
            .save_to_png(folder.join(format!("{name}-{frame:02}.png")))
            .unwrap();
    }
}

fn artwork_layer(window: &adw::ApplicationWindow) -> gtk4::Picture {
    descendants(window.upcast_ref())
        .into_iter()
        .find(|widget| widget.has_css_class("now-playing-artwork-blur"))
        .and_downcast()
        .unwrap()
}

fn check_mask(layer: &gtk4::Picture) {
    let texture = layer.paintable().and_downcast::<gdk::Texture>().unwrap();
    assert_eq!((texture.width(), texture.height()), (320, 320));
    let mut downloader = gdk::TextureDownloader::new(&texture);
    downloader.set_format(gdk::MemoryFormat::R8g8b8a8);
    let (pixels, stride) = downloader.download_bytes();
    let alpha = |x: usize, y: usize| pixels.as_ref()[y * stride + x * 4 + 3];
    assert_eq!(alpha(0, 0), 0);
    assert_eq!(alpha(319, 319), 0);
    assert!(alpha(160, 160) > alpha(280, 160));
    assert!(alpha(280, 160) > alpha(317, 160));
}

fn check_dock(shell: &AppShell, window: &adw::ApplicationWindow, compact: bool) {
    let dock = shell
        .sidebar
        .ancestor(adw::ToolbarView::static_type())
        .unwrap();
    let bounds = dock.compute_bounds(window).unwrap();
    let workspace = shell.root.compute_bounds(window).unwrap();
    assert!(bounds.height() + 80.0 < workspace.height(), "{bounds:?}");
    assert!(bounds.y() > workspace.y() + 20.0);
    eprintln!("Frosted dock compact={compact}: {bounds:?} in {workspace:?}");
    assert_eq!(bounds.width() < 88.0, compact);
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
    assert!(bounds.x() >= 48.0, "{bounds:?}");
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
    for (index, artwork) in widgets_with_class(window, "track-list-cover")
        .iter()
        .enumerate()
    {
        artwork
            .last_child()
            .and_downcast::<gtk4::Picture>()
            .unwrap()
            .set_paintable(Some(&fixture_art(index)));
    }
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
        "Field Notes",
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
        [[20, 23, 49], [152, 62, 70], [238, 126, 62], [253, 229, 176]],
    ][variant];
    let pixels = (0..SIZE)
        .flat_map(|y| {
            (0..SIZE).flat_map(move |x| {
                let sun = x.abs_diff(126).pow(2) + y.abs_diff(67).pow(2) < 33 * 33;
                let color = if sun {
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
        let p95 = frame_interval_p95(window, || {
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
            "5A benchmark {id} {effect:?}: apply {applied:?}, workload {elapsed:?}, p95 frame interval {p95:?} ms, CPU ticks {:?}, 8s playback CPU ticks {:?}, 2s static CPU ticks {:?}, frames {frames:?}, {rss:?}",
            worked
                .zip(cpu)
                .map(|(end, start)| end.saturating_sub(start)),
            resting
                .zip(worked)
                .map(|(end, start)| end.saturating_sub(start)),
            idle.zip(resting)
                .map(|(end, start)| end.saturating_sub(start))
        );
        let scroll_p95 = frame_interval_p95(window, || {
            for index in 0..48 {
                scroll.set_value(scroll.upper() * f64::from(index) / 52.0);
                pump_for(Duration::from_millis(18));
            }
        });
        eprintln!("5A scroll-only benchmark {id} {effect:?}: p95 frame interval {scroll_p95:?} ms");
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

fn frame_interval_p95(window: &adw::ApplicationWindow, work: impl FnOnce()) -> Option<i64> {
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
        .map(|pair| (pair[1] - pair[0]) / 1000)
        .collect();
    intervals.sort_unstable();
    intervals.get(intervals.len() * 95 / 100).copied()
}
