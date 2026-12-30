#[cfg(test)]
pub(super) mod resize_test;

use std::collections::{HashMap, HashSet};
use std::{cell::RefCell, rc::Rc, sync::Arc};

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
use crate::ui::navigation::{self, DESTINATIONS};
use crate::ui::playlists_page::{PlaylistsPage, new_playlists_page};
use crate::ui::preferences::build_preferences_menu;
use crate::ui::queue::QueuePage;
use crate::ui::search_page::SearchPage;
use crate::ui::{
    album_detail_page::AlbumHeaderInfo, artist_detail_page::ArtistHeaderInfo,
    playlist_detail_page::PlaylistHeaderInfo,
};
use crate::{UiEvent, UiEventSender};

#[derive(Clone)]
pub struct AppShell {
    workspace: adw::ToolbarView,
    global: super::header::GlobalHeader,
    search_stack: gtk4::Stack,
    root: adw::NavigationSplitView,
    #[cfg(test)]
    content: adw::ToolbarView,
    library_frame: adw::Clamp,
    sidebar: gtk4::ListBox,
    header_account: gtk4::Button,
    #[cfg(test)]
    stack: adw::ViewStack,
    search_page: Rc<SearchPage>,
    library_search: Rc<SearchPage>,
    header_search: gtk4::SearchEntry,
    filter_entry: gtk4::SearchEntry,
    library_queries: Rc<RefCell<HashMap<String, String>>>,
    #[cfg(test)]
    sort_button: gtk4::MenuButton,
    client: Arc<StreamClient>,
    spinner: gtk4::Spinner,
    waiting_label: gtk4::Label,
    library_refresh: Rc<RefCell<Option<glib::JoinHandle<()>>>>,
    discover_page: Rc<DiscoverPage>,
    albums_page: Rc<RefCell<AlbumsPage>>,
    artists_page: Rc<RefCell<ArtistsPage>>,
    playlists_page: Rc<RefCell<PlaylistsPage>>,
    favorite_tracks_page: FavoriteTracksPage,
    queue_page: Rc<QueuePage>,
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
        let albums_page = Rc::new(RefCell::new(new_albums_page(
            client.clone(),
            on_open_album.clone(),
        )));
        let artists_page = Rc::new(RefCell::new(new_artists_page(on_open_artist.clone())));
        let playlists_page = Rc::new(RefCell::new(new_playlists_page(on_open_playlist.clone())));
        let favorite_tracks_page = FavoriteTracksPage::new(
            controls.clone(),
            client.clone(),
            ui_event_sender.clone(),
            super::track_row::DetailLinks {
                album: on_open_album.clone(),
                artist: on_open_artist.clone(),
            },
        );
        let queue_page = QueuePage::new(controls.clone(), client.clone(), ui_event_sender.clone());
        let stack = adw::ViewStack::builder()
            .hhomogeneous(false)
            .vhomogeneous(false)
            .vexpand(true)
            .hexpand(true)
            .build();
        let discover_page = DiscoverPage::new(
            client.clone(),
            database.clone(),
            on_open_album.clone(),
            on_open_artist.clone(),
            on_open_playlist.clone(),
        );
        stack.connect_visible_child_notify({
            let discover = Rc::downgrade(&discover_page);
            move |stack| {
                if let Some(discover) = discover.upgrade() {
                    discover.set_active(stack.visible_child_name().as_deref() == Some("discover"));
                }
            }
        });

        let search_page = SearchPage::new(
            client.clone(),
            controls,
            ui_event_sender,
            on_open_album,
            on_open_artist,
            on_open_playlist,
        );

        let library_search = SearchPage::new_scope(
            client.clone(),
            controls,
            ui_event_sender,
            on_open_album,
            on_open_artist,
            on_open_playlist,
            true,
        );

        stack.add_named(queue_page.widget(), Some("queue"));
        stack.add_named(discover_page.widget(), Some("discover"));
        stack.add_named(albums_page.borrow().widget(), Some("albums"));
        stack.add_named(artists_page.borrow().widget(), Some("artists"));
        stack.add_named(playlists_page.borrow().widget(), Some("playlists"));
        stack.add_named(favorite_tracks_page.widget(), Some("tracks"));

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

