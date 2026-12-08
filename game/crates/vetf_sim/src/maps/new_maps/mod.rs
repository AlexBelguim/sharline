//! The six new maps (design/maps/<folder>/MAP.md; names from design/systems/CANON.md). Each map is one module that
//! one build agent owns; this file only routes to them. A map whose `build` returns `None` is not built yet.

pub mod harbour_front;
pub mod hollow_sun;
pub mod plumb_line;
pub mod hullfall;
pub mod rimewell;
pub mod opaline;
pub mod lantern_reef;

use crate::level::Level;
use crate::movement::collision::Brush;
use crate::raid_clock::RaidTime;
use glam::Vec3;

/// Every new map's id, in the order of CANON.md.
pub const IDS: [&str; 7] = [harbour_front::MAP_ID, hollow_sun::MAP_ID, plumb_line::MAP_ID, hullfall::MAP_ID, rimewell::MAP_ID, opaline::MAP_ID, lantern_reef::MAP_ID];

/// Builds a new map by id (already lower-case), if it is built.
pub fn by_name(id: &str) -> Option<Level> {
    match id {
        harbour_front::MAP_ID => harbour_front::build(),
        hollow_sun::MAP_ID => hollow_sun::build(),
        plumb_line::MAP_ID => plumb_line::build(),
        hullfall::MAP_ID => hullfall::build(),
        rimewell::MAP_ID => rimewell::build(),
        opaline::MAP_ID => opaline::build(),
        lantern_reef::MAP_ID => lantern_reef::build(),
        _ => None,
    }
}

/// A new map's environment hooks ([`crate::map_env`]): LANTERN REEF's water and seal, HOLLOW SUN's vent hazards. A map
/// adds an arm here when it has a `env_hooks()`; the rest are neutral.
pub fn env_hooks(id: &str) -> crate::map_env::EnvHooks {
    match id {
        lantern_reef::MAP_ID => lantern_reef::env_hooks(),
        hollow_sun::MAP_ID => hollow_sun::env_hooks(),
        _ => crate::map_env::EnvHooks::default(),
    }
}

/// A new map's scripted movers at `raid` (ticks since the raid started, the rate and the raid's seed:
/// [`crate::raid_clock`]), if it has any, with how far each moved since the tick before.
pub fn scripted_at(id: &str, raid: &RaidTime) -> Option<(Vec<Brush>, Vec<Vec3>)> {
    match id {
        harbour_front::MAP_ID => harbour_front::scripted_at(raid),
        hollow_sun::MAP_ID => hollow_sun::scripted_at(raid),
        plumb_line::MAP_ID => plumb_line::scripted_at(raid),
        hullfall::MAP_ID => hullfall::scripted_at(raid),
        rimewell::MAP_ID => rimewell::scripted_at(raid),
        opaline::MAP_ID => opaline::scripted_at(raid),
        lantern_reef::MAP_ID => lantern_reef::scripted_at(raid),
        _ => None,
    }
}
