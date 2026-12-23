//! HARBOUR FRONT: the extended harbour for FRONTLINE (design/maps/harbour_front/LAYOUT.md, DIRECTION_LOG 49, 50, 54).
//! Harbour Yard with the port beyond its fence opened up: the street and its gate, the two depots, the yard block
//! with its two yellow gantries, the apron under the quay cranes and the container ship. Trucks drive through it all
//! and the cranes load and unload them, every piece a pure function of the match's tick.
//!
//! - [`layout`]: the static level and what its art draws;
//! - [`port`]: the trucks, the gantries and the quay cranes' spreaders (scripted movers);
//! - [`power`]: the three power districts a mission can switch off;
//! - [`data`]: `game/assets/data/new_maps/harbour_front.ron`, the port's numbers.

// The simulation's modules under the paths this map's code was written with (it was `vetf_sim::maps::new_maps::<map>`;
// `crate::data` is the map's own data module, so the game's numbers are `vetf_sim::data`).
#[allow(unused_imports)]
use vetf_sim::{ai, bot, build_mode, frontline, input, level, map_env, maps, movement, penetration, raid_clock, rng};

pub mod data;
pub mod layout;
pub mod port;
pub mod power;
pub mod raid_plan;
pub mod sections;

#[cfg(test)]
mod tests;

use crate::level::{Level, SpawnPoint};
use crate::maps::harbour_yard;
use crate::movement::collision::Brush;
use glam::Vec3;

pub const MAP_ID: &str = "harbour_front";
/// The map's name on cards and in the lobby.
pub const TITLE: &str = "HARBOUR FRONT";

/// The playable level, its movers posed at tick 0.
pub fn build() -> Option<Level> {
    let (level, _) = layout::build();
    let (brushes, moved) = movers_at(0, 60.0);
    level.world.set_scripted(brushes, moved);
    Some(level)
}

/// The level and what its art draws.
pub fn build_art() -> (Level, layout::FrontArt) {
    let (level, art) = layout::build();
    let (brushes, moved) = movers_at(0, 60.0);
    level.world.set_scripted(brushes, moved);
    (level, art)
}

/// The free-for-all spawns: Harbour Yard's (the match plays the yard; `maps::ffa_spawns` has to name this map for
/// them to be used, see design/maps/harbour_front/BUILD_NOTES.md).
pub fn ffa_spawns() -> Vec<SpawnPoint> {
    harbour_yard::ffa_spawns()
}

/// Every mover at `tick` and how far each moved since the tick before: Harbour Yard's crane first (its
/// [`harbour_yard::crane::PIECES`], on its loop without trucks: the yard has no truck lane of its own here, the
/// block's gantries load the trucks), then the port's ([`port::brushes_at`]).
pub fn movers_at(tick: u32, hz: f32) -> (Vec<Brush>, Vec<Vec3>) {
    let (mut brushes, mut moved) = harbour_yard::crane::classic_brushes_at(tick, hz);
    let (b, m) = port::brushes_at(tick, hz);
    brushes.extend(b);
    moved.extend(m);
    (brushes, moved)
}

/// The map's scripted movers at `raid` (ticks since the raid started, the rate: `crate::raid_clock`).
pub fn scripted_at(raid: &crate::raid_clock::RaidTime) -> Option<(Vec<Brush>, Vec<Vec3>)> {
    Some(movers_at(raid.tick, raid.hz))
}

/// The map as the simulation's map registry knows it (`vetf_sim::maps::registry`).
pub const DEF: crate::maps::registry::MapDef = crate::maps::registry::MapDef {
    id: MAP_ID,
    build,
    scripted_at,
    scripted_at_runs: Some(power::scripted_at_runs),
    scripts: power::scripts,
    raid_plan: Some(raid_plan::plan),
    ..crate::maps::registry::MapDef::NONE
};

static PORT: crate::maps::registry::MapDef = DEF;

/// Registers the map and its deathmatch sections with the simulation (again is a no-op).
pub fn register() {
    crate::maps::registry::register(&PORT);
    sections::register();
}
