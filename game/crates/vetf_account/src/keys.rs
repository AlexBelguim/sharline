//! The account key and the device id.
//!
//! - **Account key** (`identity.ron`, `(secret: "<64 hex>")`, the format the game has always written): whoever holds
//!   it is the account. Its public half is the player ID and friend code, so existing players keep their ID: the
//!   key they have *is* the account key (ACCOUNTS.md section 8).
//! - **Device id** (`device.ron`): 16 random bytes made on this PC's first start of a build with accounts. It names
//!   the PC in sign-in records ("PC-4F2A") and is never copied by a backup or a transfer.

use crate::files::{self, DEVICE, IDENTITY};
use anyhow::{Context, Result, bail};
use iroh::SecretKey;
use serde::{Deserialize, Serialize};
use std::path::Path;

#[derive(Serialize, Deserialize)]
struct IdentityFile {
    secret: String,
}

/// The account key saved in `dir`; None when there is no account on this PC yet. A file that does not parse is an
/// error (never silently replaced: it may be the only copy of the player's ID).
pub fn read_account_key(dir: &Path) -> Result<Option<SecretKey>> {
    let path = dir.join(IDENTITY);
    let text = match std::fs::read_to_string(&path) {
        Ok(t) => t,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(e).with_context(|| format!("reading {}", path.display())),
    };
    let file: IdentityFile = ron::from_str(&text).with_context(|| format!("{} does not parse", path.display()))?;
    match crate::hex::decode::<32>(&file.secret) {
        Some(bytes) => Ok(Some(SecretKey::from_bytes(&bytes))),
        None => bail!("{} does not hold a key", path.display()),
    }
}

/// Save the account key in `dir` (the game's `identity.ron` format).
pub fn write_account_key(dir: &Path, key: &SecretKey) -> Result<()> {
    files::write_ron(dir, IDENTITY, &IdentityFile { secret: crate::hex::encode(&key.to_bytes()) })
}

/// One PC's id: random, made once, never copied.
#[derive(Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub struct DeviceId(#[serde(with = "crate::hex::array")] pub [u8; 16]);

impl std::fmt::Debug for DeviceId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "DeviceId({})", self.label())
    }
}

impl DeviceId {
    pub fn random() -> DeviceId {
        DeviceId(crate::random_bytes())
    }

    /// The label players see: "PC-" and the first four hex digits ("PC-4F2A").
    pub fn label(&self) -> String {
        format!("PC-{:02X}{:02X}", self.0[0], self.0[1])
    }
}

#[derive(Serialize, Deserialize)]
struct DeviceFile {
    id: DeviceId,
}

/// This PC's device id from `dir`, or a new one saved there. If it can't be saved, the new id is used for this run.
pub fn load_or_create_device(dir: &Path) -> DeviceId {
    if let Some(file) = files::read_ron::<DeviceFile>(dir, DEVICE) {
        return file.id;
    }
    let id = DeviceId::random();
    let _ = files::write_ron(dir, DEVICE, &DeviceFile { id });
    id
}

/// The device id saved in `dir`, without making one.
pub fn read_device(dir: &Path) -> Option<DeviceId> {
    files::read_ron::<DeviceFile>(dir, DEVICE).map(|f| f.id)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testutil::TempDir;

    #[test]
    fn the_account_key_reads_the_games_identity_file() {
        let dir = TempDir::new("keys");
        assert!(read_account_key(dir.path()).unwrap().is_none(), "no account yet");
        // Written by the game before accounts existed (pretty RON with a trailing comma).
        let key = SecretKey::from_bytes(&[7; 32]);
        let old = format!("(\n    secret: \"{}\",\n)", crate::hex::encode(&key.to_bytes()));
        std::fs::write(dir.path().join(IDENTITY), old).unwrap();
        let read = read_account_key(dir.path()).unwrap().unwrap();
        assert_eq!(read.public(), key.public(), "existing players keep their ID");
        let other = SecretKey::from_bytes(&[8; 32]);
        write_account_key(dir.path(), &other).unwrap();
        assert_eq!(read_account_key(dir.path()).unwrap().unwrap().public(), other.public());
        std::fs::write(dir.path().join(IDENTITY), "garbage").unwrap();
        assert!(read_account_key(dir.path()).is_err(), "a broken file is an error, never a new account");
    }

    #[test]
    fn the_device_id_is_made_once() {
        let dir = TempDir::new("device");
        assert_eq!(read_device(dir.path()), None);
        let a = load_or_create_device(dir.path());
        assert_eq!(load_or_create_device(dir.path()), a);
        assert_eq!(read_device(dir.path()), Some(a));
        assert!(a.label().starts_with("PC-") && a.label().len() == 7);
        assert_ne!(DeviceId::random(), a);
    }
}
