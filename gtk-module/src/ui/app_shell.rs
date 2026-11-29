#[cfg(test)]
pub(super) mod resize_test;

use std::collections::{HashMap, HashSet};
use std::{
    cell::{Cell, RefCell},
    rc::Rc,
    sync::Arc,
};

use gtk4::prelude::*;
use gtk4::{gio, glib};
use libadwaita as adw;

use adw::prelude::*;

use controls_module::controls::Controls;
use controls_module::models::PlaylistSimple;
use controls_module::tracklist::Tracklist;
use player_module::client::StreamClient;
use player_module::database::Database;
use tokio::sync::mpsc;

use crate::ui::albums_page::{AlbumsPage, new_albums_page};
use crate::ui::appearance::Appearance;
use crate::ui::artists_page::{ArtistsPage, new_artists_page};
use crate::ui::discover_page::DiscoverPage;
use crate::ui::favorite_tracks_page::FavoriteTracksPage;
use crate::ui::grid_page::FavoriteSort;
use crate::ui::playlists_page::{PlaylistsPage, new_playlists_page};
use crate::ui::preferences::build_preferences_menu;
use crate::ui::queue::QueuePage;
use crate::ui::search_page::SearchPage;
use crate::ui::{
    album_detail_page::AlbumHeaderInfo, artist_detail_page::ArtistHeaderInfo,
    playlist_detail_page::PlaylistHeaderInfo,
};
use crate::{UiEvent, UiEventSender};

const COLLAPSE_WIDTH_SP: f64 = 760.0;
const EXPAND_WIDTH_SP: f64 = 784.0;

const SIDEBAR_QUEUE: u32 = 0;
const SIDEBAR_DISCOVER: u32 = 1;
const SIDEBAR_ALBUMS: u32 = 2;
const SIDEBAR_ARTISTS: u32 = 3;
const SIDEBAR_PLAYLISTS: u32 = 4;
const SIDEBAR_TRACKS: u32 = 5;

#[derive(Clone)]
pub struct AppShell {
    root: adw::NavigationSplitView,
    stack: adw::ViewStack,
    search_page: Rc<SearchPage>,
    filter_button: gtk4::ToggleButton,
    filter_entry: gtk4::SearchEntry,
    client: Arc<StreamClient>,
    spinner: gtk4::Spinner,
    waiting_label: gtk4::Label,
    discover_page: DiscoverPage,
    albums_page: Rc<RefCell<AlbumsPage>>,
    artists_page: Rc<RefCell<ArtistsPage>>,
    playlists_page: Rc<RefCell<PlaylistsPage>>,
    favorite_tracks_page: FavoriteTracksPage,
    queue_page: QueuePage,
}

