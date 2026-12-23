//! Test bots for solo testing (user direction 2026-10-09: "a simple and quick bot so i can solo test, maybe add
//! bot button in the lobby screen, just a stationary that aims at my head when in sight is fine").
//!
//! A bot is a player the host simulates like its own: no client, no network link, no separate process (the
//! `--bot` option, which drives a joining client, is something else). It takes a seat (in team deathmatch on
//! the team with fewer players), plays `rules.ron`'s default loadout with `bots.ron`'s gun for it (the guns in turn,
//! each engaging only within its own range: the Bison close in), spawns, dies and respawns like anyone
//! (it presses RESPAWN as soon as it may), and shows in the lobby, the kill feed, the scoreboard and the death
//! screen. Its brain (`vetf_sim::bot`, senses, memory and aim in `vetf_sim::ai`: ENEMIES part A) spots, hears, remembers
//! and aims like a person at the match's BOT SKILL, and moves like one in a fight; its shots go
//! through `server::simulate_authoritative` and, as a claim the host makes for it, through the same shot check
//! and damage as everyone's (`server::resolve_claims`). Numbers: `game/assets/data/bots.ron`.
//!
//! The host adds and removes bots with ADD BOT / REMOVE BOT in the lobby, or `--bots N` on the command line.
//! A bot gives up its seat on its own when a player joins a full lobby or match (user direction 2026-10-09:
//! "make bot give up automatically"): see [`seat_joiner`].

use crate::boss::host::BossCrew;
use crate::config::{Cli, CurrentLevel, Data};
use crate::server::{
    ServerPlayer, free_seats, hostile, is_hosting, new_player, simulate_authoritative, spawn_for, spawn_roll,
    takes_damage,
};
use crate::shared::SimSystems;
use bevy::prelude::*;
use lightyear::prelude::*;
use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use vetf_net::bots::BotCallout;
use vetf_net::*;
use vetf_sim::ai::nav::WalkGrid;
use vetf_sim::ai::squad::{Member, Squads};
use vetf_sim::ai::{Body, Gait, Noise, move_noise};
use vetf_sim::bot::{BotBody, BotBrain, BotSees, BotTuning, BotWorld, Hit, Lob, kit_of};
use vetf_sim::data::WeightClass;
use vetf_sim::hitbox::Pose;
use vetf_sim::input::InputFrame;
use vetf_sim::level::Team;
use vetf_sim::movement::MoveMode;
use vetf_sim::weapon::Shot;

mod voice;

pub struct BotsPlugin;

impl Plugin for BotsPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<BotRequests>()
            .init_resource::<BotSaid>()
            .insert_resource(Tuning(load_tuning()))
            .add_systems(Update, (cli_bots, apply_bot_requests).chain().run_if(is_hosting))
            .add_systems(
                FixedUpdate,
                (wear_bodies, drive_bots, send_callouts)
                    .chain()
                    .in_set(SimSystems::Simulate)
                    .before(simulate_authoritative)
                    .run_if(is_hosting),
            );
        voice::build(app);
    }
}

/// `bots.ron`.
#[derive(Resource, Debug, Clone)]
pub struct Tuning(pub BotTuning);

/// From the data folder (so it can be tuned without a rebuild), else the built-in copy.
fn load_tuning() -> BotTuning {
    let path = crate::config::assets_root().join("data").join("bots.ron");
    match std::fs::read_to_string(&path).map(|text| BotTuning::parse(&text)) {
        Ok(Ok(t)) => t,
        Ok(Err(e)) => {
            error!("{e}; using the built-in copy");
            BotTuning::embedded()
        }
        Err(_) => BotTuning::embedded(),
    }
}

/// The host asks for a bot more or less (ADD BOT / REMOVE BOT, `--bots N`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BotRequest {
    Add,
    Remove,
}

/// Requests waiting for [`apply_bot_requests`].
#[derive(Resource, Debug, Default)]
pub struct BotRequests(pub Vec<BotRequest>);

/// A test bot: its number (BOT 1, BOT 2, ...) and its brain.
#[derive(Component, Debug, Clone)]
pub struct Bot {
    pub n: u32,
    /// The order bots were added in (higher: later). Numbers are reused, so they do not tell.
    pub added: u64,
    pub brain: BotBrain,
    /// Just (re)spawned: the brain starts over from its spawn view on the next tick.
    pub fresh: bool,
}

/// Where a mode sends a bot out of a fight, and how close it keeps (the campaign's enemies: their post, the objective
/// they attack; `None`: it roams as usual). Read by [`drive_bots`] as the brain's goal.
#[derive(Component, Debug, Clone, Copy, Default, PartialEq)]
pub struct BotGoal(pub Option<(Vec3, f32)>);

/// What the brain sends this tick, in place of a client's input, and the shot it fired last tick (its recoil).
#[derive(Component, Debug, Clone, Default)]
pub struct BotControl {
    pub frame: InputFrame,
    pub last_shot: Option<Shot>,
}

/// Puts every bot in its body (`bots.ron` `bodies`, in turn), whatever loadout it was just given: a join, a respawn, a
/// variant's or a royale's own kit. The body is a hidden frame no loadout may ask for, so it goes on after the host's
/// checks. A boss's crew has bodies of its own.
pub(crate) fn wear_bodies(
    tuning: Res<Tuning>,
    data: Res<Data>,
    mut bots: Query<(&Bot, &mut PlayerLoadout), (Changed<PlayerLoadout>, Without<BossCrew>)>,
) {
    for (bot, mut l) in &mut bots {
        let Some(body) = tuning.0.body(bot.n).filter(|b| data.frames.get(b).is_some()) else { continue };
        if l.0.frame != body {
            l.0.frame = body.into();
        }
    }
}

