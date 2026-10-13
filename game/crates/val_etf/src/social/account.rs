//! The account on this PC (`design/systems/ACCOUNTS.md`, DIRECTION_LOG 39): newest sign-in wins.
//!
//! - [`Account`] (a resource): this PC's sign-in state (`account.ron`), its device id (`device.ron`), and the lock the
//!   running game holds on the config folder (the launcher changes account files only while it is free).
//! - [`Gossip`] (kept by the presence endpoint): sign-in records on the friends protocol. A presence question
//!   carries the asker's record and the newest one it holds for the player asked; an answer carries the answering
//!   PC's record and the newest one held for the asker. A valid record of our own account from another PC, newer
//!   than ours, signs this PC out ([`Gossip::superseding`]).
//!
//! The presence endpoint also signs in (reading the beacon first, so the new record beats everything known) and
//! reads the beacon now and then (`service::beacon_loop`).

use super::identity::PeerKey;
use super::wire::{Request, Response};
use bevy::prelude::*;
use std::collections::HashMap;
use std::path::Path;
use vetf_account::files::GameLock;
use vetf_account::{AccountState, DeviceId, SignIn, SignedOut};

/// This PC's account state.
#[derive(Resource)]
pub struct Account {
    pub state: AccountState,
    pub device: DeviceId,
    /// Sign in when the presence endpoint next starts: the game just started, or SIGN IN HERE.
    pub fresh: bool,
    _lock: Option<GameLock>,
}

impl Account {
    /// The state in `dir` (the config folder); takes the game lock there.
    pub fn load(dir: &Path) -> Account {
        let lock = vetf_account::files::lock_game(dir);
        if lock.is_none() {
            info!("account: another copy of the game holds {} (same PC, same account)", dir.display());
        }
        Account {
            state: AccountState::load(dir),
            device: vetf_account::keys::load_or_create_device(dir),
            fresh: true,
            _lock: lock,
        }
    }

    /// Tests: no files, no lock.
    #[cfg(test)]
    pub fn for_tests(device: u8) -> Account {
        Account { state: AccountState::default(), device: DeviceId([device; 16]), fresh: true, _lock: None }
    }

    pub fn save(&self) {
        if let Err(e) = self.state.save(&crate::user_config::config_dir()) {
            warn!("cannot save the account state: {e:#}");
        }
    }

    pub fn signed_out(&self) -> Option<&SignedOut> {
        self.state.signed_out.as_ref()
    }
}

/// How the panels say where the account is signed in.
pub fn status_text(state: &AccountState, device: DeviceId) -> String {
    match (&state.mine, &state.signed_out) {
        (_, Some(SignedOut::OtherDevice { device: other, .. })) => format!(
            "Signed in on another PC ({}). This PC is offline for friends; SIGN IN HERE takes your account back.",
            other.label()
        ),
        (_, Some(SignedOut::Moved { device: other, .. })) => format!(
            "Your account was moved to {}. This PC is offline for friends; SIGN IN HERE takes it back.",
            other.label()
        ),
        (Some(_), None) => format!("Active on this PC ({}). Signing in on another PC moves you there.", device.label()),
        (None, None) => format!("This PC is {}. You sign in when you go online.", device.label()),
    }
}

/// Sign-in records on the friends protocol, kept by the presence endpoint.
#[derive(Debug, Default)]
pub struct Gossip {
    /// This PC's record (None while a sign-in is still in progress, and in runs without one).
    pub own: Option<SignIn>,
    /// The newest valid record per friend, and when we last heard it (ms by our own clock).
    known: HashMap<PeerKey, (SignIn, u64)>,
    /// The record that signed this PC out (it is reported once).
    superseded: Option<SignIn>,
}

impl Gossip {
    /// A friend's record is dropped this long after we last heard it (by our clock, never the record's).
    pub const KEEP_MS: u64 = 30 * 24 * 3600 * 1000;

    pub fn with_own(own: Option<SignIn>) -> Gossip {
        Gossip { own, ..Default::default() }
    }

    /// A newer sign-in from another PC came in (this endpoint is about to stop).
    pub fn is_superseded(&self) -> bool {
        self.superseded.is_some()
    }

    /// The record we hold for `who`.
    pub fn known(&self, who: PeerKey) -> Option<SignIn> {
        self.known.get(&who).map(|(r, _)| *r)
    }

    /// Fill in our presence question to `to`.
    pub fn outgoing(&self, to: PeerKey, req: &mut Request) {
        if let Request::Presence { sign_in, yours } = req {
            *sign_in = self.own;
            *yours = self.known(to);
        }
    }

    /// Fill in our presence answer to `from`.
    pub fn reply(&self, from: PeerKey, resp: &mut Response) {
        if let Response::Status { sign_in, yours, .. } = resp {
            *sign_in = self.own;
            *yours = self.known(from);
        }
    }

    /// A question from `from` (the connection proved the key): learn their record. Returns a record that signs
    /// this PC out, the first time one comes.
    pub fn on_request(&mut self, from: PeerKey, req: &Request, now_ms: u64) -> Option<SignIn> {
        let Request::Presence { sign_in, yours } = req else { return None };
        if let Some(r) = sign_in {
            self.learn(from, r, now_ms);
        }
        yours.as_ref().and_then(|r| self.superseding(r))
    }

