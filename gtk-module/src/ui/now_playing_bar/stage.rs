use std::{
    cell::{Cell, RefCell},
    rc::Rc,
    time::Duration,
};

use gtk4::{self as gtk, gdk, glib, prelude::*};

mod metadata_layout {
    use gtk::{graphene, gsk, prelude::*, subclass::prelude::*};
    use gtk4 as gtk;

    #[derive(Default)]
    pub struct MetadataLayout;

    #[glib::object_subclass]
    impl ObjectSubclass for MetadataLayout {
        const NAME: &'static str = "QobineStageMetadataLayout";
        type Type = super::MetadataLayout;
        type ParentType = gtk::LayoutManager;
    }

    impl ObjectImpl for MetadataLayout {}

    impl LayoutManagerImpl for MetadataLayout {
        fn measure(
            &self,
            widget: &gtk::Widget,
            orientation: gtk::Orientation,
            _size: i32,
        ) -> (i32, i32, i32, i32) {
            if orientation == gtk::Orientation::Horizontal
                && let Some(child) = widget.first_child()
            {
                return child.measure(orientation, -1);
            }
            // Only the artwork measures the row vertically.
            (0, 0, -1, -1)
        }

        fn allocate(&self, widget: &gtk::Widget, width: i32, height: i32, _baseline: i32) {
            if let Some(child) = widget.first_child() {
                let inset = height.saturating_mul(3) / 10;
                let y = num_traits::cast(inset).unwrap_or_default();
                child.allocate(
                    width,
                    height.saturating_sub(inset),
                    -1,
                    Some(gsk::Transform::new().translate(&graphene::Point::new(0.0, y))),
                );
            }
        }
    }
}

glib::wrapper! {
    pub struct MetadataLayout(ObjectSubclass<metadata_layout::MetadataLayout>)
        @extends gtk::LayoutManager;
}

pub(super) const STAGE_INSET: i32 = 16;
const COLUMN_GAP: i32 = 24;
const MIN_COVER: i32 = 120;

fn allocate_at(child: &gtk::Widget, x: i32, width: i32, height: i32) {
    let x = num_traits::cast(x).unwrap_or_default();
    child.allocate(
        width,
        height,
        -1,
        Some(gtk::gsk::Transform::new().translate(&gtk::graphene::Point::new(x, 0.0))),
    );
}

mod stage_layout {
    use gtk::{prelude::*, subclass::prelude::*};
    use gtk4 as gtk;

    #[derive(Default)]
    pub struct StageLayout {
        pub(super) columns: glib::WeakRef<gtk::Box>,
        pub(super) panel: glib::WeakRef<libadwaita::Clamp>,
    }

    #[glib::object_subclass]
    impl ObjectSubclass for StageLayout {
        const NAME: &'static str = "QobineStageLayout";
        type Type = super::StageLayout;
        type ParentType = gtk::LayoutManager;
    }

    impl ObjectImpl for StageLayout {}

    impl LayoutManagerImpl for StageLayout {
        fn measure(
            &self,
            widget: &gtk::Widget,
            orientation: gtk::Orientation,
            size: i32,
        ) -> (i32, i32, i32, i32) {
            // The queue never participates in the window size request.
            widget
                .first_child()
                .map_or((0, 0, -1, -1), |stage| stage.measure(orientation, size))
        }

        fn allocate(&self, widget: &gtk::Widget, width: i32, height: i32, _baseline: i32) {
            let Some(stage) = widget.first_child() else {
                return;
            };
            let queue = stage.next_sibling().filter(WidgetExt::should_layout);
            let queue_width = queue.as_ref().map_or(0, |queue| {
                queue.measure(gtk::Orientation::Horizontal, -1).1.min(width)
            });
            // Reserve the endpoint width from the beginning of opening
            // until the panel has fully cleared the stage on closing.
            let reserved_width = queue
                .as_ref()
                .and_then(|slot| {
                    let reveal = slot.first_child().and_downcast::<gtk::Revealer>()?;
                    let hint = slot.last_child()?;
                    let hint_width = hint.measure(gtk::Orientation::Horizontal, -1).1;
                    if !reveal.reveals_child() && queue_width <= hint_width {
                        return Some(hint_width);
                    }
                    let panel_width = self
                        .panel
                        .upgrade()?
                        .measure(gtk::Orientation::Horizontal, -1)
                        .1;
                    Some(hint_width.saturating_add(panel_width).min(width))
                })
                .unwrap_or(queue_width);
            if let Some(columns) = self.columns.upgrade()
                && let Some(layout) = columns
                    .layout_manager()
                    .and_downcast::<super::StageColumns>()
                && layout.imp().viewport.replace((width, reserved_width)) != (width, reserved_width)
            {
                columns.queue_resize();
            }
            stage.allocate(width, height, -1, None);
            if let Some(queue) = queue {
                super::allocate_at(
                    &queue,
                    width.saturating_sub(queue_width),
                    queue_width,
                    height,
                );
            }
        }
    }
}

