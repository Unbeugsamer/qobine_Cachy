use gtk4::{self as gtk, accessible, prelude::*};
use libadwaita as adw;

use std::{cell::Cell, rc::Rc};

use super::{
    appearance::Appearance,
    design::{NavigationLayout, NavigationMode},
    frosted,
};

pub(super) const DESTINATIONS: [(&str, &str, &str); 6] = [
    ("discover", "Discover", "find-location-symbolic"),
    ("tracks", "Favorite Tracks", "folder-music-symbolic"),
    ("albums", "Albums", "media-optical-symbolic"),
    ("artists", "Artists", "system-users-symbolic"),
    ("playlists", "Playlists", "view-list-symbolic"),
    ("queue", "Queue", "view-list-ordered-symbolic"),
];

pub(super) fn destination_row(list: &gtk::ListBox, name: &str) -> Option<gtk::ListBoxRow> {
    let index = DESTINATIONS.iter().position(|(id, _, _)| *id == name)?;
    list.row_at_index(i32::try_from(index).ok()?)
}

pub(super) fn sidebar(
    stack: &adw::ViewStack,
    split: &adw::NavigationSplitView,
    appearance: &Appearance,
) -> (gtk::ScrolledWindow, gtk::ListBox) {
    let list = gtk::ListBox::builder()
        .selection_mode(gtk::SelectionMode::Single)
        .css_classes(["navigation-sidebar"])
        .build();
    list.update_property(&[accessible::Property::Label("Music navigation")]);

    let mut labels = Vec::new();
    let mut icons = Vec::new();
    let headings = ["Browse", "My Music"].map(|title| {
        gtk::Label::builder()
            .label(title)
            .xalign(0.0)
            .margin_start(12)
            .margin_top(8)
            .margin_bottom(3)
            .css_classes(["heading", "navigation-heading"])
            .accessible_role(gtk::AccessibleRole::Heading)
            .build()
    });
    let divider = gtk::Separator::builder()
        .margin_top(4)
        .margin_bottom(4)
        .build();
    let music_header = gtk::Box::new(gtk::Orientation::Vertical, 0);
    music_header.append(&headings[1]);
    music_header.append(&divider);
    divider.set_visible(false);
    let queue_separator = gtk::Separator::builder()
        .margin_top(8)
        .margin_bottom(5)
        .build();
    list.set_header_func({
        let browse = headings[0].clone();
        move |row, _| {
            let header: Option<&gtk::Widget> = match row.widget_name().as_str() {
                "discover" => Some(browse.upcast_ref()),
                "tracks" => Some(music_header.upcast_ref()),
                "queue" => Some(queue_separator.upcast_ref()),
                _ => None,
            };
            if row.header().as_ref() != header {
                row.set_header(header);
            }
        }
    });
    for (name, title, icon) in DESTINATIONS {
        let row = gtk::ListBoxRow::builder()
            .tooltip_text(title)
            .name(name)
            .build();
        row.update_property(&[accessible::Property::Label(title)]);
        let content = gtk::Box::new(gtk::Orientation::Horizontal, 8);
        content.set_margin_start(8);
        content.set_margin_end(8);
        content.set_height_request(40);
        let image = gtk::Image::from_icon_name(icon);
        icons.push((image.downgrade(), icon));
        let label = gtk::Label::new(Some(title));
        content.append(&image);
        content.append(&label);
        row.set_child(Some(&content));
        list.append(&row);
        labels.push(label.downgrade());
    }

    let sizing = Rc::new(Cell::new((NavigationLayout::Sidebar, false)));
    let default_fraction = split.sidebar_width_fraction();
    let update_width = {
        let split = split.downgrade();
        let sizing = sizing.clone();
        move || {
            if let Some(split) = split.upgrade() {
                let (layout, compact) = sizing.get();
                // Only Standard Frosted uses the extra room. The split view
                // interpolates within its existing allocation.
                let responsive = layout.is_dock() && !compact;
                let adaptive = layout == NavigationLayout::AdaptiveDock;
                split.set_min_sidebar_width(0.0);
                split.set_max_sidebar_width(if compact {
                    56.0
                } else if adaptive {
                    260.0
                } else if responsive {
                    frosted::DOCK_WIDE_WIDTH
                } else {
                    192.0
                });
                if responsive {
                    split.set_min_sidebar_width(if adaptive { 154.0 } else { frosted::DOCK_WIDTH });
                }
                split.set_sidebar_width_fraction(if adaptive && !compact {
                    0.15
                } else if responsive {
                    frosted::DOCK_WIDTH_FRACTION
                } else {
                    default_fraction
                });
            }
        }
    };
    appearance.bind_workspace({
        let sizing = sizing.clone();
        let update_width = update_width.clone();
        let list = list.downgrade();
        let labels = labels.clone();
        move |layout| {
            let dock = layout.navigation.is_dock();
            sizing.set((layout.navigation, sizing.get().1));
            update_width();
            if let Some(list) = list.upgrade() {
                for (name, _, _) in DESTINATIONS {
                    if let Some(content) = destination_row(&list, name).and_then(|row| row.child())
                    {
                        content.set_height_request(if dock {
                            frosted::DOCK_ROW_HEIGHT
                        } else {
                            40
                        });
                        content.set_margin_start(if dock { 4 } else { 8 });
                        content.set_margin_end(if dock { 4 } else { 8 });
                        if let Ok(row) = content.downcast::<gtk::Box>() {
                            row.set_spacing(if dock { 6 } else { 8 });
                        }
                    }
                }
            }
            for ((name, title, _), label) in DESTINATIONS.iter().zip(&labels) {
                let Some(label) = label.upgrade() else {
                    continue;
                };
                label.set_label(if dock && *name == "tracks" {
                    "Favorites"
                } else {
                    title
                });
                label.set_wrap(dock);
                label.set_wrap_mode(gtk::pango::WrapMode::Word);
                label.set_lines(if dock { 2 } else { -1 });
                label.set_xalign(if dock { 0.0 } else { 0.5 });
                label.set_ellipsize(if dock {
                    gtk::pango::EllipsizeMode::End
                } else {
                    gtk::pango::EllipsizeMode::None
                });
            }
            for (image, name) in &icons {
                if let Some(image) = image.upgrade() {
                    image.set_icon_name(Some(layout.icons.icon(name)));
                }
            }
        }
    });

    appearance.bind_navigation({
        let list = list.downgrade();
        move |mode| {
            let Some(list) = list.upgrade() else {
                return;
            };
            let compact = mode == NavigationMode::Compact;
            for heading in &headings {
                heading.set_visible(!compact);
            }
            divider.set_visible(compact);
            for label in labels.iter().filter_map(gtk::glib::WeakRef::upgrade) {
                label.set_visible(!compact);
            }
            for index in 0..i32::try_from(DESTINATIONS.len()).unwrap_or_default() {
                if let Some(content) = list.row_at_index(index).and_then(|row| row.child()) {
                    content.set_halign(if compact {
                        gtk::Align::Center
                    } else {
                        gtk::Align::Fill
                    });
                }
            }
            sizing.set((sizing.get().0, compact));
            update_width();
        }
    });

    list.connect_row_selected({
        let stack = stack.downgrade();
        move |_, row| {
            if let (Some(stack), Some(index)) = (
                stack.upgrade(),
                row.and_then(|row| usize::try_from(row.index()).ok()),
            ) && let Some((name, _, _)) = DESTINATIONS.get(index)
                && stack.visible_child_name().as_deref() != Some(*name)
            {
                stack.set_visible_child_name(name);
            }
        }
    });

    let scroller = gtk::ScrolledWindow::builder()
        .hscrollbar_policy(gtk::PolicyType::Never)
        .vscrollbar_policy(gtk::PolicyType::Automatic)
        .child(&list)
        .build();
    (scroller, list)
}
