use std::{cell::RefCell, collections::HashSet, rc::Rc, sync::Arc};

use gtk4 as gtk;
use libadwaita as adw;

use adw::NavigationPage;
use controls_module::{
    controls::Controls,
    models::{AlbumSimple, Artist, PlaylistSimple, Track},
    tracklist::PlayingEntity,
};
use gtk::{gio, prelude::*};
use player_module::client::StreamClient;

use crate::{
    UiEventSender,
    ui::{
        album_detail_page::AlbumHeaderInfo, artist_detail_page::ArtistHeaderInfo,
        playlist_detail_page::PlaylistHeaderInfo,
    },
};

pub mod album_detail_page;
pub mod albums_page;
pub mod app_shell;
pub mod appearance;
mod artwork;
use artwork::{ArtworkSize, load_picture};
pub mod artist_detail_page;
pub mod artists_page;
mod design;
pub mod detail_page;
pub mod discover_page;
pub mod favorite_tracks_page;
mod frosted;
pub mod grid_page;
mod header;
mod navigation;
pub mod now_playing_bar;
pub mod playlist_detail_page;
pub mod playlists_page;
pub mod preferences;
pub mod queue;
pub mod search_page;

fn set_picture_from_url(url: Option<&str>, picture: &gtk::Picture, size: ArtworkSize) {
    if let Some(url) = url.filter(|url| !url.is_empty()) {
        load_picture(url, picture, &gio::Cancellable::new(), size);
    }
}

pub fn build_album_tile(album: &AlbumSimple) -> adw::Bin {
    let vbox = gtk::Box::builder()
        .orientation(gtk::Orientation::Vertical)
        .spacing(4)
        .build();

    let cover = gtk::Picture::builder()
        .can_shrink(true)
        .content_fit(gtk::ContentFit::Cover)
        .build();

    set_picture_from_url(Some(&album.image), &cover, ArtworkSize::Tile);
    let placeholder = gtk::Image::from_icon_name("media-optical-symbolic");
    placeholder.set_pixel_size(32);
    placeholder.add_css_class("dim-label");
    let artwork_content = gtk::Overlay::builder().child(&placeholder).build();
    artwork_content.add_overlay(&cover);
    let artwork = gtk::AspectFrame::builder()
        .ratio(1.0)
        .obey_child(false)
        .child(&artwork_content)
        .overflow(gtk::Overflow::Hidden)
        .css_classes(["library-cover"])
        .build();

    // Let the cover determine the tile width and keep metadata at the same baselines.
    let title = gtk::Label::builder()
        .label(&album.title)
        .tooltip_text(&album.title)
        .xalign(0.0)
        .ellipsize(gtk::pango::EllipsizeMode::End)
        .max_width_chars(1)
        .build();

    let artist = gtk::Label::builder()
        .label(&album.artist.name)
        .tooltip_text(&album.artist.name)
        .xalign(0.0)
        .css_classes(vec!["dim-label"])
        .ellipsize(gtk::pango::EllipsizeMode::End)
        .max_width_chars(1)
        .build();

    vbox.append(&artwork);
    vbox.append(&title);
    vbox.append(&artist);

    adw::Bin::builder()
        .child(&vbox)
        .css_classes(["library-tile"])
        .build()
}

pub fn build_playlist_tile(playlist: &PlaylistSimple) -> adw::Bin {
    let cover = gtk::Picture::builder()
        .content_fit(gtk::ContentFit::Contain)
        .build();

    let aspect = gtk::AspectFrame::builder()
        .ratio(1.0)
        .obey_child(false)
        .width_request(200)
        .height_request(200)
        .child(&cover)
        .build();

    set_picture_from_url(playlist.image.as_deref(), &cover, ArtworkSize::Tile);
    let cover_frame = gtk::Frame::builder().child(&aspect).build();
    playlist_tile(playlist, &cover_frame)
}

fn build_editorial_playlist_tile(playlist: &PlaylistSimple) -> adw::Bin {
    let placeholder = gtk::Image::builder()
        .icon_name("view-list-symbolic")
        .pixel_size(32)
        .css_classes(["card", "dim-label"])
        .build();
    let cover = gtk::Picture::builder()
        .content_fit(gtk::ContentFit::Contain)
        .can_shrink(true)
        .visible(false)
        .build();
    let artwork = gtk::Overlay::builder()
        .width_request(232)
        .height_request(132)
        .halign(gtk::Align::Start)
        .css_classes(["discover-playlist-artwork"])
        .child(&placeholder)
        .build();
    artwork.add_overlay(&cover);
    cover.connect_paintable_notify(move |cover| {
        let show_cover = cover
            .paintable()
            .is_some_and(|image| (0.5..=4.0).contains(&image.intrinsic_aspect_ratio()));
        placeholder.set_visible(!show_cover);
        cover.set_visible(show_cover);
    });
    set_picture_from_url(playlist.image.as_deref(), &cover, ArtworkSize::Tile);
    playlist_tile(playlist, &artwork)
}

