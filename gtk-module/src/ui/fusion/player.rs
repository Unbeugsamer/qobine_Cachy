use gtk4::{self as gtk, prelude::*};
use libadwaita as adw;

/// An independent console for the normal window. It borrows the same
/// metadata, controls and endpoint widgets from the normal/immersive player.
#[derive(Clone)]
pub(in crate::ui) struct Console {
    pub body: gtk::Box,
    row: gtk::CenterBox,
}

impl Console {
    pub(in crate::ui) fn new() -> Self {
        let body = gtk::Box::builder()
            .orientation(gtk::Orientation::Vertical)
            .css_classes(["fusion-console"])
            .visible(false)
            .build();
        let row = gtk::CenterBox::builder()
            .css_classes(["fusion-console-row"])
            .build();
        body.append(&row);
        Self { body, row }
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
            self.row.set_start_widget(Some(metadata));
            self.row.set_center_widget(Some(transport));
            self.row.set_end_widget(Some(output));
        } else {
            self.row.set_start_widget(gtk::Widget::NONE);
            self.row.set_center_widget(gtk::Widget::NONE);
            self.row.set_end_widget(gtk::Widget::NONE);
            legacy.prepend(metadata);
            legacy.insert_child_after(transport, Some(metadata));
            legacy.insert_child_after(output, Some(transport));
        }
        legacy.set_visible(!enabled);
        self.body.set_visible(enabled);
    }
}
