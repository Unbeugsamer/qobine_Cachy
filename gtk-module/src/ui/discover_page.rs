use std::{
    cell::{Cell, RefCell},
    fmt,
    future::Future,
    rc::Rc,
    sync::Arc,
};

use futures_util::{
    future::{Either, select},
    pin_mut,
};
use gtk::{gdk, gio, glib};
use gtk4 as gtk;
use libadwaita::{self as adw, prelude::*};

use controls_module::models::{AlbumSimple, Genre, PlaylistSimple, PlaylistTag};
use player_module::client::{GenrePlaylistSlug, StreamClient};

use crate::ui::{
    album_detail_page::AlbumHeaderInfo, album_shelf, build_editorial_playlist_tile,
    playlist_detail_page::PlaylistHeaderInfo, playlist_scroller,
};

const LOAD_TIMEOUT_SECONDS: u32 = 10;

#[derive(Debug)]
enum LoadError {
    Timeout,
    Request(String),
}

impl fmt::Display for LoadError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Timeout => write!(f, "Request timed out"),
            Self::Request(err) => write!(f, "{err}"),
        }
    }
}

async fn with_timeout<T, E, F>(future: F) -> Result<T, LoadError>
where
    F: Future<Output = Result<T, E>>,
    E: fmt::Display,
{
    let timeout = glib::timeout_future_seconds(LOAD_TIMEOUT_SECONDS);

    pin_mut!(future);
    pin_mut!(timeout);

    match select(future, timeout).await {
        Either::Left((result, _)) => result.map_err(|err| LoadError::Request(err.to_string())),
        Either::Right(((), _)) => Err(LoadError::Timeout),
    }
}

#[derive(Clone)]
pub struct DiscoverPage {
    root: gtk::Box,
    scroller: gtk::ScrolledWindow,
    pinned: gtk::Box,
    pin_header: Rc<std::cell::Cell<bool>>,
    client: Arc<StreamClient>,

    selected: Rc<RefCell<GenrePlaylistTag>>,
    playlist_section: Rc<RefCell<Option<gtk::Box>>>,

    on_open_album: Rc<dyn Fn(AlbumHeaderInfo)>,
    on_open_playlist: Rc<dyn Fn(PlaylistHeaderInfo)>,
}

impl DiscoverPage {
    pub fn new(
        client: Arc<StreamClient>,
        on_open_album: Rc<dyn Fn(AlbumHeaderInfo)>,
        on_open_playlist: Rc<dyn Fn(PlaylistHeaderInfo)>,
    ) -> Self {
        let root = gtk::Box::builder()
            .orientation(gtk::Orientation::Vertical)
            .spacing(16)
            .margin_top(14)
            .margin_bottom(14)
            .margin_start(12)
            .margin_end(12)
            .build();

        let scroller = gtk::ScrolledWindow::builder()
            .css_classes(["glass-scroll"])
            .vexpand(true)
            .hexpand(true)
            .hscrollbar_policy(gtk::PolicyType::Never)
            .child(&root)
            .build();

        let selected = GenrePlaylistTag {
            genre_id: None,
            playlist_tag: None,
        };

        Self {
            root,
            scroller,
            pinned: gtk::Box::new(gtk::Orientation::Vertical, 0),
            pin_header: Rc::default(),
            client,
            selected: Rc::new(RefCell::new(selected)),
            playlist_section: Rc::new(RefCell::new(None)),
            on_open_album,
            on_open_playlist,
        }
    }

    pub const fn widget(&self) -> &gtk::ScrolledWindow {
        &self.scroller
    }

