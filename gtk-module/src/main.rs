use cli_module::{SharedPlaybackConfig, create_player, spawn_clean_up_mut};
#[cfg(any(windows, target_os = "linux", target_os = "macos"))]
use controls_module::StatusReceiver;
use controls_module::tracklist::Tracklist;
#[cfg(target_os = "linux")]
use mpris_module::spawn_mpris_with_identity;
use std::sync::Arc;
use tokio::sync::{broadcast, mpsc, watch};

use player_module::{
    AppResult, client::StreamClient, database::Database, notification::NotificationBroadcast,
};

fn main() -> std::process::ExitCode {
    let argument = std::env::args_os().nth(1);
    if argument.as_deref() == Some(std::ffi::OsStr::new("--reset-renderer")) {
        return match gtk_module::renderer::reset() {
            Ok(()) => {
                println!("Graphics renderer reset to Automatic.");
                std::process::ExitCode::SUCCESS
            }
            Err(_) => {
                eprintln!("Could not reset the graphics renderer preference.");
                std::process::ExitCode::FAILURE
            }
        };
    }
    let sqlite_version = argument.as_deref() == Some(std::ffi::OsStr::new("--sqlite-version"));
    #[cfg(target_os = "linux")]
    if !sqlite_version && let Err(error) = gtk_module::renderer::apply_at_startup() {
        eprintln!(
            "Could not start with the configured graphics renderer ({:?}). Try --reset-renderer.",
            error.kind()
        );
        return std::process::ExitCode::FAILURE;
    }
    async_main(sqlite_version)
}

#[tokio::main]
async fn async_main(sqlite_version: bool) -> std::process::ExitCode {
    if sqlite_version {
        return match Database::sqlite_version().await {
            Ok(version) => {
                println!("{version}");
                std::process::ExitCode::SUCCESS
            }
            Err(error) => {
                eprintln!("{error}");
                std::process::ExitCode::FAILURE
            }
        };
    }

    match run().await {
        Ok(()) => std::process::ExitCode::SUCCESS,
        Err(err) => {
            eprintln!("{err}");
            std::process::ExitCode::FAILURE
        }
    }
}

