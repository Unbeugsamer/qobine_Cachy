use std::{
    cell::{Cell, OnceCell, RefCell},
    fmt::Write,
    path::PathBuf,
    rc::Rc,
};

use gtk4::{self as gtk, gdk, glib};
use libadwaita::{self as adw, prelude::*};

use super::design::{
    self, AMOLED_CLASS, AccentMode, COMPACT_CLASS, ColorMode, DEFAULT_PROFILE, Density,
    DesignProfile, DesignRegistry, EffectStrength, MetadataScroll, Motion, NavigationMode,
    PlayerLayout, SizePreset, WorkspaceLayout,
};

mod atmosphere;
mod preferences;
mod settings;
use settings::Settings;

const ACCENT_CLASS: &str = "design-custom-accent";
const SUBTLE_EFFECTS_CLASS: &str = "design-effects-subtle";
const STRONG_EFFECTS_CLASS: &str = "design-effects-strong";

struct ActiveStyle {
    id: String,
    css_class: String,
    material_class: Option<&'static str>,
    provider: Option<gtk::CssProvider>,
}

pub struct Appearance {
    window: glib::WeakRef<adw::ApplicationWindow>,
    display: gdk::Display,
    base_provider: gtk::CssProvider,
    registry: DesignRegistry,
    active_style: RefCell<Option<ActiveStyle>>,
    accent_provider: gtk::CssProvider,
    backdrop_angle: Cell<u16>,
    backdrop_palette: Cell<Option<atmosphere::Palette>>,
    backdrop_paintable: RefCell<Option<gdk::Paintable>>,
    rotation: atmosphere::RotatingBackdrop,
    rotation_requested: Cell<bool>,
    rotation_tick: RefCell<Option<gtk::TickCallbackId>>,
    backdrops: RefCell<Vec<glib::WeakRef<gtk::Picture>>>,
    glass_provider: gtk::CssProvider,
    glass_intensity: Cell<Option<u8>>,
    motion_handlers: RefCell<Vec<glib::SignalHandlerId>>,
    active_color: Cell<Option<gdk::RGBA>>,
    backdrop_tone: Cell<Option<gdk::RGBA>>,
    accent_mode: Cell<AccentMode>,
    player_layout: RefCell<PlayerLayout>,
    player_layout_listeners: RefCell<Vec<Box<dyn Fn(PlayerLayout)>>>,
    workspace_layout: Cell<WorkspaceLayout>,
    workspace_listeners: RefCell<Vec<Box<dyn Fn(WorkspaceLayout)>>>,
    navigation: Cell<NavigationMode>,
    navigation_listeners: RefCell<Vec<Box<dyn Fn(NavigationMode)>>>,
    path: PathBuf,
    settings: RefCell<Settings>,
    cover: glib::WeakRef<gtk::Picture>,
    cover_color: RefCell<OnceCell<Option<gdk::RGBA>>>,
    color_handlers: RefCell<Vec<glib::SignalHandlerId>>,
}

impl Appearance {
    pub fn install(window: &adw::ApplicationWindow) -> Rc<Self> {
        let path = glib::user_config_dir()
            .join(crate::PROFILE_NAME)
            .join("appearance.ini");
        Self::install_at(window, path)
    }

    pub(super) fn install_at(window: &adw::ApplicationWindow, path: PathBuf) -> Rc<Self> {
        let settings = Settings::load(&path);
        let base_provider = gtk::CssProvider::new();
        base_provider.load_from_string(include_str!("appearance.css"));
        let display = gtk::prelude::WidgetExt::display(window);
        let manager = adw::StyleManager::for_display(&display);
        set_class(window, "dark-scheme", manager.is_dark());
        let appearance = Rc::new(Self {
            window: window.downgrade(),
            display,
            base_provider,
            registry: DesignRegistry::default(),
            active_style: RefCell::default(),
            accent_provider: gtk::CssProvider::new(),
            backdrop_angle: Cell::new(settings.background_angle),
            backdrop_palette: Cell::default(),
            backdrop_paintable: RefCell::default(),
            rotation: glib::Object::new(),
            rotation_requested: Cell::new(settings.background_rotation),
            rotation_tick: RefCell::default(),
            backdrops: RefCell::default(),
            glass_provider: gtk::CssProvider::new(),
            glass_intensity: Cell::default(),
            motion_handlers: RefCell::default(),
            active_color: Cell::default(),
            backdrop_tone: Cell::default(),
            accent_mode: Cell::new(AccentMode::System),
            player_layout: RefCell::new(DEFAULT_PROFILE.player_layout(None)),
            player_layout_listeners: RefCell::default(),
            workspace_layout: Cell::new(DEFAULT_PROFILE.workspace),
            workspace_listeners: RefCell::default(),
            navigation: Cell::default(),
            navigation_listeners: RefCell::default(),
            path,
            settings: RefCell::new(settings.clone()),
            cover: glib::WeakRef::new(),
            cover_color: RefCell::default(),
            color_handlers: RefCell::default(),
        });
        gtk::style_context_add_provider_for_display(
            &appearance.display,
            &appearance.base_provider,
            gtk::STYLE_PROVIDER_PRIORITY_APPLICATION,
        );
        gtk::style_context_add_provider_for_display(
            &appearance.display,
            &appearance.accent_provider,
            gtk::STYLE_PROVIDER_PRIORITY_APPLICATION + 1,
        );
        gtk::style_context_add_provider_for_display(
            &appearance.display,
            &appearance.glass_provider,
            gtk::STYLE_PROVIDER_PRIORITY_APPLICATION + 1,
        );
        super::frosted::register_icons(&appearance.display);
        window.connect_map(|window| {
            let supported = window.renderer().is_some_and(|renderer| {
                super::frosted::supports_backdrop(
                    gtk::major_version(),
                    gtk::minor_version(),
                    renderer.type_().name(),
                )
            });
            set_class(window, "native-glass", supported);
        });
        for property in ["gtk-enable-animations", "gtk-interface-reduced-motion"] {
            let weak = Rc::downgrade(&appearance);
            let handler = gtk::Settings::for_display(&appearance.display).connect_notify_local(
                Some(property),
                move |_, _| {
                    if let Some(appearance) = weak.upgrade()
                        && let Some(window) = appearance.window.upgrade()
                    {
                        let settings = appearance.settings.borrow();
                        let motion = appearance
                            .registry
                            .resolve(&settings.profile_id)
                            .motion
                            .resolve(settings.motion);
                        apply_motion(&window, motion);
                        appearance.refresh_backdrop(&window);
                    }
                },
            );
            appearance.motion_handlers.borrow_mut().push(handler);
        }
        window.connect_suspended_notify(glib::clone!(
            #[weak]
            appearance,
            move |window| appearance.refresh_backdrop(window)
        ));
        window.connect_map(glib::clone!(
            #[weak]
            appearance,
            move |window| appearance.refresh_backdrop(window)
        ));
        window.connect_unmap(glib::clone!(
            #[weak]
            appearance,
            move |_| appearance.set_rotation_running(false)
        ));
        for property in ["default-width", "default-height"] {
            window.connect_notify_local(
                Some(property),
                glib::clone!(
                    #[weak]
                    appearance,
                    move |window, _| {
                        let settings = appearance.settings.borrow();
                        let profile = appearance.registry.resolve(&settings.profile_id);
                        appearance.update_navigation(window, profile, &settings);
                    }
                ),
            );
        }
        let weak = Rc::downgrade(&appearance);
        let dark = manager.connect_dark_notify(move |manager| {
            if let Some(appearance) = weak.upgrade()
                && let Some(window) = appearance.window.upgrade()
            {
                set_class(&window, "dark-scheme", manager.is_dark());
                appearance.refresh_backdrop(&window);
            }
        });
        let weak = Rc::downgrade(&appearance);
        let accent = manager.connect_accent_color_notify(move |_| {
            if let Some(appearance) = weak.upgrade()
                && let Some(window) = appearance.window.upgrade()
            {
                appearance.refresh_backdrop(&window);
            }
        });
        appearance
            .color_handlers
            .borrow_mut()
            .extend([dark, accent]);
        appearance.apply(settings);
        appearance
    }

