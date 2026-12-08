//! Each map's raid: its adapter from the map's own data (spawns, extracts, switches) to a [`RaidPlan`], and its gate
//! (the extract kinds only the map can answer) and switch rule. `raid.ron` then adds what the maps' data leaves out
//! ([`RaidPlan::with_data`]).
//!
//! The adapters live with their maps (each map crate's `raid_plan.rs`: LANTERN REEF, HULLFALL, HOLLOW SUN, SKYFOOT,
//! RIMEWELL), which register them ([`crate::maps::registry::MapDef::raid_plan`]); this module holds what they share.
//!
//! Landfall Valley's plan comes from its placements ([`from_placements`]), which the game holds.

use super::{ExtractDef, ExtractKind, RaidPlan, RaidSpawn};
use crate::build_mode::{ExtractMarker, Placements};
use crate::level::{Level, Team};
use glam::Vec3;

/// The plan of a code-built map, before raid.ron (`None`: not an extraction map).
pub fn plan(map: &str, level: &Level) -> Option<RaidPlan> {
    crate::maps::registry::get(map).and_then(|d| d.raid_plan).map(|plan| plan(level))
}

/// Every map with a plan (registered with one), in the order they were registered.
pub fn maps() -> Vec<&'static str> {
    crate::maps::registry::ids()
        .into_iter()
        .filter(|id| crate::maps::registry::get(id).is_some_and(|d| d.raid_plan.is_some()))
        .collect()
}

/// A design-frame point of a data triple.
pub fn v3(t: (f32, f32, f32)) -> Vec3 {
    Vec3::new(t.0, t.1, t.2)
}

/// Spawn points by zone: `points[i]` belongs to `zones[i / per]`.
pub fn zoned(points: Vec<crate::level::SpawnPoint>, zones: &[String], per: usize) -> Vec<RaidSpawn> {
    points
        .into_iter()
        .enumerate()
        .map(|(i, s)| RaidSpawn {
            pos: s.pos,
            yaw: s.yaw,
            side: s.team,
            zone: zones.get(i / per.max(1)).cloned().unwrap_or_default(),
        })
        .collect()
}

// ---------------------------------------------------------------------------------------------- builder markers

/// A builder extract marker (`placements.ron`, SKYFOOT's `fill.extracts`) as an extract: a box or a cylinder, its
/// stand time (`duration_seconds`), its kind from the marker's (`always`; `timed` from `opens_at_seconds`; `item`
/// with `required_item`; a "no backpack" condition), anything else a [`ExtractKind::Condition`] the map's gate answers.
pub fn from_marker(m: &ExtractMarker, origin: [f64; 3]) -> ExtractDef {
    let at = Vec3::new(
        (m.position[0] - origin[0]) as f32,
        (m.position[1] - origin[1]) as f32,
        (m.position[2] - origin[2]) as f32,
    );
    let mut x = ExtractDef::new(&m.id, &m.name, at, m.radius_m as f32);
    if m.shape == "box"
        && let Some(s) = m.size_m
    {
        x.half_xy = Some((s[0] as f32 / 2.0, s[1] as f32 / 2.0));
        x.above_m = s[2] as f32;
    }
    let p = &m.parameters;
    if let Some(s) = p.duration_seconds.filter(|_| m.kind != "timed" && m.kind != "item") {
        x.stand_s = s as f32;
    }
    let condition = p.condition.as_deref().unwrap_or("").to_ascii_lowercase();
    x.kind = match m.kind.as_str() {
        "always" => ExtractKind::Always,
        "timed" => {
            let from = p.opens_at_seconds.unwrap_or(0.0) as f32;
            let to = p.duration_seconds.map_or(f32::MAX, |d| from + d as f32);
            ExtractKind::Timed { windows: vec![(from, to)] }
        }
        "item" => match &p.required_item {
            Some(item) => ExtractKind::Item {
                item: item.clone(),
                warm_up_s: 0.0,
                open_s: p.duration_seconds.map_or(f32::MAX, |d| d as f32),
                each: false,
            },
            None => ExtractKind::Condition,
        },
        _ if condition.contains("no backpack") => {
            x.no_backpack = true;
            ExtractKind::Always
        }
        _ => ExtractKind::Condition,
    };
    x
}

/// A builder spawn marker's side: `team` "a"/"west"/"north"/"sea" is side A, "b"/"east"/"south"/"land" side B.
pub fn marker_side(team: Option<&str>) -> Option<Team> {
    match team.map(str::to_ascii_lowercase).as_deref() {
        Some("a" | "west" | "north" | "sea") => Some(Team::A),
        Some("b" | "east" | "south" | "land") => Some(Team::B),
        _ => None,
    }
}

/// The plan of a map whose raid is all builder markers (Landfall Valley's `placements.ron`): its `extraction` (and
/// `all`) spawns and extracts.
pub fn from_placements(map: &str, p: &Placements) -> RaidPlan {
    let mut plan = RaidPlan::new(map);
    let ours = |mode: &str| mode == "all" || mode == "extraction";
    plan.spawns = p
        .spawns
        .iter()
        .filter(|s| ours(&s.mode))
        .map(|s| {
            let [x, y, z] = crate::build_mode::collision::design_to_bevy(s.position, p.origin);
            RaidSpawn {
                pos: Vec3::new(x as f32, y as f32, z as f32),
                yaw: crate::maps::design_yaw(s.yaw_deg as f32),
                side: marker_side(s.team.as_deref()),
                zone: s.group.clone().unwrap_or_default(),
            }
        })
        .collect();
    plan.extracts = p.extracts.iter().filter(|e| ours(&e.mode)).map(|e| from_marker(e, p.origin)).collect();
    plan
}
