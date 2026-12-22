//! Hosting and joining: lightyear server / client entities and the connection lifecycle.
//!
//! Internet invites use an Iroh datagram bridge around the existing netcode/UDP transport.
//! The host's player uses an in-process link; direct IP and legacy LAN codes still use UDP.

use crate::AppState;
use crate::config::{Cli, CurrentLevel, Data};
use crate::iroh_transport::{self, Bridge, Event as InternetEvent};
use crate::user_config::{RecentServer, RecentServers};
use bevy::prelude::*;
use lightyear::netcode::client_plugin::NetcodeConfig as ClientNetcodeConfig;
use lightyear::netcode::server_plugin::NetcodeConfig as ServerNetcodeConfig;
use lightyear::prelude::client::NetcodeClient;
use lightyear::prelude::server::{NetcodeServer, ServerUdpIo, Start, Stop};
use lightyear::prelude::*;
use std::net::{IpAddr, Ipv4Addr, SocketAddr, SocketAddrV4, UdpSocket};
use std::sync::Arc;
use std::time::Duration;
use vetf_net::{Hello, JoinCode, MatchState, PlayerId, PlayerInfo, PlayerInput, ReliableChannel, TickRate};
use vetf_sim::GameData;

pub struct NetPlugin;

impl Plugin for NetPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Session>()
            .init_resource::<HostSettings>()
            .init_resource::<Closing>()
            .insert_resource(crate::user_config::load_or_default::<RecentServers>(RecentServers::FILE))
            .init_resource::<RecentPending>()
            .add_message::<NetRequest>()
            .add_systems(Update, (poll_internet, follow_host_tick_rate, handle_requests, finish_closing).chain())
            .add_systems(Update, (follow_snapshot_rate, pause_alone))
            .add_systems(Startup, auto_start)
            .add_systems(OnEnter(AppState::InGame), arm_recent)
            .add_systems(OnEnter(AppState::MainMenu), drop_level)
            .add_systems(Update, record_recent.run_if(in_state(AppState::InGame)))
            .add_observer(on_client_connected)
            .add_observer(on_client_disconnected);
    }
}

/// Join-code hosting enables Iroh discovery and relay fallback. Direct-IP and LAN modes
/// keep the UDP path and do not contact Iroh services. LAN discovery is not built yet.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum JoinAccess {
    #[default]
    JoinCode,
    LanOnly,
    DirectIp,
    /// An internet session only friends get into: they join from their Friends list (the presence endpoint
    /// tells the host's bridge their session key first, `social`); the invite itself lets nobody else in.
    FriendsOnly,
    /// Nobody: a game played alone, with no network ([`NetRequest::HostOffline`]). Never a HOST GAME choice.
    Offline,
}

impl JoinAccess {
    /// Hosted over Iroh (an internet invite, open or friends only).
    pub fn internet(self) -> bool {
        matches!(self, JoinAccess::JoinCode | JoinAccess::FriendsOnly)
    }
}

/// The HOST GAME panel's settings, kept across menu visits and used by [`NetRequest::Host`] (and so by the
/// gun range and `--host` too).
#[derive(Resource, Debug, Clone, PartialEq)]
pub struct HostSettings {
    /// Empty: "<PLAYER NAME>'S GAME" (see [`HostSettings::lobby_name_for`]). Not replicated yet.
    pub lobby_name: String,
    /// The map selected before creating a lobby. The v3 entry is the TDM authored preview.
    pub map: String,
    pub access: JoinAccess,
    /// Players including the host: even, 2 up to [`max_players_cap`] (free-for-all: up to its own cap,
    /// [`max_players_cap_for`]).
    pub max_players: u32,
    /// Team deathmatch or free-for-all (HOST GAME's MODE, `--mode`). The gun range is always the range.
    pub mode: vetf_net::MatchMode,
    /// The game is an extraction raid (the menu's Extraction side), on a map with a raid plan.
    pub raid: bool,
    /// The UDP port to host on: `--port`, else `net.ron`.
    pub port: u16,
    /// Not in the protocol yet (the panel shows the field disabled).
    pub password: Option<String>,
    /// TICK RATE: the simulation rate the match runs at (`net.ron` offers 60 and 120 Hz). Joining clients run
    /// at it.
    pub tick_hz: u32,
    /// SNAPSHOT RATE: snapshots a second to every player (never more than the tick rate: see
    /// [`HostSettings::snapshot_hz_in_play`]). The lobby can change it.
    pub snapshot_hz: u32,
}

impl HostSettings {
    pub const LOBBY_NAME_MAX: usize = 24;

    pub fn new(data: &GameData, cli_port: Option<u16>) -> Self {
        Self {
            lobby_name: String::new(),
            // HARBOUR YARD: the default since Model Row retired (DIRECTION_LOG 56)
            map: "harbour_yard".into(),
            access: JoinAccess::JoinCode,
            max_players: max_players_cap(data),
            mode: vetf_net::MatchMode::Tdm,
            raid: false,
            port: cli_port.unwrap_or(data.net.port),
            password: None,
            tick_hz: data.net.tick_hz,
            snapshot_hz: data.net.snapshot_hz,
        }
    }

    /// The snapshot rate the game opens with: SNAPSHOT RATE, or the fastest the tick rate allows below it.
    pub fn snapshot_hz_in_play(&self, data: &GameData) -> u32 {
        data.net.snapshot_hz_for(self.tick_hz, self.snapshot_hz)
    }

    /// The lobby's name: the typed one, else "<PLAYER>'S GAME".
    pub fn lobby_name_for(&self, player: &str) -> String {
        let typed = self.lobby_name.trim();
        if typed.is_empty() { default_lobby_name(player) } else { typed.chars().take(Self::LOBBY_NAME_MAX).collect() }
    }
}