    pub(super) fn player_layout(&self) -> PlayerLayout {
        self.player_layout.borrow().clone()
    }

    pub(super) fn connect_player_layout_changed(&self, callback: impl Fn(PlayerLayout) + 'static) {
        self.player_layout_listeners
            .borrow_mut()
            .push(Box::new(callback));
    }

    #[cfg(target_os = "linux")]
    pub(super) fn graphics_preferences(&self) -> adw::PreferencesPage {
        let page = adw::PreferencesPage::builder()
            .name("graphics")
            .title("Graphics")
            .icon_name("video-display-symbolic")
            .build();
        page.add(&crate::renderer::preferences(
            &self.path,
            self.window
                .upgrade()
                .and_then(|window| window.renderer())
                .as_ref(),
        ));
        page
    }

    pub(crate) fn quits_on_close(&self) -> bool {
        self.settings.borrow().quit_on_close
    }

    pub(super) fn set_quit_on_close(&self, quit: bool) -> bool {
        let mut settings = self.settings.borrow_mut();
        let mut next = settings.clone();
        next.quit_on_close = quit;
        if next.save(&self.path) {
            *settings = next;
            true
        } else {
            false
        }
    }

    pub(super) fn window(&self) -> Option<adw::ApplicationWindow> {
        self.window.upgrade()
    }

    pub(super) fn bind_workspace(&self, listener: impl Fn(WorkspaceLayout) + 'static) {
        listener(self.workspace_layout.get());
        self.workspace_listeners
            .borrow_mut()
            .push(Box::new(listener));
    }

    pub(super) fn backdrop(&self) -> gtk::Picture {
        let surface = gtk::Picture::builder()
            .can_target(false)
            .can_shrink(true)
            .content_fit(gtk::ContentFit::Fill)
            .accessible_role(gtk::AccessibleRole::Presentation)
            .css_classes(["design-backdrop"])
            .build();
        surface.set_paintable(self.backdrop_paintable.borrow().as_ref());
        self.backdrops.borrow_mut().push(surface.downgrade());
        surface
    }

    fn refresh_backdrop(&self, window: &adw::ApplicationWindow) {
        let palette = window
            .has_css_class("glass-on")
            .then(|| atmosphere::Palette {
                angle: self.backdrop_angle.get() % 360,
                dark: window.has_css_class("dark-scheme"),
                amoled: window.has_css_class(AMOLED_CLASS),
                cover: self.backdrop_tone.get(),
                accent: self.active_color.get().unwrap_or_else(|| {
                    adw::StyleManager::for_display(&self.display).accent_color_rgba()
                }),
            });
        let rotating = palette.is_some()
            && self.rotation_requested.get()
            && (window.has_css_class("motion-normal") || window.has_css_class("motion-enhanced"));
        let was_rotating = self
            .backdrop_paintable
            .borrow()
            .as_ref()
            .is_some_and(glib::object::ObjectExt::is::<atmosphere::RotatingBackdrop>);
        self.set_rotation_running(rotating && window.is_mapped() && !window.is_suspended());
        if self.backdrop_palette.replace(palette) == palette && rotating == was_rotating {
            return;
        }
        let paintable = if rotating {
            palette.map(|palette| {
                self.rotation.set_palette(palette);
                self.rotation.clone().upcast()
            })
        } else {
            self.rotation.clear();
            palette.map(|palette| palette.texture().upcast())
        };
        if rotating && was_rotating {
            return;
        }
        self.backdrops.borrow_mut().retain(|surface| {
            surface.upgrade().is_some_and(|surface| {
                surface.set_paintable(paintable.as_ref());
                true
            })
        });
        self.backdrop_paintable.replace(paintable);
    }

