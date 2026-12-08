//! OPALINE: the MS *Opaline*, a cruise liner grounded on a reef on the ocean moon, listing to starboard
//! (design/maps/cruise_liner/MAP.md; names from design/systems/CANON.md).
//!
//! - [`layout`]: the decks, rooms, stairs and open decks as collision, with what the art draws;
//! - [`movers`]: the lifts, the theatre's stage and flats, the sliding props and the sea, through `scripted_at`;
//! - [`ship`]: the signature system, the list and the power switch (pure, tested);
//! - [`data`]: `game/assets/data/new_maps/opaline.ron`, every number that plays, and the fill (cover, furniture);
//! - [`raid`]: the drop pods and the extracts as builder markers for the extraction code.
//!
//! Container and loose-loot spots: `game/assets/maps/opaline/loot.ron`.

pub mod data;
pub mod layout;
pub mod movers;
pub mod raid;
pub mod ship;
#[cfg(test)]
mod tests;

use crate::level::Level;
use crate::movement::collision::Brush;
use glam::Vec3;

pub const MAP_ID: &str = "opaline";
/// The display name (CANON's recommendation; one place, so a rename is one edit).
pub const NAME: &str = "OPALINE";

/// The playable level.
pub fn build() -> Option<Level> {
    Some(layout::build().0)
}

/// The level and what its art draws.
pub fn opaline_art() -> (Level, layout::OpalineArt) {
    layout::build()
}

/// The map's scripted movers at `raid` (ticks since the raid started, the rate: `crate::raid_clock`), with how far each
/// moved since the tick before.
pub fn scripted_at(raid: &crate::raid_clock::RaidTime) -> Option<(Vec<Brush>, Vec<Vec3>)> {
    Some(movers::brushes_at(raid.tick, raid.hz))
}
