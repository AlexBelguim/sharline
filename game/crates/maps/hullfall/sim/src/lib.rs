//! HULLFALL: the crashed colony hauler on the planet (design/maps/colony_wreck/MAP.md; the relay is the Listener,
//! CANON.md). A 1000 x 800 m forest map: the impact scar runs 660 m from the north-east to the river gorge, with the
//! hauler's broken sections along it (the Tail, Hold Aft, Hold Fore and the Bow, which hangs over the gorge and settles
//! three times a raid).
//!
//! - [`layout`]: the numbers (the scar's (s, t) frame, the gorge, the crater, the places);
//! - [`terrain`]: the ground, one height field;
//! - [`hulls`], [`bow`], [`places`]: the solids, each with its [`kit::Role`] for the art;
//! - [`raid`]: spawns, ziplines, extracts and the PvE points; [`data`]: `hullfall.ron`.

// The simulation's modules under the paths this map's code was written with (it was `vetf_sim::maps::new_maps::<map>`;
// `crate::data` is the map's own data module, so the game's numbers are `vetf_sim::data`).
#[allow(unused_imports)]
use vetf_sim::{ai, bot, build_mode, frontline, input, level, map_env, maps, movement, penetration, raid_clock, rng};

pub mod bow;
pub mod data;
pub mod geom;
pub mod hulls;
pub mod kit;
pub mod land;
pub mod layout;
pub mod new_ground;
pub mod parts;
pub mod places;
pub mod power;
pub mod raid;
pub mod spots;
pub mod story;
pub mod terrain;
pub mod weather;

#[cfg(test)]
mod foot;
#[cfg(test)]
mod land_loot;
#[cfg(test)]
mod loot_spots;
#[cfg(test)]
mod reach;
#[cfg(test)]
mod story_tests;
#[cfg(test)]
mod tests;

use crate::level::Level;
use crate::movement::collision::{Brush, CollisionWorld, TerrainRef};
use glam::Vec3;
use std::sync::OnceLock;

pub const MAP_ID: &str = "hullfall";
/// The map's name on cards and in the lobby.
pub const TITLE: &str = "HULLFALL";

/// Every static solid of the map (the wreck but the Bow, the places, the forest, the bounds), built once.
pub fn static_pieces() -> &'static [kit::Piece] {
    static P: OnceLock<Vec<kit::Piece>> = OnceLock::new();
    P.get_or_init(|| {
        let mut out = Vec::new();
        hulls::pieces(&mut out);
        places::pieces(&mut out, trees());
        out
    })
}

/// The forest.
pub fn trees() -> &'static [places::Tree] {
    static T: OnceLock<Vec<places::Tree>> = OnceLock::new();
    T.get_or_init(|| {
        // none under the ropeways: a cut either side of each line's ground track (STORY_LAYOUT 12)
        let clear = story::Story::get().ropeway_clear_m;
        let lines: Vec<(glam::Vec2, glam::Vec2)> =
            raid::zipline_ends().iter().map(|(_, a, b)| (a.truncate(), b.truncate())).collect();
        places::trees(&raid::clear_rects())
            .into_iter()
            .filter(|t| lines.iter().all(|&(a, b)| layout::polyline_dist(&[a, b], t.at.truncate()) > clear))
            .collect()
    })
}

/// The playable level.
pub fn build() -> Option<Level> {
    let mut world = CollisionWorld::default();
    for p in static_pieces() {
        world.push(p.brush());
    }
    world.terrain = Some(TerrainRef(terrain::field()));
    world.build_index();
    let level = Level {
        name: MAP_ID.to_string(),
        world,
        ziplines: raid::ziplines(),
        spawns: raid::spawns(),
        kill_y: layout::KILL_Z,
        doors: vec![],
    };
    let (brushes, moved) = bow::brushes_at(0, 60.0);
    level.world.set_scripted(brushes, moved);
    Some(level)
}

/// The map's scripted movers at `raid` (ticks since the raid started, the rate: `crate::raid_clock`): the Bow (MV1,
/// the Settle), so its settles land at the RON's times after the raid's start.
pub fn scripted_at(raid: &crate::raid_clock::RaidTime) -> Option<(Vec<Brush>, Vec<Vec3>)> {
    Some(bow::brushes_at(raid.tick, raid.hz))
}

/// The map's raid: its plan, gate and riders, as the registry hands them to `vetf_sim::raid`.
pub mod raid_plan;

/// The map as the simulation's map registry knows it (`vetf_sim::maps::registry`).
pub static DEF: crate::maps::registry::MapDef = crate::maps::registry::MapDef {
    id: MAP_ID,
    build,
    scripted_at,
    raid_plan: Some(raid_plan::plan),
    mover_of: raid_plan::mover_of,
    ..crate::maps::registry::MapDef::NONE
};

/// Registers the map with the simulation (again is a no-op).
pub fn register() {
    crate::maps::registry::register(&DEF);
    crate::maps::registry::register(&new_ground::DEF);
}
