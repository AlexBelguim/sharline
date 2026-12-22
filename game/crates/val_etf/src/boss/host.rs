//! A boss's mind and what he does, on the host. Each tick, in the server's resolve chain after the throwables and
//! before the deaths are handled ([`run_bosses`]): whom he is after, his hook (`vetf_sim::boss::hook`), the crane's
//! swing, his fist, his drums, his second spot; then everyone on a wire gets its pull. Before the next tick's bots
//! think, [`steer`] tells his and the dockers' brains where to be and keeps him still while he throws.

use super::{Bosses, cranes};
use crate::bots::{Bot, BotControl, BotGoal, drive_bots, view_move};
use crate::config::{CurrentLevel, Data};
use crate::server::{PlayerDied, ServerPlayer, hostile, is_hosting, simulate_authoritative, takes_damage};
use crate::shared::SimSystems;
use crate::throwables::ThrowLaunched;
use bevy::prelude::*;
use lightyear::prelude::*;
use std::collections::HashMap;
use std::f32::consts::{PI, TAU};
use vetf_net::boss::{BossShow, HookShow};
use vetf_net::*;
use vetf_sim::ai::BotSkill;
use vetf_sim::boss::hook::{Event, Hook, Phase, Prey};
use vetf_sim::boss::swing::{SwingRun, hits, plan};
use vetf_sim::boss::{CrewSpec, clear};
use vetf_sim::movement::{Stance, knock};
use vetf_sim::throwable::{Launch, ThrowKind, ThrowStyle};
use vetf_sim::{GameData, Zone};

pub(super) fn plugin(app: &mut App) {
    app.add_message::<BossFinished>()
        .add_systems(
            FixedUpdate,
            run_bosses
                .in_set(SimSystems::Resolve)
                .after(crate::throwables::host_step)
                .before(crate::server::handle_deaths)
                .run_if(is_hosting),
        )
        .add_systems(
            FixedUpdate,
            (
                set_goals.before(drive_bots).before(simulate_authoritative),
                steer.after(drive_bots).before(simulate_authoritative),
            )
                .in_set(SimSystems::Simulate)
                .run_if(is_hosting),
        );
}

/// One of a crew: the boss or a docker.
#[derive(Component, Debug, Clone)]
pub struct BossCrew {
    /// How well it fights, whatever the match's BOT SKILL.
    pub skill: BotSkill,
    pub home: Vec3,
    /// Where it is to be when it is not fighting, and how close it keeps (None: whoever spawned it says, `BotGoal`).
    pub goal: Option<(Vec3, f32)>,
    /// It turns back past this distance from home.
    pub leash_m: Option<f32>,
    pub dead_s: f32,
}

/// The finishing hook has brought this player in and their run is over ([`Boss::finish`]).
#[derive(Message, Debug, Clone, Copy, PartialEq)]
pub struct BossFinished {
    pub boss: Entity,
    pub player: u64,
}

/// A boss, as the host runs him.
#[derive(Component, Debug, Clone)]
pub struct Boss {
    /// His crew's id in `bosses.ron`.
    pub crew: String,
    pub home: Vec3,
    pub second: Option<Vec3>,
    /// His guards: he comes hunting once enough of them are down.
    pub dockers: Vec<Entity>,
    pub hook: Hook,
    pub descending: bool,
    pub swing: Option<SwingRun>,
    pub swing_wait: f32,
    /// Whom this swing has hit, on which pass.
    swing_hit: Vec<(u64, u8)>,
    strike: Option<f32>,
    strike_wait: f32,
    drum_wait: f32,
    drums: u16,
    pub hunting: bool,
    pub phase2: bool,
    /// Who he is after, where he last saw them, and how long ago.
    target: Option<(u64, Vec3, f32)>,
}

impl Boss {
    pub fn new(crew: &str, home: Vec3, second: Option<Vec3>) -> Self {
        Self {
            crew: crew.into(),
            home,
            second,
            dockers: Vec::new(),
            hook: Hook::default(),
            descending: false,
            swing: None,
            swing_wait: 0.0,
            swing_hit: Vec::new(),
            strike: None,
            strike_wait: 0.0,
            drum_wait: 2.0,
            drums: 0,
            hunting: false,
            phase2: false,
            target: None,
        }
    }

