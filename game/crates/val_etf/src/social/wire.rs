//! The friends protocol on the presence endpoint's own ALPN ([`ALPN`]): one request and one answer per QUIC
//! stream, as small JSON objects (at most [`MAX_MESSAGE`] bytes). Iroh proves who is on the other end (the
//! connection's remote id is their profile key), so every answer is decided by [`answer`] from who asks:
//!
//! - **Friends** get presence ([`Request::Presence`]: name and what they are doing), invites, and the way into
//!   our current game ([`Request::Join`]).
//! - **Strangers** only get to send a friend request (and are told nothing else: [`Response::NotFriends`]).
//! - **Blocked** players get [`Response::NotFriends`] for everything; their friend requests are dropped while
//!   looking delivered.
//! - **Anyone** may send [`Request::Forget`] (it only removes what we hold about the sender) and gets `ok`.
//!
//! Versions: the ALPN stays `shardline/friends/1`. Fields added later are optional and left out when empty (the
//! sign-in records on [`Request::Presence`] and [`Response::Status`], ACCOUNTS.md 4.3), so older builds see the
//! messages they know and ignore extra fields; a request kind an older build does not know gets `bad`, never a
//! crash.

use super::book::{Policy, clean_name};
use super::identity::PeerKey;
use serde::{Deserialize, Serialize};
use vetf_account::{Forget, SignIn};

pub const ALPN: &[u8] = b"shardline/friends/1";
pub const MAX_MESSAGE: usize = 4096;

/// A game we are in, as friends see it.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Eq)]
pub struct Room {
    /// "tdm", "ffa", "range".
    pub mode: String,
    /// The map id ("showhome").
    pub map: String,
    pub players: u32,
    pub max: u32,
    /// A friend can JOIN: a seat is free and we know a way in (the host's invite or address).
    pub joinable: bool,
}

/// What a player is doing.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Eq)]
#[serde(tag = "at", rename_all = "snake_case")]
pub enum Activity {
    Menu,
    Lobby { room: Room },
    Match { room: Room },
}

impl Activity {
    pub fn room(&self) -> Option<&Room> {
        match self {
            Activity::Menu => None,
            Activity::Lobby { room } | Activity::Match { room } => Some(room),
        }
    }
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Eq)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Request {
    /// How are you (friends only)? `sign_in`: the asker's own sign-in record; `yours`: the newest record the asker
    /// holds for the player it asks (newest sign-in wins, ACCOUNTS.md 4.3).
    Presence {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        sign_in: Option<SignIn>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        yours: Option<SignIn>,
    },
    /// Be my friend (anyone may ask): `name` is the asker's.
    Befriend { name: String },
    /// I accepted your request.
    Accept { name: String },
    /// I removed you (or took my request back).
    Unfriend,
    /// Come and play (friends only): the asker's game.
    Invite { name: String, room: Room },
    /// Let me into your game (friends only): `session_key` (hex) is the key my game will connect with, which a
    /// friends-only host lets in.
    Join { session_key: String },
    /// Forget me: the sender deleted its data (ACCOUNTS.md 6.1). Signed by the sender's account key.
    Forget { proof: Forget },
}

impl Request {
    /// A presence question without sign-in records (the presence endpoint adds them).
    pub fn presence() -> Request {
        Request::Presence { sign_in: None, yours: None }
    }
}

/// Why there is no way in.
#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum NoJoin {
    /// On the menu.
    NotInGame,
    /// The host's internet invite is still being prepared: ask again in a moment.
    NotReady,
    Full,
}