impl AppShell {
    pub fn new(
        app: &libadwaita::Application,
        appearance: &Rc<Appearance>,
        client: Arc<StreamClient>,
        controls: &Controls,
        database: Arc<Database>,
        audio_cache_ttl_sender: &mpsc::UnboundedSender<u32>,
        on_open_album: &Rc<dyn Fn(AlbumHeaderInfo)>,
        on_open_artist: &Rc<dyn Fn(ArtistHeaderInfo)>,
        on_open_playlist: &Rc<dyn Fn(PlaylistHeaderInfo)>,
        ui_event_sender: &UiEventSender,
    ) -> Self {
        let albums_page = Rc::new(RefCell::new(new_albums_page(on_open_album.clone())));
        let artists_page = Rc::new(RefCell::new(new_artists_page(on_open_artist.clone())));
        let playlists_page = Rc::new(RefCell::new(new_playlists_page(on_open_playlist.clone())));
        let favorite_tracks_page =
            FavoriteTracksPage::new(controls.clone(), client.clone(), ui_event_sender.clone());
        let queue_page = QueuePage::new(controls.clone(), client.clone(), ui_event_sender.clone());
        let discover_page = DiscoverPage::new(
            client.clone(),
            on_open_album.clone(),
            on_open_playlist.clone(),
        );

        let search_page = SearchPage::new(
            client.clone(),
            controls,
            ui_event_sender,
            on_open_album,
            on_open_artist,
            on_open_playlist,
        );

        let stack = adw::ViewStack::builder()
            .hhomogeneous(false)
            .vhomogeneous(false)
            .vexpand(true)
            .hexpand(true)
            .build();

        stack.add_named(queue_page.widget(), Some("queue"));
        stack.add_named(discover_page.widget(), Some("discover"));
        stack.add_named(albums_page.borrow().widget(), Some("albums"));
        stack.add_named(artists_page.borrow().widget(), Some("artists"));
        stack.add_named(playlists_page.borrow().widget(), Some("playlists"));
        stack.add_named(favorite_tracks_page.widget(), Some("tracks"));
        stack.add_named(search_page.widget(), Some("search"));

        let spinner = gtk4::Spinner::new();
        spinner.set_visible(false);

        let waiting_label = gtk4::Label::builder()
            .label("Sign in to Qobuz to load your library.")
            .wrap(true)
            .justify(gtk4::Justification::Center)
            .halign(gtk4::Align::Center)
            .valign(gtk4::Align::Center)
            .visible(true)
            .build();

        let spinner_box = gtk4::Box::builder()
            .orientation(gtk4::Orientation::Vertical)
            .halign(gtk4::Align::Center)
            .valign(gtk4::Align::Center)
            .build();

        spinner_box.append(&spinner);
        spinner_box.append(&waiting_label);
        let account_button = gtk4::Button::with_label("Qobuz Account");
        account_button.set_action_name(Some("app.account"));
        waiting_label.connect_visible_notify({
            let account_button = account_button.clone();
            move |label| account_button.set_visible(label.is_visible())
        });
        spinner_box.append(&account_button);

        let sidebar = adw::Sidebar::new();

        let queue_section = adw::SidebarSection::new();

        queue_section.append(
            adw::SidebarItem::builder()
                .title("Queue")
                .icon_name("open-menu-symbolic")
                .build(),
        );

        queue_section.append(
            adw::SidebarItem::builder()
                .title("Discover")
                .icon_name("applications-internet-symbolic")
                .build(),
        );

        let library_section = adw::SidebarSection::new();
        library_section.set_title(Some("Library"));

        library_section.append(
            adw::SidebarItem::builder()
                .title("Albums")
                .icon_name("media-optical-symbolic")
                .build(),
        );

        library_section.append(
            adw::SidebarItem::builder()
                .title("Artists")
                .icon_name("system-users-symbolic")
                .build(),
        );

        library_section.append(
            adw::SidebarItem::builder()
                .title("Playlists")
                .icon_name("view-list-symbolic")
                .build(),
        );

        library_section.append(
            adw::SidebarItem::builder()
                .title("Tracks")
                .icon_name("folder-music-symbolic")
                .build(),
        );

        sidebar.append(queue_section);
        sidebar.append(library_section);
        let sidebar_header = adw::HeaderBar::new();
        sidebar_header.set_show_end_title_buttons(false);

        let sidebar_title = adw::WindowTitle::builder().build();
        sidebar_header.set_title_widget(Some(&sidebar_title));

        let content_header = adw::HeaderBar::new();

        let content_title = adw::WindowTitle::builder().title("Albums").build();
        content_header.set_title_widget(Some(&content_title));

        let filter_button = gtk4::ToggleButton::builder()
            .label("Filter")
            .tooltip_text("Filter this library view (Ctrl+F)")
            .css_classes(vec!["flat"])
            .visible(true)
            .build();

        let create_playlist_button: gtk4::ToggleButton = gtk4::ToggleButton::builder()
            .icon_name("list-add-symbolic")
            .tooltip_text("New playlist")
            .css_classes(vec!["flat"])
            .visible(true)
            .build();
        create_playlist_button.connect_clicked({
            let client = client.clone();
            let ui_event_sender = ui_event_sender.clone();

            move |tb| {
                show_create_playlist_dialog(tb, client.clone(), ui_event_sender.clone());
            }
        });

        content_header.pack_start(&catalog_search_button());

        let sort_order = gio::SimpleAction::new_stateful(
            "sort",
            Some(glib::VariantTy::STRING),
            &"date".to_variant(),
        );
        sort_order.connect_change_state({
            let albums_page = albums_page.clone();
            let artists_page = artists_page.clone();
            let playlists_page = playlists_page.clone();
            let tracks_page = favorite_tracks_page.clone();
            move |action, state| {
                let Some(state) = state else {
                    return;
                };
                let sort = match state.str() {
                    Some("date") => FavoriteSort::DateAdded,
                    Some("alphabetical") => FavoriteSort::Alphabetical,
                    _ => return,
                };
                albums_page.borrow().set_sort(sort);
                artists_page.borrow().set_sort(sort);
                playlists_page.borrow().set_sort(sort);
                tracks_page.set_sort(sort);
                action.set_state(state);
            }
        });
        let library_actions = gio::SimpleActionGroup::new();
        library_actions.add_action(&sort_order);

        let sort_menu = gio::Menu::new();
        for (label, value) in [("Date added", "date"), ("Alphabetical", "alphabetical")] {
            let item = gio::MenuItem::new(Some(label), None);
            item.set_action_and_target_value(Some("library.sort"), Some(&value.to_variant()));
            sort_menu.append_item(&item);
        }
        let sort_button = gtk4::MenuButton::builder()
            .icon_name("view-sort-ascending-symbolic")
            .tooltip_text("Sort this library view")
            .menu_model(&sort_menu)
            .build();
        if !gtk4::IconTheme::for_display(&sort_button.display())
            .has_icon("view-sort-ascending-symbolic")
        {
            sort_button.set_label("Sort");
        }

        let filter_entry = gtk4::SearchEntry::builder()
            .placeholder_text("Filter this view…")
            .visible(false)
            .hexpand(true)
            .build();

        let library_buttons = gtk4::Box::new(gtk4::Orientation::Horizontal, 6);
        library_buttons.append(&create_playlist_button);
        library_buttons.append(&filter_button);
        library_buttons.append(&sort_button);

        let library_tools = adw::WrapBox::builder()
            .child_spacing(6)
            .line_spacing(4)
            .wrap_policy(adw::WrapPolicy::Minimum)
            .margin_start(8)
            .margin_end(8)
            .margin_top(4)
            .margin_bottom(4)
            .build();
        library_tools.insert_action_group("library", Some(&library_actions));
        library_tools.append(&library_buttons);
        library_tools.append(&filter_entry);

        let queries = Rc::new(RefCell::new(HashMap::<String, String>::new()));
        filter_button.connect_toggled({
            let filter_entry = filter_entry.clone();
            move |button| {
                filter_entry.set_visible(button.is_active() && button.is_visible());
                if filter_entry.is_visible() {
                    filter_entry.grab_focus();
                } else if button.is_visible() {
                    filter_entry.set_text("");
                }
            }
        });
        filter_entry.connect_stop_search({
            let filter_button = filter_button.downgrade();
            move |_| {
                if let Some(button) = filter_button.upgrade() {
                    button.set_active(false);
                }
            }
        });
        filter_entry.connect_changed({
            let stack = stack.downgrade();
            let queries = queries.clone();
            let albums_page = albums_page.clone();
            let artists_page = artists_page.clone();
            let playlists_page = playlists_page.clone();
            let tracks_page = favorite_tracks_page.clone();

            move |entry| {
                let Some(name) = stack.upgrade().and_then(|stack| stack.visible_child_name())
                else {
                    return;
                };
                if !is_library_view(name.as_str()) {
                    return;
                }
                let query = entry.text();
                let mut queries = queries.borrow_mut();
                if queries.get(name.as_str()).map_or("", String::as_str) == query.as_str() {
                    return;
                }
                queries.insert(name.to_string(), query.to_string());
                drop(queries);

                match name.as_str() {
                    "albums" => albums_page.borrow().filter(&query),
                    "artists" => artists_page.borrow().filter(&query),
                    "playlists" => playlists_page.borrow().filter(&query),
                    "tracks" => tracks_page.filter(&query),
                    _ => {}
                }
            }
        });

        let preferences_button = build_preferences_menu(
            app,
            appearance,
            controls,
            database,
            audio_cache_ttl_sender,
            ui_event_sender,
        );

        sidebar_header.pack_start(&catalog_search_button());
        sidebar_header.pack_end(&preferences_button);

        let split_view = adw::NavigationSplitView::builder()
            .vexpand(true)
            .hexpand(true)
            .css_classes(vec!["view"])
            .valign(gtk4::Align::Fill)
            .halign(gtk4::Align::Fill)
            .build();

        let sidebar_toolbar = adw::ToolbarView::new();
        sidebar_toolbar.add_top_bar(&sidebar_header);
        sidebar_toolbar.set_content(Some(&sidebar));

        let content_toolbar = adw::ToolbarView::new();
        content_toolbar.add_top_bar(&content_header);
        content_toolbar.add_top_bar(&library_tools);

        let content_overlay = gtk4::Overlay::builder().vexpand(true).hexpand(true).build();

        content_overlay.set_child(Some(&stack));
        content_overlay.add_overlay(&spinner_box);

        content_toolbar.set_content(Some(&content_overlay));

        let sidebar_page = adw::NavigationPage::builder()
            .title("Library")
            .child(&sidebar_toolbar)
            .build();

        let content_page = adw::NavigationPage::builder()
            .title("Content")
            .child(&content_toolbar)
            .build();

        split_view.set_sidebar(Some(&sidebar_page));
        split_view.set_content(Some(&content_page));
        split_view.set_show_content(true);

        sidebar.connect_activated({
            let split_view = split_view.downgrade();
            move |_, _| {
                if let Some(view) = split_view.upgrade() {
                    view.set_show_content(true);
                }
            }
        });
        split_view
            .bind_property("collapsed", &sidebar_header, "show-end-title-buttons")
            .sync_create()
            .build();

        sidebar.connect_selected_notify({
            let stack = stack.downgrade();
            let split_view = split_view.downgrade();

            move |sb| {
                let name = match sb.selected() {
                    SIDEBAR_QUEUE => "queue",
                    SIDEBAR_DISCOVER => "discover",
                    SIDEBAR_ALBUMS => "albums",
                    SIDEBAR_ARTISTS => "artists",
                    SIDEBAR_PLAYLISTS => "playlists",
                    SIDEBAR_TRACKS => "tracks",
                    _ => return,
                };
                if let Some(stack) = stack.upgrade() {
                    stack.set_visible_child_name(name);
                }
                if let Some(view) = split_view.upgrade() {
                    view.set_show_content(true);
                }
            }
        });

        stack.connect_visible_child_notify({
            let sidebar = sidebar.downgrade();
            let library_tools = library_tools.downgrade();
            let filter_button = filter_button.downgrade();
            let filter_entry = filter_entry.clone();

            move |stack| {
                let (Some(name), Some(tools), Some(sidebar), Some(filter)) = (
                    stack.visible_child_name(),
                    library_tools.upgrade(),
                    sidebar.upgrade(),
                    filter_button.upgrade(),
                ) else {
                    return;
                };
                let (title, selected) = match name.as_str() {
                    "queue" => ("Queue", SIDEBAR_QUEUE),
                    "discover" => ("Discover", SIDEBAR_DISCOVER),
                    "albums" => ("Albums", SIDEBAR_ALBUMS),
                    "artists" => ("Artists", SIDEBAR_ARTISTS),
                    "playlists" => ("Playlists", SIDEBAR_PLAYLISTS),
                    "tracks" => ("Tracks", SIDEBAR_TRACKS),
                    "search" => ("Search", gtk4::INVALID_LIST_POSITION),
                    _ => return,
                };
                let library = is_library_view(name.as_str());
                tools.set_visible(library);
                filter.set_visible(library);
                create_playlist_button.set_visible(name == "playlists");
                content_title.set_title(title);

                if library {
                    let query = queries
                        .borrow()
                        .get(name.as_str())
                        .cloned()
                        .unwrap_or_default();
                    filter_entry.set_text(&query);
                    if !query.is_empty() {
                        filter.set_active(true);
                    }
                }
                filter_entry.set_visible(library && filter.is_active());
                if sidebar.selected() != selected {
                    sidebar.set_selected(selected);
                }
            }
        });

        sidebar.set_selected(SIDEBAR_ALBUMS);
        stack.set_visible_child_name("albums");

        Self {
            root: split_view,
            stack,
            search_page,
            filter_button,
            filter_entry,
            client,
            spinner,
            waiting_label,
            discover_page,
            albums_page,
            artists_page,
            playlists_page,
            queue_page,
            favorite_tracks_page,
        }
    }

