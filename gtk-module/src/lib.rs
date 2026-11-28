use std::{cell::RefCell, rc::Rc, sync::Arc, time::Duration};

use adw::{Application, prelude::*};
use cli_module::{SharedPlaybackConfig, SharedPlaybackDevice, SharedPlaybackDeviceId};
use controls_module::{
    ExitSender, PositionReceiver, Status, StatusReceiver, TracklistReceiver, VolumeReceiver,
    controls::Controls, tracklist::Tracklist,
};
use libadwaita::{self as adw, ApplicationWindow};
use player_module::{
    AppResult,
    client::StreamClient,
    database::Database,
    error::PlayerError,
    notification::{Notification, NotificationBroadcast},
};
use tokio::sync::{
    mpsc::{self, UnboundedSender},
    watch,
};

use crate::{
    callbacks::{CallbackHandles, build_callbacks},
    ui::{DetailPage, app_shell::AppShell, appearance::Appearance, now_playing_bar::NowPlayingBar},
};

pub const APP_NAME: &str = "Qobine Plasma";
pub const PROFILE_NAME: &str = "qobine-plasma";
pub const APP_ID: &str = "io.github.unbeugsamer.QobinePlasma";

mod account;
mod callbacks;
#[cfg(target_os = "linux")]
mod playback_inhibit;
mod ui;

pub fn init(
    client: Arc<StreamClient>,
    tracklist_receiver: TracklistReceiver,
    status_receiver: StatusReceiver,
    position_receiver: PositionReceiver,
    volume_receiver: VolumeReceiver,
    controls: Controls,
    database: Arc<Database>,
    exit_sender: &ExitSender,
    audio_cache_ttl_sender: mpsc::UnboundedSender<u32>,
    broadcast: Arc<NotificationBroadcast>,
    shared_devices_rx: watch::Receiver<Vec<SharedPlaybackDevice>>,
    set_active_device_tx: mpsc::UnboundedSender<SharedPlaybackDeviceId>,
    shared_playback_config_sender: watch::Sender<SharedPlaybackConfig>,
    mut raise_requests: mpsc::Receiver<()>,
) -> AppResult<()> {
    libadwaita::init().map_err(|err| PlayerError::Gtk {
        message: err.to_string(),
    })?;

    let application = libadwaita::Application::builder()
        .application_id(APP_ID)
        .build();

    let is_logged_in = client.credentials_is_set()?;

    let (ui_sender, ui_receiver) = mpsc::unbounded_channel::<UiEvent>();
    let ui_receiver = RefCell::new(Some(ui_receiver));

    #[cfg(target_os = "linux")]
    if std::path::Path::new("/.flatpak-info").is_file() {
        let status_receiver = status_receiver.clone();
        application.connect_startup(move |app| {
            if let Some(connection) = app.dbus_connection() {
                glib::MainContext::default()
                    .spawn_local(playback_inhibit::watch(connection, status_receiver.clone()));
            }
        });
    }

    application.connect_activate({
        let tracklist_receiver = tracklist_receiver;
        let status_receiver = status_receiver;
        let position_receiver = position_receiver;
        let controls = controls;
        let exit_sender = exit_sender.clone();
        let ui_sender = ui_sender.clone();

        move |app| {
            if let Some(window) = app
                .active_window()
                .or_else(|| app.windows().into_iter().next())
            {
                window.present();
                return;
            }

            let Some(ui_receiver) = ui_receiver.borrow_mut().take() else {
                tracing::error!("activate called more than once");
                return;
            };

            build_ui(
                app,
                tracklist_receiver.clone(),
                status_receiver.clone(),
                position_receiver.clone(),
                volume_receiver.clone(),
                controls.clone(),
                client.clone(),
                database.clone(),
                &exit_sender,
                &audio_cache_ttl_sender,
                &ui_sender,
                ui_receiver,
                &broadcast,
                shared_devices_rx.clone(),
                &set_active_device_tx,
                shared_playback_config_sender.clone(),
                is_logged_in,
            );
        }
    });

    glib::MainContext::default().spawn_local({
        let application = application.downgrade();
        async move {
            while raise_requests.recv().await.is_some() {
                let Some(application) = application.upgrade() else {
                    break;
                };
                if application.is_registered() {
                    application.activate();
                }
            }
        }
    });

    application.run();

    _ = exit_sender.send(true);
    Ok(())
}

