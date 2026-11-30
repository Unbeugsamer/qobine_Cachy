use std::{
    cell::{Cell, RefCell},
    rc::Rc,
    time::Duration,
};

use adw::prelude::*;
use cli_module::{SharedPlaybackDevice, SharedPlaybackDeviceId};
use gtk4::{self as gtk, gdk, gio};
use libadwaita as adw;

use num_traits::ToPrimitive;

use controls_module::{
    Status,
    controls::Controls,
    tracklist::{Tracklist, TracklistType},
};
use tokio::sync::mpsc::UnboundedSender;

use crate::ui::{
    album_detail_page::AlbumHeaderInfo,
    appearance::Appearance,
    artist_detail_page::ArtistHeaderInfo,
    clickable_tile,
    design::{PlayerLayout, PlayerSize, TimelinePlacement},
    format_time, load_picture,
    playlist_detail_page::PlaylistHeaderInfo,
};

#[derive(Clone)]
pub struct NowPlayingBar {
    pub revealer: gtk::Revealer,
    track_title_label: gtk::Label,
    subtitle_box: gtk::Box,
    cover: gtk::Picture,
    artwork_request: Rc<RefCell<Option<(String, gio::Cancellable)>>>,
    quality: gtk::Label,
    play_button: gtk::Button,
    volume_scale: gtk::Scale,

    progress_scale: gtk::Scale,
    progress_current_label: gtk::Label,
    progress_total_label: gtk::Label,

    connect_button: gtk::MenuButton,
    available_devices: Rc<RefCell<Vec<SharedPlaybackDevice>>>,

    on_open_album: Rc<dyn Fn(AlbumHeaderInfo)>,
    on_open_artist: Rc<dyn Fn(ArtistHeaderInfo)>,
    on_open_playlist: Rc<dyn Fn(PlaylistHeaderInfo)>,

    setting_volume_from_backend: Rc<Cell<bool>>,
}

