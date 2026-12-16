use std::collections::HashSet;

use super::*;
use crate::ui::{
    ArtworkSize, DetailPage,
    album_detail_page::AlbumDetailPage,
    artist_detail_page::ArtistDetailPage,
    build_track_row,
    playlist_detail_page::{PlaylistDetailPage, add_owned_playlist_track_controls},
    playlist_submenu, set_picture_from_url,
};

#[derive(Default)]
struct Visits {
    pages: Vec<glib::WeakRef<adw::NavigationPage>>,
    rows: Vec<glib::WeakRef<gtk4::ListBoxRow>>,
    menus: Vec<glib::WeakRef<gtk4::PopoverMenu>>,
    pictures: Vec<glib::WeakRef<gtk4::Picture>>,
    textures: Vec<glib::WeakRef<gdk::Texture>>,
}

impl Visits {
    fn record(&mut self, page: &adw::NavigationPage) {
        self.pages.push(page.downgrade());
        for widget in widgets(page.upcast_ref()) {
            if let Some(row) = widget.downcast_ref::<gtk4::ListBoxRow>()
                && row.has_css_class("media-track-row")
            {
                self.rows.push(row.downgrade());
            }
            if let Some(menu) = widget.downcast_ref::<gtk4::PopoverMenu>() {
                self.menus.push(menu.downgrade());
            }
            if let Some(picture) = widget.downcast_ref::<gtk4::Picture>() {
                self.pictures.push(picture.downgrade());
                if let Some(texture) = picture.paintable().and_downcast::<gdk::Texture>() {
                    self.textures.push(texture.downgrade());
                }
            }
        }
    }

    fn sample(&self, window: &adw::ApplicationWindow, stage: &str) {
        let widgets = self
            .pictures
            .iter()
            .filter_map(glib::WeakRef::upgrade)
            .filter_map(|picture| picture.paintable().and_downcast::<gdk::Texture>());
        let pointers = |images: Vec<gdk::Texture>| {
            images
                .iter()
                .map(|texture| texture.as_ptr())
                .collect::<HashSet<_>>()
                .len()
        };
        let widget_textures = pointers(widgets.collect());
        let surviving_textures = pointers(
            self.textures
                .iter()
                .filter_map(glib::WeakRef::upgrade)
                .collect(),
        );
        super::sample(window, stage);
        eprintln!(
            "DETAILS,{stage},{},{},{},{widget_textures},{surviving_textures}",
            live(&self.pages),
            live(&self.rows),
            live(&self.menus)
        );
    }
}

fn live<T: glib::object::ObjectType>(refs: &[glib::WeakRef<T>]) -> usize {
    refs.iter()
        .filter(|reference| reference.upgrade().is_some())
        .count()
}

fn widgets(root: &Widget) -> impl Iterator<Item = Widget> {
    let mut pending = vec![root.clone()];
    std::iter::from_fn(move || {
        let widget = pending.pop()?;
        let mut next = widget.first_child();
        while let Some(child) = next {
            next = child.next_sibling();
            pending.push(child);
        }
        Some(widget)
    })
}