/// Bot `n`'s player id: far from the host's 0 and from any netcode client id in practice.
pub fn bot_id(n: u32) -> u64 {
    0xB070_0000_0000_0000 | n as u64
}

/// The lowest bot number not in use.
pub fn next_bot_number(taken: &[u32]) -> u32 {
    (1..).find(|n| !taken.contains(n)).unwrap_or(1)
}

/// The team a new bot joins: the one with fewer players (team A on a tie, as for joiners); none without teams.
pub fn bot_team(teams: bool, a: usize, b: usize) -> Option<Team> {
    teams.then_some(if a <= b { Team::A } else { Team::B })
}

/// A bot fits while the match has a free seat (it takes a seat like a player, and gives it up to a joiner).
pub fn can_add_bot(max_players: u32, players: usize) -> bool {
    free_seats(max_players, players) > 0
}

/// The bot REMOVE BOT takes out: the last one added (`bots` holds each bot's [`Bot::added`]).
pub fn bot_to_remove(bots: &[(Entity, u64)]) -> Option<Entity> {
    bots.iter().max_by_key(|(_, added)| *added).map(|(e, _)| *e)
}

/// A taken seat as the join rules see it: its team, and for a bot the order it was added in ([`Bot::added`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Seat {
    pub team: Option<Team>,
    pub bot: Option<u64>,
}

/// Where a player joining over the network sits: their team, and the seat (an index into the seats) of the
/// bot that leaves to make room for them, if any.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct JoinSeat {
    pub team: Option<Team>,
    pub evict: Option<usize>,
}

/// The seat for a player joining a match of `max_players` (lobby or in progress) that holds `seats`. A free
/// seat is theirs; with none, a bot gives up its seat: in team deathmatch one from the team the joiner goes
/// to (the smaller one, team A on a tie), else from the team with more bots; in free-for-all any bot; the
/// most recently added first. The joiner then takes the smaller team. `None` only when every seat holds a
/// player: joining is never refused while a bot holds a seat.
pub fn seat_joiner(max_players: u32, teams: bool, seats: &[Seat]) -> Option<JoinSeat> {
    let count = |t: Team, skip: Option<usize>| {
        seats.iter().enumerate().filter(|(i, s)| Some(*i) != skip && s.team == Some(t)).count()
    };
    let team_without = |skip: Option<usize>| bot_team(teams, count(Team::A, skip), count(Team::B, skip));
    if free_seats(max_players, seats.len()) > 0 {
        return Some(JoinSeat { team: team_without(None), evict: None });
    }
    // The latest bot on `team` (any team for `None`).
    let latest = |team: Option<Team>| {
        seats
            .iter()
            .enumerate()
            .filter(|(_, s)| team.is_none() || s.team == team)
            .filter_map(|(i, s)| s.bot.map(|added| (i, added)))
            .max_by_key(|(_, added)| *added)
            .map(|(i, _)| i)
    };
    let evict = if teams {
        let bots_on = |t: Team| seats.iter().filter(|s| s.bot.is_some() && s.team == Some(t)).count();
        let more = if bots_on(Team::A) >= bots_on(Team::B) { Team::A } else { Team::B };
        team_without(None).and_then(|t| latest(Some(t))).or_else(|| latest(Some(more))).or_else(|| latest(None))
    } else {
        latest(None)
    }?;
    Some(JoinSeat { team: team_without(Some(evict)), evict: Some(evict) })
}

/// The bots that leave so the `seats` of a lobby fit `max_players` (a mode switch to fewer seats, or a lower
/// MAX PLAYERS; user direction: "remove automatically"), as indexes into `seats`: the most recently added first,
/// in team deathmatch (`teams`) first from a team over its half. `None` when the players alone (bots aside)
/// do not fit: the host refuses that change. Nothing to remove: an empty list.
pub fn bots_to_trim(max_players: u32, teams: bool, seats: &[Seat]) -> Option<Vec<usize>> {
    let players = seats.iter().filter(|s| s.bot.is_none()).count();
    if players > max_players as usize {
        return None;
    }
    let per_team = (max_players / 2).max(1) as usize;
    let mut gone: Vec<usize> = Vec::new();
    while seats.len() - gone.len() > max_players as usize {
        let left = |i: &usize| !gone.contains(i);
        let on = |t: Team| (0..seats.len()).filter(left).filter(|i| seats[*i].team == Some(t)).count();
        let over: Vec<Team> =
            if teams { [Team::A, Team::B].into_iter().filter(|t| on(*t) > per_team).collect() } else { vec![] };
        let latest = |team_ok: &dyn Fn(Option<Team>) -> bool| {
            (0..seats.len())
                .filter(left)
                .filter(|i| team_ok(seats[*i].team))
                .filter_map(|i| seats[i].bot.map(|added| (i, added)))
                .max_by_key(|(_, added)| *added)
                .map(|(i, _)| i)
        };
        let pick = latest(&|t| t.is_some_and(|t| over.contains(&t))).or_else(|| latest(&|_| true))?;
        gone.push(pick);
    }
    Some(gone)
}

