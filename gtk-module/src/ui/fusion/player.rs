use gtk4::{self as gtk, prelude::*};
use libadwaita as adw;

/// An independent console for the normal window. It borrows the same
/// metadata, controls and endpoint widgets from the normal/immersive player.
#[derive(Clone)]
pub(in crate::ui) struct Console {
    pub body: gtk::Box,
}

impl Console {
    pub(in crate::ui) fn new() -> Self {
        let body = gtk::Box::builder()
            .orientation(gtk::Orientation::Vertical)
            .css_classes(["fusion-console"])
            .visible(false)
            .build();
        body.set_layout_manager(Some(gtk::glib::Object::new::<ConsoleLayout>()));
        Self { body }
    }

    pub(in crate::ui) fn arrange(
        &self,
        enabled: bool,
        legacy: &adw::WrapBox,
        metadata: &gtk::Box,
        transport: &gtk::Box,
        output: &gtk::Box,
    ) {
        if enabled == self.body.is_visible() {
            return;
        }
        if enabled {
            for group in [metadata, transport, output] {
                legacy.remove(group);
            }
            self.body.append(metadata);
            self.body.append(transport);
            self.body.append(output);
        } else {
            self.body.remove(metadata);
            self.body.remove(transport);
            self.body.remove(output);
            legacy.prepend(metadata);
            legacy.insert_child_after(transport, Some(metadata));
            legacy.insert_child_after(output, Some(transport));
        }
        legacy.set_visible(!enabled);
        self.body.set_visible(enabled);
    }
}

pub(in crate::ui) fn show_inline_volume(compact: bool, width: i32) -> bool {
    !compact && width >= 760
}

mod layout {
    use gtk4::{self as gtk, glib, graphene, gsk, prelude::*, subclass::prelude::*};

    const GAP: i32 = 8;

    #[derive(Default)]
    pub struct ConsoleLayout;

    #[glib::object_subclass]
    impl ObjectSubclass for ConsoleLayout {
        const NAME: &'static str = "QobineFusionConsoleLayout";
        type Type = super::ConsoleLayout;
        type ParentType = gtk::LayoutManager;
    }

    impl ObjectImpl for ConsoleLayout {}

    impl LayoutManagerImpl for ConsoleLayout {
        fn request_mode(&self, _: &gtk::Widget) -> gtk::SizeRequestMode {
            gtk::SizeRequestMode::HeightForWidth
        }

        fn measure(
            &self,
            widget: &gtk::Widget,
            orientation: gtk::Orientation,
            for_size: i32,
        ) -> (i32, i32, i32, i32) {
            let Some(children) = groups(widget) else {
                return (0, 0, -1, -1);
            };
            let (minimum, natural) = if orientation == gtk::Orientation::Horizontal {
                children
                    .iter()
                    .fold((2_i32 * GAP, 2_i32 * GAP), |(min, nat), child| {
                        let (child_min, child_nat, _, _) = child.measure(orientation, -1);
                        (min.saturating_add(child_min), nat.saturating_add(child_nat))
                    })
            } else {
                children.iter().zip(columns(&children, for_size)).fold(
                    (0, 0),
                    |(min, nat), (child, width)| {
                        let (child_min, child_nat, _, _) = child.measure(orientation, width);
                        (min.max(child_min), nat.max(child_nat))
                    },
                )
            };
            (minimum, natural, -1, -1)
        }

        fn allocate(&self, widget: &gtk::Widget, width: i32, height: i32, _: i32) {
            let Some(children) = groups(widget) else {
                return;
            };
            let widths = columns(&children, width);
            let mut start = 0_i32;
            for (child, span) in children.into_iter().zip(widths) {
                let x = if widget.direction() == gtk::TextDirection::Rtl {
                    width.saturating_sub(start).saturating_sub(span)
                } else {
                    start
                };
                let point = graphene::Point::new(num_traits::cast(x).unwrap_or_default(), 0.0);
                child.allocate(
                    span,
                    height,
                    -1,
                    Some(gsk::Transform::new().translate(&point)),
                );
                start = start.saturating_add(span).saturating_add(GAP);
            }
        }
    }

    fn groups(widget: &gtk::Widget) -> Option<[gtk::Widget; 3]> {
        let metadata = widget.first_child()?;
        let transport = metadata.next_sibling()?;
        let output = transport.next_sibling()?;
        Some([metadata, transport, output])
    }

    fn columns(children: &[gtk::Widget; 3], width: i32) -> [i32; 3] {
        if width < 0 {
            return [-1; 3];
        }
        let [metadata, transport, output] = children
            .each_ref()
            .map(|child| child.measure(gtk::Orientation::Horizontal, -1).0);
        let width = width.saturating_sub(2 * GAP);
        // Match the reference grid (1 : 1.3 : 1) until an outer group
        // needs a little more room. Give the seek row the same allocation
        // as the transport, with equal outer columns whenever they fit.
        let usable = width.max(metadata.saturating_add(transport).saturating_add(output));
        let preferred = i32::try_from(i64::from(usable).saturating_mul(13) / 33).unwrap_or(usable);
        let middle_limit = usable.saturating_sub(metadata).saturating_sub(output);
        let middle = preferred.clamp(transport, middle_limit.max(transport));
        let rest = usable.saturating_sub(middle);
        let left = (rest / 2).clamp(metadata, rest.saturating_sub(output).max(metadata));
        [left, middle, rest.saturating_sub(left).max(output)]
    }
}

gtk::glib::wrapper! {
    pub struct ConsoleLayout(ObjectSubclass<layout::ConsoleLayout>) @extends gtk::LayoutManager;
}
