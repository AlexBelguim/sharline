//! The EMP grenade (throwables round; players are robots, DIRECTION_LOG 24): a canister on a fuse whose pulse stuns
//! every robot it reaches. It does no damage and never breaks a halo; it scrambles the robot instead.
//!
//! - **Reach** ([`emp_hits`]): every body whose chest is within `radius_m` of the blast, with the line from the blast
//!   to the chest passing through at most `pierce_m` of solid in all ([`solid_along`]: a thin wall, a door, a crate
//!   lid; not a building). Full strength within `full_m`, falling to `edge_power` at the edge. The thrower and
//!   their teammates take `team_power` of it (0: none).
//! - **The stun** ([`crate::player::Wounds::emp_s`], `emp_power`): lasts from `min_s` (at the edge) to `max_s` (at
//!   full strength). While it lasts the jetpack is jammed (it cuts out and will not light), the robot moves slower by
//!   `slow` times the strength (a Phase core, which resists slows, takes `phase_slow_mult` of that), its view sways by
//!   up to `sway_deg`, its halo's regen waits until the stun is over (the shield it has stays), and its HUD is
//!   scrambled (the client's look). A stronger pulse on a stunned robot refreshes the stun; a weaker one never
//!   shortens it. The host sets it; the owner predicts with the replicated copy, so both move alike.
//!
//! Numbers: `throwables.ron` `emp`.

use crate::grenade::Body;
use crate::movement::collision::CollisionWorld;
use glam::Vec3;
use serde::{Deserialize, Serialize};

/// `throwables.ron` `emp`.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct EmpSpec {
    /// It goes off this long after the throw, wherever it is (it bounces and rolls like a hand grenade).
    pub fuse_s: f32,
    /// Reach from the blast to a body's chest (m): full strength within `full_m`, `edge_power` at `radius_m`.
    pub radius_m: f32,
    pub full_m: f32,
    pub edge_power: f32,
    /// The pulse passes through this much solid in all along its line (m): thin walls and doors, not a building.
    pub pierce_m: f32,
    /// The stun lasts `min_s` at the edge to `max_s` at full strength.
    pub min_s: f32,
    pub max_s: f32,
    /// While stunned the robot moves this share slower at full strength (in proportion below it).
    pub slow: f32,
    /// A Phase core (resistance to slows, HALO_SHIELD_SPEC) takes this share of the slow.
    pub phase_slow_mult: f32,
    /// The view sways up to this far (degrees, at full strength) at about this rate (Hz).
    pub sway_deg: f32,
    pub sway_hz: f32,
    /// The thrower and their teammates take this share of the strength (0: the pulse spares them).
    pub team_power: f32,
}

impl EmpSpec {
    pub fn validate(&self) -> Result<(), String> {
        let n = [
            self.fuse_s,
            self.radius_m,
            self.full_m,
            self.edge_power,
            self.pierce_m,
            self.min_s,
            self.max_s,
            self.slow,
            self.phase_slow_mult,
            self.sway_deg,
            self.sway_hz,
            self.team_power,
        ];
        if n.iter().any(|x| !x.is_finite() || *x < 0.0) {
            return Err("throwables.ron emp: every number finite and 0 or more".into());
        }
        if self.fuse_s <= 0.0 || self.radius_m <= 0.0 || self.full_m > self.radius_m || self.max_s < self.min_s {
            return Err("throwables.ron emp: a fuse and a reach above 0, full_m within radius_m, max_s >= min_s".into());
        }
        let shares = [self.edge_power, self.slow, self.phase_slow_mult, self.team_power];
        if shares.iter().any(|x| *x > 1.0) {
            return Err("throwables.ron emp: edge_power, slow, phase_slow_mult and team_power within 0..1".into());
        }
        Ok(())
    }

    /// The pulse's strength (0..1) on a chest `d` metres from the blast: full within `full_m`, falling in a straight
    /// line to `edge_power` at `radius_m`, none past it.
    pub fn power_at(&self, d: f32) -> f32 {
        if d > self.radius_m {
            return 0.0;
        }
        if d <= self.full_m {
            return 1.0;
        }
        let k = (d - self.full_m) / (self.radius_m - self.full_m).max(1e-4);
        1.0 + (self.edge_power - 1.0) * k
    }

