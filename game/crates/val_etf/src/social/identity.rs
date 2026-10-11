//! The player's persistent identity: an Iroh secret key made on first launch and kept in `identity.ron` in the
//! config folder (`VETF_CONFIG_DIR` overrides it). Its public half is the player's ID ([`PeerKey`]); the
//! **friend code** is that ID in a copyable form: `SLF-` and 54 Crockford base-32 characters (the 32 key bytes
//! and a 10-bit check). It has to carry the whole key, since there is no server to look a shorter code up in;
//! screens show the short form ([`short_code`], "SLF-7Q3M…K2PD") and COPY puts the whole code on the clipboard.
//!
//! The display name stays in `profile.ron` ([`crate::user_config::PlayerProfile`]). Nothing here ever reads the
//! operating system's user name.

use bevy::prelude::*;
use serde::{Deserialize, Serialize};

/// A player's public ID (an Iroh endpoint id: an ed25519 public key).
#[derive(Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct PeerKey(pub [u8; 32]);

impl std::fmt::Debug for PeerKey {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "PeerKey({})", &self.hex()[..10])
    }
}

impl PeerKey {
    pub fn hex(&self) -> String {
        self.0.iter().map(|b| format!("{b:02x}")).collect()
    }

    pub fn from_hex(text: &str) -> Option<PeerKey> {
        let t = text.trim();
        if t.len() != 64 || !t.is_ascii() {
            return None;
        }
        let mut out = [0u8; 32];
        for (i, b) in out.iter_mut().enumerate() {
            *b = u8::from_str_radix(&t[i * 2..i * 2 + 2], 16).ok()?;
        }
        Some(PeerKey(out))
    }

    /// The Iroh endpoint to dial (None if the bytes are no valid public key).
    pub fn endpoint(&self) -> Option<iroh::EndpointId> {
        iroh::EndpointId::from_bytes(&self.0).ok()
    }

    pub fn of(id: iroh::EndpointId) -> PeerKey {
        PeerKey(*id.as_bytes())
    }

    /// This ID's friend code.
    pub fn code(&self) -> String {
        friend_code(self)
    }
}

impl Serialize for PeerKey {
    fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        s.serialize_str(&self.hex())
    }
}

impl<'de> Deserialize<'de> for PeerKey {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let text = String::deserialize(d)?;
        PeerKey::from_hex(&text).ok_or_else(|| serde::de::Error::custom("a peer key is 64 hex digits"))
    }
}

// ---------------------------------------------------------------------------------------------- friend codes

pub const CODE_PREFIX: &str = "SLF-";
/// Crockford's base 32: no I, L, O or U, so the code survives being read out or retyped.
const ALPHABET: &[u8; 32] = b"0123456789ABCDEFGHJKMNPQRSTVWXYZ";
const KEY_CHARS: usize = 52;
const CHECK_CHARS: usize = 2;

/// A 10-bit check over the key (FNV-1a): a mistyped or cut-off code is refused instead of dialling a stranger.
fn check(bytes: &[u8; 32]) -> u32 {
    let mut h: u32 = 0x811c_9dc5;
    for b in bytes {
        h ^= *b as u32;
        h = h.wrapping_mul(0x0100_0193);
    }
    h & 0x3FF
}

/// `SLF-` and 54 base-32 characters: the key (52) and the check (2).
pub fn friend_code(key: &PeerKey) -> String {
    let mut out = String::with_capacity(CODE_PREFIX.len() + KEY_CHARS + CHECK_CHARS);
    out.push_str(CODE_PREFIX);
    let mut acc: u32 = 0;
    let mut bits = 0;
    for b in key.0 {
        acc = (acc << 8) | b as u32;
        bits += 8;
        while bits >= 5 {
            bits -= 5;
            out.push(ALPHABET[((acc >> bits) & 31) as usize] as char);
        }
    }
    if bits > 0 {
        out.push(ALPHABET[((acc << (5 - bits)) & 31) as usize] as char);
    }
    let c = check(&key.0);
    out.push(ALPHABET[(c >> 5) as usize] as char);
    out.push(ALPHABET[(c & 31) as usize] as char);
    out
}

fn digit(c: char) -> Option<u32> {
    let c = match c.to_ascii_uppercase() {
        // Crockford's look-alikes.
        'O' => '0',
        'I' | 'L' => '1',
        c => c,
    };
    ALPHABET.iter().position(|a| *a as char == c).map(|p| p as u32)
}

