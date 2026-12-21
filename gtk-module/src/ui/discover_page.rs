use std::{
    cell::{Cell, RefCell},
    collections::{BTreeSet, HashMap, HashSet},
    future::Future,
    rc::Rc,
    sync::Arc,
};

use futures_util::{
    future::{Either, select},
    pin_mut,
};
use gtk::glib;
use gtk::prelude::*;
use gtk4 as gtk;
use libadwaita as adw;
use libadwaita::prelude::BreakpointBinExt;

use controls_module::models::{
    AlbumSimple, Artist, DiscoverPage as Editorial, Genre, PlaylistSimple, PlaylistTag,
};
use player_module::{
    AppResult,
    client::{GenrePlaylistSlug, StreamClient},
    database::Database,
};

use crate::ui::{
    album_detail_page::AlbumHeaderInfo, album_shelf, artist_detail_page::ArtistHeaderInfo,
    build_editorial_playlist_tile, clickable_tile, playlist_detail_page::PlaylistHeaderInfo,
    playlist_scroller,
};

mod preferences;
mod selection;
mod shelf;
use shelf::build_shelf;

const LOAD_TIMEOUT_SECONDS: u32 = 10;
const PREVIEW_SIZE: usize = 8;
const SECTION_SPACING: i32 = 18;
const SHELF_SPACING: i32 = 5;

#[derive(Clone, Copy, Eq, Hash, PartialEq)]
enum Request {
    Catalog,
    Editorial,
    Playlists,
    Genres,
    Preferences,
    SavePreferences,
    SimilarAlbums,
    SimilarArtists,
    PreferredGenre,
}

#[derive(Default, PartialEq)]
struct LibraryPreview {
    albums: Vec<AlbumSimple>,
    artists: Vec<Artist>,
    own_playlists: Vec<PlaylistSimple>,
}

pub struct DiscoverPage {
    widget: gtk::Box,
    header: gtk::Box,
    pinned: gtk::Box,
    views: gtk::Stack,
    contextual_actions: gtk::Stack,
    home_library: gtk::Box,
    home_releases: gtk::Box,
    selection_releases: gtk::Box,
    selection_playlists: gtk::Box,
    library_failed: Cell<bool>,
    home_library_dirty: Cell<bool>,
    for_you_library_dirty: Cell<bool>,
    home_catalog_dirty: Cell<bool>,
    for_you_catalog_dirty: Cell<bool>,
    selection_editorial: gtk::Box,
    genre_filter: gtk::MenuButton,
    tag_filter: gtk::MenuButton,
    genres_status: gtk::Box,
    for_you_library: gtk::Box,
    for_you_releases: gtk::Box,
    similar_albums: gtk::Box,
    similar_artists: gtk::Box,
    preferred_genres: gtk::Box,
    preference_status: gtk::Box,
    genre_releases: gtk::Box,
    for_you_empty: gtk::Label,
    preferences_button: gtk::MenuButton,

    client: Arc<StreamClient>,
    database: Arc<Database>,
    account: Cell<Option<i64>>,
    account_generation: Cell<u64>,
    active: Cell<bool>,
    requested: RefCell<HashSet<Request>>,
    pending: RefCell<HashMap<Request, glib::JoinHandle<()>>>,
    library: RefCell<Option<LibraryPreview>>,
    catalog: RefCell<Option<Editorial>>,
    genres: RefCell<Option<Vec<Genre>>>,
    preferences: RefCell<Option<BTreeSet<u32>>>,
    selected_genre: Cell<Option<u32>>,
    selection_loaded: Cell<bool>,
    selected_tag: RefCell<Option<String>>,
    playlist_tags: RefCell<Vec<PlaylistTag>>,
    preferred_genre: Cell<Option<u32>>,
    album_seed: RefCell<Option<AlbumSimple>>,
    artist_seed: RefCell<Option<Artist>>,

    on_open_album: Rc<dyn Fn(AlbumHeaderInfo)>,
    on_open_artist: Rc<dyn Fn(ArtistHeaderInfo)>,
    on_open_playlist: Rc<dyn Fn(PlaylistHeaderInfo)>,
}

