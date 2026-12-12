use std::{
    collections::HashMap,
    fs::{self, OpenOptions},
    io::{Read, Write},
    path::Path,
};

use ring::{
    digest,
    rand::{SecureRandom, SystemRandom},
};
use subtle::ConstantTimeEq;
use zeroize::Zeroizing;

use disconnect_server_module::{valid_group, valid_secret};

pub type Verifiers = HashMap<String, [u8; 32]>;
pub const MAX_GROUPS: usize = 1_000;

fn decode_hex(value: &str) -> Option<Zeroizing<[u8; 32]>> {
    if !valid_secret(value) {
        return None;
    }
    let mut key = Zeroizing::new([0; 32]);
    hex::decode_to_slice(value, key.as_mut()).ok()?;
    Some(key)
}

pub fn digest(secret: &str) -> Option<[u8; 32]> {
    let key = decode_hex(secret)?;
    digest::digest(&digest::SHA256, key.as_ref())
        .as_ref()
        .try_into()
        .ok()
}

pub fn authorized(verifiers: &Verifiers, group: &str, secret: &str) -> bool {
    let Some(actual) = digest(secret) else {
        return false;
    };
    let known = verifiers.get(group);
    let expected = known.unwrap_or(&[0; 32]);
    bool::from(expected.ct_eq(&actual)) && known.is_some()
}

pub fn load(path: &Path) -> Result<Verifiers, &'static str> {
    let mut verifiers = Verifiers::new();
    for entry in fs::read_dir(path).map_err(|_| "Cannot read the verifier directory.")? {
        let entry = entry.map_err(|_| "Cannot read a verifier file.")?;
        let name = entry.file_name();
        let name = name
            .to_str()
            .filter(|name| valid_group(name))
            .ok_or("Invalid group file name in the verifier directory.")?;
        if !entry.file_type().is_ok_and(|kind| kind.is_file()) || verifiers.len() >= MAX_GROUPS {
            return Err("Invalid verifier directory contents.");
        }
        let mut contents = String::new();
        fs::File::open(entry.path())
            .and_then(|file| file.take(67).read_to_string(&mut contents))
            .map_err(|_| "Cannot read a verifier file.")?;
        let value =
            decode_hex(&contents).ok_or("A verifier is not a SHA-256 digest in lowercase hex.")?;
        verifiers.insert(name.to_owned(), *value);
    }
    if verifiers.is_empty() {
        return Err("The verifier directory is empty.");
    }
    Ok(verifiers)
}

/// Use fresh output files. Rotation stages the replacements before restarting the server.
pub fn issue(group: &str, directory: &Path) -> Result<(), &'static str> {
    let device = if cfg!(windows) { "CONOUT$" } else { "/dev/tty" };
    let terminal = OpenOptions::new()
        .write(true)
        .open(device)
        .map_err(|_| "Run key issuance from an interactive terminal.")?;
    issue_to(group, directory, terminal)
}

fn issue_to(
    group: &str,
    directory: &Path,
    mut destination: impl Write,
) -> Result<(), &'static str> {
    if !valid_group(group) {
        return Err("Invalid Disconnect group name.");
    }
    let mut secret = Zeroizing::new([0; 32]);
    SystemRandom::new()
        .fill(secret.as_mut())
        .map_err(|_| "Secure randomness unavailable.")?;
    let secret = Zeroizing::new(hex::encode(secret.as_ref()));
    let verifier = digest(&secret).ok_or("Cannot derive the verifier.")?;
    let client = Zeroizing::new(format!("{group}.{secret}\n", secret = secret.as_str()));
    let verifier_file = directory.join(group);

    write_new(&verifier_file, hex::encode(verifier).as_bytes())?;
    if destination.write_all(client.as_bytes()).is_err() {
        let _ = fs::remove_file(verifier_file);
        return Err("Cannot display the access key.");
    }
    Ok(())
}

fn write_new(path: &Path, bytes: &[u8]) -> Result<(), &'static str> {
    let mut options = OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    let mut file = options
        .open(path)
        .map_err(|_| "Cannot create a new output file.")?;
    if file
        .write_all(bytes)
        .and_then(|()| file.sync_all())
        .is_err()
    {
        drop(file);
        let _ = fs::remove_file(path);
        return Err("Cannot write the output file.");
    }
    Ok(())
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    #[test]
    fn issuance_stores_only_a_verifier_and_allows_rotation() {
        let before = tempfile::tempdir().unwrap();
        let after = tempfile::tempdir().unwrap();
        let provision = |directory: &Path| {
            let mut display = Vec::new();
            issue_to("test-group", directory, &mut display).unwrap();
            let display = String::from_utf8(display).unwrap();
            let (group, key) = display.trim().split_once('.').unwrap();
            assert_eq!(group, "test-group");
            assert!(valid_secret(key));
            key.to_owned()
        };
        let old = provision(before.path());
        let new = provision(after.path());
        let old_verifiers = load(before.path()).unwrap();
        let new_verifiers = load(after.path()).unwrap();
        assert!(authorized(&old_verifiers, "test-group", &old));
        assert!(authorized(&new_verifiers, "test-group", &new));
        assert!(!authorized(&new_verifiers, "test-group", &old));

        let path = after.path().join("test-group");
        let contents = fs::read_to_string(&path).unwrap();
        assert_ne!(new, contents);
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            assert_eq!(path.metadata().unwrap().permissions().mode() & 0o777, 0o600);
        }

        let mut duplicate = Vec::new();
        assert!(issue_to("test-group", after.path(), &mut duplicate).is_err());
        assert_eq!(duplicate.len(), 0);
        assert_eq!(fs::read_to_string(path).unwrap(), contents);
    }
}
