use super::*;
use crate::ui::{
    design::FUSION_ID,
    now_playing_bar::{fixture_progress, player_resize_widgets},
};

pub(in crate::ui::app_shell::resize_test) fn exercise_fusion(
    window: &adw::ApplicationWindow,
    navigation: &adw::NavigationView,
    appearance: &Appearance,
    shell: &AppShell,
    player: &NowPlayingBar,
    controls: &Controls,
    commands: &mut tokio::sync::broadcast::Receiver<controls_module::controls::ControlCommand>,
) {
    let save = |name: &str| {
        if let Some(output) = capture_directory(name) {
            save_window_capture(window, &output.join(format!("{name}.png")));
        }
    };
    let initial = (window.width().max(640), window.height().max(500));
    let albums = fixture_albums();
    let playlists: Vec<_> = (1..=8)
        .map(|id| PlaylistSimple {
            id,
            title: [
                "Indie Focus",
                "Electronic Pulse",
                "Jazz Classics",
                "Modern Piano",
                "Heatwave",
                "City After Dark",
                "Low Tide",
                "Quiet Current",
            ][usize::try_from(id - 1).unwrap()]
            .into(),
            ..Default::default()
        })
        .collect();
    let mut tracks = Tracklist::default();
    for track in fixture_tracks() {
        tracks.push_track(track);
    }
    tracks.skip_to_track(0);
    controls.confirm_max_quality(player_module::AudioQuality::HIFI192);
    controls.publish_stream_format(Some(controls_module::controls::StreamFormat {
        track_id: 300,
        mime_type: "audio/flac".into(),
        bit_depth: Some(24),
        sample_rate: Some(48_000),
    }));
    player.update(&tracks);
    player.update_now_playing_button_icon(Status::Playing);
    shell.tracklist_updated(&tracks);
    player.update_progress(&Duration::from_secs(67));
    shell.albums_page.borrow().load(albums.clone());
    shell.waiting_label.set_visible(false);
    shell.favorite_tracks_page.load(
        tracks
            .queue()
            .into_iter()
            .map(|item| item.track.clone())
            .collect(),
        &[],
    );
    shell.stack.set_visible_child_name("discover");
    shell
        .discover_page
        .fixture_sections(&albums[..16], &playlists);
    shell.discover_page.fixture_dashboard(&albums[..16]);
    let views = shell.discover_page.view_stack();
    views.set_visible_child_name("discover-selection");
    let artwork: Vec<_> = (0..8).map(fixture_art).collect();
    let paint = || {
        let view = views.visible_child().unwrap();
        for (index, picture) in descendants(&view)
            .into_iter()
            .filter_map(|widget| widget.downcast::<gtk4::Picture>().ok())
            .enumerate()
        {
            picture.set_paintable(Some(&artwork[index % artwork.len()]));
        }
        for (index, banner) in descendants(&view)
            .into_iter()
            .filter(|widget| widget.has_css_class("discover-playlist-artwork"))
            .enumerate()
        {
            let width = if index == 1 { 180 } else { 255 };
            editorial_picture(&banner).set_paintable(Some(&fixture_art_sized(index, width, 100)));
        }
    };
    paint();

    let select = |profile| {
        set_fixture_layout(
            appearance,
            profile,
            NavigationMode::Standard,
            PlayerSize::Standard,
            false,
        );
        set_fixture_automatic_album_size(appearance);
        set_fixture_colors(appearance, ColorMode::Dark, EffectStrength::Strong);
        set_fixture_material(appearance, 48, Motion::Normal);
        set_fixture_accent(appearance, Some(gdk::RGBA::parse("#8ffada").unwrap()));
        set_fixture_cover(player, &artwork[0]);
        wait_for_window_paint(window);
    };
    select(FROSTED_ID);
    let tabs = widgets_with_class(window, "discover-tabs").remove(0);
    let roots = Rc::new(Cell::new(0));
    let handler = tabs.connect_root_notify({
        let roots = roots.clone();
        move |_| roots.set(roots.get() + 1)
    });
    let large_screen = std::env::var_os("QOBINE_FUSION_WIDE").is_some();
    for (width, height) in [
        (640, 500),
        (900, 600),
        (1024, 768),
        (1280, 720),
        (1536, 864),
        (1920, 1080),
        (2560, 1440),
        (3840, 2160),
    ] {
        if (width > 1920 && !large_screen)
            || (width == 3840 && std::env::var_os("QOBINE_FUSION_4K").is_none())
        {
            continue;
        }
        let roots_before_resize = roots.get();
        resize_fixture(window, width, height);
        assert_eq!(
            roots.get(),
            roots_before_resize,
            "resize must not remount the tabs"
        );
        let pane = views
            .visible_child()
            .and_downcast::<gtk4::ScrolledWindow>()
            .unwrap();
        for profile in [FROSTED_ID, FUSION_ID] {
            select(profile);
            assert_eq!(window.has_css_class("frosted-style"), profile == FROSTED_ID);
            assert_eq!(window.has_css_class("fusion-style"), profile == FUSION_ID);
            pane.vadjustment().set_value(pane.vadjustment().lower());
            wait_for_window_paint(window);
            assert_mapped_in(&tabs, window);
            if profile == FUSION_ID {
                let command = widgets_with_class(window, "fusion-command-bar").remove(0);
                assert_mapped_in(&command, window);
                let dock = widgets_with_class(window, "fusion-dock").remove(0);
                assert_mapped_in(&dock, window);
                if width == 3840 {
                    let dock = dock.compute_bounds(window).unwrap();
                    let tools = widgets_with_class(window, "discover-tools").remove(0);
                    let tools = tools.compute_bounds(window).unwrap();
                    assert!(tools.x() - dock.top_right().x() < 150.0);
                }
                assert_mapped_in(&shell.header_search, window);
                let console = widgets_with_class(window, "fusion-console").remove(0);
                assert_mapped_in(&console, window);
                let timeline = widgets_with_class(window, "player-timeline").remove(0);
                let transport = timeline.parent().unwrap();
                assert!(transport.has_css_class("player-control-group"));
                assert_eq!(transport.parent().as_ref(), Some(&console));
                assert_mapped_in(&timeline, window);
                assert!(timeline.width() < console.width() / 2);
                assert!(fixture_inline_volume_width(player) >= 28);
                for group in std::iter::successors(console.first_child(), WidgetExt::next_sibling) {
                    assert_mapped_in(&group, window);
                }
                let switcher = tabs.compute_bounds(window).unwrap();
                let title = tabs.prev_sibling().unwrap().compute_bounds(window).unwrap();
                if width >= 900 {
                    let center = |rect: gtk4::graphene::Rect| rect.y() + rect.height() / 2.0;
                    assert!((center(switcher) - center(title)).abs() <= 2.0);
                    assert!(switcher.x() > title.top_right().x());
                    let center_offset = (timeline.compute_bounds(window).unwrap().center().x()
                        - num_traits::cast::<_, f32>(window.width()).unwrap() / 2.0)
                        .abs();
                    assert!(center_offset <= 5.0, "transport offset {center_offset}");
                }
                let pane_bounds = pane.compute_bounds(window).unwrap();
                assert!(
                    command.compute_bounds(window).unwrap().bottom_left().y() > pane_bounds.y()
                );
            }
            let banner = probe_shelf(
                window,
                "discover-banner-shelf",
                profile == FUSION_ID,
                240,
                4,
            );
            let album = probe_shelf(window, "discover-album-shelf", profile == FUSION_ID, 160, 6);
            if profile == FUSION_ID {
                let headers = widgets_with_class(window, "discover-shelf-heading");
                assert!(headers.len() >= 2);
                for title in headers.iter().take(2).filter_map(gtk4::Widget::first_child) {
                    let arrows = title.next_sibling().unwrap();
                    assert!(arrows.has_css_class("discover-shelf-controls"));
                    let title_bounds = title.compute_bounds(window).unwrap();
                    let arrow_bounds = arrows.compute_bounds(window).unwrap();
                    assert!(arrow_bounds.x() - title_bounds.top_right().x() <= 12.0);
                }
                let banner = widgets_with_class(window, "discover-playlist-artwork").remove(1);
                let image = editorial_picture(&banner);
                let image_start = image.compute_bounds(&banner).unwrap().x();
                assert!(
                    image_start.abs() <= 1.0,
                    "banner cover starts at {image_start}"
                );
                assert!(image.width().abs_diff(image.height() * 18 / 10) <= 2);
            }
            let compact = !widgets_with_class(window, "navigation-heading")
                .iter()
                .any(|widget| widget.is_mapped());
            assert_eq!(compact, profile == FUSION_ID && width <= 900);
            eprintln!(
                "Fusion comparison: {profile} requested {width}x{height}, allocated {}x{}, scale {}, albums {album:?}, banners {banner:?}",
                window.width(),
                window.height(),
                window.scale_factor(),
            );
            save(&format!("{profile}-selection-{width}"));
        }
    }
    tabs.disconnect(handler);
    select(FUSION_ID);
    let [cover, progress, play] = player_resize_widgets(player);
    let widgets = [cover, progress, play, shell.sidebar.upcast_ref()];
    let roots = Rc::new(Cell::new(0));
    let handlers = widgets.map(|widget| {
        let roots = roots.clone();
        widget.connect_root_notify(move |_| roots.set(roots.get() + 1))
    });

    resize_fixture(window, 1280, 720);
    let pane = views
        .visible_child()
        .and_downcast::<gtk4::ScrolledWindow>()
        .unwrap();
    let scroll = pane.vadjustment();
    for width in [820, 900, 920, 640, 1280] {
        resize_fixture(window, width, 720);
        assert!(
            widgets
                .iter()
                .all(|widget| widget.is_mapped() && widget.width() > 0)
        );
    }
    assert_eq!(roots.get(), 0, "resize must not remount player controls");
    for (widget, handler) in widgets.into_iter().zip(handlers) {
        widget.disconnect(handler);
    }
    let scroll_position = scroll.upper() / 4.0;
    scroll.set_value(scroll_position);
    select(FROSTED_ID);
    let expect_progress = player.revealer.reveals_child();
    record_motion(window, "fusion-profile-switch", || select(FUSION_ID));
    assert!(expect_progress && player.revealer.reveals_child());
    assert_eq!(
        views.visible_child_name().as_deref(),
        Some("discover-selection")
    );
    assert!((scroll.value() - scroll_position).abs() <= 1.0);
    assert_eq!(fixture_progress(player).to_bits(), 67_000_f64.to_bits());
    for profile in [FROSTED_ID, FUSION_ID] {
        select(profile);
        pump_for(Duration::from_millis(250));
        measure_scroll(window, &scroll, profile);
    }
    record_motion_steps(window, "fusion-scroll", |step| {
        let fraction = f64::from(step) / 12.0;
        scroll.set_value(scroll.lower() + (scroll.upper() - scroll.page_size()) * fraction);
    });
    scroll.set_value(scroll.lower() + (scroll.upper() - scroll.page_size()) * 0.41);
    wait_for_window_paint(window);
    save("fusion-scrolled");
    assert!(
        matches!(
            commands.try_recv(),
            Err(tokio::sync::broadcast::error::TryRecvError::Empty)
        ),
        "window and profile changes must preserve playback"
    );
    let play = player_resize_widgets(player)[2]
        .downcast_ref::<gtk4::Button>()
        .unwrap();
    record_motion(window, "fusion-transport", || {
        play.emit_clicked();
        player.update_now_playing_button_icon(Status::Paused);
    });
    assert!(matches!(
        commands.try_recv().unwrap(),
        controls_module::controls::ControlCommand::PlayPause
    ));
    player.update_now_playing_button_icon(Status::Playing);
    scroll.set_value(scroll.upper() - scroll.page_size());
    wait_for_window_paint(window);
    assert!((scroll.upper() - scroll.page_size() - scroll.value()).abs() <= 1.0);
    scroll.set_value(scroll.lower());
    set_fixture_colors(appearance, ColorMode::Light, EffectStrength::Off);
    wait_for_window_paint(window);
    assert!(!window.has_css_class("glass-on"));
    assert!(!shell.widget().is_extend_content_to_top_edge());
    let local_tools = widgets_with_class(window, "library-header-surface").remove(0);
    #[allow(deprecated)]
    let overlay_inset = local_tools.style_context().margin().top();
    assert_eq!(overlay_inset, 0, "Glass Off must release the overlay inset");
    assert_mapped_in(
        &widgets_with_class(window, "fusion-console").remove(0),
        window,
    );
    save("fusion-glass-off");
    select(FUSION_ID);
    set_fixture_layout(
        appearance,
        FUSION_ID,
        NavigationMode::Compact,
        PlayerSize::Compact,
        false,
    );
    set_fixture_automatic_album_size(appearance);
    set_fixture_colors(appearance, ColorMode::Dark, EffectStrength::Strong);
    set_fixture_material(appearance, 48, Motion::Reduced);
    set_fixture_accent(appearance, Some(gdk::RGBA::parse("#8ffada").unwrap()));
    wait_for_window_paint(window);
    assert_mapped_in(
        &widgets_with_class(window, "fusion-player-compact").remove(0),
        window,
    );
    assert!(!window.has_css_class("motion-normal"));
    assert!(
        widgets_with_class(window, "fusion-console")
            .into_iter()
            .any(|console| {
                descendants(&console).into_iter().any(|widget| {
                    widget.is_mapped()
                        && widget
                            .downcast_ref::<gtk4::MenuButton>()
                            .is_some_and(|button| {
                                button
                                    .tooltip_text()
                                    .as_deref()
                                    .is_some_and(|tip| tip.starts_with("App volume"))
                            })
                })
            })
    );
    assert_eq!(
        shell.stack.visible_child_name().as_deref(),
        Some("discover")
    );
    assert_eq!(
        views.visible_child_name().as_deref(),
        Some("discover-selection")
    );
    probe_shelf(window, "discover-album-shelf", true, 160, 6);
    probe_shelf(window, "discover-banner-shelf", true, 240, 4);
    save("fusion-compact");
    select(FUSION_ID);
    let previous_tab_allocation = tabs.compute_bounds(window).unwrap();
    for (view, name) in [
        ("discover-home", "fusion-home"),
        ("discover-for-you", "fusion-for-you"),
    ] {
        if view == "discover-home" {
            record_motion(window, "fusion-tabs", || views.set_visible_child_name(view));
        } else {
            views.set_visible_child_name(view);
        }
        paint();
        wait_for_window_paint(window);
        assert_eq!(
            tabs.compute_bounds(window).unwrap(),
            previous_tab_allocation
        );
        save(name);
    }

    shell.stack.set_visible_child_name("albums");
    wait_for_window_paint(window);
    for (index, picture) in descendants(shell.albums_page.borrow().widget().upcast_ref())
        .into_iter()
        .filter_map(|widget| widget.downcast::<gtk4::Picture>().ok())
        .enumerate()
    {
        picture.set_paintable(Some(&artwork[index % artwork.len()]));
    }
    wait_for_window_paint(window);
    save("fusion-albums");
    select(FROSTED_ID);
    save("frosted-albums");
    select(FUSION_ID);
    shell.stack.set_visible_child_name("tracks");
    wait_for_window_paint(window);
    paint_track_rows(window);
    save("fusion-favorites");
    check_pinned_search(window, navigation, shell, &save);
    check_fusion_stage(window, appearance, shell, player, &save);
    detail_views(window, navigation, appearance, shell, &tracks, &|name| {
        save(&name.replace("frosted-", "fusion-"));
    });
    if std::env::var_os("QOBINE_UI_CAPTURE").is_some() {
        review_pages(window, shell, &playlists, &save);
    }
    for (id, css) in [
        (CLASSIC_ID, "plasma-style"),
        (ORIGINAL_ID, "original-style"),
    ] {
        select(id);
        assert!(window.has_css_class(css));
        assert!(!window.has_css_class("fusion-style"));
        assert!(!window.has_css_class("frosted-style"));
    }
    select(FROSTED_ID);
    assert!(!window.has_css_class("fusion-style"));
    resize_fixture(window, initial.0, initial.1);
}

