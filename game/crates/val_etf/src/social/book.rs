//! The friends list (`friends.ron` in the config folder): friends, friend requests both ways, and blocked
//! players, with the request state machine. Pure data: the presence endpoint answers from its [`Policy`]
//! snapshot, and `social` turns network news into calls here.
//!
//! - **Asking:** [`FriendsBook::ask`] files an outgoing request (sent, and sent again while undelivered).
//!   If they had asked us first, it accepts theirs instead.
//! - **Being asked:** [`FriendsBook::asked_by`] files an incoming request (the pop-up), unless they are
//!   blocked (dropped without a word) or we had asked them too (then we are friends at once).
//! - **Answering:** [`FriendsBook::accept`] makes them a friend (`told: false` until our ACCEPT reaches them);
//!   [`FriendsBook::decline`] drops the request without telling them.
//! - **Their answer:** [`FriendsBook::accepted_by`] turns our outgoing request into a friend.
//! - **Remove** and **block** ([`FriendsBook::remove`], [`FriendsBook::block`]); [`FriendsBook::forget`] when
//!   they removed us.

use super::identity::PeerKey;
use bevy::prelude::*;
use serde::{Deserialize, Serialize};
use std::collections::HashSet;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Friend {
    pub key: PeerKey,
    /// Their name as they last told us (presence answers keep it fresh).
    pub name: String,
    /// Unix seconds.
    pub since: u64,
    /// They know we are friends (they asked and we accepted: our ACCEPT reached them). Until then their game
    /// is sent ACCEPT again instead of a presence question.
    #[serde(default = "yes")]
    pub told: bool,
}

fn yes() -> bool {
    true
}

/// A friend request (either way) or a blocked player.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Pending {
    pub key: PeerKey,
    pub name: String,
    /// Unix seconds.
    pub at: u64,
    /// Outgoing: their game has the request (it answered). Undelivered requests are sent again now and then.
    #[serde(default)]
    pub delivered: bool,
}

#[derive(Resource, Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct FriendsBook {
    pub friends: Vec<Friend>,
    /// Requests to us, newest last.
    pub incoming: Vec<Pending>,
    /// Our requests, newest last.
    pub outgoing: Vec<Pending>,
    pub blocked: Vec<Pending>,
    /// Profile > ONLINE: run the presence endpoint (friends see us, requests and invites reach us). Off: the game
    /// does not contact the friends network at all.
    pub online: bool,
}

impl Default for FriendsBook {
    fn default() -> Self {
        Self { friends: Vec::new(), incoming: Vec::new(), outgoing: Vec::new(), blocked: Vec::new(), online: true }
    }
}

/// What [`FriendsBook::ask`] did.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AskOutcome {
    /// Filed: their game is sent the request.
    Sent,
    /// Asked again: it was filed already.
    AlreadySent,
    /// They had asked us: accepted, we are friends.
    AcceptedTheirs,
    AlreadyFriends,
    Yourself,
    /// Unblock them first.
    Blocked,
    /// The friends list (or the outgoing list) is full.
    Full,
}

/// What [`FriendsBook::asked_by`] did.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AskedOutcome {
    /// A new request: show the pop-up.
    New,
    /// They asked again (their name is updated).
    Again,
    /// We had asked them too: friends now.
    Mutual,
    /// A friend asked (they lost us): still friends, they are told so.
    AlreadyFriends,
    /// Blocked: dropped, and they are not told.
    Ignored,
}

/// The sets the presence endpoint answers from (a snapshot, refreshed whenever the book changes).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Policy {
    pub friends: HashSet<PeerKey>,
    pub blocked: HashSet<PeerKey>,
    pub outgoing: HashSet<PeerKey>,
}

/// The name left where a player who asked to be forgotten was.
pub const FORGOTTEN: &str = "FORGOTTEN";

/// A name as another player's game sent it: printable, at most 16 characters (what a host keeps of a name).
pub fn clean_name(name: &str) -> String {
    let s: String = name.chars().filter(|c| !c.is_control()).take(16).collect();
    let s = s.trim().to_string();
    if s.is_empty() { "UNKNOWN".into() } else { s }
}

impl FriendsBook {
    pub const FILE: &'static str = "friends.ron";

    pub fn load_from(dir: &std::path::Path) -> FriendsBook {
        super::load_ron(dir, Self::FILE).unwrap_or_default()
    }

