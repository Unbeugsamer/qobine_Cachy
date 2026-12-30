use std::{
    cell::{Cell, RefCell},
    collections::HashSet,
    future::Future,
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
    audio_quality::QualityMenu,
    clickable_tile,
    design::{IconSet, PlayerLayout, PlayerSize, TimelinePlacement},
    format_time, load_picture,
    playlist_detail_page::PlaylistHeaderInfo,
};

mod metadata;
mod modes;
mod stage;
mod view;
use metadata::MetadataLabel;
use modes::PlaybackModes;
use view::NowPlayingView;

pub(super) const MAIN_WINDOW_MIN_WIDTH: i32 = 640;
pub(super) const MAIN_WINDOW_MIN_HEIGHT: i32 = 500;

#[derive(PartialEq, Eq)]
enum MetadataDestination {
    Album(String),
    Artist(u32),
    Playlist(u32),
}

#[derive(Default, PartialEq)]
struct Subtitle {
    collection: Option<(String, Option<MetadataDestination>)>,
    artist: Option<(String, Option<MetadataDestination>)>,
}

#[derive(Clone)]
pub struct NowPlayingBar {
    stack: gtk::Stack,
    modes: PlaybackModes,
    now_playing: NowPlayingView,
    pub(super) revealer: gtk::Revealer,
    track_title_label: gtk::Label,
    title_motion: MetadataLabel,
    playing_entry: Rc<Cell<Option<u64>>>,
    subtitle_box: gtk::Box,
    subtitle: Rc<RefCell<Subtitle>>,
    cover: gtk::Picture,
    artwork_request: Rc<RefCell<Option<(String, gio::Cancellable)>>>,
    quality: QualityMenu,
    play_button: gtk::Button,
    playback_status: Rc<Cell<Status>>,
    icons: Rc<Cell<IconSet>>,
    play_fade: Rc<dyn Fn()>,
    volume_scale: gtk::Scale,
    #[cfg(test)]
    inline_volume: gtk::Scale,
    #[cfg(test)]
    full_volume: gtk::Scale,
    #[cfg(test)]
    show_windowed_fixture: Rc<dyn Fn()>,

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
    pub fn new<F>(
        window: &adw::ApplicationWindow,
        workspace: &impl IsA<gtk::Widget>,
        appearance: &Rc<Appearance>,
        controls: &Controls,
        set_connect_active_device: UnboundedSender<SharedPlaybackDeviceId>,
        on_open_album: Rc<dyn Fn(AlbumHeaderInfo)>,
        on_open_artist: Rc<dyn Fn(ArtistHeaderInfo)>,
        on_open_playlist: Rc<dyn Fn(PlaylistHeaderInfo)>,
        volume: f32,
        request_favorite: impl Fn(u32, bool) -> F + 'static,
    ) -> Self
    where
        F: Future<Output = bool> + 'static,
    {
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

        let track_info_box = gtk::Box::builder()
            .orientation(gtk::Orientation::Vertical)
            .valign(gtk::Align::Center)
            .build();

        let title_motion = MetadataLabel::new(&title_label);
        track_info_box.append(&title_motion);
        track_info_box.append(&subtitle_box);

        let quality = QualityMenu::new(controls);
        track_info_box.append(&quality.button);

        let connect_button = gtk::MenuButton::builder()
            .icon_name("audio-speakers-symbolic")
            .tooltip_text("Select output device")
            .css_classes(vec!["flat"])
            .visible(false)
            .valign(gtk::Align::Center)
            .build();
        connect_button.update_property(&[gtk::accessible::Property::Label("Select output device")]);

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
            move |popover| {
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
                    let row_popover = popover.downgrade();

                    row.connect_activated(move |_| {
                        let _ = row_sender.send(row_device.id.clone());
                        if let Some(popover) = row_popover.upgrade() {
                            popover.popdown();
                        }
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

        let volume_adjustment = gtk::Adjustment::new(f64::from(volume), 0.0, 1.0, 0.05, 0.10, 0.0);
        let volume_slider = |width| {
            let slider = gtk::Scale::builder()
                .adjustment(&volume_adjustment)
                .orientation(gtk::Orientation::Horizontal)
                .draw_value(false)
                .width_request(width)
                .valign(gtk::Align::Center)
                .build();
            slider.update_property(&[gtk::accessible::Property::Label("App volume")]);
            slider
        };
        let volume_scale = volume_slider(120);
        let inline_volume = volume_slider(84);
        let quality_caption = quality.caption.clone();
        let quality_button = quality.button.clone();
        window.connect_realize(glib::clone!(
            #[weak]
            inline_volume,
            #[weak]
            volume_button,
            #[weak]
            quality_caption,
            #[weak]
            quality_button,
            move |window| {
                if let Some(surface) = window.surface() {
                    surface.connect_layout(glib::clone!(
                        #[weak]
                        inline_volume,
                        #[weak]
                        volume_button,
                        #[weak]
                        window,
                        #[weak]
                        quality_caption,
                        #[weak]
                        quality_button,
                        move |_, width, _| {
                            set_inline_volume_width(
                                &inline_volume,
                                width,
                                window.has_css_class("glass-family"),
                            );
                            if window.has_css_class("fusion-style")
                                && !quality_button.has_css_class("quality-stage")
                            {
                                let compact = !quality_button.has_css_class("quality-caption");
                                let inline =
                                    super::fusion::player::show_inline_volume(compact, width);
                                inline_volume.set_visible(inline);
                                volume_button.set_visible(!inline);
                            }
                            super::audio_quality::size_caption(
                                &quality_caption,
                                width,
                                !quality_button.has_css_class("quality-caption"),
                                quality_button.has_css_class("quality-stage"),
                            );
                        }
                    ));
                }
            }
        ));
        let full_volume = volume_slider(180);
        full_volume.set_halign(gtk::Align::Center);

        let describe_volume = {
            let volume_button = volume_button.downgrade();
            let scales = [
                volume_scale.downgrade(),
                inline_volume.downgrade(),
                full_volume.downgrade(),
            ];
            move |value: f64| {
                let label = format!("App volume · {:.0}%", value * 100.0);
                if let Some(button) = volume_button.upgrade() {
                    let icon = if value <= 0.0 {
                        "audio-volume-muted-symbolic"
                    } else if value < 0.33 {
                        "audio-volume-low-symbolic"
                    } else if value < 0.66 {
                        "audio-volume-medium-symbolic"
                    } else {
                        "audio-volume-high-symbolic"
                    };
                    button.set_icon_name(icon);
                    button.set_tooltip_text(Some(&label));
                    button.update_property(&[gtk::accessible::Property::Label(&label)]);
                }
                for scale in scales.iter().filter_map(glib::WeakRef::upgrade) {
                    scale.set_tooltip_text(Some(&label));
                }
            }
        };
        describe_volume(volume_adjustment.value());
        volume_adjustment.connect_value_changed({
            let controls = controls.clone();
            let updating = setting_volume_from_backend.clone();
            move |adjustment| {
                let value = adjustment.value();
                if !updating.get() {
                    controls.set_volume(value.to_f32().unwrap_or(1.0));
                }
                describe_volume(value);
            }
        });
        let volume_box = gtk::Box::builder()
            .margin_top(12)
            .margin_bottom(12)
            .margin_start(12)
            .margin_end(12)
            .build();
        volume_box.append(&volume_scale);
        let volume_popover = gtk::Popover::builder().child(&volume_box).build();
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
        prev_button.update_property(&[gtk::accessible::Property::Label("Previous track")]);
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
        next_button.update_property(&[gtk::accessible::Property::Label("Next track")]);
        next_button.connect_clicked(move |_| controls_next.next());

        let transport = gtk::Box::new(gtk::Orientation::Horizontal, 2);
        let playback_status = Rc::new(Cell::new(Status::Paused));
        let icons = Rc::new(Cell::new(IconSet::System));
        let play_fade = Rc::new(super::frosted::fade(&play_button, 0.48, 150));
        transport.append(&prev_button);
        transport.append(&play_button);
        transport.append(&next_button);

        let output = gtk::Box::new(gtk::Orientation::Horizontal, 2);
        output.add_css_class("player-output-group");
        output.set_halign(gtk::Align::End);
        output.set_valign(gtk::Align::Center);
        output.append(&inline_volume);
        output.append(&volume_button);
        output.append(&connect_button);
        let modes = PlaybackModes::new(controls);
        transport.prepend(&modes.stage_shuffle);
        transport.append(&modes.stage_repeat);
        output.append(&modes.button);
        let queue_button = gtk::Button::builder()
            .icon_name("view-list-ordered-symbolic")
            .tooltip_text("Open playback queue")
            .action_name("win.show-queue")
            .css_classes(["flat"])
            .build();
        queue_button.update_property(&[gtk::accessible::Property::Label("Open playback queue")]);
        output.append(&queue_button);
        controls_box.append(&transport);

        let fullscreen_button = gtk::Button::builder()
            .icon_name("view-fullscreen-symbolic")
            .tooltip_text("Now Playing (F11)")
            .action_name("win.player-fullscreen")
            .css_classes(["flat"])
            .build();
        fullscreen_button.update_property(&[gtk::accessible::Property::Label("Now Playing")]);
        output.append(&fullscreen_button);

        let time_attributes = gtk::pango::AttrList::new();
        time_attributes.insert(gtk::pango::AttrFontFeatures::new("tnum=1"));
        let progress_current_label = gtk::Label::builder()
            .label("0:00")
            .css_classes(vec!["dim-label"])
            .width_chars(7)
            .max_width_chars(7)
            .ellipsize(gtk::pango::EllipsizeMode::End)
            .attributes(&time_attributes)
            .xalign(1.0)
            .valign(gtk::Align::Center)
            .build();

        let progress_total_label = gtk::Label::builder()
            .label("0:00")
            .css_classes(vec!["dim-label"])
            .width_chars(7)
            .max_width_chars(7)
            .ellipsize(gtk::pango::EllipsizeMode::End)
            .attributes(&time_attributes)
            .xalign(0.0)
            .valign(gtk::Align::Center)
            .build();

        let progress_scale = gtk::Scale::builder()
            .orientation(gtk::Orientation::Horizontal)
            .hexpand(true)
            .width_request(80)
            .draw_value(false)
            .tooltip_text("Playback position")
            .valign(gtk::Align::Center)
            .build();
        progress_scale.update_property(&[gtk::accessible::Property::Label("Playback position")]);

        progress_scale.adjustment().set_step_increment(5_000.0);
        progress_scale.adjustment().set_page_increment(15_000.0);
        let controls_seek = controls.clone();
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
        let placeholder = gtk::Image::from_icon_name("audio-x-generic-symbolic");
        placeholder.add_css_class("dim-label");
        placeholder.set_can_target(false);
        cover.connect_paintable_notify({
            let placeholder = placeholder.downgrade();
            move |cover| {
                if let Some(placeholder) = placeholder.upgrade() {
                    placeholder.set_visible(cover.paintable().is_none());
                }
            }
        });
        let artwork = gtk::Overlay::builder().child(&cover).build();
        artwork.add_overlay(&placeholder);
        let artwork_aspect = gtk::AspectFrame::builder()
            .ratio(1.0)
            .obey_child(false)
            .child(&artwork)
            .build();
        let clamp = adw::Clamp::builder()
            .child(&artwork_aspect)
            .maximum_size(70)
            .build();

        let cover_frame = gtk::Frame::builder()
            .child(&clamp)
            .valign(gtk::Align::Center)
            .css_classes(["player-cover-frame"])
            .build();

        let progress_box = gtk::Box::builder()
            .orientation(gtk::Orientation::Horizontal)
            .spacing(2)
            .width_request(120)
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
            .css_classes(["player-control-group"])
            .build();

        playback_box.append(&controls_box);
        playback_box.append(&playback_spacer);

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
        let artwork_layout = gtk::Box::builder()
            .orientation(gtk::Orientation::Horizontal)
            .hexpand(true)
            .css_classes(["stage-columns"])
            .build();
        // The metadata viewport has no natural height of its own. The
        // square cover therefore determines the centered row's height even
        // when a long title needs to scroll inside its own column.
        let stage_text = gtk::Viewport::new(None::<&gtk::Adjustment>, None::<&gtk::Adjustment>);
        let artwork_text = gtk::ScrolledWindow::builder()
            .hscrollbar_policy(gtk::PolicyType::Never)
            .vscrollbar_policy(gtk::PolicyType::Automatic)
            .hexpand(true)
            .focusable(true)
            .css_classes(["stage-metadata-viewport"])
            .child(&stage_text)
            .build();
        let metadata_column = adw::Bin::new();
        metadata_column.set_layout_manager(Some(glib::Object::new::<stage::MetadataLayout>()));
        metadata_column.set_child(Some(&artwork_text));
        title_label.connect_label_notify(glib::clone!(
            #[weak]
            artwork_text,
            move |_| {
                let scroll = artwork_text.vadjustment();
                scroll.set_value(scroll.lower());
            }
        ));

        let metadata = gtk::ScrolledWindow::builder()
            .hscrollbar_policy(gtk::PolicyType::External)
            .vscrollbar_policy(gtk::PolicyType::Never)
            .propagate_natural_width(false)
            .min_content_width(92)
            .hexpand(true)
            .child(&track_info_box)
            .build();
        left_box.append(&cover_frame);
        let text_column = gtk::Box::builder()
            .orientation(gtk::Orientation::Vertical)
            .spacing(16)
            .hexpand(true)
            .valign(gtk::Align::Center)
            .build();
        text_column.append(&metadata);
        left_box.append(&text_column);

        content.append(&left_box);
        content.append(&playback_box);
        let output_slot = gtk::Box::new(gtk::Orientation::Vertical, 0);
        output_slot.set_valign(gtk::Align::Center);
        output.set_hexpand(true);
        output_slot.append(&output);
        content.append(&output_slot);
        let balance = gtk::SizeGroup::new(gtk::SizeGroupMode::None);
        balance.add_widget(&left_box);
        balance.add_widget(&output_slot);

        let separator = gtk::Separator::builder()
            .orientation(gtk::Orientation::Horizontal)
            .build();

        let bar = gtk::Box::builder()
            .orientation(gtk::Orientation::Vertical)
            .css_classes([
                "view",
                "player-bar",
                "player-controls",
                "design-control-group",
            ])
            .build();

        bar.append(&separator);
        bar.append(&content);
        let console = super::fusion::player::Console::new();
        bar.append(&console.body);

        let player_clamp = adw::Clamp::builder().child(&bar).build();
        let revealer = gtk::Revealer::builder()
            .child(&player_clamp)
            .css_classes(["player-metadata-bar"])
            .reveal_child(false)
            .halign(gtk::Align::Fill)
            .valign(gtk::Align::End)
            .hexpand(true)
            .vexpand(false)
            .build();

        artwork_layout.set_layout_manager(Some(stage::StageColumns::new(&text_column)));
        title_label.connect_label_notify(glib::clone!(
            #[weak]
            artwork_layout,
            move |_| artwork_layout.queue_resize()
        ));
        let now_playing = NowPlayingView::new(controls, &cover, &artwork_layout, request_favorite);
        let set_stage_size = glib::clone!(
            #[weak(rename_to = cover_clamp)]
            clamp,
            #[weak(rename_to = content_clamp)]
            now_playing.clamp,
            move |viewport: &adw::BreakpointBin| {
                let wide = viewport.current_breakpoint().is_some();
                let (content, threshold, artwork) = if wide {
                    super::frosted::STAGE_WIDE_SIZES
                } else {
                    super::frosted::STAGE_SIZES
                };
                content_clamp.set_maximum_size(content);
                content_clamp.set_tightening_threshold(threshold);
                cover_clamp.set_maximum_size(artwork);
            }
        );
        now_playing
            .stage_viewport
            .connect_current_breakpoint_notify(glib::clone!(
                #[weak(rename_to = footer)]
                now_playing.footer_shell,
                #[strong]
                set_stage_size,
                move |viewport| {
                    if footer.is_visible() {
                        set_stage_size(viewport);
                    }
                }
            ));
        now_playing.stage_queue.watch_menu(&modes.button);
        now_playing.root.set_child(Some(&appearance.backdrop()));
        stage::player_material(
            &now_playing.footer_shell,
            &now_playing.stage_input,
            &connect_button,
            &progress_scale,
            &full_volume,
        );
        track_info_box.insert_child_after(&now_playing.details, Some(&subtitle_box));
        let workspace_column = adw::ToolbarView::new();
        workspace_column.add_css_class("player-toolbar-view");
        // Keep usable space above the player, including after a small size is requested at startup.
        workspace_column.set_size_request(MAIN_WINDOW_MIN_WIDTH, MAIN_WINDOW_MIN_HEIGHT);
        workspace_column.set_content(Some(workspace));
        workspace_column.add_bottom_bar(&revealer);
        super::frosted::underlay_toolbar(&workspace_column, workspace, false);
        // The layout is sized by the actual workspace, not by the decoration.
        let normal = gtk::Overlay::builder()
            .child(&appearance.backdrop())
            .build();
        normal.add_overlay(&workspace_column);
        normal.set_measure_overlay(&workspace_column, true);
        let stack = gtk::Stack::builder()
            .hhomogeneous(false)
            .vhomogeneous(false)
            .build();
        stack.add_child(&normal);
        stack.add_child(&now_playing.root);

        let open = Rc::new(Cell::new(false));
        let layout = Rc::new(RefCell::new(appearance.player_layout()));
        let apply_layout = {
            let full = now_playing.body.clone();
            let full_transport = now_playing.transport.clone();
            let full_actions = now_playing.actions.clone();
            let full_clamp = now_playing.clamp.clone();
            let stage = now_playing.clone();
            let stage_shuffle = modes.stage_shuffle.clone();
            let stage_repeat = modes.stage_repeat.clone();
            let footer_transport = now_playing.footer_transport.clone();
            let footer_actions = now_playing.footer_actions.clone();
            let fullscreen_queue = now_playing.queue_button().clone();
            let details = now_playing.details.clone();
            let cover = cover.clone();
            let quality = quality.clone();
            let play = play_button.clone();
            let title = title_label.clone();
            let subtitle = subtitle_box.clone();
            let connect_button = connect_button.clone();
            let modes_button = modes.button.clone();
            let inline_volume = inline_volume.clone();
            let full_volume = full_volume.clone();
            let icons = icons.clone();
            let playback_status = playback_status.clone();
            let window = window.downgrade();
            move |fullscreen: bool, layout: &PlayerLayout| {
                let compact = layout.size == PlayerSize::Compact && !fullscreen;
                let floating_full = fullscreen && layout.floating;
                let fusion =
                    !fullscreen && layout.composition == super::design::PlayerComposition::Console;
                let (cover_min, cover_max, inset, gap) = if floating_full {
                    (120, 486, 12, 24)
                } else if fullscreen {
                    (120, 450, 16, 12)
                } else if fusion {
                    let cover = if compact { 38 } else { 54 };
                    (cover, cover, 4, 9)
                } else if layout.floating && compact {
                    (38, 38, 5, 8)
                } else if layout.floating {
                    super::frosted::PLAYER_STANDARD
                } else if compact {
                    (32, 32, 3, 6)
                } else {
                    (56, 56, 8, 12)
                };

                // Sharing these three groups preserves controls, focusability and
                // artwork. Only explicit view/size/profile changes can move them.
                let focus = (!fullscreen && fusion != console.body.is_visible())
                    .then(|| {
                        window
                            .upgrade()
                            .and_then(|window| gtk::prelude::GtkWindowExt::focus(&window))
                    })
                    .flatten();
                // Park the groups in the integrated host before mounting the stage.
                if !fusion {
                    console.arrange(false, &content, &left_box, &playback_box, &output_slot);
                }
                let into_full = fullscreen && left_box.parent().as_ref() != Some(full.upcast_ref());
                let into_bar = !fullscreen && left_box.parent().as_ref() == Some(full.upcast_ref());
                if into_full || into_bar {
                    volume_button.popdown();
                    connect_button.popdown();
                    modes_button.popdown();
                }
                if into_full {
                    content.remove(&left_box);
                    playback_box.remove(&controls_box);
                    output_slot.remove(&output);
                    full.prepend(&left_box);
                    full_transport.prepend(&controls_box);
                } else if into_bar {
                    full.remove(&left_box);
                    full_transport.remove(&controls_box);
                    full_actions.remove(&output);
                    if full_volume.parent().as_ref() == Some(stage.footer_volume.upcast_ref()) {
                        stage.footer_volume.remove(&full_volume);
                    } else {
                        full_actions.remove(&full_volume);
                    }
                    content.prepend(&left_box);
                    output_slot.append(&output);
                    playback_box.prepend(&controls_box);
                }
                let artwork_wrapped = artwork_layout.parent().is_some();
                if floating_full && !artwork_wrapped {
                    left_box.remove(&cover_frame);
                    left_box.remove(&text_column);
                    artwork_layout.append(&cover_frame);
                    stage_text.set_child(Some(&text_column));
                    artwork_layout.append(&metadata_column);
                    left_box.append(&artwork_layout);
                } else if !floating_full && artwork_wrapped {
                    artwork_layout.remove(&cover_frame);
                    stage_text.set_child(None::<&gtk::Widget>);
                    artwork_layout.remove(&metadata_column);
                    left_box.remove(&artwork_layout);
                    left_box.append(&cover_frame);
                    left_box.append(&text_column);
                }
                if fusion {
                    console.arrange(true, &content, &left_box, &playback_box, &output_slot);
                    bar.add_css_class("fusion-player");
                } else {
                    bar.remove_css_class("fusion-player");
                }
                let destination: &gtk::Widget = if fullscreen {
                    full_transport.upcast_ref()
                } else if fusion {
                    playback_box.upcast_ref()
                } else if compact {
                    content.upcast_ref()
                } else if layout.timeline == TimelinePlacement::Below {
                    bar.upcast_ref()
                } else {
                    playback_box.upcast_ref()
                };
                if progress_box.parent().as_ref() != Some(destination) {
                    if let Some(parent) = progress_box.parent() {
                        if parent == content {
                            content.remove(&progress_box);
                        } else if let Ok(parent) = parent.downcast::<gtk::Box>() {
                            parent.remove(&progress_box);
                        }
                    }
                    if let Some(destination) = destination.downcast_ref::<adw::WrapBox>() {
                        destination.insert_child_after(&progress_box, Some(&playback_box));
                    } else if let Some(destination) = destination.downcast_ref::<gtk::Box>() {
                        destination.append(&progress_box);
                    }
                }

                if into_full {
                    full_actions.append(&full_volume);
                    full_actions.append(&output);
                }
                let transport_parent = if floating_full {
                    &footer_transport
                } else {
                    &full
                };
                stage.set_stage(floating_full, &text_column);
                stage.footer_shell.set_visible(floating_full);
                stage_shuffle.set_visible(floating_full);
                stage_repeat.set_visible(floating_full);
                if floating_full {
                    if full_volume.parent().as_ref() == Some(full_actions.upcast_ref()) {
                        full_actions.remove(&full_volume);
                        stage.footer_volume.append(&full_volume);
                    }
                    if modes_button.parent().as_ref() == Some(output.upcast_ref()) {
                        modes_button.popdown();
                        output.remove(&modes_button);
                        stage.stage_queue.tools.append(&modes_button);
                    }
                } else {
                    if full_volume.parent().as_ref() == Some(stage.footer_volume.upcast_ref()) {
                        stage.footer_volume.remove(&full_volume);
                        full_actions.prepend(&full_volume);
                    }
                    if modes_button.parent().as_ref() == Some(stage.stage_queue.tools.upcast_ref())
                    {
                        modes_button.popdown();
                        stage.stage_queue.tools.remove(&modes_button);
                        output.insert_child_after(&modes_button, Some(&connect_button));
                    }
                }
                full_volume.set_width_request(if floating_full { 76 } else { 180 });
                full_transport.set_hexpand(floating_full);
                if full_transport.parent().as_ref() != Some(transport_parent.upcast_ref()) {
                    if let Some(parent) = full_transport.parent().and_downcast::<gtk::Box>() {
                        parent.remove(&full_transport);
                    }
                    if floating_full {
                        footer_transport.append(&full_transport);
                    } else {
                        full.insert_child_after(
                            &full_transport,
                            if fullscreen { Some(&left_box) } else { None },
                        );
                    }
                }
                let actions_parent = if floating_full {
                    &footer_actions
                } else {
                    &full
                };
                if full_actions.parent().as_ref() != Some(actions_parent.upcast_ref()) {
                    if let Some(parent) = full_actions.parent().and_downcast::<gtk::Box>() {
                        parent.remove(&full_actions);
                    }
                    actions_parent.append(&full_actions);
                }
                if !floating_full {
                    full_clamp.set_maximum_size(680);
                    full_clamp.set_tightening_threshold(500);
                }
                full_actions.set_orientation(if floating_full {
                    gtk::Orientation::Horizontal
                } else {
                    gtk::Orientation::Vertical
                });
                full_actions.set_halign(if floating_full {
                    gtk::Align::Start
                } else {
                    gtk::Align::Center
                });
                full_transport.set_spacing(if floating_full { 8 } else { 16 });
                // In Frosted the wrapped text scrolls in the artwork column.
                // The normal bar keeps its own fixed sizing viewport.
                if floating_full && metadata.child().is_some() {
                    metadata.set_child(None::<&gtk::Widget>);
                    metadata.set_visible(false);
                    text_column.prepend(&track_info_box);
                } else if !floating_full && metadata.child().is_none() {
                    text_column.remove(&track_info_box);
                    metadata.set_child(Some(&track_info_box));
                    metadata.set_visible(true);
                }
                text_column.set_valign(if floating_full {
                    gtk::Align::Start
                } else {
                    gtk::Align::Center
                });
                text_column.set_spacing(if floating_full { 12 } else { 16 });
                metadata.set_propagate_natural_width(fullscreen && !floating_full);
                metadata.set_min_content_width(if floating_full {
                    92
                } else if fusion {
                    96
                } else if layout.floating && !fullscreen {
                    if compact { 112 } else { 132 }
                } else {
                    92
                });
                let player_width = if fusion { 2720 } else { i32::MAX };
                player_clamp.set_maximum_size(player_width);
                player_clamp.set_tightening_threshold(player_width);
                let balanced = layout.floating && !fullscreen && !compact && !fusion;
                balance.set_mode(if balanced {
                    gtk::SizeGroupMode::Horizontal
                } else {
                    gtk::SizeGroupMode::None
                });
                output_slot.set_hexpand(balanced);
                if balanced {
                    bar.add_css_class("frosted-standard");
                } else {
                    bar.remove_css_class("frosted-standard");
                }
                let compact_quality = !fullscreen && (compact || !layout.show_quality);
                let quality_slot = if compact_quality {
                    &output
                } else if balanced || fusion {
                    &output_slot
                } else {
                    &track_info_box
                };
                if quality.button.parent().as_ref() != Some(quality_slot.upcast_ref()) {
                    quality.button.popdown();
                    if let Some(parent) = quality.button.parent().and_downcast::<gtk::Box>() {
                        parent.remove(&quality.button);
                    }
                    if balanced || fusion {
                        quality_slot.prepend(&quality.button);
                    } else {
                        quality_slot.append(&quality.button);
                    }
                }
                let width = window.upgrade().map_or(0, |window| window.width());
                quality.set_presentation(compact_quality, fullscreen, width);
                quality.button.set_halign(if balanced || fusion {
                    gtk::Align::End
                } else if fullscreen && !floating_full {
                    gtk::Align::Center
                } else {
                    gtk::Align::Start
                });
                playback_box.set_width_request(if balanced { 264 } else { -1 });
                player_clamp.set_margin_top(if layout.floating { 6 } else { 0 });
                player_clamp.set_margin_bottom(if layout.floating { 13 } else { 0 });
                bar.set_margin_start(if layout.floating {
                    super::frosted::EDGE_INSET
                } else {
                    0
                });
                bar.set_margin_end(if layout.floating {
                    super::frosted::EDGE_INSET
                } else {
                    0
                });
                output.set_hexpand(!fullscreen);
                output.set_halign(if fullscreen {
                    gtk::Align::Center
                } else {
                    gtk::Align::End
                });
                let inline = if fusion {
                    super::fusion::player::show_inline_volume(compact, width)
                } else {
                    !compact && !fullscreen
                };
                inline_volume.set_visible(inline);
                set_inline_volume_width(&inline_volume, width, layout.floating);
                volume_button.set_visible(if fusion { !inline } else { compact });
                left_box.set_orientation(if fullscreen && !floating_full {
                    gtk::Orientation::Vertical
                } else {
                    gtk::Orientation::Horizontal
                });
                cover_frame.set_hexpand(fullscreen);
                cover_frame.set_valign(if floating_full {
                    gtk::Align::Start
                } else {
                    gtk::Align::Center
                });
                // Keep artwork loads and changes of texture aspect ratio out of
                // the horizontal size request in the normal and compact bars.
                cover.set_content_fit(if fullscreen && !floating_full {
                    gtk::ContentFit::Contain
                } else {
                    gtk::ContentFit::Cover
                });
                if floating_full {
                    set_stage_size(&stage.stage_viewport);
                } else {
                    clamp.set_maximum_size(cover_max);
                }
                cover.set_size_request(cover_min, cover_min);
                placeholder.set_pixel_size(if fullscreen { 64 } else { 20 });
                left_box.set_spacing(gap);
                content.set_child_spacing(gap);
                controls_box.set_spacing(gap / 2);
                controls_box.set_valign(gtk::Align::Center);
                title.set_wrap(fullscreen);
                title.set_wrap_mode(gtk::pango::WrapMode::WordChar);
                title.set_ellipsize(if floating_full {
                    gtk::pango::EllipsizeMode::None
                } else {
                    gtk::pango::EllipsizeMode::End
                });
                title.set_lines(if floating_full {
                    -1
                } else if fullscreen {
                    2
                } else {
                    1
                });
                title.set_max_width_chars(if fullscreen { 48 } else { 30 });
                title.set_xalign(if fullscreen && !floating_full {
                    0.5
                } else {
                    0.0
                });
                if fullscreen {
                    title.remove_css_class("title-3");
                    title.add_css_class("title-1");
                } else {
                    title.remove_css_class("title-1");
                    title.add_css_class("title-3");
                }
                title.set_justify(if fullscreen && !floating_full {
                    gtk::Justification::Center
                } else {
                    gtk::Justification::Left
                });
                subtitle.set_visible(!fullscreen);
                prioritize_artist(&subtitle, layout.floating);
                details.set_visible(fullscreen && !details.text().is_empty());
                details.set_lines(if floating_full { 5 } else { 3 });
                details.set_xalign(if floating_full { 0.0 } else { 0.5 });
                details.set_justify(if floating_full {
                    gtk::Justification::Left
                } else {
                    gtk::Justification::Center
                });
                fullscreen_button.set_icon_name(&layout.fullscreen_icon);
                icons.set(layout.icons);
                stage.set_icons(layout.icons);
                prev_button.set_icon_name(layout.icons.icon("media-skip-backward-symbolic"));
                next_button.set_icon_name(layout.icons.icon("media-skip-forward-symbolic"));
                queue_button.set_icon_name(layout.icons.icon("view-list-ordered-symbolic"));
                fullscreen_queue.set_icon_name(layout.icons.icon("view-list-ordered-symbolic"));
                stage
                    .stage_queue
                    .toggle
                    .set_icon_name(layout.icons.icon("view-list-ordered-symbolic"));
                play.set_icon_name(
                    layout
                        .icons
                        .icon(play_presentation(playback_status.get()).0),
                );
                fullscreen_button.set_visible(!fullscreen);
                queue_button.set_visible(!fullscreen);
                content.set_margin_top(inset);
                content.set_margin_bottom(inset);
                content.set_margin_start(if layout.floating { 10 } else { 12 });
                content.set_margin_end(if layout.floating { 10 } else { 12 });
                separator.set_visible(!layout.floating);
                if layout.emphasize_play {
                    play.add_css_class("player-primary");
                } else {
                    play.remove_css_class("player-primary");
                }
                let below = !fullscreen && !compact && layout.timeline == TimelinePlacement::Below;
                progress_box.set_hexpand(true);
                playback_box.set_hexpand(!fullscreen && !compact && !fusion);
                left_box.set_hexpand(true);
                if compact && fusion {
                    bar.add_css_class("fusion-player-compact");
                } else {
                    bar.remove_css_class("fusion-player-compact");
                }
                if let Some(focus) = focus.filter(gtk::Widget::is_mapped) {
                    focus.grab_focus();
                }
                progress_box.set_margin_start(if below { 16 } else { 0 });
                progress_box.set_margin_end(if below { 16 } else { 0 });
                progress_box.set_margin_bottom(if below { 6 } else { 0 });
                playback_box.set_valign(if fusion {
                    gtk::Align::Center
                } else {
                    gtk::Align::Fill
                });
                playback_spacer.set_visible(
                    !fusion && !compact && layout.timeline != TimelinePlacement::WithTransport,
                );
            }
        };
        apply_layout(false, &layout.borrow());
        appearance.connect_player_layout_changed({
            let open = open.clone();
            let layout = layout.clone();
            let apply = apply_layout.clone();
            move |options| {
                apply(open.get(), &options);
                layout.replace(options);
            }
        });

        let toggle = gio::SimpleAction::new("player-fullscreen", None);
        let leave = gio::SimpleAction::new("leave-player-fullscreen", None);
        toggle.set_enabled(false);
        leave.set_enabled(false);
        let previous_focus = Rc::new(gtk::glib::WeakRef::<gtk::Widget>::new());
        let requested = Rc::new(Cell::new(false));
        let show = {
            let stack = stack.downgrade();
            let normal = normal.downgrade();
            let full = now_playing.root.downgrade();
            let back = now_playing.back.downgrade();
            let queue_button = now_playing.queue_button().downgrade();
            let leave = leave.downgrade();
            move |window: &adw::ApplicationWindow, active: bool| {
                if open.replace(active) == active {
                    return;
                }
                let (Some(stack), Some(normal), Some(full)) =
                    (stack.upgrade(), normal.upgrade(), full.upgrade())
                else {
                    return;
                };
                if let Some(leave) = leave.upgrade() {
                    leave.set_enabled(active);
                }
                if active {
                    previous_focus.set(gtk::prelude::RootExt::focus(window).as_ref());
                    apply_layout(true, &layout.borrow());
                    stack.set_visible_child(&full);
                    if let Some(back) = back.upgrade() {
                        back.grab_focus();
                    }
                } else {
                    if let Some(queue_button) = queue_button.upgrade() {
                        queue_button.popdown();
                    }
                    apply_layout(false, &layout.borrow());
                    stack.set_visible_child(&normal);
                    if let Some(focus) = previous_focus.upgrade() {
                        focus.grab_focus();
                    }
                    previous_focus.set(None);
                }
            }
        };
        let request_leave = {
            let requested = requested.clone();
            let show = show.clone();
            move |window: &adw::ApplicationWindow| {
                let pending = requested.replace(false);
                if window.is_fullscreen() || pending {
                    window.unfullscreen();
                }
                if window.is_fullscreen() {
                    // The state notification can arrive before GTK commits
                    // its first fullscreen buffer. Retry after that frame if
                    // the user has not requested fullscreen again.
                    let requested = requested.clone();
                    window.add_tick_callback(move |window, _| {
                        let window = window.downgrade();
                        let requested = requested.clone();
                        glib::idle_add_local_once(move || {
                            if !requested.get()
                                && let Some(window) = window.upgrade()
                                && window.is_fullscreen()
                            {
                                window.unfullscreen();
                            }
                        });
                        glib::ControlFlow::Break
                    });
                } else {
                    show(window, false);
                }
            }
        };
        toggle.connect_activate({
            let window = window.downgrade();
            let stack = stack.downgrade();
            let full = now_playing.root.downgrade();
            let requested = requested.clone();
            let request_leave = request_leave.clone();
            let show = show.clone();
            // The desktop acknowledges the window state asynchronously.
            // Swap the view on that acknowledgement, in the same GTK update.
            move |_, _| {
                if let (Some(window), Some(stack), Some(full)) =
                    (window.upgrade(), stack.upgrade(), full.upgrade())
                {
                    if requested.get() || stack.visible_child().as_ref() == Some(full.upcast_ref())
                    {
                        request_leave(&window);
                    } else {
                        requested.set(true);
                        if window.is_fullscreen() {
                            show(&window, true);
                        } else {
                            window.fullscreen();
                        }
                    }
                }
            }
        });
        leave.connect_activate({
            let window = window.downgrade();
            let request_leave = request_leave.clone();
            move |_, _| {
                if let Some(window) = window.upgrade() {
                    request_leave(&window);
                }
            }
        });
        #[cfg(test)]
        let show_windowed_fixture = {
            let window = window.downgrade();
            let show = show.clone();
            Rc::new(move || {
                if let Some(window) = window.upgrade() {
                    show(&window, true);
                }
            })
        };
        window.connect_fullscreened_notify({
            let show = show.clone();
            move |window| {
                if window.is_fullscreen() {
                    if requested.get() {
                        show(window, true);
                    }
                } else {
                    requested.set(false);
                    show(window, false);
                }
            }
        });
        window.add_action(&toggle);
        revealer.connect_reveal_child_notify({
            let window = window.downgrade();
            move |revealer| {
                toggle.set_enabled(revealer.reveals_child());
                if !revealer.reveals_child()
                    && let Some(window) = window.upgrade()
                {
                    request_leave(&window);
                }
            }
        });
        window.add_action(&leave);
        if let Some(app) = window.application() {
            app.set_accels_for_action("win.player-fullscreen", &["F11"]);
            app.set_accels_for_action("win.leave-player-fullscreen", &["Escape"]);
        }

        Self {
            stack,
            modes,
            now_playing,
            revealer,
            artwork_request: Rc::new(RefCell::new(None)),
            quality,
            track_title_label: title_label,
            title_motion,
            playing_entry: Rc::default(),
            subtitle_box,
            subtitle: Rc::default(),
            cover,
            play_button,
            playback_status,
            icons,
            play_fade,
            progress_scale,
            progress_current_label,
            progress_total_label,
            connect_button,
            available_devices,
            on_open_album,
            on_open_artist,
            on_open_playlist,
            volume_scale,
            #[cfg(test)]
            inline_volume,
            #[cfg(test)]
            full_volume,
            #[cfg(test)]
            show_windowed_fixture,
            setting_volume_from_backend,
        }
    }

    pub const fn widget(&self) -> &gtk::Stack {
        &self.stack
    }

    pub fn update_favorites(&self, tracks: &HashSet<u32>) {
        self.now_playing.update_favorites(tracks);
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
        self.modes.set_remote(
            available_devices
                .iter()
                .any(|device| device.active && !device.is_self),
        );

        *self.available_devices.borrow_mut() = available_devices;
        self.connect_button.set_visible(has_devices);
    }

    pub fn update(&self, tracklist: &Tracklist) {
        self.now_playing.update_queue(tracklist);
        self.modes.update(tracklist);
        let entry = tracklist.current_queue_id();
        let entry_changed = self.playing_entry.replace(entry) != entry;
        if entry_changed {
            self.title_motion.restart();
            for label in self.subtitle_labels() {
                label.restart();
            }
        }
        let Some(track) = tracklist.current_track() else {
            self.now_playing.set_track(None, None, None);
            self.update_artwork(None);
            self.track_title_label.set_text("");
            self.track_title_label.set_tooltip_text(None);
            self.update_subtitle(Subtitle::default());
            self.quality.set_catalog(None, "");
            self.progress_scale.set_range(0.0, 1.0);
            self.progress_total_label.set_text(&format_time(0));
            self.update_progress(&Duration::ZERO);
            self.update_now_playing_button_icon(Status::Paused);
            self.revealer.set_reveal_child(false);
            return;
        };

        let image = match tracklist.list_type() {
            TracklistType::Album(a) => a.image.as_ref().or(track.image.as_ref()),
            _ => track.image.as_ref(),
        }
        .cloned();

        if self.track_title_label.text() != track.title {
            self.track_title_label.set_text(&track.title);
        }
        let album = match tracklist.list_type() {
            TracklistType::Album(album) => Some(album.title.as_str()),
            _ => track.album_title.as_deref(),
        };
        let artist = track
            .artist_name
            .as_deref()
            .or(match tracklist.list_type() {
                TracklistType::TopTracks(top) => Some(top.artist_name.as_str()),
                _ => None,
            });
        self.now_playing.set_track(Some(track.id), artist, album);
        let mut tooltip = std::iter::once(Some(track.title.as_str()))
            .chain([artist, album])
            .flatten()
            .collect::<Vec<_>>()
            .join("\n");

        let collection = match tracklist.list_type() {
            TracklistType::Album(album) => Some((
                album.title.clone(),
                Some(MetadataDestination::Album(album.id.clone())),
            )),
            TracklistType::Playlist(playlist) => Some((
                playlist.title.clone(),
                Some(MetadataDestination::Playlist(playlist.id)),
            )),
            TracklistType::TopTracks(_) => None,
            TracklistType::Tracks => album.filter(|text| !text.is_empty()).map(|title| {
                (
                    title.to_owned(),
                    track.album_id.clone().map(MetadataDestination::Album),
                )
            }),
        };
        let artist_id = match tracklist.list_type() {
            TracklistType::TopTracks(top) => Some(top.id),
            _ => track.artist_id,
        };
        let artist = artist
            .filter(|text| !text.is_empty())
            .map(|name| (name.to_owned(), artist_id.map(MetadataDestination::Artist)));
        self.update_subtitle(Subtitle { collection, artist });

        self.progress_scale
            .set_range(0.0, f64::from(track.duration_seconds.saturating_mul(1000)));
        self.progress_total_label
            .set_text(&format_time(track.duration_seconds));
        if entry_changed {
            self.update_progress(&Duration::ZERO);
        }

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
        let catalog = if available.is_empty() {
            "Catalog · unavailable".into()
        } else {
            format!("Catalog · {}", available.join(" / "))
        };
        tooltip.push('\n');
        tooltip.push_str(&catalog);
        self.quality.set_catalog(Some(track.id), &catalog);
        self.track_title_label.set_tooltip_text(Some(&tooltip));
        self.update_artwork(image.as_deref());

        self.revealer.set_reveal_child(true);
    }

    fn update_subtitle(&self, subtitle: Subtitle) {
        if *self.subtitle.borrow() == subtitle {
            return;
        }
        while let Some(child) = self.subtitle_box.first_child() {
            self.subtitle_box.remove(&child);
        }
        for (is_artist, (text, destination)) in
            [(false, &subtitle.collection), (true, &subtitle.artist)]
                .into_iter()
                .filter_map(|(artist, item)| item.as_ref().map(|item| (artist, item)))
        {
            if self.subtitle_box.first_child().is_some() {
                self.subtitle_box.append(
                    &gtk::Label::builder()
                        .label("·")
                        .css_classes(["dim-label"])
                        .margin_start(3)
                        .margin_end(3)
                        .build(),
                );
            }
            let label = gtk::Label::builder()
                .label(text)
                .tooltip_text(text)
                .max_width_chars(20)
                .ellipsize(gtk::pango::EllipsizeMode::End)
                .xalign(0.0)
                .css_classes(["dim-label"])
                .build();
            match destination {
                Some(MetadataDestination::Album(id)) => {
                    let on_open = self.on_open_album.clone();
                    let id = id.clone();
                    self.subtitle_box.append(&metadata_link(&label, move || {
                        on_open(AlbumHeaderInfo::new(id.clone()));
                    }));
                }
                Some(MetadataDestination::Artist(id)) => {
                    let on_open = self.on_open_artist.clone();
                    let id = *id;
                    self.subtitle_box.append(&metadata_link(&label, move || {
                        on_open(ArtistHeaderInfo { id });
                    }));
                }
                Some(MetadataDestination::Playlist(id)) => {
                    let on_open = self.on_open_playlist.clone();
                    let id = *id;
                    self.subtitle_box.append(&metadata_link(&label, move || {
                        on_open(PlaylistHeaderInfo { id });
                    }));
                }
                None => self.subtitle_box.append(&MetadataLabel::new(&label)),
            }
            if is_artist && let Some(widget) = self.subtitle_box.last_child() {
                widget.add_css_class("player-subtitle-artist");
            }
        }
        let frosted = self
            .stack
            .root()
            .and_downcast::<adw::ApplicationWindow>()
            .is_some_and(|window| window.has_css_class("glass-family"));
        prioritize_artist(&self.subtitle_box, frosted);
        self.subtitle.replace(subtitle);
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
            load_picture(url, &self.cover, &request, super::ArtworkSize::Full);
            *pending = Some((url.to_owned(), request));
        }
    }

    fn subtitle_labels(&self) -> impl Iterator<Item = MetadataLabel> {
        std::iter::successors(self.subtitle_box.first_child(), WidgetExt::next_sibling).filter_map(
            |widget| {
                if let Some(button) = widget.downcast_ref::<gtk::Button>() {
                    button.child().and_downcast::<MetadataLabel>()
                } else {
                    widget.downcast::<MetadataLabel>().ok()
                }
            },
        )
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
        let (icon, label) = play_presentation(status);
        let icon = self.icons.get().icon(icon);
        if self.play_button.icon_name().as_deref() != Some(icon) {
            self.play_button.set_icon_name(icon);
            (self.play_fade)();
        }
        self.playback_status.set(status);
        self.play_button.set_tooltip_text(Some(label));
        self.play_button
            .update_property(&[gtk::accessible::Property::Label(label)]);
    }
}

#[cfg(test)]
pub(super) fn fixture_metadata(bar: &NowPlayingBar) -> Vec<MetadataLabel> {
    std::iter::once(bar.title_motion.clone())
        .chain(bar.subtitle_labels())
        .collect()
}

#[cfg(test)]
pub(super) fn fixture_progress(bar: &NowPlayingBar) -> f64 {
    bar.progress_scale.value()
}

fn prioritize_artist(subtitle: &gtk::Box, artist_first: bool) {
    // At most two labels with a separator. Reorder the same children so
    // keyboard focus, metadata links and the transport geometry stay intact.
    if let (Some(first), Some(last)) = (subtitle.first_child(), subtitle.last_child())
        && first != last
        && first.has_css_class("player-subtitle-artist") != artist_first
    {
        subtitle.reorder_child_after(&last, None::<&gtk::Widget>);
        subtitle.reorder_child_after(&first, subtitle.last_child().as_ref());
    }
}

fn metadata_link(label: &gtk::Label, on_click: impl Fn() + 'static) -> gtk::Button {
    let button = clickable_tile(MetadataLabel::new(label).upcast_ref(), on_click);
    button.add_css_class("player-metadata-link");
    button.set_tooltip_text(label.tooltip_text().as_deref());
    button.update_property(&[gtk::accessible::Property::Label(&label.text())]);
    button
}

fn set_inline_volume_width(slider: &gtk::Scale, width: i32, floating: bool) {
    let minimum: i32 = if floating { 58 } else { 84 };
    // At wide sizes both sides of the floating player can grow symmetrically.
    // GTK's scale padding uses part of the width request.
    let target = minimum
        .saturating_add(width.saturating_sub(930).max(0) / 4)
        .min(156);
    if slider.width_request() != target {
        slider.set_width_request(target);
    }
}

const fn play_presentation(status: Status) -> (&'static str, &'static str) {
    match status {
        Status::Playing => ("media-playback-pause-symbolic", "Pause"),
        Status::Buffering => ("content-loading-symbolic", "Buffering"),
        Status::Paused => ("media-playback-start-symbolic", "Play"),
    }
}

#[cfg(test)]
pub(super) fn set_fixture_cover(bar: &NowPlayingBar, cover: &gdk::MemoryTexture) {
    bar.cover.set_paintable(Some(cover));
}

#[cfg(test)]
pub(super) fn show_windowed_fixture(bar: &NowPlayingBar) {
    (bar.show_windowed_fixture)();
}

#[cfg(test)]
pub(super) fn check_quality_selection(bar: &NowPlayingBar, controls: &Controls) {
    use controls_module::controls::{ControlCommand, StreamingConfiguration};
    use player_module::AudioQuality;
    let mut commands = controls.subscribe();
    controls.confirm_max_quality(AudioQuality::HIFI96);
    let preferences = super::audio_quality::preferences_row(controls, AudioQuality::HIFI96);
    let list = bar.quality.button.popover().unwrap().child().unwrap();
    let choices: Vec<_> = std::iter::successors(list.first_child(), WidgetExt::next_sibling)
        .filter_map(|widget| widget.downcast::<gtk::CheckButton>().ok())
        .collect();
    let custom_status = std::iter::successors(list.first_child(), WidgetExt::next_sibling)
        .filter_map(|widget| widget.downcast::<gtk::Label>().ok())
        .find(|label| label.label().starts_with("Custom limit"))
        .unwrap();
    let pump = || {
        while glib::MainContext::default().pending() {
            glib::MainContext::default().iteration(false);
        }
    };
    let expect_command = |commands: &mut tokio::sync::broadcast::Receiver<_>, expected| {
        assert!(matches!(
            commands.try_recv().unwrap(),
            ControlCommand::StreamingConfiguration {
                configuration: StreamingConfiguration::SetMaxAudioQuality { new_quality },
            } if new_quality == expected
        ));
    };
    pump();
    assert_eq!(choices.len(), 3);
    assert_eq!(preferences.selected(), 2);
    assert!(custom_status.get_visible());
    assert!(choices.iter().all(|choice| !choice.is_active()));
    assert!(commands.try_recv().is_err());

    controls.publish_stream_format(Some(controls_module::controls::StreamFormat {
        track_id: 0,
        mime_type: "audio/flac".into(),
        bit_depth: Some(24),
        sample_rate: Some(48_000),
    }));
    for (choice, (quality, caption, index)) in choices.iter().zip([
        (AudioQuality::Mp3, "Min", 0),
        (AudioQuality::CD, "Mid", 1),
        (AudioQuality::HIFI192, "Max", 3),
    ]) {
        choice.set_active(true);
        expect_command(&mut commands, quality);
        controls.confirm_max_quality(quality);
        pump();
        assert_eq!(preferences.selected(), index);
        assert_eq!(
            bar.quality.caption.label(),
            format!("{caption}  |  Stream · FLAC / 24 bit / 48 kHz"),
        );
        assert!(!custom_status.get_visible());
    }

    preferences.set_selected(2);
    expect_command(&mut commands, AudioQuality::HIFI96);
    controls.confirm_max_quality(AudioQuality::HIFI96);
    pump();
    assert!(choices.iter().all(|choice| !choice.is_active()));
    assert!(custom_status.get_visible());
    assert!(bar.quality.caption.label().contains("96"));
    assert!(commands.try_recv().is_err());
    controls.publish_stream_format(None);
    pump();
    assert_eq!(bar.progress_scale.value().to_bits(), 5000_f64.to_bits());
}

#[cfg(test)]
pub(super) fn check_profile_switch_playback(bar: &NowPlayingBar) {
    assert_eq!(bar.track_title_label.text(), "Layout test");
    assert_eq!(
        bar.play_button.icon_name().as_deref(),
        Some(bar.icons.get().icon("media-playback-pause-symbolic")),
    );
    assert_eq!(bar.play_button.tooltip_text().as_deref(), Some("Pause"));
    assert_eq!(
        bar.quality.catalog_details.label(),
        "Catalog · 24 bit / 96 kHz"
    );
    assert_eq!(bar.progress_scale.value().to_bits(), 5000_f64.to_bits());
    assert_eq!(bar.volume_scale.value().to_bits(), 0.25_f64.to_bits());
    assert_eq!(bar.inline_volume.value().to_bits(), 0.25_f64.to_bits());
    assert_eq!(bar.full_volume.value().to_bits(), 0.25_f64.to_bits());
    assert!(bar.revealer.reveals_child());
}

#[cfg(test)]
pub(super) fn check_player_layout(bar: &NowPlayingBar, timeline_below: bool) {
    let compact = bar.cover.height_request() == 32;
    assert_eq!(
        bar.play_button.has_css_class("player-primary"),
        timeline_below
    );
    let timeline = bar.progress_scale.parent().unwrap();
    assert!(timeline.has_css_class("player-timeline"));
    assert_eq!(
        timeline.parent().unwrap().has_css_class("player-bar"),
        timeline_below && !compact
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
pub(super) fn transport_geometry(bar: &NowPlayingBar) -> [(i32, i32); 4] {
    let previous = bar.play_button.prev_sibling().unwrap();
    let next = bar.play_button.next_sibling().unwrap();
    [
        &previous,
        bar.play_button.upcast_ref(),
        &next,
        bar.progress_scale.upcast_ref(),
    ]
    .map(|widget| {
        let bounds = widget.compute_bounds(&bar.revealer).unwrap();
        let position = bounds.x().to_i32().unwrap();
        assert!(widget.width() > 0);
        (position, widget.width())
    })
}

#[cfg(test)]
pub(super) fn check_compact_player(bar: &NowPlayingBar, compact: bool) {
    let expected = if compact { 32 } else { 56 };
    assert_eq!(bar.cover.height_request(), expected);
    assert_eq!(bar.cover.width_request(), expected);
    let title = bar.track_title_label.text();
    let tooltip = bar.track_title_label.tooltip_text();
    assert_eq!(
        tooltip
            .as_deref()
            .map(|text| text.lines().take(3).collect::<Vec<_>>()),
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
    assert_eq!(bar.quality.catalog_details.label(), "Catalog · unavailable");
    assert_eq!(bar.progress_current_label.text().as_str(), format_time(0));
    assert_eq!(bar.progress_total_label.text().as_str(), format_time(0));
}

#[cfg(test)]
pub(super) fn close_fixture_view(bar: &NowPlayingBar) {
    bar.now_playing.back.emit_clicked();
}

#[cfg(test)]
pub(super) fn fixture_cover_width(bar: &NowPlayingBar) -> i32 {
    bar.cover.width()
}

#[cfg(test)]
pub(super) fn fixture_inline_volume_width(bar: &NowPlayingBar) -> i32 {
    bar.inline_volume.width()
}

#[cfg(test)]
pub(super) fn check_frosted_metadata(bar: &NowPlayingBar) {
    for label in [&bar.track_title_label, &bar.now_playing.details] {
        assert!(label.is_mapped());
        assert!(
            !label.layout().is_ellipsized(),
            "truncated metadata: {}",
            label.label()
        );
        assert!(label.height() >= label.layout().pixel_size().1);
        let scroll = label.ancestor(gtk::ScrolledWindow::static_type()).unwrap();
        let bounds = label.compute_bounds(&scroll).unwrap();
        let height: f32 = num_traits::cast(scroll.height()).unwrap();
        assert!(
            bounds.y() >= 0.0 && bounds.y() + bounds.height() <= height,
            "{bounds:?}"
        );
    }
}

#[cfg(test)]
pub(super) fn check_now_playing(bar: &NowPlayingBar) {
    assert_eq!(
        bar.widget().visible_child().as_ref(),
        Some(bar.now_playing.root.upcast_ref())
    );
    assert!(bar.now_playing.back.is_focusable());
    assert!(bar.track_title_label.is_mapped());
    assert!(bar.track_title_label.wraps());
    assert_eq!(bar.track_title_label.lines(), 2);
    assert!(bar.now_playing.details.is_mapped());
    assert_eq!(bar.now_playing.details.text().lines().count(), 2);
    assert!(bar.quality.button.is_mapped());
    assert_eq!(
        bar.quality.catalog_details.label(),
        "Catalog · 24 bit / 96 kHz"
    );
    assert_eq!(bar.play_button.tooltip_text().as_deref(), Some("Pause"));
    assert_eq!(bar.volume_scale.value().to_bits(), 0.25_f64.to_bits());
    assert!(bar.full_volume.is_mapped());
    assert_eq!(
        bar.full_volume.tooltip_text().as_deref(),
        Some("App volume · 25%")
    );
    assert_eq!(bar.progress_scale.value().to_bits(), 31_000_f64.to_bits());
    let actual = bar.cover.width();
    assert!(actual > 200, "cover width {actual}");
}

#[cfg(test)]
pub(super) fn exercise_now_playing_controls(
    bar: &NowPlayingBar,
    wait: impl Fn(&dyn Fn() -> bool),
    commands: &mut tokio::sync::broadcast::Receiver<controls_module::controls::ControlCommand>,
) {
    assert_eq!(
        bar.modes.button.tooltip_text().as_deref(),
        Some("Playback modes · Shuffle on · Repeat one"),
    );
    assert!(
        bar.modes
            .button
            .activate_action("playback-modes.shuffle", None)
            .is_ok()
    );
    assert!(
        bar.modes
            .button
            .activate_action("playback-modes.repeat", Some(&"all".to_variant()))
            .is_ok()
    );
    assert!(matches!(
        commands.try_recv(),
        Ok(controls_module::controls::ControlCommand::SetShuffle { enabled: false })
    ));
    assert!(matches!(
        commands.try_recv(),
        Ok(controls_module::controls::ControlCommand::SetRepeat {
            mode: controls_module::tracklist::RepeatMode::All,
        })
    ));
    assert!(
        bar.modes
            .button
            .activate_action("playback-modes.reshuffle", None)
            .is_ok()
    );
    assert!(matches!(
        commands.try_recv(),
        Ok(controls_module::controls::ControlCommand::ReshuffleEntireQueue)
    ));
    bar.full_volume.set_value(0.75);
    assert!(matches!(
        commands.try_recv(),
        Ok(controls_module::controls::ControlCommand::SetVolume { volume }) if volume.to_bits() == 0.75_f32.to_bits()
    ));
    assert_eq!(bar.inline_volume.value().to_bits(), 0.75_f64.to_bits());
    assert_eq!(bar.volume_scale.value().to_bits(), 0.75_f64.to_bits());
    bar.set_volume(0.25);
    assert_eq!(bar.full_volume.value().to_bits(), 0.25_f64.to_bits());
    assert!(commands.try_recv().is_err(), "volume updates must not echo");
    let queue = bar.now_playing.queue_button();
    assert!(queue.grab_focus());
    let popover = queue.popover().unwrap();
    // A real Wayland grab requires an input event not generated by this fixture.
    popover.set_autohide(false);
    queue.popup();
    wait(&|| popover.is_mapped());
    let list = popover
        .child()
        .and_then(|box_| box_.last_child())
        .and_downcast::<gtk::ScrolledWindow>()
        .and_then(|scroll| scroll.child())
        .and_downcast::<gtk::ListView>()
        .unwrap();
    assert_eq!(list.model().map(|model| model.n_items()), Some(2));
    list.emit_by_name::<()>("activate", &[&1_u32]);
    assert!(matches!(
        commands.try_recv(),
        Ok(controls_module::controls::ControlCommand::SkipToPosition {
            new_position: 1,
            force: true,
        })
    ));
    queue.popdown();
    wait(&|| !popover.is_mapped());

    let favorite = bar.now_playing.favorite_button();
    assert!(favorite.is_sensitive() && favorite.is_focusable());
    assert_eq!(favorite.tooltip_text().as_deref(), Some("Add to favorites"));
    favorite.emit_clicked();
    favorite.emit_clicked();
    wait(&|| favorite.tooltip_text().as_deref() == Some("Remove from favorites"));
    favorite.emit_clicked();
    wait(&|| favorite.tooltip_text().as_deref() == Some("Add to favorites"));
    favorite.emit_clicked();
    wait(&|| favorite.is_sensitive());
    assert_eq!(favorite.tooltip_text().as_deref(), Some("Add to favorites"));
}
