use crate::{
    AppResult, AudioQuality, PlayerError,
    protected_store::{MAX_SECRET_BYTES, ProtectedStore, SecretRecord, StorageError},
};
use controls_module::tracklist::Tracklist;
use num_traits::ToPrimitive;
use qobuz_client::client::{OAuthResult, Secrets, delegated_user_id};
use serde_json::to_string;
use sqlx::types::Json;
use sqlx::{Pool, Sqlite, SqlitePool, sqlite::SqliteConnectOptions};
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::str::FromStr;
use std::sync::Arc;
use zeroize::Zeroizing;

pub struct Database {
    pool: Pool<Sqlite>,
    default_cache_directory: PathBuf,
    protected: Option<Arc<dyn ProtectedStore>>,
    discover_preferences: tokio::sync::Mutex<()>,
}

impl Database {
    /// Query the SQLite library linked into this binary without opening a profile.
    pub async fn sqlite_version() -> AppResult<String> {
        let pool = SqlitePool::connect("sqlite::memory:").await?;
        let version = sqlx::query_scalar("SELECT sqlite_version()")
            .fetch_one(&pool)
            .await?;
        Ok(version)
    }

    pub async fn new() -> AppResult<Self> {
        let path = if let Ok(url) = std::env::var("DATABASE_URL") {
            PathBuf::from(url.replace("sqlite://", ""))
        } else {
            Self::profile_database_path("qobine")?
        };
        Self::open(path, std::env::temp_dir().join("qobine-cache"), None).await
    }

    /// Use a dedicated profile and keep all account and Disconnect secrets out of SQLite.
    pub async fn new_for_protected_app(
        profile: &str,
        store: Arc<dyn ProtectedStore>,
    ) -> AppResult<Self> {
        let cache = dirs::cache_dir().ok_or(PlayerError::DatabaseLocationError)?;
        let path = Self::profile_database_path(profile)?;
        #[cfg(unix)]
        prepare_private_database(&path)?;
        Self::open(path, cache.join(profile).join("audio"), Some(store)).await
    }

    async fn read_protected<T: serde::de::DeserializeOwned>(
        store: &dyn ProtectedStore,
        record: SecretRecord,
    ) -> AppResult<Option<T>> {
        store
            .read(record)
            .await?
            .map(|bytes| serde_json::from_slice(&bytes).map_err(|_| StorageError::Integrity.into()))
            .transpose()
    }

    async fn write_protected<T: serde::Serialize>(
        store: &dyn ProtectedStore,
        record: SecretRecord,
        value: &T,
    ) -> AppResult<()> {
        let bytes = Zeroizing::new(serde_json::to_vec(value).map_err(|_| StorageError::Write)?);
        if bytes.len() > MAX_SECRET_BYTES {
            return Err(StorageError::Write.into());
        }
        store.write(record, bytes).await?;
        Ok(())
    }

    pub async fn discover_genres(&self, account: i64) -> AppResult<BTreeSet<u32>> {
        let store = self.protected.as_deref().ok_or(StorageError::Unavailable)?;
        let _access = self.discover_preferences.lock().await;
        let mut preferences: BTreeMap<i64, BTreeSet<u32>> =
            Self::read_protected(store, SecretRecord::DiscoverPreferences)
                .await?
                .unwrap_or_default();
        Ok(preferences.remove(&account).unwrap_or_default())
    }

    pub async fn set_discover_genres(&self, account: i64, genres: BTreeSet<u32>) -> AppResult<()> {
        if account <= 0 {
            return Err(StorageError::Write.into());
        }
        let store = self.protected.as_deref().ok_or(StorageError::Unavailable)?;
        let _access = self.discover_preferences.lock().await;
        let record = SecretRecord::DiscoverPreferences;
        let mut preferences: BTreeMap<i64, BTreeSet<u32>> = Self::read_protected(store, record)
            .await?
            .unwrap_or_default();
        if genres.is_empty() {
            preferences.remove(&account);
        } else {
            preferences.insert(account, genres);
        }
        if preferences.is_empty() {
            store.remove(record).await?;
        } else {
            Self::write_protected(store, record, &preferences).await?;
        }
        Ok(())
    }

    /// Load the saved Disconnect settings separately so a locked keyring cannot block ordinary settings.
    pub async fn protected_disconnect(&self) -> AppResult<Option<(String, String)>> {
        match &self.protected {
            Some(store) => Self::read_protected(store.as_ref(), SecretRecord::Disconnect).await,
            None => Ok(None),
        }
    }

    fn profile_database_path(profile: &str) -> AppResult<PathBuf> {
        let directory_path = dirs::data_local_dir()
            .ok_or(PlayerError::DatabaseLocationError)?
            .join(profile);

        let mut directory = std::fs::DirBuilder::new();
        directory.recursive(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::DirBuilderExt;
            directory.mode(0o700);
        }
        directory
            .create(&directory_path)
            .map_err(|_| PlayerError::DatabaseLocationError)?;

        Ok(directory_path.join("data.db"))
    }

    async fn open(
        database_path: PathBuf,
        default_cache_directory: PathBuf,
        protected: Option<Arc<dyn ProtectedStore>>,
    ) -> AppResult<Self> {
        let options = SqliteConnectOptions::new()
            .journal_mode(sqlx::sqlite::SqliteJournalMode::Wal)
            .filename(database_path)
            .create_if_missing(true);

        let pool = SqlitePool::connect_with(options).await?;

        Self::init(pool, default_cache_directory, protected).await
    }

