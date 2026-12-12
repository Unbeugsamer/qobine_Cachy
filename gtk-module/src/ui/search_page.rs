use std::{
    cell::{Cell, RefCell},
    collections::{HashMap, HashSet},
    rc::Rc,
    sync::Arc,
    time::Duration,
};

use controls_module::{
    controls::Controls,
    models::{PlaylistSimple, SearchResults},
};
use gtk4::{self as gtk, gio, glib, prelude::*};
use libadwaita as adw;
use player_module::client::StreamClient;

use crate::UiEventSender;
use crate::ui::{
    album_detail_page::AlbumHeaderInfo, album_scroller, artist_detail_page::ArtistHeaderInfo,
    artist_scroller, build_playlist_tile, build_track_row,
    playlist_detail_page::PlaylistHeaderInfo, playlist_scroller, section,
};

mod library;

pub(super) fn search_button() -> gtk::Button {
    let button = gtk::Button::builder()
        .icon_name("edit-find-symbolic")
        .tooltip_text("Search the Qobuz catalog or My Music (Ctrl+K)")
        .action_name("win.catalog-search")
        .build();
    button.update_property(&[gtk::accessible::Property::Label("Search")]);
    button
}

pub(super) fn launcher() -> (adw::Clamp, gtk::SearchEntry) {
    let entry = gtk::SearchEntry::builder()
        .placeholder_text("Search Qobuz…")
        .width_chars(6)
        .max_width_chars(40)
        .hexpand(true)
        .build();
    entry.update_property(&[gtk::accessible::Property::Label("Search Qobuz")]);
    entry.connect_changed(|entry| {
        let query = entry.text();
        if !query.trim().is_empty()
            && entry
                .activate_action("win.query-catalog-search", Some(&query.to_variant()))
                .is_ok()
        {
            entry.set_text("");
        }
    });
    entry.connect_activate(|entry| {
        let _ = entry.activate_action("win.catalog-search", None);
    });
    let clamp = adw::Clamp::builder()
        .maximum_size(480)
        .tightening_threshold(360)
        .hexpand(true)
        .child(&entry)
        .build();
    (clamp, entry)
}