fn playlist_tile(playlist: &PlaylistSimple, artwork: &impl IsA<gtk::Widget>) -> adw::Bin {
    let vbox = gtk::Box::builder()
        .orientation(gtk::Orientation::Vertical)
        .spacing(6)
        .valign(gtk::Align::Start)
        .build();
    let title = gtk::Label::builder()
        .label(&playlist.title)
        .tooltip_text(&playlist.title)
        .xalign(0.0)
        .wrap(true)
        .wrap_mode(gtk::pango::WrapMode::WordChar)
        .lines(2)
        .ellipsize(gtk::pango::EllipsizeMode::End)
        .max_width_chars(20)
        .build();

    vbox.append(artwork);
    vbox.append(&title);

    adw::Bin::builder()
        .child(&vbox)
        .margin_end(12)
        .margin_bottom(12)
        .margin_top(12)
        .margin_start(12)
        .build()
}

pub fn build_artist_tile(artist: &Artist) -> adw::Bin {
    let vbox = gtk::Box::builder()
        .orientation(gtk::Orientation::Vertical)
        .valign(gtk::Align::End)
        .spacing(6)
        .build();

    let cover = gtk::Picture::builder()
        .content_fit(gtk::ContentFit::Contain)
        .build();

    let aspect = gtk::AspectFrame::builder()
        .ratio(1.0)
        .obey_child(false)
        .width_request(200)
        .height_request(200)
        .child(&cover)
        .build();

    set_picture_from_url(artist.image.as_deref(), &cover, ArtworkSize::Tile);
    let cover_frame = gtk::Frame::builder().child(&aspect).build();

    let title = gtk::Label::builder()
        .label(&artist.name)
        .xalign(0.0)
        .wrap(true)
        .wrap_mode(gtk::pango::WrapMode::WordChar)
        .lines(2)
        .ellipsize(gtk::pango::EllipsizeMode::End)
        .max_width_chars(20)
        .build();

    vbox.append(&cover_frame);
    vbox.append(&title);

    adw::Bin::builder()
        .child(&vbox)
        .margin_end(12)
        .margin_bottom(12)
        .margin_top(12)
        .margin_start(12)
        .build()
}

pub fn clickable_tile<F>(child: &gtk::Widget, on_click: F) -> gtk::Button
where
    F: Fn() + 'static,
{
    let button = gtk::Button::builder()
        .child(child)
        .css_classes(vec!["flat"])
        .focus_on_click(false)
        .has_frame(false)
        .build();

    button.connect_clicked(move |_| on_click());

    button
}

pub(crate) async fn set_track_favorite(
    client: &StreamClient,
    events: &UiEventSender,
    track_id: u32,
    favorite: bool,
) -> bool {
    let result = if favorite {
        client.add_favorite_track(track_id).await
    } else {
        client.remove_favorite_track(track_id).await
    };
    if result.is_err() {
        let _ = events.send(crate::UiEvent::Toast("Could not update favorites.".into()));
        return false;
    }
    let _ = events.send(crate::UiEvent::FavoritesChanged);
    true
}

pub fn format_time(seconds: u32) -> String {
    let m = seconds / 60;
    let s = seconds % 60;
    format!("{m}:{s:02}")
}

pub enum DetailPageType {
    Album(String),
    Artist(u32),
    Playlist(u32),
}

impl DetailPageType {
    pub fn is_album(&self, id: &str) -> bool {
        match self {
            Self::Album(test_id) => test_id == id,
            _ => false,
        }
    }
    pub fn is_artist(&self, id: u32) -> bool {
        match self {
            Self::Artist(test_id) => test_id == &id,
            _ => false,
        }
    }
    pub fn is_playlist(&self, id: u32) -> bool {
        match self {
            Self::Playlist(test_id) => test_id == &id,
            _ => false,
        }
    }
}

pub trait DetailPage {
    fn page(&self) -> &NavigationPage;
    fn update_current_playing(&self, playing_entity: PlayingEntity);
    fn detail_type(&self) -> DetailPageType;
}