impl NowPlayingBar {
    pub fn new(
        window: &adw::ApplicationWindow,
        workspace: &impl IsA<gtk::Widget>,
        appearance: &Rc<Appearance>,
        controls: Controls,
        set_connect_active_device: UnboundedSender<SharedPlaybackDeviceId>,
        on_open_album: Rc<dyn Fn(AlbumHeaderInfo)>,
        on_open_artist: Rc<dyn Fn(ArtistHeaderInfo)>,
        on_open_playlist: Rc<dyn Fn(PlaylistHeaderInfo)>,
        volume: f32,
    ) -> Self {
        let setting_volume_from_backend = Rc::new(Cell::new(false));
        let available_devices = Rc::new(RefCell::new(Vec::<SharedPlaybackDevice>::new()));

        let title_label = gtk::Label::builder()
            .halign(gtk::Align::Fill)
            .ellipsize(gtk::pango::EllipsizeMode::End)
            .wrap(false)
            .xalign(0.0)
            .css_classes(vec!["title-3"])
            .max_width_chars(30)
            .build();

        let subtitle_box = gtk::Box::builder()
            .orientation(gtk::Orientation::Horizontal)
            .halign(gtk::Align::Fill)
            .build();

        let track_info_spacer = gtk::Box::new(gtk::Orientation::Vertical, 0);
        track_info_spacer.set_vexpand(true);

        let track_info_box = gtk::Box::builder()
            .orientation(gtk::Orientation::Vertical)
            .valign(gtk::Align::Center)
            .build();

        track_info_box.append(&title_label);
        track_info_box.append(&track_info_spacer);
        track_info_box.append(&subtitle_box);

        let quality = gtk::Label::builder()
            .ellipsize(gtk::pango::EllipsizeMode::End)
            .xalign(0.0)
            .css_classes(["player-quality", "dim-label"])
            .build();
        track_info_box.append(&quality);

        let connect_button = gtk::MenuButton::builder()
            .icon_name("audio-speakers-symbolic")
            .tooltip_text("Select output device")
            .css_classes(vec!["flat"])
            .visible(false)
            .valign(gtk::Align::Center)
            .build();

        let connect_list = gtk::ListBox::builder()
            .selection_mode(gtk::SelectionMode::None)
            .css_classes(vec!["boxed-list"])
            .build();

        let connect_group = adw::PreferencesGroup::builder()
            .title("Select output device")
            .build();

        connect_group.add(&connect_list);

        let connect_content = gtk::Box::builder()
            .orientation(gtk::Orientation::Vertical)
            .margin_top(12)
            .margin_bottom(12)
            .margin_start(12)
            .margin_end(12)
            .width_request(300)
            .build();

        connect_content.append(&connect_group);

        let connect_popover = gtk::Popover::builder()
            .child(&connect_content)
            .has_arrow(true)
            .build();

        connect_button.set_popover(Some(&connect_popover));

        connect_popover.connect_show({
            let connect_list = connect_list;
            let available_devices = available_devices.clone();
            let sender = set_connect_active_device;
            let popover = connect_popover.clone();

            move |_| {
                while let Some(child) = connect_list.first_child() {
                    connect_list.remove(&child);
                }

                let devices = available_devices.borrow().clone();

                for device in devices {
                    let row = adw::ActionRow::builder()
                        .title(&device.name)
                        .activatable(true)
                        .build();

                    if device.active {
                        let check = gtk::Image::from_icon_name("object-select-symbolic");
                        row.add_suffix(&check);
                    }

                    let row_device = device.clone();
                    let row_sender = sender.clone();
                    let row_popover = popover.clone();

                    row.connect_activated(move |_| {
                        let _ = row_sender.send(row_device.id.clone());
                        row_popover.popdown();
                    });

                    connect_list.append(&row);
                }
            }
        });

        let volume_button = gtk::MenuButton::builder()
            .icon_name("audio-volume-high-symbolic")
            .tooltip_text("Volume")
            .css_classes(vec!["flat"])
            .valign(gtk::Align::Center)
            .build();

        let volume_scale = gtk::Scale::builder()
            .orientation(gtk::Orientation::Vertical)
            .draw_value(false)
            .inverted(true)
            .height_request(120)
            .vexpand(true)
            .build();

        volume_scale.set_range(0.0, 1.0);
        volume_scale.set_increments(0.05, 0.10);
        volume_scale.set_value(f64::from(volume));

        volume_scale.connect_value_changed({
            let volume_button = volume_button.clone();
            let controls = controls.clone();
            let updating = setting_volume_from_backend.clone();

            move |scale| {
                let value = scale.value().to_f32().unwrap_or(1.0);

                if !updating.get() {
                    controls.set_volume(value);
                }

                let icon = if value <= 0.0 {
                    "audio-volume-muted-symbolic"
                } else if value < 0.33 {
                    "audio-volume-low-symbolic"
                } else if value < 0.66 {
                    "audio-volume-medium-symbolic"
                } else {
                    "audio-volume-high-symbolic"
                };

                volume_button.set_icon_name(icon);
            }
        });

        let volume_box = gtk::Box::builder()
            .orientation(gtk::Orientation::Vertical)
            .margin_top(12)
            .margin_bottom(12)
            .margin_start(12)
            .margin_end(12)
            .build();

        volume_box.append(&volume_scale);

        let volume_popover = gtk::Popover::builder()
            .child(&volume_box)
            .has_arrow(true)
            .build();

        volume_button.set_popover(Some(&volume_popover));

        let controls_box = gtk::Box::builder()
            .orientation(gtk::Orientation::Horizontal)
            .spacing(4)
            .halign(gtk::Align::Center)
            .valign(gtk::Align::End)
            .build();

        let controls_prev = controls.clone();
        let prev_button = gtk::Button::builder()
            .icon_name("media-skip-backward-symbolic")
            .tooltip_text("Previous track")
            .css_classes(vec!["flat"])
            .build();
        prev_button.connect_clicked(move |_| controls_prev.previous());

        let controls_play_pause = controls.clone();
        let play_button = gtk::Button::builder()
            .icon_name("media-playback-start-symbolic")
            .tooltip_text("Play")
            .css_classes(vec!["flat"])
            .build();
        play_button.connect_clicked(move |_| controls_play_pause.play_pause());

        let controls_next = controls.clone();
        let next_button = gtk::Button::builder()
            .icon_name("media-skip-forward-symbolic")
            .tooltip_text("Next track")
            .css_classes(vec!["flat"])
            .build();
        next_button.connect_clicked(move |_| controls_next.next());

        let transport = gtk::Box::new(gtk::Orientation::Horizontal, 2);
        transport.append(&prev_button);
        transport.append(&play_button);
        transport.append(&next_button);

        let output = gtk::Box::new(gtk::Orientation::Horizontal, 2);
        output.append(&volume_button);
        output.append(&connect_button);
        controls_box.append(&transport);
        controls_box.append(&output);

        let fullscreen_button = gtk::Button::builder()
            .icon_name("view-fullscreen-symbolic")
            .tooltip_text("Full-screen player (F11)")
            .action_name("win.player-fullscreen")
            .css_classes(["flat"])
            .build();
        output.append(&fullscreen_button);

        let progress_current_label = gtk::Label::builder()
            .label("0:00")
            .css_classes(vec!["dim-label"])
            .width_chars(6)
            .xalign(1.0)
            .valign(gtk::Align::Center)
            .build();

        let progress_total_label = gtk::Label::builder()
            .label("0:00")
            .css_classes(vec!["dim-label"])
            .width_chars(6)
            .xalign(0.0)
            .valign(gtk::Align::Center)
            .build();

        let progress_scale = gtk::Scale::builder()
            .orientation(gtk::Orientation::Horizontal)
            .hexpand(true)
            .draw_value(false)
            .tooltip_text("Playback position")
            .valign(gtk::Align::Center)
            .build();

        progress_scale.adjustment().set_step_increment(5_000.0);
        progress_scale.adjustment().set_page_increment(15_000.0);
        let controls_seek = controls;
        progress_scale.connect_change_value(move |_, _, value| {
            if let Some(value) = value.to_u64() {
                controls_seek.seek(Duration::from_millis(value));
            }

            glib::Propagation::Stop
        });

        let cover = gtk::Picture::builder()
            .content_fit(gtk::ContentFit::Contain)
            .can_shrink(true)
            .width_request(56)
            .height_request(56)
            .css_classes(["player-cover"])
            .hexpand(false)
            .vexpand(false)
            .build();

        appearance.watch_cover(&cover);
        let clamp = adw::Clamp::builder().child(&cover).maximum_size(70).build();

        let cover_frame = gtk::Frame::builder()
            .child(&clamp)
            .valign(gtk::Align::Center)
            .build();

        let progress_box = gtk::Box::builder()
            .orientation(gtk::Orientation::Horizontal)
            .spacing(2)
            .css_classes(["player-timeline"])
            .build();

        progress_box.append(&progress_current_label);
        progress_box.append(&progress_scale);
        progress_box.append(&progress_total_label);

        let playback_spacer = gtk::Box::new(gtk::Orientation::Vertical, 0);
        playback_spacer.set_vexpand(true);

        let playback_box = gtk::Box::builder()
            .orientation(gtk::Orientation::Vertical)
            .valign(gtk::Align::Fill)
            .build();

        playback_box.append(&controls_box);
        playback_box.append(&playback_spacer);
        playback_box.append(&progress_box);

        let content = adw::WrapBox::builder()
            .orientation(gtk::Orientation::Horizontal)
            .wrap_policy(adw::WrapPolicy::Minimum)
            .child_spacing(12)
            .line_spacing(4)
            .justify(adw::JustifyMode::Fill)
            .justify_last_line(true)
            .margin_start(12)
            .margin_end(12)
            .margin_top(12)
            .margin_bottom(12)
            .hexpand(true)
            .build();

        let left_box = gtk::Box::builder()
            .orientation(gtk::Orientation::Horizontal)
            .spacing(12)
            .valign(gtk::Align::Fill)
            .hexpand(true)
            .build();

        left_box.append(&cover_frame);
        left_box.append(&track_info_box);

        content.append(&left_box);
        content.append(&playback_box);

        let separator = gtk::Separator::builder()
            .orientation(gtk::Orientation::Horizontal)
            .build();

        let bar = gtk::Box::builder()
            .orientation(gtk::Orientation::Vertical)
            .css_classes(["view", "player-bar"])
            .build();

        bar.append(&separator);
        bar.append(&content);

        let revealer = gtk::Revealer::builder()
            .child(&bar)
            .reveal_child(false)
            .halign(gtk::Align::Fill)
            .valign(gtk::Align::End)
            .hexpand(true)
            .vexpand(false)
            .build();

        let toggle = gio::SimpleAction::new("player-fullscreen", None);
        let leave = gio::SimpleAction::new("leave-player-fullscreen", None);
        toggle.set_enabled(false);
        leave.set_enabled(false);
        toggle.connect_activate({
            let window = window.downgrade();
            move |_, _| {
                if let Some(window) = window.upgrade() {
                    if window.is_fullscreen() {
                        window.unfullscreen();
                    } else {
                        window.fullscreen();
                    }
                }
            }
        });
        leave.connect_activate({
            let window = window.downgrade();
            move |_, _| {
                if let Some(window) = window.upgrade() {
                    window.unfullscreen();
                }
            }
        });
        window.add_action(&toggle);
        window.add_action(&leave);
        if let Some(app) = window.application() {
            app.set_accels_for_action("win.player-fullscreen", &["F11"]);
            app.set_accels_for_action("win.leave-player-fullscreen", &["Escape"]);
        }
        revealer.connect_reveal_child_notify({
            let window = window.downgrade();
            move |revealer| {
                toggle.set_enabled(revealer.reveals_child());
                if !revealer.reveals_child()
                    && let Some(window) = window.upgrade()
                    && window.is_fullscreen()
                {
                    window.unfullscreen();
                }
            }
        });

        let layout = {
            let workspace = workspace.as_ref().clone();
            let revealer = revealer.clone();
            let cover = cover.clone();
            let quality = quality.clone();
            let play_button = play_button.clone();
            let title = title_label.clone();
            move |window: &adw::ApplicationWindow, layout: PlayerLayout| {
                let fullscreen = window.is_fullscreen();
                let timeline_below = fullscreen || layout.timeline == TimelinePlacement::Below;
                workspace.set_visible(!fullscreen);
                leave.set_enabled(fullscreen);
                revealer.set_vexpand(fullscreen);
                revealer.set_valign(if fullscreen {
                    gtk::Align::Fill
                } else {
                    gtk::Align::End
                });
                bar.set_valign(if fullscreen {
                    gtk::Align::Center
                } else {
                    gtk::Align::Fill
                });
                content.set_orientation(if fullscreen {
                    gtk::Orientation::Vertical
                } else {
                    gtk::Orientation::Horizontal
                });
                left_box.set_orientation(if fullscreen {
                    gtk::Orientation::Vertical
                } else {
                    gtk::Orientation::Horizontal
                });
                let (cover_min, cover_max, inset, gap, timeline_bottom) =
                    match (fullscreen, layout.size) {
                        (true, _) => (240, 360, 12, 12, 8),
                        (false, PlayerSize::Standard) => (56, 64, 8, 12, 6),
                        (false, PlayerSize::Compact) => (36, 40, 3, 6, 2),
                    };
                clamp.set_maximum_size(cover_max);
                cover.set_size_request(cover_min, cover_min);
                track_info_spacer.set_visible(fullscreen);
                track_info_box.set_valign(if fullscreen {
                    gtk::Align::Fill
                } else {
                    gtk::Align::Center
                });
                left_box.set_spacing(gap);
                content.set_child_spacing(gap);
                controls_box.set_spacing(gap / 2);
                fullscreen_button.set_icon_name(if fullscreen {
                    layout.restore_icon.as_ref()
                } else {
                    layout.fullscreen_icon.as_ref()
                });
                fullscreen_button.set_tooltip_text(Some(if fullscreen {
                    "Exit full-screen player (Esc)"
                } else {
                    "Full-screen player (F11)"
                }));
                fullscreen_button.set_visible(layout.show_fullscreen_button || fullscreen);
                quality.set_visible(layout.show_quality);
                title.set_xalign(if fullscreen { 0.5 } else { 0.0 });
                content.set_margin_top(inset);
                content.set_margin_bottom(inset);
                if layout.emphasize_play {
                    play_button.add_css_class("player-primary");
                } else {
                    play_button.remove_css_class("player-primary");
                }
                if timeline_below {
                    if progress_box.parent().as_ref() == Some(playback_box.upcast_ref()) {
                        playback_box.remove(&progress_box);
                        bar.append(&progress_box);
                    }
                    progress_box.set_margin_start(16);
                    progress_box.set_margin_end(16);
                    progress_box.set_margin_bottom(timeline_bottom);
                } else if progress_box.parent().as_ref() == Some(bar.upcast_ref()) {
                    bar.remove(&progress_box);
                    playback_box.append(&progress_box);
                    progress_box.set_margin_start(0);
                    progress_box.set_margin_end(0);
                    progress_box.set_margin_bottom(0);
                }
            }
        };
        layout(window, appearance.player_layout());
        appearance.connect_player_layout_changed({
            let window = window.downgrade();
            let layout = layout.clone();
            move |options| {
                if let Some(window) = window.upgrade() {
                    layout(&window, options);
                }
            }
        });
        window.connect_fullscreened_notify({
            let appearance = Rc::downgrade(appearance);
            move |window| {
                if let Some(appearance) = appearance.upgrade() {
                    layout(window, appearance.player_layout());
                }
            }
        });

        Self {
            revealer,
            artwork_request: Rc::new(RefCell::new(None)),
            quality,
            track_title_label: title_label,
            subtitle_box,
            cover,
            play_button,
            progress_scale,
            progress_current_label,
            progress_total_label,
            connect_button,
            available_devices,
            on_open_album,
            on_open_artist,
            on_open_playlist,
            volume_scale,
            setting_volume_from_backend,
        }
    }

