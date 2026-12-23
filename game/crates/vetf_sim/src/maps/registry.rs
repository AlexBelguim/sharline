//! The map registry: the maps that live in their own crates (`game/crates/maps/<map>/sim`, the new maps) tell the
//! simulation what they are here, so `vetf_sim` never names them. Each map crate has a [`MapDef`] (its id and its
//! functions: build the level, its movers, its environment, its raid) and a `register()` that hands it to
//! [`register`]; `vetf_maps::register()` registers every one of them, and the game calls it first thing.
//!
//! [`crate::maps::by_name`], [`crate::maps::scripted_at`], [`crate::maps::env_hooks`], [`crate::raid::plan_for`] and
//! [`crate::raid::riders`] look a map up here when it is not one of `vetf_sim`'s own (Showhome, the ranges, Harbour
//! Yard). An unregistered map is unknown: `by_name` gives `None` and its hooks are neutral.

use crate::build_mode::LootSpot;
use crate::level::Level;
use crate::map_env::EnvHooks;
use crate::movement::collision::Brush;
use crate::movers::MoverRuns;
use crate::raid::RaidPlan;
use crate::raid::riders::Mover;
use crate::raid_clock::RaidTime;
use glam::Vec3;
use std::sync::RwLock;

/// How a kit piece with a `mover` id stands at a raid moment, from where it was placed: turned by `turn` about its
/// pivot, then moved by `offset` (the level's frame: metres, y up).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct KitMoverPose {
    pub offset: Vec3,
    pub turn: glam::Quat,
}

impl KitMoverPose {
    /// Moved by `offset`, not turned.
    pub fn moved(offset: Vec3) -> Self {
        Self { offset, turn: glam::Quat::IDENTITY }
    }

    /// Where a point of the piece is, the piece's pivot being at `pivot` as placed.
    pub fn apply(&self, pivot: Vec3, point: Vec3) -> Vec3 {
        pivot + self.turn * (point - pivot) + self.offset
    }
}

/// What a map crate tells the simulation. Start from [`MapDef::NONE`] and fill in what the map has:
///
/// ```ignore
/// pub static DEF: MapDef = MapDef { id: MAP_ID, build, scripted_at, ..MapDef::NONE };
/// ```
#[derive(Debug, Clone, Copy)]
pub struct MapDef {
    /// The map's id (lower case), as `by_name` and the match state name it.
    pub id: &'static str,
    /// Builds the playable level (`None`: not built yet).
    pub build: fn() -> Option<Level>,
    /// Its scripted movers at a raid moment, with how far each moved since the tick before (`None`: no movers).
    pub scripted_at: fn(&RaidTime) -> Option<(Vec<Brush>, Vec<Vec3>)>,
    /// [`Self::scripted_at`] with a mission's triggered movers, for a map that has any (`None`: they are ignored).
    pub scripted_at_runs: Option<fn(&RaidTime, &MoverRuns) -> Option<(Vec<Brush>, Vec<Vec3>)>>,
    /// The scripts a mission can start on one of its movers, by mover id: each script's name and length (s).
    pub scripts: fn(&str) -> Vec<(&'static str, f32)>,
    /// Its environment hooks ([`crate::map_env`]).
    pub env_hooks: fn() -> EnvHooks,
    /// Its raid plan before raid.ron, if it is an extraction map ([`crate::raid::maps`]).
    pub raid_plan: Option<fn(&Level) -> RaidPlan>,
    /// What a loot spot rides, by spot id ([`crate::raid::riders`]).
    pub mover_of: fn(&str) -> Option<Mover>,
    /// Spots its movers carry that its loot.ron does not list.
    pub extra_spots: fn() -> Vec<LootSpot>,
    /// Where a kit piece with this `mover` id is at a raid moment (`None`: where it was placed). The same motion
    /// as the mover's brushes in `scripted_at`: the game draws the piece by it.
    pub kit_mover_pose: fn(&str, &RaidTime) -> Option<KitMoverPose>,
    /// The map this one is a part of (a deathmatch section of a bigger map): its dressing is under this one's
    /// ([`crate::build_mode::layer::base_files`]).
    pub base: Option<&'static str>,
}

fn no_kit_mover(_: &str, _: &RaidTime) -> Option<KitMoverPose> {
    None
}

fn no_scripts(_: &str) -> Vec<(&'static str, f32)> {
    Vec::new()
}

fn no_level() -> Option<Level> {
    None
}

fn no_movers(_: &RaidTime) -> Option<(Vec<Brush>, Vec<Vec3>)> {
    None
}

fn no_mover(_: &str) -> Option<Mover> {
    None
}

impl MapDef {
    /// A map with nothing: no level, no movers, a neutral environment, no raid.
    pub const NONE: MapDef = MapDef {
        id: "",
        build: no_level,
        scripted_at: no_movers,
        scripted_at_runs: None,
        scripts: no_scripts,
        env_hooks: EnvHooks::default,
        raid_plan: None,
        mover_of: no_mover,
        extra_spots: Vec::new,
        kit_mover_pose: no_kit_mover,
        base: None,
    };
}

static MAPS: RwLock<Vec<&'static MapDef>> = RwLock::new(Vec::new());

/// Registers a map (again is a no-op: the first registration of an id stays). Maps are listed in the order they were
/// registered.
pub fn register(def: &'static MapDef) {
    if MAPS.read().unwrap_or_else(|e| e.into_inner()).iter().any(|m| m.id == def.id) {
        return;
    }
    let mut maps = MAPS.write().unwrap_or_else(|e| e.into_inner());
    if !maps.iter().any(|m| m.id == def.id) {
        maps.push(def);
    }
}

/// The registered map with this id (exactly; ids are lower case).
pub fn get(id: &str) -> Option<&'static MapDef> {
    MAPS.read().unwrap_or_else(|e| e.into_inner()).iter().find(|m| m.id == id).copied()
}

/// Every registered map's id, in the order they were registered.
pub fn ids() -> Vec<&'static str> {
    MAPS.read().unwrap_or_else(|e| e.into_inner()).iter().map(|m| m.id).collect()
}
