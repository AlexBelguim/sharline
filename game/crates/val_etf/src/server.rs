//! Host authority: player spawns, the authoritative simulation, shot-claim validation, damage, deaths,
//! respawns and the match rules (team deathmatch and free-for-all). Runs only while hosting.

use crate::config::{Cli, CurrentLevel, Data};
use crate::net::{Role, Session};
use crate::render::muzzle_flash::MuzzleFlash;
use crate::shared::{LocalPlayerEvents, LocalShot, SimSystems};
use bevy::prelude::*;
use lightyear::prelude::input::native::ActionState;
use lightyear::prelude::server::*;
use lightyear::prelude::*;
use std::collections::VecDeque;
use std::sync::Arc;
use std::sync::atomic::{AtomicU32, Ordering};
use vetf_net::*;
use vetf_sim::GameData;
use vetf_sim::Zone;
use vetf_sim::combat::{HaloState, Health, PelletLanded, resolve_pellets};
use vetf_sim::data::{Ruleset, Variant};
use vetf_sim::gear::{gear_budget, loadout_cost};
use vetf_sim::hitbox::{FiredShot, Pose, PoseHistory, Verdict, validate_claim, validate_pellets};
use vetf_sim::input::view_dir;
use vetf_sim::items::{self, ItemState};
use vetf_sim::level::{Level, SpawnPoint, Team};
use vetf_sim::movement::MoveState;
use vetf_sim::player::{self, Loadout, Wounds};
use vetf_sim::spawn_pick;
use vetf_sim::streak;
use vetf_sim::weapon::{
    MAX_MAGS, WeaponLoadout, WeaponSlot, WeaponState, pellet_pattern, shot_direction, shot_dirs, shot_seed,
};

pub struct ServerPlugin;

impl Plugin for ServerPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<PendingClaims>()
            .init_resource::<crate::bots::BotRequests>()
            .add_message::<PlayerDied>()
            .add_message::<FeedOut>()
            .add_message::<StreakOut>()
            .add_message::<crate::throwables::ThrowLaunched>()
            .add_message::<crate::throwables::KnifeSlashed>()
            .add_message::<crate::frames::swipe::ClawSwiped>()
            .add_message::<crate::interact::InteractPressed>()
            .add_message::<crate::glass::PaneBroke>()
            .init_resource::<crate::interact::HostPickups>()
            .init_resource::<crate::throwables::HostThrows>()
            .add_observer(on_new_link)
            .add_observer(on_link_connected)
            .add_observer(on_link_lost)
            .add_systems(
                Update,
                (
                    receive_hellos,
                    receive_loadout_updates,
                    receive_lobby_actions,
                    receive_claims,
                    receive_respawn_requests,
                    demo_wounds,
                    demo_kill,
                    measure_ping,
                    count_seats,
                    announce_tick_rate,
                    follow_snapshot_rate,
                )
                    .run_if(is_hosting),
            )
            .add_systems(FixedUpdate, simulate_authoritative.in_set(SimSystems::Simulate).run_if(is_hosting))
            .add_systems(
                FixedUpdate,
                (
                    resolve_claims,
                    crate::throwables::host_step,
                    crate::frames::swipe::host_swipes,
                    handle_deaths,
                    send_kill_feed,
                    send_streak_news,
                    send_recaps,
                    sync_teams,
                    respawn_players,
                    run_match,
                    deal_agents,
                    stamp_raid_clock,
                )
                    .chain()
                    .in_set(SimSystems::Resolve)
                    .run_if(is_hosting),
            );
    }
}

/// Each player's ping, from their link's round-trip time, twice a second (the host's own player has none).
fn measure_ping(
    time: Res<Time>,
    mut next: Local<f32>,
    links: Query<&lightyear::prelude::Link>,
    mut players: Query<(&ServerPlayer, &mut PlayerNet)>,
) {
    if time.elapsed_secs() < *next {
        return;
    }
    *next = time.elapsed_secs() + 0.5;
    for (p, mut net) in &mut players {
        let ms = if p.peer.is_local() { 0 } else { links.get(p.link).map_or(0, |l| l.stats.rtt.as_millis()) };
        net.set_if_neq(PlayerNet { ping_ms: ms.min(u16::MAX as u128) as u16, ..*net });
    }
}

pub fn is_hosting(session: Res<Session>) -> bool {
    session.role == Role::Host
}

/// Host-only bookkeeping on each player entity (never replicated).
#[derive(Component)]
pub struct ServerPlayer {
    pub link: Entity,
    pub peer: PeerId,
    pub history: PoseHistory,
    pub shots: VecDeque<FiredShot>,
    pub choice: Option<LoadoutChoice>,
    /// The player's pick for a variant's own gun (SKYSHOT's optic), kept apart from `choice`.
    pub variant_pick: Option<LoadoutChoice>,
    /// Who last damaged this player (kill credit for bleeding out).
    pub last_attacker: Option<Entity>,
    /// When this player reached their kill count (a host-wide kill number; lower is earlier): breaks a
    /// free-for-all tie on kills and deaths. Meaningless while they have no kills.
    pub kill_seq: u64,
    /// The damage this life took and dealt, for the death screen's recap (cleared at each spawn).
    pub life: LifeLog,
    /// While dead: who killed them (`None`: a fall, the level) and the zone of the killing hit.
    pub death: Option<(Option<u64>, Option<Zone>)>,
    /// A recap of this life is to be sent (they died, or a shot they fired before dying landed since).
    pub recap_due: bool,
    /// The player pressed RESPAWN on the death screen.
    pub respawn_asked: bool,
    /// The last shot that hurt this player came through a wall (bullet penetration): a kill by it is tagged THROUGH
    /// WALL in the kill feed.
    pub shot_through_wall: bool,
}

impl ServerPlayer {
    pub fn new(link: Entity, peer: PeerId) -> Self {
        Self {
            link,
            peer,
            history: PoseHistory::default(),
            shots: VecDeque::new(),
            choice: None,
            variant_pick: None,
            last_attacker: None,
            kill_seq: 0,
            life: LifeLog::default(),
            death: None,
            recap_due: false,
            respawn_asked: false,
            shot_through_wall: false,
        }
    }
}

/// What the host set up in HOST GAME: the mode before the match entity exists (the host's own player
/// connects first: `net::handle_requests` inserts this before it), kept in step with the lobby's mode, and
/// the player slots the netcode was opened with (MAX PLAYERS), so a mode change in the lobby never promises
/// more seats than that. Removed when the session ends.
#[derive(Resource, Debug, Clone, Copy, PartialEq)]
pub struct HostedMatch {
    pub mode: MatchMode,
    pub slots: u32,
}

/// Seats left for players joining over the network, shared with the netcode server's connection-request
/// handler ([`SeatCheck`]): the match's MAX PLAYERS (which a lobby mode change can lower) minus the players
/// in it, recounted every frame by [`count_seats`]. Test bots do not count: a bot gives up its seat to a
/// joiner (`bots::seat_joiner`). A lobby full of players denies new joiners with "server full".
#[derive(Resource, Debug, Clone, Default)]
pub struct Seats(pub Arc<AtomicU32>);

impl Seats {
    pub fn new(free: u32) -> Self {
        Self(Arc::new(AtomicU32::new(free)))
    }

    pub fn free(&self) -> u32 {
        self.0.load(Ordering::Relaxed)
    }

    /// The handler to give the netcode server.
    pub fn check(&self) -> Arc<SeatCheck> {
        Arc::new(SeatCheck(self.0.clone()))
    }
}

/// Free seats in a match of `max_players` with `players` in it (the host included).
pub fn free_seats(max_players: u32, players: usize) -> u32 {
    max_players.saturating_sub(players as u32)
}

/// The netcode server's gate: a connection request finds the lobby full, or not.
#[derive(Debug)]
pub struct SeatCheck(Arc<AtomicU32>);

impl lightyear::connection::shared::ConnectionRequestHandler for SeatCheck {
    fn handle_request(&self, _client: PeerId) -> Option<lightyear::connection::shared::DeniedReason> {
        (self.0.load(Ordering::Relaxed) == 0).then_some(lightyear::connection::shared::DeniedReason::ServerFull)
    }
}

/// Keep [`Seats`] in step with the match (its seats follow the lobby's mode) and the players in it (bots
/// leave when someone joins, so they hold no seat here).
fn count_seats(
    seats: Option<Res<Seats>>,
    session: Option<Res<Session>>,
    matches: Query<&MatchState>,
    players: Query<(), (With<ServerPlayer>, Without<crate::bots::Bot>)>,
) {
    let (Some(seats), Some(m)) = (seats, matches.iter().next()) else { return };
    // a game played alone has none, whatever its lobby holds
    let alone = session.is_some_and(|s| s.alone());
    let free = if alone { 0 } else { free_seats(m.max_players, players.iter().count()) };
    if seats.free() != free {
        seats.0.store(free, Ordering::Relaxed);
    }
}

/// Can a player of team `a` hurt one of team `b`? Players without a team (free-for-all, the gun range)
/// are everyone's enemy.
pub fn hostile(a: Option<Team>, b: Option<Team>) -> bool {
    a.is_none() || b.is_none() || a != b
}

#[derive(Message, Debug, Clone, Copy)]
pub struct PlayerDied {
    pub victim: Entity,
    pub killer: Option<Entity>,
    pub zone: Option<Zone>,
    /// What killed them: a shot, or a non-player source (a fall, the level, bleeding, later fire).
    pub cause: DeathCause,
}

/// A kill feed line the host decided on (`handle_deaths`), on its way to every client (`send_kill_feed`).
#[derive(Message, Debug, Clone, PartialEq)]
pub struct FeedOut(pub KillFeed);

/// Kill streak news the host decided on (`handle_deaths`), on its way to every client (`send_streak_news`).
#[derive(Message, Debug, Clone, Copy, PartialEq)]
pub struct StreakOut(pub StreakNews);

pub(crate) struct PendingClaim {
    link: Entity,
    claim: ShotClaim,
    age: u32,
}

#[derive(Resource, Default)]
pub(crate) struct PendingClaims(Vec<PendingClaim>);

impl PendingClaims {
    /// Take out the claims `pick` wants (a range drill target's: `range::host`), each with its link and age.
    pub(crate) fn take_where(&mut self, pick: impl Fn(&ShotClaim) -> bool) -> Vec<(Entity, ShotClaim, u32)> {
        let (taken, keep): (Vec<_>, Vec<_>) = std::mem::take(&mut self.0).into_iter().partition(|p| pick(&p.claim));
        self.0 = keep;
        taken.into_iter().map(|p| (p.link, p.claim, p.age)).collect()
    }

    /// Put a claim back to wait for its shot (`age` ticks old).
    pub(crate) fn put_back(&mut self, link: Entity, claim: ShotClaim, age: u32) {
        self.0.push(PendingClaim { link, claim, age });
    }
}

/// Seconds between the end of a match and the next one.
const INTERMISSION_S: f32 = 8.0;

/// The mode a game on `map` plays: a gun range (The Yard, the fjord range) is always the range, whatever HOST GAME's
/// mode says.
pub fn mode_for_map(map: &str, mode: MatchMode) -> MatchMode {
    if vetf_sim::maps::is_gun_range(map) {
        return MatchMode::Range;
    }
    // FRONTLINE needs the map's chain of posts (`frontline.ron`); anywhere else it would never end.
    if mode.is_frontline() && !crate::frontline::playable_on(map) {
        error!(
            "FRONTLINE cannot be played on {map}: frontline.ron has no chain of posts for it (it is made for harbour_front); playing team deathmatch instead"
        );
        return MatchMode::Tdm;
    }
    // The campaign needs a mission on the map (`campaign/missions/`).
    if mode.is_campaign() && !crate::campaign::playable_on(map) {
        error!("no campaign mission plays on {map} (NIGHT SHIFT is on harbour_yard); playing team deathmatch instead");
        return MatchMode::Tdm;
    }
    mode
}

/// The match entity. A deathmatch (team or free-for-all) starts in the lobby unless `lobby` is false
/// (`--live`); the range is always live, whatever `mode` asks for. [`HostedMatch`] is the caller's (it must
/// exist before the host's own client connects). `tick_hz` and `snapshot_hz` are HOST GAME's rates.
pub fn spawn_match(
    commands: &mut Commands,
    data: &GameData,
    map: &str,
    mode: MatchMode,
    lobby_name: String,
    max_players: u32,
    lobby: bool,
    (tick_hz, snapshot_hz): (u32, u32),
    raid: bool,
) {
    let mode = mode_for_map(map, mode);
    let rules = data.rules.deathmatch(mode);
    let mut settings = crate::royale::mode_settings(data, mode);
    if raid && matches!(mode, MatchMode::Tdm | MatchMode::Ffa) {
        vetf_sim::raid::data::RaidData::get().setup.apply(&mut settings);
    }
    commands.spawn((
        Name::new("Match"),
        MatchState {
            mode,
            map: map.to_lowercase(),
            score_a: 0,
            score_b: 0,
            score_limit: rules.score_limit,
            time_left_s: settings.time_limit_s,
            phase: if lobby && mode.has_lobby() { MatchPhase::Lobby } else { MatchPhase::Live },
            lobby_name,
            max_players: mode_max_players(data, mode, max_players),
            rules: data.rules.rulesets.get(mode),
            // The estimate until the host picks EXACT in the lobby (user direction 2026-10-09).
            mag_check: Default::default(),
            tick_hz: tick_hz as u16,
            snapshot_hz: data.net.snapshot_hz_for(tick_hz, snapshot_hz) as u16,
            settings,
        },
        // The raid clock: stamped when the match goes live (`stamp_raid_clock`); replicated with the match.
        vetf_net::MatchClock::default(),
        Replicate::to_clients(NetworkTarget::All),
        // A session that ends must not leave its mode and rules to the next one.
        DespawnOnEnter(crate::AppState::MainMenu),
    ));
}

/// A mode's seats for a game hosted with `slots` players: the mode's limit (`rules.ron`) and the slots,
/// even in team deathmatch (teams of equal size), at least 2.
pub fn mode_max_players(data: &GameData, mode: MatchMode, slots: u32) -> u32 {
    // The campaign: the squad (`campaign.ron` `players`); its enemies take the other seats (`campaign::host`).
    if mode.is_campaign() {
        return slots.min(crate::campaign::data().campaign.players.max as u32).max(1);
    }
    let n = slots.min(data.rules.deathmatch(mode).max_players);
    let n = if mode.has_teams() { n - n % 2 } else { n };
    n.max(2)
}

/// Every new link (remote clients and the host's own) needs a replication sender.
fn on_new_link(trigger: On<Add, LinkOf>, mut commands: Commands) {
    commands.entity(trigger.entity).insert(ReplicationSender);
}

/// A client left (or timed out): remove their player, or it stays in the match as a ghost replaying its
/// last input.
fn on_link_lost(trigger: On<Remove, Connected>, players: Query<(Entity, &ServerPlayer)>, mut commands: Commands) {
    for (e, p) in &players {
        if p.link == trigger.entity {
            info!("removing player {e} (link {} disconnected)", trigger.entity);
            commands.entity(e).try_despawn();
        }
    }
}

/// A client finished connecting: give them a player. In a full lobby or match a test bot gives up its seat
/// for them (`bots::seat_joiner`); despawning it takes it off everyone's lobby list and scoreboard.
#[allow(clippy::too_many_arguments)]
pub(crate) fn on_link_connected(
    trigger: On<Add, Connected>,
    links: Query<&RemoteId, With<ClientOf>>,
    players: Query<(Entity, &PlayerInfo, &PlayerMove, &Vitals, Option<&crate::bots::Bot>)>,
    matches: Query<&MatchState>,
    hosted: Option<Res<HostedMatch>>,
    session: Res<Session>,
    data: Res<Data>,
    level: Option<Res<CurrentLevel>>,
    mut commands: Commands,
) {
    if session.role != Role::Host {
        return;
    }
    let (Ok(remote), Some(level)) = (links.get(trigger.entity), level) else { return };
    let peer = remote.0;
    // A client at another tick rate gets no seat: `announce_tick_rate` tells it the host's, and it reconnects at
    // that rate (a 60 and a 120 Hz player never share a match).
    if let Some(hz) = joiner_tick_hz(peer)
        && hz != data.net.tick_hz
    {
        info!("{peer:?} runs at {hz} Hz, the host at {} Hz: it reconnects at the host's rate", data.net.tick_hz);
        return;
    }
    // The match entity may not exist yet when the host's own client connects: HOST GAME's mode decides.
    let mode = matches
        .iter()
        .next()
        .map(|m| m.mode)
        .or(hosted.map(|h| h.mode))
        .unwrap_or(if vetf_sim::maps::is_gun_range(&level.name) { MatchMode::Range } else { MatchMode::Tdm });
    // The campaign's enemies hold no seat (the squad's seats are the match's).
    let taken: Vec<(Entity, crate::bots::Seat)> = players
        .iter()
        .filter(|(_, i, ..)| !(mode.is_campaign() && i.team == Some(Team::B)))
        .map(|(e, i, .., bot)| (e, crate::bots::Seat { team: i.team, bot: bot.map(|b| b.added) }))
        .collect();
    let seats: Vec<crate::bots::Seat> = taken.iter().map(|(_, s)| *s).collect();
    // The host's own client always gets a seat (it connects first); others need a free one, or a bot's.
    let max = matches.iter().next().map(|m| m.max_players).filter(|_| !peer.is_local()).unwrap_or(u32::MAX);
    // Also the backstop to the netcode seat check (`Seats`): two joiners racing for the last seat.
    let Some(seat) = crate::bots::seat_joiner(max, mode.has_teams(), &seats) else {
        warn!("{peer:?} connected to a full lobby ({max} seats): no player for them");
        return;
    };
    let gone = seat.evict.map(|i| taken[i].0);
    if let Some(bot) = gone {
        info!("a bot gives up its seat for {peer:?}");
        commands.entity(bot).despawn();
    }
    // The campaign: every player joins the squad.
    let team = if mode.is_campaign() { Some(Team::A) } else { seat.team };
    let enemies: Vec<Vec3> = players
        .iter()
        .filter(|(e, ..)| Some(*e) != gone)
        .filter(|(_, i, ..)| hostile(team, i.team))
        .filter(|(.., v, _)| !v.health.dead)
        .map(|(_, _, m, ..)| m.0.pos)
        .collect();
    let id = peer.to_bits();
    let spawn = spawn_for(&data, &level, mode, team, &enemies, spawn_roll(id, players.iter().count() as u64, 0));
    let name = if peer.is_local() { session.local_name.clone() } else { "AGENT".into() };
    let player = commands
        .spawn(new_player(
            &data,
            mode,
            id,
            PlayerInfo { name, team, bot: false },
            spawn,
            ServerPlayer::new(trigger.entity, peer),
        ))
        .insert((
            Replicate::to_clients(NetworkTarget::All),
            PredictionTarget::to_clients(NetworkTarget::Single(peer)),
            InterpolationTarget::to_clients(NetworkTarget::AllExceptSingle(peer)),
            ControlledBy { owner: trigger.entity, lifetime: Default::default() },
            // Visual children added on the host must not be replicated.
            DisableReplicateHierarchy,
        ))
        .id();
    info!("spawned player {player} for {peer:?} on team {team:?}");
}

/// The tick rate a joining client runs at (its netcode id carries it: `vetf_net::client_id`); none for the host's
/// own client.
pub fn joiner_tick_hz(peer: PeerId) -> Option<u32> {
    match peer {
        PeerId::Netcode(id) => Some(vetf_net::client_tick_hz(id)),
        _ => None,
    }
}

/// Tell every client that just connected the host's tick rate (one at another rate reconnects at it).
fn announce_tick_rate(
    mut links: Query<(&RemoteId, &mut MessageSender<TickRate>), (With<ClientOf>, Added<Connected>)>,
    data: Res<Data>,
) {
    for (remote, mut sender) in &mut links {
        if !remote.0.is_local() {
            sender.send::<ReliableChannel>(TickRate { hz: data.net.tick_hz as u16 });
        }
    }
}

/// The host's SNAPSHOT RATE follows the match setting (HOST GAME's, then the lobby's).
fn follow_snapshot_rate(matches: Query<&MatchState>, mut sent: Local<u16>, mut commands: Commands) {
    let Some(m) = matches.iter().next() else { return };
    if *sent != m.snapshot_hz {
        *sent = m.snapshot_hz;
        info!("sending {} snapshots a second", m.snapshot_hz);
        commands.insert_resource(ReplicationMetadata::new(snapshot_interval(m.snapshot_hz as u32)));
    }
}

/// Time between snapshots at `snapshot_hz`.
pub fn snapshot_interval(snapshot_hz: u32) -> std::time::Duration {
    std::time::Duration::from_secs_f64(1.0 / snapshot_hz.max(1) as f64)
}

/// A new player's gameplay components and the host's bookkeeping, fresh at `spawn` in `mode`'s default loadout
/// (a hello or a respawn brings their own): what a joining client and a test bot both get. The caller adds
/// the replication.
pub(crate) fn new_player(
    data: &GameData,
    mode: MatchMode,
    id: u64,
    info: PlayerInfo,
    spawn: SpawnPoint,
    sp: ServerPlayer,
) -> impl Bundle {
    // The match's variant may hand out its own (the session's data carries the match's variant); else the choice
    // the player comes with (a bot's gun, `bots::bot_choice`), else the default.
    let loadout = variant_for(data, data.variant, mode, &sp)
        .or_else(|| sp.choice.as_ref().and_then(|c| loadout_from_choice(data, c, mode).ok()))
        .unwrap_or_else(|| default_loadout(data, mode));
    (
        Name::new(format!("Player {id:x}")),
        PlayerId(id),
        info,
        PlayerMove(MoveState::spawn(spawn.pos, loadout_fuel(data, &loadout))),
        PlayerLook { yaw: spawn.yaw, pitch: 0.0 },
        PlayerWeapon(WeaponState::new(data, &loadout.weapon)),
        PlayerItems(ItemState::for_loadout(&loadout)),
        fresh_vitals(data, &loadout, mode),
        PlayerLoadout(loadout),
        Score::default(),
        PlayerNet::default(),
        // Dealt when the match starts (`deal_agents`); none in the lobby and the range.
        PlayerAgent::default(),
        sp,
    )
}

/// `rules.ron`'s default loadout as a choice (the command line without overrides asks for the same).
pub fn default_choice(data: &GameData) -> LoadoutChoice {
    let d = &data.rules.default_loadout;
    LoadoutChoice {
        weapon: d.primary.clone(),
        mags: d.mags.clone(),
        attachments: d.attachments.clone(),
        halo: crate::config::halo_from_armor(None, data),
        agent: crate::config::DEFAULT_AGENT.into(),
        primary2: None,
        sidearm: d.sidearm.as_deref().map(GunChoice::new),
        frame: data.frames.default.clone(),
    }
}

/// What a player wears before their hello: the default loadout, shaped to the mode (its one halo).
fn default_loadout(data: &GameData, mode: MatchMode) -> Loadout {
    loadout_from_choice(data, &default_choice(data), mode).unwrap_or_else(|e| {
        warn!("the default loadout does not fit {mode:?} ({e:?})");
        Loadout::default_for(data, mode)
    })
}

pub(crate) fn loadout_fuel(data: &GameData, l: &Loadout) -> f32 {
    data.movement.jetpack.fuel_s * data.armor.effects(l.weight).fuel
}

pub(crate) fn fresh_vitals(data: &GameData, l: &Loadout, mode: MatchMode) -> Vitals {
    Vitals {
        // The frame's max HP (`frames.ron` hp_mult; HOVER has less).
        health: Health::new(data.frame_zone_hp(&l.frame)),
        halo: HaloState::full(&l.halo),
        wounds: Wounds::default(),
        respawn_s: 0.0,
        protected_s: data.rules.deathmatch(mode).spawn_protection_s,
        awaiting_respawn: false,
    }
}

/// A spawn pick's random number in [0, 1), from the player, their deaths and the tick (deterministic, so a
/// test run is repeatable).
pub(crate) fn spawn_roll(player: u64, deaths: u64, tick: u64) -> f32 {
    vetf_sim::rng::SplitMix::from_parts(&[player, deaths, tick, 0x0053_5041_574e]).next_f32()
}

/// Where a player joins (no death yet): [`spawn_from`] with nowhere died.
pub(crate) fn spawn_for(
    data: &GameData,
    level: &Level,
    mode: MatchMode,
    team: Option<Team>,
    enemies: &[Vec3],
    roll: f32,
) -> SpawnPoint {
    spawn_from(data, level, mode, team, enemies, None, roll)
}

/// Where a player (re)spawns (`enemies`: the feet of the living enemies; `died_at`: where they died). Free-for-all
/// draws from the map's free-for-all points and team deathmatch from the team's spawns, never one a living enemy sees
/// or stands close to while another exists (`vetf_sim::spawn_pick`, `rules.ron` `spawn_pick`). The battle royale's
/// lobby keeps [`pick_ffa_spawn`]; the range picks the farthest spawn.
pub(crate) fn spawn_from(
    data: &GameData,
    level: &Level,
    mode: MatchMode,
    team: Option<Team>,
    enemies: &[Vec3],
    died_at: Option<Vec3>,
    roll: f32,
) -> SpawnPoint {
    let rules = &data.rules.spawn_pick;
    let q = spawn_pick::SpawnQuery { enemies, eye_m: data.movement.eye_height.stand, died_at, roll };
    let origin = SpawnPoint { pos: Vec3::new(0.0, 0.5, 0.0), yaw: 0.0, team };
    match mode {
        MatchMode::Ffa => {
            let cap = &data.movement.capsule;
            let half = Vec3::new(cap.radius, cap.height_stand * 0.5, cap.radius);
            let points = spawn_pick::ffa_points(level, &rules.derive, half);
            spawn_pick::choose(&level.world, &points, &q, &rules.ffa, &rules.los).unwrap_or(origin)
        }
        MatchMode::Br => pick_ffa_spawn(level, enemies, data.rules.deathmatch(mode).spawn_slack_m, roll),
        // FRONTLINE's spawns move with the front (`frontline::host::FrontSpawns`, taken first by `respawn_players`);
        // the level's own team spawns are where players join.
        // The campaign's lobby too (its mission drops the squad by pod: `campaign::host`).
        MatchMode::Tdm | MatchMode::Frontline | MatchMode::Campaign => {
            let points: Vec<SpawnPoint> = level.spawns_for(team).copied().collect();
            spawn_pick::choose(&level.world, &points, &q, &rules.tdm, &rules.los).unwrap_or(origin)
        }
        MatchMode::Range => pick_spawn(level, team, enemies),
    }
}

/// Free-for-all: any spawn of either side. The ones within `slack_m` of the farthest from every living
/// enemy are candidates, and `roll` (in [0, 1)) picks one, so players do not always appear at the same
/// point. With no living enemies every spawn is a candidate.
pub fn pick_ffa_spawn(level: &Level, enemies: &[Vec3], slack_m: f32, roll: f32) -> SpawnPoint {
    let nearest = |s: &SpawnPoint| enemies.iter().map(|e| e.distance(s.pos)).fold(f32::INFINITY, f32::min);
    let best = level.spawns.iter().map(nearest).fold(f32::NEG_INFINITY, f32::max);
    let candidates: Vec<&SpawnPoint> =
        level.spawns.iter().filter(|s| enemies.is_empty() || nearest(s) >= best - slack_m.max(0.0)).collect();
    if candidates.is_empty() {
        return SpawnPoint { pos: Vec3::new(0.0, 0.5, 0.0), yaw: 0.0, team: None };
    }
    let i = ((roll.clamp(0.0, 1.0) * candidates.len() as f32) as usize).min(candidates.len() - 1);
    *candidates[i]
}

/// The spawn (of our team) farthest from any living enemy.
fn pick_spawn(level: &Level, team: Option<Team>, enemies: &[Vec3]) -> SpawnPoint {
    let mut best = None;
    let mut best_d = f32::MIN;
    for s in level.spawns_for(team) {
        let d = enemies.iter().map(|e| e.distance(s.pos)).fold(f32::MAX, f32::min);
        let d = if d == f32::MAX { 0.0 } else { d };
        if best.is_none() || d > best_d {
            best = Some(*s);
            best_d = d;
        }
    }
    best.unwrap_or(SpawnPoint { pos: Vec3::new(0.0, 0.5, 0.0), yaw: 0.0, team })
}

/// Why the host refused a requested loadout.
#[derive(Debug, Clone, PartialEq)]
pub enum LoadoutError {
    UnknownWeapon,
    /// A gun taken out of the game for now (`hidden` in weapons.ron, e.g. the SK-9 Skink).
    HiddenWeapon,
    /// An attachment that does not exist or does not fit the gun, or two in one category.
    Attachment,
    /// A halo arc above its loadout tier cap (more armor than any loadout may wear).
    TierCap,
    /// A magazine's ammo cannot be loaded by that gun, or it is NPC-only.
    Ammo,
    /// No magazines, or more than six.
    MagCount,
    /// The picks cost more points than the mode's budget.
    OverBudget {
        cost: u32,
        budget: u32,
    },
    /// A gun in a slot it does not go in (a sidearm as a main gun, a rifle as the sidearm).
    WrongSlot,
    /// A two-handed gun on a frame that holds one-handed guns only (pistols and hand cannons, in every slot;
    /// `frames.ron` `one_handed`).
    OneHandedOnly,
    /// A frame (`frames.ron`) that does not exist.
    UnknownFrame,
    /// A frame kept out of the loadout until its art exists (HOVER).
    HiddenFrame,
}

/// Build a loadout from a client's choice (the Loadout screen checks the same rules before CONFIRM).
///
/// First what no loadout may ask for: an unknown or hidden gun, no magazine or more than six, a halo arc above its
/// loadout cap. Then team deathmatch and free-for-all shape the choice to the picks they sell
/// ([`LoadoutChoice::for_mode`]): the armor tier the halo makes, on the one halo core, and six magazines of
/// slot 1's ammo (a loadout saved by an older build opens as its nearest picks). Then: players' ammo only,
/// attachments that fit the gun (one per category), and the points (armor tier + ammo type once + magazine
/// type, `vetf_sim::gear::loadout_cost`) within the mode's budget; the gun range has none. The healing kit
/// comes from the mode, not the client.
pub fn loadout_from_choice(data: &GameData, choice: &LoadoutChoice, mode: MatchMode) -> Result<Loadout, LoadoutError> {
    loadout_within(data, choice, mode, gear_budget(data, mode))
}

/// [`loadout_from_choice`] against the points the match allows (the host's lobby setting, [`match_budget`]).
pub fn loadout_within(
    data: &GameData,
    choice: &LoadoutChoice,
    mode: MatchMode,
    budget: Option<u32>,
) -> Result<Loadout, LoadoutError> {
    build_loadout(data, choice, mode, budget, false)
}

/// [`loadout_within`], for a variant's own loadout too (`hidden_ok`: a gun no loadout offers, the LAUNCHERS GL-6).
fn build_loadout(
    data: &GameData,
    choice: &LoadoutChoice,
    mode: MatchMode,
    budget: Option<u32>,
    hidden_ok: bool,
) -> Result<Loadout, LoadoutError> {
    let spec = data.weapon(&choice.weapon).ok_or(LoadoutError::UnknownWeapon)?;
    if spec.hidden && !hidden_ok {
        return Err(LoadoutError::HiddenWeapon);
    }
    if choice.mags.is_empty() || choice.mags.len() > MAX_MAGS {
        return Err(LoadoutError::MagCount);
    }
    if !choice.halo.within_caps(data.armor.loadout_tier_caps, &data.armor) {
        return Err(LoadoutError::TierCap);
    }
    // The frame: an offered one (empty: a loadout from before frames, the default).
    let frame = vetf_sim::frame::check_pick(&data.frames, &choice.frame).map_err(|r| match r {
        vetf_sim::frame::FrameRefusal::Unknown => LoadoutError::UnknownFrame,
        vetf_sim::frame::FrameRefusal::Hidden => LoadoutError::HiddenFrame,
    })?;
    // Each gun in a slot the frame takes it in: its own kind of slot, and on a one-handed frame one-handed guns only,
    // in every slot. A crafted loadout that breaks it is refused (the screen never sends one).
    let body = data.frame(frame);
    let fits = |slot: WeaponSlot, gun: &vetf_sim::data::WeaponSpec| {
        body.check_gun(slot, gun).map_err(|r| match r {
            vetf_sim::frame::GunRefusal::WrongSlot => LoadoutError::WrongSlot,
            vetf_sim::frame::GunRefusal::TwoHanded => LoadoutError::OneHandedOnly,
            vetf_sim::frame::GunRefusal::MeleeOnly => LoadoutError::WrongSlot,
        })
    };
    // A melee-only frame (SCRAP CLAW, DIRECTION_LOG 34) carries no guns: the host turns them away. Its PRIMARY rides
    // stowed (never drawn or fired; it weighs and costs nothing), without parts; PRIMARY 2 and the SIDEARM are dropped.
    let melee = body.melee_only();
    let mut shaped = choice.for_mode(data, mode);
    if melee {
        shaped.attachments.clear();
        shaped.primary2 = None;
        shaped.sidearm = None;
    }
    let choice = &shaped;
    for m in &choice.mags {
        data.ammo_for(spec, *m).filter(|a| a.player_loadout).ok_or(LoadoutError::Ammo)?;
    }
    let mut cats = Vec::new();
    for id in &choice.attachments {
        let a = data.attachment(id).filter(|a| a.fits.contains(&choice.weapon)).ok_or(LoadoutError::Attachment)?;
        if cats.contains(&a.cat) {
            return Err(LoadoutError::Attachment);
        }
        cats.push(a.cat);
    }
    if !melee {
        fits(WeaponSlot::Primary, spec)?;
    }
    let weapon = WeaponLoadout::resolve(data, &choice.weapon, &choice.mags, &choice.attachments)
        .ok_or(LoadoutError::UnknownWeapon)?;
    // The extra guns the mode carries (the choice is shaped to them): each in its own slot, its parts fitting it, its
    // magazines the slot's count with the loadout's ammo where it can load it.
    let slots = &data.rules.weapon_slots;
    let arm = |c: &GunChoice,
               slot: WeaponSlot,
               mags: u8|
     -> Result<(WeaponLoadout, &vetf_sim::data::WeaponSpec), LoadoutError> {
        let s = data.weapon(&c.weapon).ok_or(LoadoutError::UnknownWeapon)?;
        if s.hidden && !hidden_ok {
            return Err(LoadoutError::HiddenWeapon);
        }
        fits(slot, s)?;
        let mut cats = Vec::new();
        for id in &c.attachments {
            let a = data.attachment(id).filter(|a| a.fits.contains(&c.weapon)).ok_or(LoadoutError::Attachment)?;
            if cats.contains(&a.cat) {
                return Err(LoadoutError::Attachment);
            }
            cats.push(a.cat);
        }
        let gun = player::extra_gun(data, &c.weapon, &c.attachments, &choice.mags, mags)
            .ok_or(LoadoutError::UnknownWeapon)?;
        Ok((gun, s))
    };
    let primary2 = choice.primary2.as_ref().map(|c| arm(c, WeaponSlot::Primary2, slots.primary2_mags)).transpose()?;
    let sidearm = choice.sidearm.as_ref().map(|c| arm(c, WeaponSlot::Sidearm, slots.sidearm_mags)).transpose()?;
    let extra: Vec<(&vetf_sim::data::WeaponSpec, &[String])> =
        [(&primary2, &choice.primary2), (&sidearm, &choice.sidearm)]
            .into_iter()
            .filter_map(|(g, c)| Some((g.as_ref()?.1, c.as_ref()?.attachments.as_slice())))
            .collect();
    let gear = loadout_cost(data, mode, spec, &choice.halo, &choice.mags, &choice.attachments)
        + vetf_sim::gear::arms_cost(data, mode, &extra);
    // No gun, no gun points: a melee-only frame pays for its halo only.
    let cost = if melee { gear.halo } else { gear.total() };
    if let Some(budget) = budget
        && cost > budget
    {
        return Err(LoadoutError::OverBudget { cost, budget });
    }
    let armor = data.armor.resolve_halo(&choice.halo);
    Ok(Loadout::new(weapon, &armor, data.items.kit(mode))
        .with_throws(data.rules.throw_kit(mode))
        .with_arms(primary2.map(|g| g.0), sidearm.map(|g| g.0))
        .with_frame(frame))
}

