//! Smoke grenades, molotovs and 40 mm grenades in a match (item 10b, playtest round 4 item I; the rules are
//! `vetf_sim::throwable` and `vetf_sim::grenade`, the look `render::throw_fx`).
//!
//! - **The host** ([`host_step`], in the host's resolve chain): flies every grenade the players throw (each
//!   [`ThrowLaunched`] from the authoritative simulation), pops the smokes, lights the fires, lets smoke put them
//!   out, and burns whoever stands in a fire: a pulse every `pulse_s` through the halo and health rules (the
//!   thrower and teammates too), with the usual damage indicator; a burn kill is the thrower's kill when the
//!   victim is their enemy (cause FIRE), else nobody's. It tells every client what happens ([`ThrowNews`]). Its
//!   [`HostThrows`] is what the test bots see smoke with. 40 mm grenades meet the players' bodies too, and their
//!   blast ([`blast_players`]) hurts whoever it sees (the shooter a share, teammates their share), with a hit marker
//!   for the shooter and the damage indicator for the hurt, and knocks them back. The shooter's own knock comes
//!   from their own step (predicted, `vetf_sim::grenade`), unless the grenade met a body: then the host knocks them.
//! - **Every client** (the host's own too): [`ThrowView`], the grenades in flight (the local player's own from the
//!   moment it leaves the hand, predicted along the same deterministic arc, then confirmed by the host), the smoke
//!   clouds and fires on their own clocks, and the bullet tunnels cut through the clouds by every shot this
//!   client sees. [`ThrowView::veiled`] is the smoke sight test for markers. Sounds: the throw, bounces, the pop,
//!   the burst, the fire's loop and the hiss of a fire put out.
//! - **The EMP and the corrosive gas** (throwables round, `vetf_sim::emp`, `vetf_sim::gas`): an EMP canister's pulse
//!   stuns whoever it reaches on the host ([`emp_stun`]: the stun on their wounds, the halo's regen held; no damage),
//!   and every client sees the pulse ([`EmpView`]). A gas canister's gas is filled on the host and sent cells and all
//!   ([`ThrowNews::Gas`]); the host corrodes whoever stands in it like fire (straight to health, cause GAS), every
//!   client keeps the cloud ([`GasView`]) and [`ThrowView::in_gas`] tells the view when it is inside. Bots walk out
//!   of it (`bots.rs`).

use crate::AppState;
use crate::config::{CurrentLevel, Data};
use crate::server::{ClientLinks, PlayerDied, ServerPlayer, hostile, send_to_every_client, takes_damage};
use crate::shared::LocalPlayerEvents;
use crate::sound::{Play, Sfx, cue};
use bevy::prelude::*;
use lightyear::prelude::*;
use std::collections::HashMap;
use vetf_net::*;
use vetf_sim::data::Ruleset;
use vetf_sim::gas::{GasCells, GasCloud, corrode};
use vetf_sim::grenade::{Body, blast_hit, reach};
use vetf_sim::level::{Level, Team};
use vetf_sim::throwable::{
    Burn, Fire, Flight, Launch, Projectile, Smoke, ThrowId, ThrowKind, ThrowWorld, ThrowablesFile, Tunnels, WorldEvent,
    burn, pulse_due, sight_blocked,
};

pub struct ThrowablesPlugin;

impl Plugin for ThrowablesPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<ThrowView>()
            .add_systems(OnEnter(AppState::InGame), reset_view)
            .add_systems(OnExit(AppState::InGame), reset_view)
            .add_systems(
                Update,
                (own_throws, receive_news, advance_view, cut_tunnels, play_sounds)
                    .chain()
                    .in_set(ThrowViewSystems)
                    .run_if(in_state(AppState::InGame)),
            );
    }
}

/// The view's update each frame (`render::throw_fx` draws it after).
#[derive(SystemSet, Debug, Clone, PartialEq, Eq, Hash)]
pub struct ThrowViewSystems;

/// The recap's word for burn damage (no gun: the death screen prints it as it is).
pub const MOLOTOV: &str = "molotov";
/// The recap's word for a 40 mm grenade's blast.
pub const GRENADE: &str = "grenade";
/// The recap's word for a thrown knife or a slash.
pub const KNIFE: &str = "knife";
/// The recap's word for corrosive gas.
pub const GAS: &str = "gas";

/// A body is in gas when its middle is: this high over its feet (m).
pub const GAS_BODY_Y_M: f32 = 0.9;

// ---------------------------------------------------------------------------------------------- the host

/// A grenade left a player's hand on the host this tick (`server::simulate_authoritative`).
#[derive(Message, Debug, Clone, Copy)]
pub struct ThrowLaunched {
    pub owner: u64,
    pub launch: Launch,
}

/// A knife slash landed on the host this tick (`server::simulate_authoritative`): who, from where, looking where.
#[derive(Message, Debug, Clone, Copy)]
pub struct KnifeSlashed {
    pub attacker: u64,
    pub team: Option<Team>,
    pub eye: Vec3,
    pub yaw: f32,
    pub pitch: f32,
}

/// The host's grenades, clouds and fires, and each player's burn clock.
#[derive(Resource, Default)]
pub struct HostThrows {
    pub world: ThrowWorld,
    /// Team captured by the host at launch, retained even if the thrower disconnects.
    teams: HashMap<ThrowId, Option<Team>>,
    burn: HashMap<Entity, f32>,
    /// Each player's corrosion clock (as `burn`'s, for gas).
    gas: HashMap<Entity, f32>,
    /// The level and match phase the world belongs to: a new map or phase (the lobby, a match starting or
    /// ending) clears it.
    key: Option<(String, Option<MatchPhase>)>,
    /// Bodies that are no players for the grenades and knives to meet (the gun range's grenade-yard dummies,
    /// `range::host`), set before this tick's step.
    pub dummies: Vec<Body>,
    /// This tick's 40 mm grenade blasts, EMP pulses and knives that met a dummy (thrower's id and where), for the
    /// grenade yard.
    pub tick_blasts: Vec<(ThrowId, Vec3)>,
    pub tick_pulses: Vec<(ThrowId, Vec3)>,
    pub tick_knives: Vec<(ThrowId, u64, Vec3)>,
}

impl HostThrows {
    /// Whether smoke hides `b` from `a` (the bots' sight).
    pub fn sight_blocked(&self, data: &ThrowablesFile, dt: f32, a: Vec3, b: Vec3) -> bool {
        self.world.sight_blocked(data, dt, a, b)
    }
}

/// A player as the host's throwables see them (their look: where a slash meets their hitboxes).
type ThrowTarget<'a> = (
    Entity,
    &'a PlayerId,
    &'a PlayerInfo,
    &'a PlayerLoadout,
    &'a mut Vitals,
    &'a mut PlayerMove,
    &'a mut PlayerItems,
    &'a mut ServerPlayer,
    Option<&'a PlayerLook>,
);

