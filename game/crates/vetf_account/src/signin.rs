//! Newest sign-in wins (ACCOUNTS.md section 4).
//!
//! Each sign-in (the game starting, SIGN IN HERE, a finished transfer or import) makes a [`SignIn`] record signed by
//! the account key. Records of one account are ordered by `seq`, then `issued_ms`, then the device id, the same
//! rule on every PC and every friend's game, so all of them agree on the newest. `seq` is a hybrid logical clock
//! ([`next_seq`]): one above every record the PC knows, and at least the wall clock in milliseconds. A later
//! sign-in that knows the earlier one therefore always wins, whatever the clocks say.
//!
//! [`AccountState`] (`account.ron`) is this PC's view: its own record, the newest it has seen, and whether it was
//! signed out. [`AccountState::hear`] takes a record from anywhere (the beacon, a friend's game): a valid record of
//! this account from another device, newer than this PC's own, signs this PC out.

use crate::files::{self, ACCOUNT};
use crate::keys::DeviceId;
use anyhow::Result;
use iroh::{PublicKey, SecretKey, Signature};
use serde::{Deserialize, Serialize};
use std::path::Path;

const CONTEXT: &[u8] = b"shardline/sign-in/1";

/// "Device `device` signed in to `account`, order number `seq`", signed by the account key.
#[derive(Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct SignIn {
    #[serde(with = "crate::hex::array")]
    pub account: [u8; 32],
    pub device: DeviceId,
    pub seq: u64,
    pub issued_ms: u64,
    #[serde(with = "crate::hex::array")]
    pub sig: [u8; 64],
}

impl std::fmt::Debug for SignIn {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "SignIn({} seq {} at {})", self.device.label(), self.seq, self.issued_ms)
    }
}

/// The bytes a [`SignIn`] travels as in the beacon (the account is the beacon's own): device, seq, issued, signature.
pub const RECORD_BYTES: usize = 16 + 8 + 8 + 64;

impl SignIn {
    fn signable(account: &[u8; 32], device: &DeviceId, seq: u64, issued_ms: u64) -> Vec<u8> {
        let mut m = Vec::with_capacity(CONTEXT.len() + 32 + 16 + 16);
        m.extend_from_slice(CONTEXT);
        m.extend_from_slice(account);
        m.extend_from_slice(&device.0);
        m.extend_from_slice(&seq.to_be_bytes());
        m.extend_from_slice(&issued_ms.to_be_bytes());
        m
    }

    /// A record signed with the account key.
    pub fn new(key: &SecretKey, device: DeviceId, seq: u64, issued_ms: u64) -> SignIn {
        let account = *key.public().as_bytes();
        let sig = key.sign(&Self::signable(&account, &device, seq, issued_ms)).to_bytes();
        SignIn { account, device, seq, issued_ms, sig }
    }

    /// The signature checks against the record's own account key.
    pub fn verify(&self) -> bool {
        let Ok(key) = PublicKey::from_bytes(&self.account) else { return false };
        let msg = Self::signable(&self.account, &self.device, self.seq, self.issued_ms);
        key.verify(&msg, &Signature::from_bytes(&self.sig)).is_ok()
    }

    /// What decides the newest: `seq`, then `issued_ms`, then the device id.
    pub fn order(&self) -> (u64, u64, [u8; 16]) {
        (self.seq, self.issued_ms, self.device.0)
    }

    pub fn newer_than(&self, other: &SignIn) -> bool {
        self.order() > other.order()
    }

    pub fn to_bytes(&self) -> [u8; RECORD_BYTES] {
        let mut out = [0u8; RECORD_BYTES];
        out[..16].copy_from_slice(&self.device.0);
        out[16..24].copy_from_slice(&self.seq.to_be_bytes());
        out[24..32].copy_from_slice(&self.issued_ms.to_be_bytes());
        out[32..].copy_from_slice(&self.sig);
        out
    }

    /// The record of `account` from [`Self::to_bytes`] (not checked: call [`Self::verify`]).
    pub fn from_bytes(account: [u8; 32], b: &[u8]) -> Option<SignIn> {
        if b.len() != RECORD_BYTES {
            return None;
        }
        Some(SignIn {
            account,
            device: DeviceId(b[..16].try_into().ok()?),
            seq: u64::from_be_bytes(b[16..24].try_into().ok()?),
            issued_ms: u64::from_be_bytes(b[24..32].try_into().ok()?),
            sig: b[32..].try_into().ok()?,
        })
    }
}

/// The `seq` of a new sign-in: one above the newest known, and at least the wall clock (ms).
pub fn next_seq(known: Option<u64>, now_ms: u64) -> u64 {
    known.map_or(0, |k| k.saturating_add(1)).max(now_ms)
}