impl FromWorld for HostSettings {
    fn from_world(world: &mut World) -> Self {
        let port = world.get_resource::<Cli>().and_then(|c| c.port);
        let mode = world.get_resource::<Cli>().and_then(|c| c.mode);
        let mut host = match world.get_resource::<Data>() {
            Some(data) => Self::new(data, port),
            None => Self::new(&GameData::embedded(), port),
        };
        if let Some(mode) = mode {
            host.mode = mode;
        }
        host
    }
}

pub fn default_lobby_name(player: &str) -> String {
    format!("{}'S GAME", player.trim().to_uppercase())
}

/// The most players a hosted game takes (host included): the mode's limit and the netcode's remote slots
/// plus the host, rounded down to an even number (teams of equal size).
pub fn max_players_cap(data: &GameData) -> u32 {
    max_players_cap_for(data, vetf_net::MatchMode::Tdm)
}

/// The most players a game of `mode` takes (host included): the mode's limit and the netcode's remote slots
/// plus the host; even in team deathmatch.
pub fn max_players_cap_for(data: &GameData, mode: vetf_net::MatchMode) -> u32 {
    crate::server::mode_max_players(data, mode, data.net.max_remote_clients + 1)
}

/// The players a hosted game of `mode` opens with: HOST GAME's MAX PLAYERS (the player's wanted value, which
/// may suit the other mode) within the mode's cap, even for teams.
pub fn hosted_players(data: &GameData, mode: vetf_net::MatchMode, wanted: u32) -> u32 {
    crate::server::mode_max_players(data, mode, wanted.clamp(2, max_players_cap_for(data, mode)))
}

/// Netcode client slots for a game of `max_players`: the host plays through a local link, not a netcode
/// connection, so it does not take a slot.
pub fn netcode_max_clients(max_players: u32) -> usize {
    max_players.saturating_sub(1).max(1) as usize
}

/// The lowest port HOST GAME accepts (below are system ports).
pub const MIN_HOST_PORT: u16 = 1024;

/// A port typed in HOST GAME: digits only, 1024-65535.
pub fn parse_host_port(text: &str) -> Option<u16> {
    let t = text.trim();
    if t.is_empty() || t.len() > 5 || !t.chars().all(|c| c.is_ascii_digit()) {
        return None;
    }
    t.parse::<u16>().ok().filter(|p| *p >= MIN_HOST_PORT)
}

/// Can we host on UDP `port`? (Bind and release it; the server binds it right after.)
pub fn check_port_free(port: u16) -> Result<(), String> {
    UdpSocket::bind(SocketAddr::new(Ipv4Addr::UNSPECIFIED.into(), port))
        .map(drop)
        .map_err(|e| format!("Cannot host on UDP {port}: {}. Pick another port.", port_error_text(&e)))
}

fn port_error_text(e: &std::io::Error) -> String {
    match e.kind() {
        std::io::ErrorKind::AddrInUse => "the port is in use (is another game hosting?)".into(),
        std::io::ErrorKind::PermissionDenied => "permission denied".into(),
        _ => e.to_string(),
    }
}

/// A private or local address (LAN, VPN mesh such as Tailscale's 100.64/10, or this machine).
pub fn is_lan_ip(ip: IpAddr) -> bool {
    match ip {
        IpAddr::V4(v4) => {
            let o = v4.octets();
            v4.is_private() || v4.is_loopback() || v4.is_link_local() || (o[0] == 100 && (o[1] & 0xC0) == 64)
        }
        IpAddr::V6(v6) => v6.is_loopback(),
    }
}