    fn set_rotation_running(&self, running: bool) {
        let mut tick = self.rotation_tick.borrow_mut();
        if running {
            if tick.is_none()
                && let Some(window) = self.window.upgrade()
            {
                let rotation = self.rotation.downgrade();
                *tick = Some(window.add_tick_callback(move |_, clock| {
                    if let Some(rotation) = rotation.upgrade() {
                        rotation.advance(clock.frame_time());
                        glib::ControlFlow::Continue
                    } else {
                        glib::ControlFlow::Break
                    }
                }));
            }
        } else if let Some(tick) = tick.take() {
            tick.remove();
            self.rotation.pause();
        }
    }

    pub fn watch_cover(self: &Rc<Self>, picture: &gtk::Picture) {
        self.cover.set(Some(picture));
        let appearance = Rc::downgrade(self);
        picture.connect_paintable_notify(move |_| {
            let Some(appearance) = appearance.upgrade() else {
                return;
            };
            appearance.cover_color.borrow_mut().take();
            let settings = appearance.settings.borrow();
            if let Some(window) = appearance.window.upgrade() {
                appearance.apply_accent(&window, appearance.accent_mode.get(), settings.color);
            }
        });
    }

    fn activate_profile<'a>(
        &self,
        window: &adw::ApplicationWindow,
        requested: &'a DesignProfile,
    ) -> &'a DesignProfile {
        if self
            .active_style
            .borrow()
            .as_ref()
            .is_some_and(|style| style.id == requested.id)
        {
            return requested;
        }

        let (profile, provider) = if let Ok(provider) = profile_stylesheet(requested) {
            (requested, provider)
        } else {
            tracing::warn!("Could not load appearance stylesheet; using an integrated fallback");
            let fallback = &DEFAULT_PROFILE;
            if self
                .active_style
                .borrow()
                .as_ref()
                .is_some_and(|style| style.id == fallback.id)
            {
                return fallback;
            }
            if let Ok(provider) = profile_stylesheet(fallback) {
                (fallback, provider)
            } else {
                (&design::ORIGINAL, None)
            }
        };
        let style = ActiveStyle {
            id: profile.id.to_string(),
            css_class: profile.css_class.to_string(),
            material_class: profile.material_class,
            provider,
        };
        if let Some(previous) = self.active_style.replace(Some(style)) {
            window.remove_css_class(&previous.css_class);
            if let Some(material) = previous.material_class {
                window.remove_css_class(material);
            }
            if let Some(provider) = previous.provider {
                gtk::style_context_remove_provider_for_display(&self.display, &provider);
            }
        }
        if let Some(provider) = self
            .active_style
            .borrow()
            .as_ref()
            .and_then(|style| style.provider.as_ref())
        {
            gtk::style_context_add_provider_for_display(
                &self.display,
                provider,
                gtk::STYLE_PROVIDER_PRIORITY_APPLICATION,
            );
        }
        window.add_css_class(&profile.css_class);
        if let Some(material) = profile.material_class {
            window.add_css_class(material);
        }
        profile
    }

    pub(super) fn bind_navigation(&self, listener: impl Fn(NavigationMode) + 'static) {
        listener(self.navigation.get());
        self.navigation_listeners
            .borrow_mut()
            .push(Box::new(listener));
    }

    fn update_navigation(
        &self,
        window: &adw::ApplicationWindow,
        profile: &DesignProfile,
        settings: &Settings,
    ) {
        let adaptive = profile.workspace.navigation == design::NavigationLayout::AdaptiveDock;
        let narrow = adaptive && (window.default_width() <= 900 || window.default_height() <= 560);
        set_class(window, "narrow-dock", narrow);
        set_class(
            window,
            "wide-dock",
            adaptive && window.default_width() >= 1440 && !narrow,
        );
        let navigation = if narrow {
            NavigationMode::Compact
        } else {
            settings.navigation.unwrap_or(profile.navigation_default)
        };
        if self.navigation.replace(navigation) != navigation {
            for listener in self.navigation_listeners.borrow().iter() {
                listener(navigation);
            }
        }
    }

    fn apply(&self, mut settings: Settings) {
        let Some(window) = self.window.upgrade() else {
            return;
        };
        let profile = self.activate_profile(&window, self.registry.resolve(&settings.profile_id));
        set_class(
            &window,
            "editorial-layout",
            profile.workspace.header.is_editorial(),
        );
        set_class(
            &window,
            "viewport-shelves",
            profile.workspace.shelves == design::ShelfLayout::FillViewport,
        );
        let mode = profile.color_mode.resolve(settings.color_mode);
        let density = profile.density.resolve(settings.density);
        let effects = profile.effects.resolve(settings.effects);
        let (glass_enabled, intensity) = settings.glass();
        let glass = (profile.glass_controls && glass_enabled).then_some(intensity);
        if self.glass_intensity.replace(glass) != glass {
            let css = glass.map_or_else(String::new, super::frosted::material_css);
            self.glass_provider.load_from_string(&css);
        }
        set_class(&window, "glass-on", glass.is_some());
        apply_motion(&window, profile.motion.resolve(settings.motion));
        let metadata_scroll = settings.metadata_scroll.unwrap_or_default();
        set_class(
            &window,
            "metadata-scroll-once",
            metadata_scroll == MetadataScroll::Once,
        );
        set_class(
            &window,
            "metadata-scroll-repeat",
            metadata_scroll == MetadataScroll::Repeat,
        );
        let scheme = match mode {
            ColorMode::System => adw::ColorScheme::Default,
            ColorMode::Light => adw::ColorScheme::ForceLight,
            ColorMode::Dark | ColorMode::Amoled => adw::ColorScheme::ForceDark,
        };
        adw::StyleManager::for_display(&self.display).set_color_scheme(scheme);
        set_class(&window, COMPACT_CLASS, density == Density::Compact);
        set_class(&window, AMOLED_CLASS, mode == ColorMode::Amoled);
        set_class(
            &window,
            SUBTLE_EFFECTS_CLASS,
            effects == EffectStrength::Subtle,
        );
        set_class(
            &window,
            STRONG_EFFECTS_CLASS,
            effects == EffectStrength::Strong,
        );

        let accent_mode = profile.accent_mode.resolve(settings.accent_mode);
        self.accent_mode.set(accent_mode);
        self.backdrop_angle.set(settings.background_angle);
        self.rotation_requested.set(settings.background_rotation);
        self.rotation
            .set_period(settings.background_rotation_period);
        self.apply_accent(&window, accent_mode, settings.color);
        if settings.profile_id != profile.id {
            profile.id.as_ref().clone_into(&mut settings.profile_id);
        }
        self.update_navigation(&window, profile, &settings);
        let layout = profile.player_layout(settings.player_size);
        for (key, preset) in settings.library_sizes.entries() {
            for (known, id, _) in SizePreset::VALUES.into_iter().skip(1) {
                set_class(&window, &format!("{key}-{id}"), preset == known);
            }
        }
        self.settings.replace(settings);
        if self.workspace_layout.replace(profile.workspace) != profile.workspace {
            for listener in self.workspace_listeners.borrow().iter() {
                listener(profile.workspace);
            }
        }
        if *self.player_layout.borrow() != layout {
            self.player_layout.replace(layout.clone());
            for callback in self.player_layout_listeners.borrow().iter() {
                callback(layout.clone());
            }
        }
    }

    fn apply_accent(
        &self,
        window: &adw::ApplicationWindow,
        mode: AccentMode,
        manual_color: Option<gdk::RGBA>,
    ) {
        let frosted_color = window.has_css_class("glass-on");
        let sample = if frosted_color || mode == AccentMode::Cover {
            *self.cover_color.borrow().get_or_init(|| {
                self.cover
                    .upgrade()
                    .and_then(|picture| sample_cover(&picture))
            })
        } else {
            None
        };
        self.backdrop_tone
            .set(if frosted_color { sample } else { None });
        let color = match mode {
            AccentMode::System => None,
            AccentMode::Manual => manual_color,
            AccentMode::Cover => sample.or(manual_color),
        }
        .map(|mut color| {
            color.set_alpha(1.0);
            color
        });
        let previous = self.active_color.replace(color);
        self.refresh_backdrop(window);
        if previous == color {
            return;
        }
        let mut css = String::new();
        if let Some(color) = color {
            let linear = |channel: f32| {
                if channel <= 0.04045 {
                    channel / 12.92
                } else {
                    ((channel + 0.055) / 1.055).powf(2.4)
                }
            };
            let luminance = 0.2126 * linear(color.red())
                + 0.7152 * linear(color.green())
                + 0.0722 * linear(color.blue());
            let foreground = if luminance > 0.179 { "black" } else { "white" };
            let _ = write!(
                css,
                ".{ACCENT_CLASS} {{ --accent-bg-color: {color}; --accent-fg-color: {foreground}; }}"
            );
        }
        self.accent_provider.load_from_string(&css);
        set_class(window, ACCENT_CLASS, color.is_some());
    }
}

