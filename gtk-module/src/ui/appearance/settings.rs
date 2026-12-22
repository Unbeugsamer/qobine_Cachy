use std::path::Path;

use gtk4::{gdk, glib};

use super::atmosphere::{
    DEFAULT_ROTATION_PERIOD, MAX_ROTATION_MINUTES, MIN_ROTATION_MINUTES, SECONDS_PER_MINUTE,
};
use crate::ui::design::{
    AccentMode, CLASSIC_ID, ColorMode, Density, EffectStrength, GLASS_HIGH, GLASS_LOW, GLASS_MAX,
    GLASS_MIN, LibrarySizes, MetadataScroll, Motion, NavigationMode, ORIGINAL_ID, PlayerSize,
    SizePreset,
};

const GROUP: &str = "Appearance";

pub(super) const ACCENTS: [(AccentMode, &str); 3] = [
    (AccentMode::System, "System"),
    (AccentMode::Manual, "Custom color"),
    (AccentMode::Cover, "Album cover"),
];
pub(super) const THEMES: [(ColorMode, &str); 4] = [
    (ColorMode::System, "System"),
    (ColorMode::Light, "Light"),
    (ColorMode::Dark, "Dark"),
    (ColorMode::Amoled, "AMOLED"),
];

#[derive(Clone, Debug, PartialEq)]
pub(super) struct Settings {
    pub(super) profile_id: String,
    pub(super) quit_on_close: bool,
    pub(super) color_mode: Option<ColorMode>,
    pub(super) density: Option<Density>,
    pub(super) accent_mode: Option<AccentMode>,
    pub(super) color: Option<gdk::RGBA>,
    pub(super) navigation: Option<NavigationMode>,
    pub(super) effects: Option<EffectStrength>,
    pub(super) glass_enabled: Option<bool>,
    pub(super) glass_intensity: Option<u8>,
    pub(super) background_angle: u16,
    pub(super) background_rotation: bool,
    pub(super) background_rotation_period: u16,
    pub(super) motion: Option<Motion>,
    pub(super) metadata_scroll: Option<MetadataScroll>,
    pub(super) player_size: Option<PlayerSize>,
    pub(super) library_sizes: LibrarySizes,
}

impl Settings {
    pub(super) fn glass(&self) -> (bool, u8) {
        (
            self.glass_enabled
                .unwrap_or(self.effects != Some(EffectStrength::Off)),
            self.glass_intensity.unwrap_or(match self.effects {
                Some(EffectStrength::Subtle) => GLASS_LOW,
                Some(EffectStrength::Off | EffectStrength::Strong) => GLASS_HIGH,
                None => 55,
            }),
        )
    }

