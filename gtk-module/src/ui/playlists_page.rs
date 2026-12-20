use std::rc::Rc;

use controls_module::models::PlaylistSimple;
use glib::object::Cast;
use gtk4 as gtk;

use crate::ui::build_playlist_tile;
use crate::ui::frosted::playlist_card;
use crate::ui::grid_page::GridPage;
use crate::ui::playlist_detail_page::PlaylistHeaderInfo;

pub type PlaylistsPage = GridPage<PlaylistSimple>;

pub fn new_playlists_page(on_open: Rc<dyn Fn(PlaylistHeaderInfo)>) -> PlaylistsPage {
    let matches_query =
        |playlist: &PlaylistSimple, query: &str| playlist.title.to_lowercase().contains(query);

    let build_tile = |playlist: &PlaylistSimple| build_playlist_tile(playlist).upcast();

    let alphabetical_compare = |a: &PlaylistSimple, b: &PlaylistSimple| {
        a.title.to_lowercase().cmp(&b.title.to_lowercase())
    };

    let on_activate = {
        let on_open = on_open.clone();
        move |playlist: &PlaylistSimple| on_open(PlaylistHeaderInfo { id: playlist.id })
    };

    GridPage::new(
        1,
        10,
        gtk::Align::End,
        matches_query,
        alphabetical_compare,
        build_tile,
        on_activate,
    )
    .with_gallery(move |playlist| {
        let id = playlist.id;
        let open = on_open.clone();
        playlist_card(playlist, false, move || open(PlaylistHeaderInfo { id })).upcast()
    })
}