/// One host tick of throwables, after the shot claims and before the deaths are handled.
#[allow(clippy::type_complexity, clippy::too_many_arguments)]
pub(crate) fn host_step(
    editor: Option<Res<crate::build_editor::EditorActive>>,
    data: Res<Data>,
    level: Option<Res<CurrentLevel>>,
    time: Res<Time>,
    mut host: ResMut<HostThrows>,
    mut launched: MessageReader<ThrowLaunched>,
    mut slashes: MessageReader<KnifeSlashed>,
    mut pickups: ResMut<crate::interact::HostPickups>,
    mut players: Query<ThrowTarget>,
    matches: Query<&MatchState>,
    mut news: ClientLinks<ThrowNews>,
    mut damage: Query<&mut MessageSender<DamageTaken>>,
    mut confirms: Query<&mut MessageSender<HitConfirm>>,
    mut deaths: MessageWriter<PlayerDied>,
) {
    if editor.is_some_and(|e| e.0) {
        launched.clear();
        slashes.clear();
        return;
    }
    let Some(level) = level else {
        launched.clear();
        slashes.clear();
        return;
    };
    let m = matches.iter().next();
    let key = (level.name.clone(), m.map(|m| m.phase));
    if host.key.as_ref() != Some(&key) {
        if host.key.is_some() {
            send_to_every_client(&mut news, ThrowNews::Clear);
        }
        host.world.clear();
        host.teams.clear();
        host.burn.clear();
        host.gas.clear();
        host.key = Some(key);
    }
    let t = &data.throwables;
    let dt = data.tick_dt();
    host.tick_blasts.clear();
    host.tick_pulses.clear();
    host.tick_knives.clear();
    for l in launched.read() {
        // This internal event came from the authoritative player tick, which captured its team.
        let launch = l.launch;
        let id = host.world.throw(l.owner, &launch);
        host.teams.insert(id, launch.team);
        send_to_every_client(&mut news, ThrowNews::Thrown { id, launch });
    }
    // 40 mm grenades and knives meet the living players' bodies.
    let bodies: Vec<Body> = players
        .iter()
        .filter(|(_, _, _, _, v, ..)| !v.health.dead)
        .map(|(_, id, _, _, _, mv, ..)| Body::of(&data, id.0, &mv.0))
        .chain(host.dummies.iter().copied())
        .collect();
    let mut blasts = Vec::new();
    let mut settled = Vec::new();
    let mut knives = Vec::new();
    let mut pulses = Vec::new();
    for e in host.world.step_among(t, &level, dt, &bodies) {
        match e {
            WorldEvent::Burst { id, kind: ThrowKind::Emp, at } => {
                let team = host.teams.remove(&id).flatten();
                send_to_every_client(&mut news, ThrowNews::Burst { id, kind: ThrowKind::Emp, at, team });
                pulses.push((id, at, team));
                host.tick_pulses.push((id, at));
            }
            WorldEvent::Burst { id, kind: ThrowKind::Gas, at } => {
                // Every client gets the cells as filled here, with the level and its doors as they are now.
                let team = host.teams.remove(&id).flatten();
                let cells = host
                    .world
                    .gases
                    .iter()
                    .find(|g| g.id == id)
                    .map(|g| GasCells::encode(&g.cells))
                    .unwrap_or_default();
                send_to_every_client(&mut news, ThrowNews::Gas { id, at, team, cells });
            }
            WorldEvent::SpikeLanded { id, at, tip } => {
                // A link spike came to rest: it stands or lies there to be picked up (`interact.rs`).
                host.teams.remove(&id);
                send_to_every_client(&mut news, ThrowNews::Burst { id, kind: ThrowKind::Knife, at, team: None });
                let yaw = (id.seq as f32 * 2.399).rem_euclid(std::f32::consts::TAU);
                pickups.landed.push((vetf_sim::interact::PickupKind::Knife, at, yaw, tip));
            }
            WorldEvent::Burst { id, kind, at } => {
                let team = host.teams.remove(&id).flatten();
                send_to_every_client(&mut news, ThrowNews::Burst { id, kind, at, team });
            }
            WorldEvent::KnifeHit { id, body, at } => {
                let team = host.teams.get(&id).copied().flatten();
                if host.dummies.iter().any(|d| d.id == body) {
                    host.tick_knives.push((id, body, at));
                }
                knives.push((Some(id), Stab { thrower: id.owner, team, victim: body, at, slash: None }));
            }
            WorldEvent::Blast { id, at, struck } => {
                let team = host.teams.remove(&id).flatten();
                send_to_every_client(&mut news, ThrowNews::Burst { id, kind: ThrowKind::Grenade, at, team });
                blasts.push(Blast { id, at, team, on_body: struck.is_some() });
                host.tick_blasts.push((id, at));
                if struck.is_some() {
                    settled.push(id);
                }
            }
            // A dud off a body: its shooter's predicted blast never comes.
            WorldEvent::Struck { id, .. } => settled.push(id),
            WorldEvent::Doused { id, .. } => send_to_every_client(&mut news, ThrowNews::Doused { id }),
            WorldEvent::Lost { id } => {
                host.teams.remove(&id);
            }
            WorldEvent::Bounced { .. } => {}
        }
    }
    // A grenade that met a body went off (or became a dud) before its shooter's own step expected it: that blast is
    // forgotten (the shooter's prediction is corrected), and the host knocks them itself below.
    for id in settled {
        if let Some((.., mut items, _, _)) = players.iter_mut().find(|(_, pid, ..)| pid.0 == id.owner) {
            items.0.gl.forget(id.seq);
        }
    }

    // Damage: only while shots hurt (not in the lobby, nor once the match is over).
    let hurts = m.is_none_or(|m| takes_damage(m.phase));
    let rules = m.map_or(Ruleset::FULL, |m| m.rules);
    let now = time.elapsed_secs_f64();
    let owners: HashMap<u64, (Entity, Option<Team>)> =
        players.iter().map(|(e, id, info, ..)| (id.0, (e, info.team))).collect();
    let links: HashMap<Entity, Entity> = players.iter().map(|(e, .., sp, _)| (e, sp.link)).collect();
    let ctx = BlastCtx { data: &data, level: &level, rules, hurts, now, owners: &owners };
    for b in &blasts {
        blast_players(&ctx, b, &mut players, &mut damage, &mut confirms, &links, &mut deaths);
    }
    // EMP pulses stun whoever they reach (no damage, so in the lobby too; not under spawn protection).
    for (id, at, team) in pulses {
        let friendly = |p: u64| p == id.owner || owners.get(&p).is_some_and(|(_, their)| !hostile(team, *their));
        for h in vetf_sim::emp::emp_hits(&t.emp, &level.world, at, &bodies, friendly) {
            if let Some((.., mut v, _, _, _, _)) = players.iter_mut().find(|p| p.1.0 == h.id)
                && !v.health.dead
                && v.protected_s <= 0.0
            {
                emp_stun(&mut v, h.power, h.stun_s);
            }
        }
    }
    // Knife slashes: the first enemy hitbox in reach of each (the host sees everyone where they are now).
    for s in slashes.read() {
        let targets: Vec<(u64, vetf_sim::hitbox::Pose)> = players
            .iter()
            .filter(|(_, id, info, _, v, ..)| id.0 != s.attacker && !v.health.dead && hostile(s.team, info.team))
            .map(|(_, id, _, lo, _, mv, _, _, look)| {
                let yaw = look.map_or(0.0, |l| l.yaw);
                (id.0, vetf_sim::hitbox::Pose::new(mv.0.pos, yaw, mv.0.stance).with_body(lo.0.body(&data)))
            })
            .collect();
        if let Some((victim, zone, _)) =
            vetf_sim::throwable::slash_target(&data, &level, s.eye, s.yaw, s.pitch, &targets)
        {
            let at = s.eye + vetf_sim::input::view_dir(s.yaw, s.pitch) * 1.0;
            knives.push((None, Stab { thrower: s.attacker, team: s.team, victim, at, slash: Some(zone) }));
        }
    }
    for (thrown, k) in &knives {
        let cut_s = stab_player(&ctx, k, &mut players, &mut damage, &mut confirms, &links, &mut deaths);
        let Some(id) = *thrown else { continue };
        // A thrown spike that cut their link stands in them until it is back; else it drops off.
        if cut_s > 0.0
            && let Some(p) = players.iter().find(|p| p.1.0 == k.victim)
        {
            host.world.stick(id, p.5.0.pos, vetf_sim::weapon::secs_to_ticks(cut_s, data.net.tick_hz));
        }
        send_to_every_client(&mut news, ThrowNews::KnifeHit { id, victim: k.victim, at: k.at, stuck_s: cut_s });
    }
    let (fd, gd) = (t.molotov.damage, t.gas.damage);
    let HostThrows { world, burn: clocks, gas: gas_clocks, .. } = &mut *host;
    let mut dealt = Vec::new();
    for (e, id, info, lo, mut v, mv, _, mut sp, _) in &mut players {
        let open = hurts && !v.health.dead && v.protected_s <= 0.0;
        let fire = open.then(|| world.fire_under(t, dt, mv.0.pos).copied()).flatten();
        // Out of the fire (the gas) the clock resets, so stepping back in burns (corrodes) at once.
        let burn_due = pulse_due(clocks.entry(e).or_insert(0.0), fire.is_some(), fd.pulse_s, dt);
        let gas = open.then(|| world.gas_at(t, dt, mv.0.pos + Vec3::Y * GAS_BODY_Y_M).map(|g| (g.id, g.at))).flatten();
        let gas_due = pulse_due(gas_clocks.entry(e).or_insert(0.0), gas.is_some(), gd.pulse_s, dt);
        // What hurt them this tick: the source, where from, the zone, what it did, the recap's word and the cause.
        let mut hurt: Vec<(ThrowId, Vec3, vetf_sim::Zone, Burn, &'static str, DeathCause)> = Vec::new();
        if let Some(fire) = fire.filter(|_| burn_due) {
            let spec = lo.0.halo;
            let Vitals { health, halo, wounds, .. } = &mut *v;
            let b = burn(&fd, &data.weapons.spill_to_torso, &spec, halo, health);
            wounds.sync(health, &rules);
            hurt.push((fire.id, fire.at, fd.zone, b, MOLOTOV, DeathCause::Fire));
        }
        if let Some((gid, gat)) = gas.filter(|_| gas_due && !v.health.dead) {
            // Straight to health: the halo neither soaks it nor waits to regen for it.
            let Vitals { health, wounds, .. } = &mut *v;
            let b = corrode(&gd, &data.weapons.spill_to_torso, health);
            wounds.sync(health, &rules);
            hurt.push((gid, gat, gd.zone, b, GAS, DeathCause::Gas));
        }
        for (src, from, zone, b, weapon, cause) in hurt {
            // The thrower's enemies are hurt on the thrower's account (the kill, an assist); their own side and
            // themselves on nobody's.
            let thrower = owners.get(&src.owner).map(|o| o.0);
            let enemy_thrower =
                owners.get(&src.owner).filter(|(te, team)| *te != e && hostile(*team, info.team)).map(|o| o.0);
            if let Some(te) = enemy_thrower {
                sp.last_attacker = Some(te);
            }
            let hit = Hit {
                shooter: src.owner,
                victim: id.0,
                victim_life: sp.life.number,
                weapon,
                zone,
                shield: b.absorbed,
                health: b.to_hp,
                range_m: 0.0,
                from,
                at_s: now,
            };
            if thrower.is_some() {
                sp.life.took(&hit);
            }
            if let Some(te) = enemy_thrower {
                dealt.push((te, hit));
                // The thrower sees their fire (gas) hurt an enemy: a hit marker for every pulse, on the body.
                if let Some(mut s) = links.get(&te).and_then(|l| confirms.get_mut(*l).ok()) {
                    let kind = if b.died {
                        HitKind::Kill
                    } else if b.absorbed > 0.0 && b.to_hp <= 0.0 {
                        HitKind::Shield
                    } else {
                        HitKind::Health
                    };
                    let point = mv.0.pos + Vec3::Y * if cause == DeathCause::Gas { GAS_BODY_Y_M } else { 0.3 };
                    s.send::<ReliableChannel>(HitConfirm {
                        victim: id.0,
                        zone,
                        kind,
                        shield_broke: b.shield_broke,
                        seq: u32::MAX,
                        point,
                        pellets: 1,
                        tier: HitConfirm::shield_tier(lo.0.halo.tiers[zone], b.absorbed),
                    });
                }
            }
            if let Ok(mut s) = damage.get_mut(sp.link) {
                s.send::<ReliableChannel>(DamageTaken { from, zone, shield: b.absorbed > 0.0 });
            }
            if b.died {
                deaths.write(PlayerDied { victim: e, killer: enemy_thrower, zone: Some(zone), cause });
            }
        }
    }
    for (te, hit) in dealt {
        if let Ok((.., v, _, _, mut tsp, _)) = players.get_mut(te) {
            tsp.life.dealt(&hit);
            tsp.recap_due |= v.health.dead;
        }
    }
    clocks.retain(|e, _| players.contains(*e));
    gas_clocks.retain(|e, _| players.contains(*e));
}

/// An EMP pulse of `power` that stuns for `stun_s` on a robot (the host's): the stun on its wounds (the movement and
/// the client's look follow from it), and its halo's regen held until the stun is over; the shield it has stays.
pub fn emp_stun(v: &mut Vitals, power: f32, stun_s: f32) {
    v.wounds.jam(power, stun_s);
    v.halo.regen_wait_s = v.halo.regen_wait_s.max(stun_s);
}

/// A knife that met a player this tick: thrown, or a slash.
#[derive(Debug, Clone, Copy)]
struct Stab {
    thrower: u64,
    /// The thrower's team when they threw it.
    team: Option<Team>,
    victim: u64,
    /// Where it met them.
    at: Vec3,
    /// A slash, and the zone it met (a thrown knife's zone comes from the height it met the body at).
    slash: Option<vetf_sim::Zone>,
}

/// A knife on a player: an enemy takes the knife's damage (`throwables.ron` `knife.damage`, or `knife.slash.damage`
/// for a slash) on the zone it met, through that arc first like a blast; the thrower gets the hit marker and the kill
/// (cause KNIFE). A teammate or the thrower takes nothing, nor anyone while shots do not hurt or under spawn protection.
/// A spike that got past the shield and hurt a body that lives on cuts its link for a moment (`knife.link_cut`): how
/// long (s), 0 when it did not.
#[allow(clippy::too_many_arguments)]
fn stab_player(
    c: &BlastCtx,
    k: &Stab,
    players: &mut Query<ThrowTarget>,
    damage: &mut Query<&mut MessageSender<DamageTaken>>,
    confirms: &mut Query<&mut MessageSender<HitConfirm>>,
    links: &HashMap<Entity, Entity>,
    deaths: &mut MessageWriter<PlayerDied>,
) -> f32 {
    let knife = &c.data.throwables.knife;
    let thrower = c.owners.get(&k.thrower).map(|o| o.0);
    // The damage indicator points at the thrower.
    let from = players.iter().find(|p| p.1.0 == k.thrower).map_or(k.at, |p| p.5.0.eye_pos());
    let Some((e, id, info, lo, mut v, mv, _, mut sp, _)) = players.iter_mut().find(|p| p.1.0 == k.victim) else {
        return 0.0;
    };
    if !c.hurts || v.health.dead || v.protected_s > 0.0 || id.0 == k.thrower || !hostile(k.team, info.team) {
        return 0.0;
    }
    let (zone, dmg) = match k.slash {
        Some(zone) => (zone, knife.slash.damage[zone]),
        None => {
            let zone = vetf_sim::hitbox::zone_at_height_on(c.data, lo.0.body(c.data), mv.0.stance, k.at.y - mv.0.pos.y);
            (zone, knife.damage[zone])
        }
    };
    let spec = lo.0.halo;
    let Vitals { health, halo, wounds, .. } = &mut *v;
    let out = blast_hit(zone, dmg, &c.data.weapons.spill_to_torso, &spec, halo, health);
    wounds.sync(health, &c.rules);
    if out.to_hp > 0.0 {
        wounds.tag_slow_s = c.data.combat.wounded.tag_slow_s;
    }
    let cut = &knife.link_cut;
    let cut_s = match (out.to_hp > 0.0 && !out.died, k.slash) {
        (false, _) => 0.0,
        (true, Some(_)) => cut.stab_s,
        (true, None) => cut.thrown_s,
    };
    if cut_s > 0.0 {
        emp_stun(&mut v, cut.power, cut_s);
    }
    sp.last_attacker = thrower;
    let hit = Hit {
        shooter: k.thrower,
        victim: id.0,
        victim_life: sp.life.number,
        weapon: KNIFE,
        zone,
        shield: out.absorbed,
        health: out.to_hp,
        range_m: 0.0,
        from,
        at_s: c.now,
    };
    sp.life.took(&hit);
    if let Ok(mut s) = damage.get_mut(sp.link) {
        s.send::<ReliableChannel>(DamageTaken { from, zone, shield: out.absorbed > 0.0 });
    }
    if out.died {
        deaths.write(PlayerDied { victim: e, killer: thrower, zone: Some(zone), cause: DeathCause::Knife });
    }
    let kind = if out.died {
        HitKind::Kill
    } else if out.absorbed > 0.0 && out.to_hp <= 0.0 {
        HitKind::Shield
    } else {
        HitKind::Health
    };
    let confirm = HitConfirm {
        victim: id.0,
        zone,
        kind,
        shield_broke: out.shield_broke,
        seq: u32::MAX,
        point: k.at,
        pellets: 1,
        tier: HitConfirm::shield_tier(spec.tiers[zone], out.absorbed),
    };
    if let Some(t) = thrower {
        if let Some(mut s) = links.get(&t).and_then(|l| confirms.get_mut(*l).ok()) {
            s.send::<ReliableChannel>(confirm);
        }
        if let Ok((.., v, _, _, mut tsp, _)) = players.get_mut(t) {
            tsp.life.dealt(&hit);
            tsp.recap_due |= v.health.dead;
        }
    }
    cut_s
}

/// A 40 mm grenade that went off this tick.
#[derive(Debug, Clone, Copy)]
struct Blast {
    id: ThrowId,
    at: Vec3,
    /// The shooter's team when they fired it.
    team: Option<Team>,
    /// It went off on a player's body (the shooter's own step did not expect it then).
    on_body: bool,
}

/// What every blast this tick shares.
struct BlastCtx<'a> {
    data: &'a vetf_sim::GameData,
    level: &'a Level,
    rules: Ruleset,
    /// Damage counts (a live match); the knock always does.
    hurts: bool,
    now: f64,
    /// Every player's entity and team, by id.
    owners: &'a HashMap<u64, (Entity, Option<Team>)>,
}

