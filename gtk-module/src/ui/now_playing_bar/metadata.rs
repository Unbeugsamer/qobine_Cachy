use std::{
    cell::{Cell, OnceCell, RefCell},
    time::Duration,
};

use gtk4::{self as gtk, glib, graphene, pango, prelude::*, subclass::prelude::*};

use crate::ui::{design::MetadataScroll, frosted::observe_window};

const START_PAUSE: Duration = Duration::from_millis(1400);
const END_PAUSE: Duration = Duration::from_millis(1500);
const REPEAT_PAUSE: Duration = Duration::from_secs(10);
const PIXELS_PER_SECOND: f64 = 34.0;
const RETURN_SPEED: f64 = 1.4;

#[derive(Clone, Copy)]
enum Leg {
    Forward,
    Return,
}

impl Leg {
    fn position(self, progress: f64) -> f64 {
        match self {
            Self::Forward => progress,
            Self::Return => 1.0 - progress * progress * (3.0 - 2.0 * progress),
        }
    }

    fn speed(self) -> f64 {
        match self {
            Self::Forward => PIXELS_PER_SECOND,
            Self::Return => PIXELS_PER_SECOND * RETURN_SPEED,
        }
    }
}

mod imp {
    use super::{Cell, MetadataScroll, OnceCell, RefCell, glib, graphene, gtk, pango, pixels};
    use gtk::{prelude::*, subclass::prelude::*};

    #[derive(Default)]
    pub struct MetadataLabel {
        pub(super) label: OnceCell<gtk::Label>,
        pub(super) policy: Cell<MetadataScroll>,
        pub(super) width: Cell<i32>,
        pub(super) delay: RefCell<Option<glib::SourceId>>,
        pub(super) tick: RefCell<Option<gtk::TickCallbackId>>,
        pub(super) frame: RefCell<Option<(pango::Layout, f32)>>,
    }

    #[glib::object_subclass]
    impl ObjectSubclass for MetadataLabel {
        const NAME: &'static str = "QobinePlayerMetadataLabel";
        type Type = super::MetadataLabel;
        type ParentType = gtk::Widget;
    }

    impl ObjectImpl for MetadataLabel {
        fn dispose(&self) {
            self.obj().cancel();
            if let Some(label) = self.label.get().filter(|label| label.parent().is_some()) {
                label.unparent();
            }
        }
    }

    impl WidgetImpl for MetadataLabel {
        fn request_mode(&self) -> gtk::SizeRequestMode {
            self.label
                .get()
                .map_or(gtk::SizeRequestMode::ConstantSize, WidgetExt::request_mode)
        }

        fn measure(&self, orientation: gtk::Orientation, size: i32) -> (i32, i32, i32, i32) {
            self.label
                .get()
                .map_or((0, 0, -1, -1), |label| label.measure(orientation, size))
        }

        fn size_allocate(&self, width: i32, height: i32, baseline: i32) {
            if let Some(label) = self.label.get() {
                label.allocate(width, height, baseline, None);
            }
            if self.width.replace(width) != width {
                self.obj().restart();
            }
        }

        fn snapshot(&self, snapshot: &gtk::Snapshot) {
            let Some(label) = self.label.get() else {
                return;
            };
            if let Some((layout, x)) = self.frame.borrow().as_ref() {
                let size = self.obj();
                let (_, y) = label.layout_offsets();
                snapshot.save();
                snapshot.push_clip(&graphene::Rect::new(
                    0.0,
                    0.0,
                    pixels(size.width()),
                    pixels(size.height()),
                ));
                snapshot.translate(&graphene::Point::new(*x, pixels(y)));
                snapshot.append_layout(layout, &label.color());
                snapshot.pop();
                snapshot.restore();
            } else {
                self.obj().snapshot_child(label, snapshot);
            }
        }
    }
}

glib::wrapper! {
    pub struct MetadataLabel(ObjectSubclass<imp::MetadataLabel>)
        @extends gtk::Widget,
        @implements gtk::Accessible, gtk::Buildable, gtk::ConstraintTarget;
}

