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
    shuffle: gio::SimpleAction,
    repeat: gio::SimpleAction,
    available: Rc<Cell<bool>>,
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
        menu.append(Some("Shuffle"), Some("playback-modes.shuffle"));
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
        group.add_action(&repeat);
        button.insert_action_group("playback-modes", Some(&group));

        let modes = Self {
            button,
            shuffle,
            repeat,
            available: Rc::new(Cell::new(true)),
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
        self.render();
    }

    pub(super) fn set_remote(&self, remote: bool) {
        self.remote.set(remote);
        self.render();
    }

    fn render(&self) {
        let enabled = self.available.get() && !self.remote.get();
        self.shuffle.set_enabled(enabled);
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
