use std::{
    cell::{Cell, RefCell},
    collections::HashSet,
    future::Future,
    rc::Rc,
};

use controls_module::{controls::Controls, tracklist::Tracklist};
use gtk4::{self as gtk, glib};
use libadwaita::{self as adw, prelude::*};

#[derive(Clone)]
pub(super) struct NowPlayingView {
    pub(super) root: gtk::Overlay,
    pub(super) body: gtk::Box,
    pub(super) transport: gtk::Box,
    pub(super) footer_shell: gtk::Overlay,
    pub(super) footer_volume: gtk::Box,
    pub(super) stage_queue: super::stage::QueuePanel,
    queue_content: gtk::Box,
    pub(super) contextual_actions: gtk::Box,
    pub(super) footer_transport: gtk::Box,
    pub(super) footer_actions: gtk::Box,
    pub(super) stage_label: gtk::Label,
    pub(super) actions: gtk::Box,
    pub(super) clamp: adw::Clamp,
    pub(super) details: gtk::Label,
    pub(super) back: gtk::Button,
    queue: gtk::StringList,
    queue_button: gtk::MenuButton,
    favorite: Rc<Favorite>,
}

struct Favorite {
    button: gtk::Button,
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
        self.button.set_icon_name(if selected {
            "starred-symbolic"
        } else {
            "non-starred-symbolic"
        });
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
            button: gtk::Button::new(),
            current: Cell::new(None),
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

        let queue = gtk::StringList::new(&[]);
        let (queue_button, queue_content) = queue_button(&queue, controls);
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
            .margin_start(16)
            .margin_end(16)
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
            .vexpand(true)
            .child(&content)
            .build();
        let view = gtk::Box::builder()
            .orientation(gtk::Orientation::Vertical)
            .build();
        view.append(&header);
        let queue_panel = super::stage::QueuePanel::new();
        let scrolling_stage = gtk::Overlay::builder().child(&scroll).vexpand(true).build();
        scrolling_stage.add_overlay(&queue_panel.overlay);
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
        queue_panel.bind_escape(&view);
        let stage_label = gtk::Label::builder()
            .label("NOW PLAYING")
            .xalign(0.0)
            .css_classes(["detail-kind"])
            .visible(false)
            .build();
        let background = super::super::frosted::blurred_layer(cover);
        let root = gtk::Overlay::builder()
            .css_classes([
                "now-playing-view",
                "player-controls",
                "design-control-group",
            ])
            .build();
        root.add_overlay(&background);
        root.add_overlay(&view);
        root.set_measure_overlay(&view, true);

        Self {
            root,
            body,
            transport,
            footer_shell,
            footer_volume,
            stage_queue: queue_panel,
            queue_content,
            contextual_actions,
            footer_transport,
            footer_actions,
            stage_label,
            actions,
            clamp: content,
            details,
            back,
            queue,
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
        self.stage_queue.overlay.set_visible(immersive);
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
        let current = tracklist.current_queue_id();
        let labels: Vec<_> = tracklist
            .queue()
            .into_iter()
            .map(|item| {
                let mut label = String::new();
                if Some(item.queue_id) == current {
                    label.push_str("Current track · ");
                }
                label.push_str(&item.track.title);
                label.push('\n');
                if let Some(artist) = &item.track.artist_name {
                    label.push_str(artist);
                    label.push_str(" · ");
                }
                label.push_str(&crate::ui::format_time(item.track.duration_seconds));
                label
            })
            .collect();
        let labels: Vec<_> = labels.iter().map(String::as_str).collect();
        if usize::try_from(self.queue.n_items()).ok() != Some(labels.len())
            || labels.iter().enumerate().any(|(index, label)| {
                self.queue
                    .string(u32::try_from(index).unwrap_or(u32::MAX))
                    .as_deref()
                    != Some(*label)
            })
        {
            self.queue.splice(0, self.queue.n_items(), &labels);
        }
        self.queue_button.set_sensitive(!labels.is_empty());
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

fn queue_button(queue: &gtk::StringList, controls: &Controls) -> (gtk::MenuButton, gtk::Box) {
    let factory = gtk::SignalListItemFactory::new();
    factory.connect_setup(|_, object| {
        if let Some(item) = object.downcast_ref::<gtk::ListItem>() {
            let label = gtk::Label::builder()
                .xalign(0.0)
                .lines(2)
                .wrap(false)
                .ellipsize(gtk::pango::EllipsizeMode::End)
                .margin_top(6)
                .margin_bottom(6)
                .margin_start(10)
                .margin_end(10)
                .build();
            item.set_child(Some(&label));
        }
    });
    factory.connect_bind(|_, object| {
        if let Some(item) = object.downcast_ref::<gtk::ListItem>()
            && let Some(track) = item.item().and_downcast::<gtk::StringObject>()
            && let Some(label) = item.child().and_downcast::<gtk::Label>()
        {
            label.set_label(&track.string());
            label.set_tooltip_text(Some(&track.string()));
        }
    });
    let selection = gtk::SingleSelection::new(Some(queue.clone()));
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