pub(in super::super) fn measure_navigation(
    window: &adw::ApplicationWindow,
    navigation: &adw::NavigationView,
    appearance: &Appearance,
    shell: &AppShell,
    player: &NowPlayingBar,
    profile: &str,
) {
    assert!([CLASSIC_ID, FROSTED_ID].contains(&profile));
    prepare_images(111);
    set_fixture_layout(
        appearance,
        profile,
        NavigationMode::Standard,
        PlayerSize::Standard,
        true,
    );
    set_fixture_colors(appearance, ColorMode::Dark, EffectStrength::Strong);
    set_fixture_material(appearance, 60, Motion::Normal);
    navigation.set_animate_transitions(false);
    window.set_default_size(1100, 720);
    window.present();
    pump_for(Duration::from_secs(2));
    let mut visits = Visits::default();
    visits.sample(window, "startup");
    seed_playback(shell, player, seed_library(shell, 120));
    player.update_now_playing_button_icon(Status::Playing);
    pump_for(Duration::from_secs(5));
    visits.sample(window, "library");

    let root = navigation.visible_page().unwrap();
    let pages: Rc<RefCell<Vec<Rc<dyn DetailPage>>>> = Rc::default();
    navigation.connect_popped({
        let pages = pages.clone();
        move |_, popped| pages.borrow_mut().retain(|detail| detail.page() != popped)
    });
    let controls = Controls::new();
    let (events, _receive) = mpsc::unbounded_channel();
    let (tracklist, playback) = tokio::sync::watch::channel(Tracklist::default());
    let _keepalive = tracklist;
    let menu = playlist_submenu(&[]);
    let marker = gdk::MemoryTexture::new(
        1,
        1,
        gdk::MemoryFormat::R8g8b8a8,
        &glib::Bytes::from_static(&[24, 50, 90, 255]),
        4,
    );
    for pass in 1..=3 {
        for route in 0..20 {
            for kind in 0..3 {
                let id = route * 3 + kind;
                let owned = kind == 2 && route % 2 == 0;
                let tracks: Rc<RefCell<Vec<_>>> = Rc::new(RefCell::new(
                    (0..[10, 20, 72][usize::try_from(kind).unwrap()])
                        .map(|index| Track {
                            id: id * 100 + index,
                            title: format!("Aufnahme {id}/{index}"),
                            artist_name: Some(format!("Ensemble {id}")),
                            playlist_track_id: owned.then_some(u64::from(id * 100 + index)),
                            image: Some(url(index % 48)),
                            available: true,
                            ..Track::default()
                        })
                        .collect(),
                ));
                let detail: Rc<dyn DetailPage> = match kind {
                    0 => {
                        let artist = ArtistDetailPage::new(
                            id,
                            controls.clone(),
                            shell.client.clone(),
                            playback.clone(),
                            Rc::new(|_| {}),
                            Rc::new(|_| {}),
                            events.clone(),
                        );
                        artist.fixture_render(marker.upcast_ref(), tracks.borrow().clone());
                        Rc::new(artist)
                    }
                    1 => {
                        let album = AlbumDetailPage::new(
                            id.to_string(),
                            controls.clone(),
                            shell.client.clone(),
                            playback.clone(),
                            events.clone(),
                            Rc::new(|_| {}),
                            Rc::new(|_| {}),
                        );
                        album.fixture_render(marker.upcast_ref());
                        Rc::new(album)
                    }
                    _ => {
                        let playlist = PlaylistDetailPage::new(
                            id,
                            controls.clone(),
                            shell.client.clone(),
                            playback.clone(),
                            events.clone(),
                        );
                        playlist.fixture_render(marker.upcast_ref());
                        Rc::new(playlist)
                    }
                };
                let page = detail.page();
                let (list, hero) = (
                    widgets(page.upcast_ref())
                        .find_map(|widget| widget.downcast::<gtk4::ListBox>().ok())
                        .unwrap(),
                    widgets(page.upcast_ref())
                        .find(|widget| widget.has_css_class("design-detail-cover"))
                        .unwrap(),
                );
                let picture = widgets(&hero)
                    .find_map(|widget| widget.downcast::<gtk4::Picture>().ok())
                    .unwrap();
                picture.set_paintable(None::<&gdk::Texture>);
                set_picture_from_url(Some(&url(id + 51)), &picture, ArtworkSize::Full);
                let selected: Rc<RefCell<Option<usize>>> = Rc::default();
                for track in tracks.borrow().iter().filter(|_| kind != 0) {
                    let row = build_track_row(
                        track,
                        kind != 1,
                        true,
                        false,
                        controls.clone(),
                        shell.client.clone(),
                        events.clone(),
                        &HashSet::new(),
                        &menu,
                    );
                    if owned {
                        add_owned_playlist_track_controls(
                            id,
                            &row,
                            &list,
                            shell.client.clone(),
                            tracks.clone(),
                            selected.clone(),
                            &events,
                        );
                    }
                    list.append(&row);
                }
                navigation.push(page);
                wait_for("the detail cover is ready", || {
                    page.is_mapped() && picture.paintable().is_some()
                });
                pump_for(Duration::from_millis(32));
                if kind == 2 {
                    visit_menu(&list, &mut visits);
                }
                visits.record(page);
                pages.borrow_mut().push(detail);
                if kind > 0 && route % 2 == 0 {
                    assert!(navigation.pop());
                    assert!(navigation.visible_page().is_some_and(|page| page != root));
                }
            }
            assert!(navigation.pop_to_page(&root));
            assert_eq!(navigation.navigation_stack().n_items(), 1);
            assert!(pages.borrow().is_empty());
            if route % 10 == 9 {
                pump_for(Duration::from_millis(300));
                visits.sample(window, &format!("round-{pass}-route-{}", route + 1));
            }
        }
        pump_for(Duration::from_secs(5));
        visits.sample(window, &format!("round-{pass}-idle-5s"));
    }
    pump_for(Duration::from_secs(25));
    visits.sample(window, "idle-30s");
    if std::env::var("QOBINE_EXPECT_DETAIL_RELEASE").as_deref() == Ok("1") {
        assert_eq!(live(&visits.pages), 0);
        assert_eq!(live(&visits.rows), 0);
        assert_eq!(live(&visits.menus), 0);
        assert_eq!(live(&visits.pictures), 0);
    }
    window.close();
}

