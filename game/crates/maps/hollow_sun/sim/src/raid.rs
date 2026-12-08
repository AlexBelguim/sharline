//! HOLLOW SUN's extraction features (MAP.md 7-8) on the ground: the drop-pod points, the extracts and whether each is
//! open at a moment, KILN's spawn points and patrol, and the machines' groups. The numbers are the RON's
//! ([`super::data::Raid`]); this puts them on the level (each point's z is the surface under it).

use super::data::{ExtractKind, HollowSunData, Side};
use super::movers;
use super::vent::{Schedule, VentState};
use glam::{Vec2, Vec3};

/// The surface's height under a design point: the highest walkable top under it (the ground, or a deck), traced down
/// in the level from above.
pub fn surface(level: &crate::level::Level, x: f32, y: f32, from_z: f32) -> Option<f32> {
    let from = crate::maps::design(x, y, from_z);
    let t = level.world.trace_box(from, from - glam::Vec3::Y * 200.0, Vec3::ZERO);
    (t.hit() && !t.start_solid).then_some(t.end.y)
}

/// A drop-pod point: (zone id, side, design point on the ground).
pub fn insertion_points(level: &crate::level::Level) -> Vec<(String, Side, Vec3)> {
    let d = HollowSunData::get();
    let mut v = Vec::new();
    for z in &d.raid.insertion {
        for &(x, y) in &z.points {
            if let Some(h) = surface(level, x, y, 130.0) {
                v.push((z.id.clone(), z.side, Vec3::new(x, y, h)));
            }
        }
    }
    v
}

/// The drop-pod points as spawn points for an extraction raid (the hookup's one call): team A the west side, team B
/// the east, each facing the gorge's middle.
pub fn raid_spawns(level: &crate::level::Level) -> Vec<crate::level::SpawnPoint> {
    insertion_points(level)
        .into_iter()
        .map(|(_, side, p)| {
            let to = Vec2::new(640.0, 520.0) - p.truncate();
            crate::level::SpawnPoint {
                pos: crate::maps::design(p.x, p.y, p.z),
                yaw: crate::maps::design_yaw(to.y.atan2(to.x).to_degrees()),
                team: Some(if side == Side::East { crate::level::Team::B } else { crate::level::Team::A }),
            }
        })
        .collect()
}

/// Whether extract `id` can be used at `t` (seconds from the raid's start), given whether BLACK START is on.
/// - UPLINK (PowerGated): only with power.
/// - CLIFF LIFT (Ride): while the cage stands at the head (the ride out is the cage reaching it).
/// - OVERLAND TRAM (Timed): while the cabin is docked: from each call for `dwell_s`.
/// - DRAIN ADIT (WaterGated): unless the river is high.
pub fn extract_open(id: &str, t: f32, power: bool, schedule: &Schedule) -> bool {
    let d = HollowSunData::get();
    let Some(x) = d.raid.extracts.iter().find(|x| x.id == id) else { return false };
    match x.kind {
        ExtractKind::PowerGated => power,
        ExtractKind::Ride => movers::cage_at(t) >= movers::track_len() - 0.01,
        ExtractKind::Timed => d.overland_tram.calls_s.iter().any(|&c| t >= c && t < c + d.overland_tram.dwell_s),
        ExtractKind::WaterGated => VentState::at(schedule, t).adit_open(),
    }
}

/// KILN's patrol for the vent clock's phase at `t` (MAP.md 8.4): to the reactor in the warning, round the dam in the
/// vent, its round of the halls when quiet.
pub fn boss_patrol(t: f32, schedule: &Schedule) -> &'static [(f32, f32, f32)] {
    let p = &HollowSunData::get().raid.boss.patrol;
    match VentState::at(schedule, t).phase() {
        super::vent::Phase::Warning => &p.warning,
        super::vent::Phase::Venting | super::vent::Phase::Aftermath => &p.vent,
        super::vent::Phase::Quiet => &p.quiet,
    }
}

/// Every point the RON names, for the tests: (what, design x, y, and the floor's z or None for "the ground there").
pub fn all_points() -> Vec<(String, Vec2, Option<f32>)> {
    let r = &HollowSunData::get().raid;
    let mut v: Vec<(String, Vec2, Option<f32>)> = Vec::new();
    let z3 = |p: &(f32, f32, f32)| (Vec2::new(p.0, p.1), (p.2 != 0.0).then_some(p.2));
    for z in &r.insertion {
        v.extend(z.points.iter().map(|p| (format!("insertion {}", z.id), Vec2::new(p.0, p.1), None)));
    }
    v.extend(r.extracts.iter().map(|x| (format!("extract {}", x.id), Vec2::new(x.at.0, x.at.1), None)));
    for s in &r.boss.spawns {
        let (p, z) = z3(&s.at);
        v.push((format!("boss {}", s.id), p, z));
    }
    for (name, ps) in [
        ("patrol warning", &r.boss.patrol.warning),
        ("patrol vent", &r.boss.patrol.vent),
        ("patrol quiet", &r.boss.patrol.quiet),
    ] {
        for q in ps.iter() {
            let (p, z) = z3(q);
            v.push((name.to_string(), p, z));
        }
    }
    for m in &r.machines {
        for q in &m.points {
            let (p, z) = z3(q);
            v.push((format!("machines {}", m.group), p, z));
        }
    }
    v
}
