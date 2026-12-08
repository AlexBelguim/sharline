//! Containers on movers: a loot spot that rides something that moves (design/systems/LOOT_SPAWNS.md).
//!
//! - HULLFALL's `hf_bow_*` spots (loot.ron, given in the Bow's starting pose) ride the Bow as it settles
//!   (`hullfall::bow::carried_from_start`, here at any moment of a settle, not only its ends).
//! - SKYFOOT's two CARGO PODs ride the climber's car ([`extra_spots`]: loot.ron does not list them, the car carries
//!   them); they open only after the car has left, until the lock (MAP.md 9.1, `climber::State::pods_open`).
//!
//! Each map says what its spots ride ([`crate::maps::registry::MapDef::mover_of`], `extra_spots`): the movers are
//! the maps' own (HULLFALL's `raid_plan::BOW`, SKYFOOT's `raid_plan::CAR`).
//!
//! The game lays these containers like any other and moves them each frame to [`carried`]; the host refuses to open
//! one while [`openable`] says no.

use super::switches::SwitchLog;
use crate::build_mode::LootSpot;
use glam::Vec3;

/// What a spot rides: a map's mover, with where a point fixed to it (design frame, given where the mover starts) is at
/// raid time `t` with the switch log, and whether a container on it can be opened then. Two movers are the same when
/// their names are.
#[derive(Clone, Copy)]
pub struct Mover {
    pub name: &'static str,
    pub carried: fn(Vec3, f32, &SwitchLog) -> Vec3,
    pub openable: fn(f32, &SwitchLog) -> bool,
}

impl PartialEq for Mover {
    fn eq(&self, other: &Self) -> bool {
        self.name == other.name
    }
}

impl Eq for Mover {}

impl std::fmt::Debug for Mover {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.name)
    }
}

/// What spot `spot_id` of map `map` rides, if anything.
pub fn mover_of(map: &str, spot_id: &str) -> Option<Mover> {
    crate::maps::registry::get(map).and_then(|d| (d.mover_of)(spot_id))
}

/// Spots a map's movers carry that its loot.ron does not list (SKYFOOT's pods, where they stand with the car docked).
pub fn extra_spots(map: &str) -> Vec<LootSpot> {
    crate::maps::registry::get(map).map_or_else(Vec::new, |d| (d.extra_spots)())
}

/// Where a point fixed to the mover (design frame, given where the mover starts: the Bow before its first settle, the
/// car docked) is at raid time `t`, with the switch log (the climber's timetable moves with I1 and I2).
pub fn carried(mover: Mover, start: Vec3, t: f32, log: &SwitchLog) -> Vec3 {
    (mover.carried)(start, t, log)
}

/// Whether a container on the mover can be opened at `t` (the Bow's always; the pods only on the climb).
pub fn openable(mover: Mover, t: f32, log: &SwitchLog) -> bool {
    (mover.openable)(t, log)
}
