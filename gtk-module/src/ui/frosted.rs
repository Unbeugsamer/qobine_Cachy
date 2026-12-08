use std::{cell::RefCell, rc::Rc};

use gtk4::{self as gtk, gdk, glib, graphene, prelude::*};
use libadwaita as adw;

/// Installs a decorative layer behind an existing surface. Each layer retains
/// at most one derived texture and reuses the loaded cover as its source.
pub(super) fn blurred_layer(cover: &gtk::Picture) -> gtk::Picture {
    let layer = gtk::Picture::builder()
        .can_target(false)
        .focusable(false)
        .can_shrink(true)
        .content_fit(gtk::ContentFit::Cover)
        .accessible_role(gtk::AccessibleRole::Presentation)
        .css_classes(["now-playing-artwork-blur"])
        .build();
    let refresh = {
        let cover = cover.downgrade();
        let layer = layer.downgrade();
        let painted = RefCell::new(None);
        Rc::new(move || {
            let (Some(cover), Some(layer)) = (cover.upgrade(), layer.upgrade()) else {
                return;
            };
            let enabled = layer.is_mapped()
                && layer
                    .root()
                    .and_downcast::<adw::ApplicationWindow>()
                    .is_some_and(|window| {
                        window.has_css_class("frosted-style")
                            && window.has_css_class("design-effects-strong")
                    });
            let source = if enabled {
                cover.paintable().and_downcast::<gdk::Texture>()
            } else {
                None
            };
            if *painted.borrow() == source {
                return;
            }
            let texture = source
                .as_ref()
                .and_then(|source| blurred_cover(&layer, source));
            layer.set_paintable(texture.as_ref());
            // Retry on a new map if the native surface wasn't ready yet.
            painted.replace(if texture.is_some() { source } else { None });
        })
    };
    cover.connect_paintable_notify({
        let refresh = refresh.clone();
        move |_| refresh()
    });
    observe_window(&layer, {
        let refresh = refresh.clone();
        move |_| refresh()
    });
    layer.connect_unmap(move |_| refresh());
    layer
}

/// Listen to the window style only while the widget is on screen.
pub(super) fn observe_window(
    widget: &impl IsA<gtk::Widget>,
    update: impl Fn(&adw::ApplicationWindow) + 'static,
) {
    let update = Rc::new(update);
    let observer = Rc::new(RefCell::new(
        None::<(glib::WeakRef<adw::ApplicationWindow>, glib::SignalHandlerId)>,
    ));
    widget.connect_map({
        let observer = observer.clone();
        move |widget| {
            if let Some(window) = widget.root().and_downcast::<adw::ApplicationWindow>() {
                update(&window);
                let update = update.clone();
                let handler = window.connect_css_classes_notify(move |window| update(window));
                observer.replace(Some((window.downgrade(), handler)));
            }
        }
    });
    widget.connect_unmap(move |_| {
        if let Some((window, handler)) = observer.take()
            && let Some(window) = window.upgrade()
        {
            window.disconnect(handler);
        }
    });
}

pub(super) fn tint_detail(hero: &gtk::Box, cover: &gtk::Picture) {
    let provider = gtk::CssProvider::new();
    // Keep this provider on the hero context so the colour cannot affect another page.
    #[allow(deprecated)]
    hero.style_context()
        .add_provider(&provider, gtk::STYLE_PROVIDER_PRIORITY_APPLICATION + 2);
    let update = {
        let cover = cover.downgrade();
        let hero = hero.downgrade();
        let painted = RefCell::new(None);
        Rc::new(move |window: &adw::ApplicationWindow| {
            let (Some(cover), Some(hero)) = (cover.upgrade(), hero.upgrade()) else {
                return;
            };
            let enabled = hero.is_mapped()
                && window.has_css_class("frosted-style")
                && (window.has_css_class("design-effects-subtle")
                    || window.has_css_class("design-effects-strong"));
            let source = if enabled { cover.paintable() } else { None };
            if *painted.borrow() == source {
                return;
            }
            let tint = source
                .as_ref()
                .and_then(|_| super::appearance::sample_cover(&cover));
            if let Some(tint) = tint {
                provider.load_from_string(&format!(
                    ".design-detail-hero {{ --detail-cover-tone: {tint}; }}"
                ));
                hero.add_css_class("has-detail-tint");
            } else {
                provider.load_from_string("");
                hero.remove_css_class("has-detail-tint");
            }
            painted.replace(source);
        })
    };
    observe_window(hero, {
        let update = update.clone();
        move |window| update(window)
    });
    cover.connect_paintable_notify(move |cover| {
        if let Some(window) = cover.root().and_downcast::<adw::ApplicationWindow>() {
            update(&window);
        }
    });
}

fn blurred_cover(layer: &gtk::Picture, cover: &gdk::Texture) -> Option<gdk::Texture> {
    let renderer = layer.native()?.renderer()?;
    let bounds = graphene::Rect::new(0.0, 0.0, 96.0, 96.0);
    let snapshot = gtk::Snapshot::new();
    snapshot.push_blur(18.0);
    snapshot.append_texture(cover, &graphene::Rect::new(-16.0, -16.0, 128.0, 128.0));
    snapshot.pop();
    Some(renderer.render_texture(&snapshot.to_node()?, Some(&bounds)))
}