fn build_ui(
    app: &Application,
    tracklist_receiver: TracklistReceiver,
    status_receiver: StatusReceiver,
    position_receiver: PositionReceiver,
    volume_receiver: VolumeReceiver,
    controls: Controls,
    client: Arc<StreamClient>,
    database: Arc<Database>,
    exit_sender: &ExitSender,
    audio_cache_ttl_sender: &mpsc::UnboundedSender<u32>,
    ui_sender: &UiEventSender,
    ui_receiver: mpsc::UnboundedReceiver<UiEvent>,
    broadcast: &NotificationBroadcast,
    shared_devices_rx: watch::Receiver<Vec<SharedPlaybackDevice>>,
    set_active_device_tx: &mpsc::UnboundedSender<SharedPlaybackDeviceId>,
    shared_playback_config_sender: watch::Sender<SharedPlaybackConfig>,
    is_logged_in: bool,
) {
    let window = adw::ApplicationWindow::builder()
        .application(app)
        .title(APP_NAME)
        .default_width(1060)
        .default_height(760)
        .hide_on_close(true)
        .build();

    let account = account::Account::install(
        app,
        &window,
        client.clone(),
        database.clone(),
        is_logged_in,
        ui_sender,
    );
    let appearance = Appearance::install(&window);
    let app_nav = adw::NavigationView::new();

    let detail_pages: Rc<RefCell<Vec<Rc<dyn DetailPage>>>> = Rc::new(RefCell::new(Vec::new()));
    {
        let detail_pages = detail_pages.clone();
        app_nav.connect_popped(move |_nav, popped_page| {
            detail_pages
                .borrow_mut()
                .retain(|detail_page| detail_page.page() != popped_page);
        });
    }

    let callback_handles = Rc::new(build_callbacks(
        &app_nav,
        &controls,
        client.clone(),
        detail_pages.clone(),
        &tracklist_receiver,
        ui_sender,
    ));

    let on_open_album = callback_handles.album.clone();
    let on_open_artist = callback_handles.artist.clone();
    let on_open_playlist = callback_handles.playlist.clone();

    let shell = AppShell::new(
        app,
        &appearance,
        client,
        &controls,
        database,
        audio_cache_ttl_sender,
        &on_open_album,
        &on_open_artist,
        &on_open_playlist,
        ui_sender,
    );

    if let Ok(condition) = adw::BreakpointCondition::parse("max-width: 760sp") {
        let breakpoint = adw::Breakpoint::new(condition);
        breakpoint.add_setter(shell.widget(), "collapsed", Some(&true.to_value()));
        window.add_breakpoint(breakpoint);
    }

    let root_page = adw::NavigationPage::builder()
        .title(APP_NAME)
        .child(shell.widget())
        .build();
    app_nav.add(&root_page);
    shell.bind_search_actions(app, &window, &app_nav, &root_page);

    let now_playing = NowPlayingBar::new(
        &window,
        &app_nav,
        &appearance,
        controls,
        set_active_device_tx.clone(),
        on_open_album,
        on_open_artist,
        on_open_playlist,
        *volume_receiver.borrow(),
    );

    let toast_overlay = adw::ToastOverlay::new();

    let vbox = gtk4::Box::builder()
        .orientation(gtk4::Orientation::Vertical)
        .build();
    vbox.append(&app_nav);
    vbox.append(&now_playing.revealer);

    toast_overlay.set_child(Some(&vbox));

    window.set_content(Some(&toast_overlay));

    window.present();

    let tracklist_value = tracklist_receiver.borrow().clone();
    now_playing.update(&tracklist_value);
    shell.tracklist_updated(&tracklist_value);

    setup_listener(
        ui_sender.clone(),
        ui_receiver,
        tracklist_receiver,
        status_receiver,
        position_receiver,
        volume_receiver,
        shared_playback_config_sender,
        shared_devices_rx,
        broadcast,
        now_playing,
        shell,
        detail_pages,
        toast_overlay,
        callback_handles,
        exit_sender,
        window,
    );
    if is_logged_in {
        let _ = ui_sender.send(UiEvent::SignedIn);
    } else {
        account.sign_in();
    }
}

