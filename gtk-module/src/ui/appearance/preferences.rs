use super::{Appearance, DesignProfile, Settings};
use super::{
    atmosphere::{MAX_ROTATION_MINUTES, MIN_ROTATION_MINUTES, SECONDS_PER_MINUTE},
    settings::{ACCENTS, THEMES},
};
use crate::ui::design::{
    AccentMode, Density, EffectStrength, GLASS_MAX, GLASS_MIN, LibrarySizes, MetadataScroll,
    Motion, NavigationMode, Options, PlayerSize, SizePreset,
};

use gtk4::{self as gtk, glib};
use libadwaita::{self as adw, prelude::*};
use std::{cell::Cell, rc::Rc};

const DENSITIES: [(Density, &str); 2] =
    [(Density::Normal, "Normal"), (Density::Compact, "Compact")];
const EFFECTS: [(EffectStrength, &str); 3] = [
    (EffectStrength::Off, "Off"),
    (EffectStrength::Subtle, "Subtle"),
    (EffectStrength::Strong, "Strong"),
];
type SizeField = fn(&mut LibrarySizes) -> &mut SizePreset;

#[derive(Clone, Copy)]
enum Edit {
    Profile,
    Navigation,
    Theme,
    Accent,
    Density,
    PlayerSize,
    Effects,
    Glass,
    Intensity,
    BackgroundAngle,
    BackgroundRotation,
    RotationPeriod,
    Motion,
    MetadataScroll,
    Color,
}

fn refresh_rotation(
    active: &DesignProfile,
    settings: &Settings,
    rotation: &adw::SwitchRow,
    period_row: &adw::ActionRow,
    period: &gtk::Scale,
) {
    rotation.set_visible(active.glass_controls);
    rotation.set_sensitive(settings.glass().0);
    rotation.set_active(settings.background_rotation);
    period_row.set_visible(active.glass_controls);
    period_row.set_sensitive(settings.glass().0 && settings.background_rotation);
    period.set_value(f64::from(
        settings.background_rotation_period / SECONDS_PER_MINUTE,
    ));
}

fn refresh_glass(
    active: &DesignProfile,
    settings: &Settings,
    glass: &adw::SwitchRow,
    intensity: &adw::ActionRow,
    slider: &gtk::Scale,
) {
    let (enabled, value) = settings.glass();
    glass.set_visible(active.glass_controls);
    glass.set_active(enabled);
    intensity.set_visible(active.glass_controls);
    intensity.set_sensitive(enabled);
    slider.set_value(f64::from(value));
}

fn show_options<T: Copy + PartialEq>(
    row: &adw::ComboRow,
    options: &Options<T>,
    requested: Option<T>,
    labels: &[(T, &str)],
) {
    row.set_visible(options.supported.len() > 1);
    let entries: Vec<_> = options
        .supported
        .iter()
        .map(|option| {
            labels
                .iter()
                .find(|(value, _)| value == option)
                .map_or("", |(_, label)| *label)
        })
        .collect();
    row.set_model(Some(&gtk::StringList::new(&entries)));
    row.set_selected(index_of(&options.supported, &options.resolve(requested)));
}

fn index_of<T: PartialEq>(items: &[T], value: &T) -> u32 {
    items
        .iter()
        .position(|item| item == value)
        .and_then(|index| u32::try_from(index).ok())
        .unwrap_or(gtk::INVALID_LIST_POSITION)
}

fn selected<'a, T>(items: &'a [T], row: &adw::ComboRow) -> Option<&'a T> {
    items.get(usize::try_from(row.selected()).ok()?)
}

