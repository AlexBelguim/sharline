//! RIMEWELL: the ice research station on the ice moon (design/maps/ice_station/MAP.md; DIRECTION_LOG 52).
//!
//! A polar station on the moon's ice shelf, 960 x 800 m: the Drill with its derrick in the middle, the Stilts (six
//! modules on stilts) north of it, the Power Plant west, the Cat Barn east, the Radar Knoll and its dome south-east,
//! the Met Garden and the ridge's saddle south, the skiway, the hangar and the slewed plane east, the crevasse field
//! west, and below the 12 m ice cliff the sea ice with the frozen icebreaker.
//!
//! - [`ground`]: the height field (shelf, cliff, sea ice, ridge, knoll and its road, crevasses, pads).
//! - [`layout`]: the buildings and cover as brushes tagged with roles for the art.
//! - [`weather`]: the whiteout, a pure schedule from the raid seed (the signature system, with [`power`]).
//! - [`movers`]: the Pier Lift and the Slump Hoist, on station power.
//! - [`power`]: station power, OFF or FULL, a pure state the turrets read.
//! - [`ice`]: thin ice over the leads (slush you wade out of, never lethal).
//! - [`data`]: `game/assets/data/new_maps/rimewell.ron`, the numbers and the extraction features.
//!
//! First pass: the surface. The ice caves, the Sea Cave, the utilidor, the shaft, the Corkscrew and the Brine Hall
//! come later (BUILD_NOTES.md).

// The simulation's modules under the paths this map's code was written with (it was `vetf_sim::maps::new_maps::<map>`;
// `crate::data` is the map's own data module, so the game's numbers are `vetf_sim::data`).
#[allow(unused_imports)]
use vetf_sim::{ai, bot, build_mode, frontline, input, level, map_env, maps, movement, penetration, raid_clock, rng};

pub mod data;
pub mod ground;
pub mod ice;
pub mod layout;
pub mod movers;
pub mod power;
pub mod weather;

#[cfg(test)]
mod story_tests;
#[cfg(test)]
mod tests;

use crate::level::{Level, SpawnPoint, Team, Zipline};
use crate::maps::Rect;
use crate::maps::design;
use crate::movement::collision::{Brush, TerrainRef};
use glam::Vec3;
use std::sync::Arc;

pub const MAP_ID: &str = "rimewell";
/// The name on the map card (CANON.md; one place, so a rename is one edit).
pub const NAME: &str = "RIMEWELL";

/// Below this the player is dead (nothing on the surface is lower than the sea ice).
pub const KILL_Y: f32 = -30.0;
/// The clip ceiling (MAP.md 4: the derrick's crown is at 48).
pub const CEILING: f32 = 60.0;

/// The ziplines (MAP.md 6): Z1 the radar's supply ropeway, the knoll's top to its mast in the Cat Barn's yard, Z2 the monkey board to the Lab's roof, Z3
/// the cliff-top mast to the ship's foredeck. Each cable is 2.8 m over the deck a rider leaves from or lands on.
pub const ZIPLINES: [((f32, f32, f32), (f32, f32, f32)); 3] = [
    ((594.0, 150.0, 34.8), (593.0, 282.0, 20.0)),
    ((495.0, 433.0, 36.8), (432.0, 515.0, 22.1)),
    ((330.0, 588.0, 18.8), (332.0, 698.0, 11.8)),
];

/// The playable level.
pub fn build() -> Option<Level> {
    Some(build_art().0)
}

/// The level and what its art draws.
pub fn build_art() -> (Level, layout::RimeArt) {
    let mut k = layout::Kit::new();
    layout::build(&mut k);
    // the bounds and the ceiling
    let (x0, y0, x1, y1) = ground::BOUNDS;
    let low = -20.0;
    for r in [
        Rect::new(x0 - 1.0, y0 - 1.0, x0, y1 + 1.0),
        Rect::new(x1, y0 - 1.0, x1 + 1.0, y1 + 1.0),
        Rect::new(x0, y0 - 1.0, x1, y0),
        Rect::new(x0, y1, x1, y1 + 1.0),
    ] {
        k.b.clip(r, low, CEILING);
    }
    k.b.clip(Rect::new(x0, y0, x1, y1), CEILING, CEILING + 1.0);
    let layout::Kit { b, art } = k;
    let mut world = b.finish();
    world.terrain = Some(TerrainRef(Arc::new(ground::field())));
    world.build_index();
    let ziplines =
        ZIPLINES.iter().map(|&(a, b)| Zipline { a: design(a.0, a.1, a.2), b: design(b.0, b.1, b.2) }).collect();
    let level = Level { name: MAP_ID.into(), world, ziplines, spawns: spawns(), kill_y: KILL_Y, doors: vec![] };
    (level, art)
}

/// TDM / FFA spawns: four in each drop-pod zone, the Sea side (S1-S3) team A, the Land side (S4-S6) team B, each
/// facing the drill.
pub fn spawns() -> Vec<SpawnPoint> {
    let d = data::Data::embedded();
    let mut v = Vec::new();
    for z in &d.features.insertion {
        let (x0, y0, x1, y1) = z.rect;
        let along_x = x1 - x0 >= y1 - y0;
        for i in 0..4 {
            let t = (i as f32 + 0.5) / 4.0;
            let (x, y) =
                if along_x { (x0 + (x1 - x0) * t, (y0 + y1) / 2.0) } else { ((x0 + x1) / 2.0, y0 + (y1 - y0) * t) };
            let yaw_deg = (425.0 - y).atan2(485.0 - x).to_degrees();
            let team = match z.side {
                data::Side::Sea => Team::A,
                data::Side::Land => Team::B,
            };
            v.push(SpawnPoint { pos: design(x, y, z.z), yaw: crate::maps::design_yaw(yaw_deg), team: Some(team) });
        }
    }
    v
}

/// The map's scripted movers: the two lifts ([`movers`]). The train, the dish and the serac come later.
pub fn scripted_at(raid: &crate::raid_clock::RaidTime) -> Option<(Vec<Brush>, Vec<Vec3>)> {
    movers::scripted_at(raid)
}

/// The map's raid: its plan, gate and riders, as the registry hands them to `vetf_sim::raid`.
pub mod raid_plan;

/// The map as the simulation's map registry knows it (`vetf_sim::maps::registry`).
pub static DEF: crate::maps::registry::MapDef = crate::maps::registry::MapDef {
    id: MAP_ID,
    build,
    scripted_at,
    kit_mover_pose: movers::kit_pose,
    raid_plan: Some(raid_plan::plan),
    ..crate::maps::registry::MapDef::NONE
};

/// Registers the map with the simulation (again is a no-op).
pub fn register() {
    crate::maps::registry::register(&DEF);
}