    pub(super) fn load(path: &Path) -> Self {
        let file = glib::KeyFile::new();
        let _ = file.load_from_file(path, glib::KeyFileFlags::NONE);
        let profile_id = file.string(GROUP, "profile-id").map_or_else(
            |_| {
                if file.boolean(GROUP, "original").unwrap_or_default() {
                    ORIGINAL_ID.to_owned()
                } else {
                    CLASSIC_ID.to_owned()
                }
            },
            |id| id.to_string(),
        );
        let size = |key| {
            let saved = file.string(GROUP, key).unwrap_or_default();
            SizePreset::VALUES
                .into_iter()
                .find_map(|(preset, id, _)| (saved.as_str() == id).then_some(preset))
                .unwrap_or_default()
        };
        Self {
            profile_id,
            quit_on_close: file.boolean("General", "quit-on-close").unwrap_or(false),
            color_mode: read_choice(&file, "theme", &THEMES),
            density: file.boolean(GROUP, "compact").ok().map(|compact| {
                if compact {
                    Density::Compact
                } else {
                    Density::Normal
                }
            }),
            accent_mode: read_choice(&file, "accent-mode", &ACCENTS),
            color: file
                .string(GROUP, "accent")
                .ok()
                .and_then(|color| gdk::RGBA::parse(color).ok()),
            navigation: file.string(GROUP, "navigation").ok().map(|saved| {
                NavigationMode::VALUES
                    .into_iter()
                    .find_map(|(mode, id, _)| (saved.as_str() == id).then_some(mode))
                    .unwrap_or_default()
            }),
            player_size: file.string(GROUP, "player-size").ok().map(|saved| {
                PlayerSize::VALUES
                    .into_iter()
                    .find_map(|(size, id, _)| (saved.as_str() == id).then_some(size))
                    .unwrap_or_default()
            }),
            effects: file.string(GROUP, "effects").ok().and_then(|saved| {
                EffectStrength::IDS
                    .into_iter()
                    .find_map(|(effect, id)| (saved.as_str() == id).then_some(effect))
            }),
            glass_enabled: file.boolean(GROUP, "glass-enabled").ok(),
            glass_intensity: file
                .integer(GROUP, "glass-intensity")
                .ok()
                .and_then(|value| u8::try_from(value).ok())
                .filter(|value| (GLASS_MIN..=GLASS_MAX).contains(value)),
            background_angle: file
                .integer(GROUP, "background-angle")
                .ok()
                .and_then(|value| u16::try_from(value).ok())
                .filter(|value| *value <= 360)
                .unwrap_or(super::atmosphere::DEFAULT_ANGLE),
            background_rotation: file.boolean(GROUP, "background-rotation").unwrap_or(false),
            background_rotation_period: file
                .integer(GROUP, "background-rotation-period")
                .ok()
                .and_then(|value| u16::try_from(value).ok())
                .filter(|value| {
                    value.is_multiple_of(SECONDS_PER_MINUTE)
                        && (MIN_ROTATION_MINUTES..=MAX_ROTATION_MINUTES)
                            .contains(&(value / SECONDS_PER_MINUTE))
                })
                .unwrap_or(DEFAULT_ROTATION_PERIOD),
            motion: file.string(GROUP, "motion").ok().and_then(|saved| {
                Motion::CHOICES
                    .into_iter()
                    .find_map(|(motion, id, _)| (saved.as_str() == id).then_some(motion))
            }),
            metadata_scroll: file
                .string(GROUP, "metadata-scroll")
                .ok()
                .and_then(|saved| {
                    MetadataScroll::CHOICES
                        .into_iter()
                        .find_map(|(mode, id, _)| (saved.as_str() == id).then_some(mode))
                }),
            library_sizes: LibrarySizes {
                album: size("album-tile-size"),
                row: size("track-row-size"),
                track_cover: size("track-cover-size"),
            },
        }
    }