glib::wrapper! {
    pub struct StageLayout(ObjectSubclass<stage_layout::StageLayout>)
        @extends gtk::LayoutManager;
}

impl StageLayout {
    pub(super) fn for_columns(columns: &gtk::Box, queue: &QueuePanel) -> Self {
        use gtk::subclass::prelude::ObjectSubclassIsExt;

        let layout: Self = glib::Object::new();
        layout.imp().columns.set(Some(columns));
        layout.imp().panel.set(Some(&queue.panel_width));
        layout
    }
}

mod columns {
    use std::cell::Cell;

    use gtk::{prelude::*, subclass::prelude::*};
    use gtk4 as gtk;

    #[derive(Default)]
    pub struct StageColumns {
        pub(super) viewport: Cell<(i32, i32)>,
        pub(super) metadata: glib::WeakRef<gtk::Box>,
    }

    #[glib::object_subclass]
    impl ObjectSubclass for StageColumns {
        const NAME: &'static str = "QobineStageColumns";
        type Type = super::StageColumns;
        type ParentType = gtk::LayoutManager;
    }

    impl ObjectImpl for StageColumns {}

    impl LayoutManagerImpl for StageColumns {
        fn request_mode(&self, _widget: &gtk::Widget) -> gtk::SizeRequestMode {
            gtk::SizeRequestMode::HeightForWidth
        }

        fn measure(
            &self,
            widget: &gtk::Widget,
            orientation: gtk::Orientation,
            size: i32,
        ) -> (i32, i32, i32, i32) {
            let Some(cover) = widget.first_child() else {
                return (0, 0, -1, -1);
            };
            if orientation == gtk::Orientation::Horizontal {
                let (min, natural, _, _) = cover.measure(orientation, -1);
                let columns_width =
                    |artwork: i32| artwork.saturating_mul(2).saturating_add(super::COLUMN_GAP);
                return (columns_width(min), columns_width(natural), -1, -1);
            }

            let (_, cover_width, _, _) = self.geometry(size.max(0));
            cover.measure(orientation, if size == -1 { -1 } else { cover_width })
        }

        fn allocate(&self, widget: &gtk::Widget, width: i32, height: i32, _baseline: i32) {
            if let Some(cover) = widget.first_child()
                && let Some(metadata) = cover.next_sibling()
            {
                let (x, cover_width, text_x, text_width) = self.geometry(width);
                super::allocate_at(&cover, x, cover_width, height);
                super::allocate_at(&metadata, text_x, text_width, height);
            }
        }
    }

    impl StageColumns {
        fn geometry(&self, width: i32) -> (i32, i32, i32, i32) {
            let (viewport, queue) = self.viewport.get();
            let gap = super::COLUMN_GAP.min(width);
            let cover = width.saturating_sub(gap) / 2;
            let text_x = cover.saturating_add(gap);
            let text_width = width.saturating_sub(text_x);
            if queue == 0 {
                return (0, cover, text_x, text_width);
            }

            // The clamp keeps the full-width stage centered. The reserved
            // queue width is stable throughout the slide.
            let left = viewport.saturating_sub(width).max(0) / 2;
            let right = viewport
                .saturating_sub(queue)
                .saturating_sub(left)
                .saturating_sub(12)
                .clamp(0, width);
            let natural = self
                .metadata
                .upgrade()
                .map_or(120, |text| text.measure(gtk::Orientation::Horizontal, -1).1);
            let readable = natural.clamp(120, 224).min(text_width);
            let gap = gap.min(right.saturating_sub(cover).saturating_sub(readable).max(12));
            // Compress the text and gap first. Use the left margin before
            // reducing the cover, and only then if the two columns cannot fit.
            let needed = cover.saturating_add(gap).saturating_add(readable);
            let shift = needed
                .saturating_sub(right)
                .clamp(0, left.saturating_sub(super::STAGE_INSET).max(0));
            let room = right.saturating_add(shift).saturating_sub(gap).max(0);
            let readable = readable
                .min((room.saturating_mul(45) / 100).max(120))
                .min(room.saturating_sub(cover.min(super::MIN_COVER)).max(0));
            let cover = cover.min(room.saturating_sub(readable));
            let text_x = cover.saturating_add(gap).saturating_sub(shift);
            (
                shift.saturating_neg(),
                cover,
                text_x,
                right.saturating_sub(text_x).max(0),
            )
        }
    }
}

