use std::{
    cell::{Cell, RefCell},
    collections::{HashMap, HashSet},
    future::Future,
    rc::Rc,
};

use controls_module::{controls::Controls, tracklist::Tracklist};
use gtk4::{self as gtk, gio, glib};

use crate::ui::design::IconSet;
use libadwaita::{self as adw, prelude::*};

#[derive(Clone)]
pub(super) struct NowPlayingView {
    pub(super) root: gtk::Overlay,
    pub(super) body: gtk::Box,
    pub(super) transport: gtk::Box,
    pub(super) footer_shell: gtk::Overlay,
    pub(super) footer_clamp: adw::Clamp,
    pub(super) footer_volume: gtk::Box,
    pub(super) stage_queue: super::stage::QueuePanel,
    pub(super) stage_input: Rc<super::stage::StageInput>,
    pub(super) stage_viewport: adw::BreakpointBin,
    queue_content: gtk::Box,
    pub(super) contextual_actions: gtk::Box,
    pub(super) footer_transport: gtk::Box,
    pub(super) footer_actions: gtk::Box,
    pub(super) actions: gtk::Box,
    pub(super) clamp: adw::Clamp,
    pub(super) details: gtk::Label,
    pub(super) back: gtk::Button,
    queue: gio::ListStore,
    queue_markers: Rc<QueueMarkers>,
    queue_button: gtk::MenuButton,
    favorite: Rc<Favorite>,
}

struct QueueEntry {
    id: u64,
    track_id: u32,
    title: String,
    artist: Option<String>,
    duration: u32,
}

#[derive(Default)]
struct QueueMarkers {
    current: Cell<Option<u64>>,
    rows: RefCell<HashMap<u64, glib::WeakRef<gtk::Widget>>>,
}

impl QueueMarkers {
    fn set_current(&self, current: Option<u64>) {
        let previous = self.current.replace(current);
        if previous == current {
            return;
        }
        let rows = self.rows.borrow();
        for id in previous.into_iter().chain(current) {
            if let Some(row) = rows.get(&id).and_then(glib::WeakRef::upgrade) {
                Self::mark(&row, current == Some(id));
            }
        }
    }

    fn mark(row: &gtk::Widget, current: bool) {
        let Some(headline) = row.first_child() else {
            return;
        };
        if let Some(indicator) = headline.first_child() {
            indicator.set_visible(current);
        }
        if current {
            row.add_css_class("current-track");
        } else {
            row.remove_css_class("current-track");
        }
        if let Some(title) = headline.last_child().and_downcast::<gtk::Label>() {
            if current {
                title.update_property(&[gtk::accessible::Property::Label(&format!(
                    "Current track: {}",
                    title.text(),
                ))]);
            } else {
                title.reset_property(gtk::AccessibleProperty::Label);
            }
        }
    }
}

struct Favorite {
    button: gtk::Button,
    icons: Cell<IconSet>,
    current: Cell<Option<u32>>,
    tracks: RefCell<Option<HashSet<u32>>>,
    busy: Cell<bool>,
}

impl Favorite {
    fn render(&self) {
        let tracks = self.tracks.borrow();
        let current = self.current.get();
        let selected = tracks
            .as_ref()
            .zip(current)
            .is_some_and(|(tracks, id)| tracks.contains(&id));
        let label = if self.busy.get() {
            "Updating favorites"
        } else if selected {
            "Remove from favorites"
        } else if tracks.is_none() {
            "Favorites unavailable"
        } else {
            "Add to favorites"
        };
        self.button
            .set_sensitive(!self.busy.get() && tracks.is_some() && current.is_some());
        self.button
            .set_icon_name(self.icons.get().icon(if selected {
                "starred-symbolic"
            } else {
                "non-starred-symbolic"
            }));
        if selected {
            self.button.add_css_class("player-selected");
        } else {
            self.button.remove_css_class("player-selected");
        }
        self.button.set_tooltip_text(Some(label));
        self.button
            .update_property(&[gtk::accessible::Property::Label(label)]);
        let pressed = if selected {
            gtk::AccessibleTristate::True
        } else {
            gtk::AccessibleTristate::False
        };
        self.button
            .update_state(&[gtk::accessible::State::Pressed(pressed)]);
    }
}

