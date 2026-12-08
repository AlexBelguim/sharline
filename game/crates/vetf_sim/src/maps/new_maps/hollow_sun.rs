//! HOLLOW SUN: the canyon fusion reactor on the desert moon (design/maps/canyon_reactor/MAP.md; DIRECTION_LOG 46-52).
//!
//! A 1200 x 1000 m gorge cut 80-92 m into the mesas, the dam and its reactor across its north end, and the vent clock
//! (every six minutes the reactor vents: steam, flood, surge, a high river, a dry intake) that swaps the routes.
//!
//! - [`data`]: `game/assets/data/new_maps/hollow_sun.ron`, every gameplay number (the clock, the movers, the raid).
//! - [`geo`]: the river's centreline and convex brushes of any orientation.
//! - [`terrain`]: the ground (one height field), its pads, cuts and holes.
//! - [`layout`]: everything built on it, as pieces tagged with roles for the art.
//! - [`vent`]: the vent clock, a pure function of the raid's time.
//! - [`movers`]: the doors and gates on the clock, the Gorge Tram, the Cliff Lift and the gantry, posed by tick.
//! - [`raid`]: the extraction features (insertion, extracts, the boss, the machines) and the loot spots.

pub mod data;
pub mod geo;
pub mod layout;
pub mod movers;
pub mod places;
pub mod raid;
pub mod terrain;
pub mod vent;

#[cfg(test)]
mod tests;

use crate::level::Level;
use crate::movement::collision::Brush;
use glam::Vec3;

pub const MAP_ID: &str = "hollow_sun";
/// The name on the map card (CANON.md).
pub const NAME: &str = "HOLLOW SUN";

/// The playable level.
pub fn build() -> Option<Level> {
    Some(layout::level())
}

/// The map's scripted movers at `raid` (ticks since the raid started, the rate: `crate::raid_clock`): the vent clock's
/// doors and gates, the gantry's gates, the Gorge Tram's cabins and the Cliff Lift's cage, with how far each moved since
/// the tick before (riders are carried).
pub fn scripted_at(raid: &crate::raid_clock::RaidTime) -> Option<(Vec<Brush>, Vec<Vec3>)> {
    Some(movers::brushes_at(raid.tick, raid.hz))
}
