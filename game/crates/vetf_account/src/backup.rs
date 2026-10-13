//! The account in one file, encrypted with a password (ACCOUNTS.md section 5.2), and the [`Bundle`] a transfer
//! moves too.
//!
//! File format: `SHARDLINE-BACKUP\n`, one line of JSON ([`Header`]: the KDF, its parameters, salt and nonce), then
//! the bundle as JSON sealed with XChaCha20-Poly1305 under an Argon2id key from the password. Everything before the
//! ciphertext is the AEAD's associated data, so an edited header fails like a wrong password.

use crate::files::{self, MOVED};
use crate::keys::{self, DeviceId};
use crate::signin::{AccountState, SignIn};
use anyhow::{Context, Result, anyhow, bail};
use chacha20poly1305::aead::{Aead, KeyInit, Payload};
use chacha20poly1305::{XChaCha20Poly1305, XNonce};
use iroh::SecretKey;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::Path;

pub const BUNDLE_FORMAT: u32 = 1;
const MAGIC: &[u8] = b"SHARDLINE-BACKUP\n";
pub const EXTENSION: &str = "slbackup";
/// The shortest backup password the launcher takes.
pub const MIN_PASSWORD: usize = 8;

/// Everything that moves with the account.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Bundle {
    pub format: u32,
    #[serde(with = "crate::hex::array")]
    pub account_secret: [u8; 32],
    /// File name to contents: the files of [`MOVED`] this PC has.
    pub files: BTreeMap<String, String>,
    /// The newest sign-in record known when the bundle was made.
    pub newest: Option<SignIn>,
    pub created_ms: u64,
}

impl Bundle {
    /// The account in the config folder `dir`.
    pub fn collect(dir: &Path) -> Result<Bundle> {
        let key = keys::read_account_key(dir)?.ok_or_else(|| anyhow!("there is no account on this PC yet"))?;
        let mut files = BTreeMap::new();
        for name in MOVED {
            match std::fs::read_to_string(dir.join(name)) {
                Ok(text) => {
                    files.insert(name.to_string(), text);
                }
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
                Err(e) => return Err(e).with_context(|| format!("reading {name}")),
            }
        }
        let state = AccountState::load(dir);
        let newest = state.mine.iter().chain(&state.newest).copied().max_by_key(SignIn::order);
        Ok(Bundle { format: BUNDLE_FORMAT, account_secret: key.to_bytes(), files, newest, created_ms: crate::now_ms() })
    }

    pub fn account_key(&self) -> SecretKey {
        SecretKey::from_bytes(&self.account_secret)
    }

    pub fn account_id(&self) -> [u8; 32] {
        *self.account_key().public().as_bytes()
    }

    /// Write the account into the config folder `dir`, replacing the one there, and sign in on this PC (`device`):
    /// it becomes the active PC. Returns the new sign-in record (for the beacon).
    pub fn install(&self, dir: &Path, device: DeviceId, now_ms: u64) -> Result<SignIn> {
        if self.format > BUNDLE_FORMAT {
            bail!("this account was saved by a newer version; update first");
        }
        let key = self.account_key();
        keys::write_account_key(dir, &key)?;
        for name in MOVED {
            match self.files.get(*name) {
                Some(text) => files::write_atomic(&dir.join(name), text.as_bytes())?,
                // The account had no such file: the old account's copy must not stay behind.
                None => match std::fs::remove_file(dir.join(name)) {
                    Err(e) if e.kind() != std::io::ErrorKind::NotFound => {
                        return Err(e).with_context(|| format!("removing {name}"));
                    }
                    _ => {}
                },
            }
        }
        let mut state = AccountState::default();
        let rec = state.sign_in(&key, device, self.newest.as_ref(), now_ms);
        state.save(dir)?;
        Ok(rec)
    }
}

/// Argon2id's cost.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct KdfParams {
    pub m_kib: u32,
    pub t: u32,
    pub p: u32,
}

impl KdfParams {
    /// Backup files: 64 MiB, 3 passes (a guess costs about a third of a second).
    pub const BACKUP: KdfParams = KdfParams { m_kib: 64 * 1024, t: 3, p: 1 };
    /// Pairing codes: 19 MiB, 2 passes (OWASP's Argon2id minimum), quick on both PCs.
    pub const PAIRING: KdfParams = KdfParams { m_kib: 19 * 1024, t: 2, p: 1 };
    /// Tests only.
    pub const FAST: KdfParams = KdfParams { m_kib: 256, t: 1, p: 1 };

    fn sane(&self) -> bool {
        (8..=1024 * 1024).contains(&self.m_kib) && (1..=16).contains(&self.t) && (1..=8).contains(&self.p)
    }
}

