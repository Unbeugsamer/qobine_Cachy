use std::{cell::RefCell, rc::Rc, sync::Arc};

use adw::prelude::*;
use gtk4 as gtk;
use gtk4::{gdk, gio, prelude::*};
use libadwaita as adw;

use num_traits::ToPrimitive;

use controls_module::{
    TracklistReceiver, controls::Controls, models::Track, tracklist::PlayingEntity,
};
use player_module::client::StreamClient;

use crate::ui::set_picture_from_url;
use crate::{
    UiEvent, UiEventSender,
    ui::{
        DetailPage, DetailPageType, build_track_row,
        detail_page::{
            DetailActions, DetailLoad, DetailType, build_detail_header, build_detail_scaffold,
        },
        format_time,
    },
};

#[derive(Clone, Debug)]
pub struct PlaylistHeaderInfo {
    pub id: u32,
}

pub struct PlaylistDetailPage {
    page: adw::NavigationPage,

    client: Arc<StreamClient>,
    controls: Controls,
    tracklist_receiver: TracklistReceiver,
    playlist_id: u32,

    stack: gtk::Stack,

    cover: gtk::Picture,
    title: gtk::Label,
    meta: gtk::Label,
    owner: gtk::Label,
    actions: DetailActions,
    delete_button: gtk::Button,

    tracks_list: gtk::ListBox,
    filter_entry: gtk::SearchEntry,

    current_selected_index: Rc<RefCell<Option<usize>>>,
    tracks: Rc<RefCell<Vec<Track>>>,

    load: DetailLoad,
    ui_event_sender: UiEventSender,
}

impl PlaylistDetailPage {
    pub fn new(
        playlist_id: u32,
        controls: Controls,
        client: Arc<StreamClient>,
        tracklist_receiver: TracklistReceiver,
        ui_event_sender: UiEventSender,
    ) -> Self {
        let title = gtk::Label::builder()
            .wrap(true)
            .wrap_mode(gtk::pango::WrapMode::WordChar)
            .css_classes(vec!["title-1"])
            .build();

        let meta = gtk::Label::builder()
            .wrap(true)
            .wrap_mode(gtk::pango::WrapMode::WordChar)
            .css_classes(vec!["dim-label"])
            .build();

        let owner = gtk::Label::builder()
            .wrap(true)
            .wrap_mode(gtk::pango::WrapMode::WordChar)
            .build();

        let play_button = gtk::Button::builder()
            .label("Play")
            .css_classes(vec!["suggested-action", "pill"])
            .build();

        play_button.connect_clicked({
            let controls = controls.clone();
            move |_| {
                controls.play_playlist(playlist_id, 0, false);
            }
        });

        let shuffle_button = gtk::Button::builder()
            .label("Shuffle Play")
            .tooltip_text("Play the complete playlist in random order")
            .css_classes(vec!["pill"])
            .build();

        shuffle_button.connect_clicked({
            let controls = controls.clone();
            move |_| {
                controls.play_playlist(playlist_id, 0, true);
            }
        });

        let delete_button = gtk::Button::builder()
            .label("Delete")
            .icon_name("user-trash-symbolic")
            .css_classes(vec!["destructive-action", "pill"])
            .visible(false)
            .build();

        delete_button.connect_clicked({
            let client = client.clone();
            let ui_event_sender = ui_event_sender.clone();

            move |button| {
                let dialog = adw::AlertDialog::builder()
                    .heading("Delete playlist?")
                    .body("This playlist will be permanently deleted.")
                    .build();
                dialog.add_responses(&[("cancel", "Cancel"), ("delete", "Delete")]);
                dialog.set_default_response(Some("cancel"));
                dialog.set_close_response("cancel");
                dialog.set_response_appearance("delete", adw::ResponseAppearance::Destructive);
                let response = dialog.choose_future(Some(button));

                let client = client.clone();
                let button = button.downgrade();
                let ui_event_sender = ui_event_sender.clone();
                glib::MainContext::default().spawn_local(async move {
                    if response.await.as_str() != "delete" {
                        return;
                    }

                    if let Some(button) = button.upgrade() {
                        button.set_sensitive(false);
                    }

                    match client.delete_playlist(playlist_id).await {
                        Ok(()) => {
                            if let Some(button) = button.upgrade()
                                && let Some(page) = button
                                    .ancestor(adw::NavigationPage::static_type())
                                    .and_downcast::<adw::NavigationPage>()
                                && let Some(nav) = page
                                    .ancestor(adw::NavigationView::static_type())
                                    .and_downcast::<adw::NavigationView>()
                                && nav.visible_page().as_ref() == Some(&page)
                            {
                                nav.pop();
                            }
                            if let Err(error) = ui_event_sender.send(UiEvent::FavoritesChanged) {
                                tracing::error!("{error}");
                            }
                        }
                        Err(err) => {
                            tracing::error!("Failed to delete playlist: {err}");
                            if let Some(button) = button.upgrade() {
                                button.set_sensitive(true);
                            }
                        }
                    }
                });
            }
        });

        let header = build_detail_header(
            client.clone(),
            controls.clone(),
            ui_event_sender.clone(),
            vec![
                title.clone().upcast(),
                owner.clone().upcast(),
                meta.clone().upcast(),
            ],
            vec![
                play_button.upcast(),
                shuffle_button.upcast(),
                delete_button.clone().upcast(),
            ],
            DetailType::Playlist(playlist_id),
        );

        let scaffold = build_detail_scaffold(&header.header_section, None, None, {
            let controls = controls.clone();
            move |index| {
                controls.play_playlist(playlist_id, index, false);
            }
        });

        let cover = header.cover;
        let stack = scaffold.stack;
        let tracks_list = scaffold.tracks_list;

        let toolbar = adw::ToolbarView::new();
        let nav_bar = super::header::detail_bar(&toolbar);
        let header_surface = super::header::surface(&nav_bar);
        header_surface.add_css_class("detail-header-surface");
        super::header::ScrollHeader::new(&header_surface).follow(&scaffold.scroller);
        toolbar.add_top_bar(&header_surface);
        toolbar.set_content(Some(&stack));
        super::frosted::underlay_toolbar(&toolbar, &stack, true);
        let tracks = Rc::default();
        let (filter_entry, filter_actions) =
            playlist_filter(&header_surface, &tracks_list, &tracks);

        let page = adw::NavigationPage::builder()
            .title("Playlist")
            .css_classes(["playlist-detail"])
            .child(&toolbar)
            .build();
        page.insert_action_group("view", Some(&filter_actions));

        Self {
            page,
            client,
            controls,
            tracklist_receiver,
            playlist_id,
            stack,
            cover,
            title,
            meta,
            actions: header.actions,
            tracks_list,
            filter_entry,
            load: DetailLoad::default(),
            current_selected_index: Rc::new(RefCell::new(None)),
            ui_event_sender,
            delete_button,
            tracks,
            owner,
        }
    }

