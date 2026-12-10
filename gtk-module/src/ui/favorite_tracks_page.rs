use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::rc::Rc;
use std::sync::Arc;

use adw::prelude::*;
use gtk4 as gtk;
use libadwaita as adw;

use controls_module::controls::Controls;
use controls_module::models::{PlaylistSimple, Track};
use player_module::client::StreamClient;

use crate::UiEventSender;
use crate::ui::build_track_row;
use crate::ui::grid_page::FavoriteSort;

#[derive(Clone)]
pub struct FavoriteTracksPage {
    root: gtk::Box,
    listbox: gtk::ListBox,
    empty_label: gtk::Label,
    controls: Controls,
    client: Arc<StreamClient>,
    play_button: gtk::Button,
    shuffle_button: gtk::Button,
    original_tracks: Rc<RefCell<Vec<Track>>>,
    tracks: Rc<RefCell<Vec<Track>>>,
    track_rows: Rc<RefCell<HashMap<u32, gtk::glib::WeakRef<gtk::ListBoxRow>>>>,
    current: Rc<Cell<Option<u32>>>,
    owned_playlists: Rc<RefCell<Vec<PlaylistSimple>>>,
    query: Rc<RefCell<String>>,
    actions: gtk::Box,
    sort: Rc<RefCell<FavoriteSort>>,
    ui_event_sender: UiEventSender,
}

impl FavoriteTracksPage {
    pub fn new(
        controls: Controls,
        client: Arc<StreamClient>,
        ui_event_sender: UiEventSender,
    ) -> Self {
        let tracks = Rc::new(RefCell::new(Vec::<Track>::new()));
        let query = Rc::new(RefCell::new(String::new()));

        let play_button = gtk::Button::builder()
            .label("Play")
            .sensitive(false)
            .css_classes(vec!["suggested-action".to_string(), "pill".to_string()])
            .build();

        let shuffle_button = gtk::Button::builder()
            .label("Shuffle")
            .sensitive(false)
            .css_classes(vec!["pill".to_string()])
            .build();

        play_button.connect_clicked({
            let controls = controls.clone();
            let tracks = tracks.clone();
            let query = query.clone();

            move |_| {
                controls.play_tracks(
                    &matching_tracks(&tracks.borrow(), &query.borrow()),
                    false,
                    0,
                );
            }
        });

        shuffle_button.connect_clicked({
            let controls = controls.clone();
            let tracks = tracks.clone();
            let query = query.clone();

            move |_| {
                controls.play_tracks(&matching_tracks(&tracks.borrow(), &query.borrow()), true, 0);
            }
        });

        let actions = gtk::Box::builder()
            .orientation(gtk::Orientation::Horizontal)
            .spacing(4)
            .halign(gtk::Align::Start)
            .build();

        actions.append(&play_button);
        actions.append(&shuffle_button);

        let empty_label = gtk::Label::builder()
            .label("No favorite tracks yet")
            .halign(gtk::Align::Center)
            .valign(gtk::Align::Center)
            .vexpand(true)
            .visible(false)
            .css_classes(vec!["dim-label".to_string()])
            .build();

        let listbox = gtk::ListBox::builder()
            .selection_mode(gtk::SelectionMode::Single)
            .css_classes(vec!["boxed-list".to_string()])
            .show_separators(true)
            .activate_on_single_click(true)
            .vexpand(true)
            .valign(gtk::Align::Start)
            .build();

        listbox.connect_row_activated({
            let controls = controls.clone();
            let tracks = tracks.clone();
            let query = query.clone();
            move |_, row| {
                if let Ok(index) = usize::try_from(row.index())
                    && row.is_visible()
                {
                    let tracks = tracks.borrow();
                    let query = query.borrow();
                    let start = tracks
                        .iter()
                        .take(index)
                        .filter(|track| matches_track(track, &query))
                        .count();
                    controls.play_tracks(&matching_tracks(&tracks, &query), false, start);
                }
            }
        });

        let scrolled = gtk::ScrolledWindow::builder()
            .css_classes(["glass-scroll"])
            .hscrollbar_policy(gtk::PolicyType::Never)
            .vscrollbar_policy(gtk::PolicyType::Automatic)
            .vexpand(true)
            .child(&listbox)
            .build();

        let root = gtk::Box::builder()
            .orientation(gtk::Orientation::Vertical)
            .margin_start(12)
            .margin_end(12)
            .margin_bottom(8)
            .vexpand(true)
            .build();

        root.append(&scrolled);
        root.append(&empty_label);

        let original_tracks = Rc::new(RefCell::new(Vec::new()));
        let owned_playlists = Rc::new(RefCell::new(Vec::new()));
        let sort = Rc::new(RefCell::new(FavoriteSort::DateAdded));

        Self {
            root,
            listbox,
            empty_label,
            controls,
            client,
            play_button,
            shuffle_button,
            original_tracks,
            tracks,
            track_rows: Rc::default(),
            current: Rc::default(),
            owned_playlists,
            query,
            actions,
            sort,
            ui_event_sender,
        }
    }