/// `--bots N`: once the match and the host's own player are there, ask for N bots.
fn cli_bots(
    cli: Res<Cli>,
    mut done: Local<bool>,
    matches: Query<(), With<MatchState>>,
    players: Query<&ServerPlayer>,
    mut requests: ResMut<BotRequests>,
) {
    if *done || matches.is_empty() || !players.iter().any(|p| p.peer.is_local()) {
        return;
    }
    *done = true;
    if cli.bots > 0 {
        info!("--bots: adding {} bot(s)", cli.bots);
        requests.0.extend(std::iter::repeat_n(BotRequest::Add, cli.bots as usize));
    }
}

/// Bot number `n`'s loadout (round 5): the default loadout with `bots.ron`'s gun for it, on that gun's default
/// parts. None when `guns` names none (the default loadout).
pub(crate) fn bot_choice(data: &vetf_sim::GameData, t: &BotTuning, n: u32) -> Option<LoadoutChoice> {
    let gun = t.gun(n)?;
    let mut c = crate::server::default_choice(data);
    // Bots wear the baseline frame (no passive, no ultimate).
    c.frame = data.frames.offered_or_default(vetf_sim::frame::STANDARD).into();
    if c.weapon != gun.weapon {
        c.weapon = gun.weapon.clone();
        c.attachments.clear();
    }
    // Its own sidearm, if its gun names one (weapon slots round).
    if let Some(s) = &gun.sidearm {
        c.sidearm = Some(vetf_net::GunChoice::new(s));
    }
    Some(c)
}

/// Add and remove bots as asked: a new bot gets a free seat (else the request is dropped), the lowest free
/// number, in team deathmatch the team with fewer players, and spawns like a joining player.
pub(crate) fn apply_bot_requests(
    mut requests: ResMut<BotRequests>,
    data: Res<Data>,
    tuning: Res<Tuning>,
    level: Option<Res<CurrentLevel>>,
    matches: Query<&MatchState>,
    players: Query<(Entity, &PlayerInfo, &PlayerMove, &Vitals), (With<ServerPlayer>, Without<BossCrew>)>,
    bots: Query<(Entity, &Bot), Without<BossCrew>>,
    mut commands: Commands,
) {
    if requests.0.is_empty() {
        return;
    }
    let (Some(m), Some(level)) = (matches.iter().next(), level) else {
        requests.0.clear();
        return;
    };
    // Who holds a seat, and on which team (bots added or removed in this batch included).
    let mut seats: Vec<(Entity, Option<Team>)> = players.iter().map(|(e, i, ..)| (e, i.team)).collect();
    // (entity, number, order added)
    let mut taken: Vec<(Entity, u32, u64)> = bots.iter().map(|(e, b)| (e, b.n, b.added)).collect();
    for request in std::mem::take(&mut requests.0) {
        match request {
            BotRequest::Add => {
                if !can_add_bot(m.max_players, seats.len()) {
                    warn!("no free seat for a bot ({} of {})", seats.len(), m.max_players);
                    continue;
                }
                let count = |t: Team| seats.iter().filter(|(_, x)| *x == Some(t)).count();
                // The campaign's lobby: a bot is one of the squad (its enemies come with the mission).
                let team = if m.mode.is_campaign() {
                    Some(Team::A)
                } else {
                    bot_team(m.has_teams(), count(Team::A), count(Team::B))
                };
                let numbers: Vec<u32> = taken.iter().map(|(_, n, _)| *n).collect();
                let n = next_bot_number(&numbers);
                let added = taken.iter().map(|(.., a)| a + 1).max().unwrap_or(0);
                let enemies: Vec<Vec3> = players
                    .iter()
                    .filter(|(_, i, _, v)| hostile(team, i.team) && !v.health.dead)
                    .map(|(_, _, mv, _)| mv.0.pos)
                    .collect();
                let id = bot_id(n);
                let spawn = spawn_for(&data, &level, m.mode, team, &enemies, spawn_roll(id, seats.len() as u64, 0));
                let name = tuning.0.callsign(n);
                info!("adding {name} on team {team:?}");
                let e = commands.spawn_empty().id();
                // Its own entity stands in for the link it does not have: claims are filed under it, and the
                // messages a player's link would get (hit confirms, its death recap) find no sender and are
                // dropped.
                let mut sp = ServerPlayer::new(e, PeerId::Entity(id));
                // Its gun (`bots.ron` `guns`, in turn), worn from its first spawn and at every respawn.
                sp.choice = bot_choice(&data, &tuning.0, n);
                commands.entity(e).insert((
                    new_player(&data, m.mode, id, PlayerInfo { name, team, bot: true }, spawn, sp),
                    Bot {
                        n,
                        added,
                        brain: BotBrain::new(spawn.yaw, 0.0, id).with_persona(tuning.0.deal_persona(id)),
                        fresh: true,
                    },
                    BotControl::default(),
                    Replicate::to_clients(NetworkTarget::All),
                    // Nobody predicts a bot: everyone sees it like another player.
                    InterpolationTarget::to_clients(NetworkTarget::All),
                    DisableReplicateHierarchy,
                ));
                seats.push((e, team));
                taken.push((e, n, added));
            }
            BotRequest::Remove => {
                let order: Vec<(Entity, u64)> = taken.iter().map(|(e, _, a)| (*e, *a)).collect();
                let Some(e) = bot_to_remove(&order) else { continue };
                info!("removing a bot");
                commands.entity(e).despawn();
                // Its seat frees up for the next request in this batch too.
                taken.retain(|(x, ..)| *x != e);
                seats.retain(|(x, _)| *x != e);
            }
        }
    }
}

