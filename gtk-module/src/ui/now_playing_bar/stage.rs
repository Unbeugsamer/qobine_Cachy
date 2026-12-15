use std::{
    cell::{Cell, RefCell},
    rc::Rc,
    time::Duration,
};

use gtk4::{self as gtk, gdk, glib, prelude::*};

fn cancel(source: &RefCell<Option<glib::SourceId>>) {
    if let Some(source) = source.take() {
        source.remove();
    }
}

pub(super) fn player_material(
    shell: &gtk::Overlay,
    output_menu: &gtk::MenuButton,
    seek: &gtk::Scale,
    volume: &gtk::Scale,
) {
    let motion = gtk::EventControllerMotion::new();
    let focus = gtk::EventControllerFocus::new();
    let timer = Rc::new(RefCell::new(None));
    let activity = {
        let shell = shell.downgrade();
        let motion = motion.downgrade();
        let focus = focus.downgrade();
        let output = output_menu.downgrade();
        let timer = timer.clone();
        move || {
            cancel(&timer);
            let Some(shell) = shell.upgrade().filter(WidgetExt::is_mapped) else {
                return;
            };
            shell.add_css_class("stage-player-active");
            if motion
                .upgrade()
                .is_some_and(|motion| motion.contains_pointer())
                || focus.upgrade().is_some_and(|focus| focus.contains_focus())
                || output.upgrade().is_some_and(|menu| menu.is_active())
            {
                return;
            }
            let shell = shell.downgrade();
            let pending = Rc::downgrade(&timer);
            timer.replace(Some(glib::timeout_add_local_once(
                Duration::from_secs(2),
                move || {
                    if let Some(timer) = pending.upgrade() {
                        timer.take();
                    }
                    if let Some(shell) = shell.upgrade() {
                        shell.remove_css_class("stage-player-active");
                    }
                },
            )));
        }
    };
    motion.connect_contains_pointer_notify({
        let activity = activity.clone();
        move |_| activity()
    });
    focus.connect_contains_focus_notify({
        let activity = activity.clone();
        move |_| activity()
    });
    output_menu.connect_active_notify({
        let activity = activity.clone();
        move |_| activity()
    });
    for scale in [seek, volume] {
        scale.connect_change_value({
            let activity = activity.clone();
            move |_, _, _| {
                activity();
                glib::Propagation::Proceed
            }
        });
    }
    let input = gtk::EventControllerLegacy::new();
    input.set_propagation_phase(gtk::PropagationPhase::Capture);
    input.connect_event(move |_, event| {
        if matches!(
            event.event_type(),
            gdk::EventType::ButtonPress
                | gdk::EventType::ButtonRelease
                | gdk::EventType::TouchBegin
                | gdk::EventType::TouchEnd
                | gdk::EventType::TouchCancel
                | gdk::EventType::KeyPress
        ) {
            activity();
        }
        glib::Propagation::Proceed
    });
    shell.add_controller(input);
    shell.add_controller(motion);
    shell.add_controller(focus);
    shell.connect_unmap(move |shell| {
        cancel(&timer);
        shell.remove_css_class("stage-player-active");
    });
}

#[derive(Clone, Copy)]
enum QueueTransition {
    Open,
    Close,
}

struct RevealState {
    reveal: glib::WeakRef<gtk::Revealer>,
    fade: glib::WeakRef<gtk::Revealer>,
    toggle: glib::WeakRef<gtk::ToggleButton>,
    close: glib::WeakRef<gtk::Button>,
    pin: glib::WeakRef<gtk::ToggleButton>,
    hover: Cell<bool>,
    focus: Cell<bool>,
    timer: RefCell<Option<glib::SourceId>>,
}

impl RevealState {
    fn is_open(&self) -> bool {
        self.reveal
            .upgrade()
            .is_some_and(|reveal| reveal.reveals_child())
    }