/// The running match's rules (full rules before the match entity exists).
fn match_rules(matches: &Query<&MatchState>) -> Ruleset {
    matches.iter().next().map_or(Ruleset::FULL, |m| m.rules)
}

/// The loadout points the running match allows (the host's lobby setting; `rules.ron`'s before the match
/// entity exists; none in the gun range).
fn match_budget(data: &GameData, matches: &Query<&MatchState>) -> Option<u32> {
    match matches.iter().next() {
        Some(m) => m.gear_budget(),
        None => gear_budget(data, MatchMode::Tdm),
    }
}

/// A variant where any hit kills (SKYSHOT, `rules.ron` `one_shot_kill`): a hit that did not kill, on any zone,
/// kills. The match's data copy carries its variant ([`GameData::with_variant`]).
fn one_shot_kill(data: &GameData, report: &mut vetf_sim::combat::HitReport, health: &mut Health) {
    if data.rules.variant(data.variant).is_some_and(|r| r.one_shot_kill) && !report.killed && !health.dead {
        health.hp.torso = 0.0;
        health.dead = true;
        report.killed = true;
    }
}

/// The running match's mode.
fn match_mode(matches: &Query<&MatchState>) -> MatchMode {
    matches.iter().next().map_or(MatchMode::Tdm, |m| m.mode)
}

/// The running match's VARIANT (Standard outside a deathmatch).
fn match_variant(matches: &Query<&MatchState>) -> Variant {
    matches.iter().next().filter(|m| m.mode.is_deathmatch()).map_or(Variant::Standard, |m| m.settings.variant)
}

/// The loadout a variant gives everyone (SKYSHOT: the Warden with its 6-12x scope; LAUNCHERS: the GL-6, a gun no
/// loadout offers; standard ammo, no halo, no throwables), whatever they picked; `None`: the variant leaves the picks
/// to the players. `pick`: the player's own pick for the variant's gun (SKYSHOT's optic, from its Loadout screen):
/// only the slots the variant lets players choose are taken from it.
pub fn variant_loadout(
    data: &GameData,
    variant: Variant,
    mode: MatchMode,
    pick: Option<&LoadoutChoice>,
) -> Option<Loadout> {
    let rules = data.rules.variant(variant)?;
    let fixed = rules.fixed_loadout.as_ref()?;
    let picked = pick.filter(|p| p.weapon == fixed.weapon).map_or(&[][..], |p| p.attachments.as_slice());
    // A variant fixes the guns, not the body: the pick's frame where it is one players may pick and it can hold the
    // variant's gun (SCRAP CLAW cannot hold SKYSHOT's Warden: the default frame then).
    let frame = pick.and_then(|p| vetf_sim::frame::check_pick(&data.frames, &p.frame).ok()).unwrap_or("");
    let choice = LoadoutChoice {
        weapon: fixed.weapon.clone(),
        mags: vec![vetf_sim::data::AmmoChoice::STANDARD; (data.rules.deathmatch_loadout.mags as usize).max(1)],
        attachments: fixed.attachments_with(data, picked),
        halo: if fixed.halo { default_choice(data).halo } else { vetf_sim::gear::HaloChoice::default() },
        agent: crate::config::DEFAULT_AGENT.into(),
        primary2: None,
        sidearm: None,
        frame: data.frames.holding(frame, data.weapon(&fixed.weapon)).into(),
    };
    match build_loadout(data, &choice, mode, None, true) {
        Ok(l) => Some(l.with_throws(rules.throwables)),
        Err(e) => {
            warn!("the {} loadout does not fit {mode:?} ({e:?})", variant.label());
            None
        }
    }
}

/// [`variant_loadout`] on a player: their own frame comes with them (the last loadout they sent), since a variant fixes
/// the guns, not the body (unless the frame cannot hold the variant's guns: SCRAP CLAW and a rifle wear the default).
fn variant_for(data: &GameData, variant: Variant, mode: MatchMode, sp: &ServerPlayer) -> Option<Loadout> {
    let l = variant_loadout(data, variant, mode, sp.variant_pick.as_ref())?;
    let own = sp.choice.as_ref().and_then(|c| vetf_sim::frame::check_pick(&data.frames, &c.frame).ok());
    Some(match own {
        Some(frame) => l.wearing(data, frame),
        None => l,
    })
}

/// Deterministic shield-bypass roll for one hit (shooter, shot number, victim).
pub(crate) fn bypass_roll(shooter: u64, seq: u32, victim: u64) -> f32 {
    vetf_sim::rng::SplitMix::from_parts(&[shooter, seq as u64, victim, 0x4259_5041_5353]).next_f32()
}