    pub const fn widget(&self) -> &adw::NavigationSplitView {
        &self.root
    }

    pub fn bind_adaptive_navigation(&self, window: &adw::ApplicationWindow) {
        let view = self.root.downgrade();
        window.connect_realize(move |window| {
            let Some(surface) = window.surface() else {
                return;
            };
            let view = view.clone();
            let pending = Rc::new(Cell::new(false));
            surface.connect_layout(move |surface, width, _| {
                let Some(view) = view.upgrade() else {
                    return;
                };
                if collapse_for_width(&view, width) == view.is_collapsed() || pending.replace(true)
                {
                    return;
                }

                // Apply the change after allocation and read the latest geometry.
                let pending = pending.clone();
                let surface = surface.downgrade();
                let view = view.downgrade();
                glib::idle_add_local_once(move || {
                    pending.set(false);
                    if let (Some(view), Some(surface)) = (view.upgrade(), surface.upgrade()) {
                        view.set_collapsed(collapse_for_width(&view, surface.width()));
                    }
                });
            });
        });
    }

    pub fn bind_search_actions(
        &self,
        app: &adw::Application,
        window: &adw::ApplicationWindow,
        navigation: &adw::NavigationView,
        root_page: &adw::NavigationPage,
    ) {
        let search = gio::SimpleAction::new("catalog-search", None);
        search.connect_activate({
            let navigation = navigation.downgrade();
            let root_page = root_page.downgrade();
            let window = window.downgrade();
            let stack = self.stack.clone();
            let split_view = self.root.clone();
            let page = self.search_page.clone();
            move |_, _| {
                let (Some(navigation), Some(root_page), Some(window)) =
                    (navigation.upgrade(), root_page.upgrade(), window.upgrade())
                else {
                    return;
                };
                if window.is_fullscreen() {
                    window.unfullscreen();
                }
                navigation.pop_to_page(&root_page);
                stack.set_visible_child_name("search");
                split_view.set_show_content(true);
                page.focus();
            }
        });
        window.add_action(&search);
        window.connect_fullscreened_notify({
            let stack = self.stack.downgrade();
            let page = Rc::downgrade(&self.search_page);
            move |window| {
                if !window.is_fullscreen()
                    && stack
                        .upgrade()
                        .and_then(|stack| stack.visible_child_name())
                        .as_deref()
                        == Some("search")
                {
                    let page = page.clone();
                    glib::idle_add_local_once(move || {
                        if let Some(page) = page.upgrade() {
                            page.focus();
                        }
                    });
                }
            }
        });
        app.set_accels_for_action("win.catalog-search", &["<Control>k"]);

        let filter = gio::SimpleAction::new("library-filter", None);
        filter.connect_activate({
            let button = self.filter_button.clone();
            let entry = self.filter_entry.clone();
            let navigation = navigation.downgrade();
            let root_page = root_page.downgrade();
            let split_view = self.root.clone();
            move |_, _| {
                if !button.is_visible() {
                    return;
                }
                if let (Some(navigation), Some(root_page)) =
                    (navigation.upgrade(), root_page.upgrade())
                {
                    navigation.pop_to_page(&root_page);
                }
                split_view.set_show_content(true);
                button.set_active(true);
                entry.grab_focus();
            }
        });
        window.add_action(&filter);
        app.set_accels_for_action("win.library-filter", &["<Control>f"]);
    }