    pub fn save_to(&self, dir: &std::path::Path) -> Result<(), String> {
        super::save_ron(dir, Self::FILE, self)
    }

    pub fn policy(&self) -> Policy {
        Policy {
            friends: self.friends.iter().map(|f| f.key).collect(),
            blocked: self.blocked.iter().map(|b| b.key).collect(),
            outgoing: self.outgoing.iter().map(|o| o.key).collect(),
        }
    }

    pub fn friend(&self, key: PeerKey) -> Option<&Friend> {
        self.friends.iter().find(|f| f.key == key)
    }

    pub fn is_friend(&self, key: PeerKey) -> bool {
        self.friend(key).is_some()
    }

    pub fn is_blocked(&self, key: PeerKey) -> bool {
        self.blocked.iter().any(|b| b.key == key)
    }

    pub fn has_outgoing(&self, key: PeerKey) -> bool {
        self.outgoing.iter().any(|o| o.key == key)
    }

    /// The name we know `key` by (friend, request or blocked), if any.
    pub fn name_of(&self, key: PeerKey) -> Option<&str> {
        self.friend(key).map(|f| f.name.as_str()).or_else(|| {
            self.incoming
                .iter()
                .chain(&self.outgoing)
                .chain(&self.blocked)
                .find(|p| p.key == key)
                .map(|p| p.name.as_str())
        })
    }

    /// We ask `them` to be friends (a friend code, ADD FRIEND on a player). `me` is our own key.
    pub fn ask(
        &mut self,
        me: PeerKey,
        them: PeerKey,
        name: &str,
        now: u64,
        limits: &super::data::FriendLimits,
    ) -> AskOutcome {
        if them == me {
            return AskOutcome::Yourself;
        }
        if self.is_friend(them) {
            return AskOutcome::AlreadyFriends;
        }
        if self.is_blocked(them) {
            return AskOutcome::Blocked;
        }
        if self.friends.len() >= limits.max_friends {
            return AskOutcome::Full;
        }
        if let Some(i) = self.incoming.iter().position(|p| p.key == them) {
            let p = self.incoming.remove(i);
            // They asked first and their game has our answer coming (`told: false` until it lands).
            self.add_friend(them, &p.name, now, false);
            return AskOutcome::AcceptedTheirs;
        }
        if let Some(o) = self.outgoing.iter_mut().find(|o| o.key == them) {
            // Asked again by hand: send it again (it may have been declined; that is their call).
            o.delivered = false;
            return AskOutcome::AlreadySent;
        }
        if self.outgoing.len() >= limits.max_outgoing {
            return AskOutcome::Full;
        }
        self.outgoing.push(Pending { key: them, name: clean_name(name), at: now, delivered: false });
        AskOutcome::Sent
    }

    /// `them` asked us (their game's FRIEND REQUEST reached ours).
    pub fn asked_by(
        &mut self,
        them: PeerKey,
        name: &str,
        now: u64,
        limits: &super::data::FriendLimits,
    ) -> AskedOutcome {
        let name = clean_name(name);
        if self.is_blocked(them) {
            return AskedOutcome::Ignored;
        }
        if let Some(f) = self.friends.iter_mut().find(|f| f.key == them) {
            f.name = name;
            f.told = true;
            return AskedOutcome::AlreadyFriends;
        }
        if self.has_outgoing(them) {
            self.outgoing.retain(|o| o.key != them);
            self.add_friend(them, &name, now, true);
            return AskedOutcome::Mutual;
        }
        if let Some(p) = self.incoming.iter_mut().find(|p| p.key == them) {
            p.name = name;
            return AskedOutcome::Again;
        }
        self.incoming.push(Pending { key: them, name, at: now, delivered: true });
        // A flood of requests pushes the oldest out.
        while self.incoming.len() > limits.max_incoming.max(1) {
            self.incoming.remove(0);
        }
        AskedOutcome::New
    }

    /// ACCEPT on their request: friends (their game is sent our ACCEPT until it lands, [`Friend::told`]).
    pub fn accept(&mut self, them: PeerKey, now: u64) -> bool {
        let Some(i) = self.incoming.iter().position(|p| p.key == them) else { return false };
        let p = self.incoming.remove(i);
        self.add_friend(them, &p.name, now, false);
        true
    }

