//! SHARD/LINE accounts without a server (`design/systems/ACCOUNTS.md`, DIRECTION_LOG 39). Shared by the game
//! (`val_etf::social`) and the launcher's ACCOUNT page.
//!
//! - [`files`]: the game's config folder, its file names, and the lock the running game holds.
//! - [`keys`]: the account key (`identity.ron`, the player ID) and this PC's device id (`device.ron`).
//! - [`signin`]: sign-in records and the rule that the newest sign-in wins (`account.ron`).
//! - [`beacon`]: the newest sign-in record on the n0 pkarr relay, under a key only account holders can derive.
//! - [`forget`]: the signed "forget me" a deleted account sends to the players who know it.
//! - [`backup`]: the account in a password-encrypted file (Argon2id and XChaCha20-Poly1305).
//! - [`transfer`]: moving the account to another PC with a pairing code over an encrypted Iroh link.
//! - [`wipe`]: deleting every file of the account on this PC.
//! - [`catalog`]: what is stored, file by file, for the account page.
//! - [`friends`]: the bits of the friends protocol the launcher speaks (sending forget messages).

pub mod backup;
pub mod beacon;
pub mod catalog;
pub mod files;
pub mod forget;
pub mod friends;
pub mod hex;
pub mod keys;
pub mod names;
pub mod net;
pub mod signin;
pub mod transfer;
pub mod wipe;

pub use forget::Forget;
pub use keys::DeviceId;
pub use signin::{AccountState, Heard, SignIn, SignedOut};

/// Milliseconds since the Unix epoch (0 if the clock is before it).
pub fn now_ms() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_millis() as u64).unwrap_or(0)
}

/// `N` bytes from the operating system's random source.
pub fn random_bytes<const N: usize>() -> [u8; N] {
    let mut out = [0u8; N];
    getrandom::fill(&mut out).expect("the operating system's random source");
    out
}

/// The short ID shown next to names: `SLF-` and the first and last four characters of the friend code.
pub fn short_id(account: &[u8; 32]) -> String {
    let code = friend_code(account);
    let body = &code[4..];
    format!("SLF-{}…{}", &body[..4], &body[body.len() - 4..])
}

/// The friend code (`SLF-` and 54 Crockford base-32 characters: the key and a 10-bit check), exactly as the game
/// writes it (`val_etf::social::identity::friend_code`).
pub fn friend_code(account: &[u8; 32]) -> String {
    const ALPHABET: &[u8; 32] = b"0123456789ABCDEFGHJKMNPQRSTVWXYZ";
    let mut out = String::with_capacity(58);
    out.push_str("SLF-");
    let (mut acc, mut bits) = (0u32, 0);
    for b in account {
        acc = (acc << 8) | *b as u32;
        bits += 8;
        while bits >= 5 {
            bits -= 5;
            out.push(ALPHABET[((acc >> bits) & 31) as usize] as char);
        }
    }
    if bits > 0 {
        out.push(ALPHABET[((acc << (5 - bits)) & 31) as usize] as char);
    }
    let mut h: u32 = 0x811c_9dc5;
    for b in account {
        h ^= *b as u32;
        h = h.wrapping_mul(0x0100_0193);
    }
    let c = h & 0x3FF;
    out.push(ALPHABET[(c >> 5) as usize] as char);
    out.push(ALPHABET[(c & 31) as usize] as char);
    out
}

#[cfg(test)]
pub(crate) mod testutil {
    use std::path::{Path, PathBuf};

    /// A temporary folder, removed when dropped.
    pub struct TempDir(PathBuf);

    impl TempDir {
        pub fn new(tag: &str) -> TempDir {
            static N: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
            let n = N.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            let dir = std::env::temp_dir().join(format!("vetf_account_{tag}_{}_{n}", std::process::id()));
            let _ = std::fs::remove_dir_all(&dir);
            std::fs::create_dir_all(&dir).unwrap();
            TempDir(dir)
        }

        pub fn path(&self) -> &Path {
            &self.0
        }
    }

    impl Drop for TempDir {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn friend_codes_and_short_ids_match_the_game() {
        let key = iroh::SecretKey::from_bytes(&[9; 32]).public();
        let code = friend_code(key.as_bytes());
        assert!(code.starts_with("SLF-") && code.len() == 58, "{code}");
        let short = short_id(key.as_bytes());
        assert_eq!(short.chars().count(), 13);
        assert!(short.starts_with(&code[..8]) && short.ends_with(&code[code.len() - 4..]));
        assert_ne!(random_bytes::<16>(), random_bytes::<16>());
    }
}