/// What to store for a typed join text: a canonical join code, or "ip:port" (`by_ip`). None if it does
/// not parse.
pub fn canonical_join_text(text: &str, default_port: u16) -> Option<(String, bool)> {
    if let Some(id) = iroh_transport::parse_invite(text) {
        return Some((iroh_transport::invite(id), false));
    }
    if let Some(addr) = JoinCode::decode(text.trim()) {
        return Some((JoinCode::encode(addr), false));
    }
    JoinCode::parse(text, default_port).map(|a| (a.to_string(), true))
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Role {
    #[default]
    Offline,
    Host,
    Client,
}

/// The current network session.
#[derive(Resource, Default)]
pub struct Session {
    pub role: Role,
    internet: Option<Bridge>,
    /// The session key we joined with, when a friend's host was told it (`NetRequest::JoinFriend`): a rejoin at
    /// the host's tick rate must come back with the same key, or a friends-only host turns it away.
    join_key: Option<iroh::SecretKey>,
    pub server: Option<Entity>,
    pub client: Option<Entity>,
    /// Shown in the lobby / scoreboard so friends can join.
    pub join_code: Option<String>,
    /// Internet setup failures do not interrupt offline practice or existing LAN players.
    pub internet_error: Option<String>,
    pub lan_addr: Option<SocketAddr>,
    /// Last connection problem, shown on the main menu.
    pub status: Option<String>,
    /// `status` is a hosting failure (the menu shows it in HOST GAME rather than JOIN GAME).
    pub host_error: bool,
    pub local_name: String,
    /// While hosting: the lobby's name and who may join (from [`HostSettings`]), for the lobby, scoreboard
    /// and ESC menu. Not replicated yet.
    pub lobby_name: Option<String>,
    pub access: JoinAccess,
}

impl Session {
    /// Playing alone, with no network ([`NetRequest::HostOffline`]).
    pub fn alone(&self) -> bool {
        self.role == Role::Host && self.access == JoinAccess::Offline
    }
}

/// Requests from the menu (or the command line).
#[derive(Message, Debug, Clone)]
pub enum NetRequest {
    /// `lobby`: a team deathmatch opens in the lobby (false: straight into the match, `--live`).
    Host {
        map: String,
        lobby: bool,
    },
    /// The same game played alone, with no network: no invite, no LAN address, nobody can join, and the ESC menu
    /// pauses it. HOST GAME's WHO CAN JOIN stays as the player set it.
    HostOffline {
        map: String,
        lobby: bool,
    },
    /// A campaign mission (its id) played alone, with no network and no lobby: straight into it, and back to the menu
    /// after it. HOST GAME's settings stay as the player set them.
    Mission {
        id: String,
    },
    Join {
        address: String,
    },
    /// Join a friend's game (Friends > JOIN, or an accepted invite): `address` came from their presence endpoint,
    /// which was told our session `key` (a friends-only host lets that key in).
    JoinFriend {
        address: String,
        key: [u8; 32],
    },
    /// The host runs at `tick_hz`, not at our rate: join the same game again at its rate (`TickRate`).
    Rejoin {
        tick_hz: u32,
    },
    Leave {
        reason: Option<String>,
    },
}

fn auto_start(cli: Res<Cli>, mut requests: MessageWriter<NetRequest>) {
    if let Some(req) = start_request(&cli) {
        requests.write(req);
    }
}

/// What the command line starts, if anything.
fn start_request(cli: &Cli) -> Option<NetRequest> {
    // `--mission` alone and offline is the quest as the menu starts it, on its own map
    if let (true, Some(id)) = (cli.offline, &cli.mission) {
        return Some(NetRequest::Mission { id: id.clone() });
    }
    if let Some(map) = &cli.host {
        let map = if map.is_empty() { "harbour_yard".into() } else { map.clone() };
        let lobby = !cli.live;
        return Some(if cli.offline {
            NetRequest::HostOffline { map, lobby }
        } else {
            NetRequest::Host { map, lobby }
        });
    }
    cli.join.as_ref().map(|address| NetRequest::Join { address: address.clone() })
}

/// Run the simulation at `tick_hz` from now on: the session's copy of the data (everything that counts ticks
/// reads the rate from it), Bevy's fixed timestep and lightyear's tick, and the tick counts `net.ron` gives in
/// seconds (input redundancy; the rollback depth is set where each join makes its prediction manager). Only
/// between sessions: a host before it starts the server, a client before it connects.
pub fn apply_tick_rate(world: &mut World, tick_hz: u32) {
    let data = world.resource::<Data>().0.clone();
    if data.net.tick_hz == tick_hz {
        return;
    }
    let data = data.with_tick_hz(tick_hz);
    let tick = Duration::from_secs_f64(1.0 / tick_hz.max(1) as f64);
    info!("simulation at {tick_hz} Hz");
    if let Some(mut d) = world.get_resource_mut::<lightyear::core::tick::TickDuration>() {
        d.0 = tick;
    }
    world.resource_mut::<Time<Fixed>>().set_timestep(tick);
    if let Some(mut input) = world.get_resource_mut::<lightyear::prelude::input::InputConfig<PlayerInput>>() {
        input.packet_redundancy = data.net.input_redundancy_ticks();
    }
    world.insert_resource(Data(Arc::new(data)));
}

/// What a client's prediction may roll back: `net.ron`'s `max_rollback_s` at the session's tick rate.
fn prediction_manager(data: &GameData) -> PredictionManager {
    let mut manager = PredictionManager::default();
    manager.rollback_policy.max_rollback_ticks = data.net.max_rollback_ticks();
    manager
}

/// Connect to `address` at the data's tick rate (the netcode id carries it: `vetf_net::client_id`), over an
/// invite with the session `key` a friend's host was told (else a fresh one).
fn start_join(
    address: &str,
    key: Option<iroh::SecretKey>,
    tick_hz: u32,
    data: &GameData,
    session: &mut Session,
    commands: &mut Commands,
) -> Result<(), String> {
    let internet_id = iroh_transport::parse_invite(address);
    session.join_key = key.clone();
    let server_addr = if let Some(id) = internet_id {
        match Bridge::join_as(id, key) {
            Ok((bridge, addr)) => {
                session.internet = Some(bridge);
                Some(addr)
            }
            Err(e) => return Err(format!("Cannot start internet join: {e}")),
        }
    } else {
        JoinCode::parse(address, data.net.port)
    };
    let Some(server_addr) = server_addr else {
        return Err(format!("\"{}\" is not an invite or address.", address.trim()));
    };
    let client_id = vetf_net::client_id(tick_hz, random_client_id());
    info!("joining {server_addr} as client {client_id:x} at {tick_hz} Hz");
    let auth = Authentication::Manual {
        server_addr,
        client_id,
        private_key: vetf_net::PRIVATE_KEY,
        protocol_id: vetf_net::protocol_id(),
    };
    let config = ClientNetcodeConfig {
        client_timeout_secs: if internet_id.is_some() { 45 } else { 5 },
        token_expire_secs: -1,
        ..default()
    };
    let netcode = match NetcodeClient::new(auth, config) {
        Ok(n) => n,
        Err(e) => {
            session.internet = None;
            return Err(format!("cannot create a connection: {e:?}"));
        }
    };
    commands.insert_resource(prediction_manager(&data.with_tick_hz(tick_hz)));
    let client = commands
        .spawn((
            Name::new("Client"),
            Client,
            ReplicationReceiver,
            Link::default(),
            LocalAddr(SocketAddr::new(Ipv4Addr::UNSPECIFIED.into(), 0)),
            PeerAddr(server_addr),
            netcode,
            UdpIo::default(),
        ))
        .id();
    commands.trigger(Connect { entity: client });
    session.role = Role::Client;
    session.client = Some(client);
    session.join_code = Some(address.to_string());
    session.status = Some(if internet_id.is_some() {
        "Connecting to internet host...".into()
    } else {
        format!("connecting to {server_addr}...")
    });
    Ok(())
}

/// Drop our connection to a host (a leave, or a rejoin at the host's tick rate): the disconnect goes out, the
/// link and its Iroh bridge are kept a moment for it, and the host's entities (players, the match) go: a stale
/// player would keep `Controlled`, and the next game's camera would follow it.
fn close_client(
    session: &mut Session,
    commands: &mut Commands,
    closing: &mut Closing,
    replicated: &Query<Entity, Or<(With<Replicate>, With<lightyear::prelude::client::Remote>)>>,
) {
    let bridge = session.internet.take();
    if let Some(client) = session.client.take() {
        commands.trigger(Disconnect { entity: client });
        if let Some(old) = closing.client.replace(client) {
            commands.entity(old).try_despawn();
        }
        closing.bridge = bridge;
        closing.left_s = 0.5;
    }
    for e in replicated {
        commands.entity(e).try_despawn();
    }
    // The level goes on the menu (`drop_level`); a rejoin drops it at once (it never leaves the connecting screen).
    session.role = Role::Offline;
}

/// Back on the menu: the game we left takes its level with it. Not at the leave itself: the state only changes on the
/// next frame, and until then the match's systems still run, several of them reading the level (playtest 2026-10-12:
/// STOP HOSTING closed the game; `showhome_kit::finish_kit_mips` found no level in the leave's own frame).
fn drop_level(mut commands: Commands) {
    commands.remove_resource::<CurrentLevel>();
    commands.remove_resource::<crate::showhome_v3::CurrentV3Preview>();
}

/// The host told us its tick rate as we connected: at another rate than ours it has no player for us, so we
/// join again at its rate. A host at a rate this build does not offer is left, with a message (the last resort).
fn follow_host_tick_rate(
    mut clients: Query<&mut MessageReceiver<TickRate>, With<Client>>,
    session: Res<Session>,
    data: Res<Data>,
    mut requests: MessageWriter<NetRequest>,
) {
    if session.role != Role::Client {
        return;
    }
    for mut rx in &mut clients {
        for rate in rx.receive() {
            let hz = rate.hz as u32;
            match host_rate_answer(&data, hz) {
                HostRate::Same => {}
                HostRate::Rejoin => {
                    info!("the host runs at {hz} Hz, we at {} Hz: joining again at {hz} Hz", data.net.tick_hz);
                    requests.write(NetRequest::Rejoin { tick_hz: hz });
                }
                HostRate::Unsupported => {
                    requests.write(NetRequest::Leave {
                        reason: Some(format!(
                            "The host runs the game at {hz} Hz, which this build cannot (it offers {}).",
                            rates_text(&data.net.tick_rates)
                        )),
                    });
                }
            }
        }
    }
}

/// What a client does with the host's tick rate.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HostRate {
    /// Ours: carry on.
    Same,
    /// Another rate this build offers: join again at it.
    Rejoin,
    /// A rate this build does not offer (a host with other data): leave with a message.
    Unsupported,
}