    async fn init(
        pool: Pool<Sqlite>,
        default_cache_directory: PathBuf,
        protected: Option<Arc<dyn ProtectedStore>>,
    ) -> AppResult<Self> {
        sqlx::migrate!("./migrations").run(&pool).await?;

        if protected.is_some() {
            protect_sqlite(&pool).await?;
        }
        create_credentials_row(&pool).await?;
        create_configuration(&pool).await?;

        Ok(Self {
            pool,
            default_cache_directory,
            protected,
            discover_preferences: tokio::sync::Mutex::new(()),
        })
    }

    pub async fn set_credentials(&self, credentials: Option<Credentials>) -> AppResult<()> {
        if let Some(store) = &self.protected {
            if let Some(credentials) = credentials {
                return Self::write_protected(store.as_ref(), SecretRecord::Qobuz, &credentials)
                    .await;
            }
            store.remove(SecretRecord::Qobuz).await?;
            return Ok(());
        }
        let token = credentials.as_ref().map(|c| c.user_auth_token.as_str());
        let user_id = credentials.as_ref().map(|c| c.user_id);

        sqlx::query!(
            "UPDATE credentials SET user_auth_token = ?, user_id = ? WHERE rowid = 1",
            token,
            user_id
        )
        .execute(&self.pool)
        .await?;

        Ok(())
    }

    pub async fn clear_user_auth_token(&self) -> AppResult<()> {
        if self.protected.is_some() {
            return self.set_credentials(None).await;
        }
        sqlx::query!("update credentials set user_auth_token = null where rowid = 1")
            .execute(&self.pool)
            .await?;
        Ok(())
    }

    pub async fn set_tracklist(&self, tracklist: &Tracklist) -> AppResult<()> {
        let serialized = to_string(&tracklist)?;

        let mut transaction = self.pool.begin().await?;
        sqlx::query!("delete from tracklist")
            .execute(&mut *transaction)
            .await?;
        sqlx::query!("insert into tracklist (tracklist) values (?1)", serialized)
            .execute(&mut *transaction)
            .await?;
        transaction.commit().await?;
        Ok(())
    }

    pub async fn clear_tracklist(&self) -> AppResult<()> {
        sqlx::query!("delete from tracklist")
            .execute(&self.pool)
            .await?;
        Ok(())
    }

    pub async fn get_tracklist(&self) -> Option<Tracklist> {
        let row = sqlx::query_as!(
            TracklistDb,
            r#"SELECT tracklist as "tracklist: Json<Tracklist>" FROM tracklist"#
        )
        .fetch_one(&self.pool)
        .await;

        row.ok().map(|x| x.tracklist.0)
    }

    pub async fn set_volume(&self, volume: f32) -> AppResult<()> {
        sqlx::query!(
            "UPDATE configuration SET volume = ?1 WHERE rowid = 1",
            volume
        )
        .execute(&self.pool)
        .await?;

        Ok(())
    }

    pub async fn set_disconnect_config(
        &self,
        server_url: &str,
        password: &str,
        device_name: &str,
    ) -> AppResult<()> {
        let (server_url, password) = if let Some(store) = &self.protected {
            if server_url.is_empty() && password.is_empty() {
                store.remove(SecretRecord::Disconnect).await?;
            } else {
                Self::write_protected(
                    store.as_ref(),
                    SecretRecord::Disconnect,
                    &(server_url, password),
                )
                .await?;
            }
            (None, None)
        } else {
            (Some(server_url), Some(password))
        };
        sqlx::query!(
            r#"
        UPDATE configuration
        SET
            disconnect_server_url = ?,
            disconnect_password = ?,
            device_name = ?
        WHERE rowid = 1
        "#,
            server_url,
            password,
            device_name
        )
        .execute(&self.pool)
        .await?;

        Ok(())
    }

    pub async fn set_device_name(&self, device_name: &str) -> AppResult<()> {
        sqlx::query!(
            r#"
        UPDATE configuration
        SET
            device_name = ?
        WHERE rowid = 1
        "#,
            device_name
        )
        .execute(&self.pool)
        .await?;

        Ok(())
    }

    pub async fn set_disconnect_enabled(&self, enable: bool) -> AppResult<()> {
        sqlx::query!(
            r#"
        UPDATE configuration
        SET enable_disconnect= ?
        WHERE rowid = 1
        "#,
            enable,
        )
        .execute(&self.pool)
        .await?;

        Ok(())
    }

    pub async fn set_shared_playback_mode(
        &self,
        device: &str,
        connect: bool,
        disconnect: bool,
    ) -> AppResult<()> {
        sqlx::query("UPDATE configuration SET device_name = ?, enable_connect = ?, enable_disconnect = ? WHERE rowid = 1")
            .bind(device).bind(connect).bind(disconnect).execute(&self.pool).await?;
        Ok(())
    }

    pub async fn set_connect_enabled(&self, enable: bool) -> AppResult<()> {
        sqlx::query!(
            r#"
        UPDATE configuration
        SET enable_connect= ?
        WHERE rowid = 1
        "#,
            enable,
        )
        .execute(&self.pool)
        .await?;

        Ok(())
    }

    pub async fn set_auto_play(&self, auto_play: bool) -> AppResult<()> {
        sqlx::query!(
            r#"
             update configuration
             set auto_play=?1
             where rowid = 1
             "#,
            auto_play
        )
        .execute(&self.pool)
        .await?;

        Ok(())
    }

    pub async fn set_cache_directory(&self, directory: &Path) -> AppResult<()> {
        tokio::fs::create_dir_all(&directory)
            .await
            .map_err(|e| PlayerError::StorageError {
                error: format!("Unable to create directory: {e}"),
            })?;

        let directory = directory
            .canonicalize()
            .map_err(|e| PlayerError::StorageError {
                error: format!("Unable to canonicalize: {e}"),
            })?
            .to_string_lossy()
            .into_owned();

        sqlx::query!(
            r#"
             update configuration
             set cache_directory=?1
             where rowid = 1
             "#,
            directory
        )
        .execute(&self.pool)
        .await?;

        Ok(())
    }