    #[cfg(test)]
    pub(crate) fn fixture_render(&self, artwork: &gtk::gdk::Texture) {
        self.title.set_label("Sea Glass Sessions");
        self.owner.set_label("Editorial collection");
        self.meta.set_label("12 tracks · 48 min");
        self.cover.set_paintable(Some(artwork));
        self.stack.set_visible_child_name("content");
    }

    pub(crate) fn load_playlist(&self) {
        if self.load.started() {
            return;
        }

        let client = self.client.clone();
        let ui_event_sender = self.ui_event_sender.clone();
        let controls = self.controls.clone();
        let playlist_id = self.playlist_id;

        let stack = self.stack.clone();
        let cover = self.cover.clone();
        let title = self.title.clone();
        let meta = self.meta.clone();
        let owner = self.owner.clone();
        let tracks_list = self.tracks_list.clone();
        let filter_entry = self.filter_entry.clone();
        let tracklist_receiver = self.tracklist_receiver.clone();
        let current_playing_index = self.current_selected_index.clone();

        let stored_tracks = self.tracks.clone();

        let delete_button = self.delete_button.clone();

        stack.set_visible_child_name("loading");
        let actions = self.actions.clone();

        self.load.start(async move {
            match tokio::try_join!(client.playlist(playlist_id), async {
                Ok(actions.favorites(&client).await)
            },)
            {
                Ok((playlist, favorites)) => {
                    title.set_label(&playlist.title);

                    let dur_str = format_time(playlist.duration_seconds);
                    if playlist.tracks.len() < playlist.tracks_count {
                        meta.set_label(&format!(
                            "{dur_str} · Showing {} of {} entries",
                            playlist.tracks.len(),
                            playlist.tracks_count,
                        ));
                    } else {
                        meta.set_label(&dur_str);
                    }
                    owner.set_label(&format!("By {}", playlist.owner.name));

                    set_picture_from_url(
                        playlist.image.as_deref(),
                        &cover,
                        super::ArtworkSize::Full,
                    );

                    delete_button.set_visible(playlist.is_owned);
                    actions.set_favorite_visible(!playlist.is_owned);

                    clear_listbox(&tracks_list);

                    let favorite_tracks = favorites.tracks.into_iter().map(|x| x.id).collect();
                    let owned_playlists: Vec<_> = favorites
                        .playlists
                        .into_iter()
                        .filter(|x| x.is_owned)
                        .map(std::convert::Into::into)
                        .collect();
                    let playlists = super::playlist_submenu(&owned_playlists);

                    for track in &playlist.tracks {
                        let row = build_track_row(
                            track,
                            true,
                            true,
                            false,
                            controls.clone(),
                            client.clone(),
                            ui_event_sender.clone(),
                            &favorite_tracks,
                            &playlists,
                        );

                        if playlist.is_owned {
                            add_owned_playlist_track_controls(
                                playlist_id,
                                &row,
                                &tracks_list,
                                client.clone(),
                                stored_tracks.clone(),
                                current_playing_index.clone(),
                                &ui_event_sender,
                            );
                        }

                        tracks_list.append(&row);
                    }

                    let playing_entity = tracklist_receiver.borrow().current_playing_entity();
                    if let Some(playing_entity) = playing_entity {
                        update_current_playing(
                            &playing_entity,
                            playlist_id,
                            &current_playing_index,
                            &tracks_list,
                        );
                    }
                    stack.set_visible_child_name("content");
                    stored_tracks.replace(playlist.tracks);
                    apply_playlist_filter(
                        &tracks_list,
                        &stored_tracks.borrow(),
                        &filter_entry.text(),
                    );
                }
                Err(err) => {
                    tracing::error!("Failed to load playlist: {err}");

                    clear_listbox(&tracks_list);

                    let label = gtk::Label::builder()
                        .label("Failed to load playlist.")
                        .xalign(0.0)
                        .margin_top(12)
                        .margin_bottom(12)
                        .margin_start(12)
                        .margin_end(12)
                        .css_classes(vec!["dim-label"])
                        .build();

                    let row = adw::ActionRow::builder().child(&label).build();
                    tracks_list.append(&row);

                    stack.set_visible_child_name("content");
                }
            }
        });
    }
}

