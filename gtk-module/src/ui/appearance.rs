use std::{
    cell::{OnceCell, RefCell},
    path::PathBuf,
    rc::Rc,
};

use gtk4::{self as gtk, gdk, glib};
use libadwaita::{self as adw, prelude::*};

const GROUP: &str = "Appearance";

#[derive(Clone, Default)]
struct Settings {
    theme: u32,
    compact: bool,
    original: bool,
    accent_mode: u32,
    color: Option<gdk::RGBA>,
}

const ACCENTS: [&str; 3] = ["System", "Custom color", "Album cover"];

const THEMES: [&str; 4] = ["System", "Light", "Dark", "AMOLED"];

pub struct Appearance {
    window: glib::WeakRef<adw::ApplicationWindow>,
    provider: gtk::CssProvider,
    display: gdk::Display,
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
        let file = glib::KeyFile::new();
        let _ = file.load_from_file(&path, glib::KeyFileFlags::NONE);
        let settings = Settings {
            theme: read_choice(&file, "theme", THEMES.len()),
            compact: file.boolean(GROUP, "compact").unwrap_or_default(),
            original: file.boolean(GROUP, "original").unwrap_or_default(),
            accent_mode: read_choice(&file, "accent-mode", ACCENTS.len()),
            color: file
                .string(GROUP, "accent")
                .ok()
                .and_then(|color| gdk::RGBA::parse(color).ok()),
        };
        let appearance = Rc::new(Self {
            window: window.downgrade(),
            provider: gtk::CssProvider::new(),
            display: gtk::prelude::WidgetExt::display(window),
            path,
            settings: RefCell::new(settings.clone()),
            cover: glib::WeakRef::new(),
            cover_color: RefCell::default(),
        });
        gtk::style_context_add_provider_for_display(
            &appearance.display,
            &appearance.provider,
            gtk::STYLE_PROVIDER_PRIORITY_APPLICATION,
        );
        appearance.apply(&settings);
        appearance
    }

    pub fn watch_cover(self: &Rc<Self>, picture: &gtk::Picture) {
        self.cover.set(Some(picture));
        let appearance = Rc::downgrade(self);
        picture.connect_paintable_notify(move |_| {
            if let Some(appearance) = appearance.upgrade() {
                appearance.cover_color.borrow_mut().take();
                let settings = appearance.settings.borrow();
                if !settings.original && settings.accent_mode == 2 {
                    appearance.apply_colors(&settings);
                }
            }
        });
    }

    fn apply(&self, settings: &Settings) {
        let Some(window) = self.window.upgrade() else {
            return;
        };
        let scheme = match (settings.original, settings.theme) {
            (false, 1) => adw::ColorScheme::ForceLight,
            (false, 2 | 3) => adw::ColorScheme::ForceDark,
            _ => adw::ColorScheme::Default,
        };
        adw::StyleManager::for_display(&self.display).set_color_scheme(scheme);
        for (class, enabled) in [
            ("plasma-style", !settings.original),
            ("compact", !settings.original && settings.compact),
            ("amoled", !settings.original && settings.theme == 3),
        ] {
            if enabled {
                window.add_css_class(class);
            } else {
                window.remove_css_class(class);
            }
        }

        self.apply_colors(settings);
    }

    fn apply_colors(&self, settings: &Settings) {
        let color = match (settings.original, settings.accent_mode) {
            (false, 1) => settings.color.clone(),
            (false, 2) => self
                .cover_color
                .borrow()
                .get_or_init(|| {
                    self.cover
                        .upgrade()
                        .and_then(|picture| sample_cover(&picture))
                })
                .clone()
                .or_else(|| settings.color.clone()),
            _ => None,
        };
        let mut sheet = include_str!("appearance.css").to_owned();
        if let Some(mut color) = color {
            color.set_alpha(1.0);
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
            use std::fmt::Write as _;
            let _ = write!(
                sheet,
                "\n.plasma-style {{ --accent-bg-color: {color}; --accent-fg-color: {foreground}; }}\n"
            );
        }
        self.provider.load_from_string(&sheet);
    }

    fn save(&self, settings: &Settings) -> bool {
        let file = glib::KeyFile::new();
        file.set_integer(
            GROUP,
            "theme",
            i32::try_from(settings.theme).unwrap_or_default(),
        );
        file.set_boolean(GROUP, "compact", settings.compact);
        file.set_boolean(GROUP, "original", settings.original);
        file.set_integer(
            GROUP,
            "accent-mode",
            i32::try_from(settings.accent_mode).unwrap_or_default(),
        );
        if let Some(color) = &settings.color {
            file.set_string(GROUP, "accent", &color.to_string());
        }
        let Some(parent) = self.path.parent() else {
            return false;
        };
        if std::fs::create_dir_all(parent).is_err()
            || glib::file_set_contents_full(
                &self.path,
                file.to_data().as_bytes(),
                glib::FileSetContentsFlags::CONSISTENT,
                0o600,
            )
            .is_err()
        {
            tracing::warn!("Could not save appearance preferences");
            return false;
        }
        true
    }

    pub fn preferences(self: &Rc<Self>) -> adw::PreferencesGroup {
        let settings = self.settings.borrow().clone();
        let group = adw::PreferencesGroup::builder().title("Appearance").build();
        let original = adw::SwitchRow::builder()
            .title("Original appearance")
            .subtitle("Use upstream styling and follow the system theme")
            .active(settings.original)
            .build();
        let theme = adw::ComboRow::builder()
            .title("Theme")
            .model(&gtk::StringList::new(&THEMES))
            .selected(settings.theme)
            .build();
        let compact = adw::SwitchRow::builder()
            .title("Compact spacing")
            .active(settings.compact)
            .build();
        let accent = adw::ComboRow::builder()
            .title("Accent source")
            .model(&gtk::StringList::new(&ACCENTS))
            .selected(settings.accent_mode)
            .build();
        let color = gtk::ColorDialogButton::new(Some(
            gtk::ColorDialog::builder().with_alpha(false).build(),
        ));
        color.set_valign(gtk::Align::Center);
        color.set_rgba(
            &settings
                .color
                .clone()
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
                let settings = Settings {
                    theme: theme.selected(),
                    compact: compact.is_active(),
                    original: original.is_active(),
                    accent_mode: accent.selected(),
                    color: if accent.selected() == 1 {
                        Some(color.rgba())
                    } else {
                        appearance.settings.borrow().color.clone()
                    },
                };
                theme.set_sensitive(!settings.original);
                compact.set_sensitive(!settings.original);
                accent.set_sensitive(!settings.original);
                color.set_sensitive(!settings.original && settings.accent_mode == 1);
                appearance.settings.replace(settings.clone());
                appearance.apply(&settings);
                if let Some(failure) = failure.upgrade() {
                    failure.set_visible(!appearance.save(&settings));
                }
            })
        };

        theme.set_sensitive(!settings.original);
        compact.set_sensitive(!settings.original);
        accent.set_sensitive(!settings.original);
        color.set_sensitive(!settings.original && settings.accent_mode == 1);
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
        gtk::style_context_remove_provider_for_display(&self.display, &self.provider);
    }
}

