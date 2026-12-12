use std::sync::Arc;

use async_trait::async_trait;
use player_module::protected_store::{ProtectedStore, SecretRecord, StorageError};
use zeroize::Zeroizing;

#[cfg(target_os = "linux")]
mod linux;

#[must_use]
pub fn system_store() -> Arc<dyn ProtectedStore> {
    #[cfg(target_os = "linux")]
    {
        if let Some(store) = linux::SystemStore::new() {
            Arc::new(store)
        } else {
            Arc::new(Unavailable)
        }
    }
    #[cfg(not(target_os = "linux"))]
    {
        Arc::new(Unavailable)
    }
}

struct Unavailable;

#[cfg(test)]
pub(crate) async fn fixture_database(
    root: &std::path::Path,
) -> player_module::AppResult<player_module::database::Database> {
    let profile = root.join("profile");
    player_module::database::Database::new_for_protected_app(
        &profile.to_string_lossy(),
        Arc::new(Unavailable),
    )
    .await
}

#[async_trait]
impl ProtectedStore for Unavailable {
    async fn read(&self, _: SecretRecord) -> Result<Option<Zeroizing<Vec<u8>>>, StorageError> {
        Err(StorageError::Unavailable)
    }

    async fn write(&self, _: SecretRecord, _: Zeroizing<Vec<u8>>) -> Result<(), StorageError> {
        Err(StorageError::Unavailable)
    }

    async fn remove(&self, _: SecretRecord) -> Result<(), StorageError> {
        Err(StorageError::Unavailable)
    }
}
