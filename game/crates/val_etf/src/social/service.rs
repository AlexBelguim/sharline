//! The presence endpoint: an Iroh endpoint with the player's profile key and its own ALPN ([`wire::ALPN`]), on its
//! own thread for as long as the game runs (Profile > ONLINE). It answers other players' requests at once from a
//! [`Shared`] snapshot the game keeps up to date (who our friends are, what we are doing, how to get into our
//! game), and carries out the game's own requests ([`Service::ask`]), each with a timeout. The game hears of
//! both through [`Service::poll`]; it never waits on the network.
//!
//! Connections to a friend are kept and reused for later requests (one stream per request), so polling an online
//! friend costs a few hundred bytes, not a new handshake. Incoming connections are limited ([`MAX_INCOMING`]) and
//! dropped when idle.
//!
//! The account (ACCOUNTS.md 4, newest sign-in wins): with an [`AccountLink`], the endpoint signs in (it reads the
//! beacon first, so the new record beats everything known; [`Event::SignedIn`]), passes sign-in records along on
//! presence questions and answers ([`super::account::Gossip`]), reads the beacon now and then, and reports a newer
//! sign-in from another PC ([`Event::SignedOut`]).

use super::account::Gossip;
use super::identity::PeerKey;
use super::wire::{self, Answer, Me, Notice, Request, Response};
use crate::iroh_transport::Gate;
use iroh::endpoint::{Connection, Incoming, presets};
use iroh::{Endpoint, EndpointAddr, EndpointId, SecretKey};
use std::collections::HashMap;
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr};
use std::sync::{Arc, Mutex, mpsc};
use std::time::{Duration, Instant};
use tokio::sync::{OwnedSemaphorePermit, Semaphore, mpsc as tmpsc, oneshot};
use tokio::task::JoinSet;
use tokio::time::timeout;
use vetf_account::beacon::{Beacon, MemoryRelay};
use vetf_account::{AccountState, DeviceId, SignIn};

/// Other players' connections served at once.
pub const MAX_INCOMING: usize = 64;
/// An incoming connection with no request for this long is closed.
const IDLE: Duration = Duration::from_secs(60);
/// A request must arrive whole within this time.
const READ: Duration = Duration::from_secs(10);

/// Where the endpoint lives.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Net {
    /// The internet: n0 relays and discovery, so a friend is dialled by their key alone.
    Internet,
    /// This machine only (tests): no relays, no discovery; peers are dialled at addresses given with
    /// [`Service::hint`].
    #[cfg_attr(not(test), allow(dead_code))]
    Local,
}

/// What the endpoint answers from (the game keeps it up to date).
#[derive(Debug, Default)]
pub struct Shared {
    pub policy: super::book::Policy,
    pub me: Me,
    /// The friends-only gate of the game we host: a friend's session key goes in before they get the invite.
    pub gate: Option<Gate>,
    /// Sign-in records passed along with presence.
    pub gossip: Gossip,
}

/// Where the beacon is.
#[derive(Clone)]
pub enum BeaconChoice {
    /// The n0 pkarr relay (internet only).
    Pkarr,
    /// A relay in memory (tests).
    #[cfg_attr(not(test), allow(dead_code))]
    Memory(MemoryRelay),
    #[cfg_attr(not(test), allow(dead_code))]
    Off,
}

/// The account side of the endpoint.
#[derive(Clone)]
pub struct AccountLink {
    /// This PC's sign-in state as the game has it.
    pub state: AccountState,
    pub device: DeviceId,
    /// Sign in now (the game started, or SIGN IN HERE); otherwise keep this PC's record.
    pub fresh: bool,
    pub beacon: BeaconChoice,
    pub tuning: super::data::AccountTuning,
}

// A few hundred bytes a message, a handful a second: boxing the sign-in records would buy nothing.
#[allow(clippy::large_enum_variant)]
enum Cmd {
    Ask {
        to: PeerKey,
        req: Request,
        tag: u64,
    },
    #[cfg_attr(not(test), allow(dead_code))]
    Hint(EndpointAddr),
}