    pub(super) fn pinned_tools(&self, appearance: &super::appearance::Appearance) -> &gtk::Box {
        let body = self.root.downgrade();
        let tools = self.pinned.downgrade();
        let pin_header = self.pin_header.clone();
        appearance.bind_workspace(move |layout| {
            let pinned = layout.header == super::design::HeaderLayout::Editorial;
            if pin_header.replace(pinned) == pinned {
                return;
            }
            if let (Some(body), Some(tools)) = (body.upgrade(), tools.upgrade()) {
                let (from, to) = if pinned {
                    (&body, &tools)
                } else {
                    (&tools, &body)
                };
                if let Some(header) = from.first_child()
                    && header.has_css_class("discover-tools")
                {
                    if let Some(menu) = header.last_child().and_downcast::<gtk::MenuButton>() {
                        menu.popdown();
                    }
                    from.remove(&header);
                    to.prepend(&header);
                }
            }
        });
        &self.pinned
    }

    pub fn load(&self) {
        self.clear();
        self.render_loading();

        let page = self.clone();
        let client = self.client.clone();
        let selected = self.selected.borrow().clone();

        glib::MainContext::default().spawn_local(async move {
            let discover_data =
                match with_timeout(client.discover_page(selected.clone().genre_id)).await {
                    Ok(data) => data,
                    Err(err) => {
                        tracing::error!("{err}");
                        page.render_error("Failed to load Discover");
                        return;
                    }
                };

            let genres = match with_timeout(client.genres()).await {
                Ok(genres) => genres,
                Err(err) => {
                    tracing::error!("{err}");
                    page.render_error("Failed to load genres");
                    return;
                }
            };

            let playlists = match with_timeout(client.genre_playlists(GenrePlaylistSlug {
                genre_id: selected.genre_id,
                playlist_slug: selected.playlist_tag.map(|x| x.slug),
            }))
            .await
            {
                Ok(playlists) => playlists,
                Err(err) => {
                    tracing::error!("{err}");
                    page.render_error("Failed to load playlists");
                    return;
                }
            };

            page.clear();

            page.show_new_releases(&genres, &discover_data.new_releases);
            page.add_playlist_section(&discover_data.playlists_tags, &playlists);

            add_album_section(
                &page.root,
                "Essential Discography",
                &discover_data.ideal_discography,
                &page.on_open_album,
            );

            add_album_section(
                &page.root,
                "Qobuzissime",
                &discover_data.qobuzissims,
                &page.on_open_album,
            );

            add_album_section(
                &page.root,
                "Album of the week",
                &discover_data.album_of_the_week,
                &page.on_open_album,
            );

            add_album_section(
                &page.root,
                "Press Accolades",
                &discover_data.press_awards,
                &page.on_open_album,
            );

            add_album_section(
                &page.root,
                "Most streamed",
                &discover_data.most_streamed,
                &page.on_open_album,
            );
        });
    }

    #[cfg(test)]
    pub(super) fn fixture_sections(&self, albums: &[AlbumSimple], playlists: &[PlaylistSimple]) {
        self.clear();
        self.show_new_releases(&[], albums);
        self.add_playlist_section(&[], playlists);
    }

    fn show_new_releases(&self, genres: &[Genre], albums: &[AlbumSimple]) {
        let title = gtk::Label::builder()
            .label("Discover")
            .accessible_role(gtk::AccessibleRole::Heading)
            .xalign(0.0)
            .hexpand(true)
            .css_classes(["title-1", "design-page-title"])
            .build();
        let genre_button = self.genre_selector_button(genres);
        let header = gtk::Box::builder()
            .orientation(gtk::Orientation::Horizontal)
            .spacing(12)
            .css_classes(["design-control-group", "discover-tools"])
            .build();
        header.append(&title);
        header.append(&genre_button);
        if self.pin_header.get() {
            self.pinned.append(&header);
        } else {
            self.root.append(&header);
        }

        let releases = gtk::Label::builder()
            .label("New releases")
            .xalign(0.0)
            .css_classes(["title-2"])
            .build();
        let have_releases = !albums.is_empty();
        if have_releases {
            let section = gtk::Box::new(gtk::Orientation::Vertical, 8);
            let releases_row = album_shelf(albums, &self.on_open_album, true);
            section.append(&shelf_heading(&releases, &releases_row, None));
            section.append(&releases_row);
            self.root.append(&section);
        }
    }