    pub fn signed_in(&self) {
        self.discover_page.load();
        self.reload();
    }

    pub fn reload(&self) {
        reload_favorites(
            self.client.clone(),
            &self.spinner,
            &self.waiting_label,
            &self.albums_page,
            &self.artists_page,
            &self.playlists_page,
            &self.favorite_tracks_page,
            &self.queue_page,
            &self.search_page,
        );
    }

    pub fn tracklist_updated(&self, tracklist: &Tracklist) {
        self.queue_page.load(tracklist);
    }
}

fn collapse_for_width(view: &adw::NavigationSplitView, width: i32) -> bool {
    if width <= 0 {
        return view.is_collapsed();
    }
    let width_sp = adw::LengthUnit::Sp.from_px(f64::from(width), Some(&view.settings()));
    let threshold = if view.is_collapsed() {
        EXPAND_WIDTH_SP
    } else {
        COLLAPSE_WIDTH_SP
    };
    width_sp <= threshold
}

fn is_library_view(name: &str) -> bool {
    matches!(name, "albums" | "artists" | "playlists" | "tracks")
}

fn catalog_search_button() -> gtk4::Button {
    gtk4::Button::builder()
        .label("Search")
        .tooltip_text("Search Qobuz (Ctrl+K)")
        .action_name("win.catalog-search")
        .build()
}

