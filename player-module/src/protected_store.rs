use async_trait::async_trait;
use zeroize::Zeroizing;

#[derive(Clone, Copy)]
pub enum SecretRecord {
    Qobuz,
    Disconnect,
    DiscoverPreferences,
}

impl SecretRecord {
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Qobuz => "qobuz",
            Self::Disconnect => "disconnect",
            Self::DiscoverPreferences => "discover-preferences",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StorageError {
    Unavailable,
    Locked,
    Cancelled,
    Unreadable,
    Integrity,
    Write,
}

impl std::fmt::Display for StorageError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::Unavailable => {
                "Protected storage is unavailable. Set up the system keyring and try again."
            }
            Self::Locked => "The system keyring is locked. Unlock it and try again.",
            Self::Cancelled => "The keyring request was cancelled. Try again when ready.",
            Self::Unreadable => {
                "Protected storage could not be read. Check the keyring and try again."
            }
            Self::Integrity => {
                "The stored data no longer matches the keyring or is damaged. The data was kept."
            }
            Self::Write => {
                "Protected storage could not be updated. Check the keyring and local storage."
            }
        })
    }
}

impl std::error::Error for StorageError {}

pub const MAX_SECRET_BYTES: usize = 16 * 1024;

#[async_trait]
pub trait ProtectedStore: Send + Sync {
    async fn read(&self, record: SecretRecord) -> Result<Option<Zeroizing<Vec<u8>>>, StorageError>;
    async fn write(
        &self,
        record: SecretRecord,
        data: Zeroizing<Vec<u8>>,
    ) -> Result<(), StorageError>;
    async fn remove(&self, record: SecretRecord) -> Result<(), StorageError>;
}