fn check_pinned_search(
    window: &adw::ApplicationWindow,
    navigation: &adw::NavigationView,
    shell: &AppShell,
    save: &impl Fn(&str),
) {
    resize_fixture(window, 640, 500);
    WidgetExt::activate_action(window, "win.catalog-search", None).unwrap();
    shell
        .search_page
        .fixture_results(controls_module::models::SearchResults {
            tracks: (0..5).flat_map(|_| fixture_tracks()).collect(),
            ..Default::default()
        });
    wait_for("Fusion search opens", || {
        shell.search_page.widget().is_mapped()
    });
    wait_for_window_paint(window);
    let panel = widgets_with_class(window, "search-header-surface").remove(0);
    let categories = widgets_with_class(window, "search-categories").remove(0);
    wait_for(
        "Fusion search categories finish entering the viewport",
        || is_mapped_in(&categories, window),
    );
    assert!(categories.is_ancestor(&panel));
    let scroll = shell
        .search_page
        .widget()
        .first_child()
        .and_downcast::<gtk4::ScrolledWindow>()
        .unwrap();
    let adjustment = scroll.vadjustment();
    assert!(adjustment.upper() > adjustment.page_size());
    let toolbar = panel.ancestor(adw::ToolbarView::static_type()).unwrap();
    assert!(scroll.is_ancestor(&toolbar));
    // Measure inside the toolbar to exclude the whole-page navigation slide.
    let before = categories.compute_bounds(&toolbar).unwrap();
    adjustment.set_value((adjustment.upper() - adjustment.page_size()) / 2.0);
    wait_for_window_paint(window);
    assert!(panel.has_css_class("scrolled-tools"));
    assert_eq!(before, categories.compute_bounds(&toolbar).unwrap());
    save("fusion-search");
    navigation.pop();
    wait_for("Fusion returns from search", || {
        shell.header_search.is_mapped()
    });
    resize_fixture(window, 1280, 720);
}