fn playlist_filter(
    header: &gtk::Box,
    list: &gtk::ListBox,
    tracks: &Rc<RefCell<Vec<Track>>>,
) -> (gtk::SearchEntry, gio::SimpleActionGroup) {
    let entry = gtk::SearchEntry::builder()
        .placeholder_text("Filter playlist tracks…")
        .css_classes(["view-filter"])
        .tooltip_text("Filter playlist tracks (Ctrl+F)")
        .width_chars(10)
        .max_width_chars(40)
        .hexpand(true)
        .build();
    super::use_filter_icon(&entry);
    entry.update_property(&[gtk::accessible::Property::Label("Filter playlist tracks")]);
    let title = super::header::section_title("Playlist");
    let tools = gtk::Box::new(gtk::Orientation::Horizontal, 14);
    tools.append(&title);
    tools.append(&entry);
    let row = adw::Clamp::builder()
        .maximum_size(560)
        .tightening_threshold(440)
        .margin_start(12)
        .margin_end(12)
        .margin_top(4)
        .margin_bottom(4)
        .css_classes(["design-header-tools", "playlist-tools"])
        .child(&tools)
        .build();
    super::frosted::observe_window(
        &row,
        gtk::glib::clone!(
            #[weak]
            row,
            #[weak]
            entry,
            move |window| {
                let fusion = window.has_css_class("fusion-style");
                title.set_visible(fusion);
                entry.set_hexpand(!fusion);
                entry.set_max_width_chars(if fusion { 32 } else { 40 });
                row.set_maximum_size(if fusion { 1180 } else { 560 });
                row.set_tightening_threshold(if fusion { 1000 } else { 440 });
            }
        ),
    );
    header.append(&row);

    let filter = gio::SimpleAction::new("filter", None);
    filter.connect_activate({
        let entry = entry.downgrade();
        move |_, _| {
            if let Some(entry) = entry.upgrade() {
                entry.grab_focus();
            }
        }
    });
    let actions = gio::SimpleActionGroup::new();
    actions.add_action(&filter);
    entry.connect_changed({
        let tracks = tracks.clone();
        let list = list.downgrade();
        move |entry| {
            if let Some(list) = list.upgrade() {
                apply_playlist_filter(&list, &tracks.borrow(), &entry.text());
            }
        }
    });
    entry.connect_stop_search(|entry| entry.set_text(""));
    (entry, actions)
}