impl Drop for Appearance {
    fn drop(&mut self) {
        self.set_rotation_running(false);
        let manager = adw::StyleManager::for_display(&self.display);
        for handler in self.color_handlers.get_mut().drain(..) {
            manager.disconnect(handler);
        }
        let gtk_settings = gtk::Settings::for_display(&self.display);
        for handler in self.motion_handlers.get_mut().drain(..) {
            gtk_settings.disconnect(handler);
        }
        for provider in [
            &self.base_provider,
            &self.accent_provider,
            &self.glass_provider,
        ]
        .into_iter()
        .chain(
            self.active_style
                .get_mut()
                .as_ref()
                .and_then(|style| style.provider.as_ref()),
        ) {
            gtk::style_context_remove_provider_for_display(&self.display, provider);
        }
    }
}

fn profile_stylesheet(profile: &DesignProfile) -> Result<Option<gtk::CssProvider>, ()> {
    profile
        .stylesheet
        .as_deref()
        .map(checked_stylesheet)
        .transpose()
}

fn checked_stylesheet(css: &str) -> Result<gtk::CssProvider, ()> {
    let provider = gtk::CssProvider::new();
    let failed = Rc::new(Cell::new(false));
    let signal = provider.connect_parsing_error({
        let failed = failed.clone();
        move |_, _, _| failed.set(true)
    });
    provider.load_from_string(css);
    provider.disconnect(signal);
    if failed.get() { Err(()) } else { Ok(provider) }
}

fn set_class(window: &adw::ApplicationWindow, class: &str, enabled: bool) {
    if enabled {
        window.add_css_class(class);
    } else {
        window.remove_css_class(class);
    }
}

fn apply_motion(window: &adw::ApplicationWindow, requested: Motion) {
    let settings = gtk::Settings::for_display(&gtk::prelude::WidgetExt::display(window));
    let motion = if settings.is_gtk_enable_animations()
        && settings.gtk_interface_reduced_motion() == gtk::ReducedMotion::NoPreference
    {
        requested
    } else {
        Motion::Off
    };
    for (mode, class) in [
        (Motion::Reduced, "motion-reduced"),
        (Motion::Normal, "motion-normal"),
        (Motion::Enhanced, "motion-enhanced"),
    ] {
        set_class(window, class, motion == mode);
    }
}