fn check_fusion_stage(
    window: &adw::ApplicationWindow,
    appearance: &Appearance,
    shell: &AppShell,
    player: &NowPlayingBar,
    save: &impl Fn(&str),
) {
    resize_fixture(window, 1920, 1080);
    show_windowed_fixture(player);
    wait_for("Fusion Now Playing opens", || !shell.widget().is_mapped());
    let layer = artwork_layer(window);
    wait_for("Fusion stage has a blurred cover", || {
        layer.paintable().is_some()
    });
    let texture = layer.paintable().and_downcast::<gdk::Texture>().unwrap();
    let (rgba, stride) = rgba_pixels(&texture);
    let alpha = |x: usize, y: usize| rgba[y * stride + x * 4 + 3];
    assert_eq!((texture.width(), texture.height()), (768, 432));
    assert!(alpha(90, 8) > 160 && alpha(90, 424) > 160);
    assert!(alpha(260, 210) > alpha(475, 210));
    assert!(alpha(740, 210) < 24);
    for x in [90, 260, 475, 740] {
        assert!(alpha(x, 8).abs_diff(alpha(x, 424)) <= 2);
    }
    let original = layer.paintable();
    set_fixture_rotation(appearance, Some(60));
    player.update_progress(&Duration::from_secs(68));
    wait_for("Fusion color rotation is active", || {
        rotation_fixture(appearance).1 > 0.0
    });
    assert_eq!(layer.paintable(), original);
    set_fixture_rotation(appearance, None);

    for (sample, angle, rgba) in [
        ("light", 25, [228, 216, 205, 255]),
        ("dark", 135, [26, 34, 48, 255]),
        ("saturated", 295, [238, 35, 91, 255]),
    ] {
        let artwork = gdk::MemoryTexture::new(
            32,
            32,
            gdk::MemoryFormat::R8g8b8a8,
            &glib::Bytes::from_owned(rgba.repeat(32 * 32)),
            32 * 4,
        );
        let previous = layer.paintable();
        set_fixture_cover(player, &artwork);
        wait_for("new Fusion artwork is derived", || {
            layer.paintable() != previous
        });
        let derived = layer.paintable().and_downcast::<gdk::Texture>().unwrap();
        let (rgba, stride) = rgba_pixels(&derived);
        let alpha = |x: usize, y: usize| rgba[y * stride + x * 4 + 3];
        assert!(alpha(90, 8).abs_diff(alpha(90, 424)) <= 2);
        assert!(alpha(90, 210) > alpha(470, 210) && alpha(740, 210) < 24);
        set_fixture_background_angle(appearance, angle);
        wait_for_window_paint(window);
        assert_eq!(layer.paintable().as_ref(), Some(derived.upcast_ref()));
        save(&format!("fusion-stage-{sample}"));
    }
    set_fixture_background_angle(appearance, 90);
    set_fixture_cover(player, &fixture_art(0));
    wait_for_window_paint(window);

    stage_key(window, gdk::Key::Tab);
    let queue = widgets_with_class(window, "stage-queue-toggle")
        .remove(0)
        .downcast::<gtk4::ToggleButton>()
        .unwrap();
    queue.grab_focus();
    wait_for_window_paint(window);
    let cover = widgets_with_class(window, "player-cover").remove(0);
    let before = cover.compute_bounds(window).unwrap();
    let footer = widgets_with_class(window, "now-playing-footer").remove(0);
    assert_mapped_in(&footer, window);
    save("fusion-stage");
    record_motion(window, "fusion-stage-queue-open", || queue.emit_clicked());
    let panel = || widgets_with_class(window, "stage-queue").into_iter().next();
    wait_for("Fusion Now Playing queue is open", || panel().is_some());
    wait_for_window_paint(window);
    let text = widgets_with_class(window, "stage-metadata-viewport").remove(0);
    assert!(
        text.compute_bounds(window).unwrap().top_right().x()
            <= panel().unwrap().compute_bounds(window).unwrap().x() + 1.0
    );
    assert_eq!(cover.compute_bounds(window).unwrap(), before);
    save("fusion-stage-queue");

    assert!(stage_escape(window));
    wait_for("Fusion stage queue closes", || panel().is_none());
    resize_fixture(window, 640, 500);
    wait_for_window_paint(window);
    assert_mapped_in(&cover, window);
    assert_mapped_in(&footer, window);
    set_fixture_colors(appearance, ColorMode::Amoled, EffectStrength::Off);
    assert!(layer.paintable().is_none());
    save("fusion-stage-minimum");
    set_fixture_colors(appearance, ColorMode::Dark, EffectStrength::Strong);
    WidgetExt::activate_action(window, "win.leave-player-fullscreen", None).unwrap();
    wait_for("Fusion returns from Now Playing", || {
        shell.widget().is_mapped()
    });
    assert!(layer.paintable().is_none());
    resize_fixture(window, 1280, 720);
}