/// How much of a blast's damage a player takes: the shooter `self_mult`, an enemy all of it, anyone else (a
/// teammate) `team_mult`.
pub fn blast_share(b: &vetf_sim::grenade::BlastSpec, own: bool, enemy: bool) -> f32 {
    if own {
        b.self_mult
    } else if enemy {
        1.0
    } else {
        b.team_mult
    }
}

/// One grenade's blast: everyone it sees within its radius is knocked back and, while shots hurt, takes its damage
/// (their share of it) through the halo. The shooter's own knock is their own step's, unless it went off on a body.
/// The shooter gets a hit marker for each enemy hurt and the kill of an enemy it kills (cause GRENADE); the hurt get
/// the damage indicator from the blast.
#[allow(clippy::too_many_arguments)]
fn blast_players(
    c: &BlastCtx,
    blast: &Blast,
    players: &mut Query<ThrowTarget>,
    damage: &mut Query<&mut MessageSender<DamageTaken>>,
    confirms: &mut Query<&mut MessageSender<HitConfirm>>,
    links: &HashMap<Entity, Entity>,
    deaths: &mut MessageWriter<PlayerDied>,
) {
    let b = &c.data.throwables.grenade.blast;
    let shooter = c.owners.get(&blast.id.owner).map(|o| o.0);
    let mut dealt = Vec::new();
    for (e, id, info, lo, mut v, mut mv, _, mut sp, _) in players.iter_mut() {
        if v.health.dead {
            continue;
        }
        let own = id.0 == blast.id.owner;
        let Some(r) = reach(b, &c.level.world, blast.at, &Body::of(c.data, id.0, &mv.0)) else { continue };
        let protected = v.protected_s > 0.0;
        if own {
            if blast.on_body {
                vetf_sim::movement::knock(&mut mv.0, r.knock * b.self_knock_mult);
            }
        } else if !protected {
            vetf_sim::movement::knock(&mut mv.0, r.knock);
        }
        if !c.hurts || protected {
            continue;
        }
        let enemy = !own && hostile(blast.team, info.team);
        let dmg = r.damage * blast_share(b, own, enemy);
        if dmg <= 0.0 {
            continue;
        }
        let spec = lo.0.halo;
        let Vitals { health, halo, wounds, .. } = &mut *v;
        let out = blast_hit(b.zone, dmg, &c.data.weapons.spill_to_torso, &spec, halo, health);
        wounds.sync(health, &c.rules);
        if out.to_hp > 0.0 && !own {
            wounds.tag_slow_s = c.data.combat.wounded.tag_slow_s;
        }
        let killer = shooter.filter(|_| enemy);
        if killer.is_some() {
            sp.last_attacker = killer;
        }
        let hit = Hit {
            shooter: blast.id.owner,
            victim: id.0,
            victim_life: sp.life.number,
            weapon: GRENADE,
            zone: b.zone,
            shield: out.absorbed,
            health: out.to_hp,
            range_m: r.dist_m,
            from: blast.at,
            at_s: c.now,
        };
        if shooter.is_some() {
            sp.life.took(&hit);
        }
        if let Ok(mut s) = damage.get_mut(sp.link) {
            s.send::<ReliableChannel>(DamageTaken { from: blast.at, zone: b.zone, shield: out.absorbed > 0.0 });
        }
        if out.died {
            deaths.write(PlayerDied { victim: e, killer, zone: Some(b.zone), cause: DeathCause::Blast });
        }
        if let Some(k) = killer {
            let kind = if out.died {
                HitKind::Kill
            } else if out.absorbed > 0.0 && out.to_hp <= 0.0 {
                HitKind::Shield
            } else {
                HitKind::Health
            };
            let confirm = HitConfirm {
                victim: id.0,
                zone: b.zone,
                kind,
                shield_broke: out.shield_broke,
                seq: u32::MAX,
                point: Body::of(c.data, id.0, &mv.0).centre(),
                pellets: 1,
                tier: HitConfirm::shield_tier(spec.tiers[b.zone], out.absorbed),
            };
            dealt.push((k, hit, confirm));
        }
    }
    for (k, hit, confirm) in dealt {
        if let Some(mut s) = links.get(&k).and_then(|l| confirms.get_mut(*l).ok()) {
            s.send::<ReliableChannel>(confirm);
        }
        if let Ok((.., v, _, _, mut ksp, _)) = players.get_mut(k) {
            ksp.life.dealt(&hit);
            ksp.recap_due |= v.health.dead;
        }
    }
}

