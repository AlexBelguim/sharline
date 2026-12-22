//! The host's side of the machines: one fixed tick of every machine ([`run_machines`]) and the shot claims at them
//! ([`resolve_machine_claims`]).
//!
//! Each tick, in the server's resolve chain after the throwables (so this tick's grenade blasts and EMP pulses are
//! known) and before the deaths are handled (so a machine's kill is in this tick's kill feed):
//! 1. the players as machines see them ([`Frame`]s: human players only while `attack_bots` is off, DIRECTION_LOG 52)
//!    and the noise they made (shots, running, jets);
//! 2. grenades, EMPs and fire on machines;
//! 3. each machine perceives, thinks ([`Machine::think`]), carries out its orders and moves ([`mover::step`]);
//! 4. the Caretaker net's calls land after their delay; machines are pushed apart;
//! 5. the replicated state is written (its status only when it changes) and the pose history kept for claims.

use super::MachinesData;
use crate::AppState;
use crate::config::{CurrentLevel, Data};
use crate::server::{ClientLinks, PendingClaims, PlayerDied, ServerPlayer, is_hosting, takes_damage};
use crate::shared::SimSystems;
use crate::throwables::HostThrows;
use bevy::prelude::*;
use lightyear::prelude::*;
use vetf_net::machines::{MachineMove, MachineNews, MachineStatus, MachineWreck};
use vetf_net::*;
use vetf_sim::Zone;
use vetf_sim::hitbox::{Pose, Verdict, validate_claim, validate_pellets};
use vetf_sim::machines::body::{self, MachineAt, MachineHistory};
use vetf_sim::machines::brain::{Act, Machine, Mind, Order};
use vetf_sim::machines::senses::{Frame, Noise, WorldSight, perceive};
use vetf_sim::machines::{Kind, MachinesFile, PartEffect, drops, is_machine_id, mover};
use vetf_sim::weapon::shot_seed;

pub(super) fn plugin(app: &mut App) {
    app.init_resource::<NetCalls>()
        .add_systems(
            FixedUpdate,
            resolve_machine_claims.in_set(SimSystems::Resolve).before(crate::server::resolve_claims).run_if(is_hosting),
        )
        .add_systems(
            FixedUpdate,
            run_machines
                .in_set(SimSystems::Resolve)
                .after(crate::throwables::host_step)
                .before(crate::server::handle_deaths)
                .run_if(is_hosting),
        )
        .add_systems(OnExit(AppState::InGame), |mut calls: ResMut<NetCalls>| calls.0.clear());
}

/// A machine as the host runs it (never replicated): its sim state, its pose history for claims, the tick its act
/// began, and a wreck's time left.
#[derive(Component)]
pub struct HostMachine {
    pub m: Machine,
    pub history: MachineHistory,
    pub act_tick: u32,
    pub last_act: Act,
    /// A wreck's seconds until it is cleared.
    pub wreck_s: f32,
    /// The spawner's group it belongs to (the third side counts them).
    pub group: u32,
}

impl HostMachine {
    pub fn new(m: Machine, group: u32) -> Self {
        Self { m, history: MachineHistory::default(), act_tick: 0, last_act: Act::None, wreck_s: 0.0, group }
    }
}

/// The Caretaker net's calls on their way (B1: heard by machines within `net.radius_m` after `net.delay_s`).
#[derive(Resource, Default)]
pub struct NetCalls(pub Vec<NetCall>);

pub struct NetCall {
    pub left_s: f32,
    pub from: u64,
    pub at: Vec3,
    pub caller_at: Vec3,
    pub target: Option<u64>,
}

/// The players the machines hunt, as the host has them this tick.
type PlayerQ<'a> = (
    Entity,
    &'a PlayerId,
    &'a PlayerInfo,
    &'a PlayerMove,
    &'a PlayerLook,
    &'a PlayerLoadout,
    &'a mut Vitals,
    &'a mut ServerPlayer,
);

/// Whether a player is one the machines hunt (alive; a bot only when `attack_bots`).
fn hunted(file: &MachinesFile, info: &PlayerInfo, v: &Vitals) -> bool {
    !v.health.dead && (file.attack_bots || !info.bot)
}

/// A player's frame for the machines' senses.
pub fn frame_of(id: u64, mv: &PlayerMove) -> Frame {
    Frame { id, feet: mv.0.pos, centre: mv.0.pos + Vec3::Y * (mv.0.eye * 0.62) }
}

