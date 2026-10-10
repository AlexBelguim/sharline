//! 40 mm grenades (playtest round 4, item I): the UGL-40 on the Mako fires them, and so does the GL-6 launcher of
//! the LAUNCHERS variant. They fly in the same [`crate::throwable::ThrowWorld`] as smokes and molotovs, as
//! [`ThrowKind::Grenade`](crate::throwable::ThrowKind::Grenade) with the [`ThrowStyle::Launched`] style:
//!
//! - **The flight**: a fast, flat arc from the muzzle. It goes off on its first impact (the level or a player's
//!   body) once it has flown `arm_m`; an impact before that makes it a dud, which bounces off and never goes off.
//! - **The blast** ([`BlastSpec`], [`reach`]): damage with a falloff from the centre to the edge, on one zone through
//!   the halo as usual ([`blast_hit`]), for whoever the blast can see (a wall between the blast and the body blocks
//!   it). The shooter takes `self_mult` of it, teammates `team_mult`. It knocks everyone it reaches away from the
//!   centre (a little upward), the shooter too: grenade jumps.
//! - **The shooter's own knock is predicted** ([`Launcher::pending`]): the moment a grenade leaves a launcher,
//!   [`crate::player::step`] flies it against the level (as the host will) and keeps where and after how many ticks it
//!   goes off. On that tick the shooter's own step knocks them, on the host and in the shooter's prediction alike,
//!   so a grenade jump needs no correction. Only a grenade that meets a body (the level-only flight cannot know)
//!   is settled by the host, which then knocks the shooter itself (a correction).
//! - **The UGL** ([`Launcher`]): `ugl.rounds` grenades per life; its key (Underbarrel) fires one with the gun up and
//!   idle, then it takes `cycle_s` to load the next. A press while the gun comes up from a sprint waits for it.
//! - **The hand grenade** (the kill streak's reward): the same grenade thrown by hand like a smoke (its own key,
//!   [`crate::throwable::ThrowHand`]); it bounces and goes off `fuse_s` after the throw with the same blast. Its own
//!   knock is predicted the same way.
//!
//! Everything is deterministic and host-authoritative; the numbers are `throwables.ron` `grenade`.

use crate::combat::{HaloSpec, HaloState, Health};
use crate::data::{GameData, SpillToTorso};
use crate::input::{Buttons, MAX_PITCH, view_dir, view_rotation};
use crate::level::Level;
use crate::movement::collision::CollisionWorld;
use crate::movement::{MoveState, body_height};
use crate::weapon::secs_to_ticks;
use crate::zone::Zone;
use glam::Vec3;
use serde::{Deserialize, Serialize};

// ---------------------------------------------------------------------------------------------- data

/// `throwables.ron` `grenade`: the 40 mm round, its blast and the UGL.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct GrenadeSpec {
    /// Where it leaves a launcher, in view space from the eye: right, up, forward (m). A muzzle inside a wall
    /// fires from the eye instead.
    pub muzzle: (f32, f32, f32),
    /// Launch speed along the aim lifted by `lift_deg`, plus `inherit` of the shooter's own velocity.
    pub speed_mps: f32,
    pub lift_deg: f32,
    pub inherit: f32,
    /// The round is a small ball of this radius under its own gravity.
    pub radius_m: f32,
    pub gravity: f32,
    /// Still flying after this long, it goes off where it is (a dud is gone).
    pub max_flight_s: f32,
    /// It goes off on impact only once it has flown this far; an impact before that makes it a dud.
    pub arm_m: f32,
    /// A dud bounces like a thrown grenade with these (speed kept into / along the surface).
    pub dud_restitution: f32,
    pub dud_friction: f32,
    /// Thrown by hand (the kill streak's grenade), it flies as a thrown grenade does and goes off this long after
    /// the throw.
    pub fuse_s: f32,
    pub blast: BlastSpec,
    pub ugl: UglSpec,
}

/// What a grenade's blast does.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct BlastSpec {
    /// Nothing past this distance from the centre (to the nearest point of a body).
    pub radius_m: f32,
    /// Full damage and knock within this distance; from here to `radius_m` they fall linearly to the edge values.
    pub full_m: f32,
    pub damage: f32,
    pub edge_damage: f32,
    /// The zone the damage lands on (its halo arc first, as a bullet's would).
    pub zone: Zone,
    /// The shooter's own share of the damage, and a teammate's.
    pub self_mult: f32,
    pub team_mult: f32,
    /// The knock: a velocity change (m/s) at the centre and at the edge, away from the centre, tilted up by
    /// `knock_up` (added to the direction's height before it is normalised), so a blast beside a player lifts them.
    pub knock_mps: f32,
    pub knock_edge_mps: f32,
    pub knock_up: f32,
    /// The shooter's own knock times this (grenade jumps).
    pub self_knock_mult: f32,
}