// ---------------------------------------------------------------------------------------------- the view

/// A grenade in flight as this client sees it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Flying {
    pub p: Projectile,
    /// How it was thrown (ours: as we predicted it).
    pub launch: Launch,
    /// Where it was one step back (it is drawn between the two).
    pub prev: Vec3,
    /// Our own throw, flown before the host's word.
    pub predicted: bool,
    /// The host has said it was thrown.
    pub confirmed: bool,
    /// It went off on our clock: it waits there for the host's burst.
    pub landed: bool,
    /// Steps it has waited (for the host's confirmation, or for its burst).
    pub waited: u32,
    /// A link spike standing in a body.
    pub stuck: Option<StuckIn>,
}

/// The body a link spike stands in as this client sees it: it rides along until its time is up, then falls.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct StuckIn {
    pub victim: u64,
    pub left_s: f32,
    /// Its place and its point's direction in the body's own frame, taken when it is first drawn there.
    pub at: Option<(Vec3, Vec3)>,
    /// The point's direction now.
    pub tip: Vec3,
}

/// A smoke cloud and the bullet lines through it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SmokeView {
    pub smoke: Smoke,
    pub tunnels: Tunnels,
    pub team: Option<Team>,
}

/// A fire, and its sound.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FireView {
    pub fire: Fire,
    /// Seconds since smoke put it out (the flames die away), `None` while it burns.
    pub doused_s: Option<f32>,
    pub voice: Option<Entity>,
}

/// A 40 mm grenade's blast as this client sees it: where, and how long ago (s; its fire, smoke and flash in
/// `render::throw_fx` play out over this).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BlastView {
    pub id: ThrowId,
    pub at: Vec3,
    pub age_s: f32,
}

/// A blast's look is over by then (s): it is forgotten.
pub const BLAST_KEEP_S: f32 = 4.0;

/// An EMP pulse as this client sees it: where, and how long ago (s; `render::throw_fx` plays its look over this).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct EmpView {
    pub id: ThrowId,
    pub at: Vec3,
    pub age_s: f32,
}

/// An EMP pulse's look is over by then (s): its zaps linger on the ground after the pulse (`throwable_fx.ron` `emp`).
pub const EMP_KEEP_S: f32 = 3.0;

/// A gas cloud (its cells as the host filled them) and the thrower's team.
#[derive(Debug, Clone, PartialEq)]
pub struct GasView {
    pub cloud: GasCloud,
    pub team: Option<Team>,
}

/// Something to hear.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ThrowSound {
    Bounce(Vec3),
    Burst(ThrowId, ThrowKind, Vec3),
    Doused(Vec3),
    /// A thrown knife met a player.
    KnifeHit(Vec3),
}

/// Unconfirmed own throws and grenades that went off on our clock wait this long for the host (s).
const WAIT_S: f32 = 2.0;
/// A predicted throw this far off the host's (launch point plus velocity, m and m/s) is put on the host's arc.
const CORRECT_M: f32 = 0.05;

/// Every grenade, cloud and fire this client knows of.
#[derive(Resource, Default)]
pub struct ThrowView {
    pub flying: Vec<Flying>,
    pub smokes: Vec<SmokeView>,
    pub fires: Vec<FireView>,
    pub blasts: Vec<BlastView>,
    pub emps: Vec<EmpView>,
    pub gases: Vec<GasView>,
    /// The view's clock (s): bullet tunnels age on it.
    pub now_s: f32,
    /// Frame time not yet stepped.
    acc: f32,
    /// Sounds to start, and fire loops to stop.
    pub sounds: Vec<ThrowSound>,
    pub stop: Vec<Entity>,
}