/// What a player's gear is made of on the host, to equip a new loadout at once.
pub(crate) type Gear<'a> =
    (Mut<'a, PlayerLoadout>, Mut<'a, PlayerWeapon>, Mut<'a, PlayerItems>, Mut<'a, Vitals>, Mut<'a, PlayerMove>);

/// Put a loadout on a living player now: a fresh gun, kit, halo and fuel (a hello, or a change in the lobby).
pub(crate) fn equip(data: &GameData, l: Loadout, mode: MatchMode, gear: Gear) {
    let (mut lo, mut w, mut it, mut v, mut mv) = gear;
    *w = PlayerWeapon(WeaponState::new(data, &l.weapon));
    *it = PlayerItems(ItemState::for_loadout(&l));
    *v = fresh_vitals(data, &l, mode);
    mv.0.fuel = loadout_fuel(data, &l);
    *lo = PlayerLoadout(l);
}

/// A loadout in a few words for the log: `sk9_skink skink_mag_60 · T3 HALO (H3 T3 A1 L1) · AP II x6`, or
/// `... · H2 T3 A1 L0 HALO · ...` for a halo that is no deathmatch armor tier.
fn loadout_words(data: &GameData, l: &Loadout) -> String {
    let t = l.halo.tiers;
    let arcs = format!("H{} T{} A{} L{}", t.head, t.torso, t.arms, t.legs);
    let halo = match data.rules.deathmatch_loadout.tier_of(t) {
        Some(0) => "NO HALO".into(),
        Some(tier) => format!("T{tier} HALO ({arcs})"),
        None if t.iter().all(|(_, x)| *x == 0) => "NO HALO".into(),
        None => format!("{arcs} HALO"),
    };
    let ammo: Vec<String> =
        l.weapon.mags.iter().map(|m| data.ammo.long_name(m.choice).unwrap_or_else(|| "?".into())).collect();
    let ammo = match ammo.first() {
        Some(first) if ammo.iter().all(|a| a == first) => format!("{first} x{}", ammo.len()),
        _ => ammo.join(", "),
    };
    let spec = l.weapon.spec(data);
    let mag = vetf_sim::gear::mag_type(data, spec, &l.weapon.attachments);
    format!("{} {mag} · {halo} · {ammo}", spec.id)
}

fn receive_hellos(
    mut links: Query<(Entity, &mut MessageReceiver<Hello>), With<ClientOf>>,
    mut players: Query<(
        &mut PlayerInfo,
        &mut ServerPlayer,
        &mut PlayerLoadout,
        &mut PlayerWeapon,
        &mut PlayerItems,
        &mut Vitals,
        &mut PlayerMove,
    )>,
    matches: Query<&MatchState>,
    data: Res<Data>,
) {
    let mode = match_mode(&matches);
    let budget = match_budget(&data, &matches);
    let variant = match_variant(&matches);
    for (link, mut rx) in &mut links {
        for hello in rx.receive() {
            if hello.data_fingerprint != data.fingerprint {
                warn!("{} runs different gameplay data: prediction will drift", hello.name);
            }
            for (mut info, mut sp, lo, w, it, v, mv) in &mut players {
                if sp.link != link {
                    continue;
                }
                info.name = hello.name.chars().filter(|c| !c.is_control()).take(16).collect();
                match loadout_within(&data, &hello.loadout, mode, budget) {
                    Ok(l) => {
                        // A variant with its own loadout (SKYSHOT) overrides the pick; the pick is kept for later.
                        let own = l.frame.clone();
                        let l = variant_loadout(&data, variant, mode, sp.variant_pick.as_ref())
                            .map_or(l, |v| v.wearing(&data, &own));
                        info!("{}: loadout {}", info.name, loadout_words(&data, &l));
                        equip(&data, l, mode, (lo, w, it, v, mv));
                        // Kept for every respawn (a LoadoutUpdate replaces it).
                        sp.choice = Some(hello.loadout.clone());
                    }
                    Err(e) => {
                        warn!("{}: loadout {:?} refused ({e:?}); keeping the default", hello.name, hello.loadout)
                    }
                }
            }
        }
    }
}

/// A player changed their loadout on the Loadout screen: check it now and apply it at their next spawn (a
/// live match keeps this life's gear). In the lobby, where nobody fights yet, it is put on at once, so the
/// lobby's rows show the new halo; in the gun range too (practice: no respawn needed).
#[allow(clippy::type_complexity)]
fn receive_loadout_updates(
    mut links: Query<(Entity, &mut MessageReceiver<LoadoutUpdate>), With<ClientOf>>,
    mut players: Query<(
        &PlayerInfo,
        &mut ServerPlayer,
        &mut PlayerLoadout,
        &mut PlayerWeapon,
        &mut PlayerItems,
        &mut Vitals,
        &mut PlayerMove,
    )>,
    matches: Query<&MatchState>,
    data: Res<Data>,
) {
    let mode = match_mode(&matches);
    let budget = match_budget(&data, &matches);
    let lobby = matches.iter().next().is_some_and(|m| m.phase == MatchPhase::Lobby);
    let variant = match_variant(&matches);
    let fixed = data.rules.variant(variant).and_then(|r| r.fixed_loadout.as_ref());
    for (link, mut rx) in &mut links {
        for update in rx.receive() {
            for (info, mut sp, lo, w, it, v, mv) in &mut players {
                if sp.link != link {
                    continue;
                }
                // A pick for the variant's own gun (SKYSHOT's optic, from its Loadout screen): kept apart from the
                // player's own loadout, and only its chosen slots count (`variant_loadout`).
                if let Some(f) = fixed.filter(|f| !f.choose.is_empty() && f.weapon == update.loadout.weapon) {
                    sp.variant_pick = Some(update.loadout.clone());
                    // The frame picked on that screen is the player's frame, in the variant and after it.
                    if let Some(c) = sp.choice.as_mut() {
                        c.frame = update.loadout.frame.clone();
                    }
                    let l = variant_for(&data, variant, mode, &sp);
                    info!(
                        "{}: {} pick {:?}",
                        info.name,
                        variant.label(),
                        f.attachments_with(&data, &update.loadout.attachments)
                    );
                    if let Some(l) = l.filter(|_| lobby && !v.health.dead) {
                        equip(&data, l, mode, (lo, w, it, v, mv));
                    }
                    continue;
                }
                match loadout_within(&data, &update.loadout, mode, budget) {
                    Ok(_) if fixed.is_some() => {
                        // Kept for when the host goes back to Standard; this variant carries its own loadout.
                        sp.choice = Some(update.loadout.clone());
                        info!("{}: loadout kept for later (the variant has a fixed one)", info.name);
                    }
                    Ok(l) => {
                        sp.choice = Some(update.loadout.clone());
                        // The lobby, and the gun range (user, 2026-10-12): on at once, in place (gun, parts, halo,
                        // frame; a fresh life's health and kit), with no respawn.
                        if (lobby || mode == MatchMode::Range) && !v.health.dead {
                            let at = if lobby { "lobby" } else { "gun range" };
                            info!("{}: new loadout {}, on now ({at})", info.name, loadout_words(&data, &l));
                            equip(&data, l, mode, (lo, w, it, v, mv));
                        } else {
                            info!("{}: new loadout {} for the next spawn", info.name, loadout_words(&data, &l));
                        }
                    }
                    Err(e) => warn!("{}: loadout update {:?} refused ({e:?})", info.name, update.loadout),
                }
            }
        }
    }
}

/// Lobby actions (see [`LobbyAction`]); anything outside the lobby is ignored.
fn receive_lobby_actions(
    mut links: Query<(Entity, &mut MessageReceiver<LobbyAction>), With<ClientOf>>,
    mut players: Query<LobbyPlayer>,
    bot_order: Query<&crate::bots::Bot>,
    mut matches: Query<&mut MatchState>,
    mut hosted: Option<ResMut<HostedMatch>>,
    mut bots: ResMut<crate::bots::BotRequests>,
    data: Res<Data>,
    mut commands: Commands,
) {
    let Some(mut m) = matches.iter_mut().next() else { return };
    for (link, mut rx) in &mut links {
        let actions: Vec<LobbyAction> = rx.receive().collect();
        for action in actions {
            if m.phase != MatchPhase::Lobby {
                continue;
            }
            let Some(team) = players.iter().find(|p| p.4.link == link).map(|p| p.0.team) else { continue };
            let from_host = players.iter().any(|p| p.4.link == link && p.4.peer.is_local());
            let free = |to: Team, players: &Query<LobbyPlayer>| {
                (players.iter().filter(|p| p.0.team == Some(to)).count() as u32) < (m.max_players / 2).max(1)
            };
            // Who holds a seat (and each bot's place in the order they were added), and the bots that leave so
            // the lobby fits `max` seats (`None`: the players alone do not fit).
            let seats: Vec<(Entity, crate::bots::Seat)> = players
                .iter()
                .map(|p| (p.5, crate::bots::Seat { team: p.0.team, bot: bot_order.get(p.5).ok().map(|b| b.added) }))
                .collect();
            let trim = |max: u32, teams: bool| -> Option<Vec<Entity>> {
                let only: Vec<crate::bots::Seat> = seats.iter().map(|(_, s)| *s).collect();
                crate::bots::bots_to_trim(max, teams, &only).map(|gone| gone.iter().map(|i| seats[*i].0).collect())
            };
            match action {
                LobbyAction::Ready(ready) => {
                    for (_, mut net, _, _, p, _) in &mut players {
                        if p.link == link {
                            net.ready = ready;
                        }
                    }
                }
                LobbyAction::SetMode(mode) => {
                    let slots = hosted.as_ref().map_or(m.max_players, |h| h.slots);
                    let Some(max) = lobby_mode_change(&data, &m, mode, slots, from_host) else { continue };
                    // Bots make room, the latest first; only players alone over the new seats refuse it.
                    let Some(gone) = trim(max, mode.has_teams()) else {
                        warn!("{mode:?} seats {max}, but more players are in the lobby: mode not changed");
                        continue;
                    };
                    info!("the host switches the lobby to {mode:?} ({max} players, {} bot(s) leave)", gone.len());
                    for e in gone {
                        commands.entity(e).despawn();
                    }
                    if let Some(h) = hosted.as_mut() {
                        h.mode = mode;
                    }
                    switch_mode(&data, &mut m, mode, max);
                    // Teams follow on the next tick (`sync_teams`); everyone respawns for the new mode.
                    reset_match(&mut m, None, players.iter_mut().map(|(_, n, v, s, ..)| (n, v, s)));
                }
                LobbyAction::SetSetting(setting, value) => {
                    let slots = hosted.as_ref().map_or(m.max_players, |h| h.slots);
                    let Some(value) = lobby_setting_change(&data, &m, setting, value, slots, from_host) else {
                        continue;
                    };
                    if setting == MatchSetting::MaxPlayers {
                        let Some(gone) = trim(value, m.has_teams()) else {
                            warn!("MAX PLAYERS {value}: more players are in the lobby; not changed");
                            continue;
                        };
                        for e in gone {
                            commands.entity(e).despawn();
                        }
                    }
                    info!("the host sets {setting:?} to {value}");
                    apply_setting(&mut m, setting, value);
                }
                LobbyAction::SwitchTeam => {
                    if !m.has_teams() || m.mode.is_campaign() {
                        continue;
                    }
                    let Some(to) = team.map(Team::other).filter(|t| free(*t, &players)) else { continue };
                    for (mut info, mut net, mut v, _, p, _) in &mut players {
                        if p.link == link {
                            info!("{} switches to team {to:?}", info.name);
                            info.team = Some(to);
                            net.ready = false;
                            // Respawn on the new side, at once.
                            v.health.dead = true;
                            v.respawn_s = 0.0;
                            v.awaiting_respawn = false;
                        }
                    }
                }
                LobbyAction::SetVariant(variant) => {
                    if from_host && m.mode.is_deathmatch() && m.settings.variant != variant {
                        info!("the host sets the variant to {}", variant.label());
                        m.settings.variant = variant;
                        // Everyone respawns with the variant's loadout and movement.
                        reset_match(&mut m, None, players.iter_mut().map(|(_, n, v, s, ..)| (n, v, s)));
                    }
                }
                LobbyAction::SetCircleSpeed(speed) => {
                    if from_host && m.mode.is_royale() && m.settings.circle_speed != speed {
                        info!("the host sets the circle speed to {speed:?}");
                        m.settings.circle_speed = speed;
                    }
                }
                LobbyAction::SetBotSkill(skill) => {
                    if from_host && m.settings.bot_skill != skill {
                        info!("the host sets the bot skill to {}", skill.label());
                        m.settings.bot_skill = skill;
                    }
                }
                // The campaign's pick: a mission on this lobby's map (another map is hosted from HOST GAME).
                LobbyAction::SetMission(mission) => {
                    let on_map = crate::campaign::data()
                        .in_order()
                        .get(mission as usize)
                        .is_some_and(|(.., mf)| mf.map == m.map.trim().to_ascii_lowercase());
                    if from_host && m.mode.is_campaign() && on_map && m.settings.campaign.mission != mission {
                        info!("the host picks campaign mission {mission}");
                        m.settings.campaign.mission = mission;
                    }
                }
                LobbyAction::SetDifficulty(difficulty) => {
                    if from_host && m.mode.is_campaign() && m.settings.campaign.difficulty != difficulty {
                        info!("the host sets the difficulty to {}", difficulty.label());
                        m.settings.campaign.difficulty = difficulty;
                    }
                }
                LobbyAction::SetMagCheck(mag_check) => {
                    if lobby_mag_check_change(&m, mag_check, from_host) {
                        info!("the host sets MAG CHECK to {}", mag_check.label());
                        m.mag_check = mag_check;
                    }
                }
                LobbyAction::SetSnapshotHz(hz) => {
                    if lobby_snapshot_change(&data, &m, hz, from_host) {
                        info!("the host sets the snapshot rate to {hz} Hz");
                        m.snapshot_hz = hz;
                    }
                }
                // The host's test bots (`bots.rs` checks the seats).
                LobbyAction::AddBot if from_host => bots.0.push(crate::bots::BotRequest::Add),
                LobbyAction::RemoveBot if from_host => bots.0.push(crate::bots::BotRequest::Remove),
                LobbyAction::AddBot | LobbyAction::RemoveBot => {}
                LobbyAction::Start => {
                    if from_host {
                        info!("the host starts the match");
                        reset_match(
                            &mut m,
                            Some(MatchPhase::Live),
                            players.iter_mut().map(|(_, n, v, s, ..)| (n, v, s)),
                        );
                    }
                }
            }
        }
    }
}

/// A player as the lobby's actions see them (and the entity, for the bots that leave).
type LobbyPlayer = (
    &'static mut PlayerInfo,
    &'static mut PlayerNet,
    &'static mut Vitals,
    &'static mut Score,
    &'static ServerPlayer,
    Entity,
);

/// The value the host's lobby stepper sets, or `None` when the change is refused or changes nothing: only the
/// host, only in a deathmatch lobby, clamped to `rules.ron` `lobby_settings`. MAX PLAYERS: 2 up to the mode's
/// seats and HOST GAME's `slots` ([`mode_max_players`]), even in team deathmatch (rounded down). The caller
/// still checks that the players fit fewer seats (bots leave for them: `bots::bots_to_trim`).
fn lobby_setting_change(
    data: &GameData,
    m: &MatchState,
    setting: MatchSetting,
    value: u32,
    slots: u32,
    from_host: bool,
) -> Option<u32> {
    if !from_host || m.phase != MatchPhase::Lobby || !m.mode.has_lobby() || !m.offers(setting) {
        return None;
    }
    let value = match data.rules.lobby_settings.get(setting) {
        Some(range) => range.clamp(value),
        None => {
            let v = value.clamp(2, mode_max_players(data, m.mode, slots));
            if m.has_teams() { (v - v % 2).max(2) } else { v }
        }
    };
    (value != m.setting(setting)).then_some(value)
}

/// The lobby switched to `mode` with `max` seats: its rules and the new mode's settings from `rules.ron` (the
/// host's edits do not carry over; MAG CHECK and the snapshot rate stay).
fn switch_mode(data: &GameData, m: &mut MatchState, mode: MatchMode, max: u32) {
    let rules = data.rules.deathmatch(mode);
    m.mode = mode;
    m.max_players = max;
    m.score_limit = rules.score_limit;
    // The VARIANT stays: SKYSHOT works in both modes.
    let (variant, raid) = (m.settings.variant, m.settings.raid);
    m.settings = crate::royale::mode_settings(data, mode);
    m.settings.variant = variant;
    // So does a raid, by sides (TDM) or every player alone (FFA).
    if raid && matches!(mode, MatchMode::Tdm | MatchMode::Ffa) {
        vetf_sim::raid::data::RaidData::get().setup.apply(&mut m.settings);
    }
    m.time_left_s = m.settings.time_limit_s;
    m.rules = data.rules.rulesets.get(mode);
}

/// Put a lobby setting's value (in its stepper's units, already checked) on the match.
fn apply_setting(m: &mut MatchState, setting: MatchSetting, value: u32) {
    match setting {
        MatchSetting::ScoreLimit => m.score_limit = value,
        MatchSetting::TimeLimitMin => {
            m.settings.time_limit_s = value as f32 * 60.0;
            // The lobby's clock reads the new limit (the match starts from it).
            m.time_left_s = m.settings.time_limit_s;
        }
        MatchSetting::MaxPlayers => m.max_players = value,
        MatchSetting::RespawnS => m.settings.respawn_s = value as f32,
        MatchSetting::KillRefillMags => m.settings.kill_refill_mags = value.min(u8::MAX as u32) as u8,
        MatchSetting::GearBudget => m.settings.gear_budget = value,
        MatchSetting::Bots => m.settings.bots = value.min(u8::MAX as u32) as u8,
        MatchSetting::Machines => m.settings.machines = value.min(u8::MAX as u32) as u8,
    }
}

/// Whether the host's MAG CHECK pick changes the match: only the host, only in a deathmatch lobby (the gun
/// range has a personal setting instead), and only to the other value.
fn lobby_mag_check_change(m: &MatchState, mag_check: MagCheckMode, from_host: bool) -> bool {
    from_host && m.phase == MatchPhase::Lobby && m.mode.has_lobby() && m.mag_check != mag_check
}

/// Whether the host's SNAPSHOT RATE pick changes the match: only the host, only in the lobby, only to another
/// rate `net.ron` offers at the match's tick rate (no more snapshots than ticks).
fn lobby_snapshot_change(data: &GameData, m: &MatchState, hz: u16, from_host: bool) -> bool {
    from_host
        && m.phase == MatchPhase::Lobby
        && m.snapshot_hz != hz
        && data.net.snapshot_rates_for(m.tick_hz as u32).contains(&(hz as u32))
}

/// The lobby's seats after the host asks to change its mode to `mode`, or `None` when the change is refused:
/// only the host, only in the lobby, only between the deathmatch modes (the range stays the range). `slots` is
/// what HOST GAME opened. Whether the players fit the new seats is the caller's (`bots::bots_to_trim`: bots
/// leave for them; players alone over the limit refuse the switch).
fn lobby_mode_change(data: &GameData, m: &MatchState, mode: MatchMode, slots: u32, from_host: bool) -> Option<u32> {
    if !from_host || m.phase != MatchPhase::Lobby || !m.mode.has_lobby() || !mode.has_lobby() {
        return None;
    }
    if m.mode == mode {
        return None;
    }
    Some(mode_max_players(data, mode, slots))
}

/// Teams follow the mode: none in free-for-all and the range; in team deathmatch a player without one
/// (after a switch from free-for-all, or one who joined before the match existed) joins the smaller team.
fn sync_teams(matches: Query<&MatchState>, mut players: Query<(&PlayerId, &mut PlayerInfo)>) {
    let Some(m) = matches.iter().next() else { return };
    if !m.has_teams() {
        for (_, mut info) in &mut players {
            if info.team.is_some() {
                info.team = None;
            }
        }
        return;
    }
    let count = |t: Team, players: &Query<(&PlayerId, &mut PlayerInfo)>| {
        players.iter().filter(|(_, i)| i.team == Some(t)).count()
    };
    let (mut a, mut b) = (count(Team::A, &players), count(Team::B, &players));
    let mut free: Vec<u64> = players.iter().filter(|(_, i)| i.team.is_none()).map(|(id, _)| id.0).collect();
    // By id (the host is 0), so the host lands on team A.
    free.sort_unstable();
    for id in free {
        // The campaign: every player is the squad (its enemies come with their team).
        let team = if m.mode.is_campaign() || a <= b { Team::A } else { Team::B };
        if team == Team::A {
            a += 1;
        } else {
            b += 1;
        }
        if let Some((_, mut info)) = players.iter_mut().find(|(p, _)| p.0 == id) {
            info!("{} joins team {team:?}", info.name);
            info.team = Some(team);
        }
    }
}

/// A fresh match (in `phase`, if given): scores, the mode's clock, everyone's score and READY, and
/// everyone respawns on the next tick. Also the host's RESTART MATCH / BACK TO LOBBY (`esc_menu.rs`).
pub(crate) fn reset_match<'a>(
    m: &mut MatchState,
    phase: Option<MatchPhase>,
    players: impl Iterator<Item = (Mut<'a, PlayerNet>, Mut<'a, Vitals>, Mut<'a, Score>)>,
) {
    m.score_a = 0;
    m.score_b = 0;
    if m.mode.has_lobby() {
        m.time_left_s = m.settings.time_limit_s;
    }
    if let Some(phase) = phase {
        m.phase = phase;
    }
    for (mut net, mut v, mut s) in players {
        *s = Score::default();
        net.ready = false;
        v.wounds.bounty_speed = 0.0;
        v.health.dead = true;
        v.respawn_s = 0.0;
        // No death screen: everyone is back on the next tick.
        v.awaiting_respawn = false;
    }
}

/// `--demo-ui heal*|hud`: hurt the host's own player once, so the HUD and the heal ring have something
/// to show in screenshots.
fn demo_wounds(
    cli: Res<Cli>,
    data: Res<Data>,
    mut done: Local<bool>,
    mut me: Query<(&mut Vitals, &ServerPlayer), With<Controlled>>,
) {
    if *done || !cli.demo_ui.as_deref().is_some_and(|d| d.starts_with("heal") || d == "hud") {
        return;
    }
    // After the hello (which resets vitals for the chosen loadout).
    for (mut v, _) in me.iter_mut().filter(|(_, sp)| sp.choice.is_some()) {
        *done = true;
        let spill = &data.weapons.spill_to_torso;
        v.health.apply(Zone::Legs, 60.0, spill);
        v.health.apply(Zone::Head, 12.0, spill);
        v.halo.shield.torso = 0.0;
        v.halo.regen_wait_s = 600.0;
        if let Some(bleed) = data
            .ammo
            .resolve(
                vetf_sim::data::WeaponClass::AssaultRifle,
                vetf_sim::data::AmmoChoice { kind: vetf_sim::data::AmmoKind::Shrapnel, tier: 1 },
            )
            .and_then(|a| a.bleed)
        {
            v.health.bleeding.add_stack(Zone::Arms, &bleed);
        }
    }
}

/// `--demo-ui kill` on the host: two seconds after the first joined player is in, the host's player kills them
/// with a head shot, so a host + `--bot` run shows the kill feed on both ends.
fn demo_kill(
    cli: Res<Cli>,
    time: Res<Time>,
    mut since: Local<Option<f32>>,
    mut done: Local<bool>,
    players: Query<(Entity, &ServerPlayer, Has<Controlled>)>,
    mut deaths: MessageWriter<PlayerDied>,
) {
    if *done || cli.demo_ui.as_deref() != Some("kill") {
        return;
    }
    let host = players.iter().find(|(.., own)| *own).map(|(e, ..)| e);
    let joined = players.iter().find(|(_, sp, own)| !*own && sp.choice.is_some()).map(|(e, ..)| e);
    let (Some(host), Some(joined)) = (host, joined) else { return };
    let t = time.elapsed_secs();
    if t - *since.get_or_insert(t) >= 2.0 {
        *done = true;
        deaths.write(PlayerDied {
            victim: joined,
            killer: Some(host),
            zone: Some(Zone::Head),
            cause: DeathCause::Shot,
        });
    }
}

fn receive_claims(
    mut links: Query<(Entity, &mut MessageReceiver<ShotClaim>), With<ClientOf>>,
    mut pending: ResMut<PendingClaims>,
) {
    for (link, mut rx) in &mut links {
        for claim in rx.receive() {
            pending.0.push(PendingClaim { link, claim, age: 0 });
        }
    }
}

#[allow(clippy::type_complexity, clippy::too_many_arguments)]
pub(crate) fn simulate_authoritative(
    editor: Option<Res<crate::build_editor::EditorActive>>,
    data: Res<Data>,
    level: Option<Res<CurrentLevel>>,
    timeline: Res<LocalTimeline>,
    mut players: Query<
        (
            Entity,
            &PlayerId,
            Option<&ActionState<PlayerInput>>,
            &mut PlayerMove,
            &mut PlayerWeapon,
            &mut PlayerItems,
            &PlayerLoadout,
            &mut Vitals,
            &mut PlayerLook,
            &mut ServerPlayer,
            Has<Controlled>,
            Option<&mut crate::bots::BotControl>,
        ),
        With<Replicate>,
    >,
    server: Query<&Server>,
    matches: Query<&MatchState>,
    mut fx: ServerMultiMessageSender,
    mut local_shots: MessageWriter<LocalShot>,
    mut local_events: MessageWriter<LocalPlayerEvents>,
    mut deaths: MessageWriter<PlayerDied>,
    mut feedback: ResMut<crate::client::Feedback>,
    mut claims: ResMut<PendingClaims>,
    infos: Query<&PlayerInfo>,
    (mut launches, mut interacts, mut slashes, mut swipes, mut panes): (
        MessageWriter<crate::throwables::ThrowLaunched>,
        MessageWriter<crate::interact::InteractPressed>,
        MessageWriter<crate::throwables::KnifeSlashed>,
        MessageWriter<crate::frames::swipe::ClawSwiped>,
        MessageWriter<crate::glass::PaneBroke>,
    ),
) {
    if editor.is_some_and(|e| e.0) {
        return;
    }
    let Some(level) = level else { return };
    let rules = match_rules(&matches);
    let tick = timeline.tick().0;
    let dt = data.tick_dt();
    let mut fired = Vec::new();
    let keep = (data.combat.shot_validation.history_s * data.net.tick_hz as f32).ceil() as u32;
    let server = server.iter().next();
    for (entity, id, input, mut mv, mut weapon, mut items, loadout, mut vitals, mut look, mut sp, local, mut bot) in
        &mut players
    {
        if vitals.health.dead {
            continue;
        }
        // A test bot's input comes from its brain (`bots::drive_bots`), everyone else's over the network.
        let frame = match &bot {
            Some(b) => b.frame.sanitized(),
            None => input.map(|a| a.0.frame().sanitized()).unwrap_or_default(),
        };
        look.yaw = frame.yaw;
        look.pitch = frame.pitch;
        let mut wounds = vitals.wounds;
        let ev = player::step(&data, &level, &loadout.0, &mut mv.0, &mut weapon.0, &mut items.0, &mut wounds, &frame);
        vitals.wounds = wounds;
        // F and a knife slash: the host's interactions (`interact.rs`) and the knife (`throwables.rs`).
        if ev.interact {
            interacts.write(crate::interact::InteractPressed { player: entity });
        }
        if ev.throw.slashed {
            let team = infos.get(entity).ok().and_then(|i| i.team);
            let (eye, yaw, pitch) = (mv.0.eye_pos(), frame.yaw, frame.pitch);
            slashes.write(crate::throwables::KnifeSlashed { attacker: id.0, team, eye, yaw, pitch });
        }
        // SCRAP CLAW's swipe: starting one ends spawn protection, as a shot does; where it lands is the host's, on the
        // others rewound to where the swiper saw them (`frames::swipe::host_swipes`, after this tick's poses).
        if ev.claw.started {
            vitals.protected_s = 0.0;
        }
        if ev.claw.swiped {
            let team = infos.get(entity).ok().and_then(|i| i.team);
            let (eye, yaw, pitch) = (mv.0.eye_pos(), frame.yaw, frame.pitch);
            swipes.write(crate::frames::swipe::ClawSwiped { attacker: entity, team, eye, yaw, pitch, tick });
        }
        // The gun the shot came from (its slot rides on the shot).
        let held =
            ev.weapon.shot.and_then(|s| loadout.0.gun(s.slot)).unwrap_or_else(|| loadout.0.held(&weapon.0)).clone();
        if let Some(b) = bot.as_mut() {
            // Its recoil and burst (next tick, in its brain).
            b.last_shot = ev.weapon.shot;
        }
        if local {
            let trigger = crate::sound::TriggerTick::of(&weapon.0);
            local_events.write(LocalPlayerEvents { player: id.0, events: ev, trigger });
        }
        if let Some((slot, zone)) = ev.items.finished
            && let Some(k) = loadout.0.kit.get(slot as usize)
        {
            let Vitals { health, halo, wounds, .. } = &mut *vitals;
            items::apply(data.items.spec(k), zone, health, halo, &loadout.0.halo);
            wounds.sync(health, &rules);
        }
        vitals.protected_s = (vitals.protected_s - dt).max(0.0);
        let spec = loadout.0.halo;
        vitals.halo.tick(&spec, dt);
        if vitals.health.bleeding.is_bleeding() {
            let out = vitals.health.tick_bleeding(&data.weapons.spill_to_torso, dt);
            let Vitals { health, wounds, .. } = &mut *vitals;
            wounds.sync(health, &rules);
            if out.died {
                // The last attacker keeps the kill; the others who hurt them recently assist.
                deaths.write(PlayerDied {
                    victim: entity,
                    killer: sp.last_attacker,
                    zone: None,
                    cause: DeathCause::Bleed,
                });
            }
        }

        if ev.movement.fall_damage > 0.0 {
            let hp = vitals.health.apply(Zone::Legs, ev.movement.fall_damage, &data.weapons.spill_to_torso);
            let Vitals { health, wounds, .. } = &mut *vitals;
            wounds.sync(health, &rules);
            if hp.died {
                deaths.write(PlayerDied {
                    victim: entity,
                    killer: None,
                    zone: Some(Zone::Legs),
                    cause: DeathCause::Fall,
                });
            }
        }
        // The map's environment (`vetf_sim::map_env`: steam, a surge, water over the head, the seal's short in deep
        // water): shield first or health only, as the tick reported it.
        if ev.hazard.any() {
            let Vitals { health, halo, wounds, .. } = &mut *vitals;
            let spill = &data.weapons.spill_to_torso;
            let hp = vetf_sim::map_env::apply_hurt(ev.hazard, &loadout.0.halo, halo, health, spill);
            wounds.sync(health, &rules);
            if hp.died {
                deaths.write(PlayerDied {
                    victim: entity,
                    killer: None,
                    zone: Some(Zone::Torso),
                    cause: DeathCause::Hazard,
                });
            }
        }
        if mv.0.pos.y < level.kill_y {
            vitals.health.dead = true;
            deaths.write(PlayerDied { victim: entity, killer: None, zone: None, cause: DeathCause::OutOfBounds });
        }

        // The pose the host rewinds a claim to: their frame's body (its hitbox profile) too, SCRAP CLAW's guard's
        // while it is up (its raised claw blocks from the front: `resolve_claims`).
        let pose = Pose::new(mv.0.pos, look.yaw, mv.0.stance).with_body(loadout.0.body_now(&data, &items.0));
        sp.history.push(tick, pose, keep);
        // A grenade left the hand or a launcher: the host flies it (`throwables::host_step`).
        for mut launch in [ev.throw.launched, ev.grenade.fired].into_iter().flatten() {
            launch.team = infos.get(entity).ok().and_then(|info| info.team);
            vitals.protected_s = 0.0;
            launches.write(crate::throwables::ThrowLaunched { owner: id.0, launch });
        }

        // A launcher's shot is its grenade (above): no bullet, no claim, only our own recoil.
        if let Some(shot) = ev.weapon.shot
            && held.spec(&data).ballistics == vetf_sim::data::Ballistics::Grenade
        {
            if local {
                let origin = mv.0.eye_pos();
                local_shots.write(LocalShot { shot, player: id.0, origin, yaw: frame.yaw, pitch: frame.pitch });
            }
        } else if let Some(shot) = ev.weapon.shot {
            debug!("{:x} fired shot {} at tick {tick}", id.0, shot.seq);
            vitals.protected_s = 0.0;
            let origin = mv.0.eye_pos();
            // The hip sway (the Warden's) moves where the shot leaves; the claim check uses the same aim.
            let (aim_yaw, aim_pitch) = shot.aim(frame.yaw, frame.pitch);
            let aim = view_dir(aim_yaw, aim_pitch);
            // A shotgun's pellets (round 5): how many and their cone, kept with the shot for the claims' check.
            let (pellets, cone_deg) = pellet_pattern(&data, &held, shot.ammo_slot).unwrap_or((1, 0.0));
            let fired_shot = FiredShot::bullet(shot.seq, tick, origin, aim, shot.spread_deg, shot.ammo_slot);
            // What its bullets bring to a wall (DESIGN_DELTAS 69): the claims are re-traced with it.
            let round = data.round(held.spec(&data), held.ammo(shot.ammo_slot));
            sp.shots.push_back(FiredShot { pellets, cone_deg, slot: shot.slot, round, ..fired_shot });
            while sp.shots.len() > 64 {
                sp.shots.pop_front();
            }
            let seed = shot_seed(id.0, shot.seq);
            let dir = shot_direction(aim_yaw, aim_pitch, shot.spread_deg, seed);
            let range = held.spec(&data).max_range_m;
            fired.push(HostShot {
                shooter: entity,
                id: id.0,
                peer: sp.peer,
                link: sp.link,
                seq: shot.seq,
                origin,
                dir,
                dirs: shot_dirs(&data, &held, shot.ammo_slot, dir, seed),
                range,
                round,
                local,
                bot: bot.is_some(),
                sig: held.signature(&data),
            });
            if local {
                local_shots.write(LocalShot { shot, player: id.0, origin, yaw: frame.yaw, pitch: frame.pitch });
            }
        }
    }
    // Where each shot ends for everyone else: at the first body it met (as its shooter saw it), else where the level
    // stopped it, which takes a bullet hole. It flies on through what its round can pass (bullet penetration,
    // DESIGN_DELTAS 69), leaving a hole in and out of each. A shot into a player left a hole on the wall behind them
    // (finding F8). A shotgun shot does this for each of its pellets.
    for s in fired {
        let team = infos.get(s.shooter).ok().and_then(|i| i.team);
        // The host's own shots and its bots' see everyone where they are now: the first enemy body on the line.
        let body_on = |dir: Vec3| {
            players
                .iter()
                .filter(|(e, .., vitals, _, _, _, _)| *e != s.shooter && !vitals.health.dead)
                .filter(|(e, ..)| hostile(team, infos.get(*e).ok().and_then(|i| i.team)))
                .filter_map(|(_, pid, _, mv, _, _, lo, _, look, ..)| {
                    let pose = Pose::new(mv.0.pos, look.yaw, mv.0.stance).with_body(lo.0.body(&data));
                    vetf_sim::hitbox::raycast(&data, &pose, s.origin, dir, s.range).map(|(z, t)| (pid.0, z, t))
                })
                .min_by(|a, b| a.2.total_cmp(&b.2))
        };
        let mut ends = Vec::with_capacity(s.dirs.len());
        let mut bot_lines = Vec::new();
        for (i, &dir) in s.dirs.iter().enumerate() {
            // As the level stands this tick: a pane another shot broke this tick still costs glass's share.
            let flight = data.penetration.trace_as_of(&level.world, s.origin, dir, s.range, s.round, tick);
            // Where it stopped: its hole's face (`world_hit`), and how far it got into what stopped it.
            let world_hit = flight.stop;
            let body = (s.local || s.bot).then(|| body_on(dir)).flatten();
            // A bot has no client to claim its hits: the host claims for it, and the claim goes through the same
            // check and damage as everyone's (`resolve_claims`). A body anywhere before the bullet stopped counts.
            if s.bot {
                let stopped = flight.stop.map(|(_, normal)| (flight.end, normal));
                bot_lines.push(bot_claim(s.seq, s.origin, dir, tick, stopped, body));
            }
            let body_t = if s.local || s.bot {
                body.map(|b| b.2)
            } else {
                // A joined player's own client decided what the shot hit, against the bodies it saw: its claim
                // (sent with the shot, so it is usually here before the host simulates the shot).
                claims
                    .0
                    .iter()
                    .filter(|p| p.link == s.link && p.claim.seq == s.seq)
                    .find_map(|p| claimed_point(&p.claim, i))
                    .map(|point| point.distance(s.origin))
            };
            let (end, impact) = shot_end(s.origin, dir, s.range, world_hit, body_t);
            // Breakable glass (DESIGN_DELTAS 106): every pane its flight reached before it ended shatters now. It flew on
            // through them at glass's cost; the claims' re-trace (as of this tick) still sees them.
            let reached = end.distance(s.origin) + 1e-3;
            for &(pane, at) in flight.struck.iter().filter(|p| p.1 <= reached) {
                if level.world.break_pane(pane as usize, tick) {
                    let print = level.world.pane_print(pane as usize);
                    let at = s.origin + dir * at;
                    panes.write(crate::glass::PaneBroke(vetf_net::BrokenPane { pane, print, tick, at, dir }));
                }
            }
            // Our own client never receives the shot fx sent to the clients, so the host draws other players'
            // tracers and bullet holes here (its own shots go through `LocalShot` like everyone's).
            if !s.local {
                feedback.tracers.push((s.origin, end, 0.0, false, s.sig.tracer, s.sig.beam));
                if i == 0 {
                    feedback.flashes.push(MuzzleFlash::of_other(s.origin, end, s.sig.flash));
                    feedback.gunfire.push(vetf_sim::minimap::Gunshot {
                        shooter: s.id,
                        at: s.origin,
                        suppressed: s.sig.suppressed,
                    });
                }
                feedback.bullet_paths.push((s.origin, end));
                // In and out of every surface it went through, and where it stopped.
                feedback.mark_shot(crate::client::shot_marks(&data, &level.world, s.origin, end).0, s.sig.beam);
                if s.sig.beam && impact.is_none() && end.distance(s.origin) < s.range - 0.5 {
                    // An energy beam crackles on the body it hit (NEW_GUNS.md).
                    feedback.beam_sparks.push((end, -dir));
                }
                // One crack per shot: the first pellet's (it flies near the middle).
                if i == 0 {
                    let heard =
                        crate::sound::HeardBullet { shooter: s.id, from: s.origin, to: end, impact: impact.is_some() };
                    feedback.heard_bullets.push(heard);
                }
            }
            ends.push(end);
        }
        for claim in bot_shot_claims(s.dir, bot_lines) {
            claims.0.push(PendingClaim { link: s.link, claim, age: 0 });
        }
        if let Some(server) = server {
            let msg = ShotFx { shooter: s.id, origin: s.origin, end: ends[0], pellets: ends[1..].to_vec() };
            if let Err(e) = fx.send::<_, FxChannel>(&msg, server, &joined_except(s.peer)) {
                warn!("shot fx not sent: {e:?}");
            }
        }
    }
}

/// Where a claim says pellet `i` of its shot hit (a bullet is pellet 0), if it says so.
fn claimed_point(claim: &ShotClaim, i: usize) -> Option<Vec3> {
    if claim.pellets.is_empty() {
        (i == 0).then_some(claim.hit.point)
    } else {
        claim.pellets.iter().find(|h| h.pellet as usize == i).map(|h| h.point)
    }
}

/// A shot the host simulated this tick, for its effects once every player has moved.
struct HostShot {
    shooter: Entity,
    id: u64,
    peer: PeerId,
    link: Entity,
    seq: u32,
    origin: Vec3,
    /// The shot's own direction (the view with its spread).
    dir: Vec3,
    /// Where it sends each bullet or pellet ([`shot_dirs`]): `dir` alone for a bullet.
    dirs: Vec<Vec3>,
    range: f32,
    /// What its bullets bring to a wall (bullet penetration).
    round: vetf_sim::penetration::Round,
    local: bool,
    /// A test bot's shot (`bots.rs`).
    bot: bool,
    /// How it shows (round 5): a suppressor hides the flash and dims the tracer.
    sig: vetf_sim::data::ShotSignature,
}

/// What a test bot's shot hit, as a claim for the host's normal check (`resolve_claims`): the first enemy
/// `body` on its line (victim id, zone, distance) unless the level stops it first (`world_hit`: how far the bullet got,
/// through what it could pass). `None` for a miss.
pub(crate) fn bot_claim(
    seq: u32,
    origin: Vec3,
    dir: Vec3,
    tick: u32,
    world_hit: Option<(f32, Vec3)>,
    body: Option<(u64, Zone, f32)>,
) -> Option<ShotClaim> {
    let (victim, zone, t) = body?;
    if world_hit.is_some_and(|(d, _)| d <= t) {
        return None;
    }
    let hit = vetf_sim::hitbox::HitClaim { origin, dir, view_tick: tick as f32, zone, point: origin + dir * t };
    Some(ShotClaim { seq, victim, hit, pellets: vec![] })
}

/// A bot's shot as the claims a client would send (round 5): a bullet's one claim as it is; a shotgun shot's
/// pellets (`lines[i]`: pellet `i`'s [`bot_claim`] along its own direction) grouped into one claim per victim,
/// carrying the shot's own direction `base` and each pellet that hit.
pub(crate) fn bot_shot_claims(base: Vec3, lines: Vec<Option<ShotClaim>>) -> Vec<ShotClaim> {
    if lines.len() <= 1 {
        return lines.into_iter().flatten().collect();
    }
    let mut out: Vec<ShotClaim> = Vec::new();
    for (i, c) in lines.into_iter().enumerate() {
        let Some(c) = c else { continue };
        let pellet = vetf_sim::hitbox::PelletHit { pellet: i as u8, zone: c.hit.zone, point: c.hit.point };
        match out.iter_mut().find(|o| o.victim == c.victim) {
            Some(o) => o.pellets.push(pellet),
            None => out.push(ShotClaim {
                hit: vetf_sim::hitbox::HitClaim { dir: base, ..c.hit },
                pellets: vec![pellet],
                ..c
            }),
        }
    }
    out
}

/// Where a shot's tracer ends and the normal of the level surface it marks: at the first body it met
/// (`body_t` along it, no mark), else where it met the level (a mark), else at its range.
pub fn shot_end(
    origin: Vec3,
    dir: Vec3,
    range: f32,
    world_hit: Option<(f32, Vec3)>,
    body_t: Option<f32>,
) -> (Vec3, Option<Vec3>) {
    match (body_t, world_hit) {
        (Some(b), w) if w.is_none_or(|(d, _)| b < d) => (origin + dir * b.min(range), None),
        (_, Some((d, normal))) => (origin + dir * d, Some(normal)),
        (_, None) => (origin + dir * range, None),
    }
}

/// Snapshot of what a claim needs from the shooter.
struct Shooter {
    entity: Entity,
    id: u64,
    team: Option<Team>,
    shot: FiredShot,
    loadout: Loadout,
}

#[allow(clippy::type_complexity, clippy::too_many_arguments)]
pub(crate) fn resolve_claims(
    data: Res<Data>,
    level: Option<Res<CurrentLevel>>,
    timeline: Res<LocalTimeline>,
    time: Res<Time>,
    mut pending: ResMut<PendingClaims>,
    mut players: Query<(Entity, &PlayerId, &PlayerInfo, &PlayerLoadout, &mut Vitals, &PlayerMove, &mut ServerPlayer)>,
    mut confirms: Query<&mut MessageSender<HitConfirm>>,
    mut damage: Query<&mut MessageSender<DamageTaken>>,
    matches: Query<&MatchState>,
    mut deaths: MessageWriter<PlayerDied>,
    mut guards: (Query<&mut PlayerItems>, ClientLinks<GuardSpark>),
) {
    let Some(level) = level else { return };
    // No damage in the lobby (bots, a held trigger) nor in the intermission after a match (the winner is
    // decided): claims are dropped.
    if matches.iter().next().is_some_and(|m| !takes_damage(m.phase)) {
        pending.0.clear();
        return;
    }
    let rules = match_rules(&matches);
    let tick = timeline.tick().0;
    let sv = &data.combat.shot_validation;
    let (wait, grace) = (data.net.ticks(sv.claim_wait_s), data.net.ticks(sv.dead_shooter_grace_s));
    let mut keep = Vec::new();
    for mut p in std::mem::take(&mut pending.0) {
        p.age += 1;
        let shooter = players.iter().find(|(.., sp)| sp.link == p.link).and_then(|(e, id, info, lo, v, _, sp)| {
            let shot = sp.shots.iter().find(|s| s.seq == p.claim.seq)?;
            (!v.health.dead || shot.tick + grace >= tick).then(|| Shooter {
                entity: e,
                id: id.0,
                team: info.team,
                shot: *shot,
                loadout: lo.0.clone(),
            })
        });
        let Some(shooter) = shooter else {
            if p.age == wait {
                debug!("claim {} expired: no matching shot", p.claim.seq);
            }
            if p.age < wait {
                keep.push(p);
            }
            continue;
        };
        let Some((victim_e, ..)) = players.iter().find(|(_, id, ..)| id.0 == p.claim.victim) else { continue };
        let Ok((_, _, vinfo, vloadout, mut vitals, _, mut vsp)) = players.get_mut(victim_e) else { continue };
        if victim_e == shooter.entity
            || vitals.health.dead
            || vitals.protected_s > 0.0
            || !hostile(shooter.team, vinfo.team)
        {
            continue;
        }
        // The gun that fired the shot (its slot was kept with it), whatever is in hand now.
        let gun = shooter.loadout.gun(shooter.shot.slot).unwrap_or(&shooter.loadout.weapon);
        let weapon = gun.spec(&data);
        // A bullet is checked as one; a shotgun shot's claim pellet by pellet (round 5), each pellet where the
        // shot's seed sends it, and each re-traced through the walls on its way (DESIGN_DELTAS 69). What lands:
        // (pellet, zone, range, the share of its damage the walls left, how many walls).
        let (world, history, max_range) = (&level.world, &vsp.history, weapon.max_range_m);
        let landed: Vec<(u8, Zone, f32, f32, u8)> = if p.claim.pellets.is_empty() {
            match validate_claim(&data, world, &shooter.shot, &p.claim.hit, history, tick, max_range) {
                Verdict::Hit { zone, range_m, wall_mult, walls } => vec![(0, zone, range_m, wall_mult, walls)],
                Verdict::Rejected(why) => {
                    debug!("claim {} from {:x} rejected: {why:?}", p.claim.seq, shooter.id);
                    continue;
                }
            }
        } else {
            let seed = shot_seed(shooter.id, p.claim.seq);
            let (claim, pellets) = (&p.claim.hit, &p.claim.pellets);
            validate_pellets(&data, world, &shooter.shot, seed, claim, pellets, history, tick, max_range)
                .into_iter()
                .filter_map(|(i, verdict)| match verdict {
                    Verdict::Hit { zone, range_m, wall_mult, walls } => Some((i, zone, range_m, wall_mult, walls)),
                    Verdict::Rejected(why) => {
                        debug!("claim {} pellet {i} from {:x} rejected: {why:?}", p.claim.seq, shooter.id);
                        None
                    }
                })
                .collect()
        };
        // SCRAP CLAW's raised guard (DIRECTION_LOG 34): a bullet from its front that meets the raised claw first, on
        // the pose rewound to where the shooter saw it, is blocked: no damage, sparks off the claw, and the guard pays
        // `per_block` energy for it.
        let claimed_all = landed.iter().fold(0u16, |bits, (i, ..)| bits | 1 << i);
        let landed = guard_filter(&data, &p.claim, &landed, &vsp.history, tick, vloadout, victim_e, &mut guards);
        let Some(&(_, first_zone, range, ..)) = landed.first() else {
            // Every bullet of it was blocked: it is spent all the same.
            if let Ok((.., mut ssp)) = players.get_mut(shooter.entity)
                && let Some(shot) = ssp.shots.iter_mut().find(|s| s.seq == p.claim.seq)
            {
                shot.claimed |= claimed_all;
            }
            continue;
        };
        let claimed = claimed_all;
        let pellets: Vec<PelletLanded> = landed
            .iter()
            .map(|&(i, zone, range_m, wall_mult, _)| PelletLanded {
                zone,
                range_m,
                // pellet 0 (a bullet) rolls as a bullet always has
                bypass_roll: bypass_roll(shooter.id, p.claim.seq ^ ((i as u32) << 24), p.claim.victim),
                wall_mult,
            })
            .collect();
        let halo_spec = vloadout.0.halo;
        let (mut halo, mut health) = (vitals.halo, vitals.health);
        let mut report = resolve_pellets(
            weapon,
            gun.ammo(shooter.shot.ammo_slot),
            &pellets,
            &data.weapons.spill_to_torso,
            &halo_spec,
            &mut halo,
            &mut health,
        );
        let zone = report.zone.unwrap_or(first_zone);
        info!("hit: {:x} -> {:x} {zone:?} at {range:.1} m ({} landed)", shooter.id, p.claim.victim, landed.len());
        one_shot_kill(&data, &mut report, &mut health);
        vsp.last_attacker = Some(shooter.entity);
        vsp.shot_through_wall = landed.iter().any(|&(.., walls)| walls > 0);
        // The death screen's recap: what this life took, and (below) what the shooter's life dealt to this
        // life of the victim's.
        let hit = Hit {
            shooter: shooter.id,
            victim: p.claim.victim,
            victim_life: vsp.life.number,
            weapon: &weapon.id,
            zone,
            shield: report.absorbed,
            health: report.to_hp,
            range_m: range,
            from: shooter.shot.origin,
            at_s: time.elapsed_secs_f64(),
        };
        vsp.life.took(&hit);
        vitals.wounds.sync(&mut health, &rules);
        vitals.halo = halo;
        vitals.health = health;
        if report.to_hp > 0.0 {
            vitals.wounds.tag_slow_s = data.combat.wounded.tag_slow_s;
        }
        let victim_link = vsp.link;
        let kind = if report.killed {
            HitKind::Kill
        } else if report.absorbed > 0.0 && report.to_hp <= 0.0 {
            HitKind::Shield
        } else {
            HitKind::Health
        };
        if let Ok(mut s) = confirms.get_mut(p.link) {
            s.send::<ReliableChannel>(HitConfirm {
                victim: p.claim.victim,
                zone,
                kind,
                shield_broke: report.shield_broke,
                seq: p.claim.seq,
                point: p.claim.hit.point,
                pellets: landed.len() as u8,
                tier: HitConfirm::shield_tier(halo_spec.tiers[zone], report.absorbed),
            });
        }
        if let Ok(mut s) = damage.get_mut(victim_link) {
            s.send::<ReliableChannel>(DamageTaken { from: shooter.shot.origin, zone, shield: report.hit_shield() });
        }
        if report.killed {
            deaths.write(PlayerDied {
                victim: victim_e,
                killer: Some(shooter.entity),
                zone: Some(zone),
                cause: DeathCause::Shot,
            });
        }
        if let Ok((.., v, _, mut ssp)) = players.get_mut(shooter.entity) {
            // Each bullet and pellet lands once: a second claim of it is refused.
            if let Some(shot) = ssp.shots.iter_mut().find(|s| s.seq == p.claim.seq) {
                shot.claimed |= claimed;
            }
            ssp.life.dealt(&hit);
            // A trade: the shooter died before this shot was confirmed, so their recap gets it too.
            ssp.recap_due |= v.health.dead;
        }
    }
    pending.0 = keep;
}

/// The bullets of a claim that the victim's raised claw guard does not stop (SCRAP CLAW, DIRECTION_LOG 34), with
/// the effects of those it does ([`guard_split`]): each blocked one costs the guard `per_block` energy (now, on the
/// host's state: the owner's prediction rolls back to it) and throws sparks for everyone ([`GuardSpark`]).
#[allow(clippy::too_many_arguments)]
fn guard_filter(
    data: &GameData,
    claim: &ShotClaim,
    landed: &[(u8, Zone, f32, f32, u8)],
    history: &vetf_sim::hitbox::PoseHistory,
    tick: u32,
    vloadout: &PlayerLoadout,
    victim: Entity,
    (items, links): &mut (Query<&mut PlayerItems>, ClientLinks<GuardSpark>),
) -> Vec<(u8, Zone, f32, f32, u8)> {
    let (kept, blocked) = guard_split(data, claim, landed, history, tick, &vloadout.0.frame);
    if let Some(abilities) = data.frame(&vloadout.0.frame).claw_abilities() {
        for at in blocked {
            if let Ok(mut it) = items.get_mut(victim) {
                it.0.claw.block(abilities, data.net.tick_hz);
            }
            send_to_every_client(links, GuardSpark { victim: claim.victim, at, from: claim.hit.origin });
        }
    }
    kept
}

/// Which bullets of a claim on a player of `frame` its raised claw guard stops: each bullet's line (from the claim's
/// origin to where it says it landed) checked on the victim's pose rewound to the shooter's view
/// ([`vetf_sim::hitbox::guard_blocks`]: the raised claw first, from the front arc). (the bullets that go on, where
/// each blocked one met the claw).
pub fn guard_split(
    data: &GameData,
    claim: &ShotClaim,
    landed: &[(u8, Zone, f32, f32, u8)],
    history: &vetf_sim::hitbox::PoseHistory,
    tick: u32,
    frame: &str,
) -> (Vec<(u8, Zone, f32, f32, u8)>, Vec<Vec3>) {
    let Some(abilities) = data.frame(frame).claw_abilities() else { return (landed.to_vec(), Vec::new()) };
    let sv = &data.combat.shot_validation;
    let view = claim.hit.view_tick.clamp(tick as f32 - sv.max_rewind_s * data.net.tick_hz as f32, tick as f32);
    let Some(pose) = history.sample(view) else { return (landed.to_vec(), Vec::new()) };
    let origin = claim.hit.origin;
    let point = |i: u8| -> Vec3 {
        if claim.pellets.is_empty() {
            claim.hit.point
        } else {
            claim.pellets.iter().find(|h| h.pellet == i).map_or(claim.hit.point, |h| h.point)
        }
    };
    let (mut kept, mut blocked) = (Vec::new(), Vec::new());
    for &l in landed {
        let dir = (point(l.0) - origin).normalize_or_zero();
        match vetf_sim::hitbox::guard_blocks(data, &pose, origin, dir, abilities.guard.front_arc_deg) {
            Some(at) => blocked.push(at),
            None => kept.push(l),
        }
    }
    (kept, blocked)
}

/// Shots hurt only while the match is live: not in the lobby, nor in the intermission once it has ended.
pub fn takes_damage(phase: MatchPhase) -> bool {
    phase == MatchPhase::Live
}

/// A kill's mark on the match: whether it counts (a live deathmatch, an enemy killed), and in team deathmatch
/// a point for the killer's team. Free-for-all reads each player's kills instead, so nothing is added here.
fn score_kill(m: &mut MatchState, killer: Option<Team>, victim: Option<Team>) -> bool {
    if !m.mode.scores_kills() || m.phase != MatchPhase::Live || !hostile(killer, victim) {
        return false;
    }
    // FRONTLINE: the posts decide the match, kills only clear the zone (and still count on the scoreboard).
    match killer.filter(|_| m.has_teams() && !m.mode.is_frontline()) {
        Some(Team::A) => m.score_a += 1,
        Some(Team::B) => m.score_b += 1,
        None => {}
    }
    true
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub(crate) fn handle_deaths(
    data: Res<Data>,
    time: Res<Time>,
    mut died: MessageReader<PlayerDied>,
    mut players: Query<(&PlayerId, &PlayerInfo, &mut Vitals, &mut Score, &mut PlayerMove, &mut ServerPlayer)>,
    mut weapons: Query<(&mut PlayerWeapon, &PlayerLoadout, Option<&mut PlayerItems>)>,
    mut matches: Query<&mut MatchState>,
    mut feed: MessageWriter<FeedOut>,
    mut streaks: MessageWriter<StreakOut>,
    mut kills: Local<u64>,
) {
    let mode = matches.iter().next().map_or(MatchMode::Tdm, |m| m.mode);
    // Kills and deaths count only in a live match (the range is always live): a fall or a bleed-out in the
    // lobby or in the intermission after the winner is decided leaves the standings alone.
    let counts = matches.iter().next().is_none_or(|m| m.phase == MatchPhase::Live);
    let rules = data.rules.deathmatch(mode);
    let now = time.elapsed_secs_f64();
    for d in died.read() {
        let killer = d.killer.filter(|k| *k != d.victim);
        let killer_id = killer.and_then(|k| players.get(k).ok()).map(|p| p.0.0);
        let Ok((vid, vinfo, mut v, mut score, mut mv, mut vsp)) = players.get_mut(d.victim) else { continue };
        v.health.dead = true;
        // The host's lobby setting (the mode's `rules.ron` value until it changes it).
        v.respawn_s = matches.iter().next().map_or(rules.respawn_s, |m| m.settings.respawn_s);
        // In a live match the death screen waits for RESPAWN; elsewhere (the lobby, the end of a match) the
        // timer alone brings them back, as before.
        v.awaiting_respawn = counts;
        if counts {
            score.deaths += 1;
        }
        mv.0.vel = Vec3::ZERO;
        let (victim_id, victim_team) = (vid.0, vinfo.team);
        // Dying ends the streak (any death: a fall or a teamkill too); a long one is in the kill feed.
        let ended = score.streak;
        score.streak = streak::after_death(ended);
        // ... and its bounty speed with it.
        v.wounds.bounty_speed = 0.0;
        if counts && data.rules.streaks.announces_end(ended) {
            let news = StreakNews::Ended { player: victim_id, by: killer_id, kills: ended, cause: d.cause };
            streaks.write(StreakOut(news));
        }
        vsp.life.died(now);
        let victim_life = vsp.life.number;
        // Shot dead through a wall: the feed line says so.
        let through = d.cause == DeathCause::Shot && vsp.shot_through_wall;
        // Assists: everyone else who hurt this life enough, recently (team deathmatch: the victim's enemies).
        // The same for any cause: a fall, the level, bleeding or (later) fire right after a fight still credits
        // the ones who hurt them (with no killer, nobody is left out as one). The most damage first.
        let helpers = vsp.life.assisters(killer_id, now, rules.assist_min_damage, rules.assist_window_s);
        let mut assists = Vec::new();
        if counts {
            for helper in helpers {
                if let Some((id, info, _, mut s, _, _)) = players.iter_mut().find(|p| p.0.0 == helper)
                    && id.0 != victim_id
                    && hostile(info.team, victim_team)
                {
                    s.assists += 1;
                    assists.push(id.0);
                }
            }
        }
        if let Some(k) = killer.filter(|_| counts)
            && let Ok((kid, kinfo, mut kv, mut kscore, _, mut ksp)) = players.get_mut(k)
        {
            kscore.kills += 1;
            // When they reached this kill count: the free-for-all tie-break.
            *kills += 1;
            ksp.kill_seq = *kills;
            // The killer's death screen: a kill icon (a trade: their recap, already sent, goes out again).
            ksp.life.killed(victim_id, victim_life, d.zone);
            ksp.recap_due |= kv.health.dead && ksp.death.is_some();
            if let Some(mut m) = matches.iter_mut().next()
                && score_kill(&mut m, kinfo.team, victim_team)
            {
                // Every kill tops up a magazine (user direction), so a good run keeps going.
                if let Ok((mut w, l, _)) = weapons.get_mut(k) {
                    let cap = l.0.held(&w.0).mag_capacity;
                    w.0.refill_mags(m.settings.kill_refill_mags, cap);
                }
                // One more in a row, unless the killer is already dead (a trade: that life is over). The battle
                // royale has no streak rewards: everything comes from loot.
                if !kv.health.dead && m.mode.is_deathmatch() {
                    kscore.streak = streak::after_kill(kscore.streak);
                    // The bounty (free-for-all): faster with every kill from its streak on, up to the cap.
                    kv.wounds.bounty_speed = data.rules.streaks.bounty_speed(m.mode, kscore.streak);
                    if let Some(tier) = data.rules.streaks.tier(kscore.streak) {
                        if let Ok((mut w, l, mut items)) = weapons.get_mut(k) {
                            let cap = l.0.held(&w.0).mag_capacity;
                            let Vitals { health, halo, wounds, .. } = &mut *kv;
                            // A grenade reward goes to the hand (the HUD shows its line while there is one).
                            let mut no_hand = vetf_sim::throwable::ThrowKit::default();
                            let throws = match items.as_mut() {
                                Some(it) => &mut it.0.throw.left,
                                None => &mut no_hand,
                            };
                            let target = streak::RewardTarget {
                                health,
                                halo,
                                halo_spec: &l.0.halo,
                                weapon: &mut w.0,
                                mag_capacity: cap,
                                throws,
                            };
                            streak::apply_rewards(&tier.rewards, target);
                            wounds.sync(health, &data.rules.rulesets.get(m.mode));
                        }
                        streaks.write(StreakOut(StreakNews::Reached { player: kid.0, kills: kscore.streak }));
                    }
                }
            }
        }
        let line = KillFeed { killer: killer_id, victim: victim_id, zone: d.zone, assists, cause: d.cause, through };
        feed.write(FeedOut(line));
        if let Ok((.., mut sp)) = players.get_mut(d.victim) {
            sp.death = Some((killer_id, d.zone));
            sp.recap_due = true;
            sp.respawn_asked = false;
        }
    }
}

/// Every kill feed line goes to every client, the host's own included (see [`send_to_every_client`]).
fn send_kill_feed(mut out: MessageReader<FeedOut>, mut feed: ClientLinks<KillFeed>) {
    for line in out.read() {
        send_to_every_client(&mut feed, line.0.clone());
    }
}

/// Kill streak news goes to every client too, the host's own included, after the kill feed's line.
fn send_streak_news(mut out: MessageReader<StreakOut>, mut links: ClientLinks<StreakNews>) {
    for news in out.read() {
        send_to_every_client(&mut links, news.0);
    }
}

/// The death screen's recap goes to each player who died this tick (and again to a dead player whose last
/// shots landed since), through their own link's sender: that one reaches the host's own client too (see
/// [`send_to_every_client`]).
fn send_recaps(mut players: Query<&mut ServerPlayer>, mut senders: Query<&mut MessageSender<LifeRecap>>) {
    for mut sp in &mut players {
        if !sp.recap_due {
            continue;
        }
        sp.recap_due = false;
        let Some((killer, zone)) = sp.death else { continue };
        if let Ok(mut s) = senders.get_mut(sp.link) {
            s.send::<ReliableChannel>(sp.life.recap(killer, zone));
        }
    }
}

/// The death screen's RESPAWN: the player asks to come back (the host still waits for the timer).
fn receive_respawn_requests(
    mut links: Query<(Entity, &mut MessageReceiver<RespawnRequest>), With<ClientOf>>,
    mut players: Query<(&PlayerInfo, &Vitals, &mut ServerPlayer)>,
) {
    for (link, mut rx) in &mut links {
        if rx.receive().count() == 0 {
            continue;
        }
        for (info, v, mut sp) in &mut players {
            if sp.link == link && v.health.dead {
                debug!("{} asks to respawn", info.name);
                sp.respawn_asked = true;
            }
        }
    }
}

/// Is a dead player respawned now? Once the timer (`respawn_s`, counting down past 0) is out: at once after a
/// reset or outside a live match, else when they ask (RESPAWN) or, failing that, `auto_s` after the timer.
pub fn respawn_due(respawn_s: f32, awaiting: bool, asked: bool, auto_s: f32) -> bool {
    respawn_s <= 0.0 && (!awaiting || asked || respawn_s <= -auto_s.max(0.0))
}

/// The message senders of every connected client: the joined players' links and the host's own client.
pub(crate) type ClientLinks<'w, 's, M> =
    Query<'w, 's, &'static mut MessageSender<M>, (With<ClientOf>, With<Connected>)>;

/// Queues `msg` once for every connected player, the host included. lightyear's `ServerMultiMessageSender`
/// writes into each link's transport, but the host's in-process client never reads a transport (it only gets
/// what is queued on its own `MessageSender`), so the kill feed sent that way reached every joined player and
/// never the host.
pub(crate) fn send_to_every_client<M: lightyear::prelude::Message + Clone>(links: &mut ClientLinks<M>, msg: M) {
    for mut link in links.iter_mut() {
        link.send::<ReliableChannel>(msg.clone());
    }
}

/// The host's own client: lightyear gives it this peer id.
const HOST_PEER: PeerId = PeerId::Local(0);

/// Every joined player but `peer`, for the multi-sender. The host's own client is left out: it never reads what
/// the multi-sender queues for it (see [`send_to_every_client`]), so those copies only piled up in memory; the
/// host draws other players' shots itself.
fn joined_except(peer: PeerId) -> NetworkTarget {
    NetworkTarget::AllExcept(vec![peer, HOST_PEER].into())
}

#[cfg(test)]
mod shot_tests {
    use super::*;

    /// A shot into a player ends on them and marks nothing; one that misses marks the wall (finding F8: the
    /// host used to put a hole on the wall behind the player hit).
    #[test]
    fn a_shot_into_a_player_ends_on_them_without_a_hole() {
        let wall = Some((10.0, Vec3::NEG_Z));
        let (o, d) = (Vec3::ZERO, Vec3::Z);
        assert_eq!(shot_end(o, d, 100.0, wall, Some(4.0)), (Vec3::Z * 4.0, None), "the body in front of the wall");
        assert_eq!(shot_end(o, d, 100.0, wall, None), (Vec3::Z * 10.0, Some(Vec3::NEG_Z)), "a miss: the hole");
        assert_eq!(shot_end(o, d, 100.0, wall, Some(12.0)).1, Some(Vec3::NEG_Z), "a body behind the wall: the hole");
        assert_eq!(shot_end(o, d, 50.0, None, None), (Vec3::Z * 50.0, None), "into the sky");
        assert_eq!(shot_end(o, d, 50.0, None, Some(20.0)), (Vec3::Z * 20.0, None));
    }

    /// A bot's shot is claimed for it when an enemy body is on its line before the level, at that point.
    #[test]
    fn a_bots_hit_is_claimed_only_in_front_of_the_wall() {
        let (o, d) = (Vec3::new(0.0, 1.6, 0.0), Vec3::NEG_Z);
        let body = Some((7, Zone::Head, 12.0));
        let claim = bot_claim(3, o, d, 500, Some((20.0, Vec3::Z)), body).expect("the body is in front");
        assert_eq!((claim.seq, claim.victim, claim.hit.zone), (3, 7, Zone::Head));
        assert_eq!((claim.hit.point, claim.hit.view_tick), (Vec3::new(0.0, 1.6, -12.0), 500.0));
        assert!(bot_claim(3, o, d, 500, Some((8.0, Vec3::Z)), body).is_none(), "the wall first");
        assert!(bot_claim(3, o, d, 500, None, None).is_none(), "a miss");
        assert!(bot_claim(3, o, d, 500, None, body).is_some(), "nothing behind them");
    }

    /// A bot's shotgun shot (round 5): the pellets that hit are claimed in one claim per victim, carrying the shot's
    /// own direction, and every one of them passes the host's pellet-by-pellet check (the host derives the same
    /// pellets from the shot's seed). A bullet stays one plain claim.
    #[test]
    fn a_bots_pellets_are_claimed_per_victim_and_pass_the_check() {
        use vetf_sim::hitbox::{PoseHistory, validate_pellets};
        let d = GameData::embedded();
        let world = Level::default().world;
        let victims = [(7u64, Vec3::new(-0.3, 0.0, -5.0)), (9, Vec3::new(0.3, 0.0, -5.0))];
        let pose = |pos| Pose::new(pos, 0.0, vetf_sim::movement::Stance::Stand);
        let origin = Vec3::new(0.0, 1.6, 0.0);
        let base = (Vec3::new(0.0, 1.1, -5.0) - origin).normalize();
        let (count, cone, seq, tick) = (8u8, 2.6_f32, 11u32, 300u32);
        let seed = shot_seed(bots_id(), seq);
        let lines: Vec<Option<ShotClaim>> = vetf_sim::weapon::pellet_dirs(base, cone, count, seed)
            .into_iter()
            .map(|dir| {
                let body = victims
                    .iter()
                    .filter_map(|(id, at)| {
                        vetf_sim::hitbox::raycast(&d, &pose(*at), origin, dir, 80.0).map(|(z, t)| (*id, z, t))
                    })
                    .min_by(|a, b| a.2.total_cmp(&b.2));
                bot_claim(seq, origin, dir, tick, None, body)
            })
            .collect();
        let landed = lines.iter().flatten().count();
        let claims = bot_shot_claims(base, lines);
        assert_eq!(claims.len(), 2, "both players took pellets: one claim each");
        assert_eq!(claims.iter().map(|c| c.pellets.len()).sum::<usize>(), landed);
        let shot = FiredShot { pellets: count, cone_deg: cone, ..FiredShot::bullet(seq, tick, origin, base, 0.0, 0) };
        for c in &claims {
            assert_eq!(c.hit.dir, base, "the shot's own direction");
            let mut history = PoseHistory::default();
            let at = victims.iter().find(|v| v.0 == c.victim).unwrap().1;
            history.push(tick, pose(at), 120);
            let verdicts = validate_pellets(&d, &world, &shot, seed, &c.hit, &c.pellets, &history, tick, 80.0);
            assert!(verdicts.iter().all(|(_, v)| matches!(v, Verdict::Hit { .. })), "{verdicts:?}");
        }
        // a bullet: one line, one plain claim
        let body = Some((7, Zone::Torso, 5.0));
        let one = bot_shot_claims(base, vec![bot_claim(seq, origin, base, tick, None, body)]);
        assert_eq!((one.len(), one[0].pellets.len()), (1, 0));
        assert_eq!(claimed_point(&one[0], 0), Some(one[0].hit.point));
        assert_eq!(claimed_point(&claims[0], claims[0].pellets[0].pellet as usize), Some(claims[0].pellets[0].point));
    }

    /// Bullet penetration (DESIGN_DELTAS 69): a bot's shot flies on through an interior wall, so the body behind it is
    /// claimed and the host's check lands it with the wall's share of the damage; behind concrete there is no claim.
    /// Its marks are a hole in and out of the wall.
    #[test]
    fn a_bots_shot_through_an_interior_wall_is_claimed_and_lands_with_the_walls_share() {
        use vetf_sim::hitbox::{PoseHistory, validate_claim};
        use vetf_sim::movement::collision::{Brush, BrushKind, Phys};
        let d = GameData::embedded();
        let wall = |phys: Phys| {
            let mut level = Level::default();
            let (a, b) = (Vec3::new(-3.0, 0.0, -4.12), Vec3::new(3.0, 3.0, -4.0));
            level.world.push(Brush::cuboid(a, b, BrushKind::Solid).with_phys(phys));
            level
        };
        let origin = Vec3::new(0.0, 1.6, 0.0);
        let at = Vec3::new(0.0, 0.0, -8.0);
        let pose = Pose::new(at, 0.0, vetf_sim::movement::Stance::Stand);
        let dir = (Vec3::new(0.0, 1.1, -8.0) - origin).normalize();
        let body = vetf_sim::hitbox::raycast(&d, &pose, origin, dir, 80.0).map(|(z, t)| (7u64, z, t));
        let round = d.penetration.round("ar7_mako", vetf_sim::data::AmmoChoice::STANDARD);
        let (seq, tick) = (5u32, 300u32);
        let shot = FiredShot::bullet(seq, tick, origin, dir, 0.0, 0).with_round(round);
        let mut history = PoseHistory::default();
        history.push(tick, pose, 120);
        for (phys, through) in [(Phys::Drywall, true), (Phys::Concrete, false)] {
            let level = wall(phys);
            let flight = d.penetration.trace(&level.world, origin, dir, 80.0, round);
            let stopped = flight.stop.map(|(_, normal)| (flight.end, normal));
            let claim = bot_claim(seq, origin, dir, tick, stopped, body);
            assert_eq!(claim.is_some(), through, "{phys:?}");
            if let Some(c) = claim {
                match validate_claim(&d, &level.world, &shot, &c.hit, &history, tick, 80.0) {
                    Verdict::Hit { wall_mult, walls: 1, .. } => assert!((wall_mult - 0.6).abs() < 1e-3),
                    v => panic!("{v:?}"),
                }
                let end = c.hit.point;
                let (marks, stopped) = crate::client::shot_marks(&d, &level.world, origin, end);
                assert_eq!(marks.len(), 2, "in and out of the wall: {marks:?}");
                assert!(!stopped, "it ended on the body");
                assert!(marks[1].normal.dot(dir) > 0.0 && marks[1].exit, "the exit hole faces away");
                assert_eq!((marks[0].through, marks[1].through), (Some(marks[1].point), Some(marks[0].point)));
            }
        }
    }

    fn bots_id() -> u64 {
        crate::bots::bot_id(1)
    }
}

#[cfg(test)]
mod routing_tests {
    use super::*;
    use bevy::ecs::system::RunSystemOnce;
    use lightyear::connection::host::HostClient;
    use lightyear::prelude::client::ClientPlugins;
    use std::any::TypeId;

    /// A listen server in one app, as when hosting: lightyear's server and client plugins, the protocol, a
    /// started server, the host's own client connected through it, and two joined players' links (peers 7 and
    /// 8; not linked to a socket, so what is queued for them stays in their transports to be counted).
    fn listen_server() -> (App, Entity, [Entity; 2]) {
        let tick = std::time::Duration::from_secs_f64(1.0 / GameData::embedded().net.tick_hz as f64);
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, bevy::state::app::StatesPlugin));
        app.add_plugins((ServerPlugins { tick_duration: tick }, ClientPlugins { tick_duration: tick }));
        app.add_plugins(vetf_net::ProtocolPlugin { input_redundancy: 1 });
        // What `App::run` does before the first frame (replication builds its channel maps here).
        app.finish();
        app.cleanup();
        let server = app.world_mut().spawn((Name::new("Server"), Server::default(), Linked, Started)).id();
        let host = app.world_mut().spawn((Client, LinkOf { server })).id();
        app.world_mut().trigger(Connect { entity: host });
        let joined = [7, 8].map(|id| {
            app.world_mut().spawn((LinkOf { server }, ClientOf, Connected, RemoteId(PeerId::Netcode(id)))).id()
        });
        app.update();
        assert!(app.world().entity(host).contains::<HostClient>(), "the host's client is a host client");
        (app, host, joined)
    }

    fn host_feed(app: &mut App, host: Entity) -> Vec<KillFeed> {
        app.world_mut()
            .get_mut::<MessageReceiver<KillFeed>>(host)
            .map(|mut r| r.receive().collect())
            .unwrap_or_default()
    }

    /// Messages on channel `C` queued in a link's transport (and taken out, to count the next ones).
    fn queued<C: 'static>(app: &App, link: Entity) -> usize {
        let transport = app.world().get::<Transport>(link).unwrap();
        transport.recv_channel.try_iter().filter(|(kind, ..)| kind.0 == TypeId::of::<C>()).count()
    }

    /// Every player sees every kill exactly once, the host included (it used to see none: the feed went out
    /// through lightyear's multi-sender, which the host's own client never reads).
    #[test]
    fn every_kill_reaches_the_host_and_each_joined_player_once() {
        let (mut app, host, joined) = listen_server();
        // The assists ride along with the kill, so the host's own client gets them too.
        let kills = [
            KillFeed {
                killer: Some(7),
                victim: 0,
                zone: Some(Zone::Head),
                assists: vec![8],
                cause: DeathCause::Shot,
                through: true,
            },
            KillFeed {
                killer: None,
                victim: 8,
                zone: None,
                assists: vec![],
                cause: DeathCause::OutOfBounds,
                through: false,
            },
        ];
        for kill in kills {
            let sent = kill.clone();
            app.world_mut()
                .run_system_once(move |mut links: ClientLinks<KillFeed>| send_to_every_client(&mut links, sent.clone()))
                .unwrap();
            app.update();
            assert_eq!(host_feed(&mut app, host), vec![kill], "the host's kill feed");
            for link in joined {
                assert_eq!(queued::<ReliableChannel>(&app, link), 1, "a joined player's kill feed");
            }
            app.update();
            assert!(host_feed(&mut app, host).is_empty(), "shown once");
        }
    }

    /// Every player joining over the network hears the host's tick rate once, as they connect (a client at the
    /// other rate reconnects at it); the host's own client needs none.
    #[test]
    fn every_joiner_hears_the_hosts_tick_rate_once() {
        let (mut app, host, joined) = listen_server();
        app.insert_resource(Data(Arc::new(GameData::embedded())));
        app.add_systems(Update, announce_tick_rate);
        for link in joined {
            queued::<ReliableChannel>(&app, link);
        }
        app.update();
        app.update();
        for link in joined {
            assert_eq!(queued::<ReliableChannel>(&app, link), 1, "the rate, once");
        }
        app.update();
        for link in joined {
            assert_eq!(queued::<ReliableChannel>(&app, link), 0, "only as they connect");
        }
        let heard: Vec<TickRate> = app
            .world_mut()
            .get_mut::<MessageReceiver<TickRate>>(host)
            .map(|mut r| r.receive().collect())
            .unwrap_or_default();
        assert!(heard.is_empty(), "the host's own client runs at its rate already");
    }

    /// Kill streak news (the feed's streak lines and the map-wide banner) reaches every player once, the host's
    /// own client included, through `send_streak_news`.
    #[test]
    fn streak_news_reaches_the_host_and_each_joined_player_once() {
        let (mut app, host, joined) = listen_server();
        app.add_message::<StreakOut>();
        let news = [
            StreakNews::Reached { player: 0, kills: 3 },
            StreakNews::Reached { player: 7, kills: 5 },
            StreakNews::Ended { player: 7, by: Some(0), kills: 5, cause: DeathCause::Shot },
        ];
        for n in news {
            app.world_mut().write_message(StreakOut(n));
            app.world_mut().run_system_once(send_streak_news).unwrap();
            app.world_mut().resource_mut::<Messages<StreakOut>>().clear();
            app.update();
            let got: Vec<StreakNews> = app
                .world_mut()
                .get_mut::<MessageReceiver<StreakNews>>(host)
                .map(|mut r| r.receive().collect())
                .unwrap_or_default();
            assert_eq!(got, [n], "the host's own client");
            for link in joined {
                assert_eq!(queued::<ReliableChannel>(&app, link), 1, "a joined player");
            }
        }
    }

    /// A hit confirm and a damage indicator for the host's own player go through its link's own sender (as
    /// `resolve_claims` sends them) and arrive in the host's own client: moving them onto the multi-sender, which
    /// the host's client never reads, would silently lose the host's hit markers and damage chevrons.
    #[test]
    fn hit_confirms_and_damage_reach_the_host() {
        let (mut app, host, _) = listen_server();
        let confirm = HitConfirm {
            victim: 7,
            zone: Zone::Head,
            kind: HitKind::Health,
            shield_broke: false,
            seq: 3,
            point: Vec3::ONE,
            pellets: 1,
            tier: 0,
        };
        let damage = DamageTaken { from: Vec3::X, zone: Zone::Torso, shield: true };
        app.world_mut()
            .run_system_once(
                move |mut confirms: Query<&mut MessageSender<HitConfirm>>,
                      mut damages: Query<&mut MessageSender<DamageTaken>>| {
                    confirms.get_mut(host).expect("the host's link sends confirms").send::<ReliableChannel>(confirm);
                    damages.get_mut(host).expect("and damage").send::<ReliableChannel>(damage);
                },
            )
            .unwrap();
        app.update();
        let world = app.world_mut();
        let got: Vec<HitConfirm> =
            world.get_mut::<MessageReceiver<HitConfirm>>(host).map(|mut r| r.receive().collect()).unwrap_or_default();
        assert_eq!(got, vec![confirm], "the host's hit marker");
        let got: Vec<DamageTaken> =
            world.get_mut::<MessageReceiver<DamageTaken>>(host).map(|mut r| r.receive().collect()).unwrap_or_default();
        assert_eq!(got, vec![damage], "the host's damage chevron");
    }

    /// The death screen's recap goes out on the dead player's own link, as `send_recaps` sends it: the host's
    /// own player gets theirs in its in-process client (a multi-sender would lose it there), and a joined
    /// player's is queued for them alone.
    #[test]
    fn a_life_recap_reaches_the_host_and_only_the_dead_player() {
        let (mut app, host, joined) = listen_server();
        let mut log = LifeLog::default();
        let hit = Hit {
            shooter: 7,
            victim: 0,
            victim_life: 0,
            weapon: "ar7_mako",
            zone: Zone::Head,
            shield: 30.0,
            health: 41.0,
            range_m: 21.0,
            from: Vec3::new(3.0, 1.6, -18.0),
            at_s: 40.0,
        };
        log.took(&hit);
        // A kill and a last-fight encounter, so the whole recap travels.
        log.dealt(&Hit { shooter: 0, victim: 8, victim_life: 2, zone: Zone::Torso, ..hit });
        log.killed(8, 2, Some(Zone::Torso));
        log.dealt(&Hit { shooter: 0, victim: 7, victim_life: 5, at_s: 39.0, ..hit });
        log.died(41.0);
        let recap = log.recap(Some(7), Some(Zone::Head));
        assert_eq!((recap.kills.len(), recap.last_fight(5.0).len()), (1, 1));
        for (dead, link) in [(host, host), (joined[0], joined[0])] {
            let mut sp = ServerPlayer::new(link, PeerId::Netcode(1));
            sp.life = log.clone();
            sp.death = Some((Some(7), Some(Zone::Head)));
            sp.recap_due = true;
            let player = app.world_mut().spawn(sp).id();
            app.world_mut().run_system_once(send_recaps).unwrap();
            app.update();
            let got: Vec<LifeRecap> = app
                .world_mut()
                .get_mut::<MessageReceiver<LifeRecap>>(host)
                .map(|mut r| r.receive().collect())
                .unwrap_or_default();
            if dead == host {
                assert_eq!(got, vec![recap.clone()], "the host's own death screen");
            } else {
                assert!(got.is_empty(), "nothing for the host when a joined player dies");
            }
            assert_eq!(queued::<ReliableChannel>(&app, joined[0]), usize::from(dead != host), "the joined player");
            assert_eq!(queued::<ReliableChannel>(&app, joined[1]), 0, "nobody else");
            assert!(!app.world().get::<ServerPlayer>(player).unwrap().recap_due, "sent once");
            app.world_mut().despawn(player);
        }
    }

    /// Shot effects go to every joined player but the shooter, and are not queued for the host's own client,
    /// which would never read them.
    #[test]
    fn shot_fx_skip_the_shooter_and_the_hosts_own_client() {
        let (mut app, host, joined) = listen_server();
        for (shooter, want) in [(PeerId::Netcode(7), [0, 1]), (HOST_PEER, [1, 1])] {
            let fx = ShotFx { shooter: 7, origin: Vec3::ZERO, end: Vec3::X, pellets: vec![] };
            app.world_mut()
                .run_system_once(move |mut sender: ServerMultiMessageSender, server: Query<&Server>| {
                    sender.send::<_, FxChannel>(&fx, server.single().unwrap(), &joined_except(shooter)).unwrap();
                })
                .unwrap();
            app.update();
            let got = joined.map(|link| queued::<FxChannel>(&app, link));
            assert_eq!(got, want, "shooter {shooter:?}");
            assert_eq!(queued::<FxChannel>(&app, host), 0, "shooter {shooter:?}: nothing piles up for the host");
        }
    }
}

