use super::*;

pub(super) fn exercise_rendered_ui(
    window: &adw::ApplicationWindow,
    navigation: &adw::NavigationView,
    appearance: &Appearance,
    shell: &AppShell,
    player: &NowPlayingBar,
) {
    use crate::ui::appearance::set_fixture_layout;

    let mut tracks = Tracklist::default();
    tracks.push_track(Track {
        id: 501,
        title: "Harbor Lights".into(),
        artist_name: Some("Northline".into()),
        album_title: Some("After the Tide".into()),
        duration_seconds: 210,
        ..Default::default()
    });
    tracks.skip_to_track(0);
    player.update(&tracks);
    set_fixture_cover(player, &fixture_art(0));
    let save = |name: &str| {
        if let Some(output) = capture_directory(name) {
            pump_for(Duration::from_millis(100));
            save_window_capture(window, &output.join(format!("{name}.png")));
        }
    };
    navigation.pop();
    pump_for(Duration::from_millis(300));
    resize_fixture(window, 1120, 670);
    set_fixture_layout(
        appearance,
        CLASSIC_ID,
        NavigationMode::Standard,
        PlayerSize::Compact,
        false,
    );
    shell.stack.set_visible_child_name("albums");
    let albums = fixture_albums();
    shell.albums_page.borrow_mut().load(albums.clone());
    pump_for(Duration::from_millis(100));
    let sidebar_scroll = shell
        .sidebar
        .ancestor(gtk4::ScrolledWindow::static_type())
        .and_downcast::<gtk4::ScrolledWindow>()
        .unwrap();
    sidebar_scroll.vadjustment().set_value(0.0);
    pump_for(Duration::from_millis(100));
    assert_mapped_in(&shell.header_search, window);
    let discover = navigation::destination_row(&shell.sidebar, "discover").unwrap();
    let tracks_row = navigation::destination_row(&shell.sidebar, "tracks").unwrap();
    let browse = discover.header().and_downcast::<gtk4::Label>().unwrap();
    let my_music = tracks_row
        .header()
        .and_then(|header| header.first_child())
        .and_downcast::<gtk4::Label>()
        .unwrap();
    assert_eq!(browse.label(), "Browse");
    assert_eq!(my_music.label(), "My Music");
    assert_mapped_in(&browse, window);
    assert_mapped_in(&my_music, window);
    assert_eq!(
        shell.sidebar.row_at_index(5).unwrap().widget_name(),
        "queue"
    );
    wait_for_window_paint(window);
    let small = visible_album_columns(window);
    save("classic-standard-albums-small");
    assert!(small >= 4, "only {small} small tiles at this width");

    set_fixture_layout(
        appearance,
        CLASSIC_ID,
        NavigationMode::Standard,
        PlayerSize::Compact,
        true,
    );
    wait_for_window_paint(window);
    let large = visible_album_columns(window);
    assert!(large < small, "{large} large and {small} small tiles");
    eprintln!(
        "Visual grid at {} px: {small} small versus {large} large tiles per row",
        window.width()
    );
    set_fixture_layout(
        appearance,
        ORIGINAL_ID,
        NavigationMode::Standard,
        PlayerSize::Compact,
        true,
    );
    wait_for_window_paint(window);
    assert!(visible_album_columns(window) < small);
    save("original-standard-albums-large");

    let favorite_tracks = fixture_tracks();
    shell
        .favorite_tracks_page
        .load(favorite_tracks.clone(), &[]);
    shell.stack.set_visible_child_name("tracks");
    pump_for(Duration::from_millis(100));
    assert_mapped_in(&shell.filter_entry, window);
    assert_eq!(
        shell.filter_entry.placeholder_text().as_deref(),
        Some("Filter favorite tracks…")
    );
    assert!(WidgetExt::activate_action(window, "win.library-filter", None).is_ok());
    let focus = gtk4::prelude::RootExt::focus(window).unwrap();
    assert!(
        focus.is_ancestor(&shell.filter_entry)
            || focus == shell.filter_entry.clone().upcast::<gtk4::Widget>()
    );
    shell.filter_entry.set_text("Harbor");
    assert_eq!(shell.filter_entry.text(), "Harbor");
    shell.filter_entry.emit_by_name::<()>("stop-search", &[]);
    assert!(shell.filter_entry.text().is_empty());
    assert_mapped_in(&shell.filter_entry, window);
    save("original-favorite-tracks");

    set_fixture_layout(
        appearance,
        CLASSIC_ID,
        NavigationMode::Compact,
        PlayerSize::Compact,
        false,
    );
    pump_for(Duration::from_millis(100));
    assert!(!browse.is_mapped() && !my_music.is_mapped());
    assert_mapped_in(&discover, window);
    save("classic-compact-navigation");

    check_collection_views(window, shell, &albums, &save);
    shell.stack.set_visible_child_name("tracks");
    pump_for(Duration::from_millis(100));
    let search = navigation.find_page("search").unwrap();
    let shown = Rc::new(Cell::new(false));
    // GTK maps an incoming page before it finishes sliding into the window.
    let shown_handler = search.connect_shown({
        let shown = shown.clone();
        move |_| shown.set(true)
    });
    shell.header_search.set_text("Harbor");
    assert_eq!(navigation.visible_page().as_ref(), Some(&search));
    assert_eq!(shell.search_page.query(), "Harbor");
    let results = controls_module::models::SearchResults {
        tracks: favorite_tracks.into_iter().take(4).collect(),
        albums: albums
            .into_iter()
            .take(3)
            .map(|album| controls_module::models::Album {
                id: album.id,
                title: album.title,
                artist: album.artist,
                ..Default::default()
            })
            .collect(),
        ..Default::default()
    };
    shell.search_page.fixture_results(results.clone());
    wait_for("search page finishes sliding into the window", || {
        shown.get()
    });
    search.disconnect(shown_handler);
    wait_for("catalog search entry is fully allocated", || {
        is_mapped_in(shell.search_page.search_entry(), window)
    });
    for label in ["All", "Tracks", "Albums", "Artists", "Playlists"] {
        let category = descendants(search.upcast_ref())
            .into_iter()
            .filter_map(|widget| widget.downcast::<gtk4::ToggleButton>().ok())
            .find(|button| button.is_mapped() && button.label().as_deref() == Some(label))
            .unwrap();
        assert_mapped_in(&category, window);
    }
    assert!(
        descendants(search.upcast_ref())
            .into_iter()
            .filter_map(|widget| widget.downcast::<gtk4::Button>().ok())
            .all(|button| button.label().as_deref() != Some("Filter current view"))
    );
    save("classic-qobuz-search");

    let library = descendants(search.upcast_ref())
        .into_iter()
        .filter_map(|widget| widget.downcast::<gtk4::Button>().ok())
        .find(|button| button.is_mapped() && button.label().as_deref() == Some("My Music"))
        .unwrap();
    assert_mapped_in(&library, window);
    library.emit_clicked();
    assert_eq!(shell.library_search.query(), "Harbor");
    shell.library_search.fixture_results(results);
    wait_for("My Music search entry is fully allocated", || {
        is_mapped_in(shell.library_search.search_entry(), window)
    });
    save("classic-my-music");
    let before = Rc::new(Cell::new(0));
    for widget in [
        discover.upcast_ref::<gtk4::Widget>(),
        shell.library_search.search_entry().upcast_ref(),
    ] {
        let before = before.clone();
        widget.connect_root_notify(move |_| before.set(before.get() + 1));
    }
    settle_narrow_resize(window, player.widget(), 360);
    assert_eq!(before.get(), 0);
    assert_mapped_in(&discover, window);
    assert_mapped_in(shell.library_search.search_entry(), window);
    let first_result = descendants(search.upcast_ref())
        .into_iter()
        .filter_map(|widget| widget.downcast::<gtk4::Label>().ok())
        .find(|label| label.label() == "Harbor Lights")
        .unwrap();
    let result_bounds = first_result.compute_bounds(window).unwrap();
    let pane = search.compute_bounds(window).unwrap();
    assert!(
        result_bounds.y() < pane.y() + pane.height(),
        "first result below the visible pane"
    );
    save("classic-small-window-search");
    shell
        .library_search
        .search_entry()
        .emit_by_name::<()>("stop-search", &[]);
    wait_for("return to favorites", || shell.filter_entry.is_mapped());
    assert_eq!(shell.stack.visible_child_name().as_deref(), Some("tracks"));
    assert!(shell.header_search.text().is_empty());
    for (profile, navigation) in [
        (CLASSIC_ID, NavigationMode::Standard),
        (ORIGINAL_ID, NavigationMode::Compact),
    ] {
        set_fixture_layout(appearance, profile, navigation, PlayerSize::Standard, true);
        settle_narrow_resize(window, player.widget(), 370);
        for view in ["albums", "artists", "playlists", "queue", "tracks"] {
            shell.stack.set_visible_child_name(view);
            wait_for("main window content fits", || {
                is_mapped_in(&shell.header_search, window)
                    && is_mapped_in(&player.revealer, window)
                    && (view == "queue" || is_mapped_in(&shell.filter_entry, window))
            });
            assert!(shell.header_search.width() >= 180);
            assert!(shell.stack.height() >= 200);
            if view == "playlists" {
                check_create_playlist(window);
            }
        }
        save(&format!("{profile}-minimum-standard-player"));
    }
}

