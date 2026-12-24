//! HULLFALL on its bigger ground, as a map of its own beside the old one until Alex has played it: the ship where it lies,
//! the places and the spots, the forest, and the plan's starts and exits. The ground is [`super::land`]'s.

use super::geom::{Frame, Shape, bevy};
use super::kit::{Kit, Piece, Role};
use super::land::{LitterKind, field, frame, ground, land, litter, trees};
use super::layout::KILL_Z;
use super::parts::{Part, pieces as part_pieces};
use super::places::{BURNT_TRUNK, TRUNK};
use super::spots;
use crate::level::{Level, SpawnPoint, Team};
use crate::movement::collision::{CollisionWorld, TerrainRef};
use glam::{Vec2, Vec3};
use std::sync::OnceLock;
use vetf_sim::raid::maps::zoned;
use vetf_sim::raid::{ExtractDef, ExtractKind, RaidPlan};

pub const MAP_ID: &str = "hullfall_new";
/// How high over the ground's highest point a jetpack gets (m).
const CEILING: f32 = 90.0;
/// An exit's ring (m).
const EXIT_R: f32 = 5.0;

/// Everything solid but the ground.
pub fn static_pieces() -> &'static [Piece] {
    static P: OnceLock<Vec<Piece>> = OnceLock::new();
    P.get_or_init(|| {
        let mut out = Vec::new();
        for p in Part::ALL {
            part_pieces(p, frame(p), &mut out);
        }
        spots::pieces(&mut out);
        woods(&mut out);
        bounds(&mut out);
        out
    })
}

/// The trunks, and what lies between them: a thrown tree's stem and roots, a boulder, a log.
fn woods(out: &mut Vec<Piece>) {
    let mut k = Kit::new(out, Frame::WORLD);
    for t in trees() {
        let ((r, h), role) = if t.burnt { (BURNT_TRUNK, Role::BurntTrunk) } else { (TRUNK, Role::Trunk) };
        let h = if t.snap_m > 0.0 { t.snap_m } else { h };
        k.bx((t.at.x - r, t.at.x + r), (t.at.y - r, t.at.y + r), (t.at.z - 0.6, t.at.z + h), role);
    }
    for l in litter() {
        let along = Vec2::from_angle(l.yaw).extend(0.0);
        let u = (along - l.up * along.dot(l.up)).normalize();
        let mut k = Kit::new(out, Frame { o: l.at, u, v: l.up.cross(u), w: l.up });
        let one = l.pick % 2 == 1;
        match l.kind {
            LitterKind::Thrown => {
                let long = if one { 12.0 } else { 14.0 };
                k.cuboid(Vec3::new(0.0, -0.26, 0.1), Vec3::new(long * 0.62, 0.26, 0.85), Role::Logs);
                k.cuboid(Vec3::new(-0.35, -1.1, -0.3), Vec3::new(0.25, 1.1, 1.7), Role::Logs);
            }
            LitterKind::Rock => {
                let r = if one { 0.55 } else { 0.9 };
                k.shape(Shape::cuboid(Vec3::new(-0.75, -0.6, -0.3) * r, Vec3::new(0.75, 0.6, 0.82) * r), Role::Rock);
            }
            LitterKind::Log => k.cuboid(Vec3::new(-2.5, -0.24, 0.0), Vec3::new(2.5, 0.24, 0.5), Role::Logs),
        }
    }
}

/// Invisible walls round the area, and a ceiling.
fn bounds(out: &mut Vec<Piece>) {
    let (x0, y0, x1, y1) = land().area;
    // a step in from the ground's edge
    let (x0, y0, x1, y1) = (x0 + 4.0, y0 + 4.0, x1 - 4.0, y1 - 4.0);
    let z = (KILL_Z - 10.0, CEILING + 1.0);
    let mut k = Kit::new(out, Frame::WORLD);
    k.bx((x0 - 2.0, x0), (y0 - 2.0, y1 + 2.0), z, Role::Clip);
    k.bx((x1, x1 + 2.0), (y0 - 2.0, y1 + 2.0), z, Role::Clip);
    k.bx((x0, x1), (y0 - 2.0, y0), z, Role::Clip);
    k.bx((x0, x1), (y1, y1 + 2.0), z, Role::Clip);
    k.bx((x0, x1), (y0, y1), (CEILING, CEILING + 1.0), Role::Clip);
}