impl DiscoverPage {
    pub fn new(
        client: Arc<StreamClient>,
        database: Arc<Database>,
        on_open_album: Rc<dyn Fn(AlbumHeaderInfo)>,
        on_open_artist: Rc<dyn Fn(ArtistHeaderInfo)>,
        on_open_playlist: Rc<dyn Fn(PlaylistHeaderInfo)>,
    ) -> Rc<Self> {
        let widget = column(0);
        let header = column(0);
        header.add_css_class("discover-tools");
        header.add_css_class("design-control-group");
        let title = heading("Discover", "title-1");
        title.add_css_class("design-page-title");
        let genre_filter = gtk::MenuButton::builder().can_shrink(true).build();
        genre_filter.add_css_class("discover-filter");
        let preferences_button = gtk::MenuButton::builder()
            .icon_name("qobine-filter-symbolic")
            .tooltip_text("Preferred genres")
            .build();
        preferences_button.add_css_class("discover-filter");
        preferences_button.update_property(&[gtk::accessible::Property::Label("Preferred genres")]);

        let views = gtk::Stack::builder()
            .hhomogeneous(false)
            .vhomogeneous(false)
            .vexpand(true)
            .build();
        let switcher = gtk::StackSwitcher::builder()
            .stack(&views)
            .halign(gtk::Align::Start)
            .build();
        switcher.add_css_class("discover-tabs");
        switcher.update_property(&[gtk::accessible::Property::Label("Discover views")]);
        let contextual_actions = gtk::Stack::builder()
            .hhomogeneous(true)
            .vhomogeneous(true)
            .hexpand(true)
            .build();
        let selection_actions = gtk::Box::builder().halign(gtk::Align::End).build();
        selection_actions.append(&genre_filter);
        let personal_actions = gtk::Box::builder().halign(gtk::Align::End).build();
        personal_actions.append(&preferences_button);
        contextual_actions.add_named(&column(0), Some("discover-home"));
        contextual_actions.add_named(&selection_actions, Some("discover-selection"));
        contextual_actions.add_named(&personal_actions, Some("discover-for-you"));
        let tools = super::header::tabbed_tools(&title, &switcher, &contextual_actions);
        header.append(&tools);
        super::fusion::selection::bind_tools(
            &header,
            &tools,
            &title,
            &switcher,
            &contextual_actions,
        );
        widget.append(&header);
        let viewport = adw::BreakpointBin::builder()
            .width_request(280)
            .height_request(96)
            .vexpand(true)
            .child(&views)
            .build();
        for (width, class) in [(1_140.0, "shelf-roomy"), (1_500.0, "shelf-wide")] {
            let breakpoint = adw::Breakpoint::new(adw::BreakpointCondition::new_length(
                adw::BreakpointConditionLengthType::MinWidth,
                width,
                adw::LengthUnit::Sp,
            ));
            breakpoint.add_setter(&views, "css-classes", Some(&[class].as_slice().to_value()));
            viewport.add_breakpoint(breakpoint);
        }
        widget.append(&viewport);

        let home = column(SECTION_SPACING);
        let home_library = region(SECTION_SPACING);
        let home_releases = region(0);
        home.append(&home_library);
        home.append(&home_releases);
        add_view(&views, &home, "discover-home", "Home");

        let selection = column(SECTION_SPACING);
        selection.add_css_class("selection-content");
        let genres_status = region(0);
        let selection_releases = region(0);
        let selection_playlists = region(SHELF_SPACING);
        let selection_editorial = region(SECTION_SPACING);
        let tag_filter = gtk::MenuButton::builder().can_shrink(true).build();
        tag_filter.add_css_class("discover-filter");
        for section in [
            &genres_status,
            &selection_releases,
            &selection_playlists,
            &selection_editorial,
        ] {
            selection.append(section);
        }
        add_view(&views, &selection, "discover-selection", "Qobuz Selection");

        let for_you = column(SECTION_SPACING);
        let preferred_genres = region(0);
        let preference_status = region(0);
        let genre_releases = region(0);
        let for_you_releases = region(0);
        let similar_albums = region(0);
        let similar_artists = region(0);
        let for_you_library = region(SECTION_SPACING);
        let for_you_empty =
            note("No recommendations yet. Save albums or artists to get suggestions.");
        for_you_empty.add_css_class("discover-empty");
        for_you_empty.set_visible(false);
        for section in [
            &preferred_genres,
            &preference_status,
            &genre_releases,
            &similar_albums,
            &similar_artists,
            &for_you_library,
            &for_you_releases,
        ] {
            for_you.append(section);
        }
        for_you.append(&for_you_empty);
        add_view(&views, &for_you, "discover-for-you", "For You");

        let page = Rc::new(Self {
            widget,
            header,
            pinned: column(0),
            views,
            contextual_actions,
            home_library,
            home_releases,
            selection_releases,
            selection_playlists,
            library_failed: Cell::new(false),
            home_library_dirty: Cell::new(true),
            for_you_library_dirty: Cell::new(true),
            home_catalog_dirty: Cell::new(true),
            for_you_catalog_dirty: Cell::new(true),
            selection_editorial,
            genre_filter,
            tag_filter,
            genres_status,
            for_you_library,
            for_you_releases,
            similar_albums,
            similar_artists,
            preferred_genres,
            preference_status,
            genre_releases,
            preferences_button,
            for_you_empty,
            client,
            database,
            account: Cell::new(None),
            account_generation: Cell::new(0),
            active: Cell::new(false),
            requested: RefCell::default(),
            pending: RefCell::default(),
            library: RefCell::default(),
            catalog: RefCell::default(),
            genres: RefCell::default(),
            preferences: RefCell::default(),
            selected_genre: Cell::new(None),
            selection_loaded: Cell::new(false),
            selected_tag: RefCell::default(),
            playlist_tags: RefCell::default(),
            preferred_genre: Cell::new(None),
            album_seed: RefCell::default(),
            artist_seed: RefCell::default(),
            on_open_album,
            on_open_artist,
            on_open_playlist,
        });
        page.views.connect_visible_child_name_notify({
            let page = Rc::downgrade(&page);
            move |_| {
                if let Some(page) = page.upgrade() {
                    page.load_visible();
                }
            }
        });
        page.update_genre_filter();
        page.update_tag_filter();
        for region in page.for_you_sections() {
            region.connect_visible_notify({
                let page = Rc::downgrade(&page);
                move |_| {
                    if let Some(page) = page.upgrade() {
                        page.update_for_you_empty();
                    }
                }
            });
        }
        status(&page.home_library, "Sign in to see your music.");
        status(&page.for_you_library, "Sign in to see your music.");
        page.render_preferences();
        page
    }