fn apply_playlist_filter(list: &gtk::ListBox, tracks: &[Track], query: &str) {
    super::favorite_tracks_page::filter_track_rows(list, tracks, &query.trim().to_lowercase());
}

#[cfg(test)]
pub(super) fn check_playlist_filter() {
    let header = adw::HeaderBar::new();
    let toolbar = adw::ToolbarView::new();
    let surface = super::header::surface(&header);
    toolbar.add_top_bar(&surface);
    let list = gtk::ListBox::new();
    toolbar.set_content(Some(&list));
    let tracks = Rc::new(RefCell::new(vec![
        Track {
            title: "First result".into(),
            ..Track::default()
        },
        Track {
            title: "Second result".into(),
            artist_name: Some("Test artist".into()),
            ..Track::default()
        },
    ]));
    for track in tracks.borrow().iter() {
        list.append(&gtk::Label::new(Some(&track.title)));
    }
    let (entry, actions) = playlist_filter(&surface, &list, &tracks);
    toolbar.insert_action_group("view", Some(&actions));
    toolbar.activate_action("view.filter", None).unwrap();
    assert!(entry.parent().unwrap().is_visible());
    entry.set_text("TEST ARTIST");
    let first = list.row_at_index(0).unwrap();
    let second = list.row_at_index(1).unwrap();
    assert!(!first.is_visible());
    assert!(second.is_visible());
    assert_eq!(second.index(), 1);
    entry.emit_by_name::<()>("stop-search", &[]);
    assert!(first.is_visible());
    assert!(entry.parent().unwrap().is_visible());
    assert!(entry.text().is_empty());
}

impl DetailPage for PlaylistDetailPage {
    fn page(&self) -> &adw::NavigationPage {
        &self.page
    }

    fn update_current_playing(&self, playing_entity: PlayingEntity) {
        update_current_playing(
            &playing_entity,
            self.playlist_id,
            &self.current_selected_index,
            &self.tracks_list,
        );
    }

    fn detail_type(&self) -> DetailPageType {
        DetailPageType::Playlist(self.playlist_id)
    }
}

fn update_current_playing(
    playing_entity: &PlayingEntity,
    playlist_id: u32,
    current_selected_index: &Rc<RefCell<Option<usize>>>,
    tracks_list: &gtk::ListBox,
) {
    let PlayingEntity::Playlist(playing) = playing_entity else {
        return;
    };

    if playing.playlist_id != playlist_id {
        tracks_list.unselect_all();
        *current_selected_index.borrow_mut() = None;
        return;
    }

    let idx = playing.index;
    *current_selected_index.borrow_mut() = Some(idx);

    if let Some(row) = idx.to_i32().and_then(|idx| tracks_list.row_at_index(idx)) {
        tracks_list.select_row(Some(&row));
    } else {
        tracks_list.unselect_all();
    }
}

fn clear_listbox(list: &gtk::ListBox) {
    while let Some(child) = list.first_child() {
        list.remove(&child);
    }
}

fn attached_index(row: &gtk::ListBoxRow, list: &gtk::ListBox) -> Option<usize> {
    (row.parent().as_ref() == Some(list.upcast_ref()))
        .then(|| usize::try_from(row.index()).ok())
        .flatten()
}