    fn clear(&self) {
        while let Some(child) = self.pinned.first_child() {
            self.pinned.remove(&child);
        }
        while let Some(child) = self.root.first_child() {
            self.root.remove(&child);
        }

        *self.playlist_section.borrow_mut() = None;
    }

    fn render_loading(&self) {
        let spinner = gtk::Spinner::builder()
            .spinning(true)
            .halign(gtk::Align::Center)
            .valign(gtk::Align::Center)
            .margin_top(48)
            .margin_bottom(48)
            .build();

        self.root.append(&spinner);
    }

    fn render_error(&self, message: &str) {
        self.clear();

        let box_ = gtk::Box::builder()
            .orientation(gtk::Orientation::Vertical)
            .spacing(12)
            .halign(gtk::Align::Center)
            .valign(gtk::Align::Center)
            .margin_top(48)
            .margin_bottom(48)
            .build();

        let label = gtk::Label::builder()
            .label(message)
            .css_classes(["title-3"])
            .build();

        let retry = gtk::Button::builder().label("Retry").build();

        let page = self.clone();
        retry.connect_clicked(move |_| {
            page.load();
        });

        box_.append(&label);
        box_.append(&retry);

        self.root.append(&box_);
    }

    fn genre_selector_button(&self, genres: &[Genre]) -> gtk::MenuButton {
        let menu = gio::Menu::new();

        let all_item = gio::MenuItem::new(Some("All genres"), None);
        all_item
            .set_action_and_target_value(Some("discover.select-genre"), Some(&"all".to_variant()));
        menu.append_item(&all_item);

        for genre in genres {
            let id = genre.id.to_string();
            let name = genre.name.clone();

            let item = gio::MenuItem::new(Some(&name), None);
            item.set_action_and_target_value(Some("discover.select-genre"), Some(&id.to_variant()));

            menu.append_item(&item);
        }

        let action = gio::SimpleAction::new("select-genre", Some(&String::static_variant_type()));

        let page = self.clone();

        action.connect_activate(move |_action, target| {
            let Some(target) = target.and_then(glib::Variant::get::<String>) else {
                return;
            };

            {
                let mut selected = page.selected.borrow_mut();

                selected.genre_id = if target == "all" {
                    None
                } else {
                    target.parse::<u32>().ok()
                };

                selected.playlist_tag = None;
            }

            page.load();
        });

        let action_group = gio::SimpleActionGroup::new();
        action_group.add_action(&action);

        let selected = self.selected.borrow();

        let label = selected
            .genre_id
            .and_then(|selected_id| {
                genres
                    .iter()
                    .find(|genre| genre.id == selected_id)
                    .map(|genre| genre.name.clone())
            })
            .unwrap_or_else(|| "All genres".to_string());

        let popover = gtk::PopoverMenu::from_model(Some(&menu));
        popover.insert_action_group("discover", Some(&action_group));

        gtk::MenuButton::builder()
            .label(&label)
            .popover(&popover)
            .build()
    }

