//! The host's side of the range modes: it is authoritative over every station, its targets, the hits and the scores.
//!
//! - [`run_stations`]: one replicated [`RangeStation`] per station of the match's map (rebuilt when the map changes),
//!   the menus' [`StationRequest`]s (START with a setup the host checks, STOP, RESET, the yard's armor), the owner's
//!   shots counted while their run runs, each run's step (countdown, spawns, escapes, the end, the best score), and one
//!   replicated [`DrillTarget`] per target up.
//! - [`resolve_target_claims`]: a shot claim at a target (its id is the victim) is taken out of the host's claims
//!   before the players' are resolved, checked with the same rewind rules as a player's (the target posed from its
//!   motion at the shooter's view tick, the level re-traced with the shot's round), then the drill's kill rule
//!   applies; the shooter gets the usual hit confirm (its marker and sound). Only the run's owner can hit its
//!   targets; the grenade yard's dummies are everyone's.
//! - [`give_drill_guns`]: a drill with a gun (the AR mode's Mako, the sniper mode's Warden) puts it on its player at
//!   START, at once, as the range's loadout is applied (DESIGN_DELTAS 80).
//! - [`yard_throwables`]: in the grenade yard throwables refill at once; the dummies take every throwable's damage
//!   (blast, fire, gas, a knife, the EMP's stun) through the same rules as a player, and show whether they stand in
//!   smoke, gas or fire.

use super::RangeData;
use crate::AppState;
use crate::config::{CurrentLevel, Data};
use crate::server::{
    PendingClaims, ServerPlayer, bypass_roll, default_choice, equip, is_hosting, loadout_within, takes_damage,
};
use crate::shared::SimSystems;
use crate::throwables::HostThrows;
use bevy::prelude::*;
use lightyear::prelude::server::*;
use lightyear::prelude::*;
use std::collections::HashMap;
use vetf_net::*;
use vetf_sim::Zone;
use vetf_sim::combat::PelletLanded;
use vetf_sim::data::AmmoChoice;
use vetf_sim::drill::run::{Bests, Live, StationAction, StepCtx, YardCore};
use vetf_sim::drill::target::{HitMark, Source, TargetAt};
use vetf_sim::drill::{self, Phase, RunCore, RunEvent, Setup, StationDef, StationGeo, StationKind, StationState};
use vetf_sim::drill::{Readout, TargetState};
use vetf_sim::grenade::Body;
use vetf_sim::hitbox::{Verdict, validate_claim, validate_pellets};
use vetf_sim::level::Level;
use vetf_sim::movement::Stance;
use vetf_sim::throwable::{ThrowKit, pulse_due};
use vetf_sim::weapon::shot_seed;

pub(super) fn plugin(app: &mut App) {
    app.init_resource::<HostRange>()
        .add_message::<DrillGun>()
        .add_systems(Update, receive_requests.run_if(is_hosting))
        .add_systems(
            FixedUpdate,
            (run_stations, resolve_target_claims, give_drill_guns)
                .chain()
                .in_set(SimSystems::Resolve)
                .before(crate::server::resolve_claims)
                .run_if(is_hosting),
        )
        .add_systems(
            FixedUpdate,
            yard_throwables
                .in_set(SimSystems::Resolve)
                .after(crate::throwables::host_step)
                .before(crate::interact::host_interact)
                .run_if(is_hosting),
        )
        .add_systems(OnExit(AppState::InGame), |mut h: ResMut<HostRange>| *h = HostRange::default());
}

/// The host's stations, their runs and the session's best scores.
#[derive(Resource, Default)]
pub struct HostRange {
    /// The map the stations are of.
    map: Option<String>,
    stations: Vec<HostStation>,
    bests: Bests,
    /// Menu requests in arrival order (the link they came on), for the next tick.
    requests: Vec<(Entity, StationRequest)>,
    /// The grenade yard's dummies' fire and gas clocks and their stun left, by dummy id.
    clocks: HashMap<u64, DummyClocks>,
}

#[derive(Debug, Default, Clone, Copy)]
struct DummyClocks {
    burn: f32,
    gas: f32,
    stun_s: f32,
}

