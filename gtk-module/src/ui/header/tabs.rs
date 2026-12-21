use gtk4::{self as gtk, glib, prelude::*};

const COLUMN_GAP: i32 = 14;
const ROW_GAP: i32 = 4;

pub(in crate::ui) fn layout(
    title: &impl IsA<gtk::Widget>,
    tabs: &impl IsA<gtk::Widget>,
    actions: &impl IsA<gtk::Widget>,
) -> gtk::Box {
    let host = gtk::Box::new(gtk::Orientation::Horizontal, 0);
    host.append(title);
    host.append(tabs);
    host.append(actions);
    host.set_layout_manager(Some(glib::Object::new::<TabsLayout>()));
    host
}

fn children(widget: &gtk::Widget) -> Option<[gtk::Widget; 3]> {
    let title = widget.first_child()?;
    let tabs = title.next_sibling()?;
    let actions = tabs.next_sibling()?;
    Some([title, tabs, actions])
}

fn natural(widget: &gtk::Widget, orientation: gtk::Orientation, size: i32) -> i32 {
    widget.measure(orientation, size).1
}

fn rows(children: &[gtk::Widget; 3], width: i32) -> (bool, [i32; 3], [i32; 3]) {
    let [title, tabs, actions] = children;
    let mut widths = children
        .each_ref()
        .map(|child| natural(child, gtk::Orientation::Horizontal, -1));
    let single = width < 0 || row_width(widths) <= width;
    if !single {
        widths[1] = widths[1].min(width);
        widths[0] = widths[0].min(
            width
                .saturating_sub(widths[2])
                .saturating_sub(COLUMN_GAP)
                .max(0),
        );
    }
    let heights = [
        natural(title, gtk::Orientation::Vertical, widths[0]),
        natural(tabs, gtk::Orientation::Vertical, widths[1]),
        natural(actions, gtk::Orientation::Vertical, widths[2]),
    ];
    (single, widths, heights)
}

fn row_width(widths: [i32; 3]) -> i32 {
    widths.into_iter().fold(2 * COLUMN_GAP, i32::saturating_add)
}

mod imp {
    use super::{COLUMN_GAP, ROW_GAP, children, row_width, rows};
    use gtk4::{self as gtk, glib, graphene, gsk, prelude::*, subclass::prelude::*};

    #[derive(Default)]
    pub struct TabsLayout;

    #[glib::object_subclass]
    impl ObjectSubclass for TabsLayout {
        const NAME: &'static str = "QobineTabsLayout";
        type Type = super::TabsLayout;
        type ParentType = gtk::LayoutManager;
    }

    impl ObjectImpl for TabsLayout {}

    impl LayoutManagerImpl for TabsLayout {
        fn request_mode(&self, _: &gtk::Widget) -> gtk::SizeRequestMode {
            gtk::SizeRequestMode::HeightForWidth
        }

        fn measure(
            &self,
            widget: &gtk::Widget,
            orientation: gtk::Orientation,
            size: i32,
        ) -> (i32, i32, i32, i32) {
            let Some(children) = children(widget) else {
                return (0, 0, -1, -1);
            };
            if orientation == gtk::Orientation::Horizontal {
                let [
                    (title, title_nat, _, _),
                    (tabs, tabs_nat, _, _),
                    (actions, actions_nat, _, _),
                ] = children
                    .each_ref()
                    .map(|child| child.measure(orientation, -1));
                return (
                    tabs.max(title.saturating_add(actions).saturating_add(COLUMN_GAP)),
                    row_width([title_nat, tabs_nat, actions_nat]),
                    -1,
                    -1,
                );
            }
            let (single, _, [title, tabs, actions]) = rows(&children, size);
            let first = title.max(actions);
            let height = if single {
                first.max(tabs)
            } else {
                first.saturating_add(ROW_GAP).saturating_add(tabs)
            };
            (height, height, -1, -1)
        }

        fn allocate(&self, widget: &gtk::Widget, width: i32, height: i32, _: i32) {
            let Some(children) = children(widget) else {
                return;
            };
            let (single, widths, heights) = rows(&children, width);
            let first = if single {
                height
            } else {
                heights[0].max(heights[2])
            };
            let positions = [
                (0, first.saturating_sub(heights[0]) / 2),
                if single {
                    (
                        widths[0].saturating_add(COLUMN_GAP),
                        first.saturating_sub(heights[1]) / 2,
                    )
                } else {
                    (0, first.saturating_add(ROW_GAP))
                },
                (
                    width.saturating_sub(widths[2]),
                    first.saturating_sub(heights[2]) / 2,
                ),
            ];
            for ((child, (x, y)), (width, height)) in children
                .into_iter()
                .zip(positions)
                .zip(widths.into_iter().zip(heights))
            {
                let point = graphene::Point::new(
                    num_traits::cast(x).unwrap_or_default(),
                    num_traits::cast(y).unwrap_or_default(),
                );
                child.allocate(
                    width,
                    height,
                    -1,
                    Some(gsk::Transform::new().translate(&point)),
                );
            }
        }
    }
}

glib::wrapper! {
    pub struct TabsLayout(ObjectSubclass<imp::TabsLayout>) @extends gtk::LayoutManager;
}