    /// How long a pulse of `power` stuns (s).
    pub fn stun_s(&self, power: f32) -> f32 {
        if power <= 0.0 {
            return 0.0;
        }
        self.min_s + (self.max_s - self.min_s) * power.clamp(0.0, 1.0)
    }
}

/// What one pulse does to one robot.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct EmpHit {
    /// The body's player.
    pub id: u64,
    /// The strength (0..1).
    pub power: f32,
    /// The stun's length (s).
    pub stun_s: f32,
}

/// The solid a straight line from `a` to `b` passes through, in metres in all: every wall, shut door and stretch of
/// ground under the terrain's surface along it, sampled every `step` metres (deterministic). 0 for a clear line.
pub fn solid_along(world: &CollisionWorld, a: Vec3, b: Vec3, step: f32) -> f32 {
    if world.line_of_sight(a, b) {
        return 0.0;
    }
    let len = a.distance(b);
    let n = ((len / step.max(1e-3)).ceil() as usize).clamp(1, 4096);
    let inside = (0..n).filter(|i| world.solid_at(a.lerp(b, (*i as f32 + 0.5) / n as f32))).count();
    inside as f32 * len / n as f32
}

/// The sample spacing [`emp_hits`] measures walls with (m).
pub const PIERCE_STEP_M: f32 = 0.05;

/// The robots one pulse at `at` stuns: every body (`bodies`, the living players) whose chest is in reach and not
/// behind more than `pierce_m` of solid, with its strength (the thrower and their teammates, `friendly(id)`, take
/// `team_power` of it) and how long it lasts. In the bodies' order; nobody past the reach or behind a building.
pub fn emp_hits(
    spec: &EmpSpec,
    world: &CollisionWorld,
    at: Vec3,
    bodies: &[Body],
    friendly: impl Fn(u64) -> bool,
) -> Vec<EmpHit> {
    bodies
        .iter()
        .filter_map(|b| {
            let chest = b.feet + Vec3::Y * b.height * 0.65;
            let mut power = spec.power_at(at.distance(chest));
            if friendly(b.id) {
                power *= spec.team_power;
            }
            if power <= 0.0 || solid_along(world, at, chest, PIERCE_STEP_M) > spec.pierce_m {
                return None;
            }
            Some(EmpHit { id: b.id, power, stun_s: spec.stun_s(power) })
        })
        .collect()
}