/// What the host keeps between ticks for the bots' senses: who was in the air (a landing is heard), the landings still
/// ringing, and each bot's health and shield last tick (a drop is a hit it feels).
#[derive(Default)]
pub(crate) struct BotEars {
    airborne: HashMap<u64, bool>,
    landings: Vec<(f32, Noise)>,
    felt: HashMap<u64, (f32, f32)>,
}

/// What bots said this tick, and where: [`send_callouts`] passes each line to the players in earshot.
#[derive(Resource, Default)]
pub struct BotSaid(pub Vec<(Vec3, BotCallout)>);

/// The bots' shared knowledge of the place: the map's walk grid (built on a worker thread when the level or its loot
/// containers change; until it is there bots walk straight lines, probed) and the squads.
pub(crate) struct BotField {
    /// The level the grid is for (its address) and how many container brushes stood in it.
    level: usize,
    props: usize,
    grid: Option<Arc<WalkGrid>>,
    building: Option<(usize, Arc<Mutex<Option<WalkGrid>>>)>,
    squads: Squads,
    /// Seconds until the containers are counted again.
    check_s: f32,
}

impl Default for BotField {
    fn default() -> Self {
        Self { level: 0, props: 0, grid: None, building: None, squads: Squads::new(0x0b07), check_s: 0.0 }
    }
}

impl BotField {
    /// Keep the walk grid in step with the level: take a finished build, start one when the level changed or its
    /// containers did (the old grid serves meanwhile).
    fn keep(&mut self, level: &Arc<vetf_sim::level::Level>, t: &BotTuning, seeds: &[Vec3], dt: f32) {
        let key = Arc::as_ptr(level) as usize;
        if self.level != key {
            *self = Self { level: key, props: usize::MAX, ..Default::default() };
        }
        let done = self
            .building
            .as_ref()
            .and_then(|(props, slot)| slot.try_lock().ok().and_then(|mut d| d.take()).map(|grid| (*props, grid)));
        if let Some((props, grid)) = done {
            info!("bots: walk grid ready, {} cells", grid.len());
            self.grid = Some(Arc::new(grid));
            self.props = props;
            self.building = None;
        }
        self.check_s -= dt;
        if self.building.is_some() || self.check_s > 0.0 {
            return;
        }
        self.check_s = 2.0;
        let props = level.world.props();
        if self.grid.is_some() && props.len() == self.props {
            return;
        }
        let slot = Arc::new(Mutex::new(None));
        self.building = Some((props.len(), slot.clone()));
        let (level, spec) = (level.clone(), t.nav);
        let mut seeds: Vec<Vec3> = seeds.to_vec();
        let built = std::thread::Builder::new().name("bot walk grid".into()).spawn(move || {
            // The level without its doors and machinery (bots open doors; the crane moves), with the containers.
            let mut world = vetf_sim::movement::collision::CollisionWorld::default();
            world.brushes = level.world.brushes.clone();
            world.brushes.extend(props);
            world.terrain = level.world.terrain.clone();
            world.build_index();
            seeds.extend(level.spawns.iter().map(|s| s.pos));
            let grid = WalkGrid::build(&world, &seeds, &spec, level.kill_y);
            if let Ok(mut out) = slot.lock() {
                *out = Some(grid);
            }
        });
        if built.is_err() {
            self.building = None;
        }
    }
}

/// Each line a bot spoke goes to the players within `bots.ron` `squads.shout_m` of it (never to bots).
fn send_callouts(
    mut said: ResMut<BotSaid>,
    tuning: Res<Tuning>,
    players: Query<(&PlayerMove, &ServerPlayer), Without<Bot>>,
    mut senders: Query<&mut MessageSender<BotCallout>>,
) {
    let reach = tuning.0.squads.shout_m;
    for (at, line) in said.0.drain(..) {
        for (mv, sp) in &players {
            if mv.0.pos.distance(at) <= reach
                && let Ok(mut s) = senders.get_mut(sp.link)
            {
                s.send::<FxChannel>(line);
            }
        }
    }
}

/// How long a one-tick sound (a shot, a landing) and a muzzle flash stay there for the senses, which look and listen
/// a few times a second (`bots.ron` `sight.idle_hz`), not every tick.
fn event_hold_s(t: &BotTuning) -> f32 {
    1.0 / t.sight.idle_hz.max(0.1)
}

