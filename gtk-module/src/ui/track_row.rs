use std::{cell::RefCell, collections::HashSet, rc::Rc, sync::Arc};

use controls_module::{controls::Controls, models::Track};
use gtk::{gio, glib, prelude::*};
use gtk4 as gtk;
use player_module::client::StreamClient;

use crate::{
    UiEvent, UiEventSender,
    ui::{
        album_detail_page::AlbumHeaderInfo,
        artist_detail_page::ArtistHeaderInfo,
        artwork::{ArtworkSize, load_picture},
        format_time, set_track_favorite,
    },
};

#[derive(Clone)]
pub(super) struct DetailLinks {
    pub album: Rc<dyn Fn(AlbumHeaderInfo)>,
    pub artist: Rc<dyn Fn(ArtistHeaderInfo)>,
}

struct Binding {
    track: Rc<Track>,
    favorite: bool,
}

type BoundTrack = Rc<RefCell<Option<Binding>>>;
type CoverRequest = Rc<RefCell<Option<gio::Cancellable>>>;

pub(super) struct TrackRow {
    root: gtk::Box,
    title: gtk::Label,
    artist: Option<gtk::Label>,
    album: Option<gtk::Label>,
    number: Option<gtk::Label>,
    duration: gtk::Label,
    cover: Option<gtk::Picture>,
    menu: gtk::MenuButton,
    actions: gio::SimpleActionGroup,
    bound: BoundTrack,
    cover_request: CoverRequest,
}

impl TrackRow {
    pub fn new(
        show_cover: bool,
        show_artist: bool,
        show_album: bool,
        controls: Controls,
        client: Arc<StreamClient>,
        events: UiEventSender,
        playlists: Rc<RefCell<gio::Menu>>,
        links: Option<DetailLinks>,
    ) -> Self {
        let root = gtk::Box::builder()
            .orientation(gtk::Orientation::Horizontal)
            .spacing(12)
            .css_classes(["track-row-content"])
            .build();
        if !show_cover {
            root.add_css_class("track-row-plain");
        }
        let bound = BoundTrack::default();
        let cover_request = CoverRequest::default();
        let mut cover = None;
        let mut number = None;
        if show_cover {
            let picture = gtk::Picture::builder()
                .can_shrink(true)
                .content_fit(gtk::ContentFit::Cover)
                .build();
            let placeholder = gtk::Image::from_icon_name("audio-x-generic-symbolic");
            placeholder.add_css_class("dim-label");
            let artwork = gtk::Overlay::builder()
                .child(&placeholder)
                .css_classes(["track-list-cover"])
                .overflow(gtk::Overflow::Hidden)
                .valign(gtk::Align::Center)
                .build();
            artwork.add_overlay(&picture);
            picture.connect_map({
                let bound = bound.clone();
                let request = cover_request.clone();
                move |picture| start_cover(picture, &bound, &request)
            });
            picture.connect_unmap({
                let request = cover_request.clone();
                move |_| cancel_cover(&request)
            });
            root.append(&artwork);
            cover = Some(picture);
        } else {
            let label = gtk::Label::builder()
                .xalign(0.0)
                .css_classes(["dim-label"])
                .width_chars(3)
                .build();
            root.append(&label);
            number = Some(label);
        }

        let title = text_label();
        let artist = show_artist.then(metadata_label);
        let album = show_album.then(metadata_label);
        if show_artist || show_album {
            let text = gtk::Box::builder()
                .orientation(gtk::Orientation::Vertical)
                .spacing(6)
                .hexpand(true)
                .build();
            text.append(&title);
            for label in artist.iter().chain(album.iter()) {
                text.append(label);
            }
            root.append(&text);
        } else {
            root.append(&title);
        }
        let duration = gtk::Label::builder()
            .xalign(1.0)
            .css_classes(["dim-label"])
            .build();
        root.append(&duration);

        let menu = gtk::MenuButton::builder()
            .icon_name("view-more-symbolic")
            .tooltip_text("Track options")
            .valign(gtk::Align::Center)
            .css_classes(["flat"])
            .build();
        menu.update_property(&[gtk::accessible::Property::Label("Track options")]);
        if !gtk::IconTheme::for_display(&menu.display()).has_icon("view-more-symbolic") {
            menu.set_label("Options");
        }
        let actions = track_actions(&bound, controls, client, events, links);
        menu.insert_action_group("track", Some(&actions));
        menu.set_create_popup_func({
            let bound = bound.clone();
            let actions = actions.clone();
            move |button| {
                if let Some(binding) = bound.borrow().as_ref() {
                    open_menu(button, binding.favorite, &playlists.borrow(), &actions);
                }
            }
        });
        root.append(&menu);

        Self {
            root,
            title,
            artist,
            album,
            number,
            duration,
            cover,
            menu,
            actions,
            bound,
            cover_request,
        }
    }