/// The view's sway while stunned (radians: yaw, pitch) at `t` seconds, for a pulse of `power` with `left_s` of the
/// stun to go: a slow wandering wobble, easing out over the stun's last second. The client adds it to the view it
/// sends, so its shots go where it looks.
pub fn sway(spec: &EmpSpec, power: f32, left_s: f32, t: f32) -> (f32, f32) {
    if left_s <= 0.0 || power <= 0.0 {
        return (0.0, 0.0);
    }
    let amp = spec.sway_deg.to_radians() * power.clamp(0.0, 1.0) * left_s.min(1.0);
    let w = std::f32::consts::TAU * spec.sway_hz;
    let yaw = (w * t).sin() * 0.7 + (w * 1.73 * t + 1.1).sin() * 0.3;
    let pitch = (w * 0.81 * t + 0.4).sin() * 0.6 + (w * 2.31 * t).sin() * 0.25;
    (yaw * amp, pitch * amp * 0.6)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::GameData;
    use crate::movement::collision::{Brush, BrushKind};

    fn body(id: u64, x: f32, z: f32) -> Body {
        Body { id, feet: Vec3::new(x, 0.0, z), height: 1.8, radius: 0.35 }
    }

    /// The pulse's reach and strength: full near the blast, falling off to the edge, nothing past it; the stun's
    /// length follows the strength (about 3 to 5 s); the data loads and makes sense.
    #[test]
    fn the_pulse_falls_off_with_distance() {
        let d = GameData::embedded();
        let e = &d.throwables.emp;
        e.validate().unwrap();
        assert!((3.0..=3.5).contains(&e.min_s) && (4.5..=5.0).contains(&e.max_s), "about 3 to 5 s");
        assert_eq!(e.power_at(0.0), 1.0);
        assert_eq!(e.power_at(e.full_m), 1.0);
        let mid = e.power_at((e.full_m + e.radius_m) * 0.5);
        assert!(mid < 1.0 && mid > e.edge_power, "{mid}");
        assert!((e.power_at(e.radius_m) - e.edge_power).abs() < 1e-5);
        assert_eq!(e.power_at(e.radius_m + 0.01), 0.0, "past the reach");
        assert_eq!(e.stun_s(1.0), e.max_s);
        assert_eq!(e.stun_s(0.0), 0.0);
        assert!((e.stun_s(e.edge_power) - (e.min_s + (e.max_s - e.min_s) * e.edge_power)).abs() < 1e-5);
        let bad = EmpSpec { full_m: e.radius_m + 1.0, ..*e };
        assert!(bad.validate().is_err());
    }

    /// Who a pulse reaches: in the open within the radius yes, past it no; through a thin wall yes, behind a thick
    /// one (a building) no; the thrower's side takes `team_power`. Stronger nearer the blast. Deterministic.
    #[test]
    fn the_pulse_reaches_through_thin_walls_but_not_buildings() {
        let d = GameData::embedded();
        let e = &d.throwables.emp;
        let mut world = CollisionWorld::default();
        world.push(Brush::cuboid(Vec3::new(-50.0, -1.0, -50.0), Vec3::new(50.0, 0.0, 50.0), BrushKind::Solid));
        // A thin wall across +x at x = 2 (0.15 m), a thick one across -x at x = -2 (1.5 m).
        world.push(Brush::cuboid(Vec3::new(2.0, 0.0, -3.0), Vec3::new(2.15, 3.0, 3.0), BrushKind::Solid));
        world.push(Brush::cuboid(Vec3::new(-3.5, 0.0, -3.0), Vec3::new(-2.0, 3.0, 3.0), BrushKind::Solid));
        assert!(e.pierce_m >= 0.15 && e.pierce_m < 1.0, "thin walls, not buildings: {}", e.pierce_m);
        let at = Vec3::new(0.0, 0.3, 0.0);
        let r = e.radius_m;
        let bodies = [
            body(1, 0.0, -1.0),       // right by it, in the open
            body(2, 0.0, -(r - 0.5)), // near the edge, in the open
            body(3, 0.0, -(r + 1.0)), // past the reach
            body(4, 3.0, 0.0),        // behind the thin wall
            body(5, -4.0, 0.0),       // behind the thick wall
            body(6, 0.0, 1.5),        // the thrower's side
        ];
        let hits = emp_hits(e, &world, at, &bodies, |id| id == 6);
        let power = |id: u64| hits.iter().find(|h| h.id == id).map(|h| h.power);
        assert_eq!(power(1), Some(1.0), "in the open, close: full");
        let edge = power(2).expect("in reach");
        assert!(edge < 1.0 && edge >= e.edge_power - 1e-4, "weaker near the edge: {edge}");
        assert_eq!(power(3), None, "past the reach");
        assert!(power(4).is_some(), "through a thin wall");
        assert_eq!(power(5), None, "not through a building");
        assert!((power(6).unwrap_or(0.0) - e.team_power).abs() < 1e-4, "the thrower's side takes its share");
        for h in &hits {
            assert!((h.stun_s - e.stun_s(h.power)).abs() < 1e-5);
        }
        assert_eq!(hits, emp_hits(e, &world, at, &bodies, |id| id == 6), "deterministic");
        // The walls measured.
        let thin = solid_along(&world, at, Vec3::new(3.0, 1.2, 0.0), PIERCE_STEP_M);
        assert!((thin - 0.15).abs() < 0.06, "{thin}");
        let thick = solid_along(&world, at, Vec3::new(-4.0, 1.2, 0.0), PIERCE_STEP_M);
        assert!((thick - 1.5).abs() < 0.1, "{thick}");
    }

    /// What a stun does through the player's own step (the host's and the owner's prediction alike): the jetpack will
    /// not light (and a lit one cuts out), the run is slower by the strength (a Phase core resists part of it), a
    /// weaker pulse never shortens a stronger stun, and it wears off on its own after its time, all back to normal.
    #[test]
    fn a_stun_jams_the_jetpack_slows_and_wears_off() {
        use crate::data::Mode;
        use crate::input::{Buttons, InputFrame};
        use crate::items::ItemState;
        use crate::level::Level;
        use crate::movement::{MoveMode, MoveState};
        use crate::player::{Loadout, Wounds, step};
        use crate::weapon::WeaponState;
        let d = GameData::embedded();
        let e = &d.throwables.emp;
        let mut level = Level::default();
        level.world.push(Brush::cuboid(
            Vec3::new(-200.0, -1.0, -200.0),
            Vec3::new(200.0, 0.0, 200.0),
            BrushKind::Solid,
        ));
        let l = Loadout::default_for(&d, Mode::Tdm);
        let hz = d.net.tick_hz;
        // A run of `ticks` from a standstill, stunned at `power` for `stun_s` (0: not stunned).
        let run = |power: f32, stun_s: f32, ticks: u32| {
            let mut ms = MoveState::spawn(Vec3::ZERO, 1.6);
            let mut ws = WeaponState::new(&d, &l.weapon);
            let mut items = ItemState::new(&l.kit);
            let mut wounds = Wounds::default();
            wounds.jam(power, stun_s);
            let input = InputFrame { movement: glam::Vec2::Y, ..Default::default() };
            for _ in 0..ticks {
                step(&d, &level, &l, &mut ms, &mut ws, &mut items, &mut wounds, &input);
            }
            (ms.horizontal_speed(), wounds)
        };
        let (plain, _) = run(0.0, 0.0, hz);
        let (slow, w) = run(1.0, 5.0, hz);
        assert!((slow / plain - (1.0 - e.slow)).abs() < 0.02, "{plain} -> {slow}");
        assert!(w.jammed() && (w.emp_s - (5.0 - 1.0)).abs() < 0.05, "a second of it gone: {}", w.emp_s);
        let (half, _) = run(0.5, 5.0, hz);
        assert!(half > slow && half < plain, "half as strong, half as slow");
        // It wears off: back to full speed and the stun cleared.
        let (after, w) = run(1.0, 0.5, hz * 2);
        assert!(!w.jammed() && w.emp_power == 0.0);
        assert!((after - plain).abs() < 0.02, "{after} vs {plain}");
        // A weaker pulse never shortens or weakens it.
        let mut w = Wounds::default();
        w.jam(1.0, 5.0);
        w.jam(0.3, 3.0);
        assert_eq!((w.emp_s, w.emp_power), (5.0, 1.0));
        // The jetpack: a jump, then a fresh press in the air lights it unstunned, never stunned; stunned mid-flight it
        // cuts out.
        let fly = |stunned_from: Option<u32>| {
            let mut ms = MoveState::spawn(Vec3::ZERO, 1.6);
            ms.fuel = 10.0;
            let mut ws = WeaponState::new(&d, &l.weapon);
            let mut items = ItemState::new(&l.kit);
            let mut wounds = Wounds::default();
            let mut lit = false;
            let mut still_lit = false;
            for i in 0..90u32 {
                if stunned_from == Some(i) {
                    wounds.jam(1.0, 5.0);
                }
                let bits = if i == 0 || i >= 12 { Buttons::JUMP } else { 0 };
                let input = InputFrame { buttons: Buttons(bits), ..Default::default() };
                step(&d, &level, &l, &mut ms, &mut ws, &mut items, &mut wounds, &input);
                lit |= ms.mode == MoveMode::Jetpack;
                still_lit = ms.mode == MoveMode::Jetpack;
            }
            (lit, still_lit)
        };
        assert_eq!(fly(None), (true, true), "unstunned it flies");
        assert_eq!(fly(Some(0)), (false, false), "stunned it never lights");
        let (lit, still) = fly(Some(30));
        assert!(lit && !still, "stunned mid-flight it cuts out");
    }

    /// The sway: none without a stun, bounded by the data's angle times the strength, easing out at the end.
    #[test]
    fn the_view_sways_while_stunned() {
        let d = GameData::embedded();
        let e = &d.throwables.emp;
        assert_eq!(sway(e, 1.0, 0.0, 3.0), (0.0, 0.0));
        let max = e.sway_deg.to_radians();
        let mut most: f32 = 0.0;
        for k in 0..400 {
            let (y, p) = sway(e, 1.0, 3.0, k as f32 * 0.01);
            assert!(y.abs() <= max + 1e-5 && p.abs() <= max + 1e-5);
            most = most.max(y.abs());
        }
        assert!(most > max * 0.5, "it does sway: {most}");
        let (y_end, _) = sway(e, 1.0, 0.1, 0.37);
        let (y_mid, _) = sway(e, 1.0, 3.0, 0.37);
        assert!(y_end.abs() <= y_mid.abs() * 0.11 + 1e-6, "eases out");
    }
}