impl NowPlayingView {
    pub(super) fn new<F>(
        controls: &Controls,
        cover: &gtk::Picture,
        columns: &gtk::Box,
        request_favorite: impl Fn(u32, bool) -> F + 'static,
    ) -> Self
    where
        F: Future<Output = bool> + 'static,
    {
        let back = gtk::Button::builder()
            .icon_name("go-previous-symbolic")
            .tooltip_text("Back to the previous view (Esc)")
            .action_name("win.leave-player-fullscreen")
            .css_classes(["now-playing-back"])
            .build();
        back.update_property(&[gtk::accessible::Property::Label(
            "Back to the previous view",
        )]);

        let favorite = Rc::new(Favorite {
            button: gtk::Button::builder()
                .css_classes(["stage-favorite"])
                .build(),
            current: Cell::new(None),
            icons: Cell::new(IconSet::System),
            tracks: RefCell::new(None),
            busy: Cell::new(false),
        });
        favorite.render();
        favorite.button.connect_clicked({
            let favorite = Rc::downgrade(&favorite);
            move |_| {
                let Some(state) = favorite.upgrade() else {
                    return;
                };
                let Some(id) = state.current.get() else {
                    return;
                };
                let Some(was_favorite) = state
                    .tracks
                    .borrow()
                    .as_ref()
                    .map(|tracks| tracks.contains(&id))
                else {
                    return;
                };
                if state.busy.replace(true) {
                    return;
                }
                state.render();
                let request = request_favorite(id, !was_favorite);
                let favorite = favorite.clone();
                glib::spawn_future_local(async move {
                    let succeeded = request.await;
                    if let Some(state) = favorite.upgrade() {
                        if succeeded && let Some(tracks) = state.tracks.borrow_mut().as_mut() {
                            if was_favorite {
                                tracks.remove(&id);
                            } else {
                                tracks.insert(id);
                            }
                        }
                        state.busy.set(false);
                        state.render();
                    }
                });
            }
        });

        let queue = gio::ListStore::new::<glib::BoxedAnyObject>();
        let queue_markers = Rc::new(QueueMarkers::default());
        let (queue_button, queue_content) = queue_button(&queue, &queue_markers, controls);
        let header = adw::HeaderBar::builder()
            .show_start_title_buttons(false)
            .show_end_title_buttons(false)
            .title_widget(&adw::WindowTitle::new("Now Playing", ""))
            .css_classes(["design-toolbar", "now-playing-header"])
            .build();
        header.pack_start(&back);
        let contextual_actions = gtk::Box::builder()
            .orientation(gtk::Orientation::Horizontal)
            .spacing(2)
            .css_classes(["design-toolbar-actions"])
            .build();
        contextual_actions.append(&favorite.button);
        contextual_actions.append(&queue_button);
        header.pack_end(&contextual_actions);

        let details = gtk::Label::builder()
            .wrap(true)
            .wrap_mode(gtk::pango::WrapMode::WordChar)
            .lines(3)
            .ellipsize(gtk::pango::EllipsizeMode::End)
            .justify(gtk::Justification::Center)
            .css_classes(["title-4"])
            .build();

        let body = gtk::Box::builder()
            .orientation(gtk::Orientation::Vertical)
            .spacing(16)
            .margin_start(super::stage::STAGE_INSET)
            .margin_end(super::stage::STAGE_INSET)
            .margin_top(16)
            .margin_bottom(24)
            .valign(gtk::Align::Center)
            .build();
        let transport = gtk::Box::builder()
            .orientation(gtk::Orientation::Vertical)
            .spacing(16)
            .css_classes(["design-now-playing-transport"])
            .build();
        let actions = gtk::Box::builder()
            .orientation(gtk::Orientation::Vertical)
            .spacing(16)
            .halign(gtk::Align::Center)
            .css_classes(["design-now-playing-actions"])
            .build();
        body.append(&transport);
        body.append(&actions);
        let content = adw::Clamp::builder()
            .maximum_size(680)
            .tightening_threshold(500)
            .child(&body)
            .build();
        let scroll = gtk::ScrolledWindow::builder()
            .hscrollbar_policy(gtk::PolicyType::Never)
            .hexpand(true)
            .vexpand(true)
            .css_classes(["stage-artwork-viewport"])
            .child(&content)
            .build();
        let view = gtk::Box::builder()
            .orientation(gtk::Orientation::Vertical)
            .css_classes(["stage-view"])
            .build();
        view.append(&header);
        let stage_input = Rc::new(super::stage::StageInput::default());
        let queue_panel = super::stage::QueuePanel::new(&stage_input);
        let scrolling_stage = gtk::Box::new(gtk::Orientation::Horizontal, 0);
        scrolling_stage.set_layout_manager(Some(super::stage::StageLayout::for_columns(
            columns,
            &queue_panel,
        )));
        scrolling_stage.set_vexpand(true);
        scrolling_stage.append(&scroll);
        scrolling_stage.append(&queue_panel.slot);
        queue_panel.bind_stage_layout(&scrolling_stage);
        view.append(&scrolling_stage);
        let footer_transport = gtk::Box::builder().width_request(220).hexpand(true).build();
        let footer_volume = gtk::Box::new(gtk::Orientation::Horizontal, 0);
        let speaker = gtk::Image::from_icon_name("audio-volume-medium-symbolic");
        footer_volume.append(&speaker);
        footer_volume.set_spacing(4);
        let footer_actions = gtk::Box::new(gtk::Orientation::Horizontal, 0);
        footer_actions.append(&queue_panel.toggle);
        let footer = gtk::CenterBox::builder()
            .start_widget(&footer_volume)
            .center_widget(&footer_transport)
            .end_widget(&footer_actions)
            .css_classes(["now-playing-footer"])
            .build();
        let surface = gtk::Box::builder()
            .can_target(false)
            .accessible_role(gtk::AccessibleRole::Presentation)
            .css_classes(["stage-player-material"])
            .build();
        let footer_shell = gtk::Overlay::builder()
            .child(&surface)
            .css_classes(["stage-player-shell"])
            .build();
        footer_shell.add_overlay(&footer);
        footer_shell.set_measure_overlay(&footer, true);
        let footer_clamp = adw::Clamp::builder()
            .child(&footer_shell)
            .maximum_size(900)
            .tightening_threshold(470)
            .margin_start(16)
            .margin_end(16)
            .margin_bottom(18)
            .build();
        footer_shell
            .bind_property("visible", &footer_clamp, "visible")
            .sync_create()
            .build();
        footer_shell.set_visible(false);
        view.append(&footer_clamp);
        stage_input.bind(&view, &queue_panel);
        // This unmeasured overlay observes the available stage size without
        // imposing a new minimum or moving the playback widgets.
        let stage_viewport = adw::BreakpointBin::builder()
            .width_request(1)
            .height_request(1)
            .can_target(false)
            .accessible_role(gtk::AccessibleRole::Presentation)
            .child(&gtk::Box::new(gtk::Orientation::Vertical, 0))
            .build();
        let wide = adw::Breakpoint::new(adw::BreakpointCondition::new_and(
            adw::BreakpointCondition::new_length(
                adw::BreakpointConditionLengthType::MinWidth,
                super::super::frosted::STAGE_WIDE_WIDTH,
                adw::LengthUnit::Px,
            ),
            adw::BreakpointCondition::new_length(
                adw::BreakpointConditionLengthType::MinHeight,
                super::super::frosted::STAGE_WIDE_HEIGHT,
                adw::LengthUnit::Px,
            ),
        ));
        queue_panel.widen_at(&wide);
        stage_viewport.add_breakpoint(wide);
        let background = super::super::frosted::blurred_layer(cover);
        let root = gtk::Overlay::builder()
            .css_classes([
                "now-playing-view",
                "player-controls",
                "design-control-group",
            ])
            .build();
        root.add_overlay(&background);
        root.add_overlay(&stage_viewport);
        root.add_overlay(&view);
        root.set_measure_overlay(&view, true);

        Self {
            root,
            body,
            transport,
            footer_shell,
            footer_clamp,
            footer_volume,
            stage_queue: queue_panel,
            stage_input,
            stage_viewport,
            queue_content,
            contextual_actions,
            footer_transport,
            footer_actions,
            actions,
            clamp: content,
            details,
            back,
            queue,
            queue_markers,
            queue_button,
            favorite,
        }
    }