    fn for_you_sections(&self) -> [&gtk::Box; 6] {
        [
            &self.preference_status,
            &self.genre_releases,
            &self.similar_albums,
            &self.similar_artists,
            &self.for_you_library,
            &self.for_you_releases,
        ]
    }

    fn update_for_you_empty(&self) {
        self.for_you_empty.set_visible(
            self.account.get().is_some()
                && !self
                    .for_you_sections()
                    .iter()
                    .any(|region| region.is_visible()),
        );
    }

    pub const fn widget(&self) -> &gtk::Box {
        &self.widget
    }

    pub(super) fn follow_scroll(&self, header: &super::header::ScrollHeader) {
        for id in ["discover-home", "discover-selection", "discover-for-you"] {
            if let Some(scroller) = self
                .views
                .child_by_name(id)
                .and_downcast::<gtk::ScrolledWindow>()
            {
                header.follow(&scroller);
            }
        }
    }

    pub(super) fn pinned_tools(&self, appearance: &super::appearance::Appearance) -> &gtk::Box {
        let host = self.widget.downgrade();
        let header = self.header.downgrade();
        let tools = self.pinned.downgrade();
        appearance.bind_workspace(move |layout| {
            let (Some(host), Some(header), Some(tools)) =
                (host.upgrade(), header.upgrade(), tools.upgrade())
            else {
                return;
            };
            let (from, to) = if layout.header.is_editorial() {
                (&host, &tools)
            } else {
                (&tools, &host)
            };
            if header.parent().as_ref() == Some(from.upcast_ref()) {
                from.remove(&header);
                to.prepend(&header);
            }
        });
        &self.pinned
    }

    pub(super) fn set_active(self: &Rc<Self>, active: bool) {
        self.active.set(active);
        self.load_visible();
    }

    pub(super) fn set_account(self: &Rc<Self>, account: Option<i64>) {
        if account.is_some() && self.account.get() == account {
            return;
        }
        self.account.set(account);
        self.account_generation
            .set(self.account_generation.get().wrapping_add(1));
        for (request, task) in self.pending.borrow_mut().drain() {
            if request != Request::SavePreferences {
                task.abort();
            }
        }
        self.requested.borrow_mut().clear();
        self.library.take();
        self.library_failed.set(false);
        self.invalidate_library_views();
        self.home_catalog_dirty.set(true);
        self.catalog.take();
        self.genres.take();
        self.preferences.take();
        self.selected_genre.set(None);
        self.selection_loaded.set(false);
        self.selected_tag.take();
        self.playlist_tags.borrow_mut().clear();
        self.preferred_genre.set(None);
        self.album_seed.take();
        self.artist_seed.take();
        self.preferences_button.popdown();
        clear(&self.preference_status);
        self.update_genre_filter();
        self.update_tag_filter();
        self.render_preferences();
        for region in [
            &self.home_releases,
            &self.selection_releases,
            &self.selection_playlists,
            &self.selection_editorial,
            &self.genres_status,
            &self.genre_releases,
            &self.for_you_releases,
            &self.similar_albums,
            &self.similar_artists,
        ] {
            clear(region);
        }
        for region in [&self.home_library, &self.for_you_library] {
            status(
                region,
                if account.is_some() {
                    "Loading your library…"
                } else {
                    "Sign in to see your music."
                },
            );
        }
        self.views.set_visible_child_name("discover-home");
        self.update_for_you_empty();
        self.load_visible();
    }