/// Why this PC is signed out.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum SignedOut {
    /// Another PC signed in after this one (its record, as heard).
    OtherDevice { device: DeviceId, issued_ms: u64, seen_ms: u64 },
    /// The account was moved to another PC with a pairing code.
    Moved { device: DeviceId, at_ms: u64 },
}

impl SignedOut {
    pub fn device(&self) -> DeviceId {
        match self {
            SignedOut::OtherDevice { device, .. } | SignedOut::Moved { device, .. } => *device,
        }
    }
}

/// What [`AccountState::hear`] made of a record.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Heard {
    /// Not this account's, or the signature fails: dropped.
    Ignored,
    /// Valid, but not newer than the newest known.
    Older,
    /// The newest known now (this PC's own device, or this PC is not signed in).
    Newer,
    /// Another PC signed in after this one: this PC is signed out now.
    SignedOut(SignedOut),
}

/// This PC's sign-in state (`account.ron`).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct AccountState {
    /// This PC's newest sign-in.
    pub mine: Option<SignIn>,
    /// The newest record of the account seen anywhere (may be this PC's own).
    pub newest: Option<SignIn>,
    /// Set when another PC took over, or the account moved away.
    pub signed_out: Option<SignedOut>,
}

impl AccountState {
    pub fn load(dir: &Path) -> AccountState {
        files::read_ron(dir, ACCOUNT).unwrap_or_default()
    }

    pub fn save(&self, dir: &Path) -> Result<()> {
        files::write_ron(dir, ACCOUNT, self)
    }

    /// The highest `seq` this PC knows of.
    pub fn known_seq(&self) -> Option<u64> {
        self.mine.iter().chain(&self.newest).map(|r| r.seq).max()
    }

    /// Signed in here and not signed out since.
    pub fn active_here(&self) -> bool {
        self.mine.is_some() && self.signed_out.is_none()
    }

    /// Sign in on this PC: a record above everything known (`also_known`: a record just read from the beacon).
    pub fn sign_in(&mut self, key: &SecretKey, device: DeviceId, also_known: Option<&SignIn>, now_ms: u64) -> SignIn {
        if let Some(r) = also_known.filter(|r| r.account == *key.public().as_bytes() && r.verify())
            && self.newest.is_none_or(|n| r.newer_than(&n))
        {
            self.newest = Some(*r);
        }
        let rec = SignIn::new(key, device, next_seq(self.known_seq(), now_ms), now_ms);
        self.mine = Some(rec);
        self.newest = Some(rec);
        self.signed_out = None;
        rec
    }

    /// This PC signed in with `rec` (made elsewhere with [`Self::sign_in`], e.g. by the presence endpoint once it
    /// read the beacon).
    pub fn signed_in(&mut self, rec: SignIn) {
        self.mine = Some(rec);
        if self.newest.is_none_or(|n| rec.newer_than(&n)) {
            self.newest = Some(rec);
        }
        self.signed_out = None;
    }

    /// A record heard from anywhere, for the account `account` on device `device` (this PC).
    pub fn hear(&mut self, rec: &SignIn, account: &[u8; 32], device: DeviceId, now_ms: u64) -> Heard {
        if rec.account != *account || !rec.verify() {
            return Heard::Ignored;
        }
        let newer = self.newest.is_none_or(|n| rec.newer_than(&n));
        if newer {
            self.newest = Some(*rec);
        }
        if rec.device != device && self.signed_out.is_none() && self.mine.is_some_and(|m| rec.newer_than(&m)) {
            let out = SignedOut::OtherDevice { device: rec.device, issued_ms: rec.issued_ms, seen_ms: now_ms };
            self.signed_out = Some(out.clone());
            return Heard::SignedOut(out);
        }
        if newer { Heard::Newer } else { Heard::Older }
    }