// Small JSON messages: the sign-in records on `Status` make it the biggest variant, which is fine.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Eq)]
#[serde(tag = "kind", rename_all = "snake_case")]
#[allow(clippy::large_enum_variant)]
pub enum Response {
    /// Our name and what we do; `sign_in`: this PC's sign-in record; `yours`: the newest record we hold for the
    /// asker's account (it may sign the asking PC out).
    Status {
        name: String,
        activity: Activity,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        sign_in: Option<SignIn>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        yours: Option<SignIn>,
    },
    /// Not a friend (or blocked): nothing more to say.
    NotFriends,
    /// The friend request is waiting for an answer.
    Pending,
    /// We are friends (they had asked us too, or already were): `name` is ours.
    Accepted {
        name: String,
    },
    Ok,
    /// The way into our game: a session invite (`SL1-…`) or an address, as JOIN GAME takes it.
    Join {
        address: String,
        friends_only: bool,
    },
    NoJoin {
        why: NoJoin,
    },
    /// The request did not parse.
    Bad,
}

impl Response {
    /// A presence answer without sign-in records (the presence endpoint adds them).
    pub fn status(name: String, activity: Activity) -> Response {
        Response::Status { name, activity, sign_in: None, yours: None }
    }
}

/// How a friend gets into our current game (kept up to date by the game; read by the endpoint).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum JoinOffer {
    #[default]
    NotInGame,
    NotReady,
    Full,
    /// Anyone with this invite or address gets in.
    Open {
        address: String,
    },
    /// Friends only: the friend's session key is let in first ([`Answer::admit`]).
    FriendsOnly {
        address: String,
    },
}

/// What the endpoint tells friends about us.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Me {
    pub name: String,
    pub activity: Activity,
    pub join: JoinOffer,
}

impl Default for Me {
    fn default() -> Self {
        Me { name: crate::config::UNNAMED.into(), activity: Activity::Menu, join: JoinOffer::NotInGame }
    }
}

/// What reaches the game when another player's request changed something.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Notice {
    /// A friend request (show the pop-up).
    Request {
        name: String,
    },
    /// They asked and we had asked them too, or a friend asked again: friends now.
    Mutual {
        name: String,
    },
    /// They accepted our request.
    Accepted {
        name: String,
    },
    /// They removed us, or took their request back.
    Unfriended,
    Invited {
        name: String,
        room: Room,
    },
    /// A friend asked how we are: they are online (worth asking them back soon if we thought them offline).
    Seen,
    /// They deleted their data and asked us to forget them (the signature checked).
    Forget,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Answer {
    pub response: Response,
    pub notice: Option<Notice>,
    /// A session key to let into our friends-only game before the friend gets the invite.
    pub admit: Option<PeerKey>,
}

impl Answer {
    fn just(response: Response) -> Answer {
        Answer { response, notice: None, admit: None }
    }

    fn with(response: Response, notice: Notice) -> Answer {
        Answer { response, notice: Some(notice), admit: None }
    }
}