    pub const fn widget(&self) -> &gtk::Box {
        &self.root
    }

    pub fn bind(&self, track: Rc<Track>, favorite: bool) {
        self.unbind();
        set_text(&self.title, Some(&track.title));
        if let Some(label) = &self.artist {
            set_text(label, track.artist_name.as_deref());
        }
        if let Some(label) = &self.album {
            set_text(label, track.album_title.as_deref());
        }
        if let Some(number) = &self.number {
            number.set_label(&format!("{:>2}", track.number));
        }
        self.duration
            .set_label(&format_time(track.duration_seconds));
        for action in ["play-next", "add-to-queue"] {
            self.enable(action, track.available);
        }
        self.enable("open-album", track.album_id.is_some());
        self.enable("open-artist", track.artist_id.is_some());
        self.bound.replace(Some(Binding { track, favorite }));
        if let Some(cover) = &self.cover
            && cover.is_mapped()
        {
            start_cover(cover, &self.bound, &self.cover_request);
        }
    }

    pub fn unbind(&self) {
        self.bound.take();
        self.menu.popdown();
        self.menu.set_popover(None::<&gtk::Popover>);
        cancel_cover(&self.cover_request);
        if let Some(cover) = &self.cover {
            cover.set_paintable(None::<&gtk::gdk::Paintable>);
        }
        for label in [&self.title, &self.duration]
            .into_iter()
            .chain(self.artist.iter())
            .chain(self.album.iter())
            .chain(self.number.iter())
        {
            label.set_label("");
            label.set_tooltip_text(None);
        }
        self.set_current(None);
    }

    pub fn set_current(&self, current: Option<u32>) {
        let bound = self.bound.borrow();
        let playing = bound
            .as_ref()
            .is_some_and(|binding| current == Some(binding.track.id));
        if playing {
            self.root.add_css_class("current-track");
        } else {
            self.root.remove_css_class("current-track");
        }
    }

    fn enable(&self, name: &str, enabled: bool) {
        if let Some(action) = self
            .actions
            .lookup_action(name)
            .and_downcast::<gio::SimpleAction>()
        {
            action.set_enabled(enabled);
        }
    }
}

fn text_label() -> gtk::Label {
    gtk::Label::builder()
        .xalign(0.0)
        .hexpand(true)
        .ellipsize(gtk::pango::EllipsizeMode::End)
        .build()
}

fn metadata_label() -> gtk::Label {
    let label = text_label();
    label.add_css_class("dim-label");
    label
}

fn set_text(label: &gtk::Label, text: Option<&str>) {
    label.set_label(text.unwrap_or_default());
    label.set_tooltip_text(text);
    label.set_visible(text.is_some());
}

fn cancel_cover(request: &CoverRequest) {
    if let Some(pending) = request.take() {
        pending.cancel();
    }
}

fn start_cover(picture: &gtk::Picture, bound: &BoundTrack, request: &CoverRequest) {
    if picture.paintable().is_some() {
        return;
    }
    let bound = bound.borrow();
    let Some(url) = bound
        .as_ref()
        .and_then(|binding| binding.track.image.as_deref())
        .filter(|url| !url.is_empty())
    else {
        return;
    };
    cancel_cover(request);
    let pending = gio::Cancellable::new();
    request.replace(Some(pending.clone()));
    load_picture(url, picture, &pending, ArtworkSize::Track);
}

