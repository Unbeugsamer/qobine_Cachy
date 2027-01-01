use std::{cell::RefCell, rc::Rc};

use controls_module::models::{Artist, PlaylistSimple};
use gtk4::{self as gtk, gdk, gio, glib, graphene, gsk, prelude::*};
use libadwaita::{self as adw, prelude::*};

use super::design::IconSet;

/// Keep the content and controls in their existing hierarchy. The padding
/// belongs to the scrollable widget, so its adjustment retains clear endpoints.
pub(super) fn underlay_toolbar(
    toolbar: &adw::ToolbarView,
    content: &impl IsA<gtk::Widget>,
    top: bool,
) {
    let style = gtk::CssProvider::new();
    #[allow(deprecated)]
    content
        .style_context()
        .add_provider(&style, gtk::STYLE_PROVIDER_PRIORITY_APPLICATION + 2);
    let applied = Rc::new(std::cell::Cell::new(-1));
    let update = move |toolbar: &adw::ToolbarView| {
        let (height, extend, edge) = if top {
            (
                toolbar.top_bar_height(),
                toolbar.is_extend_content_to_top_edge(),
                "top",
            )
        } else {
            (
                toolbar.bottom_bar_height(),
                toolbar.is_extend_content_to_bottom_edge(),
                "bottom",
            )
        };
        let inset = if extend { height } else { 0 };
        if applied.replace(inset) != inset {
            style.load_from_string(&format!("* {{ --glass-scroll-{edge}: {inset}px; }}"));
        }
    };
    if top {
        toolbar.add_css_class("glass-top-toolbar");
        toolbar.connect_top_bar_height_notify(update.clone());
        toolbar.connect_extend_content_to_top_edge_notify(update);
    } else {
        toolbar.connect_bottom_bar_height_notify(update.clone());
        toolbar.connect_extend_content_to_bottom_edge_notify(update);
    }
    observe_window(toolbar, {
        let toolbar = toolbar.downgrade();
        move |window| {
            if let Some(toolbar) = toolbar.upgrade() {
                let underlay = window.has_css_class("glass-on");
                if top {
                    let overflow = if window.has_css_class("glass-family") {
                        gtk::Overflow::Hidden
                    } else {
                        gtk::Overflow::Visible
                    };
                    if toolbar.overflow() != overflow {
                        toolbar.set_overflow(overflow);
                    }
                    toolbar.set_extend_content_to_top_edge(underlay);
                } else {
                    toolbar.set_extend_content_to_bottom_edge(underlay);
                }
            }
        }
    });
}

static ICONS_REGISTERED: std::sync::OnceLock<bool> = std::sync::OnceLock::new();

pub(super) fn register_icons(display: &gdk::Display) {
    const ICON_PATH: &str = "/io/github/unbeugsamer/QobinePlasma/frosted-icons";
    let registered = ICONS_REGISTERED.get_or_init(|| {
        if gio::resources_register_include!("frosted.gresource").is_ok() {
            true
        } else {
            tracing::warn!("Could not load Frosted icons; using system icons");
            false
        }
    });
    let theme = gtk::IconTheme::for_display(display);
    if *registered
        && !theme
            .resource_path()
            .iter()
            .any(|resource| resource == ICON_PATH)
    {
        theme.add_resource_path(ICON_PATH);
    }
}