    pub async fn set_cache_ttl_hours(&self, ttl: u32) -> AppResult<()> {
        sqlx::query!(
            r#"
             update configuration
             set cache_ttl_hours=?1
             where rowid = 1
             "#,
            ttl
        )
        .execute(&self.pool)
        .await?;

        Ok(())
    }

    pub async fn set_use_file_based_streaming(
        &self,
        use_file_based_streaming: bool,
    ) -> AppResult<()> {
        sqlx::query!(
            r#"
             update configuration
             set use_file_based_streaming=?1
             where rowid = 1
             "#,
            use_file_based_streaming
        )
        .execute(&self.pool)
        .await?;

        Ok(())
    }

    pub async fn set_max_audio_quality(&self, quality: AudioQuality) -> AppResult<()> {
        let quality_id = quality.id();

        sqlx::query!(
            r#"
             update configuration
             set max_audio_quality=?1
             where rowid = 1
             "#,
            quality_id
        )
        .execute(&self.pool)
        .await?;

        Ok(())
    }

    pub async fn get_credentials(&self) -> AppResult<Option<Credentials>> {
        if let Some(store) = &self.protected {
            return Self::read_protected(store.as_ref(), SecretRecord::Qobuz).await;
        }
        let credentials = sqlx::query_as!(
            DatabaseCredentials,
            "select user_auth_token, user_id from credentials where rowid = 1"
        )
        .fetch_one(&self.pool)
        .await?;

        let credentials = match (credentials.user_auth_token, credentials.user_id) {
            (Some(token), Some(user_id)) => Some(Credentials {
                user_auth_token: token,
                user_id,
            }),
            _ => None,
        };

        Ok(credentials)
    }

    /// The app id and secrets read from the web player bundle last time, with the bundle path.
    pub async fn get_secrets(&self) -> AppResult<Option<Secrets>> {
        if self.protected.is_some() {
            return Ok(None);
        }
        let row = sqlx::query!(
            "select bundle, app_id, timezone_secrets from credentials where rowid = 1"
        )
        .fetch_one(&self.pool)
        .await?;

        Ok(match (row.bundle, row.app_id, row.timezone_secrets) {
            (Some(bundle), Some(app_id), Some(secrets)) => {
                serde_json::from_str(&secrets)
                    .ok()
                    .map(|timezone_secrets| Secrets {
                        bundle,
                        app_id,
                        timezone_secrets,
                    })
            }
            _ => None,
        })
    }

    pub async fn set_secrets(&self, secrets: &Secrets) -> AppResult<()> {
        // This cache is optional. The protected frontend keeps it in StreamClient memory.
        if self.protected.is_some() {
            return Ok(());
        }
        let timezone_secrets = to_string(&secrets.timezone_secrets)?;
        sqlx::query!(
            "update credentials set bundle = ?, app_id = ?, timezone_secrets = ? where rowid = 1",
            secrets.bundle,
            secrets.app_id,
            timezone_secrets
        )
        .execute(&self.pool)
        .await?;

        Ok(())
    }

    pub async fn get_configuration(&self) -> AppResult<Configuration> {
        let configuration = sqlx::query_as!(
            DatabaseConfiguration,
            r#"
             select
                 cache_directory,
                 cache_ttl_hours,
                 volume,
                 max_audio_quality,
                 use_file_based_streaming,
                 disconnect_server_url,
                 disconnect_password,
                 device_name,
                 enable_disconnect,
                 enable_connect,
                 auto_play
             from configuration where rowid = 1"#
        )
        .fetch_one(&self.pool)
        .await?;

        let max_audio_quality = AudioQuality::from(configuration.max_audio_quality);
        let cache_directory = configuration
            .cache_directory
            .and_then(|x| PathBuf::from_str(&x).ok())
            .unwrap_or_else(|| self.default_cache_directory.clone());

        let cache_ttl_hours = match configuration.cache_ttl_hours {
            Some(value) => {
                u32::try_from(value).map_err(|_| PlayerError::DatabaseSerializationError {
                    message: format!("Invalid cache_ttl_hours value: {value}"),
                })?
            }
            None => 1,
        };
        let volume = configuration.volume.and_then(|x| x.to_f32()).unwrap_or(1.0);
        let use_file_based_streaming = configuration.use_file_based_streaming.unwrap_or(false);
        let auto_play = configuration.auto_play.unwrap_or(false);

        Ok(Configuration {
            max_audio_quality,
            cache_directory,
            cache_ttl_hours,
            use_file_based_streaming,
            volume,
            enable_disconnect: configuration.enable_disconnect,
            device_name: configuration.device_name,
            enable_connect: configuration.enable_connect,
            disconnect_server_url: configuration
                .disconnect_server_url
                .filter(|_| self.protected.is_none()),
            disconnect_password: configuration
                .disconnect_password
                .filter(|_| self.protected.is_none()),
            auto_play,
        })
    }

    pub async fn add_rfid_reference(
        &self,
        rfid_id: String,
        reference: ReferenceType,
    ) -> AppResult<()> {
        match reference {
            ReferenceType::Album(id) => {
                let id = Some(id);

                sqlx::query!(
                     "insert into rfid_references (id, reference_type, album_id, playlist_id) values ($1, $2, $3, $4) on conflict(id) do update set reference_type = excluded.reference_type, album_id = excluded.album_id, playlist_id = excluded.playlist_id returning *",
                     rfid_id,
                     1,
                     id,
                     None::<u32>,
                 ).fetch_one(&self.pool).await?;
            }
            ReferenceType::Playlist(id) => {
                let id = Some(id);

                sqlx::query!(
                     "insert into rfid_references (id, reference_type, album_id, playlist_id) values ($1, $2, $3, $4) on conflict(id) do update set reference_type = excluded.reference_type, album_id = excluded.album_id, playlist_id = excluded.playlist_id returning *",
                     rfid_id,
                     2,
                     None::<String>,
                     id,
                 ).fetch_one(&self.pool).await?;
            }
        }
        Ok(())
    }