/// One station on the host.
struct HostStation {
    entity: Entity,
    def: StationDef,
    geo: StationGeo,
    state: StationState,
    core: RunCore,
    /// The grenade yard's dummies.
    yard: Option<YardCore>,
    /// Each target's replicated entity.
    targets: HashMap<u64, Entity>,
    /// The owner's shots fired up to this tick are counted.
    seen_tick: u32,
}

impl HostStation {
    fn live(&self) -> &[Live] {
        match &self.yard {
            Some(y) => &y.dummies,
            None => &self.core.live,
        }
    }

    fn find(&self, id: u64) -> Option<&Live> {
        self.live().iter().find(|l| l.target.id == id)
    }
}

/// A drill's gun for a player, put on at START ([`give_drill_guns`]).
#[derive(Message, Debug, Clone, PartialEq)]
pub struct DrillGun {
    pub player: Entity,
    pub weapon: String,
}

/// Spawn, update and despawn the targets' replicated entities for a run's events.
fn apply_events(hs: &mut HostStation, events: Vec<RunEvent>, commands: &mut Commands) {
    for e in events {
        match e {
            RunEvent::Spawned(id) => {
                let Some(t) = hs.find(id).map(|l| l.target.clone()) else { continue };
                let entity = commands
                    .spawn((
                        Name::new(format!("Range target {id:x}")),
                        DrillTarget(t),
                        Replicate::to_clients(NetworkTarget::All),
                        DespawnOnExit(AppState::InGame),
                    ))
                    .id();
                hs.targets.insert(id, entity);
            }
            RunEvent::Changed(id) => {
                if let (Some(t), Some(e)) = (hs.find(id).map(|l| l.target.clone()), hs.targets.get(&id)) {
                    commands.entity(*e).insert(DrillTarget(t));
                }
            }
            RunEvent::Removed(id) => {
                if let Some(e) = hs.targets.remove(&id) {
                    commands.entity(e).try_despawn();
                }
            }
        }
    }
}

/// The floor's height under a point (a trace down from it), else 30 m under it (the guess's height over the stand).
fn floor_at(level: &Level, p: Vec3) -> f32 {
    level.world.raycast(p, Vec3::NEG_Y, 200.0).map_or(p.y - 30.0, |(d, _)| p.y - d)
}

/// Write a station's state to its entity when it changed.
fn sync_station(hs: &HostStation, stations: &mut Query<&mut RangeStation>) {
    if let Ok(mut c) = stations.get_mut(hs.entity)
        && c.0 != hs.state
    {
        c.0 = hs.state.clone();
    }
}

/// The hit marker's kind for what a hit did.
pub fn hit_kind(mark: &HitMark) -> HitKind {
    if mark.down {
        HitKind::Kill
    } else if mark.shield > 0.0 && mark.hp <= 0.0 {
        HitKind::Shield
    } else {
        HitKind::Health
    }
}

/// Every station's menu requests, for the next tick.
fn receive_requests(
    mut links: Query<(Entity, &mut MessageReceiver<StationRequest>), With<ClientOf>>,
    mut host: ResMut<HostRange>,
) {
    for (link, mut rx) in &mut links {
        for r in rx.receive() {
            host.requests.push((link, r));
        }
    }
}