    fn load_visible(self: &Rc<Self>) {
        let visible = self.views.visible_child_name();
        if let Some(name) = visible.as_deref() {
            self.contextual_actions.set_visible_child_name(name);
        }
        if !self.active.get() || self.account.get().is_none() {
            return;
        }
        match visible.as_deref() {
            Some("discover-selection") => {
                self.load_genres();
                self.load_editorial();
                self.load_playlists();
            }
            Some("discover-for-you") => {
                self.render_library(false);
                self.render_matching_releases();
                self.load_catalog();
                self.load_genres();
                self.load_preferences();
                self.load_similarity();
            }
            _ => {
                self.render_library(true);
                self.render_home_releases();
                self.load_catalog();
            }
        }
    }

    // One request per section. Filter changes abort that section's future,
    // while signing out discards all tasks, data and pending UI updates.
    fn request<T: 'static>(
        self: &Rc<Self>,
        key: Request,
        future: impl Future<Output = AppResult<T>> + 'static,
        finish: impl FnOnce(&Rc<Self>, AppResult<T>) + 'static,
    ) -> bool {
        let Some(account) = self.account.get() else {
            return false;
        };
        if self.client.account_id().ok().flatten() != Some(account)
            || !self.requested.borrow_mut().insert(key)
        {
            return false;
        }
        let page = Rc::downgrade(self);
        let generation = self.account_generation.get();
        let handle = glib::MainContext::default().spawn_local(async move {
            let result = if key == Request::SavePreferences {
                // A confirmed write belongs to the captured account. Let the
                // protected store finish even if the user leaves this session.
                future.await
            } else {
                let timeout = glib::timeout_future_seconds(LOAD_TIMEOUT_SECONDS);
                pin_mut!(future, timeout);
                match select(future, timeout).await {
                    Either::Left((result, _)) => result,
                    Either::Right(_) => Err(player_module::error::PlayerError::Client {
                        message: "Request timed out".into(),
                    }),
                }
            };
            if let Some(page) = page.upgrade()
                && page.account_generation.get() == generation
            {
                page.pending.borrow_mut().remove(&key);
                if page.client.account_id().ok().flatten() == Some(account) {
                    finish(&page, result);
                }
            }
        });
        self.pending.borrow_mut().insert(key, handle);
        true
    }

    fn invalidate(&self, key: Request) {
        self.requested.borrow_mut().remove(&key);
        if let Some(task) = self.pending.borrow_mut().remove(&key) {
            task.abort();
        }
    }

    fn failure(
        self: &Rc<Self>,
        region: &gtk::Box,
        message: &str,
        key: Request,
        retry: impl Fn(&Rc<Self>) + 'static,
    ) {
        status(region, message);
        let button = gtk::Button::builder()
            .label("Retry")
            .halign(gtk::Align::Start)
            .build();
        let page = Rc::downgrade(self);
        button.connect_clicked(move |_| {
            if let Some(page) = page.upgrade() {
                page.invalidate(key);
                retry(&page);
            }
        });
        region.append(&button);
    }

    pub(super) fn update_library(
        self: &Rc<Self>,
        albums: &[AlbumSimple],
        artists: &[Artist],
        own_playlists: &[PlaylistSimple],
    ) {
        if self.account.get().is_none() {
            return;
        }
        let album_seed = albums.first().cloned();
        if self.album_seed.borrow().as_ref().map(|seed| &seed.id)
            != album_seed.as_ref().map(|seed| &seed.id)
        {
            self.invalidate(Request::SimilarAlbums);
            self.album_seed.replace(album_seed);
            clear(&self.similar_albums);
        }
        let artist_seed = artists.first().cloned();
        if self.artist_seed.borrow().as_ref().map(|seed| seed.id)
            != artist_seed.as_ref().map(|seed| seed.id)
        {
            self.invalidate(Request::SimilarArtists);
            self.artist_seed.replace(artist_seed);
            clear(&self.similar_artists);
        }
        self.library_failed.set(false);
        let preview = LibraryPreview {
            albums: albums.iter().take(PREVIEW_SIZE * 2).cloned().collect(),
            artists: artists.iter().take(PREVIEW_SIZE * 2).cloned().collect(),
            own_playlists: own_playlists
                .iter()
                .take(PREVIEW_SIZE * 2)
                .cloned()
                .collect(),
        };
        if self.library.borrow().as_ref() != Some(&preview) {
            self.library.replace(Some(preview));
            self.invalidate_library_views();
            self.load_visible();
        }
    }

    pub(super) fn library_failed(self: &Rc<Self>) {
        if self.library.borrow().is_none() {
            self.library_failed.set(true);
            self.invalidate_library_views();
            self.load_visible();
        }
    }

    fn invalidate_library_views(&self) {
        self.home_library_dirty.set(true);
        self.for_you_library_dirty.set(true);
        self.for_you_catalog_dirty.set(true);
    }

    fn render_library(&self, home: bool) {
        let (region, dirty) = if home {
            (&self.home_library, &self.home_library_dirty)
        } else {
            (&self.for_you_library, &self.for_you_library_dirty)
        };
        if !dirty.replace(false) {
            return;
        }
        clear(region);
        let library = self.library.borrow();
        let Some(library) = library.as_ref() else {
            let message = if self.library_failed.get() {
                "Could not load your library."
            } else {
                "Loading your library…"
            };
            status(region, message);
            return;
        };

        if home {
            self.playlist_shelf(
                region,
                "Your playlists",
                "discover-home-playlists",
                first(&library.own_playlists),
            );
            album_section(
                region,
                "Favorite albums",
                "discover-favorite-albums",
                first(&library.albums),
                &self.on_open_album,
                None,
            );
            self.artist_shelf(
                region,
                "Favorite artists",
                "discover-favorite-artists",
                first(&library.artists),
                None,
            );
            if region.first_child().is_none() {
                status(
                    region,
                    "Saved albums, artists and your playlists will appear here.",
                );
            }
        } else {
            album_section(
                region,
                "Rediscover saved albums",
                "discover-rediscover-albums",
                last(&library.albums),
                &self.on_open_album,
                None,
            );
            self.artist_shelf(
                region,
                "Rediscover favorite artists",
                "discover-rediscover-artists",
                last(&library.artists),
                None,
            );
            self.playlist_shelf(
                region,
                "Rediscover your playlists",
                "discover-rediscover-playlists",
                last(&library.own_playlists),
            );
        }
    }

    fn playlist_shelf(
        &self,
        parent: &gtk::Box,
        title: &str,
        id: &str,
        playlists: &[PlaylistSimple],
    ) {
        if playlists.is_empty() {
            return;
        }
        let cards = gtk::Box::new(gtk::Orientation::Horizontal, 12);
        cards.set_halign(gtk::Align::Start);
        cards.set_homogeneous(true);
        for playlist in playlists {
            let open = self.on_open_playlist.clone();
            let id = playlist.id;
            let card = super::frosted::playlist_card(playlist, true, move || {
                open(PlaylistHeaderInfo { id });
            });
            card.add_css_class("discover-playlist-shortcut");
            card.set_hexpand(false);
            cards.append(
                &adw::Clamp::builder()
                    .maximum_size(256)
                    .tightening_threshold(256)
                    .child(&card)
                    .build(),
            );
        }
        let row = gtk::ScrolledWindow::builder()
            .vscrollbar_policy(gtk::PolicyType::Never)
            .css_classes(["discover-shortcut-shelf"])
            .child(&cards)
            .build();
        add_shelf(parent, title, id, &row, None);
    }

    fn artist_shelf(
        &self,
        parent: &gtk::Box,
        title: &str,
        id: &str,
        artists: &[Artist],
        source: Option<&str>,
    ) {
        if artists.is_empty() {
            return;
        }
        let portraits = gtk::Box::new(gtk::Orientation::Horizontal, 12);
        portraits.set_halign(gtk::Align::Start);
        portraits.set_homogeneous(true);
        for artist in artists {
            let portrait = super::frosted::artist_portrait(artist, true);
            let open = self.on_open_artist.clone();
            let id = artist.id;
            let button =
                clickable_tile(portrait.upcast_ref(), move || open(ArtistHeaderInfo { id }));
            button.add_css_class("discover-artist-tile");
            button.update_property(&[gtk::accessible::Property::Label(&artist.name)]);
            portraits.append(
                &adw::Clamp::builder()
                    .maximum_size(128)
                    .tightening_threshold(128)
                    .child(&button)
                    .build(),
            );
        }
        let row = gtk::ScrolledWindow::builder()
            .vscrollbar_policy(gtk::PolicyType::Never)
            .css_classes(["discover-portrait-shelf"])
            .child(&portraits)
            .build();
        add_shelf(parent, title, id, &row, source);
    }

    fn load_catalog(self: &Rc<Self>) {
        let client = self.client.clone();
        if self.request(
            Request::Catalog,
            async move { client.discover_page(None).await },
            |page, result| {
                if let Ok(editorial) = result {
                    page.catalog.replace(Some(editorial));
                    page.home_catalog_dirty.set(true);
                    page.for_you_catalog_dirty.set(true);
                    page.load_visible();
                } else {
                    for region in [&page.home_releases, &page.for_you_releases] {
                        page.failure(
                            region,
                            "Could not load new releases.",
                            Request::Catalog,
                            Self::load_catalog,
                        );
                    }
                    if page.selected_genre.get().is_none()
                        && page.views.visible_child_name().as_deref() == Some("discover-selection")
                    {
                        page.failure(
                            &page.selection_releases,
                            "Could not load editorial albums.",
                            Request::Catalog,
                            Self::load_catalog,
                        );
                    }
                }
            },
        ) {
            status(&self.home_releases, "Loading new releases…");
            status(&self.for_you_releases, "Loading new releases…");
        }
    }

    fn render_home_releases(&self) {
        let catalog = self.catalog.borrow();
        let Some(catalog) = catalog.as_ref() else {
            return;
        };
        if !self.home_catalog_dirty.replace(false) {
            return;
        }
        let home = &self.home_releases;
        clear(home);
        if !album_section(
            home,
            "New releases",
            "discover-home-releases",
            first(&catalog.new_releases),
            &self.on_open_album,
            Some("Qobuz editorial selection"),
        ) {
            status(home, "No new releases are available.");
        }
    }

    fn render_matching_releases(&self) {
        let catalog = self.catalog.borrow();
        let library = self.library.borrow();
        let Some(catalog) = catalog.as_ref() else {
            return;
        };
        if !self.for_you_catalog_dirty.replace(false) {
            return;
        }
        let Some(library) = library.as_ref() else {
            clear(&self.for_you_releases);
            return;
        };
        let favorite_artists: HashSet<_> = library.artists.iter().map(|artist| artist.id).collect();
        let matched: Vec<_> = catalog
            .new_releases
            .iter()
            .filter(|album| favorite_artists.contains(&album.artist.id))
            .take(PREVIEW_SIZE)
            .cloned()
            .collect();
        clear(&self.for_you_releases);
        album_section(
            &self.for_you_releases,
            "New by favorite artists",
            "discover-matching-releases",
            &matched,
            &self.on_open_album,
            Some("Matched locally from Qobuz new releases"),
        );
    }

    fn load_similarity(self: &Rc<Self>) {
        let Some(account) = self.account.get() else {
            return;
        };
        if let Some(seed) = self.album_seed.borrow().clone() {
            let client = self.client.clone();
            let title = format!("Similar to {}", seed.title);
            if self.request(
                Request::SimilarAlbums,
                async move { client.discover_album_suggestions(account, &seed.id).await },
                move |page, result| {
                    let region = &page.similar_albums;
                    match result {
                        Ok(albums) => {
                            clear(region);
                            album_section(
                                region,
                                &title,
                                "discover-similar-albums",
                                first(&albums),
                                &page.on_open_album,
                                Some("Qobuz album suggestions"),
                            );
                        }
                        Err(_) => page.failure(
                            region,
                            "Could not load similar albums.",
                            Request::SimilarAlbums,
                            Self::load_similarity,
                        ),
                    }
                },
            ) {
                status(&self.similar_albums, "Loading similar albums…");
            }
        }
        if let Some(seed) = self.artist_seed.borrow().clone() {
            let client = self.client.clone();
            let title = format!("Artists like {}", seed.name);
            if self.request(
                Request::SimilarArtists,
                async move { client.discover_similar_artists(account, seed.id).await },
                move |page, result| {
                    let region = &page.similar_artists;
                    match result {
                        Ok(artists) => {
                            clear(region);
                            page.artist_shelf(
                                region,
                                &title,
                                "discover-similar-artists",
                                first(&artists),
                                Some("Qobuz artist suggestions"),
                            );
                        }
                        Err(_) => page.failure(
                            region,
                            "Could not load similar artists.",
                            Request::SimilarArtists,
                            Self::load_similarity,
                        ),
                    }
                },
            ) {
                status(&self.similar_artists, "Loading similar artists…");
            }
        }
    }

    #[cfg(test)]
    pub(super) fn fixture_sections(
        self: &Rc<Self>,
        albums: &[AlbumSimple],
        playlists: &[PlaylistSimple],
    ) {
        let editorial = Editorial {
            new_releases: albums.to_vec(),
            ideal_discography: albums.iter().rev().take(6).cloned().collect(),
            ..Default::default()
        };
        self.catalog.replace(Some(editorial.clone()));
        self.render_editorial(&editorial);
        self.render_playlists(playlists);
        self.views.set_visible_child_name("discover-selection");
    }

    #[cfg(test)]
    pub(super) fn fixture_dashboard(self: &Rc<Self>, albums: &[AlbumSimple]) {
        self.library.replace(Some(LibraryPreview {
            albums: albums.iter().take(6).cloned().collect(),
            artists: albums
                .iter()
                .take(3)
                .map(|album| album.artist.clone())
                .collect(),
            own_playlists: ["Slow Mornings", "After Hours", "North Sea Tapes"]
                .into_iter()
                .zip(24..)
                .map(|(title, id)| {
                    let title = if id == 26 {
                        "North Sea Tapes and Long Recordings From the Atlantic Coast"
                    } else {
                        title
                    };
                    PlaylistSimple {
                        id,
                        title: title.into(),
                        tracks_count: id as usize,
                        is_owned: true,
                        ..Default::default()
                    }
                })
                .collect(),
        }));
        self.genres.replace(Some(vec![
            Genre {
                id: 1,
                name: "Jazz".into(),
            },
            Genre {
                id: 2,
                name: "Classical".into(),
            },
        ]));
        self.preferences.replace(Some(BTreeSet::from([1])));
        self.render_preferences();
        self.update_genre_filter();
        self.invalidate_library_views();
        self.home_catalog_dirty.set(true);
        self.render_library(true);
        self.render_home_releases();
        self.render_library(false);
        self.render_matching_releases();
        clear(&self.similar_albums);
        clear(&self.similar_artists);
        album_section(
            &self.similar_albums,
            "Similar to Harbor Lights",
            "discover-similar-albums",
            albums,
            &self.on_open_album,
            Some("Qobuz album suggestions"),
        );
        self.artist_shelf(
            &self.similar_artists,
            "Artists like Northline",
            "discover-similar-artists",
            &albums
                .iter()
                .rev()
                .take(3)
                .map(|album| album.artist.clone())
                .collect::<Vec<_>>(),
            Some("Qobuz artist suggestions"),
        );
    }

    #[cfg(test)]
    pub(super) fn view_stack(&self) -> &gtk::Stack {
        &self.views
    }
}

