use std::rc::Rc;

use gtk4::{self as gtk, glib, prelude::*};
use libadwaita as adw;

use super::{appearance::Appearance, design::HeaderLayout};
use adw::prelude::*;

mod tabs;

pub(super) use tabs::layout as tabbed_tools;

/// Local tools remain with their scroll surface. Non-editorial profiles
/// also use the page's native window handle here.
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

pub(super) fn page_tools() -> adw::WrapBox {
    adw::WrapBox::builder()
        .child_spacing(10)
        .line_spacing(4)
        .wrap_policy(adw::WrapPolicy::Minimum)
        .valign(gtk::Align::Center)
        .build()
}

/// One shared scroll state for a page header and its currently mapped pane.
#[derive(Clone)]
pub(super) struct ScrollHeader {
    surface: glib::WeakRef<gtk::Box>,
    active: Rc<glib::WeakRef<gtk::ScrolledWindow>>,
}

impl ScrollHeader {
    pub(super) fn new(surface: &gtk::Box) -> Self {
        Self {
            surface: surface.downgrade(),
            active: Rc::default(),
        }
    }

    pub(super) fn follow(&self, scroller: &gtk::ScrolledWindow) {
        scroller.connect_map({
            let header = self.clone();
            move |scroller| {
                header.active.set(Some(scroller));
                header.update(scroller);
            }
        });
        scroller.connect_unmap({
            let header = self.clone();
            move |scroller| {
                if header.active.upgrade().as_ref() == Some(scroller) {
                    header.active.set(None);
                    if let Some(surface) = header.surface.upgrade() {
                        surface.remove_css_class("scrolled-tools");
                    }
                }
            }
        });
        scroller.vadjustment().connect_value_changed({
            let header = self.clone();
            let scroller = scroller.downgrade();
            move |_| {
                if let Some(scroller) = scroller.upgrade() {
                    header.update(&scroller);
                }
            }
        });
    }

    fn update(&self, scroller: &gtk::ScrolledWindow) {
        if self.active.upgrade().as_ref() == Some(scroller)
            && let Some(surface) = self.surface.upgrade()
        {
            let scroll = scroller.vadjustment();
            if scroll.value() > scroll.lower() + 1.0 {
                surface.add_css_class("scrolled-tools");
            } else {
                surface.remove_css_class("scrolled-tools");
            }
        }
    }
}

pub(super) fn account_actions() -> (gtk::Box, gtk::Button) {
    let account = gtk::Button::builder()
        .icon_name("avatar-default-symbolic")
        .tooltip_text("Qobuz Account")
        .action_name("app.account")
        .build();
    account.update_property(&[gtk::accessible::Property::Label("Qobuz Account")]);
    let actions = toolbar_actions();
    actions.prepend(&account);
    (actions, account)
}

fn toolbar_actions() -> gtk::Box {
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
    actions.append(&preferences);
    actions
}

pub(super) fn section_title(text: &str) -> gtk::Label {
    gtk::Label::builder()
        .label(text)
        .xalign(0.0)
        .visible(false)
        .accessible_role(gtk::AccessibleRole::Heading)
        .css_classes(["design-page-title"])
        .build()
}

pub(super) fn detail_bar(toolbar: &adw::ToolbarView) -> adw::HeaderBar {
    toolbar.add_css_class("detail-toolbar");
    let bar = adw::HeaderBar::builder()
        .css_classes(["design-toolbar"])
        .build();
    bar.pack_end(&super::search_page::search_button());
    super::frosted::observe_window(
        toolbar,
        glib::clone!(
            #[weak]
            bar,
            move |window| bar.set_visible(!window.has_css_class("editorial-layout"))
        ),
    );
    bar
}

/// A single window handle above both panes. Only a profile change moves
/// the three existing entry clamps. Navigation just selects a stack child.
#[derive(Clone)]
pub(super) struct GlobalHeader {
    pub widget: gtk::Box,
    _fusion: Rc<super::fusion::chrome::Header>,
    entries: gtk::Stack,
    back: gtk::Button,
    account: gtk::Button,
}