    fn set_open(&self, open: bool) {
        cancel(&self.timer);
        if let Some(reveal) = self.reveal.upgrade() {
            reveal.set_reveal_child(open);
        }
        if let Some(fade) = self.fade.upgrade() {
            fade.set_reveal_child(open);
        }
        if let Some(toggle) = self.toggle.upgrade() {
            toggle.set_active(open);
        }
    }

    fn is_pinned(&self) -> bool {
        self.pin.upgrade().is_some_and(|pin| pin.is_active())
    }

    fn reset(&self) {
        if let Some(pin) = self.pin.upgrade() {
            pin.set_active(false);
        }
        self.hover.set(false);
        self.focus.set(false);
        self.set_open(false);
    }

    fn refresh(self: &Rc<Self>) {
        cancel(&self.timer);
        let transition = match (
            self.is_open(),
            self.hover.get(),
            self.focus.get(),
            self.is_pinned(),
        ) {
            (false, true, _, _) => QueueTransition::Open,
            (true, false, false, false) => QueueTransition::Close,
            _ => return,
        };
        let duration = match transition {
            QueueTransition::Open => Duration::from_millis(250),
            QueueTransition::Close => Duration::from_millis(800),
        };
        let state = Rc::downgrade(self);
        self.timer
            .replace(Some(glib::timeout_add_local_once(duration, move || {
                if let Some(state) = state.upgrade() {
                    state.timer.take();
                    state.set_open(matches!(transition, QueueTransition::Open));
                }
            })));
    }

    fn open_from_button(&self) {
        self.set_open(true);
        if let Some(close) = self.close.upgrade() {
            close.grab_focus();
        }
    }

    fn escape(&self) -> bool {
        if self.is_open() && !self.is_pinned() {
            self.dismiss();
            true
        } else {
            false
        }
    }

    fn dismiss(&self) {
        if self.focus.get()
            && let Some(toggle) = self.toggle.upgrade()
        {
            toggle.grab_focus();
        }
        self.set_open(false);
    }
}

#[derive(Clone)]
pub(super) struct QueuePanel {
    pub(super) overlay: gtk::Box,
    pub(super) content_slot: gtk::Box,
    pub(super) tools: gtk::Box,
    pub(super) toggle: gtk::ToggleButton,
    state: Rc<RevealState>,
}