impl MetadataLabel {
    pub(super) fn new(label: &gtk::Label) -> Self {
        let widget: Self = glib::Object::new();
        widget.imp().label.get_or_init(|| label.clone());
        widget.imp().policy.set(MetadataScroll::Off);
        label.set_parent(&widget);
        label.connect_label_notify(glib::clone!(
            #[weak]
            widget,
            move |_| widget.restart()
        ));
        widget.connect_unmap(|widget| {
            widget.imp().policy.set(MetadataScroll::Off);
            widget.cancel();
        });
        observe_window(
            &widget,
            glib::clone!(
                #[weak]
                widget,
                move |window| {
                    let enabled = window.has_css_class("frosted-style")
                        && (window.has_css_class("motion-normal")
                            || window.has_css_class("motion-enhanced"))
                        && widget
                            .ancestor(gtk::Revealer::static_type())
                            .and_downcast::<gtk::Revealer>()
                            .is_some_and(|revealer| revealer.has_css_class("player-metadata-bar"));
                    let policy = if enabled && window.has_css_class("metadata-scroll-repeat") {
                        MetadataScroll::Repeat
                    } else if enabled && window.has_css_class("metadata-scroll-once") {
                        MetadataScroll::Once
                    } else {
                        MetadataScroll::Off
                    };
                    if widget.imp().policy.replace(policy) != policy {
                        widget.restart();
                    }
                }
            ),
        );
        let hover = gtk::EventControllerMotion::new();
        hover.connect_enter(glib::clone!(
            #[weak]
            widget,
            move |_, _, _| widget.hover()
        ));
        widget.add_controller(hover);
        widget
    }

    pub(super) fn restart(&self) {
        self.cancel();
        if self.is_mapped() && self.imp().policy.get() != MetadataScroll::Off {
            self.schedule(START_PAUSE, Self::start);
        }
    }

    pub(in crate::ui) fn hover(&self) {
        if self.imp().policy.get() != MetadataScroll::Off && self.imp().frame.borrow().is_none() {
            self.cancel();
            self.schedule(Duration::from_millis(100), Self::start);
        }
    }

    fn cancel(&self) {
        if let Some(delay) = self.imp().delay.take() {
            delay.remove();
        }
        if let Some(tick) = self.imp().tick.take() {
            tick.remove();
        }
        self.reset_position();
    }

    fn reset_position(&self) {
        if self.imp().frame.take().is_some() {
            self.queue_draw();
        }
    }

    fn schedule(&self, duration: Duration, next: fn(&Self)) {
        let weak = self.downgrade();
        let delay = glib::timeout_add_local_once(duration, move || {
            if let Some(widget) = weak.upgrade() {
                widget.imp().delay.take();
                next(&widget);
            }
        });
        self.imp().delay.replace(Some(delay));
    }

    fn start(&self) {
        let Some(label) = self.imp().label.get() else {
            return;
        };
        if !self.is_mapped() || self.imp().policy.get() == MetadataScroll::Off || self.width() <= 0
        {
            return;
        }
        let layout = label.layout();
        if !layout.is_ellipsized() {
            return;
        }
        let layout = layout.copy();
        layout.set_single_paragraph_mode(true);
        layout.set_width(-1);
        self.animate(layout, Leg::Forward);
    }

    fn return_to_start(&self) {
        let layout = self
            .imp()
            .frame
            .borrow()
            .as_ref()
            .map(|(layout, _)| layout.clone());
        if let Some(layout) = layout {
            self.animate(layout, Leg::Return);
        }
    }

    fn animate(&self, layout: pango::Layout, leg: Leg) {
        let distance = layout.pixel_size().0.saturating_sub(self.width());
        if distance <= 0 {
            self.reset_position();
            return;
        }
        let distance = f64::from(distance);
        let rtl = layout.direction(0) == pango::Direction::Rtl;
        let first = Cell::new(None);
        let callback = self.add_tick_callback(move |widget, clock| {
            let time = clock.frame_time();
            let start = first.get().unwrap_or_else(|| {
                first.set(Some(time));
                time
            });
            let progress = num_traits::cast::<_, f64>(time.saturating_sub(start))
                .unwrap_or_default()
                * (leg.speed() / (1_000_000.0 * distance));
            let position = distance * leg.position(progress.min(1.0));
            let x = if rtl { position - distance } else { -position };
            widget.imp().frame.replace(Some((
                layout.clone(),
                num_traits::cast(x).unwrap_or_default(),
            )));
            widget.queue_draw();
            if progress >= 1.0 {
                widget.imp().tick.take();
                match leg {
                    Leg::Forward => widget.schedule(END_PAUSE, Self::return_to_start),
                    Leg::Return => {
                        widget.reset_position();
                        if widget.imp().policy.get() == MetadataScroll::Repeat {
                            widget.schedule(REPEAT_PAUSE, Self::start);
                        }
                    }
                }
                glib::ControlFlow::Break
            } else {
                glib::ControlFlow::Continue
            }
        });
        self.imp().tick.replace(Some(callback));
    }

    #[cfg(test)]
    pub(in crate::ui) fn fixture_offset(&self) -> Option<f32> {
        self.imp().frame.borrow().as_ref().map(|(_, x)| *x)
    }
}

fn pixels(value: i32) -> f32 {
    num_traits::cast(value).unwrap_or_default()
}