/// A 32-byte key from `secret` and `salt` with Argon2id.
pub fn derive_key(secret: &[u8], salt: &[u8], params: KdfParams) -> Result<[u8; 32]> {
    use argon2::{Algorithm, Argon2, Params, Version};
    let p = Params::new(params.m_kib, params.t, params.p, Some(32)).map_err(|e| anyhow!("argon2: {e}"))?;
    let mut out = [0u8; 32];
    Argon2::new(Algorithm::Argon2id, Version::V0x13, p)
        .hash_password_into(secret, salt, &mut out)
        .map_err(|e| anyhow!("argon2: {e}"))?;
    Ok(out)
}

/// Seal `plain` with XChaCha20-Poly1305 (`aad` is checked, not hidden).
pub fn seal_with(key: &[u8; 32], nonce: &[u8; 24], plain: &[u8], aad: &[u8]) -> Result<Vec<u8>> {
    XChaCha20Poly1305::new(key.into())
        .encrypt(XNonce::from_slice(nonce), Payload { msg: plain, aad })
        .map_err(|_| anyhow!("encryption failed"))
}

/// Open what [`seal_with`] sealed (None: wrong key, or the bytes or `aad` changed).
pub fn open_with(key: &[u8; 32], nonce: &[u8; 24], sealed: &[u8], aad: &[u8]) -> Option<Vec<u8>> {
    XChaCha20Poly1305::new(key.into()).decrypt(XNonce::from_slice(nonce), Payload { msg: sealed, aad }).ok()
}

/// The header line of a backup file.
#[derive(Serialize, Deserialize)]
struct Header {
    format: String,
    v: u32,
    kdf: String,
    #[serde(flatten)]
    params: KdfParams,
    #[serde(with = "crate::hex::array")]
    salt: [u8; 16],
    #[serde(with = "crate::hex::array")]
    nonce: [u8; 24],
}

/// Why a backup did not open.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BackupError {
    NotABackup,
    /// The AEAD refused it: the password is wrong, or the file was changed.
    WrongPasswordOrDamaged,
    TooNew,
}

impl std::fmt::Display for BackupError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            BackupError::NotABackup => "This is not a SHARD/LINE backup file.",
            BackupError::WrongPasswordOrDamaged => "Wrong password, or the file is damaged.",
            BackupError::TooNew => "This backup was made by a newer version; update first.",
        })
    }
}

impl std::error::Error for BackupError {}

/// Is this password good enough for a backup?
pub fn check_password(password: &str) -> Result<(), String> {
    if password.chars().count() < MIN_PASSWORD {
        return Err(format!("Use at least {MIN_PASSWORD} characters."));
    }
    Ok(())
}

/// The bundle as a backup file's bytes.
pub fn seal(bundle: &Bundle, password: &str, params: KdfParams) -> Result<Vec<u8>> {
    check_password(password).map_err(|e| anyhow!(e))?;
    let header = Header {
        format: "shardline-backup".into(),
        v: 1,
        kdf: "argon2id".into(),
        params,
        salt: crate::random_bytes(),
        nonce: crate::random_bytes(),
    };
    let mut out = MAGIC.to_vec();
    out.extend_from_slice(serde_json::to_string(&header)?.as_bytes());
    out.push(b'\n');
    let key = derive_key(password.as_bytes(), &header.salt, params)?;
    let sealed = seal_with(&key, &header.nonce, &serde_json::to_vec(bundle)?, &out)?;
    out.extend_from_slice(&sealed);
    Ok(out)
}

/// The bundle in a backup file's bytes.
pub fn open(bytes: &[u8], password: &str) -> Result<Bundle, BackupError> {
    let rest = bytes.strip_prefix(MAGIC).ok_or(BackupError::NotABackup)?;
    let end = rest.iter().position(|b| *b == b'\n').ok_or(BackupError::NotABackup)?;
    let header: Header = serde_json::from_slice(&rest[..end]).map_err(|_| BackupError::NotABackup)?;
    if header.format != "shardline-backup" || header.kdf != "argon2id" {
        return Err(BackupError::NotABackup);
    }
    if header.v > 1 {
        return Err(BackupError::TooNew);
    }
    if !header.params.sane() {
        return Err(BackupError::WrongPasswordOrDamaged);
    }
    let aad = &bytes[..MAGIC.len() + end + 1];
    let key = derive_key(password.as_bytes(), &header.salt, header.params)
        .map_err(|_| BackupError::WrongPasswordOrDamaged)?;
    let plain = open_with(&key, &header.nonce, &rest[end + 1..], aad).ok_or(BackupError::WrongPasswordOrDamaged)?;
    let bundle: Bundle = serde_json::from_slice(&plain).map_err(|_| BackupError::WrongPasswordOrDamaged)?;
    if bundle.format > BUNDLE_FORMAT {
        return Err(BackupError::TooNew);
    }
    Ok(bundle)
}

/// `SHARDLINE-backup-SLF-7Q3M-2026-10-13.slbackup`.
pub fn file_name(account: &[u8; 32], now_ms: u64) -> String {
    let code = crate::friend_code(account);
    format!("SHARDLINE-backup-SLF-{}-{}.{EXTENSION}", &code[4..8], date(now_ms / 1000))
}