/// Each tick before the players move: every bot's input from its brain (`vetf_sim::bot`, `vetf_sim::ai`). The host
/// gathers what the senses get: every living player's body (head, chest, hips, gait, a muzzle that just fired), the
/// sounds (footsteps by `movement.ron` `noise_radius_m`, gunshots by `weapons.ron` `noise_m`, landings), and the hits a
/// bot takes. A living bot looks, listens, remembers, aims like a person and moves like one in a fight (only while shots hurt:
/// not in the lobby or once the match is over); a dead one presses RESPAWN (the host still waits for the timer). Bots
/// are always READY. Their skill is the match's BOT SKILL.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub(crate) fn drive_bots(
    data: Res<Data>,
    tuning: Res<Tuning>,
    level: Option<Res<CurrentLevel>>,
    matches: Query<&MatchState>,
    mut bots: Query<(
        &PlayerId,
        &PlayerInfo,
        &PlayerMove,
        &PlayerLook,
        &PlayerWeapon,
        &PlayerLoadout,
        &Vitals,
        &mut Bot,
        &mut BotControl,
        &mut ServerPlayer,
        &mut PlayerNet,
        Option<&PlayerItems>,
        Option<&BotGoal>,
        Option<&BossCrew>,
    )>,
    others: Query<(
        Entity,
        &PlayerId,
        &PlayerInfo,
        &PlayerMove,
        &PlayerLook,
        &Vitals,
        Option<&PlayerLoadout>,
        Option<&PlayerWeapon>,
    )>,
    throws: Option<Res<crate::throwables::HostThrows>>,
    fronts: Query<&FrontlineState>,
    mut ears: Local<BotEars>,
    mut field: Local<BotField>,
    mut said: Option<ResMut<BotSaid>>,
    scans: Option<Res<crate::world_loot::scanner::HostScans>>,
) {
    let Some(level) = level else { return };
    let t = &tuning.0;
    let m = matches.iter().next();
    let armed = m.is_none_or(|m| takes_damage(m.phase));
    let skill = m.map_or(t.default_skill, |m| m.settings.bot_skill);
    // FRONTLINE: out of a fight they make for the live post (its middle half).
    let post = m
        .filter(|m| m.mode.is_frontline() && m.phase == MatchPhase::Live)
        .and_then(|m| crate::frontline::chain(&m.map))
        .zip(fronts.iter().next())
        .map(|(map, s)| {
            let p = &map.posts[s.0.live()];
            (p.centre(), p.radius * 0.5)
        });
    let dt = data.tick_dt();
    let hold = event_hold_s(t);
    let speed = &data.movement.speed;
    // Every living player: their body, and the sounds they make this tick.
    let mut bodies: Vec<(Option<Team>, Body)> = Vec::new();
    let mut noises: Vec<Noise> = Vec::new();
    let mut eyes_of: HashMap<Entity, (u64, Vec3)> = HashMap::new();
    ears.landings.retain_mut(|(left, _)| {
        *left -= dt;
        *left > 0.0
    });
    for (e, id, info, mv, look, v, lo, w) in &others {
        let air = matches!(mv.0.mode, MoveMode::Air);
        let was_air = ears.airborne.insert(id.0, air && !v.health.dead).unwrap_or(false);
        if v.health.dead {
            continue;
        }
        eyes_of.insert(e, (id.0, mv.0.eye_pos()));
        // Their frame's body: a smaller frame's head sits lower.
        let body = lo.map_or(0, |l| l.0.body(&data));
        let pose = Pose::new(mv.0.pos, look.yaw, mv.0.stance).with_body(body);
        let mut b = Body::of_pose(&data, id.0, &pose, mv.0.vel, Gait::of(&mv.0, speed.jog));
        let heavy = lo.is_some_and(|l| l.0.weight == WeightClass::Heavy);
        let steps = move_noise(&data.movement.noise_radius_m, &mv.0, speed.walk, speed.jog, heavy);
        if steps > 0.0 {
            noises.push(Noise { from: id.0, at: mv.0.pos, radius_m: steps });
        }
        if was_air && !air {
            let r =
                data.movement.noise_radius_m.land * if heavy { data.movement.noise_radius_m.heavy_mult } else { 1.0 };
            ears.landings.push((hold, Noise { from: id.0, at: mv.0.pos, radius_m: r }));
        }
        // A shot in the last moment: the muzzle shows and the bang carries (`weapons.ron` `noise_m`).
        if let (Some(w), Some(lo)) = (w, lo)
            && w.0.since_shot != u16::MAX
            && w.0.since_shot as f32 * dt <= hold
        {
            b.firing = true;
            let spec = lo.0.held(&w.0).spec(&data);
            let r = spec.noise_m.unwrap_or(t.hearing.gun_default_m);
            noises.push(Noise { from: id.0, at: mv.0.eye_pos(), radius_m: r });
        }
        bodies.push((info.team, b));
    }
    noises.extend(ears.landings.iter().map(|(_, n)| *n));
    // A loot scan carries (`loot_scanner.ron` `heard_m`).
    if let Some(s) = &scans {
        noises.extend(s.noises.iter().map(|n| Noise { from: n.from, at: n.at, radius_m: n.radius_m }));
    }
    let half =
        Vec3::new(data.movement.capsule.radius, data.movement.capsule.height_stand * 0.5, data.movement.capsule.radius);
    // The walk grid and the squads (not in the battle royale, whose bots the mode walks and whose map is its own).
    let roam = !m.is_some_and(|m| m.mode.is_royale());
    let alive: Vec<Member> = bots
        .iter()
        .filter(|b| !b.6.health.dead)
        .map(|b| Member { id: b.0.0, team: b.1.team, pos: b.2.0.pos })
        .collect();
    if roam && !alive.is_empty() {
        let seeds: Vec<Vec3> = alive.iter().map(|a| a.pos).collect();
        field.keep(&level.0, t, &seeds, dt);
    }
    let field = &mut *field;
    let nav = field.grid.as_deref().filter(|_| roam);
    field.squads.sync(&t.squads, &alive);
    field.squads.tick(&t.squads, nav, dt);
    // Who looks weak (a broken shield, or under half their health): worth a push.
    let weak: Vec<u64> = others
        .iter()
        .filter(|o| !o.5.health.dead)
        .filter(|o| {
            let (hp, max) = (
                o.5.health.hp.iter().map(|(_, h)| *h).sum::<f32>(),
                o.5.health.max.iter().map(|(_, h)| *h).sum::<f32>(),
            );
            !o.5.shield.is_up() || hp < max * 0.5
        })
        .map(|o| o.1.0)
        .collect();
    let throw_lob = Lob::of_throw(&data.throwables);
    for (id, info, mv, look, weapon, loadout, v, mut bot, mut ctl, mut sp, mut net, items, own_goal, crew) in &mut bots
    {
        // A boss's crew fights as well as `bosses.ron` says.
        let skill = crew.map_or(skill, |c| c.skill);
        if !net.ready {
            net.ready = true;
        }
        let felt = (v.health.hp.iter().map(|(_, h)| *h).sum::<f32>(), v.shield.total());
        let before = ears.felt.insert(id.0, felt);
        if v.health.dead {
            sp.respawn_asked = true;
            bot.fresh = true;
            *ctl = BotControl::default();
            continue;
        }
        if bot.fresh {
            bot.fresh = false;
            let persona = bot.brain.tactics.persona;
            bot.brain = BotBrain::new(look.yaw, look.pitch, id.0).with_persona(persona);
            ctl.last_shot = None;
        }
        if let Some(shot) = ctl.last_shot.take() {
            bot.brain.on_shot(t, skill, &shot);
        }
        // A hit it felt since last tick: on its health (a flinch) or its shield (a smaller one), from its attacker.
        let hit = before.filter(|(hp, sh)| felt.0 < hp - 0.01 || felt.1 < sh - 0.01).map(|(hp, _)| Hit {
            from: sp.last_attacker.and_then(|a| eyes_of.get(&a).copied()).filter(|(from, _)| *from != id.0),
            health: felt.0 < hp - 0.01,
        });
        let eye = mv.0.eye_pos();
        // It engages no further than its gun's range (`bots.ron` `guns`: the Bison only close in).
        let gun = loadout.0.held(&weapon.0);
        let spec = gun.spec(&data);
        // A sidearm in hand engages at its own range (weapon slots round).
        let engage =
            if spec.is_sidearm() { t.sidearm_range_m.min(t.range_m) } else { t.engage_m(&spec.id).min(t.range_m) };
        let enemies: Vec<Body> =
            bodies.iter().filter(|(team, b)| b.id != id.0 && hostile(info.team, *team)).map(|(_, b)| *b).collect();
        let heard: Vec<Noise> = noises
            .iter()
            .filter(|n| n.from != id.0 && bodies.iter().any(|(team, b)| b.id == n.from && hostile(info.team, *team)))
            .copied()
            .collect();
        // Smoke hides bodies from bots as walls do; an EMP stun scrambles their senses (they see and hear nobody).
        let mut sight = |a: Vec3, b: Vec3| {
            level.world.line_of_sight(a, b)
                && !throws.as_ref().is_some_and(|w| w.sight_blocked(&data.throwables, dt, a, b))
        };
        // Its last target, it keeps shooting through cover its bullets go through (bullet penetration), briefly.
        let round = data.round(spec, gun.ammo(weapon.0.loaded));
        let pierce = |a: Vec3, b: Vec3| {
            let len = a.distance(b);
            len > 0.0 && data.penetration.trace(&level.world, a, (b - a) / len, len, round).alive_at(len)
        };
        let sees = BotSees {
            eye,
            moving: mv.0.horizontal_speed() > 0.5,
            enemies: &enemies,
            noises: &heard,
            hit,
            blind: !armed || v.wounds.jammed(),
            engage_m: engage,
            capacity: gun.mag_capacity,
        };
        // With a grenade launcher (LAUNCHERS) it lobs: the arc onto the target's feet.
        let lob = (spec.ballistics == vetf_sim::data::Ballistics::Grenade).then(|| Lob::of(&data.throwables.grenade));
        let sidearm = loadout.0.sidearm.is_some();
        // Its body and the place, for its tactics: what it carries, a grenade about to go off near it, its squad.
        let (kit, health, shield) = match items {
            Some(it) => kit_of(&data, &loadout.0, &it.0, &v.health, &v.shield),
            None => (Default::default(), 1.0, 1.0),
        };
        let danger = throws.as_ref().and_then(|w| {
            w.world
                .projectiles
                .iter()
                .filter(|p| {
                    !matches!(p.kind, vetf_sim::throwable::ThrowKind::Smoke | vetf_sim::throwable::ThrowKind::Knife)
                })
                .filter(|p| p.resting || p.vel.length() < 4.0)
                .map(|p| p.pos)
                .find(|p| {
                    p.distance(mv.0.pos) <= t.tactics.dodge_m && level.world.line_of_sight(eye, *p + Vec3::Y * 0.2)
                })
        });
        let view = field.squads.view(&t.squads, id.0);
        let body = BotBody {
            feet: mv.0.pos,
            half,
            world: &level.world,
            nav,
            roam,
            health,
            shield,
            kit,
            using_item: items.is_some_and(|it| it.0.using.is_some()),
            danger,
            weak: &weak,
            squad: view.as_ref(),
            // FRONTLINE: the live post is where to be; a campaign enemy's post or objective (`BotGoal`).
            goal: own_goal.and_then(|g| g.0).or(post),
            throw_lob: Some(throw_lob),
            door_near: level.doors.iter().any(|d| d.pivot.distance(mv.0.pos) < 2.5),
        };
        let mut world = BotWorld { sight: &mut sight, pierce: &pierce };
        // The whole brain: senses and gun hand, then its tactics, which own the legs (patrol, cover, peek, push, fall
        // back, search: `vetf_sim::ai::plan`). In the battle royale the mode walks it out of a fight.
        let out = bot.brain.drive(t, skill, &sees, &mut world, &weapon.0, lob, sidearm, &body, dt);
        ctl.frame = out.frame;
        if let Some(line) = field.squads.report(&t.squads, &t.callouts, id.0, &out.report)
            && let Some(said) = said.as_mut()
        {
            said.0.push((mv.0.pos, BotCallout::of(line)));
        }
        // In gas it walks out (the nearest way out of the cloud), still turning and shooting as it goes.
        let mid = mv.0.pos + Vec3::Y * crate::throwables::GAS_BODY_Y_M;
        if let Some(out) = throws.as_ref().and_then(|w| gas_way_out(&w.world, &data.throwables, dt, mid)) {
            ctl.frame.movement = view_move(ctl.frame.yaw, out);
        }
    }
    // Players who left: nothing kept for them.
    if ears.airborne.len() > 4 * (bodies.len() + 8) {
        let live: Vec<u64> = others.iter().map(|o| o.1.0).collect();
        ears.airborne.retain(|k, _| live.contains(k));
        ears.felt.retain(|k, _| live.contains(k));
    }
}

