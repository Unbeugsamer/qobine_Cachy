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