    fn playlist_tag_selector_button(&self, playlist_tags: &[PlaylistTag]) -> gtk::MenuButton {
        let menu = gio::Menu::new();

        let all_item = gio::MenuItem::new(Some("All playlists"), None);
        all_item.set_action_and_target_value(
            Some("discover.select-playlist-tag"),
            Some(&"all".to_variant()),
        );
        menu.append_item(&all_item);

        for tag in playlist_tags {
            let item = gio::MenuItem::new(Some(&tag.name), None);
            item.set_action_and_target_value(
                Some("discover.select-playlist-tag"),
                Some(&tag.slug.to_variant()),
            );

            menu.append_item(&item);
        }

        let action =
            gio::SimpleAction::new("select-playlist-tag", Some(&String::static_variant_type()));

        let page = self.clone();
        let tags = playlist_tags.to_vec();

        action.connect_activate(move |_action, target| {
            let Some(target) = target.and_then(glib::Variant::get::<String>) else {
                return;
            };

            {
                let mut selected = page.selected.borrow_mut();

                if target == "all" {
                    if selected.playlist_tag.is_none() {
                        return;
                    }

                    selected.playlist_tag = None;
                } else {
                    let current = selected.playlist_tag.as_ref().map(|tag| tag.slug.clone());

                    if current.as_deref() == Some(target.as_str()) {
                        return;
                    }

                    selected.playlist_tag = tags.iter().find(|tag| tag.slug == target).cloned();
                }
            }

            page.reload_playlist_section(tags.clone());
        });

        let action_group = gio::SimpleActionGroup::new();
        action_group.add_action(&action);

        let selected = self.selected.borrow();

        let label = selected
            .playlist_tag
            .as_ref()
            .map_or_else(|| "All playlists".to_string(), |tag| tag.name.clone());

        let popover = gtk::PopoverMenu::from_model(Some(&menu));
        popover.insert_action_group("discover", Some(&action_group));

        gtk::MenuButton::builder()
            .label(&label)
            .popover(&popover)
            .build()
    }

    fn add_playlist_section(&self, playlist_tags: &[PlaylistTag], playlists: &[PlaylistSimple]) {
        let section = gtk::Box::builder()
            .orientation(gtk::Orientation::Vertical)
            .spacing(8)
            .build();

        self.render_playlist_section_content(&section, playlist_tags, playlists);

        *self.playlist_section.borrow_mut() = Some(section.clone());

        self.root.append(&section);
    }

    fn render_playlist_section_content(
        &self,
        section: &gtk::Box,
        playlist_tags: &[PlaylistTag],
        playlists: &[PlaylistSimple],
    ) {
        while let Some(child) = section.first_child() {
            section.remove(&child);
        }

        let title = gtk::Label::builder()
            .label("Playlists")
            .xalign(0.0)
            .css_classes(["title-2"])
            .build();
        let filter = self.playlist_tag_selector_button(playlist_tags);
        let playlist_row = playlist_scroller(
            playlists,
            &self.on_open_playlist,
            build_editorial_playlist_tile,
        );
        section.append(&shelf_heading(&title, &playlist_row, Some(&filter)));
        section.append(&playlist_row);
    }

    fn render_playlist_section_loading(&self, section: &gtk::Box, playlist_tags: &[PlaylistTag]) {
        while let Some(child) = section.first_child() {
            section.remove(&child);
        }

        let header = gtk::Box::builder()
            .orientation(gtk::Orientation::Horizontal)
            .spacing(12)
            .build();

        let title = gtk::Label::builder()
            .label("Playlists")
            .xalign(0.0)
            .hexpand(true)
            .css_classes(["title-2"])
            .build();

        header.append(&title);

        let playlist_tag_button = self.playlist_tag_selector_button(playlist_tags);
        header.append(&playlist_tag_button);

        section.append(&header);

        let spinner = gtk::Spinner::builder()
            .spinning(true)
            .halign(gtk::Align::Center)
            .margin_top(24)
            .margin_bottom(24)
            .build();

        section.append(&spinner);
    }

    fn reload_playlist_section(&self, playlist_tags: Vec<PlaylistTag>) {
        let Some(section) = self.playlist_section.borrow().clone() else {
            return;
        };

        self.render_playlist_section_loading(&section, &playlist_tags);

        let page = self.clone();
        let client = self.client.clone();
        let selected = self.selected.borrow().clone();

        glib::MainContext::default().spawn_local(async move {
            let playlists = match with_timeout(client.genre_playlists(GenrePlaylistSlug {
                genre_id: selected.genre_id,
                playlist_slug: selected.playlist_tag.map(|x| x.slug),
            }))
            .await
            {
                Ok(playlists) => playlists,
                Err(err) => {
                    tracing::error!("{err}");
                    return;
                }
            };

            page.render_playlist_section_content(&section, &playlist_tags, &playlists);
        });
    }
}

