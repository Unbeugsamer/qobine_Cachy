use gtk4::{self as gtk, accessible, prelude::*};
use libadwaita as adw;

use super::{appearance::Appearance, design::NavigationMode};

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

    appearance.bind_workspace(move |layout| {
        for (image, name) in &icons {
            if let Some(image) = image.upgrade() {
                image.set_icon_name(Some(layout.icons.icon(name)));
            }
        }
    });

    appearance.bind_navigation({
        let list = list.downgrade();
        let split = split.downgrade();
        move |mode| {
            let (Some(list), Some(split)) = (list.upgrade(), split.upgrade()) else {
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
            split.set_max_sidebar_width(if compact { 56.0 } else { 192.0 });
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