    pub fn set_volume(&self, volume: f32) {
        let volume = f64::from(volume.clamp(0.0, 1.0));

        if (self.volume_scale.value() - volume).abs() < 0.001 {
            return;
        }

        self.setting_volume_from_backend.set(true);
        self.volume_scale.set_value(volume);
        self.setting_volume_from_backend.set(false);
    }

    pub fn set_output_devices(&self, available_devices: Vec<SharedPlaybackDevice>) {
        let has_devices = !available_devices.is_empty();

        *self.available_devices.borrow_mut() = available_devices;
        self.connect_button.set_visible(has_devices);
    }

    pub fn update(&self, tracklist: &Tracklist) {
        let Some(track) = tracklist.current_track() else {
            self.update_artwork(None);
            self.track_title_label.set_text("");
            self.track_title_label.set_tooltip_text(None);
            while let Some(child) = self.subtitle_box.first_child() {
                self.subtitle_box.remove(&child);
            }
            self.quality.set_label("");
            self.quality.set_tooltip_text(None);
            self.progress_scale.set_range(0.0, 1.0);
            self.progress_total_label.set_text(&format_time(0));
            self.update_progress(&Duration::ZERO);
            self.update_now_playing_button_icon(Status::Paused);
            self.revealer.set_reveal_child(false);
            return;
        };

        let make_label = |text: &str| {
            gtk::Label::builder()
                .label(text)
                .tooltip_text(text)
                .max_width_chars(20)
                .ellipsize(gtk::pango::EllipsizeMode::End)
                .css_classes(vec!["dim-label"])
                .build()
        };

        let append_sep = || {
            let sep = make_label("·");
            self.subtitle_box.append(&sep);
        };

        let image = match tracklist.list_type() {
            TracklistType::Album(a) => a.image.as_ref().or(track.image.as_ref()),
            _ => track.image.as_ref(),
        }
        .cloned();

        self.track_title_label.set_text(&track.title);
        let tooltip = std::iter::once(Some(track.title.as_str()))
            .chain([
                track.artist_name.as_deref(),
                match tracklist.list_type() {
                    TracklistType::Album(album) => Some(album.title.as_str()),
                    _ => track.album_title.as_deref(),
                },
            ])
            .flatten()
            .collect::<Vec<_>>()
            .join("\n");
        self.track_title_label.set_tooltip_text(Some(&tooltip));

        while let Some(child) = self.subtitle_box.first_child() {
            self.subtitle_box.remove(&child);
        }

        match tracklist.list_type() {
            TracklistType::Album(album) => {
                let label = make_label(&album.title);
                let on_open = self.on_open_album.clone();
                let id = album.id.clone();

                let button = clickable_tile(&label.upcast(), move || {
                    on_open(AlbumHeaderInfo { id: id.clone() });
                });
                self.subtitle_box.append(&button);

                if let (Some(name), Some(artist_id)) = (&track.artist_name, track.artist_id) {
                    append_sep();
                    let label = make_label(name);
                    let on_open = self.on_open_artist.clone();

                    let button = clickable_tile(&label.upcast(), move || {
                        on_open(ArtistHeaderInfo { id: artist_id });
                    });
                    self.subtitle_box.append(&button);
                }
            }

            TracklistType::Playlist(playlist) => {
                let label = make_label(&playlist.title);
                let on_open = self.on_open_playlist.clone();
                let id = playlist.id;

                let button = clickable_tile(&label.upcast(), move || {
                    on_open(PlaylistHeaderInfo { id });
                });
                self.subtitle_box.append(&button);

                if let (Some(name), Some(artist_id)) = (&track.artist_name, track.artist_id) {
                    append_sep();
                    let label = make_label(name);
                    let on_open = self.on_open_artist.clone();

                    let button = clickable_tile(&label.upcast(), move || {
                        on_open(ArtistHeaderInfo { id: artist_id });
                    });
                    self.subtitle_box.append(&button);
                }
            }

            TracklistType::TopTracks(top) => {
                let label = make_label(&top.artist_name);
                let id = top.id;
                let on_open = self.on_open_artist.clone();
                let button = clickable_tile(&label.upcast(), move || {
                    on_open(ArtistHeaderInfo { id });
                });
                self.subtitle_box.append(&button);
            }

            TracklistType::Tracks => {
                if let (Some(title), Some(album_id)) = (&track.album_title, &track.album_id) {
                    let label = make_label(title);
                    let on_open = self.on_open_album.clone();
                    let id = album_id.clone();
                    let button = clickable_tile(&label.upcast(), move || {
                        on_open(AlbumHeaderInfo { id: id.clone() });
                    });
                    self.subtitle_box.append(&button);
                }

                if let (Some(name), Some(artist_id)) = (&track.artist_name, track.artist_id) {
                    if self.subtitle_box.first_child().is_some() {
                        append_sep();
                    }
                    let label = make_label(name);
                    let on_open = self.on_open_artist.clone();
                    let button = clickable_tile(&label.upcast(), move || {
                        on_open(ArtistHeaderInfo { id: artist_id });
                    });
                    self.subtitle_box.append(&button);
                }
            }
        }

        self.progress_scale
            .set_range(0.0, f64::from(track.duration_seconds.saturating_mul(1000)));
        self.progress_total_label
            .set_text(&format_time(track.duration_seconds));

        let mut available = Vec::new();
        if let Some(bits) = track.bit_depth.filter(|bits| *bits > 0) {
            available.push(format!("{bits} bit"));
        }
        if let Some(rate) = track
            .sampling_rate
            .filter(|rate| rate.is_finite() && *rate > 0.0)
        {
            available.push(format!("{rate} kHz"));
        }
        if available.is_empty() {
            self.quality.set_label("");
            self.quality.set_tooltip_text(None);
        } else {
            let catalog = format!("Catalog · {}", available.join(" / "));
            self.quality.set_label(&catalog);
            self.quality.set_tooltip_text(Some(&format!(
                "{catalog}\nThe audio output format is not reported."
            )));
        }
        self.update_artwork(image.as_deref());

        self.revealer.set_reveal_child(true);
    }