    /// The account was moved to `device` with a pairing code.
    pub fn moved_to(&mut self, device: DeviceId, now_ms: u64) {
        self.signed_out = Some(SignedOut::Moved { device, at_ms: now_ms });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn key(n: u8) -> SecretKey {
        SecretKey::from_bytes(&[n; 32])
    }

    fn dev(n: u8) -> DeviceId {
        DeviceId([n; 16])
    }

    /// The takeover rule: PC 2 signs in after PC 1; PC 1 hears it and is signed out. Older, forged and foreign
    /// records change nothing, and a record of the same PC (a second copy of the game) never signs it out.
    #[test]
    fn a_newer_sign_in_from_another_pc_signs_this_one_out() {
        let k = key(1);
        let account = *k.public().as_bytes();
        let mut pc1 = AccountState::default();
        let r1 = pc1.sign_in(&k, dev(1), None, 10_000_000);
        assert!(pc1.active_here() && r1.verify());
        assert_eq!(r1.seq, 10_000_000, "a first sign-in takes the clock");

        // PC 2 knows PC 1's record (beacon or a friend) but its clock is an hour behind: it still wins.
        let mut pc2 = AccountState { newest: Some(r1), ..Default::default() };
        let r2 = pc2.sign_in(&k, dev(2), None, 10_000_000 - 3_600_000);
        assert_eq!(r2.seq, r1.seq + 1, "one above the newest known, whatever the clock says");
        assert!(r2.newer_than(&r1));

        // An older record from PC 2's past, or a forged one, does nothing.
        let stale = SignIn::new(&k, dev(2), r1.seq - 5, 1);
        assert_eq!(pc1.hear(&stale, &account, dev(1), 7), Heard::Older);
        let mut forged = r2;
        forged.seq += 100;
        assert_eq!(pc1.hear(&forged, &account, dev(1), 7), Heard::Ignored, "the signature no longer checks");
        let foreign = SignIn::new(&key(9), dev(2), u64::MAX, 1);
        assert_eq!(pc1.hear(&foreign, &account, dev(1), 7), Heard::Ignored, "another account's record");
        // A second copy of the game on this same PC signed in later: same device, no sign-out.
        let twin = SignIn::new(&k, dev(1), r1.seq + 10, 5);
        assert_eq!(pc1.hear(&twin, &account, dev(1), 7), Heard::Newer);
        assert!(pc1.active_here());

        // PC 2's real record: PC 1 is signed out, once.
        let mut pc1b = AccountState::default();
        pc1b.sign_in(&k, dev(1), None, 10_000_000);
        let out = pc1b.hear(&r2, &account, dev(1), 42);
        assert_eq!(
            out,
            Heard::SignedOut(SignedOut::OtherDevice { device: dev(2), issued_ms: r2.issued_ms, seen_ms: 42 })
        );
        assert!(!pc1b.active_here());
        assert_eq!(pc1b.newest, Some(r2));
        assert_eq!(pc1b.hear(&r2, &account, dev(1), 43), Heard::Older, "told once");

        // SIGN IN HERE on PC 1: newer than PC 2's, so PC 2 is signed out in turn.
        let r3 = pc1b.sign_in(&k, dev(1), None, 10_000_100);
        assert!(r3.newer_than(&r2) && pc1b.active_here());
        assert!(matches!(pc2.hear(&r3, &account, dev(2), 50), Heard::SignedOut(_)));
    }

    /// Clock skew without knowledge: a PC whose clock is ahead got a big `seq`; a later sign-in that knows it (the
    /// beacon) beats it by one, so a fast clock can never lock the other PCs out.
    #[test]
    fn the_hybrid_clock_never_locks_a_pc_out() {
        let k = key(2);
        let mut fast = AccountState::default();
        let far = fast.sign_in(&k, dev(1), None, 9_000_000_000_000);
        let mut slow = AccountState::default();
        let r = slow.sign_in(&k, dev(2), Some(&far), 1_000);
        assert_eq!(r.seq, far.seq + 1);
        assert!(r.newer_than(&far));
        // A record read from the beacon only counts when it is valid and this account's.
        let mut other = AccountState::default();
        let junk = SignIn::new(&key(3), dev(3), u64::MAX - 1, 1);
        let r = other.sign_in(&k, dev(2), Some(&junk), 1_000);
        assert_eq!(r.seq, 1_000);
        assert_eq!(next_seq(Some(u64::MAX), 5), u64::MAX, "no overflow");
    }

    /// Two sign-ins with the same seq (no knowledge, same millisecond): every node picks the same winner.
    #[test]
    fn ties_are_broken_the_same_way_everywhere() {
        let k = key(4);
        let a = SignIn::new(&k, dev(1), 500, 500);
        let b = SignIn::new(&k, dev(2), 500, 500);
        assert!(b.newer_than(&a) && !a.newer_than(&b));
        let c = SignIn::new(&k, dev(1), 500, 501);
        assert!(c.newer_than(&b), "then the issue time");
    }

    #[test]
    fn records_survive_files_and_the_beacon_encoding() {
        let k = key(5);
        let mut s = AccountState::default();
        let r = s.sign_in(&k, dev(7), None, 123_456);
        s.moved_to(dev(8), 999);
        let text = ron::ser::to_string_pretty(&s, ron::ser::PrettyConfig::default()).unwrap();
        assert_eq!(ron::from_str::<AccountState>(&text).unwrap(), s);
        let json = serde_json::to_string(&r).unwrap();
        assert_eq!(serde_json::from_str::<SignIn>(&json).unwrap(), r);
        let back = SignIn::from_bytes(r.account, &r.to_bytes()).unwrap();
        assert_eq!(back, r);
        assert!(back.verify());
        assert!(SignIn::from_bytes(r.account, &r.to_bytes()[1..]).is_none());
        assert_eq!(s.signed_out.as_ref().map(SignedOut::device), Some(dev(8)));
    }
}