/// The underbarrel launcher (the UGL-40 on the Mako).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct UglSpec {
    /// Grenades per life.
    pub rounds: u8,
    /// After a shot, this long until it can fire the next (loading it).
    pub cycle_s: f32,
    /// The view kick of a shot (degrees up; the client's camera, like a gun's recoil).
    pub kick_deg: f32,
}

impl GrenadeSpec {
    /// Every number finite and in range.
    pub fn validate(&self) -> Result<(), String> {
        let (b, u) = (&self.blast, &self.ugl);
        let all = [
            self.muzzle.0,
            self.muzzle.1,
            self.muzzle.2,
            self.speed_mps,
            self.lift_deg,
            self.inherit,
            self.radius_m,
            self.gravity,
            self.max_flight_s,
            self.arm_m,
            self.dud_restitution,
            self.dud_friction,
            self.fuse_s,
            b.radius_m,
            b.full_m,
            b.damage,
            b.edge_damage,
            b.self_mult,
            b.team_mult,
            b.knock_mps,
            b.knock_edge_mps,
            b.knock_up,
            b.self_knock_mult,
            u.cycle_s,
            u.kick_deg,
        ];
        if all.iter().any(|x| !x.is_finite()) {
            return Err("throwables.ron grenade: every number must be finite".into());
        }
        let positive = [self.speed_mps, self.radius_m, self.gravity, self.max_flight_s, b.radius_m];
        if positive.iter().any(|x| *x <= 0.0) {
            return Err(
                "throwables.ron grenade: speed, radius, gravity, flight time and blast radius must be above 0".into()
            );
        }
        let shares = [self.inherit, self.dud_restitution, self.dud_friction, b.self_mult, b.team_mult];
        if shares.iter().any(|x| !(0.0..=1.0).contains(x)) {
            return Err(
                "throwables.ron grenade: inherit, dud restitution and friction, self_mult and team_mult within 0..1"
                    .into(),
            );
        }
        let rest = [self.arm_m, b.full_m, b.damage, b.edge_damage, b.knock_mps, b.knock_edge_mps, b.knock_up];
        if rest.iter().any(|x| *x < 0.0) || b.self_knock_mult < 0.0 || u.cycle_s < 0.0 {
            return Err("throwables.ron grenade: arming, damage, knock and the UGL's cycle must not be negative".into());
        }
        if b.full_m >= b.radius_m || b.edge_damage > b.damage || b.knock_edge_mps > b.knock_mps {
            return Err(
                "throwables.ron grenade blast: full_m under radius_m, and the edge no stronger than the centre".into(),
            );
        }
        Ok(())
    }
}

impl BlastSpec {
    /// How far along the falloff a body `d` metres from the centre is: 0 within `full_m`, rising to 1 at `radius_m`;
    /// `None` past it (out of reach).
    pub fn falloff(&self, d: f32) -> Option<f32> {
        if d.is_nan() || d > self.radius_m {
            return None;
        }
        Some(((d - self.full_m) / (self.radius_m - self.full_m).max(1e-4)).clamp(0.0, 1.0))
    }

    /// The damage at `d` metres (before the shooter's and teammates' shares); 0 out of reach.
    pub fn damage_at(&self, d: f32) -> f32 {
        self.falloff(d).map_or(0.0, |t| self.damage + (self.edge_damage - self.damage) * t)
    }

    /// The knock's speed at `d` metres; 0 out of reach.
    pub fn knock_at(&self, d: f32) -> f32 {
        self.falloff(d).map_or(0.0, |t| self.knock_mps + (self.knock_edge_mps - self.knock_mps) * t)
    }
}

// ---------------------------------------------------------------------------------------------- bodies

/// A player's body as a grenade meets it: an upright capsule from the feet.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Body {
    /// The player's id (a grenade never meets its own shooter).
    pub id: u64,
    pub feet: Vec3,
    pub height: f32,
    pub radius: f32,
}