    pub(super) fn set_stage(&self, immersive: bool, metadata: &gtk::Box) {
        let in_stage = self.queue_content.parent().as_ref()
            == Some(self.stage_queue.content_slot.upcast_ref());
        if in_stage == immersive {
            return;
        }
        let Some(popover) = self.queue_button.popover() else {
            return;
        };
        if immersive {
            self.queue_button.popdown();
            popover.set_child(gtk::Widget::NONE);
            self.stage_queue.content_slot.append(&self.queue_content);
            self.queue_content.add_css_class("stage-queue-list");
            if let Some(title) = self.queue_content.first_child() {
                title.set_visible(false);
            }
            self.contextual_actions.remove(&self.favorite.button);
            metadata.append(&self.favorite.button);
            self.favorite.button.set_halign(gtk::Align::Start);
        } else {
            self.stage_queue.content_slot.remove(&self.queue_content);
            self.queue_content.remove_css_class("stage-queue-list");
            if let Some(title) = self.queue_content.first_child() {
                title.set_visible(true);
            }
            popover.set_child(Some(&self.queue_content));
            metadata.remove(&self.favorite.button);
            self.contextual_actions.prepend(&self.favorite.button);
        }
        self.stage_queue.slot.set_visible(immersive);
        self.contextual_actions.set_visible(!immersive);
    }

