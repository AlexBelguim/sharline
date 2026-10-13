//! The gun range's modes (DIRECTION_LOG 35; `design/systems/RANGE_MODES.md`): stations that run one player's drill,
//! the target bots and orbs, their motion, the kill rules, the scoring and the runs' state machine. Engine-free and
//! map-agnostic: a map lists its stations in `range_stations.ron` ([`StationsFile`]); the drills, behaviours, bands,
//! difficulties and scores are `range_modes.ron` ([`RangeModesFile`]). The game (`val_etf/src/range`) runs the host's
//! side, the menu, the targets' look, the holo boards and the HUD counter.
//!
//! - [`console`] has a console screen's options and what stepping them does.
//! - [`data`] reads `range_modes.ron`.
//! - [`stations`] reads `range_stations.ron` and gives each station's geometry in the game's frame
//!   ([`StationGeo`]): where a target may spawn for a distance band, the wall of a side range.
//! - [`motion`] has the targets' deterministic motion curves (standing, strafing, peeking, pop-up, tracking), a pure
//!   function of the time since the spawn, so every client poses a target itself.
//! - [`target`] has a target as the wire carries it ([`Target`]), its pose, its hit test (the client's ray, the host's
//!   rewind), and what a hit does to it ([`Toughness`]).
//! - [`run`] has a station's replicated state ([`StationState`]: setup, phase, clock, tally, best) and the host's run
//!   ([`RunCore`]): spawns, escapes, hits, scores.

pub mod console;
pub mod data;
pub mod motion;
pub mod run;
pub mod stations;
pub mod target;

#[cfg(test)]
mod tests;

pub use data::{Band, BehaviourDef, Difficulty, DrillDef, DrillKind, KillRule, MotionSpec, RangeModesFile, ScoreRule};
pub use motion::Motion;
pub use run::{BandPick, Phase, RunCore, RunEvent, Setup, SetupError, StationState, Tally};
pub use stations::{Area, MapStations, StationDef, StationGeo, StationKind, StationsFile};
pub use target::{HitMark, Readout, Shape, Target, TargetPose, TargetState, Toughness};

/// A drill target's player-id-like number (the shot claims' `victim`): far from the host's 0, from netcode client ids
/// in practice, and from the test bots' (`0xB070...`). `station` is the station's index, `serial` counts its targets.
pub fn target_id(station: u16, serial: u32) -> u64 {
    TARGET_ID_TAG | (station as u64) << 32 | serial as u64
}

/// The tag of [`target_id`]s.
pub const TARGET_ID_TAG: u64 = 0xD211_0000_0000_0000;

/// Whether a claim's victim is a drill target (not a player).
pub fn is_target_id(id: u64) -> bool {
    id & 0xFFFF_0000_0000_0000 == TARGET_ID_TAG
}