/// The noise a player made this tick: their shots (a suppressor quiets them), running and sprinting on the ground,
/// rising on the jetpack. Walking and crouching make none.
fn noises_of(
    data: &vetf_sim::GameData,
    file: &MachinesFile,
    tick: u32,
    id: u64,
    mv: &PlayerMove,
    lo: &PlayerLoadout,
    sp: &ServerPlayer,
    out: &mut Vec<Noise>,
) {
    let n = &file.noise;
    for s in sp.shots.iter().filter(|s| s.tick == tick) {
        let sig = lo.0.gun(s.slot).unwrap_or(&lo.0.weapon).signature(data);
        let reach = if sig.suppressed { n.suppressed_shot_m } else { n.shot_m } * sig.loudness.max(0.1);
        out.push(Noise { at: s.origin, reach_m: reach, from: id });
    }
    let m = &mv.0;
    let flat = Vec3::new(m.vel.x, 0.0, m.vel.z).length();
    let grounded = m.since_ground < 0.15;
    let reach = if grounded && m.sprinting && flat > n.run_mps * 0.8 {
        n.sprint_m
    } else if grounded && flat > n.run_mps {
        n.run_m
    } else if !grounded && m.vel.y > 1.5 {
        n.jet_m
    } else {
        0.0
    };
    if reach > 0.0 {
        out.push(Noise { at: m.pos, reach_m: reach, from: id });
    }
}

/// Sends a machine moment to every client: shots on the unreliable effects channel, the rest reliably.
fn tell(links: &mut ClientLinks<MachineNews>, n: MachineNews) {
    for mut l in links.iter_mut() {
        match n {
            MachineNews::Shot { .. } => l.send::<FxChannel>(n),
            _ => l.send::<ReliableChannel>(n),
        }
    }
}

/// What a machine's hit on a player does: through the shield like a blast, a slow; the
/// damage indicator points at the machine; a death is the machine's (no killer, cause MACHINE).
#[allow(clippy::too_many_arguments)]
fn hurt_player(
    data: &vetf_sim::GameData,
    rules: &vetf_sim::data::Ruleset,
    p: &mut (Entity, &PlayerLoadout, Mut<Vitals>, Mut<ServerPlayer>),
    zone: Zone,
    dmg: f32,
    from: Vec3,
    slow_s: f32,
    damage: &mut Query<&mut MessageSender<DamageTaken>>,
    deaths: &mut MessageWriter<PlayerDied>,
) {
    let (e, _, v, sp) = p;
    if v.health.dead || v.protected_s > 0.0 || dmg <= 0.0 {
        return;
    }
    let Vitals { health, shield, wounds, .. } = &mut **v;
    let out = vetf_sim::grenade::blast_hit(zone, dmg, &data.weapons.spill_to_torso, shield, health);
    wounds.sync(health, rules);
    if out.to_hp > 0.0 {
        wounds.tag_slow_s = wounds.tag_slow_s.max(data.combat.wounded.tag_slow_s);
    }
    if slow_s > 0.0 {
        wounds.tag_slow_s = wounds.tag_slow_s.max(slow_s);
    }
    if let Ok(mut s) = damage.get_mut(sp.link) {
        s.send::<ReliableChannel>(DamageTaken { from, zone, shield: out.absorbed > 0.0 });
    }
    if out.died {
        deaths.write(PlayerDied { victim: *e, killer: None, zone: Some(zone), cause: DeathCause::Machine });
    }
}

/// A machine's call to the Caretaker net (B1): the chirp now, the others hear it after `net.delay_s`.
fn net_call(
    calls: &mut NetCalls,
    news: &mut ClientLinks<MachineNews>,
    file: &MachinesFile,
    m: &Machine,
    orders: Vec<Order>,
) {
    for o in orders {
        if let Order::Call { target, at } = o {
            tell(news, MachineNews::Chirp { at: m.centre(file.kind(m.kind)) });
            calls.0.push(NetCall { left_s: file.net.delay_s, from: m.id, at, caller_at: m.pose.pos, target });
        }
    }
}

