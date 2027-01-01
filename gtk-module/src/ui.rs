use std::rc::Rc;

use gtk4 as gtk;
use libadwaita as adw;

use adw::NavigationPage;
use controls_module::{
    models::{AlbumSimple, Artist, PlaylistSimple},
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
mod audio_quality;
use artwork::{ArtworkSize, load_picture};
pub mod artist_detail_page;
pub mod artists_page;
mod design;
pub mod detail_page;
pub mod discover_page;
pub mod favorite_tracks_page;
mod frosted;
mod fusion;
pub mod grid_page;
mod header;
mod navigation;
pub mod now_playing_bar;
pub mod playlist_detail_page;
pub mod playlists_page;
pub mod preferences;
pub mod queue;
pub mod search_page;
mod track_row;

fn set_picture_from_url(url: Option<&str>, picture: &gtk::Picture, size: ArtworkSize) {
    if let Some(url) = url.filter(|url| !url.is_empty()) {
        load_picture(url, picture, &gio::Cancellable::new(), size);
    }
}

pub fn build_album_tile(album: &AlbumSimple) -> adw::Bin {
    album_tile(album, false)
}

fn album_tile(album: &AlbumSimple, discover: bool) -> adw::Bin {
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
    if discover {
        artwork.set_halign(gtk::Align::Start);
        title.add_css_class("discover-album-title");
        frosted::observe_window(&title, {
            let title = title.downgrade();
            move |window| {
                if let Some(title) = title.upgrade() {
                    let wrap = window.has_css_class("glass-family")
                        && !window.has_css_class("viewport-shelves");
                    title.set_wrap(wrap);
                    title.set_yalign(if wrap { 0.0 } else { 0.5 });
                    title.set_wrap_mode(gtk::pango::WrapMode::WordChar);
                    title.set_lines(if wrap { 2 } else { 1 });
                }
            }
        });
    }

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
        .halign(gtk::Align::Start)
        .overflow(gtk::Overflow::Hidden)
        .css_classes(["discover-playlist-artwork"])
        .child(&placeholder)
        .build();
    let placement = gtk::AspectFrame::builder()
        .obey_child(false)
        .visible(false)
        .child(&cover)
        .build();
    artwork.add_overlay(&placement);
    frosted::observe_window(
        &placement,
        gtk::glib::clone!(
            #[weak]
            placement,
            move |window| {
                placement.set_xalign(if window.has_css_class("fusion-style") {
                    if placement.direction() == gtk::TextDirection::Rtl {
                        1.0
                    } else {
                        0.0
                    }
                } else {
                    0.5
                });
            }
        ),
    );
    cover.connect_paintable_notify(gtk::glib::clone!(
        #[weak]
        placement,
        move |cover| {
            let ratio = cover
                .paintable()
                .map(|image| image.intrinsic_aspect_ratio());
            let ratio = ratio.filter(|ratio| (0.5..=4.0).contains(ratio));
            if let Some(ratio) = ratio.and_then(num_traits::cast) {
                placement.set_ratio(ratio);
            }
            placeholder.set_visible(ratio.is_none());
            placement.set_visible(ratio.is_some());
            cover.set_visible(ratio.is_some());
        }
    ));
    set_picture_from_url(playlist.image.as_deref(), &cover, ArtworkSize::Tile);
    let tile = playlist_tile(playlist, &artwork);
    tile.add_css_class("discover-editorial-tile");
    tile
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

pub use track_row::build_track_row;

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
    album_shelf(albums, on_open_album, false).upcast()
}

fn album_shelf(
    albums: &[AlbumSimple],
    on_open_album: &Rc<dyn Fn(AlbumHeaderInfo)>,
    discover: bool,
) -> gtk::ScrolledWindow {
    let box_ = gtk::Box::builder()
        .orientation(gtk::Orientation::Horizontal)
        .spacing(12)
        .margin_top(6)
        .margin_bottom(6)
        .build();

    for album in albums {
        let tile = album_tile(album, discover).upcast();

        let album_id = album.id.clone();
        let on_open = on_open_album.clone();

        let button = clickable_tile(&tile, move || {
            on_open(AlbumHeaderInfo::new(album_id.clone()));
        });

        box_.append(&button);
    }

    let scroller = gtk::ScrolledWindow::builder()
        .hscrollbar_policy(gtk::PolicyType::Automatic)
        .vscrollbar_policy(gtk::PolicyType::Never)
        .child(&box_)
        .build();
    if discover {
        scroller.add_css_class("discover-album-shelf");
    }

    scroller
}

fn use_filter_icon(entry: &gtk::SearchEntry) {
    // GtkSearchEntry has no public icon-name property. Change only the
    // decorative search image when present. Leave the separate clear
    // affordance and editable widget untouched.
    for child in std::iter::successors(entry.first_child(), WidgetExt::next_sibling) {
        if let Ok(image) = child.downcast::<gtk::Image>()
            && image.icon_name().as_deref() == Some("system-search-symbolic")
        {
            image.set_icon_name(Some("qobine-filter-symbolic"));
            break;
        }
    }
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
) -> gtk::ScrolledWindow {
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

    gtk::ScrolledWindow::builder()
        .hscrollbar_policy(gtk::PolicyType::Automatic)
        .vscrollbar_policy(gtk::PolicyType::Never)
        .child(&row)
        .build()
}