#[cfg(test)]
pub(super) fn set_fixture_layout(
    appearance: &Appearance,
    profile: &str,
    navigation: NavigationMode,
    player_size: super::design::PlayerSize,
    large: bool,
) {
    let mut settings = appearance.settings.borrow().clone();
    profile.clone_into(&mut settings.profile_id);
    settings.navigation = Some(navigation);
    settings.player_size = Some(player_size);
    settings.density = Some(Density::Normal);
    settings.color_mode = Some(ColorMode::System);
    settings.accent_mode = Some(AccentMode::System);
    settings.library_sizes.album = if large {
        SizePreset::Large
    } else {
        SizePreset::Small
    };
    appearance.apply(settings);
}

#[cfg(test)]
pub(super) fn set_fixture_automatic_album_size(appearance: &Appearance) {
    let mut settings = appearance.settings.borrow().clone();
    settings.library_sizes.album = SizePreset::Automatic;
    appearance.apply(settings);
}

#[cfg(test)]
pub(super) fn set_fixture_colors(
    appearance: &Appearance,
    color: ColorMode,
    effects: EffectStrength,
) {
    let mut settings = appearance.settings.borrow().clone();
    settings.color_mode = Some(color);
    settings.effects = Some(effects);
    settings.glass_enabled = None;
    settings.glass_intensity = None;
    appearance.apply(settings);
}

#[cfg(test)]
pub(super) fn set_fixture_metadata_scroll(appearance: &Appearance, policy: MetadataScroll) {
    let mut settings = appearance.settings.borrow().clone();
    settings.metadata_scroll = Some(policy);
    appearance.apply(settings);
}

#[cfg(test)]
pub(super) fn set_fixture_accent(appearance: &Appearance, color: Option<gdk::RGBA>) {
    let mut settings = appearance.settings.borrow().clone();
    settings.accent_mode = Some(if color.is_some() {
        AccentMode::Manual
    } else {
        AccentMode::System
    });
    settings.color = color;
    appearance.apply(settings);
}

#[cfg(test)]
pub(super) fn set_fixture_background_angle(appearance: &Appearance, angle: u16) {
    let mut settings = appearance.settings.borrow().clone();
    settings.background_angle = angle;
    appearance.apply(settings);
}

#[cfg(test)]
pub(super) fn set_fixture_rotation(appearance: &Appearance, period: Option<u16>) {
    let mut settings = appearance.settings.borrow().clone();
    settings.background_rotation = period.is_some();
    if let Some(period) = period {
        settings.background_rotation_period = period;
    }
    appearance.apply(settings);
}

#[cfg(test)]
pub(super) fn rotation_fixture(appearance: &Appearance) -> (bool, f64, Option<gdk::Texture>) {
    let (angle, texture) = appearance.rotation.fixture();
    (appearance.rotation_tick.borrow().is_some(), angle, texture)
}

#[cfg(test)]
pub(super) fn set_fixture_material(appearance: &Appearance, intensity: u8, motion: Motion) {
    let mut settings = appearance.settings.borrow().clone();
    settings.glass_enabled = Some(true);
    settings.glass_intensity = Some(intensity);
    settings.motion = Some(motion);
    appearance.apply(settings);
}

pub(super) fn sample_cover(picture: &gtk::Picture) -> Option<gdk::RGBA> {
    let texture = picture.paintable()?.downcast::<gdk::Texture>().ok()?;
    let width = usize::try_from(texture.width()).ok()?;
    let height = usize::try_from(texture.height()).ok()?;
    if width == 0 || height == 0 || width > 1024 || height > 1024 {
        return None;
    }

    let mut download = gdk::TextureDownloader::new(&texture);
    download.set_format(gdk::MemoryFormat::R8g8b8a8);
    let (pixels, stride) = download.download_bytes();
    if stride == 0 {
        return None;
    }
    let (red, green, blue, _) = pixels
        .as_ref()
        .chunks(stride)
        .take(height)
        .step_by(height.div_ceil(8))
        .flat_map(|row| {
            row.as_chunks::<4>()
                .0
                .iter()
                .take(width)
                .step_by(width.div_ceil(8))
        })
        .filter_map(|&[r, g, b, alpha]| {
            let brightest = r.max(g).max(b);
            let contrast = brightest.saturating_sub(r.min(g).min(b));
            (alpha >= 128 && brightest >= 40 && contrast >= 24).then_some((r, g, b, contrast))
        })
        .max_by_key(|(_, _, _, contrast)| *contrast)?;
    let channel = |value| f32::from(value) / 255.0;
    Some(gdk::RGBA::new(
        channel(red),
        channel(green),
        channel(blue),
        1.0,
    ))
}

#[cfg(test)]
mod tests {
    use super::super::design::PlayerSize;
    use super::*;
    use crate::ui::design::{CLASSIC_ID, ORIGINAL_ID};

    fn preference_row(widget: &gtk::Widget, title: &str) -> Option<adw::PreferencesRow> {
        if let Some(row) = widget.downcast_ref::<adw::PreferencesRow>()
            && row.title() == title
        {
            return Some(row.clone());
        }
        let mut child = widget.first_child();
        while let Some(widget) = child {
            if let Some(row) = preference_row(&widget, title) {
                return Some(row);
            }
            child = widget.next_sibling();
        }
        None
    }

    fn combo(widget: &gtk::Widget, title: &str) -> Option<adw::ComboRow> {
        preference_row(widget, title).and_downcast()
    }