fn reload_favorites(
    client: Arc<StreamClient>,
    spinner: &gtk4::Spinner,
    waiting_label: &gtk4::Label,
    albums_page: &Rc<RefCell<AlbumsPage>>,
    artists_page: &Rc<RefCell<ArtistsPage>>,
    playlists_page: &Rc<RefCell<PlaylistsPage>>,
    favorite_tracks_page: &FavoriteTracksPage,
    queue_page: &QueuePage,
    search_page: &Rc<SearchPage>,
) {
    let search_page = search_page.clone();
    let albums_page = albums_page.clone();
    let artists_page = artists_page.clone();
    let playlists_page = playlists_page.clone();
    let favorite_tracks_page = favorite_tracks_page.clone();
    let queue_page = queue_page.clone();

    let spinner = spinner.clone();
    let waiting_label = waiting_label.clone();

    waiting_label.set_visible(false);
    spinner.set_visible(true);
    spinner.start();

    glib::MainContext::default().spawn_local(async move {
        match client.favorites().await {
            Ok(favorites) => {
                spinner.set_visible(false);
                spinner.stop();

                albums_page.borrow_mut().load(favorites.albums);
                artists_page.borrow_mut().load(favorites.artists);

                let favorite_playlists: Vec<PlaylistSimple> = favorites
                    .playlists
                    .into_iter()
                    .map(std::convert::Into::into)
                    .collect();

                let favorite_tracks: HashSet<_> = favorites.tracks.iter().map(|x| x.id).collect();

                let owned_playlists: Vec<_> = favorite_playlists
                    .iter()
                    .filter(|x| x.is_owned)
                    .cloned()
                    .collect();

                favorite_tracks_page.load(favorites.tracks, &owned_playlists);

                playlists_page.borrow_mut().load(favorite_playlists);

                search_page.update_track_actions(favorite_tracks.clone(), owned_playlists.clone());
                queue_page.favorite_tracks_changed(favorite_tracks);
                queue_page.owned_playlists_changed(owned_playlists);
            }
            Err(err) => {
                spinner.set_visible(false);
                spinner.stop();
                tracing::error!("{err}");
            }
        }
    });
}

