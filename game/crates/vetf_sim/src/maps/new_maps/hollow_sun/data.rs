//! HOLLOW SUN's numbers: `game/assets/data/new_maps/hollow_sun.ron`, embedded (every gameplay number lives there).

use serde::Deserialize;
use std::sync::OnceLock;

const RON: &str = include_str!("../../../../../../assets/data/new_maps/hollow_sun.ron");

/// A window of seconds (from, to) relative to a vent.
pub type Window = (f32, f32);

/// Whether `t` lies in `w` (from inclusive, to exclusive).
pub fn within(w: Window, t: f32) -> bool {
    t >= w.0 && t < w.1
}

#[derive(Debug, Clone, Deserialize)]
pub struct Lamps {
    pub red_at_s: f32,
    pub green_at_s: f32,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Steam {
    pub on: Window,
    pub core_hp_s: f32,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Flood {
    pub low_z: f32,
    pub high_z: f32,
    pub rise: Window,
    pub fall: Window,
    pub wade_depth_m: f32,
    /// Speed while wading deeper than `wade_depth_m` (in any of the map's water: `super::env_hooks`).
    pub wade_speed_mult: f32,
    pub head_hp_s: f32,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Surge {
    pub on: Window,
    pub depth_m: f32,
    pub current_mps: f32,
    pub hp_s: f32,
}

#[derive(Debug, Clone, Deserialize)]
pub struct River {
    pub rise_m: f32,
    pub rise: Window,
    pub fall: Window,
    pub ford_current_mps: f32,
    pub ford_shut_m: f32,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Flotsam {
    pub at_s: f32,
    pub max_live: u32,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Purge {
    pub lead_s: f32,
    pub not_within_s: f32,
    /// The red button on the control gallery's middle console (design x, y, z of its foot on the console's top).
    #[serde(default)]
    pub console: Option<(f32, f32, f32)>,
}

/// M8: the haul trucks on the Shelf (DIRECTION_LOG 58). Their route along the Shelf's wall side from the Core Portal
/// to the Overland Terminal, the stops they wait at, their size, speed, dwell and count. For now a truck stands at
/// each stop (static); the moving trucks need a mover (BUILD_NOTES).
#[derive(Debug, Clone, Deserialize)]
pub struct HaulTrucks {
    pub size_m: (f32, f32, f32),
    pub speed_mps: f32,
    pub dwell_s: f32,
    pub count: u32,
    pub route: Vec<(f32, f32)>,
    pub stops: Vec<HaulStop>,
}

/// A haul truck's stop: where its middle stands, and the way it faces (degrees, 0 east, counter-clockwise).
#[derive(Debug, Clone, Deserialize)]
pub struct HaulStop {
    pub id: String,
    pub at: (f32, f32),
    pub yaw_deg: f32,
}

/// M1: the vent clock.
#[derive(Debug, Clone, Deserialize)]
pub struct Vent {
    pub period_s: f32,
    pub first_at_s: f32,
    pub warning_s: f32,
    pub horns_s: Vec<f32>,
    pub lamps: Lamps,
    pub steam: Steam,
    pub gallery_doors_closed: Window,
    pub gallery_flood: Flood,
    pub surge: Surge,
    pub outfall_grille_closed: Window,
    pub river: River,
    pub adit_shut: Window,
    pub dry_window: Window,
    pub refill_warn_s: f32,
    pub refill_at_s: f32,
    pub refill_hp_s: f32,
    pub vault_open: Window,
    pub door_slide_s: f32,
    pub flotsam: Flotsam,
    pub purge: Purge,
    pub black_start_locked: Window,
}

/// M2: the crest gantry.
#[derive(Debug, Clone, Deserialize)]
pub struct Gantry {
    pub park_x: f32,
    pub rack_x: [f32; 2],
    pub slot_x: [f32; 2],
    pub lower: Window,
    pub lift: Window,
    pub speed_mps: f32,
    pub hoist_mps: f32,
    pub hoist_m: f32,
    pub latch_s: f32,
}

/// M3: the Gorge Tram.
#[derive(Debug, Clone, Deserialize)]
pub struct GorgeTram {
    pub speed_mps: f32,
    pub ease_s: f32,
    pub dwell_s: f32,
}

/// M4: the Cliff Lift.
#[derive(Debug, Clone, Deserialize)]
pub struct CliffLift {
    pub speed_mps: f32,
    pub powered_mps: f32,
    pub open_s: f32,
    pub bell_m: f32,
    pub demo_wait_s: f32,
}

/// M5: the Overland Tram.
#[derive(Debug, Clone, Deserialize)]
pub struct OverlandTram {
    pub calls_s: Vec<f32>,
    pub dwell_s: f32,
    pub speed_mps: f32,
    pub horns_s: Vec<f32>,
}

/// M6: BLACK START.
#[derive(Debug, Clone, Deserialize)]
pub struct BlackStart {
    pub hold_s: f32,
    pub relock_s: f32,
    pub cut_lock_s: f32,
    pub pylon_light_s: f32,
    pub uplink_charge_s: f32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
pub enum Side {
    West,
    East,
    Both,
}

/// A drop-pod zone: its points (x, y); the ground height comes from the level.
#[derive(Debug, Clone, Deserialize)]
pub struct Insertion {
    pub id: String,
    pub name: String,
    pub side: Side,
    pub points: Vec<(f32, f32)>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
pub enum ExtractKind {
    /// Live only while BLACK START is on (and charged).
    PowerGated,
    /// A mover carries the player to it (the Cliff Lift's head).
    Ride,
    /// A mover's timetable (the Overland Tram).
    Timed,
    /// Shut while the river is high ([`Vent::adit_shut`]).
    WaterGated,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Extract {
    pub id: String,
    pub name: String,
    pub kind: ExtractKind,
    pub at: (f32, f32),
    pub radius_m: f32,
    pub stand_s: f32,
    pub recharge_s: f32,
    pub for_side: Side,
}

#[derive(Debug, Clone, Deserialize)]
pub struct BossSpawn {
    pub id: String,
    /// (x, y, z of its floor)
    pub at: (f32, f32, f32),
    pub weight: f32,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Patrol {
    pub warning: Vec<(f32, f32, f32)>,
    pub vent: Vec<(f32, f32, f32)>,
    pub quiet: Vec<(f32, f32, f32)>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Boss {
    pub chance: f32,
    pub spawns: Vec<BossSpawn>,
    pub leash_m: f32,
    pub guards: u32,
    pub patrol: Patrol,
}

#[derive(Debug, Clone, Deserialize)]
pub struct MachineGroup {
    pub group: String,
    pub kind: String,
    pub count: u32,
    pub chance: f32,
    pub wakes_with_power: bool,
    /// (x, y, z of the floor; 0 = on the ground there)
    pub points: Vec<(f32, f32, f32)>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Raid {
    pub length_s: f32,
    pub players: u32,
    pub insertion: Vec<Insertion>,
    pub extracts: Vec<Extract>,
    pub boss: Boss,
    pub machines: Vec<MachineGroup>,
}

/// The whole file.
#[derive(Debug, Clone, Deserialize)]
pub struct HollowSunData {
    pub vent: Vent,
    pub gantry: Gantry,
    pub gorge_tram: GorgeTram,
    pub cliff_lift: CliffLift,
    pub overland_tram: OverlandTram,
    pub black_start: BlackStart,
    #[serde(default)]
    pub haul_trucks: Option<HaulTrucks>,
    pub raid: Raid,
    /// The art's own numbers (the game reads them; the sim does not).
    #[serde(default)]
    pub art: ArtData,
    /// The fill (cover, furniture, the buildings of the mesa places), as the builder's blockout pieces
    /// (`design/systems/BUILDER_MODE.md`): stable ids, a shape, the ground-centre pivot (design metres, z the piece's
    /// bottom), its size, a turn, a paint of `builder.ron`'s palette. Built into the level like every other piece
    /// (`places::fill`); a later move into the builder's layer is a copy.
    #[serde(default)]
    pub fill: Vec<crate::build_mode::BlockoutPiece>,
    /// The main routes (design x, y polylines), for the cover check and the bots.
    #[serde(default)]
    pub routes: Vec<Route>,
}

/// A main route: no open stretch on it longer than `open_m` without cover in reach.
#[derive(Debug, Clone, Deserialize)]
pub struct Route {
    pub id: String,
    pub open_m: f32,
    pub points: Vec<(f32, f32)>,
}

/// The art's numbers: the lamps in the halls under the rock.
#[derive(Debug, Clone, Default, Deserialize)]
pub struct ArtData {
    #[serde(default)]
    pub hall_lamps: Vec<HallLamps>,
}

/// A set of point lamps (no shadows): the light on the floor under one (lux at `at_m` metres), its reach, its colour
/// (linear RGB), where they hang (design x, y, z).
#[derive(Debug, Clone, Deserialize)]
pub struct HallLamps {
    pub name: String,
    pub lux: f32,
    pub at_m: f32,
    pub range_m: f32,
    pub color: (f32, f32, f32),
    pub spots: Vec<(f32, f32, f32)>,
}

impl HallLamps {
    /// The lamp's power (lumens) for its `lux` at `at_m`.
    pub fn lumens(&self) -> f32 {
        self.lux * self.at_m * self.at_m * 4.0 * std::f32::consts::PI
    }
}

impl HollowSunData {
    /// The embedded copy (the host and every client run the same numbers, so movers pose alike).
    pub fn get() -> &'static HollowSunData {
        static DATA: OnceLock<HollowSunData> = OnceLock::new();
        // (implicit Some, as the builder's own files: a fill piece's `steps: 12`)
        DATA.get_or_init(|| {
            ron::Options::default()
                .with_default_extension(ron::extensions::Extensions::IMPLICIT_SOME)
                .from_str(RON)
                .expect("game/assets/data/new_maps/hollow_sun.ron is valid")
        })
    }
}