    pub(super) fn actions(&self) -> gtk::Box {
        self.actions.clone()
    }

    pub const fn widget(&self) -> &gtk::Box {
        &self.root
    }

    pub fn load(&self, tracks: Vec<Track>, owned_playlists: &[PlaylistSimple]) {
        *self.original_tracks.borrow_mut() = tracks;
        *self.owned_playlists.borrow_mut() = owned_playlists.to_vec();
        self.rebuild();
    }

    pub fn set_sort(&self, sort: FavoriteSort) {
        if *self.sort.borrow() == sort {
            return;
        }

        *self.sort.borrow_mut() = sort;
        self.rebuild();
    }

    pub fn filter(&self, query: &str) {
        let normalized = query.trim().to_lowercase();
        if *self.query.borrow() == normalized {
            return;
        }
        self.query.replace(normalized);
        self.update_filter();
    }

    pub(super) fn set_current_track(&self, current: Option<u32>) {
        let previous = self.current.replace(current);
        if previous != current {
            let rows = self.track_rows.borrow();
            if let Some(row) = previous
                .and_then(|id| rows.get(&id))
                .and_then(gtk::glib::WeakRef::upgrade)
            {
                row.remove_css_class("current-track");
            }
            if let Some(row) = current
                .and_then(|id| rows.get(&id))
                .and_then(gtk::glib::WeakRef::upgrade)
            {
                row.add_css_class("current-track");
            }
        }
    }

    fn rebuild(&self) {
        self.clear();

        let mut tracks = self.original_tracks.borrow().clone();

        if *self.sort.borrow() == FavoriteSort::Alphabetical {
            tracks.sort_by(|a, b| {
                a.title
                    .to_lowercase()
                    .cmp(&b.title.to_lowercase())
                    .then_with(|| {
                        a.artist_name
                            .as_deref()
                            .unwrap_or_default()
                            .to_lowercase()
                            .cmp(&b.artist_name.as_deref().unwrap_or_default().to_lowercase())
                    })
            });
        }

        let favorite_track_ids = self
            .original_tracks
            .borrow()
            .iter()
            .map(|track| track.id)
            .collect();

        *self.tracks.borrow_mut() = tracks;

        let owned_playlists = self.owned_playlists.borrow();
        let mut rows = self.track_rows.borrow_mut();
        rows.clear();

        for track in self.tracks.borrow().iter() {
            let row = build_track_row(
                track,
                true,
                true,
                false,
                self.controls.clone(),
                self.client.clone(),
                self.ui_event_sender.clone(),
                &favorite_track_ids,
                &owned_playlists,
            );

            if self.current.get() == Some(track.id) {
                row.add_css_class("current-track");
            }
            self.listbox.append(&row);
            rows.insert(track.id, row.downgrade());
        }
        self.update_filter();
    }

    fn update_filter(&self) {
        let query = self.query.borrow();
        let is_empty = !filter_track_rows(&self.listbox, &self.tracks.borrow(), &query);
        self.listbox.set_visible(!is_empty);
        self.empty_label.set_visible(is_empty);
        self.empty_label.set_label(if query.is_empty() {
            "No favorite tracks yet"
        } else {
            "No favorite tracks match this filter"
        });
        self.play_button.set_sensitive(!is_empty);
        self.shuffle_button.set_sensitive(!is_empty);
    }

    fn clear(&self) {
        while let Some(child) = self.listbox.first_child() {
            self.listbox.remove(&child);
        }
    }
}

fn matching_tracks(tracks: &[Track], query: &str) -> Vec<Track> {
    tracks
        .iter()
        .filter(|track| matches_track(track, query))
        .cloned()
        .collect()
}

pub(super) fn filter_track_rows(list: &gtk::ListBox, tracks: &[Track], query: &str) -> bool {
    let mut any = false;
    for (index, track) in tracks.iter().enumerate() {
        if let Some(row) = i32::try_from(index)
            .ok()
            .and_then(|index| list.row_at_index(index))
        {
            let matches = matches_track(track, query);
            row.set_visible(matches);
            any |= matches;
        }
    }
    any
}

fn matches_track(track: &Track, query: &str) -> bool {
    query.is_empty()
        || [
            Some(track.title.as_str()),
            track.artist_name.as_deref(),
            track.album_title.as_deref(),
        ]
        .into_iter()
        .flatten()
        .any(|text| text.to_lowercase().contains(query))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn favorite_track_filter_includes_album_metadata() {
        let track = Track {
            title: "Song".into(),
            artist_name: Some("Artist".into()),
            album_title: Some("Debüt".into()),
            ..Track::default()
        };

        for query in ["", "song", "artist", "debüt"] {
            assert!(matches_track(&track, query));
        }
        assert!(!matches_track(&track, "other"));
    }
}