fn review_pages(
    window: &adw::ApplicationWindow,
    shell: &AppShell,
    playlists: &[PlaylistSimple],
    save: &impl Fn(&str),
) {
    shell.artists_page.borrow_mut().load(
        (0..8)
            .map(|id| Artist {
                id,
                name: format!("Northline Session {id}"),
                ..Default::default()
            })
            .collect(),
    );
    shell.playlists_page.borrow_mut().load(playlists.to_vec());
    for (name, shot) in [
        ("artists", "fusion-artists"),
        ("playlists", "fusion-playlists"),
        ("queue", "fusion-queue"),
    ] {
        shell.stack.set_visible_child_name(name);
        wait_for_window_paint(window);
        for (index, picture) in widgets_with_class(window, "gallery-portrait")
            .into_iter()
            .chain(widgets_with_class(window, "gallery-playlist-cover"))
            .filter_map(|widget| {
                descendants(&widget)
                    .into_iter()
                    .find_map(|child| child.downcast::<gtk4::Picture>().ok())
            })
            .enumerate()
        {
            if index != 2 {
                picture.set_paintable(Some(&fixture_art(index)));
            }
        }
        if name == "queue" {
            paint_track_rows(window);
        }
        wait_for_window_paint(window);
        save(shot);
    }
    check_preferences(window, shell, &|name| {
        save(&name.replace("frosted-", "fusion-"))
    });
}

