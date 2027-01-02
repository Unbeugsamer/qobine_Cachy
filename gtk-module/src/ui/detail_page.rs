use std::{
    cell::{Cell, OnceCell},
    future::Future,
    rc::Rc,
    sync::Arc,
};

use gtk4 as gtk;
use libadwaita as adw;

use adw::prelude::*;
use controls_module::{
    controls::Controls,
    models::{Favorites, Track},
};
use gtk::gio;
use player_module::{AppResult, client::StreamClient};

use crate::{UiEvent, UiEventSender};

mod sticky;

pub(super) struct DetailHeaderParts {
    pub header_section: gtk::Box,
    pub cover: gtk::Picture,
    pub(super) actions: DetailActions,
    pub sticky: sticky::DetailHeading,
}

/// Owned by the detail page while it belongs to the navigation stack.
#[derive(Default)]
pub(super) struct DetailLoad {
    task: OnceCell<glib::JoinHandle<()>>,
}

impl DetailLoad {
    pub(super) fn started(&self) -> bool {
        self.task.get().is_some()
    }

    pub(super) fn start(&self, future: impl Future<Output = ()> + 'static) {
        self.task
            .get_or_init(|| glib::MainContext::default().spawn_local(future));
    }
}

impl Drop for DetailLoad {
    fn drop(&mut self) {
        if let Some(task) = self.task.take() {
            task.abort();
        }
    }
}

#[derive(Clone)]
pub(super) struct DetailActions {
    playlist_menu: gio::Menu,
    favorite_button: gtk::Button,
    is_favorite: Rc<Cell<bool>>,
    kind: DetailType,
}

impl DetailActions {
    pub(super) fn set_favorite_visible(&self, visible: bool) {
        self.favorite_button.set_visible(visible);
    }

    // One library snapshot supplies the header favorite, the playlist menu
    // and the per-track actions built by the caller.
    pub(super) async fn favorites(&self, client: &StreamClient) -> Favorites {
        let favorites = match client.favorites().await {
            Ok(favorites) => favorites,
            Err(err) => {
                tracing::warn!("Failed to fetch playlists: {err}");
                self.playlist_menu
                    .append(Some("Failed to load playlists"), None);
                return Favorites::default();
            }
        };
        let favorite = match &self.kind {
            DetailType::Album(id) => favorites.albums.iter().any(|album| album.id == *id),
            DetailType::Artist(id) => favorites.artists.iter().any(|artist| artist.id == *id),
            DetailType::Playlist(id) => favorites
                .playlists
                .iter()
                .any(|playlist| playlist.id == *id),
        };
        self.is_favorite.set(favorite);
        self.favorite_button.set_icon_name(if favorite {
            "starred-symbolic"
        } else {
            "non-starred-symbolic"
        });

        for playlist in favorites
            .playlists
            .iter()
            .filter(|playlist| playlist.is_owned)
        {
            let item = gio::MenuItem::new(Some(&playlist.title), None);
            item.set_action_and_target_value(
                Some("tracks.add-to-playlist"),
                Some(&playlist.id.to_variant()),
            );
            self.playlist_menu.append_item(&item);
        }
        if self.playlist_menu.n_items() == 0 {
            self.playlist_menu.append(Some("No playlists"), None);
        }
        favorites
    }
}