    pub(super) fn save(&self, path: &Path) -> bool {
        let file = glib::KeyFile::new();
        file.set_string(GROUP, "profile-id", &self.profile_id);
        if self.quit_on_close {
            file.set_boolean("General", "quit-on-close", true);
        }
        file.set_boolean(GROUP, "original", self.profile_id == ORIGINAL_ID);
        if let Some(theme) = self.color_mode {
            file.set_integer(GROUP, "theme", choice_index(&THEMES, theme).cast_signed());
        }
        if let Some(density) = self.density {
            file.set_boolean(GROUP, "compact", density == Density::Compact);
        }
        if let Some(accent) = self.accent_mode {
            file.set_integer(
                GROUP,
                "accent-mode",
                choice_index(&ACCENTS, accent).cast_signed(),
            );
        }
        if let Some(color) = &self.color {
            file.set_string(GROUP, "accent", &color.to_string());
        }
        if let Some(mode) = self.navigation
            && let Some((_, id, _)) = NavigationMode::VALUES
                .into_iter()
                .find(|(known, _, _)| *known == mode)
        {
            file.set_string(GROUP, "navigation", id);
        }
        if let Some(size) = self.player_size
            && let Some((_, id, _)) = PlayerSize::VALUES
                .into_iter()
                .find(|(known, _, _)| *known == size)
        {
            file.set_string(GROUP, "player-size", id);
        }
        if let Some(effect) = self.effects
            && let Some((_, id)) = EffectStrength::IDS
                .into_iter()
                .find(|(known, _)| *known == effect)
        {
            file.set_string(GROUP, "effects", id);
        }
        if let Some(enabled) = self.glass_enabled {
            file.set_boolean(GROUP, "glass-enabled", enabled);
        }
        if let Some(intensity) = self.glass_intensity {
            file.set_integer(GROUP, "glass-intensity", i32::from(intensity));
        }
        file.set_integer(GROUP, "background-angle", i32::from(self.background_angle));
        file.set_boolean(GROUP, "background-rotation", self.background_rotation);
        file.set_integer(
            GROUP,
            "background-rotation-period",
            i32::from(self.background_rotation_period),
        );
        if let Some(selected) = self.metadata_scroll
            && let Some((_, id, _)) = MetadataScroll::CHOICES
                .into_iter()
                .find(|(mode, _, _)| *mode == selected)
        {
            file.set_string(GROUP, "metadata-scroll", id);
        }
        if let Some(selected) = self.motion
            && let Some((_, id, _)) = Motion::CHOICES
                .iter()
                .find(|(motion, _, _)| *motion == selected)
        {
            file.set_string(GROUP, "motion", id);
        }
        for (key, preset) in self.library_sizes.entries() {
            if preset != SizePreset::Automatic {
                file.set_string(GROUP, key, preset.id());
            }
        }
        if path
            .parent()
            .is_none_or(|parent| std::fs::create_dir_all(parent).is_err())
            || glib::file_set_contents_full(
                path,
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
}

pub(super) fn choice_at<T: Copy>(choices: &[(T, &str)], index: u32) -> Option<T> {
    choices
        .get(usize::try_from(index).ok()?)
        .map(|(value, _)| *value)
}

fn read_choice<T: Copy>(file: &glib::KeyFile, key: &str, choices: &[(T, &str)]) -> Option<T> {
    choice_at(choices, u32::try_from(file.integer(GROUP, key).ok()?).ok()?)
}

pub(super) fn choice_index<T: Copy + PartialEq>(choices: &[(T, &str)], value: T) -> u32 {
    choices
        .iter()
        .position(|(choice, _)| *choice == value)
        .and_then(|index| u32::try_from(index).ok())
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{PROFILE_NAME, ui::design::DEFAULT_PROFILE};

    #[test]
    fn background_angle_round_trips_and_rejects_out_of_range_values() {
        let root = tempfile::tempdir().unwrap();
        let path = root.path().join("appearance.ini");
        let mut settings = Settings::load(&path);
        assert_eq!(
            settings.background_angle,
            super::super::atmosphere::DEFAULT_ANGLE
        );
        settings.background_angle = 360;
        assert!(settings.save(&path));
        assert_eq!(Settings::load(&path).background_angle, 360);
        std::fs::write(&path, "[Appearance]\nbackground-angle=361\n").unwrap();
        assert_eq!(
            Settings::load(&path).background_angle,
            super::super::atmosphere::DEFAULT_ANGLE
        );
    }

    #[test]
    fn glass_preserves_legacy_choices_and_new_motion_is_independent() {
        let root = tempfile::tempdir().unwrap();
        let path = root.path().join("appearance.ini");
        for (legacy, expected) in [
            ("off", (false, GLASS_HIGH)),
            ("subtle", (true, GLASS_LOW)),
            ("strong", (true, GLASS_HIGH)),
        ] {
            std::fs::write(
                &path,
                format!("[Appearance]\nprofile-id=frosted\neffects={legacy}\n"),
            )
            .unwrap();
            let mut settings = Settings::load(&path);
            assert_eq!(settings.glass(), expected);
            assert_eq!(settings.motion, None);
            settings.glass_enabled = Some(false);
            settings.glass_intensity = Some(GLASS_MIN);
            settings.motion = Some(Motion::Enhanced);
            settings.metadata_scroll = Some(MetadataScroll::Repeat);
            assert!(settings.save(&path));
            let stored = Settings::load(&path);
            assert_eq!(stored.glass(), (false, GLASS_MIN));
            assert_eq!(stored.motion, Some(Motion::Enhanced));
            assert_eq!(stored.metadata_scroll, Some(MetadataScroll::Repeat));
        }
        std::fs::write(&path, "[Appearance]\neffects=strong\nglass-enabled=invalid\nglass-intensity=81\nmotion=unknown\n").unwrap();
        let stored = Settings::load(&path);
        assert_eq!(stored.glass(), (true, GLASS_HIGH));
        assert_eq!(stored.motion, None);
    }

    #[test]
    fn fresh_protected_profile_uses_design_defaults_without_writing() {
        let root = tempfile::tempdir().unwrap();
        let path = root.path().join(PROFILE_NAME).join("appearance.ini");
        let settings = Settings::load(&path);
        let profile = &DEFAULT_PROFILE;
        assert_eq!(settings.profile_id, profile.id);
        for (matches, label) in [
            (
                profile.color_mode.resolve(settings.color_mode) == ColorMode::System,
                "color",
            ),
            (
                profile.accent_mode.resolve(settings.accent_mode) == AccentMode::System,
                "accent",
            ),
            (
                profile.density.resolve(settings.density) == Density::Normal,
                "density",
            ),
            (
                profile.effects.resolve(settings.effects) == EffectStrength::Off,
                "effects",
            ),
            (settings.color.is_none(), "manual accent"),
            (
                profile.player_layout(settings.player_size).size == PlayerSize::Standard,
                "player size",
            ),
        ] {
            assert!(matches, "{label}");
        }
        assert!(!path.exists());
    }

    #[test]
    fn legacy_protected_settings_round_trip_with_independent_choices() {
        let root = tempfile::tempdir().unwrap();
        let dir = root.path().join(PROFILE_NAME);
        std::fs::create_dir(&dir).unwrap();
        let path = dir.join("appearance.ini");
        let before = "[Appearance]\noriginal=true\ntheme=3\ncompact=true\naccent-mode=2\naccent=rgb(16,32,64)\n";
        std::fs::write(&path, before).unwrap();

        let mut settings = Settings::load(&path);
        assert_eq!(settings.profile_id, ORIGINAL_ID);
        assert_eq!(settings.color_mode, Some(ColorMode::Amoled));
        assert_eq!(settings.density, Some(Density::Compact));
        assert_eq!(settings.accent_mode, Some(AccentMode::Cover));
        assert_eq!(
            settings.color,
            Some(gdk::RGBA::parse("rgb(16,32,64)").unwrap())
        );
        assert_eq!(settings.effects, None);
        assert_eq!(settings.navigation, None);
        assert_eq!(settings.player_size, None);
        assert_eq!(settings.library_sizes, LibrarySizes::default());
        assert_eq!(std::fs::read_to_string(&path).unwrap(), before);

        settings.profile_id = CLASSIC_ID.to_owned();
        settings.effects = Some(EffectStrength::Strong);
        settings.player_size = Some(PlayerSize::Compact);
        assert!(settings.save(&path));
        assert_eq!(Settings::load(&path), settings);
        let file = glib::KeyFile::new();
        file.load_from_file(&path, glib::KeyFileFlags::NONE)
            .unwrap();
        assert_eq!(file.boolean(GROUP, "original"), Ok(false));
        assert_eq!(file.integer(GROUP, "theme"), Ok(3));
        assert_eq!(file.boolean(GROUP, "compact"), Ok(true));
        assert_eq!(file.integer(GROUP, "accent-mode"), Ok(2));
    }

    #[test]
    fn rotation_duration_reads_old_periods_and_rejects_invalid_values() {
        let root = tempfile::tempdir().unwrap();
        let path = root.path().join("appearance.ini");
        for (seconds, expected) in [
            (60, 60),
            (120, 120),
            (300, 300),
            (600, 600),
            (900, 900),
            (0, 600),
            (61, 600),
            (960, 600),
        ] {
            std::fs::write(
                &path,
                format!("[Appearance]\nbackground-rotation-period={seconds}\n"),
            )
            .unwrap();
            assert_eq!(Settings::load(&path).background_rotation_period, expected);
        }
    }

    #[test]
    fn saved_profile_id_takes_priority_and_malformed_choices_use_defaults() {
        let root = tempfile::tempdir().unwrap();
        let path = root.path().join("appearance.ini");
        std::fs::write(
            &path,
            "[Appearance]\nprofile-id=unregistered\noriginal=true\ntheme=-1\ncompact=maybe\naccent-mode=2147483647\naccent=invalid\neffects=unknown\nnavigation=unsupported\nplayer-size=outsize\nalbum-tile-size=9000\ntrack-row-size=large\ntrack-cover-size=bad\n",
        )
        .unwrap();
        let settings = Settings::load(&path);
        assert_eq!(settings.profile_id, "unregistered");
        assert_eq!(
            crate::ui::design::DesignRegistry::default()
                .resolve(&settings.profile_id)
                .id,
            CLASSIC_ID
        );
        assert_eq!(settings.color_mode, None);
        assert_eq!(settings.density, None);
        assert_eq!(settings.accent_mode, None);
        assert_eq!(settings.color, None);
        assert_eq!(settings.effects, None);
        assert_eq!(settings.navigation, Some(NavigationMode::Standard));
        assert_eq!(settings.player_size, Some(PlayerSize::Standard));
        assert_eq!(settings.library_sizes.album, SizePreset::Automatic);
        assert_eq!(settings.library_sizes.row, SizePreset::Large);
        assert_eq!(settings.library_sizes.track_cover, SizePreset::Automatic);
    }
}
