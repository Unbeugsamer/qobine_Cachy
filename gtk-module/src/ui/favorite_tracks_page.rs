use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::rc::Rc;
use std::sync::Arc;

use adw::prelude::*;
use gtk::{gio, glib};
use gtk4 as gtk;
use libadwaita as adw;

use controls_module::controls::{ControlCommand, Controls};
use controls_module::models::{PlaylistSimple, Track};
use player_module::client::StreamClient;

use super::{
    grid_page::FavoriteSort,
    track_row::{DetailLinks, TrackRow},
};
use crate::UiEventSender;

struct FavoriteTrack {
    track: Rc<Track>,
    title: String,
    artist: String,
    album: String,
}

impl From<Track> for FavoriteTrack {
    fn from(track: Track) -> Self {
        Self {
            title: track.title.to_lowercase(),
            artist: track
                .artist_name
                .as_deref()
                .unwrap_or_default()
                .to_lowercase(),
            album: track
                .album_title
                .as_deref()
                .unwrap_or_default()
                .to_lowercase(),
            track: Rc::new(track),
        }
    }
}

type LiveRows = Rc<RefCell<HashMap<*mut gtk::ffi::GtkListItem, Rc<TrackRow>>>>;

#[derive(Clone)]
pub struct FavoriteTracksPage {
    root: gtk::Box,
    scroller: gtk::ScrolledWindow,
    empty_label: gtk::Label,
    source: gio::ListStore,
    ordered: gtk::SortListModel,
    sorter: gtk::CustomSorter,
    filter: gtk::CustomFilter,
    query: Rc<RefCell<String>>,
    actions: gtk::Box,
    current: Rc<Cell<Option<u32>>>,
    rows: LiveRows,
    playlists: Rc<RefCell<gio::Menu>>,
}

impl FavoriteTracksPage {
    pub(super) fn new(
        controls: Controls,
        client: Arc<StreamClient>,
        events: UiEventSender,
        links: DetailLinks,
    ) -> Self {
        let source = gio::ListStore::new::<glib::BoxedAnyObject>();
        let query = Rc::new(RefCell::new(String::new()));
        let filter = gtk::CustomFilter::new({
            let query = query.clone();
            move |item| {
                let Some(item) = item.downcast_ref::<glib::BoxedAnyObject>() else {
                    return false;
                };
                let track = item.borrow::<FavoriteTrack>();
                let query = query.borrow();
                query.is_empty()
                    || [&track.title, &track.artist, &track.album]
                        .into_iter()
                        .any(|text| text.contains(query.as_str()))
            }
        });
        let filtered = gtk::FilterListModel::new(Some(source.clone()), Some(filter.clone()));
        let sorter = gtk::CustomSorter::new(|a, b| {
            let (Some(a), Some(b)) = (
                a.downcast_ref::<glib::BoxedAnyObject>(),
                b.downcast_ref::<glib::BoxedAnyObject>(),
            ) else {
                return gtk::Ordering::Equal;
            };
            let a = a.borrow::<FavoriteTrack>();
            let b = b.borrow::<FavoriteTrack>();
            a.title
                .cmp(&b.title)
                .then_with(|| a.artist.cmp(&b.artist))
                .into()
        });
        let ordered = gtk::SortListModel::new(Some(filtered), None::<gtk::Sorter>);

        let play_button = gtk::Button::builder()
            .label("Play")
            .sensitive(false)
            .css_classes(["suggested-action", "pill"])
            .build();
        let shuffle_button = gtk::Button::builder()
            .label("Shuffle")
            .sensitive(false)
            .css_classes(["pill"])
            .build();
        for (button, shuffle) in [(&play_button, false), (&shuffle_button, true)] {
            button.connect_clicked({
                let controls = controls.clone();
                let ordered = ordered.clone();
                move |_| play(&controls, &ordered, shuffle, 0)
            });
        }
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
            .css_classes(["dim-label"])
            .build();
        let selection = gtk::SingleSelection::builder()
            .model(&ordered)
            .autoselect(false)
            .can_unselect(true)
            .build();
        let playlists = Rc::new(RefCell::new(super::playlist_submenu(&[])));
        let rows = LiveRows::default();
        let current = Rc::new(Cell::new(None));
        let factory = make_factory(
            controls.clone(),
            client,
            events,
            playlists.clone(),
            links,
            rows.clone(),
            current.clone(),
        );
        let list = gtk::ListView::builder()
            .model(&selection)
            .factory(&factory)
            .single_click_activate(true)
            .css_classes(["boxed-list", "favorite-track-list"])
            .show_separators(true)
            .vexpand(true)
            .build();
        list.update_property(&[gtk::accessible::Property::Label("Favorite tracks")]);
        list.connect_activate(move |list, position| {
            if let Some(model) = list.model() {
                play(&controls, &model, false, position);
            }
        });

        let scrolled = gtk::ScrolledWindow::builder()
            .css_classes(["glass-scroll"])
            .hscrollbar_policy(gtk::PolicyType::Never)
            .vscrollbar_policy(gtk::PolicyType::Automatic)
            .vexpand(true)
            .visible(false)
            .child(&list)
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

        ordered.connect_items_changed({
            let scrolled = scrolled.downgrade();
            let empty_label = empty_label.downgrade();
            let play = play_button.downgrade();
            let shuffle = shuffle_button.downgrade();
            move |model, _, _, _| {
                let has_tracks = model.n_items() > 0;
                if let Some(scrolled) = scrolled.upgrade() {
                    scrolled.set_visible(has_tracks);
                }
                if let Some(label) = empty_label.upgrade() {
                    label.set_visible(!has_tracks);
                }
                for button in [&play, &shuffle]
                    .into_iter()
                    .filter_map(glib::WeakRef::upgrade)
                {
                    button.set_sensitive(has_tracks);
                }
            }
        });

        Self {
            root,
            scroller: scrolled,
            empty_label,
            source,
            ordered,
            sorter,
            filter,
            query,
            actions,
            current,
            rows,
            playlists,
        }
    }