pub(super) fn add_owned_playlist_track_controls(
    playlist_id: u32,
    row: &gtk::ListBoxRow,
    tracks_list: &gtk::ListBox,
    client: Arc<StreamClient>,
    stored_tracks: Rc<RefCell<Vec<Track>>>,
    current_selected_index: Rc<RefCell<Option<usize>>>,
    events: &UiEventSender,
) {
    let remove_button = gtk::Button::builder()
        .icon_name("user-trash-symbolic")
        .tooltip_text("Remove from playlist")
        .valign(gtk::Align::Center)
        .css_classes(vec!["flat"])
        .build();

    remove_button.connect_clicked({
        let row = row.downgrade();
        let list = tracks_list.downgrade();
        let client = client.clone();
        let stored_tracks = Rc::downgrade(&stored_tracks);
        let events = events.clone();

        move |_| {
            let (Some(row_widget), Some(list_widget), Some(tracks)) =
                (row.upgrade(), list.upgrade(), stored_tracks.upgrade())
            else {
                return;
            };
            let Some(track_playlist_id) = attached_index(&row_widget, &list_widget)
                .and_then(|index| tracks.borrow().get(index)?.playlist_track_id)
            else {
                return;
            };

            let row = row.clone();
            let list = list.clone();
            let client = client.clone();
            let stored_tracks = stored_tracks.clone();
            let current_selected_index = Rc::downgrade(&current_selected_index);
            let events = events.clone();

            glib::MainContext::default().spawn_local(async move {
                if let Err(error) = client
                    .playlist_delete_track(playlist_id, &[track_playlist_id])
                    .await
                {
                    tracing::error!("{error}");
                    return;
                }

                let _ = events.send(UiEvent::PlaylistContentsChanged(playlist_id));
                let (Some(row), Some(list), Some(stored_tracks), Some(current_selected_index)) = (
                    row.upgrade(),
                    list.upgrade(),
                    stored_tracks.upgrade(),
                    current_selected_index.upgrade(),
                ) else {
                    return;
                };
                let Some(index) = attached_index(&row, &list) else {
                    return;
                };
                {
                    let mut tracks = stored_tracks.borrow_mut();
                    if tracks.get(index).and_then(|track| track.playlist_track_id)
                        != Some(track_playlist_id)
                    {
                        return;
                    }
                    tracks.remove(index);
                }
                list.remove(&row);

                let selected = match *current_selected_index.borrow() {
                    Some(current) if current == index => None,
                    Some(current) if current > index => Some(current.saturating_sub(1)),
                    other => other,
                };
                current_selected_index.replace(selected);
                let list = list.downgrade();
                let selection = Rc::downgrade(&current_selected_index);
                glib::idle_add_local_once(move || {
                    if let (Some(list), Some(selection)) = (list.upgrade(), selection.upgrade()) {
                        let selected = selection
                            .borrow()
                            .and_then(|index| list.row_at_index(i32::try_from(index).ok()?));
                        list.select_row(selected.as_ref());
                    }
                });
            });
        }
    });

    if let Some(hbox) = row.child().and_downcast::<gtk::Box>() {
        hbox.append(&remove_button);
    }

    let drag_source = gtk::DragSource::builder()
        .actions(gdk::DragAction::MOVE)
        .build();
    let source_row = row.downgrade();
    drag_source.connect_prepare(move |_, _, _| {
        let from_index = u32::try_from(source_row.upgrade()?.index()).ok()?;
        Some(gdk::ContentProvider::for_value(&from_index.to_value()))
    });
    row.add_controller(drag_source);

    let drop_target = gtk::DropTarget::new(u32::static_type(), gdk::DragAction::MOVE);
    let list = tracks_list.downgrade();
    let target_row = row.downgrade();
    // Row controllers hold the model, with no references back to their widgets.
    // The pending request only needs the ID and weak references to apply the result.
    drop_target.connect_drop(move |_, value, _, _| {
        let (Ok(raw_index), Some(list_widget), Some(target)) =
            (value.get::<u32>(), list.upgrade(), target_row.upgrade())
        else {
            return false;
        };
        let (Ok(from_index), Some(to_index), Ok(from_list_index)) = (
            usize::try_from(raw_index),
            attached_index(&target, &list_widget),
            i32::try_from(raw_index),
        ) else {
            return false;
        };
        if from_index == to_index {
            return true;
        }

        let Some(track_playlist_id) = stored_tracks
            .borrow()
            .get(from_index)
            .and_then(|track| track.playlist_track_id)
        else {
            return false;
        };
        let (Some(dragged), Ok(to_list_index)) = (
            list_widget.row_at_index(from_list_index),
            i32::try_from(to_index),
        ) else {
            return false;
        };

        let client = client.clone();
        let list = list.clone();
        let dragged = dragged.downgrade();
        let target = target_row.clone();
        let stored_tracks = Rc::downgrade(&stored_tracks);

        glib::MainContext::default().spawn_local(async move {
            if let Err(error) = client
                .update_playlist_track_position(to_index, playlist_id, track_playlist_id)
                .await
            {
                tracing::error!("{error}");
                return;
            }

            let (Some(list), Some(dragged), Some(target), Some(stored_tracks)) = (
                list.upgrade(),
                dragged.upgrade(),
                target.upgrade(),
                stored_tracks.upgrade(),
            ) else {
                return;
            };
            if attached_index(&dragged, &list) != Some(from_index)
                || attached_index(&target, &list) != Some(to_index)
            {
                return;
            }
            {
                let mut tracks = stored_tracks.borrow_mut();
                if to_index >= tracks.len()
                    || tracks
                        .get(from_index)
                        .and_then(|track| track.playlist_track_id)
                        != Some(track_playlist_id)
                {
                    return;
                }
                let track = tracks.remove(from_index);
                tracks.insert(to_index, track);
            }
            list.remove(&dragged);
            list.insert(&dragged, to_list_index);
        });

        true
    });
    row.add_controller(drop_target);
}