#[derive(Debug)]
#[allow(clippy::large_enum_variant)]
pub enum Event {
    /// The endpoint is up; `addr` is how to dial it (loopback addresses in [`Net::Local`]).
    Ready {
        addr: EndpointAddr,
    },
    Failed(String),
    /// The answer to [`Service::ask`]'s request `tag` (or why there is none).
    Answer {
        from: PeerKey,
        tag: u64,
        result: Result<Response, String>,
    },
    /// Another player's request changed something.
    Notice {
        from: PeerKey,
        notice: Notice,
    },
    /// This PC signed in with this record (above everything the beacon and the game knew).
    SignedIn(SignIn),
    /// Another PC signed in after this one (its record; checked).
    SignedOut(SignIn),
}

/// Dropping it stops the endpoint (its connections are closed).
pub struct Service {
    cmd: tmpsc::UnboundedSender<Cmd>,
    events: Mutex<mpsc::Receiver<Event>>,
    shared: Arc<Mutex<Shared>>,
    stop: Option<oneshot::Sender<()>>,
}

impl Drop for Service {
    fn drop(&mut self) {
        if let Some(stop) = self.stop.take() {
            let _ = stop.send(());
        }
    }
}

impl Service {
    /// Start the endpoint with the account key `secret`. `account`: sign in and keep the account's records (None:
    /// presence only, as in tests that do not care).
    pub fn start(
        secret: SecretKey,
        net: Net,
        request_timeout: Duration,
        account: Option<AccountLink>,
    ) -> std::io::Result<Service> {
        let (cmd_tx, cmd_rx) = tmpsc::unbounded_channel();
        let (events_tx, events_rx) = mpsc::channel();
        let (stop_tx, mut stop_rx) = oneshot::channel();
        // While a fresh sign-in runs, this PC has no record to be signed out by.
        let own = account.as_ref().filter(|a| !a.fresh).and_then(|a| a.state.mine);
        let shared = Arc::new(Mutex::new(Shared { gossip: Gossip::with_own(own), ..Shared::default() }));
        let answers = shared.clone();
        let beacon_secret = secret.clone();
        std::thread::Builder::new().name("iroh-friends".into()).spawn(move || {
            let runtime = match tokio::runtime::Builder::new_current_thread().enable_all().build() {
                Ok(rt) => rt,
                Err(e) => {
                    let _ = events_tx.send(Event::Failed(format!("Cannot start networking: {e}")));
                    return;
                }
            };
            runtime.block_on(async move {
                let endpoint = tokio::select! {
                    _ = &mut stop_rx => return,
                    bound = bind(secret, net) => match bound {
                        Ok(endpoint) => endpoint,
                        Err(e) => {
                            let _ = events_tx.send(Event::Failed(e));
                            return;
                        }
                    },
                };
                let _ = events_tx.send(Event::Ready { addr: dial_addr(&endpoint, net) });
                if let Some(link) = account {
                    let beacon = match &link.beacon {
                        BeaconChoice::Pkarr if net == Net::Internet => {
                            Beacon::pkarr(&endpoint, &beacon_secret).unwrap_or(Beacon::Off)
                        }
                        BeaconChoice::Memory(cell) => Beacon::memory(cell.clone(), &beacon_secret),
                        _ => Beacon::Off,
                    };
                    tokio::spawn(beacon_loop(beacon, beacon_secret, link, answers.clone(), events_tx.clone()));
                }
                tokio::select! {
                    _ = &mut stop_rx => {}
                    _ = run(endpoint.clone(), answers, cmd_rx, events_tx, request_timeout) => {}
                }
                endpoint.close().await;
            });
        })?;
        Ok(Service { cmd: cmd_tx, events: Mutex::new(events_rx), shared, stop: Some(stop_tx) })
    }

    /// Send `req` to `to`'s game; the answer comes back as [`Event::Answer`] with `tag`.
    pub fn ask(&self, to: PeerKey, req: Request, tag: u64) {
        let _ = self.cmd.send(Cmd::Ask { to, req, tag });
    }