pub(super) fn check_sticky_detail(
    window: &adw::ApplicationWindow,
    navigation: &adw::NavigationView,
    appearance: &Appearance,
    page: &adw::NavigationPage,
    list: &gtk4::ListBox,
    controls: &Controls,
    save: &impl Fn(&str),
) {
    use controls_module::controls::ControlCommand;

    let kind = page.title().to_ascii_lowercase();
    let scroller = list
        .ancestor(gtk4::ScrolledWindow::static_type())
        .and_downcast::<gtk4::ScrolledWindow>()
        .unwrap();
    let scroll = scroller.vadjustment();
    resize_fixture(window, 1536, 864);
    scroll.set_value(scroll.lower());
    wait_for_window_paint(window);
    let descendants = || super::descendants(page.upcast_ref());
    let widget = |class| {
        descendants()
            .into_iter()
            .find(|widget| widget.has_css_class(class))
            .unwrap_or_else(|| panic!("missing mapped {kind} widget {class}"))
    };
    let hero = widget("design-detail-hero");
    let full_title = descendants()
        .into_iter()
        .find(|widget| widget.has_css_class("title-1"))
        .and_downcast::<gtk4::Label>()
        .unwrap();

    assert!(hero.is_mapped());
    assert!(
        descendants()
            .iter()
            .all(|widget| !widget.has_css_class("fusion-detail-sticky"))
    );
    if kind == "playlist" {
        let entry = descendants()
            .into_iter()
            .find(|widget| widget.is::<gtk4::SearchEntry>())
            .and_downcast::<gtk4::SearchEntry>()
            .unwrap();
        assert!(entry.grab_focus());
        entry.set_text("Harbor");
        wait_for("playlist filter applies", || {
            !list.row_at_index(4).unwrap().is_visible()
        });
    }
    wait_for_window_paint(window);
    save(&format!("fusion-{kind}-expanded"));

    let maximum = scroll.upper() - scroll.page_size();
    let target = maximum.min(420.0);
    let upper = scroll.upper();
    scroll.set_value(target);
    wait_for("Fusion compact detail heading", || {
        descendants()
            .iter()
            .any(|widget| widget.has_css_class("fusion-detail-sticky"))
    });
    let bar = widget("fusion-detail-sticky");
    let title = widget("sticky-detail-title")
        .downcast::<gtk4::Label>()
        .unwrap();
    wait_for_window_paint(window);
    assert!((scroll.value() - target).abs() <= 1.0);
    assert!((scroll.upper() - upper).abs() <= 1.0);
    assert!(!hero.is_mapped());
    assert_eq!(title.label(), full_title.label());
    assert_eq!(title.tooltip_text().as_deref(), Some(title.text().as_str()));
    if kind == "album" {
        assert_eq!(
            widget("sticky-detail-artist")
                .downcast::<gtk4::Label>()
                .unwrap()
                .label(),
            "Northern Lights"
        );
    }
    let bar_bounds = bar.compute_bounds(window).unwrap();
    let global_bounds = widgets_with_class(window, "fusion-command-bar")
        .remove(0)
        .compute_bounds(window)
        .unwrap();
    assert!(
        bar_bounds.y() >= global_bounds.bottom_left().y() - 1.0,
        "{kind}: {bar_bounds:?} over {global_bounds:?}"
    );
    if kind != "playlist" {
        assert!((bar_bounds.y() - global_bounds.bottom_left().y()).abs() <= 1.0);
    }
    if kind == "playlist" {
        let entry = descendants()
            .into_iter()
            .find(|widget| widget.is::<gtk4::SearchEntry>())
            .and_downcast::<gtk4::SearchEntry>()
            .unwrap();
        assert_eq!(entry.text(), "Harbor");
        assert!(
            gtk4::prelude::GtkWindowExt::focus(window)
                .is_some_and(|focus| focus.is_ancestor(&entry) || focus == entry)
        );
        assert!(entry.compute_bounds(window).unwrap().bottom_left().y() <= bar_bounds.y());
    }
    save(&format!("fusion-{kind}-scrolled"));

    let play = super::descendants(&bar)
        .into_iter()
        .filter_map(|widget| widget.downcast::<gtk4::Button>().ok())
        .find(|button| button.label().as_deref() == Some("Play"))
        .unwrap();
    assert!(play.grab_focus());
    let mut commands = controls.subscribe();
    play.emit_clicked();
    let command = commands.try_recv().unwrap();
    assert!(match kind.as_str() {
        "album" => matches!(command, ControlCommand::Album { index: 0, .. }),
        "artist" => matches!(command, ControlCommand::ArtistTopTracks { index: 0, .. }),
        _ => matches!(command, ControlCommand::Playlist { index: 0, .. }),
    });
    if kind == "playlist" {
        let more = bar.last_child().and_downcast::<gtk4::MenuButton>().unwrap();
        // Headless Wayland has no input serial for the implicit popup grab.
        let synthetic_open = more.connect_popover_notify(|button| {
            if let Some(popover) = button.popover() {
                popover.set_autohide(false);
            }
        });
        more.popup();
        wait_for("compact playlist menu opens", || {
            more.popover().is_some_and(|popover| popover.is_mapped())
        });
        WidgetExt::activate_action(&more, "detail.extra-1", None).unwrap();
        assert!(matches!(
            commands.try_recv().unwrap(),
            ControlCommand::Playlist { shuffle: true, .. }
        ));
        more.popdown();
        more.disconnect(synthetic_open);
    }

    if kind == "album" {
        let return_page = adw::NavigationPage::new(&gtk4::Label::new(Some("Fixture")), "Fixture");
        navigation.push(&return_page);
        wait_for("secondary page covers compact detail", || !bar.is_mapped());
        navigation.pop();
        wait_for("return to compact detail", || bar.is_mapped());
        assert!((scroll.value() - target).abs() <= 1.0);
    }
    scroll.set_value(scroll.upper() - scroll.page_size());
    wait_for_window_paint(window);
    let last_row = super::descendants(list.upcast_ref())
        .into_iter()
        .rev()
        .filter_map(|widget| widget.downcast::<gtk4::ListBoxRow>().ok())
        .find(WidgetExt::is_visible)
        .unwrap();
    let bottom = widgets_with_class(window, "player-bar")
        .remove(0)
        .compute_bounds(window)
        .unwrap()
        .y();
    assert!(last_row.compute_bounds(window).unwrap().bottom_left().y() <= bottom + 1.0);

    if kind == "playlist" {
        set_fixture_layout(
            appearance,
            FUSION_ID,
            NavigationMode::Compact,
            PlayerSize::Compact,
            false,
        );
        resize_fixture(window, 640, 500);
        let long = "Sea Glass Sessions from the North Sea Coast and Beyond the Highland Harbors";
        full_title.set_label(long);
        scroll.set_value(scroll.lower());
        wait_for_window_paint(window);
        let end = scroll.upper() - scroll.page_size();
        record_motion_steps(window, "fusion-detail-scroll", |step| {
            let fraction = 1.0 - (f64::from(step) / 6.0 - 1.0).abs();
            scroll.set_value(scroll.lower() + end * fraction);
            wait_for_window_paint(window);
        });
        scroll.set_value(end);
        wait_for("compact heading at 640 pixels", || {
            is_mapped_in(&bar, window)
        });
        assert_eq!(title.label(), long);
        for control in bar
            .observe_children()
            .into_iter()
            .flatten()
            .filter_map(|object| object.downcast::<gtk4::Widget>().ok())
        {
            assert_mapped_in(&control, window);
        }
        save("fusion-playlist-sticky-640");
        set_fixture_layout(
            appearance,
            FUSION_ID,
            NavigationMode::Compact,
            PlayerSize::Standard,
            false,
        );
        set_fixture_colors(appearance, ColorMode::Dark, EffectStrength::Off);
        set_fixture_material(appearance, 48, Motion::Off);
        scroll.set_value(scroll.upper() - scroll.page_size());
        wait_for("opaque compact heading", || is_mapped_in(&bar, window));
        set_fixture_layout(
            appearance,
            FROSTED_ID,
            NavigationMode::Standard,
            PlayerSize::Standard,
            false,
        );
        wait_for("original Frosted detail layout", || !bar.is_mapped());
        set_fixture_layout(
            appearance,
            FUSION_ID,
            NavigationMode::Standard,
            PlayerSize::Standard,
            false,
        );
        set_fixture_colors(appearance, ColorMode::Dark, EffectStrength::Strong);
        set_fixture_material(appearance, 48, Motion::Normal);
    }
    scroll.set_value(scroll.lower());
    wait_for("expanded detail restores", || {
        hero.is_mapped() && !bar.is_mapped()
    });
}

