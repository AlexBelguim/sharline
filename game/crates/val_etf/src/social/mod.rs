//! Friends, the player profile and match history (DIRECTION_LOG 22).
//!
//! - **Profile** ([`identity`]): a persistent identity (an Iroh key in `identity.ron`) and its friend code; the
//!   display name stays in `profile.ron`.
//! - **Friends** ([`book`]): friends, requests both ways and blocked players (`friends.ron`).
//! - **Presence** ([`service`], [`wire`], [`presence`]): an always-on Iroh endpoint with the profile key on its own
//!   ALPN. Friends' games ask each other how they are now and then ([`presence::PollSchedule`], with backoff);
//!   only friends get answers, strangers can only send a friend request. JOIN asks a friend's endpoint for the
//!   way into their game and takes the existing join path (`NetRequest::JoinFriend`); INVITE sends a pop-up.
//! - **Match history** ([`history`]): every player's game records each finished match (`history.ron`).
//! - **Account** ([`account`], `design/systems/ACCOUNTS.md`): newest sign-in wins. The presence endpoint signs in
//!   (its record beats every one it knows), passes records along with presence, and reads the account's beacon; a
//!   newer sign-in on another PC takes this PC offline for friends (COMMS > PROFILE shows it, with SIGN IN HERE). A
//!   player who deleted their data and asked to be forgotten is taken off every list and out of the history.
//! - **Screens** ([`ui`]): the COMMS screen (FRIENDS, HISTORY, PROFILE panels; F7 from anywhere), toasts for
//!   requests and invites over any screen, and FRIENDS buttons in the lobby and the ESC menu.
//!
//! Profile keys reach the other players of a match through the game's own protocol: each client tells the host
//! its key ([`vetf_net::ProfileHello`]) and the host puts it on the player ([`vetf_net::PlayerKey`]).
//!
//! Privacy: the name and key go only to players we deal with (friends, players we ask, players in our match).
//! The presence endpoint's key is published to the n0 discovery service so friends can dial it, like a session
//! invite's key; it carries no name. Profile > ONLINE off stops the endpoint altogether.

pub mod account;
pub mod book;
pub mod data;
pub mod history;
pub mod identity;
pub mod presence;
pub mod service;
mod ui;
pub mod wire;

use crate::config::Cli;
use crate::iroh_transport::Gate;
use crate::net::{NetRequest, Role, Session};
use account::Account;
use bevy::prelude::*;
use book::{AskOutcome, AskedOutcome, FriendsBook};
use data::SocialData;
use history::MatchHistory;
use identity::{Identity, PeerKey};
use lightyear::prelude::client::Client;
use lightyear::prelude::server::ClientOf;
use lightyear::prelude::{Connected, Controlled, MessageReceiver, MessageSender};
use presence::PollSchedule;
use service::{AccountLink, BeaconChoice, Event as SvcEvent, Net, Service};
use std::collections::HashMap;
use vetf_net::{MatchPhase, MatchState, PlayerId, PlayerInfo, PlayerKey, ProfileHello, ReliableChannel, Score};
use wire::{Activity, Me, NoJoin, Notice, Request, Response, Room};

pub use ui::FriendsNavRow;
pub(crate) use ui::spawn_panel;

pub struct SocialPlugin;

impl Plugin for SocialPlugin {
    fn build(&self, app: &mut App) {
        let data = SocialData::load();
        let dir = crate::user_config::config_dir();
        app.insert_resource(MatchHistory::load_from(&dir, data.history.max_records))
            .insert_resource(FriendsBook::load_from(&dir))
            .insert_resource(Identity::load_or_create())
            .insert_resource(Account::load(&dir))
            .insert_resource(data)
            .init_resource::<FriendsGate>()
            .init_resource::<Social>()
            .add_message::<SocialCmd>()
            .add_systems(
                Update,
                (run_service, drain_events, apply_cmds, publish, poll_friends, retry_join, expire, save_book).chain(),
            )
            .add_systems(Update, record_history)
            .add_systems(Update, receive_profile_hellos.run_if(crate::server::is_hosting))
            .add_observer(send_profile_hello);
        ui::plugin(app);
    }
}

// ---------------------------------------------------------------------------------------------- state

/// The friends-only gate of the game we host: `net` hands it to the session bridge, the presence endpoint adds
/// each friend's session key before telling them the way in.
#[derive(Resource, Clone, Default)]
pub struct FriendsGate(pub Gate);

impl FriendsGate {
    /// Emptied for a new session, and shared.
    pub fn fresh(&self) -> Gate {
        if let Ok(mut g) = self.0.lock() {
            g.clear();
        }
        self.0.clone()
    }
}

/// The presence endpoint's state, as the panels show it.
#[derive(Debug, Clone, Default, PartialEq)]
pub enum Link {
    /// Profile > ONLINE is off (or a scripted run).
    #[default]
    Off,
    Online,
    /// It could not start; tried again in a while.
    Failed(String),
    /// Another PC signed in after this one (its label): offline until SIGN IN HERE.
    Elsewhere(String),
}

/// What we last heard from a friend's game.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Live {
    /// Their name and what they are doing (None: offline or not heard from yet).
    pub status: Option<(String, Activity)>,
    /// Their game says we are not friends (they removed us, or never had us).
    pub not_mutual: bool,
}