pub async fn run() -> AppResult<()> {
    use tracing_subscriber::{Layer, filter, layer::SubscriberExt, util::SubscriberInitExt};
    tracing_subscriber::registry()
        .with(filter::LevelFilter::INFO)
        .with(
            tracing_subscriber::fmt::layer()
                .compact()
                .with_filter(filter::filter_fn(|metadata| {
                    cli_module::application_log_target(metadata.target())
                })),
        )
        .init();

    let database = Arc::new(
        Database::new_for_protected_app(
            gtk_module::PROFILE_NAME,
            gtk_module::credential_store::system_store(),
        )
        .await?,
    );

    let (exit_sender, exit_receiver) = broadcast::channel(5);

    let configuration = database.get_configuration().await?;

    let client = Arc::new(StreamClient::new(
        None,
        configuration.max_audio_quality,
        configuration.use_file_based_streaming,
        database.clone(),
    ));

    let broadcast = Arc::new(NotificationBroadcast::new());

    let mut player = create_player(
        None,
        database.clone(),
        client.clone(),
        broadcast.clone(),
        None,
        None,
        None,
    )
    .await?;

    let (raise_sender, raise_receiver) = mpsc::channel(1);
    #[cfg(not(target_os = "linux"))]
    drop(raise_sender);

    // A saved queue is shown only once the GTK account restores its session.
    player.tracklist_sender().send_replace(Tracklist::default());

    #[cfg(target_os = "linux")]
    let mpris = spawn_mpris_with_identity(
        &player,
        &exit_sender,
        gtk_module::APP_ID.to_string(),
        gtk_module::APP_NAME.to_string(),
        Some(raise_sender),
    );

    #[cfg(any(windows, target_os = "linux", target_os = "macos"))]
    if !cfg!(target_os = "linux") || !std::path::Path::new("/.flatpak-info").is_file() {
        sleep_inhibitor(player.status());
    }

    let (ttl_tx, ttl_rx) = mpsc::unbounded_channel::<u32>();
    spawn_clean_up_mut(
        database.clone(),
        Some(configuration.cache_ttl_hours),
        ttl_rx,
    );

    // Apply saved shared playback settings once the Qobuz session is active.
    let (shared_playback_config_tx, shared_playback_config_rx) =
        watch::channel(SharedPlaybackConfig::None);

    let (shared_devices_tx, shared_devices_rx) = watch::channel(Vec::new());
    let (activate_shared_device_tx, activate_shared_device_rx) = mpsc::unbounded_channel();
    let shared_playback_player = player.bindings();
    let shared_playback_client = client.clone();
    let shared_playback_exit_sender = exit_sender.clone();

    let shared_playback = tokio::spawn(async move {
        if let Err(err) = shared_playback_module::init(
            shared_playback_player,
            shared_playback_client,
            shared_playback_config_rx,
            configuration.max_audio_quality,
            shared_devices_tx,
            activate_shared_device_rx,
            39621,
        )
        .await
        {
            _ = shared_playback_exit_sender.send(true);
            eprintln!("{err}");
        }
    });

    let client = client.clone();
    let bindings = player.bindings();
    let (logout_sender, mut logout_receiver) = mpsc::channel(1);
    let gtk_exit_sender = exit_sender.clone();
    let database_clone = database.clone();
    tokio::task::spawn_blocking(move || {
        if let Err(err) = gtk_module::init(
            client,
            bindings,
            database_clone,
            &gtk_exit_sender,
            logout_sender,
            ttl_tx,
            broadcast,
            shared_devices_rx,
            activate_shared_device_tx,
            shared_playback_config_tx,
            raise_receiver,
        ) {
            _ = gtk_exit_sender.send(true);
            eprintln!("{err}");
        }
    });

    let (signing_out, result) = tokio::select! {
        biased;
        Some(()) = logout_receiver.recv() => (true, Ok(())),
        result = player.player_loop(exit_receiver) => (false, result),
    };

    let result = if signing_out {
        // Stop remote updates before clearing the shared playback state.
        shared_playback.abort();
        let _ = shared_playback.await;
        player.reset_after_sign_out().await
    } else {
        result
    };
    let _ = exit_sender.send(true);
    #[cfg(target_os = "linux")]
    let _ = tokio::time::timeout(std::time::Duration::from_secs(2), mpris).await;

    result
}

#[cfg(any(windows, target_os = "linux", target_os = "macos"))]
fn sleep_inhibitor(mut status_receiver: StatusReceiver) {
    std::thread::spawn(move || {
        let mut sleep_inhibitor = SleepInhibitor::new();

        loop {
            use controls_module::Status;
            use futures::executor::block_on;

            let changed = block_on(async { status_receiver.changed().await });
            if changed.is_err() {
                sleep_inhibitor.restore_sleep();
                break;
            }

            let status = *status_receiver.borrow_and_update();
            match status {
                Status::Paused => sleep_inhibitor.restore_sleep(),
                Status::Playing | Status::Buffering => sleep_inhibitor.block_sleep(),
            }
        }
    });
}

#[cfg(any(windows, target_os = "linux", target_os = "macos"))]
struct SleepInhibitor {
    awake: Option<keepawake::KeepAwake>,
}

#[cfg(any(windows, target_os = "linux", target_os = "macos"))]
impl SleepInhibitor {
    const fn new() -> Self {
        Self { awake: None }
    }

    fn block_sleep(&mut self) {
        if self.awake.is_none() {
            let mut builder = keepawake::Builder::default();
            builder
                .idle(true)
                .sleep(true)
                .reason("Audio playback")
                .app_name(gtk_module::APP_NAME);

            if let Ok(awake) = builder.create() {
                self.awake = Some(awake);
            }
        }
    }

    fn restore_sleep(&mut self) {
        let _ = self.awake.take();
    }
}
