use std::{cell::RefCell, collections::HashMap, rc::Rc, sync::Arc};

use adw::prelude::*;
use glib::WeakRef;
use gtk4::{self as gtk, pango};
use libadwaita as adw;

use controls_module::{TracklistReceiver, controls::Controls, tracklist::PlayingEntity};
use player_module::client::StreamClient;

use crate::{
    UiEventSender,
    ui::{
        DetailPage, DetailPageType, album_scroller,
        artist_detail_page::ArtistHeaderInfo,
        build_track_row, clickable_tile,
        detail_page::{
            DetailActions, DetailLoad, DetailType, build_detail_header, build_detail_scaffold,
        },
        format_time, section, set_picture_from_url,
    },
};

#[derive(Clone, Debug)]
pub struct AlbumHeaderInfo {
    pub id: String,
    pub(crate) song_query: Option<Arc<str>>,
}

impl AlbumHeaderInfo {
    pub fn new(id: String) -> Self {
        Self {
            id,
            song_query: None,
        }
    }
}

pub struct AlbumDetailPage {
    page: adw::NavigationPage,

    client: Arc<StreamClient>,
    controls: Controls,
    tracklist_receiver: TracklistReceiver,

    album_id: String,
    song_query: Option<Arc<str>>,

    stack: gtk::Stack,

    cover: gtk::Picture,
    title: gtk::Label,
    artist_box: gtk::Box,
    sticky_artist: Option<gtk::Label>,
    meta: gtk::Label,
    album_info: gtk::Box,
    actions: DetailActions,

    content: gtk::Box,
    tracks_list: gtk::ListBox,

    track_rows: Rc<RefCell<HashMap<u32, WeakRef<gtk::ListBoxRow>>>>,
    current_selected_id: Rc<RefCell<Option<u32>>>,

    info_button: gtk::Button,

    on_open_artist: Rc<dyn Fn(ArtistHeaderInfo)>,
    on_open_album: Rc<dyn Fn(AlbumHeaderInfo)>,
    load: DetailLoad,
    ui_event_sender: UiEventSender,
}

impl AlbumDetailPage {
    pub fn new(
        album_id: String,
        controls: Controls,
        client: Arc<StreamClient>,
        tracklist_receiver: TracklistReceiver,
        ui_event_sender: UiEventSender,
        on_open_artist: Rc<dyn Fn(ArtistHeaderInfo)>,
        on_open_album: Rc<dyn Fn(AlbumHeaderInfo)>,
    ) -> Self {
        let title = gtk::Label::builder()
            .wrap(true)
            .wrap_mode(gtk::pango::WrapMode::WordChar)
            .css_classes(vec!["title-1"])
            .build();

        let artist_box = gtk::Box::builder()
            .orientation(gtk::Orientation::Horizontal)
            .halign(gtk::Align::Center)
            .build();

        let meta = gtk::Label::builder()
            .wrap(true)
            .wrap_mode(gtk::pango::WrapMode::WordChar)
            .css_classes(vec!["dim-label"])
            .build();

        let play_button = gtk::Button::builder()
            .label("Play")
            .css_classes(vec!["suggested-action", "pill"])
            .build();

        play_button.connect_clicked({
            let controls = controls.clone();
            let album_id = album_id.clone();

            move |_| {
                controls.play_album(&album_id, 0);
            }
        });

        let info_button = gtk::Button::builder()
            .label("More info")
            .css_classes(vec!["pill"])
            .build();

        let header = build_detail_header(
            client.clone(),
            controls.clone(),
            ui_event_sender.clone(),
            &title,
            vec![artist_box.clone().upcast(), meta.clone().upcast()],
            vec![play_button, info_button.clone()],
            DetailType::Album(album_id.clone()),
        );

        let album_info = gtk::Box::builder()
            .orientation(gtk::Orientation::Vertical)
            .spacing(12)
            .valign(gtk::Align::Start)
            .width_request(165)
            .css_classes(["album-facts"])
            .visible(false)
            .build();
        let scaffold = build_detail_scaffold(&header.header_section, Some(&album_info), None, {
            let controls = controls.clone();
            let album_id = album_id.clone();
            move |index| {
                controls.play_album(&album_id, index);
            }
        });

        let toolbar = adw::ToolbarView::new();
        let nav_bar = super::header::detail_bar(&toolbar);
        toolbar.add_css_class("bare-detail-toolbar");
        toolbar.add_top_bar(&nav_bar);
        let sticky_artist = header.sticky.subtitle.clone();
        scaffold.edge_toolbar(&toolbar, header.sticky);

        let page = adw::NavigationPage::builder()
            .title("Album")
            .child(&toolbar)
            .build();

        Self {
            page,
            client,
            controls,
            tracklist_receiver,
            content: scaffold.content,
            album_id,
            song_query: None,
            stack: scaffold.stack,
            cover: header.cover,
            title,
            artist_box,
            sticky_artist,
            meta,
            album_info,
            tracks_list: scaffold.tracks_list,
            load: DetailLoad::default(),
            track_rows: Rc::new(RefCell::new(HashMap::new())),
            current_selected_id: Rc::new(RefCell::new(None)),
            info_button,
            on_open_artist,
            on_open_album,
            ui_event_sender,
            actions: header.actions,
        }
    }