    #[test]
    #[ignore = "requires a graphical display"]
    fn theme_and_original_profile_resolve_without_css_errors() {
        use crate::ui::now_playing_bar::NowPlayingBar;
        use controls_module::{controls::Controls, models::Track, tracklist::Tracklist};
        use gtk4::{self as gtk, gdk};
        use libadwaita::{self as adw, prelude::*};
        use std::{cell::RefCell, rc::Rc};

        assert!(adw::init().is_ok());
        let window = adw::ApplicationWindow::builder().build();
        let isolated = tempfile::tempdir().unwrap();
        let appearance = Appearance::install_at(&window, isolated.path().join("appearance.ini"));
        let errors = Rc::new(RefCell::new(Vec::new()));
        appearance.accent_provider.connect_parsing_error({
            let errors = errors.clone();
            move |_, _, error| errors.borrow_mut().push(error.to_string())
        });
        let cover = gtk::Picture::builder()
            .css_classes(["library-cover"])
            .build();
        let track_cover = gtk::Box::builder()
            .css_classes(["track-list-cover"])
            .build();
        let track_row = gtk::Box::builder()
            .css_classes(["track-row-content"])
            .build();
        track_row.append(&track_cover);
        let samples = gtk::Box::new(gtk::Orientation::Vertical, 0);
        samples.append(&cover);
        samples.append(&track_row);
        window.set_content(Some(&samples));
        window.present();
        let check_cover_size = |expected| {
            let deadline = std::time::Instant::now() + std::time::Duration::from_secs(2);
            let context = glib::MainContext::default();
            loop {
                while context.pending() {
                    context.iteration(false);
                }
                let actual = cover.measure(gtk::Orientation::Horizontal, -1).0;
                if actual == expected {
                    break;
                }
                assert!(
                    std::time::Instant::now() < deadline,
                    "Expected cover size {expected}, got {actual}"
                );
                std::thread::sleep(std::time::Duration::from_millis(10));
            }
        };
        check_cover_size(156);
        let layout_changes = Rc::new(Cell::new(0_u32));
        appearance.connect_player_layout_changed({
            let layout_changes = layout_changes.clone();
            move |_| layout_changes.set(layout_changes.get().saturating_add(1))
        });
        let rotation: atmosphere::RotatingBackdrop = glib::Object::new();
        rotation.set_period(60);
        rotation.advance(0);
        rotation.advance(30_000);
        assert!(rotation.fixture().0.abs() < f64::EPSILON);
        rotation.advance(66_667);
        let phase = rotation.fixture().0;
        assert!((phase - 0.400_002).abs() < 0.000_001);
        rotation.set_period(900);
        assert!((rotation.fixture().0 - phase).abs() < f64::EPSILON);
        rotation.advance(133_334);
        assert!((rotation.fixture().0 - phase - 0.026_666_8).abs() < 0.000_001);

        let mut settings = Settings {
            color_mode: Some(ColorMode::Amoled),
            density: Some(Density::Compact),
            accent_mode: Some(AccentMode::Manual),
            color: Some(gdk::RGBA::new(0.2, 0.5, 0.8, 1.0)),
            ..Settings::load(&appearance.path)
        };
        appearance.apply(settings.clone());
        check_cover_size(128);
        assert_eq!(layout_changes.get(), 0);
        settings.color = Some(gdk::RGBA::parse("rgb(128,64,32)").unwrap());
        appearance.apply(settings.clone());
        assert_eq!(layout_changes.get(), 0);
        let navigation = adw::NavigationView::new();
        let (device_tx, _device_rx) = tokio::sync::mpsc::unbounded_channel();
        let controls = Controls::new();
        let mut commands = controls.subscribe();
        let player = NowPlayingBar::new(
            &window,
            &navigation,
            &appearance,
            &controls,
            device_tx,
            Rc::new(|_| {}),
            Rc::new(|_| {}),
            Rc::new(|_| {}),
            0.5,
            |_, _| async { false },
        );
        let mut tracks = Tracklist::default();
        tracks.push_track(Track {
            title: "Layout test".to_string(),
            duration_seconds: 135,
            bit_depth: Some(24),
            sampling_rate: Some(96.0),
            ..Track::default()
        });
        assert!(tracks.skip_to_track(0).is_some());
        player.update(&tracks);
        player.update_now_playing_button_icon(controls_module::Status::Playing);
        assert!(player.revealer.reveals_child());
        player.set_volume(0.25);
        player.update_progress(&std::time::Duration::from_secs(5));
        assert!(matches!(
            commands.try_recv(),
            Err(tokio::sync::broadcast::error::TryRecvError::Empty)
        ));
        assert!(window.has_css_class("plasma-style"));
        assert!(window.has_css_class("amoled"));
        assert!(window.has_css_class("compact"));

        assert!(window.has_css_class(ACCENT_CLASS));
        assert_eq!(appearance.player_layout().size, PlayerSize::Standard);
        super::super::now_playing_bar::check_player_layout(&player, true);
        super::super::now_playing_bar::check_quality_selection(&player, &controls);
        for expected in [
            player_module::AudioQuality::Mp3,
            player_module::AudioQuality::CD,
            player_module::AudioQuality::HIFI192,
            player_module::AudioQuality::HIFI96,
        ] {
            assert!(matches!(commands.try_recv().unwrap(),
                controls_module::controls::ControlCommand::StreamingConfiguration {
                    configuration: controls_module::controls::StreamingConfiguration::SetMaxAudioQuality { new_quality },
                } if new_quality == expected));
        }

        settings.effects = Some(EffectStrength::Strong);
        appearance.apply(settings.clone());
        let [preferences, layout_page] = appearance.preferences();
        let profile = combo(preferences.upcast_ref(), "Design profile").unwrap();
        let theme = combo(preferences.upcast_ref(), "Theme").unwrap();
        let density = combo(layout_page.upcast_ref(), "Library spacing").unwrap();
        let accent = combo(preferences.upcast_ref(), "Accent source").unwrap();
        let effects = combo(preferences.upcast_ref(), "Effect strength").unwrap();
        let glass = preference_row(preferences.upcast_ref(), "Glass effects")
            .and_downcast::<adw::SwitchRow>()
            .unwrap();
        let intensity = preference_row(preferences.upcast_ref(), "Glass intensity").unwrap();
        let angle_row = preference_row(preferences.upcast_ref(), "Background color angle").unwrap();
        let rotation = preference_row(preferences.upcast_ref(), "Rotate background colors")
            .and_downcast::<adw::SwitchRow>()
            .unwrap();
        let period_row = preference_row(preferences.upcast_ref(), "Time per rotation").unwrap();
        let find_in_row = |row: &adw::PreferencesRow, kind: glib::Type| {
            let mut queue = std::collections::VecDeque::from([row.clone().upcast::<gtk::Widget>()]);
            while let Some(widget) = queue.pop_front() {
                if widget.type_().is_a(kind) {
                    return Some(widget);
                }
                queue.extend(std::iter::successors(
                    widget.first_child(),
                    WidgetExt::next_sibling,
                ));
            }
            None
        };
        let angle = find_in_row(&angle_row, gtk::Scale::static_type())
            .and_downcast::<gtk::Scale>()
            .unwrap();
        let reset_angle = find_in_row(&angle_row, gtk::Button::static_type())
            .and_downcast::<gtk::Button>()
            .unwrap();
        let period = find_in_row(&period_row, gtk::Scale::static_type())
            .and_downcast::<gtk::Scale>()
            .unwrap();

        let motion = combo(preferences.upcast_ref(), "Animation strength").unwrap();
        let album_size = combo(layout_page.upcast_ref(), "Album tile size").unwrap();
        let row_size = combo(layout_page.upcast_ref(), "Track row height").unwrap();
        let track_cover_size = combo(layout_page.upcast_ref(), "Track cover size").unwrap();
        let player_size = combo(layout_page.upcast_ref(), "Player size").unwrap_or_default();
        assert_eq!(player_size.title(), "Player size");
        assert_eq!(player_size.selected(), 0);
        player_size.set_selected(1);
        settings.player_size = Some(PlayerSize::Compact);
        assert_eq!(layout_changes.get(), 1);
        assert_eq!(Settings::load(&appearance.path), settings);
        let profiles = profile.model().and_downcast::<gtk::StringList>().unwrap();
        assert_eq!(profiles.n_items(), 4);
        assert_eq!(profiles.string(0).as_deref(), Some("Classic"));
        assert_eq!(profiles.string(1).as_deref(), Some("Original"));
        assert_eq!(profiles.string(2).as_deref(), Some("Frosted"));
        assert_eq!(profiles.string(3).as_deref(), Some("Frosted Fusion"));
        assert_eq!(profile.selected(), 0);

        profile.set_selected(2);
        assert!(window.has_css_class("frosted-style"));
        assert!(!effects.is_visible());
        assert!(glass.is_active());
        assert!(window.has_css_class("glass-on"));
        assert!(intensity.is_sensitive());
        assert!(angle_row.is_visible());
        assert!(rotation.is_visible());
        assert!(!rotation.is_active() && !period_row.is_sensitive());
        assert_eq!(period.value().to_bits(), 10.0_f64.to_bits());
        assert_eq!(period.adjustment().lower().to_bits(), 1.0_f64.to_bits());
        assert_eq!(period.adjustment().upper().to_bits(), 15.0_f64.to_bits());
        assert_eq!(
            period.adjustment().step_increment().to_bits(),
            1.0_f64.to_bits()
        );
        rotation.set_active(true);
        assert!(period_row.is_sensitive());
        for minutes in [1_u16, 15, 2] {
            period.set_value(f64::from(minutes));
            let saved = Settings::load(&appearance.path);
            assert!(saved.background_rotation);
            assert_eq!(saved.background_rotation_period, minutes * 60);
        }
        angle.set_value(270.0);
        assert_eq!(Settings::load(&appearance.path).background_angle, 270);
        reset_angle.emit_clicked();
        assert_eq!(
            Settings::load(&appearance.path).background_angle,
            atmosphere::DEFAULT_ANGLE
        );
        glass.set_active(false);
        assert!(!window.has_css_class("glass-on"));
        assert!(!intensity.is_sensitive());
        assert!(!rotation.is_sensitive() && !period_row.is_sensitive());
        motion.set_selected(3);
        let stored = Settings::load(&appearance.path);
        assert_eq!(stored.profile_id, design::FROSTED_ID);
        assert_eq!(stored.glass(), (false, design::GLASS_HIGH));
        assert_eq!(stored.motion, Some(Motion::Enhanced));
        profile.set_selected(3);
        assert!(window.has_css_class("fusion-style"));
        assert!(window.has_css_class("glass-family"));
        assert!(!window.has_css_class("frosted-style"));
        let mut fusion = stored.clone();
        design::FUSION_ID.clone_into(&mut fusion.profile_id);
        assert_eq!(Settings::load(&appearance.path), fusion);
        profile.set_selected(0);
        assert!(!glass.is_visible());
        assert!(!rotation.is_visible() && !period_row.is_visible());
        assert!(!motion.is_visible());
        profile.set_selected(2);
        assert!(!window.has_css_class("fusion-style"));
        assert_eq!(Settings::load(&appearance.path), stored);
        assert!(!glass.is_active());
        assert_eq!(motion.selected(), 3);
        profile.set_selected(0);
        // Continue testing the earlier protected-profile fixture independently.
        assert!(settings.save(&appearance.path));
        appearance.apply(settings.clone());

        for _ in 0..3 {
            profile.set_selected(1);
            assert!(window.has_css_class("original-style"));
            assert!(!window.has_css_class("plasma-style"));
            assert!(!window.has_css_class(AMOLED_CLASS));
            assert!(!window.has_css_class(ACCENT_CLASS));
            assert!(!window.has_css_class(COMPACT_CLASS));
            assert!(player_size.is_visible());
            assert_eq!(player_size.selected(), 1);
            assert_eq!(appearance.player_layout().size, PlayerSize::Compact);
            assert!(
                [&theme, &density, &accent, &effects]
                    .iter()
                    .all(|row| !row.is_visible())
            );
            let mut original = settings.clone();
            original.profile_id = ORIGINAL_ID.to_owned();
            assert_eq!(Settings::load(&appearance.path), original);
            check_cover_size(200);
            super::super::now_playing_bar::check_player_layout(&player, false);

            profile.set_selected(0);
            assert!(
                [&theme, &density, &accent]
                    .iter()
                    .all(|row| row.is_visible())
            );
            assert!(!effects.is_visible());
            assert_eq!(theme.selected(), 3);
            assert_eq!(density.selected(), 1);
            assert_eq!(accent.selected(), 1);
            assert_eq!(Settings::load(&appearance.path), settings);
            check_cover_size(128);
            super::super::now_playing_bar::check_player_layout(&player, true);
        }
        for selected_profile in [0, 1] {
            profile.set_selected(selected_profile);
            let mut last_height = 0;
            for (index, album_px, track_px) in [(1, 112, 24), (2, 156, 40), (3, 224, 64)] {
                album_size.set_selected(index);
                row_size.set_selected(index);
                track_cover_size.set_selected(index);
                check_cover_size(album_px);
                assert_eq!(
                    track_cover.measure(gtk::Orientation::Horizontal, -1).0,
                    track_px
                );
                let height = track_row.measure(gtk::Orientation::Vertical, -1).0;
                assert!(height > last_height);
                last_height = height;
            }
        }
        let saved = Settings::load(&appearance.path);
        assert_eq!(
            saved.library_sizes.entries().map(|(_, size)| size),
            [SizePreset::Large; 3]
        );
        profile.set_selected(0);
        row_size.set_selected(1);
        check_cover_size(224);
        assert_eq!(track_cover.measure(gtk::Orientation::Horizontal, -1).0, 64);
        assert!(track_row.measure(gtk::Orientation::Vertical, -1).0 >= 64);
        for row in [&album_size, &row_size, &track_cover_size] {
            row.set_selected(0);
        }
        check_cover_size(128);
        accent.set_selected(2);
        assert_eq!(
            Settings::load(&appearance.path).accent_mode,
            Some(AccentMode::Cover)
        );
        profile.set_selected(1);
        profile.set_selected(0);
        assert_eq!(accent.selected(), 2);
        assert_eq!(Settings::load(&appearance.path).color, settings.color);
        accent.set_selected(1);
        super::super::now_playing_bar::check_profile_switch_playback(&player);
        assert!(matches!(
            commands.try_recv(),
            Err(tokio::sync::broadcast::error::TryRecvError::Empty)
        ));
        for (index, css) in [
            (1, "original-style"),
            (2, "frosted-style"),
            (3, "fusion-style"),
        ] {
            profile.set_selected(index);
            let reopened = adw::ApplicationWindow::builder().build();
            let restored = Appearance::install_at(&reopened, appearance.path.clone());
            assert!(reopened.has_css_class(css));
            assert_eq!(reopened.has_css_class("fusion-style"), index == 3);
            assert_eq!(
                combo(restored.preferences()[0].upcast_ref(), "Design profile")
                    .unwrap()
                    .selected(),
                index,
            );
            drop(restored);
            reopened.close();
        }
        profile.set_selected(0);

        settings.profile_id = "invalid-profile".to_owned();
        appearance.apply(settings);
        assert!(window.has_css_class("plasma-style"));
        assert!(window.has_css_class(AMOLED_CLASS));
        assert!(!window.has_css_class("original-style"));
        check_cover_size(128);
        super::super::now_playing_bar::check_player_layout(&player, true);
        let invalid_stylesheet = DesignProfile {
            id: "test-broken-css".into(),
            stylesheet: Some("button { color: definitely-invalid; }".into()),
            ..design::ORIGINAL.clone()
        };
        assert!(checked_stylesheet(include_str!("appearance.css")).is_ok());
        assert_eq!(
            appearance.activate_profile(&window, &invalid_stylesheet).id,
            CLASSIC_ID
        );
        assert!(window.has_css_class("plasma-style"));
        super::super::now_playing_bar::check_playback_reset(&player);

        let cover = gtk::Picture::new();
        let texture = gdk::MemoryTexture::new(
            1,
            1,
            gdk::MemoryFormat::R8g8b8a8,
            &glib::Bytes::from_static(&[255, 40, 10, 255]),
            4,
        );
        cover.set_paintable(Some(&texture));
        assert!(sample_cover(&cover).is_some_and(|color| color.red() > 0.99));
        assert!(errors.borrow().is_empty(), "{:?}", errors.borrow());
        let search = super::super::search_page::check_gtk_results();
        assert!(search.is_ok(), "Search fixture failed: {search:?}");
        let nav = combo(layout_page.upcast_ref(), "Navigation").unwrap();
        nav.set_selected(1);
        assert_eq!(
            Settings::load(&appearance.path).navigation,
            Some(NavigationMode::Compact)
        );
        profile.set_selected(1);
        assert_eq!(nav.selected(), 1);
        profile.set_selected(0);
        assert_eq!(nav.selected(), 1);
        let restarted_window = adw::ApplicationWindow::builder().build();
        let restarted = Appearance::install_at(&restarted_window, appearance.path.clone());
        assert_eq!(restarted.navigation.get(), NavigationMode::Compact);
        assert_eq!(restarted.player_layout().size, PlayerSize::Compact);
        drop(restarted);
        restarted_window.close();

        super::super::app_shell::resize_test::exercise(
            |appearance, id, density, color, accent, navigation, player_size| {
                appearance.apply(Settings {
                    profile_id: id.to_owned(),
                    density: Some(density),
                    color_mode: Some(color),
                    accent_mode: Some(accent),
                    navigation: Some(navigation),
                    player_size: Some(player_size),
                    ..Settings::load(&appearance.path)
                });
            },
        );
        super::super::playlist_detail_page::check_playlist_filter();
        let account = crate::account::check_account_widgets();
        assert!(account.is_ok(), "Account fixture failed: {account:?}");
    }
}