pub(super) fn capture_directory(name: &str) -> Option<std::path::PathBuf> {
    let output = std::env::var_os("QOBINE_UI_SCREENSHOTS")?;
    if std::env::var("QOBINE_UI_CAPTURE")
        .is_ok_and(|names| !names.split(',').any(|entry| entry.trim() == name))
    {
        return None;
    }
    Some(output.into())
}

pub(super) fn check_collection_views(
    window: &adw::ApplicationWindow,
    shell: &AppShell,
    albums: &[AlbumSimple],
    save: &impl Fn(&str),
) {
    let editorial = [
        "Sea Glass Sessions",
        "Record Shop Picks",
        "Late Night Radio",
        "Morning Notes",
    ]
    .into_iter()
    .enumerate()
    .map(|(index, title)| PlaylistSimple {
        id: u32::try_from(index + 30).unwrap(),
        title: title.into(),
        ..Default::default()
    })
    .collect::<Vec<_>>();
    shell
        .discover_page
        .fixture_sections(albums.get(..6).unwrap(), &editorial);
    shell.artists_page.borrow_mut().load(vec![
        Artist {
            id: 21,
            name: "Northline".into(),
            ..Default::default()
        },
        Artist {
            id: 22,
            name: "The Quiet Hours".into(),
            ..Default::default()
        },
    ]);
    shell.playlists_page.borrow_mut().load(vec![
        PlaylistSimple {
            id: 24,
            title: "Slow Mornings".into(),
            is_owned: true,
            ..Default::default()
        },
        PlaylistSimple {
            id: 25,
            title: "Late Train Home".into(),
            ..Default::default()
        },
    ]);
    for (view, title) in [
        ("discover", "Discover"),
        ("artists", "Artists"),
        ("playlists", "Playlists"),
    ] {
        shell.stack.set_visible_child_name(view);
        pump_for(Duration::from_millis(120));
        let titles: Vec<_> = descendants(shell.content.upcast_ref())
            .into_iter()
            .filter_map(|widget| widget.downcast::<gtk4::Label>().ok())
            .filter(|label| label.is_mapped() && label.label() == title)
            .collect();
        assert_eq!(titles.len(), 1, "{title} heading must be visible once");
        assert_mapped_in(titles.first().unwrap(), window);
        assert_eq!(shell.filter_entry.is_mapped(), view != "discover");
        if view == "discover" {
            visible_album_columns(window);
            check_editorial_artwork(window);
        }
        if view == "playlists" {
            check_create_playlist(window);
        }
        save(&format!("classic-{view}"));
    }
}