pub(super) fn build_detail_header(
    client: Arc<StreamClient>,
    controls: Controls,
    ui_event_sender: UiEventSender,
    title: &gtk::Label,
    text_rows: Vec<gtk::Widget>,
    buttons: Vec<gtk::Button>,
    favorite_button_type: DetailType,
) -> DetailHeaderParts {
    let cover = gtk::Picture::builder()
        .content_fit(gtk::ContentFit::Cover)
        .build();
    let square = gtk::AspectFrame::builder()
        .ratio(1.0)
        .obey_child(false)
        .child(&cover)
        .build();

    let cover_frame = gtk::Frame::builder()
        .valign(gtk::Align::Center)
        .css_classes(["design-detail-cover"])
        .child(&square)
        .build();
    if matches!(&favorite_button_type, DetailType::Artist(_)) {
        square.set_overflow(gtk::Overflow::Hidden);
        square.add_css_class("artist-portrait");
        cover_frame.add_css_class("artist-portrait-frame");
    }
    let cover_column = adw::Clamp::builder()
        .maximum_size(200)
        .tightening_threshold(200)
        .halign(gtk::Align::Start)
        .valign(gtk::Align::Center)
        .child(&cover_frame)
        .build();

    let header_text = gtk::Box::builder()
        .orientation(gtk::Orientation::Vertical)
        .valign(gtk::Align::Center)
        .spacing(8)
        .hexpand(true)
        .css_classes(["design-detail-metadata"])
        .build();

    let kind = match &favorite_button_type {
        DetailType::Album(_) => "ALBUM",
        DetailType::Artist(_) => "ARTIST",
        DetailType::Playlist(_) => "PLAYLIST",
    };
    let kicker = gtk::Label::builder()
        .label(kind)
        .xalign(0.0)
        .visible(false)
        .css_classes(["detail-kind"])
        .build();
    header_text.append(&kicker);
    header_text.append(title);
    for row in &text_rows {
        header_text.append(row);
    }

    let button_box = adw::WrapBox::builder()
        .css_classes(["detail-actions"])
        .child_spacing(8)
        .line_spacing(6)
        .build();

    for button in &buttons {
        button_box.append(button);
    }
    let (favorite_button, is_favorite) = new_favorite_button(
        client.clone(),
        favorite_button_type.clone(),
        ui_event_sender.clone(),
    );

    let menu = gio::Menu::new();
    menu.append(Some("Play next"), Some("tracks.play-next"));
    menu.append(Some("Add to queue"), Some("tracks.add-to-queue"));

    let playlist_section = gio::Menu::new();
    let collection = gio::Menu::new();
    collection.append_submenu(Some("Add to playlist"), &playlist_section);
    menu.append_section(None, &collection);

    let action_group = gio::SimpleActionGroup::new();

    let add_to_queue_action = gio::SimpleAction::new("add-to-queue", None);

    add_to_queue_action.connect_activate({
        let controls = controls.clone();
        let detail_type = favorite_button_type.clone();
        let client = client.clone();

        move |_, _| {
            glib::MainContext::default().spawn_local({
                let controls = controls.clone();
                let detail_type = detail_type.clone();
                let client = client.clone();

                async move {
                    match fetch_tracks(&client, detail_type).await {
                        Ok(tracks) => {
                            controls.add_tracks_to_queue(tracks);
                        }
                        Err(err) => {
                            tracing::error!("Failed to fetch tracks: {err}");
                        }
                    }
                }
            });
        }
    });

    action_group.add_action(&add_to_queue_action);

    let play_next_action = gio::SimpleAction::new("play-next", None);

    play_next_action.connect_activate({
        let controls = controls;
        let detail_type = favorite_button_type.clone();
        let client = client.clone();

        move |_, _| {
            glib::MainContext::default().spawn_local({
                let controls = controls.clone();
                let detail_type = detail_type.clone();
                let client = client.clone();

                async move {
                    match fetch_tracks(&client, detail_type).await {
                        Ok(tracks) => {
                            controls.play_tracks_next(tracks);
                        }
                        Err(err) => {
                            tracing::error!("Failed to fetch tracks: {err}");
                        }
                    }
                }
            });
        }
    });

    action_group.add_action(&play_next_action);

    let add_to_playlist_action =
        gio::SimpleAction::new("add-to-playlist", Some(&u32::static_variant_type()));

    add_to_playlist_action.connect_activate({
        let client = client;
        let detail_type = favorite_button_type.clone();

        move |_, parameter| {
            let Some(playlist_id) = parameter.and_then(glib::Variant::get::<u32>) else {
                tracing::error!("Missing playlist id");
                return;
            };

            glib::MainContext::default().spawn_local({
                let client = client.clone();
                let ui_event_sender = ui_event_sender.clone();
                let detail_type = detail_type.clone();

                async move {
                    match fetch_tracks(&client, detail_type).await {
                        Ok(track_ids) => {
                            if client
                                .playlist_add_track(
                                    playlist_id,
                                    &track_ids.iter().map(|x| x.id).collect::<Vec<_>>(),
                                )
                                .await
                                .is_ok()
                            {
                                let _ = ui_event_sender
                                    .send(UiEvent::PlaylistContentsChanged(playlist_id));
                            } else {
                                let _ = ui_event_sender
                                    .send(UiEvent::Toast("Could not update playlist.".into()));
                            }
                        }
                        Err(err) => {
                            tracing::error!("Failed to fetch tracks: {err}");
                        }
                    }
                }
            });
        }
    });

    action_group.add_action(&add_to_playlist_action);

    let popover_menu = gtk::PopoverMenu::from_model(Some(&menu));
    let actions_button = gtk::MenuButton::builder()
        .icon_name("view-more-symbolic")
        .tooltip_text("More actions for these tracks")
        .css_classes(vec!["flat", "circular"])
        .popover(&popover_menu)
        .build();
    actions_button.update_property(&[gtk::accessible::Property::Label("More track actions")]);
    actions_button.insert_action_group("tracks", Some(&action_group));

    button_box.append(&favorite_button);
    button_box.append(&actions_button);
    header_text.append(&button_box);

    let header_section = gtk::Box::builder()
        .orientation(gtk::Orientation::Horizontal)
        .spacing(12)
        .margin_top(12)
        .margin_bottom(12)
        .margin_start(12)
        .margin_end(12)
        .css_classes(["design-detail-hero", "design-control-group"])
        .build();
    header_section.append(&cover_column);
    header_section.append(&header_text);
    super::frosted::tint_detail(&header_section, &cover);
    title.connect_label_notify(|title| {
        if title.tooltip_text().is_some() {
            title.set_tooltip_text(Some(title.text().as_str()));
        }
    });
    let section = header_section.downgrade();
    let rows = [title.clone().upcast()]
        .into_iter()
        .chain(text_rows)
        .collect::<Vec<_>>();
    super::frosted::observe_window(&header_section, move |window| {
        let floating = window.has_css_class("editorial-layout");
        let fusion = window.has_css_class("fusion-style");
        kicker.set_visible(floating);
        cover_column.set_tightening_threshold(if fusion { 180 } else { 200 });
        cover_column.set_maximum_size(if fusion {
            236
        } else if floating {
            super::frosted::DETAIL_COVER_MAX
        } else {
            200
        });
        if let Some(section) = section.upgrade() {
            section.set_spacing(if fusion {
                22
            } else if floating {
                16
            } else {
                12
            });
        }
        for row in &rows {
            if let Some(label) = row.downcast_ref::<gtk::Label>() {
                label.set_xalign(if floating { 0.0 } else { 0.5 });
                if label.has_css_class("title-1") {
                    label.set_lines(if floating { 3 } else { -1 });
                    label.set_ellipsize(if floating {
                        gtk::pango::EllipsizeMode::End
                    } else {
                        gtk::pango::EllipsizeMode::None
                    });
                    if floating {
                        label.set_tooltip_text(Some(label.text().as_str()));
                    } else {
                        label.set_tooltip_text(None);
                    }
                }
            } else if row.is::<gtk::Box>() {
                row.set_halign(if floating {
                    gtk::Align::Start
                } else {
                    gtk::Align::Center
                });
            }
        }
    });

    let sticky = sticky::DetailHeading::new(
        title,
        &cover,
        &favorite_button_type,
        &buttons,
        &favorite_button,
        &actions_button,
        (&menu, &action_group),
    );
    DetailHeaderParts {
        header_section,
        cover,
        sticky,
        actions: DetailActions {
            playlist_menu: playlist_section,
            favorite_button,
            is_favorite,
            kind: favorite_button_type,
        },
    }
}