impl Body {
    /// A player's body now: their stance's height and the movement capsule's radius.
    pub fn of(data: &GameData, id: u64, ms: &MoveState) -> Self {
        let m = &data.movement;
        Self { id, feet: ms.pos, height: body_height(m, ms.stance), radius: m.capsule.radius }
    }

    /// The nearest point of the body's axis (the capsule's spine) to `p`.
    pub fn nearest_axis_point(&self, p: Vec3) -> Vec3 {
        let lo = self.feet.y + self.radius;
        let hi = (self.feet.y + self.height - self.radius).max(lo);
        Vec3::new(self.feet.x, p.y.clamp(lo, hi), self.feet.z)
    }

    /// The distance from `p` to the body's surface (0 inside it).
    pub fn distance(&self, p: Vec3) -> f32 {
        (p.distance(self.nearest_axis_point(p)) - self.radius).max(0.0)
    }

    /// The middle of the body: where a knock pushes from.
    pub fn centre(&self) -> Vec3 {
        self.feet + Vec3::Y * self.height * 0.5
    }

    /// Points a blast may see the body by: the nearest one to it, the chest and the head.
    fn sight_points(&self, from: Vec3) -> [Vec3; 3] {
        [
            self.nearest_axis_point(from),
            self.feet + Vec3::Y * self.height * 0.6,
            self.feet + Vec3::Y * (self.height - 0.15),
        ]
    }
}

// ---------------------------------------------------------------------------------------------- the blast

/// How a blast reaches one body.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Reach {
    /// From the centre to the body's surface (m).
    pub dist_m: f32,
    /// Damage before the shooter's and teammates' shares.
    pub damage: f32,
    /// The velocity change it gives the body.
    pub knock: Vec3,
}

/// How a blast at `at` reaches `body`: within the blast's radius (to the body's surface) and in its sight (any of
/// the nearest point, the chest or the head with nothing that stops bullets between); `None` otherwise.
pub fn reach(b: &BlastSpec, world: &CollisionWorld, at: Vec3, body: &Body) -> Option<Reach> {
    let d = body.distance(at);
    b.falloff(d)?;
    if !body.sight_points(at).iter().any(|p| world.line_of_sight(at, *p)) {
        return None;
    }
    let away = (body.centre() - at).try_normalize().unwrap_or(Vec3::Y);
    let dir = (away + Vec3::Y * b.knock_up).try_normalize().unwrap_or(Vec3::Y);
    Some(Reach { dist_m: d, damage: b.damage_at(d), knock: dir * b.knock_at(d) })
}

/// What one blast did to a player.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct BlastHit {
    /// Damage the zone's halo arc absorbed.
    pub absorbed: f32,
    /// Damage that went on to health.
    pub to_hp: f32,
    pub shield_broke: bool,
    pub died: bool,
}

/// `damage` from a blast on `zone`: the zone's halo arc takes it first (as a bullet's, at a shield multiplier of 1),
/// the rest goes to health (a broken limb spills into the torso as usual). Any of it delays the halo's regen.
pub fn blast_hit(
    zone: Zone,
    damage: f32,
    spill: &SpillToTorso,
    halo_spec: &HaloSpec,
    halo: &mut HaloState,
    health: &mut Health,
) -> BlastHit {
    if damage <= 0.0 || health.dead {
        return BlastHit::default();
    }
    let mut out = BlastHit::default();
    if halo_spec.tiers[zone] > 0 && halo.shield[zone] > 0.0 {
        out.absorbed = damage.min(halo.shield[zone]);
        halo.shield[zone] -= out.absorbed;
        if halo.shield[zone] <= 1e-6 {
            halo.shield[zone] = 0.0;
            out.shield_broke = true;
        }
    }
    out.to_hp = damage - out.absorbed;
    halo.on_damaged(halo_spec, out.shield_broke);
    out.died = health.apply(zone, out.to_hp, spill).died;
    out
}

/// The knock a player takes from their own blast at `at` (the shooter's `self_knock_mult` of it), if it reaches them.
pub fn self_knock(data: &GameData, level: &Level, ms: &MoveState, at: Vec3) -> Option<Vec3> {
    let b = &data.throwables.grenade.blast;
    let r = reach(b, &level.world, at, &Body::of(data, u64::MAX, ms))?;
    let dv = r.knock * b.self_knock_mult;
    (dv.length_squared() > 0.0).then_some(dv)
}

// ---------------------------------------------------------------------------------------------- the launch