impl IconSet {
    pub(super) fn icon(self, name: &'static str) -> &'static str {
        if ICONS_REGISTERED.get() != Some(&true) {
            return name;
        }
        match (self, name.as_bytes()) {
            (Self::Frosted, b"find-location-symbolic") => "qobine-frosted-discover-symbolic",
            (Self::Frosted, b"folder-music-symbolic") => "qobine-frosted-favorites-symbolic",
            (Self::Frosted, b"non-starred-symbolic") => "qobine-frosted-star-outline-symbolic",
            (Self::Frosted, b"media-optical-symbolic") => "qobine-frosted-albums-symbolic",
            (Self::Frosted, b"system-users-symbolic") => "qobine-frosted-artists-symbolic",
            (Self::Frosted, b"view-list-symbolic") => "qobine-frosted-playlists-symbolic",
            (Self::Frosted, b"view-list-ordered-symbolic") => "qobine-frosted-queue-symbolic",
            (Self::Frosted, b"media-playback-start-symbolic") => "qobine-frosted-play-symbolic",
            (Self::Frosted, b"media-playback-pause-symbolic") => "qobine-frosted-pause-symbolic",
            (Self::Frosted, b"media-skip-backward-symbolic") => "qobine-frosted-previous-symbolic",
            (Self::Frosted, b"media-skip-forward-symbolic") => "qobine-frosted-next-symbolic",
            _ => name,
        }
    }
}

pub(super) fn supports_backdrop(major: u32, minor: u32, renderer: &str) -> bool {
    (major, minor) >= (4, 22)
        && matches!(
            renderer,
            "GskVulkanRenderer" | "GskGLRenderer" | "GskCairoRenderer"
        )
}

// Logical measurements that participate in GTK widget allocation.
pub(super) const DOCK_WIDTH: f64 = 152.0;
pub(super) const DOCK_WIDE_WIDTH: f64 = 252.0;
pub(super) const DOCK_WIDTH_FRACTION: f64 = 0.145;
pub(super) const DOCK_ROW_HEIGHT: i32 = 34;
pub(super) const TRACK_PANE_MAX: i32 = 1360;
pub(super) const TRACK_PANE_TIGHTENING: i32 = 1200;
pub(super) const STAGE_WIDE_WIDTH: f64 = 1560.0;
pub(super) const STAGE_WIDE_HEIGHT: f64 = 820.0;
// Width of the content clamp, its tightening threshold and cover maximum.
pub(super) const STAGE_SIZES: (i32, i32, i32) = (1270, 1080, 486);
pub(super) const STAGE_WIDE_SIZES: (i32, i32, i32) = (1420, 1150, 560);
pub(super) const STAGE_QUEUE_WIDTH: i32 = 270;
pub(super) const STAGE_QUEUE_WIDE_WIDTH: i32 = 310;
pub(super) const DETAIL_COVER_MAX: i32 = 210;
pub(super) const PLAYER_STANDARD: (i32, i32, i32, i32) = (44, 44, 6, 8);
pub(super) const EDGE_INSET: i32 = 16;

pub(super) fn material_css(intensity: u8) -> String {
    let level = f64::from(intensity) / 100.0;
    let tint = 92.0 - 57.0 * level;
    let control = 96.0 - 39.0 * level;
    let edge = 0.13 + 0.30 * level;
    let reflection = 0.055 + 0.30 * level;
    let art = 0.22 + 0.43 * level;
    format!(
        ".glass-family.glass-on {{
            --glass-tint: {tint:.2}%;
            --glass-control: {control:.2}%;
            --glass-edge: {edge:.3};
            --glass-light: {reflection:.3};
            --glass-art: {art:.3};
        }}"
    )
}

/// One finite opacity transition. Unmapping or disabling motion stops it.
pub(super) fn fade(
    widget: &impl IsA<gtk::Widget>,
    start: f64,
    duration: u32,
) -> impl Fn() + Clone + 'static {
    let running = Rc::new(RefCell::new(None::<adw::TimedAnimation>));
    let stop = {
        let running = running.clone();
        let widget = widget.upcast_ref::<gtk::Widget>().downgrade();
        move || {
            let previous = running.take();
            if let Some(animation) = previous {
                animation.pause();
                animation.reset();
            }
            if let Some(widget) = widget.upgrade() {
                widget.set_opacity(1.0);
            }
        }
    };
    widget.connect_unmap({
        let stop = stop.clone();
        move |_| stop()
    });
    observe_window(widget, {
        let stop = stop.clone();
        move |window| {
            if !window.has_css_class("motion-normal") && !window.has_css_class("motion-enhanced") {
                stop();
            }
        }
    });
    let widget = widget.upcast_ref::<gtk::Widget>().downgrade();
    move || {
        let Some(widget) = widget.upgrade().filter(gtk::Widget::is_mapped) else {
            return;
        };
        let Some(window) = widget.root().and_downcast::<adw::ApplicationWindow>() else {
            return;
        };
        let time = if window.has_css_class("motion-enhanced") {
            duration.saturating_add(65)
        } else if window.has_css_class("motion-normal") {
            duration
        } else {
            return;
        };
        stop();
        let target = adw::CallbackAnimationTarget::new({
            let widget = widget.downgrade();
            move |value| {
                if let Some(widget) = widget.upgrade() {
                    widget.set_opacity(value);
                }
            }
        });
        widget.set_opacity(start);
        let animation = adw::TimedAnimation::new(&widget, start, 1.0, time, target);
        animation.set_easing(adw::Easing::EaseOutCubic);
        animation.connect_done({
            let running = Rc::downgrade(&running);
            move |_| {
                if let Some(running) = running.upgrade() {
                    running.take();
                }
            }
        });
        running.replace(Some(animation.clone()));
        animation.play();
    }
}