    pub async fn get_reference(&self, id: &str) -> Option<ReferenceType> {
        let Ok(db_reference) = sqlx::query_as!(
            RFIDReference,
            "select * from rfid_references where id = $1",
            id
        )
        .fetch_one(&self.pool)
        .await
        else {
            return None;
        };

        match db_reference.reference_type {
            ReferenceTypeDatabase::Album => Some(ReferenceType::Album(db_reference.album_id?)),
            ReferenceTypeDatabase::Playlist => Some(ReferenceType::Playlist(
                db_reference.playlist_id.and_then(|x| x.to_u32())?,
            )),
        }
    }

    pub async fn clean_up_cache_entries(
        &self,
        older_than: time::Duration,
    ) -> AppResult<Vec<PathBuf>> {
        let cutoff = time::OffsetDateTime::now_utc().saturating_sub(older_than);
        let cutoff_str = cutoff
            .format(&time::format_description::well_known::Rfc3339)
            .map_err(|_| PlayerError::DatabaseSerializationError {
                message: "Error deserializing date".to_string(),
            })?;

        let rows = sqlx::query!(
            "SELECT path FROM cache_entries WHERE last_opened < ?",
            cutoff_str
        )
        .fetch_all(&self.pool)
        .await?;

        sqlx::query!(
            "DELETE FROM cache_entries WHERE last_opened < ?",
            cutoff_str
        )
        .execute(&self.pool)
        .await?;

        let paths: Vec<PathBuf> = rows
            .into_iter()
            .map(|row| PathBuf::from(row.path))
            .collect();

        Ok(paths)
    }

    pub async fn set_cache_entry(&self, path: &Path) -> AppResult<()> {
        let now = time::OffsetDateTime::now_utc()
            .format(&time::format_description::well_known::Rfc3339)
            .map_err(|_| PlayerError::DatabaseSerializationError {
                message: "Error deserializing date".to_string(),
            })?;

        let path_str: String = path.to_string_lossy().into_owned();

        sqlx::query!(
            r#"
                 insert into cache_entries (path, last_opened)
                 values (?, ?)
                 on conflict(path) do update set
                     path = excluded.path,
                     last_opened = excluded.last_opened
             "#,
            path_str,
            now
        )
        .execute(&self.pool)
        .await?;

        Ok(())
    }
}

#[derive(Debug, Clone, serde::Deserialize, serde::Serialize)]
pub enum ReferenceType {
    Album(String),
    Playlist(u32),
}

#[derive(sqlx::FromRow)]
struct RFIDReference {
    #[allow(dead_code)]
    id: String,
    reference_type: ReferenceTypeDatabase,
    album_id: Option<String>,
    playlist_id: Option<i64>,
}

enum ReferenceTypeDatabase {
    Album = 1,
    Playlist = 2,
}

impl From<i64> for ReferenceTypeDatabase {
    fn from(value: i64) -> Self {
        match value {
            1 => Self::Album,
            _ => Self::Playlist,
        }
    }
}

#[cfg(unix)]
fn prepare_private_database(path: &Path) -> AppResult<()> {
    use std::os::unix::fs::{MetadataExt, OpenOptionsExt, PermissionsExt};

    let parent = path.parent().ok_or(PlayerError::DatabaseLocationError)?;
    let info = parent
        .symlink_metadata()
        .map_err(|_| PlayerError::DatabaseLocationError)?;
    // SAFETY: geteuid has no arguments and cannot fail.
    let uid = unsafe { libc::geteuid() };
    if !info.is_dir() || info.uid() != uid || info.permissions().mode() & 0o777 != 0o700 {
        return Err(PlayerError::DatabaseLocationError);
    }
    let file = std::fs::OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .mode(0o600)
        .custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK)
        .open(path)
        .map_err(|_| PlayerError::DatabaseLocationError)?;
    let protected = |metadata: &std::fs::Metadata| {
        metadata.is_file()
            && metadata.nlink() == 1
            && metadata.uid() == uid
            && metadata.permissions().mode() & 0o777 == 0o600
    };
    if !protected(
        &file
            .metadata()
            .map_err(|_| PlayerError::DatabaseLocationError)?,
    ) {
        return Err(PlayerError::DatabaseLocationError);
    }
    for extension in ["db-wal", "db-shm", "db-journal"] {
        match path.with_extension(extension).symlink_metadata() {
            Ok(metadata) if protected(&metadata) => {}
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
            _ => return Err(PlayerError::DatabaseLocationError),
        }
    }
    Ok(())
}

struct DatabaseCredentials {
    user_auth_token: Option<String>,
    user_id: Option<i64>,
}

#[derive(Clone, serde::Serialize, serde::Deserialize)]
pub struct Credentials {
    pub user_auth_token: String,
    pub user_id: i64,
}

impl From<OAuthResult> for Credentials {
    fn from(value: OAuthResult) -> Self {
        Self {
            user_auth_token: value.user_auth_token,
            user_id: value.user_id,
        }
    }
}

impl Credentials {
    /// The account of the Qobuz app that handed a Connect session over on the LAN.
    #[must_use]
    pub fn delegated(token: String) -> Self {
        Self {
            user_id: delegated_user_id(&token).unwrap_or_default(),
            user_auth_token: token,
        }
    }
}