        let sidebar_header = adw::HeaderBar::builder()
            .show_start_title_buttons(false)
            .show_end_title_buttons(false)
            .title_widget(&gtk4::Box::new(gtk4::Orientation::Horizontal, 0))
            .build();

        let content_header = adw::HeaderBar::new();
        content_header.set_css_classes(&["design-toolbar", "main-toolbar"]);
        let (search_clamp, header_search) = super::search_page::launcher();
        content_header.set_title_widget(Some(&search_clamp));

        let content_title = gtk4::Label::builder()
            .label("Albums")
            .css_classes(["title-3", "design-page-title"])
            .accessible_role(gtk4::AccessibleRole::Heading)
            .build();
        let create_playlist_button = gtk4::Button::builder()
            .icon_name("qobine-add-symbolic")
            .tooltip_text("Create playlist")
            .build();
        create_playlist_button.add_css_class("create-playlist");
        create_playlist_button
            .update_property(&[gtk4::accessible::Property::Label("Create playlist")]);
        create_playlist_button.connect_clicked({
            let client = client.clone();
            let ui_event_sender = ui_event_sender.clone();

            move |tb| {
                show_create_playlist_dialog(tb, client.clone(), ui_event_sender.clone());
            }
        });

        let (account_actions, header_account) = super::header::account_actions();
        content_header.pack_end(&account_actions);