fn probe_shelf(
    window: &adw::ApplicationWindow,
    class: &str,
    fluid: bool,
    minimum: i32,
    cap: i32,
) -> (usize, i32) {
    let shelf = || widgets_with_class(window, class).into_iter().next();
    wait_for(class, || shelf().is_some());
    let shelf = shelf().and_downcast::<gtk4::ScrolledWindow>().unwrap();
    let viewport = shelf.child().and_downcast::<gtk4::Viewport>().unwrap();
    let row = viewport.child().unwrap();
    shelf.hadjustment().set_value(0.0);
    wait_for("the shelf settles in the selected profile", || {
        if !fluid {
            return !row.has_css_class("has-adaptive-cards");
        }
        let width = viewport.width();
        let columns = ((width + 16) / minimum).clamp(1, cap);
        let expected = (width - (columns - 1) * 16) / columns;
        row.has_css_class("has-adaptive-cards")
            && row
                .first_child()
                .is_some_and(|card| card.width_request() == expected && card.width() == expected)
    });
    wait_for_window_paint(window);
    let width: f32 = num_traits::cast(viewport.width()).unwrap();
    let cards: Vec<_> = std::iter::successors(row.first_child(), gtk4::Widget::next_sibling)
        .filter_map(|card| card.compute_bounds(&viewport))
        .collect();
    let visible: Vec<_> = cards.iter().filter(|bounds| bounds.x() < width).collect();
    let first = *visible.first().unwrap();
    if fluid {
        let expected = ((viewport.width() + 16) / minimum).clamp(1, cap);
        assert_eq!(
            i32::try_from(visible.len()).unwrap(),
            expected,
            "{class}: {visible:?}"
        );
        assert!(first.x().abs() <= 1.0, "{class}: {first:?}");
        for card in &visible {
            assert!(
                card.x() + card.width() <= width + 1.0,
                "{class}: {card:?}, viewport {width}"
            );
            assert!(card.width() == first.width());
        }
    }
    (visible.len(), num_traits::cast(first.width()).unwrap())
}