struct DatabaseConfiguration {
    max_audio_quality: Option<i64>,
    cache_directory: Option<String>,
    cache_ttl_hours: Option<i64>,
    volume: Option<f64>,
    use_file_based_streaming: Option<bool>,
    enable_disconnect: bool,
    disconnect_server_url: Option<String>,
    disconnect_password: Option<String>,
    enable_connect: bool,
    device_name: Option<String>,
    auto_play: Option<bool>,
}

#[derive(Default)]
pub struct Configuration {
    pub max_audio_quality: AudioQuality,
    pub use_file_based_streaming: bool,
    pub cache_directory: PathBuf,
    pub cache_ttl_hours: u32,
    pub volume: f32,
    pub enable_disconnect: bool,
    pub disconnect_server_url: Option<String>,
    pub disconnect_password: Option<String>,
    pub enable_connect: bool,
    pub device_name: Option<String>,
    pub auto_play: bool,
}

#[derive(Debug, sqlx::FromRow, serde::Deserialize)]
struct TracklistDb {
    tracklist: Json<Tracklist>,
}

// Legacy SQL and offline migration metadata are shared with the other frontends.
async fn protect_sqlite(pool: &Pool<Sqlite>) -> AppResult<()> {
    let mut tx = pool.begin_with("BEGIN IMMEDIATE").await?;
    let contains_secrets: bool = sqlx::query_scalar(
        "SELECT EXISTS (SELECT 1 FROM credentials WHERE user_auth_token IS NOT NULL
         OR user_id IS NOT NULL OR bundle IS NOT NULL OR app_id IS NOT NULL OR timezone_secrets IS NOT NULL)
         OR EXISTS (SELECT 1 FROM configuration WHERE disconnect_password IS NOT NULL
         OR disconnect_server_url IS NOT NULL)",
    )
    .fetch_one(&mut *tx)
    .await?;
    if contains_secrets {
        return Err(PlayerError::UnprotectedProfile);
    }

    sqlx::raw_sql(
        r"
        CREATE TRIGGER IF NOT EXISTS qobine_block_credential_insert BEFORE INSERT ON credentials
        WHEN NEW.user_auth_token IS NOT NULL OR NEW.user_id IS NOT NULL OR NEW.bundle IS NOT NULL
          OR NEW.app_id IS NOT NULL OR NEW.timezone_secrets IS NOT NULL
        BEGIN SELECT RAISE(ABORT, 'Qobine profile requires protected storage'); END;

        CREATE TRIGGER IF NOT EXISTS qobine_block_credential_update BEFORE UPDATE ON credentials
        WHEN NEW.user_auth_token IS NOT NULL OR NEW.user_id IS NOT NULL OR NEW.bundle IS NOT NULL
          OR NEW.app_id IS NOT NULL OR NEW.timezone_secrets IS NOT NULL
        BEGIN SELECT RAISE(ABORT, 'Qobine profile requires protected storage'); END;

        CREATE TRIGGER IF NOT EXISTS qobine_block_disconnect_insert BEFORE INSERT ON configuration
        WHEN NEW.disconnect_password IS NOT NULL OR NEW.disconnect_server_url IS NOT NULL
        BEGIN SELECT RAISE(ABORT, 'Qobine profile requires protected storage'); END;

        CREATE TRIGGER IF NOT EXISTS qobine_block_disconnect_update BEFORE UPDATE ON configuration
        WHEN NEW.disconnect_password IS NOT NULL OR NEW.disconnect_server_url IS NOT NULL
        BEGIN SELECT RAISE(ABORT, 'Qobine profile requires protected storage'); END;
        ",
    )
    .execute(&mut *tx)
    .await?;
    tx.commit().await?;
    Ok(())
}

async fn create_credentials_row(pool: &Pool<Sqlite>) -> AppResult<()> {
    let rowid = 1;
    sqlx::query!(
        "insert or ignore into credentials (rowid) values (?1)",
        rowid
    )
    .execute(pool)
    .await?;
    Ok(())
}

async fn create_configuration(pool: &Pool<Sqlite>) -> AppResult<()> {
    let rowid = 1;
    sqlx::query!(
        "insert or ignore into configuration (rowid) values (?1)",
        rowid
    )
    .execute(pool)
    .await?;
    Ok(())
}

#[allow(clippy::unwrap_used)]
#[cfg(test)]
mod tests {
    use super::*;
    use time::{Duration, OffsetDateTime};

    #[derive(Default)]
    struct FixtureStore {
        records: tokio::sync::Mutex<std::collections::HashMap<&'static str, Zeroizing<Vec<u8>>>>,
        locked: std::sync::atomic::AtomicBool,
    }

    #[async_trait::async_trait]
    impl ProtectedStore for FixtureStore {
        async fn read(
            &self,
            record: SecretRecord,
        ) -> Result<Option<Zeroizing<Vec<u8>>>, StorageError> {
            if self.locked.load(std::sync::atomic::Ordering::Relaxed) {
                return Err(StorageError::Locked);
            }
            Ok(self.records.lock().await.get(record.name()).cloned())
        }

        async fn write(
            &self,
            record: SecretRecord,
            data: Zeroizing<Vec<u8>>,
        ) -> Result<(), StorageError> {
            self.records.lock().await.insert(record.name(), data);
            Ok(())
        }

        async fn remove(&self, record: SecretRecord) -> Result<(), StorageError> {
            if self.locked.load(std::sync::atomic::Ordering::Relaxed) {
                return Err(StorageError::Locked);
            }
            self.records.lock().await.remove(record.name());
            Ok(())
        }
    }