fn read_choice(file: &glib::KeyFile, key: &str, count: usize) -> u32 {
    file.integer(GROUP, key)
        .ok()
        .and_then(|value| u32::try_from(value).ok())
        .filter(|value| usize::try_from(*value).is_ok_and(|value| value < count))
        .unwrap_or_default()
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
        .flat_map(|row| row.chunks_exact(4).take(width).step_by(width.div_ceil(8)))
        .filter_map(|pixel| {
            let &[r, g, b, alpha] = pixel else {
                return None;
            };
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
    use super::{GROUP, read_choice};
    use gtk4::glib;

    #[test]
    fn appearance_choice_uses_system_for_invalid_saved_values() {
        let file = glib::KeyFile::new();
        assert_eq!(read_choice(&file, "theme", 4), 0);
        for invalid in [-1, 4, i32::MAX] {
            file.set_integer(GROUP, "theme", invalid);
            assert_eq!(read_choice(&file, "theme", 4), 0);
        }
        file.set_integer(GROUP, "theme", 3);
        assert_eq!(read_choice(&file, "theme", 4), 3);
    }

    #[test]
    #[ignore = "requires a graphical display"]
    fn theme_and_original_profile_resolve_without_css_errors() {
        use super::{Appearance, Settings, sample_cover};
        use crate::ui::now_playing_bar::NowPlayingBar;
        use controls_module::{controls::Controls, models::Track, tracklist::Tracklist};
        use gtk4::{self as gtk, gdk};
        use libadwaita::{self as adw, prelude::*};
        use std::{cell::RefCell, rc::Rc};

        assert!(adw::init().is_ok());
        let window = adw::ApplicationWindow::builder().build();
        let appearance = Appearance::install(&window);
        let errors = Rc::new(RefCell::new(Vec::new()));
        appearance.provider.connect_parsing_error({
            let errors = errors.clone();
            move |_, _, error| errors.borrow_mut().push(error.to_string())
        });
        let mut settings = Settings {
            theme: 3,
            compact: true,
            accent_mode: 1,
            color: Some(gdk::RGBA::new(0.2, 0.5, 0.8, 1.0)),
            ..Settings::default()
        };
        appearance.apply(&settings);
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

        settings.original = true;
        appearance.apply(&settings);
        assert!(!window.has_css_class("plasma-style"));
        assert!(!window.has_css_class("amoled"));
        player.update(&Tracklist::default());
        assert!(!player.revealer.reveals_child());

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

        use gtk::gio;
        let (file, _) = gio::File::new_tmp(None::<&std::path::Path>)
            .unwrap_or_else(|err| panic!("Could not create artwork fixture: {err}"));
        let path = file.path().unwrap_or_default();
        let picture = gtk::Picture::new();

        let request = gio::Cancellable::new();
        crate::ui::load_picture(&file.uri(), &picture, &request);
        wait_until(|| request.is_cancelled());
        assert!(picture.paintable().is_none());

        assert!(std::fs::write(path, texture.save_to_png_bytes()).is_ok());
        let retry = gio::Cancellable::new();
        crate::ui::load_picture(&file.uri(), &picture, &retry);
        wait_until(|| picture.paintable().is_some());

        let pending = gio::Cancellable::new();
        let disposable = gtk::Picture::new();
        crate::ui::load_picture(&file.uri(), &disposable, &pending);
        drop(disposable);
        assert!(pending.is_cancelled());
        assert!(file.delete(gio::Cancellable::NONE).is_ok());
    }

    fn wait_until(ready: impl Fn() -> bool) {
        glib::MainContext::default().block_on(async {
            for _ in 0..100 {
                if ready() {
                    return;
                }
                glib::timeout_future(std::time::Duration::from_millis(20)).await;
            }
            panic!("GTK artwork request did not finish");
        });
    }
}