pub struct DetailScaffoldParts {
    pub stack: gtk::Stack,
    pub scroller: gtk::ScrolledWindow,
    pub content: gtk::Box,
    pub tracks_list: gtk::ListBox,
    pub tracks_section: gtk::Box,
    hero_slot: gtk::Stack,
}

pub fn build_detail_scaffold(
    header_section: &gtk::Box,
    album_info: Option<&gtk::Box>,
    tracks_heading: Option<&str>,
    on_track_activated: impl Fn(usize) + 'static,
) -> DetailScaffoldParts {
    let spinner = gtk::Spinner::new();
    spinner.start();

    let spinner_box = gtk::Box::builder()
        .vexpand(true)
        .hexpand(true)
        .halign(gtk::Align::Center)
        .valign(gtk::Align::Center)
        .build();
    spinner_box.append(&spinner);

    let tracks_list = gtk::ListBox::builder()
        .selection_mode(gtk::SelectionMode::Single)
        .activate_on_single_click(true)
        .css_classes(vec!["boxed-list"])
        .margin_start(12)
        .margin_end(12)
        .margin_bottom(12)
        .build();

    tracks_list.connect_row_activated(move |_, row| {
        let index = row.index();

        if index >= 0
            && let Ok(index) = usize::try_from(index)
        {
            on_track_activated(index);
        }
    });

    let content = gtk::Box::builder()
        .orientation(gtk::Orientation::Vertical)
        .spacing(12)
        .hexpand(true)
        .vexpand(false)
        .valign(gtk::Align::Start)
        .build();

    let hero_slot = gtk::Stack::builder()
        .vhomogeneous(true)
        .hhomogeneous(true)
        .build();
    hero_slot.add_named(header_section, Some("expanded"));
    hero_slot.add_named(
        &gtk::Box::new(gtk::Orientation::Horizontal, 0),
        Some("compact"),
    );
    hero_slot.set_visible_child_name("expanded");
    content.append(&hero_slot);
    let tracks_title = gtk::Label::builder()
        .label(tracks_heading.unwrap_or("Tracks"))
        .xalign(0.0)
        .margin_start(12)
        .css_classes(["title-2"])
        .accessible_role(gtk::AccessibleRole::Heading)
        .visible(false)
        .build();
    let tracks = gtk::Box::builder()
        .orientation(gtk::Orientation::Vertical)
        .spacing(8)
        .hexpand(true)
        .build();
    tracks.append(&tracks_title);
    tracks.append(&tracks_list);
    let columns = gtk::Box::builder().css_classes(["detail-columns"]).build();
    columns.append(&tracks);
    content.append(&columns);

    // Independent visibility gates for the profile and pane width. The
    // metadata widget stays attached and shares the track list's scroller.
    let info_slot = album_info.map(|info| {
        let wide_only = gtk::Box::builder().visible(false).build();
        wide_only.append(info);
        let editorial_only = gtk::Box::new(gtk::Orientation::Vertical, 0);
        editorial_only.append(&wide_only);
        columns.append(&editorial_only);
        super::frosted::observe_window(&columns, {
            let slot = editorial_only.downgrade();
            move |window| {
                if let Some(slot) = slot.upgrade() {
                    slot.set_visible(window.has_css_class("editorial-layout"));
                }
            }
        });
        wide_only
    });

    let clamp = adw::Clamp::builder()
        .maximum_size(900)
        .tightening_threshold(700)
        .child(&content)
        .hexpand(true)
        .vexpand(true)
        .valign(gtk::Align::Start)
        .build();

    let always_show_heading = tracks_heading.is_some();
    super::frosted::observe_window(&content, {
        let clamp = clamp.downgrade();
        let list = tracks_list.downgrade();
        let title = tracks_title.downgrade();
        move |window| {
            let editorial = window.has_css_class("editorial-layout");
            if let Some(clamp) = clamp.upgrade() {
                clamp.set_maximum_size(if editorial { 1180 } else { 900 });
                clamp.set_tightening_threshold(if editorial { 1000 } else { 700 });
            }
            if let (Some(list), Some(title)) = (list.upgrade(), title.upgrade()) {
                title.set_visible((editorial || always_show_heading) && list.is_visible());
            }
        }
    });
    let scroller = gtk::ScrolledWindow::builder()
        .css_classes(["glass-scroll"])
        .vexpand(true)
        .hexpand(true)
        .child(&clamp)
        .build();

    let stack = gtk::Stack::builder()
        .transition_type(gtk::StackTransitionType::Crossfade)
        .build();

    stack.add_named(&spinner_box, Some("loading"));
    // Measure the detail pane after the dock, independently of window width.
    // Only the editorial stylesheet uses this class. Keep the same scroller,
    // adjustments and action widgets across the threshold.
    let viewport = adw::BreakpointBin::builder()
        .width_request(300)
        .height_request(96)
        .child(&scroller)
        .build();
    let wide = adw::Breakpoint::new(adw::BreakpointCondition::new_length(
        adw::BreakpointConditionLengthType::MinWidth,
        680.0,
        adw::LengthUnit::Sp,
    ));
    wide.add_setter(
        &content,
        "css-classes",
        Some(&["detail-wide"].as_slice().to_value()),
    );
    viewport.add_breakpoint(wide);
    if let Some(info_slot) = info_slot {
        let allow_column = adw::Breakpoint::new(adw::BreakpointCondition::new_length(
            adw::BreakpointConditionLengthType::MinWidth,
            890.0,
            adw::LengthUnit::Sp,
        ));
        allow_column.add_setter(
            &content,
            "css-classes",
            Some(&["detail-wide"].as_slice().to_value()),
        );
        allow_column.add_setter(&info_slot, "visible", Some(&true.to_value()));
        viewport.add_breakpoint(allow_column);
    }
    stack.add_named(&viewport, Some("content"));
    stack.set_visible_child_name("loading");

    DetailScaffoldParts {
        stack,
        scroller,
        content,
        tracks_list,
        tracks_section: tracks,
        hero_slot,
    }
}