/// The plan's starts, facing the middle; the west half is team A's.
pub fn spawns() -> Vec<SpawnPoint> {
    let (x0, y0, x1, y1) = land().area;
    let mid = Vec2::new(x0 + x1, y0 + y1) * 0.5;
    let at = |&p: &Vec2| {
        let d = mid - p;
        // the highest ground under the feet
        let r = 0.33;
        let z = [(0.0, 0.0), (r, r), (-r, r), (r, -r), (-r, -r)]
            .iter()
            .map(|&(x, y)| ground(p + Vec2::new(x, y)))
            .fold(f32::MIN, f32::max);
        SpawnPoint {
            pos: bevy(p.extend(z + 0.01)),
            yaw: crate::maps::design_yaw(d.y.atan2(d.x).to_degrees()),
            team: Some(if p.x < mid.x { Team::A } else { Team::B }),
        }
    };
    land().starts.iter().map(at).collect()
}

pub fn build() -> Option<Level> {
    let mut world = CollisionWorld::default();
    static_pieces().iter().for_each(|p| world.push(p.brush()));
    world.terrain = Some(TerrainRef(field().clone()));
    world.build_index();
    let spawns = spawns();
    Some(Level { name: MAP_ID.into(), world, ziplines: vec![], spawns, kill_y: KILL_Z, doors: vec![] })
}

/// The raid: a zone a start, and the exits the plan has open from the first minute. The four that want something (a fuel
/// cell, the Listener awake, no backpack, a key) come with the power boards.
fn plan(_: &Level) -> RaidPlan {
    let mut p = RaidPlan::new(MAP_ID);
    let zones: Vec<String> = (1..=land().starts.len()).map(|i| format!("start_{i}")).collect();
    p.spawns = zoned(spawns(), &zones, 1);
    for (i, e) in land().exits.iter().enumerate().filter(|(_, e)| e.open) {
        let mut x = ExtractDef::new(&format!("exit_{}", i + 1), &e.name, e.at.extend(ground(e.at)), EXIT_R);
        x.kind = ExtractKind::Always;
        p.extracts.push(x);
    }
    p.switches = super::power::switches();
    p
}