    /// DECLINE: the request goes; they are not told (they can ask again).
    pub fn decline(&mut self, them: PeerKey) -> bool {
        let before = self.incoming.len();
        self.incoming.retain(|p| p.key != them);
        before != self.incoming.len()
    }

    /// They accepted our request (their ACCEPT, or their answer to our request). Only a request we sent
    /// counts: a stranger cannot make themselves our friend.
    pub fn accepted_by(&mut self, them: PeerKey, name: &str, now: u64) -> bool {
        if !self.has_outgoing(them) {
            // Already friends: they told us again (their earlier ACCEPT was answered already).
            if let Some(f) = self.friends.iter_mut().find(|f| f.key == them) {
                f.name = clean_name(name);
            }
            return false;
        }
        self.outgoing.retain(|o| o.key != them);
        self.add_friend(them, name, now, true);
        true
    }

    /// Our request reached their game.
    pub fn delivered(&mut self, them: PeerKey) {
        if let Some(o) = self.outgoing.iter_mut().find(|o| o.key == them) {
            o.delivered = true;
        }
    }

    /// Our ACCEPT reached their game.
    pub fn told(&mut self, them: PeerKey) {
        if let Some(f) = self.friends.iter_mut().find(|f| f.key == them) {
            f.told = true;
        }
    }

    pub fn cancel(&mut self, them: PeerKey) -> bool {
        let before = self.outgoing.len();
        self.outgoing.retain(|o| o.key != them);
        before != self.outgoing.len()
    }

    /// REMOVE a friend (their game is told, if it can be reached).
    pub fn remove(&mut self, them: PeerKey) -> bool {
        let before = self.friends.len();
        self.friends.retain(|f| f.key != them);
        before != self.friends.len()
    }

    /// They removed us (or took their request back): gone from every list but the blocked one.
    pub fn forget(&mut self, them: PeerKey) -> bool {
        let before = self.friends.len() + self.incoming.len() + self.outgoing.len();
        self.friends.retain(|f| f.key != them);
        self.incoming.retain(|p| p.key != them);
        self.outgoing.retain(|p| p.key != them);
        before != self.friends.len() + self.incoming.len() + self.outgoing.len()
    }

    /// They deleted their data and asked to be forgotten (a signed forget, ACCOUNTS.md 6.1): off every list. A block
    /// stays, so it still works if the key ever comes back from a backup, but it loses the name.
    pub fn forgotten(&mut self, them: PeerKey) -> bool {
        let mut changed = self.forget(them);
        for b in self.blocked.iter_mut().filter(|b| b.key == them && b.name != FORGOTTEN) {
            b.name = FORGOTTEN.into();
            changed = true;
        }
        changed
    }

    /// BLOCK: off every list; their requests are dropped and they get no answers.
    pub fn block(&mut self, them: PeerKey, name: &str, now: u64) {
        let name = self.name_of(them).map(str::to_string).unwrap_or_else(|| clean_name(name));
        self.forget(them);
        if !self.is_blocked(them) {
            self.blocked.push(Pending { key: them, name, at: now, delivered: false });
        }
    }

    pub fn unblock(&mut self, them: PeerKey) -> bool {
        let before = self.blocked.len();
        self.blocked.retain(|b| b.key != them);
        before != self.blocked.len()
    }

    /// A friend's name as their game reports it.
    pub fn rename(&mut self, them: PeerKey, name: &str) -> bool {
        let name = clean_name(name);
        match self.friends.iter_mut().find(|f| f.key == them) {
            Some(f) if f.name != name => {
                f.name = name;
                true
            }
            _ => false,
        }
    }