impl DetailScaffoldParts {
    pub(super) fn edge_toolbar(&self, toolbar: &adw::ToolbarView, heading: sticky::DetailHeading) {
        let overlay = heading.follow(&self.stack, &self.hero_slot, &self.scroller);
        toolbar.set_content(Some(&overlay));
        super::frosted::underlay_toolbar(toolbar, &overlay, true);
    }
}

async fn fetch_tracks(
    client: &StreamClient,
    favorite_button_type: DetailType,
) -> AppResult<Vec<Track>> {
    let tracks = match favorite_button_type {
        DetailType::Album(id) => client.album(&id).await?.tracks,
        DetailType::Artist(id) => client.artist_page(id).await?.top_tracks,
        DetailType::Playlist(id) => client.playlist(id).await?.tracks,
    };

    Ok(tracks)
}

#[derive(Clone)]
pub enum DetailType {
    Album(String),
    Artist(u32),
    Playlist(u32),
}

fn new_favorite_button(
    client: Arc<StreamClient>,
    button_type: DetailType,
    ui_event_sender: UiEventSender,
) -> (gtk4::Button, Rc<Cell<bool>>) {
    let is_favorite = Rc::new(Cell::new(false));

    let favorites_button = gtk4::Button::builder()
        .label("Favorite")
        .icon_name("non-starred-symbolic")
        .css_classes(["pill"])
        .build();

    // Handle subsequent button clicks.
    {
        let weak_button = favorites_button.downgrade();
        let is_favorite = is_favorite.clone();

        favorites_button.connect_clicked(move |_| {
            // The signal handler is reusable, so every future needs owned handles.
            let client = Arc::clone(&client);
            let button_type = button_type.clone();
            let is_favorite = Rc::clone(&is_favorite);
            let ui_event_sender = ui_event_sender.clone();
            let weak_button = weak_button.clone();

            glib::MainContext::default().spawn_local(async move {
                let next = !is_favorite.get();

                let result = match &button_type {
                    DetailType::Album(album_id) => {
                        if next {
                            client.add_favorite_album(album_id).await
                        } else {
                            client.remove_favorite_album(album_id).await
                        }
                    }
                    DetailType::Artist(artist_id) => {
                        if next {
                            client.add_favorite_artist(*artist_id).await
                        } else {
                            client.remove_favorite_artist(*artist_id).await
                        }
                    }
                    DetailType::Playlist(playlist_id) => {
                        if next {
                            client.add_favorite_playlist(*playlist_id).await
                        } else {
                            client.remove_favorite_playlist(*playlist_id).await
                        }
                    }
                };

                if result.is_err() {
                    return;
                }

                is_favorite.set(next);

                if let Some(button) = weak_button.upgrade() {
                    button.set_icon_name(if next {
                        "starred-symbolic"
                    } else {
                        "non-starred-symbolic"
                    });
                }

                let _ = ui_event_sender.send(UiEvent::FavoritesChanged);
            });
        });
    }

    (favorites_button, is_favorite)
}
