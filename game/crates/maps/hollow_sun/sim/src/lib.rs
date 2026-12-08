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

// The simulation's modules under the paths this map's code was written with (it was `vetf_sim::maps::new_maps::<map>`;
// `crate::data` is the map's own data module, so the game's numbers are `vetf_sim::data`).
#[allow(unused_imports)]
use vetf_sim::{ai, bot, build_mode, frontline, input, level, map_env, maps, movement, penetration, raid_clock, rng};

pub mod data;
pub mod geo;
pub mod layout;
pub mod movers;
pub mod places;
pub mod raid;
pub mod terrain;
pub mod vent;

#[cfg(test)]
mod env_tests;
#[cfg(test)]
mod tests;

use crate::level::Level;
use crate::movement::collision::Brush;
use glam::Vec3;

pub const MAP_ID: &str = "hollow_sun";

/// The map's environment hooks ([`crate::map_env`]; BUILD_NOTES request 4): the vent clock's hazards
/// ([`vent::hazard_at`]) in movement and damage.
pub fn env_hooks() -> crate::map_env::EnvHooks {
    crate::map_env::EnvHooks { at: Some(environment_at), ..Default::default() }
}

/// The vent clock's hazards at feet `feet` (Bevy frame): water deeper than `wade_depth_m` slows (`wade_speed_mult`)
/// and takes sprint, slide and jet; a current pushes; `hp_s` (water over the head, the surge, a steam jet's core, the
/// refill) hurts shield first. The PURGE presses are not in the schedule yet (the movers use the plain clock too).
pub fn environment_at(feet: Vec3, raid: &crate::raid_clock::RaidTime) -> crate::map_env::MapEnv {
    let h = vent::hazard_at(&vent::Schedule::default(), raid.seconds(), Vec3::new(feet.x, -feet.z, feet.y));
    let f = &data::HollowSunData::get().vent.gallery_flood;
    let wading = h.water_depth > f.wade_depth_m;
    crate::map_env::MapEnv {
        movement: crate::map_env::MoveEffect {
            speed_mult: if wading { f.wade_speed_mult } else { 1.0 },
            no_sprint: wading,
            no_slide: wading,
            no_jetpack: wading,
            push: Vec3::new(h.current.x, 0.0, -h.current.y),
            ..crate::map_env::MoveEffect::NONE
        },
        shield_first_hp_s: h.hp_s,
        ..crate::map_env::MapEnv::NONE
    }
}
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

/// The map's raid: its plan, gate and riders, as the registry hands them to `vetf_sim::raid`.
pub mod raid_plan;

/// The map as the simulation's map registry knows it (`vetf_sim::maps::registry`).
pub static DEF: crate::maps::registry::MapDef = crate::maps::registry::MapDef {
    id: MAP_ID,
    build,
    scripted_at,
    env_hooks,
    raid_plan: Some(raid_plan::plan),
    ..crate::maps::registry::MapDef::NONE
};

/// Registers the map with the simulation (again is a no-op).
pub fn register() {
    crate::maps::registry::register(&DEF);
}
