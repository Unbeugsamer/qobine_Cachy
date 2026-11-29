use std::{
    fs::{self, DirBuilder, File, OpenOptions},
    io::{Read, Write},
    os::unix::fs::{DirBuilderExt, MetadataExt, OpenOptionsExt, PermissionsExt},
    path::{Path, PathBuf},
};

use player_module::protected_store::MAX_SECRET_BYTES;
use ring::{
    aead::{self, Aad, LessSafeKey, Nonce, UnboundKey},
    hkdf,
    rand::{SecureRandom, SystemRandom},
};
use zeroize::Zeroizing;

use super::{Bytes, Result, SecretRecord, StorageError};

const VERSION: &[u8; 8] = b"QOPSEC01";
const MAX_FILE: usize = VERSION.len() + aead::NONCE_LEN + MAX_SECRET_BYTES + aead::MAX_TAG_LEN;

fn key(master: &[u8], record: SecretRecord) -> Result<LessSafeKey> {
    let salt = hkdf::Salt::new(hkdf::HKDF_SHA256, crate::APP_ID.as_bytes());
    let prk = salt.extract(master);
    let info = [VERSION.as_slice(), record.name().as_bytes()];
    let okm = prk
        .expand(&info, &aead::CHACHA20_POLY1305)
        .map_err(|_| StorageError::Integrity)?;
    let mut bytes = Zeroizing::new([0; 32]);
    okm.fill(bytes.as_mut())
        .map_err(|_| StorageError::Integrity)?;
    UnboundKey::new(&aead::CHACHA20_POLY1305, bytes.as_ref())
        .map(LessSafeKey::new)
        .map_err(|_| StorageError::Integrity)
}

fn encode(master: &[u8], record: SecretRecord, clear: Bytes) -> Result<Vec<u8>> {
    if clear.len() > MAX_SECRET_BYTES {
        return Err(StorageError::Write);
    }
    let mut nonce = [0; aead::NONCE_LEN];
    SystemRandom::new()
        .fill(&mut nonce)
        .map_err(|_| StorageError::Write)?;
    let mut bytes = clear;
    let tag = key(master, record)?
        .seal_in_place_separate_tag(
            Nonce::assume_unique_for_key(nonce),
            Aad::from(VERSION),
            &mut bytes,
        )
        .map_err(|_| StorageError::Write)?;
    let mut wire = Vec::with_capacity(MAX_FILE);
    wire.extend_from_slice(VERSION);
    wire.extend_from_slice(&nonce);
    wire.extend_from_slice(&bytes);
    wire.extend_from_slice(tag.as_ref());
    Ok(wire)
}

fn decode(master: &[u8], record: SecretRecord, wire: &[u8]) -> Result<Bytes> {
    let rest = wire.strip_prefix(VERSION).ok_or(StorageError::Integrity)?;
    let (nonce, ciphertext) = rest
        .split_at_checked(aead::NONCE_LEN)
        .ok_or(StorageError::Integrity)?;
    let nonce = Nonce::try_assume_unique_for_key(nonce).map_err(|_| StorageError::Integrity)?;
    let mut buffer = Bytes::new(ciphertext.to_vec());
    let size = key(master, record)?
        .open_in_place(nonce, Aad::from(VERSION), &mut buffer)
        .map_err(|_| StorageError::Integrity)?
        .len();
    buffer.truncate(size);
    Ok(buffer)
}

fn file_path(directory: &Path, record: SecretRecord) -> Result<PathBuf> {
    DirBuilder::new()
        .mode(0o700)
        .recursive(true)
        .create(directory)
        .map_err(|_| StorageError::Unreadable)?;
    let metadata = directory
        .symlink_metadata()
        .map_err(|_| StorageError::Unreadable)?;
    let parent = directory.parent().ok_or(StorageError::Unreadable)?;
    let parent = parent
        .symlink_metadata()
        .map_err(|_| StorageError::Unreadable)?;
    if ![metadata, parent].iter().all(|info| {
        info.is_dir() && info.permissions().mode() & 0o777 == 0o700 && info.uid() == effective_uid()
    }) {
        return Err(StorageError::Unreadable);
    }
    Ok(directory.join(format!("{}.sealed", record.name())))
}

fn effective_uid() -> u32 {
    // SAFETY: geteuid has no arguments and cannot fail.
    unsafe { libc::geteuid() }
}

pub(super) fn read(directory: &Path, record: SecretRecord, master: &[u8]) -> Result<Option<Bytes>> {
    let path = file_path(directory, record)?;
    let file = match OpenOptions::new()
        .read(true)
        .custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK)
        .open(path)
    {
        Ok(file) => file,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(_) => return Err(StorageError::Unreadable),
    };
    let info = file.metadata().map_err(|_| StorageError::Unreadable)?;
    if !info.is_file()
        || info.nlink() != 1
        || info.uid() != effective_uid()
        || info.permissions().mode() & 0o777 != 0o600
    {
        return Err(StorageError::Unreadable);
    }
    let mut wire = Vec::new();
    file.take(u64::try_from(MAX_FILE + 1).map_err(|_| StorageError::Unreadable)?)
        .read_to_end(&mut wire)
        .map_err(|_| StorageError::Unreadable)?;
    if wire.len() > MAX_FILE {
        return Err(StorageError::Integrity);
    }
    decode(master, record, &wire).map(Some)
}