    #[cfg(test)]
    pub(crate) fn fixture_render(&self, artwork: &gtk::gdk::Texture) {
        self.title.set_label("Beyond the Breakwater");
        fill_album_facts(
            &self.album_info,
            Some(2026),
            Some("North Current"),
            Some(24),
            Some(96.0),
        );
        self.artist_box
            .append(&gtk::Label::new(Some("Northern Lights")));
        if let Some(artist) = &self.sticky_artist {
            artist.set_label("Northern Lights");
        }
        self.meta.set_label("2026 · 48 min · Hi-res");
        self.cover.set_paintable(Some(artwork));
        self.stack.set_visible_child_name("content");
    }

    pub(crate) fn with_song_matches(mut self, query: Option<Arc<str>>) -> Self {
        self.song_query = query;
        self
    }

    pub(crate) fn load_album(&self) {
        if self.load.started() {
            return;
        }

        let client = self.client.clone();
        let ui_event_sender = self.ui_event_sender.clone();
        let controls = self.controls.clone();
        let tracklist_receiver = self.tracklist_receiver.clone();
        let album_id = self.album_id.clone();
        let song_query = self.song_query.clone();

        let stack = self.stack.clone();
        let content = self.content.clone();
        let cover = self.cover.clone();
        let title = self.title.clone();
        let artist_box = self.artist_box.clone();
        let sticky_artist = self.sticky_artist.clone();
        let meta = self.meta.clone();
        let album_info = self.album_info.clone();
        let tracks_list = self.tracks_list.clone();
        let track_rows = self.track_rows.clone();
        let current_selected_id = self.current_selected_id.clone();
        let on_open_artist = self.on_open_artist.clone();
        let on_open_album = self.on_open_album.clone();
        let info_button = self.info_button.clone();

        stack.set_visible_child_name("loading");

        let actions = self.actions.clone();

        self.load.start(async move {
            match tokio::try_join!(
                async {
                    tokio::try_join!(client.album(&album_id), client.suggested_albums(&album_id))
                },
                async { Ok(actions.favorites(&client).await) },
            ) {
                Ok(((album, suggestions), favorites)) => {
                    title.set_label(&album.title);
                    fill_album_facts(
                        &album_info,
                        album.release_year,
                        album.label.as_deref(),
                        album.bit_depth,
                        album.sampling_rate,
                    );

                    while let Some(child) = artist_box.first_child() {
                        artist_box.remove(&child);
                    }

                    let artist_label = gtk::Label::builder()
                        .label(&album.artist.name)
                        .wrap(true)
                        .wrap_mode(gtk::pango::WrapMode::WordChar)
                        .css_classes(vec!["title-3", "dim-label"])
                        .build();

                    let artist_id = album.artist.id;

                    let button = clickable_tile(&artist_label.upcast(), move || {
                        on_open_artist(ArtistHeaderInfo { id: artist_id });
                    });

                    artist_box.append(&button);
                    if let Some(artist) = &sticky_artist {
                        artist.set_label(&album.artist.name);
                    }

                    let year_string = album.release_year.map_or_default(|year| year.to_string());

                    let duration_string = format_time(album.duration_seconds);

                    let mut meta_info = vec![year_string.as_str(), &duration_string];

                    if album.explicit {
                        meta_info.push("Explicit");
                    }

                    if album.hires_available {
                        meta_info.push("Hi-res");
                    }

                    let awards = album.awards.len();
                    let awards_str =
                        format!("{awards} award{}", if awards == 1 { "" } else { "s" });

                    if awards > 0 {
                        meta_info.push(&awards_str);
                    }

                    let meta_info_label = meta_info.join(" • ");

                    meta.set_label(&meta_info_label);

                    set_picture_from_url(Some(&album.image), &cover, super::ArtworkSize::Full);

                    clear_listbox(&tracks_list);

                    let favorite_tracks = favorites.tracks.into_iter().map(|x| x.id).collect();

                    let owned_playlists: Vec<_> = favorites
                        .playlists
                        .into_iter()
                        .filter(|x| x.is_owned)
                        .map(std::convert::Into::into)
                        .collect();
                    let playlists = super::playlist_submenu(&owned_playlists);

                    let mut first_match = None;
                    for track in &album.tracks {
                        let row = build_track_row(
                            track,
                            false,
                            false,
                            false,
                            controls.clone(),
                            client.clone(),
                            ui_event_sender.clone(),
                            &favorite_tracks,
                            &playlists,
                        );
                        if mark_matching_track(&row, &track.title, song_query.as_deref()) {
                            first_match.get_or_insert_with(|| row.clone());
                        }

                        let weak = glib::WeakRef::new();
                        weak.set(Some(&row));

                        track_rows.borrow_mut().insert(track.id, weak);

                        tracks_list.append(&row);
                    }

                    let dialog_album = album;

                    info_button.connect_clicked(move |button| {
                        let dialog = adw::Dialog::builder()
                            .content_width(900)
                            .content_height(600)
                            .build();

                        let root = gtk::Box::builder()
                            .orientation(gtk::Orientation::Horizontal)
                            .build();

                        let sidebar = gtk::Box::builder()
                            .orientation(gtk::Orientation::Vertical)
                            .spacing(12)
                            .margin_top(24)
                            .margin_bottom(24)
                            .margin_start(24)
                            .margin_end(24)
                            .width_request(280)
                            .valign(gtk::Align::Start)
                            .build();

                        let artist_label = gtk::Label::builder()
                            .label(&dialog_album.artist.name)
                            .xalign(0.0)
                            .wrap(true)
                            .wrap_mode(gtk::pango::WrapMode::WordChar)
                            .css_classes(vec!["title-2"])
                            .focusable(false)
                            .selectable(false)
                            .build();

                        let album_label = gtk::Label::builder()
                            .label(&dialog_album.title)
                            .xalign(0.0)
                            .wrap(true)
                            .wrap_mode(gtk::pango::WrapMode::WordChar)
                            .css_classes(vec!["title-1"])
                            .focusable(false)
                            .selectable(false)
                            .build();

                        let facts = gtk::Box::builder()
                            .orientation(gtk::Orientation::Vertical)
                            .spacing(10)
                            .build();
                        fill_album_facts(
                            &facts,
                            dialog_album.release_year,
                            dialog_album.label.as_deref(),
                            dialog_album.bit_depth,
                            dialog_album.sampling_rate,
                        );
                        let label_text = dialog_album
                            .label
                            .clone()
                            .unwrap_or_else(|| "Unknown label".to_string());

                        let released_label = gtk::Label::builder()
                            .label(format!(
                                "Released by {} in {}",
                                label_text,
                                dialog_album
                                    .release_year
                                    .map_or_default(|year| year.to_string())
                            ))
                            .xalign(0.0)
                            .wrap(true)
                            .wrap_mode(gtk::pango::WrapMode::WordChar)
                            .css_classes(vec!["dim-label"])
                            .focusable(false)
                            .selectable(false)
                            .build();

                        let tracks_label = gtk::Label::builder()
                            .label(format!(
                                "{} tracks • {}",
                                dialog_album.total_tracks,
                                format_time(dialog_album.duration_seconds)
                            ))
                            .xalign(0.0)
                            .wrap(true)
                            .wrap_mode(gtk::pango::WrapMode::WordChar)
                            .css_classes(vec!["dim-label"])
                            .focusable(false)
                            .selectable(false)
                            .build();

                        sidebar.append(&artist_label);
                        sidebar.append(&album_label);
                        sidebar.append(&released_label);
                        if let Some(window) = button.root().and_downcast::<adw::ApplicationWindow>()
                            && window.has_css_class("editorial-layout")
                        {
                            released_label.set_visible(false);
                            sidebar.append(&facts);
                        }
                        sidebar.append(&tracks_label);

                        if !dialog_album.awards.is_empty() {
                            let awards_title = gtk::Label::builder()
                                .label("Awards")
                                .xalign(0.0)
                                .margin_top(16)
                                .css_classes(vec!["heading"])
                                .focusable(false)
                                .selectable(false)
                                .build();

                            let awards_label = gtk::Label::builder()
                                .label(dialog_album.awards.join("\n"))
                                .xalign(0.0)
                                .wrap(true)
                                .wrap_mode(gtk::pango::WrapMode::WordChar)
                                .focusable(false)
                                .selectable(false)
                                .build();

                            sidebar.append(&awards_title);
                            sidebar.append(&awards_label);
                        }

                        let description = dialog_album
                            .description
                            .clone()
                            .unwrap_or_else(|| "No description available.".to_string());

                        let description_label = gtk::Label::builder()
                            .label(&description)
                            .wrap(true)
                            .wrap_mode(pango::WrapMode::WordChar)
                            .xalign(0.0)
                            .yalign(0.0)
                            .selectable(false)
                            .focusable(false)
                            .build();

                        let description_container = gtk::Box::builder()
                            .orientation(gtk::Orientation::Vertical)
                            .margin_top(24)
                            .margin_bottom(24)
                            .margin_start(24)
                            .margin_end(24)
                            .build();

                        description_container.append(&description_label);

                        let description_scroller = gtk::ScrolledWindow::builder()
                            .hexpand(true)
                            .vexpand(true)
                            .child(&description_container)
                            .build();

                        root.append(&sidebar);
                        root.append(&gtk::Separator::new(gtk::Orientation::Vertical));
                        root.append(&description_scroller);

                        let toolbar = adw::ToolbarView::new();

                        let header = adw::HeaderBar::builder()
                            .show_end_title_buttons(true)
                            .build();

                        toolbar.add_top_bar(&header);
                        toolbar.set_content(Some(&root));

                        dialog.set_child(Some(&toolbar));

                        if let Some(root) = button.root()
                            && let Ok(window) = root.downcast::<gtk::Window>()
                        {
                            dialog.present(Some(&window));
                        }
                    });

                    if !suggestions.is_empty() {
                        content.append(&section(
                            "Similar albums",
                            &album_scroller(&suggestions, &on_open_album),
                        ));
                    }

                    let playing_entity = tracklist_receiver.borrow().current_playing_entity();

                    if let Some(playing_entity) = playing_entity {
                        update_current_playing(
                            &playing_entity,
                            &current_selected_id,
                            &tracks_list,
                            &track_rows,
                        );
                    }

                    stack.set_visible_child_name("content");
                    if let Some(row) = first_match {
                        reveal_matching_track(&row);
                    }
                }
                Err(err) => {
                    tracing::error!("Failed to load album: {err}");

                    clear_listbox(&tracks_list);

                    stack.set_visible_child_name("content");
                }
            }
        });
    }
}