fn visit_menu(list: &gtk4::ListBox, visits: &mut Visits) {
    let row = list.row_at_index(0).unwrap();
    let button = widgets(row.upcast_ref())
        .find_map(|widget| widget.downcast::<gtk4::MenuButton>().ok())
        .unwrap();
    let handler = button.connect_popover_notify(|button| {
        if let Some(popover) = button.popover() {
            popover.set_autohide(false);
        }
    });
    button.popup();
    let popover = button
        .popover()
        .and_downcast::<gtk4::PopoverMenu>()
        .unwrap();
    wait_for("the track menu is visible", || popover.is_mapped());
    visits.menus.push(popover.downgrade());
    button.popdown();
    button.disconnect(handler);
    drop(popover);
    wait_for("the track menu is detached", || button.popover().is_none());
}

pub(in super::super) fn check_lifetimes(client: &Arc<StreamClient>, events: &UiEventSender) {
    use crate::{callbacks::build_callbacks, ui::detail_page::DetailLoad};

    let controls = Controls::new();
    let (_sender, playback) = tokio::sync::watch::channel(Tracklist::default());
    let nav = {
        let nav = adw::NavigationView::new();
        let pages = Rc::default();
        let handles = build_callbacks(&nav, &controls, client.clone(), &pages, &playback, events);
        let button = gtk4::Button::new();
        let open = handles.album.clone();
        button.connect_clicked(move |_| {
            open(AlbumHeaderInfo {
                id: "fixture".into(),
            })
        });
        nav.add(&adw::NavigationPage::new(&button, "Library"));
        nav.downgrade()
    };
    assert!(
        nav.upgrade().is_none(),
        "a child action retained its navigation view"
    );

    let (list_ref, row_ref) = {
        let list = gtk4::ListBox::new();
        let track = Track {
            playlist_track_id: Some(23),
            ..Track::default()
        };
        let row = build_track_row(
            &track,
            true,
            true,
            false,
            controls.clone(),
            client.clone(),
            events.clone(),
            &HashSet::new(),
            &playlist_submenu(&[]),
        );
        add_owned_playlist_track_controls(
            42,
            &row,
            &list,
            client.clone(),
            Rc::new(RefCell::new(vec![track.clone()])),
            Rc::default(),
            events,
        );
        list.append(&row);
        (list.downgrade(), row.downgrade())
    };
    assert!(
        list_ref.upgrade().is_none(),
        "an owned playlist row retained its list"
    );
    assert!(
        row_ref.upgrade().is_none(),
        "an owned playlist row retained itself"
    );
    crate::ui::queue::check_row_release(controls, client.clone(), events.clone());

    let load = DetailLoad::default();
    let label = gtk4::Label::new(None);
    let retained = label.downgrade();
    let polled = Rc::new(Cell::new(false));
    load.start({
        let polled = polled.clone();
        async move {
            polled.set(true);
            std::future::pending::<()>().await;
            drop(label);
        }
    });
    wait_for("the detail load owns its pending UI data", || polled.get());
    assert!(retained.upgrade().is_some());
    drop(load);
    wait_for(
        "dropping a detail load releases the pending UI data",
        || retained.upgrade().is_none(),
    );
}