/// The match systems run on a world of players: deaths and kill credit, teams, seats.
#[cfg(test)]
mod system_tests {
    use super::*;
    use bevy::ecs::system::RunSystemOnce;

    fn world(mode: MatchMode, phase: MatchPhase) -> App {
        let d = GameData::embedded();
        let mut app = App::new();
        app.add_message::<PlayerDied>().add_message::<FeedOut>().add_message::<StreakOut>();
        let rules = d.rules.deathmatch(mode);
        app.world_mut().spawn(MatchState {
            mode,
            map: "showhome".into(),
            score_a: 0,
            score_b: 0,
            score_limit: rules.score_limit,
            time_left_s: rules.time_limit_s,
            phase,
            lobby_name: String::new(),
            max_players: rules.max_players,
            rules: d.rules.rulesets.get(mode),
            mag_check: Default::default(),
            tick_hz: 120,
            snapshot_hz: 60,
            settings: rules.settings(),
        });
        app.insert_resource(Data(Arc::new(d)));
        app.init_resource::<Time>();
        app
    }

    fn player(app: &mut App, id: u64, team: Option<Team>) -> Entity {
        let d = GameData::embedded();
        let l = Loadout::default_for(&d, MatchMode::Ffa);
        app.world_mut()
            .spawn((
                PlayerId(id),
                PlayerInfo { name: format!("P{id}"), team, bot: false },
                fresh_vitals(&d, &l, MatchMode::Ffa),
                Score::default(),
                PlayerMove(MoveState::spawn(Vec3::ZERO, 1.0)),
                PlayerWeapon(WeaponState::new(&d, &l.weapon)),
                PlayerLoadout(l),
                ServerPlayer::new(Entity::PLACEHOLDER, PeerId::Netcode(id)),
            ))
            .id()
    }

    fn kill(app: &mut App, killer: Entity, victim: Entity) {
        app.world_mut().write_message(PlayerDied {
            victim,
            killer: Some(killer),
            zone: Some(Zone::Head),
            cause: DeathCause::Shot,
        });
    }

    fn standing(app: &App, e: Entity) -> (u16, u16, u64) {
        let w = app.world();
        let s = w.get::<Score>(e).unwrap();
        (s.kills, s.deaths, w.get::<ServerPlayer>(e).unwrap().kill_seq)
    }

    /// Empty every spare magazine (the one in the gun stays).
    fn spend_spares(app: &mut App, e: Entity) {
        let mut w = app.world_mut().get_mut::<PlayerWeapon>(e).unwrap();
        let loaded = w.0.loaded as usize;
        for (i, r) in w.0.rounds.iter_mut().enumerate() {
            if i != loaded {
                *r = 0;
            }
        }
    }

    fn full_spares(app: &App, e: Entity) -> usize {
        let w = app.world().get::<PlayerWeapon>(e).unwrap();
        w.0.rounds.iter().enumerate().filter(|(i, r)| *i != w.0.loaded as usize && **r > 0).count()
    }

    /// Free-for-all: each kill is the killer's point, numbered in the order they came (the tie-break), and
    /// tops up a magazine.
    #[test]
    fn kills_count_and_refill_while_the_match_is_live() {
        let mut app = world(MatchMode::Ffa, MatchPhase::Live);
        let (a, b, victim) = (player(&mut app, 1, None), player(&mut app, 2, None), player(&mut app, 3, None));
        spend_spares(&mut app, a);
        kill(&mut app, a, victim);
        kill(&mut app, b, victim);
        app.world_mut().run_system_once(handle_deaths).unwrap();
        assert_eq!(standing(&app, a), (1, 0, 1));
        assert_eq!(standing(&app, b), (1, 0, 2), "b got there second");
        assert_eq!(standing(&app, victim), (0, 2, 0));
        assert!(app.world().get::<Vitals>(victim).unwrap().health.dead);
        assert_eq!(full_spares(&app, a), 1, "a kill refills one magazine");
    }

    /// The host's lobby settings reach the game: the respawn timer a death starts and the magazines a kill
    /// refills.
    #[test]
    fn the_match_settings_drive_respawn_and_refill() {
        for (respawn_s, refill) in [(9.0, 2), (2.0, 0)] {
            let mut app = world(MatchMode::Ffa, MatchPhase::Live);
            let (a, victim) = (player(&mut app, 1, None), player(&mut app, 2, None));
            {
                let mut q = app.world_mut().query::<&mut MatchState>();
                let mut m = q.single_mut(app.world_mut()).unwrap();
                m.settings.respawn_s = respawn_s;
                m.settings.kill_refill_mags = refill;
            }
            spend_spares(&mut app, a);
            kill(&mut app, a, victim);
            app.world_mut().run_system_once(handle_deaths).unwrap();
            assert_eq!(app.world().get::<Vitals>(victim).unwrap().respawn_s, respawn_s);
            assert_eq!(full_spares(&app, a), refill as usize, "{refill} magazine(s) refilled");
        }
    }

    /// Once the match has ended (the 8 s intermission) nothing changes the standings any more: a kill, a fall
    /// or a bleed-out still kills, but counts for nobody and refills nothing. The lobby is the same.
    #[test]
    fn a_death_after_the_match_ended_leaves_the_standings_alone() {
        for phase in [MatchPhase::Ended { winner: None, player: Some(1) }, MatchPhase::Lobby] {
            let mut app = world(MatchMode::Ffa, phase);
            let (winner, victim) = (player(&mut app, 1, None), player(&mut app, 2, None));
            spend_spares(&mut app, winner);
            kill(&mut app, winner, victim);
            let cause = DeathCause::OutOfBounds;
            app.world_mut().write_message(PlayerDied { victim: winner, killer: None, zone: None, cause });
            app.world_mut().run_system_once(handle_deaths).unwrap();
            assert_eq!(standing(&app, winner), (0, 0, 0), "{phase:?}");
            assert_eq!(standing(&app, victim), (0, 0, 0), "{phase:?}");
            assert!(app.world().get::<Vitals>(victim).unwrap().health.dead, "the victim still dies");
            assert_eq!(full_spares(&app, winner), 0, "{phase:?}: no refill");
            assert!(!takes_damage(phase), "shots are dropped too");
        }
        assert!(takes_damage(MatchPhase::Live));
    }

    /// The death screen's respawn: after the timer the host waits for RESPAWN, or respawns them anyway
    /// `auto_respawn_s` later; a reset (or a death outside a live match) brings everyone back at once.
    #[test]
    fn respawn_waits_for_the_player_then_falls_back() {
        let (respawn, auto) = (4.0, 10.0);
        assert!(!respawn_due(0.5, true, true, auto), "the timer first, even when asked");
        assert!(!respawn_due(0.0, true, false, auto), "then RESPAWN");
        assert!(respawn_due(0.0, true, true, auto));
        assert!(!respawn_due(-9.9, true, false, auto));
        assert!(respawn_due(-10.0, true, false, auto), "or the fallback");
        assert!(respawn_due(0.0, false, false, auto), "a reset: at once");
        assert!(!respawn_due(respawn, false, false, auto));
        assert!(respawn_due(0.0, true, false, 0.0), "no fallback delay: as before the death screen");
    }

    /// A kill in a live match: the victim waits on the death screen with a recap of that life, comes back when
    /// they press RESPAWN, and starts the next life with an empty recap.
    #[test]
    fn a_death_waits_for_respawn_with_a_recap_then_starts_a_new_life() {
        let d = GameData::embedded();
        let mut app = world(MatchMode::Ffa, MatchPhase::Live);
        app.insert_resource(CurrentLevel(Arc::new(crate::config::level_by_name("showhome"))));
        app.init_resource::<LocalTimeline>();
        let (killer, victim) = (player(&mut app, 1, None), player(&mut app, 2, None));
        let l = Loadout::default_for(&d, MatchMode::Ffa);
        for e in [killer, victim] {
            app.world_mut().entity_mut(e).insert((PlayerLook::default(), PlayerItems(ItemState::new(&l.kit))));
        }
        let hit = Hit {
            shooter: 1,
            victim: 2,
            victim_life: 0,
            weapon: "ar7_mako",
            zone: Zone::Torso,
            shield: 20.0,
            health: 30.0,
            range_m: 12.0,
            from: Vec3::X,
            at_s: 0.0,
        };
        app.world_mut().get_mut::<ServerPlayer>(victim).unwrap().life.took(&hit);
        app.world_mut().get_mut::<ServerPlayer>(victim).unwrap().life.dealt(&Hit { shooter: 2, victim: 1, ..hit });
        kill(&mut app, killer, victim);
        app.world_mut().run_system_once(handle_deaths).unwrap();
        let sp = app.world().get::<ServerPlayer>(victim).unwrap();
        assert_eq!(sp.death, Some((Some(1), Some(Zone::Head))));
        assert!(sp.recap_due);
        let recap = sp.life.recap(Some(1), Some(Zone::Head));
        assert_eq!((recap.taken.len(), recap.dealt.len()), (1, 1));
        assert_eq!(recap.last_fight(5.0).len(), 1, "they hit the killer back and did not kill them");
        // The killer's life got a headshot kill on the victim's life 0.
        let ksp = app.world().get::<ServerPlayer>(killer).unwrap();
        assert_eq!(ksp.life.kills, [KillMark { victim: 2, zone: Some(Zone::Head) }]);
        assert!(ksp.life.dealt.iter().any(|e| e.player == 2 && e.life == 0 && e.killed));
        assert!(!ksp.recap_due, "the killer is alive: no recap for them");
        assert!(app.world().get::<Vitals>(victim).unwrap().awaiting_respawn);
        // The timer runs out, and then some: still dead, waiting for RESPAWN.
        let ticks = (d.rules.ffa.respawn_s / d.tick_dt()).ceil() as usize + 5;
        for _ in 0..ticks {
            app.world_mut().run_system_once(respawn_players).unwrap();
        }
        let v = *app.world().get::<Vitals>(victim).unwrap();
        assert!(v.health.dead && v.respawn_s <= 0.0, "waits for RESPAWN");
        // What RESPAWN does on the host (`receive_respawn_requests`, which reads the link's messages).
        app.world_mut().run_system_once(receive_respawn_requests).unwrap();
        app.world_mut().get_mut::<ServerPlayer>(victim).unwrap().respawn_asked = true;
        app.world_mut().run_system_once(respawn_players).unwrap();
        let v = *app.world().get::<Vitals>(victim).unwrap();
        assert!(!v.health.dead && !v.awaiting_respawn, "back in");
        let sp = app.world().get::<ServerPlayer>(victim).unwrap();
        assert!(sp.life.is_empty(), "a new life, a new recap");
        assert_eq!(sp.life.number, 1, "the next life: the killer's hits on it are a new encounter");
        assert_eq!((sp.death, sp.respawn_asked), (None, false));
        // Nobody presses RESPAWN: the fallback brings them back after `auto_respawn_s`.
        kill(&mut app, killer, victim);
        app.world_mut().run_system_once(handle_deaths).unwrap();
        let auto = ((d.rules.ffa.respawn_s + d.rules.ffa.auto_respawn_s) / d.tick_dt()).ceil() as usize;
        for _ in 0..auto - 3 {
            app.world_mut().run_system_once(respawn_players).unwrap();
        }
        assert!(app.world().get::<Vitals>(victim).unwrap().health.dead, "not yet");
        for _ in 0..6 {
            app.world_mut().run_system_once(respawn_players).unwrap();
        }
        assert!(!app.world().get::<Vitals>(victim).unwrap().health.dead, "the fallback");
        // A death just before the match ends: once it has ended, the timer alone brings them back (the end
        // board shows instead of the death screen).
        kill(&mut app, killer, victim);
        app.world_mut().run_system_once(handle_deaths).unwrap();
        assert!(app.world().get::<Vitals>(victim).unwrap().awaiting_respawn);
        let mut q = app.world_mut().query::<&mut MatchState>();
        q.single_mut(app.world_mut()).unwrap().phase = MatchPhase::Ended { winner: None, player: Some(1) };
        let timer = (d.rules.ffa.respawn_s / d.tick_dt()).ceil() as usize + 1;
        for _ in 0..timer {
            app.world_mut().run_system_once(respawn_players).unwrap();
        }
        assert!(!app.world().get::<Vitals>(victim).unwrap().health.dead, "back after the timer alone");
        // The lobby: no death screen either.
        let mut q = app.world_mut().query::<&mut MatchState>();
        q.single_mut(app.world_mut()).unwrap().phase = MatchPhase::Lobby;
        kill(&mut app, killer, victim);
        app.world_mut().run_system_once(handle_deaths).unwrap();
        assert!(!app.world().get::<Vitals>(victim).unwrap().awaiting_respawn);
    }

    fn hurt(app: &mut App, victim: Entity, shooter: u64, damage: f32) {
        let victim_id = app.world().get::<PlayerId>(victim).unwrap().0;
        app.world_mut().get_mut::<ServerPlayer>(victim).unwrap().life.took(&Hit {
            shooter,
            victim: victim_id,
            victim_life: 0,
            weapon: "ar7_mako",
            zone: Zone::Torso,
            shield: damage * 0.5,
            health: damage * 0.5,
            range_m: 10.0,
            from: Vec3::ZERO,
            at_s: 0.0,
        });
    }

    fn assists(app: &App, e: Entity) -> u16 {
        app.world().get::<Score>(e).unwrap().assists
    }

    /// Team deathmatch: an assist for each of the victim's enemies, but the killer, who dealt enough damage
    /// recently; a teammate of the victim never gets one, nor does anyone under the threshold. Free-for-all:
    /// anyone. Nothing counts outside a live match.
    #[test]
    fn assists_go_to_the_victims_enemies_who_hurt_them_enough() {
        let min = GameData::embedded().rules.tdm.assist_min_damage;
        let mut app = world(MatchMode::Tdm, MatchPhase::Live);
        let killer = player(&mut app, 1, Some(Team::A));
        let helper = player(&mut app, 2, Some(Team::A));
        let grazer = player(&mut app, 3, Some(Team::A));
        let victim = player(&mut app, 4, Some(Team::B));
        let mate = player(&mut app, 5, Some(Team::B));
        hurt(&mut app, victim, 1, 100.0);
        hurt(&mut app, victim, 2, min * 0.6);
        hurt(&mut app, victim, 2, min * 0.6);
        hurt(&mut app, victim, 3, min - 1.0);
        hurt(&mut app, victim, 5, min * 2.0);
        kill(&mut app, killer, victim);
        app.world_mut().run_system_once(handle_deaths).unwrap();
        assert_eq!(assists(&app, helper), 1, "enough damage, summed over hits");
        assert_eq!(assists(&app, killer), 0, "the killer gets the kill, not an assist");
        assert_eq!(standing(&app, killer).0, 1);
        assert_eq!(assists(&app, grazer), 0, "under the threshold");
        assert_eq!(assists(&app, mate), 0, "never for the victim's own team");
        // Free-for-all: anyone but the killer.
        let mut app = world(MatchMode::Ffa, MatchPhase::Live);
        let (killer, a, b, victim) = (
            player(&mut app, 1, None),
            player(&mut app, 2, None),
            player(&mut app, 3, None),
            player(&mut app, 4, None),
        );
        hurt(&mut app, victim, 2, min);
        hurt(&mut app, victim, 3, min);
        kill(&mut app, killer, victim);
        app.world_mut().run_system_once(handle_deaths).unwrap();
        assert_eq!([assists(&app, a), assists(&app, b), assists(&app, killer)], [1, 1, 0]);
        // A fall right after a fight: the ones who hurt them still assist (there is no killer to leave out).
        let mut app = world(MatchMode::Ffa, MatchPhase::Live);
        let (a, victim) = (player(&mut app, 1, None), player(&mut app, 2, None));
        hurt(&mut app, victim, 1, min);
        let cause = DeathCause::Fall;
        app.world_mut().write_message(PlayerDied { victim, killer: None, zone: Some(Zone::Legs), cause });
        app.world_mut().run_system_once(handle_deaths).unwrap();
        assert_eq!(assists(&app, a), 1);
        // Outside a live match: nothing counts.
        let mut app = world(MatchMode::Ffa, MatchPhase::Lobby);
        let (killer, a, victim) = (player(&mut app, 1, None), player(&mut app, 2, None), player(&mut app, 3, None));
        hurt(&mut app, victim, 2, min * 3.0);
        kill(&mut app, killer, victim);
        app.world_mut().run_system_once(handle_deaths).unwrap();
        assert_eq!(assists(&app, a), 0);
    }

    fn feed_lines(app: &mut App) -> Vec<KillFeed> {
        app.world_mut().resource_mut::<Messages<FeedOut>>().drain().map(|f| f.0).collect()
    }

