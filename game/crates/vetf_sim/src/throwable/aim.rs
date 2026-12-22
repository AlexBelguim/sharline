//! The worked-out throw: you look at a spot and the robot finds the throw that ends up there, its bounces and roll
//! included, by flying it a few times ([`predict_launch`]: the simulation's own flight, so what is drawn is what
//! happens). The host and the thrower's prediction work it out from the same view on the tick it leaves the hand;
//! nothing about it is sent by the client.

use super::{Launch, PredictedPath, ThrowKind, ThrowSpec, ThrowStyle, ThrowablesFile, launch, predict_launch};
use crate::input::view_dir;
use crate::level::Level;
use glam::Vec3;
use serde::{Deserialize, Serialize};

/// `throwables.ron` `throw.aim`.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct AimSpec {
    /// The farthest spot it aims for (m from the eye); looking farther, or at the sky, it aims this far out.
    pub max_range_m: f32,
    /// How far above the line of sight it leaves, and the flat throw tried when that arc is blocked.
    pub arc_deg: f32,
    pub low_arc_deg: f32,
    /// The softest throw.
    pub min_speed_mps: f32,
    /// Most test flights an arc.
    pub tries: u8,
    /// Near enough to the spot (m).
    pub close_m: f32,
    /// Ending farther off the spot than this (m), the arc counts as blocked.
    pub blocked_m: f32,
    /// How near the spot on a wall it has to hit (m), or a lower arc is tried.
    pub wall_m: f32,
}

/// The steepest throw (degrees up).
const STEEPEST_DEG: f32 = 78.0;
/// How far under a spot in the air its floor is looked for (m).
const FLOOR_BELOW_M: f32 = 60.0;

/// A throw worked out.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Solved {
    pub origin: Vec3,
    pub vel: Vec3,
    /// How hard, as a charge (it sets a smoke's fuse).
    pub charge: u16,
    /// The spot aimed for.
    pub target: Vec3,
    /// Its flight, and how far off the spot it ends (m).
    pub path: PredictedPath,
    pub miss_m: f32,
}

/// The speed that takes a throw leaving `up` radians above level through a point `x` m ahead and `dy` m up, under
/// `gravity` (None: it cannot get there at any speed).
pub fn speed_through(x: f32, dy: f32, up: f32, gravity: f32) -> Option<f32> {
    let rise = x * up.tan() - dy;
    (rise > 1e-3 && x > 1e-3).then(|| (gravity * x * x / (2.0 * up.cos().powi(2) * rise)).sqrt())
}

fn charge_of(t: &ThrowSpec, speed: f32) -> u16 {
    let c = (speed / t.speed_mps.max(1e-3) - 1.0) / (t.charged_speed_mult - 1.0).max(1e-3);
    (c.clamp(0.0, 1.0) * u16::MAX as f32).round() as u16
}