/// The way out of the gas for a body whose middle is at `p`, if it is in gas (across, unit).
pub fn gas_way_out(
    world: &vetf_sim::throwable::ThrowWorld,
    data: &vetf_sim::throwable::ThrowablesFile,
    dt: f32,
    p: Vec3,
) -> Option<Vec3> {
    world.gas_at(data, dt, p).and_then(|g| g.way_out(&data.gas, dt, p))
}

/// The movement input (x strafe right, y forward) that walks along `dir` (across) for a view turned to `yaw`.
pub fn view_move(yaw: f32, dir: Vec3) -> Vec2 {
    let (forward, right) = vetf_sim::input::yaw_basis(yaw);
    Vec2::new(dir.dot(right), dir.dot(forward)).clamp_length_max(1.0)
}

#[cfg(test)]
mod tests {
    /// Every body in `bots.ron` is a frame with the baseline's health and speed and no abilities (a bot's body is only
    /// its look and its hitboxes), and a bot wears it over any loadout; a boss's crew keeps its own.
    #[test]
    fn bots_wear_their_bodies_in_turn() {
        use bevy::ecs::system::RunSystemOnce;
        let d = vetf_sim::GameData::embedded();
        let t = BotTuning::embedded();
        let base = d.frame(vetf_sim::frame::STANDARD);
        assert!(!t.bodies.is_empty());
        for b in &t.bodies {
            let f = d.frames.get(b).unwrap_or_else(|| panic!("bots.ron: no frame {b}"));
            assert_eq!((f.hp_mult, f.move_speed_mult), (base.hp_mult, base.move_speed_mult), "{b}: the baseline's");
            assert!(f.passive.is_none() && f.ultimate.is_none() && !f.melee_only(), "{b}: no abilities, holds a gun");
        }
        let mut world = World::new();
        world.insert_resource(Tuning(t.clone()));
        world.insert_resource(Data(std::sync::Arc::new(d.clone())));
        let l = crate::server::loadout_from_choice(&d, &crate::server::default_choice(&d), MatchMode::Tdm).unwrap();
        let bot = |n: u32| Bot { n, added: 0, brain: BotBrain::new(0.0, 0.0, bot_id(n)), fresh: true };
        let es: Vec<Entity> = (1..=4).map(|n| world.spawn((bot(n), PlayerLoadout(l.clone()))).id()).collect();
        let person = world.spawn(PlayerLoadout(l.clone())).id();
        world.run_system_once(wear_bodies).unwrap();
        for (i, e) in es.iter().enumerate() {
            let got = &world.get::<PlayerLoadout>(*e).unwrap().0;
            assert_eq!(got.frame, t.bodies[i % t.bodies.len()]);
            assert_eq!(got.weapon.weapon, l.weapon.weapon, "the gun is untouched");
        }
        assert_eq!(world.get::<PlayerLoadout>(person).unwrap().0.frame, l.frame, "players keep theirs");
    }