impl ThrowView {
    /// How far between its last two steps a grenade is drawn (0..1).
    pub fn blend(&self, dt: f32) -> f32 {
        (self.acc / dt.max(1e-6)).clamp(0.0, 1.0)
    }

    /// Whether smoke hides `b` from `a` (markers). Bullet tunnels do not count.
    pub fn veiled(&self, data: &ThrowablesFile, dt: f32, a: Vec3, b: Vec3) -> bool {
        self.smokes.iter().any(|s| sight_blocked(std::slice::from_ref(&s.smoke), data, dt, a, b))
    }

    /// Whether `p` (a view's eye) is in gas thick enough to impair it.
    pub fn in_gas(&self, data: &ThrowablesFile, dt: f32, p: Vec3) -> bool {
        self.gases.iter().any(|g| g.cloud.contains(&data.gas, dt, p))
    }

    /// Our own throw left the hand: it flies at once (`owner`: our player id).
    pub fn own_launch(&mut self, owner: u64, l: &Launch) {
        let id = ThrowId { owner, seq: l.seq };
        if self.flying.iter().any(|f| f.p.id == id) {
            return;
        }
        let p = Projectile::new(id, l);
        self.flying.push(Flying {
            p,
            launch: *l,
            prev: p.pos,
            predicted: true,
            confirmed: false,
            landed: false,
            waited: 0,
            stuck: None,
        });
    }

    /// The host's word.
    pub fn apply(&mut self, news: ThrowNews, data: &ThrowablesFile, level: &Level, dt: f32) {
        match news {
            ThrowNews::Thrown { id, launch } => {
                if let Some(f) = self.flying.iter_mut().find(|f| f.p.id == id) {
                    f.confirmed = true;
                    // Our prediction left from elsewhere or otherwise (a correction): fly the host's throw to the
                    // same age.
                    let off = launch.origin.distance(f.launch.origin) + launch.vel.distance(f.launch.vel);
                    if off > CORRECT_M || launch.charge != f.launch.charge || launch.style != f.launch.style {
                        let age = f.p.age;
                        let mut p = Projectile::new(id, &launch);
                        let mut landed = false;
                        for _ in 0..age {
                            if !matches!(p.step(data, level, dt), Flight::Flying | Flight::Bounced { .. }) {
                                landed = true;
                                break;
                            }
                        }
                        f.p = p;
                        f.prev = p.pos;
                        f.launch = launch;
                        f.landed = landed;
                        f.waited = 0;
                    }
                    f.launch.team = launch.team;
                } else {
                    let p = Projectile::new(id, &launch);
                    self.flying.push(Flying {
                        p,
                        launch,
                        prev: p.pos,
                        predicted: false,
                        confirmed: true,
                        landed: false,
                        waited: 0,
                        stuck: None,
                    });
                }
            }
            ThrowNews::KnifeHit { id, victim, at, stuck_s } => {
                // It stands in them for `stuck_s`, or drops off: the host's resting point (its pick-up) comes with its
                // `Burst`.
                if let Some(f) = self.flying.iter_mut().find(|f| f.p.id == id) {
                    let tip = f.p.vel.try_normalize().unwrap_or(f.launch.vel.normalize_or(Vec3::NEG_Z));
                    f.stuck = (stuck_s > 0.0).then_some(StuckIn { victim, left_s: stuck_s, at: None, tip });
                    f.p.pos = at;
                    f.p.vel = Vec3::ZERO;
                    f.p.struck = Some(victim);
                    f.landed = true;
                    f.waited = 0;
                }
                self.sounds.push(ThrowSound::KnifeHit(at));
            }
            ThrowNews::Burst { id, kind, at, team } => {
                self.flying.retain(|f| f.p.id != id);
                match kind {
                    ThrowKind::Smoke => {
                        if !self.smokes.iter().any(|s| s.smoke.id == id) {
                            self.smokes.push(SmokeView {
                                smoke: Smoke::new(id, at),
                                tunnels: Tunnels::default(),
                                team,
                            });
                        }
                    }
                    ThrowKind::Molotov => {
                        if !self.fires.iter().any(|f| f.fire.id == id) {
                            self.fires.push(FireView { fire: Fire::new(id, at), doused_s: None, voice: None });
                        }
                    }
                    ThrowKind::Grenade => {
                        if !self.blasts.iter().any(|b| b.id == id) {
                            self.blasts.push(BlastView { id, at, age_s: 0.0 });
                        }
                    }
                    ThrowKind::Emp => {
                        if !self.emps.iter().any(|e| e.id == id) {
                            self.emps.push(EmpView { id, at, age_s: 0.0 });
                        }
                    }
                    // A knife lies there now: its pick-up (`interact.rs`) draws it. Gas comes as `Gas`, cells and all.
                    ThrowKind::Knife | ThrowKind::Gas => {}
                }
                self.sounds.push(ThrowSound::Burst(id, kind, at));
            }
            ThrowNews::Gas { id, at, team, cells } => {
                self.flying.retain(|f| f.p.id != id);
                if !self.gases.iter().any(|g| g.cloud.id == id) {
                    self.gases.push(GasView { cloud: GasCloud::new(&data.gas, id, at, cells.decode()), team });
                }
                self.sounds.push(ThrowSound::Burst(id, ThrowKind::Gas, at));
            }
            ThrowNews::Doused { id } => {
                if let Some(f) = self.fires.iter_mut().find(|f| f.fire.id == id && f.doused_s.is_none()) {
                    f.doused_s = Some(0.0);
                    self.stop.extend(f.voice.take());
                    self.sounds.push(ThrowSound::Doused(f.fire.at));
                }
            }
            ThrowNews::Clear => self.clear(),
        }
    }

    /// Forget everything (stopping the fire loops).
    pub fn clear(&mut self) {
        self.stop.extend(self.fires.iter().filter_map(|f| f.voice));
        self.flying.clear();
        self.smokes.clear();
        self.fires.clear();
        self.blasts.clear();
        self.emps.clear();
        self.gases.clear();
        self.sounds.clear();
    }

    /// Step the grenades and age the areas by `elapsed_s` of frame time, in whole ticks of `dt`.
    pub fn advance(&mut self, data: &ThrowablesFile, level: &Level, dt: f32, fade_s: f32, elapsed_s: f32) {
        self.now_s += elapsed_s;
        for b in &mut self.blasts {
            b.age_s += elapsed_s;
        }
        self.blasts.retain(|b| b.age_s < BLAST_KEEP_S);
        for e in &mut self.emps {
            e.age_s += elapsed_s;
        }
        self.emps.retain(|e| e.age_s < EMP_KEEP_S);
        self.acc = (self.acc + elapsed_s).min(dt * 8.0);
        while self.acc >= dt {
            self.acc -= dt;
            self.step(data, level, dt, fade_s);
        }
    }

    fn step(&mut self, data: &ThrowablesFile, level: &Level, dt: f32, fade_s: f32) {
        let wait = (WAIT_S / dt) as u32;
        let mut sounds = Vec::new();
        self.flying.retain_mut(|f| {
            f.prev = f.p.pos;
            if let Some(s) = &mut f.stuck {
                s.left_s -= dt;
                if s.left_s <= 0.0 {
                    // It falls from where it is; the host's resting point ends it.
                    f.stuck = None;
                    f.landed = false;
                    f.p.age = 0;
                }
                return true;
            }
            if f.landed || (f.predicted && !f.confirmed) {
                f.waited += 1;
                if f.waited > wait {
                    return false;
                }
            }
            if f.landed {
                return true;
            }
            match f.p.step(data, level, dt) {
                Flight::Flying | Flight::Hit { .. } => true,
                Flight::Bounced { at, .. } => {
                    sounds.push(ThrowSound::Bounce(at));
                    true
                }
                Flight::Burst { .. } => {
                    // The host's burst brings the cloud or the fire; until then it lies where it went off.
                    f.landed = true;
                    f.waited = 0;
                    true
                }
                Flight::Lost => false,
            }
        });
        self.sounds.extend(sounds);
        for s in &mut self.smokes {
            s.smoke.age += 1;
        }
        self.smokes.retain(|s| !s.smoke.done(&data.smoke, dt));
        for g in &mut self.gases {
            g.cloud.age += 1;
        }
        self.gases.retain(|g| !g.cloud.done(&data.gas, dt));
        let mut stop = Vec::new();
        self.fires.retain_mut(|f| {
            f.fire.age += 1;
            if let Some(d) = &mut f.doused_s {
                *d += dt;
            }
            let over = f.fire.done(&data.molotov, dt) || f.doused_s.is_some_and(|d| d >= fade_s);
            if over {
                stop.extend(f.voice.take());
            }
            !over
        });
        self.stop.extend(stop);
    }

