use std::{
    cell::{Cell, RefCell},
    collections::HashSet,
    rc::Rc,
    sync::Arc,
};

use gtk4 as gtk;
use gtk4::gio;
use gtk4::prelude::*;
use libadwaita as adw;

use controls_module::{
    TracklistReceiver, controls::Controls, models::Track, tracklist::PlayingEntity,
};
use player_module::client::StreamClient;

use crate::ui::set_picture_from_url;
use crate::{
    UiEventSender,
    ui::{
        DetailPage, DetailPageType,
        album_detail_page::AlbumHeaderInfo,
        album_scroller, artist_scroller, build_track_row,
        detail_page::{
            DetailActions, DetailLoad, DetailType, build_detail_header, build_detail_scaffold,
        },
        section,
    },
};

#[derive(Clone, Debug)]
pub struct ArtistHeaderInfo {
    pub id: u32,
}

pub struct ArtistDetailPage {
    page: adw::NavigationPage,

    client: Arc<StreamClient>,
    tracklist_receiver: TracklistReceiver,
    artist_id: u32,

    on_open_album: Rc<dyn Fn(AlbumHeaderInfo)>,
    on_open_artist: Rc<dyn Fn(ArtistHeaderInfo)>,

    stack: gtk::Stack,

    cover: gtk::Picture,
    name: gtk::Label,
    actions: DetailActions,

    content: gtk::Box,
    top_tracks: Rc<TopTracks>,

    load: DetailLoad,
}

impl ArtistDetailPage {
    pub fn new(
        artist_id: u32,
        controls: Controls,
        client: Arc<StreamClient>,
        tracklist_receiver: TracklistReceiver,
        on_open_album: Rc<dyn Fn(AlbumHeaderInfo)>,
        on_open_artist: Rc<dyn Fn(ArtistHeaderInfo)>,
        ui_event_sender: UiEventSender,
    ) -> Self {
        let name = gtk::Label::builder()
            .css_classes(["title-1"])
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
                controls.play_top_tracks(artist_id, 0);
            }
        });

        let header = build_detail_header(
            client.clone(),
            controls.clone(),
            ui_event_sender.clone(),
            vec![name.clone().upcast()],
            vec![play_button],
            DetailType::Artist(artist_id),
        );

        let scaffold = build_detail_scaffold(&header.header_section, None, Some("Top Tracks"), {
            let controls = controls.clone();
            move |index| {
                controls.play_top_tracks(artist_id, index);
            }
        });

        let cover = header.cover;
        let stack = scaffold.stack;
        let content = scaffold.content;
        let top_tracks = TopTracks::new(
            scaffold.tracks_list,
            scaffold.tracks_section,
            controls,
            client.clone(),
            ui_event_sender,
        );

        let toolbar = adw::ToolbarView::new();
        let nav_bar = super::header::detail_bar(&toolbar);
        toolbar.add_css_class("bare-detail-toolbar");
        toolbar.add_top_bar(&nav_bar);
        toolbar.set_content(Some(&stack));
        super::frosted::underlay_toolbar(&toolbar, &stack, true);

        let page = adw::NavigationPage::builder()
            .title("Artist")
            .child(&toolbar)
            .build();

        Self {
            page,
            client,
            tracklist_receiver,
            artist_id,
            stack,
            on_open_album,
            on_open_artist,
            content,
            cover,
            name,
            actions: header.actions,
            top_tracks,
            load: DetailLoad::default(),
        }
    }

    #[cfg(test)]
    pub(crate) fn fixture_render(&self, artwork: &gtk::gdk::Texture, tracks: Vec<Track>) {
        self.name.set_label("Northern Lights");
        self.cover.set_paintable(Some(artwork));
        self.top_tracks
            .load(tracks, HashSet::new(), gio::Menu::new());
        self.stack.set_visible_child_name("content");
    }

    pub(crate) fn load_artist(&self) {
        if self.load.started() {
            return;
        }

        let client = self.client.clone();
        let artist_id = self.artist_id;

        let stack = self.stack.clone();

        let cover = self.cover.clone();
        let name = self.name.clone();
        let top_tracks = self.top_tracks.clone();
        let tracklist_receiver = self.tracklist_receiver.clone();

        let on_open_album = self.on_open_album.clone();
        let on_open_artist = self.on_open_artist.clone();

        let content = self.content.clone();

        stack.set_visible_child_name("loading");
        let actions = self.actions.clone();

        self.load.start(async move {
            match tokio::try_join!(client.artist_page(artist_id), async {
                Ok(actions.favorites(&client).await)
            },)
            {
                Ok((artist, favorites)) => {
                    name.set_label(&artist.name);
                    set_picture_from_url(artist.image.as_deref(), &cover, super::ArtworkSize::Full);

                    let favorite_tracks = favorites.tracks.into_iter().map(|x| x.id).collect();
                    let owned_playlists: Vec<_> = favorites
                        .playlists
                        .into_iter()
                        .filter(|x| x.is_owned)
                        .map(std::convert::Into::into)
                        .collect();
                    let playlists = super::playlist_submenu(&owned_playlists);

                    top_tracks.load(artist.top_tracks, favorite_tracks, playlists);

                    if !artist.albums.is_empty() {
                        content.append(&section(
                            "Albums",
                            &album_scroller(&artist.albums, &on_open_album),
                        ));
                    }

                    if !artist.singles.is_empty() {
                        content.append(&section(
                            "Singles",
                            &album_scroller(&artist.singles, &on_open_album),
                        ));
                    }

                    if !artist.live.is_empty() {
                        content.append(&section(
                            "Live",
                            &album_scroller(&artist.live, &on_open_album),
                        ));
                    }

                    if !artist.compilations.is_empty() {
                        content.append(&section(
                            "Compilations",
                            &album_scroller(&artist.compilations, &on_open_album),
                        ));
                    }

                    if !artist.similar_artists.is_empty() {
                        content.append(&section(
                            "Similar Artists",
                            &artist_scroller(&artist.similar_artists, &on_open_artist),
                        ));
                    }

                    if let Some(entity) = tracklist_receiver.borrow().current_playing_entity() {
                        top_tracks.update_current_playing(&entity);
                    }

                    stack.set_visible_child_name("content");
                }
                Err(err) => {
                    tracing::error!("Failed to load artist: {err}");
                    stack.set_visible_child_name("content");
                }
            }
        });
    }
}

