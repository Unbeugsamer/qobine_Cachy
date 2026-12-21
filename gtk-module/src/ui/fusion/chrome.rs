use gtk4::{self as gtk, glib, prelude::*};
use libadwaita as adw;

pub(in crate::ui) struct Header {
    pub handle: gtk::WindowHandle,
    start: gtk::Box,
    search: gtk::Box,
    commands: gtk::Box,
}

impl Header {
    pub(in crate::ui) fn new(decorations: &adw::HeaderBar) -> Self {
        let start = gtk::Box::new(gtk::Orientation::Horizontal, 8);
        let search = gtk::Box::builder().hexpand(true).build();
        let commands = gtk::Box::new(gtk::Orientation::Horizontal, 4);
        let end = gtk::Box::new(gtk::Orientation::Horizontal, 8);
        let leading = window_controls(decorations, gtk::PackType::Start);
        let trailing = window_controls(decorations, gtk::PackType::End);
        start.append(&leading);
        end.append(&commands);
        end.append(&trailing);

        let row = gtk::CenterBox::builder()
            .start_widget(&start)
            .center_widget(&search)
            .end_widget(&end)
            .css_classes(["fusion-command-row"])
            .build();
        let handle = gtk::WindowHandle::builder()
            .child(&row)
            .css_classes(["fusion-command-bar", "design-control-group", "main-toolbar"])
            .visible(false)
            .build();
        Self {
            handle,
            start,
            search,
            commands,
        }
    }

    pub(in crate::ui) fn mount(
        &self,
        back: &gtk::Button,
        brand: &gtk::Box,
        entries: &gtk::Stack,
        actions: &gtk::Box,
    ) {
        self.start.append(back);
        self.start.append(brand);
        self.search.append(entries);
        self.commands.append(actions);
    }

    pub(in crate::ui) fn unmount(
        &self,
        back: &gtk::Button,
        brand: &gtk::Box,
        entries: &gtk::Stack,
        actions: &gtk::Box,
    ) {
        self.start.remove(back);
        self.start.remove(brand);
        self.search.remove(entries);
        self.commands.remove(actions);
    }
}

fn window_controls(bar: &adw::HeaderBar, side: gtk::PackType) -> gtk::WindowControls {
    let controls = gtk::WindowControls::new(side);
    bar.bind_property("decoration-layout", &controls, "decoration-layout")
        .sync_create()
        .build();
    controls
}

/// Keep the same list and scroll adjustment. Only switching profiles
/// chooses a different dock host.
pub(in crate::ui) fn sidebar(
    legacy: &adw::ToolbarView,
    scroll: &gtk::ScrolledWindow,
    appearance: &crate::ui::appearance::Appearance,
) -> gtk::Stack {
    use crate::ui::design::HeaderLayout;
    let dock = gtk::Box::builder()
        .orientation(gtk::Orientation::Vertical)
        .valign(gtk::Align::Start)
        .css_classes(["fusion-dock", "design-navigation"])
        .build();
    let slot = gtk::Stack::builder()
        .hhomogeneous(false)
        .vhomogeneous(false)
        .build();
    slot.add_named(legacy, Some("sidebar"));
    slot.add_named(&dock, Some("dock"));
    appearance.bind_workspace(glib::clone!(
        #[weak]
        slot,
        #[weak]
        legacy,
        #[weak]
        dock,
        #[weak]
        scroll,
        move |layout| {
            let floating = layout.header == HeaderLayout::Fusion;
            if floating == (scroll.parent().as_ref() == Some(dock.upcast_ref())) {
                return;
            }
            let focus = scroll.root().and_then(|root| root.focus());
            if floating {
                legacy.set_content(gtk::Widget::NONE);
                dock.append(&scroll);
            } else {
                dock.remove(&scroll);
                legacy.set_content(Some(&scroll));
            }
            slot.set_visible_child_name(if floating { "dock" } else { "sidebar" });
            if let Some(focus) = focus.filter(gtk::Widget::is_mapped) {
                focus.grab_focus();
            }
        }
    ));
    slot
}

pub(in crate::ui) fn align_workspace(
    split: &adw::NavigationSplitView,
    appearance: &crate::ui::appearance::Appearance,
) {
    let Some(window) = appearance.window() else {
        return;
    };
    let update = glib::clone!(
        #[weak]
        split,
        #[weak]
        window,
        move |width: i32| {
            let inset = if window.has_css_class("fusion-style") {
                width.saturating_sub(2720).max(0) / 2
            } else {
                0
            };
            if inset != split.margin_start() {
                split.set_margin_start(inset);
                split.set_margin_end(inset);
            }
        }
    );
    window.connect_css_classes_notify({
        let update = update.clone();
        move |window| update(window.width())
    });
    let connect_surface = move |window: &adw::ApplicationWindow| {
        if let Some(surface) = window.surface() {
            let update = update.clone();
            surface.connect_layout(move |_, width, _| update(width));
        }
    };
    if window.is_realized() {
        connect_surface(&window);
    }
    window.connect_realize(connect_surface);
}

/// The global chrome overlays the live pane only while glass is on. The
/// second-level toolbar and each scroller reserve its allocated height.
pub(in crate::ui) fn overlay(toolbar: &adw::ToolbarView, split: &adw::NavigationSplitView) {
    let provider = gtk::CssProvider::new();
    #[allow(deprecated)]
    split
        .style_context()
        .add_provider(&provider, gtk::STYLE_PROVIDER_PRIORITY_APPLICATION + 2);
    let update = {
        let previous = std::rc::Rc::new(std::cell::Cell::new(-1));
        move |toolbar: &adw::ToolbarView| {
            let inset = if toolbar.is_extend_content_to_top_edge() {
                toolbar.top_bar_height()
            } else {
                0
            };
            if previous.replace(inset) != inset {
                provider.load_from_string(&format!("* {{ --fusion-command-inset: {inset}px; }}"));
            }
        }
    };
    toolbar.connect_top_bar_height_notify(update.clone());
    toolbar.connect_extend_content_to_top_edge_notify(update);
    crate::ui::frosted::observe_window(
        toolbar,
        glib::clone!(
            #[weak]
            toolbar,
            move |window| toolbar.set_extend_content_to_top_edge(
                window.has_css_class("fusion-style") && window.has_css_class("glass-on")
            )
        ),
    );
}