fn track_actions(
    bound: &BoundTrack,
    controls: Controls,
    client: Arc<StreamClient>,
    events: UiEventSender,
    links: Option<DetailLinks>,
) -> gio::SimpleActionGroup {
    let group = gio::SimpleActionGroup::new();
    let add_to_playlist =
        gio::SimpleAction::new("add-to-playlist", Some(&u32::static_variant_type()));
    add_to_playlist.connect_activate({
        let bound = bound.clone();
        let client = client.clone();
        let events = events.clone();
        move |_, parameter| {
            let Some(playlist_id) = parameter.and_then(glib::Variant::get::<u32>) else {
                return;
            };
            let Some(track_id) = bound.borrow().as_ref().map(|binding| binding.track.id) else {
                return;
            };
            let client = client.clone();
            let events = events.clone();
            glib::spawn_future_local(async move {
                if client
                    .playlist_add_track(playlist_id, &[track_id])
                    .await
                    .is_ok()
                {
                    let _ = events.send(UiEvent::PlaylistContentsChanged(playlist_id));
                } else {
                    let _ = events.send(UiEvent::Toast("Could not update playlist.".into()));
                }
            });
        }
    });
    group.add_action(&add_to_playlist);

    let favorite = gio::SimpleAction::new("toggle-favorite", None);
    favorite.connect_activate({
        let bound = bound.clone();
        move |_, _| {
            let Some((id, favorite)) = bound.borrow().as_ref().map(|b| (b.track.id, !b.favorite))
            else {
                return;
            };
            let client = client.clone();
            let events = events.clone();
            glib::spawn_future_local(async move {
                set_track_favorite(&client, &events, id, favorite).await;
            });
        }
    });
    group.add_action(&favorite);

    let queue_actions: [(&str, fn(&Controls, Vec<Track>), Controls); 2] = [
        ("play-next", Controls::play_tracks_next, controls.clone()),
        ("add-to-queue", Controls::add_tracks_to_queue, controls),
    ];
    for (name, action, controls) in queue_actions {
        let queue = gio::SimpleAction::new(name, None);
        queue.connect_activate({
            let bound = bound.clone();
            move |_, _| {
                if let Some(binding) = bound.borrow().as_ref() {
                    action(&controls, vec![(*binding.track).clone()]);
                }
            }
        });
        group.add_action(&queue);
    }

    if let Some(links) = links {
        let album = gio::SimpleAction::new("open-album", None);
        album.connect_activate({
            let bound = bound.clone();
            move |_, _| {
                let id = bound
                    .borrow()
                    .as_ref()
                    .and_then(|b| b.track.album_id.clone());
                if let Some(id) = id {
                    (links.album)(AlbumHeaderInfo::new(id));
                }
            }
        });
        group.add_action(&album);
        let artist = gio::SimpleAction::new("open-artist", None);
        artist.connect_activate({
            let bound = bound.clone();
            move |_, _| {
                let id = bound.borrow().as_ref().and_then(|b| b.track.artist_id);
                if let Some(id) = id {
                    (links.artist)(ArtistHeaderInfo { id });
                }
            }
        });
        group.add_action(&artist);
    }
    group
}

fn open_menu(
    button: &gtk::MenuButton,
    favorite: bool,
    playlists: &gio::Menu,
    actions: &gio::SimpleActionGroup,
) {
    let menu = gio::Menu::new();
    menu.append(Some("Play next"), Some("track.play-next"));
    menu.append(Some("Add to queue"), Some("track.add-to-queue"));
    let collection = gio::Menu::new();
    let favorite_label = if favorite {
        "Remove from favorites"
    } else {
        "Add to favorites"
    };
    collection.append(Some(favorite_label), Some("track.toggle-favorite"));
    collection.append_submenu(Some("Add to playlist"), playlists);
    menu.append_section(None, &collection);
    let navigation = gio::Menu::new();
    for (name, title) in [("open-album", "Open album"), ("open-artist", "Open artist")] {
        if actions
            .lookup_action(name)
            .is_some_and(|action| action.is_enabled())
        {
            navigation.append(Some(title), Some(&format!("track.{name}")));
        }
    }
    if navigation.n_items() > 0 {
        menu.append_section(None, &navigation);
    }

    let popover = gtk::PopoverMenu::from_model(Some(&menu));
    let button_ref = button.downgrade();
    popover.connect_closed(move |popover| {
        let button = button_ref.clone();
        let popover = popover.downgrade();
        glib::idle_add_local_once(move || {
            if let (Some(button), Some(popover)) = (button.upgrade(), popover.upgrade())
                && !popover.is_visible()
                && button.popover().as_ref() == Some(popover.upcast_ref())
            {
                button.set_popover(None::<&gtk::Popover>);
            }
        });
    });
    button.set_popover(Some(&popover));
}

pub fn build_track_row(
    track: &Track,
    show_cover: bool,
    show_artist: bool,
    show_album: bool,
    controls: Controls,
    client: Arc<StreamClient>,
    ui_event_sender: UiEventSender,
    favorite_tracks: &HashSet<u32>,
    playlists: &gio::Menu,
) -> gtk::ListBoxRow {
    let row = TrackRow::new(
        show_cover,
        show_artist,
        show_album,
        controls,
        client,
        ui_event_sender,
        Rc::new(RefCell::new(playlists.clone())),
        None,
    );
    row.bind(Rc::new(track.clone()), favorite_tracks.contains(&track.id));
    gtk::ListBoxRow::builder()
        .child(row.widget())
        .css_classes(["media-track-row"])
        .activatable(true)
        .selectable(true)
        .build()
}