pub(super) fn artist_portrait(artist: &Artist, discover: bool) -> gtk::Box {
    let portrait = gtk::Box::builder()
        .orientation(gtk::Orientation::Vertical)
        .spacing(8)
        .css_classes(["gallery-artist"])
        .build();
    let initials: String = artist
        .name
        .split_whitespace()
        .filter_map(|word| word.chars().find(|character| character.is_alphanumeric()))
        .take(2)
        .flat_map(char::to_uppercase)
        .take(2)
        .collect();
    let fallback = gtk::Label::builder()
        .label(if initials.is_empty() {
            "♫"
        } else {
            &initials
        })
        .accessible_role(gtk::AccessibleRole::Presentation)
        .css_classes([
            "portrait-initials",
            match artist.id % 4 {
                0 => "portrait-blue",
                1 => "portrait-violet",
                2 => "portrait-rose",
                _ => "portrait-green",
            },
        ])
        .build();
    let (artwork, _) = gallery_artwork(artist.image.as_deref(), &fallback, "gallery-portrait");
    portrait.append(&artwork);
    let title = gallery_label(&artist.name);
    title.set_justify(gtk::Justification::Center);
    if discover {
        title.set_max_width_chars(13);
    }
    portrait.append(&title);
    portrait
}

pub(super) fn playlist_card(
    playlist: &PlaylistSimple,
    discover: bool,
    open: impl Fn() + 'static,
) -> gtk::Box {
    let card = gtk::Box::builder()
        .orientation(gtk::Orientation::Horizontal)
        .spacing(10)
        .css_classes(["gallery-playlist"])
        .build();
    let placeholder = gtk::Image::from_icon_name("view-list-symbolic");
    placeholder.set_pixel_size(28);
    placeholder.add_css_class("dim-label");
    let (artwork, cover) = gallery_artwork(
        playlist.image.as_deref(),
        &placeholder,
        "gallery-playlist-cover",
    );
    card.append(&artwork);
    tint_detail(&card, &cover);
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
    // Keep words intact. At the end of the last available line Pango
    // elides the remaining text and the tooltip retains the full title.
    title.set_wrap_mode(gtk::pango::WrapMode::Word);
    if discover {
        title.set_wrap_mode(gtk::pango::WrapMode::WordChar);
        title.set_width_chars(15);
        title.set_max_width_chars(15);
    }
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

fn gallery_artwork(
    url: Option<&str>,
    placeholder: &impl IsA<gtk::Widget>,
    class: &str,
) -> (gtk::AspectFrame, gtk::Picture) {
    let picture = gtk::Picture::builder()
        .content_fit(gtk::ContentFit::Cover)
        .can_shrink(true)
        .build();
    let artwork = gtk::Overlay::builder().child(placeholder).build();
    artwork.add_overlay(&picture);
    super::set_picture_from_url(url, &picture, super::ArtworkSize::Tile);
    let frame = gtk::AspectFrame::builder()
        .ratio(1.0)
        .obey_child(false)
        .overflow(gtk::Overflow::Hidden)
        .halign(gtk::Align::Center)
        .valign(gtk::Align::Center)
        .css_classes([class])
        .child(&artwork)
        .build();
    (frame, picture)
}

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
    let painted = Rc::new(RefCell::new(None));
    let enter = fade(&layer, 0.30, 190);
    let refresh = {
        let cover = cover.downgrade();
        let layer = layer.downgrade();
        let painted = painted.clone();
        Rc::new(move || {
            let (Some(cover), Some(layer)) = (cover.upgrade(), layer.upgrade()) else {
                return;
            };
            let source = layer
                .root()
                .and_downcast::<adw::ApplicationWindow>()
                .filter(|window| layer.is_mapped() && window.has_css_class("glass-on"))
                .and_then(|window| {
                    cover
                        .paintable()
                        .and_downcast::<gdk::Texture>()
                        .map(|cover| (cover, window.has_css_class("fusion-style")))
                });
            if *painted.borrow() == source {
                return;
            }
            let texture = source
                .as_ref()
                .and_then(|(cover, directional)| blurred_cover(&layer, cover, *directional));
            layer.set_paintable(texture.as_ref());
            if texture.is_some() {
                enter();
            }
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
            let enabled = hero.is_mapped() && window.has_css_class("glass-on");
            let source = if enabled { cover.paintable() } else { None };
            if *painted.borrow() == source {
                return;
            }
            let tint = source
                .as_ref()
                .and_then(|_| super::appearance::sample_cover(&cover));
            if let Some(tint) = tint {
                provider.load_from_string(&format!(
                    ".has-detail-tint {{ --detail-cover-tone: {tint}; }}"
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

fn blurred_cover(
    layer: &gtk::Picture,
    cover: &gdk::Texture,
    directional: bool,
) -> Option<gdk::Texture> {
    const WIDTH: f32 = 768.0;
    const HEIGHT: f32 = 432.0;
    let renderer = layer.native()?.renderer()?;
    let bounds = graphene::Rect::new(0.0, 0.0, WIDTH, HEIGHT);
    let width: f32 = num_traits::cast(cover.width())?;
    let height: f32 = num_traits::cast(cover.height())?;
    // Keep an extra sampling margin under the blur. Otherwise the source's
    // transparent edge can appear even though the image covers the viewport.
    let overscan = if directional { 64.0 } else { 0.0 };
    let scale = ((WIDTH + overscan) / width).max((HEIGHT + overscan) / height);
    let [image_width, image_height] = [width * scale, height * scale];
    let image = graphene::Rect::new(
        (WIDTH - image_width) / 2.0,
        (HEIGHT - image_height) * 0.42,
        image_width,
        image_height,
    );
    let snapshot = gtk::Snapshot::new();
    snapshot.push_mask(gsk::MaskMode::Alpha);
    if directional {
        super::fusion::stage::artwork_mask(&snapshot, &bounds);
    } else {
        COVER_FALLOFF.with(|mask| snapshot.append_texture(mask, &bounds));
    }
    snapshot.pop();
    snapshot.push_blur(12.0);
    snapshot.append_texture(cover, &image);
    snapshot.pop();
    snapshot.pop();
    Some(renderer.render_texture(&snapshot.to_node()?, Some(&bounds)))
}

thread_local! {
    static COVER_FALLOFF: gdk::MemoryTexture = cover_falloff();
}

fn cover_falloff() -> gdk::MemoryTexture {
    const WIDTH: u16 = 128;
    const HEIGHT: u16 = 72;
    let rise = |position: f32, from: f32, to: f32| {
        let t = ((position - from) / (to - from)).clamp(0.0, 1.0);
        t * t * (3.0 - 2.0 * t)
    };
    // Multiply independent, soft fades once. Only the cover and blur need
    // to be rendered for each track. This neutral texture contains no artwork.
    let pixels = (0..HEIGHT)
        .flat_map(|y| {
            let y = f32::from(y) / f32::from(HEIGHT.saturating_sub(1));
            let vertical = rise(y, 0.0, 0.34) * (1.0 - rise(y, 0.53, 1.0));
            (0..WIDTH).map(move |x| {
                let x = f32::from(x) / f32::from(WIDTH.saturating_sub(1));
                let horizontal = rise(x, 0.0, 0.40) * (1.0 - rise(x, 0.46, 1.0));
                num_traits::cast((horizontal * vertical * 255.0).round()).unwrap_or_default()
            })
        })
        .collect::<Vec<u8>>();
    gdk::MemoryTexture::new(
        i32::from(WIDTH),
        i32::from(HEIGHT),
        gdk::MemoryFormat::A8,
        &glib::Bytes::from_owned(pixels),
        usize::from(WIDTH),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn backdrop_uses_the_renderers_validated_with_gtk_4_22() {
        assert!(supports_backdrop(4, 22, "GskVulkanRenderer"));
        assert!(supports_backdrop(4, 22, "GskGLRenderer"));
        assert!(supports_backdrop(4, 22, "GskCairoRenderer"));
        assert!(!supports_backdrop(4, 20, "GskGLRenderer"));
        assert!(!supports_backdrop(4, 22, "GskBroadwayRenderer"));
    }
}