impl Drop for DiscoverPage {
    fn drop(&mut self) {
        for (request, task) in self.pending.get_mut().drain() {
            if request != Request::SavePreferences {
                task.abort();
            }
        }
    }
}

fn first<T>(items: &[T]) -> &[T] {
    items.get(..PREVIEW_SIZE).unwrap_or(items)
}

fn last<T>(items: &[T]) -> &[T] {
    items
        .get(items.len().saturating_sub(PREVIEW_SIZE)..)
        .unwrap_or(items)
}

fn add_view(stack: &gtk::Stack, content: &gtk::Box, id: &str, title: &str) {
    content.set_margin_top(12);
    content.set_margin_bottom(14);
    content.set_margin_start(12);
    content.set_margin_end(12);
    let scroller = gtk::ScrolledWindow::builder()
        .css_classes(["glass-scroll", id])
        .vexpand(true)
        .hexpand(true)
        .hscrollbar_policy(gtk::PolicyType::Never)
        .build();
    if id == "discover-selection" {
        scroller.set_child(Some(&super::fusion::selection::limit_shelf_width(content)));
    } else {
        scroller.set_child(Some(content));
    }
    stack.add_titled(&scroller, Some(id), title);
}

fn column(spacing: i32) -> gtk::Box {
    gtk::Box::new(gtk::Orientation::Vertical, spacing)
}