pub(super) fn mark_matching_track(row: &gtk::ListBoxRow, title: &str, query: Option<&str>) -> bool {
    let matched = query.is_some_and(|query| super::albums_page::track_matches(title, query));
    if matched {
        row.add_css_class("album-search-match");
        row.update_property(&[gtk::accessible::Property::Description(
            "Matches the album track filter",
        )]);
    }
    matched
}

pub(super) fn reveal_matching_track(row: &gtk::ListBoxRow) {
    let Some(viewport) = row
        .ancestor(gtk::Viewport::static_type())
        .and_downcast::<gtk::Viewport>()
    else {
        return;
    };
    let row = row.downgrade();
    let attempts = std::cell::Cell::new(0_u8);
    viewport.add_tick_callback(move |viewport, _| {
        let Some(row) = row.upgrade() else {
            return glib::ControlFlow::Break;
        };
        if row.height() > 0 && viewport.height() > 0 {
            viewport.scroll_to(&row, None);
            return glib::ControlFlow::Break;
        }
        attempts.set(attempts.get().saturating_add(1));
        if attempts.get() < 8 {
            glib::ControlFlow::Continue
        } else {
            glib::ControlFlow::Break
        }
    });
}

impl DetailPage for AlbumDetailPage {
    fn page(&self) -> &adw::NavigationPage {
        &self.page
    }

