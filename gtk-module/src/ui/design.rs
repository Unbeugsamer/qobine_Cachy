use std::borrow::Cow;

pub(super) const INTERFACE_VERSION: u16 = 1;
pub(super) const CLASSIC_ID: &str = "classic";
pub(super) const ORIGINAL_ID: &str = "original";
pub(super) const FROSTED_ID: &str = "frosted";
pub(super) const FUSION_ID: &str = "frosted-fusion";
pub(super) const COMPACT_CLASS: &str = "compact";
pub(super) const AMOLED_CLASS: &str = "amoled";

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub(super) enum SizePreset {
    #[default]
    Automatic,
    Small,
    Medium,
    Large,
}

impl SizePreset {
    pub(super) const VALUES: [(Self, &str, &str); 4] = [
        (Self::Automatic, "automatic", "Automatic"),
        (Self::Small, "small", "Small"),
        (Self::Medium, "medium", "Medium"),
        (Self::Large, "large", "Large"),
    ];

    pub(super) fn id(self) -> &'static str {
        Self::VALUES
            .into_iter()
            .find_map(|(preset, id, _)| (preset == self).then_some(id))
            .unwrap_or("automatic")
    }
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub(super) struct LibrarySizes {
    pub(super) album: SizePreset,
    pub(super) row: SizePreset,
    pub(super) track_cover: SizePreset,
}