    #[tokio::test]
    async fn discover_genres_are_private_per_account_and_can_be_reset() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("data.db");
        let store = Arc::new(FixtureStore::default());
        let database = Database::open(path.clone(), PathBuf::new(), Some(store.clone()))
            .await
            .unwrap();
        assert!(database.discover_genres(17).await.unwrap().is_empty());
        let (first, second) = tokio::join!(
            database.set_discover_genres(17, BTreeSet::from([10, 20])),
            database.set_discover_genres(28, BTreeSet::from([30])),
        );
        first.unwrap();
        second.unwrap();
        assert!(
            database
                .set_discover_genres(0, BTreeSet::from([4]))
                .await
                .is_err()
        );
        database.pool.close().await;

        let reopened = Database::open(path, PathBuf::new(), Some(store.clone()))
            .await
            .unwrap();
        assert_eq!(
            reopened.discover_genres(17).await.unwrap(),
            BTreeSet::from([10, 20])
        );
        assert_eq!(
            reopened.discover_genres(28).await.unwrap(),
            BTreeSet::from([30])
        );
        store
            .locked
            .store(true, std::sync::atomic::Ordering::Relaxed);
        assert!(
            reopened
                .set_discover_genres(17, BTreeSet::new())
                .await
                .is_err()
        );
        store
            .locked
            .store(false, std::sync::atomic::Ordering::Relaxed);
        assert_eq!(
            reopened.discover_genres(17).await.unwrap(),
            BTreeSet::from([10, 20])
        );
        reopened
            .set_discover_genres(17, BTreeSet::new())
            .await
            .unwrap();
        assert!(reopened.discover_genres(17).await.unwrap().is_empty());
        assert_eq!(
            reopened.discover_genres(28).await.unwrap(),
            BTreeSet::from([30])
        );
        reopened
            .set_discover_genres(28, BTreeSet::new())
            .await
            .unwrap();
        assert!(
            !store
                .records
                .lock()
                .await
                .contains_key(SecretRecord::DiscoverPreferences.name())
        );
    }

    #[tokio::test]
    async fn max_audio_quality_survives_reopening_a_protected_profile() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("data.db");
        let store = Arc::new(FixtureStore::default());
        let database = Database::open(path.clone(), PathBuf::new(), Some(store.clone()))
            .await
            .unwrap();
        database
            .set_max_audio_quality(AudioQuality::HIFI96)
            .await
            .unwrap();
        database.pool.close().await;
        let reopened = Database::open(path, PathBuf::new(), Some(store))
            .await
            .unwrap();
        assert_eq!(
            reopened
                .get_configuration()
                .await
                .unwrap()
                .max_audio_quality,
            AudioQuality::HIFI96
        );
    }

    #[tokio::test]
    async fn bundled_sqlite_meets_security_baseline() {
        let version = Database::sqlite_version().await.unwrap();
        let version: Vec<u32> = version
            .split('.')
            .map(|part| part.parse().unwrap())
            .collect();
        assert!(version.as_slice() >= &[3, 54, 0]);
    }

    #[tokio::test]
    async fn corrupt_database_is_not_replaced_and_can_be_restored() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("data.db");
        let store = Arc::new(FixtureStore::default());
        let db = Database::open(path.clone(), PathBuf::new(), Some(store.clone()))
            .await
            .unwrap();
        db.set_volume(0.25).await.unwrap();
        db.pool.close().await;
        let database = std::fs::read(&path).unwrap();
        let invalid = b"synthetic file with an invalid SQLite header";
        std::fs::write(&path, invalid).unwrap();

        assert!(
            Database::open(path.clone(), PathBuf::new(), Some(store.clone()))
                .await
                .is_err()
        );
        assert_eq!(std::fs::read(&path).unwrap(), invalid);

        std::fs::write(&path, database).unwrap();
        let db = Database::open(path, PathBuf::new(), Some(store))
            .await
            .unwrap();
        assert_eq!(
            db.get_configuration().await.unwrap().volume.to_bits(),
            0.25_f32.to_bits()
        );
        let integrity: String = sqlx::query_scalar("PRAGMA integrity_check")
            .fetch_one(&db.pool)
            .await
            .unwrap();
        assert_eq!(integrity, "ok");
    }

    #[sqlx::test]
    async fn failed_migration_preserves_settings_and_protection(pool: Pool<Sqlite>) {
        let store = Arc::new(FixtureStore::default());
        let db = Database::init(pool.clone(), PathBuf::new(), Some(store.clone()))
            .await
            .unwrap();
        db.set_volume(0.25).await.unwrap();
        // Simulate recovery from a schema with the last DDL applied but no matching history.
        let latest: i64 = sqlx::query_scalar("SELECT max(version) FROM _sqlx_migrations")
            .fetch_one(&pool)
            .await
            .unwrap();
        sqlx::query("DELETE FROM _sqlx_migrations WHERE version = ?")
            .bind(latest)
            .execute(&pool)
            .await
            .unwrap();

        assert!(matches!(
            Database::init(pool.clone(), PathBuf::new(), Some(store)).await,
            Err(PlayerError::DatabaseMigrationError)
        ));
        let migration_count: i64 =
            sqlx::query_scalar("SELECT count(*) FROM _sqlx_migrations WHERE version = ?")
                .bind(latest)
                .fetch_one(&pool)
                .await
                .unwrap();
        assert_eq!(migration_count, 0);
        assert_eq!(
            db.get_configuration().await.unwrap().volume.to_bits(),
            0.25_f32.to_bits()
        );
        assert!(
            sqlx::query("UPDATE credentials SET user_auth_token = 'synthetic' WHERE rowid = 1")
                .execute(&pool)
                .await
                .is_err()
        );
    }

    #[sqlx::test]
    async fn logout_resets_player_and_persisted_queue_without_removing_disconnect(
        pool: Pool<Sqlite>,
    ) {
        let store = Arc::new(FixtureStore::default());
        let database = Arc::new(
            Database::init(pool.clone(), PathBuf::new(), Some(store.clone()))
                .await
                .unwrap(),
        );
        database.set_volume(0.25).await.unwrap();
        database
            .set_credentials(Some(Credentials {
                user_id: 42,
                user_auth_token: "synthetic-login".into(),
            }))
            .await
            .unwrap();
        database
            .set_disconnect_config("https://example.test", "synthetic-disconnect", "fixture")
            .await
            .unwrap();
        let mut queue = Tracklist::default();
        queue.push_track(controls_module::models::Track {
            id: 42,
            title: "Synthetic playback".into(),
            ..controls_module::models::Track::default()
        });
        queue.push_track(controls_module::models::Track {
            id: 42,
            ..Default::default()
        });
        queue.push_track(controls_module::models::Track {
            id: 43,
            ..Default::default()
        });
        queue.skip_to_track(1);
        queue.set_shuffle(true, |_| {});
        queue.set_repeat(controls_module::tracklist::RepeatMode::One);
        database.set_tracklist(&queue).await.unwrap();
        let before_logout = Database::init(pool.clone(), PathBuf::new(), Some(store.clone()))
            .await
            .unwrap();
        assert_eq!(before_logout.get_tracklist().await.as_ref(), Some(&queue));

        let client = Arc::new(crate::client::StreamClient::new(
            None,
            AudioQuality::Mp3,
            false,
            database.clone(),
        ));
        let mut player = crate::player::Player::new(
            queue,
            client,
            0.25,
            false,
            Arc::new(crate::notification::NotificationBroadcast::new()),
            Path::new("fixture-cache"),
            database.clone(),
            None,
            None,
            None,
        )
        .unwrap();
        player
            .status_sender()
            .send_replace(controls_module::Status::Playing);
        player
            .position_sender()
            .send_replace(std::time::Duration::from_secs(7));

        let current = player.tracklist();
        let playing = current.borrow().current_queue_id();
        player.reshuffle_entire_queue().await.unwrap();
        assert_eq!(current.borrow().current_queue_id(), playing);
        assert_eq!(current.borrow().current_position(), 0);
        assert_eq!(current.borrow().total(), 3);
        assert_eq!(*player.status().borrow(), controls_module::Status::Playing);
        assert_eq!(
            *player.position().borrow(),
            std::time::Duration::from_secs(7)
        );
        assert_eq!(
            database.get_tracklist().await.as_ref(),
            Some(&*current.borrow()),
        );

        database.set_credentials(None).await.unwrap();
        player.reset_after_sign_out().await.unwrap();

        assert!(current.borrow().queue().is_empty());
        assert!(!current.borrow().shuffle());
        assert_eq!(
            current.borrow().repeat(),
            controls_module::tracklist::RepeatMode::Off
        );
        assert_eq!(*player.status().borrow(), controls_module::Status::Paused);
        assert_eq!(*player.position().borrow(), std::time::Duration::ZERO);

        let reopened = Database::init(pool, PathBuf::new(), Some(store))
            .await
            .unwrap();
        assert!(reopened.get_tracklist().await.is_none());
        assert!(reopened.get_credentials().await.unwrap().is_none());
        assert!(reopened.protected_disconnect().await.unwrap().is_some());
        assert_eq!(
            reopened.get_configuration().await.unwrap().volume.to_bits(),
            0.25_f32.to_bits()
        );
        reopened
            .set_credentials(Some(Credentials {
                user_id: 43,
                user_auth_token: "synthetic-new-login".into(),
            }))
            .await
            .unwrap();
        assert!(reopened.get_tracklist().await.is_none());
    }

    #[sqlx::test]
    async fn protected_profile_keeps_credentials_and_disconnect_out_of_sqlite(pool: Pool<Sqlite>) {
        const FIXTURE_TOKEN: &str = "synthetic-oauth-fixture";
        let store = Arc::new(FixtureStore::default());
        let db = Database::init(pool.clone(), PathBuf::new(), Some(store.clone()))
            .await
            .unwrap();
        db.set_credentials(Some(Credentials {
            user_id: 42,
            user_auth_token: FIXTURE_TOKEN.into(),
        }))
        .await
        .unwrap();
        db.set_disconnect_config("https://example.test", "synthetic-disconnect", "fixture")
            .await
            .unwrap();
        db.set_secrets(&Secrets {
            bundle: "fixture-bundle".into(),
            app_id: "fixture-app".into(),
            timezone_secrets: [("test".into(), "synthetic-service-key".into())].into(),
        })
        .await
        .unwrap();
        let empty: i64 = sqlx::query_scalar("SELECT count(*) FROM credentials WHERE user_auth_token IS NULL AND user_id IS NULL AND timezone_secrets IS NULL AND bundle IS NULL AND app_id IS NULL")
            .fetch_one(&pool).await.unwrap();
        assert_eq!(empty, 1);
        let empty: i64 = sqlx::query_scalar("SELECT count(*) FROM configuration WHERE disconnect_password IS NULL AND disconnect_server_url IS NULL")
            .fetch_one(&pool).await.unwrap();
        assert_eq!(empty, 1);

        let reopened = Database::init(pool, PathBuf::new(), Some(store.clone()))
            .await
            .unwrap();
        assert_eq!(
            reopened
                .get_credentials()
                .await
                .unwrap()
                .unwrap()
                .user_auth_token,
            FIXTURE_TOKEN
        );
        assert_eq!(
            reopened.protected_disconnect().await.unwrap().unwrap().1,
            "synthetic-disconnect"
        );
        store
            .locked
            .store(true, std::sync::atomic::Ordering::Relaxed);
        assert!(matches!(
            reopened.get_credentials().await,
            Err(PlayerError::ProtectedStorage {
                source: StorageError::Locked
            })
        ));
        assert!(reopened.set_credentials(None).await.is_err());
        store
            .locked
            .store(false, std::sync::atomic::Ordering::Relaxed);
        assert!(reopened.get_credentials().await.unwrap().is_some());
        reopened.set_credentials(None).await.unwrap();
        assert!(reopened.get_credentials().await.unwrap().is_none());
        assert!(reopened.protected_disconnect().await.unwrap().is_some());
    }

    #[sqlx::test]
    async fn protected_sqlite_rejects_plaintext_even_through_legacy_calls(pool: Pool<Sqlite>) {
        let store = Arc::new(FixtureStore::default());
        Database::init(pool.clone(), PathBuf::new(), Some(store))
            .await
            .unwrap();
        let legacy = Database::init(pool.clone(), PathBuf::new(), None)
            .await
            .unwrap();
        assert!(
            legacy
                .set_credentials(Some(Credentials {
                    user_id: 1,
                    user_auth_token: "synthetic-legacy-token".into()
                }))
                .await
                .is_err()
        );
        assert!(
            legacy
                .set_disconnect_config("https://example.test", "synthetic", "fixture")
                .await
                .is_err()
        );
        assert!(
            legacy
                .set_secrets(&Secrets {
                    bundle: "synthetic".into(),
                    app_id: "fixture".into(),
                    timezone_secrets: std::collections::HashMap::new(),
                })
                .await
                .is_err()
        );
        assert!(
            sqlx::query("INSERT INTO credentials (rowid, user_auth_token) VALUES (2, 'synthetic')")
                .execute(&pool)
                .await
                .is_err()
        );
        assert!(
            sqlx::query(
                "INSERT INTO configuration (rowid, disconnect_password) VALUES (2, 'synthetic')"
            )
            .execute(&pool)
            .await
            .is_err()
        );
        legacy.set_volume(0.5).await.unwrap();
        assert!(legacy.get_credentials().await.unwrap().is_none());
        assert!(
            legacy
                .get_configuration()
                .await
                .unwrap()
                .disconnect_password
                .is_none()
        );
    }

    #[sqlx::test]
    async fn existing_plaintext_is_rejected_and_preserved(pool: Pool<Sqlite>) {
        let legacy = Database::init(pool.clone(), PathBuf::new(), None)
            .await
            .unwrap();
        legacy
            .set_credentials(Some(Credentials {
                user_id: 1,
                user_auth_token: "synthetic-legacy-token".into(),
            }))
            .await
            .unwrap();

        assert!(matches!(
            Database::init(
                pool,
                PathBuf::new(),
                Some(Arc::new(FixtureStore::default()))
            )
            .await,
            Err(PlayerError::UnprotectedProfile)
        ));
        assert_eq!(
            legacy
                .get_credentials()
                .await
                .unwrap()
                .unwrap()
                .user_auth_token,
            "synthetic-legacy-token"
        );
    }

    #[sqlx::test]
    async fn profile_cache_defaults_allow_explicit_overrides(pool: Pool<Sqlite>) {
        let default_path = PathBuf::from("profile-cache");
        let selected_path = std::env::temp_dir().canonicalize().unwrap();
        let db = Database::init(pool, default_path.clone(), None)
            .await
            .unwrap();

        assert_eq!(
            db.get_configuration().await.unwrap().cache_directory,
            default_path
        );
        db.set_cache_directory(&selected_path).await.unwrap();
        assert_eq!(
            db.get_configuration().await.unwrap().cache_directory,
            selected_path
        );
    }

    #[sqlx::test]
    async fn secrets_round_trip(pool: sqlx::Pool<sqlx::Sqlite>) {
        let db = Database::init(pool, std::env::temp_dir(), None)
            .await
            .unwrap();
        assert_eq!(db.get_secrets().await.unwrap(), None);

        let secrets = qobuz_client::client::Secrets {
            bundle: "/resources/1.0.0-a001/bundle.js".to_owned(),
            app_id: "123".to_owned(),
            timezone_secrets: std::collections::HashMap::from([(
                "Berlin".to_owned(),
                "s".to_owned(),
            )]),
        };
        db.set_secrets(&secrets).await.unwrap();
        assert_eq!(db.get_secrets().await.unwrap(), Some(secrets));
    }

    #[sqlx::test]
    async fn clean_up_cache_entries(pool: sqlx::Pool<sqlx::Sqlite>) {
        let db = Database::init(pool, std::env::temp_dir(), None)
            .await
            .unwrap();

        let old_path_str = "path/old";
        let old_path = Path::new(old_path_str);
        let new_path_str = "path/new";
        let new_path = Path::new(new_path_str);
        db.set_cache_entry(old_path).await.unwrap();
        db.set_cache_entry(new_path).await.unwrap();

        let old_time = OffsetDateTime::now_utc().saturating_sub(Duration::days(10));
        let old_time = old_time
            .format(&time::format_description::well_known::Rfc3339)
            .unwrap();

        sqlx::query("update cache_entries set last_opened = ? where path = ?")
            .bind(&old_time)
            .bind(old_path_str)
            .execute(&db.pool)
            .await
            .unwrap();

        let deleted = db.clean_up_cache_entries(Duration::days(5)).await.unwrap();

        let remaining: Vec<_> = sqlx::query_scalar::<_, String>("select path from cache_entries")
            .fetch_all(&db.pool)
            .await
            .unwrap();

        assert_eq!(remaining, vec![new_path_str]);
        assert_eq!(deleted, vec![old_path]);
    }
}