    /// Dial this peer at these addresses (tests on one machine; discovery does it on the internet).
    #[cfg_attr(not(test), allow(dead_code))]
    pub fn hint(&self, addr: EndpointAddr) {
        let _ = self.cmd.send(Cmd::Hint(addr));
    }

    pub fn poll(&self) -> Option<Event> {
        self.events.lock().ok()?.try_recv().ok()
    }

    /// Change what the endpoint answers from.
    pub fn update(&self, f: impl FnOnce(&mut Shared)) {
        if let Ok(mut s) = self.shared.lock() {
            f(&mut s);
        }
    }
}

async fn bind(secret: SecretKey, net: Net) -> Result<Endpoint, String> {
    let alpns = vec![wire::ALPN.to_vec()];
    match net {
        Net::Internet => {
            crate::iroh_transport::bind_endpoint(alpns, Some(secret)).await.map_err(|e| format!("Friends network: {e}"))
        }
        Net::Local => Endpoint::builder(presets::Minimal)
            .secret_key(secret)
            .alpns(alpns)
            .bind()
            .await
            .map_err(|e| format!("Friends network: {e}")),
    }
}

/// How to dial this endpoint: what discovery publishes on the internet, its loopback sockets locally.
fn dial_addr(endpoint: &Endpoint, net: Net) -> EndpointAddr {
    match net {
        Net::Internet => endpoint.addr(),
        Net::Local => endpoint.bound_sockets().into_iter().fold(EndpointAddr::new(endpoint.id()), |a, s| {
            let ip = match s.ip() {
                IpAddr::V4(v4) if v4.is_unspecified() => IpAddr::V4(Ipv4Addr::LOCALHOST),
                IpAddr::V6(v6) if v6.is_unspecified() => IpAddr::V6(Ipv6Addr::LOCALHOST),
                ip => ip,
            };
            a.with_ip_addr(SocketAddr::new(ip, s.port()))
        }),
    }
}

type Conns = Arc<Mutex<HashMap<EndpointId, Connection>>>;
type Hints = Arc<Mutex<HashMap<EndpointId, EndpointAddr>>>;

async fn run(
    endpoint: Endpoint,
    shared: Arc<Mutex<Shared>>,
    mut cmds: tmpsc::UnboundedReceiver<Cmd>,
    events: mpsc::Sender<Event>,
    request_timeout: Duration,
) {
    let conns: Conns = Arc::default();
    let hints: Hints = Arc::default();
    let slots = Arc::new(Semaphore::new(MAX_INCOMING));
    let mut tasks = JoinSet::new();
    loop {
        tokio::select! {
            cmd = cmds.recv() => match cmd {
                None => return,
                Some(Cmd::Hint(addr)) => {
                    if let Ok(mut h) = hints.lock() {
                        h.insert(addr.id, addr);
                    }
                }
                Some(Cmd::Ask { to, mut req, tag }) => {
                    if let Ok(s) = shared.lock() {
                        s.gossip.outgoing(to, &mut req);
                    }
                    let (endpoint, conns, hints, events) = (endpoint.clone(), conns.clone(), hints.clone(), events.clone());
                    let shared = shared.clone();
                    tasks.spawn(async move {
                        let result = match to.endpoint() {
                            None => Err("not a valid player ID".to_string()),
                            Some(id) => timeout(request_timeout, ask(&endpoint, &conns, &hints, id, &req))
                                .await
                                .unwrap_or_else(|_| Err("no answer".into())),
                        };
                        if let Ok(resp) = &result {
                            let newer = shared.lock().ok().and_then(|mut s| s.gossip.on_response(to, resp, vetf_account::now_ms()));
                            if let Some(rec) = newer {
                                let _ = events.send(Event::SignedOut(rec));
                            }
                        }
                        let _ = events.send(Event::Answer { from: to, tag, result });
                    });
                }
            },
            incoming = endpoint.accept() => {
                let Some(incoming) = incoming else { return };
                let Ok(slot) = slots.clone().try_acquire_owned() else {
                    incoming.refuse();
                    continue;
                };
                tasks.spawn(serve(incoming, shared.clone(), events.clone(), slot));
            }
            _ = tasks.join_next(), if !tasks.is_empty() => {}
        }
    }
}