        let sort_order = gio::SimpleAction::new_stateful(
            "sort",
            Some(glib::VariantTy::STRING),
            &"date".to_variant(),
        );
        let sort_button = gtk4::MenuButton::builder()
            .label("Date added")
            .tooltip_text("Sort this library view · Date added")
            .build();
        sort_order.connect_change_state({
            let albums_page = albums_page.clone();
            let artists_page = artists_page.clone();
            let playlists_page = playlists_page.clone();
            let tracks_page = favorite_tracks_page.clone();
            let sort_button = sort_button.downgrade();
            move |action, state| {
                let Some(state) = state else {
                    return;
                };
                let (sort, label) = match state.str() {
                    Some("date") => (FavoriteSort::DateAdded, "Date added"),
                    Some("alphabetical") => (FavoriteSort::Alphabetical, "Alphabetical"),
                    _ => return,
                };
                albums_page.borrow().set_sort(sort);
                artists_page.borrow().set_sort(sort);
                playlists_page.borrow().set_sort(sort);
                tracks_page.set_sort(sort);
                action.set_state(state);
                if let Some(button) = sort_button.upgrade() {
                    button.set_label(label);
                    let description = format!("Sort this library view · {label}");
                    button.set_tooltip_text(Some(&description));
                    button.update_property(&[gtk4::accessible::Property::Label(&description)]);
                }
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
        sort_button.set_menu_model(Some(&sort_menu));
        sort_button.update_property(&[gtk4::accessible::Property::Label(
            "Sort this library view · Date added",
        )]);

        let filter_entry = gtk4::SearchEntry::builder()
            .placeholder_text("Filter albums…")
            .css_classes(["view-filter"])
            .width_chars(9)
            .max_width_chars(32)
            .hexpand(true)
            .build();
        super::use_filter_icon(&filter_entry);
        appearance.bind_workspace(glib::clone!(
            #[weak]
            content_title,
            #[weak]
            filter_entry,
            move |layout| {
                let editorial = layout.header.is_editorial();
                content_title.set_hexpand(editorial);
                content_title.set_xalign(if editorial { 0.0 } else { 0.5 });
                filter_entry.set_hexpand(!editorial);
                filter_entry.set_halign(gtk4::Align::Fill);
            }
        ));
        let favorite_actions = favorite_tracks_page.actions();
        let library_tools = super::header::page_tools();
        library_tools.add_css_class("library-tools");
        library_tools.set_margin_start(12);
        library_tools.set_margin_end(12);
        library_tools.set_margin_top(4);
        library_tools.set_margin_bottom(4);
        library_tools.insert_action_group("library", Some(&library_actions));
        library_tools.append(&content_title);
        library_tools.append(&filter_entry);
        let album_scope = albums_page.borrow().scope_button();
        library_tools.append(&album_scope);
        library_tools.append(&sort_button);
        library_tools.append(&favorite_actions);
        library_tools.append(&create_playlist_button);

        let queries = Rc::new(RefCell::new(HashMap::<String, String>::new()));
        filter_entry.connect_stop_search(|entry| entry.set_text(""));
        let filter_changed = filter_entry.connect_changed({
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

        preferences_button.set_tooltip_text(Some("Account and settings"));
        preferences_button
            .update_property(&[gtk4::accessible::Property::Label("Account and settings")]);

        // Keep both panes attached while resizing. Changing `collapsed`
        // reparents both pages and rebuilds the GTK action hierarchy.
        let split_view = adw::NavigationSplitView::builder()
            .collapsed(false)
            .min_sidebar_width(0.0)
            .vexpand(true)
            .hexpand(true)
            .css_classes(["view", "design-workspace"])
            .valign(gtk4::Align::Fill)
            .halign(gtk4::Align::Fill)
            .build();

        let sidebar_toolbar = adw::ToolbarView::new();
        sidebar_toolbar.add_css_class("design-navigation");
        sidebar_header.add_css_class("navigation-menu");
        sidebar_header.pack_start(&preferences_button);
        sidebar_toolbar.add_top_bar(&sidebar_header);
        let (sidebar_scroll, sidebar) = navigation::sidebar(&stack, &split_view, appearance);
        sidebar_toolbar.set_content(Some(&sidebar_scroll));

        appearance.bind_workspace({
            let sidebar_toolbar = sidebar_toolbar.downgrade();
            let sidebar_header = sidebar_header.downgrade();
            let sidebar_scroll = sidebar_scroll.downgrade();
            let artists = Rc::downgrade(&artists_page);
            let playlists = Rc::downgrade(&playlists_page);
            move |layout| {
                let dock = layout.navigation.is_dock();
                if let Some(header) = sidebar_header.upgrade() {
                    header.set_visible(!dock);
                }
                if let (Some(toolbar), Some(scroll)) =
                    (sidebar_toolbar.upgrade(), sidebar_scroll.upgrade())
                {
                    scroll.set_propagate_natural_height(dock);
                    toolbar.set_valign(if dock {
                        gtk4::Align::Start
                    } else {
                        gtk4::Align::Fill
                    });
                }
                if let (Some(artists), Some(playlists)) = (artists.upgrade(), playlists.upgrade()) {
                    artists.borrow().set_layout(layout.collection);
                    playlists.borrow().set_layout(layout.collection);
                }
            }
        });

        let content_toolbar = adw::ToolbarView::new();
        content_toolbar.add_css_class("library-toolbar-view");
        let library_header = gtk4::Box::new(gtk4::Orientation::Vertical, 0);
        library_header.set_css_classes(&[
            "library-heading-bar",
            "design-header-tools",
            "design-control-group",
        ]);
        library_header.append(&library_tools);
        let album_status = gtk4::Box::new(gtk4::Orientation::Vertical, 0);
        album_status.append(albums_page.borrow().status());
        library_header.append(&album_status);
        let header_surface = super::header::surface(&content_header);
        let search_stack = gtk4::Stack::builder()
            .hhomogeneous(false)
            .vhomogeneous(false)
            .build();
        let (catalog, catalog_bar) = search_page.toolbar();
        let (personal, personal_bar) = library_search.toolbar();
        search_stack.add_named(&catalog, Some("catalog"));
        search_stack.add_named(&personal, Some("library"));
        let global = super::header::GlobalHeader::new(
            appearance,
            [&content_header, &catalog_bar, &personal_bar],
        );
        let workspace = adw::ToolbarView::new();
        workspace.add_css_class("app-chrome");
        workspace.add_top_bar(&global.widget);
        workspace.set_content(Some(&split_view));
        super::fusion::chrome::align_workspace(&split_view, appearance);
        super::fusion::chrome::overlay(&workspace, &split_view);

        header_surface.add_css_class("library-header-surface");
        header_surface.append(&library_header);
        let discover_tools = discover_page.pinned_tools(appearance);
        discover_tools.set_visible(false);
        header_surface.append(discover_tools);
        content_toolbar.add_top_bar(&header_surface);
        let material = super::header::ScrollHeader::new(&header_surface);
        for scroller in [
            albums_page.borrow().widget(),
            artists_page.borrow().widget(),
            playlists_page.borrow().widget(),
            favorite_tracks_page.scroller(),
            queue_page.scroller(),
        ] {
            material.follow(scroller);
        }
        discover_page.follow_scroll(&material);

        let content_overlay = gtk4::Overlay::builder().vexpand(true).hexpand(true).build();
        content_overlay.add_css_class("design-library");

        content_overlay.set_child(Some(&stack));
        content_overlay.add_overlay(&spinner_box);

        content_toolbar.set_content(Some(&content_overlay));
        super::frosted::underlay_toolbar(&content_toolbar, &content_overlay, true);
        // Keep the header and its scrolling underlay in the same column.
        // Collection grids keep the full pane width.
        let library_frame = adw::Clamp::builder().child(&content_toolbar).build();
        let editorial = Rc::new(std::cell::Cell::new(false));
        let limit_tracks = {
            let frame = library_frame.downgrade();
            let editorial = editorial.clone();
            move |stack: &adw::ViewStack| {
                if let Some(frame) = frame.upgrade() {
                    let limited = editorial.get()
                        && matches!(
                            stack.visible_child_name().as_deref(),
                            Some("tracks" | "queue")
                        );
                    frame.set_maximum_size(if limited {
                        super::frosted::TRACK_PANE_MAX
                    } else {
                        i32::MAX
                    });
                    frame.set_tightening_threshold(if limited {
                        super::frosted::TRACK_PANE_TIGHTENING
                    } else {
                        i32::MAX
                    });
                }
            }
        };
        stack.connect_visible_child_notify(limit_tracks.clone());
        appearance.bind_workspace({
            let stack = stack.downgrade();
            move |layout| {
                editorial.set(layout.header.is_editorial());
                if let Some(stack) = stack.upgrade() {
                    limit_tracks(&stack);
                }
            }
        });

        let sidebar_host =
            super::fusion::chrome::sidebar(&sidebar_toolbar, &sidebar_scroll, appearance);
        let sidebar_page = adw::NavigationPage::builder()
            .title("Library")
            .child(&sidebar_host)
            .build();

        let content_page = adw::NavigationPage::builder().title("Content").build();

        split_view.set_sidebar(Some(&sidebar_page));
        split_view.set_content(Some(&content_page));

        stack.connect_visible_child_notify({
            let transition = super::frosted::fade(&stack, 0.76, 155);
            let sidebar = sidebar.downgrade();
            let library_header = library_header.downgrade();
            let discover_tools = discover_tools.downgrade();
            let header_surface = header_surface.downgrade();
            let sort_button = sort_button.downgrade();
            let filter_entry = filter_entry.clone();
            let queries = queries.clone();

            let content_title = content_title.clone();

            move |stack| {
                transition();
                let (Some(name), Some(tools), Some(sidebar), Some(sort)) = (
                    stack.visible_child_name(),
                    library_header.upgrade(),
                    sidebar.upgrade(),
                    sort_button.upgrade(),
                ) else {
                    return;
                };
                let Some((_, title, _)) =
                    DESTINATIONS.iter().find(|(id, _, _)| *id == name.as_str())
                else {
                    return;
                };
                let library = is_library_view(name.as_str());
                tools.set_visible(library || name == "queue");
                if let Some(discover_tools) = discover_tools.upgrade() {
                    discover_tools.set_visible(name == "discover");
                }
                if let Some(surface) = header_surface.upgrade() {
                    if name == "discover" {
                        surface.add_css_class("discover-header-surface");
                    } else {
                        surface.remove_css_class("discover-header-surface");
                    }
                }
                filter_entry.set_visible(library);
                album_scope.set_visible(name == "albums");
                album_status.set_visible(name == "albums");
                sort.set_visible(library);
                favorite_actions.set_visible(name == "tracks");
                create_playlist_button.set_visible(name == "playlists");
                content_title.set_label(title);

                if library {
                    let query = queries
                        .borrow()
                        .get(name.as_str())
                        .cloned()
                        .unwrap_or_default();
                    let label = format!("Filter {}", title.to_lowercase());
                    filter_entry.set_placeholder_text(Some(&format!("{label}…")));
                    filter_entry.update_property(&[gtk4::accessible::Property::Label(&label)]);
                    // Restoring an existing query must leave its grid model and scroll position intact.
                    filter_entry.block_signal(&filter_changed);
                    filter_entry.set_text(&query);
                    filter_entry.unblock_signal(&filter_changed);
                }
                let row = navigation::destination_row(&sidebar, &name);
                if sidebar.selected_row() != row {
                    sidebar.select_row(row.as_ref());
                }
            }
        });

        stack.set_visible_child_name("albums");

        Self {
            workspace,
            global,
            search_stack,
            root: split_view,
            #[cfg(test)]
            content: content_toolbar,
            library_frame,
            sidebar,
            header_account,
            #[cfg(test)]
            stack,
            search_page,
            library_search,
            header_search,
            filter_entry,
            library_queries: queries,
            #[cfg(test)]
            sort_button,
            client,
            spinner,
            waiting_label,
            library_refresh: Rc::default(),
            discover_page,
            albums_page,
            artists_page,
            playlists_page,
            queue_page,
            favorite_tracks_page,
        }
    }

    pub const fn widget(&self) -> &adw::ToolbarView {
        &self.workspace
    }

    pub fn attach_navigation(
        &self,
        app: &adw::Application,
        window: &adw::ApplicationWindow,
        navigation: &adw::NavigationView,
    ) -> adw::NavigationPage {
        if let Some(content) = self.root.content() {
            content.set_child(Some(navigation));
        }
        let root_page = adw::NavigationPage::builder()
            .title(crate::APP_NAME)
            .child(&self.library_frame)
            .build();
        navigation.add(&root_page);

        let show_library = {
            let navigation = navigation.downgrade();
            let root = root_page.downgrade();
            move || {
                if let (Some(navigation), Some(root)) = (navigation.upgrade(), root.upgrade())
                    && navigation.visible_page().as_ref() != Some(&root)
                {
                    navigation.pop_to_page(&root);
                }
            }
        };
        self.sidebar.connect_row_activated({
            let show_library = show_library.clone();
            move |_, _| show_library()
        });
        self.sidebar.connect_row_selected({
            let show_library = show_library.clone();
            move |_, row| {
                if row.is_some() {
                    show_library();
                }
            }
        });
        let queue = gio::SimpleAction::new("show-queue", None);
        queue.connect_activate({
            let sidebar = self.sidebar.downgrade();
            move |_, _| {
                if let Some(sidebar) = sidebar.upgrade()
                    && let Some(row) = navigation::destination_row(&sidebar, "queue")
                {
                    sidebar.select_row(Some(&row));
                    show_library();
                    row.grab_focus();
                }
            }
        });
        window.add_action(&queue);

        let search_stack = &self.search_stack;
        self.global.follow(navigation, &root_page, search_stack);
        let search = adw::NavigationPage::builder()
            .title("Search")
            .tag("search")
            .child(search_stack)
            .build();
        navigation.add(&search);
        search.connect_shown({
            let stack = search_stack.downgrade();
            let catalog = Rc::downgrade(&self.search_page);
            let library = Rc::downgrade(&self.library_search);
            move |_| {
                if let Some(stack) = stack.upgrade() {
                    let page = if stack.visible_child_name().as_deref() == Some("library") {
                        &library
                    } else {
                        &catalog
                    };
                    if let Some(page) = page.upgrade() {
                        page.focus();
                    }
                }
            }
        });
        navigation.connect_popped({
            let search = search.downgrade();
            let catalog = Rc::downgrade(&self.search_page);
            let library = Rc::downgrade(&self.library_search);
            let header_search = self.header_search.downgrade();
            move |_, popped| {
                if search.upgrade().as_ref() == Some(popped) {
                    if let Some(entry) = header_search.upgrade() {
                        entry.set_text("");
                    }
                    for page in [catalog.upgrade(), library.upgrade()].into_iter().flatten() {
                        page.clear_query();
                    }
                }
            }
        });
        for (scope, action, shortcut, page, other) in [
            (
                "catalog",
                "catalog-search",
                "<Control>k",
                &self.search_page,
                &self.library_search,
            ),
            (
                "library",
                "library-search",
                "<Control><Shift>f",
                &self.library_search,
                &self.search_page,
            ),
        ] {
            let open = gio::SimpleAction::new(action, None);
            open.connect_activate({
                let navigation = navigation.downgrade();
                let target = search.downgrade();
                let stack = search_stack.downgrade();
                let window = window.downgrade();
                let page = page.clone();
                let other = other.clone();
                move |_, _| {
                    let (Some(navigation), Some(target), Some(stack), Some(window)) = (
                        navigation.upgrade(),
                        target.upgrade(),
                        stack.upgrade(),
                        window.upgrade(),
                    ) else {
                        return;
                    };
                    let _ =
                        WidgetExt::activate_action(&window, "win.leave-player-fullscreen", None);
                    let visible = navigation.visible_page().as_ref() == Some(&target);
                    let visited = visible || navigation.previous_page(&target).is_some();
                    if visited && stack.visible_child_name().as_deref() != Some(scope) {
                        page.set_query(&other.query());
                    }
                    stack.set_visible_child_name(scope);
                    if visible {
                        page.focus();
                    } else if visited {
                        navigation.pop_to_page(&target);
                    } else {
                        navigation.push(&target);
                    }
                }
            });
            window.add_action(&open);
            app.set_accels_for_action(&format!("win.{action}"), &[shortcut]);
        }

        let query_search =
            gio::SimpleAction::new("query-catalog-search", Some(&String::static_variant_type()));
        query_search.connect_activate({
            let page = Rc::downgrade(&self.search_page);
            let window = window.downgrade();
            move |_, value| {
                if let (Some(query), Some(page), Some(window)) = (
                    value.and_then(glib::Variant::get::<String>),
                    page.upgrade(),
                    window.upgrade(),
                ) {
                    let _ = WidgetExt::activate_action(&window, "win.catalog-search", None);
                    page.set_query(&query);
                    // The editorial entry is already mapped above the navigation
                    // transition. Keep accepting input until the page is shown.
                    if page.search_entry().is_mapped() {
                        page.focus();
                    }
                }
            }
        });
        window.add_action(&query_search);

        let close = gio::SimpleAction::new("close-catalog-search", None);
        close.connect_activate({
            let navigation = navigation.downgrade();
            move |_, _| {
                if let Some(navigation) = navigation.upgrade()
                    && navigation
                        .visible_page()
                        .is_some_and(|page| is_search(&page))
                {
                    navigation.pop();
                }
            }
        });
        window.add_action(&close);

        let filter = gio::SimpleAction::new("library-filter", None);
        filter.connect_activate({
            let entry = self.filter_entry.downgrade();
            let navigation = navigation.downgrade();
            let root = root_page.downgrade();
            move |_, _| {
                let (Some(navigation), Some(root)) = (navigation.upgrade(), root.upgrade()) else {
                    return;
                };
                let Some(current) = navigation.visible_page() else {
                    return;
                };
                let Some(page) = previous_filter_view(&navigation, current.clone()) else {
                    return;
                };
                let entry = entry.upgrade();
                if page != current {
                    if !can_filter_view(&page, &root, entry.as_ref()) {
                        return;
                    }
                    navigation.pop_to_page(&page);
                }
                if page == root {
                    if let Some(entry) = entry.filter(WidgetExt::is_visible) {
                        entry.grab_focus();
                    }
                } else {
                    let _ = page.activate_action("view.filter", None);
                }
            }
        });
        window.add_action(&filter);
        app.set_accels_for_action("win.library-filter", &["<Control>f"]);
        root_page
    }

    pub fn reset_library_search(&self) {
        if let Some(task) = self.library_refresh.take() {
            task.abort();
        }
        self.spinner.stop();
        self.spinner.set_visible(false);
        self.show_account_status("Qobuz Account · signed out");
        self.favorite_tracks_page.set_current_track(None);
        self.library_search.reset_library(false);
        self.discover_page.set_account(None);
        self.library_queries.borrow_mut().clear();
        self.filter_entry.set_text("");
        self.albums_page.borrow().clear();
        self.artists_page.borrow().filter("");
        self.playlists_page.borrow().filter("");
        self.favorite_tracks_page.filter("");
    }

    pub fn library_changed(&self, playlist: Option<u32>) {
        self.library_search.library_changed(playlist);
    }

    pub fn signed_in(&self, on_track_favorites: impl FnOnce(&HashSet<u32>) + 'static) {
        self.show_account_status("Qobuz Account · signed in");
        self.library_search.reset_library(true);
        self.discover_page
            .set_account(self.client.account_id().ok().flatten());
        self.reload(on_track_favorites);
    }

    fn show_account_status(&self, label: &str) {
        self.header_account.set_tooltip_text(Some(label));
        self.header_account
            .update_property(&[gtk4::accessible::Property::Label(label)]);
        self.global.set_account_status(label);
    }

    pub fn reload(&self, on_track_favorites: impl FnOnce(&HashSet<u32>) + 'static) {
        if let Some(task) = self.library_refresh.take() {
            task.abort();
        }
        let task = reload_favorites(
            self.client.clone(),
            &self.spinner,
            &self.waiting_label,
            &self.albums_page,
            &self.artists_page,
            &self.playlists_page,
            &self.favorite_tracks_page,
            &self.queue_page,
            &self.search_page,
            &self.discover_page,
            on_track_favorites,
        );
        self.library_refresh.replace(Some(task));
    }

    pub fn tracklist_updated(&self, tracklist: &Tracklist) {
        self.favorite_tracks_page
            .set_current_track(tracklist.currently_playing());
        self.queue_page.load(tracklist);
    }
}

fn is_library_view(name: &str) -> bool {
    matches!(name, "albums" | "artists" | "playlists" | "tracks")
}

fn is_search(page: &adw::NavigationPage) -> bool {
    page.tag().as_deref() == Some("search")
}

fn previous_filter_view(
    navigation: &adw::NavigationView,
    mut page: adw::NavigationPage,
) -> Option<adw::NavigationPage> {
    while is_search(&page) {
        page = navigation.previous_page(&page)?;
    }
    Some(page)
}

fn can_filter_view(
    page: &adw::NavigationPage,
    root: &adw::NavigationPage,
    library_filter: Option<&gtk4::SearchEntry>,
) -> bool {
    (page == root && library_filter.is_some_and(WidgetExt::is_visible))
        || page.has_css_class("playlist-detail")
}

fn reload_favorites(
    client: Arc<StreamClient>,
    spinner: &gtk4::Spinner,
    waiting_label: &gtk4::Label,
    albums_page: &Rc<RefCell<AlbumsPage>>,
    artists_page: &Rc<RefCell<ArtistsPage>>,
    playlists_page: &Rc<RefCell<PlaylistsPage>>,
    favorite_tracks_page: &FavoriteTracksPage,
    queue_page: &Rc<QueuePage>,
    search_page: &Rc<SearchPage>,
    discover: &Rc<DiscoverPage>,
    on_track_favorites: impl FnOnce(&HashSet<u32>) + 'static,
) -> glib::JoinHandle<()> {
    let search_page = search_page.clone();
    let discover = Rc::downgrade(discover);
    let account = client.account_id().ok().flatten();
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
        let result = client.favorites().await;
        spinner.set_visible(false);
        spinner.stop();
        if client.account_id().ok().flatten() != account {
            return;
        }
        let Ok(favorites) = result else {
            if let Some(discover) = discover.upgrade() {
                discover.library_failed();
            }
            tracing::warn!("Could not refresh the Qobuz library");
            return;
        };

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

        if let Some(discover) = discover.upgrade() {
            discover.update_library(&favorites.albums, &favorites.artists, &owned_playlists);
        }
        albums_page
            .borrow()
            .load_library(favorites.albums, &favorites.tracks);
        artists_page.borrow_mut().load(favorites.artists);
        favorite_tracks_page.load(favorites.tracks, &owned_playlists);

        playlists_page.borrow_mut().load(favorite_playlists);

        on_track_favorites(&favorite_tracks);
        search_page.update_track_actions(favorite_tracks.clone(), owned_playlists.clone());
        queue_page.favorite_tracks_changed(favorite_tracks);
        queue_page.owned_playlists_changed(&owned_playlists);
    })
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