pub(super) fn check_create_playlist(window: &adw::ApplicationWindow) {
    wait_for("create playlist button is allocated", || {
        descendants(window.upcast_ref())
            .into_iter()
            .any(|widget| widget.has_css_class("create-playlist") && is_mapped_in(&widget, window))
    });
    let plus = descendants(window.upcast_ref())
        .into_iter()
        .find(|widget| widget.has_css_class("create-playlist"))
        .and_downcast::<gtk4::Button>()
        .unwrap();
    assert_mapped_in(&plus, window);
    assert_eq!(plus.tooltip_text().as_deref(), Some("Create playlist"));
    assert_eq!(plus.icon_name().as_deref(), Some("qobine-add-symbolic"));
    assert!(
        plus.width() >= 30 && (plus.width() - plus.height()).abs() <= 8,
        "create playlist button measures {}×{}",
        plus.width(),
        plus.height()
    );
    let theme = gtk4::IconTheme::for_display(&WidgetExt::display(window));
    assert!(theme.has_icon("qobine-add-symbolic"));
    assert_mapped_in(&plus.child().and_downcast::<gtk4::Image>().unwrap(), window);
    assert!(gtk4::test_accessible_has_property(
        &plus,
        gtk4::AccessibleProperty::Label
    ));
}

pub(super) fn editorial_picture(artwork: &gtk4::Widget) -> gtk4::Picture {
    artwork
        .last_child()
        .and_downcast::<gtk4::AspectFrame>()
        .and_then(|frame| frame.child().and_downcast::<gtk4::Picture>())
        .expect("the editorial artwork has a proportional picture")
}