    fn update_artwork(&self, url: Option<&str>) {
        let url = url.filter(|url| !url.is_empty());
        let mut pending = self.artwork_request.borrow_mut();
        if pending.as_ref().is_some_and(|(loaded, request)| {
            Some(loaded.as_str()) == url && !request.is_cancelled()
        }) || (pending.is_none() && url.is_none())
        {
            return;
        }
        if let Some((_, request)) = pending.take() {
            request.cancel();
        }
        self.cover.set_paintable(None::<&gdk::Paintable>);
        if let Some(url) = url {
            let request = gio::Cancellable::new();
            load_picture(url, &self.cover, &request);
            *pending = Some((url.to_owned(), request));
        }
    }

    pub fn update_progress(&self, position: &Duration) {
        if let Some(position_ms) = position.as_millis().to_f64() {
            self.progress_scale.set_value(position_ms);
        }

        if let Some(position_s) = position.as_secs().to_u32() {
            self.progress_current_label
                .set_text(&format_time(position_s));
        }
    }

    pub fn update_now_playing_button_icon(&self, status: Status) {
        let (icon, label) = match status {
            Status::Playing => ("media-playback-pause-symbolic", "Pause"),
            Status::Buffering => ("content-loading-symbolic", "Buffering"),
            Status::Paused => ("media-playback-start-symbolic", "Play"),
        };
        self.play_button.set_icon_name(icon);
        self.play_button.set_tooltip_text(Some(label));
        self.play_button
            .update_property(&[gtk::accessible::Property::Label(label)]);
    }
}