pub(super) fn detail_headerbar(kind: &'static str, loaded_title: &gtk::Label) -> adw::HeaderBar {
    let (search, _) = launcher();
    search.set_maximum_size(360);
    search.set_tightening_threshold(245);
    let heading = super::header::heading(kind);
    loaded_title.connect_label_notify(glib::clone!(
        #[weak]
        heading,
        move |title| {
            let title = title.label();
            heading.set_label(if title.is_empty() {
                kind
            } else {
                title.as_str()
            });
        }
    ));
    search.set_visible(false);
    let button = search_button();
    let header = adw::HeaderBar::builder()
        .title_widget(&search)
        .css_classes(["design-toolbar"])
        .build();
    header.pack_end(&button);
    super::header::pack_context(&header, &heading);
    super::frosted::observe_window(&header, move |window| {
        let floating = window.has_css_class("frosted-style");
        search.set_visible(floating);
        button.set_visible(!floating);
    });
    header
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Category {
    All,
    Tracks,
    Albums,
    Artists,
    Playlists,
}

impl Category {
    const OPTIONS: [(Self, &'static str); 5] = [
        (Self::All, "All"),
        (Self::Tracks, "Tracks"),
        (Self::Albums, "Albums"),
        (Self::Artists, "Artists"),
        (Self::Playlists, "Playlists"),
    ];

    fn includes(self, category: Self) -> bool {
        self == Self::All || self == category
    }
}

#[derive(Default)]
struct SearchRevision {
    query: String,
    revision: u64,
}

impl SearchRevision {
    fn submit(&mut self, text: &str, retry: bool) -> Option<(u64, String)> {
        let query = text.trim();
        if !retry && query == self.query {
            return None;
        }
        query.clone_into(&mut self.query);
        self.revision = self.revision.wrapping_add(1);
        Some((self.revision, self.query.clone()))
    }
}

#[derive(Default, PartialEq, Eq)]
struct TrackActions {
    favorites: HashSet<u32>,
    playlists: Vec<PlaylistSimple>,
}

struct AbortOnDrop(tokio::task::AbortHandle);

impl Drop for AbortOnDrop {
    fn drop(&mut self) {
        self.0.abort();
    }
}

struct RefreshTask {
    ui: glib::JoinHandle<()>,
    worker: tokio::task::AbortHandle,
}

struct LibraryState {
    signed_in: Cell<bool>,
    snapshot: RefCell<Option<Arc<library::Snapshot>>>,
    changes: RefCell<library::Changes>,
    full_refresh: Cell<bool>,
    refresh_task: RefCell<Option<RefreshTask>>,
    feedback: gtk::Label,
    refresh: gtk::Button,
    previous: gtk::Button,
    next: gtk::Button,
    page: Cell<usize>,
    locations: RefCell<HashMap<u32, library::Locations>>,
}

impl LibraryState {
    fn new() -> Self {
        Self {
            signed_in: Cell::new(false),
            snapshot: RefCell::default(),
            changes: RefCell::default(),
            full_refresh: Cell::new(false),
            refresh_task: RefCell::default(),
            feedback: gtk::Label::builder()
                .label("Sign in to search your library.")
                .wrap(true)
                .xalign(0.0)
                .build(),
            refresh: gtk::Button::with_label("Refresh library"),
            previous: gtk::Button::with_label("Previous results"),
            next: gtk::Button::with_label("More results"),
            page: Cell::new(0),
            locations: RefCell::default(),
        }
    }

    fn abort(&self) {
        if let Some(task) = self.refresh_task.take() {
            task.worker.abort();
            task.ui.abort();
        }
    }
}

pub struct SearchPage {
    library: Option<LibraryState>,
    root: gtk::Box,
    entry: gtk::SearchEntry,
    search_tools: gtk::Box,
    scope: adw::WrapBox,
    description: gtk::Label,
    categories: adw::WrapBox,
    category: Cell<Category>,
    #[cfg(test)]
    category_buttons: [gtk::ToggleButton; 5],
    content: gtk::Box,
    spinner: gtk::Spinner,
    status: gtk::Label,
    retry: gtk::Button,
    client: Arc<StreamClient>,
    controls: Controls,
    ui_event_sender: UiEventSender,
    on_open_album: Rc<dyn Fn(AlbumHeaderInfo)>,
    on_open_artist: Rc<dyn Fn(ArtistHeaderInfo)>,
    on_open_playlist: Rc<dyn Fn(PlaylistHeaderInfo)>,
    result: RefCell<Option<SearchResults>>,
    actions: RefCell<TrackActions>,
    revision: RefCell<SearchRevision>,
    pending: RefCell<Option<glib::JoinHandle<()>>>,
}

impl SearchPage {
    pub fn new(
        client: Arc<StreamClient>,
        controls: &Controls,
        ui_event_sender: &UiEventSender,
        on_open_album: &Rc<dyn Fn(AlbumHeaderInfo)>,
        on_open_artist: &Rc<dyn Fn(ArtistHeaderInfo)>,
        on_open_playlist: &Rc<dyn Fn(PlaylistHeaderInfo)>,
    ) -> Rc<Self> {
        Self::new_scope(
            client,
            controls,
            ui_event_sender,
            on_open_album,
            on_open_artist,
            on_open_playlist,
            false,
        )
    }

    pub(super) fn new_scope(
        client: Arc<StreamClient>,
        controls: &Controls,
        ui_event_sender: &UiEventSender,
        on_open_album: &Rc<dyn Fn(AlbumHeaderInfo)>,
        on_open_artist: &Rc<dyn Fn(ArtistHeaderInfo)>,
        on_open_playlist: &Rc<dyn Fn(PlaylistHeaderInfo)>,
        personal: bool,
    ) -> Rc<Self> {
        let title = if personal {
            "Search My Music"
        } else {
            "Search Qobuz"
        };
        let library = personal.then(LibraryState::new);
        let entry = gtk::SearchEntry::builder()
            .placeholder_text(title)
            .hexpand(true)
            .build();
        entry.update_property(&[gtk::accessible::Property::Label(title)]);
        let scope = adw::WrapBox::builder()
            .child_spacing(6)
            .line_spacing(4)
            .build();
        scope
            .upcast_ref::<gtk::Widget>()
            .update_property(&[gtk::accessible::Property::Label("Search scope")]);
        for (is_library, label, action) in [
            (false, "Qobuz catalog", "win.catalog-search"),
            (true, "My Music", "win.library-search"),
        ] {
            let button = gtk::Button::builder()
                .label(label)
                .action_name(action)
                .css_classes(["search-choice"])
                .build();
            let selected = personal == is_library;
            if selected {
                button.add_css_class("suggested-action");
            }
            button.update_state(&[gtk::accessible::State::Pressed(if selected {
                gtk::AccessibleTristate::True
            } else {
                gtk::AccessibleTristate::False
            })]);
            scope.append(&button);
        }
        let description = gtk::Label::builder()
            .label(if personal {
                "Search your saved tracks, albums, artists and playlists."
            } else {
                "Search the entire Qobuz music catalog."
            })
            .wrap(true)
            .xalign(0.0)
            .css_classes(["dim-label"])
            .build();

        let categories = adw::WrapBox::builder()
            .child_spacing(4)
            .line_spacing(4)
            .build();
        categories
            .upcast_ref::<gtk::Widget>()
            .update_property(&[gtk::accessible::Property::Label("Result categories")]);
        let category_buttons = Category::OPTIONS.map(|(_, label)| {
            let button = gtk::ToggleButton::with_label(label);
            button.add_css_class("search-choice");
            categories.append(&button);
            button
        });
        if let Some((first, rest)) = category_buttons.split_first() {
            first.set_active(true);
            for button in rest {
                button.set_group(Some(first));
            }
        }

        let spinner = gtk::Spinner::new();
        spinner.set_visible(false);
        let status = gtk::Label::builder()
            .label("Enter a title, album, artist or playlist.")
            .wrap(true)
            .xalign(0.0)
            .build();
        let retry = gtk::Button::builder()
            .label("Try again")
            .visible(false)
            .build();
        let feedback = gtk::Box::new(gtk::Orientation::Horizontal, 8);
        feedback.append(&spinner);
        feedback.append(&status);
        feedback.append(&retry);
        status
            .bind_property("visible", &feedback, "visible")
            .sync_create()
            .build();

        let content = gtk::Box::new(gtk::Orientation::Vertical, 8);
        content.update_property(&[gtk::accessible::Property::Label(if personal {
            "My Music results"
        } else {
            "Qobuz catalog results"
        })]);
        let body = gtk::Box::builder()
            .orientation(gtk::Orientation::Vertical)
            .spacing(6)
            .margin_top(8)
            .margin_bottom(10)
            .margin_start(12)
            .margin_end(12)
            .build();
        let search_tools = gtk::Box::builder()
            .orientation(gtk::Orientation::Vertical)
            .spacing(6)
            .css_classes(["design-page-tools", "design-control-group", "search-tools"])
            .build();
        search_tools.append(&scope);
        search_tools.append(&description);
        search_tools.append(&categories);
        if let Some(state) = &library {
            state.refresh.set_sensitive(false);
            state.previous.set_visible(false);
            state.next.set_visible(false);
            let library_actions = adw::WrapBox::builder()
                .child_spacing(6)
                .line_spacing(4)
                .build();
            library_actions.append(&state.feedback);
            library_actions.append(&state.refresh);
            library_actions.append(&state.previous);
            library_actions.append(&state.next);
            search_tools.append(&library_actions);
        }
        body.append(&search_tools);
        body.append(&feedback);
        body.append(&content);
        let scroll = gtk::ScrolledWindow::builder()
            .css_classes(["glass-scroll"])
            .hscrollbar_policy(gtk::PolicyType::Never)
            .vexpand(true)
            .child(&body)
            .build();
        let root = gtk::Box::new(gtk::Orientation::Vertical, 0);
        root.append(&scroll);

        let page = Rc::new(Self {
            library,
            root,
            entry,
            search_tools,
            scope,
            description,
            categories,
            category: Cell::new(Category::All),
            #[cfg(test)]
            category_buttons: category_buttons.clone(),
            content,
            spinner,
            status,
            retry,
            client,
            controls: controls.clone(),
            ui_event_sender: ui_event_sender.clone(),
            on_open_album: on_open_album.clone(),
            on_open_artist: on_open_artist.clone(),
            on_open_playlist: on_open_playlist.clone(),
            result: RefCell::default(),
            actions: RefCell::default(),
            revision: RefCell::default(),
            pending: RefCell::default(),
        });
        page.entry.connect_changed({
            let page = Rc::downgrade(&page);
            move |_| {
                if let Some(page) = page.upgrade() {
                    if let Some(state) = &page.library {
                        state.page.set(0);
                    }
                    page.request(false);
                }
            }
        });
        page.retry.connect_clicked({
            let page = Rc::downgrade(&page);
            move |_| {
                if let Some(page) = page.upgrade() {
                    page.request(true);
                }
            }
        });
        for ((category, _), button) in Category::OPTIONS.into_iter().zip(category_buttons) {
            button.connect_toggled({
                let page = Rc::downgrade(&page);
                move |button| {
                    if button.is_active()
                        && let Some(page) = page.upgrade()
                        && page.category.replace(category) != category
                    {
                        if let Some(state) = &page.library {
                            state.page.set(0);
                            page.request(true);
                        } else {
                            page.render();
                        }
                    }
                }
            });
        }
        if let Some(state) = &page.library {
            state.refresh.connect_clicked({
                let page = Rc::downgrade(&page);
                move |_| {
                    if let Some(page) = page.upgrade() {
                        page.refresh_library(true);
                    }
                }
            });
            for (button, forward) in [(&state.previous, false), (&state.next, true)] {
                let page = Rc::downgrade(&page);
                button.connect_clicked(move |_| {
                    if let Some(page) = page.upgrade()
                        && let Some(state) = &page.library
                    {
                        let current = state.page.get();
                        state.page.set(if forward {
                            current.saturating_add(1)
                        } else {
                            current.saturating_sub(1)
                        });
                        page.request(true);
                    }
                });
            }
        }
        page
    }

    pub const fn widget(&self) -> &gtk::Box {
        &self.root
    }

    pub(super) fn toolbar(&self) -> adw::ToolbarView {
        let close = gtk::Button::builder()
            .icon_name("window-close-symbolic")
            .tooltip_text("Close search (Esc)")
            .action_name("win.close-catalog-search")
            .build();
        close.update_property(&[gtk::accessible::Property::Label("Close search")]);
        let search = adw::Clamp::builder()
            .maximum_size(360)
            .tightening_threshold(245)
            .child(&self.entry)
            .build();
        let header = adw::HeaderBar::builder()
            .show_back_button(false)
            .title_widget(&search)
            .css_classes(["design-toolbar"])
            .build();
        header.pack_start(&close);
        let heading = super::header::heading(if self.library.is_some() {
            "My Music"
        } else {
            "Search"
        });
        super::header::pack_context(&header, &heading);
        let surface = super::header::surface(&header);
        let choices = adw::WrapBox::builder()
            .child_spacing(12)
            .line_spacing(4)
            .margin_start(12)
            .margin_end(12)
            .margin_bottom(8)
            .css_classes(["design-header-tools"])
            .visible(false)
            .build();
        surface.append(&choices);
        super::frosted::observe_window(
            &surface,
            glib::clone!(
                #[weak(rename_to = tools)]
                self.search_tools,
                #[weak(rename_to = scope)]
                self.scope,
                #[weak(rename_to = categories)]
                self.categories,
                #[weak(rename_to = description)]
                self.description,
                #[weak]
                choices,
                move |window| {
                    let floating = window.has_css_class("frosted-style");
                    // Reparent only on a profile transition. The two WrapBoxes adapt in place.
                    if floating && !choices.is_visible() {
                        tools.remove(&scope);
                        tools.remove(&categories);
                        choices.append(&scope);
                        choices.append(&categories);
                    } else if !floating && choices.is_visible() {
                        choices.remove(&scope);
                        choices.remove(&categories);
                        tools.prepend(&scope);
                        tools.insert_child_after(&categories, Some(&description));
                    }
                    choices.set_visible(floating);
                    search.set_maximum_size(if floating { 360 } else { i32::MAX });
                    search.set_tightening_threshold(if floating { 245 } else { i32::MAX });
                }
            ),
        );
        let toolbar = adw::ToolbarView::new();
        toolbar.add_top_bar(&surface);
        toolbar.set_content(Some(self.widget()));
        super::frosted::underlay_toolbar(&toolbar, self.widget(), true);
        let keys = gtk::EventControllerKey::new();
        keys.connect_key_pressed(|controller, key, _, _| {
            if key == gtk::gdk::Key::Escape
                && let Some(widget) = controller.widget()
                && widget
                    .activate_action("win.close-catalog-search", None)
                    .is_ok()
            {
                return glib::Propagation::Stop;
            }
            glib::Propagation::Proceed
        });
        toolbar.add_controller(keys);
        self.entry.connect_stop_search(|entry| {
            let _ = entry.activate_action("win.close-catalog-search", None);
        });
        toolbar
    }

    #[cfg(test)]
    pub(super) fn fixture_results(&self, results: SearchResults) {
        if let Some(task) = self.pending.take() {
            task.abort();
        }
        self.spinner.stop();
        self.spinner.set_visible(false);
        if let Some(state) = &self.library {
            state.feedback.set_label("Library up to date");
            state.refresh.set_sensitive(true);
        }
        self.result.replace(Some(results));
        self.render();
    }

    #[cfg(test)]
    pub(super) const fn search_entry(&self) -> &gtk::SearchEntry {
        &self.entry
    }

    pub(super) fn query(&self) -> glib::GString {
        self.entry.text()
    }

    pub(super) fn set_query(&self, query: &str) {
        if self.entry.text() != query {
            self.entry.set_text(query);
        }
    }

    pub(super) fn clear_query(&self) {
        self.entry.set_text("");
        if let Some(state) = &self.library
            && state.refresh_task.borrow().is_some()
        {
            state.abort();
            state.feedback.set_label("Library refresh paused.");
        }
    }

    pub fn focus(self: &Rc<Self>) {
        self.entry.grab_focus();
        self.entry.set_position(-1);
        if let Some(state) = &self.library
            && state.signed_in.get()
            && state.refresh_task.borrow().is_none()
        {
            let force = state
                .snapshot
                .borrow()
                .as_ref()
                .is_some_and(|snapshot| snapshot.expired());
            let changes = state.changes.borrow();
            let dirty = changes.membership || !changes.playlists.is_empty();
            if force || state.snapshot.borrow().is_none() || dirty || state.full_refresh.get() {
                self.refresh_library(force);
            }
        }
    }

    pub(super) fn reset_library(self: &Rc<Self>, signed_in: bool) {
        let Some(state) = &self.library else { return };
        state.abort();
        state.signed_in.set(signed_in);
        state.snapshot.take();
        state.locations.take();
        state.changes.take();
        state.full_refresh.set(false);
        state.page.set(0);
        self.actions.take();
        self.clear_query();
        self.result.take();
        self.clear_results();
        state.refresh.set_sensitive(signed_in);
        state.feedback.set_label(if signed_in {
            "Open My Music to load your library."
        } else {
            "Sign in to search your library."
        });
        if signed_in && self.root.is_mapped() {
            self.refresh_library(false);
        }
    }

    pub(super) fn library_changed(self: &Rc<Self>, playlist: Option<u32>) {
        let Some(state) = &self.library else { return };
        if let Some(id) = playlist {
            state.changes.borrow_mut().playlists.insert(id);
        } else {
            state.changes.borrow_mut().membership = true;
        }
        if self.root.is_mapped() {
            self.refresh_library(false);
        } else {
            state.abort();
            state.feedback.set_label(
                "Your library has changed. Results are being kept until the next refresh.",
            );
        }
    }

    fn refresh_library(self: &Rc<Self>, all: bool) {
        let Some(state) = &self.library else { return };
        if !state.signed_in.get() {
            return;
        }
        state.abort();
        state.full_refresh.set(state.full_refresh.get() || all);
        let all = state.full_refresh.get();
        let previous = state.snapshot.borrow().clone();
        state.feedback.set_label(if previous.is_some() {
            "Refreshing library. Showing results from the previous load."
        } else {
            "Loading library…"
        });
        let changes = state.changes.borrow().clone();
        let client = self.client.clone();
        let page = Rc::downgrade(self);
        let work = tokio::spawn(async move {
            tokio::time::sleep(Duration::from_millis(200)).await;
            library::refresh(client, previous, all, changes).await
        });
        let worker = work.abort_handle();
        let task = glib::MainContext::default().spawn_local(async move {
            let result = work.await;
            let Some(page) = page.upgrade() else { return };
            let Some(state) = &page.library else { return };
            state.refresh_task.take();
            if let Ok(Ok(snapshot)) = result {
                let (favorites, playlists) = snapshot.actions();
                page.actions.replace(TrackActions {
                    favorites,
                    playlists,
                });
                state.feedback.set_label(if snapshot.complete {
                    "Library up to date. All verified items are searchable."
                } else {
                    "Library results may be incomplete. Some items could not be verified."
                });
                state.snapshot.replace(Some(Arc::new(snapshot)));
                state.full_refresh.set(false);
                state.changes.take();
                state.page.set(0);
                page.request(true);
            } else {
                state
                    .feedback
                    .set_label(if state.snapshot.borrow().is_some() {
                        "Library refresh failed. Showing older results."
                    } else {
                        "Could not load your library. Try Refresh library."
                    });
            }
        });
        state
            .refresh_task
            .replace(Some(RefreshTask { ui: task, worker }));
    }

    pub fn update_track_actions(&self, favorites: HashSet<u32>, playlists: Vec<PlaylistSimple>) {
        let actions = TrackActions {
            favorites,
            playlists,
        };
        if *self.actions.borrow() != actions {
            self.actions.replace(actions);
            if self.category.get().includes(Category::Tracks) {
                self.render();
            }
        }
    }

    fn request(self: &Rc<Self>, retry: bool) {
        let Some((revision, query)) = self.revision.borrow_mut().submit(&self.entry.text(), retry)
        else {
            return;
        };
        if let Some(task) = self.pending.borrow_mut().take() {
            task.abort();
        }
        if self.library.is_some() {
            self.request_library(revision, &query);
            return;
        }
        self.result.replace(None);
        self.clear_results();
        self.retry.set_visible(false);
        self.status.set_visible(true);

        if query.is_empty() {
            self.spinner.stop();
            self.spinner.set_visible(false);
            self.status
                .set_label("Enter a title, album, artist or playlist.");
            return;
        }
        self.spinner.start();
        self.spinner.set_visible(true);
        self.status.set_label("Searching…");

        let weak_page = Rc::downgrade(self);
        let client = self.client.clone();
        let task = glib::MainContext::default().spawn_local(async move {
            if !retry {
                glib::timeout_future(Duration::from_millis(350)).await;
            }
            let result = tokio::time::timeout(Duration::from_secs(15), client.search(query)).await;
            let Some(page) = weak_page.upgrade() else {
                return;
            };
            if page.revision.borrow().revision != revision {
                return;
            }
            page.spinner.stop();
            page.spinner.set_visible(false);
            if let Ok(Ok(result)) = result {
                page.result.replace(Some(result));
                page.render();
            } else {
                page.status
                    .set_label("Search failed. Check your connection and try again.");
                page.retry.set_visible(true);
            }
        });
        self.pending.replace(Some(task));
    }

    fn request_library(self: &Rc<Self>, revision: u64, query: &str) {
        let Some(state) = &self.library else { return };
        self.result.take();
        state.locations.take();
        self.clear_results();
        self.retry.set_visible(false);
        self.status.set_visible(true);
        self.status
            .set_label("Enter a title, album, artist or playlist.");
        state.previous.set_visible(false);
        state.next.set_visible(false);
        let snapshot = state.snapshot.borrow().clone();
        let Some(snapshot) = snapshot.filter(|_| !query.is_empty()) else {
            return;
        };
        let query: String = query.chars().take(256).collect();
        let category = self.category.get();
        let index = state.page.get();
        let page = Rc::downgrade(self);
        let task = glib::MainContext::default().spawn_local(async move {
            glib::timeout_future(Duration::from_millis(100)).await;
            let work =
                tokio::task::spawn_blocking(move || snapshot.search(&query, category, index));
            let _cancel = AbortOnDrop(work.abort_handle());
            let Ok((result, locations, more)) = work.await else {
                return;
            };
            let Some(page) = page.upgrade() else { return };
            let Some(state) = &page.library else { return };
            if page.revision.borrow().revision != revision {
                return;
            }
            page.result.replace(Some(result));
            state.locations.replace(locations);
            state.previous.set_visible(index != 0);
            state.next.set_visible(more);
            page.render();
        });
        self.pending.replace(Some(task));
    }

    fn clear_results(&self) {
        while let Some(widget) = self.content.first_child() {
            self.content.remove(&widget);
        }
    }

    fn render(&self) {
        let results = self.result.borrow();
        let Some(results) = results.as_ref() else {
            return;
        };
        self.clear_results();
        let category = self.category.get();
        if category.includes(Category::Tracks) && !results.tracks.is_empty() {
            self.content
                .append(&section("Tracks", self.track_rows(results).upcast_ref()));
        }
        if category.includes(Category::Albums) && !results.albums.is_empty() {
            let albums = results
                .albums
                .iter()
                .cloned()
                .map(Into::into)
                .collect::<Vec<_>>();
            self.content.append(&section(
                "Albums",
                &album_scroller(&albums, &self.on_open_album),
            ));
        }
        if category.includes(Category::Artists) && !results.artists.is_empty() {
            self.content.append(&section(
                "Artists",
                &artist_scroller(&results.artists, &self.on_open_artist),
            ));
        }
        if category.includes(Category::Playlists) && !results.playlists.is_empty() {
            let playlists = results
                .playlists
                .iter()
                .cloned()
                .map(Into::into)
                .collect::<Vec<_>>();
            self.content.append(&section(
                "Playlists",
                &playlist_scroller(&playlists, &self.on_open_playlist, build_playlist_tile),
            ));
        }
        let empty = self.content.first_child().is_none();
        let label = if self.library.as_ref().is_some_and(|state| {
            state
                .snapshot
                .borrow()
                .as_ref()
                .is_some_and(|snapshot| !snapshot.complete)
                || state.refresh_task.borrow().is_some()
                || state.full_refresh.get()
        }) {
            "No matches in the data available so far."
        } else {
            "No results in this category."
        };
        self.status.set_label(label);
        self.status.set_visible(empty);
    }

    fn track_rows(&self, results: &SearchResults) -> gtk::ListBox {
        let list = gtk::ListBox::builder()
            .selection_mode(gtk::SelectionMode::None)
            .activate_on_single_click(true)
            .css_classes(["boxed-list"])
            .build();
        let actions = self.actions.borrow();
        let locations = self.library.as_ref().map(|state| state.locations.borrow());
        let playlists = super::playlist_submenu(&actions.playlists);
        for track in &results.tracks {
            let row = build_track_row(
                track,
                true,
                true,
                true,
                self.controls.clone(),
                self.client.clone(),
                self.ui_event_sender.clone(),
                &actions.favorites,
                &playlists,
            );
            if let Some(locations) = locations
                .as_ref()
                .and_then(|locations| locations.get(&track.id))
            {
                self.add_locations(&row, track, locations);
            }
            row.set_activatable(track.available);
            list.append(&row);
        }
        list.connect_row_activated({
            let tracks = results.tracks.clone();
            let controls = self.controls.clone();
            move |_, row| {
                if let Ok(index) = usize::try_from(row.index())
                    && let Some(track) = tracks.get(index).filter(|track| track.available)
                {
                    controls.play_tracks(std::slice::from_ref(track), false, 0);
                }
            }
        });
        list
    }
    fn add_locations(
        &self,
        row: &gtk::ListBoxRow,
        track: &controls_module::models::Track,
        locations: &library::Locations,
    ) {
        let Some(content) = row.child().and_downcast::<gtk::Box>() else {
            return;
        };
        let text = [
            Some(track.title.as_str()),
            track.artist_name.as_deref(),
            track.album_title.as_deref(),
        ]
        .into_iter()
        .flatten()
        .collect::<Vec<_>>()
        .join("\n");
        row.set_tooltip_text(Some(&text));
        if locations.favorite {
            let star = gtk::Image::from_icon_name("starred-symbolic");
            star.set_tooltip_text(Some("Favorite track"));
            star.update_property(&[gtk::accessible::Property::Label("Favorite track")]);
            content.append(&star);
        }
        let menu = gio::Menu::new();
        let group = gio::SimpleActionGroup::new();
        if let (Some(id), Some(name)) = (&track.album_id, &track.album_title) {
            menu.append(Some(name), Some("location.album"));
            let action = gio::SimpleAction::new("album", None);
            let open = self.on_open_album.clone();
            let id = id.clone();
            action.connect_activate(move |_, _| open(AlbumHeaderInfo { id: id.clone() }));
            group.add_action(&action);
        }
        if let (Some(id), Some(name)) = (track.artist_id, &track.artist_name) {
            menu.append(Some(name), Some("location.artist"));
            let action = gio::SimpleAction::new("artist", None);
            let open = self.on_open_artist.clone();
            action.connect_activate(move |_, _| open(ArtistHeaderInfo { id }));
            group.add_action(&action);
        }
        if menu.n_items() == 0 && locations.playlists.is_empty() {
            return;
        }
        let button = gtk::MenuButton::builder()
            .icon_name("folder-open-symbolic")
            .tooltip_text("Open album, artist or related playlists")
            .css_classes(["flat"])
            .build();
        let action = gio::SimpleAction::new("playlist", Some(glib::VariantTy::UINT32));
        let open = self.on_open_playlist.clone();
        action.connect_activate(move |_, parameter| {
            if let Some(id) = parameter.and_then(glib::Variant::get::<u32>) {
                open(PlaylistHeaderInfo { id });
            }
        });
        group.add_action(&action);
        button.insert_action_group("location", Some(&group));

        let playlists = locations.playlists.clone();
        button.set_create_popup_func(move |button| {
            if !playlists.is_empty() {
                let related = gio::Menu::new();
                for (id, name) in &playlists {
                    let item = gio::MenuItem::new(Some(name), None);
                    item.set_action_and_target_value(
                        Some("location.playlist"),
                        Some(&id.to_variant()),
                    );
                    related.append_item(&item);
                }
                menu.append_submenu(Some("Related playlists"), &related);
            }
            button.set_menu_model(Some(&menu));
        });
        content.append(&button);
    }
}

impl Drop for SearchPage {
    fn drop(&mut self) {
        if let Some(state) = &self.library {
            state.abort();
        }
        if let Some(task) = self.pending.get_mut().take() {
            task.abort();
        }
    }
}

#[cfg(test)]
#[allow(clippy::panic_in_result_fn)]
pub(super) fn check_gtk_results() -> Result<(), Box<dyn std::error::Error>> {
    use controls_module::{controls::ControlCommand, models::Track};
    use player_module::AudioQuality;

    let directory = tempfile::tempdir()?;
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .worker_threads(1)
        .enable_all()
        .build()?;
    let database =
        Arc::new(runtime.block_on(crate::credential_store::fixture_database(directory.path()))?);
    let client = Arc::new(StreamClient::new(None, AudioQuality::Mp3, false, database));
    let controls = Controls::new();
    let mut commands = controls.subscribe();
    let (sender, _receiver) = tokio::sync::mpsc::unbounded_channel();
    let open_album: Rc<dyn Fn(AlbumHeaderInfo)> = Rc::new(|_| {});
    let open_artist: Rc<dyn Fn(ArtistHeaderInfo)> = Rc::new(|_| {});
    let open_playlist: Rc<dyn Fn(PlaylistHeaderInfo)> = Rc::new(|_| {});
    let page = SearchPage::new(
        client.clone(),
        &controls,
        &sender,
        &open_album,
        &open_artist,
        &open_playlist,
    );
    page.result.replace(Some(SearchResults {
        tracks: vec![
            Track {
                id: 123,
                available: true,
                title: "Fixture".into(),
                ..Track::default()
            },
            Track {
                id: 456,
                title: "Unavailable fixture".into(),
                ..Track::default()
            },
        ],
        ..SearchResults::default()
    }));
    page.render();

    let list = page
        .content
        .first_child()
        .and_then(|section| section.last_child())
        .and_downcast::<gtk::ListBox>()
        .ok_or("missing result rows")?;
    let row = list.row_at_index(0).ok_or("missing track result")?;
    list.emit_by_name::<()>("row-activated", &[&row]);
    assert!(
        matches!(commands.try_recv(), Ok(ControlCommand::Tracks { tracks, shuffle: false, index: 0 })
        if tracks.first().is_some_and(|track| track.id == 123))
    );
    assert!(
        list.row_at_index(1)
            .is_some_and(|row| !row.is_activatable())
    );
    page.category_buttons[2].set_active(true);
    assert!(page.content.first_child().is_none() && page.status.is_visible());
    page.category_buttons[1].set_active(true);
    assert!(page.content.first_child().is_some() && !page.status.is_visible());
    let _runtime = runtime.enter();
    let personal = SearchPage::new_scope(
        client,
        &controls,
        &sender,
        &open_album,
        &open_artist,
        &open_playlist,
        true,
    );
    personal.reset_library(true);
    let state = personal.library.as_ref().ok_or("missing library state")?;
    state.snapshot.replace(Some(Arc::new(library::fixture())));
    personal.entry.set_text("Playlist rarity");
    personal.entry.set_text("STRASSE 東京");
    let start = std::time::Instant::now();
    loop {
        while glib::MainContext::default().pending() {
            glib::MainContext::default().iteration(false);
        }
        let count = personal
            .result
            .borrow()
            .as_ref()
            .map(|results| results.tracks.len());
        if count == Some(2) {
            break;
        }
        if start.elapsed() > Duration::from_secs(3) {
            return Err("library query did not settle".into());
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    assert!(!personal.status.is_visible());
    assert!(matches!(
        commands.try_recv(),
        Err(tokio::sync::broadcast::error::TryRecvError::Empty)
    ));
    personal.library_changed(Some(30));
    assert!(state.changes.borrow().playlists.contains(&30));
    assert!(!state.changes.borrow().membership);
    personal.library_changed(None);
    assert!(state.changes.borrow().membership);
    personal.entry.set_text("Album rarity");
    let (release, mut canceled) = tokio::sync::oneshot::channel::<()>();
    let network = tokio::spawn(async move {
        let _release = release;
        std::future::pending::<()>().await;
    });
    let worker = network.abort_handle();
    let ui = glib::MainContext::default().spawn_local(async move {
        let _ = network.await;
    });
    state.refresh_task.replace(Some(RefreshTask { ui, worker }));
    personal.reset_library(false);
    personal.reset_library(true);
    let start = std::time::Instant::now();
    loop {
        while glib::MainContext::default().pending() {
            glib::MainContext::default().iteration(false);
        }
        if canceled.try_recv() == Err(tokio::sync::oneshot::error::TryRecvError::Closed) {
            break;
        }
        if start.elapsed() > Duration::from_secs(3) {
            return Err("old library refresh did not cancel".into());
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    personal.reset_library(false);
    assert!(state.snapshot.borrow().is_none());
    assert!(personal.result.borrow().is_none() && state.locations.borrow().is_empty());
    assert!(personal.content.first_child().is_none());
    assert!(!state.refresh.is_sensitive());
    personal.reset_library(true);
    assert!(state.snapshot.borrow().is_none());
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn repeated_input_is_ignored_and_older_responses_become_stale() {
        let mut revision = SearchRevision::default();
        let first = revision.submit("   first   ", false);
        assert_eq!(
            first.as_ref().map(|(_, query)| query.as_str()),
            Some("first")
        );
        assert_eq!(revision.submit("first", false), None);
        let second = revision.submit("second", false);
        assert_ne!(first, second);
        let retry = revision.submit("second", true);
        assert_ne!(second, retry);
        assert_ne!(retry, revision.submit("", false));
    }

    #[test]
    fn all_and_tracks_include_track_results() {
        assert!(Category::All.includes(Category::Tracks));
        assert!(Category::Tracks.includes(Category::Tracks));
        assert!(!Category::Albums.includes(Category::Tracks));
    }
}
