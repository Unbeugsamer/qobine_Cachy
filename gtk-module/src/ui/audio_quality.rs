use std::{cell::Cell, fmt::Write as _, rc::Rc};

use controls_module::controls::{Controls, StreamFormat};
use gtk4::{self as gtk, glib};
use libadwaita::{self as adw, prelude::*};
use player_module::AudioQuality;

const PRESETS: [(AudioQuality, &str); 3] = [
    (AudioQuality::Mp3, "Min · MP3"),
    (AudioQuality::CD, "Mid · CD Lossless · 16 bit / 44.1 kHz"),
    (
        AudioQuality::HIFI192,
        "Max · Hi-Res · up to 24 bit / 192 kHz",
    ),
];

const CUSTOM: (AudioQuality, &str) = (
    AudioQuality::HIFI96,
    "Custom limit · Hi-Res · up to 24 bit / 96 kHz",
);
const PREFERENCES: [(AudioQuality, &str); 4] = [PRESETS[0], PRESETS[1], CUSTOM, PRESETS[2]];

fn quality_caption(quality: AudioQuality, compact: bool) -> &'static str {
    match quality {
        AudioQuality::Mp3 => "Min",
        AudioQuality::CD => "Mid",
        AudioQuality::HIFI192 => "Max",
        AudioQuality::HIFI96 if compact => "96k",
        AudioQuality::HIFI96 => "Custom · 96 kHz",
    }
}

pub fn preferences_row(controls: &Controls, initial: AudioQuality) -> adw::ComboRow {
    let labels = PREFERENCES.map(|(_, label)| label);
    let row = adw::ComboRow::builder()
        .title("Maximum streaming quality")
        .model(&gtk::StringList::new(&labels))
        .build();
    let index = |quality| {
        PREFERENCES
            .iter()
            .position(|(known, _)| *known == quality)
            .and_then(|index| u32::try_from(index).ok())
            .unwrap_or_default()
    };
    let mut receiver = controls.max_quality();
    row.set_selected(index(receiver.borrow_and_update().unwrap_or(initial)));
    let updating = Rc::new(Cell::new(false));
    row.connect_selected_notify({
        let controls = controls.clone();
        let updating = updating.clone();
        move |row| {
            if !updating.get()
                && let Some((quality, _)) = usize::try_from(row.selected())
                    .ok()
                    .and_then(|index| PREFERENCES.get(index))
            {
                controls.set_audio_max_quality(*quality);
            }
        }
    });
    let weak = row.downgrade();
    let task = glib::spawn_future_local(async move {
        while receiver.changed().await.is_ok() {
            let Some(row) = weak.upgrade() else {
                break;
            };
            let quality = *receiver.borrow_and_update();
            if let Some(quality) = quality {
                updating.set(true);
                row.set_selected(index(quality));
                updating.set(false);
            }
        }
    });
    row.connect_destroy(move |_| task.abort());
    row
}

#[derive(Clone)]
pub(super) struct QualityMenu {
    pub button: gtk::MenuButton,
    pub caption: gtk::Label,
    compact: Rc<Cell<bool>>,
    pub catalog_details: gtk::Label,
    track: Rc<Cell<Option<u32>>>,
    refresh: Rc<dyn Fn()>,
}