fn check_editorial_artwork(window: &adw::ApplicationWindow) {
    let artwork: Vec<_> = descendants(window.upcast_ref())
        .into_iter()
        .filter(|widget| widget.has_css_class("discover-playlist-artwork"))
        .collect();
    assert_eq!(artwork.len(), 4);
    for (index, ((width, height), artwork)) in [(112, 64), (64, 64), (0, 0), (12, 64)]
        .into_iter()
        .zip(artwork)
        .enumerate()
    {
        let picture = editorial_picture(&artwork);
        assert_eq!(picture.content_fit(), gtk4::ContentFit::Contain);
        let expected = matches!(index, 0 | 1);
        if width > 0 {
            picture.set_paintable(Some(&fixture_art_sized(index, width, height)));
        }
        assert_eq!(picture.is_visible(), expected);
        assert_eq!(artwork.first_child().unwrap().is_visible(), !expected);
        let expected = if window.has_css_class("frosted-style") {
            (236, 100)
        } else {
            (232, 132)
        };
        assert_eq!((artwork.width(), artwork.height()), expected);
    }
}

pub(super) fn resize_fixture(window: &adw::ApplicationWindow, width: i32, height: i32) {
    for offset in 0..4 {
        window.set_default_size(width + offset, height + offset);
        pump_for(Duration::from_millis(160));
        if window.width().abs_diff(width) < 20 && window.height().abs_diff(height) < 20 {
            return;
        }
    }
    panic!(
        "expected visual fixture near {width}×{height}, got {}×{}",
        window.width(),
        window.height()
    );
}

pub(super) fn is_mapped_in(
    widget: &impl IsA<gtk4::Widget>,
    window: &adw::ApplicationWindow,
) -> bool {
    let max_x = num_traits::cast::<_, f32>(window.width()).unwrap();
    let max_y = num_traits::cast::<_, f32>(window.height()).unwrap();
    widget.is_mapped()
        && widget.compute_bounds(window).is_some_and(|bounds| {
            bounds.width() > 0.0
                && bounds.height() > 0.0
                && bounds.x() >= 0.0
                && bounds.y() >= 0.0
                && bounds.x() + bounds.width() <= max_x
                && bounds.y() + bounds.height() <= max_y
        })
}

#[track_caller]
pub(super) fn assert_mapped_in(widget: &impl IsA<gtk4::Widget>, window: &adw::ApplicationWindow) {
    assert!(
        is_mapped_in(widget, window),
        "{} expected inside the window, mapped={}, bounds={:?}",
        widget.widget_name(),
        widget.is_mapped(),
        widget.compute_bounds(window),
    );
}

pub(super) fn descendants(widget: &gtk4::Widget) -> Vec<gtk4::Widget> {
    let mut result = Vec::new();
    let mut next = widget.first_child();
    while let Some(child) = next {
        next = child.next_sibling();
        if child.is_mapped() {
            result.extend(descendants(&child));
            result.push(child);
        }
    }
    result
}

pub(super) fn visible_album_columns(window: &adw::ApplicationWindow) -> usize {
    let mut first = None;
    let mut columns = 0;
    for (index, cover) in descendants(window.upcast_ref())
        .into_iter()
        .filter(|widget| widget.has_css_class("library-cover"))
        .enumerate()
    {
        let content = cover.first_child().unwrap();
        let bounds = content.compute_bounds(window).unwrap();
        assert!(
            (bounds.width() - bounds.height()).abs() <= 1.0,
            "cover is not square: {bounds:?}"
        );
        let title = cover
            .next_sibling()
            .unwrap()
            .compute_bounds(window)
            .unwrap();
        let artist = cover
            .next_sibling()
            .unwrap()
            .next_sibling()
            .unwrap()
            .compute_bounds(window)
            .unwrap();
        let (y, width, title_offset, artist_offset) = *first.get_or_insert((
            bounds.y(),
            bounds.width(),
            title.y() - bounds.y(),
            artist.y() - bounds.y(),
        ));
        assert!((bounds.width() - width).abs() <= 1.0);
        assert!((title.y() - bounds.y() - title_offset).abs() <= 1.0);
        assert!((artist.y() - bounds.y() - artist_offset).abs() <= 1.0);
        if (bounds.y() - y).abs() <= 1.0 {
            columns += 1;
        }
        if let Some(picture) = content.last_child().and_downcast::<gtk4::Picture>() {
            picture.set_paintable(Some(&fixture_art(index)));
        }
    }
    columns
}