/// Our answer to `from`'s request (see the module docs for who gets what).
pub fn answer(policy: &Policy, me: &Me, from: PeerKey, req: &Request) -> Answer {
    // Forget comes first: blocked players and strangers may ask too (it only removes what we hold about them), and
    // everyone gets the same `ok`, so the answer tells nothing.
    if let Request::Forget { proof } = req {
        return match proof.verify_from(&from.0) {
            true => Answer::with(Response::Ok, Notice::Forget),
            false => Answer::just(Response::Ok),
        };
    }
    let friend = policy.friends.contains(&from);
    if policy.blocked.contains(&from) {
        // A blocked player's request looks delivered, and nothing else is answered.
        let r = if matches!(req, Request::Befriend { .. }) { Response::Pending } else { Response::NotFriends };
        return Answer::just(r);
    }
    match req {
        Request::Presence { .. } if friend => {
            Answer::with(Response::status(me.name.clone(), me.activity.clone()), Notice::Seen)
        }
        Request::Befriend { name } if friend || policy.outgoing.contains(&from) => {
            Answer::with(Response::Accepted { name: me.name.clone() }, Notice::Mutual { name: clean_name(name) })
        }
        Request::Befriend { name } => Answer::with(Response::Pending, Notice::Request { name: clean_name(name) }),
        Request::Accept { name } if policy.outgoing.contains(&from) => {
            Answer::with(Response::Ok, Notice::Accepted { name: clean_name(name) })
        }
        // Their ACCEPT came again (our answer to the first one was lost): nothing changes.
        Request::Accept { .. } if friend => Answer::just(Response::Ok),
        Request::Unfriend => Answer::with(Response::Ok, Notice::Unfriended),
        Request::Invite { name, room } if friend => {
            Answer::with(Response::Ok, Notice::Invited { name: clean_name(name), room: room.clone() })
        }
        Request::Join { session_key } if friend => {
            let Some(key) = PeerKey::from_hex(session_key) else { return Answer::just(Response::Bad) };
            match &me.join {
                JoinOffer::NotInGame => Answer::just(Response::NoJoin { why: NoJoin::NotInGame }),
                JoinOffer::NotReady => Answer::just(Response::NoJoin { why: NoJoin::NotReady }),
                JoinOffer::Full => Answer::just(Response::NoJoin { why: NoJoin::Full }),
                JoinOffer::Open { address } => {
                    Answer::just(Response::Join { address: address.clone(), friends_only: false })
                }
                JoinOffer::FriendsOnly { address } => Answer {
                    response: Response::Join { address: address.clone(), friends_only: true },
                    notice: None,
                    admit: Some(key),
                },
            }
        }
        // Presence, ACCEPT, invites and joins from strangers.
        _ => Answer::just(Response::NotFriends),
    }
}

pub fn encode<T: Serialize>(value: &T) -> Vec<u8> {
    serde_json::to_vec(value).unwrap_or_default()
}

