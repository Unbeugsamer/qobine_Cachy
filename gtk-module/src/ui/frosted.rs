use std::{cell::RefCell, rc::Rc};

use controls_module::models::{Artist, PlaylistSimple};
use gtk4::{self as gtk, gdk, glib, graphene, gsk, prelude::*};
use libadwaita as adw;

pub(super) fn artist_portrait(artist: &Artist) -> gtk::Box {
    let portrait = gtk::Box::builder()
        .orientation(gtk::Orientation::Vertical)
        .spacing(8)
        .css_classes(["gallery-artist"])
        .build();
    portrait.append(&gallery_artwork(
        artist.image.as_deref(),
        "system-users-symbolic",
        "gallery-portrait",
    ));
    let title = gallery_label(&artist.name);
    title.set_justify(gtk::Justification::Center);
    portrait.append(&title);
    portrait
}

pub(super) fn playlist_card(playlist: &PlaylistSimple, open: impl Fn() + 'static) -> gtk::Box {
    let card = gtk::Box::builder()
        .orientation(gtk::Orientation::Horizontal)
        .spacing(10)
        .css_classes(["gallery-playlist"])
        .build();
    card.append(&gallery_artwork(
        playlist.image.as_deref(),
        "view-list-symbolic",
        "gallery-playlist-cover",
    ));
    let copy = gtk::Box::builder()
        .orientation(gtk::Orientation::Vertical)
        .spacing(3)
        .valign(gtk::Align::Center)
        .hexpand(true)
        .build();
    let title = gallery_label(&playlist.title);
    title.add_css_class("heading");
    title.set_xalign(0.0);
    title.set_justify(gtk::Justification::Left);
    copy.append(&title);
    let count = playlist.tracks_count;
    let tracks = if count == 1 {
        "1 track".into()
    } else {
        format!("{count} tracks")
    };
    let metadata = gallery_label(&tracks);
    metadata.add_css_class("dim-label");
    metadata.set_xalign(0.0);
    copy.append(&metadata);
    card.append(&copy);
    let details = gtk::Button::builder()
        .icon_name("go-next-symbolic")
        .tooltip_text("Open playlist")
        .valign(gtk::Align::Center)
        .css_classes(["flat", "circular"])
        .build();
    let label = format!("Open playlist: {}", playlist.title);
    details.update_property(&[gtk::accessible::Property::Label(&label)]);
    details.connect_clicked(move |_| open());
    card.append(&details);
    card
}

fn gallery_label(text: &str) -> gtk::Label {
    gtk::Label::builder()
        .label(text)
        .tooltip_text(text)
        .wrap(true)
        .wrap_mode(gtk::pango::WrapMode::WordChar)
        .ellipsize(gtk::pango::EllipsizeMode::End)
        .lines(2)
        .max_width_chars(1)
        .build()
}

fn gallery_artwork(url: Option<&str>, icon: &str, class: &str) -> gtk::AspectFrame {
    let picture = gtk::Picture::builder()
        .content_fit(gtk::ContentFit::Cover)
        .can_shrink(true)
        .build();
    let placeholder = gtk::Image::from_icon_name(icon);
    placeholder.set_pixel_size(28);
    placeholder.add_css_class("dim-label");
    let artwork = gtk::Overlay::builder().child(&placeholder).build();
    artwork.add_overlay(&picture);
    super::set_picture_from_url(url, &picture);
    gtk::AspectFrame::builder()
        .ratio(1.0)
        .obey_child(false)
        .overflow(gtk::Overflow::Hidden)
        .halign(gtk::Align::Center)
        .valign(gtk::Align::Center)
        .css_classes([class])
        .child(&artwork)
        .build()
}

/// Installs a decorative layer behind an existing surface. Each layer retains
/// at most one derived texture and reuses the loaded cover as its source.
pub(super) fn blurred_layer(cover: &gtk::Picture) -> gtk::Picture {
    let layer = gtk::Picture::builder()
        .can_target(false)
        .focusable(false)
        .can_shrink(true)
        .content_fit(gtk::ContentFit::Contain)
        .accessible_role(gtk::AccessibleRole::Presentation)
        .css_classes(["now-playing-artwork-blur"])
        .build();
    let painted = Rc::new(RefCell::new(None));
    let refresh = {
        let cover = cover.downgrade();
        let layer = layer.downgrade();
        let painted = painted.clone();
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
    layer.connect_unmap(move |layer| {
        painted.take();
        layer.set_paintable(None::<&gdk::Texture>);
    });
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
    const SIZE: f32 = 320.0;
    let renderer = layer.native()?.renderer()?;
    let bounds = graphene::Rect::new(0.0, 0.0, SIZE, SIZE);
    let width: f32 = num_traits::cast(cover.width())?;
    let height: f32 = num_traits::cast(cover.height())?;
    let scale = SIZE / width.min(height);
    let [image_width, image_height] = [width * scale, height * scale];
    let image = graphene::Rect::new(
        (SIZE - image_width) / 2.0,
        (SIZE - image_height) / 2.0,
        image_width,
        image_height,
    );
    let snapshot = gtk::Snapshot::new();
    snapshot.push_mask(gsk::MaskMode::Alpha);
    snapshot.append_radial_gradient(
        &bounds,
        &graphene::Point::new(SIZE / 2.0, SIZE / 2.0),
        SIZE / 2.0,
        SIZE / 2.0,
        0.0,
        1.0,
        &[
            gsk::ColorStop::new(0.0, gdk::RGBA::WHITE),
            gsk::ColorStop::new(0.45, gdk::RGBA::new(1.0, 1.0, 1.0, 0.94)),
            gsk::ColorStop::new(0.77, gdk::RGBA::new(1.0, 1.0, 1.0, 0.41)),
            gsk::ColorStop::new(1.0, gdk::RGBA::new(1.0, 1.0, 1.0, 0.0)),
        ],
    );
    snapshot.pop();
    snapshot.push_blur(7.5);
    snapshot.push_clip(&bounds);
    snapshot.append_texture(cover, &image);
    snapshot.pop();
    snapshot.pop();
    snapshot.pop();
    Some(renderer.render_texture(&snapshot.to_node()?, Some(&bounds)))
}