glib::wrapper! {
    pub struct StageColumns(ObjectSubclass<columns::StageColumns>)
        @extends gtk::LayoutManager;
}

impl StageColumns {
    pub(super) fn new(metadata: &gtk::Box) -> Self {
        use gtk::subclass::prelude::ObjectSubclassIsExt;

        let layout: Self = glib::Object::new();
        layout.imp().metadata.set(Some(metadata));
        layout
    }
}

fn cancel(source: &RefCell<Option<glib::SourceId>>) {
    if let Some(source) = source.take() {
        source.remove();
    }
}

#[derive(Clone, Copy, PartialEq)]
enum InputKind {
    Pointer,
    Keyboard,
}

#[derive(Default)]
pub(super) struct StageInput {
    kind: Cell<Option<InputKind>>,
    listeners: RefCell<Vec<Rc<dyn Fn()>>>,
}

impl StageInput {
    pub(super) fn bind(self: &Rc<Self>, view: &gtk::Box, queue: &QueuePanel) {
        let pointer = gtk::GestureClick::new();
        pointer.set_button(0);
        pointer.set_propagation_phase(gtk::PropagationPhase::Capture);
        pointer.connect_pressed({
            let input = self.clone();
            move |_, _, _, _| input.set(Some(InputKind::Pointer))
        });
        view.add_controller(pointer);
        let keyboard = gtk::EventControllerKey::new();
        keyboard.set_propagation_phase(gtk::PropagationPhase::Capture);
        keyboard.connect_key_pressed({
            let input = self.clone();
            let queue = queue.state.clone();
            move |_, key, _, _| {
                input.set(Some(InputKind::Keyboard));
                if key == gdk::Key::Escape && queue.escape() {
                    glib::Propagation::Stop
                } else {
                    glib::Propagation::Proceed
                }
            }
        });
        view.add_controller(keyboard);
        view.connect_unmap({
            let input = self.clone();
            move |_| input.set(None)
        });
    }

    fn set(&self, kind: Option<InputKind>) {
        if self.kind.replace(kind) != kind {
            for listener in self.listeners.borrow().iter() {
                listener();
            }
        }
    }

    fn is_keyboard(&self, window: &gtk::Window) -> bool {
        self.kind.get().map_or_else(
            || window.gets_focus_visible(),
            |kind| kind == InputKind::Keyboard,
        )
    }
}