pub(super) fn fixture_art(index: usize) -> gdk::MemoryTexture {
    if std::env::var_os("QOBINE_UI_SCREENSHOTS").is_some() {
        crate::ui::artwork::study_cover(index)
    } else {
        fixture_art_sized(index, 64, 64)
    }
}

pub(super) fn fixture_art_sized(index: usize, width: u8, height: u8) -> gdk::MemoryTexture {
    let colors: [(u8, u8, u8); 6] = [
        (14, 105, 117),
        (172, 82, 47),
        (110, 75, 156),
        (15, 63, 135),
        (158, 124, 52),
        (125, 59, 90),
    ];
    let (red, green, blue) = colors[index % colors.len()];
    let pixels = (0..height)
        .flat_map(|y| {
            (0..width).flat_map(move |x| {
                let light = if x.abs_diff(y) < 14 { 45 } else { 0 };
                [
                    red.saturating_add(light).saturating_add(y / 2),
                    green.saturating_add(light).saturating_add(x / 2),
                    blue.saturating_add(y / 2),
                    255,
                ]
            })
        })
        .collect::<Vec<_>>();
    gdk::MemoryTexture::new(
        i32::from(width),
        i32::from(height),
        gdk::MemoryFormat::R8g8b8a8,
        &glib::Bytes::from_owned(pixels),
        usize::from(width) * 4,
    )
}

pub(super) fn fixture_albums() -> Vec<AlbumSimple> {
    [
        "Harbor Lights",
        "After the Tide",
        "Quiet Current",
        "Blue Meridian Across the Uninterrupted Horizon",
        "Glass Coast",
        "Taxi at Dawn",
        "Field Notes",
        "A Slow Return",
        "Stone Passage",
        "First Light",
        "Sunday Satellite",
        "False Starts",
        "In the Clear",
        "Day Shapes",
        "Soft Weather",
        "Distant Windows",
        "Cold Water",
        "Late Arrival",
    ]
    .into_iter()
    .enumerate()
    .map(|(index, title)| AlbumSimple {
        id: index.to_string(),
        title: title.into(),
        artist: Artist {
            id: u32::try_from(index).unwrap(),
            name: if index % 2 == 0 {
                "Northline"
            } else {
                "The Quiet Hours and the Uninterrupted Horizon Orchestra"
            }
            .into(),
            ..Default::default()
        },
        ..Default::default()
    })
    .collect()
}

pub(super) fn fixture_tracks() -> Vec<Track> {
    [
        "Harbor Lights",
        "Along the Harbor",
        "Harbor at Dusk",
        "Harbor Morning",
        "Quiet Current",
        "Blue Meridian",
        "Taxi at Dawn",
        "Stone Passage",
    ]
    .into_iter()
    .enumerate()
    .map(|(index, title)| Track {
        id: u32::try_from(index + 300).unwrap(),
        title: title.into(),
        artist_name: Some("Northline".into()),
        album_title: Some("After the Tide".into()),
        duration_seconds: 210 + u32::try_from(index).unwrap() * 11,
        available: true,
        ..Default::default()
    })
    .collect()
}

pub(super) fn save_window_capture(window: &adw::ApplicationWindow, path: &std::path::Path) {
    capture_window(window).save_to_png(path).unwrap();
}

pub(super) fn capture_window(window: &adw::ApplicationWindow) -> gdk::Texture {
    capture_widget(window)
}

pub(super) fn capture_widget(widget: &impl IsA<gtk4::Widget>) -> gdk::Texture {
    let paintable = gtk4::WidgetPaintable::new(Some(widget));
    let start = Instant::now();
    let (node, width, height) = loop {
        let snapshot = gtk4::Snapshot::new();
        let (width, height) = (widget.width(), widget.height());
        paintable.snapshot(&snapshot, f64::from(width), f64::from(height));
        if let Some(node) = snapshot.to_node() {
            break (node, width, height);
        }
        // A scroll adjustment can invalidate the GTK snapshot before the next paint.
        assert!(
            start.elapsed() < Duration::from_secs(2),
            "GTK capture did not paint a frame"
        );
        pump_for(Duration::from_millis(17));
    };
    let viewport = gtk4::graphene::Rect::new(
        0.0,
        0.0,
        num_traits::cast::<_, f32>(width).unwrap(),
        num_traits::cast::<_, f32>(height).unwrap(),
    );
    widget
        .native()
        .unwrap()
        .renderer()
        .unwrap()
        .render_texture(&node, Some(&viewport))
}
