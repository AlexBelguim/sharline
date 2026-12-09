//! Every map that lives in its own crate (`game/crates/maps/<map>/sim`, `vetf_map_<map>`), registered with the
//! simulation's map registry ([`vetf_sim::maps::registry`]) by [`register`]. The game calls [`register`] first thing
//! (and [`by_name`] does, so a test that builds a map by name finds it); a map crate's own tests register only their
//! map.
//!
//! Adding a map: its crate (copy one of `game/crates/maps/<map>/sim`), a line in [`register`], [`IDS`] and the
//! re-exports below, and the workspace's members (game/DESIGN_DELTAS.md, "Crate layout").

pub use vetf_map_harbour_front as harbour_front;
pub use vetf_map_hollow_sun as hollow_sun;
pub use vetf_map_hullfall as hullfall;
pub use vetf_map_lantern_reef as lantern_reef;
pub use vetf_map_opaline as opaline;
pub use vetf_map_plumb_line as plumb_line;
pub use vetf_map_rimewell as rimewell;

use vetf_sim::level::Level;

/// Every new map's id, in the order of CANON.md.
pub const IDS: [&str; 7] = [
    harbour_front::MAP_ID,
    hollow_sun::MAP_ID,
    plumb_line::MAP_ID,
    hullfall::MAP_ID,
    rimewell::MAP_ID,
    opaline::MAP_ID,
    lantern_reef::MAP_ID,
];

/// Registers every map crate with the simulation (again is a no-op), in the order of [`IDS`].
pub fn register() {
    harbour_front::register();
    hollow_sun::register();
    plumb_line::register();
    hullfall::register();
    rimewell::register();
    opaline::register();
    lantern_reef::register();
}

/// [`vetf_sim::maps::by_name`] with every map registered first.
pub fn by_name(name: &str) -> Option<Level> {
    register();
    vetf_sim::maps::by_name(name)
}

#[cfg(test)]
mod glass_survey;
#[cfg(test)]
mod raid_tests;
#[cfg(test)]
mod tests;