/// One request to `id`'s game, over the kept connection (a new one if it has closed).
async fn ask(
    endpoint: &Endpoint,
    conns: &Conns,
    hints: &Hints,
    id: EndpointId,
    req: &Request,
) -> Result<Response, String> {
    let bytes = wire::encode(req);
    let kept = conns.lock().ok().and_then(|c| c.get(&id).cloned()).filter(|c| c.close_reason().is_none());
    if let Some(conn) = kept {
        match exchange(&conn, &bytes).await {
            Ok(r) => return Ok(r),
            // The kept connection died under us: dial again once.
            Err(_) => {
                if let Ok(mut c) = conns.lock() {
                    c.remove(&id);
                }
            }
        }
    }
    let addr = hints.lock().ok().and_then(|h| h.get(&id).cloned()).unwrap_or_else(|| EndpointAddr::from(id));
    let conn = endpoint.connect(addr, wire::ALPN).await.map_err(|e| e.to_string())?;
    if let Ok(mut c) = conns.lock() {
        c.insert(id, conn.clone());
    }
    exchange(&conn, &bytes).await
}

async fn exchange(conn: &Connection, bytes: &[u8]) -> Result<Response, String> {
    let (mut send, mut recv) = conn.open_bi().await.map_err(|e| e.to_string())?;
    send.write_all(bytes).await.map_err(|e| e.to_string())?;
    send.finish().map_err(|e| e.to_string())?;
    let reply = recv.read_to_end(wire::MAX_MESSAGE).await.map_err(|e| e.to_string())?;
    wire::decode(&reply).ok_or_else(|| "a garbled answer".to_string())
}

/// Answer another player's requests on one connection, one at a time, until it closes or idles.
async fn serve(
    incoming: Incoming,
    shared: Arc<Mutex<Shared>>,
    events: mpsc::Sender<Event>,
    _slot: OwnedSemaphorePermit,
) {
    let Ok(Ok(conn)) = timeout(READ, incoming).await else { return };
    // Iroh proved this: the connection is from the holder of this key.
    let from = PeerKey::of(conn.remote_id());
    while let Ok(Ok((mut send, mut recv))) = timeout(IDLE, conn.accept_bi()).await {
        let Ok(Ok(bytes)) = timeout(READ, recv.read_to_end(wire::MAX_MESSAGE)).await else { break };
        let (answer, newer) = match wire::decode::<Request>(&bytes) {
            Some(req) => decide(&shared, from, &req),
            None => (Answer { response: Response::Bad, notice: None, admit: None }, None),
        };
        if let Some(rec) = newer {
            let _ = events.send(Event::SignedOut(rec));
        }
        if let Some(notice) = answer.notice {
            let _ = events.send(Event::Notice { from, notice });
        }
        if send.write_all(&wire::encode(&answer.response)).await.is_err() {
            break;
        }
        let _ = send.finish();
    }
}

/// The answer, from the game's latest snapshot; a friend's session key goes through the gate before they hear
/// the way in. Sign-in records ride along with presence; the second value is a record that signs this PC out.
fn decide(shared: &Mutex<Shared>, from: PeerKey, req: &Request) -> (Answer, Option<SignIn>) {
    let Ok(mut s) = shared.lock() else {
        return (Answer { response: Response::Bad, notice: None, admit: None }, None);
    };
    let newer = s.gossip.on_request(from, req, vetf_account::now_ms());
    let mut answer = wire::answer(&s.policy, &s.me, from, req);
    s.gossip.reply(from, &mut answer.response);
    if let (Some(key), Some(gate)) = (answer.admit, &s.gate)
        && let (Some(id), Ok(mut gate)) = (key.endpoint(), gate.lock())
    {
        gate.insert(id);
    }
    (answer, newer)
}