fn measure_scroll(window: &adw::ApplicationWindow, adjustment: &gtk4::Adjustment, profile: &str) {
    let clock = window.frame_clock().unwrap();
    let frames = Rc::new(RefCell::new(Vec::new()));
    let handler = clock.connect_after_paint({
        let frames = frames.clone();
        move |clock| frames.borrow_mut().push(clock.frame_time())
    });
    let before = cpu_ticks("/proc/self/stat");
    let range = adjustment.upper() - adjustment.page_size();
    for fraction in (0..=18).chain((0..18).rev()) {
        adjustment.set_value(range * f64::from(fraction) / 18.0);
        pump_for(Duration::from_millis(17));
    }
    clock.disconnect(handler);
    let mut intervals: Vec<_> = frames
        .borrow()
        .windows(2)
        .map(|pair| pair[1] - pair[0])
        .collect();
    intervals.sort_unstable();
    let median = intervals.get(intervals.len() / 2);
    let cpu = cpu_ticks("/proc/self/stat")
        .zip(before)
        .map(|(after, before)| after - before);
    let memory = std::fs::read_to_string("/proc/self/smaps_rollup").unwrap_or_default();
    let pss = memory
        .lines()
        .find(|line| line.starts_with("Pss:"))
        .unwrap_or_default();
    eprintln!(
        "Fusion scroll: {profile}, {} frames, median {median:?} µs, CPU {cpu:?} ticks, {pss}",
        frames.borrow().len(),
    );
}