fn add_album_section(
    root: &gtk::Box,
    title: &str,
    albums: &[AlbumSimple],
    on_open_album: &Rc<dyn Fn(AlbumHeaderInfo)>,
) {
    if albums.is_empty() {
        return;
    }

    let section = gtk::Box::builder()
        .orientation(gtk::Orientation::Vertical)
        .spacing(8)
        .build();

    let label = gtk::Label::builder()
        .label(title)
        .xalign(0.0)
        .css_classes(["title-2"])
        .build();

    let shelf = album_shelf(albums, on_open_album, true);
    section.append(&shelf_heading(&label, &shelf, None));
    section.append(&shelf);

    root.append(&section);
}

fn shelf_heading(
    label: &gtk::Label,
    shelf: &gtk::Widget,
    filter: Option<&gtk::MenuButton>,
) -> gtk::Box {
    let header = gtk::Box::new(
        gtk::Orientation::Horizontal,
        if filter.is_some() { 12 } else { 8 },
    );
    label.set_hexpand(true);
    label.set_ellipsize(gtk::pango::EllipsizeMode::End);
    label.set_tooltip_text(Some(label.label().as_str()));
    header.append(label);
    let spacer = gtk::Box::builder().hexpand(true).visible(false).build();
    if let Some(filter) = filter {
        header.append(&spacer);
        header.append(filter);
    }
    if let Some(buttons) = shelf_controls(shelf) {
        header.append(&buttons);
        super::frosted::observe_window(&header, {
            let header = header.downgrade();
            let title = label.downgrade();
            let buttons = buttons.downgrade();
            let spacer = spacer.downgrade();
            let filter = filter.map(gtk::MenuButton::downgrade);
            move |window| {
                let (Some(header), Some(title), Some(buttons)) =
                    (header.upgrade(), title.upgrade(), buttons.upgrade())
                else {
                    return;
                };
                let frosted = window.has_css_class("frosted-style");
                let filter = filter.as_ref().and_then(glib::WeakRef::upgrade);
                let anchor: &gtk::Widget =
                    if let Some(filter) = filter.as_ref().filter(|_| !frosted) {
                        filter.upcast_ref()
                    } else {
                        title.upcast_ref()
                    };
                if buttons.prev_sibling().as_ref() != Some(anchor) {
                    header.reorder_child_after(&buttons, Some(anchor));
                }
                title.set_hexpand(!frosted);
                if let Some(spacer) = spacer.upgrade() {
                    spacer.set_visible(frosted);
                }
            }
        });
    }
    header
}

