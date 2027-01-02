use std::{collections::BTreeSet, rc::Rc};

use controls_module::models::Genre;
use gtk::prelude::*;
use gtk4 as gtk;

use super::{DiscoverPage, Request, album_section, clear, column, first, note, status};

impl DiscoverPage {
    pub(super) fn load_preferences(self: &Rc<Self>) {
        let Some(account) = self.account.get() else {
            return;
        };
        let database = self.database.clone();
        if self.request(
            Request::Preferences,
            async move { database.discover_genres(account).await },
            |page, result| match result {
                Ok(genres) => {
                    page.preferences.replace(Some(genres));
                    page.render_preferences();
                }
                Err(_) => page.failure(
                    &page.preference_status,
                    "Could not load your preferred genres.",
                    Request::Preferences,
                    Self::load_preferences,
                ),
            },
        ) {
            status(&self.preference_status, "Loading preferred genres…");
        }
    }

    pub(super) fn render_preferences(self: &Rc<Self>) {
        self.preferences_button.set_sensitive(false);
        self.preferences_button.set_popover(None::<&gtk::Popover>);
        clear(&self.preferred_genres);
        let preferences = self.preferences.borrow();
        let genres = self.genres.borrow();
        let (Some(preferences), Some(genres)) = (preferences.as_ref(), genres.as_ref()) else {
            if preferences.is_some()
                && self.requested.borrow().contains(&Request::Genres)
                && !self.pending.borrow().contains_key(&Request::Genres)
            {
                self.failure(
                    &self.preference_status,
                    "Could not load genres.",
                    Request::Genres,
                    Self::load_genres,
                );
            }
            return;
        };

        clear(&self.preference_status);
        let choices = gtk::FlowBox::builder()
            .selection_mode(gtk::SelectionMode::None)
            .halign(gtk::Align::Start)
            .max_children_per_line(4)
            .column_spacing(6)
            .row_spacing(6)
            .build();
        choices.update_property(&[gtk::accessible::Property::Label("Saved genres")]);
        let mut group = None;
        for genre in genres
            .iter()
            .filter(|genre| preferences.contains(&genre.id))
        {
            let button = gtk::ToggleButton::builder()
                .label(&genre.name)
                .halign(gtk::Align::Start)
                .build();
            if let Some(first) = group.as_ref() {
                button.set_group(Some(first));
            } else {
                group = Some(button.clone());
            }
            button.set_active(self.preferred_genre.get() == Some(genre.id));
            button.add_css_class("discover-genre-chip");
            button.set_tooltip_text(Some(&format!("Browse Qobuz releases in {}", genre.name)));
            let genre = genre.clone();
            let page = Rc::downgrade(self);
            button.connect_clicked(move |button| {
                button.set_active(true);
                if let Some(page) = page.upgrade() {
                    page.browse_preferred_genre(&genre);
                }
            });
            choices.append(&button);
        }
        if choices.first_child().is_some() {
            self.preferred_genres.append(&choices);
            self.preferred_genres.set_visible(true);
        }
        self.preferences_button.set_sensitive(true);
        self.preferences_button
            .set_popover(Some(&self.preference_editor(genres, preferences)));
    }

    fn preference_editor(
        self: &Rc<Self>,
        genres: &[Genre],
        preferences: &BTreeSet<u32>,
    ) -> gtk::Popover {
        let editor = column(8);
        editor.append(&super::heading("Preferred genres", "heading"));
        let description = note("Saved only on this device for your account.");
        editor.append(&description);
        let checks = column(4);
        let mut options = Vec::new();
        for genre in genres {
            let button = gtk::CheckButton::with_label(&genre.name);
            button.set_active(preferences.contains(&genre.id));
            checks.append(&button);
            options.push((genre.id, button));
        }
        let scroll = gtk::ScrolledWindow::builder()
            .min_content_width(215)
            .min_content_height(100)
            .max_content_height(220)
            .propagate_natural_height(true)
            .hscrollbar_policy(gtk::PolicyType::Never)
            .child(&checks)
            .build();
        editor.append(&scroll);
        let actions = gtk::Box::new(gtk::Orientation::Horizontal, 6);
        let reset = gtk::Button::with_label("Clear selection");
        let save = gtk::Button::with_label("Save");
        save.add_css_class("suggested-action");
        actions.append(&reset);
        actions.append(&save);
        editor.append(&actions);
        reset.connect_clicked({
            let options = options.clone();
            move |_| {
                for (_, check) in &options {
                    check.set_active(false);
                }
            }
        });
        save.connect_clicked({
            let page = Rc::downgrade(self);
            let editor = editor.downgrade();
            move |_| {
                let (Some(page), Some(editor)) = (page.upgrade(), editor.upgrade()) else {
                    return;
                };
                let selected = options
                    .iter()
                    .filter_map(|(id, check)| check.is_active().then_some(*id))
                    .collect();
                page.save_preferences(selected, &editor, &description);
            }
        });
        gtk::Popover::builder().child(&editor).build()
    }

    fn save_preferences(
        self: &Rc<Self>,
        selected: BTreeSet<u32>,
        editor: &gtk::Box,
        description: &gtk::Label,
    ) {
        let Some(account) = self.account.get() else {
            return;
        };
        let preferences = selected.clone();
        let database = self.database.clone();
        let completion_editor = editor.downgrade();
        let completion_description = description.downgrade();
        if self.request(
            Request::SavePreferences,
            async move { database.set_discover_genres(account, preferences).await },
            move |page, result| {
                page.invalidate(Request::SavePreferences);
                if result.is_ok() {
                    if page
                        .preferred_genre
                        .get()
                        .is_some_and(|id| !selected.contains(&id))
                    {
                        page.invalidate(Request::PreferredGenre);
                        page.preferred_genre.set(None);
                        clear(&page.genre_releases);
                    }
                    page.preferences.replace(Some(selected));
                    page.preferences_button.popdown();
                    page.render_preferences();
                } else {
                    if let Some(editor) = completion_editor.upgrade() {
                        editor.set_sensitive(true);
                    }
                    if let Some(description) = completion_description.upgrade() {
                        description.set_label(
                            "Could not save your genres. Check the keyring and try again.",
                        );
                    }
                }
            },
        ) {
            editor.set_sensitive(false);
            description.set_label("Saving locally…");
        }
    }

    fn browse_preferred_genre(self: &Rc<Self>, genre: &Genre) {
        if self.preferred_genre.replace(Some(genre.id)) != Some(genre.id) {
            self.invalidate(Request::PreferredGenre);
        }
        let genre = genre.clone();
        let id = genre.id;
        let client = self.client.clone();
        if self.request(
            Request::PreferredGenre,
            async move { client.discover_page(Some(id)).await },
            move |page, result| {
                let region = &page.genre_releases;
                match result {
                    Ok(editorial) => {
                        clear(region);
                        let title = format!("New releases · {}", genre.name);
                        if album_section(
                            region,
                            &title,
                            "discover-preferred-releases",
                            first(&editorial.new_releases),
                            &page.on_open_album,
                            Some("Qobuz editorial selection"),
                        ) {
                            return;
                        }
                        status(region, "No releases for the selected genre.");
                    }
                    Err(_) => page.failure(
                        region,
                        "Could not load releases for this genre.",
                        Request::PreferredGenre,
                        move |page| page.browse_preferred_genre(&genre),
                    ),
                }
            },
        ) {
            status(&self.genre_releases, "Loading releases for this genre…");
        }
    }
}