    /// The kill feed line carries the killer, the helpers (the most damage first: the HUD names the top one,
    /// then "+N") and the cause; nobody who did not help is in it.
    #[test]
    fn the_feed_line_names_the_killer_the_helpers_and_the_cause() {
        let min = GameData::embedded().rules.tdm.assist_min_damage;
        let mut app = world(MatchMode::Tdm, MatchPhase::Live);
        let killer = player(&mut app, 1, Some(Team::A));
        let (_small, _big, _bystander) = (
            player(&mut app, 2, Some(Team::A)),
            player(&mut app, 3, Some(Team::A)),
            player(&mut app, 5, Some(Team::A)),
        );
        let victim = player(&mut app, 4, Some(Team::B));
        hurt(&mut app, victim, 1, 100.0);
        hurt(&mut app, victim, 2, min);
        hurt(&mut app, victim, 3, min * 2.0);
        kill(&mut app, killer, victim);
        app.world_mut().run_system_once(handle_deaths).unwrap();
        let line = KillFeed {
            killer: Some(1),
            victim: 4,
            zone: Some(Zone::Head),
            assists: vec![3, 2],
            cause: DeathCause::Shot,
            through: false,
        };
        assert_eq!(feed_lines(&mut app), std::slice::from_ref(&line));
        assert!(line.assisted_by(3) && line.assisted_by(2) && !line.assisted_by(5) && !line.assisted_by(1));
        // One helper.
        let mut app = world(MatchMode::Tdm, MatchPhase::Live);
        let killer = player(&mut app, 1, Some(Team::A));
        player(&mut app, 2, Some(Team::A));
        let victim = player(&mut app, 4, Some(Team::B));
        hurt(&mut app, victim, 2, min);
        kill(&mut app, killer, victim);
        app.world_mut().run_system_once(handle_deaths).unwrap();
        assert_eq!(feed_lines(&mut app)[0].assists, [2]);
    }

    /// A non-player source (a fall, the level, bleeding without a shooter, later fire) right after a fight: the
    /// ones who hurt the victim within the window still get their assists, and the feed names the cause. A
    /// player who did not help gets nothing.
    #[test]
    fn environmental_deaths_still_credit_the_helpers() {
        let min = GameData::embedded().rules.tdm.assist_min_damage;
        for cause in [DeathCause::Fall, DeathCause::OutOfBounds, DeathCause::Fire, DeathCause::Bleed] {
            let mut app = world(MatchMode::Tdm, MatchPhase::Live);
            let (a, b, idle) = (
                player(&mut app, 1, Some(Team::A)),
                player(&mut app, 2, Some(Team::A)),
                player(&mut app, 3, Some(Team::A)),
            );
            let victim = player(&mut app, 4, Some(Team::B));
            hurt(&mut app, victim, 1, min);
            hurt(&mut app, victim, 2, min * 1.5);
            app.world_mut().write_message(PlayerDied { victim, killer: None, zone: None, cause });
            app.world_mut().run_system_once(handle_deaths).unwrap();
            assert_eq!([assists(&app, a), assists(&app, b), assists(&app, idle)], [1, 1, 0], "{cause:?}");
            assert_eq!(standing(&app, victim).1, 1, "{cause:?}: a death");
            assert_eq!(
                feed_lines(&mut app),
                [KillFeed { killer: None, victim: 4, zone: None, assists: vec![2, 1], cause, through: false }],
                "{cause:?}"
            );
        }
        // Too long after the fight (past the window): no assist, the feed names only the cause.
        let mut app = world(MatchMode::Tdm, MatchPhase::Live);
        let a = player(&mut app, 1, Some(Team::A));
        let victim = player(&mut app, 4, Some(Team::B));
        hurt(&mut app, victim, 1, min * 3.0);
        let window = GameData::embedded().rules.tdm.assist_window_s;
        app.world_mut().resource_mut::<Time>().advance_by(std::time::Duration::from_secs_f32(window + 1.0));
        app.world_mut().write_message(PlayerDied { victim, killer: None, zone: None, cause: DeathCause::Fall });
        app.world_mut().run_system_once(handle_deaths).unwrap();
        assert_eq!(assists(&app, a), 0);
        assert!(feed_lines(&mut app)[0].assists.is_empty());
    }

    /// Bleeding out: the last attacker keeps the kill, the others who hurt them assist.
    #[test]
    fn a_bleed_out_keeps_the_kill_and_the_assists() {
        let min = GameData::embedded().rules.tdm.assist_min_damage;
        let mut app = world(MatchMode::Tdm, MatchPhase::Live);
        let (last, helper) = (player(&mut app, 1, Some(Team::A)), player(&mut app, 2, Some(Team::A)));
        let victim = player(&mut app, 4, Some(Team::B));
        hurt(&mut app, victim, 1, 30.0);
        hurt(&mut app, victim, 2, min);
        let cause = DeathCause::Bleed;
        app.world_mut().write_message(PlayerDied { victim, killer: Some(last), zone: None, cause });
        app.world_mut().run_system_once(handle_deaths).unwrap();
        assert_eq!((standing(&app, last).0, assists(&app, helper), assists(&app, last)), (1, 1, 0));
        assert_eq!(
            feed_lines(&mut app),
            [KillFeed { killer: Some(1), victim: 4, zone: None, assists: vec![2], cause, through: false }]
        );
    }

    /// One kill, handled at once (the message is used up, so the next run does not see it again).
    fn kill_now(app: &mut App, killer: Option<Entity>, victim: Entity, cause: DeathCause) {
        app.world_mut().write_message(PlayerDied { victim, killer, zone: Some(Zone::Torso), cause });
        app.world_mut().run_system_once(handle_deaths).unwrap();
        app.world_mut().resource_mut::<Messages<PlayerDied>>().clear();
    }

    fn streak_of(app: &App, e: Entity) -> u16 {
        app.world().get::<Score>(e).unwrap().streak
    }

    fn streak_news(app: &mut App) -> Vec<StreakNews> {
        app.world_mut().resource_mut::<Messages<StreakOut>>().drain().map(|s| s.0).collect()
    }

    /// `n` kills in a row for `killer`, each on a new victim.
    fn run_of_kills(app: &mut App, killer: Entity, n: u16, team: Option<Team>) {
        for _ in 0..n {
            let id = 1000 + app.world_mut().query::<&PlayerId>().iter(app.world()).count() as u64;
            let victim = player(app, id, team);
            kill_now(app, Some(killer), victim, DeathCause::Shot);
        }
    }

    /// A streak counts kills in a row within one life: every kill adds one, an assist does not, dying (any
    /// death) resets it, and outside a live match nothing counts.
    #[test]
    fn a_streak_counts_kills_in_a_row_and_resets_on_death() {
        let min = GameData::embedded().rules.ffa.assist_min_damage;
        let mut app = world(MatchMode::Ffa, MatchPhase::Live);
        let (a, helper) = (player(&mut app, 1, None), player(&mut app, 2, None));
        run_of_kills(&mut app, a, 2, None);
        assert_eq!(streak_of(&app, a), 2);
        // The helper hurt the next victim and gets an assist, not a streak.
        let victim = player(&mut app, 50, None);
        hurt(&mut app, victim, 2, min * 2.0);
        kill_now(&mut app, Some(a), victim, DeathCause::Shot);
        assert_eq!((streak_of(&app, a), streak_of(&app, helper)), (3, 0));
        assert_eq!(app.world().get::<Score>(helper).unwrap().assists, 1);
        // A fall ends it.
        kill_now(&mut app, None, a, DeathCause::Fall);
        assert_eq!(streak_of(&app, a), 0);
        // A new life starts again at one.
        app.world_mut().get_mut::<Vitals>(a).unwrap().health.dead = false;
        run_of_kills(&mut app, a, 1, None);
        assert_eq!(streak_of(&app, a), 1);
        // The killer died on the same tick (a trade): that life is over, so the kill adds nothing to a streak.
        let (b, c) = (player(&mut app, 3, None), player(&mut app, 4, None));
        let cause = DeathCause::Shot;
        app.world_mut().write_message(PlayerDied { victim: b, killer: Some(c), zone: None, cause });
        app.world_mut().write_message(PlayerDied { victim: c, killer: Some(b), zone: None, cause });
        app.world_mut().run_system_once(handle_deaths).unwrap();
        app.world_mut().resource_mut::<Messages<PlayerDied>>().clear();
        assert_eq!((streak_of(&app, b), streak_of(&app, c)), (0, 0), "both lives ended");
        // Outside a live match nothing counts.
        for phase in [MatchPhase::Lobby, MatchPhase::Ended { winner: None, player: None }] {
            let mut app = world(MatchMode::Ffa, phase);
            let a = player(&mut app, 1, None);
            run_of_kills(&mut app, a, 3, None);
            assert_eq!(streak_of(&app, a), 0, "{phase:?}");
            assert!(streak_news(&mut app).is_empty(), "{phase:?}");
        }
    }

    /// Team deathmatch: a teamkill is no kill, so it adds nothing to a streak; enemies do.
    #[test]
    fn a_teamkill_adds_nothing_to_a_streak() {
        let mut app = world(MatchMode::Tdm, MatchPhase::Live);
        let a = player(&mut app, 1, Some(Team::A));
        run_of_kills(&mut app, a, 2, Some(Team::A));
        assert_eq!(streak_of(&app, a), 0);
        run_of_kills(&mut app, a, 2, Some(Team::B));
        assert_eq!(streak_of(&app, a), 2);
    }

    /// The tiers' rewards, applied by the host: at 3 every region and every arc full; at 5 every magazine full
    /// (the one in the gun too). Before a tier, a kill only refills its one magazine.
    #[test]
    fn streak_rewards_come_at_their_tier() {
        let d = GameData::embedded();
        let mut app = world(MatchMode::Ffa, MatchPhase::Live);
        let a = player(&mut app, 1, None);
        let kit = app.world().get::<PlayerLoadout>(a).unwrap().0.clone();
        app.world_mut().entity_mut(a).insert(PlayerItems(ItemState::for_loadout(&kit)));
        let hurt_a = |app: &mut App| {
            let mut v = app.world_mut().get_mut::<Vitals>(a).unwrap();
            v.health.hp.torso = 9.0;
            v.health.hp.arms = 0.0;
            v.halo.shield = vetf_sim::ZoneTable { head: 0.0, torso: 1.0, arms: 0.0, legs: 0.0 };
        };
        hurt_a(&mut app);
        run_of_kills(&mut app, a, 2, None);
        let v = *app.world().get::<Vitals>(a).unwrap();
        assert_eq!((v.health.hp.torso, v.halo.shield.torso), (9.0, 1.0), "nothing at 2");
        run_of_kills(&mut app, a, 1, None);
        let v = *app.world().get::<Vitals>(a).unwrap();
        let l = app.world().get::<PlayerLoadout>(a).unwrap().0.clone();
        assert_eq!(v.health.hp, v.health.max, "full health at 3");
        assert_eq!(v.halo.shield, l.halo.capacity, "every arc full at 3");
        assert!(l.halo.total_capacity() > 0.0);
        // Every magazine near empty (the one in the gun too) before the 5th kill.
        hurt_a(&mut app);
        run_of_kills(&mut app, a, 1, None);
        app.world_mut().get_mut::<PlayerWeapon>(a).unwrap().0.rounds.fill(1);
        run_of_kills(&mut app, a, 1, None);
        assert_eq!(streak_of(&app, a), 5);
        let cap = l.weapon.mag_capacity;
        let w = &app.world().get::<PlayerWeapon>(a).unwrap().0;
        assert!(w.rounds.iter().all(|r| *r == cap), "every magazine refilled at 5: {:?}", w.rounds);
        use vetf_sim::streak::StreakReward;
        assert_eq!(d.rules.streaks.tier(5).unwrap().rewards, [StreakReward::RefillMags, StreakReward::Grenade]);
        let v = app.world().get::<Vitals>(a).unwrap();
        assert_eq!(v.health.hp.torso, 9.0, "5 does not heal (only 3 does)");
        // ... and a hand grenade (playtest round 4): one in the hand, on top of the life's own throwables.
        let hand = app.world().get::<PlayerItems>(a).unwrap().0.throw.left;
        assert_eq!(hand, vetf_sim::throwable::ThrowKit { grenade: 1, ..kit.throws }, "one grenade at 5");
    }

    /// The kill feed and banner news: a line at each tier, and "X ended Y's N STREAK" for 3 or more; nothing
    /// for a short streak ended.
    #[test]
    fn streak_news_names_the_tiers_and_the_ends() {
        let mut app = world(MatchMode::Ffa, MatchPhase::Live);
        let (a, c) = (player(&mut app, 1, None), player(&mut app, 9, None));
        run_of_kills(&mut app, a, 5, None);
        assert_eq!(
            streak_news(&mut app),
            [StreakNews::Reached { player: 1, kills: 3 }, StreakNews::Reached { player: 1, kills: 5 }]
        );
        kill_now(&mut app, Some(c), a, DeathCause::Shot);
        assert_eq!(
            streak_news(&mut app),
            [StreakNews::Ended { player: 1, by: Some(9), kills: 5, cause: DeathCause::Shot }]
        );
        // Under 3: no line when it ends.
        run_of_kills(&mut app, c, 1, None);
        kill_now(&mut app, None, c, DeathCause::Fall);
        assert_eq!(streak_of(&app, c), 0);
        assert!(streak_news(&mut app).is_empty());
        // Ended by a fall: no player to name, the cause instead.
        let b = player(&mut app, 7, None);
        run_of_kills(&mut app, b, 4, None);
        streak_news(&mut app);
        kill_now(&mut app, None, b, DeathCause::Fall);
        let ended = StreakNews::Ended { player: 7, by: None, kills: 4, cause: DeathCause::Fall };
        assert_eq!(streak_news(&mut app), [ended]);
    }

    /// The aura is drawn from the replicated streak: only a streak at its tier lights it, and a death puts it out.
    #[test]
    fn the_aura_follows_the_streak_from_its_tier() {
        let d = GameData::embedded();
        let mut app = world(MatchMode::Ffa, MatchPhase::Live);
        let a = player(&mut app, 1, None);
        for n in 1..=6 {
            run_of_kills(&mut app, a, 1, None);
            assert_eq!(d.rules.streaks.has_aura(streak_of(&app, a)), n >= d.rules.streaks.aura_min, "{n}");
        }
        kill_now(&mut app, None, a, DeathCause::Fall);
        assert!(!d.rules.streaks.has_aura(streak_of(&app, a)), "gone with the death");
    }

    /// After 10 the host announces the streak again every 5 kills (15, 20, 25), nothing in between.
    #[test]
    fn long_streaks_are_announced_again_every_five_kills() {
        let mut app = world(MatchMode::Ffa, MatchPhase::Live);
        let a = player(&mut app, 1, None);
        run_of_kills(&mut app, a, 26, None);
        let reached: Vec<u16> = streak_news(&mut app)
            .into_iter()
            .filter_map(|n| match n {
                StreakNews::Reached { player: 1, kills } => Some(kills),
                _ => None,
            })
            .collect();
        assert_eq!(reached, [3, 5, 10, 15, 20, 25]);
    }

    fn bounty_speed_of(app: &App, e: Entity) -> f32 {
        app.world().get::<Vitals>(e).unwrap().wounds.bounty_speed
    }

    /// Free-for-all: from a 5 streak every kill adds 5 % speed (the host sets it on the player's wounds, which the
    /// owner predicts with), up to 25 %; a death takes it away. Team deathmatch has no bounty speed.
    #[test]
    fn the_bounty_speed_grows_per_kill_in_free_for_all_only() {
        let near = |a: f32, b: f32| (a - b).abs() < 1e-5;
        let mut app = world(MatchMode::Ffa, MatchPhase::Live);
        let (a, c) = (player(&mut app, 1, None), player(&mut app, 9, None));
        let mut seen = Vec::new();
        for _ in 0..11 {
            run_of_kills(&mut app, a, 1, None);
            seen.push(bounty_speed_of(&app, a));
        }
        let want = [0.0, 0.0, 0.0, 0.0, 0.05, 0.10, 0.15, 0.20, 0.25, 0.25, 0.25];
        assert!(seen.iter().zip(want).all(|(s, w)| near(*s, w)), "{seen:?}");
        kill_now(&mut app, Some(c), a, DeathCause::Shot);
        assert_eq!(bounty_speed_of(&app, a), 0.0, "reset on death");
        // Team deathmatch keeps the streaks as they were.
        let mut app = world(MatchMode::Tdm, MatchPhase::Live);
        let a = player(&mut app, 1, Some(Team::A));
        run_of_kills(&mut app, a, 8, Some(Team::B));
        assert_eq!((streak_of(&app, a), bounty_speed_of(&app, a)), (8, 0.0));
    }

    /// Team deathmatch after free-for-all: everyone without a team joins the smaller one, the host (id 0)
    /// first, so the split is even; free-for-all clears the teams again.
    #[test]
    fn teams_follow_the_mode() {
        let mut app = world(MatchMode::Tdm, MatchPhase::Lobby);
        let ids = [9, 0, 5, 3];
        let es: Vec<Entity> = ids.iter().map(|id| player(&mut app, *id, None)).collect();
        app.world_mut().run_system_once(sync_teams).unwrap();
        let team = |app: &App, e: Entity| app.world().get::<PlayerInfo>(e).unwrap().team;
        assert_eq!(team(&app, es[1]), Some(Team::A), "the host");
        let a = es.iter().filter(|e| team(&app, **e) == Some(Team::A)).count();
        assert_eq!(a, 2, "two a side");
        // by id: 0 A, 3 B, 5 A, 9 B
        assert_eq!(
            es.iter().map(|e| team(&app, *e)).collect::<Vec<_>>(),
            [Some(Team::B), Some(Team::A), Some(Team::A), Some(Team::B)]
        );
        // a late joiner fills the smaller side
        let late = player(&mut app, 11, None);
        app.world_mut().get_mut::<PlayerInfo>(es[0]).unwrap().team = Some(Team::A);
        app.world_mut().run_system_once(sync_teams).unwrap();
        assert_eq!(team(&app, late), Some(Team::B));
        // free-for-all: no teams
        let mut q = app.world_mut().query::<&mut MatchState>();
        q.single_mut(app.world_mut()).unwrap().mode = MatchMode::Ffa;
        app.world_mut().run_system_once(sync_teams).unwrap();
        assert!(es.iter().chain([&late]).all(|e| team(&app, *e).is_none()));
    }

    /// The seats follow the match: a lobby switched to a mode with fewer seats turns joiners away once it
    /// holds that many, the host's own client never.
    #[test]
    fn seats_follow_the_match() {
        use lightyear::connection::shared::{ConnectionRequestHandler, DeniedReason};
        let mut app = world(MatchMode::Ffa, MatchPhase::Lobby);
        let seats = Seats::new(9);
        app.insert_resource(seats.clone());
        let check = seats.check();
        for id in 0..7 {
            player(&mut app, id, None);
        }
        app.world_mut().run_system_once(count_seats).unwrap();
        assert_eq!(seats.free(), 1, "7 of free-for-all's 8");
        assert_eq!(check.handle_request(PeerId::Netcode(42)), None);
        player(&mut app, 7, None);
        app.world_mut().run_system_once(count_seats).unwrap();
        assert_eq!(seats.free(), 0);
        assert_eq!(check.handle_request(PeerId::Netcode(42)), Some(DeniedReason::ServerFull), "netcode says full");
        let people = [crate::bots::Seat { team: None, bot: None }; 8];
        assert_eq!(crate::bots::seat_joiner(8, false, &people), None, "the backstop agrees");
        assert!(crate::bots::seat_joiner(8, false, &people[..7]).is_some());
        assert_eq!(free_seats(6, 7), 0, "more players than seats (a lobby that shrank) is still full");
    }

    /// Team deathmatch and free-for-all deal every player an agent when the match goes live, keep it for the
    /// match (a late joiner gets one too), take them back in the lobby and deal afresh on a restart; the
    /// gun range deals none.
    /// The raid clock is stamped when the match goes live and again on a restart, and holds while the match runs.
    #[test]
    fn the_raid_clock_is_stamped_when_the_raid_starts() {
        let clock = |app: &mut App| {
            let mut q = app.world_mut().query::<&vetf_net::MatchClock>();
            q.iter(app.world()).next().copied()
        };
        let set_match = |app: &mut App, f: &dyn Fn(&mut MatchState)| {
            let mut q = app.world_mut().query::<&mut MatchState>();
            f(&mut q.single_mut(app.world_mut()).unwrap());
        };
        let mut app = world(MatchMode::Tdm, MatchPhase::Lobby);
        app.init_resource::<LocalTimeline>();
        app.add_systems(Update, stamp_raid_clock);
        app.world_mut().resource_mut::<LocalTimeline>().apply_delta(500);
        app.update();
        assert_eq!(clock(&mut app), None, "nothing in the lobby");
        app.world_mut().resource_mut::<LocalTimeline>().apply_delta(100);
        set_match(&mut app, &|m| m.phase = MatchPhase::Live);
        app.update();
        let first = clock(&mut app).expect("stamped at the start").0;
        assert_eq!(first.start_tick, 600);
        // the match runs: the clock holds
        app.world_mut().resource_mut::<LocalTimeline>().apply_delta(300);
        set_match(&mut app, &|m| m.time_left_s -= 5.0);
        app.update();
        assert_eq!(clock(&mut app).unwrap().0, first);
        // RESTART MATCH while live: the time jumps back up, a new raid with a new seed
        app.world_mut().resource_mut::<LocalTimeline>().apply_delta(100);
        set_match(&mut app, &|m| m.time_left_s += 5.0);
        app.update();
        let second = clock(&mut app).unwrap().0;
        assert_eq!(second.start_tick, 1000);
        assert_ne!(second.seed, first.seed);
        // the end screen, then the next match
        set_match(&mut app, &|m| m.phase = MatchPhase::Ended { winner: None, player: None });
        app.update();
        assert_eq!(clock(&mut app).unwrap().0, second, "kept on the end board");
        app.world_mut().resource_mut::<LocalTimeline>().apply_delta(50);
        set_match(&mut app, &|m| m.phase = MatchPhase::Live);
        app.update();
        assert_eq!(clock(&mut app).unwrap().0.start_tick, 1050);
        // the gun range is live from its first tick
        let mut range = world(MatchMode::Range, MatchPhase::Live);
        range.init_resource::<LocalTimeline>();
        range.add_systems(Update, stamp_raid_clock);
        range.world_mut().resource_mut::<LocalTimeline>().apply_delta(42);
        range.update();
        assert_eq!(clock(&mut range).unwrap().0.start_tick, 42);
    }

    #[test]
    fn agents_are_dealt_for_the_match() {
        let agent = |app: &App, e: Entity| app.world().get::<PlayerAgent>(e).unwrap().0.clone();
        let set_match = |app: &mut App, f: &dyn Fn(&mut MatchState)| {
            let mut q = app.world_mut().query::<&mut MatchState>();
            f(&mut q.single_mut(app.world_mut()).unwrap());
        };
        for mode in [MatchMode::Tdm, MatchMode::Ffa] {
            let mut app = world(mode, MatchPhase::Lobby);
            app.init_resource::<LocalTimeline>();
            app.add_systems(Update, deal_agents);
            let es: Vec<Entity> = (0..6)
                .map(|id| {
                    let e = player(&mut app, id, None);
                    app.world_mut().entity_mut(e).insert(PlayerAgent::default());
                    e
                })
                .collect();
            app.update();
            assert!(es.iter().all(|e| agent(&app, *e).is_none()), "{mode:?}: no agents in the lobby");
            set_match(&mut app, &|m| m.phase = MatchPhase::Live);
            app.update();
            let pool = crate::loadout::agent_ids();
            let dealt: Vec<String> = es.iter().map(|e| agent(&app, *e).expect("dealt at the start")).collect();
            assert!(dealt.iter().all(|a| pool.contains(a)), "{dealt:?}");
            // the clock runs: the same agents; a late joiner gets one
            set_match(&mut app, &|m| m.time_left_s -= 30.0);
            let late = player(&mut app, 9, None);
            app.world_mut().entity_mut(late).insert(PlayerAgent::default());
            app.update();
            assert_eq!(es.iter().map(|e| agent(&app, *e).unwrap()).collect::<Vec<_>>(), dealt, "{mode:?}: kept");
            assert!(agent(&app, late).is_some());
            set_match(&mut app, &|m| m.phase = MatchPhase::Ended { winner: None, player: None });
            app.update();
            assert_eq!(agent(&app, es[0]), Some(dealt[0].clone()), "kept on the end board");
            // the host's RESTART MATCH: the clock jumps back up, a new deal (from a new seed)
            app.world_mut().resource_mut::<LocalTimeline>().apply_delta(1000);
            set_match(&mut app, &|m| {
                m.phase = MatchPhase::Live;
                m.time_left_s += 30.0;
            });
            app.update();
            assert!(es.iter().all(|e| agent(&app, *e).is_some()), "{mode:?}: dealt again");
            set_match(&mut app, &|m| m.phase = MatchPhase::Lobby);
            app.update();
            assert!(es.iter().all(|e| agent(&app, *e).is_none()), "{mode:?}: back to the lobby");
        }
        // The gun range: the agent each player picked (the default without a pick, or for an unknown one)
        let mut range = world(MatchMode::Range, MatchPhase::Live);
        range.init_resource::<LocalTimeline>();
        range.add_systems(Update, deal_agents);
        let picked = player(&mut range, 0, None);
        let unknown = player(&mut range, 1, None);
        let none = player(&mut range, 2, None);
        for (e, pick) in [(picked, Some("solace")), (unknown, Some("nobody")), (none, None)] {
            let choice = pick.map(|a| LoadoutChoice { agent: a.into(), ..default_choice(&GameData::embedded()) });
            range.world_mut().get_mut::<ServerPlayer>(e).unwrap().choice = choice;
            range.world_mut().entity_mut(e).insert(PlayerAgent::default());
        }
        range.update();
        assert_eq!(agent(&range, picked).as_deref(), Some("solace"), "the range: the pick");
        assert_eq!(agent(&range, unknown).as_deref(), Some("kestrel"));
        assert_eq!(agent(&range, none).as_deref(), Some("kestrel"));
    }
}

#[allow(clippy::type_complexity)]
pub(crate) fn respawn_players(
    data: Res<Data>,
    level: Option<Res<CurrentLevel>>,
    timeline: Res<LocalTimeline>,
    mut players: Query<(
        &PlayerId,
        &PlayerInfo,
        &Score,
        &mut Vitals,
        &mut PlayerMove,
        &mut PlayerLook,
        &mut PlayerWeapon,
        &mut PlayerItems,
        &mut PlayerLoadout,
        &mut ServerPlayer,
    )>,
    matches: Query<&MatchState>,
    front: Option<Res<crate::frontline::host::FrontSpawns>>,
) {
    let Some(level) = level else { return };
    let mode = match_mode(&matches);
    let auto_s = data.rules.deathmatch(mode).auto_respawn_s;
    let budget = match_budget(&data, &matches);
    let variant = match_variant(&matches);
    // Once the match is over (the end board) nobody waits for RESPAWN any more.
    let live = matches.iter().next().is_none_or(|m| m.phase == MatchPhase::Live);
    // The battle royale: nobody respawns once the match is on (the pods bring everyone in: `royale::host`); only
    // someone who fell in its lobby comes back.
    if matches.iter().next().is_some_and(|m| m.mode.is_royale() && m.phase != MatchPhase::Lobby) {
        return;
    }
    // The campaign's mission brings its squad in by pod and its enemies in waves (`campaign::host`).
    if matches.iter().next().is_some_and(|m| m.mode.is_campaign() && m.phase != MatchPhase::Lobby) {
        return;
    }
    // A raid is one life: who fell stays down until it is over.
    let raid = matches.iter().next().is_some_and(|m| m.settings.raid);
    let dt = data.tick_dt();
    let tick = timeline.tick().0 as u64;
    let mut living: Vec<(Option<Team>, Vec3)> =
        players.iter().filter(|p| !p.3.health.dead).map(|p| (p.1.team, p.4.0.pos)).collect();
    for (id, info, score, mut v, mut mv, mut look, mut w, mut it, mut lo, mut sp) in &mut players {
        if !v.health.dead || (raid && v.awaiting_respawn) {
            continue;
        }
        // Past 0 it keeps counting down to the fallback respawn, and no further.
        v.respawn_s = (v.respawn_s - dt).max(-auto_s.max(0.0) - dt);
        if !respawn_due(v.respawn_s, v.awaiting_respawn && live, sp.respawn_asked, auto_s) {
            continue;
        }
        // The variant's own loadout (SKYSHOT), else the player's choice as this mode takes it (a lobby mode change
        // reshapes it), else the default.
        if let Some(l) = variant_for(&data, variant, mode, &sp) {
            lo.0 = l;
        } else {
            // FRONTLINE: the team the front has been pushed toward gets catch-up points.
            let budget = budget.map(|b| b + front.as_ref().map_or(0, |f| f.bonus(info.team)));
            match sp.choice.as_ref().map(|c| loadout_within(&data, c, mode, budget)) {
                Some(Ok(l)) => lo.0 = l,
                Some(Err(_)) => {}
                None => lo.0 = default_loadout(&data, mode),
            }
        }
        let enemies: Vec<Vec3> = living.iter().filter(|(t, _)| hostile(info.team, *t)).map(|(_, p)| *p).collect();
        let roll = spawn_roll(id.0, score.deaths as u64, tick);
        let spawn = front
            .as_ref()
            .and_then(|f| f.pick(info.team, &enemies, roll))
            .filter(|_| mode.is_frontline())
            // `mv` still holds where they died (it is reset below).
            .unwrap_or_else(|| spawn_from(&data, &level, mode, info.team, &enemies, Some(mv.0.pos), roll));
        // Players spawning on the same tick (the start of a match) keep away from each other too.
        if mode == MatchMode::Ffa {
            living.push((info.team, spawn.pos));
        }
        *v = fresh_vitals(&data, &lo.0, mode);
        mv.0 = MoveState::spawn(spawn.pos, loadout_fuel(&data, &lo.0));
        *look = PlayerLook { yaw: spawn.yaw, pitch: 0.0 };
        w.0 = WeaponState::new(&data, &lo.0.weapon);
        it.0 = ItemState::for_loadout(&lo.0);
        sp.history.clear();
        sp.shots.clear();
        sp.last_attacker = None;
        // A new life: a new recap (and a new life number, so hits on it are a new encounter for others).
        sp.life.new_life();
        sp.death = None;
        sp.recap_due = false;
        sp.respawn_asked = false;
    }
}

/// One player's standing in a free-for-all.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Standing {
    pub id: u64,
    pub kills: u16,
    pub deaths: u16,
    /// When they reached their kill count (lower is earlier; see [`ServerPlayer::kill_seq`]).
    pub kill_seq: u64,
}

/// The free-for-all winner: the most kills, then the fewest deaths, then whoever reached that kill count
/// first. `None` is a draw (nobody scored and the deaths tie too).
pub fn ffa_winner(standings: &[Standing]) -> Option<u64> {
    // Without kills there is no "first to reach it".
    let key = |s: &Standing| (std::cmp::Reverse(s.kills), s.deaths, if s.kills > 0 { s.kill_seq } else { 0 });
    let mut ranked: Vec<&Standing> = standings.iter().collect();
    ranked.sort_by_key(|s| key(s));
    match ranked.as_slice() {
        [] => None,
        [one] => Some(one.id),
        [first, second, ..] => (key(first) != key(second)).then_some(first.id),
    }
}

/// How a live match ends, if it does now: a team reaches the score limit (team deathmatch), a player does
/// (free-for-all), or the clock runs out.
pub fn match_result(m: &MatchState, standings: &[Standing]) -> Option<MatchPhase> {
    let limit = m.score_limit;
    let out_of_time = m.time_left_s <= 0.0;
    // A raid has no winner: it is over when its time is.
    if m.settings.raid {
        return out_of_time.then_some(MatchPhase::Ended { winner: None, player: None });
    }
    match m.mode {
        MatchMode::Tdm if m.score_a >= limit || m.score_b >= limit || out_of_time => {
            let winner = match m.score_a.cmp(&m.score_b) {
                std::cmp::Ordering::Greater => Some(Team::A),
                std::cmp::Ordering::Less => Some(Team::B),
                std::cmp::Ordering::Equal => None,
            };
            Some(MatchPhase::Ended { winner, player: None })
        }
        MatchMode::Ffa if standings.iter().any(|s| s.kills as u32 >= limit) || out_of_time => {
            Some(MatchPhase::Ended { winner: None, player: ffa_winner(standings) })
        }
        _ => None,
    }
}

#[allow(clippy::type_complexity)]
fn run_match(
    editor: Option<Res<crate::build_editor::EditorActive>>,
    data: Res<Data>,
    mut matches: Query<&mut MatchState>,
    mut players: Query<(&PlayerId, &mut PlayerNet, &mut Vitals, &mut Score, &ServerPlayer)>,
    mut intermission: Local<f32>,
    fronts: Query<&FrontlineState>,
) {
    if editor.is_some_and(|e| e.0) {
        return;
    }
    let Some(mut m) = matches.iter_mut().next() else { return };
    if !m.mode.is_deathmatch() {
        return;
    }
    let dt = data.tick_dt();
    match m.phase {
        // The clock waits for the host's START MATCH.
        MatchPhase::Lobby => {}
        MatchPhase::Live => {
            // FRONTLINE's clock and end are the front's (`frontline::host::front_flow` keeps `time_left_s`).
            let end = if m.mode.is_frontline() {
                fronts.iter().next().and_then(|f| f.0.end).map(crate::frontline::host::end_phase)
            } else {
                m.time_left_s = (m.time_left_s - dt).max(0.0);
                let standings: Vec<Standing> = players
                    .iter()
                    .map(|(id, _, _, s, sp)| Standing {
                        id: id.0,
                        kills: s.kills,
                        deaths: s.deaths,
                        kill_seq: sp.kill_seq,
                    })
                    .collect();
                match_result(&m, &standings)
            };
            if let Some(end) = end {
                m.phase = end;
                *intermission = INTERMISSION_S;
                info!("match over: {end:?}, {}-{}", m.score_a, m.score_b);
            }
        }
        MatchPhase::Ended { .. } => {
            *intermission -= dt;
            if *intermission <= 0.0 {
                // Back to the lobby: teams, loadouts and READY for the next one.
                reset_match(&mut m, Some(MatchPhase::Lobby), players.iter_mut().map(|(_, n, v, s, _)| (n, v, s)));
            }
        }
    }
}

/// The agent a player is dealt in a match (DIRECTION_LOG 17: team deathmatch and free-for-all have no agent
/// pick): one roll from the match's seed and the player's id, so every match deals afresh, a player keeps
/// theirs for the whole match, and the same seed deals the same agents (tests and replays). `pool` is
/// `agents.ron`'s ids.
pub fn deal_agent(pool: &[String], seed: u64, player: u64) -> Option<&String> {
    let roll = vetf_sim::rng::SplitMix::from_parts(&[seed, player, 0x4147_454e_5453]).next_f32();
    pool.get(((roll * pool.len() as f32) as usize).min(pool.len().saturating_sub(1)))
}

/// What [`stamp_raid_clock`] remembers: the match's phase and clock on the tick before.
#[derive(Default)]
pub(crate) struct RaidStamp {
    phase: Option<MatchPhase>,
    clock: f32,
}