impl GlobalHeader {
    pub fn new(appearance: &Appearance, pages: [&adw::HeaderBar; 3]) -> Self {
        let entries = gtk::Stack::builder().hexpand(true).build();
        let bar = adw::HeaderBar::builder()
            .title_widget(&entries)
            .show_back_button(false)
            .centering_policy(adw::CenteringPolicy::Strict)
            .visible(false)
            .css_classes([
                "design-global-header",
                "design-toolbar",
                "design-control-group",
                "editorial-header",
                "main-toolbar",
            ])
            .build();
        // KDE can place a native icon/menu slot in gtk-decoration-layout.
        // Keep the remaining controls in the desktop's configured order.
        gtk::Settings::for_display(&bar.display())
            .bind_property("gtk-decoration-layout", &bar, "decoration-layout")
            .transform_to(|_, layout: Option<String>| {
                Some(layout.map(|layout| {
                    layout
                        .split(':')
                        .map(|side| {
                            side.split(',')
                                .filter(|item| !matches!(item.trim(), "icon" | "menu"))
                                .collect::<Vec<_>>()
                                .join(",")
                        })
                        .collect::<Vec<_>>()
                        .join(":")
                }))
            })
            .sync_create()
            .build();
        let brand = gtk::Box::new(gtk::Orientation::Horizontal, 8);
        let mark = gtk::Image::from_icon_name("qobine-frosted-wave-symbolic");
        mark.add_css_class("brand-mark");
        brand.append(&mark);
        let name = gtk::Label::builder()
            .label("<b>Qobine</b> <span weight='normal'>Plasma</span>")
            .use_markup(true)
            .ellipsize(gtk::pango::EllipsizeMode::End)
            .css_classes(["heading"])
            .build();
        name.add_css_class("editorial-brand");
        brand.append(&name);
        let back = gtk::Button::builder()
            .icon_name("go-previous-symbolic")
            .tooltip_text("Back")
            .visible(false)
            .build();
        back.add_css_class("editorial-back");
        back.update_property(&[gtk::accessible::Property::Label(
            "Back to the previous view",
        )]);
        bar.pack_start(&back);
        bar.pack_start(&brand);
        let (actions, account) = account_actions();
        bar.pack_end(&actions);
        let fusion = Rc::new(super::fusion::chrome::Header::new(&bar));
        let widget = gtk::Box::new(gtk::Orientation::Vertical, 0);
        widget.append(&bar);
        widget.append(&fusion.handle);
        appearance.bind_workspace(glib::clone!(
            #[weak]
            bar,
            #[weak]
            brand,
            #[weak]
            name,
            #[weak]
            back,
            #[weak]
            entries,
            #[weak]
            actions,
            #[weak]
            account,
            #[weak]
            fusion,
            move |layout| {
                let console = layout.header == HeaderLayout::Fusion;
                let focus = entries.root().and_then(|root| root.focus());
                if console != fusion.handle.is_visible() {
                    if console {
                        bar.remove(&back);
                        bar.remove(&brand);
                        bar.remove(&actions);
                        bar.set_title_widget(gtk::Widget::NONE);
                        fusion.mount(&back, &brand, &entries, &actions);
                    } else {
                        fusion.unmount(&back, &brand, &entries, &actions);
                        bar.pack_start(&back);
                        bar.pack_start(&brand);
                        bar.pack_end(&actions);
                        bar.set_title_widget(Some(&entries));
                    }
                }
                bar.set_visible(layout.header == HeaderLayout::Editorial);
                fusion.handle.set_visible(console);
                account.set_visible(console);
                name.set_width_chars(if console { 12 } else { -1 });
                if let Some(focus) = focus.filter(|focus| focus.is_mapped()) {
                    focus.grab_focus();
                }
            }
        ));
        for (page, id) in pages.into_iter().zip(["launcher", "catalog", "library"]) {
            let slot = gtk::Box::new(gtk::Orientation::Horizontal, 0);
            entries.add_named(&slot, Some(id));
            let page = page.downgrade();
            let slot = slot.downgrade();
            appearance.bind_workspace(move |layout| {
                let (Some(page), Some(slot)) = (page.upgrade(), slot.upgrade()) else {
                    return;
                };
                let editorial = layout.header.is_editorial();
                if editorial && let Some(clamp) = page.title_widget().and_downcast::<adw::Clamp>() {
                    page.set_title_widget(gtk::Widget::NONE);
                    clamp.set_hexpand(true);
                    slot.append(&clamp);
                } else if !editorial
                    && let Some(clamp) = slot.first_child().and_downcast::<adw::Clamp>()
                {
                    slot.remove(&clamp);
                    let launcher = id == "launcher";
                    clamp.set_hexpand(launcher);
                    clamp.set_maximum_size(if launcher { 480 } else { i32::MAX });
                    clamp.set_tightening_threshold(if launcher { 360 } else { i32::MAX });
                    page.set_title_widget(Some(&clamp));
                }
                if editorial && let Some(clamp) = slot.first_child().and_downcast::<adw::Clamp>() {
                    let wide = layout.header == HeaderLayout::Fusion;
                    clamp.set_maximum_size(if wide { 484 } else { 410 });
                    clamp.set_tightening_threshold(if wide { 340 } else { 300 });
                }
                page.set_visible(!editorial);
            });
        }
        Self {
            widget,
            _fusion: fusion,
            entries,
            back,
            account,
        }
    }

    pub fn set_account_status(&self, label: &str) {
        self.account.set_tooltip_text(Some(label));
        self.account
            .update_property(&[gtk::accessible::Property::Label(label)]);
    }

    pub fn follow(
        &self,
        navigation: &adw::NavigationView,
        root: &adw::NavigationPage,
        scopes: &gtk::Stack,
    ) {
        self.back.connect_clicked(glib::clone!(
            #[weak]
            navigation,
            move |_| {
                navigation.pop();
            }
        ));
        let update = glib::clone!(
            #[weak]
            navigation,
            #[weak]
            root,
            #[weak]
            scopes,
            #[weak(rename_to = entries)]
            self.entries,
            #[weak(rename_to = back)]
            self.back,
            move || {
                let Some(page) = navigation.visible_page() else {
                    return;
                };
                let searching = page.tag().as_deref() == Some("search");
                let scope = scopes.visible_child_name();
                entries.set_visible_child_name(if searching {
                    scope.as_deref().unwrap_or("catalog")
                } else {
                    "launcher"
                });
                back.set_visible(page != root);
                back.set_icon_name(if searching {
                    "window-close-symbolic"
                } else {
                    "go-previous-symbolic"
                });
                let label = if searching {
                    "Close search (Esc)"
                } else {
                    "Back"
                };
                back.set_tooltip_text(Some(label));
                back.update_property(&[gtk::accessible::Property::Label(label)]);
            }
        );
        navigation.connect_visible_page_notify({
            let update = update.clone();
            move |_| update()
        });
        scopes.connect_visible_child_notify(move |_| update());
    }
}
