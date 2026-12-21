use gtk4::{self as gtk, glib, prelude::*};
use libadwaita as adw;

pub(in crate::ui) fn limit_shelf_width(content: &impl IsA<gtk::Widget>) -> adw::Clamp {
    let clamp = adw::Clamp::builder().child(content).build();
    crate::ui::frosted::observe_window(
        &clamp,
        glib::clone!(
            #[weak]
            clamp,
            move |window| {
                let width = if window.has_css_class("fusion-style") {
                    2340
                } else {
                    i32::MAX
                };
                clamp.set_maximum_size(width);
                clamp.set_tightening_threshold(width);
            }
        ),
    );
    clamp
}

/// The same switcher and filter action stack move together when selecting a
/// built-in composition. The associated pages and their adjustments stay mounted.
pub(in crate::ui) fn bind_tools(
    header: &gtk::Box,
    legacy: &gtk::Box,
    title: &gtk::Label,
    switcher: &gtk::StackSwitcher,
    actions: &gtk::Stack,
) {
    let tools = gtk::Box::new(gtk::Orientation::Vertical, 0);
    tools.add_css_class("fusion-discover-tools");
    let rail = adw::WrapBox::builder()
        .line_spacing(2)
        .child_spacing(12)
        .wrap_policy(adw::WrapPolicy::Minimum)
        .css_classes(["fusion-discover-rail"])
        .build();
    tools.append(&rail);
    let frame = limit_shelf_width(&tools);
    frame.set_visible(false);
    header.append(&frame);
    crate::ui::frosted::observe_window(
        header,
        glib::clone!(
            #[weak]
            frame,
            #[weak]
            tools,
            #[weak]
            rail,
            #[weak]
            legacy,
            #[weak]
            title,
            #[weak]
            switcher,
            #[weak]
            actions,
            move |window| {
                let fusion = window.has_css_class("fusion-style");
                if fusion == frame.is_visible() {
                    return;
                }
                let focus = gtk::prelude::GtkWindowExt::focus(window);
                if fusion {
                    legacy.remove(&title);
                    legacy.remove(&switcher);
                    legacy.remove(&actions);
                    tools.prepend(&title);
                    rail.append(&switcher);
                    rail.append(&actions);
                } else {
                    tools.remove(&title);
                    rail.remove(&switcher);
                    rail.remove(&actions);
                    legacy.append(&title);
                    legacy.append(&switcher);
                    legacy.append(&actions);
                }
                legacy.set_visible(!fusion);
                frame.set_visible(fusion);
                if let Some(focus) = focus.filter(|focus| focus.is_mapped()) {
                    focus.grab_focus();
                }
            }
        ),
    );
}