impl QualityMenu {
    pub fn new(controls: &Controls) -> Self {
        let label = gtk::Label::builder()
            .ellipsize(gtk::pango::EllipsizeMode::End)
            .css_classes(["player-quality", "dim-label"])
            .build();
        let icon = gtk::Image::from_icon_name("audio-x-generic-symbolic");
        let caption = gtk::Box::new(gtk::Orientation::Horizontal, 3);
        caption.append(&label);
        caption.append(&icon);

        let items = gtk::Box::builder()
            .orientation(gtk::Orientation::Vertical)
            .spacing(4)
            .margin_top(8)
            .margin_bottom(8)
            .margin_start(8)
            .margin_end(8)
            .build();
        items.append(
            &gtk::Label::builder()
                .label("Maximum streaming quality")
                .xalign(0.0)
                .css_classes(["heading"])
                .build(),
        );
        let updating = Rc::new(Cell::new(false));
        let buttons = PRESETS.map(|(quality, label)| {
            let choice = gtk::CheckButton::with_label(label);
            choice.connect_toggled({
                let controls = controls.clone();
                let updating = updating.clone();
                move |choice| {
                    if !updating.get() && choice.is_active() {
                        controls.set_audio_max_quality(quality);
                    }
                }
            });
            choice
        });
        if let Some(first) = buttons.first() {
            for choice in buttons.iter().skip(1) {
                choice.set_group(Some(first));
            }
        }
        for choice in &buttons {
            items.append(choice);
        }
        let custom = gtk::Label::builder()
            .label("Custom limit · 96 kHz · Set in Advanced audio")
            .xalign(0.0)
            .wrap(true)
            .visible(false)
            .build();
        items.append(&custom);
        items.append(&gtk::Separator::new(gtk::Orientation::Horizontal));
        let detail = |text| {
            gtk::Label::builder()
                .label(text)
                .xalign(0.0)
                .wrap(true)
                .css_classes(["dim-label"])
                .build()
        };
        let catalog_details = detail("Catalog · unavailable");
        let source_details = detail("Local stream · unavailable");
        items.append(&catalog_details);
        items.append(&source_details);
        items.append(&detail("Audio output · unavailable"));
        let popover = gtk::Popover::builder().child(&items).build();
        let button = gtk::MenuButton::builder()
            .child(&caption)
            .popover(&popover)
            .tooltip_text("Audio quality")
            .css_classes(["flat", "audio-quality-menu"])
            .build();
        button.update_property(&[gtk::accessible::Property::Label("Audio quality")]);

        let mut receiver = controls.max_quality();
        let set_active = {
            let updating = updating.clone();
            let custom = custom.downgrade();
            let buttons = buttons.each_ref().map(glib::object::ObjectExt::downgrade);
            move |selected| {
                updating.set(true);
                for ((quality, _), choice) in PRESETS.into_iter().zip(&buttons) {
                    if let Some(choice) = choice.upgrade() {
                        choice.set_active(Some(quality) == selected);
                    }
                }
                if let Some(custom) = custom.upgrade() {
                    custom.set_visible(selected == Some(CUSTOM.0));
                }
                updating.set(false);
            }
        };
        let track = Rc::new(Cell::new(None));
        let compact = Rc::new(Cell::new(false));
        let format = controls.stream_format();
        let refresh = Rc::new({
            let source = source_details.downgrade();
            let label = label.downgrade();
            let icon = icon.downgrade();
            let button = button.downgrade();
            let track = track.clone();
            let compact = compact.clone();
            let format = format.clone();
            let quality = receiver.clone();
            move || {
                let (Some(source_details), Some(label), Some(icon), Some(button)) = (
                    source.upgrade(),
                    label.upgrade(),
                    icon.upgrade(),
                    button.upgrade(),
                ) else {
                    return;
                };
                let current = format.borrow();
                let format = current
                    .as_ref()
                    .filter(|current| Some(current.track_id) == track.get());
                let stream = stream_summary(format);
                let mut description = "Maximum streaming quality · waiting for settings".to_owned();
                let mut caption = "…".to_owned();
                let has_quality = if let Some(quality) = *quality.borrow() {
                    let name = PREFERENCES
                        .iter()
                        .find(|(value, _)| *value == quality)
                        .map_or(quality_caption(quality, false), |(_, name)| *name);
                    description = format!("Maximum streaming quality · {name}");
                    quality_caption(quality, compact.get()).clone_into(&mut caption);
                    true
                } else {
                    false
                };
                let source = format!(
                    "Local stream · {}",
                    stream.as_deref().unwrap_or("unavailable")
                );
                button.set_tooltip_text(Some(&format!("{description}\n{source}")));
                button.update_property(&[gtk::accessible::Property::Label(&description)]);
                source_details.set_label(&source);
                if !compact.get()
                    && let Some(stream) = stream
                {
                    let _ = write!(caption, "  |  Stream · {stream}");
                }
                label.set_label(&caption);
                label.set_visible(!compact.get() || has_quality);
                icon.set_visible(compact.get() && !has_quality);
            }
        });
        set_active(*receiver.borrow_and_update());
        refresh();
        let quality_task = glib::spawn_future_local({
            let refresh = refresh.clone();
            async move {
                while receiver.changed().await.is_ok() {
                    set_active(*receiver.borrow_and_update());
                    refresh();
                }
            }
        });
        let stream_task = glib::spawn_future_local({
            let mut format = format;
            let refresh = refresh.clone();
            async move {
                while format.changed().await.is_ok() {
                    format.borrow_and_update();
                    refresh();
                }
            }
        });
        button.connect_destroy(move |_| {
            quality_task.abort();
            stream_task.abort();
        });

        Self {
            button,
            caption: label,
            compact,
            catalog_details,
            track,
            refresh,
        }
    }