fn shelf_controls(shelf: &gtk::Widget) -> Option<gtk::Box> {
    let shelf = shelf.downcast_ref::<gtk::ScrolledWindow>()?;
    let row = shelf.child().and_downcast::<gtk::Viewport>()?.child()?;
    route_scrollbar_wheel(shelf);
    let adjustment = shelf.hadjustment();
    let animation = Rc::new(RefCell::new(None::<adw::TimedAnimation>));
    let animating = Rc::new(Cell::new(false));
    let pause = {
        let animation = animation.clone();
        move || {
            let previous = animation.take();
            if let Some(previous) = previous {
                previous.pause();
            }
        }
    };
    let buttons = gtk::Box::new(gtk::Orientation::Horizontal, 0);
    buttons.set_visible(false);
    buttons.add_css_class("discover-shelf-controls");
    let previous = gtk::Button::from_icon_name("go-previous-symbolic");
    let next = gtk::Button::from_icon_name("go-next-symbolic");
    for (button, label, direction) in [
        (&previous, "Show previous items", -1.0),
        (&next, "Show more items", 1.0),
    ] {
        button.set_tooltip_text(Some(label));
        button.update_property(&[gtk::accessible::Property::Label(label)]);
        button.add_css_class("flat");
        button.connect_clicked(glib::clone!(
            #[weak]
            adjustment,
            #[weak]
            row,
            #[weak]
            shelf,
            #[strong]
            animation,
            #[strong]
            animating,
            #[strong]
            pause,
            move |_| {
                let origin = animation
                    .borrow()
                    .as_ref()
                    .map_or_else(|| adjustment.value(), adw::TimedAnimation::value_to);
                pause();
                let cards = std::iter::successors(row.first_child(), gtk::Widget::next_sibling)
                    .filter(WidgetExt::should_layout)
                    .filter_map(|card| card.compute_bounds(&row))
                    .map(|bounds| f64::from(bounds.x()) + adjustment.lower());
                let end = (adjustment.upper() - adjustment.page_size()).max(adjustment.lower());
                let target = shelf_target(
                    cards,
                    origin,
                    adjustment.lower(),
                    end,
                    adjustment.page_size(),
                    direction,
                );
                let motion = shelf
                    .root()
                    .and_downcast::<adw::ApplicationWindow>()
                    .is_some_and(|window| {
                        window.has_css_class("motion-normal")
                            || window.has_css_class("motion-enhanced")
                    });
                if !motion || (target - adjustment.value()).abs() <= 1.0 {
                    adjustment.set_value(target);
                    return;
                }
                let callback = adw::CallbackAnimationTarget::new(glib::clone!(
                    #[weak]
                    adjustment,
                    #[strong]
                    animating,
                    move |value| {
                        animating.set(true);
                        adjustment.set_value(value);
                        animating.set(false);
                    }
                ));
                let next =
                    adw::TimedAnimation::new(&shelf, adjustment.value(), target, 180, callback);
                next.set_easing(adw::Easing::EaseOutCubic);
                let running = Rc::downgrade(&animation);
                next.connect_done(move |_| {
                    if let Some(running) = running.upgrade() {
                        running.take();
                    }
                });
                animation.replace(Some(next.clone()));
                next.play();
            }
        ));
        buttons.append(button);
    }
    let refresh = {
        let buttons = buttons.downgrade();
        let previous = previous.downgrade();
        let next = next.downgrade();
        move |adjustment: &gtk::Adjustment| {
            let max = adjustment.upper() - adjustment.page_size();
            if let (Some(buttons), Some(previous), Some(next)) =
                (buttons.upgrade(), previous.upgrade(), next.upgrade())
            {
                buttons.set_visible(max - adjustment.lower() > 1.0);
                previous.set_sensitive(adjustment.value() > adjustment.lower() + 1.0);
                next.set_sensitive(adjustment.value() < max - 1.0);
            }
        }
    };
    refresh(&adjustment);
    adjustment.connect_changed({
        let pause = pause.clone();
        let refresh = refresh.clone();
        move |adjustment| {
            pause();
            refresh(adjustment);
        }
    });
    adjustment.connect_value_changed({
        let pause = pause.clone();
        move |adjustment| {
            // Touchpad, keyboard and scrollbars keep their normal GTK behavior.
            if !animating.get() {
                pause();
            }
            refresh(adjustment);
        }
    });
    super::frosted::observe_window(shelf, {
        let pause = pause.clone();
        move |window| {
            if !window.has_css_class("motion-normal") && !window.has_css_class("motion-enhanced") {
                pause();
            }
        }
    });
    shelf.connect_unmap(move |_| pause());
    Some(buttons)
}