/// The throw of `kind` from `eye` that ends up where the view (`yaw`, `pitch`) points. The thrower's own movement is
/// allowed for: running does not carry it past the spot.
pub fn solve_throw(
    data: &ThrowablesFile,
    level: &Level,
    kind: ThrowKind,
    eye: Vec3,
    yaw: f32,
    pitch: f32,
    dt: f32,
) -> Solved {
    let t = &data.throw;
    let a = &t.aim;
    let (origin, _) = launch(t, &level.world, eye, Vec3::ZERO, yaw, pitch);
    // The spot: what the view meets; nothing in range, the floor under the farthest point it looks at.
    let mut target = eye + view_dir(yaw, pitch) * a.max_range_m;
    let mut seen = level.world.trace_throwable(eye, target, Vec3::ZERO);
    if !seen.hit() {
        seen = level.world.trace_throwable(target, target - Vec3::Y * FLOOR_BELOW_M, Vec3::ZERO);
    }
    if seen.hit() {
        target = seen.end;
    }
    // On a floor it ends there, rolled out; a wall (or anything a molotov breaks on) it hits there.
    let rolls = kind != ThrowKind::Molotov && seen.hit() && seen.normal.y > 0.7;
    let to = target - origin;
    let ahead = to.with_y(0.0);
    let x = ahead.length();
    let ahead = ahead.normalize_or(view_dir(yaw, 0.0));
    let max_ticks = (data.projectile.max_flight_s / dt.max(1e-6)).ceil() as u32 + 2;
    let mut best: Option<Solved> = None;
    // High first; under a roof's edge a middling one, then a flat one.
    for arc in [a.arc_deg, (a.arc_deg + a.low_arc_deg) * 0.5, a.low_arc_deg] {
        // Always over the straight line to the spot, or no speed gets there.
        let least = to.y.atan2(x.max(1e-3)) + 5f32.to_radians();
        let up = (pitch + arc.to_radians()).max(least).min(STEEPEST_DEG.to_radians());
        let mut reach = x;
        for _ in 0..a.tries.max(1) {
            let speed = speed_through(reach, to.y, up, data.projectile.gravity)
                .unwrap_or(f32::MAX)
                .clamp(a.min_speed_mps, t.speed_mps * t.charged_speed_mult);
            let vel = (ahead * up.cos() + Vec3::Y * up.sin()) * speed;
            let charge = charge_of(t, speed);
            let l = Launch { kind, origin, vel, charge, style: ThrowStyle::Aimed, ..Default::default() };
            let path = predict_launch(data, level, &l, dt, max_ticks);
            let end = path.burst.or(path.points.last().copied()).unwrap_or(origin);
            let miss_m = if rolls {
                (end - target).with_y(0.0).length().max((end.y - target.y).abs() - 0.3)
            } else {
                path.points.iter().map(|p| p.distance(target)).fold(f32::MAX, f32::min)
            };
            if best.as_ref().is_none_or(|b| miss_m < b.miss_m) {
                best = Some(Solved { origin, vel, charge, target, path, miss_m });
            }
            if !rolls || miss_m <= a.close_m {
                break;
            }
            // It rolled on (or fell short): throw for a spot that much nearer (or farther).
            let got = (end - origin).dot(ahead).max(0.1);
            reach *= (x / got).clamp(0.4, 1.6);
        }
        // A wall it hits right on the spot, or something was in the way (one flight an arc, so trying on is cheap).
        let good = if rolls { a.blocked_m } else { a.wall_m };
        if best.as_ref().is_some_and(|b| b.miss_m <= good) {
            break;
        }
    }
    best.unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::data::GameData;
    use crate::movement::collision::{Brush, BrushKind};
    use crate::throwable::{Flight, Projectile, ThrowId};

    const DT: f32 = 1.0 / 60.0;
    const EYE: Vec3 = Vec3::new(0.0, 1.6, 0.0);

    fn yard() -> Level {
        let mut level = Level { kill_y: -100.0, ..Default::default() };
        level.world.push(Brush::cuboid(Vec3::new(-200., -1., -200.), Vec3::new(200., 0., 200.), BrushKind::Solid));
        level
    }

    /// The pitch that looks at the floor `m` ahead.
    fn look(m: f32) -> f32 {
        -(EYE.y / m).atan()
    }

    #[test]
    fn a_smoke_ends_up_where_you_look() {
        let d = GameData::embedded();
        let level = yard();
        for m in [3.0, 5.0, 8.0, 12.0, 18.0, 25.0] {
            let s = solve_throw(&d.throwables, &level, ThrowKind::Smoke, EYE, 0.0, look(m), DT);
            let end = s.path.burst.expect("it pops");
            assert!((s.target.z + m).abs() < 0.05, "it aims for the spot: {}", s.target);
            assert!(end.distance(s.target) < 0.5, "{m} m: ends {end}, {:.2} m off", s.miss_m);
        }
    }

    #[test]
    fn a_molotov_breaks_where_you_look_on_the_floor_and_on_a_wall() {
        let d = GameData::embedded();
        let mut level = yard();
        level.world.push(Brush::cuboid(Vec3::new(-20., 0., -11.), Vec3::new(20., 6., -10.), BrushKind::Solid));
        for pitch in [look(4.0), look(8.0), 0.0, 0.2] {
            let s = solve_throw(&d.throwables, &level, ThrowKind::Molotov, EYE, 0.0, pitch, DT);
            assert!(s.path.bounces.is_empty() && s.path.burst.is_some());
            assert!(s.miss_m < 0.5, "pitch {pitch}: {:.2} m off", s.miss_m);
        }
    }

    /// A roof's edge over the spot keeps the high throw out; a middling one goes in under it.
    #[test]
    fn a_roof_edge_gets_a_middling_throw() {
        let d = GameData::embedded();
        let mut level = yard();
        level.world.push(Brush::cuboid(Vec3::new(-20., 0., -19.), Vec3::new(20., 6., -18.), BrushKind::Solid));
        let high = solve_throw(&d.throwables, &level, ThrowKind::Smoke, EYE, 0.0, 0.0, DT);
        let edge = (Vec3::new(-20., 2.2, -18.), Vec3::new(20., 2.9, -16.8));
        let inside = |p: &Vec3| p.cmpge(edge.0).all() && p.cmple(edge.1).all();
        assert!(high.path.points.iter().any(inside), "the edge is in the high throw's way");
        level.world.push(Brush::cuboid(edge.0, edge.1, BrushKind::Solid));
        let s = solve_throw(&d.throwables, &level, ThrowKind::Smoke, EYE, 0.0, 0.0, DT);
        let up = |s: &Solved| s.vel.normalize().y.asin().to_degrees();
        assert!(s.miss_m < d.throwables.throw.aim.wall_m, "{:.2} m off", s.miss_m);
        assert!(up(&s) < up(&high) - 5.0 && up(&s) > d.throwables.throw.aim.low_arc_deg + 5.0, "{}", up(&s));
    }

    /// A smoke off a wall: the kick knows it is a wall, square to it, and which way it goes on.
    #[test]
    fn a_wall_bounce_is_a_wall_kick() {
        let d = GameData::embedded();
        let mut level = yard();
        level.world.push(Brush::cuboid(Vec3::new(-20., 0., -11.), Vec3::new(20., 6., -10.), BrushKind::Solid));
        let s = solve_throw(&d.throwables, &level, ThrowKind::Smoke, EYE, 0.4, 0.0, DT);
        let k = s.path.kicks[0];
        assert!(k.wall() && k.normal.z > 0.99, "{k:?}");
        assert!(k.came.z < 0.0 && k.went.z > 0.0 && k.came.x * k.went.x > 0.0, "{k:?}");
        assert!(s.path.kicks[1..].iter().any(|k| !k.wall()), "then the floor");
        assert_eq!(s.path.kicks.len(), s.path.bounces.len());
    }

    /// The drawn path is the flight: the projectile launched so passes through the same points and pops at its end.
    #[test]
    fn the_path_is_the_flight() {
        let d = GameData::embedded();
        let level = yard();
        let s = solve_throw(&d.throwables, &level, ThrowKind::Smoke, EYE, 0.7, look(11.0), DT);
        let l = Launch {
            kind: ThrowKind::Smoke,
            origin: s.origin,
            vel: s.vel,
            charge: s.charge,
            style: ThrowStyle::Aimed,
            ..Default::default()
        };
        let mut p = Projectile::new(ThrowId { owner: 1, seq: 1 }, &l);
        let burst = (0..2000).find_map(|_| match p.step(&d.throwables, &level, DT) {
            Flight::Burst { at } => Some(at),
            _ => {
                assert!(s.path.points.contains(&p.pos));
                None
            }
        });
        assert_eq!(burst, s.path.burst);
    }

    /// Past its range (or at the sky) it goes as far as it aims, and looking higher only lobs it higher.
    #[test]
    fn looking_higher_lobs_it_higher() {
        let d = GameData::embedded();
        let level = yard();
        let top = |pitch: f32| {
            let s = solve_throw(&d.throwables, &level, ThrowKind::Smoke, EYE, 0.0, pitch, DT);
            assert!(s.vel.is_finite());
            s.path.points.iter().map(|p| p.y).fold(0.0, f32::max)
        };
        assert!(top(0.3) > top(0.0) + 1.0);
        // Straight up and straight down are still throws.
        top(crate::input::MAX_PITCH);
        top(-crate::input::MAX_PITCH);
    }

    /// Under a low roof the high arc is blocked: it throws flat, and still gets there.
    #[test]
    fn a_low_roof_gets_a_flat_throw() {
        let d = GameData::embedded();
        let mut level = yard();
        level.world.push(Brush::cuboid(Vec3::new(-20., 2.6, -40.), Vec3::new(20., 3., 5.), BrushKind::Solid));
        let s = solve_throw(&d.throwables, &level, ThrowKind::Molotov, EYE, 0.0, look(12.0), DT);
        assert!(s.miss_m < 1.0, "{:.2} m off", s.miss_m);
        assert!(s.vel.normalize().y < 0.35, "flat: {}", s.vel);
    }
}
