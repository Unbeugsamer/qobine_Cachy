use controls_module::{
    controls::Controls,
    tracklist::{RepeatMode, Tracklist},
};
use gtk4::prelude::*;
use gtk4::{self as gtk, gio, glib};
use std::cell::Cell;
use std::rc::Rc;

#[derive(Clone)]
pub(super) struct PlaybackModes {
    pub(super) button: gtk::MenuButton,
    pub(super) stage_shuffle: gtk::ToggleButton,
    pub(super) stage_repeat: gtk::Button,
    shuffle: gio::SimpleAction,
    reshuffle: gio::SimpleAction,
    repeat: gio::SimpleAction,
    available: Rc<Cell<bool>>,
    can_reshuffle: Rc<Cell<bool>>,
    remote: Rc<Cell<bool>>,
}

impl PlaybackModes {
    pub(super) fn new(controls: &Controls) -> Self {
        let shuffle = gio::SimpleAction::new_stateful("shuffle", None, &false.to_variant());
        shuffle.connect_change_state({
            let controls = controls.clone();
            move |_, value| {
                if let Some(enabled) = value.and_then(glib::Variant::get::<bool>) {
                    controls.set_shuffle(enabled);
                }
            }
        });
        let reshuffle = gio::SimpleAction::new("reshuffle", None);
        reshuffle.connect_activate({
            let controls = controls.clone();
            move |_, _| controls.reshuffle_entire_queue()
        });
        let repeat = gio::SimpleAction::new_stateful(
            "repeat",
            Some(glib::VariantTy::STRING),
            &"off".to_variant(),
        );
        repeat.connect_change_state({
            let controls = controls.clone();
            move |_, value| {
                let mode = match value.and_then(glib::Variant::str) {
                    Some("off") => RepeatMode::Off,
                    Some("all") => RepeatMode::All,
                    Some("one") => RepeatMode::One,
                    _ => return,
                };
                controls.set_repeat(mode);
            }
        });

        let menu = gio::Menu::new();
        let shuffle_section = gio::Menu::new();
        shuffle_section.append(
            Some("Shuffle remaining tracks"),
            Some("playback-modes.shuffle"),
        );
        shuffle_section.append(
            Some("Reshuffle entire queue"),
            Some("playback-modes.reshuffle"),
        );
        menu.append_section(Some("Queue order"), &shuffle_section);
        let section = gio::Menu::new();
        section.append(Some("Repeat off"), Some("playback-modes.repeat::off"));
        section.append(Some("Repeat all"), Some("playback-modes.repeat::all"));
        section.append(Some("Repeat one"), Some("playback-modes.repeat::one"));
        menu.append_section(None, &section);
        let button = gtk::MenuButton::builder()
            .css_classes(["flat"])
            .icon_name("media-playlist-repeat-symbolic")
            .menu_model(&menu)
            .tooltip_text("Playback modes")
            .build();
        let group = gio::SimpleActionGroup::new();
        group.add_action(&shuffle);
        group.add_action(&reshuffle);
        group.add_action(&repeat);
        button.insert_action_group("playback-modes", Some(&group));

        let stage_shuffle = gtk::ToggleButton::builder()
            .icon_name("media-playlist-shuffle-symbolic")
            .tooltip_text("Shuffle remaining tracks")
            .css_classes(["flat"])
            .action_name("playback-modes.shuffle")
            .visible(false)
            .build();
        stage_shuffle
            .update_property(&[gtk::accessible::Property::Label("Shuffle remaining tracks")]);
        stage_shuffle.insert_action_group("playback-modes", Some(&group));
        let stage_repeat = gtk::Button::builder()
            .css_classes(["flat"])
            .visible(false)
            .build();
        stage_repeat.connect_clicked({
            let repeat = repeat.clone();
            move |_| {
                let state = repeat.state();
                let next = match state.as_ref().and_then(glib::Variant::str) {
                    Some("all") => "one",
                    Some("one") => "off",
                    _ => "all",
                };
                repeat.change_state(&next.to_variant());
            }
        });
        let modes = Self {
            button,
            stage_shuffle,
            stage_repeat,
            shuffle,
            reshuffle,
            repeat,
            available: Rc::new(Cell::new(true)),
            can_reshuffle: Rc::new(Cell::new(false)),
            remote: Rc::new(Cell::new(false)),
        };
        modes.update(&Tracklist::default());
        modes
    }

    pub(super) fn update(&self, tracklist: &Tracklist) {
        self.shuffle.set_state(&tracklist.shuffle().to_variant());
        self.repeat.set_state(
            &match tracklist.repeat() {
                RepeatMode::Off => "off",
                RepeatMode::All => "all",
                RepeatMode::One => "one",
            }
            .to_variant(),
        );
        self.available.set(tracklist.modes_available());
        self.can_reshuffle
            .set(tracklist.can_reshuffle_entire_queue());
        self.render();
    }

    pub(super) fn set_remote(&self, remote: bool) {
        self.remote.set(remote);
        self.render();
    }

    fn render(&self) {
        let enabled = self.available.get() && !self.remote.get();
        self.shuffle.set_enabled(enabled);
        self.reshuffle
            .set_enabled(enabled && self.can_reshuffle.get());
        self.repeat.set_enabled(enabled);
        let shuffle = self
            .shuffle
            .state()
            .and_then(|state| state.get::<bool>())
            .unwrap_or_default();
        let repeat_state = self.repeat.state();
        let repeat = repeat_state
            .as_ref()
            .and_then(glib::Variant::str)
            .unwrap_or("off");
        let icon = match (shuffle, repeat) {
            (_, "one") => "media-playlist-repeat-song-symbolic",
            (_, "all") => "media-playlist-repeat-symbolic",
            (true, _) => "media-playlist-shuffle-symbolic",
            _ => "media-playlist-repeat-symbolic",
        };
        self.button.set_icon_name(icon);
        self.stage_repeat.set_sensitive(enabled);
        self.stage_repeat.set_icon_name(if repeat == "one" {
            "media-playlist-repeat-song-symbolic"
        } else {
            "media-playlist-repeat-symbolic"
        });
        let repeat_label = format!("Repeat · {repeat}");
        self.stage_repeat.set_tooltip_text(Some(&repeat_label));
        self.stage_repeat
            .update_property(&[gtk::accessible::Property::Label(&repeat_label)]);
        if enabled && repeat != "off" {
            self.stage_repeat.add_css_class("player-selected");
        } else {
            self.stage_repeat.remove_css_class("player-selected");
        }
        if enabled && (shuffle || repeat != "off") {
            self.button.add_css_class("accent");
        } else {
            self.button.remove_css_class("accent");
        }
        let label = if enabled {
            format!(
                "Playback modes · Shuffle {} · Repeat {repeat}",
                if shuffle { "on" } else { "off" }
            )
        } else {
            "Playback modes are unavailable for this output".to_owned()
        };
        self.button.set_tooltip_text(Some(&label));
        self.button
            .update_property(&[gtk::accessible::Property::Label(&label)]);
    }
}