    pub(super) fn set_track(&self, id: Option<u32>, artist: Option<&str>, album: Option<&str>) {
        self.favorite.current.set(id);
        self.favorite.render();
        let details = [artist, album]
            .into_iter()
            .flatten()
            .collect::<Vec<_>>()
            .join("\n");
        self.details.set_label(&details);
        self.details
            .set_tooltip_text((!details.is_empty()).then_some(details.as_str()));
        self.details
            .set_visible(self.root.is_child_visible() && !details.is_empty());
    }

    pub(super) fn update_queue(&self, tracklist: &Tracklist) {
        let items = tracklist.queue();
        let same = Some(items.len()) == usize::try_from(self.queue.n_items()).ok()
            && self
                .queue
                .iter::<glib::BoxedAnyObject>()
                .zip(&items)
                .all(|(stored, item)| {
                    stored.is_ok_and(|stored| {
                        let entry = stored.borrow::<QueueEntry>();
                        (entry.id, entry.track_id) == (item.queue_id, item.track.id)
                            && entry.title == item.track.title
                            && entry.artist == item.track.artist_name
                            && entry.duration == item.track.duration_seconds
                    })
                });
        self.queue_markers.set_current(tracklist.current_queue_id());
        if !same {
            let entries: Vec<_> = items
                .iter()
                .map(|item| {
                    glib::BoxedAnyObject::new(QueueEntry {
                        id: item.queue_id,
                        track_id: item.track.id,
                        title: item.track.title.clone(),
                        artist: item.track.artist_name.clone(),
                        duration: item.track.duration_seconds,
                    })
                })
                .collect();
            // The ListView retains its anchor and selection across marker-only
            // changes. Structural changes still use the existing replacement path.
            self.queue_markers.rows.borrow_mut().clear();
            self.queue.splice(0, self.queue.n_items(), &entries);
        }
        self.queue_button.set_sensitive(!items.is_empty());
    }

    pub(super) fn set_icons(&self, icons: IconSet) {
        if self.favorite.icons.replace(icons) != icons {
            self.favorite.render();
        }
    }

    pub(super) fn update_favorites(&self, tracks: &HashSet<u32>) {
        self.favorite.tracks.replace(Some(tracks.clone()));
        self.favorite.render();
    }

    #[cfg(test)]
    pub(super) fn favorite_button(&self) -> &gtk::Button {
        &self.favorite.button
    }

    pub(super) fn queue_button(&self) -> &gtk::MenuButton {
        &self.queue_button
    }
}