fn setup_listener(
    sender: mpsc::UnboundedSender<UiEvent>,
    mut receiver: mpsc::UnboundedReceiver<UiEvent>,
    mut tracklist_receiver: TracklistReceiver,
    mut status_receiver: StatusReceiver,
    mut position_receiver: PositionReceiver,
    mut volume_receiver: VolumeReceiver,
    shared_playback_config_sender: watch::Sender<SharedPlaybackConfig>,
    mut shared_devices_rx: watch::Receiver<Vec<SharedPlaybackDevice>>,
    broadcast: &NotificationBroadcast,
    now_playing_bar: NowPlayingBar,
    shell: AppShell,
    detail_pages: Rc<RefCell<Vec<Rc<dyn DetailPage>>>>,
    toast_overlay: adw::ToastOverlay,
    callback_handles: Rc<CallbackHandles>,
    exit_sender: &ExitSender,
    window: ApplicationWindow,
) {
    let mut exit_receiver = exit_sender.subscribe();
    let mut notification_receiver = broadcast.subscribe();

    tokio::spawn(async move {
        loop {
            tokio::select! {
                Ok(()) = tracklist_receiver.changed() => {
                    let tracklist = tracklist_receiver.borrow_and_update().clone();
                    if let Err(err) = sender.send(UiEvent::Tracklist(tracklist)) {
                        tracing::error!("{err}");
                    }
                }

                Ok(()) = status_receiver.changed() => {
                    let status = *status_receiver.borrow_and_update();
                    if let Err(err) =sender.send(UiEvent::Status(status))
                    {
                        tracing::error!("{err}");
                    }
                }

                Ok(()) = position_receiver.changed() => {
                    let position = *position_receiver.borrow_and_update();
                    if let Err(err) =sender.send(UiEvent::Position(position))
                    {
                        tracing::error!("{err}");
                    }
                }

                Ok(()) = volume_receiver.changed() => {
                    let volume = *volume_receiver.borrow_and_update();
                    if let Err(err) =sender.send(UiEvent::Volume(volume))
                    {
                        tracing::error!("{err}");
                    }
                }

                Ok(()) = shared_devices_rx.changed() => {
                    let connect_available_devices = shared_devices_rx.borrow_and_update().to_vec();

                    if let Err(err) =sender.send(UiEvent::Connect(connect_available_devices))
                    {
                        tracing::error!("{err}");
                    }
                }


                Ok(exit) = exit_receiver.recv() => {
                    if exit {
                        _ = sender.send(UiEvent::Exit);
                        break;
                    }
                }

                notification = notification_receiver.recv() => {
                    if let Ok(notification) = notification {
                        let text = match notification {
                            Notification::Error(text) => format!("Error: {text}"),
                            Notification::Warning(text) | Notification::Success(text) | Notification::Info(text) => text,
                            };
                        if let Err(err) = sender.send(UiEvent::Toast(text))
                        {
                            tracing::error!("{err}");
                        }
                    }
                }
            }
        }
    });

    glib::MainContext::default().spawn_local(async move {
        let _keepalive = callback_handles;

        while let Some(update) = receiver.recv().await {
            match update {
                UiEvent::Tracklist(tracklist) => {
                    now_playing_bar.update(&tracklist);
                    shell.tracklist_updated(&tracklist);

                    if let Some(entity) = tracklist.current_playing_entity() {
                        for page in detail_pages.borrow().iter() {
                            page.update_current_playing(entity.clone());
                        }
                    }
                }
                UiEvent::Status(status) => {
                    now_playing_bar.update_now_playing_button_icon(status);
                }
                UiEvent::Position(duration) => {
                    now_playing_bar.update_progress(&duration);
                }
                UiEvent::Volume(volume) => {
                    now_playing_bar.set_volume(volume);
                }
                UiEvent::SignedIn => {
                    shell.signed_in();
                }
                UiEvent::FavoritesChanged => {
                    shell.reload();
                }
                UiEvent::Toast(message) => {
                    let toast = adw::Toast::builder().title(&message).timeout(3).build();
                    toast_overlay.add_toast(toast);
                }
                UiEvent::Exit => {
                    if let Some(app) = window.application() {
                        app.quit();
                    }

                    window.close();
                    break;
                }
                UiEvent::SharedPlaybackConfig(shared_playback_config) => {
                    _ = shared_playback_config_sender.send(shared_playback_config);
                }
                UiEvent::Connect(devices) => {
                    now_playing_bar.set_output_devices(devices);
                }
            }
        }
    });
}

type UiEventSender = UnboundedSender<UiEvent>;
enum UiEvent {
    Tracklist(Tracklist),
    Status(Status),
    Position(Duration),
    Volume(f32),
    SignedIn,
    FavoritesChanged,
    Exit,
    Toast(String),
    SharedPlaybackConfig(SharedPlaybackConfig),
    Connect(Vec<SharedPlaybackDevice>),
}
