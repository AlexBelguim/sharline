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

/// A new map's scripted movers at `tick`, if it has any, with how far each moved since the tick before.
pub fn scripted_at(id: &str, tick: u32, hz: f32) -> Option<(Vec<Brush>, Vec<Vec3>)> {
    match id {
        harbour_front::MAP_ID => harbour_front::scripted_at(tick, hz),
        hollow_sun::MAP_ID => hollow_sun::scripted_at(tick, hz),
        plumb_line::MAP_ID => plumb_line::scripted_at(tick, hz),
        hullfall::MAP_ID => hullfall::scripted_at(tick, hz),
        rimewell::MAP_ID => rimewell::scripted_at(tick, hz),
        opaline::MAP_ID => opaline::scripted_at(tick, hz),
        lantern_reef::MAP_ID => lantern_reef::scripted_at(tick, hz),
        _ => None,
    }
}