/// Where a 40 mm grenade leaves a launcher and how fast: from the muzzle (in view space from the `eye`; from the eye
/// itself when the muzzle is inside a wall), along the view lifted by `lift_deg`, plus `inherit` of the shooter's
/// velocity.
pub fn launch(
    spec: &GrenadeSpec,
    world: &CollisionWorld,
    eye: Vec3,
    body_vel: Vec3,
    yaw: f32,
    pitch: f32,
) -> (Vec3, Vec3) {
    let (r, u, f) = spec.muzzle;
    let muzzle = eye + view_rotation(yaw, pitch) * Vec3::new(r, u, -f);
    let origin = if world.trace_throwable(eye, muzzle, Vec3::ZERO).hit() { eye } else { muzzle };
    let aim = view_dir(yaw, (pitch + spec.lift_deg.to_radians()).clamp(-MAX_PITCH, MAX_PITCH));
    (origin, aim * spec.speed_mps + body_vel * spec.inherit)
}

// ---------------------------------------------------------------------------------------------- the launcher

/// The most own blasts kept waiting at once (a launcher gun's whole magazine in the air, and some).
pub const MAX_PENDING: usize = 8;

/// One of the shooter's own grenades, flown against the level at launch: its blast `ticks` from now at `at`.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct PendingBlast {
    /// Its throw number (with the shooter, it names the grenade: [`crate::throwable::ThrowId`]).
    pub seq: u16,
    pub ticks: u16,
    pub at: Vec3,
}

/// The shooter's side of their 40 mm grenades, predicted with the rest of their hands
/// ([`crate::items::ItemState::gl`]): the UGL's rounds and loading, and their own blasts to come.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct Launcher {
    /// UGL grenades left this life (none without a UGL).
    pub ugl: u8,
    /// Ticks until the UGL can fire again.
    pub cooldown: u16,
    /// The UGL key was down last tick (a press fires).
    pub key: bool,
    /// A press is waiting for the gun to come up (from a sprint).
    pub queued: bool,
    /// Their own grenades in flight that will go off (predicted at launch, oldest first).
    pub pending: Vec<PendingBlast>,
}

impl Launcher {
    pub fn new(ugl: u8) -> Self {
        Self { ugl, ..Default::default() }
    }

    /// The start of a tick: the UGL loads, and a press of its key (with a grenade left) waits to fire. Returns
    /// whether a shot is waiting, so the gun comes up for it.
    pub fn press(&mut self, buttons: Buttons) -> bool {
        self.cooldown = self.cooldown.saturating_sub(1);
        let held = buttons.held(Buttons::UGL);
        if held && !self.key && self.ugl > 0 {
            self.queued = true;
        }
        self.key = held;
        if self.ugl == 0 {
            self.queued = false;
        }
        self.queued
    }

    /// Fire the waiting shot if `ready` (the gun up and idle, the hands free) and the UGL is loaded. `busy`: the gun
    /// is reloading or the hands are taken, which drops the press. Returns whether it fired.
    pub fn fire(&mut self, spec: &UglSpec, ready: bool, busy: bool, tick_hz: u32) -> bool {
        if busy {
            self.queued = false;
            return false;
        }
        if !(self.queued && ready && self.cooldown == 0 && self.ugl > 0) {
            return false;
        }
        self.queued = false;
        self.ugl -= 1;
        self.cooldown = secs_to_ticks(spec.cycle_s, tick_hz);
        true
    }

    /// A grenade of ours will go off `ticks` from now at `at`.
    pub fn expect(&mut self, seq: u16, ticks: u16, at: Vec3) {
        if self.pending.len() >= MAX_PENDING {
            self.pending.remove(0);
        }
        self.pending.push(PendingBlast { seq, ticks, at });
    }

    /// One tick on: the blasts that go off now (oldest first).
    pub fn due(&mut self) -> Vec<Vec3> {
        let mut now = Vec::new();
        self.pending.retain_mut(|p| {
            p.ticks = p.ticks.saturating_sub(1);
            if p.ticks == 0 {
                now.push(p.at);
                return false;
            }
            true
        });
        now
    }

    /// The host settled grenade `seq` otherwise (it met a body): it no longer goes off as predicted. Returns whether
    /// it was still waiting.
    pub fn forget(&mut self, seq: u16) -> bool {
        let before = self.pending.len();
        self.pending.retain(|p| p.seq != seq);
        self.pending.len() != before
    }
}

#[cfg(test)]
mod tests;