pub fn host_rate_answer(data: &GameData, host_hz: u32) -> HostRate {
    if host_hz == data.net.tick_hz {
        HostRate::Same
    } else if data.net.tick_rates.contains(&host_hz) {
        HostRate::Rejoin
    } else {
        HostRate::Unsupported
    }
}

/// "60 or 120 Hz".
pub fn rates_text(rates: &[u32]) -> String {
    let words: Vec<String> = rates.iter().map(|r| r.to_string()).collect();
    match words.split_last() {
        Some((last, rest)) if !rest.is_empty() => format!("{} or {last} Hz", rest.join(", ")),
        Some((last, _)) => format!("{last} Hz"),
        None => String::new(),
    }
}

/// A client draws other players `interpolation_snapshots` snapshot intervals behind the newest snapshot, at the
/// match's snapshot rate (it can change in the lobby); lightyear adds its jitter margin on top.
fn follow_snapshot_rate(
    session: Res<Session>,
    data: Res<Data>,
    matches: Query<&MatchState>,
    mut config: ResMut<lightyear::interpolation::timeline::InterpolationConfig>,
) {
    if session.role != Role::Client {
        return;
    }
    let hz = matches.iter().next().map_or(data.net.snapshot_hz, |m| m.snapshot_hz as u32);
    let delay = Duration::from_secs_f32(data.net.interpolation_delay_s(hz));
    if config.min_delay != delay || config.send_interval_ratio != 0.0 {
        info!("drawing other players {} ms behind ({hz} snapshots a second)", delay.as_millis());
        config.min_delay = delay;
        config.send_interval_ratio = 0.0;
    }
}