    pub fn set_catalog(&self, id: Option<u32>, catalog: &str) {
        self.track.set(id);
        self.catalog_details.set_label(if catalog.is_empty() {
            "Catalog · unavailable"
        } else {
            catalog
        });
        (self.refresh)();
    }

    pub fn set_presentation(&self, compact: bool, fullscreen: bool, width: i32) {
        self.compact.set(compact);
        size_caption(&self.caption, width, compact, fullscreen);
        (self.refresh)();
        if fullscreen {
            self.button.add_css_class("quality-stage");
        } else {
            self.button.remove_css_class("quality-stage");
        }
        if compact {
            self.button.remove_css_class("quality-caption");
        } else {
            self.button.add_css_class("quality-caption");
        }
    }
}

pub(super) fn size_caption(label: &gtk::Label, width: i32, compact: bool, fullscreen: bool) {
    // Reserve room using the window width so updates to stream metadata
    // cannot shift the transport or change the seek bar allocation.
    let columns = if fullscreen {
        // The metadata column must be able to contract beside the queue.
        -1
    } else if compact {
        4
    } else {
        16_i32
            .saturating_add(width.saturating_sub(640).max(0) / 28)
            .min(44)
    };
    if label.width_chars() != columns {
        label.set_width_chars(columns);
        label.set_max_width_chars(columns);
    }
}

fn stream_summary(format: Option<&StreamFormat>) -> Option<String> {
    let format = format?;
    let mime = format
        .mime_type
        .split(';')
        .next()
        .unwrap_or_default()
        .trim();
    let mut fields = Vec::new();
    if mime.eq_ignore_ascii_case("audio/flac") || mime.eq_ignore_ascii_case("audio/x-flac") {
        fields.push("FLAC".to_owned());
    } else if mime.eq_ignore_ascii_case("audio/mp3") || mime.eq_ignore_ascii_case("audio/mpeg") {
        fields.push("MP3".to_owned());
    }
    if let Some(depth) = format.bit_depth {
        fields.push(format!("{depth} bit"));
    }
    if let Some(rate) = format.sample_rate {
        fields.push(format!("{} kHz", f64::from(rate) / 1000.0));
    }
    (!fields.is_empty()).then(|| fields.join(" / "))
}

#[test]
fn report_only_known_source_metadata() {
    let mut info = StreamFormat {
        track_id: 17,
        mime_type: "Audio/FLAC; profile=example".into(),
        sample_rate: Some(44_100),
        bit_depth: None,
    };
    assert_eq!(
        stream_summary(Some(&info)).as_deref(),
        Some("FLAC / 44.1 kHz")
    );
    info.mime_type = "audio/mp4".into();
    assert_eq!(stream_summary(Some(&info)).as_deref(), Some("44.1 kHz"));
    info.sample_rate = None;
    assert_eq!(stream_summary(Some(&info)), None);
    assert_eq!(stream_summary(None), None);
}