    fn update_current_playing(&self, playing_entity: PlayingEntity) {
        update_current_playing(
            &playing_entity,
            &self.current_selected_id,
            &self.tracks_list,
            &self.track_rows,
        );
    }

    fn detail_type(&self) -> DetailPageType {
        DetailPageType::Album(self.album_id.clone())
    }
}

fn update_current_playing(
    playing_entity: &PlayingEntity,
    current_selected_id: &Rc<RefCell<Option<u32>>>,
    tracks_list: &gtk::ListBox,
    track_rows: &Rc<RefCell<HashMap<u32, WeakRef<gtk::ListBoxRow>>>>,
) {
    let track_id = match playing_entity {
        PlayingEntity::Track(t) => Some(t.id),
        PlayingEntity::Playlist(p) => Some(p.track_id),
    };

    *current_selected_id.borrow_mut() = track_id;

    let Some(track_id) = track_id else {
        tracks_list.unselect_all();
        return;
    };

    if let Some(weak) = track_rows.borrow().get(&track_id) {
        if let Some(row) = weak.upgrade() {
            tracks_list.select_row(Some(&row));
        } else {
            tracks_list.unselect_all();
        }
    } else {
        tracks_list.unselect_all();
    }
}

fn clear_listbox(list: &gtk::ListBox) {
    while let Some(child) = list.first_child() {
        list.remove(&child);
    }
}