fn handle_requests(
    mut requests: MessageReader<NetRequest>,
    mut commands: Commands,
    mut session: ResMut<Session>,
    mut next: ResMut<NextState<AppState>>,
    data: Res<Data>,
    host: Res<HostSettings>,
    replicated: Query<Entity, Or<(With<Replicate>, With<lightyear::prelude::client::Remote>)>>,
    mut closing: ResMut<Closing>,
    gate: Option<Res<crate::social::FriendsGate>>,
    maps: Option<Res<crate::hub::maps::MapRegistry>>,
) {
    for req in requests.read() {
        match req {
            NetRequest::Host { .. } | NetRequest::HostOffline { .. } | NetRequest::Mission { .. } => {
                let offline = !matches!(req, NetRequest::Host { .. });
                let (map, lobby, mission) = match req {
                    NetRequest::Host { map, lobby } | NetRequest::HostOffline { map, lobby } => (map, *lobby, None),
                    NetRequest::Mission { id } => match crate::campaign::data().mission(id) {
                        Some(m) => (&m.map, false, Some(id.clone())),
                        None => {
                            session.status = Some(format!("There is no mission {id}"));
                            session.host_error = true;
                            continue;
                        }
                    },
                    _ => continue,
                };
                let access = if offline { JoinAccess::Offline } else { host.access };
                if session.role != Role::Offline {
                    continue;
                }
                let level = match crate::showhome_v3::load(map, &mut commands) {
                    Ok(level) => level,
                    Err(error) => {
                        session.status = Some(format!("Cannot load Showhome v3: {error}"));
                        session.host_error = true;
                        continue;
                    }
                };
                // The server wants a socket: alone, one on this machine only, at any free port (0).
                let (ip, port) = if offline { (Ipv4Addr::LOCALHOST, 0) } else { (Ipv4Addr::UNSPECIFIED, host.port) };
                if let Err(e) = check_port_free(port) {
                    warn!("{e}");
                    session.status = Some(e);
                    session.host_error = true;
                    continue;
                }
                let wanted = if mission.is_some() { vetf_net::MatchMode::Campaign } else { host.mode };
                let mode = crate::server::mode_for_map(map, wanted);
                // MAX PLAYERS within the mode's cap and the map's own (`maps.ron`).
                let map_cap = maps.as_ref().and_then(|r| r.map(map)).map_or(u32::MAX, |m| m.max_players.max(2));
                let max_players = hosted_players(&data, mode, host.max_players.min(map_cap));
                session.internet_error = None;
                if access.internet() {
                    // Friends only: a fresh, empty gate; the presence endpoint adds each friend who asks to join.
                    let gate = (access == JoinAccess::FriendsOnly)
                        .then(|| gate.as_ref().map(|g| g.fresh()).unwrap_or_default());
                    match Bridge::host_gated(port, netcode_max_clients(max_players), gate) {
                        Ok(bridge) => session.internet = Some(bridge),
                        Err(e) => {
                            session.status = Some(format!("Cannot start internet hosting: {e}"));
                            session.host_error = true;
                            continue;
                        }
                    }
                }
                let (tick_hz, snapshot_hz) = (host.tick_hz, host.snapshot_hz_in_play(&data));
                info!(
                    "hosting {} on UDP {port} for up to {max_players} players, {tick_hz} Hz, {snapshot_hz} snapshots/s",
                    level.name
                );
                // Before the server starts: the whole session runs at HOST GAME's tick rate.
                commands.queue(move |world: &mut World| apply_tick_rate(world, tick_hz));
                commands.insert_resource(CurrentLevel(Arc::new(level)));
                commands.insert_resource(ReplicationMetadata::new(crate::server::snapshot_interval(snapshot_hz)));
                // The lobby's seats can drop below the netcode's slots (a mode change): the seat check
                // denies joiners once the match is full.
                let free = if offline { 0 } else { netcode_max_clients(max_players) as u32 };
                let seats = crate::server::Seats::new(free);
                let server = commands
                    .spawn((
                        Name::new("Server"),
                        NetcodeServer::new(ServerNetcodeConfig {
                            protocol_id: vetf_net::protocol_id(),
                            private_key: vetf_net::PRIVATE_KEY,
                            max_clients: netcode_max_clients(max_players),
                            // Friends dial our LAN / public / VPN address, not 0.0.0.0.
                            server_addr_check: false,
                            connection_request_handler: Some(seats.check()),
                            ..default()
                        }),
                        LocalAddr(SocketAddr::new(ip.into(), port)),
                        ServerUdpIo::default(),
                    ))
                    .id();
                commands.insert_resource(seats);
                // Before the host's own client connects: its player spawns for this mode (the match entity
                // comes later in this queue).
                commands.insert_resource(crate::server::HostedMatch { mode, slots: max_players });
                let client = commands.spawn((Client, Name::new("HostClient"), LinkOf { server })).id();
                commands.trigger(Start { entity: server });
                commands.trigger(Connect { entity: client });
                let lan = if offline { None } else { local_ipv4() };
                let lan = lan.map(|ip| SocketAddr::V4(SocketAddrV4::new(ip, port)));
                session.role = Role::Host;
                session.server = Some(server);
                session.client = Some(client);
                session.lan_addr = lan;
                // An invite host gets its SL1 invite from the Iroh worker in a few seconds; Direct IP and
                // LAN-only hosts are joined at ip:port (see `invite::JoinInfo`).
                session.join_code = if access.internet() { None } else { lan.map(|a| a.to_string()) };
                session.status = None;
                session.host_error = false;
                session.lobby_name = Some(host.lobby_name_for(&session.local_name));
                session.access = access;
                if let Some(addr) = &session.join_code {
                    info!("friends join at {addr}");
                }
                let lobby_name = session.lobby_name.clone().unwrap_or_default();
                let rates = (tick_hz, snapshot_hz);
                crate::server::spawn_match(
                    &mut commands,
                    &data,
                    map,
                    mode,
                    lobby_name,
                    max_players,
                    lobby,
                    rates,
                    host.raid && mission.is_none(),
                );
                commands.insert_resource(crate::campaign::host::QuestAsk(mission));
                next.set(AppState::Connecting);
            }
            NetRequest::Join { .. } | NetRequest::JoinFriend { .. } => {
                if session.role != Role::Offline {
                    continue;
                }
                session.host_error = false;
                let (address, key) = match req {
                    NetRequest::JoinFriend { address, key } => (address, Some(iroh::SecretKey::from_bytes(key))),
                    NetRequest::Join { address } => (address, None),
                    _ => continue,
                };
                // At the rate we last played at (the default, or the last host's): a host at another rate
                // tells us its rate and we join again at it (`follow_host_tick_rate`).
                match start_join(address, key, data.net.tick_hz, &data, &mut session, &mut commands) {
                    Ok(()) => next.set(AppState::Connecting),
                    Err(e) => session.status = Some(e),
                }
            }
            NetRequest::Rejoin { tick_hz } => {
                if session.role != Role::Client {
                    continue;
                }
                let Some(address) = session.join_code.clone() else { continue };
                let key = session.join_key.clone();
                close_client(&mut session, &mut commands, &mut closing, &replicated);
                // Still on the connecting screen (no match systems run): the old level goes at once.
                commands.remove_resource::<CurrentLevel>();
                commands.remove_resource::<crate::showhome_v3::CurrentV3Preview>();
                let hz = *tick_hz;
                commands.queue(move |world: &mut World| apply_tick_rate(world, hz));
                // Still connecting: the screen says why it takes a moment longer.
                match start_join(&address, key, hz, &data, &mut session, &mut commands) {
                    Ok(()) => session.status = Some(format!("The host plays at {hz} Hz: joining at {hz} Hz...")),
                    Err(e) => {
                        session.status = Some(e);
                        session.role = Role::Offline;
                        session.join_code = None;
                        next.set(AppState::MainMenu);
                    }
                }
            }
            NetRequest::Leave { reason } => {
                session.internet_error = None;
                if let Some(server) = session.server.take() {
                    commands.trigger(Stop { entity: server });
                    commands.entity(server).try_despawn();
                }
                if session.role == Role::Client {
                    // Keep the link (and Iroh bridge) a moment so the disconnect packets reach the host.
                    // Otherwise it only notices at the timeout, with our player left standing there.
                    close_client(&mut session, &mut commands, &mut closing, &replicated);
                } else {
                    session.internet = None;
                    if let Some(client) = session.client.take() {
                        commands.entity(client).try_despawn();
                    }
                    // Players and the match state of the game we left. A stale player would keep `Controlled`,
                    // and the next game's camera would follow it.
                    for e in &replicated {
                        commands.entity(e).try_despawn();
                    }
                    // The level goes once the menu is up (`drop_level`): this frame's match systems still read it.
                }
                // A session's mode and seats never reach the next one.
                commands.remove_resource::<crate::server::HostedMatch>();
                commands.remove_resource::<crate::server::Seats>();
                session.role = Role::Offline;
                session.join_code = None;
                session.join_key = None;
                session.lobby_name = None;
                session.status = reason.clone();
                session.host_error = false;
                next.set(AppState::MainMenu);
            }
        }
    }
}