/// Read a friend code as typed or pasted: any case, with or without `SLF-`, spaces and dashes ignored. None if it
/// is cut off, mistyped (the check fails) or not a valid key.
pub fn parse_friend_code(text: &str) -> Option<PeerKey> {
    let t = text.trim();
    let t = match t.get(..CODE_PREFIX.len()) {
        Some(p) if p.eq_ignore_ascii_case(CODE_PREFIX) => &t[CODE_PREFIX.len()..],
        _ => t,
    };
    let digits: Vec<u32> =
        t.chars().filter(|c| !matches!(c, '-' | ' ' | '_' | '.')).map(digit).collect::<Option<_>>()?;
    if digits.len() != KEY_CHARS + CHECK_CHARS {
        return None;
    }
    let mut key = [0u8; 32];
    let mut acc: u32 = 0;
    let mut bits = 0;
    let mut n = 0;
    for d in &digits[..KEY_CHARS] {
        acc = (acc << 5) | d;
        bits += 5;
        if bits >= 8 {
            bits -= 8;
            key[n] = (acc >> bits) as u8;
            n += 1;
        }
        acc &= (1 << bits) - 1;
    }
    // 52 digits are 260 bits: the 4 left over must be zero.
    if n != 32 || acc != 0 {
        return None;
    }
    let c = digits[KEY_CHARS] << 5 | digits[KEY_CHARS + 1];
    if c != check(&key) {
        return None;
    }
    let key = PeerKey(key);
    key.endpoint().map(|_| key)
}

/// The display form: "SLF-" and the first and last four characters, "SLF-7Q3M…K2PD". Anything that is not a
/// friend code is returned as it is.
pub fn short_code(text: &str) -> String {
    match parse_friend_code(text) {
        Some(key) => {
            let code = friend_code(&key);
            let body = &code[CODE_PREFIX.len()..];
            format!("{CODE_PREFIX}{}…{}", &body[..4], &body[body.len() - 4..])
        }
        None => text.trim().to_string(),
    }
}

// ---------------------------------------------------------------------------------------------- the identity file

/// `identity.ron`: the secret key as hex. Never leaves this machine.
#[derive(Serialize, Deserialize)]
struct IdentityFile {
    secret: String,
}

/// This player's identity (the presence endpoint runs with its key).
#[derive(Resource, Clone)]
pub struct Identity {
    secret: iroh::SecretKey,
}

impl std::fmt::Debug for Identity {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Identity({:?})", self.key())
    }
}

impl Identity {
    pub const FILE: &'static str = "identity.ron";

    pub fn from_secret(bytes: [u8; 32]) -> Identity {
        Identity { secret: iroh::SecretKey::from_bytes(&bytes) }
    }

    /// The saved identity, or a new one (saved at once), in the config folder.
    pub fn load_or_create() -> Identity {
        Self::load_or_create_in(&crate::user_config::config_dir())
    }

    /// The identity saved in `dir`, or a new one saved there. A file that does not parse is kept beside it as
    /// `identity.ron.broken` and a new identity is made (friends then see a new player).
    pub fn load_or_create_in(dir: &std::path::Path) -> Identity {
        let path = dir.join(Self::FILE);
        if let Ok(text) = std::fs::read_to_string(&path) {
            let parsed = ron::from_str::<IdentityFile>(&text).ok().and_then(|f| PeerKey::from_hex(&f.secret));
            match parsed {
                Some(secret) => return Identity::from_secret(secret.0),
                None => {
                    warn!(
                        "{} does not parse: keeping it as {}.broken, making a new identity",
                        path.display(),
                        Self::FILE
                    );
                    let _ = std::fs::rename(&path, dir.join(format!("{}.broken", Self::FILE)));
                }
            }
        }
        let id = Identity { secret: iroh::SecretKey::generate() };
        let file = IdentityFile { secret: PeerKey(id.secret.to_bytes()).hex() };
        match super::save_ron(dir, Self::FILE, &file) {
            Ok(()) => info!("made a new player identity ({})", short_code(&id.code())),
            Err(e) => warn!("cannot save the player identity ({e}); friends will see a new player next launch"),
        }
        id
    }

    pub fn secret(&self) -> iroh::SecretKey {
        self.secret.clone()
    }