#[cfg(test)]
pub(super) fn set_fixture_cover(bar: &NowPlayingBar, cover: &gdk::MemoryTexture) {
    bar.cover.set_paintable(Some(cover));
}

#[cfg(test)]
pub(super) fn check_profile_switch_playback(bar: &NowPlayingBar) {
    assert_eq!(bar.track_title_label.text(), "Layout test");
    assert_eq!(
        bar.play_button.icon_name().as_deref(),
        Some("media-playback-pause-symbolic"),
    );
    assert_eq!(bar.play_button.tooltip_text().as_deref(), Some("Pause"));
    assert_eq!(bar.quality.label(), "Catalog · 24 bit / 96 kHz");
    assert_eq!(bar.progress_scale.value().to_bits(), 5000_f64.to_bits());
    assert_eq!(bar.volume_scale.value().to_bits(), 0.25_f64.to_bits());
    assert!(bar.revealer.reveals_child());
}

#[cfg(test)]
pub(super) fn check_player_layout(bar: &NowPlayingBar, timeline_below: bool) {
    assert_eq!(bar.quality.is_visible(), timeline_below);
    assert_eq!(
        bar.play_button.has_css_class("player-primary"),
        timeline_below
    );
    let timeline = bar.progress_scale.parent().unwrap();
    assert!(timeline.has_css_class("player-timeline"));
    assert_eq!(
        timeline.parent().unwrap().has_css_class("player-bar"),
        timeline_below
    );
}