/// A game played alone stands still under the ESC menu (and what opens from it): virtual time stops, and the
/// simulation's fixed ticks with it. A game others can be in never does.
fn pause_alone(session: Res<Session>, screens: Option<Res<crate::screens::Screens>>, mut time: ResMut<Time<Virtual>>) {
    let still = session.alone() && screens.is_some_and(|s| s.contains(crate::screens::Screen::Esc));
    if time.is_paused() != still {
        if still { time.pause() } else { time.unpause() }
    }
}

/// A connection we just left, kept until its disconnect packets are out.
#[derive(Resource, Default)]
struct Closing {
    client: Option<Entity>,
    bridge: Option<Bridge>,
    left_s: f32,
}

fn finish_closing(mut closing: ResMut<Closing>, time: Res<Time>, mut commands: Commands) {
    if closing.client.is_none() {
        return;
    }
    closing.left_s -= time.delta_secs();
    if closing.left_s <= 0.0 {
        if let Some(client) = closing.client.take() {
            commands.entity(client).try_despawn();
        }
        closing.bridge = None;
    }
}

/// A connected client (remote or the host's own) introduces itself.
fn on_client_connected(
    trigger: On<Add, Connected>,
    mut senders: Query<&mut MessageSender<Hello>, With<Client>>,
    session: Res<Session>,
    data: Res<Data>,
    active: Option<Res<crate::loadout::ActiveLoadout>>,
    cli: Res<Cli>,
) {
    let Ok(mut sender) = senders.get_mut(trigger.entity) else { return };
    let loadout = active.map(|a| a.0.clone()).unwrap_or_else(|| crate::config::loadout_choice(&cli, &data));
    info!("asking for loadout {loadout:?}");
    sender.send::<ReliableChannel>(Hello {
        name: session.local_name.clone(),
        loadout,
        data_fingerprint: data.fingerprint,
    });
    info!("connected; sent hello");
}

/// Our connection to a host dropped (or never came up): back to the menu.
fn on_client_disconnected(
    trigger: On<Add, Disconnected>,
    clients: Query<&Disconnected, With<Client>>,
    session: Res<Session>,
    mut requests: MessageWriter<NetRequest>,
) {
    if session.role != Role::Client || session.client != Some(trigger.entity) {
        return;
    }
    let Ok(d) = clients.get(trigger.entity) else { return };
    // `Disconnected` is also inserted once at spawn (reason Unknown) before connecting.
    if matches!(d.reason, DisconnectedReason::Unknown | DisconnectedReason::UserRequested(_)) {
        return;
    }
    warn!("disconnected: {:?}", d.reason);
    requests.write(NetRequest::Leave { reason: Some(disconnect_text(&d.reason)) });
}

/// Why we are back on the menu, as JOIN GAME shows it.
pub fn disconnect_text(reason: &DisconnectedReason) -> String {
    match reason {
        DisconnectedReason::TransportError(e) if e.contains("TimedOut") => {
            "No answer from the host (timed out). Check the code, and that the host's UDP port is reachable.".into()
        }
        // The host's seat check (`server::Seats`): every seat of its lobby is taken.
        DisconnectedReason::TransportError(e) if e.contains("Denied") => "The host's lobby is full.".into(),
        DisconnectedReason::ByPeer(Some(r)) => format!("The host closed the connection: {r}."),
        DisconnectedReason::ByPeer(None) => "The host closed the connection.".into(),
        DisconnectedReason::LinkFailed(r) => format!("Connection lost ({r})."),
        DisconnectedReason::TransportError(e) => format!("Connection error ({e})."),
        other => format!("Disconnected ({other})."),
    }
}

/// Set when a client reaches the match; [`record_recent`] then adds the game to `recent.ron`.
#[derive(Resource, Debug, Default)]
struct RecentPending {
    armed: bool,
    waited_s: f32,
}

fn arm_recent(session: Res<Session>, mut pending: ResMut<RecentPending>) {
    *pending = RecentPending { armed: session.role == Role::Client, waited_s: 0.0 };
}