    use super::*;

    /// The lobby's seat rules for bots: a free seat, the lowest free number, the smaller team, the last one
    /// out first.
    #[test]
    fn bots_take_free_seats_on_the_smaller_team() {
        assert!(can_add_bot(10, 1));
        assert!(can_add_bot(10, 9));
        assert!(!can_add_bot(10, 10), "the lobby is full");
        assert!(!can_add_bot(6, 8), "a lobby that shrank");
        assert_eq!(next_bot_number(&[]), 1);
        assert_eq!(next_bot_number(&[1, 2, 4]), 3, "a removed bot's number is reused");
        assert_eq!(bot_team(true, 1, 0), Some(Team::B), "the host alone on A: the bot faces them");
        assert_eq!(bot_team(true, 1, 1), Some(Team::A));
        assert_eq!(bot_team(true, 2, 3), Some(Team::A));
        assert_eq!(bot_team(false, 1, 0), None, "free-for-all");
        let mut w = World::new();
        let [a, b, c] = [(); 3].map(|_| w.spawn_empty().id());
        assert_eq!(bot_to_remove(&[(a, 1), (b, 3), (c, 2)]), Some(b), "the last added");
        assert_eq!(bot_to_remove(&[]), None);
        assert_ne!(bot_id(1), 0, "never the host");
        assert_ne!(bot_id(1), bot_id(2));
    }

    fn human(team: Option<Team>) -> Seat {
        Seat { team, bot: None }
    }

    fn bot(team: Option<Team>, added: u64) -> Seat {
        Seat { team, bot: Some(added) }
    }