/// "YYYY-MM-DD" (UTC) for Unix seconds.
pub fn date(unix_s: u64) -> String {
    // Howard Hinnant's days-to-civil.
    let z = (unix_s / 86_400) as i64 + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = yoe + era * 400 + i64::from(m <= 2);
    format!("{y:04}-{m:02}-{d:02}")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::files::{FRIENDS, HISTORY, IDENTITY, PROFILE};
    use crate::testutil::TempDir;

    fn account_dir(dir: &Path, n: u8) -> SecretKey {
        let key = SecretKey::from_bytes(&[n; 32]);
        keys::write_account_key(dir, &key).unwrap();
        std::fs::write(dir.join(PROFILE), "(name: \"WREN\")").unwrap();
        std::fs::write(dir.join(FRIENDS), "(friends: [], online: true)").unwrap();
        std::fs::write(dir.join(HISTORY), "(records: [])").unwrap();
        key
    }

    /// Export on one PC, import on another: the same ID, the same files, and the new PC signs in above the old.
    /// A wrong password, an edited file and a stranger's file all fail and change nothing.
    #[test]
    fn a_backup_round_trips_and_a_wrong_password_fails() {
        let old = TempDir::new("backup_old");
        let key = account_dir(old.path(), 1);
        let mut state = AccountState::default();
        let r_old = state.sign_in(&key, DeviceId([1; 16]), None, 5_000);
        state.save(old.path()).unwrap();

        let bundle = Bundle::collect(old.path()).unwrap();
        assert_eq!(bundle.files.len(), 3, "the files this PC has");
        assert_eq!(bundle.newest, Some(r_old));
        let bytes = seal(&bundle, "correct horse", KdfParams::FAST).unwrap();
        assert!(bytes.starts_with(MAGIC));
        let text = String::from_utf8_lossy(&bytes);
        assert!(!text.contains("WREN") && !text.contains(&crate::hex::encode(&key.to_bytes())), "nothing in clear");

        assert_eq!(open(&bytes, "wrong horse"), Err(BackupError::WrongPasswordOrDamaged));
        let mut bent = bytes.clone();
        let last = bent.len() - 3;
        bent[last] ^= 1;
        assert_eq!(open(&bent, "correct horse"), Err(BackupError::WrongPasswordOrDamaged));
        let header_edit = String::from_utf8_lossy(&bytes).replacen("\"t\":1", "\"t\":2", 1).into_bytes();
        assert_eq!(open(&header_edit, "correct horse"), Err(BackupError::WrongPasswordOrDamaged), "header is AAD");
        assert_eq!(open(b"PK\x03\x04 a zip", "x"), Err(BackupError::NotABackup));
        assert_eq!(open(&bytes[..bytes.len() - 20], "correct horse"), Err(BackupError::WrongPasswordOrDamaged));
        assert!(seal(&bundle, "short", KdfParams::FAST).is_err(), "8 characters at least");

        let back = open(&bytes, "correct horse").unwrap();
        assert_eq!(back, bundle);

        // The new PC had someone else's account (with loadouts the backup does not have): replaced whole.
        let new = TempDir::new("backup_new");
        account_dir(new.path(), 2);
        std::fs::write(new.path().join(crate::files::LOADOUTS), "(other account)").unwrap();
        let rec = back.install(new.path(), DeviceId([2; 16]), 1_000).unwrap();
        assert_eq!(keys::read_account_key(new.path()).unwrap().unwrap().public(), key.public(), "the same ID");
        for (name, text) in &bundle.files {
            assert_eq!(&std::fs::read_to_string(new.path().join(name)).unwrap(), text);
        }
        assert!(!new.path().join(crate::files::LOADOUTS).exists(), "no leftovers from the other account");
        assert!(rec.newer_than(&r_old), "the new PC is the active one (its clock was behind, too)");
        let st = AccountState::load(new.path());
        assert!(st.active_here() && st.mine == Some(rec));
        assert!(new.path().join(IDENTITY).is_file());
    }

    #[test]
    fn real_parameters_and_names() {
        // The real backup cost runs once here, to be sure the parameters are accepted.
        let k = derive_key(b"password", b"0123456789abcdef", KdfParams::PAIRING).unwrap();
        assert_ne!(k, [0; 32]);
        assert!(KdfParams::BACKUP.sane() && KdfParams::PAIRING.sane());
        assert_eq!(date(0), "1970-01-01");
        assert_eq!(date(1_791_849_600), "2026-10-13");
        assert_eq!(date(951_782_400), "2000-02-29");
        let name = file_name(&[7; 32], 1_791_849_600_000);
        assert!(name.starts_with("SHARDLINE-backup-SLF-") && name.ends_with("-2026-10-13.slbackup"), "{name}");
        assert!(Bundle::collect(TempDir::new("none").path()).is_err(), "no account, nothing to back up");
    }
}