/// Sign in (when asked: read the beacon first, then a record above everything known), then keep the beacon: read
/// it every `beacon_poll_s`, and write this PC's record when it is missing there or every `beacon_republish_s`. A
/// newer record from another PC (on the beacon, or passed on by a friend) ends it: [`Event::SignedOut`].
async fn beacon_loop(
    beacon: Beacon,
    secret: SecretKey,
    link: AccountLink,
    shared: Arc<Mutex<Shared>>,
    events: mpsc::Sender<Event>,
) {
    let t = &link.tuning;
    let wait = Duration::from_secs_f32(t.beacon_timeout_s.max(1.0));
    let read = async |b: &Beacon| timeout(wait, b.read()).await.ok().and_then(Result::ok).flatten();
    let stored = read(&beacon).await;
    let own = match link.state.mine {
        Some(mine) if !link.fresh => mine,
        _ => {
            let mut state = link.state.clone();
            let rec = state.sign_in(&secret, link.device, stored.as_ref(), vetf_account::now_ms());
            let _ = events.send(Event::SignedIn(rec));
            rec
        }
    };
    let superseded_by = |stored: Option<SignIn>| -> Option<SignIn> {
        let mut s = shared.lock().ok()?;
        s.gossip.own = Some(own);
        stored.and_then(|r| s.gossip.superseding(&r))
    };
    if let Some(rec) = superseded_by(stored) {
        let _ = events.send(Event::SignedOut(rec));
        return;
    }
    if stored != Some(own) {
        let _ = timeout(wait, beacon.write(&own)).await;
    }
    let (poll, republish) =
        (Duration::from_secs_f32(t.beacon_poll_s.max(0.05)), Duration::from_secs_f32(t.beacon_republish_s.max(1.0)));
    let mut written = Instant::now();
    loop {
        tokio::time::sleep(poll).await;
        if shared.lock().map(|s| s.gossip.is_superseded()).unwrap_or(true) {
            return;
        }
        let stored = read(&beacon).await;
        if let Some(rec) = superseded_by(stored) {
            let _ = events.send(Event::SignedOut(rec));
            return;
        }
        if stored.is_none() || written.elapsed() >= republish {
            let _ = timeout(wait, beacon.write(&own)).await;
            written = Instant::now();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::social::wire::{Activity, JoinOffer, Room};
    use std::time::Instant;

    fn wait_for(s: &Service, what: &str, mut want: impl FnMut(&Event) -> bool) -> Event {
        let deadline = Instant::now() + Duration::from_secs(15);
        loop {
            match s.poll() {
                Some(e) if want(&e) => return e,
                Some(_) => {}
                None if Instant::now() < deadline => std::thread::sleep(Duration::from_millis(10)),
                None => panic!("no {what} in 15 s"),
            }
        }
    }

    fn ready(s: &Service) -> EndpointAddr {
        match wait_for(s, "ready", |e| matches!(e, Event::Ready { .. } | Event::Failed(_))) {
            Event::Ready { addr } => addr,
            other => panic!("{other:?}"),
        }
    }

    fn answer(s: &Service, tag: u64) -> Result<Response, String> {
        match wait_for(s, "answer", |e| matches!(e, Event::Answer { tag: t, .. } if *t == tag)) {
            Event::Answer { result, .. } => result,
            _ => unreachable!(),
        }
    }

    fn notice(s: &Service, want: impl Fn(&Notice) -> bool) -> (PeerKey, Notice) {
        match wait_for(s, "notice", |e| matches!(e, Event::Notice { notice, .. } if want(notice))) {
            Event::Notice { from, notice } => (from, notice),
            _ => unreachable!(),
        }
    }

    /// Two players' presence endpoints on this machine (direct addresses, no internet): A asks B to be friends, B
    /// accepts, A sees B in a lobby (a stranger does not), B invites A, and A gets the way into B's friends-only
    /// game, its session key let through B's gate.
    #[test]
    fn two_local_endpoints_befriend_see_and_invite_each_other() {
        let t = Duration::from_secs(5);
        let (ka, kb, kc) =
            (SecretKey::from_bytes(&[21; 32]), SecretKey::from_bytes(&[22; 32]), SecretKey::from_bytes(&[23; 32]));
        let (pa, pb) = (PeerKey::of(ka.public()), PeerKey::of(kb.public()));
        let a = Service::start(ka, Net::Local, t, None).unwrap();
        let b = Service::start(kb, Net::Local, t, None).unwrap();
        let c = Service::start(kc, Net::Local, t, None).unwrap();
        let (a_addr, b_addr) = (ready(&a), ready(&b));
        ready(&c);
        a.hint(b_addr.clone());
        b.hint(a_addr);
        c.hint(b_addr);
        let room = Room { mode: "tdm".into(), map: "showhome".into(), players: 3, max: 10, joinable: true };
        let invite = crate::iroh_transport::invite(SecretKey::from_bytes(&[24; 32]).public());
        let gate: Gate = Arc::default();
        a.update(|s| s.me.name = "ASH".into());
        b.update(|s| {
            s.me = Me {
                name: "WREN".into(),
                activity: Activity::Lobby { room: room.clone() },
                join: JoinOffer::FriendsOnly { address: invite.clone() },
            };
            s.gate = Some(gate.clone());
        });

        // A asks; B's game gets the pop-up.
        a.update(|s| {
            s.policy.outgoing.insert(pb);
        });
        a.ask(pb, Request::Befriend { name: "ASH".into() }, 1);
        assert_eq!(answer(&a, 1), Ok(Response::Pending));
        assert_eq!(notice(&b, |_| true), (pa, Notice::Request { name: "ASH".into() }));

        // Not friends yet: B tells A nothing, and a stranger nothing either.
        a.ask(pb, Request::presence(), 2);
        assert_eq!(answer(&a, 2), Ok(Response::NotFriends));
        c.ask(pb, Request::presence(), 3);
        assert_eq!(answer(&c, 3), Ok(Response::NotFriends));

        // B accepts and tells A.
        b.update(|s| {
            s.policy.friends.insert(pa);
        });
        b.ask(pa, Request::Accept { name: "WREN".into() }, 4);
        assert_eq!(answer(&b, 4), Ok(Response::Ok));
        assert_eq!(notice(&a, |_| true), (pb, Notice::Accepted { name: "WREN".into() }));
        a.update(|s| {
            s.policy.outgoing.remove(&pb);
            s.policy.friends.insert(pb);
        });

        // Presence: A sees B in the lobby; the stranger still learns nothing.
        a.ask(pb, Request::presence(), 5);
        assert_eq!(answer(&a, 5), Ok(Response::status("WREN".into(), Activity::Lobby { room: room.clone() })));
        assert_eq!(notice(&b, |n| *n == Notice::Seen).0, pa);
        c.ask(pb, Request::presence(), 6);
        assert_eq!(answer(&c, 6), Ok(Response::NotFriends));

        // B invites A: A's game gets the pop-up.
        b.ask(pa, Request::Invite { name: "WREN".into(), room: room.clone() }, 7);
        assert_eq!(answer(&b, 7), Ok(Response::Ok));
        assert_eq!(
            notice(&a, |n| matches!(n, Notice::Invited { .. })),
            (pb, Notice::Invited { name: "WREN".into(), room })
        );

        // A accepts the invite: B's friends-only game lets A's session key in, then tells A the way.
        let session = SecretKey::from_bytes(&[25; 32]).public();
        a.ask(pb, Request::Join { session_key: PeerKey::of(session).hex() }, 8);
        assert_eq!(answer(&a, 8), Ok(Response::Join { address: invite, friends_only: true }));
        assert!(gate.lock().unwrap().contains(&session), "through the gate before the answer");
        let sneaky = SecretKey::from_bytes(&[26; 32]).public();
        c.ask(pb, Request::Join { session_key: PeerKey::of(sneaky).hex() }, 9);
        assert_eq!(answer(&c, 9), Ok(Response::NotFriends));
        assert!(!gate.lock().unwrap().contains(&sneaky), "a stranger's key never gets in");
        assert_eq!(gate.lock().unwrap().len(), 1);

        // An unreachable player: the request times out and says so.
        let gone = PeerKey::of(SecretKey::from_bytes(&[27; 32]).public());
        a.ask(gone, Request::presence(), 10);
        assert!(answer(&a, 10).is_err());
    }

    fn link(device: u8, state: AccountState, beacon: BeaconChoice) -> AccountLink {
        let tuning =
            crate::social::data::AccountTuning { beacon_poll_s: 0.1, beacon_republish_s: 60.0, beacon_timeout_s: 2.0 };
        AccountLink { state, device: DeviceId([device; 16]), fresh: true, beacon, tuning }
    }

    fn signed_in(s: &Service) -> SignIn {
        match wait_for(s, "sign-in", |e| matches!(e, Event::SignedIn(_) | Event::Failed(_))) {
            Event::SignedIn(r) => r,
            other => panic!("{other:?}"),
        }
    }

    fn signed_out(s: &Service) -> SignIn {
        match wait_for(s, "sign-out", |e| matches!(e, Event::SignedOut(_))) {
            Event::SignedOut(r) => r,
            _ => unreachable!(),
        }
    }

    /// Newest sign-in wins through the beacon: PC 1 signs in, PC 2 signs in later (it reads PC 1's record from the
    /// beacon first, so it goes above it), and PC 1's next beacon read signs it out.
    #[test]
    fn a_later_sign_in_elsewhere_signs_this_pc_out_through_the_beacon() {
        let t = Duration::from_secs(5);
        let account = SecretKey::from_bytes(&[31; 32]);
        let relay = MemoryRelay::default();
        let pc1 = Service::start(
            account.clone(),
            Net::Local,
            t,
            Some(link(1, AccountState::default(), BeaconChoice::Memory(relay.clone()))),
        )
        .unwrap();
        ready(&pc1);
        let r1 = signed_in(&pc1);
        assert!(r1.verify() && r1.device == DeviceId([1; 16]));
        let pc2 =
            Service::start(account, Net::Local, t, Some(link(2, AccountState::default(), BeaconChoice::Memory(relay))))
                .unwrap();
        ready(&pc2);
        let r2 = signed_in(&pc2);
        assert!(r2.newer_than(&r1), "it read PC 1's record first");
        assert_eq!(signed_out(&pc1), r2, "PC 1 hears of PC 2 and goes offline");
        assert!(pc2.poll().into_iter().all(|e| !matches!(e, Event::SignedOut(_))), "PC 2 stays");
    }

    /// Newest sign-in wins through a friend (no beacon): PC 2 asks friend F how they are, with its record; PC 1 asks
    /// F later and F's answer carries PC 2's record, which signs PC 1 out.
    #[test]
    fn a_friend_passes_the_newer_sign_in_to_the_old_pc() {
        let t = Duration::from_secs(5);
        let account = SecretKey::from_bytes(&[32; 32]);
        let pa = PeerKey::of(account.public());
        let kf = SecretKey::from_bytes(&[33; 32]);
        let pf = PeerKey::of(kf.public());
        let f = Service::start(kf, Net::Local, t, None).unwrap();
        let f_addr = ready(&f);
        f.update(|s| {
            s.policy.friends.insert(pa);
        });
        let pc1 =
            Service::start(account.clone(), Net::Local, t, Some(link(1, AccountState::default(), BeaconChoice::Off)))
                .unwrap();
        ready(&pc1);
        let r1 = signed_in(&pc1);
        // PC 2 knows PC 1's record (as from the beacon) and signs in above it.
        let known = AccountState { newest: Some(r1), ..AccountState::default() };
        let pc2 = Service::start(account, Net::Local, t, Some(link(2, known, BeaconChoice::Off))).unwrap();
        ready(&pc2);
        let r2 = signed_in(&pc2);
        assert!(r2.newer_than(&r1));
        for pc in [&pc1, &pc2] {
            pc.hint(f_addr.clone());
            pc.update(|s| {
                s.policy.friends.insert(pf);
            });
        }
        pc2.ask(pf, Request::presence(), 1);
        assert!(matches!(answer(&pc2, 1), Ok(Response::Status { .. })));
        // PC 1 asks; F's answer names PC 2's record (the sign-out comes before the answer itself).
        pc1.ask(pf, Request::presence(), 2);
        assert_eq!(signed_out(&pc1), r2);
    }
}