pub(super) fn playlist_submenu(playlists: &[PlaylistSimple]) -> gio::Menu {
    let menu = gio::Menu::new();
    if playlists.is_empty() {
        menu.append(Some("No playlists"), None);
    }
    for playlist in playlists {
        let item = gio::MenuItem::new(Some(&playlist.title), None);
        item.set_action_and_target_value(
            Some("track.add-to-playlist"),
            Some(&playlist.id.to_variant()),
        );
        menu.append_item(&item);
    }
    menu.freeze();
    menu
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
    let queued_track = Rc::new(track.clone());
    let track_row_box = gtk::Box::builder()
        .orientation(gtk::Orientation::Horizontal)
        .spacing(12)
        .css_classes(["track-row-content"])
        .build();

    if show_cover {
        let cover = gtk::Picture::builder()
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
        artwork.add_overlay(&cover);
        if track.image.as_ref().is_some_and(|url| !url.is_empty()) {
            let request = Rc::new(RefCell::new(None::<gio::Cancellable>));
            cover.connect_map({
                let track = queued_track.clone();
                let request = request.clone();
                move |cover| {
                    if let Some(url) = track
                        .image
                        .as_deref()
                        .filter(|_| cover.paintable().is_none())
                    {
                        let pending = gio::Cancellable::new();
                        if let Some(previous) = request.replace(Some(pending.clone())) {
                            previous.cancel();
                        }
                        load_picture(url, cover, &pending, ArtworkSize::Track);
                    }
                }
            });
            cover.connect_unmap(move |_| {
                if let Some(pending) = request.take() {
                    pending.cancel();
                }
            });
        }
        track_row_box.append(&artwork);
    } else {
        let number_label = gtk::Label::builder()
            .label(format!("{:>2}", track.number))
            .xalign(0.0)
            .css_classes(vec!["dim-label"])
            .width_chars(3)
            .build();

        track_row_box.append(&number_label);
    }

    let title_label = gtk::Label::builder()
        .label(track.title.clone())
        .tooltip_text(&track.title)
        .xalign(0.0)
        .hexpand(true)
        .ellipsize(gtk::pango::EllipsizeMode::End)
        .build();

    if show_artist || show_album {
        let title_box = gtk::Box::builder()
            .orientation(gtk::Orientation::Vertical)
            .spacing(6)
            .hexpand(true)
            .build();

        title_box.append(&title_label);

        if show_artist && let Some(artist_name) = &track.artist_name {
            let artist_label = gtk::Label::builder()
                .label(artist_name.clone())
                .tooltip_text(artist_name)
                .css_classes(vec!["dim-label"])
                .xalign(0.0)
                .hexpand(true)
                .ellipsize(gtk::pango::EllipsizeMode::End)
                .build();

            title_box.append(&artist_label);
        }

        if show_album && let Some(album_title) = &track.album_title {
            let album_label = gtk::Label::builder()
                .label(album_title.clone())
                .tooltip_text(album_title)
                .css_classes(vec!["dim-label"])
                .xalign(0.0)
                .hexpand(true)
                .ellipsize(gtk::pango::EllipsizeMode::End)
                .build();

            title_box.append(&album_label);
        }

        track_row_box.append(&title_box);
    } else {
        track_row_box.append(&title_label);
    }

    let duration_label = gtk::Label::builder()
        .label(format_time(track.duration_seconds))
        .xalign(1.0)
        .css_classes(vec!["dim-label"])
        .build();

    track_row_box.append(&duration_label);

    let is_favorite = favorite_tracks.contains(&track.id);
    let favorite_label = if is_favorite {
        "Remove from favorites"
    } else {
        "Add to favorites"
    };

    let action_group = gio::SimpleActionGroup::new();

    let add_to_playlist_action =
        gio::SimpleAction::new("add-to-playlist", Some(&u32::static_variant_type()));

    add_to_playlist_action.connect_activate({
        let client = client.clone();
        let events = ui_event_sender.clone();
        let track_id = track.id;

        move |_, parameter| {
            let Some(playlist_id) = parameter.and_then(glib::Variant::get::<u32>) else {
                tracing::warn!("Missing playlist id");
                return;
            };

            glib::MainContext::default().spawn_local({
                let client = client.clone();
                let events = events.clone();

                async move {
                    if client
                        .playlist_add_track(playlist_id, &[track_id])
                        .await
                        .is_ok()
                    {
                        let _ = events.send(crate::UiEvent::PlaylistContentsChanged(playlist_id));
                    } else {
                        let _ =
                            events.send(crate::UiEvent::Toast("Could not update playlist.".into()));
                    }
                }
            });
        }
    });

    action_group.add_action(&add_to_playlist_action);

    let add_to_queue_action = gio::SimpleAction::new("add-to-queue", None);
    add_to_queue_action.set_enabled(track.available);

    add_to_queue_action.connect_activate({
        let controls = controls.clone();
        let track = queued_track.clone();
        move |_, _| controls.add_tracks_to_queue(vec![(*track).clone()])
    });

    action_group.add_action(&add_to_queue_action);

    let toggle_favorite_action = gio::SimpleAction::new("toggle-favorite", None);

    toggle_favorite_action.connect_activate({
        let track_id = track.id;
        move |_, _| {
            let client = client.clone();
            let ui_event_sender = ui_event_sender.clone();
            gtk::glib::spawn_future_local(async move {
                set_track_favorite(&client, &ui_event_sender, track_id, !is_favorite).await;
            });
        }
    });

    action_group.add_action(&toggle_favorite_action);

    let play_next_action = gio::SimpleAction::new("play-next", None);
    play_next_action.set_enabled(track.available);

    play_next_action.connect_activate({
        let controls = controls;
        move |_, _| controls.play_tracks_next(vec![(*queued_track).clone()])
    });

    action_group.add_action(&play_next_action);

    let menu_button = gtk::MenuButton::builder()
        .icon_name("view-more-symbolic")
        .tooltip_text("Track options")
        .valign(gtk::Align::Center)
        .css_classes(vec!["flat"])
        .build();

    if !gtk::IconTheme::for_display(&menu_button.display()).has_icon("view-more-symbolic") {
        menu_button.set_label("Options");
    }
    menu_button.insert_action_group("track", Some(&action_group));
    menu_button.set_create_popup_func({
        let playlists = playlists.clone();
        move |button| {
            let menu = gio::Menu::new();
            menu.append(Some("Play next"), Some("track.play-next"));
            menu.append(Some("Add to queue"), Some("track.add-to-queue"));
            let collection = gio::Menu::new();
            collection.append(Some(favorite_label), Some("track.toggle-favorite"));
            collection.append_submenu(Some("Add to playlist"), &playlists);
            menu.append_section(None, &collection);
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
    });

    track_row_box.append(&menu_button);

    gtk::ListBoxRow::builder()
        .child(&track_row_box)
        .css_classes(["media-track-row"])
        .activatable(true)
        .selectable(true)
        .build()
}

fn section(title: &str, content: &gtk::Widget) -> gtk::Box {
    let title = gtk::Label::builder()
        .label(title)
        .css_classes(["title-3"])
        .halign(gtk::Align::Start)
        .build();

    let box_ = gtk::Box::builder()
        .orientation(gtk::Orientation::Vertical)
        .spacing(8)
        .margin_top(12)
        .build();

    box_.append(&title);
    box_.append(content);

    box_
}

fn album_scroller(
    albums: &[AlbumSimple],
    on_open_album: &Rc<dyn Fn(AlbumHeaderInfo)>,
) -> gtk::Widget {
    let box_ = gtk::Box::builder()
        .orientation(gtk::Orientation::Horizontal)
        .spacing(12)
        .margin_top(6)
        .margin_bottom(6)
        .build();

    for album in albums {
        let tile = build_album_tile(album).upcast();

        let album_id = album.id.clone();
        let on_open = on_open_album.clone();

        let button = clickable_tile(&tile, move || {
            on_open(AlbumHeaderInfo {
                id: album_id.clone(),
            });
        });

        box_.append(&button);
    }

    let scroller = gtk::ScrolledWindow::builder()
        .hscrollbar_policy(gtk::PolicyType::Automatic)
        .vscrollbar_policy(gtk::PolicyType::Never)
        .child(&box_)
        .build();

    scroller.upcast()
}

fn artist_scroller(
    artists: &[Artist],
    on_open_artist: &Rc<dyn Fn(ArtistHeaderInfo)>,
) -> gtk::Widget {
    let box_ = gtk::Box::builder()
        .orientation(gtk::Orientation::Horizontal)
        .spacing(12)
        .margin_top(6)
        .margin_bottom(6)
        .build();

    for artist in artists {
        let tile = build_artist_tile(artist).upcast();

        let artist_id = artist.id;
        let on_open = on_open_artist.clone();

        let button = clickable_tile(&tile, move || {
            on_open(ArtistHeaderInfo { id: artist_id });
        });

        box_.append(&button);
    }

    let scroller = gtk::ScrolledWindow::builder()
        .hscrollbar_policy(gtk::PolicyType::Automatic)
        .vscrollbar_policy(gtk::PolicyType::Never)
        .child(&box_)
        .build();

    scroller.upcast()
}

fn playlist_scroller(
    playlists: &[PlaylistSimple],
    on_open_playlist: &Rc<dyn Fn(PlaylistHeaderInfo)>,
    build_tile: fn(&PlaylistSimple) -> adw::Bin,
) -> gtk::Widget {
    let row = gtk::Box::builder()
        .orientation(gtk::Orientation::Horizontal)
        .spacing(12)
        .margin_top(6)
        .margin_bottom(6)
        .build();

    for playlist in playlists {
        let tile = build_tile(playlist).upcast();
        let id = playlist.id;

        let on_open = on_open_playlist.clone();

        let button = clickable_tile(&tile, move || {
            on_open(PlaylistHeaderInfo { id });
        });

        row.append(&button);
    }

    let scroller = gtk::ScrolledWindow::builder()
        .hscrollbar_policy(gtk::PolicyType::Automatic)
        .vscrollbar_policy(gtk::PolicyType::Never)
        .child(&row)
        .build();

    scroller.upcast()
}