#[cfg(test)]
pub(super) fn player_resize_widgets(bar: &NowPlayingBar) -> [&gtk::Widget; 3] {
    [
        bar.cover.upcast_ref(),
        bar.progress_scale.upcast_ref(),
        bar.play_button.upcast_ref(),
    ]
}

#[cfg(test)]
pub(super) fn check_compact_player(bar: &NowPlayingBar, compact: bool) {
    let expected = if compact { 36 } else { 56 };
    assert_eq!(bar.cover.height_request(), expected);
    assert_eq!(bar.cover.width_request(), expected);
    let title = bar.track_title_label.text();
    let tooltip = bar.track_title_label.tooltip_text();
    assert_eq!(
        tooltip
            .as_deref()
            .map(|text| text.lines().collect::<Vec<_>>()),
        Some(vec![title.as_str(); 3])
    );
    assert_eq!(bar.play_button.tooltip_text().as_deref(), Some("Pause"));
    assert!(gtk::test_accessible_has_property(
        &bar.play_button,
        gtk::AccessibleProperty::Label
    ));
    assert!(bar.play_button.is_focusable());
}

#[cfg(test)]
pub(super) fn check_playback_reset(bar: &NowPlayingBar) {
    let cancelled = gio::Cancellable::new();
    *bar.artwork_request.borrow_mut() =
        Some(("https://example.test/cover".into(), cancelled.clone()));
    let texture = gdk::MemoryTexture::new(
        1,
        1,
        gdk::MemoryFormat::R8g8b8a8,
        &glib::Bytes::from_static(&[12, 34, 56, 255]),
        4,
    );
    bar.cover.set_paintable(Some(&texture));
    assert!(!bar.track_title_label.text().is_empty());

    bar.update(&Tracklist::default());
    assert!(!bar.revealer.reveals_child());
    assert!(cancelled.is_cancelled());
    assert!(bar.cover.paintable().is_none());
    assert!(bar.track_title_label.text().is_empty());
    assert!(bar.subtitle_box.first_child().is_none());
    assert!(bar.quality.label().is_empty());
    assert_eq!(bar.progress_current_label.text().as_str(), format_time(0));
    assert_eq!(bar.progress_total_label.text().as_str(), format_time(0));
}