impl LibrarySizes {
    pub(super) const fn entries(self) -> [(&'static str, SizePreset); 3] {
        [
            ("album-tile-size", self.album),
            ("track-row-size", self.row),
            ("track-cover-size", self.track_cover),
        ]
    }
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub(super) enum NavigationMode {
    #[default]
    Standard,
    Compact,
}

impl NavigationMode {
    pub(super) const VALUES: [(Self, &str, &str); 2] = [
        (Self::Standard, "standard", "Standard"),
        (Self::Compact, "compact", "Compact"),
    ];
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub(super) enum PlayerSize {
    #[default]
    Standard,
    Compact,
}

impl PlayerSize {
    pub(super) const VALUES: [(Self, &str, &str); 2] = [
        (Self::Standard, "standard", "Standard"),
        (Self::Compact, "compact", "Compact"),
    ];
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum ColorMode {
    System,
    Light,
    Dark,
    Amoled,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum AccentMode {
    System,
    Manual,
    Cover,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum Density {
    Normal,
    Compact,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum EffectStrength {
    Off,
    Subtle,
    Strong,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) enum Motion {
    Off,
    Reduced,
    #[default]
    Normal,
    Enhanced,
}

impl Motion {
    pub(super) const CHOICES: [(Self, &str, &str); 4] = [
        (Self::Off, "off", "Off"),
        (Self::Reduced, "reduced", "Reduced"),
        (Self::Normal, "normal", "Normal"),
        (Self::Enhanced, "enhanced", "Enhanced"),
    ];
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) enum MetadataScroll {
    Off,
    #[default]
    Once,
    Repeat,
}

impl MetadataScroll {
    pub(super) const CHOICES: [(Self, &str, &str); 3] = [
        (Self::Off, "off", "Off"),
        (Self::Once, "once", "Once"),
        (Self::Repeat, "repeat", "Repeat"),
    ];
}

pub(super) const GLASS_MIN: u8 = 20;
pub(super) const GLASS_MAX: u8 = 80;
pub(super) const GLASS_LOW: u8 = 35;
pub(super) const GLASS_HIGH: u8 = 70;

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub(super) enum IconSet {
    #[default]
    System,
    Frosted,
}

impl EffectStrength {
    pub(super) const IDS: [(Self, &'static str); 3] = [
        (Self::Off, "off"),
        (Self::Subtle, "subtle"),
        (Self::Strong, "strong"),
    ];
}

#[derive(Clone)]
pub(super) struct Options<T: Copy + 'static> {
    pub(super) supported: Cow<'static, [T]>,
    pub(super) default: T,
}

impl<T: Copy + PartialEq> Options<T> {
    pub(super) fn resolve(&self, requested: Option<T>) -> T {
        requested
            .filter(|choice| self.supported.contains(choice))
            .unwrap_or(self.default)
    }

    fn valid(&self) -> bool {
        self.supported.contains(&self.default)
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum TimelinePlacement {
    Inline,
    Below,
    WithTransport,
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub(super) enum NavigationLayout {
    #[default]
    Sidebar,
    Dock,
    AdaptiveDock,
}

impl NavigationLayout {
    pub(super) const fn is_dock(self) -> bool {
        matches!(self, Self::Dock | Self::AdaptiveDock)
    }
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub(super) enum CollectionLayout {
    #[default]
    Tiles,
    Gallery,
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub(super) enum HeaderLayout {
    #[default]
    Page,
    Editorial,
    Fusion,
}

impl HeaderLayout {
    pub(super) const fn is_editorial(self) -> bool {
        matches!(self, Self::Editorial | Self::Fusion)
    }
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub(super) struct WorkspaceLayout {
    pub(super) header: HeaderLayout,
    pub(super) navigation: NavigationLayout,
    pub(super) collection: CollectionLayout,
    pub(super) icons: IconSet,
    pub(super) shelves: ShelfLayout,
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub(super) enum ShelfLayout {
    #[default]
    Fixed,
    FillViewport,
}

const INTEGRATED_WORKSPACE: WorkspaceLayout = WorkspaceLayout {
    header: HeaderLayout::Page,
    navigation: NavigationLayout::Sidebar,
    collection: CollectionLayout::Tiles,
    icons: IconSet::System,
    shelves: ShelfLayout::Fixed,
};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum PlayerComposition {
    Integrated,
    Console,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub(super) struct PlayerLayout {
    pub(super) timeline: TimelinePlacement,
    pub(super) composition: PlayerComposition,
    pub(super) show_quality: bool,
    pub(super) emphasize_play: bool,
    pub(super) floating: bool,
    pub(super) icons: IconSet,
    pub(super) size: PlayerSize,
    pub(super) fullscreen_icon: Cow<'static, str>,
}

#[derive(Clone)]
pub(super) struct DesignProfile {
    pub(super) id: Cow<'static, str>,
    pub(super) name: Cow<'static, str>,
    pub(super) description: Cow<'static, str>,
    pub(super) author: Cow<'static, str>,
    pub(super) revision: u16,
    pub(super) interface_version: u16,
    pub(super) color_mode: Options<ColorMode>,
    pub(super) accent_mode: Options<AccentMode>,
    pub(super) density: Options<Density>,
    pub(super) navigation_default: NavigationMode,
    pub(super) effects: Options<EffectStrength>,
    pub(super) glass_controls: bool,
    pub(super) motion: Options<Motion>,
    pub(super) workspace: WorkspaceLayout,
    pub(super) player: PlayerLayout,
    pub(super) css_class: Cow<'static, str>,
    pub(super) material_class: Option<&'static str>,
    pub(super) stylesheet: Option<Cow<'static, str>>,
}

impl DesignProfile {
    fn valid(&self) -> bool {
        self.interface_version == INTERFACE_VERSION
            && self.revision > 0
            && valid_id(&self.id)
            && valid_id(&self.css_class)
            && self.material_class.is_none_or(valid_id)
            && [&self.name, &self.description, &self.author]
                .into_iter()
                .all(|text| !text.trim().is_empty())
            && self.color_mode.valid()
            && self.accent_mode.valid()
            && self.density.valid()
            && self.effects.valid()
            && self.motion.valid()
    }

    pub(super) fn player_layout(&self, requested: Option<PlayerSize>) -> PlayerLayout {
        PlayerLayout {
            size: requested.unwrap_or(self.player.size),
            ..self.player.clone()
        }
    }
}

const SYSTEM_COLOR: Options<ColorMode> = Options {
    supported: Cow::Borrowed(&[ColorMode::System]),
    default: ColorMode::System,
};
const SYSTEM_ACCENT: Options<AccentMode> = Options {
    supported: Cow::Borrowed(&[AccentMode::System]),
    default: AccentMode::System,
};
const NORMAL_DENSITY: Options<Density> = Options {
    supported: Cow::Borrowed(&[Density::Normal]),
    default: Density::Normal,
};
const NO_EFFECTS: Options<EffectStrength> = Options {
    supported: Cow::Borrowed(&[EffectStrength::Off]),
    default: EffectStrength::Off,
};
const ORIGINAL_PLAYER: PlayerLayout = PlayerLayout {
    timeline: TimelinePlacement::Inline,
    composition: PlayerComposition::Integrated,
    show_quality: false,
    emphasize_play: false,
    floating: false,
    icons: IconSet::System,
    size: PlayerSize::Standard,
    fullscreen_icon: Cow::Borrowed("view-fullscreen-symbolic"),
};
const NO_MOTION: Options<Motion> = Options {
    supported: Cow::Borrowed(&[Motion::Off]),
    default: Motion::Off,
};

const CUSTOM_COLOR: Options<ColorMode> = Options {
    supported: Cow::Borrowed(&[
        ColorMode::System,
        ColorMode::Light,
        ColorMode::Dark,
        ColorMode::Amoled,
    ]),
    ..SYSTEM_COLOR
};
const CUSTOM_ACCENT: Options<AccentMode> = Options {
    supported: Cow::Borrowed(&[AccentMode::System, AccentMode::Manual, AccentMode::Cover]),
    ..SYSTEM_ACCENT
};
const CUSTOM_DENSITY: Options<Density> = Options {
    supported: Cow::Borrowed(&[Density::Normal, Density::Compact]),
    ..NORMAL_DENSITY
};
pub(super) static ORIGINAL: DesignProfile = DesignProfile {
    id: Cow::Borrowed(ORIGINAL_ID),
    name: Cow::Borrowed("Original"),
    description: Cow::Borrowed("Native Qobine styling with system colors"),
    author: Cow::Borrowed("Qobine contributors"),
    revision: 1,
    interface_version: INTERFACE_VERSION,
    color_mode: SYSTEM_COLOR,
    accent_mode: SYSTEM_ACCENT,
    density: NORMAL_DENSITY,
    navigation_default: NavigationMode::Standard,
    effects: NO_EFFECTS,
    glass_controls: false,
    motion: NO_MOTION,
    workspace: INTEGRATED_WORKSPACE,
    player: ORIGINAL_PLAYER,
    css_class: Cow::Borrowed("original-style"),
    material_class: None,
    stylesheet: None,
};

pub(super) static DEFAULT_PROFILE: DesignProfile = DesignProfile {
    id: Cow::Borrowed(CLASSIC_ID),
    name: Cow::Borrowed("Classic"),
    description: Cow::Borrowed("Qobine Plasma styling with configurable colors and spacing"),
    author: Cow::Borrowed("Qobine Plasma contributors"),
    revision: 1,
    interface_version: INTERFACE_VERSION,
    color_mode: CUSTOM_COLOR,
    accent_mode: CUSTOM_ACCENT,
    density: CUSTOM_DENSITY,
    navigation_default: NavigationMode::Standard,
    effects: NO_EFFECTS,
    glass_controls: false,
    motion: NO_MOTION,
    workspace: INTEGRATED_WORKSPACE,
    player: PlayerLayout {
        timeline: TimelinePlacement::Below,
        show_quality: true,
        emphasize_play: true,
        ..ORIGINAL_PLAYER
    },
    css_class: Cow::Borrowed("plasma-style"),
    material_class: None,
    stylesheet: Some(Cow::Borrowed(include_str!("appearance/plasma.css"))),
};

const FROSTED: DesignProfile = DesignProfile {
    id: Cow::Borrowed(FROSTED_ID),
    name: Cow::Borrowed("Frosted"),
    description: Cow::Borrowed("Floating panels, open library and cover colours"),
    effects: Options {
        supported: Cow::Borrowed(&[
            EffectStrength::Off,
            EffectStrength::Subtle,
            EffectStrength::Strong,
        ]),
        default: EffectStrength::Subtle,
    },
    glass_controls: true,
    motion: Options {
        supported: Cow::Borrowed(&[
            Motion::Off,
            Motion::Reduced,
            Motion::Normal,
            Motion::Enhanced,
        ]),
        default: Motion::Normal,
    },
    workspace: WorkspaceLayout {
        header: HeaderLayout::Editorial,
        navigation: NavigationLayout::Dock,
        collection: CollectionLayout::Gallery,
        icons: IconSet::Frosted,
        shelves: ShelfLayout::Fixed,
    },
    player: PlayerLayout {
        timeline: TimelinePlacement::WithTransport,
        show_quality: true,
        emphasize_play: true,
        floating: true,
        icons: IconSet::Frosted,
        ..ORIGINAL_PLAYER
    },
    css_class: Cow::Borrowed("frosted-style"),
    material_class: Some("glass-family"),
    stylesheet: Some(Cow::Borrowed(concat!(
        include_str!("appearance/glass-tokens.css"),
        include_str!("appearance/glass-components.css")
    ))),
    // The rest of the options use the same preferences as Classic.
    author: Cow::Borrowed("Qobine Plasma contributors"),
    revision: 3,
    interface_version: INTERFACE_VERSION,
    color_mode: CUSTOM_COLOR,
    accent_mode: CUSTOM_ACCENT,
    density: CUSTOM_DENSITY,
    navigation_default: NavigationMode::Standard,
};

fn fusion_profile() -> DesignProfile {
    DesignProfile {
        id: Cow::Borrowed(FUSION_ID),
        name: Cow::Borrowed("Frosted Fusion"),
        description: Cow::Borrowed(
            "Editorial library and immersive cover stage with frosted glass",
        ),
        workspace: WorkspaceLayout {
            header: HeaderLayout::Fusion,
            navigation: NavigationLayout::AdaptiveDock,
            shelves: ShelfLayout::FillViewport,
            ..FROSTED.workspace
        },
        css_class: Cow::Borrowed("fusion-style"),
        player: PlayerLayout {
            composition: PlayerComposition::Console,
            ..FROSTED.player
        },
        stylesheet: Some(Cow::Borrowed(concat!(
            include_str!("appearance/glass-tokens.css"),
            include_str!("appearance/glass-components.css"),
            include_str!("appearance/fusion.css"),
            include_str!("appearance/fusion-surfaces.css")
        ))),
        revision: 4,
        ..FROSTED
    }
}

pub(super) struct DesignRegistry {
    profiles: Vec<DesignProfile>,
}

impl Default for DesignRegistry {
    fn default() -> Self {
        Self {
            profiles: vec![
                DEFAULT_PROFILE.clone(),
                ORIGINAL.clone(),
                FROSTED,
                fusion_profile(),
            ],
        }
    }
}

impl DesignRegistry {
    pub(super) fn selectable(&self) -> impl Iterator<Item = &DesignProfile> {
        self.profiles
            .iter()
            .filter(|profile| std::ptr::eq(self.resolve(&profile.id), *profile))
    }

    pub(super) fn resolve(&self, id: &str) -> &DesignProfile {
        let mut matches = self.profiles.iter().filter(|profile| profile.id == id);
        match (matches.next(), matches.next()) {
            (Some(profile), None) if profile.valid() => profile,
            _ => &DEFAULT_PROFILE,
        }
    }
}

fn valid_id(id: &str) -> bool {
    (1..=64).contains(&id.len())
        && id.starts_with(|character: char| character.is_ascii_lowercase())
        && id.ends_with(|character: char| character.is_ascii_alphanumeric())
        && id
            .bytes()
            .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-')
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn registered_profiles_resolve_exactly_and_define_valid_defaults() {
        let registry = DesignRegistry::default();
        for registered in &registry.profiles {
            assert!(registered.valid());
            assert!(std::ptr::eq(registry.resolve(&registered.id), registered));
        }
        assert_eq!(registry.resolve("unknown").id, CLASSIC_ID);
        assert_eq!(registry.resolve("").id, CLASSIC_ID);
        let frosted = registry.resolve(FROSTED_ID);
        assert_eq!(frosted.effects.resolve(None), EffectStrength::Subtle);
        assert_eq!(
            frosted.effects.resolve(Some(EffectStrength::Off)),
            EffectStrength::Off
        );
    }

    #[test]
    fn incompatible_ambiguous_or_invalid_profiles_use_the_builtin_default() {
        let extension = DesignProfile {
            id: Cow::Owned(String::from("test-profile")),
            css_class: Cow::Owned(String::from("test-style")),
            ..ORIGINAL.clone()
        };
        let id = extension.id.clone();
        let mut registry = DesignRegistry {
            profiles: vec![extension.clone()],
        };
        assert_eq!(registry.resolve(&id).id, id);
        let incompatible = DesignProfile {
            interface_version: 0,
            ..extension.clone()
        };
        let invalid_id = DesignProfile {
            id: Cow::from("../test-profile"),
            ..extension.clone()
        };
        let invalid_default = DesignProfile {
            density: Options {
                default: Density::Compact,
                ..NORMAL_DENSITY
            },
            ..extension.clone()
        };
        for invalid in [incompatible.clone(), invalid_id, invalid_default] {
            let id = invalid.id.clone();
            registry.profiles = vec![invalid];
            assert_eq!(registry.resolve(&id).id, CLASSIC_ID);
        }
        registry.profiles = vec![extension, incompatible];
        assert_eq!(registry.resolve(&id).id, CLASSIC_ID);
    }

    #[test]
    fn unsupported_choices_resolve_independently_to_profile_defaults() {
        let registry = DesignRegistry::default();
        let classic = registry.resolve(CLASSIC_ID);
        let original = registry.resolve(ORIGINAL_ID);
        assert_eq!(
            original.color_mode.resolve(Some(ColorMode::Amoled)),
            ColorMode::System
        );
        assert_eq!(
            original.accent_mode.resolve(Some(AccentMode::Cover)),
            AccentMode::System
        );
        assert_eq!(
            original.density.resolve(Some(Density::Compact)),
            Density::Normal
        );
        assert_eq!(
            classic.effects.resolve(Some(EffectStrength::Strong)),
            EffectStrength::Off
        );
        assert_eq!(
            classic.color_mode.resolve(Some(ColorMode::Amoled)),
            ColorMode::Amoled
        );
        assert_eq!(
            classic.accent_mode.resolve(Some(AccentMode::Cover)),
            AccentMode::Cover
        );
        let compact = classic.player_layout(Some(PlayerSize::Compact));
        assert_eq!(compact.timeline, TimelinePlacement::Below);
        assert_eq!(compact.size, PlayerSize::Compact);
        assert_eq!(classic.player_layout(None).size, PlayerSize::Standard);
        let custom = DesignProfile {
            player: PlayerLayout {
                size: PlayerSize::Compact,
                ..classic.player.clone()
            },
            ..classic.clone()
        };
        assert_eq!(custom.player_layout(None).size, PlayerSize::Compact);
        assert_eq!(
            custom.player_layout(Some(PlayerSize::Standard)).size,
            PlayerSize::Standard
        );
        assert_eq!(original.player.timeline, TimelinePlacement::Inline);
    }
}