impl QueuePanel {
    pub(super) fn new() -> Self {
        let button = |icon: &str, description: &str| {
            let button = gtk::Button::builder()
                .icon_name(icon)
                .tooltip_text(description)
                .css_classes(["flat"])
                .build();
            button.update_property(&[gtk::accessible::Property::Label(description)]);
            button
        };
        let toggle = gtk::ToggleButton::builder()
            .icon_name("view-list-ordered-symbolic")
            .tooltip_text("Playback queue")
            .css_classes(["flat", "stage-queue-toggle"])
            .build();
        toggle.update_property(&[gtk::accessible::Property::Label("Playback queue")]);
        let hint = button("go-previous-symbolic", "Show playback queue");
        hint.add_css_class("stage-queue-hint");
        hint.set_valign(gtk::Align::Center);
        let pin = gtk::ToggleButton::builder()
            .icon_name("view-pin-symbolic")
            .css_classes(["flat", "stage-queue-pin"])
            .tooltip_text("Pin playback queue")
            .build();
        pin.update_property(&[gtk::accessible::Property::Label("Pin playback queue")]);
        let close = button("window-close-symbolic", "Close playback queue");
        let title = gtk::Label::builder()
            .label("Up next")
            .hexpand(true)
            .xalign(0.0)
            .css_classes(["heading"])
            .accessible_role(gtk::AccessibleRole::Heading)
            .build();
        let tools = gtk::Box::new(gtk::Orientation::Horizontal, 2);
        let header = gtk::Box::new(gtk::Orientation::Horizontal, 6);
        header.append(&title);
        header.append(&tools);
        header.append(&pin);
        header.append(&close);
        let content_slot = gtk::Box::new(gtk::Orientation::Vertical, 0);
        content_slot.set_vexpand(true);
        let panel = gtk::Box::builder()
            .orientation(gtk::Orientation::Vertical)
            .spacing(4)
            .width_request(350)
            .css_classes(["stage-queue"])
            .build();
        panel.append(&header);
        panel.append(&content_slot);
        let fade = gtk::Revealer::builder()
            .transition_type(gtk::RevealerTransitionType::Crossfade)
            .transition_duration(220)
            .child(&panel)
            .build();
        let reveal = gtk::Revealer::builder()
            .transition_type(gtk::RevealerTransitionType::SlideLeft)
            .transition_duration(220)
            .child(&fade)
            .build();
        // One hover region covers the hint and panel so crossing between them
        // does not immediately close the queue.
        let overlay = gtk::Box::builder()
            .orientation(gtk::Orientation::Horizontal)
            .halign(gtk::Align::End)
            .valign(gtk::Align::Fill)
            .margin_top(6)
            .margin_bottom(6)
            .visible(false)
            .build();
        overlay.append(&reveal);
        overlay.append(&hint);
        let state = Rc::new(RevealState {
            reveal: reveal.downgrade(),
            fade: fade.downgrade(),
            toggle: toggle.downgrade(),
            close: close.downgrade(),
            pin: pin.downgrade(),
            hover: Cell::new(false),
            focus: Cell::new(false),
            timer: RefCell::default(),
        });
        let motion = gtk::EventControllerMotion::new();
        motion.connect_contains_pointer_notify({
            let state = state.clone();
            move |motion| {
                state.hover.set(motion.contains_pointer());
                state.refresh();
            }
        });
        overlay.add_controller(motion);
        let focus = gtk::EventControllerFocus::new();
        focus.connect_contains_focus_notify({
            let state = state.clone();
            move |focus| {
                state.focus.set(focus.contains_focus());
                state.refresh();
            }
        });
        overlay.add_controller(focus);
        hint.connect_clicked({
            let state = state.clone();
            move |_| state.open_from_button()
        });
        toggle.connect_clicked({
            let state = state.clone();
            move |_| {
                if state.is_open() {
                    if let Some(pin) = state.pin.upgrade() {
                        pin.set_active(false);
                    }
                    state.dismiss();
                } else {
                    state.open_from_button();
                }
            }
        });
        close.connect_clicked({
            let state = state.clone();
            move |_| {
                if let Some(pin) = state.pin.upgrade() {
                    pin.set_active(false);
                }
                state.dismiss();
            }
        });
        pin.connect_toggled({
            let state = state.clone();
            move |_| state.refresh()
        });
        overlay.connect_unmap({
            let state = state.clone();
            move |_| state.reset()
        });
        super::super::frosted::observe_window(&overlay, move |window| {
            let animate =
                window.has_css_class("motion-normal") || window.has_css_class("motion-enhanced");
            let duration = if animate { 220 } else { 0 };
            reveal.set_transition_duration(duration);
            fade.set_transition_duration(duration);
        });
        Self {
            overlay,
            content_slot,
            tools,
            toggle,
            state,
        }
    }

    #[cfg(test)]
    pub(super) fn fixture_hover(&self, hovered: bool) {
        self.state.hover.set(hovered);
        self.state.refresh();
    }

    #[cfg(test)]
    pub(super) fn fixture_escape(&self) -> bool {
        self.state.escape()
    }

    pub(super) fn bind_escape(&self, view: &impl IsA<gtk::Widget>) {
        let key = gtk::EventControllerKey::new();
        key.set_propagation_phase(gtk::PropagationPhase::Capture);
        key.connect_key_pressed({
            let state = self.state.clone();
            move |_, key, _, _| {
                if key == gdk::Key::Escape && state.escape() {
                    glib::Propagation::Stop
                } else {
                    glib::Propagation::Proceed
                }
            }
        });
        view.add_controller(key);
    }
}