impl Appearance {
    pub fn preferences(self: &Rc<Self>) -> [adw::PreferencesPage; 2] {
        let page = adw::PreferencesPage::builder()
            .name("appearance")
            .title("Appearance")
            .icon_name("preferences-desktop-appearance-symbolic")
            .css_classes(["appearance-preferences"])
            .build();
        let layout_page = adw::PreferencesPage::builder()
            .name("layout")
            .title("Layout")
            .icon_name("view-grid-symbolic")
            .css_classes(["appearance-preferences"])
            .build();
        let group = |page: &adw::PreferencesPage, title: &str| {
            let group = adw::PreferencesGroup::builder().title(title).build();
            page.add(&group);
            group
        };
        let design = group(&page, "Design");
        let colors = group(&page, "Colors");
        let materials = group(&page, "Glass and motion");
        let layout = group(&layout_page, "Navigation and player");
        let library = group(&layout_page, "Library");
        let profile = adw::ComboRow::builder()
            .title("Design profile")
            .use_markup(false)
            .build();
        let nav = adw::ComboRow::builder().title("Navigation").build();
        let theme = adw::ComboRow::builder().title("Theme").build();
        let accent = adw::ComboRow::builder().title("Accent source").build();
        let density = adw::ComboRow::builder().title("Library spacing").build();
        let player_size = adw::ComboRow::builder()
            .title("Player size")
            .subtitle("Cover size and spacing in the player bar")
            .model(&gtk::StringList::new(
                &PlayerSize::VALUES.map(|(_, _, label)| label),
            ))
            .build();
        let effects = adw::ComboRow::builder().title("Effect strength").build();
        let glass = adw::SwitchRow::builder()
            .title("Glass effects")
            .subtitle("Let scrolling artwork show through the floating controls")
            .build();
        let intensity = adw::ActionRow::builder().title("Glass intensity").build();
        let slider = gtk::Scale::with_range(
            gtk::Orientation::Horizontal,
            f64::from(GLASS_MIN),
            f64::from(GLASS_MAX),
            5.0,
        );
        slider.set_width_request(122);
        slider.set_valign(gtk::Align::Center);
        slider.set_draw_value(true);
        slider.set_digits(0);
        slider.set_round_digits(0);
        slider.update_property(&[gtk::accessible::Property::Label("Glass intensity")]);
        intensity.add_suffix(&slider);
        let angle_row = adw::ActionRow::builder()
            .title("Background color angle")
            .build();
        let angle = gtk::Scale::with_range(gtk::Orientation::Horizontal, 0.0, 360.0, 1.0);
        angle.set_width_request(122);
        angle.set_valign(gtk::Align::Center);
        angle.set_draw_value(true);
        angle.set_digits(0);
        angle.set_format_value_func(|_, value| format!("{value:.0}°"));
        angle.update_property(&[gtk::accessible::Property::Label("Background color angle")]);
        let reset_angle = gtk::Button::builder()
            .icon_name("edit-undo-symbolic")
            .tooltip_text("Reset background angle")
            .valign(gtk::Align::Center)
            .css_classes(["flat"])
            .build();
        reset_angle.update_property(&[gtk::accessible::Property::Label("Reset background angle")]);
        reset_angle.connect_clicked(glib::clone!(
            #[weak]
            angle,
            move |_| {
                angle.set_value(f64::from(super::atmosphere::DEFAULT_ANGLE));
            }
        ));
        angle_row.add_suffix(&angle);
        angle_row.add_suffix(&reset_angle);
        let rotation = adw::SwitchRow::builder()
            .title("Rotate background colors")
            .subtitle("Starts at the selected angle and follows the animation settings")
            .build();
        let period_row = adw::ActionRow::builder().title("Time per rotation").build();
        let period = gtk::Scale::with_range(
            gtk::Orientation::Horizontal,
            f64::from(MIN_ROTATION_MINUTES),
            f64::from(MAX_ROTATION_MINUTES),
            1.0,
        );
        period.set_width_request(122);
        period.set_valign(gtk::Align::Center);
        period.set_draw_value(true);
        period.set_digits(0);
        period.set_round_digits(0);
        period.set_format_value_func(|_, value| format!("{value:.0} min"));
        period.update_property(&[gtk::accessible::Property::Label("Minutes per rotation")]);
        period_row.add_suffix(&period);
        let motion = adw::ComboRow::builder()
            .title("Animation strength")
            .subtitle("Follows the system animation setting")
            .build();
        let metadata_scroll = adw::ComboRow::builder()
            .title("Scroll long metadata")
            .subtitle("For the player bar when system motion is enabled")
            .model(&gtk::StringList::new(
                &MetadataScroll::CHOICES.map(|(_, _, label)| label),
            ))
            .build();
        let color_row = adw::ActionRow::builder().title("Accent color").build();
        let color = gtk::ColorDialogButton::new(Some(
            gtk::ColorDialog::builder().with_alpha(false).build(),
        ));
        color.set_valign(gtk::Align::Center);
        color.set_rgba(
            &self.settings.borrow().color.unwrap_or_else(|| {
                adw::StyleManager::for_display(&self.display).accent_color_rgba()
            }),
        );
        color_row.add_suffix(&color);
        color_row.set_activatable_widget(Some(&color));
        let failure = gtk::Label::new(Some("Appearance changes could not be saved."));
        failure.set_wrap(true);
        failure.set_visible(false);

        let profiles: Vec<_> = self
            .registry
            .selectable()
            .map(|profile| profile.id.to_string())
            .collect();
        let names: Vec<_> = profiles
            .iter()
            .map(|id| self.registry.resolve(id).name.as_ref())
            .collect();
        profile.set_model(Some(&gtk::StringList::new(&names)));

        design.add(&profile);
        design.add(&failure);
        colors.add(&theme);
        colors.add(&accent);
        colors.add(&color_row);
        layout.add(&nav);
        layout.add(&player_size);
        library.add(&density);
        materials.add(&effects);
        materials.add(&glass);
        materials.add(&intensity);
        materials.add(&angle_row);
        materials.add(&rotation);
        materials.add(&period_row);
        materials.add(&motion);
        layout.add(&metadata_scroll);
        let materials = materials.downgrade();

        let refresh =
            move |active: &DesignProfile, settings: &Settings, rows: &[adw::ComboRow; 9]| {
                let [
                    profile,
                    nav,
                    theme,
                    accent,
                    density,
                    player_size,
                    effects,
                    motion,
                    metadata_scroll,
                ] = rows;
                profile.set_subtitle(&active.description);
                let modes = NavigationMode::VALUES.map(|(mode, _, _)| mode);
                nav.set_model(Some(&gtk::StringList::new(
                    &NavigationMode::VALUES.map(|(_, _, label)| label),
                )));
                nav.set_selected(index_of(
                    &modes,
                    &settings.navigation.unwrap_or(active.navigation_default),
                ));
                show_options(theme, &active.color_mode, settings.color_mode, &THEMES);
                show_options(accent, &active.accent_mode, settings.accent_mode, &ACCENTS);
                show_options(density, &active.density, settings.density, &DENSITIES);
                player_size.set_selected(index_of(
                    &PlayerSize::VALUES.map(|(size, _, _)| size),
                    &settings.player_size.unwrap_or(active.player.size),
                ));
                show_options(effects, &active.effects, settings.effects, &EFFECTS);
                if active.glass_controls {
                    effects.set_visible(false);
                }
                show_options(
                    motion,
                    &active.motion,
                    settings.motion,
                    &Motion::CHOICES.map(|(mode, _, label)| (mode, label)),
                );
                metadata_scroll.set_visible(active.id == super::design::FROSTED_ID);
                metadata_scroll.set_selected(index_of(
                    &MetadataScroll::CHOICES.map(|(mode, _, _)| mode),
                    &settings.metadata_scroll.unwrap_or_default(),
                ));
                if let Some(materials) = materials.upgrade() {
                    materials.set_visible(
                        active.glass_controls || effects.get_visible() || motion.get_visible(),
                    );
                }
            };
        let rows = [
            profile,
            nav,
            theme,
            accent,
            density,
            player_size,
            effects,
            motion,
            metadata_scroll,
        ];
        let settings = self.settings.borrow().clone();
        let active = self.registry.resolve(&settings.profile_id);
        let [profile, ..] = &rows;
        profile.set_selected(index_of(&profiles, &settings.profile_id));
        refresh(active, &settings, &rows);
        refresh_glass(active, &settings, &glass, &intensity, &slider);
        color_row
            .set_visible(active.accent_mode.resolve(settings.accent_mode) == AccentMode::Manual);

        angle.set_value(f64::from(settings.background_angle));
        angle_row.set_visible(active.glass_controls);
        angle_row.set_sensitive(settings.glass().0);
        refresh_rotation(active, &settings, &rotation, &period_row, &period);
        let edit = {
            let rows = rows.each_ref().map(glib::object::ObjectExt::downgrade);
            let color_row = color_row.downgrade();
            let color = color.downgrade();
            let glass = glass.downgrade();
            let intensity = intensity.downgrade();
            let slider = slider.downgrade();
            let failure = failure.downgrade();
            let angle = angle.downgrade();
            let angle_row = angle_row.downgrade();
            let rotation = rotation.downgrade();
            let period_row = period_row.downgrade();
            let period = period.downgrade();
            let appearance = self.clone();
            let updating = Cell::new(false);
            Rc::new(move |field| {
                if updating.get() {
                    return;
                }
                let [
                    Some(profile),
                    Some(nav),
                    Some(theme),
                    Some(accent),
                    Some(density),
                    Some(player_size),
                    Some(effects),
                    Some(motion),
                    Some(metadata_scroll),
                ] = rows.each_ref().map(glib::WeakRef::upgrade)
                else {
                    return;
                };
                let (Some(color), Some(color_row)) = (color.upgrade(), color_row.upgrade()) else {
                    return;
                };
                let (Some(glass), Some(intensity), Some(slider)) =
                    (glass.upgrade(), intensity.upgrade(), slider.upgrade())
                else {
                    return;
                };
                let (Some(angle), Some(angle_row)) = (angle.upgrade(), angle_row.upgrade()) else {
                    return;
                };
                let (Some(rotation), Some(period_row), Some(period)) =
                    (rotation.upgrade(), period_row.upgrade(), period.upgrade())
                else {
                    return;
                };
                let previous = appearance.settings.borrow().clone();
                let mut settings = previous.clone();
                let active = appearance.registry.resolve(&settings.profile_id);
                match field {
                    Edit::Profile => {
                        if let Some(id) = selected(&profiles, &profile) {
                            id.clone_into(&mut settings.profile_id);
                        }
                    }
                    Edit::Navigation => {
                        settings.navigation = selected(&NavigationMode::VALUES, &nav)
                            .map(|(mode, _, _)| *mode)
                            .or(settings.navigation);
                    }
                    Edit::Theme if theme.is_visible() => {
                        settings.color_mode = selected(&active.color_mode.supported, &theme)
                            .copied()
                            .or(settings.color_mode);
                    }
                    Edit::Accent if accent.is_visible() => {
                        settings.accent_mode = selected(&active.accent_mode.supported, &accent)
                            .copied()
                            .or(settings.accent_mode);
                    }
                    Edit::Density if density.is_visible() => {
                        settings.density = selected(&active.density.supported, &density)
                            .copied()
                            .or(settings.density);
                    }
                    Edit::PlayerSize => {
                        settings.player_size = selected(&PlayerSize::VALUES, &player_size)
                            .map(|(size, _, _)| *size)
                            .or(settings.player_size);
                    }
                    Edit::Effects if effects.is_visible() => {
                        settings.effects = selected(&active.effects.supported, &effects)
                            .copied()
                            .or(settings.effects);
                    }
                    Edit::Glass if active.glass_controls => {
                        settings.glass_enabled = Some(glass.is_active());
                    }
                    Edit::Intensity if active.glass_controls && settings.glass().0 => {
                        settings.glass_intensity = num_traits::cast(slider.value().round());
                    }
                    Edit::BackgroundAngle if active.glass_controls && settings.glass().0 => {
                        if let Some(value) = num_traits::cast(angle.value().round()) {
                            settings.background_angle = value;
                        }
                    }
                    Edit::BackgroundRotation if active.glass_controls && settings.glass().0 => {
                        settings.background_rotation = rotation.is_active();
                    }
                    Edit::RotationPeriod
                        if active.glass_controls
                            && settings.glass().0
                            && settings.background_rotation =>
                    {
                        if let Some(minutes) = num_traits::cast::<_, u16>(period.value().round()) {
                            settings.background_rotation_period =
                                minutes.saturating_mul(SECONDS_PER_MINUTE);
                        }
                    }
                    Edit::Motion if motion.is_visible() => {
                        settings.motion = selected(&active.motion.supported, &motion)
                            .copied()
                            .or(settings.motion);
                    }
                    Edit::MetadataScroll if metadata_scroll.is_visible() => {
                        settings.metadata_scroll =
                            selected(&MetadataScroll::CHOICES, &metadata_scroll)
                                .map(|(mode, _, _)| *mode);
                    }
                    Edit::Color if color_row.is_visible() => settings.color = Some(color.rgba()),
                    _ => return,
                }
                if settings != previous {
                    appearance.apply(settings);
                    if let Some(failure) = failure.upgrade() {
                        failure.set_visible(!appearance.settings.borrow().save(&appearance.path));
                    }
                }

                let settings = appearance.settings.borrow();
                let active = appearance.registry.resolve(&settings.profile_id);
                if matches!(field, Edit::Profile) {
                    updating.set(true);
                    profile.set_selected(index_of(&profiles, &settings.profile_id));
                    refresh(
                        active,
                        &settings,
                        &[
                            profile,
                            nav,
                            theme,
                            accent,
                            density,
                            player_size,
                            effects,
                            motion,
                            metadata_scroll,
                        ],
                    );
                    updating.set(false);
                }
                if matches!(
                    field,
                    Edit::Profile | Edit::Glass | Edit::BackgroundRotation
                ) {
                    updating.set(true);
                    refresh_rotation(active, &settings, &rotation, &period_row, &period);
                    updating.set(false);
                }
                if matches!(field, Edit::Profile | Edit::Glass) {
                    updating.set(true);
                    refresh_glass(active, &settings, &glass, &intensity, &slider);
                    angle_row.set_visible(active.glass_controls);
                    angle_row.set_sensitive(settings.glass().0);
                    updating.set(false);
                }
                color_row.set_visible(
                    active.accent_mode.resolve(settings.accent_mode) == AccentMode::Manual,
                );
            })
        };
        for (row, field) in rows.into_iter().zip([
            Edit::Profile,
            Edit::Navigation,
            Edit::Theme,
            Edit::Accent,
            Edit::Density,
            Edit::PlayerSize,
            Edit::Effects,
            Edit::Motion,
            Edit::MetadataScroll,
        ]) {
            let edit = edit.clone();
            row.connect_selected_notify(move |_| edit(field));
        }
        glass.connect_active_notify({
            let edit = edit.clone();
            move |_| edit(Edit::Glass)
        });
        slider.connect_value_changed({
            let edit = edit.clone();
            move |_| edit(Edit::Intensity)
        });
        angle.connect_value_changed({
            let edit = edit.clone();
            move |_| edit(Edit::BackgroundAngle)
        });
        rotation.connect_active_notify({
            let edit = edit.clone();
            move |_| edit(Edit::BackgroundRotation)
        });
        period.connect_value_changed({
            let edit = edit.clone();
            move |_| edit(Edit::RotationPeriod)
        });
        color.connect_rgba_notify(move |_| edit(Edit::Color));
        let presets = SizePreset::VALUES.map(|(preset, _, _)| preset);
        let model = gtk::StringList::new(&SizePreset::VALUES.map(|(_, _, label)| label));
        let sizes = self.settings.borrow().library_sizes;
        let size_rows: [(&str, SizePreset, SizeField); 3] = [
            ("Album tile size", sizes.album, |sizes| &mut sizes.album),
            ("Track row height", sizes.row, |sizes| &mut sizes.row),
            ("Track cover size", sizes.track_cover, |sizes| {
                &mut sizes.track_cover
            }),
        ];
        for (title, current, field) in size_rows {
            let row = adw::ComboRow::builder()
                .title(title)
                .model(&model)
                .selected(index_of(&presets, &current))
                .build();
            row.connect_selected_notify({
                let appearance = self.clone();
                let failure = failure.downgrade();
                move |row| {
                    if let Some(&size) = selected(&presets, row) {
                        let mut settings = appearance.settings.borrow().clone();
                        *field(&mut settings.library_sizes) = size;
                        appearance.apply(settings);
                        if let Some(failure) = failure.upgrade() {
                            failure
                                .set_visible(!appearance.settings.borrow().save(&appearance.path));
                        }
                    }
                }
            });
            library.add(&row);
        }
        [page, layout_page]
    }
}