fn route_scrollbar_wheel(shelf: &gtk::ScrolledWindow) {
    // GtkRange maps a wheel over its slider to the range's axis. Capture
    // vertical input before the horizontal scrollbar can reinterpret it.
    // The shelf and the scrollbar still handle horizontal input natively.
    let route = gtk::EventControllerScroll::new(gtk::EventControllerScrollFlags::BOTH_AXES);
    route.set_name(Some("discover-scrollbar-wheel"));
    route.set_propagation_phase(gtk::PropagationPhase::Capture);
    route.connect_scroll(glib::clone!(
        #[weak]
        shelf,
        #[upgrade_or]
        glib::Propagation::Proceed,
        move |controller, dx, dy| {
            if !vertical_scrollbar_input(dx, dy, controller.current_event_state()) {
                return glib::Propagation::Proceed;
            }
            let Some(page) = shelf
                .parent()
                .and_then(|parent| parent.ancestor(gtk::ScrolledWindow::static_type()))
                .and_downcast::<gtk::ScrolledWindow>()
            else {
                return glib::Propagation::Proceed;
            };
            let vertical = page.vadjustment();
            // Match GtkScrolledWindow's wheel step and surface delta scaling.
            let step = if controller.unit() == gdk::ScrollUnit::Surface {
                2.5
            } else {
                vertical.page_size().powf(2.0 / 3.0)
            };
            vertical.set_value(vertical.value() + dy * step);
            glib::Propagation::Stop
        }
    ));
    shelf.hscrollbar().add_controller(route);
}

fn vertical_scrollbar_input(dx: f64, dy: f64, state: gdk::ModifierType) -> bool {
    dy.abs() > dx.abs() && !state.contains(gdk::ModifierType::SHIFT_MASK)
}

#[test]
fn scrollbar_routes_only_vertical_unshifted_deltas() {
    assert!(vertical_scrollbar_input(
        0.0,
        1.0,
        gdk::ModifierType::empty()
    ));
    assert!(vertical_scrollbar_input(
        0.3,
        -0.8,
        gdk::ModifierType::empty()
    ));
    assert!(!vertical_scrollbar_input(
        1.0,
        0.1,
        gdk::ModifierType::empty()
    ));
    assert!(!vertical_scrollbar_input(
        0.0,
        1.0,
        gdk::ModifierType::SHIFT_MASK
    ));
}

fn shelf_target(
    cards: impl Iterator<Item = f64>,
    current: f64,
    start: f64,
    end: f64,
    page: f64,
    direction: f64,
) -> f64 {
    let edge = if direction > 0.0 { end } else { start };
    if direction < 0.0 && current - page <= start {
        return start;
    }
    cards
        .map(|card| (card, (card - current) * direction))
        .filter(|&(card, step)| step > 1.0 && (card - edge) * direction < 0.0)
        // Prefer the last edge within one viewport. If even one card is
        // wider than the viewport, use the next available edge.
        .min_by(|&(_, a), &(_, b)| {
            (a > page)
                .cmp(&(b > page))
                .then_with(|| (a - page).abs().total_cmp(&(b - page).abs()))
        })
        .map_or(edge, |(card, _)| card)
}

#[test]
fn shelf_navigation_respects_card_edges_and_final_items() {
    let cards = || [0.0, 120.0, 270.0, 394.0, 530.0, 638.0].into_iter();
    assert_eq!(shelf_target(cards(), 0.0, 0.0, 480.0, 260.0, 1.0), 120.0);
    assert_eq!(shelf_target(cards(), 120.0, 0.0, 480.0, 260.0, 1.0), 270.0);
    assert_eq!(shelf_target(cards(), 270.0, 0.0, 480.0, 260.0, 1.0), 394.0);
    assert_eq!(shelf_target(cards(), 394.0, 0.0, 480.0, 260.0, 1.0), 480.0);
    assert_eq!(shelf_target(cards(), 480.0, 0.0, 480.0, 260.0, -1.0), 270.0);
    assert_eq!(shelf_target(cards(), 120.0, 0.0, 480.0, 260.0, -1.0), 0.0);
}

#[derive(Debug, Clone)]
struct GenrePlaylistTag {
    pub genre_id: Option<u32>,
    pub playlist_tag: Option<PlaylistTag>,
}