    /// A quest's end: his next hook drags `player` all the way in and destroys their frame, whatever their health or
    /// shield, from wherever they are. [`BossFinished`] says when. If they die another way first the order lapses.
    pub fn finish(&mut self, player: u64) {
        if self.hook.finish != Some(player) {
            self.hook.finish = Some(player);
            self.hook.finish_s = 0.0;
            self.hook.wait_s = 0.0;
        }
    }

    /// Busy with his hands: he stands and faces whom he is after.
    fn planted(&self) -> bool {
        self.descending || self.hook.busy() || self.strike.is_some()
    }
}

/// How much of someone's health is left (0 to 1).
pub fn health_share(v: &Vitals) -> f32 {
    let sum = |t: &vetf_sim::ZoneTable<f32>| t.iter().map(|(_, h)| *h).sum::<f32>();
    if v.health.dead { 0.0 } else { sum(&v.health.hp) / sum(&v.health.max).max(1.0) }
}

type Row = (
    Entity,
    &'static PlayerId,
    &'static PlayerInfo,
    &'static mut PlayerMove,
    &'static mut Vitals,
    &'static PlayerLoadout,
    &'static mut ServerPlayer,
);

/// A blow of `dmg` from a boss: the shield, then the health; the indicator points at him and the kill is his.
struct Blow {
    zone: Zone,
    dmg: f32,
    from: Vec3,
    boss: Entity,
    cause: DeathCause,
}

fn hurt(
    data: &GameData,
    rules: &vetf_sim::data::Ruleset,
    blow: &Blow,
    victim: Entity,
    (lo, v, sp): (&PlayerLoadout, &mut Vitals, &mut ServerPlayer),
    damage: &mut Query<&mut MessageSender<DamageTaken>>,
    deaths: &mut MessageWriter<PlayerDied>,
) {
    if v.health.dead || v.protected_s > 0.0 || blow.dmg <= 0.0 {
        return;
    }
    let spec = lo.0.halo;
    let Vitals { health, halo, wounds, .. } = v;
    let out =
        vetf_sim::grenade::blast_hit(blow.zone, blow.dmg, &data.weapons.spill_to_torso, &spec, halo, health);
    wounds.sync(health, rules);
    sp.last_attacker = Some(blow.boss);
    if let Ok(mut s) = damage.get_mut(sp.link) {
        s.send::<ReliableChannel>(DamageTaken { from: blow.from, zone: blow.zone, shield: out.absorbed > 0.0 });
    }
    if out.died {
        deaths.write(PlayerDied { victim, killer: Some(blow.boss), zone: Some(blow.zone), cause: blow.cause });
    }
}

