//! LANTERN REEF's raid features as data (the numbers are in `lantern_reef.ron`'s `raid`; the container and loose-loot
//! spots in `game/assets/maps/lantern_reef/loot.ron`, design/systems/LOOT_SPAWNS.md):
//!
//! - the TDM spawns: team A in the north insertion zones (S1-S3), team B in the south (S4-S6), four a zone;
//! - the extracts, the boss (UNDERTOW, in PvP raids too: DL 52) and the machine groups, in the design frame, and the
//!   breach's eel spawns ([`super::breach`]).

use super::data::{Extract, Insertion, ReefData};
use super::layout::seabed_z;
use crate::level::{SpawnPoint, Team};
use crate::maps::{design, design_yaw};
use glam::{Vec2, Vec3};

/// Spawn points a zone (a 2 x 2 grid inset from its rect).
pub const PER_ZONE: usize = 4;
const INSET: f32 = 5.0;

/// The spot in an insertion zone where its spawns are (design x, y): a grid, clear of the zone's edges.
pub fn zone_points(z: &Insertion) -> Vec<Vec2> {
    let (x0, y0, x1, y1) = z.rect;
    let (ix, iy) = (INSET.min((x1 - x0) / 4.0), INSET.min((y1 - y0) / 4.0));
    let (ax, bx, ay, by) = (x0 + ix, x1 - ix, y0 + iy, y1 - iy);
    vec![Vec2::new(ax, ay), Vec2::new(bx, ay), Vec2::new(ax, by), Vec2::new(bx, by)]
}

/// Where a zone's spawns face: the Commons.
fn facing(p: Vec2) -> f32 {
    let d = super::layout::COMMONS.c - p;
    d.y.atan2(d.x).to_degrees()
}

/// Team A in the north zones, team B in the south: [`PER_ZONE`] each, on the seabed, facing the city.
pub fn team_spawns() -> Vec<SpawnPoint> {
    let mut out = Vec::new();
    for z in &ReefData::get().raid.insertions {
        let team = if z.side == "north" { Team::A } else { Team::B };
        for p in zone_points(z) {
            out.push(SpawnPoint { pos: design(p.x, p.y, seabed_z(p.y)), yaw: design_yaw(facing(p)), team: Some(team) });
        }
    }
    out
}

/// A design-frame point of the data's triples.
pub fn at(t: (f32, f32, f32)) -> Vec3 {
    Vec3::new(t.0, t.1, t.2)
}

/// The extracts a side may use ("all" counts for both).
pub fn extracts_for(side: &str) -> impl Iterator<Item = &'static Extract> {
    ReefData::get().raid.extracts.iter().filter(move |e| e.for_side == "all" || e.for_side == side)
}
