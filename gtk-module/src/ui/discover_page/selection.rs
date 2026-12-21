use std::rc::Rc;

use gtk::{gio, glib, prelude::*};
use gtk4 as gtk;

use super::{
    DiscoverPage, Editorial, GenrePlaylistSlug, PlaylistSimple, Request, album_section,
    build_editorial_playlist_tile, build_shelf, clear, heading, playlist_scroller, status,
};

impl DiscoverPage {
    pub(super) fn load_editorial(self: &Rc<Self>) {
        if self.selection_loaded.get() {
            return;
        }
        let genre = self.selected_genre.get();
        if genre.is_none() {
            if let Some(catalog) = self.catalog.borrow().as_ref() {
                self.render_editorial(catalog);
            } else {
                self.load_catalog();
                if self.pending.borrow().contains_key(&Request::Catalog) {
                    status(&self.selection_releases, "Loading editorial albums…");
                } else {
                    self.failure(
                        &self.selection_releases,
                        "Could not load editorial albums.",
                        Request::Catalog,
                        Self::load_catalog,
                    );
                }
            }
            return;
        }
        let client = self.client.clone();
        if self.request(
            Request::Editorial,
            async move { client.discover_page(genre).await },
            |page, result| match result {
                Ok(editorial) => page.render_editorial(&editorial),
                Err(_) => page.failure(
                    &page.selection_releases,
                    "Could not load editorial albums.",
                    Request::Editorial,
                    Self::load_editorial,
                ),
            },
        ) {
            status(&self.selection_releases, "Loading editorial albums…");
        }
    }

    pub(super) fn render_editorial(self: &Rc<Self>, editorial: &Editorial) {
        self.selection_loaded.set(true);
        clear(&self.selection_releases);
        clear(&self.selection_editorial);
        if !album_section(
            &self.selection_releases,
            "New releases",
            "discover-selection-releases",
            &editorial.new_releases,
            &self.on_open_album,
            None,
        ) {
            status(
                &self.selection_releases,
                "No new releases in this selection.",
            );
        }
        for (title, id, albums) in [
            (
                "Essential Discography",
                "discover-essential",
                &editorial.ideal_discography,
            ),
            (
                "Qobuzissime",
                "discover-qobuzissime",
                &editorial.qobuzissims,
            ),
            (
                "Album of the week",
                "discover-album-of-week",
                &editorial.album_of_the_week,
            ),
            ("Press Accolades", "discover-press", &editorial.press_awards),
            (
                "Most streamed",
                "discover-most-streamed",
                &editorial.most_streamed,
            ),
        ] {
            album_section(
                &self.selection_editorial,
                title,
                id,
                albums,
                &self.on_open_album,
                None,
            );
        }
        self.playlist_tags.replace(editorial.playlists_tags.clone());
        self.update_tag_filter();
    }

    pub(super) fn load_playlists(self: &Rc<Self>) {
        let filter = GenrePlaylistSlug {
            genre_id: self.selected_genre.get(),
            playlist_slug: self.selected_tag.borrow().clone(),
        };
        let client = self.client.clone();
        if self.request(
            Request::Playlists,
            async move { client.genre_playlists(filter).await },
            |page, result| {
                if let Ok(playlists) = result {
                    page.render_playlists(&playlists);
                } else {
                    page.failure(
                        &page.selection_playlists,
                        "Could not load editorial playlists.",
                        Request::Playlists,
                        Self::load_playlists,
                    );
                    page.add_playlist_filter();
                }
            },
        ) {
            status(&self.selection_playlists, "Loading editorial playlists…");
            self.add_playlist_filter();
        }
    }

    fn add_playlist_filter(&self) {
        if let Some(parent) = self.tag_filter.parent().and_downcast::<gtk::Box>() {
            parent.remove(&self.tag_filter);
        }
        let row = gtk::Box::new(gtk::Orientation::Horizontal, 8);
        let title = heading("Playlists", "title-2");
        title.set_hexpand(true);
        row.append(&title);
        row.append(&self.tag_filter);
        self.selection_playlists.prepend(&row);
    }