impl DetailPage for ArtistDetailPage {
    fn page(&self) -> &adw::NavigationPage {
        &self.page
    }

    fn update_current_playing(&self, playing_entity: PlayingEntity) {
        self.top_tracks.update_current_playing(&playing_entity);
    }

    fn detail_type(&self) -> DetailPageType {
        DetailPageType::Artist(self.artist_id)
    }
}

const TOP_TRACKS_STEP: usize = 10;
const TOP_TRACKS_LIMIT: usize = 100;

struct TopTrackItems {
    tracks: Vec<Track>,
    favorites: HashSet<u32>,
    playlists: gio::Menu,
}

struct TopTracks {
    list: gtk::ListBox,
    section: gtk::Box,
    actions: gtk::Box,
    more: gtk::Button,
    less: gtk::Button,
    client: Arc<StreamClient>,
    controls: Controls,
    events: UiEventSender,
    items: RefCell<TopTrackItems>,
    visible: Cell<usize>,
    playing: Cell<Option<u32>>,
}

impl TopTracks {
    fn new(
        list: gtk::ListBox,
        section: gtk::Box,
        controls: Controls,
        client: Arc<StreamClient>,
        events: UiEventSender,
    ) -> Rc<Self> {
        list.add_css_class("artist-top-tracks");
        let more = gtk::Button::with_label("Show more");
        more.add_css_class("artist-top-tracks-more");
        let less = gtk::Button::with_label("Show less");
        less.add_css_class("artist-top-tracks-less");
        let actions = gtk::Box::builder()
            .spacing(8)
            .halign(gtk::Align::Start)
            .margin_start(12)
            .margin_end(12)
            .css_classes(["detail-actions", "design-control-group"])
            .visible(false)
            .build();
        actions.append(&more);
        actions.append(&less);
        section.append(&actions);
        section.set_visible(false);
        let rows = Rc::new(Self {
            list,
            section,
            actions,
            more,
            less,
            client,
            controls,
            events,
            items: RefCell::new(TopTrackItems {
                tracks: Vec::new(),
                favorites: HashSet::new(),
                playlists: gio::Menu::new(),
            }),
            visible: Cell::new(0),
            playing: Cell::new(None),
        });
        let weak = Rc::downgrade(&rows);
        rows.more.connect_clicked(move |_| {
            if let Some(rows) = weak.upgrade() {
                rows.show(rows.visible.get().saturating_add(TOP_TRACKS_STEP));
            }
        });
        let weak = Rc::downgrade(&rows);
        rows.less.connect_clicked(move |_| {
            if let Some(rows) = weak.upgrade() {
                rows.show(TOP_TRACKS_STEP);
            }
        });
        rows
    }

    fn load(&self, mut tracks: Vec<Track>, favorites: HashSet<u32>, playlists: gio::Menu) {
        tracks.truncate(TOP_TRACKS_LIMIT);
        while let Some(row) = self.list.first_child() {
            self.list.remove(&row);
        }
        self.visible.set(0);
        self.section.set_visible(!tracks.is_empty());
        self.items.replace(TopTrackItems {
            tracks,
            favorites,
            playlists,
        });
        self.show(TOP_TRACKS_STEP);
    }

    fn show(&self, requested: usize) {
        let items = self.items.borrow();
        let count = requested.min(items.tracks.len());
        let before = self.visible.replace(count);
        for track in items.tracks.iter().take(count).skip(before) {
            self.list.append(&build_track_row(
                track,
                true,
                false,
                true,
                self.controls.clone(),
                self.client.clone(),
                self.events.clone(),
                &items.favorites,
                &items.playlists,
            ));
        }
        for _ in count..before {
            if let Some(row) = self.list.last_child() {
                self.list.remove(&row);
            }
        }

        let more = count < items.tracks.len();
        let less = count > TOP_TRACKS_STEP;
        // Keep keyboard focus on the remaining action at an endpoint.
        let focus_more = !less && self.less.has_focus();
        let focus_less = !more && self.more.has_focus();
        self.actions.set_visible(more || less);
        self.more.set_visible(more);
        self.less.set_visible(less);
        if focus_more {
            self.more.grab_focus();
        } else if focus_less {
            self.less.grab_focus();
        }
        drop(items);
        self.select_playing();
    }

    fn update_current_playing(&self, entity: &PlayingEntity) {
        let id = match entity {
            PlayingEntity::Track(track) => track.id,
            PlayingEntity::Playlist(playlist) => playlist.track_id,
        };
        self.playing.set(Some(id));
        self.select_playing();
    }

    fn select_playing(&self) {
        let row = self
            .playing
            .get()
            .and_then(|id| {
                self.items
                    .borrow()
                    .tracks
                    .iter()
                    .take(self.visible.get())
                    .position(|track| track.id == id)
            })
            .and_then(|index| i32::try_from(index).ok())
            .and_then(|index| self.list.row_at_index(index));
        self.list.select_row(row.as_ref());
    }
}