pub static DEF: crate::maps::registry::MapDef = crate::maps::registry::MapDef {
    id: MAP_ID,
    build,
    raid_plan: Some(plan),
    mover_of: super::power::lock_of,
    ..crate::maps::registry::MapDef::NONE
};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::land::GORGE;
    use crate::layout::river_dist;

    fn level() -> &'static Level {
        static L: OnceLock<Level> = OnceLock::new();
        L.get_or_init(|| build().unwrap())
    }

    fn brush_free(p: &Piece, mid: Vec3) -> bool {
        let mut w = CollisionWorld::default();
        w.push(p.brush());
        w.build_index();
        w.box_free(mid, Vec3::new(0.3, 0.9, 0.3))
    }

    #[test]
    fn everybody_starts_on_the_ground_with_room_to_stand() {
        let l = level();
        assert!(l.spawns.len() >= 12);
        for s in &l.spawns {
            let mid = s.pos + Vec3::Y * 0.95;
            let by: Vec<_> =
                static_pieces().iter().filter(|p| !brush_free(p, mid)).map(|p| format!("{:?}", p.role)).collect();
            assert!(l.world.box_free(mid, Vec3::new(0.3, 0.9, 0.3)), "{} is inside {by:?} or the ground", s.pos);
            let t = l.world.trace_box(mid, mid - Vec3::Y * 2.0, Vec3::new(0.3, 0.9, 0.3));
            assert!(t.hit() && t.end.y > mid.y - 0.4, "nothing under {}", s.pos);
        }
    }

    #[test]
    fn an_open_exit_is_clear_and_never_under_a_roof() {
        let l = level();
        let p = plan(l);
        assert!(p.extracts.len() >= 4);
        for x in &p.extracts {
            for i in 0..8 {
                let a = Vec2::from_angle(i as f32 * std::f32::consts::FRAC_PI_4) * (EXIT_R - 1.0);
                let at = x.at.truncate() + a;
                let from = bevy(at.extend(ground(at) + 0.5));
                let t = l.world.trace_box(from, from.with_y(CEILING - 1.0), Vec3::new(0.3, 0.05, 0.3));
                assert!(!t.hit() && !t.start_solid, "something over {} at {at}", x.name);
            }
        }
    }

    /// Each road over the gorge has a bridge that a player can walk from rim to rim.
    #[test]
    fn a_bridge_carries_each_road_over_the_gorge() {
        let l = level();
        let over: Vec<_> = super::spots::placed().iter().filter(|(s, _)| s.name.ends_with(" bridge")).collect();
        assert_eq!(over.len(), 2);
        for (s, f) in over {
            // on the side that still stands
            let mut last = f64::NAN;
            for i in -72i32..=72 {
                let free = [1.5f32, 0.6, 3.2, -1.0].iter().find_map(|&y| {
                    let mut p = f.p(Vec3::new(i as f32 * 0.5, y, 1.3));
                    // past the bridge the road bends and climbs: along it, on from where the last step stood
                    if i.abs() > 50 {
                        let near = land().roads.iter().map(|r| river_dist(r, p.truncate()));
                        let on = near.min_by(|a, b| a.0.total_cmp(&b.0)).expect("a road").1;
                        p = (on + Vec2::Y * (y - 1.5)).extend(p.z);
                    }
                    if !last.is_nan() {
                        p.z = last as f32 + 1.3;
                    }
                    let t = l.world.trace_box(bevy(p), bevy(p - Vec3::Z * 4.0), Vec3::new(0.3, 0.05, 0.3));
                    (t.hit() && !t.start_solid && (last.is_nan() || (t.end.y as f64 - last).abs() < 0.5))
                        .then_some(t.end.y as f64)
                });
                last = free.unwrap_or_else(|| {
                    let on = |i: i32| f.p(Vec3::new(i as f32 * 0.5, 1.5, 0.0));
                    let rise: Vec<_> = (i - 6..=i + 6).map(|i| format!("{:.2}", ground(on(i).truncate()))).collect();
                    panic!("{}: no way on at {} m, {}, from {last:.2}; ground {rise:?}", s.name, i as f32 * 0.5, on(i))
                });
            }
        }
    }

    /// No tree or rock in a road.
    #[test]
    fn the_roads_are_free() {
        let l = level();
        let mut bad = Vec::new();
        for r in &land().roads {
            for w in r.windows(2) {
                let n = (w[0].distance(w[1]) / 2.0).ceil() as i32;
                for i in 0..n {
                    let p = w[0].lerp(w[1], i as f32 / n as f32);
                    let c = bevy(p.extend(ground(p) + 1.5));
                    // the ship ploughed over some of them
                    let by_her = super::super::land::Ground::scar_at(p).is_some_and(|s| s.0 < 30.0);
                    // off the area's edge, over the gorge (its bridges have their own test), or where something of a
                    // place was left standing in it on purpose
                    let (x0, y0, x1, y1) = land().area;
                    let out = p.x < x0 + 6.0 || p.x > x1 - 6.0 || p.y < y0 + 6.0 || p.y > y1 - 6.0;
                    let bridge = |(s, f): &(&super::spots::Spot, Frame)| {
                        s.name.ends_with(" bridge") && f.o.truncate().distance(p) < 36.0
                    };
                    let gorge =
                        river_dist(&land().river, p).0 < GORGE.1 + 1.0 || super::spots::placed().iter().any(bridge);
                    let kept = land().places.iter().any(|c| c.at.distance(p) < c.r);
                    if !(by_her || out || gorge || kept || l.world.box_free(c, Vec3::new(1.0, 0.7, 1.0))) {
                        let mut only = CollisionWorld::default();
                        static_pieces().iter().for_each(|p| only.push(p.brush()));
                        only.build_index();
                        let by = if only.box_free(c, Vec3::new(1.0, 0.7, 1.0)) { "the ground" } else { "something" };
                        bad.push(format!("{p} by {by}"));
                    }
                }
            }
        }
        assert!(bad.is_empty(), "blocked at {}", bad.join(", "));
    }
}
