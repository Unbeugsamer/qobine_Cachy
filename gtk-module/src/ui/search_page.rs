use std::{cell::RefCell, collections::HashSet, rc::Rc, sync::Arc, time::Duration};

use controls_module::{
    controls::Controls,
    models::{PlaylistSimple, SearchResults},
};
use gtk4::{self as gtk, glib, prelude::*};
use libadwaita as adw;
use player_module::client::StreamClient;

use crate::UiEventSender;
use crate::ui::{
    album_detail_page::AlbumHeaderInfo, album_scroller, artist_detail_page::ArtistHeaderInfo,
    artist_scroller, build_track_row, playlist_detail_page::PlaylistHeaderInfo, playlist_scroller,
    section,
};

pub(super) fn catalog_search_button() -> gtk::Button {
    let button = gtk::Button::builder()
        .icon_name("edit-find-symbolic")
        .tooltip_text("Search Qobuz catalog (Ctrl+K)")
        .action_name("win.catalog-search")
        .build();
    button.update_property(&[gtk::accessible::Property::Label("Search Qobuz catalog")]);
    button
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
    const LABELS: [&str; 5] = ["All", "Tracks", "Albums", "Artists", "Playlists"];

    const fn from_index(index: u32) -> Self {
        match index {
            1 => Self::Tracks,
            2 => Self::Albums,
            3 => Self::Artists,
            4 => Self::Playlists,
            _ => Self::All,
        }
    }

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

pub struct SearchPage {
    root: gtk::Box,
    entry: gtk::SearchEntry,
    category: gtk::DropDown,
    previous_view_filter: gtk::Button,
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
        let entry = gtk::SearchEntry::builder()
            .placeholder_text("Search Qobuz")
            .hexpand(true)
            .build();
        let category = gtk::DropDown::from_strings(&Category::LABELS);
        category.set_tooltip_text(Some("Result category"));
        entry.update_property(&[gtk::accessible::Property::Label("Search Qobuz catalog")]);
        let search_controls = adw::WrapBox::builder()
            .child_spacing(8)
            .line_spacing(6)
            .build();
        search_controls.append(&gtk::Label::new(Some("Qobuz catalog")));
        search_controls.append(&category);
        let previous_view_filter = gtk::Button::builder()
            .label("Filter current view")
            .tooltip_text("Return to the previous view and filter it (Ctrl+F)")
            .action_name("win.library-filter")
            .build();
        search_controls.append(&previous_view_filter);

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

        let content = gtk::Box::new(gtk::Orientation::Vertical, 8);
        let scroll = gtk::ScrolledWindow::builder()
            .hscrollbar_policy(gtk::PolicyType::Never)
            .vexpand(true)
            .child(&content)
            .build();
        let root = gtk::Box::builder()
            .orientation(gtk::Orientation::Vertical)
            .spacing(8)
            .margin_top(12)
            .margin_bottom(12)
            .margin_start(12)
            .margin_end(12)
            .build();
        root.append(&search_controls);
        root.append(&feedback);
        root.append(&scroll);

        let page = Rc::new(Self {
            root,
            entry,
            category,
            previous_view_filter,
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
        page.category.connect_selected_notify({
            let page = Rc::downgrade(&page);
            move |_| {
                if let Some(page) = page.upgrade() {
                    page.render();
                }
            }
        });
        page
    }

    pub const fn widget(&self) -> &gtk::Box {
        &self.root
    }

    pub(super) fn navigation_page(self: &Rc<Self>) -> adw::NavigationPage {
        let close = gtk::Button::builder()
            .icon_name("window-close-symbolic")
            .tooltip_text("Close search (Esc)")
            .action_name("win.close-catalog-search")
            .build();
        close.update_property(&[gtk::accessible::Property::Label("Close search")]);
        let header = adw::HeaderBar::builder()
            .show_back_button(false)
            .title_widget(&self.entry)
            .build();
        header.pack_start(&close);
        let toolbar = adw::ToolbarView::new();
        toolbar.add_top_bar(&header);
        toolbar.set_content(Some(self.widget()));
        let page = adw::NavigationPage::builder()
            .title("Qobuz catalog")
            .tag("catalog-search")
            .child(&toolbar)
            .build();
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
        page.add_controller(keys);
        self.entry.connect_stop_search(|entry| {
            let _ = entry.activate_action("win.close-catalog-search", None);
        });
        page
    }

    pub(super) fn show_view_filter(&self, available: bool) {
        self.previous_view_filter.set_visible(available);
    }

    pub(super) fn clear_query(&self) {
        self.entry.set_text("");
    }

    pub fn focus(&self) {
        self.entry.grab_focus();
    }

    pub fn update_track_actions(&self, favorites: HashSet<u32>, playlists: Vec<PlaylistSimple>) {
        let actions = TrackActions {
            favorites,
            playlists,
        };
        if *self.actions.borrow() != actions {
            self.actions.replace(actions);
            if Category::from_index(self.category.selected()).includes(Category::Tracks) {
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
        let category = Category::from_index(self.category.selected());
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
                &playlist_scroller(&playlists, &self.on_open_playlist),
            ));
        }
        let empty = self.content.first_child().is_none();
        self.status.set_label("No results in this category.");
        self.status.set_visible(empty);
    }

    fn track_rows(&self, results: &SearchResults) -> gtk::ListBox {
        let list = gtk::ListBox::builder()
            .selection_mode(gtk::SelectionMode::None)
            .activate_on_single_click(true)
            .css_classes(["boxed-list"])
            .build();
        let actions = self.actions.borrow();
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
                &actions.playlists,
            );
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
}

impl Drop for SearchPage {
    fn drop(&mut self) {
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
    let runtime = tokio::runtime::Builder::new_current_thread()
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
        client,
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
    page.category.set_selected(2);
    assert!(page.content.first_child().is_none() && page.status.is_visible());
    page.category.set_selected(1);
    assert!(page.content.first_child().is_some() && !page.status.is_visible());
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
        assert!(Category::from_index(1).includes(Category::Tracks));
        assert!(!Category::from_index(2).includes(Category::Tracks));
    }
}