/// How long he remembers where he last saw them (s).
const MEMORY_S: f32 = 4.0;

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub(super) fn run_bosses(
    (data, bosses, level): (Res<Data>, Res<Bosses>, Option<Res<CurrentLevel>>),
    timeline: Res<LocalTimeline>,
    time: Res<Time<Fixed>>,
    matches: Query<(&MatchState, Option<&MatchClock>)>,
    mut list: Query<(Entity, &mut Boss, &mut BossShow, &mut BossCrew)>,
    mut players: Query<Row>,
    mut dockers: Query<(Entity, &mut BossCrew), Without<Boss>>,
    mut damage: Query<&mut MessageSender<DamageTaken>>,
    mut deaths: MessageWriter<PlayerDied>,
    mut throws: MessageWriter<ThrowLaunched>,
    mut finished: MessageWriter<BossFinished>,
    mut commands: Commands,
) {
    // Everyone on a wire this tick, and the way it pulls them; the rest are let go below.
    let mut pulls: HashMap<Entity, Vec3> = HashMap::new();
    if let Some(level) = level.as_ref().filter(|_| !list.is_empty()) {
        let dt = data.tick_dt();
        let hz = (1.0 / time.timestep().as_secs_f32().max(1e-4)).round();
        let tick = timeline.tick().0;
        let m = matches.iter().next();
        let armed = m.is_none_or(|(m, _)| takes_damage(m.phase));
        let mode = m.map_or(MatchMode::Range, |(m, _)| m.mode);
        let clock = m.and_then(|(_, c)| c).map(|c| c.0).unwrap_or_default();
        let rules = data.rules.rulesets.get(mode);
        let radius = data.movement.capsule.radius;
        let world = &level.world;
        for (me, mut boss, mut show, mut crew) in &mut list {
            let Some(spec) = bosses.crews.get(&boss.crew) else { continue };
            let Ok((_, my_id, info, mv, v, ..)) = players.get(me) else { continue };
            let (my_id, team, feet, eye) = (my_id.0, info.team, mv.0.pos, mv.0.eye_pos());
            let (dead, share, attacker) = (v.health.dead, health_share(v), players.get(me).ok().and_then(|p| p.6.last_attacker));
            if dead {
                show.set_if_neq(BossShow { crew: show.crew, strikes: show.strikes, ..default() });
                boss.hook = Hook::default();
                boss.swing = None;
                continue;
            }
            let boss = &mut *boss;
            // ---- whom he can hit
            let foes: Vec<(Entity, Prey, bool)> = players
                .iter()
                .filter(|p| p.0 != me && !p.4.health.dead && hostile(team, p.2.team))
                .map(|p| {
                    let mv = &p.3.0;
                    let prey = Prey {
                        id: p.1.0,
                        feet: mv.pos,
                        height: vetf_sim::movement::body_height(&data.movement, mv.stance),
                        radius,
                        sliding: mv.stance == Stance::Slide,
                    };
                    (p.0, prey, attacker == Some(p.0))
                })
                .collect();
            let prey: Vec<Prey> = foes.iter().map(|f| f.1).collect();
            let entity = |id: u64| foes.iter().find(|f| f.1.id == id).map(|f| f.0);
            // ---- whom he is after: who he sees (the nearest; whoever shot him counts as half as far), else memory
            let reach = spec.swing.map_or(spec.hook.range_m, |s| s.reach_m.max(spec.hook.range_m));
            let seen = foes
                .iter()
                .filter(|(_, p, _)| p.chest().distance(eye) <= reach && world.line_of_sight(eye, p.chest()))
                .min_by(|a, b| {
                    let far = |f: &(Entity, Prey, bool)| f.1.feet.distance(feet) * if f.2 { 0.5 } else { 1.0 };
                    far(a).total_cmp(&far(b))
                });
            boss.target = match seen {
                Some((_, p, _)) => Some((p.id, p.feet, 0.0)),
                None => boss
                    .target
                    .map(|(id, at, s)| (id, at, s + dt))
                    .filter(|(id, _, s)| *s < MEMORY_S && foes.iter().any(|f| f.1.id == *id)),
            };
            if let Some(id) = boss.hook.finish {
                match prey.iter().find(|p| p.id == id) {
                    Some(p) => boss.target = Some((id, p.feet, 0.0)),
                    // They died another way: the order lapses.
                    None => boss.hook.finish = None,
                }
            }
            let target = boss.target.filter(|_| armed);
            let in_sight = target.filter(|t| t.2 == 0.0);
            // ---- down off the crane on his wire
            if boss.descending {
                let left = feet.y - boss.home.y;
                if left <= 0.15 || mv.0.since_ground < 0.02 && left < 1.0 {
                    boss.descending = false;
                } else {
                    let to = Vec3::new(boss.home.x - feet.x, 0.0, boss.home.z - feet.z);
                    pulls.insert(me, to.clamp_length_max(1.0) - Vec3::Y * spec.descend_mps.min(left / dt));
                }
            }
            // ---- the hook
            let free = !boss.descending && boss.strike.is_none();
            let aim = if free { in_sight.map(|t| t.0) } else { None };
            if free || boss.hook.busy() {
                for e in boss.hook.step(&spec.hook, world, feet, aim, &prey, dt) {
                    match e {
                        Event::Caught { victim } => {
                            let finishing = boss.hook.finish == Some(victim);
                            if let Some(ve) = entity(victim)
                                && !finishing
                                && let Ok((.., mut v, lo, mut sp)) = players.get_mut(ve)
                            {
                                let blow = Blow {
                                    zone: Zone::Torso,
                                    dmg: spec.hook.damage,
                                    from: eye,
                                    boss: me,
                                    cause: DeathCause::Hook,
                                };
                                hurt(&data, &rules, &blow, ve, (lo, &mut v, &mut sp), &mut damage, &mut deaths);
                            }
                        }
                        Event::Pull { victim, vel } => {
                            if let Some(ve) = entity(victim) {
                                pulls.insert(ve, vel);
                            }
                        }
                        Event::Dropped { victim } => {
                            if let Some(ve) = entity(victim)
                                && let Ok((.., mut v, _, _)) = players.get_mut(ve)
                            {
                                v.wounds.tag_slow_s = v.wounds.tag_slow_s.max(spec.hook.slow_s);
                            }
                        }
                        Event::Finished { victim } => {
                            if let Some(ve) = entity(victim) {
                                info!("the finishing hook has {victim}");
                                deaths.write(PlayerDied {
                                    victim: ve,
                                    killer: Some(me),
                                    zone: Some(Zone::Torso),
                                    cause: DeathCause::Hook,
                                });
                                finished.write(BossFinished { boss: me, player: victim });
                            }
                        }
                        Event::WindupStarted { .. } | Event::Thrown | Event::Missed => {}
                    }
                }
            }
            // ---- his fist
            boss.strike_wait = (boss.strike_wait - dt).max(0.0);
            let s = &spec.strike;
            let close = |p: &Prey| {
                let d = p.feet - feet;
                Vec3::new(d.x, 0.0, d.z).length() <= s.reach_m && d.y.abs() < 1.8
            };
            if let Some(t) = boss.strike {
                let t = t + dt;
                boss.strike = Some(t);
                if t >= s.windup_s {
                    boss.strike = None;
                    boss.strike_wait = s.every_s;
                    let face = target.map(|t| flat(t.1 - feet)).unwrap_or(Vec3::NEG_Z);
                    for (ve, p, _) in foes.iter().filter(|(_, p, _)| close(p)) {
                        let away = flat(p.feet - feet);
                        if away.dot(face) < 0.3 || !world.line_of_sight(eye, p.chest()) {
                            continue;
                        }
                        let Ok((_, _, _, mut mv, mut v, lo, mut sp)) = players.get_mut(*ve) else { continue };
                        knock(&mut mv.0, away * s.knock_mps + Vec3::Y * 1.5);
                        let blow =
                            Blow { zone: Zone::Torso, dmg: s.damage, from: eye, boss: me, cause: DeathCause::Hook };
                        hurt(&data, &rules, &blow, *ve, (lo, &mut v, &mut sp), &mut damage, &mut deaths);
                    }
                }
            } else if boss.strike_wait <= 0.0
                && !boss.hook.busy()
                && !boss.descending
                && boss.hook.finish.is_none()
                && in_sight.is_some_and(|t| prey.iter().any(|p| p.id == t.0 && close(p)))
            {
                boss.strike = Some(0.0);
                show.strikes = show.strikes.wrapping_add(1);
            }
            // ---- the crane
            if let Some(w) = &spec.swing {
                if let Some(run) = boss.swing {
                    let t = tick.saturating_sub(run.start_tick) as f32 * dt;
                    let pivot = run.pivot(&cranes::beams(&level.name, &clock, tick, 0.0, hz));
                    if let (Some(pivot), Some(pass)) = (pivot, w.pass(t)) {
                        for (id, dir) in hits(w, pivot, &run, t - dt, t, &prey) {
                            if boss.swing_hit.contains(&(id, pass)) {
                                continue;
                            }
                            boss.swing_hit.push((id, pass));
                            let Some(ve) = entity(id) else { continue };
                            let Ok((_, _, _, mut mv, mut v, lo, mut sp)) = players.get_mut(ve) else { continue };
                            knock(&mut mv.0, dir * w.knock_mps + Vec3::Y * w.lift_mps);
                            let from = w.hook_at(pivot, run.ground_y, run.dir(), t);
                            let blow =
                                Blow { zone: Zone::Torso, dmg: w.damage, from, boss: me, cause: DeathCause::Crane };
                            hurt(&data, &rules, &blow, ve, (lo, &mut v, &mut sp), &mut damage, &mut deaths);
                        }
                    }
                    if t >= w.total_s() || pivot.is_none() {
                        boss.swing = None;
                        boss.swing_hit.clear();
                        boss.swing_wait = w.every_s;
                    }
                } else {
                    boss.swing_wait = (boss.swing_wait - dt).max(0.0);
                    if boss.swing_wait <= 0.0
                        && boss.hook.finish.is_none()
                        && let Some((_, at, _)) = in_sight
                    {
                        // Where the crane will be when the hook comes by (it drives on its rails meanwhile).
                        let mid = tick + ((w.tell_s + w.pass_s * 0.5) * hz) as u32;
                        let then = cranes::beams(&level.name, &clock, mid, 0.0, hz);
                        let below = world.raycast(at + Vec3::Y * 0.3, Vec3::NEG_Y, 6.0).map_or(at, |(d, _)| {
                            at + Vec3::Y * (0.3 - d)
                        });
                        boss.swing = plan(w, world, &then, feet, below, tick);
                        if boss.swing.is_none() {
                            // No clear way to them from any beam: look again shortly.
                            boss.swing_wait = 0.5;
                        }
                    }
                }
            }
            // ---- half his health gone: drums, and his second spot
            boss.phase2 |= share < spec.phase2_at;
            boss.drum_wait = (boss.drum_wait - dt).max(0.0);
            if boss.phase2
                && boss.drum_wait <= 0.0
                && !boss.planted()
                && boss.hook.finish.is_none()
                && let Some((_, at, _)) = in_sight
                && let Some(l) = drum(&data, spec, world, my_id, feet, at, boss.drums, team)
            {
                boss.drum_wait = spec.drum.every_s;
                boss.drums = boss.drums.wrapping_add(1);
                show.strikes = show.strikes.wrapping_add(1);
                throws.write(l);
            }
            // ---- where he wants to be
            let down = boss
                .dockers
                .iter()
                .filter(|d| players.get(**d).map_or(true, |p| p.4.health.dead))
                .count();
            boss.hunting |= !boss.dockers.is_empty() && down >= spec.hunt_after;
            crew.goal = Some(match (boss.hunting, boss.target, boss.second.filter(|_| boss.phase2)) {
                (true, Some((_, at, _)), _) => (at, spec.hunt_m),
                (true, None, _) => {
                    let nearest = prey.iter().min_by(|a, b| {
                        a.feet.distance(feet).total_cmp(&b.feet.distance(feet))
                    });
                    nearest.map_or((boss.home, spec.hold_m), |p| (p.feet, spec.hunt_m))
                }
                (false, _, Some(second)) => (second, spec.hold_m),
                (false, _, None) => (boss.home, spec.hold_m),
            });
            crew.leash_m = (!boss.hunting).then_some(spec.leash_m);
            // ---- what everyone sees
            let hook = match boss.hook.phase {
                Phase::Ready => HookShow::Rest,
                Phase::Windup { .. } => HookShow::Windup,
                Phase::Fly { from, dir, .. } => match show.hook {
                    // (a homing hook turns: only now and then)
                    HookShow::Fly { dir: d, .. } if d.dot(dir) > 0.999 => show.hook,
                    _ => HookShow::Fly { from, dir },
                },
                Phase::Drag { victim, .. } => HookShow::Drag { victim },
                Phase::Reel { from, dir, left } => match show.hook {
                    HookShow::Reel { .. } => show.hook,
                    _ => HookShow::Reel { from, dir, dist: left },
                },
            };
            let next = BossShow { hook, swing: boss.swing, descending: boss.descending, ..*show };
            show.set_if_neq(next);
        }
    }
    // The pulls: on while the wire is, off the tick it lets go (his death or his going included).
    for (e, .., mut v, _, _) in &mut players {
        let want = pulls.get(&e).copied().filter(|_| !v.health.dead).unwrap_or(Vec3::ZERO);
        if v.wounds.drag != want {
            v.wounds.drag = want;
        }
    }
    // A raid's dead go after a while (their wrecks stay); a quest clears its own.
    let dt = data.tick_dt();
    let mut bury = |e: Entity, c: &mut BossCrew| {
        let raid = players.get(e).is_ok_and(|p| p.2.team == Some(vetf_sim::level::Team::C) && p.4.health.dead);
        if raid {
            c.dead_s += dt;
            if c.dead_s >= bosses.crews.values().map(|c| c.corpse_s).fold(0.0, f32::max) {
                commands.entity(e).despawn();
            }
        }
    };
    for (e, mut c) in &mut dockers {
        bury(e, &mut c);
    }
    for (e, _, _, mut c) in &mut list {
        bury(e, &mut c);
    }
}