// GTK retains the focused widget after a click. Only visible keyboard focus
// should hold either surface open once the pointer and the interaction leave.
fn watch_keyboard_focus(
    widget: &impl IsA<gtk::Widget>,
    input: &Rc<StageInput>,
    changed: impl Fn(bool) + 'static,
) {
    let update = {
        let widget = widget.downgrade();
        let input = Rc::downgrade(input);
        Rc::new(move || {
            let keyboard = widget
                .upgrade()
                .filter(WidgetExt::is_mapped)
                .is_some_and(|widget| {
                    let Some(window) = widget.root().and_downcast::<gtk::Window>() else {
                        return false;
                    };
                    input
                        .upgrade()
                        .is_some_and(|input| input.is_keyboard(&window))
                        && !window.state_flags().contains(gtk::StateFlags::BACKDROP)
                        && GtkWindowExt::focus(&window).is_some_and(|focus| {
                            focus == *widget.upcast_ref() || focus.is_ancestor(&widget)
                        })
                });
            changed(keyboard);
        })
    };
    input.listeners.borrow_mut().push(update.clone());
    let handler = Rc::new(RefCell::new(None));
    widget.connect_map({
        let handler = handler.clone();
        let update = update.clone();
        move |widget| {
            if let Some(window) = widget.root().and_downcast::<gtk::Window>() {
                let visibility = window.connect_focus_visible_notify({
                    let update = update.clone();
                    move |_| update()
                });
                let focus = window.connect_focus_widget_notify({
                    let update = update.clone();
                    move |_| update()
                });
                handler.replace(Some((window.downgrade(), [visibility, focus])));
            }
            update();
        }
    });
    widget.connect_state_flags_changed(move |widget, previous| {
        if previous.contains(gtk::StateFlags::BACKDROP)
            != widget.state_flags().contains(gtk::StateFlags::BACKDROP)
        {
            update();
        }
    });
    widget.connect_unmap(move |_| {
        if let Some((window, ids)) = handler.take()
            && let Some(window) = window.upgrade()
        {
            for id in ids {
                window.disconnect(id);
            }
        }
    });
}

fn watch_press(widget: &impl IsA<gtk::Widget>, changed: impl Fn(bool) + 'static) {
    let input = gtk::EventControllerLegacy::new();
    input.set_propagation_phase(gtk::PropagationPhase::Capture);
    input.connect_event(move |_, event| {
        match event.event_type() {
            gdk::EventType::ButtonPress | gdk::EventType::TouchBegin => changed(true),
            gdk::EventType::ButtonRelease
            | gdk::EventType::TouchEnd
            | gdk::EventType::TouchCancel
            | gdk::EventType::GrabBroken => changed(false),
            _ => {}
        }
        glib::Propagation::Proceed
    });
    widget.add_controller(input);
}