/// The zone a round at height `y` (above the feet) meets on a player: for a strike that names none.
fn ray_hits_player(
    data: &vetf_sim::GameData,
    mv: &PlayerMove,
    look: &PlayerLook,
    lo: &PlayerLoadout,
    from: Vec3,
    dir: Vec3,
    max: f32,
) -> Option<(Zone, f32)> {
    let pose = Pose::new(mv.0.pos, look.yaw, mv.0.stance).with_body(lo.0.body(data));
    vetf_sim::hitbox::raycast(data, &pose, from, dir, max)
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub(crate) fn run_machines(
    data: Res<Data>,
    mdata: Res<MachinesData>,
    level: Option<Res<CurrentLevel>>,
    timeline: Res<LocalTimeline>,
    time: Res<Time<Fixed>>,
    matches: Query<&MatchState>,
    throws: Res<HostThrows>,
    mut calls: ResMut<NetCalls>,
    mut machines: Query<(Entity, &mut HostMachine, &mut MachineMove, &mut MachineStatus)>,
    mut players: Query<PlayerQ>,
    mut damage: Query<&mut MessageSender<DamageTaken>>,
    mut news: ClientLinks<MachineNews>,
    mut deaths: MessageWriter<PlayerDied>,
    scans: Option<Res<crate::world_loot::scanner::HostScans>>,
    mut commands: Commands,
) {
    let Some(level) = level else { return };
    if machines.is_empty() {
        return;
    }
    let file: &MachinesFile = &mdata;
    let dt = time.delta_secs().max(1e-4);
    let tick = timeline.tick().0;
    let m = matches.iter().next();
    let hurts = m.is_none_or(|m| takes_damage(m.phase));
    let mode = m.map_or(MatchMode::Range, |m| m.mode);
    let rules = data.rules.rulesets.get(mode);
    let world = &level.world;
    let sight = Sight { world, throws: &throws, data: &data, dt };

    // 1. the frames and their noise
    let mut frames: Vec<Frame> = Vec::new();
    let mut noises: Vec<Noise> = Vec::new();
    for (_, id, info, mv, _, lo, v, sp) in players.iter() {
        if !hunted(file, info, v) {
            continue;
        }
        frames.push(frame_of(id.0, mv));
        noises_of(&data, file, tick, id.0, mv, lo, sp, &mut noises);
    }
    // a loot scan calls them over (`loot_scanner.ron` `heard_m`)
    if let Some(s) = &scans {
        noises.extend(s.noises.iter().map(|n| Noise { at: n.at, reach_m: n.radius_m, from: n.from }));
    }

    // 2. grenades, EMPs and fire on machines
    let emp = &data.throwables.emp;
    let blast = &data.throwables.grenade.blast;
    let mut list: Vec<_> = machines.iter_mut().collect();
    for (_, hm, _, _) in list.iter_mut() {
        let spec = file.kind(hm.m.kind);
        if !hm.m.alive() {
            continue;
        }
        let centre = hm.m.centre(spec);
        for (_, at) in &throws.tick_pulses {
            let d = centre.distance(*at);
            if d <= emp.radius_m {
                let k = ((d - emp.full_m) / (emp.radius_m - emp.full_m).max(0.01)).clamp(0.0, 1.0);
                hm.m.stun(emp.max_s + (emp.min_s - emp.max_s) * k);
            }
        }
        for (id, at) in &throws.tick_blasts {
            let pose = hm.m.pose;
            let mm = &mut hm.m;
            let (hp, broken) = (&mut mm.hp, &mut mm.broken);
            let h = body::blast(spec, file.core_share, hp, broken, &pose, *at, blast.radius_m, blast.damage);
            if h.dealt > 0.0 {
                let orders = hm.m.on_hit(file, h, Some((id.owner, *at)));
                net_call(&mut calls, &mut news, file, &hm.m, orders);
            }
        }
        // fire kills a SKITTER outright; plated machines shrug it off
        if hm.m.kind == Kind::Skitter && throws.world.fire_under(&data.throwables, dt, hm.m.pose.pos).is_some() {
            hm.m.destroy();
        }
    }

    // 3. think, act, move
    // A pack lunges one at a time (`machines.ron` `pack`): who is winding up, lunging, or just did.
    let lunging: Vec<(u32, u64)> = list
        .iter()
        .filter(|(_, hm, _, _)| hm.m.alive() && hm.m.kind == Kind::Hound)
        .filter(|(_, hm, _, _)| match hm.m.act {
            Act::MeleeWindup | Act::Melee => true,
            Act::Recover => hm.m.act_t < file.pack.lunge_gap_s,
            _ => false,
        })
        .map(|(_, hm, _, _)| (hm.m.group, hm.m.id))
        .collect();
    let mut bursts: Vec<(u64, Vec3, f32, f32)> = Vec::new();
    for (_, hm, _, _) in list.iter_mut() {
        let spec = file.kind(hm.m.kind);
        if !hm.m.alive() {
            continue;
        }
        hm.m.pack_busy = lunging.iter().any(|(g, id)| *g == hm.m.group && *id != hm.m.id);
        let blind = body::is_broken(spec, hm.m.broken, PartEffect::Blind);
        let p = perceive(file, spec, &hm.m.pose, hm.m.look, blind, hm.m.target, &frames, &noises, &sight);
        let orders = hm.m.think(file, &p, &frames, dt);
        for o in orders {
            match o {
                Order::Fire { from, dir, damage: dmg } => {
                    let range = spec.ranged.map_or(40.0, |g| g.range_m) * 1.4;
                    let wall = world.raycast(from, dir, range).map_or(range, |(t, _)| t);
                    let mut best: Option<(Entity, Zone, f32)> = None;
                    for (e, id, info, mv, look, lo, v, _) in players.iter() {
                        if !hunted(file, info, v) && !(info.bot && !v.health.dead) {
                            continue;
                        }
                        let _ = id;
                        if let Some((zone, t)) = ray_hits_player(&data, mv, look, lo, from, dir, wall)
                            && best.is_none_or(|b| t < b.2)
                        {
                            best = Some((e, zone, t));
                        }
                    }
                    let end = best.map_or(wall, |b| b.2);
                    tell(&mut news, MachineNews::Shot { from, to: from + dir * end });
                    if hurts
                        && let Some((e, zone, _)) = best
                        && let Ok((e, _, _, _, _, lo, v, sp)) = players.get_mut(e)
                    {
                        let mut p = (e, lo, v, sp);
                        hurt_player(&data, &rules, &mut p, zone, dmg, from, 0.0, &mut damage, &mut deaths);
                    }
                }
                Order::Strike { victim, damage: dmg, zone, slow_s } => {
                    if !hurts {
                        continue;
                    }
                    let from = hm.m.centre(spec);
                    if let Some(e) = players.iter().find(|p| p.1.0 == victim).map(|p| p.0)
                        && let Ok((e, _, _, _, _, lo, v, sp)) = players.get_mut(e)
                    {
                        let mut p = (e, lo, v, sp);
                        hurt_player(
                            &data,
                            &rules,
                            &mut p,
                            zone,
                            dmg,
                            from,
                            slow_s,
                            &mut damage,
                            &mut deaths,
                        );
                    }
                }
                Order::Burst { at, radius, damage: dmg } => {
                    tell(&mut news, MachineNews::Burst { at, radius });
                    bursts.push((hm.m.id, at, radius, dmg));
                }
                Order::Call { .. } => net_call(&mut calls, &mut news, file, &hm.m, vec![o]),
                Order::Destroyed | Order::Spent => {}
            }
        }
        if hm.m.alive() {
            mover::step(&mut hm.m, spec, world, dt);
            if hm.m.pose.pos.y < level.kill_y {
                hm.m.destroy();
            }
        }
    }

    // a battery's burst hurts frames (and bots, it is not aimed) and machines around it
    for (from_id, at, radius, dmg) in bursts {
        if hurts {
            let hit: Vec<Entity> = players
                .iter()
                .filter(|p| {
                    !p.6.health.dead
                        && p.3.0.pos.distance(at) <= radius
                        && world.line_of_sight(at, frame_of(p.1.0, p.3).centre)
                })
                .map(|p| p.0)
                .collect();
            for e in hit {
                let Ok((e, _, _, mv, _, lo, v, sp)) = players.get_mut(e) else { continue };
                let k = 1.0 - (mv.0.pos.distance(at) / radius).clamp(0.0, 1.0) * 0.5;
                let mut p = (e, lo, v, sp);
                hurt_player(&data, &rules, &mut p, Zone::Torso, dmg * k, at, 0.0, &mut damage, &mut deaths);
            }
        }
        for (_, hm, _, _) in list.iter_mut() {
            if hm.m.id == from_id || !hm.m.alive() {
                continue;
            }
            let spec = file.kind(hm.m.kind);
            let pose = hm.m.pose;
            let mm = &mut hm.m;
            let (hp, broken) = (&mut mm.hp, &mut mm.broken);
            let h = body::blast(spec, file.core_share, hp, broken, &pose, at, radius, dmg);
            if h.dealt > 0.0 {
                let orders = hm.m.on_hit(file, h, None);
                net_call(&mut calls, &mut news, file, &hm.m, orders);
            }
        }
    }

    // 4. the net's calls land
    for c in calls.0.iter_mut() {
        c.left_s -= dt;
    }
    let due: Vec<NetCall> = {
        let (due, keep): (Vec<_>, Vec<_>) = std::mem::take(&mut calls.0).into_iter().partition(|c| c.left_s <= 0.0);
        calls.0 = keep;
        due
    };
    for c in due {
        for (_, hm, _, _) in list.iter_mut() {
            if hm.m.id != c.from && hm.m.alive() && hm.m.pose.pos.distance(c.caller_at) <= file.net.radius_m {
                hm.m.hear_call(c.target, c.at);
            }
        }
    }
    {
        let mut ms: Vec<&mut Machine> = list.iter_mut().map(|(_, hm, _, _)| &mut hm.m).collect();
        mover::separate(&mut ms, |m| {
            let h = file.kind(m.kind).moves.half;
            h.0.max(h.2) * 0.9
        });
    }

    // 5. what clients see, the history, wrecks
    let keep = data.net.ticks(file.history_s).max(2);
    for (e, hm, mv, st) in list.iter_mut() {
        let spec = file.kind(hm.m.kind);
        if hm.m.act != hm.last_act {
            hm.last_act = hm.m.act;
            hm.act_tick = tick;
        }
        let pose = hm.m.pose;
        hm.history.push(tick, pose, keep);
        let look = {
            use std::f32::consts::{PI, TAU};
            let ly = mover::yaw_of(hm.m.look);
            (ly - pose.yaw + PI).rem_euclid(TAU) - PI
        };
        let new_move = MachineMove { pos: pose.pos, yaw: pose.yaw, look, crouch: pose.crouch };
        if **mv != new_move {
            **mv = new_move;
        }
        let new_status = MachineStatus(hm.m.status(hm.act_tick));
        if **st != new_status {
            let before = st.0;
            if before.mind != Mind::Destroyed && new_status.0.mind == Mind::Destroyed {
                // destroyed this tick: a wreck with its drops, or a SKITTER's pop
                if hm.m.kind == Kind::Skitter {
                    tell(&mut news, MachineNews::Pop { at: hm.m.centre(spec) });
                }
                let spent = hm.m.kind == Kind::Skitter && before.latch.is_some();
                let d = if spent || pose.pos.y < level.kill_y {
                    Vec::new()
                } else {
                    drops::drops(spec, hm.m.broken, hm.m.id)
                };
                hm.wreck_s = if d.is_empty() { 1.0 } else { file.wreck_s };
                commands.entity(*e).insert(MachineWreck(d));
            }
            for i in 0..16u8 {
                if new_status.0.broken & (1 << i) != 0 && before.broken & (1 << i) == 0 {
                    tell(&mut news, MachineNews::Broke { id: hm.m.id, part: i });
                }
            }
            **st = new_status;
        }
        if !hm.m.alive() {
            hm.wreck_s -= dt;
            if hm.wreck_s <= 0.0 {
                commands.entity(*e).try_despawn();
            }
        }
    }
}

/// Machines' sight on the host: the level stops it, and so does smoke.
struct Sight<'a> {
    world: &'a vetf_sim::movement::collision::CollisionWorld,
    throws: &'a HostThrows,
    data: &'a vetf_sim::GameData,
    dt: f32,
}

