use clap::{Args, Subcommand};
use player_module::{
    AppResult, AudioQuality, client::StreamClient, database::Database,
    notification::NotificationBroadcast, player::Player,
};
use std::{path::PathBuf, sync::Arc, time::Duration};
use tokio::sync::mpsc;
use tokio_schedule::{Job, every};

#[derive(Args, Debug)]
pub struct SharedArgs {
    #[clap(long)]
    /// Directory where cached audio is stored. Defaults to the system temporary directory.
    pub audio_cache: Option<PathBuf>,

    #[clap(long, default_value_t = 1)]
    /// Time-to-live for cached audio, in hours.
    pub audio_cache_time_to_live: u32,

    #[clap(short, long)]
    /// Provide max audio quality (overrides any configured value)
    pub max_audio_quality: Option<AudioQuality>,

    #[clap(long)]
    /// Use provided device for audio output, instead of default.
    /// Use list-devices for output device list
    pub output_device_id: Option<String>,

    /// Use the file based streaming endpoint instead endpoint from web player
    /// Less CPU intense
    #[clap(long, default_value_t = false)]
    pub file_based_streaming: bool,
}

#[derive(Args, Debug)]
pub struct ConnectArgs {
    /// Enable Qobuz connect
    #[clap(long, conflicts_with = "disconnect_device_name")]
    pub connect: bool,

    #[clap(flatten)]
    pub name_args: ConnectNameArgs,
}

#[derive(Args, Debug)]
pub struct RfidArgs {
    #[clap(long)]
    /// Use other qobine-web for rfid database
    pub rfid_server_base_address: Option<String>,

    #[clap(long)]
    /// Secret for optional qobine rfid server
    pub rfid_server_secret: Option<String>,
}

#[derive(Args, Debug)]
pub struct ConnectNameArgs {
    #[clap(long, default_value = "qobine")]
    pub connect_name: String,

    #[clap(long, default_value_t = 39621)]
    /// Port the Qobuz apps reach qobine on over the LAN
    pub connect_port: u16,
}

#[derive(Args, Debug)]
pub struct GpioArgs {
    #[clap(long, default_value_t = false)]
    /// Enable gpio interface for raspberry pi. Pin 16 (gpio-23) will be high when playing
    pub gpio: bool,
}

#[derive(Args, Debug)]
pub struct DelayArgs {
    #[clap(long)]
    /// Delay playback when changing state from paused to playing in milliseconds
    pub state_change_delay_ms: Option<u64>,

    #[clap(long)]
    /// Delay playback when changing sample rate in milliseconds
    pub sample_rate_change_delay_ms: Option<u64>,
}

#[derive(Args)]
#[allow(clippy::struct_field_names)]
pub struct DisconnectArgs {
    /// Disconnect device name
    #[clap(long)]
    disconnect_device_name: Option<String>,

    /// Disconnect v2 access key. Prefer --disconnect-password-file to keep it out of the command line.
    #[clap(long)]
    disconnect_password: Option<String>,

    /// Read a Disconnect v2 access key from a private file.
    #[clap(long, conflicts_with = "disconnect_password")]
    disconnect_password_file: Option<std::path::PathBuf>,

    /// HTTPS Disconnect server URL
    #[clap(long)]
    disconnect_server_url: Option<String>,
}

impl std::fmt::Debug for DisconnectArgs {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("DisconnectArgs").finish_non_exhaustive()
    }
}

#[derive(Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct ParsedDisconnect {
    pub device_name: String,
    pub password: String,
    pub server_url: String,
}

impl std::fmt::Debug for ParsedDisconnect {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ParsedDisconnect").finish_non_exhaustive()
    }
}

impl TryFrom<DisconnectArgs> for Option<ParsedDisconnect> {
    type Error = &'static str;

    fn try_from(args: DisconnectArgs) -> Result<Self, Self::Error> {
        let password = if let Some(path) = args.disconnect_password_file {
            use std::io::Read;
            let mut contents = String::new();
            std::fs::File::open(path)
                .and_then(|file| file.take(256).read_to_string(&mut contents))
                .map_err(|_| "Could not read the Disconnect access key file")?;
            Some(contents)
        } else {
            args.disconnect_password
        };
        match (
            args.disconnect_device_name,
            password,
            args.disconnect_server_url,
        ) {
            (None, None, None) => Ok(None),

            (Some(device_name), Some(password), Some(server_url)) => Ok(Some(ParsedDisconnect {
                device_name,
                password,
                server_url,
            })),

            _ => Err("Disconnect requires a device name, v2 access key and HTTPS server URL"),
        }
    }
}

#[must_use]
pub fn parse_disconnect_args(args: DisconnectArgs) -> Option<ParsedDisconnect> {
    Option::<ParsedDisconnect>::try_from(args).unwrap_or_else(|msg| {
        eprintln!("{msg}");
        None
    })
}

#[derive(Subcommand, Debug)]
pub enum SharedCommands {
    /// Authenticate with Qobuz via browser
    Login,

    /// Logout from Qobuz
    Logout,

    /// Persistently set the maximum audio quality
    SetMaxAudioQuality {
        #[clap(value_enum)]
        quality: AudioQuality,
    },
}

pub async fn handle_shared_commands(
    command: SharedCommands,
    database: &Arc<Database>,
) -> AppResult<()> {
    match command {
        SharedCommands::Login => {
            let (_client, oauth_result) = StreamClient::new_with_oauth_login(
                AudioQuality::Mp3,
                false,
                true,
                database.clone(),
            )
            .await?;

            database.set_credentials(Some(oauth_result.into())).await?;
            println!("Login successful!");
            Ok(())
        }
        SharedCommands::Logout => {
            database.clear_user_auth_token().await?;
            println!("Logout successful!");
            Ok(())
        }
        SharedCommands::SetMaxAudioQuality { quality } => {
            database.set_max_audio_quality(quality).await?;

            println!("Max audio quality saved.");
            Ok(())
        }
    }
}