pub(super) fn write(
    directory: &Path,
    record: SecretRecord,
    master: &[u8],
    data: Bytes,
) -> Result<()> {
    // Do not overwrite an existing envelope that this key cannot authenticate.
    read(directory, record, master)?;
    let path = file_path(directory, record)?;
    let wire = encode(master, record, data)?;
    let mut temporary =
        tempfile::NamedTempFile::new_in(directory).map_err(|_| StorageError::Write)?;
    temporary
        .write_all(&wire)
        .and_then(|()| temporary.as_file().sync_all())
        .map_err(|_| StorageError::Write)?;
    temporary.persist(path).map_err(|_| StorageError::Write)?;
    sync_directory(directory)
}

pub(super) fn remove(directory: &Path, record: SecretRecord, master: &[u8]) -> Result<()> {
    if read(directory, record, master)?.is_some() {
        fs::remove_file(file_path(directory, record)?).map_err(|_| StorageError::Write)?;
        sync_directory(directory)?;
    }
    Ok(())
}

fn sync_directory(directory: &Path) -> Result<()> {
    File::open(directory)
        .and_then(|file| file.sync_all())
        .map_err(|_| StorageError::Write)
}

#[cfg(test)]
#[allow(clippy::panic_in_result_fn)]
mod tests {
    use super::*;

    const MASTER: &[u8] = b"synthetic-portal-key-for-test-only";
    const PAYLOAD: &[u8] = b"synthetic-account-data-never-serialized-in-clear";

    #[test]
    fn authenticated_format_rejects_changed_key_record_and_bytes() -> Result<()> {
        let record = SecretRecord::Qobuz;
        let wire = encode(MASTER, record, Bytes::new(PAYLOAD.to_vec()))?;
        assert_eq!(&**decode(MASTER, record, &wire)?, PAYLOAD);
        assert!(!wire.windows(PAYLOAD.len()).any(|window| window == PAYLOAD));
        assert_ne!(wire, encode(MASTER, record, Bytes::new(PAYLOAD.to_vec()))?);
        for index in [
            0,
            VERSION.len(),
            VERSION.len() + aead::NONCE_LEN,
            wire.len() - 1,
        ] {
            let mut changed = wire.clone();
            *changed.get_mut(index).ok_or(StorageError::Integrity)? ^= 0x80;
            assert_eq!(
                decode(MASTER, record, &changed).err(),
                Some(StorageError::Integrity)
            );
        }
        assert_eq!(
            decode(b"different-key", record, &wire).err(),
            Some(StorageError::Integrity)
        );
        assert_eq!(
            decode(MASTER, SecretRecord::Disconnect, &wire).err(),
            Some(StorageError::Integrity)
        );
        assert_eq!(
            decode(MASTER, record, VERSION).err(),
            Some(StorageError::Integrity)
        );
        Ok(())
    }

    #[test]
    fn atomic_file_survives_reopen_and_cannot_be_replaced_with_changed_key()
    -> std::result::Result<(), Box<dyn std::error::Error>> {
        let directory = tempfile::tempdir()?;
        fs::set_permissions(directory.path(), fs::Permissions::from_mode(0o700))?;
        let path = directory.path().join("credentials-v1");
        let record = SecretRecord::Qobuz;
        assert!(read(&path, record, MASTER)?.is_none());
        write(&path, record, MASTER, Bytes::new(PAYLOAD.to_vec()))?;
        let file = path.join("qobuz.sealed");
        let original = fs::read(&file)?;
        assert_eq!(
            read(&path, record, MASTER)?.as_deref().map(Vec::as_slice),
            Some(PAYLOAD)
        );
        assert_eq!(fs::metadata(&file)?.permissions().mode() & 0o777, 0o600);
        assert_eq!(
            write(&path, record, b"different-key", Bytes::new(b"new".to_vec())),
            Err(StorageError::Integrity)
        );
        assert_eq!(
            remove(&path, record, b"different-key"),
            Err(StorageError::Integrity)
        );
        assert_eq!(fs::read(&file)?, original);
        let linked = path.join("linked");
        fs::hard_link(&file, &linked)?;
        assert_eq!(
            read(&path, record, MASTER).err(),
            Some(StorageError::Unreadable)
        );
        assert_eq!(remove(&path, record, MASTER), Err(StorageError::Unreadable));
        fs::remove_file(linked)?;
        remove(&path, record, MASTER)?;
        assert!(read(&path, record, MASTER)?.is_none());
        assert_eq!(fs::read_dir(&path)?.count(), 0);
        std::os::unix::fs::symlink(directory.path().join("unrelated"), &file)?;
        assert_eq!(
            read(&path, record, MASTER).err(),
            Some(StorageError::Unreadable)
        );
        Ok(())
    }
}
