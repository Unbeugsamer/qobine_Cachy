use gtk4::{self as gtk, glib, prelude::*};
use libadwaita as adw;

use super::frosted::observe_window;

/// The toolbar's first row retains the native window handle and window buttons.
/// Each view can add its actual tools below it in the same material surface.
pub(super) fn surface(bar: &adw::HeaderBar) -> gtk::Box {
    bar.add_css_class("design-global-header");
    bar.add_css_class("design-control-group");
    let surface = gtk::Box::builder()
        .orientation(gtk::Orientation::Vertical)
        .css_classes(["design-header-surface"])
        .build();
    surface.append(bar);
    surface
}

pub(super) fn heading(text: &str) -> gtk::Label {
    let label = gtk::Label::builder()
        .label(text)
        .ellipsize(gtk::pango::EllipsizeMode::End)
        .max_width_chars(17)
        .xalign(0.0)
        .accessible_role(gtk::AccessibleRole::Heading)
        .css_classes(["design-header-title", "title-3"])
        .visible(false)
        .build();
    label
        .bind_property("label", &label, "tooltip-text")
        .sync_create()
        .build();
    label
}

pub(super) fn account_actions() -> (gtk::Box, gtk::Button) {
    let account = gtk::Button::builder()
        .icon_name("avatar-default-symbolic")
        .tooltip_text("Qobuz Account")
        .action_name("app.account")
        .build();
    account.update_property(&[gtk::accessible::Property::Label("Qobuz Account")]);
    let preferences = gtk::Button::builder()
        .icon_name("emblem-system-symbolic")
        .css_classes(["preferences-trigger"])
        .tooltip_text("Preferences (Ctrl+,)")
        .action_name("app.preferences")
        .build();
    preferences.update_property(&[gtk::accessible::Property::Label("Preferences")]);
    let actions = gtk::Box::builder()
        .orientation(gtk::Orientation::Horizontal)
        .spacing(4)
        .css_classes(["design-toolbar-actions"])
        .build();
    actions.append(&account);
    actions.append(&preferences);
    (actions, account)
}

pub(super) fn pack_context(bar: &adw::HeaderBar, heading: &gtk::Label) {
    let (actions, _) = account_actions();
    actions.set_visible(false);
    bar.pack_start(heading);
    bar.pack_end(&actions);
    observe_window(
        bar,
        glib::clone!(
            #[weak]
            heading,
            #[weak]
            actions,
            move |window| {
                let enabled = window.has_css_class("frosted-style");
                heading.set_visible(enabled);
                actions.set_visible(enabled);
            }
        ),
    );
}
