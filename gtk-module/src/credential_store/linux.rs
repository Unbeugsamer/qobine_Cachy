use std::{future::Future, path::PathBuf, time::Duration};

use super::{ProtectedStore, SecretRecord, StorageError, Zeroizing, async_trait};
use futures::{FutureExt, future::Either};
use gtk4::gio;

mod portal;
mod sealed;
mod service;

type Bytes = Zeroizing<Vec<u8>>;
type Result<T> = std::result::Result<T, StorageError>;

pub(super) struct SystemStore {
    directory: Option<PathBuf>,
    operations: tokio::sync::Mutex<()>,
}

impl SystemStore {
    pub(super) fn new() -> Option<Self> {
        let flatpak = std::path::Path::new("/.flatpak-info");
        let directory = if flatpak.is_file() {
            let metadata = glib::KeyFile::new();
            metadata
                .load_from_file(flatpak, glib::KeyFileFlags::NONE)
                .ok()?;
            if metadata.string("Application", "name").ok()?.as_str() != crate::APP_ID {
                return None;
            }
            Some(
                glib::user_data_dir()
                    .join(crate::PROFILE_NAME)
                    .join("credentials-v1"),
            )
        } else {
            None
        };
        Some(Self {
            directory,
            operations: tokio::sync::Mutex::new(()),
        })
    }
}

#[async_trait]
impl ProtectedStore for SystemStore {
    async fn read(&self, record: SecretRecord) -> Result<Option<Bytes>> {
        let _guard = self.operations.lock().await;
        let directory = self.directory.clone();
        on_glib(move || async move {
            if let Some(directory) = directory {
                let master = portal::retrieve().await?;
                sealed::read(&directory, record, &master)
            } else {
                service::read(record).await
            }
        })
        .await
    }

    async fn write(&self, record: SecretRecord, data: Bytes) -> Result<()> {
        let _guard = self.operations.lock().await;
        let directory = self.directory.clone();
        on_glib(move || async move {
            if let Some(directory) = directory {
                let master = portal::retrieve().await?;
                sealed::write(&directory, record, &master, data)
            } else {
                service::write(record, &data).await
            }
        })
        .await
    }

    async fn remove(&self, record: SecretRecord) -> Result<()> {
        let _guard = self.operations.lock().await;
        let directory = self.directory.clone();
        on_glib(move || async move {
            if let Some(directory) = directory {
                let master = portal::retrieve().await?;
                sealed::remove(&directory, record, &master)
            } else {
                service::remove(record).await
            }
        })
        .await
    }
}

async fn on_glib<T, F, R>(work: F) -> Result<T>
where
    T: Send + 'static,
    F: FnOnce() -> R + Send + 'static,
    R: Future<Output = Result<T>>,
{
    tokio::task::spawn_blocking(move || {
        let context = glib::MainContext::new();
        context
            .with_thread_default(|| context.block_on(work()))
            .unwrap_or(Err(StorageError::Unavailable))
    })
    .await
    .map_err(|_| StorageError::Unavailable)?
}

async fn bounded<T>(future: impl Future<Output = Result<T>>, failure: StorageError) -> Result<T> {
    match futures::future::select(
        future.boxed_local(),
        glib::timeout_future(Duration::from_secs(25)),
    )
    .await
    {
        Either::Left((result, _)) => result,
        Either::Right(_) => Err(failure),
    }
}

fn dbus_error(error: &glib::Error, failure: StorageError) -> StorageError {
    match gio::DBusError::remote_error(error).as_deref() {
        Some(
            "org.freedesktop.DBus.Error.ServiceUnknown"
            | "org.freedesktop.DBus.Error.NameHasNoOwner"
            | "org.freedesktop.DBus.Error.UnknownInterface"
            | "org.freedesktop.DBus.Error.UnknownMethod"
            | "org.freedesktop.DBus.Error.UnknownObject",
        ) => StorageError::Unavailable,
        Some("org.freedesktop.Secret.Error.IsLocked") => StorageError::Locked,
        _ if error.matches(gio::IOErrorEnum::Cancelled) => StorageError::Cancelled,
        _ => failure,
    }
}