fn flat(v: Vec3) -> Vec3 {
    Vec3::new(v.x, 0.0, v.z).normalize_or_zero()
}

/// An oil drum lobbed at `at`: a molotov's fire where it lands. None: out of its range, or no clear way up.
#[allow(clippy::too_many_arguments)]
fn drum(
    data: &GameData,
    spec: &CrewSpec,
    world: &vetf_sim::movement::collision::CollisionWorld,
    owner: u64,
    feet: Vec3,
    at: Vec3,
    n: u16,
    team: Option<vetf_sim::level::Team>,
) -> Option<ThrowLaunched> {
    let d = at - feet;
    let x = Vec2::new(d.x, d.z).length();
    if !(spec.drum.range_m.0..=spec.drum.range_m.1).contains(&x) {
        return None;
    }
    let origin = feet + Vec3::Y * 2.1 + flat(d) * 0.5;
    let lift = spec.drum.lift_deg.to_radians();
    let g = data.throwables.projectile.gravity;
    // The speed whose arc, at this lift, comes down on them.
    let rise = x * lift.tan() - (at.y - origin.y);
    let speed = (g * x * x / (2.0 * lift.cos().powi(2) * rise.max(0.1))).sqrt().min(spec.drum.speed_mps);
    let vel = flat(d) * (speed * lift.cos()) + Vec3::Y * (speed * lift.sin());
    if !clear(world, origin, origin + vel.normalize_or_zero() * 2.0, 0.3) {
        return None;
    }
    let launch = Launch { kind: ThrowKind::Molotov, seq: 40_000 + n, origin, vel, style: ThrowStyle::Overhand, charge: 0, team };
    Some(ThrowLaunched { owner, launch })
}