    /// An answer from `from`: learn their record; maybe it signs this PC out.
    pub fn on_response(&mut self, from: PeerKey, resp: &Response, now_ms: u64) -> Option<SignIn> {
        let Response::Status { sign_in, yours, .. } = resp else { return None };
        if let Some(r) = sign_in {
            self.learn(from, r, now_ms);
        }
        yours.as_ref().and_then(|r| self.superseding(r))
    }

    fn learn(&mut self, from: PeerKey, r: &SignIn, now_ms: u64) {
        self.known.retain(|_, (_, at)| now_ms.saturating_sub(*at) < Self::KEEP_MS);
        if r.account != from.0 || !r.verify() {
            return;
        }
        match self.known.get_mut(&from) {
            Some((old, at)) if !r.newer_than(old) => {
                if r == old {
                    *at = now_ms;
                }
            }
            _ => {
                self.known.insert(from, (*r, now_ms));
            }
        }
    }

    /// `r` is our own account's, from another PC, valid and newer than ours: this PC is signed out (once).
    pub fn superseding(&mut self, r: &SignIn) -> Option<SignIn> {
        let own = self.own?;
        if self.superseded.is_some() || r.account != own.account || r.device == own.device {
            return None;
        }
        if !r.verify() || !r.newer_than(&own) {
            return None;
        }
        self.superseded = Some(*r);
        Some(*r)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::social::wire::Activity;
    use iroh::SecretKey;

    fn rec(key: u8, device: u8, seq: u64) -> SignIn {
        SignIn::new(&SecretKey::from_bytes(&[key; 32]), DeviceId([device; 16]), seq, seq)
    }

    fn who(key: u8) -> PeerKey {
        PeerKey::of(SecretKey::from_bytes(&[key; 32]).public())
    }

    /// A friend passes the newest record on: PC 2 (account 1) asked friend F with its record; PC 1 asks F later and
    /// F's answer carries PC 2's record, which signs PC 1 out. Records about someone else are never learned.
    #[test]
    fn friends_pass_the_newest_sign_in_on() {
        let (pc1, pc2) = (rec(1, 1, 100), rec(1, 2, 101));
        let mut friend = Gossip::with_own(Some(rec(9, 9, 5)));
        // PC 2 asks the friend; the friend learns PC 2's record.
        let mut q = Request::presence();
        Gossip::with_own(Some(pc2)).outgoing(who(9), &mut q);
        assert_eq!(friend.on_request(who(1), &q, 1_000), None);
        assert_eq!(friend.known(who(1)), Some(pc2));
        // A record about someone else, sent over account 1's link, is not learned.
        let mut fake = Request::presence();
        Gossip::with_own(Some(rec(3, 3, 999))).outgoing(who(9), &mut fake);
        friend.on_request(who(1), &fake, 1_000);
        assert_eq!(friend.known(who(1)), Some(pc2));
        // PC 1 (older) asks; the friend's answer names PC 2's record.
        let mut answer = Response::status("FRIEND".into(), Activity::Menu);
        friend.reply(who(1), &mut answer);
        let mut old = Gossip::with_own(Some(pc1));
        assert_eq!(old.on_response(who(9), &answer, 1_000), Some(pc2), "PC 1 is signed out");
        assert_eq!(old.on_response(who(9), &answer, 1_001), None, "reported once");
        // PC 2 gets the same answer: its own record, nothing happens.
        let mut new = Gossip::with_own(Some(pc2));
        assert_eq!(new.on_response(who(9), &answer, 1_000), None);
        // The friend learned the friend's record from the answer too (whose own record it carries).
        assert_eq!(new.known(who(9)), Some(rec(9, 9, 5)));
    }

    /// The same through a question: the friend asks PC 1 and names PC 2's record.
    #[test]
    fn a_question_can_sign_the_old_pc_out_too() {
        let (pc1, pc2) = (rec(1, 1, 100), rec(1, 2, 101));
        let mut friend = Gossip::default();
        let mut q = Request::presence();
        Gossip::with_own(Some(pc2)).outgoing(who(9), &mut q);
        friend.on_request(who(1), &q, 5);
        let mut to_old = Request::presence();
        friend.outgoing(who(1), &mut to_old);
        let mut old = Gossip::with_own(Some(pc1));
        assert_eq!(old.on_request(who(9), &to_old, 5), Some(pc2));
        // While a sign-in is still running (no own record yet), nothing signs this PC out.
        let mut signing_in = Gossip::default();
        assert_eq!(signing_in.on_request(who(9), &to_old, 5), None);
        // A forged record (bent sequence) never signs anyone out.
        let mut forged = pc2;
        forged.seq += 50;
        let mut old = Gossip::with_own(Some(pc1));
        assert_eq!(old.superseding(&forged), None);
        // Records are forgotten 30 days after they were last heard.
        friend.learn(who(4), &rec(4, 4, 1), 5 + Gossip::KEEP_MS + 1);
        assert_eq!(friend.known(who(1)), None);
        assert!(friend.known(who(4)).is_some());
    }

    #[test]
    fn the_status_line_names_the_other_pc() {
        let mut s = AccountState::default();
        let d = DeviceId([0x4F; 16]);
        assert!(status_text(&s, d).contains("PC-4F4F"));
        s.signed_in(rec(1, 0x4F, 5));
        assert!(status_text(&s, d).starts_with("Active on this PC"));
        s.hear(&rec(1, 0x91, 9), &who(1).0, d, 10);
        assert!(status_text(&s, d).contains("Signed in on another PC (PC-9191)"));
    }
}