pub(super) fn player_material(
    shell: &gtk::Overlay,
    input: &Rc<StageInput>,
    output_menu: &gtk::MenuButton,
    seek: &gtk::Scale,
    volume: &gtk::Scale,
) {
    let motion = gtk::EventControllerMotion::new();
    let timer = Rc::new(RefCell::new(None));
    let hovered = Rc::new(Cell::new(false));
    let keyboard = Rc::new(Cell::new(false));
    let pressed = Rc::new(Cell::new(false));
    let activity = {
        let shell = shell.downgrade();
        let hovered = hovered.clone();
        let keyboard = keyboard.clone();
        let pressed = pressed.clone();
        let output = output_menu.downgrade();
        let timer = timer.clone();
        move || {
            cancel(&timer);
            let Some(shell) = shell.upgrade().filter(WidgetExt::is_mapped) else {
                return;
            };
            shell.add_css_class("stage-player-active");
            if hovered.get()
                || keyboard.get()
                || pressed.get()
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
        let hovered = hovered.clone();
        move |motion| {
            hovered.set(motion.contains_pointer());
            activity();
        }
    });
    watch_keyboard_focus(shell, input, {
        let activity = activity.clone();
        let keyboard = keyboard.clone();
        let shell = shell.downgrade();
        move |focused| {
            if keyboard.replace(focused) != focused {
                if let Some(shell) = shell.upgrade() {
                    if focused {
                        shell.add_css_class("stage-keyboard-focus");
                    } else {
                        shell.remove_css_class("stage-keyboard-focus");
                    }
                }
                activity();
            }
        }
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
    watch_press(shell, {
        let pressed = pressed.clone();
        move |down| {
            pressed.set(down);
            activity();
        }
    });
    shell.add_controller(motion);
    shell.connect_unmap(move |shell| {
        cancel(&timer);
        hovered.set(false);
        keyboard.set(false);
        pressed.set(false);
        shell.remove_css_class("stage-player-active");
        shell.remove_css_class("stage-keyboard-focus");
    });
}

#[derive(Clone, Copy)]
enum QueueTransition {
    Open,
    Close,
}

struct RevealState {
    input: std::rc::Weak<StageInput>,
    reveal: glib::WeakRef<gtk::Revealer>,
    fade: glib::WeakRef<gtk::Revealer>,
    toggle: glib::WeakRef<gtk::ToggleButton>,
    hint: glib::WeakRef<gtk::Button>,
    close: glib::WeakRef<gtk::Button>,
    pin: glib::WeakRef<gtk::ToggleButton>,
    hover: Cell<bool>,
    suppress_hover: Cell<bool>,
    keyboard: Cell<bool>,
    pressed: Cell<bool>,
    menu: Cell<bool>,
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
            toggle.set_tooltip_text(Some(if open {
                "Close playback queue"
            } else {
                "Show playback queue"
            }));
        }
        if let Some(hint) = self.hint.upgrade() {
            // Keep the edge target in place for pointer and keyboard focus.
            // When open it serves as another way to dismiss the panel.
            let label = if open {
                "Close playback queue"
            } else {
                "Show playback queue"
            };
            hint.set_tooltip_text(Some(label));
            hint.update_property(&[gtk::accessible::Property::Label(label)]);
            hint.set_icon_name(if open {
                "go-next-symbolic"
            } else {
                "go-previous-symbolic"
            });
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
        self.suppress_hover.set(false);
        self.keyboard.set(false);
        self.pressed.set(false);
        self.menu.set(false);
        self.set_open(false);
    }

    fn refresh(self: &Rc<Self>) {
        self.refresh_with_close_delay(Duration::from_millis(800));
    }

    fn refresh_with_close_delay(self: &Rc<Self>, close_delay: Duration) {
        cancel(&self.timer);
        let transition = match (
            self.is_open(),
            self.hover.get() && !self.suppress_hover.get(),
            self.keyboard.get() || self.pressed.get() || self.menu.get() || self.is_pinned(),
        ) {
            (false, true, _) => QueueTransition::Open,
            (true, false, false) => QueueTransition::Close,
            _ => return,
        };
        let duration = match transition {
            QueueTransition::Open => Duration::from_millis(250),
            QueueTransition::Close => close_delay,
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

    fn open_from_button(self: &Rc<Self>, button: &impl IsA<gtk::Widget>) {
        self.suppress_hover.set(false);
        self.set_open(true);
        if button
            .root()
            .and_downcast::<gtk::Window>()
            .zip(self.input.upgrade())
            .is_some_and(|(window, input)| input.is_keyboard(&window))
            && let Some(close) = self.close.upgrade()
        {
            close.grab_focus();
        }
        // An explicit activation without hover (for example touch) leaves
        // enough time to interact with the panel or reach its pin.
        self.refresh_with_close_delay(Duration::from_secs(2));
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
        self.suppress_hover.set(self.hover.get());
        if self.keyboard.get()
            && let Some(toggle) = self.toggle.upgrade()
        {
            toggle.grab_focus();
        }
        self.set_open(false);
    }
}

#[derive(Clone)]
pub(super) struct QueuePanel {
    pub(super) slot: gtk::Box,
    pub(super) content_slot: gtk::Box,
    pub(super) tools: gtk::Box,
    pub(super) toggle: gtk::ToggleButton,
    panel_width: libadwaita::Clamp,
    state: Rc<RevealState>,
}

impl QueuePanel {
    pub(super) fn new(input: &Rc<StageInput>) -> Self {
        let queue_width = super::super::frosted::STAGE_QUEUE_WIDTH;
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
        close.add_css_class("stage-queue-close");
        let title = gtk::Label::builder()
            .label("Queue")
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
            .width_request(queue_width)
            .css_classes(["stage-queue"])
            .build();
        panel.append(&header);
        panel.append(&content_slot);
        let panel_width = libadwaita::Clamp::builder()
            .maximum_size(queue_width)
            .tightening_threshold(queue_width)
            .child(&panel)
            .build();
        let fade = gtk::Revealer::builder()
            .transition_type(gtk::RevealerTransitionType::Crossfade)
            .transition_duration(220)
            .child(&panel_width)
            .build();
        let reveal = gtk::Revealer::builder()
            .transition_type(gtk::RevealerTransitionType::SlideLeft)
            .transition_duration(220)
            .child(&fade)
            .build();
        // One hover region covers the hint and panel so crossing between them
        // does not immediately close the queue.
        let slot = gtk::Box::builder()
            .orientation(gtk::Orientation::Horizontal)
            .hexpand(false)
            .margin_top(6)
            .margin_bottom(6)
            .css_classes(["stage-queue-slot"])
            .visible(false)
            .build();
        slot.append(&reveal);
        slot.append(&hint);
        super::super::frosted::observe_window(
            &slot,
            glib::clone!(
                #[weak]
                reveal,
                #[weak]
                fade,
                move |window| {
                    let animated = window.has_css_class("motion-normal")
                        || window.has_css_class("motion-enhanced");
                    reveal.set_transition_duration(if animated { 220 } else { 0 });
                    fade.set_transition_duration(if animated { 160 } else { 0 });
                }
            ),
        );
        let state = Rc::new(RevealState {
            input: Rc::downgrade(input),
            reveal: reveal.downgrade(),
            fade: fade.downgrade(),
            toggle: toggle.downgrade(),
            hint: hint.downgrade(),
            close: close.downgrade(),
            pin: pin.downgrade(),
            hover: Cell::new(false),
            suppress_hover: Cell::new(false),
            keyboard: Cell::new(false),
            pressed: Cell::new(false),
            menu: Cell::new(false),
            timer: RefCell::default(),
        });
        let motion = gtk::EventControllerMotion::new();
        motion.connect_enter({
            let state = state.clone();
            move |_, _, _| {
                state.hover.set(true);
                state.refresh();
            }
        });
        motion.connect_leave({
            let state = state.clone();
            move |_| {
                state.hover.set(false);
                state.suppress_hover.set(false);
                state.refresh();
            }
        });
        slot.add_controller(motion);
        watch_keyboard_focus(&slot, input, {
            let state = state.clone();
            let slot = slot.downgrade();
            move |focused| {
                state.keyboard.set(focused);
                if let Some(slot) = slot.upgrade() {
                    if focused {
                        slot.add_css_class("stage-keyboard-focus");
                    } else {
                        slot.remove_css_class("stage-keyboard-focus");
                    }
                }
                state.refresh();
            }
        });
        watch_press(&slot, {
            let state = state.clone();
            move |pressed| {
                state.pressed.set(pressed);
                state.refresh();
            }
        });
        hint.connect_clicked({
            let state = state.clone();
            move |button| {
                if state.is_open() {
                    if let Some(pin) = state.pin.upgrade() {
                        pin.set_active(false);
                    }
                    state.dismiss();
                } else {
                    state.open_from_button(button);
                }
            }
        });
        toggle.connect_clicked({
            let state = state.clone();
            move |button| {
                if state.is_open() {
                    if let Some(pin) = state.pin.upgrade() {
                        pin.set_active(false);
                    }
                    state.dismiss();
                } else {
                    state.open_from_button(button);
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
        slot.connect_unmap({
            let state = state.clone();
            move |slot| {
                state.reset();
                slot.remove_css_class("stage-keyboard-focus");
            }
        });
        Self {
            slot,
            content_slot,
            tools,
            toggle,
            panel_width,
            state,
        }
    }

    pub(super) fn bind_stage_layout(&self, stage: &gtk::Box) {
        let Some(reveal) = self.state.reveal.upgrade() else {
            return;
        };
        reveal.connect_reveal_child_notify(glib::clone!(
            #[weak]
            stage,
            move |_| stage.queue_resize()
        ));
        reveal.connect_child_revealed_notify(glib::clone!(
            #[weak]
            stage,
            move |_| stage.queue_resize()
        ));
    }

    pub(super) fn widen_at(&self, breakpoint: &libadwaita::Breakpoint) {
        let width = super::super::frosted::STAGE_QUEUE_WIDE_WIDTH.to_value();
        breakpoint.add_setter(&self.panel_width, "maximum-size", Some(&width));
        breakpoint.add_setter(&self.panel_width, "tightening-threshold", Some(&width));
        if let Some(panel) = self.panel_width.child() {
            breakpoint.add_setter(&panel, "width-request", Some(&width));
        }
    }

    pub(super) fn watch_menu(&self, button: &gtk::MenuButton) {
        button.connect_active_notify({
            let state = self.state.clone();
            let tools = self.tools.downgrade();
            move |button| {
                state.menu.set(
                    button.is_active()
                        && button.parent().as_ref()
                            == tools.upgrade().as_ref().map(Cast::upcast_ref),
                );
                state.refresh();
            }
        });
    }
}
