//! Containers on movers: a loot spot that rides something that moves (design/systems/LOOT_SPAWNS.md).
//!
//! - HULLFALL's `hf_bow_*` spots (loot.ron, given in the Bow's starting pose) ride the Bow as it settles
//!   (`hullfall::bow::carried_from_start`, here at any moment of a settle, not only its ends).
//! - SKYFOOT's two CARGO PODs ride the climber's car ([`extra_spots`]: loot.ron does not list them, the car carries
//!   them); they open only after the car has left, until the lock (MAP.md 9.1, `climber::State::pods_open`).
//!
//! The game lays these containers like any other and moves them each frame to [`carried`]; the host refuses to open
//! one while [`openable`] says no.

use super::maps::skyfoot_log;
use super::switches::SwitchLog;
use crate::build_mode::LootSpot;
use crate::maps::new_maps::{hullfall, plumb_line};
use glam::Vec3;

/// What a spot rides.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mover {
    /// HULLFALL's Bow (its settles pitch and slide it).
    HullfallBow,
    /// SKYFOOT's climber car (it docks, climbs and leaves).
    SkyfootCar,
}

/// The id prefix of HULLFALL's spots aboard the Bow.
pub const BOW_PREFIX: &str = "hf_bow_";
/// The ids of SKYFOOT's two CARGO PODs aboard the car.
pub const POD_IDS: [&str; 2] = ["pl_climber_pod_1", "pl_climber_pod_2"];
/// The container the pods are (CONTAINERS.md).
pub const POD_CONTAINER: &str = "climber_pod";

/// What spot `spot_id` of map `map` rides, if anything.
pub fn mover_of(map: &str, spot_id: &str) -> Option<Mover> {
    match map {
        hullfall::MAP_ID if spot_id.starts_with(BOW_PREFIX) => Some(Mover::HullfallBow),
        plumb_line::MAP_ID if POD_IDS.contains(&spot_id) => Some(Mover::SkyfootCar),
        _ => None,
    }
}

/// Spots a map's movers carry that its loot.ron does not list (SKYFOOT's pods, where they stand with the car docked).
pub fn extra_spots(map: &str) -> Vec<LootSpot> {
    if map != plumb_line::MAP_ID {
        return vec![];
    }
    let (cx, cy) = plumb_line::layout::CRADLE;
    let z = plumb_line::data::PlumbData::embedded().climber.dock_z;
    plumb_line::climber::PODS
        .iter()
        .zip(POD_IDS)
        .map(|(&(dx, dy), id)| {
            let mut s = LootSpot::new(id, [(cx + dx) as f64, (cy + dy) as f64, z as f64], "");
            // the pods face the car's middle along x
            s.yaw_deg = Some(0.0);
            s.choices.insert(POD_CONTAINER.into(), 1.0);
            s
        })
        .collect()
}

/// Where a point fixed to the mover (design frame, given where the mover starts: the Bow before its first settle, the
/// car docked) is at raid time `t`, with the switch log (the climber's timetable moves with I1 and I2).
pub fn carried(mover: Mover, start: Vec3, t: f32, log: &SwitchLog) -> Vec3 {
    match mover {
        Mover::HullfallBow => {
            use hullfall::bow;
            bow::frame(bow::settle_at(t).pose).p(bow::frame(bow::stage_pose(0)).local(start))
        }
        Mover::SkyfootCar => {
            let d = plumb_line::data::PlumbData::embedded();
            let s = plumb_line::climber::State::at(d, t as f64, &skyfoot_log(log));
            start + Vec3::Z * (s.deck_z - d.climber.dock_z)
        }
    }
}

/// Whether a container on the mover can be opened at `t` (the Bow's always; the pods only on the climb).
pub fn openable(mover: Mover, t: f32, log: &SwitchLog) -> bool {
    match mover {
        Mover::HullfallBow => true,
        Mover::SkyfootCar => {
            let d = plumb_line::data::PlumbData::embedded();
            plumb_line::climber::State::at(d, t as f64, &skyfoot_log(log)).pods_open(d)
        }
    }
}
