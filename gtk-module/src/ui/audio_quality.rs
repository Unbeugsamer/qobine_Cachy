use std::{cell::Cell, fmt::Write as _, rc::Rc};

use controls_module::controls::{Controls, StreamFormat};
use gtk4::{self as gtk, glib};
use libadwaita::{self as adw, prelude::*};
use player_module::AudioQuality;

const CHOICES: [(AudioQuality, &str); 4] = [
    (AudioQuality::Mp3, "MP3"),
    (AudioQuality::CD, "CD Lossless · 16 bit / 44.1 kHz"),
    (AudioQuality::HIFI96, "Hi-Res · up to 24 bit / 96 kHz"),
    (AudioQuality::HIFI192, "Hi-Res · up to 24 bit / 192 kHz"),
];

pub fn preferences_row(controls: &Controls, initial: AudioQuality) -> adw::ComboRow {
    let labels = CHOICES.map(|(_, label)| label);
    let row = adw::ComboRow::builder()
        .title("Maximum streaming quality")
        .model(&gtk::StringList::new(&labels))
        .build();
    let index = |quality| {
        CHOICES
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
                    .and_then(|index| CHOICES.get(index))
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
    pub catalog: gtk::Label,
    icon: gtk::Image,
    catalog_details: gtk::Label,
    track: Rc<Cell<Option<u32>>>,
    update_stream: Rc<dyn Fn()>,
}

impl QualityMenu {
    pub fn new(controls: &Controls) -> Self {
        let catalog = gtk::Label::builder()
            .ellipsize(gtk::pango::EllipsizeMode::End)
            .css_classes(["player-quality", "dim-label"])
            .build();
        let icon = gtk::Image::from_icon_name("audio-x-generic-symbolic");
        let caption = gtk::Box::new(gtk::Orientation::Horizontal, 3);
        caption.append(&catalog);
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
        let buttons = CHOICES.map(|(quality, label)| {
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
            let buttons = buttons.each_ref().map(glib::object::ObjectExt::downgrade);
            move |selected| {
                updating.set(true);
                for ((quality, _), choice) in CHOICES.into_iter().zip(&buttons) {
                    if let Some(choice) = choice.upgrade() {
                        choice.set_active(Some(quality) == selected);
                    }
                }
                updating.set(false);
            }
        };
        set_active(*receiver.borrow_and_update());
        let quality_task = glib::spawn_future_local(async move {
            while receiver.changed().await.is_ok() {
                set_active(*receiver.borrow_and_update());
            }
        });

        let track = Rc::new(Cell::new(None));
        let format = controls.stream_format();
        let update_stream = Rc::new({
            let source = source_details.downgrade();
            let track = track.clone();
            let format = format.clone();
            move || {
                if let Some(source) = source.upgrade() {
                    let current = format.borrow();
                    let format = current
                        .as_ref()
                        .filter(|current| Some(current.track_id) == track.get());
                    source.set_label(&stream_description(format));
                }
            }
        });
        let stream_task = glib::spawn_future_local({
            let mut format = format;
            let update = update_stream.clone();
            async move {
                while format.changed().await.is_ok() {
                    format.borrow_and_update();
                    update();
                }
            }
        });
        button.connect_destroy(move |_| {
            quality_task.abort();
            stream_task.abort();
        });

        Self {
            button,
            catalog,
            icon,
            catalog_details,
            track,
            update_stream,
        }
    }

    pub fn set_catalog(&self, id: Option<u32>, catalog: &str) {
        self.track.set(id);
        self.catalog.set_label(catalog);
        self.catalog_details.set_label(if catalog.is_empty() {
            "Catalog · unavailable"
        } else {
            catalog
        });
        (self.update_stream)();
    }

    pub fn set_compact(&self, compact: bool) {
        self.catalog.set_visible(!compact);
        self.icon.set_visible(compact);
        if compact {
            self.button.remove_css_class("quality-caption");
        } else {
            self.button.add_css_class("quality-caption");
        }
    }
}

fn stream_description(format: Option<&StreamFormat>) -> String {
    let Some(format) = format else {
        return "Local stream · unavailable".into();
    };
    let codec = match format.mime_type.as_str() {
        "audio/flac" | "audio/x-flac" => "FLAC",
        "audio/mp3" | "audio/mpeg" => "MP3",
        _ => "Codec unavailable",
    };
    let mut label = format!("Local stream · {codec}");
    if let Some(depth) = format.bit_depth {
        let _ = write!(label, " / {depth} bit");
    }
    if let Some(rate) = format.sample_rate {
        let _ = write!(label, " / {} kHz", f64::from(rate) / 1000.0);
    }
    label
}

#[test]
fn report_only_known_source_metadata() {
    let info = StreamFormat {
        track_id: 17,
        mime_type: "audio/flac".into(),
        sample_rate: Some(44_100),
        bit_depth: None,
    };
    assert_eq!(
        stream_description(Some(&info)),
        "Local stream · FLAC / 44.1 kHz"
    );
    assert_eq!(stream_description(None), "Local stream · unavailable");
}