    pub(super) fn actions(&self) -> gtk::Box {
        self.actions.clone()
    }

    pub const fn widget(&self) -> &gtk::Box {
        &self.root
    }

    pub(super) const fn scroller(&self) -> &gtk::ScrolledWindow {
        &self.scroller
    }

    pub fn load(&self, tracks: Vec<Track>, owned_playlists: &[PlaylistSimple]) {
        self.playlists
            .replace(super::playlist_submenu(owned_playlists));
        let tracks: Vec<_> = tracks
            .into_iter()
            .map(|track| glib::BoxedAnyObject::new(FavoriteTrack::from(track)))
            .collect();
        self.source.splice(0, self.source.n_items(), &tracks);
    }

    pub fn set_sort(&self, sort: FavoriteSort) {
        let sorter = (sort == FavoriteSort::Alphabetical).then_some(&self.sorter);
        self.ordered.set_sorter(sorter);
    }

    pub fn filter(&self, query: &str) {
        let normalized = query.trim().to_lowercase();
        if *self.query.borrow() == normalized {
            return;
        }
        let label = if normalized.is_empty() {
            "No favorite tracks yet"
        } else {
            "No favorite tracks match this filter"
        };
        self.empty_label.set_label(label);
        self.query.replace(normalized);
        self.filter.changed(gtk::FilterChange::Different);
    }

    pub(super) fn set_current_track(&self, current: Option<u32>) {
        if self.current.replace(current) != current {
            for row in self.rows.borrow().values() {
                row.set_current(current);
            }
        }
    }
}

fn play(controls: &Controls, model: &impl IsA<gio::ListModel>, shuffle: bool, position: u32) {
    let count = model.n_items();
    if position < count
        && let Ok(index) = usize::try_from(position)
        && let Some(tracks) = (0..count)
            .map(|index| {
                let item = model.item(index).and_downcast::<glib::BoxedAnyObject>()?;
                Some((*item.borrow::<FavoriteTrack>().track).clone())
            })
            .collect()
    {
        controls.send(ControlCommand::Tracks {
            tracks,
            shuffle,
            index,
        });
    }
}

fn make_factory(
    controls: Controls,
    client: Arc<StreamClient>,
    events: UiEventSender,
    playlists: Rc<RefCell<gio::Menu>>,
    links: DetailLinks,
    rows: LiveRows,
    current: Rc<Cell<Option<u32>>>,
) -> gtk::SignalListItemFactory {
    let factory = gtk::SignalListItemFactory::new();
    factory.connect_setup({
        let rows = rows.clone();
        move |_, object| {
            let Some(item) = object.downcast_ref::<gtk::ListItem>() else {
                return;
            };
            let row = Rc::new(TrackRow::new(
                true,
                true,
                false,
                controls.clone(),
                client.clone(),
                events.clone(),
                playlists.clone(),
                Some(links.clone()),
            ));
            row.widget().add_css_class("media-track-row");
            item.set_child(Some(row.widget()));
            rows.borrow_mut().insert(item.as_ptr(), row);
        }
    });
    factory.connect_bind({
        let rows = rows.clone();
        move |_, object| {
            let Some(item) = object.downcast_ref::<gtk::ListItem>() else {
                return;
            };
            let row = rows.borrow().get(&item.as_ptr()).cloned();
            if let (Some(row), Some(model)) =
                (row, item.item().and_downcast::<glib::BoxedAnyObject>())
            {
                let track = model.borrow::<FavoriteTrack>().track.clone();
                let label = match &track.artist_name {
                    Some(artist) => format!("{}, {artist}", track.title),
                    None => track.title.clone(),
                };
                item.set_accessible_label(&label);
                row.bind(track, true);
                row.set_current(current.get());
            }
        }
    });
    factory.connect_unbind({
        let rows = rows.clone();
        move |_, object| {
            let Some(item) = object.downcast_ref::<gtk::ListItem>() else {
                return;
            };
            let row = rows.borrow().get(&item.as_ptr()).cloned();
            if let Some(row) = row {
                row.unbind();
            }
            item.set_accessible_label("");
        }
    });
    factory.connect_teardown(move |_, object| {
        let Some(item) = object.downcast_ref::<gtk::ListItem>() else {
            return;
        };
        rows.borrow_mut().remove(&item.as_ptr());
        item.set_child(None::<&gtk::Widget>);
    });
    factory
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
