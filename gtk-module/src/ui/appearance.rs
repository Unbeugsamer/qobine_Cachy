use std::{
    cell::{Cell, OnceCell, RefCell},
    path::PathBuf,
    rc::Rc,
};

use gtk4::{self as gtk, gdk, glib};
use libadwaita::{self as adw, prelude::*};

use super::design::{
    self, AMOLED_CLASS, AccentMode, CLASSIC_ID, COMPACT_CLASS, ColorMode, DEFAULT_PROFILE, Density,
    DesignProfile, DesignRegistry, EffectStrength, ORIGINAL_ID, PlayerLayout,
};

mod settings;
use settings::{ACCENTS, Settings, THEMES, choice_at, choice_index};

const ACCENT_CLASS: &str = "design-custom-accent";
const SUBTLE_EFFECTS_CLASS: &str = "design-effects-subtle";
const STRONG_EFFECTS_CLASS: &str = "design-effects-strong";

struct ActiveStyle {
    id: String,
    css_class: String,
    provider: Option<gtk::CssProvider>,
}

pub struct Appearance {
    window: glib::WeakRef<adw::ApplicationWindow>,
    display: gdk::Display,
    base_provider: gtk::CssProvider,
    registry: DesignRegistry,
    active_style: RefCell<Option<ActiveStyle>>,
    accent_provider: gtk::CssProvider,
    active_accent: Cell<Option<gdk::RGBA>>,
    accent_mode: Cell<AccentMode>,
    player_layout: RefCell<PlayerLayout>,
    player_layout_listeners: RefCell<Vec<Box<dyn Fn(PlayerLayout)>>>,
    path: PathBuf,
    settings: RefCell<Settings>,
    cover: glib::WeakRef<gtk::Picture>,
    cover_color: RefCell<OnceCell<Option<gdk::RGBA>>>,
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
        let appearance = Rc::new(Self {
            window: window.downgrade(),
            display: gtk::prelude::WidgetExt::display(window),
            base_provider,
            registry: DesignRegistry::default(),
            active_style: RefCell::default(),
            accent_provider: gtk::CssProvider::new(),
            active_accent: Cell::default(),
            accent_mode: Cell::new(AccentMode::System),
            player_layout: RefCell::new(DEFAULT_PROFILE.player.clone()),
            player_layout_listeners: RefCell::default(),
            path,
            settings: RefCell::new(settings.clone()),
            cover: glib::WeakRef::new(),
            cover_color: RefCell::default(),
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

    pub fn watch_cover(self: &Rc<Self>, picture: &gtk::Picture) {
        self.cover.set(Some(picture));
        let appearance = Rc::downgrade(self);
        picture.connect_paintable_notify(move |_| {
            let Some(appearance) = appearance.upgrade() else {
                return;
            };
            appearance.cover_color.borrow_mut().take();
            let settings = appearance.settings.borrow();
            if appearance.accent_mode.get() == AccentMode::Cover
                && let Some(window) = appearance.window.upgrade()
            {
                appearance.apply_accent(&window, AccentMode::Cover, settings.color);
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
            provider,
        };
        if let Some(previous) = self.active_style.replace(Some(style)) {
            window.remove_css_class(&previous.css_class);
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
        profile
    }

    fn apply(&self, mut settings: Settings) {
        let Some(window) = self.window.upgrade() else {
            return;
        };
        let profile = self.activate_profile(&window, self.registry.resolve(&settings.profile_id));
        let mode = profile.color_mode.resolve(settings.color_mode);
        let density = profile.density.resolve(settings.density);
        let effects = profile.effects.resolve(settings.effects);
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
        self.apply_accent(&window, accent_mode, settings.color);
        if settings.profile_id != profile.id {
            profile.id.as_ref().clone_into(&mut settings.profile_id);
        }
        self.settings.replace(settings);

        let layout = profile.player_layout(density);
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
        let color = match mode {
            AccentMode::System => None,
            AccentMode::Manual => manual_color,
            AccentMode::Cover => {
                let sample = *self.cover_color.borrow().get_or_init(|| {
                    self.cover
                        .upgrade()
                        .and_then(|picture| sample_cover(&picture))
                });
                sample.or(manual_color)
            }
        }
        .map(|mut color| {
            color.set_alpha(1.0);
            color
        });
        if self.active_accent.replace(color) == color {
            return;
        }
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
            self.accent_provider.load_from_string(&format!(
                ".{ACCENT_CLASS} {{ --accent-bg-color: {color}; --accent-fg-color: {foreground}; }}"
            ));
        }
        set_class(window, ACCENT_CLASS, color.is_some());
    }

    pub fn preferences(self: &Rc<Self>) -> adw::PreferencesGroup {
        let settings = self.settings.borrow().clone();
        let group = adw::PreferencesGroup::builder().title("Appearance").build();
        let original = adw::SwitchRow::builder()
            .title(design::ORIGINAL.name.as_ref())
            .subtitle(design::ORIGINAL.description.as_ref())
            .active(settings.profile_id == ORIGINAL_ID)
            .build();
        let theme = adw::ComboRow::builder()
            .title("Theme")
            .model(&gtk::StringList::new(&THEMES.map(|(_, label)| label)))
            .selected(choice_index(
                &THEMES,
                settings
                    .color_mode
                    .unwrap_or(DEFAULT_PROFILE.color_mode.default),
            ))
            .build();
        let compact = adw::SwitchRow::builder()
            .title("Compact spacing")
            .active(settings.density == Some(Density::Compact))
            .build();
        let accent = adw::ComboRow::builder()
            .title("Accent source")
            .model(&gtk::StringList::new(&ACCENTS.map(|(_, label)| label)))
            .selected(choice_index(
                &ACCENTS,
                settings
                    .accent_mode
                    .unwrap_or(DEFAULT_PROFILE.accent_mode.default),
            ))
            .build();
        let color = gtk::ColorDialogButton::new(Some(
            gtk::ColorDialog::builder().with_alpha(false).build(),
        ));
        color.set_valign(gtk::Align::Center);
        color.set_rgba(
            &settings
                .color
                .unwrap_or_else(|| adw::StyleManager::default().accent_color_rgba()),
        );
        let color_row = adw::ActionRow::builder().title("Accent color").build();
        color_row.add_suffix(&color);
        color_row.set_activatable_widget(Some(&color));

        let failure = gtk::Label::new(Some("Appearance changes could not be saved."));
        failure.set_wrap(true);
        failure.set_visible(false);
        group.add(&original);
        group.add(&theme);
        group.add(&compact);
        group.add(&accent);
        group.add(&color_row);
        group.add(&failure);

        let apply = {
            let original = original.downgrade();
            let theme = theme.downgrade();
            let compact = compact.downgrade();
            let accent = accent.downgrade();
            let color = color.downgrade();
            let failure = failure.downgrade();
            let appearance = self.clone();
            Rc::new(move || {
                let (Some(original), Some(theme), Some(compact), Some(accent), Some(color)) = (
                    original.upgrade(),
                    theme.upgrade(),
                    compact.upgrade(),
                    accent.upgrade(),
                    color.upgrade(),
                ) else {
                    return;
                };
                let mut settings = appearance.settings.borrow().clone();
                let profile_id = if original.is_active() {
                    ORIGINAL_ID
                } else {
                    CLASSIC_ID
                };
                profile_id.clone_into(&mut settings.profile_id);
                settings.color_mode = choice_at(&THEMES, theme.selected());
                settings.density = Some(if compact.is_active() {
                    Density::Compact
                } else {
                    Density::Normal
                });
                settings.accent_mode = choice_at(&ACCENTS, accent.selected());
                if settings.accent_mode == Some(AccentMode::Manual) {
                    settings.color = Some(color.rgba());
                }
                let profile = appearance.registry.resolve(&settings.profile_id);
                theme.set_sensitive(profile.color_mode.supported.len() > 1);
                compact.set_sensitive(profile.density.supported.len() > 1);
                accent.set_sensitive(profile.accent_mode.supported.len() > 1);
                color.set_sensitive(
                    profile.accent_mode.resolve(settings.accent_mode) == AccentMode::Manual,
                );
                appearance.apply(settings);
                if let Some(failure) = failure.upgrade() {
                    failure.set_visible(!appearance.settings.borrow().save(&appearance.path));
                }
            })
        };

        let profile = self.registry.resolve(&settings.profile_id);
        theme.set_sensitive(profile.color_mode.supported.len() > 1);
        compact.set_sensitive(profile.density.supported.len() > 1);
        accent.set_sensitive(profile.accent_mode.supported.len() > 1);
        color
            .set_sensitive(profile.accent_mode.resolve(settings.accent_mode) == AccentMode::Manual);
        original.connect_active_notify({
            let apply = apply.clone();
            move |_| apply()
        });
        theme.connect_selected_notify({
            let apply = apply.clone();
            move |_| apply()
        });
        compact.connect_active_notify({
            let apply = apply.clone();
            move |_| apply()
        });
        accent.connect_selected_notify({
            let apply = apply.clone();
            move |_| apply()
        });
        color.connect_rgba_notify(move |_| apply());
        group
    }
}

impl Drop for Appearance {
    fn drop(&mut self) {
        for provider in [&self.base_provider, &self.accent_provider]
            .into_iter()
            .chain(
                self.active_style
                    .get_mut()
                    .as_ref()
                    .and_then(|style| style.provider.as_ref()),
            )
        {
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

fn sample_cover(picture: &gtk::Picture) -> Option<gdk::RGBA> {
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
    use super::*;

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
        window.set_content(Some(&cover));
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
        let mut settings = Settings {
            color_mode: Some(ColorMode::Amoled),
            density: Some(Density::Compact),
            accent_mode: Some(AccentMode::Manual),
            color: Some(gdk::RGBA::new(0.2, 0.5, 0.8, 1.0)),
            ..Settings::load(&appearance.path)
        };
        appearance.apply(settings.clone());
        check_cover_size(128);
        assert_eq!(layout_changes.get(), 1);
        settings.color = Some(gdk::RGBA::new(0.5, 0.25, 0.125, 1.0));
        appearance.apply(settings.clone());
        assert_eq!(layout_changes.get(), 1);
        let navigation = adw::NavigationView::new();
        let (device_tx, _device_rx) = tokio::sync::mpsc::unbounded_channel();
        let controls = Controls::new();
        let mut commands = controls.subscribe();
        let player = NowPlayingBar::new(
            &window,
            &navigation,
            &appearance,
            controls,
            device_tx,
            Rc::new(|_| {}),
            Rc::new(|_| {}),
            Rc::new(|_| {}),
            0.5,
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
        assert_eq!(appearance.player_layout().vertical_inset, 6);
        super::super::now_playing_bar::check_player_layout(&player, true);

        settings.profile_id = ORIGINAL_ID.to_owned();
        appearance.apply(settings.clone());
        assert!(window.has_css_class("original-style"));
        assert!(!window.has_css_class("plasma-style"));
        assert!(!window.has_css_class(AMOLED_CLASS));
        assert!(!window.has_css_class(ACCENT_CLASS));
        assert!(!window.has_css_class(COMPACT_CLASS));
        check_cover_size(200);
        super::super::now_playing_bar::check_player_layout(&player, false);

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
        super::super::app_shell::resize_test::exercise(|appearance, id, density, color, accent| {
            appearance.apply(Settings {
                profile_id: id.to_owned(),
                density: Some(density),
                color_mode: Some(color),
                accent_mode: Some(accent),
                ..Settings::load(&appearance.path)
            });
        });
        let account = crate::account::check_account_widgets();
        assert!(account.is_ok(), "Account fixture failed: {account:?}");
    }
}