    pub fn key(&self) -> PeerKey {
        PeerKey::of(self.secret.public())
    }

    pub fn code(&self) -> String {
        friend_code(&self.key())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn key(n: u8) -> PeerKey {
        PeerKey::of(iroh::SecretKey::from_bytes(&[n; 32]).public())
    }

    #[test]
    fn friend_codes_round_trip_and_survive_retyping() {
        for n in 0..40u8 {
            let k = key(n);
            let code = friend_code(&k);
            assert!(code.starts_with("SLF-"), "{code}");
            assert_eq!(code.len(), 4 + 54, "the prefix, 52 key characters and 2 check characters");
            assert!(code.len() < "SL1-".len() + 64, "shorter than a session invite");
            assert_eq!(parse_friend_code(&code), Some(k));
            assert_eq!(parse_friend_code(&code.to_lowercase()), Some(k), "any case");
            assert_eq!(parse_friend_code(&code[4..]), Some(k), "the prefix may be left off");
            let spaced: String = code[4..]
                .chars()
                .collect::<Vec<_>>()
                .chunks(6)
                .map(|c| c.iter().collect::<String>())
                .collect::<Vec<_>>()
                .join("-");
            assert_eq!(parse_friend_code(&format!("  slf-{spaced} ")), Some(k), "dashes and spaces are ignored");
            // Crockford's look-alikes read as the digits they look like.
            let lookalike = code.replace('0', "O").replace('1', "l");
            assert_eq!(parse_friend_code(&lookalike), Some(k));
        }
    }

    #[test]
    fn broken_friend_codes_are_refused() {
        let code = friend_code(&key(3));
        assert_eq!(parse_friend_code(&code[..code.len() - 1]), None, "cut off");
        assert_eq!(parse_friend_code(&format!("{code}X")), None, "too long");
        // A single wrong character fails the check.
        let mut wrong: Vec<char> = code.chars().collect();
        let i = 20;
        wrong[i] = if wrong[i] == 'A' { 'B' } else { 'A' };
        assert_eq!(parse_friend_code(&wrong.into_iter().collect::<String>()), None, "mistyped");
        assert_eq!(parse_friend_code("SL1-DEADBEEF"), None);
        assert_eq!(parse_friend_code(""), None);
        assert_eq!(parse_friend_code(&"U".repeat(54)), None, "U is not a Crockford digit");
        assert_eq!(parse_friend_code(&"é".repeat(54)), None);
    }

    #[test]
    fn short_codes_and_hex() {
        let k = key(9);
        let short = short_code(&k.code());
        assert!(short.starts_with("SLF-") && short.contains('…'), "{short}");
        assert_eq!(short.chars().count(), 4 + 4 + 1 + 4);
        assert_eq!(short_code("not a code"), "not a code");
        assert_eq!(PeerKey::from_hex(&k.hex()), Some(k));
        assert_eq!(PeerKey::from_hex("zz"), None);
        let text = ron::to_string(&k).unwrap();
        assert_eq!(ron::from_str::<PeerKey>(&text).unwrap(), k, "saved as hex");
        assert_eq!(k.endpoint().map(PeerKey::of), Some(k));
    }

    /// The identity is made once and kept: the same key (and so the same friend code) every launch.
    #[test]
    fn the_identity_persists() {
        let dir = std::env::temp_dir().join(format!("vetf_identity_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let first = Identity::load_or_create_in(&dir);
        assert!(dir.join(Identity::FILE).is_file(), "saved at once");
        let again = Identity::load_or_create_in(&dir);
        assert_eq!(first.key(), again.key(), "the same identity next launch");
        assert_eq!(first.code(), again.code());
        let text = std::fs::read_to_string(dir.join(Identity::FILE)).unwrap();
        assert!(!text.contains(&first.key().hex()), "the file holds the secret, not the public key");
        // A broken file is kept aside, never silently overwritten.
        std::fs::write(dir.join(Identity::FILE), "garbage").unwrap();
        let fresh = Identity::load_or_create_in(&dir);
        assert_ne!(fresh.key(), first.key());
        assert!(dir.join("identity.ron.broken").is_file());
        assert_eq!(Identity::load_or_create_in(&dir).key(), fresh.key());
        let _ = std::fs::remove_dir_all(&dir);
    }
}