fn show_create_playlist_dialog(
    parent: &impl IsA<gtk4::Widget>,
    client: Arc<StreamClient>,
    ui_event_sender: UiEventSender,
) {
    let dialog = adw::Dialog::builder()
        .title("Create playlist")
        .content_width(420)
        .build();

    let toolbar_view = adw::ToolbarView::new();

    let header = adw::HeaderBar::new();

    let cancel_button = gtk4::Button::builder()
        .label("Cancel")
        .css_classes(vec!["flat"])
        .build();

    let create_button = gtk4::Button::builder()
        .label("Create")
        .css_classes(vec!["suggested-action"])
        .sensitive(false)
        .build();

    header.pack_start(&cancel_button);
    header.pack_end(&create_button);

    toolbar_view.add_top_bar(&header);

    let content = gtk4::Box::builder()
        .orientation(gtk4::Orientation::Vertical)
        .spacing(12)
        .margin_top(16)
        .margin_bottom(16)
        .margin_start(16)
        .margin_end(16)
        .build();

    let name_row = adw::EntryRow::builder().title("Name").build();
    let description_row = adw::EntryRow::builder().title("Description").build();

    let private_row = adw::SwitchRow::builder().title("Private").build();

    let collaborative_row = adw::SwitchRow::builder().title("Collaborative").build();

    private_row.connect_active_notify({
        let collaborative_row = collaborative_row.clone();

        move |private_row| {
            let is_private = private_row.is_active();

            if is_private {
                collaborative_row.set_active(false);
            }

            collaborative_row.set_sensitive(!is_private);
        }
    });

    let form_group = adw::PreferencesGroup::new();

    form_group.add(&name_row);
    form_group.add(&description_row);
    form_group.add(&private_row);
    form_group.add(&collaborative_row);

    content.append(&form_group);

    toolbar_view.set_content(Some(&content));
    dialog.set_child(Some(&toolbar_view));

    name_row.connect_text_notify({
        let create_button = create_button.clone();

        move |row| {
            create_button.set_sensitive(!row.text().trim().is_empty());
        }
    });

    private_row.connect_active_notify({
        let collaborative_row = collaborative_row.clone();

        move |private_row| {
            let is_private = private_row.is_active();

            if is_private {
                collaborative_row.set_active(false);
            }

            collaborative_row.set_sensitive(!is_private);
        }
    });

    cancel_button.connect_clicked({
        let dialog = dialog.clone();

        move |_| {
            dialog.close();
        }
    });

    create_button.connect_clicked({
        let dialog = dialog.clone();
        let name_row = name_row;
        let description_row = description_row;
        let private_row = private_row;
        let collaborative_row = collaborative_row;

        move |_| {
            let name = name_row.text().trim().to_string();
            let description = description_row.text().trim().to_string();

            let is_private = private_row.is_active();
            let is_collaborative = collaborative_row.is_active();

            glib::MainContext::default().spawn_local({
                let client = client.clone();
                let ui_event_sender = ui_event_sender.clone();
                async move {
                    if let Err(error) = client
                        .create_playlist(name, !is_private, description, Some(is_collaborative))
                        .await
                    {
                        tracing::error!("{error}");
                    }

                    if let Err(error) = ui_event_sender.send(UiEvent::FavoritesChanged) {
                        tracing::error!("{error}");
                    }
                }
            });

            dialog.close();
        }
    });

    dialog.present(Some(parent));
}
