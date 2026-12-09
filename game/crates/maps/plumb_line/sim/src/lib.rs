//! SKYFOOT: the foot of a space elevator on the planet's equator (design/maps/tether_base/MAP.md). The anchor in the
//! middle, the climber car that docks on its timetable and rides up the Line, the Dispatch Tower, the Tension Hall,
//! the yards, and Spindle below the Rim.
//!
//! - [`layout`]: the playable space and what the art draws.
//! - [`climber`]: the signature system, the climber on its timetable (the car, the gates, the sledges), a pure
//!   function of the tick that [`scripted_at`] poses as scripted movers.
//! - [`features`]: drop zones, extracts, the boss, machines and switches, as data.
//! - [`data`]: the map's numbers (`assets/data/new_maps/plumb_line.ron`).
//! - [`terrain`]: the ground's relief in the open zones, the Camp Wash and the culvert.
//!
//! Container and loose-loot spots: `game/assets/maps/plumb_line/loot.ron`.

// The simulation's modules under the paths this map's code was written with (it was `vetf_sim::maps::new_maps::<map>`;
// `crate::data` is the map's own data module, so the game's numbers are `vetf_sim::data`).
#[allow(unused_imports)]
use vetf_sim::{ai, bot, build_mode, frontline, input, level, map_env, maps, movement, penetration, raid_clock, rng};

pub mod cliff;
pub mod climber;
pub mod data;
pub mod features;
pub mod incline;
pub mod layout;
pub mod terrain;

#[cfg(test)]
mod story_tests;
#[cfg(test)]
mod tests;

use crate::level::Level;
use crate::movement::collision::Brush;
use glam::Vec3;

pub const MAP_ID: &str = "plumb_line";
/// The map's display name (DIRECTION_LOG 58: SKYFOOT; the id stays `plumb_line` until the coordinator renames it).
pub const NAME: &str = "SKYFOOT";

/// The ziplines (MAP.md 7.2): name, the two cable ends (design x, y, z). A rider hangs 2 m below the cable.
/// Z1 from the tower's ops deck balcony down to the platform; Z3 from the platform's east edge down to the signal
/// gantry; Z5 up from Spindle's lower terrace to the plateau by the Processional (the uphill line).
pub const ZIPLINES: [(&str, (f32, f32, f32), (f32, f32, f32)); 3] = [
    ("Z1", (348.0, 508.0, 32.4), (466.0, 508.0, 14.4)),
    ("Z3", (536.0, 470.0, 14.4), (657.0, 470.0, 12.4)),
    ("Z5", (430.0, 270.0, -11.6), (430.0, 333.0, 4.4)),
];

/// The floor height at a zipline end (design x, y): its pylon stands on it.
pub fn ground_under(x: f32, y: f32) -> f32 {
    use layout::*;
    let inside = |r: &crate::maps::Rect| x >= r.x0 && x <= r.x1 && y >= r.y0 && y <= r.y1;
    if inside(&BALCONY) {
        TOWER_LEVELS[5]
    } else if inside(&GANTRY) {
        GANTRY_Z
    } else if inside(&CORE) {
        PLATFORM_Z
    } else if terrain::is_field(x, y) {
        terrain::height(x, y)
    } else if LOWER.iter().any(inside) {
        LOWER_Z
    } else {
        0.0
    }
}

/// The playable level.
pub fn build() -> Option<Level> {
    Some(layout::build().0)
}

/// The level and the art's view of it (`val_etf` draws from it).
pub fn build_art() -> (Level, layout::PlumbArt) {
    layout::build()
}

/// The map's scripted movers at `raid` (ticks since the raid started, the rate: `crate::raid_clock`): the climber car,
/// the boarding gates and the sledges. A match that should open with the car docked poses at `raid.ahead(lead_s)`.
pub fn scripted_at(raid: &crate::raid_clock::RaidTime) -> Option<(Vec<Brush>, Vec<Vec3>)> {
    Some(climber::brushes_at(raid.tick, raid.hz))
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
    extra_spots: raid_plan::extra_spots,
    ..crate::maps::registry::MapDef::NONE
};

/// Registers the map with the simulation (again is a no-op).
pub fn register() {
    crate::maps::registry::register(&DEF);
}