fn fill_album_facts(
    panel: &gtk::Box,
    released: Option<u32>,
    label: Option<&str>,
    bit_depth: Option<u32>,
    rate: Option<f32>,
) {
    while let Some(child) = panel.first_child() {
        panel.remove(&child);
    }
    let rate = rate.filter(|rate| rate.is_finite() && *rate > 0.0);
    let quality = match (bit_depth.filter(|depth| *depth > 0), rate) {
        (Some(bits), Some(rate)) => Some(format!("{bits} bit / {rate} kHz")),
        (Some(bits), None) => Some(format!("{bits} bit")),
        (None, Some(rate)) => Some(format!("{rate} kHz")),
        (None, None) => None,
    };
    let year = released
        .filter(|year| *year > 0)
        .map(|year| year.to_string());
    let fields = [
        ("Released", year.as_deref()),
        ("Label", label.filter(|label| !label.trim().is_empty())),
        ("Catalog quality", quality.as_deref()),
    ];
    let available = fields.iter().any(|(_, value)| value.is_some());
    panel.set_visible(available);
    if !available {
        return;
    }
    let heading = gtk::Label::builder()
        .label("Album details")
        .xalign(0.0)
        .css_classes(["heading"])
        .accessible_role(gtk::AccessibleRole::Heading)
        .build();
    panel.append(&heading);
    for (caption, value) in fields {
        let Some(value) = value else { continue };
        let row = gtk::Box::new(gtk::Orientation::Vertical, 3);
        let caption = gtk::Label::builder()
            .label(caption)
            .xalign(0.0)
            .css_classes(["caption", "dim-label"])
            .build();
        let value = gtk::Label::builder()
            .label(value)
            .xalign(0.0)
            .wrap(true)
            .wrap_mode(pango::WrapMode::WordChar)
            .max_width_chars(21)
            .selectable(true)
            .build();
        row.append(&caption);
        row.append(&value);
        panel.append(&row);
    }
}