pub async fn get_client(
    database: &Arc<Database>,
    max_audio_quality: AudioQuality,
    file_based_streaming: bool,
    headless: bool,
) -> AppResult<StreamClient> {
    let database_credentials = database.get_credentials().await?;

    let client = if let Some(credentials) = database_credentials {
        StreamClient::new(
            Some(credentials),
            max_audio_quality,
            file_based_streaming,
            database.clone(),
        )
    } else {
        let (client, oauth_result) = StreamClient::new_with_oauth_login(
            max_audio_quality,
            file_based_streaming,
            headless,
            database.clone(),
        )
        .await?;

        database.set_credentials(Some(oauth_result.into())).await?;

        client
    };

    Ok(client)
}

pub fn spawn_clean_up(database: Arc<Database>, audio_cache_time_to_live: u32) {
    if audio_cache_time_to_live != 0 {
        let clean_up_schedule = every(1).hour().perform(move || {
            let database = database.clone();
            async move {
                if let Ok(deleted_paths) = database
                    .clean_up_cache_entries(time::Duration::hours(audio_cache_time_to_live.into()))
                    .await
                {
                    for path in deleted_paths {
                        _ = tokio::fs::remove_file(path.as_path()).await;
                    }
                }
            }
        });

        tokio::spawn(clean_up_schedule);
    }
}

pub fn spawn_clean_up_mut(
    database: Arc<Database>,
    initial_ttl: Option<u32>,
    mut ttl_rx: mpsc::UnboundedReceiver<u32>,
) {
    tokio::spawn(async move {
        let mut ttl = initial_ttl.unwrap_or(0);
        let mut ttl_rx_closed = false;

        let mut interval = tokio::time::interval(Duration::from_hours(1));

        loop {
            tokio::select! {
                new_ttl = ttl_rx.recv(), if !ttl_rx_closed => {
                    match new_ttl {
                        Some(new_ttl) => {
                            if let Err(err) =  database.set_cache_ttl_hours(new_ttl).await {
                                tracing::error!("{err}");
                            }

                            ttl = new_ttl;
                        }

                        None => {
                            ttl_rx_closed = true;
                        }
                    }
                }

                _ = interval.tick() => {
                    if ttl == 0 {
                        continue;
                    }

                    match database
                        .clean_up_cache_entries(time::Duration::hours(ttl.into()))
                        .await
                    {
                        Ok(deleted_paths) => {
                            for path in deleted_paths {
                                let _ = tokio::fs::remove_file(&path).await;
                            }
                        }

                        Err(_) => {
                            tracing::error!("Failed to clean up media cache entries");
                        }
                    }
                }
            }
        }
    });
}

pub async fn default_audio_quality(
    database: &Database,
    args: Option<AudioQuality>,
) -> AppResult<AudioQuality> {
    if let Some(quality) = args {
        Ok(quality)
    } else {
        let database_configuration = database.get_configuration().await?;
        Ok(database_configuration.max_audio_quality)
    }
}

pub async fn create_player(
    audio_cache: Option<PathBuf>,
    database: Arc<Database>,
    client: Arc<StreamClient>,
    broadcast: Arc<NotificationBroadcast>,
    state_change_delay_ms: Option<u64>,
    sample_rate_change_delay_ms: Option<u64>,
    output_device_id: Option<String>,
) -> AppResult<Player> {
    let tracklist = database.get_tracklist().await.unwrap_or_default();
    let configuration = database.get_configuration().await?;
    let audio_cache = audio_cache.unwrap_or(configuration.cache_directory);

    let state_change_delay = state_change_delay_ms.map(Duration::from_millis);
    let sample_rate_change_delay = sample_rate_change_delay_ms.map(Duration::from_millis);

    let player = Player::new(
        tracklist,
        client,
        configuration.volume,
        configuration.auto_play,
        broadcast,
        &audio_cache,
        database,
        state_change_delay,
        sample_rate_change_delay,
        output_device_id,
    )?;

    Ok(player)
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum SharedPlaybackConfig {
    Connect(String),
    Disconnect(ParsedDisconnect),
    None,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SharedPlaybackDeviceId {
    Connect(i32),
    Disconnect(String),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SharedPlaybackDevice {
    pub id: SharedPlaybackDeviceId,
    pub name: String,
    pub active: bool,
    pub is_self: bool,
}

/// Limit console diagnostics to application targets with reviewed log messages.
#[must_use]
pub fn application_log_target(target: &str) -> bool {
    let target = target.split("::").next().unwrap_or_default();
    matches!(
        target,
        "cli_module"
            | "connect_module"
            | "disconnect_module"
            | "gpio_module"
            | "gtk_module"
            | "mpris_module"
            | "player_module"
            | "qobine_connect"
            | "qobine_plasma"
            | "qobine_web"
            | "qobuz_client"
            | "shared_playback_module"
            | "web_module"
    )
}

#[cfg(test)]
mod log_tests {
    use super::application_log_target;

    #[test]
    fn external_targets_cannot_log_private_payloads() {
        assert!(application_log_target("qobuz_client::client"));
        assert!(application_log_target("qobine_plasma"));
        assert!(!application_log_target("qobuz_connect::transport"));
        assert!(!application_log_target("stream_download::http"));
        assert!(!application_log_target("sqlx::query"));
    }
}
