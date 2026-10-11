//! The presence endpoint: an Iroh endpoint with the player's profile key and its own ALPN ([`wire::ALPN`]), on its
//! own thread for as long as the game runs (Profile > ONLINE). It answers other players' requests at once from a
//! [`Shared`] snapshot the game keeps up to date (who our friends are, what we are doing, how to get into our
//! game), and carries out the game's own requests ([`Service::ask`]), each with a timeout. The game hears of
//! both through [`Service::poll`]; it never waits on the network.
//!
//! Connections to a friend are kept and reused for later requests (one stream per request), so polling an online
//! friend costs a few hundred bytes, not a new handshake. Incoming connections are limited ([`MAX_INCOMING`]) and
//! dropped when idle.

use super::identity::PeerKey;
use super::wire::{self, Answer, Me, Notice, Request, Response};
use crate::iroh_transport::Gate;
use iroh::endpoint::{Connection, Incoming, presets};
use iroh::{Endpoint, EndpointAddr, EndpointId, SecretKey};
use std::collections::HashMap;
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr};
use std::sync::{Arc, Mutex, mpsc};
use std::time::Duration;
use tokio::sync::{OwnedSemaphorePermit, Semaphore, mpsc as tmpsc, oneshot};
use tokio::task::JoinSet;
use tokio::time::timeout;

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
}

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
    pub fn start(secret: SecretKey, net: Net, request_timeout: Duration) -> std::io::Result<Service> {
        let (cmd_tx, cmd_rx) = tmpsc::unbounded_channel();
        let (events_tx, events_rx) = mpsc::channel();
        let (stop_tx, mut stop_rx) = oneshot::channel();
        let shared = Arc::new(Mutex::new(Shared::default()));
        let answers = shared.clone();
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
                Some(Cmd::Ask { to, req, tag }) => {
                    let (endpoint, conns, hints, events) = (endpoint.clone(), conns.clone(), hints.clone(), events.clone());
                    tasks.spawn(async move {
                        let result = match to.endpoint() {
                            None => Err("not a valid player ID".to_string()),
                            Some(id) => timeout(request_timeout, ask(&endpoint, &conns, &hints, id, &req))
                                .await
                                .unwrap_or_else(|_| Err("no answer".into())),
                        };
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
        let answer = match wire::decode::<Request>(&bytes) {
            Some(req) => decide(&shared, from, &req),
            None => Answer { response: Response::Bad, notice: None, admit: None },
        };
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
/// the way in.
fn decide(shared: &Mutex<Shared>, from: PeerKey, req: &Request) -> Answer {
    let Ok(s) = shared.lock() else { return Answer { response: Response::Bad, notice: None, admit: None } };
    let answer = wire::answer(&s.policy, &s.me, from, req);
    if let (Some(key), Some(gate)) = (answer.admit, &s.gate)
        && let (Some(id), Ok(mut gate)) = (key.endpoint(), gate.lock())
    {
        gate.insert(id);
    }
    answer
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
        let a = Service::start(ka, Net::Local, t).unwrap();
        let b = Service::start(kb, Net::Local, t).unwrap();
        let c = Service::start(kc, Net::Local, t).unwrap();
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
        a.ask(pb, Request::Presence, 2);
        assert_eq!(answer(&a, 2), Ok(Response::NotFriends));
        c.ask(pb, Request::Presence, 3);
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
        a.ask(pb, Request::Presence, 5);
        assert_eq!(
            answer(&a, 5),
            Ok(Response::Status { name: "WREN".into(), activity: Activity::Lobby { room: room.clone() } })
        );
        assert_eq!(notice(&b, |n| *n == Notice::Seen).0, pa);
        c.ask(pb, Request::Presence, 6);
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
        a.ask(gone, Request::Presence, 10);
        assert!(answer(&a, 10).is_err());
    }
}