impl vetf_sim::machines::senses::Senses for Sight<'_> {
    fn clear_line(&self, eye: Vec3, at: Vec3) -> bool {
        WorldSight(self.world).clear_line(eye, at)
            && !self.throws.sight_blocked(&self.data.throwables, self.dt, eye, at)
    }
}

/// A shot claim at a machine (its id is the victim): taken out of the host's claims before the players' are resolved,
/// checked with the same rewind rules as a player's (the machine's pose history, the level re-traced with the shot's
/// round), then the part it hit takes it through its plating and weak-point multiplier. The shooter gets the usual
/// hit confirm.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub(crate) fn resolve_machine_claims(
    data: Res<Data>,
    mdata: Res<MachinesData>,
    level: Option<Res<CurrentLevel>>,
    timeline: Res<LocalTimeline>,
    matches: Query<&MatchState>,
    mut pending: ResMut<PendingClaims>,
    mut players: Query<(&PlayerId, &PlayerLoadout, &Vitals, &PlayerMove, &mut ServerPlayer)>,
    mut machines: Query<&mut HostMachine>,
    mut confirms: Query<&mut MessageSender<HitConfirm>>,
    mut calls: ResMut<NetCalls>,
    mut news: ClientLinks<MachineNews>,
) {
    let taken = pending.take_where(|c| is_machine_id(c.victim));
    if taken.is_empty() {
        return;
    }
    let Some(level) = level else { return };
    if matches.iter().next().is_some_and(|m| !takes_damage(m.phase)) {
        return;
    }
    let file: &MachinesFile = &mdata;
    let tick = timeline.tick().0;
    let sv = &data.combat.shot_validation;
    let (wait, grace) = (data.net.ticks(sv.claim_wait_s), data.net.ticks(sv.dead_shooter_grace_s));
    for (link, claim, age) in taken {
        let age = age + 1;
        let Some((pid, lo, v, mv, mut sp)) = players.iter_mut().find(|p| p.4.link == link) else { continue };
        let Some(shot) = sp.shots.iter().find(|s| s.seq == claim.seq).copied() else {
            if age < wait {
                pending.put_back(link, claim, age);
            }
            continue;
        };
        if v.health.dead && shot.tick + grace < tick {
            continue;
        }
        let Some(mut hm) = machines.iter_mut().find(|m| m.m.id == claim.victim) else { continue };
        if !hm.m.alive() {
            continue;
        }
        let spec = file.kind(hm.m.kind);
        let shooter = pid.0;
        let gun = lo.0.gun(shot.slot).unwrap_or(&lo.0.weapon);
        let weapon = gun.spec(&data);
        let ammo = gun.ammo(shot.ammo_slot);
        let rewind = MachineAt { spec, history: &hm.history, broken: hm.m.broken };
        let verdicts: Vec<(u8, Verdict)> = if claim.pellets.is_empty() {
            vec![(0, validate_claim(&data, &level.world, &shot, &claim.hit, &rewind, tick, weapon.max_range_m))]
        } else {
            let seed = shot_seed(shooter, claim.seq);
            validate_pellets(
                &data,
                &level.world,
                &shot,
                seed,
                &claim.hit,
                &claim.pellets,
                &rewind,
                tick,
                weapon.max_range_m,
            )
        };
        let view = claim.hit.view_tick.clamp(tick as f32 - sv.max_rewind_s * data.net.tick_hz as f32, tick as f32);
        let pose = hm.history.sample(view).unwrap_or(hm.m.pose);
        let inflate = sv.hitbox_inflate_m + 0.05;
        let mut landed = 0u8;
        let mut bits = 0u16;
        let mut killed = false;
        let mut first_zone = claim.hit.zone;
        for (i, verdict) in verdicts {
            let Verdict::Hit { zone, range_m, wall_mult, .. } = verdict else {
                debug!("machine claim {} pellet {i} from {shooter:x} rejected: {verdict:?}", claim.seq);
                continue;
            };
            let point = claim.pellets.iter().find(|p| p.pellet == i).map_or(claim.hit.point, |p| p.point);
            let Some(part) = body::part_at(spec, &pose, hm.m.broken, zone, point, inflate) else { continue };
            let raw = body::bullet_raw(weapon, ammo, range_m, wall_mult);
            let h = {
                let hm = &mut *hm;
                body::hit(spec, file.core_share, &mut hm.m.hp, &mut hm.m.broken, part, raw, |t| ammo.pen_for_tier(t))
            };
            let orders = hm.m.on_hit(file, h, Some((shooter, mv.0.pos)));
            net_call(&mut calls, &mut news, file, &hm.m, orders);
            if landed == 0 {
                first_zone = zone;
            }
            landed += 1;
            bits |= 1u16.checked_shl(i as u32).unwrap_or(0);
            killed |= h.destroyed;
        }
        if landed == 0 {
            continue;
        }
        if let Some(s) = sp.shots.iter_mut().find(|s| s.seq == claim.seq) {
            s.claimed |= bits;
        }
        if let Ok(mut s) = confirms.get_mut(link) {
            s.send::<ReliableChannel>(HitConfirm {
                victim: claim.victim,
                zone: first_zone,
                kind: if killed { HitKind::Kill } else { HitKind::Health },
                shield_broke: false,
                seq: claim.seq,
                point: claim.hit.point,
                pellets: landed,
                tier: 0,
            });
        }
    }
}