/// Before the bots think: a crew member's own place, where it has one.
fn set_goals(mut crew: Query<(&BossCrew, &mut BotGoal)>) {
    for (c, mut g) in &mut crew {
        if c.goal.is_some() {
            g.set_if_neq(BotGoal(c.goal));
        }
    }
}

/// After the bots thought: a boss's hands are his own (no gun, no items), he stands still and faces whom he is after
/// while he throws or strikes, and whoever strayed too far from its place walks back.
fn steer(
    data: Res<Data>,
    mut crew: Query<(&BossCrew, Option<&Boss>, &PlayerMove, &PlayerLook, &Vitals, &mut BotControl), With<Bot>>,
) {
    let dt = data.tick_dt();
    for (c, boss, mv, look, v, mut ctl) in &mut crew {
        if v.health.dead {
            continue;
        }
        let feet = mv.0.pos;
        if let Some(b) = boss {
            let f = &mut ctl.frame;
            let yaw = f.yaw;
            let (movement, pitch) = (f.movement, f.pitch);
            *f = vetf_sim::input::InputFrame { movement, yaw, pitch, ..default() };
            if let Some((_, at, _)) = b.target.filter(|_| b.planted() || b.hook.finish.is_some()) {
                let d = at + Vec3::Y * 1.1 - mv.0.eye_pos();
                let want = (-d.x).atan2(-d.z);
                let turn = (want - look.yaw + PI).rem_euclid(TAU) - PI;
                f.yaw = look.yaw + turn.clamp(-9.0 * dt, 9.0 * dt);
                f.pitch = d.y.atan2(Vec2::new(d.x, d.z).length()).clamp(-1.0, 1.0);
            }
            if b.planted() {
                f.movement = Vec2::ZERO;
                continue;
            }
        }
        if let Some(leash) = c.leash_m {
            let place = c.goal.map_or(c.home, |g| g.0);
            let back = place - feet;
            if Vec2::new(back.x, back.z).length() > leash {
                ctl.frame.movement = view_move(ctl.frame.yaw, flat(back));
            }
        }
    }
}