    pub(super) fn render_playlists(&self, playlists: &[PlaylistSimple]) {
        if let Some(parent) = self.tag_filter.parent().and_downcast::<gtk::Box>() {
            parent.remove(&self.tag_filter);
        }
        clear(&self.selection_playlists);
        self.selection_playlists
            .add_css_class("discover-editorial-playlists");
        if playlists.is_empty() {
            status(
                &self.selection_playlists,
                "No editorial playlists in this selection.",
            );
            self.add_playlist_filter();
            return;
        }
        let row = playlist_scroller(
            playlists,
            &self.on_open_playlist,
            build_editorial_playlist_tile,
        );
        row.add_css_class("discover-banner-shelf");
        self.selection_playlists.append(&build_shelf(
            &heading("Playlists", "title-2"),
            &row,
            Some(&self.tag_filter),
            None,
        ));
        self.selection_playlists.set_visible(true);
    }

    pub(super) fn update_genre_filter(self: &Rc<Self>) {
        let mut options = vec![("All genres".to_owned(), String::new())];
        if let Some(genres) = self.genres.borrow().as_ref() {
            options.extend(
                genres
                    .iter()
                    .map(|genre| (genre.name.clone(), genre.id.to_string())),
            );
        }
        let selected = self
            .selected_genre
            .get()
            .map_or_else(String::new, |id| id.to_string());
        self.filter_menu(&self.genre_filter, &options, &selected, |page, value| {
            let genre = value.parse::<u32>().ok();
            if page.selected_genre.replace(genre) == genre {
                return;
            }
            page.selection_loaded.set(false);
            page.selected_tag.take();
            page.playlist_tags.borrow_mut().clear();
            page.invalidate(Request::Editorial);
            page.invalidate(Request::Playlists);
            clear(&page.selection_editorial);
            page.update_genre_filter();
            page.update_tag_filter();
            page.load_editorial();
            page.load_playlists();
        });
    }

    pub(super) fn update_tag_filter(self: &Rc<Self>) {
        let mut options = vec![("All playlists".to_owned(), String::new())];
        options.extend(
            self.playlist_tags
                .borrow()
                .iter()
                .map(|tag| (tag.name.clone(), tag.slug.clone())),
        );
        self.filter_menu(
            &self.tag_filter,
            &options,
            self.selected_tag.borrow().as_deref().unwrap_or_default(),
            |page, value| {
                let tag = (!value.is_empty()).then_some(value);
                if *page.selected_tag.borrow() == tag {
                    return;
                }
                page.selected_tag.replace(tag);
                page.invalidate(Request::Playlists);
                page.update_tag_filter();
                page.load_playlists();
            },
        );
    }

    fn filter_menu(
        self: &Rc<Self>,
        button: &gtk::MenuButton,
        options: &[(String, String)],
        selected: &str,
        apply: impl Fn(&Rc<Self>, String) + 'static,
    ) {
        let menu = gio::Menu::new();
        for (label, key) in options {
            let item = gio::MenuItem::new(Some(label), None);
            item.set_action_and_target_value(Some("discover.filter"), Some(&key.to_variant()));
            menu.append_item(&item);
        }
        let action = gio::SimpleAction::new_stateful(
            "filter",
            Some(&String::static_variant_type()),
            &selected.to_variant(),
        );
        let page = Rc::downgrade(self);
        action.connect_activate(move |_, value| {
            if let (Some(page), Some(value)) =
                (page.upgrade(), value.and_then(glib::Variant::get::<String>))
            {
                apply(&page, value);
            }
        });
        let group = gio::SimpleActionGroup::new();
        group.add_action(&action);
        let popover = gtk::PopoverMenu::from_model(Some(&menu));
        popover.insert_action_group("discover", Some(&group));
        let label = options
            .iter()
            .find(|(_, key)| key == selected)
            .or_else(|| options.first())
            .map_or("", |(label, _)| label);
        button.set_label(label);
        button.set_tooltip_text(Some(label));
        button.set_popover(Some(&popover));
        button.set_sensitive(options.len() > 1);
    }

    pub(super) fn load_genres(self: &Rc<Self>) {
        let client = self.client.clone();
        if self.request(
            Request::Genres,
            async move { client.genres().await },
            |page, result| {
                clear(&page.genres_status);
                match result {
                    Ok(genres) => {
                        page.genres.replace(Some(genres));
                        page.update_genre_filter();
                    }
                    Err(_) => page.failure(
                        &page.genres_status,
                        "Could not load genre filters.",
                        Request::Genres,
                        Self::load_genres,
                    ),
                }
                page.render_preferences();
            },
        ) {
            status(&self.genres_status, "Loading genres…");
        }
    }
}