    /// A bullet line from `a` to `b`: a tunnel through every cloud it crosses (`reach`: the clouds' size the
    /// line is tested against, a little past the sim's own so the puffs at the rim open too), kept `life_s`.
    pub fn cut(&mut self, data: &ThrowablesFile, dt: f32, a: Vec3, b: Vec3, reach: f32, life_s: f32) {
        let now = self.now_s;
        for s in &mut self.smokes {
            s.tunnels.prune(now, life_s);
            let Some((s0, s1)) = s.smoke.clip(&data.smoke, dt, a, b, reach) else { continue };
            s.tunnels.push(a.lerp(b, s0), a.lerp(b, s1), now);
        }
    }
}

fn reset_view(mut view: ResMut<ThrowView>, mut sfx: Sfx) {
    view.clear();
    for e in std::mem::take(&mut view.stop) {
        sfx.stop(Some(e));
    }
    *view = ThrowView::default();
}

/// Our own grenades fly the moment they leave the hand or the launcher (the simulation's tick events, outside
/// rollback). A launcher's sound is the gun's (`sound.rs`).
fn own_throws(
    mut events: MessageReader<LocalPlayerEvents>,
    mut view: ResMut<ThrowView>,
    mut sfx: Sfx,
    me: Query<(&PlayerId, &PlayerInfo), With<Controlled>>,
) {
    for e in events.read() {
        let team = me.iter().find(|(id, _)| id.0 == e.player).and_then(|(_, info)| info.team);
        if let Some(mut l) = e.events.throw.launched {
            l.team = team;
            view.own_launch(e.player, &l);
            sfx.play(Play::new(if l.kind == ThrowKind::Knife { cue::KNIFE_THROW } else { cue::THROW }));
        }
        if e.events.throw.slash_started {
            sfx.play(Play::new(cue::KNIFE_THROW).volume(0.7));
        }
        if let Some(mut l) = e.events.grenade.fired {
            l.team = team;
            view.own_launch(e.player, &l);
        }
    }
}

fn receive_news(
    data: Res<Data>,
    level: Option<Res<CurrentLevel>>,
    mut rx: Query<&mut MessageReceiver<ThrowNews>, With<Client>>,
    mut view: ResMut<ThrowView>,
) {
    let Some(level) = level else { return };
    let dt = data.tick_dt();
    for mut r in &mut rx {
        for news in r.receive() {
            view.apply(news, &data.throwables, &level, dt);
        }
    }
}

fn advance_view(
    data: Res<Data>,
    fx: Res<crate::render::throw_fx::ThrowFxData>,
    level: Option<Res<CurrentLevel>>,
    time: Res<Time>,
    mut view: ResMut<ThrowView>,
) {
    let Some(level) = level else { return };
    view.advance(&data.throwables, &level, data.tick_dt(), fx.fire.fade_s, time.delta_secs());
}

/// Every shot this client saw cuts a tunnel through the clouds it crossed.
fn cut_tunnels(
    data: Res<Data>,
    fx: Res<crate::render::throw_fx::ThrowFxData>,
    mut feedback: ResMut<crate::client::Feedback>,
    mut view: ResMut<ThrowView>,
) {
    let paths = std::mem::take(&mut feedback.bullet_paths);
    if view.smokes.is_empty() {
        return;
    }
    let tn = &fx.smoke.tunnel;
    for (a, b) in paths {
        view.cut(&data.throwables, data.tick_dt(), a, b, tn.reach, tn.life_s);
    }
}