    /// A free seat is the joiner's, and no bot leaves for it.
    #[test]
    fn a_free_seat_needs_no_bot_to_leave() {
        let (a, b) = (Some(Team::A), Some(Team::B));
        let seats = [human(a), bot(b, 0), bot(a, 1)];
        assert_eq!(seat_joiner(4, true, &seats), Some(JoinSeat { team: b, evict: None }), "the smaller team");
        assert_eq!(seat_joiner(4, false, &[human(None), bot(None, 0)]), Some(JoinSeat { team: None, evict: None }));
    }

    /// Free-for-all, every seat taken: the most recently added bot leaves (not the highest number: numbers are
    /// reused); with only players in the seats the joiner is turned away.
    #[test]
    fn a_full_ffa_lobby_drops_its_latest_bot() {
        // BOT 1 (added 0), BOT 3 (added 2), BOT 2 re-added after a removal (added 5)
        let seats = [human(None), bot(None, 0), bot(None, 2), bot(None, 5)];
        assert_eq!(seat_joiner(4, false, &seats), Some(JoinSeat { team: None, evict: Some(3) }));
        assert_eq!(seat_joiner(2, false, &[human(None), human(None)]), None, "players only: full");
        assert_eq!(seat_joiner(2, false, &[human(None), bot(None, 0)]), Some(JoinSeat { team: None, evict: Some(1) }));
        // a lobby that shrank below its players still lets one bot go per joiner
        let over = [human(None), human(None), bot(None, 0), bot(None, 1)];
        assert_eq!(seat_joiner(3, false, &over).and_then(|j| j.evict), Some(3));
    }

    /// Team deathmatch, every seat taken: a bot from the team the joiner goes to (the smaller one, A on a tie),
    /// else from the team with more bots, and the joiner takes the seat it left, so the teams stay even.
    #[test]
    fn a_full_tdm_lobby_drops_a_bot_from_the_joiners_team() {
        let (a, b) = (Some(Team::A), Some(Team::B));
        // 2 v 2, a bot on each side: the joiner goes to A (tie), so A's bot leaves
        let seats = [human(a), bot(b, 0), bot(a, 1), human(b)];
        assert_eq!(seat_joiner(4, true, &seats), Some(JoinSeat { team: a, evict: Some(2) }));
        // two bots on A: the latest of them
        let seats = [human(a), bot(a, 0), bot(a, 3), human(b), human(b), bot(b, 4)];
        assert_eq!(seat_joiner(6, true, &seats), Some(JoinSeat { team: a, evict: Some(2) }));
        // 3 v 3, A has only players: the joiner would go to A, so B (the team with bots) gives its latest and
        // the joiner takes B's seat
        let seats = [human(a), human(a), human(b), bot(b, 0), bot(b, 1), human(a)];
        assert_eq!(seat_joiner(6, true, &seats), Some(JoinSeat { team: b, evict: Some(4) }));
        // uneven teams (a host swap): the smaller team B; its bot leaves
        let seats = [human(a), human(a), bot(a, 0), human(b), bot(b, 1), human(a)];
        assert_eq!(seat_joiner(6, true, &seats), Some(JoinSeat { team: b, evict: Some(4) }));
        // players only: full
        assert_eq!(seat_joiner(4, true, &[human(a), human(b), human(a), human(b)]), None);
        // a bot not yet on a team (before the teams sync) still gives way
        assert_eq!(
            seat_joiner(2, true, &[human(a), bot(None, 0)]),
            Some(JoinSeat { team: b, evict: Some(1) }),
            "the joiner faces the host"
        );
    }

    /// A switch to a mode with fewer seats (team deathmatch 10 to free-for-all 8) or a lower MAX PLAYERS: bots
    /// leave, the most recently added first, until everyone fits; only players alone over the limit refuse it.
    #[test]
    fn a_smaller_lobby_sheds_its_latest_bots() {
        let (a, b) = (Some(Team::A), Some(Team::B));
        // TDM 10 -> FFA 8: host + 1 friend + 8 bots (added 0..8): the two latest go
        let mut seats = vec![human(a), human(b)];
        seats.extend((0..8).map(|i| bot(if i % 2 == 0 { b } else { a }, i)));
        let mut gone = bots_to_trim(8, false, &seats).unwrap();
        gone.sort_unstable();
        assert_eq!(gone, vec![8, 9], "added 6 and 7: the latest");
        // Fits already: nobody leaves.
        assert_eq!(bots_to_trim(10, true, &seats), Some(vec![]));
        // 9 players and no bots cannot fit 8 seats: refused; 8 players and a bot: the bot goes.
        let full: Vec<Seat> = (0..9).map(|_| human(None)).collect();
        assert_eq!(bots_to_trim(8, false, &full), None);
        let mut eight: Vec<Seat> = (0..8).map(|_| human(None)).collect();
        eight.push(bot(None, 0));
        assert_eq!(bots_to_trim(8, false, &eight), Some(vec![8]));
        // Team deathmatch down to 2 v 2: A holds 2 players and a bot, B a player and two bots. A's bot (over A's
        // half) leaves rather than B's older bot.
        let seats = [human(a), human(a), bot(a, 0), human(b), bot(b, 1), bot(b, 2)];
        // B's bot added 2 goes first (both teams are over 2), then A's: B's bot added 1 stays.
        assert_eq!(bots_to_trim(4, true, &seats), Some(vec![5, 2]));
        // Recency, not the bot's number: a re-added bot (added 9) leaves before older ones.
        let seats = [human(None), bot(None, 9), bot(None, 3)];
        assert_eq!(bots_to_trim(2, false, &seats), Some(vec![1]));
    }
}