fn region(spacing: i32) -> gtk::Box {
    let region = column(spacing);
    region.set_visible(false);
    region
}

fn heading(title: &str, style: &str) -> gtk::Label {
    gtk::Label::builder()
        .label(title)
        .xalign(0.0)
        .css_classes([style])
        .accessible_role(gtk::AccessibleRole::Heading)
        .build()
}

fn note(message: &str) -> gtk::Label {
    gtk::Label::builder()
        .label(message)
        .xalign(0.0)
        .wrap(true)
        .wrap_mode(gtk::pango::WrapMode::WordChar)
        .css_classes(["dim-label"])
        .build()
}

fn status(region: &gtk::Box, message: &str) {
    clear(region);
    region.append(&note(message));
    region.set_visible(true);
}

fn clear(region: &gtk::Box) {
    region.set_visible(false);
    while let Some(child) = region.first_child() {
        region.remove(&child);
    }
}

fn add_shelf(
    region: &gtk::Box,
    title: &str,
    id: &str,
    shelf: &gtk::ScrolledWindow,
    source: Option<&str>,
) {
    let caption = source.map(|source| {
        let caption = note(source);
        caption.add_css_class("caption");
        caption
    });
    let section = build_shelf(&heading(title, "title-2"), shelf, None, caption.as_ref());
    section.add_css_class(id);
    region.append(&section);
    region.set_visible(true);
}