fn play_sounds(mut view: ResMut<ThrowView>, mut sfx: Sfx) {
    for e in std::mem::take(&mut view.stop) {
        sfx.stop(Some(e));
    }
    for s in std::mem::take(&mut view.sounds) {
        match s {
            ThrowSound::Bounce(at) => {
                sfx.play(Play::new(cue::THROW_BOUNCE).at(Some(at)));
            }
            ThrowSound::Burst(_, ThrowKind::Smoke, at) => {
                sfx.play(Play::new(cue::SMOKE_POP).at(Some(at)));
            }
            ThrowSound::Burst(_, ThrowKind::Grenade, at) => {
                sfx.play(Play::new(cue::GRENADE_BLAST).at(Some(at)));
            }
            ThrowSound::Burst(id, ThrowKind::Molotov, at) => {
                sfx.play(Play::new(cue::MOLOTOV_BURST).at(Some(at)));
                let voice = sfx.play(Play::new(cue::FIRE_LOOP).at(Some(at)));
                match view.fires.iter_mut().find(|f| f.fire.id == id && f.doused_s.is_none()) {
                    Some(f) => f.voice = voice,
                    // Put out before its loop started.
                    None => sfx.stop(voice),
                }
            }
            ThrowSound::Doused(at) => {
                sfx.play(Play::new(cue::DOUSE).at(Some(at)));
            }
            ThrowSound::Burst(_, ThrowKind::Knife, at) => {
                sfx.play(Play::new(cue::THROW_BOUNCE).at(Some(at)));
            }
            ThrowSound::Burst(_, ThrowKind::Emp, at) => {
                sfx.play(Play::new(cue::EMP_BURST).at(Some(at)));
            }
            ThrowSound::Burst(_, ThrowKind::Gas, at) => {
                sfx.play(Play::new(cue::GAS_RELEASE).at(Some(at)));
            }
            ThrowSound::KnifeHit(at) => {
                sfx.play(Play::new(cue::KNIFE_HIT).at(Some(at)));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use vetf_sim::GameData;
    use vetf_sim::movement::collision::{Brush, BrushKind};

    const DT: f32 = 1.0 / 60.0;

    fn yard() -> Level {
        let mut level = Level { kill_y: -20.0, ..Default::default() };
        level.world.push(Brush::cuboid(
            Vec3::new(-100.0, -1.0, -100.0),
            Vec3::new(100.0, 0.0, 100.0),
            BrushKind::Solid,
        ));
        level
    }

    fn lob(seq: u16) -> Launch {
        Launch {
            kind: ThrowKind::Smoke,
            seq,
            origin: Vec3::new(0.0, 1.5, 0.0),
            vel: Vec3::new(0.0, 4.0, -8.0),
            ..Default::default()
        }
    }

    /// The EMP and the gas as a client sees them (throwables round): a pulse plays out and is forgotten; the gas comes
    /// with its cells, spreads from the pop, impairs a view inside it (`in_gas`, what the vision effect follows: on in
    /// it, off out of it and once it has thinned out) and ends on its own clock; a new match clears both.
    #[test]
    fn the_view_keeps_emp_pulses_and_gas_and_the_gas_impairs_a_view_inside_it() {
        use vetf_sim::gas::{GasCells, flood_fill};
        let d = GameData::embedded();
        let level = yard();
        let mut view = ThrowView::default();
        // Frame time in small steps (the view steps at most 8 ticks a frame).
        let run = |view: &mut ThrowView, secs: f32| {
            let mut t = 0.0;
            while t < secs {
                view.advance(&d.throwables, &level, DT, 0.5, DT * 4.0);
                t += DT * 4.0;
            }
        };
        let at = Vec3::new(2.0, 0.0, -6.0);
        let emp = ThrowId { owner: 3, seq: 1 };
        view.apply(ThrowNews::Burst { id: emp, kind: ThrowKind::Emp, at, team: None }, &d.throwables, &level, DT);
        assert_eq!(view.emps.len(), 1);
        assert!(view.sounds.contains(&ThrowSound::Burst(emp, ThrowKind::Emp, at)));
        view.advance(&d.throwables, &level, DT, 0.5, EMP_KEEP_S + 0.1);
        view.sounds.clear();
        assert!(view.emps.is_empty(), "the pulse's look is over");
        let gas = ThrowId { owner: 4, seq: 2 };
        let cells = GasCells::encode(&flood_fill(&d.throwables.gas, &level.world, at));
        view.apply(ThrowNews::Gas { id: gas, at, team: Some(Team::A), cells }, &d.throwables, &level, DT);
        assert_eq!(view.gases.len(), 1);
        let eye = at + Vec3::new(0.3, 1.2, 0.2);
        let g = &d.throwables.gas;
        run(&mut view, g.spread_s * 0.5);
        assert!(view.in_gas(&d.throwables, DT, eye), "a view in it is impaired");
        assert!(!view.in_gas(&d.throwables, DT, at + Vec3::new(25.0, 1.6, 0.0)), "outside it is not");
        run(&mut view, g.life_s() - g.fade_s * 0.1 - g.spread_s * 0.5);
        assert!(!view.in_gas(&d.throwables, DT, eye), "thinned out: clear again");
        run(&mut view, g.fade_s);
        assert!(view.gases.is_empty(), "gone on its own clock");
        view.apply(ThrowNews::Burst { id: emp, kind: ThrowKind::Emp, at, team: None }, &d.throwables, &level, DT);
        view.apply(ThrowNews::Clear, &d.throwables, &level, DT);
        assert!(view.emps.is_empty() && view.gases.is_empty());
    }

    #[test]
    fn authoritative_style_charge_and_team_replace_prediction_and_survive_missing_owner() {
        let d = GameData::embedded();
        let level = yard();
        let mut view = ThrowView::default();
        let id = ThrowId { owner: 9, seq: 1 };
        view.own_launch(9, &Launch { charge: u16::MAX, ..lob(1) });
        view.advance(&d.throwables, &level, DT, 0.5, DT * 10.0);
        let host =
            Launch { style: vetf_sim::throwable::ThrowStyle::Underhand, charge: 0, team: Some(Team::B), ..lob(1) };
        view.apply(ThrowNews::Thrown { id, launch: host }, &d.throwables, &level, DT);
        assert_eq!(view.flying[0].launch, host);
        assert_eq!(view.flying[0].p.charge, 0);
        view.apply(
            ThrowNews::Burst { id, kind: ThrowKind::Smoke, at: Vec3::ZERO, team: Some(Team::B) },
            &d.throwables,
            &level,
            DT,
        );
        assert_eq!(view.smokes[0].team, Some(Team::B));
        let absent = ThrowId { owner: 999, seq: 1 };
        view.apply(
            ThrowNews::Burst { id: absent, kind: ThrowKind::Smoke, at: Vec3::X, team: Some(Team::A) },
            &d.throwables,
            &level,
            DT,
        );
        assert_eq!(view.smokes[1].team, Some(Team::A));
    }

    /// Our own throw flies at once and keeps flying when the host confirms it (no jump); a throw the host never
    /// confirms is dropped after a while; someone else's starts from the host's word.
    #[test]
    fn own_throws_are_predicted_then_confirmed() {
        let d = GameData::embedded();
        let level = yard();
        let mut v = ThrowView::default();
        v.own_launch(9, &lob(1));
        v.advance(&d.throwables, &level, DT, 0.5, DT * 5.0);
        let before = v.flying[0].p.pos;
        v.apply(ThrowNews::Thrown { id: ThrowId { owner: 9, seq: 1 }, launch: lob(1) }, &d.throwables, &level, DT);
        assert!(v.flying[0].confirmed);
        assert_eq!(v.flying[0].p.pos, before, "the same arc: no correction");
        // A refused throw (never confirmed) goes after WAIT_S.
        v.own_launch(9, &Launch { seq: 2, ..lob(2) });
        // (It pops on its fuse and waits there for the host's burst too.)
        for _ in 0..((d.throwables.smoke.fuse_s + WAIT_S * 2.0 + 0.2) / 0.05) as u32 {
            v.advance(&d.throwables, &level, DT, 0.5, 0.05);
        }
        assert!(!v.flying.iter().any(|f| f.p.id.seq == 2), "dropped");
        // Another player's throw.
        v.apply(ThrowNews::Thrown { id: ThrowId { owner: 4, seq: 1 }, launch: lob(1) }, &d.throwables, &level, DT);
        assert!(v.flying.iter().any(|f| f.p.id.owner == 4 && !f.predicted));
        // A correction: the host's throw left from elsewhere; ours jumps onto its arc at the same age.
        let mut v = ThrowView::default();
        v.own_launch(9, &lob(3));
        v.advance(&d.throwables, &level, DT, 0.5, DT * 4.0);
        let host = Launch { origin: Vec3::new(2.0, 1.5, 0.0), ..lob(3) };
        v.apply(ThrowNews::Thrown { id: ThrowId { owner: 9, seq: 3 }, launch: host }, &d.throwables, &level, DT);
        assert!((v.flying[0].p.pos.x - 2.0).abs() < 1e-4 && v.flying[0].p.age == 4, "{:?}", v.flying[0].p);
    }

    /// The host's burst replaces the grenade with its cloud or fire; the cloud ages out on the view's clock; a
    /// doused fire dies away; Clear empties everything and stops the loops.
    #[test]
    fn bursts_make_areas_that_end_on_their_own() {
        let d = GameData::embedded();
        let t = &d.throwables;
        let level = yard();
        let mut v = ThrowView::default();
        let id = ThrowId { owner: 4, seq: 1 };
        v.apply(ThrowNews::Thrown { id, launch: lob(1) }, t, &level, DT);
        v.apply(ThrowNews::Burst { id, kind: ThrowKind::Smoke, at: Vec3::ZERO, team: None }, t, &level, DT);
        assert!(v.flying.is_empty() && v.smokes.len() == 1);
        assert!(matches!(v.sounds.last(), Some(ThrowSound::Burst(_, ThrowKind::Smoke, _))));
        let fire = ThrowId { owner: 4, seq: 2 };
        v.apply(
            ThrowNews::Burst { id: fire, kind: ThrowKind::Molotov, at: Vec3::new(9.0, 0.0, 0.0), team: None },
            t,
            &level,
            DT,
        );
        v.fires[0].voice = Some(Entity::from_raw_u32(77).unwrap());
        v.apply(ThrowNews::Doused { id: fire }, t, &level, DT);
        assert_eq!(v.stop.len(), 1, "the fire loop stops");
        for _ in 0..12 {
            v.advance(t, &level, DT, 0.5, 0.05);
        }
        assert!(v.fires.is_empty(), "the doused flames died away");
        let life = t.smoke.grow_s + t.smoke.hold_s + t.smoke.fade_s;
        for _ in 0..((life + 0.5) / 0.1) as u32 {
            v.advance(t, &level, DT, 0.5, 0.1);
        }
        assert!(v.smokes.is_empty(), "the cloud thinned out");
        v.apply(ThrowNews::Burst { id, kind: ThrowKind::Smoke, at: Vec3::ZERO, team: None }, t, &level, DT);
        v.apply(ThrowNews::Clear, t, &level, DT);
        assert!(v.smokes.is_empty() && v.flying.is_empty());
    }

    /// A 40 mm grenade's news: our own launch flies at once on its own arc and waits where it hit for the host's
    /// blast; the blast leaves no cloud or fire, only the blast's look (and its sound), which the view forgets after a
    /// while.
    #[test]
    fn a_grenade_blast_is_seen_heard_and_forgotten() {
        let d = GameData::embedded();
        let t = &d.throwables;
        let level = yard();
        let mut v = ThrowView::default();
        let id = ThrowId { owner: 9, seq: 1 };
        let round = Launch {
            kind: ThrowKind::Grenade,
            seq: 1,
            origin: Vec3::new(0.0, 1.5, 0.0),
            vel: Vec3::new(0.0, -10.0, -40.0),
            style: vetf_sim::throwable::ThrowStyle::Launched,
            ..Default::default()
        };
        v.own_launch(9, &round);
        for _ in 0..5 {
            v.advance(t, &level, DT, 0.5, 0.1);
        }
        assert!(v.flying[0].landed, "it hit the floor and waits for the host");
        assert!(v.flying[0].p.pos.z < -3.0, "flown fast: {}", v.flying[0].p.pos);
        v.apply(ThrowNews::Burst { id, kind: ThrowKind::Grenade, at: Vec3::ZERO, team: None }, t, &level, DT);
        assert!(v.flying.is_empty() && v.smokes.is_empty() && v.fires.is_empty());
        assert_eq!(v.blasts.len(), 1);
        assert!(matches!(v.sounds.last(), Some(ThrowSound::Burst(_, ThrowKind::Grenade, _))));
        v.apply(ThrowNews::Burst { id, kind: ThrowKind::Grenade, at: Vec3::ZERO, team: None }, t, &level, DT);
        assert_eq!(v.blasts.len(), 1, "once");
        for _ in 0..((BLAST_KEEP_S + 0.2) / 0.1) as u32 {
            v.advance(t, &level, DT, 0.5, 0.1);
        }
        assert!(v.blasts.is_empty(), "forgotten");
    }

    /// A blast's damage share: all of it for an enemy, `self_mult` for the shooter, `team_mult` for a teammate.
    #[test]
    fn the_shooter_and_teammates_take_their_share_of_a_blast() {
        let b = GameData::embedded().throwables.grenade.blast;
        assert_eq!(blast_share(&b, false, true), 1.0);
        assert_eq!(blast_share(&b, true, false), b.self_mult);
        assert_eq!(blast_share(&b, true, true), b.self_mult, "your own grenade is never an enemy's");
        assert_eq!(blast_share(&b, false, false), b.team_mult);
        assert!(b.self_mult > 0.0 && b.self_mult < 0.5 && b.team_mult == 0.0);
    }

    /// Playtest round 4 ("it only breaks shield, it doesn't do damage"): the host's own tick burns whoever stands in
    /// a fire. With no halo, health falls from the first pulse; with a deathmatch halo (an arc on the legs), the arc
    /// goes first and then health falls too, both within the fire's burn.
    #[test]
    fn the_host_burns_health_in_a_fire() {
        use bevy::ecs::system::RunSystemOnce;
        let d = GameData::embedded();
        let mut app = App::new();
        app.add_message::<ThrowLaunched>().add_message::<PlayerDied>().add_message::<KnifeSlashed>();
        app.init_resource::<crate::interact::HostPickups>();
        app.insert_resource(Data(std::sync::Arc::new(d.clone())));
        let level = yard();
        app.insert_resource(CurrentLevel(std::sync::Arc::new(level.clone())));
        app.init_resource::<Time>();
        let rules = d.rules.deathmatch(MatchMode::Tdm);
        app.world_mut().spawn(MatchState {
            mode: MatchMode::Tdm,
            map: "showhome".into(),
            score_a: 0,
            score_b: 0,
            score_limit: rules.score_limit,
            time_left_s: rules.time_limit_s,
            phase: MatchPhase::Live,
            lobby_name: String::new(),
            max_players: rules.max_players,
            rules: d.rules.rulesets.get(MatchMode::Tdm),
            mag_check: Default::default(),
            tick_hz: 120,
            snapshot_hz: 60,
            settings: rules.settings(),
        });
        let mut host = HostThrows { key: Some((level.name.clone(), Some(MatchPhase::Live))), ..Default::default() };
        host.world.fires.push(Fire { id: ThrowId { owner: 99, seq: 1 }, at: Vec3::ZERO, age: 200 });
        app.insert_resource(host);
        let base = vetf_sim::player::Loadout::default_for(&d, MatchMode::Tdm);
        let t2 = d.rules.deathmatch_loadout.armor_tier(2).unwrap().tiers;
        let armor = d.armor.resolve_tiers(&t2);
        let haloed = vetf_sim::player::Loadout { halo: vetf_sim::combat::HaloSpec::from_armor(&armor), ..base.clone() };
        let bare = vetf_sim::player::Loadout { halo: vetf_sim::combat::HaloSpec::NONE, ..base };
        let mut spawn = |id: u64, l: vetf_sim::player::Loadout, x: f32| {
            let vitals = Vitals {
                health: vetf_sim::combat::Health::new(d.armor.zone_hp),
                halo: vetf_sim::combat::HaloState::full(&l.halo),
                wounds: Default::default(),
                respawn_s: 0.0,
                protected_s: 0.0,
                awaiting_respawn: false,
            };
            app.world_mut()
                .spawn((
                    PlayerId(id),
                    PlayerInfo { name: format!("P{id}"), team: Some(Team::A), bot: false },
                    PlayerItems(vetf_sim::items::ItemState::for_loadout(&l)),
                    PlayerLoadout(l),
                    vitals,
                    PlayerMove(vetf_sim::movement::MoveState::spawn(Vec3::new(x, 0.0, 0.0), 0.0)),
                    ServerPlayer::new(Entity::PLACEHOLDER, PeerId::Netcode(id)),
                ))
                .id()
        };
        let (a, b) = (spawn(1, bare, 0.5), spawn(2, haloed, -0.5));
        let zone = d.throwables.molotov.damage.zone;
        let hp = |app: &App, e| app.world().get::<Vitals>(e).unwrap().health.hp[zone];
        let arc = |app: &App, e| app.world().get::<Vitals>(e).unwrap().halo.shield[zone];
        let full = d.armor.zone_hp[zone];
        app.world_mut().run_system_once(host_step).unwrap();
        assert!(hp(&app, a) < full, "no halo: health at once");
        assert!(arc(&app, b) < app.world().get::<PlayerLoadout>(b).unwrap().0.halo.capacity[zone], "the arc first");
        assert_eq!(hp(&app, b), full, "health untouched while the arc holds");
        for _ in 0..(2.0 * 120.0) as u32 {
            app.world_mut().run_system_once(host_step).unwrap();
        }
        assert_eq!(arc(&app, b), 0.0, "the arc is gone");
        assert!(hp(&app, b) < full, "and health burns after it: {}", hp(&app, b));
        assert!(hp(&app, a) < hp(&app, b), "the bare one burned longer");
    }

    /// Markers see gas as the bots do: straight through it (DIRECTION_LOG 32: the gas is no smoke), from outside and
    /// from inside it, while a view in it is in the gas.
    #[test]
    fn markers_see_through_gas() {
        use vetf_sim::gas::{GasCloud, flood_fill};
        let d = GameData::embedded();
        let t = &d.throwables;
        let level = yard();
        let at = Vec3::new(0.0, 0.0, -10.0);
        let mut cloud = GasCloud::new(&t.gas, ThrowId { owner: 1, seq: 1 }, at, flood_fill(&t.gas, &level.world, at));
        cloud.age = ((t.gas.spread_s + 0.5) / DT) as u32;
        let mut v = ThrowView::default();
        v.gases.push(GasView { cloud, team: None });
        let eye = Vec3::new(0.0, 1.6, 0.0);
        assert!(v.in_gas(t, DT, Vec3::new(0.0, 1.2, -10.0)), "the line runs through the gas");
        assert!(!v.veiled(t, DT, eye, Vec3::new(0.0, 1.6, -20.0)), "through it");
        assert!(!v.veiled(t, DT, Vec3::new(0.0, 1.6, -10.0), eye), "from inside it out");
    }

    /// Markers see smoke as the bots do; a shot through a cloud cuts a tunnel (only through the clouds it
    /// crosses), which refills and ages out.
    #[test]
    fn markers_respect_smoke_and_shots_cut_tunnels() {
        let d = GameData::embedded();
        let t = &d.throwables;
        let level = yard();
        let mut v = ThrowView::default();
        let grown = Smoke { id: ThrowId { owner: 1, seq: 1 }, at: Vec3::new(0.0, 0.0, -10.0), age: 200 };
        let far = Smoke { id: ThrowId { owner: 1, seq: 2 }, at: Vec3::new(40.0, 0.0, 0.0), age: 200 };
        v.smokes.push(SmokeView { smoke: grown, tunnels: Tunnels::default(), team: None });
        v.smokes.push(SmokeView { smoke: far, tunnels: Tunnels::default(), team: None });
        let eye = Vec3::new(0.0, 1.6, 0.0);
        assert!(v.veiled(t, DT, eye, Vec3::new(0.0, 1.6, -20.0)));
        assert!(!v.veiled(t, DT, eye, Vec3::new(-20.0, 1.6, 0.0)));
        v.cut(t, DT, eye, Vec3::new(0.0, 1.6, -30.0), 1.15, 2.5);
        assert_eq!(v.smokes[0].tunnels.live(v.now_s, 2.5, 1.0).count(), 1);
        assert_eq!(v.smokes[1].tunnels.live(v.now_s, 2.5, 1.0).count(), 0, "the other cloud is untouched");
        let (tunnel, open) = v.smokes[0].tunnels.live(v.now_s, 2.5, 1.0).next().unwrap();
        assert_eq!(open, 1.0);
        assert!(tunnel.a.z < -1.0 && tunnel.b.z > -19.0, "clipped to the cloud: {tunnel:?}");
        for _ in 0..30 {
            v.advance(t, &level, DT, 0.5, 0.1);
        }
        assert_eq!(v.smokes[0].tunnels.live(v.now_s, 2.5, 1.0).count(), 0, "refilled");
    }
}