/// A run's seed: the station and the host's clock, so runs differ between sessions.
fn run_seed(index: usize) -> u64 {
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_nanos() as u64);
    now ^ (index as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15)
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub(crate) fn run_stations(
    data: Res<Data>,
    rdata: Res<RangeData>,
    level: Option<Res<CurrentLevel>>,
    timeline: Res<LocalTimeline>,
    matches: Query<&MatchState>,
    mut host: ResMut<HostRange>,
    mut throws: ResMut<HostThrows>,
    players: Query<(Entity, &PlayerId, &PlayerInfo, &PlayerMove, &ServerPlayer)>,
    mut stations_q: Query<&mut RangeStation>,
    mut guns: MessageWriter<DrillGun>,
    mut commands: Commands,
) {
    let Some(level) = level else { return };
    let modes = &*rdata.modes;
    let map = matches.iter().next().map(|m| m.map.to_ascii_lowercase());
    let (tick, hz, dt) = (timeline.tick().0, super::tick_hz(&data), data.tick_dt());
    let floor = |p: Vec3| floor_at(&level, p);
    let HostRange { map: host_map, stations, bests, requests, clocks } = &mut *host;

    // A new map: its stations (and the yard's dummies), the old ones gone.
    if *host_map != map {
        for hs in stations.drain(..) {
            for e in hs.targets.values() {
                commands.entity(*e).try_despawn();
            }
            commands.entity(hs.entity).try_despawn();
        }
        clocks.clear();
        *host_map = map.clone();
        let defs = map.as_deref().map_or(&[][..], |m| rdata.stations.for_map(m));
        for (i, def) in defs.iter().enumerate() {
            let geo = def.geo();
            let mut state = StationState::new(i as u16, &def.id);
            state.setup = Setup::default_for(modes, def, &geo);
            let yard = (def.kind == StationKind::GrenadeYard).then(YardCore::default);
            if yard.is_some() {
                state.yard_armor = modes.yard.armor;
            }
            let entity = commands
                .spawn((
                    Name::new(format!("Range station {}", def.id)),
                    RangeStation(state.clone()),
                    Replicate::to_clients(NetworkTarget::All),
                    DespawnOnExit(AppState::InGame),
                ))
                .id();
            let mut hs = HostStation {
                entity,
                def: def.clone(),
                geo,
                state,
                core: RunCore::new(run_seed(i)),
                yard,
                targets: HashMap::new(),
                seen_tick: tick,
            };
            if let Some(y) = hs.yard.as_mut() {
                let ctx =
                    StepCtx { data: &data, modes, geo: &hs.geo, tick, tick_hz: hz, dt, owner_at: None, floor: &floor };
                let ev = y.setup(&hs.state, &ctx, hs.state.yard_armor);
                apply_events(&mut hs, ev, &mut commands);
            }
            stations.push(hs);
        }
        if !stations.is_empty() {
            info!("range: {} stations on {}", stations.len(), map.as_deref().unwrap_or("?"));
        }
    }

    // The menus' requests, in the order they came.
    for (link, req) in std::mem::take(requests) {
        let Some((player, pid, info, _, sp)) = players.iter().find(|p| p.4.link == link) else { continue };
        let (pid, name, is_host) = (pid.0, info.name.as_str(), sp.peer.is_local());
        let ix = req.station as usize;
        let Some(hs) = stations.get(ix) else { continue };
        let at = hs.def.id.clone();
        match req.action {
            StationAction::Start(setup) => {
                if hs.yard.is_some() || !hs.state.may_start(pid) {
                    info!("range: {name} cannot start {at} (it is {}'s)", hs.state.owner_name);
                    continue;
                }
                let resolved = match setup.resolve(modes, &hs.def, &hs.geo) {
                    Ok(r) => r,
                    Err(e) => {
                        warn!("range: {name}'s setup for {at} refused ({e:?}): {setup:?}");
                        continue;
                    }
                };
                // One run per player: starting here ends their run elsewhere.
                for (j, other) in stations.iter_mut().enumerate() {
                    if j != ix && other.state.owner == Some(pid) && other.state.phase.live() {
                        let ev = other.core.stop(&mut other.state);
                        apply_events(other, ev, &mut commands);
                    }
                }
                let gun = resolved.drill.gun.clone().filter(|_| setup.use_gun);
                let best = bests.get(pid, &setup);
                let words = format!("{} ({})", resolved.drill.name, setup.best_key());
                let hs = &mut stations[ix];
                let ev = hs.core.start(&mut hs.state, setup, resolved, (pid, name), modes.run.countdown_s);
                hs.state.best = best;
                hs.seen_tick = tick;
                apply_events(hs, ev, &mut commands);
                if let Some(weapon) = gun {
                    guns.write(DrillGun { player, weapon });
                }
                info!("range: {name} started {words} on {at}");
            }
            StationAction::Configure(setup) => {
                // A console option stepped: one run at a time, so not while one counts down or runs.
                let hs = &mut stations[ix];
                if hs.yard.is_some() || !hs.state.may_configure() {
                    info!("range: {name} cannot change {at} while {}'s run is on", hs.state.owner_name);
                    continue;
                }
                if let Err(e) = setup.resolve(modes, &hs.def, &hs.geo) {
                    warn!("range: {name}'s setup for {at} refused ({e:?}): {setup:?}");
                    continue;
                }
                let best = bests.get(pid, &setup);
                let ev = hs.core.configure(&mut hs.state, setup);
                hs.state.best = best;
                apply_events(hs, ev, &mut commands);
            }
            StationAction::Stop | StationAction::Reset => {
                let hs = &mut stations[ix];
                if !hs.state.may_stop(pid, is_host) {
                    info!("range: {name} cannot stop {at} (it is {}'s)", hs.state.owner_name);
                    continue;
                }
                let ev = if req.action == StationAction::Stop {
                    hs.core.stop(&mut hs.state)
                } else {
                    hs.core.reset(&mut hs.state)
                };
                apply_events(hs, ev, &mut commands);
            }
            StationAction::YardArmor(_) | StationAction::ResetDummies => {
                let hs = &mut stations[ix];
                if let StationAction::YardArmor(t) = req.action {
                    hs.state.yard_armor = t.min(4);
                }
                let Some(y) = hs.yard.as_mut() else { continue };
                let ctx =
                    StepCtx { data: &data, modes, geo: &hs.geo, tick, tick_hz: hz, dt, owner_at: None, floor: &floor };
                let ev = y.refresh(&hs.state, &ctx);
                apply_events(hs, ev, &mut commands);
                info!("range: {name} reset the yard's dummies (armor T{})", hs.state.yard_armor);
            }
        }
    }

    // Each run: the owner's shots, its step, its best.
    let mut dummies = Vec::new();
    for hs in stations.iter_mut() {
        let owner = hs.state.owner.and_then(|o| players.iter().find(|p| p.1.0 == o));
        if let Some((.., sp)) = owner {
            if hs.state.phase == Phase::Running {
                let n = sp.shots.iter().filter(|s| s.tick > hs.seen_tick).count() as u32;
                hs.core.shots_fired(&mut hs.state, n);
            }
            hs.seen_tick = tick;
        }
        let before = hs.state.phase;
        let owner_at = owner.map(|p| p.3.0.pos);
        let ctx = StepCtx { data: &data, modes, geo: &hs.geo, tick, tick_hz: hz, dt, owner_at, floor: &floor };
        let mut ev = hs.core.step(&mut hs.state, &ctx);
        if let Some(y) = hs.yard.as_mut() {
            ev.extend(y.step(&ctx));
            let (h, r) = (vetf_sim::movement::body_height(&data.movement, Stance::Stand), data.movement.capsule.radius);
            dummies.extend(y.dummies.iter().filter(|l| l.target.state == TargetState::Up).map(|l| Body {
                id: l.target.id,
                feet: l.target.base,
                height: h,
                radius: r,
            }));
        }
        apply_events(hs, ev, &mut commands);
        if before.live()
            && hs.state.phase == (Phase::Done { stopped: false })
            && let (Some(o), Some(setup)) = (hs.state.owner, hs.state.setup.as_ref())
        {
            hs.state.best = Some(bests.offer(o, setup, hs.state.tally.score));
            info!(
                "range: {} finished {} on {}: score {} (best {:?})",
                hs.state.owner_name, setup.drill, hs.def.id, hs.state.tally.score, hs.state.best
            );
        }
        sync_station(hs, &mut stations_q);
    }
    // The grenades and knives meet the yard's dummies this tick.
    if throws.dummies != dummies {
        throws.dummies = dummies;
    }
}