/// Whether the match starts a new raid this tick: it went live (the lobby's START, the end screen's next match, the
/// gun range's first tick) or it was restarted while live (the clock jumped back up: the ESC menu's RESTART MATCH).
fn raid_starts(was: Option<MatchPhase>, was_clock: f32, m: &MatchState) -> bool {
    m.phase == MatchPhase::Live && (was != Some(MatchPhase::Live) || m.time_left_s > was_clock + 0.5)
}

/// The raid clock ([`vetf_net::MatchClock`], `vetf_sim::raid_clock`): when a raid starts the host stamps its start tick
/// and a fresh seed on the match entity, which replicates it, so the map's movers and schedules count from the raid's
/// start on the host and on every client, late joiners included.
pub(crate) fn stamp_raid_clock(
    timeline: Res<LocalTimeline>,
    mut matches: Query<(Entity, &MatchState, Option<&mut vetf_net::MatchClock>)>,
    mut last: Local<RaidStamp>,
    mut commands: Commands,
) {
    let Some((e, m, clock)) = matches.iter_mut().next() else {
        *last = RaidStamp::default();
        return;
    };
    if raid_starts(last.phase, last.clock, m) {
        let entropy =
            std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_nanos() as u64);
        let stamped = vetf_net::MatchClock(vetf_sim::raid_clock::RaidClock::start(timeline.tick().0, entropy));
        info!("the raid starts on tick {} (seed {:x})", stamped.0.start_tick, stamped.0.seed);
        match clock {
            Some(mut c) => *c = stamped,
            None => {
                commands.entity(e).insert(stamped);
            }
        }
    }
    *last = RaidStamp { phase: Some(m.phase), clock: m.time_left_s };
}

/// What [`deal_agents`] remembers: the running match's seed (the tick it went live) and its clock.
#[derive(Default)]
struct AgentDeal {
    seed: Option<u64>,
    clock: f32,
}