pub fn decode<'a, T: Deserialize<'a>>(bytes: &'a [u8]) -> Option<T> {
    if bytes.len() > MAX_MESSAGE {
        return None;
    }
    serde_json::from_slice(bytes).ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn k(n: u8) -> PeerKey {
        PeerKey([n; 32])
    }

    fn room() -> Room {
        Room { mode: "tdm".into(), map: "showhome".into(), players: 3, max: 10, joinable: true }
    }

    fn me() -> Me {
        Me { name: "WREN".into(), activity: Activity::Lobby { room: room() }, join: JoinOffer::NotInGame }
    }

    fn policy() -> Policy {
        let mut p = Policy::default();
        p.friends.insert(k(1));
        p.blocked.insert(k(6));
        p.outgoing.insert(k(4));
        p
    }

    /// Presence (and everything else but a friend request) is for friends only.
    #[test]
    fn presence_only_answers_friends() {
        let (p, me) = (policy(), me());
        let a = answer(&p, &me, k(1), &Request::presence());
        assert_eq!(a.response, Response::status("WREN".into(), me.activity.clone()));
        assert_eq!(a.notice, Some(Notice::Seen));
        for stranger in [k(2), k(4), k(6)] {
            let a = answer(&p, &me, stranger, &Request::presence());
            assert_eq!(a.response, Response::NotFriends, "{stranger:?} learns nothing");
            assert_eq!(a.notice, None);
        }
        let invite = Request::Invite { name: "X".into(), room: room() };
        assert_eq!(answer(&p, &me, k(2), &invite).response, Response::NotFriends, "strangers cannot invite");
        assert_eq!(answer(&p, &me, k(2), &invite).notice, None);
        let join = Request::Join { session_key: k(9).hex() };
        assert_eq!(answer(&p, &me, k(2), &join).response, Response::NotFriends, "nor ask for the way in");
    }

    #[test]
    fn strangers_may_ask_to_be_friends_and_blocked_players_are_ignored() {
        let (p, me) = (policy(), me());
        let ask = Request::Befriend { name: "ASH\u{7}".into() };
        let a = answer(&p, &me, k(2), &ask);
        assert_eq!((a.response, a.notice), (Response::Pending, Some(Notice::Request { name: "ASH".into() })));
        // We had asked them: friends at once.
        let a = answer(&p, &me, k(4), &ask);
        assert_eq!(a.response, Response::Accepted { name: "WREN".into() });
        assert_eq!(a.notice, Some(Notice::Mutual { name: "ASH".into() }));
        // Blocked: it looks delivered, and the game never hears of it.
        let a = answer(&p, &me, k(6), &ask);
        assert_eq!((a.response, a.notice), (Response::Pending, None));
        assert_eq!(answer(&p, &me, k(6), &Request::Unfriend).notice, None);
    }

    #[test]
    fn accepts_count_only_for_our_requests() {
        let (p, me) = (policy(), me());
        let accept = Request::Accept { name: "LARK".into() };
        let a = answer(&p, &me, k(4), &accept);
        assert_eq!((a.response, a.notice), (Response::Ok, Some(Notice::Accepted { name: "LARK".into() })));
        assert_eq!(answer(&p, &me, k(2), &accept).response, Response::NotFriends, "we never asked them");
        assert_eq!(answer(&p, &me, k(1), &accept), Answer::just(Response::Ok), "a friend's repeat changes nothing");
    }

    #[test]
    fn friends_get_the_way_in_as_the_host_allows() {
        let p = policy();
        let mut me = me();
        let join = Request::Join { session_key: k(9).hex() };
        assert_eq!(answer(&p, &me, k(1), &join).response, Response::NoJoin { why: NoJoin::NotInGame });
        me.join = JoinOffer::NotReady;
        assert_eq!(answer(&p, &me, k(1), &join).response, Response::NoJoin { why: NoJoin::NotReady });
        me.join = JoinOffer::Full;
        assert_eq!(answer(&p, &me, k(1), &join).response, Response::NoJoin { why: NoJoin::Full });
        me.join = JoinOffer::Open { address: "SL1-AB".into() };
        let a = answer(&p, &me, k(1), &join);
        assert_eq!(a.response, Response::Join { address: "SL1-AB".into(), friends_only: false });
        assert_eq!(a.admit, None, "an open game needs no gate");
        me.join = JoinOffer::FriendsOnly { address: "SL1-CD".into() };
        let a = answer(&p, &me, k(1), &join);
        assert_eq!(a.response, Response::Join { address: "SL1-CD".into(), friends_only: true });
        assert_eq!(a.admit, Some(k(9)), "the friend's session key is let in first");
        let bad = Request::Join { session_key: "nope".into() };
        assert_eq!(answer(&p, &me, k(1), &bad).response, Response::Bad);
    }

    /// The wire format: every request and answer survives JSON, and the tags are stable words.
    #[test]
    fn messages_round_trip() {
        let requests = [
            Request::presence(),
            Request::Befriend { name: "ASH".into() },
            Request::Accept { name: "WREN".into() },
            Request::Unfriend,
            Request::Invite { name: "WREN".into(), room: room() },
            Request::Join { session_key: k(3).hex() },
        ];
        for r in &requests {
            assert_eq!(decode::<Request>(&encode(r)).as_ref(), Some(r));
        }
        let responses = [
            Response::status("WREN".into(), Activity::Menu),
            Response::status("WREN".into(), Activity::Match { room: room() }),
            Response::NotFriends,
            Response::Pending,
            Response::Accepted { name: "WREN".into() },
            Response::Ok,
            Response::Join { address: "SL1-AB".into(), friends_only: true },
            Response::NoJoin { why: NoJoin::NotReady },
            Response::Bad,
        ];
        for r in &responses {
            assert_eq!(decode::<Response>(&encode(r)).as_ref(), Some(r));
        }
        assert_eq!(String::from_utf8(encode(&Request::presence())).unwrap(), r#"{"kind":"presence"}"#);
        assert_eq!(decode::<Request>(br#"{"kind":"launch_missiles"}"#), None, "unknown requests do not parse");
        assert_eq!(decode::<Request>(&vec![b' '; MAX_MESSAGE + 1]), None, "too big");
        assert!(encode(&Request::Invite { name: "W".repeat(16), room: room() }).len() < MAX_MESSAGE);
    }

    fn signed(n: u8) -> (vetf_account::SignIn, PeerKey) {
        let key = iroh::SecretKey::from_bytes(&[n; 32]);
        (vetf_account::SignIn::new(&key, vetf_account::DeviceId([n; 16]), 7, 8), PeerKey::of(key.public()))
    }

    /// Builds from before accounts and after talk to each other: the old messages are exactly what an old build
    /// sent, an old build reads the new ones (extra fields ignored), and the new request kind gets `bad` there.
    #[test]
    fn old_and_new_builds_understand_each_other() {
        // The friends protocol as builds before accounts had it.
        #[derive(Deserialize, Serialize, Debug, PartialEq)]
        #[serde(tag = "kind", rename_all = "snake_case")]
        enum OldRequest {
            Presence,
            Befriend { name: String },
        }
        #[derive(Deserialize, Serialize, Debug, PartialEq)]
        #[serde(tag = "kind", rename_all = "snake_case")]
        enum OldResponse {
            Status { name: String, activity: Activity },
            Ok,
            Bad,
        }
        let (rec, _) = signed(3);
        // New to old: records ride along and are ignored.
        let new_presence = Request::Presence { sign_in: Some(rec), yours: Some(rec) };
        assert_eq!(serde_json::from_slice::<OldRequest>(&encode(&new_presence)).unwrap(), OldRequest::Presence);
        let new_status =
            Response::Status { name: "WREN".into(), activity: Activity::Menu, sign_in: Some(rec), yours: None };
        assert_eq!(
            serde_json::from_slice::<OldResponse>(&encode(&new_status)).unwrap(),
            OldResponse::Status { name: "WREN".into(), activity: Activity::Menu }
        );
        // An old build does not know `forget`: it does not parse there (the old game answers `bad`).
        let forget = Request::Forget { proof: vetf_account::Forget::new(&iroh::SecretKey::from_bytes(&[4; 32]), 1) };
        assert!(serde_json::from_slice::<OldRequest>(&encode(&forget)).is_err());
        assert_eq!(decode::<Request>(&encode(&forget)), Some(forget.clone()));
        // Old to new: an old build's messages read as the new ones without records.
        assert_eq!(decode::<Request>(&serde_json::to_vec(&OldRequest::Presence).unwrap()), Some(Request::presence()));
        let old_status =
            serde_json::to_vec(&OldResponse::Status { name: "ASH".into(), activity: Activity::Menu }).unwrap();
        assert_eq!(decode::<Response>(&old_status), Some(Response::status("ASH".into(), Activity::Menu)));
        assert_eq!(String::from_utf8(encode(&Request::presence())).unwrap(), r#"{"kind":"presence"}"#, "unchanged");
        assert!(
            encode(&Response::Status {
                name: "W".repeat(16),
                activity: Activity::Match { room: room() },
                sign_in: Some(rec),
                yours: Some(rec)
            })
            .len()
                < MAX_MESSAGE
        );
    }

    /// A forget is honoured only from the account that signed it; everyone gets the same `ok`.
    #[test]
    fn forget_only_counts_from_the_account_itself() {
        let (p, me) = (policy(), me());
        let key = iroh::SecretKey::from_bytes(&[6; 32]);
        let from = PeerKey::of(key.public());
        let proof = vetf_account::Forget::new(&key, 5);
        // Even a blocked player may ask to be forgotten.
        let mut p2 = p.clone();
        p2.blocked.insert(from);
        let a = answer(&p2, &me, from, &Request::Forget { proof });
        assert_eq!((a.response, a.notice), (Response::Ok, Some(Notice::Forget)));
        // Someone passing on another player's forget over their own link: ok, and nothing happens.
        let a = answer(&p, &me, k(1), &Request::Forget { proof });
        assert_eq!((a.response, a.notice), (Response::Ok, None));
    }
}