/// The station a target id belongs to (its index is in the id).
fn station_of(id: u64) -> usize {
    ((id >> 32) & 0xFFFF) as usize
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub(crate) fn resolve_target_claims(
    data: Res<Data>,
    rdata: Res<RangeData>,
    level: Option<Res<CurrentLevel>>,
    timeline: Res<LocalTimeline>,
    matches: Query<&MatchState>,
    mut pending: ResMut<PendingClaims>,
    mut host: ResMut<HostRange>,
    mut players: Query<(&PlayerId, &PlayerLoadout, &Vitals, &mut ServerPlayer, &mut PlayerWeapon)>,
    mut confirms: Query<&mut MessageSender<HitConfirm>>,
    mut stations_q: Query<&mut RangeStation>,
    mut commands: Commands,
) {
    let taken = pending.take_where(|c| drill::is_target_id(c.victim));
    if taken.is_empty() {
        return;
    }
    let Some(level) = level else { return };
    if matches.iter().next().is_some_and(|m| !takes_damage(m.phase)) {
        return;
    }
    let tick = timeline.tick().0;
    let hz = super::tick_hz(&data);
    let sv = &data.combat.shot_validation;
    let (wait, grace) = (data.net.ticks(sv.claim_wait_s), data.net.ticks(sv.dead_shooter_grace_s));
    let lines = rdata.modes.yard.lines;
    for (link, claim, age) in taken {
        let age = age + 1;
        let Some((pid, lo, v, mut sp, mut w)) = players.iter_mut().find(|p| p.3.link == link) else { continue };
        // Its shot not simulated yet: it waits (as a player's claim does).
        let Some(shot) = sp.shots.iter().find(|s| s.seq == claim.seq).copied() else {
            if age < wait {
                pending.put_back(link, claim, age);
            }
            continue;
        };
        if v.health.dead && shot.tick + grace < tick {
            continue;
        }
        let (shooter, id) = (pid.0, claim.victim);
        let Some(hs) = host.stations.get_mut(station_of(id)) else { continue };
        let Some(target) = hs.find(id).map(|l| l.target.clone()) else { continue };
        if !target.hittable_by(shooter) {
            continue;
        }
        let gun = lo.0.gun(shot.slot).unwrap_or(&lo.0.weapon);
        let weapon = gun.spec(&data);
        let rewind = TargetAt { target: &target, tick_hz: hz };
        let verdicts: Vec<(u8, Verdict)> = if claim.pellets.is_empty() {
            vec![(0, validate_claim(&data, &level.world, &shot, &claim.hit, &rewind, tick, weapon.max_range_m))]
        } else {
            let seed = shot_seed(shooter, claim.seq);
            let (hit, pellets) = (&claim.hit, &claim.pellets);
            validate_pellets(&data, &level.world, &shot, seed, hit, pellets, &rewind, tick, weapon.max_range_m)
        };
        // What landed, past the cover (a peeker's panel, the ground a pop-up rises from).
        let landed: Vec<(u8, Zone, f32, f32)> = verdicts
            .into_iter()
            .filter_map(|(i, verdict)| match verdict {
                Verdict::Hit { zone, range_m, wall_mult, .. } => {
                    let point = claim.pellets.iter().find(|p| p.pellet == i).map_or(claim.hit.point, |p| p.point);
                    (!target.covered(point)).then_some((i, zone, range_m, wall_mult))
                }
                Verdict::Rejected(why) => {
                    debug!("range claim {} pellet {i} from {shooter:x} on {id:x} rejected: {why:?}", claim.seq);
                    None
                }
            })
            .collect();
        if landed.is_empty() {
            continue;
        }
        let pellets: Vec<PelletLanded> = landed
            .iter()
            .map(|&(i, zone, range_m, wall_mult)| PelletLanded {
                zone,
                range_m,
                bypass_roll: bypass_roll(shooter, claim.seq ^ ((i as u32) << 24), id),
                wall_mult,
            })
            .collect();
        let ammo = gun.ammo(shot.ammo_slot);
        let land = |t: &mut vetf_sim::drill::Toughness| t.shot(&data, weapon, ammo, &pellets);
        let result = match hs.yard.as_mut() {
            Some(y) => y.hurt(id, tick, Source::Bullet, lines, land).map(|(m, e)| (m, vec![e])),
            None => hs.core.shot_landed(&mut hs.state, id, tick, land),
        };
        let Some((mark, events)) = result else { continue };
        // A drill target downed tops up the shooter's magazines, as a kill does in a match.
        if mark.down && hs.yard.is_none() {
            let cap = lo.0.held(&w.0).mag_capacity;
            w.0.refill_mags(rdata.modes.run.kill_refill_mags, cap);
        }
        apply_events(hs, events, &mut commands);
        sync_station(hs, &mut stations_q);
        // Each bullet and pellet lands once.
        let bits = landed.iter().fold(0u16, |b, (i, ..)| b | 1u16.checked_shl(*i as u32).unwrap_or(0));
        if let Some(s) = sp.shots.iter_mut().find(|s| s.seq == claim.seq) {
            s.claimed |= bits;
        }
        if let Ok(mut s) = confirms.get_mut(link) {
            s.send::<ReliableChannel>(HitConfirm {
                victim: id,
                zone: mark.zone,
                kind: hit_kind(&mark),
                shield_broke: mark.shield_broke,
                seq: claim.seq,
                point: claim.hit.point,
                pellets: landed.len() as u8,
                tier: HitConfirm::shield_tier(target.armor, mark.shield),
            });
        }
    }
}

/// Put a drill's gun on its player now (their own loadout with that gun, on its default parts).
#[allow(clippy::type_complexity)]
pub(crate) fn give_drill_guns(
    data: Res<Data>,
    mut guns: MessageReader<DrillGun>,
    mut players: Query<(
        &mut ServerPlayer,
        &PlayerInfo,
        &mut PlayerLoadout,
        &mut PlayerWeapon,
        &mut PlayerItems,
        &mut Vitals,
        &mut PlayerMove,
    )>,
) {
    for g in guns.read() {
        let Ok((mut sp, info, lo, w, it, v, mv)) = players.get_mut(g.player) else { continue };
        if v.health.dead || lo.0.weapon.spec(&data).id == g.weapon {
            continue;
        }
        let Some(choice) = drill_gun_choice(&data, sp.choice.clone(), &g.weapon) else {
            warn!("range: no loadout with {} for {}", g.weapon, info.name);
            continue;
        };
        match loadout_within(&data, &choice, MatchMode::Range, None) {
            Ok(l) => {
                info!("range: {} takes the drill's {}", info.name, g.weapon);
                sp.choice = Some(choice);
                equip(&data, l, MatchMode::Range, (lo, w, it, v, mv));
            }
            Err(e) => warn!("range: the drill's {} for {} refused ({e:?})", g.weapon, info.name),
        }
    }
}

/// A player's loadout with `weapon` as the main gun on its default parts: their ammo where that gun takes it, else
/// standard rounds. `None` when it fits neither way.
pub fn drill_gun_choice(data: &vetf_sim::GameData, own: Option<LoadoutChoice>, weapon: &str) -> Option<LoadoutChoice> {
    let mut c = own.unwrap_or_else(|| default_choice(data));
    c.weapon = weapon.to_string();
    c.attachments.clear();
    if loadout_within(data, &c, MatchMode::Range, None).is_ok() {
        return Some(c);
    }
    c.mags = vec![AmmoChoice::STANDARD; c.mags.len().max(1)];
    loadout_within(data, &c, MatchMode::Range, None).is_ok().then_some(c)
}

/// The yard's kit on top of what a player carries: each throwable up to the kit's count (never fewer than they have).
pub fn topped_up(left: ThrowKit, kit: ThrowKit) -> ThrowKit {
    ThrowKit {
        smoke: left.smoke.max(kit.smoke),
        molotov: left.molotov.max(kit.molotov),
        grenade: left.grenade.max(kit.grenade),
        knife: left.knife.max(kit.knife),
        emp: left.emp.max(kit.emp),
        gas: left.gas.max(kit.gas),
    }
}

/// The grenade yard each tick: throwables refill inside it, and the dummies take what this tick's throwables did.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub(crate) fn yard_throwables(
    data: Res<Data>,
    rdata: Res<RangeData>,
    level: Option<Res<CurrentLevel>>,
    timeline: Res<LocalTimeline>,
    throws: Res<HostThrows>,
    mut host: ResMut<HostRange>,
    mut players: Query<(&PlayerId, &PlayerMove, &Vitals, &mut PlayerItems, &ServerPlayer)>,
    mut confirms: Query<&mut MessageSender<HitConfirm>>,
    mut commands: Commands,
) {
    let Some(level) = level else { return };
    let HostRange { stations, clocks, .. } = &mut *host;
    let Some(hs) = stations.iter_mut().find(|s| s.yard.is_some()) else { return };
    let (modes, t, dt, tick) = (&*rdata.modes, &data.throwables, data.tick_dt(), timeline.tick().0);
    let y = &modes.yard;
    // Instant resupply inside the yard.
    for (_, mv, v, mut items, _) in &mut players {
        if v.health.dead || !hs.geo.in_yard(mv.0.pos) {
            continue;
        }
        let topped = topped_up(items.0.throw.left, y.kit);
        if topped != items.0.throw.left {
            items.0.throw.left = topped;
        }
    }
    let Some(yard) = hs.yard.as_mut() else { return };
    let (height, radius) =
        (vetf_sim::movement::body_height(&data.movement, Stance::Stand), data.movement.capsule.radius);
    let up: Vec<(u64, Vec3)> = yard
        .dummies
        .iter()
        .filter(|l| l.target.state == TargetState::Up)
        .map(|l| (l.target.id, l.target.base))
        .collect();
    let bodies: Vec<Body> = up.iter().map(|&(id, feet)| Body { id, feet, height, radius }).collect();
    let mut events = Vec::new();
    // (thrower, dummy, what it did, where) for the throwers' hit markers.
    let mut marks: Vec<(u64, u64, HitMark, Vec3)> = Vec::new();
    let mut hurt = |yard: &mut YardCore,
                    id: u64,
                    src: Source,
                    owner: u64,
                    at: Vec3,
                    f: &dyn Fn(&mut drill::Toughness) -> HitMark| {
        if let Some((mark, ev)) = yard.hurt(id, tick, src, y.lines, f) {
            events.push(ev);
            marks.push((owner, id, mark, at));
        }
    };
    let blast = &t.grenade.blast;
    for &(tid, at) in &throws.tick_blasts {
        for b in &bodies {
            if let Some(r) = vetf_sim::grenade::reach(blast, &level.world, at, b) {
                hurt(yard, b.id, Source::Blast, tid.owner, b.centre(), &|tg| tg.blast(&data, blast.zone, r.damage));
            }
        }
    }
    for &(tid, victim, at) in &throws.tick_knives {
        let Some(&(_, feet)) = up.iter().find(|(id, _)| *id == victim) else { continue };
        let zone = vetf_sim::hitbox::zone_at_height(&data, Stance::Stand, at.y - feet.y);
        let dmg = t.knife.damage[zone];
        // Past its shield it cuts the dummy's link, as on a player.
        let hp = std::cell::Cell::new(0.0);
        hurt(yard, victim, Source::Knife, tid.owner, at, &|tg| {
            let mark = tg.blast(&data, zone, dmg);
            hp.set(mark.hp);
            mark
        });
        if hp.get() > 0.0 {
            let c = clocks.entry(victim).or_default();
            c.stun_s = c.stun_s.max(t.knife.link_cut.thrown_s);
        }
    }
    for &(tid, at) in &throws.tick_pulses {
        for h in vetf_sim::emp::emp_hits(&t.emp, &level.world, at, &bodies, |_| false) {
            let c = clocks.entry(h.id).or_default();
            c.stun_s = c.stun_s.max(h.stun_s);
            let none = HitMark { zone: Zone::Torso, down: false, shield: 0.0, hp: 0.0, shield_broke: false };
            let feet = up.iter().find(|(id, _)| *id == h.id).map_or(at, |(_, f)| *f);
            hurt(yard, h.id, Source::Emp, tid.owner, feet + Vec3::Y * y.chest_m, &|_| none);
        }
    }
    // Fire, gas and smoke where each dummy stands.
    let (fd, gd) = (&t.molotov.damage, &t.gas.damage);
    let mut flag_events = Vec::new();
    for &(id, feet) in &up {
        let chest = feet + Vec3::Y * y.chest_m;
        let c = clocks.entry(id).or_default();
        let fire = throws.world.fire_under(t, dt, feet).map(|f| f.id.owner);
        let gas = throws.world.gas_at(t, dt, chest).map(|g| g.id.owner);
        let smoke = throws.world.smokes.iter().any(|s| {
            s.density(&t.smoke, dt) >= t.smoke.sight_min_density
                && s.clip(&t.smoke, dt, chest - Vec3::Y * 0.05, chest + Vec3::Y * 0.05, 1.0).is_some()
        });
        c.stun_s = (c.stun_s - dt).max(0.0);
        let (burn_due, gas_due) = (
            pulse_due(&mut c.burn, fire.is_some(), fd.pulse_s, dt),
            pulse_due(&mut c.gas, gas.is_some(), gd.pulse_s, dt),
        );
        let flags = (smoke as u8 * Readout::IN_SMOKE)
            | (gas.is_some() as u8 * Readout::IN_GAS)
            | (fire.is_some() as u8 * Readout::BURNING)
            | ((c.stun_s > 0.0) as u8 * Readout::STUNNED);
        if let Some(owner) = fire.filter(|_| burn_due) {
            hurt(yard, id, Source::Fire, owner, feet + Vec3::Y * 0.3, &|tg| tg.burn(&data));
        }
        if let Some(owner) = gas.filter(|_| gas_due) {
            hurt(yard, id, Source::Gas, owner, chest, &|tg| tg.corrode(&data));
        }
        flag_events.extend(yard.set_flags(id, flags));
    }
    events.extend(flag_events);
    clocks.retain(|id, _| yard.dummies.iter().any(|l| l.target.id == *id));
    apply_events(hs, events, &mut commands);
    // The thrower sees what their throwable did: a hit marker on the dummy, as on a player.
    let armor = |id: u64| {
        hs.yard.as_ref().and_then(|y| y.dummies.iter().find(|l| l.target.id == id)).map_or(0, |l| l.target.armor)
    };
    for (owner, id, mark, at) in marks {
        if mark.shield + mark.hp <= 0.0 && !mark.down {
            continue;
        }
        let Some(link) = players.iter().find(|p| p.0.0 == owner).map(|p| p.4.link) else { continue };
        if let Ok(mut s) = confirms.get_mut(link) {
            s.send::<ReliableChannel>(HitConfirm {
                victim: id,
                zone: mark.zone,
                kind: hit_kind(&mark),
                shield_broke: mark.shield_broke,
                seq: u32::MAX,
                point: at,
                pellets: 1,
                tier: HitConfirm::shield_tier(armor(id), mark.shield),
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_yard_tops_throwables_up_and_never_takes_any() {
        let kit = ThrowKit { smoke: 3, molotov: 3, grenade: 3, knife: 2, emp: 3, gas: 3 };
        let low = ThrowKit { smoke: 0, molotov: 5, grenade: 0, knife: 1, emp: 3, gas: 9 };
        let up = topped_up(low, kit);
        assert_eq!(up, ThrowKit { smoke: 3, molotov: 5, grenade: 3, knife: 2, emp: 3, gas: 9 });
        assert_eq!(topped_up(up, kit), up, "full stays full");
    }

    #[test]
    fn hit_markers_follow_what_the_hit_did() {
        let m = |down, shield, hp| HitMark { zone: Zone::Torso, down, shield, hp, shield_broke: false };
        assert_eq!(hit_kind(&m(true, 0.0, 0.0)), HitKind::Kill);
        assert_eq!(hit_kind(&m(false, 20.0, 0.0)), HitKind::Shield);
        assert_eq!(hit_kind(&m(false, 20.0, 5.0)), HitKind::Health);
        assert_eq!(hit_kind(&m(false, 0.0, 0.0)), HitKind::Health, "a body shot in the round: a white marker");
    }

    #[test]
    fn a_drills_gun_is_the_players_loadout_with_that_gun() {
        let d = vetf_sim::GameData::embedded();
        for gun in ["ar7_mako", "vk50_warden"] {
            let c = drill_gun_choice(&d, None, gun).expect("the default loadout takes it");
            assert_eq!(c.weapon, gun);
            assert!(c.attachments.is_empty(), "on its default parts");
            assert!(loadout_within(&d, &c, MatchMode::Range, None).is_ok());
        }
        let mut own = default_choice(&d);
        own.frame = d.frames.default.clone();
        let c = drill_gun_choice(&d, Some(own.clone()), "vk50_warden").unwrap();
        assert_eq!((c.tank, c.frame), (own.tank, own.frame), "the rest of their loadout stays");
    }

    #[test]
    fn target_ids_name_their_station() {
        assert_eq!(station_of(drill::target_id(17, 99)), 17);
        assert_eq!(station_of(drill::target_id(0, u32::MAX)), 0);
    }
}