    fn add_friend(&mut self, them: PeerKey, name: &str, now: u64, told: bool) {
        if !self.is_friend(them) {
            self.friends.push(Friend { key: them, name: clean_name(name), since: now, told });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::social::data::SocialData;

    fn k(n: u8) -> PeerKey {
        PeerKey([n; 32])
    }

    fn limits() -> super::super::data::FriendLimits {
        SocialData::embedded().friends
    }

    const ME: PeerKey = PeerKey([0; 32]);

    /// A signed forget: off the friends and request lists; a block stays (so it still works) without the name.
    #[test]
    fn a_forgotten_player_leaves_every_list_but_a_nameless_block() {
        let l = limits();
        let mut b = FriendsBook::default();
        b.asked_by(k(1), "ASH", 1, &l);
        b.accept(k(1), 2);
        b.asked_by(k(2), "LARK", 1, &l);
        b.ask(ME, k(3), "ZED", 1, &l);
        b.block(k(4), "TROLL", 1);
        for n in 1..=4 {
            assert!(b.forgotten(k(n)), "{n}");
        }
        assert!(b.friends.is_empty() && b.incoming.is_empty() && b.outgoing.is_empty());
        assert!(b.is_blocked(k(4)), "the block survives");
        assert_eq!(b.name_of(k(4)), Some(FORGOTTEN));
        assert!(!b.forgotten(k(4)), "nothing more to forget");
    }

    /// A asks B; B gets the pop-up and accepts: both are friends once B's ACCEPT reaches A.
    #[test]
    fn a_request_then_accept_makes_friends_on_both_sides() {
        let (mut a, mut b) = (FriendsBook::default(), FriendsBook::default());
        let l = limits();
        assert_eq!(a.ask(k(1), k(2), "", 10, &l), AskOutcome::Sent);
        assert!(a.policy().outgoing.contains(&k(2)));
        assert_eq!(b.asked_by(k(1), "ASH", 11, &l), AskedOutcome::New, "B's pop-up");
        a.delivered(k(2));
        assert!(a.outgoing[0].delivered, "B's game has it: not sent again");
        assert!(b.accept(k(1), 12));
        assert!(b.is_friend(k(1)) && b.incoming.is_empty());
        assert!(!b.friend(k(1)).unwrap().told, "until B's ACCEPT reaches A");
        assert!(a.accepted_by(k(2), "WREN", 13));
        assert!(a.is_friend(k(2)) && a.outgoing.is_empty());
        assert_eq!(a.friend(k(2)).unwrap().name, "WREN");
        b.told(k(1));
        assert!(b.friend(k(1)).unwrap().told);
        assert!(a.policy().friends.contains(&k(2)) && b.policy().friends.contains(&k(1)));
    }

    /// DECLINE drops the request without a word; the asker can ask again later (it is their request to make).
    #[test]
    fn decline_drops_the_request_quietly() {
        let mut b = FriendsBook::default();
        let l = limits();
        b.asked_by(k(1), "ASH", 1, &l);
        assert!(b.decline(k(1)));
        assert!(!b.is_friend(k(1)) && b.incoming.is_empty());
        assert!(!b.decline(k(1)), "nothing left to decline");
        assert!(!b.accept(k(1), 2), "nothing to accept after declining");
        assert_eq!(b.asked_by(k(1), "ASH", 3, &l), AskedOutcome::New, "asked again: a new pop-up");
    }

    /// A stranger cannot make themselves a friend: an ACCEPT counts only for a request we sent.
    #[test]
    fn an_accept_only_counts_for_our_own_request() {
        let mut a = FriendsBook::default();
        assert!(!a.accepted_by(k(9), "MALLORY", 1));
        assert!(!a.is_friend(k(9)));
    }

    /// Both ask each other at once: friends straight away, on both sides.
    #[test]
    fn crossed_requests_make_friends() {
        let (mut a, mut b) = (FriendsBook::default(), FriendsBook::default());
        let l = limits();
        a.ask(k(1), k(2), "", 1, &l);
        b.ask(k(2), k(1), "", 1, &l);
        assert_eq!(a.asked_by(k(2), "WREN", 2, &l), AskedOutcome::Mutual);
        assert_eq!(b.asked_by(k(1), "ASH", 2, &l), AskedOutcome::Mutual);
        assert!(a.is_friend(k(2)) && b.is_friend(k(1)));
        assert!(a.friend(k(2)).unwrap().told, "they asked: they know");
        // Asking someone who asked us accepts theirs.
        let mut c = FriendsBook::default();
        c.asked_by(k(5), "LARK", 1, &l);
        assert_eq!(c.ask(k(3), k(5), "", 2, &l), AskOutcome::AcceptedTheirs);
        assert!(c.is_friend(k(5)) && c.incoming.is_empty());
    }

    #[test]
    fn asking_checks_who_it_is() {
        let mut a = FriendsBook::default();
        let l = limits();
        assert_eq!(a.ask(ME, ME, "", 1, &l), AskOutcome::Yourself);
        a.ask(ME, k(2), "", 1, &l);
        a.delivered(k(2));
        assert_eq!(a.ask(ME, k(2), "", 2, &l), AskOutcome::AlreadySent);
        assert!(!a.outgoing[0].delivered, "asked again by hand: sent again");
        a.accepted_by(k(2), "WREN", 3);
        assert_eq!(a.ask(ME, k(2), "", 4, &l), AskOutcome::AlreadyFriends);
        a.block(k(4), "TROLL", 5);
        assert_eq!(a.ask(ME, k(4), "", 6, &l), AskOutcome::Blocked);
    }

    /// Blocked players' requests are dropped (they are not told), and blocking takes them off every list.
    #[test]
    fn blocking_drops_them_everywhere() {
        let mut a = FriendsBook::default();
        let l = limits();
        a.asked_by(k(7), "TROLL", 1, &l);
        a.block(k(7), "", 2);
        assert!(a.incoming.is_empty() && a.is_blocked(k(7)));
        assert_eq!(a.blocked[0].name, "TROLL", "the name we knew them by");
        assert_eq!(a.asked_by(k(7), "TROLL", 3, &l), AskedOutcome::Ignored);
        assert!(a.incoming.is_empty());
        a.ask(ME, k(8), "", 1, &l);
        a.accepted_by(k(8), "OLD FRIEND", 2);
        a.block(k(8), "", 3);
        assert!(!a.is_friend(k(8)) && a.policy().blocked.contains(&k(8)));
        assert!(a.unblock(k(8)) && !a.is_blocked(k(8)));
        assert!(!a.is_friend(k(8)), "unblocking does not make them a friend again");
    }

    #[test]
    fn removing_and_being_removed() {
        let mut a = FriendsBook::default();
        let l = limits();
        a.ask(ME, k(2), "", 1, &l);
        a.accepted_by(k(2), "WREN", 2);
        assert!(a.remove(k(2)) && !a.is_friend(k(2)));
        a.ask(ME, k(3), "", 1, &l);
        a.accepted_by(k(3), "LARK", 2);
        assert!(a.forget(k(3)), "they removed us");
        assert!(a.friends.is_empty());
        // A friend who lost their list asks again: still friends, nothing to answer.
        a.ask(ME, k(4), "", 1, &l);
        a.accepted_by(k(4), "ROOK", 2);
        assert_eq!(a.asked_by(k(4), "ROOK 2", 3, &l), AskedOutcome::AlreadyFriends);
        assert_eq!(a.friend(k(4)).unwrap().name, "ROOK 2");
    }

    #[test]
    fn floods_and_names_are_bounded() {
        let mut a = FriendsBook::default();
        let l = limits();
        for n in 1..=(l.max_incoming as u8 + 5) {
            a.asked_by(k(n), "X", n as u64, &l);
        }
        assert_eq!(a.incoming.len(), l.max_incoming, "the oldest requests go first");
        assert_eq!(a.incoming[0].key, k(6));
        assert_eq!(clean_name("a\u{7}very long name that goes on"), "avery long name");
        assert_eq!(clean_name("  "), "UNKNOWN");
        assert_eq!(clean_name(" lark "), "lark");
    }

    #[test]
    fn the_book_round_trips_and_old_files_load() {
        let mut a = FriendsBook::default();
        let l = limits();
        a.ask(ME, k(2), "", 1, &l);
        a.asked_by(k(3), "ASH", 2, &l);
        a.block(k(4), "TROLL", 3);
        let text = ron::ser::to_string_pretty(&a, Default::default()).unwrap();
        assert_eq!(ron::from_str::<FriendsBook>(&text).unwrap(), a);
        // A file without the newer fields: friends count as told, requests as undelivered, the player online.
        let old = format!(
            "(friends: [(key: \"{}\", name: \"WREN\", since: 5)], outgoing: [(key: \"{}\", name: \"\", at: 1)])",
            k(2).hex(),
            k(3).hex()
        );
        let old: FriendsBook = ron::from_str(&old).unwrap();
        assert!(old.online, "online unless the player turned it off");
        assert!(old.friends[0].told && !old.outgoing[0].delivered);
        let empty: FriendsBook = ron::from_str("()").unwrap();
        assert!(empty.online && empty.friends.is_empty());
        let dir = std::env::temp_dir().join(format!("vetf_book_{}", std::process::id()));
        a.save_to(&dir).unwrap();
        assert_eq!(FriendsBook::load_from(&dir), a);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