/// An invite we got.
#[derive(Debug, Clone, PartialEq)]
pub struct InviteIn {
    pub from: PeerKey,
    pub name: String,
    pub room: Room,
    pub at: f64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ToastKind {
    /// A friend request: ACCEPT / DECLINE.
    Request,
    /// An invite: JOIN / DISMISS.
    Invite,
    /// News ("WREN accepted your friend request").
    News,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Toast {
    pub id: u64,
    pub kind: ToastKind,
    pub key: PeerKey,
    pub title: String,
    pub body: String,
    pub at: f64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum AskFor {
    Poll,
    Request,
    Accept,
    Unfriend,
    Invite,
    Join,
}

/// JOIN on a friend: their endpoint is asked for the way in (again while their invite is being prepared).
#[derive(Debug, Clone, PartialEq)]
struct JoinAttempt {
    to: PeerKey,
    /// The session key our game will connect with (a friends-only host lets it in).
    secret: [u8; 32],
    tag: u64,
    tries: u32,
    /// Waiting to ask again at this time.
    again_at: Option<f64>,
}

/// Friends at run time: the presence endpoint, what friends are doing, invites, toasts.
#[derive(Resource, Default)]
pub struct Social {
    service: Option<Service>,
    pub link: Link,
    pub live: HashMap<PeerKey, Live>,
    schedule: PollSchedule,
    pub invites: Vec<InviteIn>,
    pub toasts: Vec<Toast>,
    /// What just happened, for the Friends panel ("Friend request sent to WREN").
    pub note: Option<String>,
    join: Option<JoinAttempt>,
    asks: HashMap<u64, (PeerKey, AskFor)>,
    next_tag: u64,
    invited_at: HashMap<PeerKey, f64>,
    /// Bumped whenever anything the panels show changes (they rebuild on it).
    pub rev: u64,
    /// What the endpoint was last told about us (None: tell it everything, a fresh endpoint).
    published: Option<Me>,
    retry_at: f64,
}

impl Social {
    fn ask(&mut self, to: PeerKey, req: Request, why: AskFor) -> Option<u64> {
        let service = self.service.as_ref()?;
        self.next_tag += 1;
        let tag = self.next_tag;
        self.asks.insert(tag, (to, why));
        service.ask(to, req, tag);
        Some(tag)
    }

    fn toast(&mut self, kind: ToastKind, key: PeerKey, title: String, body: String, now: f64) {
        self.next_tag += 1;
        // One toast per player and kind: a newer one replaces it.
        self.toasts.retain(|t| !(t.key == key && t.kind == kind));
        self.toasts.push(Toast { id: self.next_tag, kind, key, title, body, at: now });
        self.rev += 1;
    }

    fn say(&mut self, note: impl Into<String>) {
        self.note = Some(note.into());
        self.rev += 1;
    }

    /// Friends who are online now.
    pub fn online_count(&self) -> usize {
        self.live.values().filter(|l| l.status.is_some()).count()
    }

    /// The JOIN in progress, on whom.
    pub fn joining(&self) -> Option<PeerKey> {
        self.join.as_ref().map(|j| j.to)
    }
}

/// What the panels and toasts ask for.
#[derive(Message, Debug, Clone, PartialEq)]
pub enum SocialCmd {
    /// ADD FRIEND with a typed or pasted friend code.
    AddCode(String),
    /// ADD on a player from a match (their key and name).
    Add {
        key: PeerKey,
        name: String,
    },
    Accept(PeerKey),
    Decline(PeerKey),
    Block {
        key: PeerKey,
        name: String,
    },
    Unblock(PeerKey),
    Remove(PeerKey),
    /// Take our request back.
    Cancel(PeerKey),
    Join(PeerKey),
    Invite(PeerKey),
    /// JOIN on an invite.
    JoinInvite(PeerKey),
    DismissInvite(PeerKey),
    DismissToast(u64),
    SetOnline(bool),
    /// The Friends panel opened: ask everyone who has not been asked for a while.
    PanelOpened,
    /// This PC was signed out by a newer sign-in elsewhere: take the account back.
    SignInHere,
}

fn unix_now() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or_default()
}

// ---------------------------------------------------------------------------------------------- files

/// Read `name` from `dir` (None if it is missing or does not parse; a broken file is reported).
pub(crate) fn load_ron<T: serde::de::DeserializeOwned>(dir: &std::path::Path, name: &str) -> Option<T> {
    let path = dir.join(name);
    let text = std::fs::read_to_string(&path).ok()?;
    match ron::from_str(&text) {
        Ok(v) => Some(v),
        Err(e) => {
            warn!("{}: {e}; starting from an empty one", path.display());
            None
        }
    }
}

/// Write `name` in `dir` (through a temporary file, so a crash never leaves half a file).
pub(crate) fn save_ron<T: serde::Serialize>(dir: &std::path::Path, name: &str, value: &T) -> Result<(), String> {
    std::fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    let text = ron::ser::to_string_pretty(value, ron::ser::PrettyConfig::default()).map_err(|e| e.to_string())?;
    let tmp = dir.join(format!("{name}.tmp"));
    std::fs::write(&tmp, text).map_err(|e| format!("{}: {e}", tmp.display()))?;
    std::fs::rename(&tmp, dir.join(name)).map_err(|e| format!("{}: {e}", dir.join(name).display()))
}

fn save_book(book: Res<FriendsBook>) {
    if book.is_changed()
        && !book.is_added()
        && let Err(e) = book.save_to(&crate::user_config::config_dir())
    {
        warn!("cannot save the friends list: {e}");
    }
}

// ---------------------------------------------------------------------------------------------- the endpoint

/// Run the presence endpoint while Profile > ONLINE is on (not in scripted runs, nor with `VETF_FRIENDS=0`);
/// after a failure, try again in a minute.
#[allow(clippy::too_many_arguments)]
fn run_service(
    book: Res<FriendsBook>,
    identity: Res<Identity>,
    account: Res<Account>,
    data: Res<SocialData>,
    cli: Option<Res<Cli>>,
    time: Res<Time<Real>>,
    mut social: ResMut<Social>,
) {
    let elsewhere = account.signed_out().map(|s| s.device().label());
    let allowed = book.online
        && elsewhere.is_none()
        && !cli.is_some_and(|c| c.automated())
        && std::env::var("VETF_FRIENDS").as_deref() != Ok("0");
    let now = time.elapsed_secs_f64();
    let off = elsewhere.map_or(Link::Off, Link::Elsewhere);
    match (allowed, social.service.is_some()) {
        (false, true) => {
            social.service = None;
            social.link = off;
            social.live.clear();
            social.join = None;
            social.rev += 1;
        }
        (false, false) if social.link != off && !matches!(social.link, Link::Failed(_)) => {
            social.link = off;
            social.rev += 1;
        }
        (true, false) if now >= social.retry_at => {
            let timeout = std::time::Duration::from_secs_f32(data.presence.request_timeout_s);
            let link = AccountLink {
                state: account.state.clone(),
                device: account.device,
                fresh: account.fresh,
                beacon: BeaconChoice::Pkarr,
                tuning: data.account,
            };
            match Service::start(identity.secret(), Net::Internet, timeout, Some(link)) {
                Ok(s) => {
                    info!("friends: presence endpoint starting");
                    social.service = Some(s);
                    social.published = None;
                }
                Err(e) => {
                    social.link = Link::Failed(e.to_string());
                    social.retry_at = now + 60.0;
                }
            }
            social.rev += 1;
        }
        _ => {}
    }
}

/// What the endpoint heard: answers to our requests, and other players' requests.
#[allow(clippy::too_many_arguments)]
fn drain_events(
    mut social: ResMut<Social>,
    mut book: ResMut<FriendsBook>,
    mut account: ResMut<Account>,
    mut history: ResMut<MatchHistory>,
    identity: Res<Identity>,
    data: Res<SocialData>,
    session: Res<Session>,
    mut requests: MessageWriter<NetRequest>,
    mut screens: ResMut<crate::screens::Screens>,
    time: Res<Time<Real>>,
) {
    let now = time.elapsed_secs_f64();
    let mut events = Vec::new();
    while let Some(e) = social.service.as_ref().and_then(Service::poll) {
        events.push(e);
    }
    for event in events {
        match event {
            SvcEvent::Ready { addr } => {
                let relay = addr.relay_urls().next().map_or("no relay yet".to_string(), |u| u.to_string());
                info!("friends: online ({relay})");
                social.link = Link::Online;
                social.rev += 1;
            }
            SvcEvent::Failed(e) => {
                warn!("friends: {e}");
                social.service = None;
                social.link = Link::Failed(e);
                social.retry_at = now + 60.0;
                social.rev += 1;
            }
            SvcEvent::Answer { from, tag, result } => {
                let Some((_, why)) = social.asks.remove(&tag) else { continue };
                let name = book.name_of(from).unwrap_or("Your friend").to_string();
                answered(
                    &mut social,
                    &mut book,
                    &data,
                    &session,
                    &mut requests,
                    &mut screens,
                    (from, &name),
                    why,
                    tag,
                    result,
                    now,
                );
            }
            SvcEvent::Notice { from, notice: Notice::Forget } => {
                info!("friends: {} asked to be forgotten", identity::short_code(&from.code()));
                book.forgotten(from);
                if history.forget(from)
                    && let Err(e) = history.save_to(&crate::user_config::config_dir())
                {
                    warn!("cannot save the match history: {e}");
                }
                social.live.remove(&from);
                social.invites.retain(|i| i.from != from);
                social.toasts.retain(|t| t.key != from);
                social.rev += 1;
            }
            SvcEvent::Notice { from, notice } => noticed(&mut social, &mut book, &data, from, notice, now),
            SvcEvent::SignedIn(rec) => {
                info!("account: signed in on this PC ({})", account.device.label());
                account.state.signed_in(rec);
                account.fresh = false;
                account.save();
                // Friends hear of the new sign-in at once (and pass it on to the old PC).
                let t = data.presence;
                social.schedule.poke_all(now, &t);
                social.rev += 1;
            }
            SvcEvent::SignedOut(rec) => signed_out(&mut social, &mut account, &identity, rec, now),
        }
    }
}

/// A newer sign-in on another PC (checked again against the saved state): offline for friends, and a toast.
fn signed_out(social: &mut Social, account: &mut Account, identity: &Identity, rec: vetf_account::SignIn, now: f64) {
    let device = account.device;
    let heard = account.state.hear(&rec, &identity.key().0, device, vetf_account::now_ms());
    let vetf_account::Heard::SignedOut(out) = heard else { return };
    let label = out.device().label();
    warn!("account: signed in on another PC ({label}); going offline for friends");
    account.save();
    social.service = None;
    social.link = Link::Elsewhere(label.clone());
    social.live.clear();
    social.join = None;
    social.toast(
        ToastKind::News,
        identity.key(),
        "Signed in on another PC".into(),
        format!("Your account is active on {label} now. This PC is offline for friends (COMMS > PROFILE)."),
        now,
    );
}

/// An answer to one of our requests.
#[allow(clippy::too_many_arguments)]
fn answered(
    social: &mut Social,
    book: &mut ResMut<FriendsBook>,
    data: &SocialData,
    session: &Session,
    requests: &mut MessageWriter<NetRequest>,
    screens: &mut crate::screens::Screens,
    (from, name): (PeerKey, &str),
    why: AskFor,
    tag: u64,
    result: Result<Response, String>,
    now: f64,
) {
    let t = &data.presence;
    let roll = presence::roll(from, now);
    social.rev += 1;
    match (why, result) {
        (AskFor::Poll, Ok(Response::Status { name, activity, .. })) => {
            // Only a real rename touches the list (and saves it).
            if book.friend(from).is_some_and(|f| f.name != self::book::clean_name(&name)) {
                book.rename(from, &name);
            }
            social.live.insert(from, Live { status: Some((name, activity)), not_mutual: false });
            social.schedule.answered(from, true, now, t, roll);
        }
        (AskFor::Poll, Ok(Response::NotFriends)) => {
            social.live.insert(from, Live { status: None, not_mutual: true });
            social.schedule.answered(from, false, now, t, roll);
        }
        (AskFor::Poll, _) => {
            let not_mutual = social.live.get(&from).is_some_and(|l| l.not_mutual);
            social.live.insert(from, Live { status: None, not_mutual });
            social.schedule.answered(from, false, now, t, roll);
        }
        (AskFor::Accept, Ok(Response::Ok)) => {
            book.told(from);
            social.schedule.answered(from, true, now, t, roll);
            // Next: their presence.
            social.schedule.poke(from, now);
        }
        (AskFor::Accept, Ok(Response::NotFriends)) => {
            social.live.insert(from, Live { status: None, not_mutual: true });
            social.schedule.answered(from, false, now, t, roll);
        }
        (AskFor::Accept, _) => social.schedule.answered(from, false, now, t, roll),
        (AskFor::Request, Ok(Response::Pending)) => {
            book.delivered(from);
            social.say(format!("Friend request delivered to {}.", short_name(name, from)));
        }
        (AskFor::Request, Ok(Response::Accepted { name })) => {
            if book.accepted_by(from, &name, unix_now()) {
                social.toast(
                    ToastKind::News,
                    from,
                    "New friend".into(),
                    format!("You and {name} are friends now."),
                    now,
                );
            }
            social.schedule.poke(from, now);
        }
        (AskFor::Request, _) => {
            social.schedule.answered(from, false, now, t, roll);
            // Said once, for a request just made (it is retried quietly).
            if book.outgoing.iter().any(|o| o.key == from && unix_now().saturating_sub(o.at) < 60) {
                social.say(format!(
                    "{} is not reachable now: the request is kept and sent when they are online.",
                    short_name(name, from)
                ));
            }
        }
        (AskFor::Unfriend, _) => {}
        (AskFor::Invite, Ok(Response::Ok)) => social.say(format!("Invite sent to {name}.")),
        (AskFor::Invite, Ok(Response::NotFriends)) => social.say(format!("{name} has not added you back.")),
        (AskFor::Invite, _) => social.say(format!("{name} is not reachable right now.")),
        (AskFor::Join, result) => {
            let Some(attempt) = social.join.clone().filter(|j| j.tag == tag) else { return };
            match result {
                Ok(Response::Join { address, .. }) => {
                    social.join = None;
                    if session.role == Role::Host {
                        social.say("Stop hosting first: you are hosting a game.");
                        return;
                    }
                    if session.role == Role::Client {
                        // Leave the game we are in (the host keeps playing), then join theirs.
                        requests.write(NetRequest::Leave { reason: None });
                    }
                    info!("friends: joining {name}");
                    requests.write(NetRequest::JoinFriend { address, key: attempt.secret });
                    screens.remove(crate::screens::Screen::Comms(crate::screens::CommsTab::Friends));
                    social.say(format!("Joining {name}…"));
                }
                Ok(Response::NoJoin { why: NoJoin::NotReady }) if attempt.tries < data.join.tries => {
                    social.join = Some(JoinAttempt { again_at: Some(now + data.join.retry_s as f64), ..attempt });
                    social.say(format!("Waiting for {name}'s game to open to the internet…"));
                }
                other => {
                    social.join = None;
                    social.say(match other {
                        Ok(Response::NoJoin { why: NoJoin::NotInGame }) => format!("{name} is not in a game."),
                        Ok(Response::NoJoin { why: NoJoin::Full }) => format!("{name}'s game is full."),
                        Ok(Response::NoJoin { why: NoJoin::NotReady }) => {
                            format!("{name}'s game is not ready yet; try again.")
                        }
                        Ok(Response::NotFriends) => format!("{name} has not added you back."),
                        Ok(_) => format!("{name}'s game answered something this build does not understand."),
                        Err(_) => format!("{name} is not reachable right now."),
                    });
                }
            }
        }
    }
}

fn short_name(name: &str, key: PeerKey) -> String {
    if name.is_empty() { identity::short_code(&key.code()) } else { name.to_string() }
}

/// Another player's request changed something.
fn noticed(
    social: &mut Social,
    book: &mut ResMut<FriendsBook>,
    data: &SocialData,
    from: PeerKey,
    notice: Notice,
    now: f64,
) {
    let unix = unix_now();
    social.rev += 1;
    match notice {
        Notice::Request { name } | Notice::Mutual { name } => match book.asked_by(from, &name, unix, &data.friends) {
            AskedOutcome::New => {
                social.toast(
                    ToastKind::Request,
                    from,
                    "Friend request".into(),
                    format!("{name} ({}) wants to be friends.", identity::short_code(&from.code())),
                    now,
                );
            }
            AskedOutcome::Mutual => {
                social.toast(
                    ToastKind::News,
                    from,
                    "New friend".into(),
                    format!("You and {name} are friends now."),
                    now,
                );
                social.schedule.poke(from, now);
            }
            AskedOutcome::Again | AskedOutcome::AlreadyFriends | AskedOutcome::Ignored => {}
        },
        Notice::Accepted { name } => {
            if book.accepted_by(from, &name, unix) {
                social.toast(
                    ToastKind::News,
                    from,
                    "New friend".into(),
                    format!("{name} accepted your friend request."),
                    now,
                );
                social.schedule.poke(from, now);
            }
        }
        Notice::Unfriended => {
            if book.name_of(from).is_some() && !book.is_blocked(from) {
                book.forget(from);
            }
            social.live.remove(&from);
            social.invites.retain(|i| i.from != from);
            social.toasts.retain(|t| t.key != from);
        }
        Notice::Invited { name, room } => {
            if !book.is_friend(from) {
                return;
            }
            let body = format!("{} · {}", presence::mode_title(&room.mode), crate::showhome_v3::map_title(&room.map));
            social.invites.retain(|i| i.from != from);
            social.invites.push(InviteIn { from, name: name.clone(), room, at: now });
            social.toast(ToastKind::Invite, from, format!("{name} invites you"), body, now);
        }
        Notice::Seen => {
            if !social.schedule.online(from) {
                social.schedule.poke(from, now);
            }
        }
        // Handled where the history is at hand (`drain_events`).
        Notice::Forget => {}
    }
}

/// The panels' and toasts' requests.
#[allow(clippy::too_many_arguments)]
fn apply_cmds(
    mut cmds: MessageReader<SocialCmd>,
    mut social: ResMut<Social>,
    mut book: ResMut<FriendsBook>,
    data: Res<SocialData>,
    identity: Res<Identity>,
    mut account: ResMut<Account>,
    session: Res<Session>,
    matches: Query<&MatchState>,
    humans: Query<&PlayerInfo>,
    time: Res<Time<Real>>,
) {
    let now = time.elapsed_secs_f64();
    let unix = unix_now();
    let me = identity.key();
    for cmd in cmds.read() {
        social.rev += 1;
        match cmd.clone() {
            SocialCmd::AddCode(text) => match identity::parse_friend_code(&text) {
                Some(key) => add(&mut social, &mut book, &data, me, key, "", unix, now),
                None if text.trim().is_empty() => social.say("Paste a friend code (SLF-…) first."),
                None => social.say("That is not a friend code: they start with SLF- (PROFILE shows yours)."),
            },
            SocialCmd::Add { key, name } => add(&mut social, &mut book, &data, me, key, &name, unix, now),
            SocialCmd::Accept(key) => {
                if book.accept(key, unix) {
                    let name = book.name_of(key).unwrap_or("them").to_string();
                    social.say(format!("You and {name} are friends now."));
                    social.toasts.retain(|t| !(t.key == key && t.kind == ToastKind::Request));
                    // `poll_friends` sends our ACCEPT (the friend is not told yet).
                    social.schedule.poke(key, now);
                }
            }
            SocialCmd::Decline(key) => {
                book.decline(key);
                social.toasts.retain(|t| !(t.key == key && t.kind == ToastKind::Request));
            }
            SocialCmd::Block { key, name } => {
                book.block(key, &name, unix);
                social.live.remove(&key);
                social.invites.retain(|i| i.from != key);
                social.toasts.retain(|t| t.key != key);
                social.say(format!(
                    "Blocked {}: they get no answers from your game.",
                    book.name_of(key).unwrap_or("them")
                ));
            }
            SocialCmd::Unblock(key) => {
                book.unblock(key);
            }
            SocialCmd::Remove(key) => {
                let name = book.name_of(key).unwrap_or("them").to_string();
                if book.remove(key) {
                    social.ask(key, Request::Unfriend, AskFor::Unfriend);
                    social.live.remove(&key);
                    social.invites.retain(|i| i.from != key);
                    social.say(format!("Removed {name}."));
                }
            }
            SocialCmd::Cancel(key) => {
                if book.cancel(key) {
                    social.ask(key, Request::Unfriend, AskFor::Unfriend);
                }
            }
            SocialCmd::Join(key) | SocialCmd::JoinInvite(key) => {
                social.invites.retain(|i| i.from != key);
                social.toasts.retain(|t| !(t.key == key && t.kind == ToastKind::Invite));
                start_join(&mut social, &book, &session, key);
            }
            SocialCmd::Invite(key) => {
                let name = book.name_of(key).unwrap_or("them").to_string();
                let Some(room) = my_room(&session, &matches, &humans) else {
                    social.say("Host or join a game first, then invite friends to it.");
                    continue;
                };
                if social.invited_at.get(&key).is_some_and(|t| now - t < data.invites.cooldown_s as f64) {
                    social.say(format!("You just invited {name}."));
                    continue;
                }
                social.invited_at.insert(key, now);
                let me_name = session.local_name.clone();
                if social.ask(key, Request::Invite { name: me_name, room }, AskFor::Invite).is_none() {
                    social.say("You are offline: turn ONLINE on in PROFILE.");
                }
            }
            SocialCmd::DismissInvite(key) => {
                social.invites.retain(|i| i.from != key);
                social.toasts.retain(|t| !(t.key == key && t.kind == ToastKind::Invite));
            }
            SocialCmd::DismissToast(id) => social.toasts.retain(|t| t.id != id),
            SocialCmd::SetOnline(on) => {
                if book.online != on {
                    book.online = on;
                }
            }
            SocialCmd::PanelOpened => {
                let t = data.presence;
                social.schedule.poke_all(now, &t);
            }
            SocialCmd::SignInHere => {
                if account.signed_out().is_some() {
                    info!("account: SIGN IN HERE");
                    account.state.signed_out = None;
                    account.fresh = true;
                    account.save();
                    social.link = Link::Off;
                    social.retry_at = 0.0;
                    social.say("Signing in on this PC…");
                }
            }
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn add(
    social: &mut Social,
    book: &mut FriendsBook,
    data: &SocialData,
    me: PeerKey,
    key: PeerKey,
    name: &str,
    unix: u64,
    now: f64,
) {
    let shown = if name.is_empty() { identity::short_code(&key.code()) } else { name.to_string() };
    match book.ask(me, key, name, unix, &data.friends) {
        AskOutcome::Sent | AskOutcome::AlreadySent if social.service.is_none() => {
            social.say(format!("Request to {shown} saved: it is sent once you are online (PROFILE > ONLINE)."));
        }
        AskOutcome::Sent | AskOutcome::AlreadySent => {
            social.say(format!("Sending a friend request to {shown}…"));
            social.schedule.poke(key, now);
        }
        AskOutcome::AcceptedTheirs => {
            social.say(format!("{shown} had asked you: you are friends now."));
            social.toasts.retain(|t| !(t.key == key && t.kind == ToastKind::Request));
            social.schedule.poke(key, now);
        }
        AskOutcome::AlreadyFriends => social.say(format!("{shown} is already your friend.")),
        AskOutcome::Yourself => social.say("That is your own friend code."),
        AskOutcome::Blocked => social.say(format!("You blocked {shown}: unblock them first.")),
        AskOutcome::Full => social.say("Your friends list (or your sent requests) is full."),
    }
}

/// JOIN on a friend: ask their endpoint for the way in, with a fresh session key.
fn start_join(social: &mut Social, book: &FriendsBook, session: &Session, key: PeerKey) {
    let name = book.name_of(key).unwrap_or("your friend").to_string();
    if session.role == Role::Host {
        social.say("Stop hosting first: you are hosting a game.");
        return;
    }
    let secret = iroh::SecretKey::generate().to_bytes();
    let session_key = PeerKey::of(iroh::SecretKey::from_bytes(&secret).public()).hex();
    match social.ask(key, Request::Join { session_key }, AskFor::Join) {
        Some(tag) => {
            social.join = Some(JoinAttempt { to: key, secret, tag, tries: 1, again_at: None });
            social.say(format!("Asking {name}'s game for the way in…"));
        }
        None => social.say("You are offline: turn ONLINE on in PROFILE."),
    }
}

fn retry_join(mut social: ResMut<Social>, time: Res<Time<Real>>) {
    let now = time.elapsed_secs_f64();
    let Some(j) = social.join.clone().filter(|j| j.again_at.is_some_and(|at| at <= now)) else { return };
    let session_key = PeerKey::of(iroh::SecretKey::from_bytes(&j.secret).public()).hex();
    match social.ask(j.to, Request::Join { session_key }, AskFor::Join) {
        Some(tag) => social.join = Some(JoinAttempt { tag, tries: j.tries + 1, again_at: None, ..j }),
        None => social.join = None,
    }
}

/// The game we are in, as an invite shows it.
fn my_room(session: &Session, matches: &Query<&MatchState>, humans: &Query<&PlayerInfo>) -> Option<Room> {
    if session.role == Role::Offline {
        return None;
    }
    let m = matches.iter().next()?;
    let players = humans.iter().filter(|p| !p.bot).count() as u32;
    let offer = presence::join_offer(session, players, m.max_players);
    presence::activity(session, Some(m), players, &offer).room().cloned()
}

/// Keep the endpoint's snapshot current: our name and what we are doing, how to get into our game, and who our
/// friends are.
fn publish(
    mut social: ResMut<Social>,
    book: Res<FriendsBook>,
    session: Res<Session>,
    matches: Query<&MatchState>,
    humans: Query<&PlayerInfo>,
    gate: Res<FriendsGate>,
) {
    if social.service.is_none() {
        return;
    }
    let m = matches.iter().next();
    let players = humans.iter().filter(|p| !p.bot).count() as u32;
    let join = presence::join_offer(&session, players, m.map_or(0, |m| m.max_players));
    let activity = presence::activity(&session, m, players, &join);
    let me = Me { name: session.local_name.clone(), activity, join };
    // A fresh endpoint has published nothing yet; after that, only changes go out.
    if social.published.as_ref() == Some(&me) && !book.is_changed() {
        return;
    }
    let (policy, gate) = (book.policy(), gate.0.clone());
    if let Some(s) = social.service.as_ref() {
        let me = me.clone();
        s.update(move |shared| {
            shared.me = me;
            shared.policy = policy;
            shared.gate = Some(gate);
        });
    }
    social.published = Some(me);
}

/// Ask friends' games how they are when their turn comes: presence for friends, our ACCEPT for friends who have
/// not heard it yet, our request for requests not delivered yet.
fn poll_friends(mut social: ResMut<Social>, book: Res<FriendsBook>, session: Res<Session>, time: Res<Time<Real>>) {
    let now = time.elapsed_secs_f64();
    let keys = book.friends.iter().map(|f| f.key).chain(book.outgoing.iter().filter(|o| !o.delivered).map(|o| o.key));
    social.schedule.sync(keys, now);
    if social.link != Link::Online {
        return;
    }
    let name = session.local_name.clone();
    for key in social.schedule.due(now) {
        let (req, why) = match book.friend(key) {
            Some(f) if f.told => (Request::presence(), AskFor::Poll),
            Some(_) => (Request::Accept { name: name.clone() }, AskFor::Accept),
            None => (Request::Befriend { name: name.clone() }, AskFor::Request),
        };
        social.ask(key, req, why);
    }
}

/// Old invites and toasts go (requests stay in the Friends panel).
fn expire(mut social: ResMut<Social>, data: Res<SocialData>, time: Res<Time<Real>>) {
    let now = time.elapsed_secs_f64();
    let (ttl, show) = (data.invites.ttl_s as f64, data.toasts.show_s as f64);
    let before = (social.invites.len(), social.toasts.len());
    social.invites.retain(|i| now - i.at < ttl);
    social.toasts.retain(|t| now - t.at < show);
    if before != (social.invites.len(), social.toasts.len()) {
        social.rev += 1;
    }
}

// ---------------------------------------------------------------------------------------------- the match

/// Every client (the host's own too) tells the host its profile key as it connects.
fn send_profile_hello(
    trigger: On<Add, Connected>,
    mut senders: Query<&mut MessageSender<ProfileHello>, With<Client>>,
    identity: Res<Identity>,
) {
    if let Ok(mut sender) = senders.get_mut(trigger.entity) {
        sender.send::<ReliableChannel>(ProfileHello { key: identity.key().0 });
    }
}

/// The host puts each client's profile key on its player (kept a moment if the player is not spawned yet).
fn receive_profile_hellos(
    mut links: Query<(Entity, &mut MessageReceiver<ProfileHello>), With<ClientOf>>,
    players: Query<(Entity, &crate::server::ServerPlayer, Option<&PlayerKey>)>,
    mut waiting: Local<HashMap<Entity, [u8; 32]>>,
    mut commands: Commands,
) {
    for (link, mut rx) in &mut links {
        for hello in rx.receive() {
            waiting.insert(link, hello.key);
        }
    }
    if waiting.is_empty() {
        return;
    }
    for (e, sp, has) in &players {
        if let Some(key) = waiting.remove(&sp.link)
            && has.is_none_or(|k| k.0 != key)
        {
            commands.entity(e).insert(PlayerKey(key));
        }
    }
    waiting.retain(|link, _| links.contains(*link));
}

/// After the end, the record is written again this much later from the scoreboard as it is then: a client may get
/// the last kill's score a snapshot after the end itself.
const HISTORY_SETTLE_S: f64 = 1.5;

/// When a deathmatch ends, write it into the history (from the final scoreboard this game has), and once more a
/// moment later ([`HISTORY_SETTLE_S`]). A match first seen already over (joined during the intermission) is not
/// ours to record.
#[allow(clippy::too_many_arguments)]
fn record_history(
    matches: Query<&MatchState>,
    players: Query<(&PlayerId, &PlayerInfo, &Score, Option<&PlayerKey>, Has<Controlled>)>,
    session: Res<Session>,
    data: Res<SocialData>,
    time: Res<Time<Real>>,
    mut history: ResMut<MatchHistory>,
    mut social: ResMut<Social>,
    mut was_over: Local<Option<bool>>,
    mut settle: Local<Option<(f64, u64)>>,
) {
    let now = time.elapsed_secs_f64();
    let Some(m) = matches.iter().next() else {
        *was_over = None;
        *settle = None;
        return;
    };
    let over = matches!(m.phase, MatchPhase::Ended { .. });
    let first_end = *was_over == Some(false) && over;
    *was_over = Some(over);
    if !over {
        *settle = None;
    }
    let settled = settle.filter(|(at, _)| now >= *at).map(|(_, ended_at)| ended_at);
    if !first_end && settled.is_none() {
        return;
    }
    let seen: Vec<history::Seen> = players
        .iter()
        .map(|(id, info, score, key, me)| history::Seen {
            id: id.0,
            me,
            line: history::PlayerLine {
                name: info.name.clone(),
                key: key.map(|k| PeerKey(k.0)),
                team: info.team,
                kills: score.kills,
                deaths: score.deaths,
                assists: score.assists,
                damage: None,
                bot: info.bot,
            },
        })
        .collect();
    let ended_at = settled.unwrap_or_else(unix_now);
    let Some(record) = history::build_record(m, &seen, session.role == Role::Host, ended_at) else { return };
    if first_end {
        info!("history: {} on {} · {}", record.result.label(), record.map, history::duration_text(record.duration_s));
        history.record(record, data.history.max_records);
        *settle = Some((now + HISTORY_SETTLE_S, ended_at));
    } else {
        *settle = None;
        match history.records.first_mut() {
            Some(newest) if newest.ended_at == ended_at && *newest != record => *newest = record,
            _ => return,
        }
    }
    if let Err(e) = history.save_to(&crate::user_config::config_dir()) {
        warn!("cannot save the match history: {e}");
    }
    social.rev += 1;
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::ecs::system::RunSystemOnce;

    fn k(n: u8) -> PeerKey {
        PeerKey([n; 32])
    }

    fn app() -> App {
        let mut app = App::new();
        app.insert_resource(Social::default())
            .insert_resource(FriendsBook::default())
            .insert_resource(SocialData::embedded().clone())
            .insert_resource(Identity::from_secret([1; 32]))
            .insert_resource(Account::for_tests(1))
            .insert_resource(Session::default())
            .init_resource::<Time<Real>>()
            .add_message::<SocialCmd>()
            .add_systems(Update, apply_cmds);
        app
    }

    fn notice(app: &mut App, from: PeerKey, n: Notice) {
        app.world_mut()
            .run_system_once(move |mut s: ResMut<Social>, mut book: ResMut<FriendsBook>, d: Res<SocialData>| {
                noticed(&mut s, &mut book, &d, from, n.clone(), 1.0)
            })
            .unwrap();
    }

    fn cmd(app: &mut App, c: SocialCmd) {
        app.world_mut().write_message(c);
        app.update();
    }

    /// The game's side of a friend request: the pop-up (a toast, and the request in FRIENDS), then ACCEPT makes a
    /// friend (whose game is still to be told) and DECLINE drops it; invites only count from friends.
    #[test]
    fn requests_pop_up_and_accept_or_decline_answers_them() {
        let mut app = app();
        notice(&mut app, k(2), Notice::Request { name: "ASH".into() });
        notice(&mut app, k(3), Notice::Request { name: "LARK".into() });
        let social = app.world().resource::<Social>();
        assert_eq!(social.toasts.iter().filter(|t| t.kind == ToastKind::Request).count(), 2);
        assert_eq!(app.world().resource::<FriendsBook>().incoming.len(), 2);
        cmd(&mut app, SocialCmd::Accept(k(2)));
        cmd(&mut app, SocialCmd::Decline(k(3)));
        let book = app.world().resource::<FriendsBook>();
        assert!(book.is_friend(k(2)) && !book.is_friend(k(3)) && book.incoming.is_empty());
        assert!(!book.friend(k(2)).unwrap().told, "ACCEPT goes out to their game next");
        assert!(app.world().resource::<Social>().toasts.is_empty(), "answered toasts go");
        // An invite from someone who is not a friend is ignored; from a friend it pops up.
        let room = Room { mode: "ffa".into(), map: "showhome".into(), players: 2, max: 8, joinable: true };
        notice(&mut app, k(3), Notice::Invited { name: "LARK".into(), room: room.clone() });
        assert!(app.world().resource::<Social>().invites.is_empty());
        notice(&mut app, k(2), Notice::Invited { name: "ASH".into(), room });
        let social = app.world().resource::<Social>();
        assert_eq!(social.invites.len(), 1);
        assert!(social.toasts.iter().any(|t| t.kind == ToastKind::Invite && t.title == "ASH invites you"));
        // A blocked player's request never shows.
        cmd(&mut app, SocialCmd::Block { key: k(4), name: "TROLL".into() });
        notice(&mut app, k(4), Notice::Request { name: "TROLL".into() });
        assert!(app.world().resource::<FriendsBook>().incoming.is_empty());
        // Removed by them: gone here too.
        notice(&mut app, k(2), Notice::Unfriended);
        assert!(!app.world().resource::<FriendsBook>().is_friend(k(2)));
    }

    /// Adding by code: a bad code says why; a good one files the request (sent once the endpoint is up).
    #[test]
    fn adding_by_code_files_a_request() {
        let mut app = app();
        cmd(&mut app, SocialCmd::AddCode("SL1-NOPE".into()));
        assert!(app.world().resource::<Social>().note.as_deref().unwrap().contains("not a friend code"));
        assert!(app.world().resource::<FriendsBook>().outgoing.is_empty());
        let them = PeerKey::of(iroh::SecretKey::from_bytes(&[9; 32]).public());
        cmd(&mut app, SocialCmd::AddCode(them.code().to_lowercase()));
        let book = app.world().resource::<FriendsBook>();
        assert_eq!(book.outgoing.len(), 1);
        assert!(!book.outgoing[0].delivered);
        let me = app.world().resource::<Identity>().code();
        cmd(&mut app, SocialCmd::AddCode(me));
        assert_eq!(app.world().resource::<Social>().note.as_deref(), Some("That is your own friend code."));
    }
}