fn queue_button(
    queue: &gio::ListStore,
    markers: &Rc<QueueMarkers>,
    controls: &Controls,
) -> (gtk::MenuButton, gtk::Box) {
    let factory = gtk::SignalListItemFactory::new();
    factory.connect_setup(|_, object| {
        if let Some(item) = object.downcast_ref::<gtk::ListItem>() {
            let row = gtk::Box::builder()
                .orientation(gtk::Orientation::Vertical)
                .margin_top(6)
                .margin_bottom(6)
                .margin_start(10)
                .margin_end(10)
                .css_classes(["stage-queue-row"])
                .build();
            let label = || {
                gtk::Label::builder()
                    .xalign(0.0)
                    .single_line_mode(true)
                    .ellipsize(gtk::pango::EllipsizeMode::End)
                    .build()
            };
            let headline = gtk::Box::new(gtk::Orientation::Horizontal, 5);
            let indicator = super::super::queue::current_track_icon();
            headline.append(&indicator);
            let title = label();
            title.set_hexpand(true);
            headline.append(&title);
            row.append(&headline);
            let caption = gtk::Box::new(gtk::Orientation::Horizontal, 6);
            caption.add_css_class("stage-queue-caption");
            let artist = label();
            artist.set_hexpand(true);
            caption.append(&artist);
            let duration = gtk::Label::new(None);
            duration.add_css_class("stage-queue-duration");
            caption.append(&duration);
            row.append(&caption);
            item.set_child(Some(&row));
        }
    });
    factory.connect_bind({
        let markers = markers.clone();
        move |_, object| {
            if let Some(item) = object.downcast_ref::<gtk::ListItem>()
                && let Some(track) = item.item().and_downcast::<glib::BoxedAnyObject>()
                && let Some(row) = item.child()
                && let Some(headline) = row.first_child()
                && let Some(title) = headline.last_child().and_downcast::<gtk::Label>()
                && let Some(caption) = row.last_child()
                && let Some(artist) = caption.first_child().and_downcast::<gtk::Label>()
                && let Some(duration) = caption.last_child().and_downcast::<gtk::Label>()
            {
                let track = track.borrow::<QueueEntry>();
                title.set_label(&track.title);
                markers.rows.borrow_mut().insert(track.id, row.downgrade());
                QueueMarkers::mark(&row, Some(track.id) == markers.current.get());
                let duration_text = crate::ui::format_time(track.duration);
                artist.set_label(track.artist.as_deref().unwrap_or_default());
                duration.set_label(&duration_text);
                row.set_tooltip_text(Some(&format!(
                    "{}\n{} {}",
                    title.text(),
                    artist.text(),
                    duration_text,
                )));
            }
        }
    });
    factory.connect_unbind({
        let markers = markers.clone();
        move |_, object| {
            if let Some(item) = object.downcast_ref::<gtk::ListItem>()
                && let Some(track) = item.item().and_downcast::<glib::BoxedAnyObject>()
            {
                markers
                    .rows
                    .borrow_mut()
                    .remove(&track.borrow::<QueueEntry>().id);
            }
        }
    });
    let selection = gtk::SingleSelection::new(Some(queue.clone()));
    selection.set_autoselect(false);
    selection.set_can_unselect(true);
    selection.set_selected(gtk::INVALID_LIST_POSITION);
    let list = gtk::ListView::new(Some(selection), Some(factory));
    list.set_single_click_activate(true);
    list.update_property(&[gtk::accessible::Property::Label("Playback queue")]);
    list.connect_activate({
        let controls = controls.clone();
        move |_, index| {
            if let Ok(index) = usize::try_from(index) {
                controls.skip_to_position(index, true);
            }
        }
    });

    let queue_title = gtk::Label::builder()
        .label("Playback queue")
        .css_classes(["heading"])
        .margin_top(6)
        .margin_bottom(6)
        .build();
    let scrolled = gtk::ScrolledWindow::builder()
        .hscrollbar_policy(gtk::PolicyType::Never)
        .min_content_width(240)
        .min_content_height(180)
        .max_content_height(360)
        .propagate_natural_height(true)
        .vexpand(true)
        .child(&list)
        .build();
    let content = gtk::Box::new(gtk::Orientation::Vertical, 0);
    content.append(&queue_title);
    content.append(&scrolled);
    let popover = gtk::Popover::builder().child(&content).build();
    let button = gtk::MenuButton::builder()
        .icon_name("view-list-symbolic")
        .tooltip_text("Playback queue")
        .popover(&popover)
        .sensitive(false)
        .build();
    button.update_property(&[gtk::accessible::Property::Label("Playback queue")]);
    (button, content)
}