/// After joining a game, remember it in RECENT (once the match state is in; the host's name may take a
/// moment longer to replicate).
fn record_recent(
    mut pending: ResMut<RecentPending>,
    session: Res<Session>,
    data: Res<Data>,
    matches: Query<&MatchState>,
    players: Query<(&PlayerId, &PlayerInfo)>,
    mut recent: ResMut<RecentServers>,
    time: Res<Time>,
) {
    if !pending.armed {
        return;
    }
    pending.waited_s += time.delta_secs();
    let Some(m) = matches.iter().next() else { return };
    let host = players.iter().find(|(id, _)| id.0 == 0).map(|(_, info)| info.name.clone());
    if host.is_none() && pending.waited_s < 3.0 {
        return;
    }
    pending.armed = false;
    let Some((address, by_ip)) = session.join_code.as_deref().and_then(|t| canonical_join_text(t, data.net.port))
    else {
        return;
    };
    let last_joined =
        std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or_default();
    recent.record(RecentServer {
        name: default_lobby_name(host.as_deref().unwrap_or("HOST")),
        map: m.map.clone(),
        mode: Some(m.mode),
        address,
        by_ip,
        last_joined,
    });
    if let Err(e) = crate::user_config::save(RecentServers::FILE, &*recent) {
        warn!("cannot save recent games: {e}");
    }
}

/// The machine's LAN address (no packets are sent: connecting a UDP socket only picks a route).
pub fn local_ipv4() -> Option<Ipv4Addr> {
    let sock = UdpSocket::bind("0.0.0.0:0").ok()?;
    sock.connect("8.8.8.8:80").ok()?;
    match sock.local_addr().ok()? {
        SocketAddr::V4(a) if !a.ip().is_unspecified() => Some(*a.ip()),
        _ => Some(Ipv4Addr::LOCALHOST),
    }
}

fn random_client_id() -> u64 {
    let nanos = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_nanos()).unwrap_or(0);
    // Never 0: that is the host's id.
    vetf_sim::rng::SplitMix::from_parts(&[nanos as u64, std::process::id() as u64]).next_u64().max(1)
}