fn album_section(
    region: &gtk::Box,
    title: &str,
    id: &str,
    albums: &[AlbumSimple],
    open: &Rc<dyn Fn(AlbumHeaderInfo)>,
    source: Option<&str>,
) -> bool {
    if albums.is_empty() {
        return false;
    }
    add_shelf(region, title, id, &album_shelf(albums, open, true), source);
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    use player_module::{AudioQuality, database::Credentials};

    // Run alongside the display fixture on its existing GTK thread.
    pub(in crate::ui) async fn check_request_lifecycle(database: Arc<Database>) {
        let client = Arc::new(StreamClient::new(
            Some(Credentials {
                user_id: 17,
                user_auth_token: "fixture".into(),
            }),
            AudioQuality::Mp3,
            false,
            database.clone(),
        ));
        let page = DiscoverPage::new(
            client.clone(),
            database,
            Rc::new(|_| {}),
            Rc::new(|_| {}),
            Rc::new(|_| {}),
        );
        page.set_account(Some(17));
        let applied = Rc::new(Cell::new(0));
        let (old, pending) = futures::channel::oneshot::channel::<u32>();
        assert!(page.request(
            Request::Editorial,
            async move { Ok(pending.await.unwrap()) },
            |_, _| panic!("cancelled filter request updated the UI"),
        ));
        assert!(
            !page.request(Request::Editorial, async { Ok(0) }, |_, _| panic!(
                "duplicate request was scheduled"
            ),)
        );
        page.invalidate(Request::Editorial);
        let _ = old.send(1);
        assert!(page.request(Request::Editorial, async { Ok(2) }, {
            let applied = applied.clone();
            move |_, result| applied.set(result.unwrap())
        }));
        while applied.get() == 0 {
            glib::timeout_future(std::time::Duration::from_millis(5)).await;
        }
        assert_eq!(applied.get(), 2);

        let (late, pending) = futures::channel::oneshot::channel::<u32>();
        assert!(page.request(
            Request::SimilarArtists,
            async move { Ok(pending.await.unwrap()) },
            |_, _| panic!("response from a previous account updated the UI"),
        ));
        client
            .set_credentials(Credentials {
                user_id: 28,
                user_auth_token: "fixture".into(),
            })
            .await
            .unwrap();
        page.set_account(Some(28));
        let _ = late.send(3);
        glib::timeout_future(std::time::Duration::from_millis(10)).await;
        assert!(page.pending.borrow().is_empty());
        assert!(page.requested.borrow().is_empty());

        page.library.replace(Some(LibraryPreview::default()));
        page.catalog.replace(Some(Editorial::default()));
        page.render_library(false);
        page.render_matching_releases();
        assert!(page.for_you_empty.is_visible());
        assert!(!page.for_you_library.is_visible());
        assert!(!page.for_you_releases.is_visible());

        page.failure(
            &page.similar_albums,
            "Could not load similar albums.",
            Request::SimilarAlbums,
            |_| {},
        );
        assert!(!page.for_you_empty.is_visible());
        let retry = page
            .similar_albums
            .last_child()
            .and_downcast::<gtk::Button>()
            .unwrap();
        assert_eq!(retry.label().as_deref(), Some("Retry"));
        clear(&page.similar_albums);
        assert!(page.for_you_empty.is_visible());

        page.set_account(None);
        assert!(!page.for_you_empty.is_visible());
        assert!(!page.request(Request::Catalog, async { Ok(1) }, |_, _| {}));
    }
}
#[cfg(test)]
pub(in crate::ui) use tests::check_request_lifecycle;