/// Team deathmatch and free-for-all: deal every player a random agent ([`deal_agent`]) when the match goes
/// live, keep it until the match is over (a player who joins mid-match is dealt one on arrival), and take
/// them back in the lobby. The host's RESTART MATCH (the clock jumps back up) is a new match and deals
/// again. The gun range: the agent each player picked on the Loadout screen.
fn deal_agents(
    matches: Query<&MatchState>,
    timeline: Res<LocalTimeline>,
    mut players: Query<(&PlayerId, &mut PlayerAgent, Option<&ServerPlayer>)>,
    mut deal: Local<AgentDeal>,
) {
    let running = matches.iter().next().filter(|m| m.mode.is_deathmatch() && m.phase != MatchPhase::Lobby);
    let Some(m) = running else {
        deal.seed = None;
        let range = matches.iter().next().is_some_and(|m| m.mode == MatchMode::Range);
        let pool = crate::loadout::agent_ids();
        for (_, mut agent, sp) in &mut players {
            let picked = sp.and_then(|p| p.choice.as_ref()).map(|c| c.agent.clone()).filter(|a| pool.contains(a));
            let want = range.then(|| picked.unwrap_or_else(|| crate::config::DEFAULT_AGENT.into()));
            if agent.0 != want {
                agent.0 = want;
            }
        }
        return;
    };
    let restarted = m.phase == MatchPhase::Live && m.time_left_s > deal.clock;
    deal.clock = m.time_left_s;
    let seed = match deal.seed {
        Some(seed) if !restarted => seed,
        _ => {
            let seed = timeline.tick().0 as u64;
            deal.seed = Some(seed);
            for (_, mut agent, _) in &mut players {
                agent.0 = None;
            }
            seed
        }
    };
    let pool = crate::loadout::agent_ids();
    for (id, mut agent, _) in &mut players {
        if agent.0.is_none()
            && let Some(dealt) = deal_agent(&pool, seed, id.0)
        {
            info!("player {:x} plays {dealt} this match", id.0);
            agent.0 = Some(dealt.clone());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use vetf_sim::ZoneTable;
    use vetf_sim::data::{AmmoChoice, AmmoKind};
    use vetf_sim::gear::HaloChoice;

    fn spawn_ring() -> Level {
        // Team A's spawns on the west, team B's on the east (like Showhome), 10 m apart.
        let mut level = Level::default();
        for x in [0.0, 10.0, 20.0] {
            level.spawns.push(SpawnPoint { pos: Vec3::new(x, 0.0, 0.0), yaw: 0.0, team: Some(Team::A) });
        }
        for x in [80.0, 90.0, 100.0] {
            level.spawns.push(SpawnPoint { pos: Vec3::new(x, 0.0, 0.0), yaw: 0.0, team: Some(Team::B) });
        }
        level
    }

    #[test]
    fn free_for_all_spawns_on_either_side_far_from_enemies() {
        let level = spawn_ring();
        // An enemy on team B's side: the farthest points are team A's, whatever team the spawn was drawn for.
        let enemy = [Vec3::new(95.0, 0.0, 0.0)];
        assert_eq!(pick_ffa_spawn(&level, &enemy, 0.0, 0.99).pos.x, 0.0, "no slack: always the farthest");
        // With 12 m of slack the two westmost spawns (95 and 85 m away) are candidates, never the third (75 m).
        let picks: Vec<f32> = (0..20).map(|i| pick_ffa_spawn(&level, &enemy, 12.0, i as f32 / 20.0).pos.x).collect();
        assert!(picks.iter().all(|x| *x == 0.0 || *x == 10.0), "{picks:?}");
        assert!(picks.contains(&0.0) && picks.contains(&10.0), "a little randomness: {picks:?}");
        // An enemy on team A's side: team B's spawns are just as good for anyone in free-for-all.
        let west = [Vec3::new(5.0, 0.0, 0.0)];
        assert_eq!(pick_ffa_spawn(&level, &west, 0.0, 0.0).pos.x, 100.0);
        // The nearest enemy counts: one at each end leaves the middle spawns.
        let both = [Vec3::new(-10.0, 0.0, 0.0), Vec3::new(110.0, 0.0, 0.0)];
        let mid = pick_ffa_spawn(&level, &both, 0.0, 0.5).pos.x;
        assert!(mid == 20.0 || mid == 80.0, "{mid}");
        // Nobody alive: any spawn of either side, by the roll.
        let all: Vec<f32> = (0..6).map(|i| pick_ffa_spawn(&level, &[], 6.0, i as f32 / 6.0).pos.x).collect();
        assert_eq!(all, vec![0.0, 10.0, 20.0, 80.0, 90.0, 100.0]);
        // A roll of 1.0 (out of range) still picks a spawn; a level without spawns falls back to the origin.
        assert_eq!(pick_ffa_spawn(&level, &[], 0.0, 1.0).pos.x, 100.0);
        assert_eq!(pick_ffa_spawn(&Level::default(), &enemy, 6.0, 0.3).pos, Vec3::new(0.0, 0.5, 0.0));
    }

    #[test]
    fn free_for_all_spawns_come_from_the_rules_and_rolls_repeat() {
        let d = GameData::embedded();
        let eye = Vec3::Y * d.movement.eye_height.stand;
        let level = vetf_sim::maps::harbour_yard::harbour_yard();
        let ffa = vetf_sim::maps::harbour_yard::ffa_spawns();
        // An enemy in the west yard, another on the east quay; the player died in the alley behind the warehouse.
        let enemies = [ffa[6].pos, ffa[15].pos];
        let died = ffa[2].pos;
        let mut picked = std::collections::BTreeSet::new();
        for i in 0..16 {
            let roll = spawn_roll(7, i, 1200);
            assert_eq!(roll, spawn_roll(7, i, 1200), "deterministic");
            assert!((0.0..1.0).contains(&roll));
            let s = spawn_from(&d, &level, MatchMode::Ffa, None, &enemies, Some(died), roll);
            assert_eq!(s, spawn_from(&d, &level, MatchMode::Ffa, None, &enemies, Some(died), roll), "the same pick");
            assert!(ffa.contains(&s), "Harbour Yard's own free-for-all points: {s:?}");
            for e in enemies {
                assert!(s.pos.distance(e) >= d.rules.spawn_pick.ffa.min_enemy_m, "{s:?} is by {e}");
                for h in &d.rules.spawn_pick.los.sample_heights_m {
                    assert!(!level.world.line_of_sight(e + eye, s.pos + Vec3::Y * *h), "{s:?} is in sight of {e}");
                }
            }
            picked.insert(ffa.iter().position(|p| *p == s).unwrap());
        }
        assert!(picked.len() > 1, "not always the same point: {picked:?}");
        // Team deathmatch keeps to the team's side, and joins (spawn_for) work the same way.
        let showhome = vetf_sim::maps::showhome();
        let enemy = [showhome.spawns[0].pos];
        let s = spawn_for(&d, &showhome, MatchMode::Tdm, Some(Team::B), &enemy, 0.0);
        assert_eq!(s.team, Some(Team::B));
        let s = spawn_for(&d, &level, MatchMode::Tdm, Some(Team::A), &[], 0.5);
        assert_eq!(s.team, Some(Team::A));
    }

    #[test]
    fn team_deathmatch_never_spawns_in_an_enemys_sight_when_it_can_help_it() {
        use vetf_sim::movement::collision::{Brush, BrushKind};
        let d = GameData::embedded();
        let mut level = Level::default();
        level.world.push(Brush::cuboid(Vec3::new(-50.0, -1.0, -50.0), Vec3::new(50.0, 0.0, 50.0), BrushKind::Solid));
        // Team A's two spawns; an enemy east of them is 40 m from the first and 44.7 m from the second.
        let near = SpawnPoint { pos: Vec3::new(0.0, 0.0, -10.0), yaw: 0.0, team: Some(Team::A) };
        let far = SpawnPoint { pos: Vec3::new(0.0, 0.0, 10.0), yaw: 0.0, team: Some(Team::A) };
        level.spawns = vec![near, far];
        let enemy = [Vec3::new(40.0, 0.0, -10.0)];
        // In the open both are seen: the farthest, as before.
        assert_eq!(spawn_for(&d, &level, MatchMode::Tdm, Some(Team::A), &enemy, 0.0), far);
        // A wall hides the nearer one only: it wins over the farther one in plain sight.
        level.world.push(Brush::cuboid(Vec3::new(2.0, 0.0, -15.0), Vec3::new(3.0, 4.0, -5.0), BrushKind::Solid));
        assert!(!level.world.line_of_sight(enemy[0] + Vec3::Y * 1.6, near.pos + Vec3::Y * 1.6));
        assert_eq!(spawn_for(&d, &level, MatchMode::Tdm, Some(Team::A), &enemy, 0.0), near);
        assert_eq!(spawn_for(&d, &level, MatchMode::Frontline, Some(Team::A), &enemy, 0.7), near);
    }

    #[test]
    fn everyone_is_an_enemy_without_teams() {
        assert!(hostile(None, None), "free-for-all");
        assert!(hostile(Some(Team::A), None) && hostile(None, Some(Team::B)));
        assert!(hostile(Some(Team::A), Some(Team::B)));
        assert!(!hostile(Some(Team::B), Some(Team::B)), "team mates");
    }

    fn standing(id: u64, kills: u16, deaths: u16, kill_seq: u64) -> Standing {
        Standing { id, kills, deaths, kill_seq }
    }

    #[test]
    fn the_free_for_all_winner_has_most_kills_then_fewest_deaths_then_got_there_first() {
        assert_eq!(ffa_winner(&[]), None);
        assert_eq!(ffa_winner(&[standing(3, 0, 0, 0)]), Some(3), "alone wins");
        assert_eq!(ffa_winner(&[standing(1, 9, 2, 40), standing(2, 12, 7, 50), standing(3, 4, 0, 30)]), Some(2));
        // Same kills: fewer deaths.
        assert_eq!(ffa_winner(&[standing(1, 12, 5, 40), standing(2, 12, 3, 50)]), Some(2));
        // Same kills and deaths: the first to reach that score.
        assert_eq!(ffa_winner(&[standing(1, 12, 3, 52), standing(2, 12, 3, 47)]), Some(2));
        // Nobody scored and the deaths tie: a draw (stale kill numbers from an earlier match do not count).
        assert_eq!(ffa_winner(&[standing(1, 0, 1, 90), standing(2, 0, 1, 12)]), None);
        assert_eq!(ffa_winner(&[standing(1, 0, 2, 0), standing(2, 0, 1, 0)]), Some(2));
    }

    fn live(mode: MatchMode) -> MatchState {
        let d = GameData::embedded();
        let rules = d.rules.deathmatch(mode);
        MatchState {
            mode,
            map: "showhome".into(),
            score_a: 0,
            score_b: 0,
            score_limit: rules.score_limit,
            time_left_s: rules.time_limit_s,
            phase: MatchPhase::Live,
            lobby_name: String::new(),
            max_players: rules.max_players,
            rules: d.rules.rulesets.get(mode),
            mag_check: Default::default(),
            tick_hz: 120,
            snapshot_hz: 60,
            settings: rules.settings(),
        }
    }

    #[test]
    fn a_free_for_all_ends_at_the_score_limit_or_the_clock() {
        let m = live(MatchMode::Ffa);
        assert_eq!(m.score_limit, 25);
        let close = [standing(1, 24, 3, 80), standing(2, 20, 1, 70)];
        assert_eq!(match_result(&m, &close), None, "nobody at 25 yet");
        let won = [standing(1, 25, 3, 81), standing(2, 20, 1, 70)];
        assert_eq!(match_result(&m, &won), Some(MatchPhase::Ended { winner: None, player: Some(1) }));
        // Team scores mean nothing in free-for-all.
        let mut odd = m.clone();
        odd.score_a = 99;
        assert_eq!(match_result(&odd, &close), None);
        // Time: the leader wins.
        let timed_out = MatchState { time_left_s: 0.0, ..m.clone() };
        assert_eq!(match_result(&timed_out, &close), Some(MatchPhase::Ended { winner: None, player: Some(1) }));
        assert_eq!(
            match_result(&timed_out, &[standing(1, 0, 0, 0), standing(2, 0, 0, 0)]),
            Some(MatchPhase::Ended { winner: None, player: None }),
            "a draw"
        );
    }

    #[test]
    fn kills_count_against_every_enemy_in_free_for_all() {
        let mut ffa = live(MatchMode::Ffa);
        assert!(score_kill(&mut ffa, None, None), "no teams: everyone is an enemy");
        assert_eq!((ffa.score_a, ffa.score_b), (0, 0), "free-for-all reads players' kills, not team scores");
        let mut tdm = live(MatchMode::Tdm);
        assert!(score_kill(&mut tdm, Some(Team::B), Some(Team::A)));
        assert_eq!((tdm.score_a, tdm.score_b), (0, 1));
        assert!(!score_kill(&mut tdm, Some(Team::A), Some(Team::A)), "a team kill does not count");
        assert!(!score_kill(&mut live(MatchMode::Range), None, None), "the range keeps no score");
        let mut lobby = MatchState { phase: MatchPhase::Lobby, ..live(MatchMode::Ffa) };
        assert!(!score_kill(&mut lobby, None, None), "not before START MATCH");
    }

    #[test]
    fn a_raid_ends_on_its_time_not_on_kills() {
        let mut m = live(MatchMode::Tdm);
        m.settings.raid = true;
        m.score_a = m.score_limit + 1;
        assert_eq!(match_result(&m, &[]), None);
        m.time_left_s = 0.0;
        assert_eq!(match_result(&m, &[]), Some(MatchPhase::Ended { winner: None, player: None }));
        assert!(!m.offers(MatchSetting::ScoreLimit) && !m.offers(MatchSetting::RespawnS));
        assert!(m.offers(MatchSetting::TimeLimitMin) && m.offers(MatchSetting::Machines));
    }

    #[test]
    fn team_deathmatch_still_ends_on_team_scores() {
        let mut m = live(MatchMode::Tdm);
        let ace = [standing(1, 60, 0, 1)];
        assert_eq!(match_result(&m, &ace), None, "a player's kills do not end a team match");
        m.score_b = m.score_limit;
        assert_eq!(match_result(&m, &ace), Some(MatchPhase::Ended { winner: Some(Team::B), player: None }));
        assert_eq!(match_result(&live(MatchMode::Range), &ace), None, "the range never ends");
    }

    #[test]
    fn the_host_switches_the_lobby_between_the_deathmatch_modes() {
        let d = GameData::embedded();
        let lobby = MatchState { phase: MatchPhase::Lobby, max_players: 10, ..live(MatchMode::Tdm) };
        let v3 = MatchState { map: "showhome_v3".into(), ..lobby.clone() };
        assert_eq!(mode_for_map("showhome_v3", MatchMode::Ffa), MatchMode::Ffa);
        assert_eq!(mode_for_map("showhome_full", MatchMode::Ffa), MatchMode::Ffa);
        assert_eq!(lobby_mode_change(&d, &v3, MatchMode::Ffa, 10, true), Some(8));
        // Free-for-all seats at most 8 (rules.ron), team deathmatch 10 and even.
        // (Whether the players fit is `bots::bots_to_trim`'s: bots leave, players alone over it refuse.)
        assert_eq!(lobby_mode_change(&d, &lobby, MatchMode::Ffa, 10, true), Some(8));
        assert_eq!(lobby_mode_change(&d, &lobby, MatchMode::Ffa, 10, false), None, "only the host");
        assert_eq!(lobby_mode_change(&d, &lobby, MatchMode::Tdm, 10, true), None, "already team deathmatch");
        assert_eq!(lobby_mode_change(&d, &lobby, MatchMode::Range, 10, true), None, "the range is a map");
        let ffa = MatchState { mode: MatchMode::Ffa, max_players: 7, ..lobby.clone() };
        assert_eq!(lobby_mode_change(&d, &ffa, MatchMode::Tdm, 7, true), Some(6), "even for teams");
        let live_ffa = MatchState { phase: MatchPhase::Live, ..ffa };
        assert_eq!(lobby_mode_change(&d, &live_ffa, MatchMode::Tdm, 7, true), None, "only in the lobby");
        assert_eq!(mode_max_players(&d, MatchMode::Ffa, 10), 8);
        assert_eq!(mode_max_players(&d, MatchMode::Ffa, 5), 5, "odd is fine without teams");
        assert_eq!(mode_max_players(&d, MatchMode::Tdm, 5), 4);
        assert_eq!(mode_max_players(&d, MatchMode::Tdm, 1), 2);
    }

    /// Item C: the host's lobby steppers. Each value is clamped to `rules.ron` `lobby_settings` (MAX PLAYERS to the
    /// mode's seats and HOST GAME's slots, even for teams); only the host, only in a deathmatch lobby; a value
    /// that changes nothing is no change.
    #[test]
    fn the_host_edits_the_match_settings_within_their_ranges() {
        use MatchSetting::*;
        let d = GameData::embedded();
        let r = d.rules.lobby_settings;
        let lobby = MatchState { phase: MatchPhase::Lobby, ..live(MatchMode::Tdm) };
        assert_eq!(lobby.settings, d.rules.tdm.settings(), "a lobby opens with rules.ron's values");
        assert_eq!((lobby.setting(TimeLimitMin), lobby.setting(RespawnS)), (10, 4));
        let change = |m: &MatchState, s, v| lobby_setting_change(&d, m, s, v, 10, true);
        assert_eq!(change(&lobby, ScoreLimit, 75), Some(75));
        assert_eq!(change(&lobby, ScoreLimit, 100_000), Some(r.score_limit.max));
        assert_eq!(change(&lobby, ScoreLimit, 0), Some(r.score_limit.min));
        assert_eq!(change(&lobby, ScoreLimit, lobby.score_limit), None, "unchanged");
        assert_eq!(change(&lobby, TimeLimitMin, 1000), Some(r.time_limit_min.max));
        assert_eq!(change(&lobby, TimeLimitMin, 0), Some(r.time_limit_min.min));
        assert_eq!(change(&lobby, RespawnS, 0), Some(r.respawn_s.min));
        assert_eq!((change(&lobby, KillRefillMags, 9), change(&lobby, KillRefillMags, 0)), (Some(2), Some(0)));
        assert_eq!(change(&lobby, GearBudget, 0), Some(r.gear_budget.min));
        assert_eq!(change(&lobby, GearBudget, 999), Some(r.gear_budget.max));
        // MAX PLAYERS: 2 up to the mode's seats and the slots; teams of equal size.
        assert_eq!(change(&lobby, MaxPlayers, 12), None, "10 is team deathmatch's cap, and already set");
        assert_eq!(change(&lobby, MaxPlayers, 7), Some(6), "even for teams");
        assert_eq!(change(&lobby, MaxPlayers, 0), Some(2));
        assert_eq!(lobby_setting_change(&d, &lobby, MaxPlayers, 10, 6, true), Some(6), "HOST GAME opened 6");
        let ffa = MatchState { mode: MatchMode::Ffa, max_players: 8, ..lobby.clone() };
        assert_eq!(change(&ffa, MaxPlayers, 7), Some(7), "odd is fine without teams");
        assert_eq!(change(&ffa, MaxPlayers, 10), None, "free-for-all seats 8");
        // Refused: not the host, not the lobby, not the range.
        assert_eq!(lobby_setting_change(&d, &lobby, ScoreLimit, 75, 10, false), None);
        let started = MatchState { phase: MatchPhase::Live, ..lobby.clone() };
        assert_eq!(lobby_setting_change(&d, &started, ScoreLimit, 75, 10, true), None);
        assert_eq!(lobby_setting_change(&d, &live(MatchMode::Range), ScoreLimit, 75, 10, true), None);
        // Applied: every setting reads back as set; the lobby's clock follows the time limit.
        let mut m = lobby.clone();
        let edits = [
            (ScoreLimit, 75),
            (TimeLimitMin, 15),
            (MaxPlayers, 6),
            (RespawnS, 7),
            (KillRefillMags, 2),
            (GearBudget, 12),
        ];
        for (s, v) in edits {
            apply_setting(&mut m, s, v);
            assert_eq!(m.setting(s), v, "{s:?}");
        }
        assert_eq!((m.settings.time_limit_s, m.time_left_s), (900.0, 900.0));
        assert_eq!((m.settings.respawn_s, m.settings.kill_refill_mags, m.gear_budget()), (7.0, 2, Some(12)));
        assert_eq!(live(MatchMode::Range).gear_budget(), None, "the gun range has no points");
        // A new match runs the clock from the setting.
        reset_match(&mut m, Some(MatchPhase::Live), std::iter::empty());
        assert_eq!(m.time_left_s, 900.0);
        // A mode switch opens the new mode's settings from rules.ron.
        let mut m = MatchState { phase: MatchPhase::Lobby, ..m };
        switch_mode(&d, &mut m, MatchMode::Ffa, 8);
        assert_eq!((m.mode, m.max_players, m.score_limit), (MatchMode::Ffa, 8, d.rules.ffa.score_limit));
        assert_eq!((m.settings, m.time_left_s), (d.rules.ffa.settings(), d.rules.ffa.time_limit_s));
        assert_eq!(m.rules, d.rules.rulesets.ffa);
    }

    /// The host's POINTS setting is the budget of its loadout check (the default loadout fits the lowest).
    #[test]
    fn the_points_setting_is_the_hosts_budget() {
        let d = GameData::embedded();
        let c = default_choice(&d);
        for mode in [MatchMode::Tdm, MatchMode::Ffa] {
            let shaped = c.for_mode(&d, mode);
            let spec = d.weapon(&shaped.weapon).unwrap();
            let cost = loadout_cost(&d, mode, spec, &shaped.halo, &shaped.mags, &shaped.attachments).total();
            assert!(loadout_within(&d, &c, mode, Some(cost)).is_ok(), "{mode:?}: fits its cost");
            assert_eq!(
                loadout_within(&d, &c, mode, Some(cost - 1)).err(),
                Some(LoadoutError::OverBudget { cost, budget: cost - 1 }),
                "{mode:?}: a lower budget refuses it"
            );
            assert!(cost <= d.rules.lobby_settings.gear_budget.min, "{mode:?}: the default always fits");
        }
    }

    /// MAG CHECK is the host's match rule: only the host sets it, only in a deathmatch lobby; a mode change keeps
    /// it, and a new match starts with the estimate.
    #[test]
    fn only_the_host_sets_mag_check_in_the_lobby() {
        let lobby = MatchState { phase: MatchPhase::Lobby, ..live(MatchMode::Tdm) };
        assert_eq!(lobby.mag_check, MagCheckMode::Estimate, "the default");
        assert!(lobby_mag_check_change(&lobby, MagCheckMode::Exact, true));
        assert!(!lobby_mag_check_change(&lobby, MagCheckMode::Exact, false), "only the host");
        assert!(!lobby_mag_check_change(&lobby, MagCheckMode::Estimate, true), "already the estimate");
        let ffa = MatchState { mode: MatchMode::Ffa, ..lobby.clone() };
        assert!(lobby_mag_check_change(&ffa, MagCheckMode::Exact, true), "free-for-all too");
        let exact = MatchState { mag_check: MagCheckMode::Exact, ..ffa.clone() };
        assert!(lobby_mag_check_change(&exact, MagCheckMode::Estimate, true), "and back");
        let started = MatchState { phase: MatchPhase::Live, ..ffa };
        assert!(!lobby_mag_check_change(&started, MagCheckMode::Exact, true), "not once the match is live");
        assert!(!lobby_mag_check_change(&live(MatchMode::Range), MagCheckMode::Exact, true), "the range is personal");
    }

    /// The host picks the snapshot rate in the lobby, among the rates its tick rate allows (no more snapshots than
    /// ticks: 120 only at 120 Hz).
    #[test]
    fn only_the_host_sets_the_snapshot_rate_in_the_lobby() {
        let d = GameData::embedded();
        let lobby = MatchState { phase: MatchPhase::Lobby, tick_hz: 120, snapshot_hz: 60, ..live(MatchMode::Tdm) };
        assert!(lobby_snapshot_change(&d, &lobby, 120, true));
        assert!(lobby_snapshot_change(&d, &lobby, 30, true));
        assert!(!lobby_snapshot_change(&d, &lobby, 120, false), "only the host");
        assert!(!lobby_snapshot_change(&d, &lobby, 60, true), "already 60");
        assert!(!lobby_snapshot_change(&d, &lobby, 45, true), "not a rate net.ron offers");
        let slow = MatchState { tick_hz: 60, ..lobby.clone() };
        assert!(!lobby_snapshot_change(&d, &slow, 120, true), "no more snapshots than ticks");
        assert!(lobby_snapshot_change(&d, &slow, 30, true));
        let started = MatchState { phase: MatchPhase::Live, ..lobby };
        assert!(!lobby_snapshot_change(&d, &started, 120, true), "not once the match is live");
        assert_eq!(snapshot_interval(60), std::time::Duration::from_secs_f64(1.0 / 60.0));
    }

    /// A joiner's netcode id says its tick rate (the host's own client has none): the host seats only those at
    /// its own.
    #[test]
    fn a_joiners_tick_rate_comes_from_its_id() {
        assert_eq!(joiner_tick_hz(PeerId::Netcode(vetf_net::client_id(60, 0xbeef))), Some(60));
        assert_eq!(joiner_tick_hz(PeerId::Netcode(vetf_net::client_id(120, 0xbeef))), Some(120));
        assert_eq!(joiner_tick_hz(PeerId::Local(0)), None);
    }

    #[test]
    fn spawn_picks_far_from_enemies() {
        let mut level = Level::default();
        for x in [0.0, 10.0, 20.0] {
            level.spawns.push(SpawnPoint { pos: Vec3::new(x, 0.0, 0.0), yaw: 0.0, team: Some(Team::A) });
        }
        level.spawns.push(SpawnPoint { pos: Vec3::new(100.0, 0.0, 0.0), yaw: 0.0, team: Some(Team::B) });
        let s = pick_spawn(&level, Some(Team::A), &[Vec3::new(-5.0, 0.0, 0.0)]);
        assert_eq!(s.pos.x, 20.0);
    }

    /// Team deathmatch (the gear budget's mode).
    fn loadout_from_choice(d: &GameData, c: &LoadoutChoice) -> Result<Loadout, LoadoutError> {
        super::loadout_from_choice(d, c, MatchMode::Tdm)
    }

    /// A former preset's halo (whole tiers of cores), capped like the Loadout screen and the command line do.
    fn halo(d: &GameData, armor: &str) -> HaloChoice {
        crate::config::halo_from_armor(Some(armor), d)
    }

    #[test]
    fn the_mode_decides_the_healing_kit() {
        let d = GameData::embedded();
        let c = choice("ar7_mako", AmmoChoice::STANDARD, "arm_none");
        let tdm = super::loadout_from_choice(&d, &c, MatchMode::Tdm).unwrap();
        let range = super::loadout_from_choice(&d, &c, MatchMode::Range).unwrap();
        assert_eq!(tdm.kit, d.items.kit(MatchMode::Tdm));
        assert_eq!(range.kit, d.items.kit(MatchMode::Range));
        assert_ne!(tdm.kit, range.kit);
    }

    fn choice(weapon: &str, ammo: AmmoChoice, armor: &str) -> LoadoutChoice {
        mags(weapon, &[ammo; 4], armor)
    }

    fn mags(weapon: &str, mags: &[AmmoChoice], armor: &str) -> LoadoutChoice {
        let d = GameData::embedded();
        LoadoutChoice {
            weapon: weapon.into(),
            mags: mags.to_vec(),
            attachments: vec![],
            halo: halo(&d, armor),
            agent: "kestrel".into(),
            primary2: None,
            sidearm: None,
            frame: String::new(),
        }
    }

    /// A deathmatch loadout as the Loadout screen sends it: armor tier `armor`, six magazines of `ammo`, the
    /// gun's parts.
    fn picks(weapon: &str, armor: u8, ammo: AmmoChoice, parts: &[&str]) -> LoadoutChoice {
        let d = GameData::embedded();
        let kit = &d.rules.deathmatch_loadout;
        LoadoutChoice {
            weapon: weapon.into(),
            mags: vec![ammo; kit.mags as usize],
            attachments: parts.iter().map(|p| p.to_string()).collect(),
            halo: HaloChoice::of_tier(kit, armor, &d.armor),
            agent: String::new(),
            primary2: None,
            sidearm: None,
            frame: String::new(),
        }
    }

    #[test]
    fn halo_arcs_must_stay_within_the_tier_caps() {
        let d = GameData::embedded();
        let capped = choice("ar7_mako", AmmoChoice::STANDARD, "arm_bulwark_jugg");
        let l = super::loadout_from_choice(&d, &capped, MatchMode::Range).unwrap();
        assert_eq!(l.halo.tiers.legs, d.armor.loadout_tier_caps.legs);
        assert_eq!(l.halo.tiers.torso, 4);
        // the uncapped rare-loot halo is refused, not silently capped, in every mode
        let raw = LoadoutChoice { halo: HaloChoice::new(d.armor.sockets), ..capped.clone() };
        for mode in MatchMode::ALL {
            assert_eq!(super::loadout_from_choice(&d, &raw, mode).err(), Some(LoadoutError::TierCap), "{mode:?}");
        }
    }

    /// The gun range takes the deathmatch loadout too (user, 2026-10-12): a custom mixed halo (an old range preset) is
    /// worn as the armor tier its head makes, on the one core, with six magazines of slot 1's ammo; no halo stays none.
    /// No points limit there: T4 with the best ammo goes through.
    #[test]
    fn the_range_wears_the_deathmatch_picks_with_no_limit() {
        let d = GameData::embedded();
        let kit = d.rules.fixed_loadout(MatchMode::Range).unwrap();
        let mut c = choice("ar7_mako", AmmoChoice::STANDARD, "arm_none");
        c.halo = HaloChoice::new(ZoneTable { head: 2, torso: 6, arms: 0, legs: 2 });
        let l = super::loadout_from_choice(&d, &c, MatchMode::Range).unwrap();
        let tier = kit.tier_for(c.halo.tiers(&d.armor));
        assert_eq!(l.halo.tiers, kit.armor_tier(tier).unwrap().tiers, "the armor tier its arcs make (T{tier})");
        assert_eq!(l.weapon.mags.len(), kit.mags as usize);
        c.halo = HaloChoice::default();
        let l = super::loadout_from_choice(&d, &c, MatchMode::Range).unwrap();
        assert_eq!((l.halo.cores, l.weight), (ZoneTable::splat(0), vetf_sim::data::WeightClass::None));
        let ap3 = AmmoChoice { kind: vetf_sim::data::AmmoKind::ArmorPiercing, tier: 3 };
        let rich = picks("ar7_mako", 4, ap3, &["mag_drum60"]);
        assert!(super::loadout_from_choice(&d, &rich, MatchMode::Tdm).is_err(), "over the deathmatch points");
        assert!(super::loadout_from_choice(&d, &rich, MatchMode::Range).is_ok(), "no limit in the range");
    }

    /// Team deathmatch, free-for-all and the gun range wear one armor tier on the one halo core: each tier's
    /// combination and weight class (DIRECTION_LOG 17).
    #[test]
    fn deathmatch_players_wear_an_armor_tier() {
        use vetf_sim::data::WeightClass::{Heavy, Light, Medium};
        let d = GameData::embedded();
        for mode in MatchMode::ALL {
            for (tier, arcs, weight) in [
                (1, ZoneTable { head: 1, torso: 1, arms: 1, legs: 1 }, Light),
                (2, ZoneTable { head: 2, torso: 2, arms: 2, legs: 2 }, Medium),
                (3, ZoneTable { head: 3, torso: 3, arms: 1, legs: 1 }, Medium),
                (4, ZoneTable { head: 4, torso: 4, arms: 3, legs: 2 }, Heavy),
            ] {
                let c = picks("ar7_mako", tier, AmmoChoice::STANDARD, &[]);
                let l = super::loadout_from_choice(&d, &c, mode).unwrap();
                assert_eq!((l.halo.tiers, l.weight), (arcs, weight), "{mode:?} T{tier}");
                assert_eq!(l.halo.cores, d.armor.cores_for_tiers(&arcs), "{mode:?} T{tier}: whole tiers of cores");
                assert_eq!(l.weapon.mags.len(), 6, "six magazines");
            }
            // NO HALO (DIRECTION_LOG 18): the host takes it, and the player wears nothing (no halo to draw,
            // no shield, the lightest weight class)
            let l = super::loadout_from_choice(&d, &picks("ar7_mako", 0, AmmoChoice::STANDARD, &[]), mode).unwrap();
            assert_eq!(l.halo.tiers, ZoneTable::splat(0), "{mode:?} NO HALO");
            assert_eq!((l.halo.cores, l.weight), (ZoneTable::splat(0), vetf_sim::data::WeightClass::None), "{mode:?}");
            let std = d.ammo.long_name(AmmoChoice::STANDARD).unwrap();
            assert_eq!(super::loadout_words(&d, &l), format!("ar7_mako mag_30 · NO HALO · {std} x6"));
        }
    }

    #[test]
    fn attachments_must_fit_the_gun_once_per_category() {
        let d = GameData::embedded();
        let mut c = choice("ar7_mako", AmmoChoice::STANDARD, "arm_none");
        c.attachments = vec!["optic_reddot".into(), "grip_t2".into(), "laser".into()];
        let l = loadout_from_choice(&d, &c).unwrap();
        assert!(l.weapon.attachments.contains(&"grip_t2".to_string()));
        assert!(l.weapon.attachments.contains(&"mako_stock_standard".to_string()), "defaults fill the rest");
        // An old grip id (round 5: the brace grip is the T3 rail grip) is taken as its new part.
        c.attachments = vec!["grip_vertical".into()];
        assert!(loadout_from_choice(&d, &c).unwrap().weapon.attachments.contains(&"grip_t3".to_string()));
        c.attachments = vec!["shield_front".into()];
        assert_eq!(loadout_from_choice(&d, &c).err(), Some(LoadoutError::Attachment), "the front shield is gone");
        // Tiered parts pay their points: a full T3 Mako with T4 armour is over the total.
        c.attachments = vec!["stock_tube_t3".into(), "grip_t3".into(), "comp_556_t3".into()];
        c.halo = HaloChoice::of_tier(&d.rules.deathmatch_loadout, 4, &d.armor);
        let tdm = super::loadout_from_choice(&d, &c, MatchMode::Tdm);
        assert_eq!(tdm.err(), Some(LoadoutError::OverBudget { cost: 11, budget: 8 }));
        c.attachments = vec!["bipod".into()];
        assert_eq!(loadout_from_choice(&d, &c).err(), Some(LoadoutError::Attachment), "a Warden part");
        c.attachments = vec!["optic_reddot".into(), "optic_holo".into()];
        assert_eq!(loadout_from_choice(&d, &c).err(), Some(LoadoutError::Attachment), "two optics");
        c.attachments = vec!["mag_45".into(), "mag_drum60".into()];
        assert_eq!(loadout_from_choice(&d, &c).err(), Some(LoadoutError::Attachment), "two magazine types");
        c.attachments = vec!["nope".into()];
        assert_eq!(loadout_from_choice(&d, &c).err(), Some(LoadoutError::Attachment));
    }

    #[test]
    fn the_gun_range_has_no_gear_budget() {
        let d = GameData::embedded();
        let ap3 = AmmoChoice { kind: AmmoKind::ArmorPiercing, tier: 3 };
        let c = picks("ar7_mako", 4, ap3, &["mag_drum60"]);
        assert!(matches!(loadout_from_choice(&d, &c), Err(LoadoutError::OverBudget { .. })));
        assert!(super::loadout_from_choice(&d, &c, MatchMode::Range).is_ok());
    }

    /// The host prices the picks like the Loadout screen and refuses what the budget does not cover: T4
    /// armor with the best ammo, with any gun; the sensible middles and the default loadout go through.
    /// The SMG is out for now: the host refuses a client that sends it (every mode, any picks), and keeps the
    /// player on what they had; with the gun back in, the same loadout goes through.
    #[test]
    fn the_host_refuses_the_hidden_skink() {
        let d = GameData::embedded();
        for mode in MatchMode::ALL {
            let c = picks("sk9_skink", 1, AmmoChoice::STANDARD, &[]);
            assert_eq!(super::loadout_from_choice(&d, &c, mode).err(), Some(LoadoutError::HiddenWeapon), "{mode:?}");
            assert!(
                super::loadout_from_choice(&crate::loadout::tests::data_with_skink(), &c, mode).is_ok(),
                "{mode:?}: back in"
            );
        }
    }

    /// Frames (DIRECTION_LOG 24): the host takes an offered frame onto the life's loadout, opens a loadout from before
    /// frames (no frame) on the default, and refuses an unknown frame or one kept out of the loadout (HOVER, until its
    /// art exists), in every mode. Once HOVER is offered it goes through, and its life starts at its own max HP.
    #[test]
    fn the_host_checks_the_picked_frame() {
        let d = GameData::embedded();
        for mode in MatchMode::ALL {
            let mut c = picks("ar7_mako", 1, AmmoChoice::STANDARD, &[]);
            let l = super::loadout_from_choice(&d, &c, mode).unwrap();
            assert_eq!(l.frame, "standard", "{mode:?}: no frame is the default");
            c.frame = "rearview".into();
            let l = super::loadout_from_choice(&d, &c, mode).unwrap();
            assert_eq!(l.frame, "rearview", "{mode:?}");
            assert_eq!(fresh_vitals(&d, &l, mode).health.max, d.armor.zone_hp, "REARVIEW keeps the full HP");
            c.frame = "hover".into();
            assert_eq!(super::loadout_from_choice(&d, &c, mode).err(), Some(LoadoutError::HiddenFrame), "{mode:?}");
            c.frame = "x-ray".into();
            assert_eq!(super::loadout_from_choice(&d, &c, mode).err(), Some(LoadoutError::UnknownFrame), "{mode:?}");
        }
        let mut shown = d.clone();
        shown.frames.frames.iter_mut().for_each(|f| f.hidden = false);
        let c = LoadoutChoice { frame: "hover".into(), ..picks("ar7_mako", 1, AmmoChoice::STANDARD, &[]) };
        let l = super::loadout_from_choice(&shown, &c, MatchMode::Tdm).unwrap();
        let v = fresh_vitals(&shown, &l, MatchMode::Tdm);
        for z in Zone::ALL {
            assert!((v.health.max[z] - d.armor.zone_hp[z] * 0.8).abs() < 1e-4, "{z:?}: HOVER's 80 %");
            assert_eq!(v.health.hp[z], v.health.max[z], "{z:?}: a life starts full");
        }
        assert_eq!(l.body(&shown), 1, "and its compact hitboxes");
        assert_eq!(default_choice(&d).frame, "standard");
    }

    /// SCRAP CLAW carries no guns (DIRECTION_LOG 34), and the host turns them away in every mode: whatever the choice
    /// names (a rifle, a pistol, a PRIMARY 2, a sidearm) goes through as the claw frame with its PRIMARY stowed and no
    /// PRIMARY 2 or sidearm; its life at 0.9 of the HP on the claw's hitboxes; and it pays for its halo
    /// only (a pick that would put a gun frame over the points does not). The other frames keep their slot rules (no
    /// pistol as a main gun).
    #[test]
    fn the_host_turns_away_scrap_claws_guns() {
        let d = GameData::embedded();
        let claw =
            |weapon: &str| LoadoutChoice { frame: "scrap_claw".into(), ..picks(weapon, 1, AmmoChoice::STANDARD, &[]) };
        for mode in MatchMode::ALL {
            for gun in ["hc50_mastiff", "fp57_wren", "ar7_mako", "vk50_warden", "bk12_bison"] {
                let c = LoadoutChoice {
                    sidearm: Some(GunChoice::new("fp57_wren")),
                    primary2: Some(GunChoice::new("vk50_warden")),
                    ..claw(gun)
                };
                let l = super::loadout_from_choice(&d, &c, mode).unwrap_or_else(|e| panic!("{mode:?} {gun}: {e:?}"));
                assert_eq!(l.frame, "scrap_claw", "{mode:?} {gun}");
                assert!(l.primary2.is_none() && l.sidearm.is_none(), "{mode:?} {gun}: no extra guns");
                assert_eq!(l.body(&d), d.body_of("scrap_claw"));
                let v = fresh_vitals(&d, &l, mode);
                assert!((v.health.max.torso - d.armor.zone_hp.torso * 0.9).abs() < 1e-4, "{mode:?}: 90 % HP");
            }
            // The other frames: no pistol as a main gun.
            let plain = picks("hc50_mastiff", 1, AmmoChoice::STANDARD, &[]);
            assert_eq!(super::loadout_from_choice(&d, &plain, mode).err(), Some(LoadoutError::WrongSlot), "{mode:?}");
        }
        // The halo's points only: a full T3 Mako with T4 armour is over team deathmatch's total on a gun frame (11 of
        // 8); on the claw only the armour counts.
        let mut c = choice("ar7_mako", AmmoChoice::STANDARD, "arm_none");
        c.attachments = vec!["stock_tube_t3".into(), "grip_t3".into(), "comp_556_t3".into()];
        c.halo = HaloChoice::of_tier(&d.rules.deathmatch_loadout, 4, &d.armor);
        let over = super::loadout_from_choice(&d, &c, MatchMode::Tdm).err();
        assert_eq!(over, Some(LoadoutError::OverBudget { cost: 11, budget: 8 }));
        c.frame = "scrap_claw".into();
        assert!(super::loadout_from_choice(&d, &c, MatchMode::Tdm).is_ok(), "the claw pays for its halo only");
        let halo =
            vetf_sim::gear::loadout_cost(&d, MatchMode::Tdm, d.weapon("ar7_mako").unwrap(), &c.halo, &c.mags, &[]).halo;
        let paid = match super::loadout_within(&d, &c, MatchMode::Tdm, Some(0)) {
            Err(LoadoutError::OverBudget { cost, .. }) => cost,
            Ok(_) => 0,
            other => panic!("{other:?}"),
        };
        assert_eq!(paid, halo);
    }

    /// SCRAP CLAW's guard on the host (DIRECTION_LOG 34): a bullet claimed from straight ahead at a claw player whose
    /// guard was up when the shooter saw it is blocked where it met the claw; from the side or behind, or with the
    /// guard down at that time, it goes on; a shotgun's pellets are each checked; other frames are never blocked.
    #[test]
    fn the_raised_guard_blocks_claims_from_the_front() {
        use vetf_sim::claw::ClawState;
        use vetf_sim::hitbox::{HitClaim, PelletHit, PoseHistory, zone_boxes};
        use vetf_sim::movement::Stance;
        let d = GameData::embedded();
        let up = d.body_now("scrap_claw", &ClawState { guard: Some(10), ..Default::default() });
        let down = d.body_of("scrap_claw");
        let history = |body_at: &dyn Fn(u32) -> u8| {
            let mut h = PoseHistory::default();
            for t in 0..=100 {
                h.push(t, Pose::new(Vec3::new(0.0, 0.0, -10.0), 0.0, Stance::Stand).with_body(body_at(t)), 200);
            }
            h
        };
        let guard_box = zone_boxes(&d, &Pose::new(Vec3::new(0.0, 0.0, -10.0), 0.0, Stance::Stand).with_body(up))
            .find(|b| b.guard)
            .unwrap();
        // It stands at z -10 facing -z: its front is further along -z (the shooter at z -25), its back toward +z.
        let claim = |from: Vec3, view_tick: f32| {
            let point = guard_box.center + (from - guard_box.center).normalize() * 0.01;
            let dir = (point - from).normalize();
            ShotClaim {
                seq: 1,
                victim: 7,
                hit: HitClaim { origin: from, dir, view_tick, zone: Zone::Torso, point },
                pellets: vec![],
            }
        };
        let landed = [(0u8, Zone::Torso, 15.0, 1.0, 0u8)];
        let front = Vec3::new(guard_box.center.x, guard_box.center.y, -25.0);
        let side = Vec3::new(-15.0, guard_box.center.y, guard_box.center.z);
        let behind = Vec3::new(0.0, guard_box.center.y, 5.0);
        let always_up = history(&|_| up);
        let (kept, blocked) = guard_split(&d, &claim(front, 98.0), &landed, &always_up, 100, "scrap_claw");
        assert!(kept.is_empty() && blocked.len() == 1, "blocked from the front");
        assert!(guard_box.contains(blocked[0], 0.02), "where it met the claw");
        for from in [side, behind] {
            let (kept, blocked) = guard_split(&d, &claim(from, 98.0), &landed, &always_up, 100, "scrap_claw");
            assert_eq!((kept.len(), blocked.len()), (1, 0), "{from}: not from the front");
        }
        // Raised only from tick 99 on: a shooter who saw tick 90 shot before it rose.
        let late = history(&|t| if t >= 99 { up } else { down });
        let (kept, _) = guard_split(&d, &claim(front, 90.0), &landed, &late, 100, "scrap_claw");
        assert_eq!(kept.len(), 1, "the guard was down when the shooter saw it");
        let (kept, _) = guard_split(&d, &claim(front, 99.5), &landed, &late, 100, "scrap_claw");
        assert!(kept.is_empty(), "and up at 99.5");
        // Pellets: one at the guard, one at the legs below it.
        let mut c = claim(front, 98.0);
        let legs = Vec3::new(0.11, 0.4, -10.0);
        c.pellets = vec![
            PelletHit { pellet: 0, zone: Zone::Torso, point: c.hit.point },
            PelletHit { pellet: 1, zone: Zone::Legs, point: legs },
        ];
        let two = [(0u8, Zone::Torso, 15.0, 1.0, 0u8), (1u8, Zone::Legs, 15.0, 1.0, 0u8)];
        let (kept, blocked) = guard_split(&d, &c, &two, &always_up, 100, "scrap_claw");
        assert_eq!((kept.len(), blocked.len()), (1, 1));
        assert_eq!(kept[0].0, 1, "the pellet under the guard goes on");
        // Another frame is never blocked.
        let (kept, blocked) = guard_split(&d, &claim(front, 98.0), &landed, &always_up, 100, "standard");
        assert_eq!((kept.len(), blocked.len()), (1, 0));
    }

    /// A variant fixes the guns, not the body: SKYSHOT's own loadout wears the frame the player picked (their loadout,
    /// or their pick on the variant's screen); a frame they may not pick falls back to the default.
    #[test]
    fn a_variants_own_loadout_keeps_the_players_frame() {
        let d = GameData::embedded().with_variant(Variant::Skyshot);
        let mut sp = ServerPlayer::new(Entity::PLACEHOLDER, PeerId::Local(0));
        assert_eq!(variant_for(&d, Variant::Skyshot, MatchMode::Tdm, &sp).unwrap().frame, "standard");
        sp.choice = Some(LoadoutChoice { frame: "rearview".into(), ..default_choice(&d) });
        let l = variant_for(&d, Variant::Skyshot, MatchMode::Tdm, &sp).unwrap();
        assert_eq!((l.frame.as_str(), l.weapon.spec(&d).id.as_str()), ("rearview", "vk50_warden"));
        sp.choice = Some(LoadoutChoice { frame: "hover".into(), ..default_choice(&d) });
        assert_eq!(variant_for(&d, Variant::Skyshot, MatchMode::Tdm, &sp).unwrap().frame, "standard");
        let pick = LoadoutChoice { frame: "rearview".into(), ..default_choice(&d) };
        let l = variant_loadout(&d, Variant::Skyshot, MatchMode::Tdm, Some(&pick)).unwrap();
        assert_eq!(l.frame, "rearview", "a pick on the variant's own screen");
        assert!(variant_for(&d, Variant::Standard, MatchMode::Tdm, &sp).is_none(), "Standard: the player's loadout");
        // SCRAP CLAW cannot hold the variant's Warden: the variant's gun wins, on the default frame.
        let claw = LoadoutChoice { frame: "scrap_claw".into(), ..default_choice(&d) };
        sp.choice = Some(claw.clone());
        let l = variant_for(&d, Variant::Skyshot, MatchMode::Tdm, &sp).unwrap();
        assert_eq!((l.frame.as_str(), l.weapon.spec(&d).id.as_str()), ("standard", "vk50_warden"));
        let l = variant_loadout(&d, Variant::Skyshot, MatchMode::Tdm, Some(&claw)).unwrap();
        assert_eq!(l.frame, "standard", "a claw pick on the variant's screen too");
        let launchers = GameData::embedded().with_variant(Variant::Launchers);
        let l = variant_for(&launchers, Variant::Launchers, MatchMode::Tdm, &sp).unwrap();
        assert_eq!((l.frame.as_str(), l.weapon.spec(&launchers).id.as_str()), ("standard", "gl6_bullfrog"));
    }

    /// Test bots wear STANDARD, whatever gun the tuning gives them.
    #[test]
    fn bots_wear_the_standard_frame() {
        let d = GameData::embedded();
        let t = vetf_sim::bot::BotTuning::embedded();
        for n in 0..4 {
            if let Some(c) = crate::bots::bot_choice(&d, &t, n) {
                assert_eq!(c.frame, "standard", "bot {n}");
                assert!(super::loadout_from_choice(&d, &c, MatchMode::Tdm).is_ok_and(|l| l.frame == "standard"));
            }
        }
        assert_eq!(default_loadout(&d, MatchMode::Ffa).frame, "standard", "a bot without a gun of its own");
    }

    /// SKYSHOT (playtest round 4): the host gives everyone the Warden with its 6-12x scope, no halo and no
    /// throwables, whatever they picked, and any hit kills, on every zone and at any range. Standard does neither.
    #[test]
    fn skyshot_fixes_the_loadout_and_one_shot_kills() {
        let base = GameData::embedded();
        let d = base.with_variant(Variant::Skyshot);
        for mode in [MatchMode::Tdm, MatchMode::Ffa] {
            let l = variant_loadout(&d, Variant::Skyshot, mode, None).expect("SKYSHOT carries its own loadout");
            assert_eq!(l.weapon.spec(&d).id, "vk50_warden", "{mode:?}");
            assert!(l.weapon.attachments.iter().any(|a| a == "optic_sniper"), "{:?}", l.weapon.attachments);
            assert_eq!(l.halo.tiers, ZoneTable::splat(0), "no halo");
            assert_eq!(l.weight, vetf_sim::data::WeightClass::None);
            assert_eq!(l.throws, vetf_sim::throwable::ThrowKit::default(), "no throwables");
            assert_eq!(loadout_fuel(&d, &l), 0.0, "no jetpack fuel");
        }
        assert!(variant_loadout(&d, Variant::Standard, MatchMode::Tdm, None).is_none());
        let l = variant_loadout(&d, Variant::Skyshot, MatchMode::Tdm, None).unwrap();
        let hit = |data: &GameData, zone: Zone| {
            let warden = l.weapon.spec(data);
            let mut health = Health::new(data.armor.zone_hp);
            let mut halo = HaloState::full(&l.halo);
            let mut report = vetf_sim::combat::resolve_hit(
                warden,
                l.weapon.ammo(0),
                400.0,
                zone,
                &data.weapons.spill_to_torso,
                &l.halo,
                &mut halo,
                &mut health,
                1.0,
            );
            one_shot_kill(data, &mut report, &mut health);
            (report.killed, health.dead)
        };
        for zone in Zone::ALL {
            assert_eq!(hit(&d, zone), (true, true), "SKYSHOT {zone:?}");
        }
        assert_eq!(hit(&base, Zone::Arms), (false, false), "Standard: an arm hit at 400 m does not kill");
    }

    /// SKYSHOT optic choice (user: "flying scoutsman should allow you to choose a visor, and that's all"): a pick for
    /// the Warden changes its optic and nothing else; a pick for another gun, or of another slot, changes nothing;
    /// LAUNCHERS takes no pick at all.
    #[test]
    fn a_skyshot_pick_changes_only_the_optic() {
        let d = GameData::embedded().with_variant(Variant::Skyshot);
        let pick = |weapon: &str, parts: &[&str]| LoadoutChoice {
            weapon: weapon.into(),
            attachments: parts.iter().map(|s| s.to_string()).collect(),
            ..default_choice(&d)
        };
        let worn = |p: Option<&LoadoutChoice>| {
            let l = variant_loadout(&d, Variant::Skyshot, MatchMode::Tdm, p).unwrap();
            let optic = vetf_sim::gear::optic_type(&d, l.weapon.spec(&d), &l.weapon.attachments).map(str::to_string);
            (l.weapon.spec(&d).id.clone(), optic, l.weapon.mag_capacity, l.halo.tiers, l.weapon.mods.ads_time)
        };
        let plain = worn(None);
        assert_eq!((plain.0.as_str(), plain.1.as_deref()), ("vk50_warden", Some("optic_sniper")));
        let thermal = worn(Some(&pick("vk50_warden", &["optic_thermal", "mag_8", "warden_stock_folding", "supp_338"])));
        assert_eq!(thermal.1.as_deref(), Some("optic_thermal"), "the optic is theirs");
        assert_eq!((thermal.2, thermal.3), (plain.2, plain.3), "the magazine and the halo stay the variant's");
        let folding = d.attachment("warden_stock_folding").and_then(|a| a.ads_time).unwrap();
        let thermal_ads = d.attachment("optic_thermal").and_then(|a| a.ads_time).unwrap();
        assert!((thermal.4 - thermal_ads).abs() < 1e-6 && (thermal.4 - thermal_ads * folding).abs() > 1e-3, "no stock");
        assert_eq!(worn(Some(&pick("ar7_mako", &["optic_3x"]))), plain, "a pick for another gun changes nothing");
        let launchers = GameData::embedded().with_variant(Variant::Launchers);
        let l = variant_loadout(&launchers, Variant::Launchers, MatchMode::Tdm, Some(&pick("gl6_bullfrog", &[])));
        assert_eq!(l.unwrap().weapon.spec(&launchers).id, "gl6_bullfrog");
    }

    /// LAUNCHERS (playtest round 4): the host gives everyone the GL-6 (a gun no loadout offers, and the host still
    /// refuses it as a pick), no halo, no throwables and no jetpack, in team deathmatch and free-for-all, a fresh
    /// player (a bot added mid-match) too; hits are not one-shot kills.
    #[test]
    fn launchers_hand_out_the_launcher_and_nothing_else() {
        let base = GameData::embedded();
        let d = base.with_variant(Variant::Launchers);
        for mode in [MatchMode::Tdm, MatchMode::Ffa] {
            let l = variant_loadout(&d, Variant::Launchers, mode, None).expect("LAUNCHERS carries its own loadout");
            let spec = l.weapon.spec(&d);
            assert_eq!((spec.id.as_str(), spec.ballistics), ("gl6_bullfrog", vetf_sim::data::Ballistics::Grenade));
            assert_eq!(l.halo.tiers, ZoneTable::splat(0), "no halo");
            assert_eq!(l.weight, vetf_sim::data::WeightClass::None);
            assert_eq!(l.throws, vetf_sim::throwable::ThrowKit::default(), "no throwables");
            assert_eq!(l.weapon.ugl_rounds, 0);
            assert_eq!(loadout_fuel(&d, &l), 0.0, "no jetpack fuel");
            assert_eq!(l.weapon.mags.len(), d.rules.deathmatch_loadout.mags as usize, "the deathmatch magazines");
        }
        let pick = LoadoutChoice { weapon: "gl6_bullfrog".into(), ..default_choice(&d) };
        assert_eq!(super::loadout_from_choice(&d, &pick, MatchMode::Tdm).err(), Some(LoadoutError::HiddenWeapon));
        assert!(!d.rules.variant(Variant::Launchers).unwrap().one_shot_kill);
        // A fresh player in a LAUNCHERS match: the session's data carries the variant.
        let mut world = World::new();
        let sp = ServerPlayer::new(Entity::PLACEHOLDER, PeerId::Entity(1));
        let info = PlayerInfo { name: "BOT 1".into(), team: None, bot: true };
        let spawn = SpawnPoint { pos: Vec3::ZERO, yaw: 0.0, team: None };
        let e = world.spawn(new_player(&d, MatchMode::Ffa, 1, info, spawn, sp)).id();
        let lo = world.get::<PlayerLoadout>(e).unwrap();
        assert_eq!(lo.0.weapon.spec(&d).id, "gl6_bullfrog");
        assert_eq!(world.get::<PlayerMove>(e).unwrap().0.fuel, 0.0);
    }

    #[test]
    fn the_host_holds_every_loadout_to_the_points() {
        let d = crate::loadout::tests::data_with_skink();
        let std = AmmoChoice::STANDARD;
        let ap = |tier| AmmoChoice { kind: AmmoKind::ArmorPiercing, tier };
        let rip3 = AmmoChoice { kind: AmmoKind::Rip, tier: 3 };
        for mode in MatchMode::ALL {
            assert!(super::loadout_from_choice(&d, &default_choice(&d), mode).is_ok(), "{mode:?}: the default");
        }
        for mode in [MatchMode::Tdm, MatchMode::Ffa] {
            let budget = gear_budget(&d, mode).unwrap();
            let host = |c: &LoadoutChoice| super::loadout_from_choice(&d, c, mode);
            let over =
                |c: &LoadoutChoice| matches!(host(c), Err(LoadoutError::OverBudget { budget: b, .. }) if b == budget);
            for gun in ["ar7_mako", "vk50_warden", "sk9_skink"] {
                assert!(over(&picks(gun, 4, ap(3), &[])), "{mode:?} {gun}: T4 + AP III");
                for tier in 1..=4 {
                    assert!(host(&picks(gun, tier, std, &[])).is_ok(), "{mode:?} {gun}: T{tier} + STD");
                }
            }
            assert!(over(&picks("sk9_skink", 4, rip3, &[])), "T4 + RIP III");
            assert!(host(&picks("sk9_skink", 0, rip3, &["skink_mag_60"])).is_ok(), "NO HALO + RIP III + extended");
            assert!(host(&picks("ar7_mako", 0, ap(3), &["mag_drum60"])).is_ok(), "NO HALO + AP III + the drum");
            assert!(host(&picks("ar7_mako", 4, std, &["mag_drum60"])).is_ok(), "T4 + STD + the drum");
            assert!(host(&picks("ar7_mako", 3, ap(3), &["mag_45"])).is_ok(), "T3 + AP III + extended");
            assert!(host(&picks("ar7_mako", 2, ap(3), &["mag_drum60"])).is_ok(), "T2 + AP III + the drum");
            assert!(over(&picks("ar7_mako", 3, ap(3), &["mag_drum60"])), "T3 + AP III + the drum");
            assert!(over(&picks("ar7_mako", 4, ap(2), &["mag_drum60"])), "T4 + AP II + the drum");
            // the magazine type is the one asked for, six of it, and the points add up to the budget
            let c = picks("ar7_mako", 2, ap(3), &["mag_drum60"]);
            let l = host(&c).unwrap();
            assert_eq!((l.weapon.mag_capacity, l.weapon.mags.len()), (60, 6));
            let spec = l.weapon.spec(&d);
            assert_eq!(loadout_cost(&d, mode, spec, &c.halo, &c.mags, &c.attachments).total(), budget);
        }
    }

    /// A client cannot ask a deathmatch for more than its picks: another halo core, a halo that is no armor
    /// tier, a mix of ammo or fewer magazines are shaped to the picks before the checks (a loadout from an
    /// older build becomes its nearest picks), and what the picks cost is what the budget sees.
    #[test]
    fn deathmatch_loadouts_are_shaped_to_their_picks_before_the_checks() {
        let d = crate::loadout::tests::data_with_skink();
        let ap2 = AmmoChoice { kind: AmmoKind::ArmorPiercing, tier: 2 };
        let rip3 = AmmoChoice { kind: AmmoKind::Rip, tier: 3 };
        let mut rich = mags("sk9_skink", &[ap2, AmmoChoice::STANDARD, rip3, ap2], "arm_none");
        rich.halo = HaloChoice::new(ZoneTable { head: 4, torso: 4, arms: 0, legs: 0 });
        // Every mode: the gun range takes the deathmatch picks too (user, 2026-10-12).
        for mode in MatchMode::ALL {
            let kit = d.rules.fixed_loadout(mode).unwrap();
            let l = super::loadout_from_choice(&d, &rich, mode).unwrap();
            assert_eq!(l.weapon.mags.len(), kit.mags as usize, "{mode:?}: six magazines");
            assert!(l.weapon.mags.iter().all(|m| m.choice == ap2), "{mode:?}: slot 1's ammo everywhere");
            assert_eq!(l.halo.tiers, kit.armor[1].tiers, "{mode:?}: H2 T2 is armor T2");
            // no magazine at all, or seven: refused, as everywhere
            for odd in [vec![], vec![AmmoChoice::STANDARD; 7]] {
                let c = mags("ar7_mako", &odd, "arm_none");
                assert_eq!(super::loadout_from_choice(&d, &c, mode).err(), Some(LoadoutError::MagCount));
            }
        }
    }

    #[test]
    fn magazine_count_is_one_to_six_in_the_range() {
        let d = GameData::embedded();
        let std = AmmoChoice::STANDARD;
        let range = |m: &[AmmoChoice]| {
            super::loadout_from_choice(&d, &mags("ar7_mako", m, "arm_none"), MatchMode::Range)
                .map(|l| l.weapon.mags.len())
        };
        assert_eq!(range(&[]), Err(LoadoutError::MagCount));
        assert_eq!(range(&[std; 7]), Err(LoadoutError::MagCount));
        assert_eq!(range(&[std; 6]), Ok(6));
    }

    #[test]
    fn npc_and_wrong_class_ammo_are_refused() {
        let d = GameData::embedded();
        let shr = AmmoChoice { kind: AmmoKind::Shrapnel, tier: 1 };
        let rip = AmmoChoice { kind: AmmoKind::Rip, tier: 1 };
        assert_eq!(loadout_from_choice(&d, &choice("ar7_mako", shr, "arm_none")).err(), Some(LoadoutError::Ammo));
        assert_eq!(loadout_from_choice(&d, &choice("ar7_mako", rip, "arm_none")).err(), Some(LoadoutError::Ammo));
        // every mode (the gun range too) only takes slot 1's ammo: a bad later magazine is reloaded with it
        let one_bad = mags("ar7_mako", &[AmmoChoice::STANDARD, shr], "arm_none");
        assert!(super::loadout_from_choice(&d, &one_bad, MatchMode::Range).is_ok());
        assert!(loadout_from_choice(&d, &one_bad).is_ok());
        let bad_first = mags("ar7_mako", &[shr, AmmoChoice::STANDARD], "arm_none");
        assert_eq!(loadout_from_choice(&d, &bad_first).err(), Some(LoadoutError::Ammo));
        assert_eq!(
            loadout_from_choice(&d, &choice("nope", AmmoChoice::STANDARD, "arm_none")).err(),
            Some(LoadoutError::UnknownWeapon)
        );
    }

    /// Agents are dealt from the pool by the match's seed and the player: the same seed deals the same, and
    /// over many players every agent turns up about as often.
    #[test]
    fn agents_are_dealt_at_random_but_repeatably() {
        let pool: Vec<String> = ["kestrel", "solace"].map(String::from).to_vec();
        assert_eq!(deal_agent(&pool, 7, 3), deal_agent(&pool, 7, 3));
        let kestrels = (0..1000).filter(|p| deal_agent(&pool, 7, *p).map(|a| a.as_str()) == Some("kestrel")).count();
        assert!((420..580).contains(&kestrels), "{kestrels}");
        let seeds = (0..64).filter(|s| deal_agent(&pool, *s, 3) != deal_agent(&pool, 0, 3)).count();
        assert!(seeds > 10, "another match deals again ({seeds})");
        assert_eq!(deal_agent(&[], 7, 3), None);
        assert_eq!(deal_agent(&pool[..1], 7, 3).map(|a| a.as_str()), Some("kestrel"));
    }

    #[test]
    fn bypass_rolls_are_deterministic_and_spread() {
        assert_eq!(bypass_roll(7, 3, 9), bypass_roll(7, 3, 9));
        let under = (0..1000).filter(|i| bypass_roll(7, *i, 9) < 0.2).count();
        assert!((150..250).contains(&under), "{under}");
    }
}

/// Test bots (`bots.rs`) on a host: they take seats by the lobby's rules, and a bot's shots go through the
/// normal shot check and damage, with kill credit, and it respawns.
#[cfg(test)]
mod bot_tests {
    use super::*;
    use crate::bots::{Bot, BotControl, BotRequest, BotRequests, Tuning, bot_id};
    use lightyear::prelude::client::ClientPlugins;
    use vetf_sim::bot::BotTuning;
    use vetf_sim::input::Buttons;
    use vetf_sim::movement::collision::{Brush, BrushKind};

    /// A flat floor with one spawn at the origin, looking north (-Z).
    fn arena() -> Level {
        let mut level = Level { name: "arena".into(), kill_y: -20.0, ..Level::default() };
        let floor = Brush::cuboid(Vec3::new(-60.0, -1.0, -60.0), Vec3::new(60.0, 0.0, 60.0), BrushKind::Solid);
        level.world.push(floor);
        level.spawns.push(SpawnPoint { pos: Vec3::ZERO, yaw: 0.0, team: None });
        level
    }

    /// The arena is open, so in free-for-all the host sees every point and a bot spawns in the farthest corner
    /// (`spawn_pick`'s fallback). Tests that need the bot at a set distance stand it on the arena's spawn.
    fn stand_on_the_arena_spawn(app: &mut App, bot: Entity) {
        app.world_mut().get_mut::<PlayerMove>(bot).unwrap().0.pos = Vec3::ZERO;
    }

    /// A host's world: lightyear's plugins and a started server (no links), the data, the arena, a match, and
    /// the host's tick in order: bot requests, bot brains, the simulation, the shot check, deaths, respawns.
    fn host(mode: MatchMode, phase: MatchPhase, max_players: u32) -> App {
        let tick = std::time::Duration::from_secs_f64(1.0 / GameData::embedded().net.tick_hz as f64);
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, bevy::state::app::StatesPlugin));
        app.add_plugins((ServerPlugins { tick_duration: tick }, ClientPlugins { tick_duration: tick }));
        app.add_plugins(vetf_net::ProtocolPlugin { input_redundancy: 1 });
        app.finish();
        app.cleanup();
        app.world_mut().spawn((Name::new("Server"), Server::default(), Linked, Started));
        app.add_message::<PlayerDied>().add_message::<LocalShot>().add_message::<LocalPlayerEvents>();
        app.add_message::<FeedOut>().add_message::<StreakOut>();
        app.add_message::<crate::throwables::ThrowLaunched>().init_resource::<crate::throwables::HostThrows>();
        app.add_message::<crate::throwables::KnifeSlashed>().add_message::<crate::interact::InteractPressed>();
        app.add_message::<crate::frames::swipe::ClawSwiped>().add_message::<crate::glass::PaneBroke>();
        app.init_resource::<crate::interact::HostPickups>();
        let d = GameData::embedded();
        let rules = d.rules.deathmatch(mode);
        app.world_mut().spawn(MatchState {
            mode,
            map: "arena".into(),
            score_a: 0,
            score_b: 0,
            score_limit: rules.score_limit,
            time_left_s: rules.time_limit_s,
            phase,
            lobby_name: String::new(),
            max_players,
            rules: d.rules.rulesets.get(mode),
            mag_check: Default::default(),
            tick_hz: 120,
            snapshot_hz: 60,
            settings: rules.settings(),
        });
        app.insert_resource(Data(Arc::new(d)));
        app.insert_resource(CurrentLevel(Arc::new(arena())));
        app.init_resource::<PendingClaims>().init_resource::<crate::client::Feedback>();
        app.init_resource::<BotRequests>().init_resource::<LocalTimeline>();
        app.insert_resource(Tuning(BotTuning::embedded()));
        app.add_systems(
            Update,
            (
                crate::bots::apply_bot_requests,
                crate::bots::drive_bots,
                simulate_authoritative,
                resolve_claims,
                crate::throwables::host_step,
                crate::frames::swipe::host_swipes,
                handle_deaths,
                respawn_players,
            )
                .chain(),
        );
        app
    }

    /// The host's own player (id 0, no input: it stands still looking north) at `pos`.
    fn host_player(app: &mut App, pos: Vec3, team: Option<Team>) -> Entity {
        let d = GameData::embedded();
        let mode = app.world_mut().query::<&MatchState>().single(app.world()).unwrap().mode;
        let spawn = SpawnPoint { pos, yaw: 0.0, team };
        let sp = ServerPlayer::new(Entity::PLACEHOLDER, PeerId::Local(0));
        let info = PlayerInfo { name: "HOST".into(), team, bot: false };
        app.world_mut()
            .spawn((new_player(&d, mode, 0, info, spawn, sp), Replicate::to_clients(NetworkTarget::All)))
            .id()
    }

    fn tick(app: &mut App) {
        app.world_mut().resource_mut::<LocalTimeline>().apply_delta(1);
        app.update();
    }

    fn bots(app: &mut App) -> Vec<(Entity, u32, PlayerInfo)> {
        let mut q = app.world_mut().query::<(Entity, &Bot, &PlayerInfo)>();
        let mut v: Vec<_> = q.iter(app.world()).map(|(e, b, i)| (e, b.n, i.clone())).collect();
        v.sort_by_key(|b| b.1);
        v
    }

    fn request(app: &mut App, r: BotRequest, n: usize) {
        app.world_mut().resource_mut::<BotRequests>().0.extend(std::iter::repeat_n(r, n));
    }

    /// ADD BOT in a team deathmatch lobby: each bot on the team with fewer players, named BOT 1, 2, ..., marked
    /// as a bot, until the seats run out; REMOVE BOT takes the last one and frees its seat and number. In the
    /// lobby they are READY and hold their fire.
    #[test]
    fn bots_take_seats_on_the_smaller_team_and_hold_fire_in_the_lobby() {
        let mut app = host(MatchMode::Tdm, MatchPhase::Lobby, 4);
        // The host faces north, 15 m in front of the spawn the bots get.
        host_player(&mut app, Vec3::new(0.0, 0.0, -15.0), Some(Team::A));
        request(&mut app, BotRequest::Add, 5);
        tick(&mut app);
        let got: Vec<(u32, String, Option<Team>, bool)> =
            bots(&mut app).into_iter().map(|(_, n, i)| (n, i.name, i.team, i.bot)).collect();
        assert_eq!(
            got,
            [
                (1, "BOT 1".into(), Some(Team::B), true),
                (2, "BOT 2".into(), Some(Team::A), true),
                (3, "BOT 3".into(), Some(Team::B), true),
            ],
            "4 seats: the host and three bots, the rest refused"
        );
        let ids: Vec<u64> = app.world_mut().query::<(&PlayerId, &Bot)>().iter(app.world()).map(|(i, _)| i.0).collect();
        assert!(ids.iter().all(|id| *id != 0) && ids.contains(&bot_id(1)));
        for _ in 0..120 {
            tick(&mut app);
            let mut q = app.world_mut().query::<(&BotControl, &PlayerNet)>();
            for (c, net) in q.iter(app.world()) {
                assert!(!c.frame.buttons.held(Buttons::FIRE), "no shots in the lobby");
                assert!(net.ready, "bots are READY");
            }
        }
        request(&mut app, BotRequest::Remove, 1);
        tick(&mut app);
        assert_eq!(bots(&mut app).iter().map(|b| b.1).collect::<Vec<_>>(), [1, 2], "the last one added goes");
        request(&mut app, BotRequest::Add, 1);
        tick(&mut app);
        assert_eq!(bots(&mut app).iter().map(|b| (b.1, b.2.team)).next_back(), Some((3, Some(Team::B))), "seat reused");
        request(&mut app, BotRequest::Remove, 9);
        tick(&mut app);
        assert!(bots(&mut app).is_empty(), "removing more than there are is fine");
    }

    /// The host's world ready for joiners: the join observer, the host's session and the seat count.
    fn open_to_joiners(app: &mut App) -> Seats {
        let mut session = crate::net::Session::default();
        session.role = Role::Host;
        app.insert_resource(session);
        app.add_observer(on_link_connected);
        let seats = Seats::new(16);
        app.insert_resource(seats.clone());
        app.add_systems(Update, count_seats);
        seats
    }

    /// A player joining over the network (peer `id`, at the host's tick rate) finishes connecting; their player,
    /// if they got one.
    fn join(app: &mut App, id: u64) -> Option<Entity> {
        let hz = app.world().resource::<Data>().net.tick_hz;
        join_at(app, id, hz)
    }

    /// A player joining at `tick_hz` (their netcode id says it: `vetf_net::client_id`).
    fn join_at(app: &mut App, id: u64, tick_hz: u32) -> Option<Entity> {
        let id = vetf_net::client_id(tick_hz, id);
        let server = app.world_mut().query_filtered::<Entity, With<Server>>().single(app.world()).unwrap();
        app.world_mut().spawn((LinkOf { server }, ClientOf, Connected, RemoteId(PeerId::Netcode(id))));
        tick(app);
        let mut q = app.world_mut().query::<(Entity, &PlayerId)>();
        q.iter(app.world()).find(|(_, p)| p.0 == PeerId::Netcode(id).to_bits()).map(|(e, _)| e)
    }

    /// A joiner at another tick rate gets no seat, and no bot gives one up for them: they reconnect at the host's
    /// rate (and then take the bot's seat like anyone).
    #[test]
    fn a_joiner_at_another_tick_rate_gets_no_seat() {
        let mut app = host(MatchMode::Ffa, MatchPhase::Live, 4);
        open_to_joiners(&mut app);
        host_player(&mut app, Vec3::new(0.0, 0.0, -15.0), None);
        request(&mut app, BotRequest::Add, 3);
        tick(&mut app);
        let host_hz = app.world().resource::<Data>().net.tick_hz;
        let other = *app.world().resource::<Data>().net.tick_rates.iter().find(|hz| **hz != host_hz).unwrap();
        assert_eq!(join_at(&mut app, 42, other), None, "{other} Hz on a {host_hz} Hz host: no player");
        assert_eq!(bots(&mut app).len(), 3, "and every bot keeps its seat");
        assert!(join_at(&mut app, 42, host_hz).is_some(), "at the host's rate it joins");
        assert_eq!(bots(&mut app).len(), 2);
    }

    fn players(app: &mut App) -> usize {
        app.world_mut().query::<&ServerPlayer>().iter(app.world()).count()
    }

    /// A team deathmatch lobby full of bots: the netcode lets a joiner in (bots hold no seat there), a bot
    /// from the team the joiner goes to gives up its seat and the joiner takes it; once only players are
    /// left, the next joiner is turned away.
    #[test]
    fn a_full_tdm_lobby_makes_room_by_dropping_a_bot() {
        let mut app = host(MatchMode::Tdm, MatchPhase::Lobby, 4);
        let seats = open_to_joiners(&mut app);
        host_player(&mut app, Vec3::new(0.0, 0.0, -15.0), Some(Team::A));
        request(&mut app, BotRequest::Add, 3);
        tick(&mut app);
        assert_eq!(players(&mut app), 4, "the host and BOT 1 (B), 2 (A), 3 (B)");
        assert_eq!(seats.free(), 3, "the netcode still takes joiners");
        // 2 v 2: the joiner goes to A, so A's bot (BOT 2) leaves
        let p = join(&mut app, 42).expect("never refused while a bot holds a seat");
        assert_eq!(app.world().get::<PlayerInfo>(p).unwrap().team, Some(Team::A));
        let left: Vec<(u32, Option<Team>)> = bots(&mut app).into_iter().map(|(_, n, i)| (n, i.team)).collect();
        assert_eq!(left, [(1, Some(Team::B)), (3, Some(Team::B))]);
        assert_eq!(players(&mut app), 4);
        assert_eq!(seats.free(), 2);
        // A has only players now: B's latest bot (BOT 3) leaves and the joiner takes B's seat
        let p = join(&mut app, 43).unwrap();
        assert_eq!(app.world().get::<PlayerInfo>(p).unwrap().team, Some(Team::B));
        assert_eq!(bots(&mut app).iter().map(|b| b.1).collect::<Vec<_>>(), [1]);
        join(&mut app, 44).unwrap();
        assert!(bots(&mut app).is_empty());
        assert_eq!(players(&mut app), 4);
        assert_eq!(seats.free(), 0, "four players: the netcode says full");
        assert_eq!(join(&mut app, 45), None, "players only: no seat");
        assert_eq!(players(&mut app), 4);
    }

    /// A free-for-all match in progress: each joiner takes the seat of the most recently added bot (not the
    /// highest number: numbers are reused), while the match goes on.
    #[test]
    fn a_full_match_in_progress_drops_its_latest_bot() {
        let mut app = host(MatchMode::Ffa, MatchPhase::Live, 4);
        let seats = open_to_joiners(&mut app);
        host_player(&mut app, Vec3::new(0.0, 0.0, -15.0), None);
        request(&mut app, BotRequest::Add, 3);
        tick(&mut app);
        assert_eq!(players(&mut app), 4);
        // as if BOT 1 had left and been added again last
        let (b1, ..) = bots(&mut app)[0].clone();
        app.world_mut().get_mut::<Bot>(b1).unwrap().added = 10;
        let p = join(&mut app, 42).unwrap();
        assert_eq!(app.world().get::<PlayerInfo>(p).unwrap().team, None);
        assert_eq!(bots(&mut app).iter().map(|b| b.1).collect::<Vec<_>>(), [2, 3], "BOT 1, the latest, left");
        let mut q = app.world_mut().query::<&MatchState>();
        assert_eq!(q.single(app.world()).unwrap().phase, MatchPhase::Live, "the match goes on");
        join(&mut app, 43).unwrap();
        assert_eq!(bots(&mut app).iter().map(|b| b.1).collect::<Vec<_>>(), [2]);
        assert_eq!(players(&mut app), 4);
        assert_eq!(seats.free(), 1, "one bot left: one more joiner fits");
    }

    /// Smoke hides the host from a bot: with a cloud between them it never fires; once the smoke is gone it does.
    /// The bot is held on the arena's spawn, the cloud between the two. Left to walk, where it looks hangs on when its
    /// walk grid is ready, and a worker thread builds that: on a busy machine it wandered off and never saw the host.
    #[test]
    fn a_bot_does_not_see_through_smoke() {
        use crate::throwables::HostThrows;
        use vetf_sim::throwable::{Smoke, ThrowId};
        let d = GameData::embedded();
        let mut app = host(MatchMode::Ffa, MatchPhase::Live, 8);
        let me = host_player(&mut app, Vec3::new(0.0, 0.0, -15.0), None);
        request(&mut app, BotRequest::Add, 1);
        tick(&mut app);
        let bot = bots(&mut app)[0].0;
        let grown = (d.throwables.smoke.grow_s / d.tick_dt()) as u32 + 1;
        let cloud = Smoke { id: ThrowId { owner: 0, seq: 1 }, at: Vec3::new(0.0, 0.0, -7.5), age: grown };
        app.world_mut().resource_mut::<HostThrows>().world.smokes.push(cloud);
        let full = *app.world().get::<Vitals>(me).unwrap();
        for _ in 0..600 {
            stand_on_the_arena_spawn(&mut app, bot);
            tick(&mut app);
            let fire = app.world().get::<BotControl>(bot).unwrap().frame.buttons.held(Buttons::FIRE);
            assert!(!fire, "no shot into the smoke");
        }
        let v = *app.world().get::<Vitals>(me).unwrap();
        assert_eq!((v.health, v.halo.shield), (full.health, full.halo.shield), "untouched behind the smoke");
        app.world_mut().resource_mut::<HostThrows>().world.smokes.clear();
        let mut hurt = false;
        for _ in 0..600 {
            stand_on_the_arena_spawn(&mut app, bot);
            tick(&mut app);
            let v = app.world().get::<Vitals>(me).unwrap();
            hurt |= v.health != full.health || v.halo.shield != full.halo.shield;
        }
        assert!(hurt, "with the smoke gone, it shoots");
    }

    /// Fire burns whoever stands in it, over time, through the halo and health: a fire the host threw kills the
    /// host with nobody credited (a suicide, cause FIRE); an enemy's fire gives that enemy the kill. Someone
    /// standing beside it is untouched.
    #[test]
    fn fire_burns_over_time_and_credits_an_enemy_thrower() {
        use crate::throwables::HostThrows;
        use vetf_sim::throwable::{Fire, ThrowId};
        let d = GameData::embedded();
        let fd = d.throwables.molotov.damage;
        for thrower_is_bot in [false, true] {
            let mut app = host(MatchMode::Ffa, MatchPhase::Live, 8);
            // A blind bot (it sees nobody): only the fire hurts here.
            app.insert_resource(Tuning(BotTuning { range_m: 0.01, ..BotTuning::embedded() }));
            let me = host_player(&mut app, Vec3::new(0.0, 0.0, -15.0), None);
            request(&mut app, BotRequest::Add, 1);
            tick(&mut app);
            let bot = bots(&mut app)[0].0;
            let owner = if thrower_is_bot { bot_id(1) } else { 0 };
            // Past the spawn protection.
            for _ in 0..(d.rules.ffa.spawn_protection_s / d.tick_dt()) as u32 + 2 {
                tick(&mut app);
            }
            // A fire a second old (spread to its full size).
            let fire = Fire { id: ThrowId { owner, seq: 1 }, at: Vec3::new(0.0, 0.0, -15.0), age: d.net.tick_hz };
            app.world_mut().resource_mut::<HostThrows>().world.fires.push(fire);
            let full = *app.world().get::<Vitals>(me).unwrap();
            let left = |app: &App| {
                let v = app.world().get::<Vitals>(me).unwrap();
                v.health.hp.iter().map(|(_, h)| h.max(0.0)).sum::<f32>() + v.halo.total()
            };
            let before = left(&app);
            // One second in it: four pulses' worth of damage, between the halo arc and health.
            for _ in 0..d.net.tick_hz {
                tick(&mut app);
            }
            let pulse = fd.dps * fd.pulse_s;
            let lost = before - left(&app);
            assert!(lost >= pulse * 3.5 && lost <= pulse * 4.5 + 1.0, "{lost} for {pulse} a pulse");
            assert!(app.world().get::<Vitals>(me).unwrap().health.hp[fd.zone] < full.health.hp[fd.zone]);
            // Already hurt badly: the fire finishes them.
            {
                let mut v = app.world_mut().get_mut::<Vitals>(me).unwrap();
                v.health.hp.legs = 0.0;
                v.health.hp.torso = 12.0;
            }
            let mut died = false;
            for _ in 0..120 {
                tick(&mut app);
                died |= app.world().get::<Vitals>(me).unwrap().health.dead;
                if died {
                    break;
                }
            }
            assert!(died, "burnt to death");
            let bot_v = app.world().get::<Vitals>(bot).unwrap();
            assert_eq!(bot_v.health.hp, Health::new(d.armor.zone_hp).hp, "the bot away from it is untouched");
            let sp = app.world().get::<ServerPlayer>(me).unwrap();
            assert_eq!(app.world().get::<Score>(me).unwrap().deaths, 1);
            let kills = app.world().get::<Score>(bot).unwrap().kills;
            if thrower_is_bot {
                assert_eq!(kills, 1, "the enemy thrower gets the kill");
                assert_eq!(sp.death.and_then(|(k, _)| k), Some(bot_id(1)));
            } else {
                assert_eq!(kills, 0);
                assert_eq!(sp.death.and_then(|(k, _)| k), None, "burning yourself is nobody's kill");
            }
            assert!(!sp.life.taken.is_empty(), "the recap lists the burns");
        }
    }

    /// Corrosive gas (throwables round) eats health straight through the halo (its arcs keep their shield), a pulse
    /// every `pulse_s`; an enemy thrower gets the kill (cause GAS), the thrower's own gas is nobody's; a bot far from
    /// the cloud is untouched.
    #[test]
    fn gas_corrodes_health_not_the_halo_and_credits_an_enemy_thrower() {
        use crate::throwables::HostThrows;
        use vetf_sim::gas::{GasCloud, flood_fill};
        use vetf_sim::throwable::ThrowId;
        let d = GameData::embedded();
        let g = d.throwables.gas;
        for thrower_is_bot in [false, true] {
            let mut app = host(MatchMode::Ffa, MatchPhase::Live, 8);
            app.insert_resource(Tuning(BotTuning { range_m: 0.01, ..BotTuning::embedded() }));
            let at = Vec3::new(0.0, 0.0, -15.0);
            let me = host_player(&mut app, at, None);
            request(&mut app, BotRequest::Add, 1);
            tick(&mut app);
            let bot = bots(&mut app)[0].0;
            let owner = if thrower_is_bot { bot_id(1) } else { 0 };
            for _ in 0..(d.rules.ffa.spawn_protection_s / d.tick_dt()) as u32 + 2 {
                tick(&mut app);
            }
            // A cloud spread to its full size around the host.
            let cells = flood_fill(&g, &arena().world, at);
            let mut cloud = GasCloud::new(&g, ThrowId { owner, seq: 1 }, at, cells);
            cloud.age = (g.spread_s / d.tick_dt()) as u32 + 2;
            app.world_mut().resource_mut::<HostThrows>().world.gases.push(cloud);
            let halo = app.world().get::<Vitals>(me).unwrap().halo.total();
            let hp = |app: &App| {
                app.world().get::<Vitals>(me).unwrap().health.hp.iter().map(|(_, h)| h.max(0.0)).sum::<f32>()
            };
            let before = hp(&app);
            // One second in it: two pulses (one at once, one half a second on).
            for _ in 0..d.net.tick_hz {
                tick(&mut app);
            }
            let pulse = g.damage.dps * g.damage.pulse_s;
            let lost = before - hp(&app);
            assert!(lost >= pulse * 1.5 && lost <= pulse * 2.5 + 0.5, "{lost} for {pulse} a pulse");
            assert_eq!(app.world().get::<Vitals>(me).unwrap().halo.total(), halo, "the halo keeps its shield");
            {
                let mut v = app.world_mut().get_mut::<Vitals>(me).unwrap();
                v.health.hp.torso = 3.0;
            }
            let mut died = false;
            for _ in 0..240 {
                tick(&mut app);
                died |= app.world().get::<Vitals>(me).unwrap().health.dead;
                if died {
                    break;
                }
            }
            assert!(died, "eaten away");
            let bot_v = app.world().get::<Vitals>(bot).unwrap();
            assert_eq!(bot_v.health.hp, Health::new(d.armor.zone_hp).hp, "the bot away from it is untouched");
            let sp = app.world().get::<ServerPlayer>(me).unwrap();
            let kills = app.world().get::<Score>(bot).unwrap().kills;
            if thrower_is_bot {
                assert_eq!(kills, 1, "the enemy thrower gets the kill");
                assert_eq!(sp.death.and_then(|(k, _)| k), Some(bot_id(1)));
            } else {
                assert_eq!(kills, 0);
                assert_eq!(sp.death.and_then(|(k, _)| k), None, "your own gas is nobody's kill");
            }
            assert!(sp.life.taken.iter().any(|h| h.weapon == crate::throwables::GAS), "the recap lists the gas");
        }
    }

    /// An EMP canister on its fuse (throwables round): the pulse stuns the host in reach (no damage: health and the
    /// halo's shield as they were; the halo's regen held for the stun), for the strength's time, and spares the bot
    /// past its reach. A stunned bot sees nobody: it holds its fire for the stun, then shoots again.
    #[test]
    fn an_emp_stuns_without_damage_and_a_stunned_bot_holds_fire() {
        use crate::throwables::HostThrows;
        use vetf_sim::throwable::{Launch, Projectile, ThrowId, ThrowKind};
        let d = GameData::embedded();
        let e = d.throwables.emp;
        let mut app = host(MatchMode::Ffa, MatchPhase::Live, 8);
        let at = Vec3::new(0.0, 0.0, -15.0);
        let me = host_player(&mut app, at, None);
        request(&mut app, BotRequest::Add, 1);
        tick(&mut app);
        let bot = bots(&mut app)[0].0;
        stand_on_the_arena_spawn(&mut app, bot);
        for _ in 0..(d.rules.ffa.spawn_protection_s / d.tick_dt()) as u32 + 2 {
            tick(&mut app);
        }
        // Keep the host alive through the bot's shots: only the stun is looked at here.
        let canister = |owner: u64, seq: u16, pos: Vec3| {
            let l = Launch {
                kind: ThrowKind::Emp,
                seq,
                origin: pos + Vec3::Y * 0.3,
                vel: Vec3::ZERO,
                ..Default::default()
            };
            let mut p = Projectile::new(ThrowId { owner, seq }, &l);
            p.age = (e.fuse_s / d.tick_dt()) as u32 - 2;
            p
        };
        let full = *app.world().get::<Vitals>(me).unwrap();
        app.world_mut().resource_mut::<HostThrows>().world.projectiles.push(canister(bot_id(1), 1, at));
        let mut stunned = None;
        for _ in 0..4 {
            tick(&mut app);
            let v = app.world().get::<Vitals>(me).unwrap();
            if v.wounds.jammed() {
                stunned = Some(*v);
                break;
            }
        }
        let v = stunned.expect("the pulse stunned the host");
        assert!(
            v.wounds.emp_power > 0.99 && v.wounds.emp_s > e.max_s - 0.1,
            "full strength at its feet: {:?}",
            v.wounds
        );
        assert!(v.halo.regen_wait_s >= v.wounds.emp_s - 1e-3, "the halo's regen waits out the stun");
        assert_eq!(v.halo.shield, full.halo.shield, "no shield taken");
        assert!(!app.world().get::<Vitals>(bot).unwrap().wounds.jammed(), "the bot 15 m away is past its reach");
        // Now a pulse at the bot (the host's): it holds its fire while stunned, then fires again.
        {
            let mut v = app.world_mut().get_mut::<Vitals>(me).unwrap();
            v.wounds = Default::default();
        }
        app.world_mut().resource_mut::<HostThrows>().world.projectiles.push(canister(0, 2, Vec3::ZERO));
        let fired = |app: &mut App| {
            let mut q = app.world_mut().query::<(&Bot, &BotControl)>();
            q.iter(app.world()).any(|(_, c)| c.frame.buttons.held(Buttons::FIRE))
        };
        for _ in 0..4 {
            tick(&mut app);
        }
        let jam = app.world().get::<Vitals>(bot).unwrap().wounds;
        assert!(jam.jammed(), "the bot at the canister is stunned");
        for _ in 0..((jam.emp_s - 0.2) / d.tick_dt()) as u32 {
            tick(&mut app);
            assert!(!fired(&mut app), "a stunned bot sees nobody");
            let mut v = app.world_mut().get_mut::<Vitals>(me).unwrap();
            v.health = full.health;
        }
        let mut shot = false;
        for _ in 0..(3.0 / d.tick_dt()) as u32 {
            tick(&mut app);
            shot |= fired(&mut app);
            let mut v = app.world_mut().get_mut::<Vitals>(me).unwrap();
            v.health = full.health;
        }
        assert!(shot, "the stun wore off: it shoots again");
    }

    /// Bots walk out of gas (throwables round): a bot standing in a cloud steps out of it to the nearest clear
    /// ground and stays out.
    #[test]
    fn a_bot_walks_out_of_gas() {
        use crate::throwables::HostThrows;
        use vetf_sim::gas::{GasCloud, flood_fill};
        use vetf_sim::throwable::ThrowId;
        let d = GameData::embedded();
        let g = d.throwables.gas;
        let mut app = host(MatchMode::Ffa, MatchPhase::Live, 8);
        app.insert_resource(Tuning(BotTuning { range_m: 0.01, ..BotTuning::embedded() }));
        host_player(&mut app, Vec3::new(0.0, 0.0, -40.0), None);
        request(&mut app, BotRequest::Add, 1);
        tick(&mut app);
        let bot = bots(&mut app)[0].0;
        let start = app.world().get::<PlayerMove>(bot).unwrap().0.pos;
        let cells = flood_fill(&g, &arena().world, start);
        let mut cloud = GasCloud::new(&g, ThrowId { owner: 0, seq: 1 }, start, cells);
        cloud.age = (g.spread_s / d.tick_dt()) as u32 + 2;
        let dt = d.tick_dt();
        let mid =
            |app: &App| app.world().get::<PlayerMove>(bot).unwrap().0.pos + Vec3::Y * crate::throwables::GAS_BODY_Y_M;
        app.world_mut().resource_mut::<HostThrows>().world.gases.push(cloud);
        let inside = |app: &App| {
            let p = mid(app);
            app.world().resource::<HostThrows>().world.gas_at(&d.throwables, dt, p).is_some()
        };
        assert!(inside(&app), "it starts in the gas");
        let mut out_at = None;
        for i in 0..(6.0 / dt) as u32 {
            tick(&mut app);
            if !inside(&app) {
                out_at = Some(i);
                break;
            }
        }
        assert!(out_at.is_some(), "it walked out");
        for _ in 0..60 {
            tick(&mut app);
        }
        assert!(!inside(&app), "and stays out");
        assert!(mid(&app).distance(start) > 3.0, "it moved away");
    }

    /// A live free-for-all: the bot sees the host's head, turns, fires; its shots go through the host's normal
    /// claim check and damage (the halo first, then health), the host dies with the bot credited (the kill, the
    /// death screen's killer and recap), and the bot, killed in turn, presses RESPAWN and comes back.
    #[test]
    fn a_bot_shoots_through_the_normal_path_scores_the_kill_and_respawns() {
        let d = GameData::embedded();
        let mut app = host(MatchMode::Ffa, MatchPhase::Live, 8);
        let me = host_player(&mut app, Vec3::new(0.0, 0.0, -15.0), None);
        request(&mut app, BotRequest::Add, 1);
        tick(&mut app);
        let bot = bots(&mut app)[0].0;
        stand_on_the_arena_spawn(&mut app, bot);
        let full = *app.world().get::<Vitals>(me).unwrap();
        let mut hurt = false;
        for _ in 0..1800 {
            tick(&mut app);
            let v = app.world().get::<Vitals>(me).unwrap();
            hurt |= v.halo != full.halo || v.health != full.health;
            if v.health.dead {
                break;
            }
        }
        assert!(hurt, "the bot's shots did damage");
        let v = *app.world().get::<Vitals>(me).unwrap();
        assert!(v.health.dead, "the bot killed the host");
        assert_eq!(app.world().get::<Score>(bot).unwrap().kills, 1, "kill credit");
        assert_eq!(app.world().get::<Score>(me).unwrap().deaths, 1);
        let sp = app.world().get::<ServerPlayer>(me).unwrap();
        assert_eq!(sp.death.and_then(|(k, _)| k), Some(bot_id(1)), "the death screen's killer");
        let recap = sp.life.recap(Some(bot_id(1)), None);
        assert!(!recap.taken.is_empty(), "and its recap");
        assert!(v.awaiting_respawn, "the host waits on the death screen");
        // The host shoots back (as its claim would): the bot dies, and presses RESPAWN once the timer is out.
        let cause = DeathCause::Shot;
        app.world_mut().write_message(PlayerDied { victim: bot, killer: Some(me), zone: Some(Zone::Head), cause });
        tick(&mut app);
        assert!(app.world().get::<Vitals>(bot).unwrap().health.dead);
        let timer = (d.rules.ffa.respawn_s / d.tick_dt()).ceil() as usize + 3;
        for _ in 0..timer {
            tick(&mut app);
        }
        assert!(!app.world().get::<Vitals>(bot).unwrap().health.dead, "the bot respawned on its own");
        assert!(app.world().get::<Vitals>(me).unwrap().health.dead, "the host still waits for RESPAWN");
        tick(&mut app);
        assert!(!app.world().get::<Bot>(bot).unwrap().fresh, "a new brain for the new life");
    }

    /// Round 5: bots carry `bots.ron`'s guns in turn (BOT 2 the Bison), from their first spawn.
    #[test]
    fn bots_carry_their_guns_in_turn() {
        let mut app = host(MatchMode::Tdm, MatchPhase::Lobby, 10);
        host_player(&mut app, Vec3::new(0.0, 0.0, -40.0), Some(Team::A));
        let guns = app.world().resource::<Tuning>().0.guns.clone();
        request(&mut app, BotRequest::Add, guns.len());
        tick(&mut app);
        let list: Vec<Entity> = bots(&mut app).iter().map(|b| b.0).collect();
        let d = GameData::embedded();
        let carried: Vec<String> =
            list.iter().map(|e| app.world().get::<PlayerLoadout>(*e).unwrap().0.weapon.spec(&d).id.clone()).collect();
        let want: Vec<String> = guns.iter().map(|g| g.weapon.clone()).collect();
        assert_eq!(carried, want);
        assert_eq!(carried[1], "bk12_bison");
    }

    /// A Bison bot (round 5) shoots only close in, and its pellets go through the host's pellet claims and
    /// per-pellet check: 6 m away it kills the host in a few pumps, with the Bison on the death recap.
    #[test]
    fn a_bison_bot_kills_close_in_through_the_pellet_claims() {
        let bison = || vetf_sim::bot::BotGun { weapon: "bk12_bison".into(), range_m: 12.0, sidearm: None };
        // Far: it holds its fire.
        let mut app = host(MatchMode::Ffa, MatchPhase::Live, 8);
        app.world_mut().resource_mut::<Tuning>().0.guns = vec![bison()];
        let me = host_player(&mut app, Vec3::new(0.0, 0.0, -25.0), None);
        request(&mut app, BotRequest::Add, 1);
        tick(&mut app);
        let bot = bots(&mut app)[0].0;
        stand_on_the_arena_spawn(&mut app, bot);
        for _ in 0..600 {
            tick(&mut app);
        }
        let bot = bots(&mut app)[0].0;
        let d = GameData::embedded();
        assert_eq!(app.world().get::<PlayerLoadout>(bot).unwrap().0.weapon.spec(&d).id, "bk12_bison");
        assert_eq!(app.world().get::<PlayerWeapon>(bot).unwrap().0.shot_seq, 0, "25 m is out of its range");
        assert!(!app.world().get::<Vitals>(me).unwrap().health.dead);
        // Close: it kills.
        let mut app = host(MatchMode::Ffa, MatchPhase::Live, 8);
        app.world_mut().resource_mut::<Tuning>().0.guns = vec![bison()];
        let me = host_player(&mut app, Vec3::new(0.0, 0.0, -6.0), None);
        request(&mut app, BotRequest::Add, 1);
        tick(&mut app);
        let bot = bots(&mut app)[0].0;
        stand_on_the_arena_spawn(&mut app, bot);
        for _ in 0..1800 {
            tick(&mut app);
            if app.world().get::<Vitals>(me).unwrap().health.dead {
                break;
            }
        }
        let bot = bots(&mut app)[0].0;
        assert!(app.world().get::<Vitals>(me).unwrap().health.dead, "the Bison bot killed the host");
        let shots = app.world().get::<PlayerWeapon>(bot).unwrap().0.shot_seq;
        assert!((1..=4).contains(&shots), "in a few pumps: {shots}");
        assert_eq!(app.world().get::<Score>(bot).unwrap().kills, 1);
        let recap = app.world().get::<ServerPlayer>(me).unwrap().life.recap(Some(bot_id(1)), None);
        assert!(recap.taken.iter().any(|t| t.weapon == "bk12_bison"), "{:?}", recap.taken);
    }

    /// SCRAP CLAW's swipe through the host's tick (DIRECTION_LOG 30): the claw player presses Melee once (the input
    /// comes in as a bot's would), the swipe starts and ends its spawn protection, and when it lands the host hits the
    /// enemy 1.9 m ahead once, on the head at eye level, for the swipe's damage through the halo arc first and then
    /// health, on the swiper's account (their life's damage dealt, the victim's last attacker). An enemy 2.2 m ahead
    /// is out of reach; a STANDARD player's press does nothing; nobody is hurt in the lobby.
    #[test]
    fn a_claw_swipe_hurts_the_enemy_in_reach_on_the_host() {
        use vetf_sim::data::AmmoChoice;
        use vetf_sim::input::InputFrame;
        let d = GameData::embedded();
        let swipe = d.frame("scrap_claw").claw().unwrap().swipe;
        for (frame, dist, phase, lands) in [
            ("scrap_claw", 1.9, MatchPhase::Live, true),
            ("scrap_claw", 2.2, MatchPhase::Live, false),
            ("standard", 1.9, MatchPhase::Live, false),
            ("scrap_claw", 1.9, MatchPhase::Lobby, false),
        ] {
            let mut app = host(MatchMode::Range, phase, 8);
            let swiper = host_player(&mut app, Vec3::ZERO, None);
            let mut l = Loadout::default_for(&d, MatchMode::Range).with_frame(frame);
            l.weapon = WeaponLoadout::resolve(&d, "hc50_mastiff", &[AmmoChoice::STANDARD; 4], &[]).unwrap();
            let press = BotControl { frame: InputFrame { melee: true, ..Default::default() }, last_shot: None };
            app.world_mut().entity_mut(swiper).insert((
                PlayerItems(ItemState::for_loadout(&l)),
                PlayerLoadout(l),
                press,
            ));
            app.world_mut().get_mut::<Vitals>(swiper).unwrap().protected_s = 1.0;
            let spawn = SpawnPoint { pos: Vec3::new(0.0, 0.0, -dist), yaw: 0.0, team: None };
            let info = PlayerInfo { name: "TARGET".into(), team: None, bot: false };
            let sp = ServerPlayer::new(Entity::PLACEHOLDER, PeerId::Local(7));
            let victim = app
                .world_mut()
                .spawn((
                    new_player(&d, MatchMode::Range, 7, info, spawn, sp),
                    Replicate::to_clients(NetworkTarget::All),
                ))
                .id();
            app.world_mut().get_mut::<Vitals>(victim).unwrap().protected_s = 0.0;
            let pool = |app: &App| {
                let v = app.world().get::<Vitals>(victim).unwrap();
                v.health.hp.iter().map(|(_, h)| *h).sum::<f32>() + v.halo.total()
            };
            let before = pool(&app);
            tick(&mut app);
            app.world_mut().get_mut::<BotControl>(swiper).unwrap().frame.melee = false;
            let swiping = app.world().get::<PlayerItems>(swiper).unwrap().0.claw;
            assert_eq!(swiping.swipe.is_some(), frame == "scrap_claw", "{frame}: the press starts a swipe");
            if frame == "scrap_claw" {
                assert_eq!(
                    app.world().get::<Vitals>(swiper).unwrap().protected_s,
                    0.0,
                    "a swipe ends spawn protection"
                );
            }
            for _ in 0..2 * swipe.total_ticks(d.net.tick_hz) {
                tick(&mut app);
            }
            let taken = before - pool(&app);
            let sp = app.world().get::<ServerPlayer>(swiper).unwrap();
            let dealt = crate::frames::life_totals(&sp.life, true).dealt;
            if lands {
                assert!((taken - swipe.damage.head).abs() < 0.5, "{frame} at {dist} m: took {taken}");
                assert!((dealt - swipe.damage.head).abs() < 0.5, "on the swiper's account: {dealt}");
                let vsp = app.world().get::<ServerPlayer>(victim).unwrap();
                assert_eq!(vsp.last_attacker, Some(swiper));
                assert_eq!(app.world().get::<PlayerItems>(swiper).unwrap().0.claw.count, 1, "one swipe");
            } else {
                assert!(taken.abs() < 1e-3 && dealt == 0.0, "{frame} at {dist} m in {phase:?}: took {taken}");
            }
        }
    }

    /// The swipe's lag compensation reads the swiper's interpolation delay as lightyear reports it with their inputs
    /// (fractional ticks); without one (the host's own player, a bot) the others are where they are.
    #[test]
    fn the_swipe_rewinds_by_the_swipers_interpolation_delay() {
        use crate::frames::swipe::delay_ticks;
        assert_eq!(delay_ticks(None), 0.0);
        let delay = InterpolationDelay { delay: lightyear::core::time::PositiveTickDelta::lit("6.5") };
        assert!((delay_ticks(Some(&delay)) - 6.5).abs() < 1e-3);
        let d = GameData::embedded();
        assert!((vetf_sim::claw::view_tick(&d, 100, delay_ticks(Some(&delay))) - 93.5).abs() < 1e-3);
    }
}