/// Network work stays off the render thread; only lifecycle events cross into Bevy.
fn poll_internet(mut session: ResMut<Session>, mut requests: MessageWriter<NetRequest>) {
    while let Some(event) = session.internet.as_ref().and_then(Bridge::poll) {
        match event {
            InternetEvent::Ready(invite) => {
                info!("Internet invite: {invite}");
                session.join_code = Some(invite);
            }
            InternetEvent::Failed(error) => {
                warn!("{error}");
                if session.role == Role::Host {
                    session.internet_error = Some(error);
                    session.internet = None;
                } else {
                    let reason = if iroh_transport::is_friends_only_refusal(&error) {
                        "This game is friends only: the host must add you as a friend, then join from FRIENDS."
                            .to_string()
                    } else {
                        error
                    };
                    requests.write(NetRequest::Leave { reason: Some(reason) });
                }
                break;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_quest_from_the_command_line_starts_as_from_the_menu() {
        let quest = Cli {
            host: Some("harbour_front".into()),
            live: true,
            offline: true,
            mission: Some("q1_nobody_home".into()),
            ..Cli::default()
        };
        assert!(matches!(start_request(&quest), Some(NetRequest::Mission { id }) if id == "q1_nobody_home"));
        let alone = Cli { mission: None, ..quest.clone() };
        assert!(matches!(start_request(&alone), Some(NetRequest::HostOffline { lobby: false, .. })));
        let hosted = Cli { offline: false, ..quest };
        assert!(matches!(start_request(&hosted), Some(NetRequest::Host { lobby: false, .. })));
        assert!(start_request(&Cli::default()).is_none());
    }

    #[test]
    fn host_settings_follow_the_data() {
        let d = GameData::embedded();
        let cap = max_players_cap(&d);
        assert_eq!(cap % 2, 0, "teams of equal size");
        assert!(cap <= d.rules.tdm.max_players && cap <= d.net.max_remote_clients + 1);
        let h = HostSettings::new(&d, None);
        assert_eq!((h.port, h.max_players), (d.net.port, cap));
        assert_eq!(h.mode, vetf_net::MatchMode::Tdm, "team deathmatch unless HOST GAME or --mode says otherwise");
        // Free-for-all seats its own number (8), and need not be even.
        let ffa = max_players_cap_for(&d, vetf_net::MatchMode::Ffa);
        assert_eq!(ffa, d.rules.ffa.max_players.min(d.net.max_remote_clients + 1));
        assert!(ffa <= cap);
        assert_eq!(HostSettings::new(&d, Some(50000)).port, 50000, "--port overrides net.ron");
        // The host plays over a local link: a 10-player game takes 9 netcode slots.
        assert_eq!(netcode_max_clients(10), 9);
        assert_eq!(netcode_max_clients(2), 1);
        // MAX PLAYERS as picked, within the mode's cap (even for teams): 7 from free-for-all opens a 6-seat
        // team deathmatch; 10 opens an 8-seat free-for-all.
        assert_eq!(hosted_players(&d, vetf_net::MatchMode::Tdm, 7), 6);
        assert_eq!(hosted_players(&d, vetf_net::MatchMode::Ffa, 10), ffa);
        assert_eq!(hosted_players(&d, vetf_net::MatchMode::Tdm, 0), 2);
        assert_eq!(hosted_players(&d, vetf_net::MatchMode::Range, 10), 10);
    }

    /// A session's tick rate reaches everything that counts ticks: the data the simulation reads, Bevy's fixed
    /// step, lightyear's tick and the input redundancy (seconds in `net.ron`, ticks on the wire). As the game
    /// starts, at `net.ron`'s default; a host or a joiner switches before it connects.
    #[test]
    fn a_session_runs_everything_at_its_tick_rate() {
        use lightyear::prelude::client::ClientPlugins;
        use lightyear::prelude::server::ServerPlugins;
        let d = GameData::embedded();
        let tick = Duration::from_secs_f64(1.0 / d.net.tick_hz as f64);
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, bevy::state::app::StatesPlugin));
        app.add_plugins((ServerPlugins { tick_duration: tick }, ClientPlugins { tick_duration: tick }));
        app.add_plugins(vetf_net::ProtocolPlugin { input_redundancy: d.net.input_redundancy_ticks() });
        app.insert_resource(Data(Arc::new(d.clone())));
        app.finish();
        app.cleanup();
        let rates = |app: &App| {
            let w = app.world();
            (
                w.resource::<Data>().net.tick_hz,
                w.resource::<lightyear::core::tick::TickDuration>().0,
                w.resource::<Time<Fixed>>().timestep(),
                w.resource::<lightyear::prelude::input::InputConfig<PlayerInput>>().packet_redundancy,
            )
        };
        let at = |hz: u32, redundancy: u16| {
            let step = Duration::from_secs_f64(1.0 / hz as f64);
            (hz, step, step, redundancy)
        };
        assert_eq!(d.net.tick_hz, 120, "120 Hz unless the host picks 60");
        assert_eq!(rates(&app), at(120, 20));
        apply_tick_rate(app.world_mut(), 60);
        assert_eq!(rates(&app), at(60, 10), "10 ticks of inputs at 60 Hz, 20 at 120: the same 1/6 s");
        assert_eq!(app.world().resource::<Data>().fingerprint, d.fingerprint, "the same numbers as the host's");
        apply_tick_rate(app.world_mut(), 120);
        assert_eq!(rates(&app), at(120, 20));
        // The rollback window is the same time at both rates too.
        assert_eq!(prediction_manager(&d.with_tick_hz(60)).rollback_policy.max_rollback_ticks, 20);
        assert_eq!(prediction_manager(&d).rollback_policy.max_rollback_ticks, 40);
    }

    /// A client at another rate than its host's joins again at the host's; a rate this build does not offer is
    /// the last resort, a message on the menu.
    #[test]
    fn a_client_follows_its_hosts_tick_rate() {
        let d = GameData::embedded();
        assert_eq!(host_rate_answer(&d, d.net.tick_hz), HostRate::Same);
        assert_eq!(host_rate_answer(&d, 60), HostRate::Rejoin);
        assert_eq!(host_rate_answer(&d.with_tick_hz(60), 120), HostRate::Rejoin);
        assert_eq!(host_rate_answer(&d, 30), HostRate::Unsupported);
        assert_eq!(rates_text(&d.net.tick_rates), "60 or 120 Hz");
        assert_eq!(rates_text(&[60]), "60 Hz");
    }

    /// Remote players are drawn about two snapshot intervals behind (lightyear adds its jitter margin): 33 ms at
    /// 60 snapshots, never under `interpolation_min_ms`.
    #[test]
    fn the_interpolation_delay_follows_the_snapshot_rate() {
        let d = GameData::embedded();
        let ms = |hz| (d.net.interpolation_delay_s(hz) * 1000.0).round() as u32;
        assert_eq!((ms(30), ms(60), ms(120)), (67, 33, 25));
        let h = HostSettings::new(&d, None);
        assert_eq!((h.tick_hz, h.snapshot_hz), (120, 60));
    }

    #[test]
    fn lobby_names_default_to_the_players_game() {
        let mut h = HostSettings::new(&GameData::embedded(), None);
        assert_eq!(h.lobby_name_for("ash"), "ASH'S GAME");
        h.lobby_name = "  Range night ".into();
        assert_eq!(h.lobby_name_for("ash"), "Range night");
        h.lobby_name = "x".repeat(40);
        assert_eq!(h.lobby_name_for("ash").len(), HostSettings::LOBBY_NAME_MAX);
    }

    #[test]
    fn host_ports_are_digits_from_1024() {
        assert_eq!(parse_host_port("47820"), Some(47820));
        assert_eq!(parse_host_port(" 1024 "), Some(1024));
        assert_eq!(parse_host_port("1023"), None);
        assert_eq!(parse_host_port("65536"), None);
        assert_eq!(parse_host_port("4782a"), None);
        assert_eq!(parse_host_port(""), None);
        assert_eq!(parse_host_port("000047820"), None, "at most five digits");
    }

    #[test]
    fn a_busy_port_is_reported_before_hosting() {
        let taken = UdpSocket::bind("0.0.0.0:0").unwrap();
        let port = taken.local_addr().unwrap().port();
        let err = check_port_free(port).unwrap_err();
        assert!(err.contains(&port.to_string()), "{err}");
        drop(taken);
        assert!(check_port_free(port).is_ok());
    }

    #[test]
    fn lan_addresses_and_join_texts() {
        for ip in ["192.168.1.40", "10.0.0.2", "172.20.1.1", "100.64.12.7", "127.0.0.1"] {
            assert!(is_lan_ip(ip.parse().unwrap()), "{ip}");
        }
        for ip in ["8.8.8.8", "100.128.0.1", "172.32.0.1"] {
            assert!(!is_lan_ip(ip.parse().unwrap()), "{ip}");
        }
        let addr = SocketAddrV4::new(Ipv4Addr::new(192, 168, 1, 40), 47820);
        let code = JoinCode::encode(addr);
        assert_eq!(canonical_join_text(&code.to_lowercase().replace('-', ""), 47820), Some((code, false)));
        assert_eq!(canonical_join_text("192.168.1.40", 47820), Some(("192.168.1.40:47820".into(), true)));
        assert_eq!(canonical_join_text("nope", 47820), None);
        let invite = iroh_transport::invite(iroh::SecretKey::from_bytes(&[8; 32]).public());
        assert_eq!(canonical_join_text(&invite.to_lowercase(), 47820), Some((invite, false)));
    }

    #[test]
    fn disconnect_reasons_read_as_sentences() {
        let t = disconnect_text(&DisconnectedReason::TransportError("ConnectionRequestTimedOut".into()));
        assert!(t.starts_with("No answer from the host"), "{t}");
        assert_eq!(disconnect_text(&DisconnectedReason::ByPeer(None)), "The host closed the connection.");
        assert!(disconnect_text(&DisconnectedReason::TransportError("x".into())).contains("(x)"));
        // netcode's state when the host's seat check said "server full"
        let full = disconnect_text(&DisconnectedReason::TransportError("ConnectionDenied".into()));
        assert_eq!(full, "The host's lobby is full.");
    }
}
