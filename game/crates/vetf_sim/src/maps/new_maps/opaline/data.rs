//! `game/assets/data/new_maps/opaline.ron`: the ship's systems and the extraction features, embedded (the host and
//! every client read the same numbers).

use serde::Deserialize;
use std::sync::OnceLock;

const RON: &str = include_str!("../../../../../../assets/data/new_maps/opaline.ron");

#[derive(Debug, Clone, Deserialize)]
pub struct OpalineData {
    pub list: ListData,
    pub tide: TideData,
    pub sea: SeaData,
    pub power: PowerData,
    pub lifts: LiftData,
    pub theatre: TheatreData,
    pub sliding_props: Vec<SlidingProp>,
    pub lifeboats: LifeboatData,
    pub tender: TenderData,
    pub vault: VaultData,
    pub insertion: Vec<Insertion>,
    pub extracts: Vec<Extract>,
    pub boss: BossData,
    pub machines: Vec<MachineGroup>,
    pub turrets: Vec<(f32, f32, f32)>,
    /// The fill: cover and furniture in the builder's blockout format (design/systems/BUILDER_MODE.md), so a later
    /// move into the builder layer is a copy. Boxes, walls and cylinders, turned by a quarter turn at most.
    #[serde(default)]
    pub fill: Vec<crate::build_mode::BlockoutPiece>,
}

#[derive(Debug, Clone, Copy, Deserialize)]
pub struct Lurch {
    pub at_s: f32,
    pub add_deg: f32,
    pub over_s: f32,
    pub push_mps: f32,
    pub push_s: f32,
}

#[derive(Debug, Clone, Copy, Deserialize)]
pub struct Drift {
    pub speed_frac_per_deg: f32,
    pub air_accel_per_deg: f32,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ListData {
    pub start_deg: f32,
    pub base_add_deg: f32,
    pub curve_pow: f32,
    pub raid_s: f32,
    pub lurches: Vec<Lurch>,
    pub pumps_rate_mult: f32,
    pub drift: Drift,
}

#[derive(Debug, Clone, Copy, Deserialize)]
pub struct TideData {
    pub rise_m: f32,
    pub pivot_y: f32,
}

#[derive(Debug, Clone, Copy, Deserialize)]
pub struct SeaData {
    pub swim_depth_m: f32,
    pub band_m: f32,
}

/// The power switch's three positions (MAP.md 7.3).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Deserialize, serde::Serialize)]
pub enum PowerMode {
    Hotel,
    Pumps,
    Beam,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
pub enum Lights {
    Full,
    Emergency,
}

/// What one switch position powers.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
pub struct ModeEffects {
    pub mode: PowerMode,
    /// The HOTEL clock runs (lifts, the theatre's show, the vault's time lock).
    pub hotel_clock: bool,
    pub lights: Lights,
    pub pumps: bool,
    pub turrets_armed: bool,
    pub helipad_warm_s: f32,
    pub funnel_uplink: bool,
}

#[derive(Debug, Clone, Deserialize)]
pub struct PowerData {
    pub start: PowerMode,
    pub throw_s: f32,
    pub cooldown_s: f32,
    pub pump_mps: f32,
    pub modes: Vec<ModeEffects>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct LiftCar {
    pub id: String,
    pub x: f32,
    /// On the void's north (port) edge, else its south edge.
    pub north: bool,
    pub offset_s: f32,
}

#[derive(Debug, Clone, Deserialize)]
pub struct LiftData {
    pub mps: f32,
    pub dwell_s: f32,
    pub end_dwell_s: f32,
    /// The deck heights the cars stop at, bottom to top.
    pub stops: Vec<f32>,
    pub cars: Vec<LiftCar>,
}

#[derive(Debug, Clone, Copy, Deserialize)]
pub struct TheatreData {
    pub first_s: f32,
    pub period_s: f32,
    pub show_s: f32,
    pub flat_step_s: f32,
    pub flat_fly_s: f32,
    pub lift_low_z: f32,
    pub lift_high_z: f32,
    pub lift_mps: f32,
    pub lift_low_hold_s: f32,
    pub lift_high_at_s: f32,
    pub lift_high_hold_s: f32,
}

#[derive(Debug, Clone, Deserialize)]
pub struct SlidingProp {
    pub id: String,
    /// How long it takes to slide its share at each lurch (s): it starts at the lurch and slides on after it.
    pub slide_s: f32,
    /// The floor it stands on and its size (x, y, z).
    pub z: f32,
    pub size: (f32, f32, f32),
    pub from: (f32, f32),
    pub to: (f32, f32),
    /// The share of the way from `from` to `to` it stands at after each lurch.
    pub after_lurch: Vec<f32>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct LifeboatData {
    pub slots_x: Vec<f32>,
    pub working_per_side: (u32, u32),
    pub hold_s: f32,
    pub to_rail_s: f32,
    pub board_s: f32,
    pub to_sea_s: f32,
    pub run_out_s: f32,
    pub seats: u32,
    pub high_side_jam_deg: f32,
}

#[derive(Debug, Clone, Copy, Deserialize)]
pub struct TenderData {
    pub first_arrive_s: f32,
    pub period_s: f32,
    pub dwell_s: f32,
    pub run_out_s: f32,
    pub seats: u32,
    pub starboard_awash_z: f32,
    pub pontoon_y: f32,
}

#[derive(Debug, Clone, Deserialize)]
pub struct VaultData {
    pub opens_at_s: Vec<f32>,
    pub open_s: f32,
    pub bell_s: f32,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Insertion {
    pub id: String,
    pub name: String,
    pub pods: Vec<(f32, f32, f32)>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Extract {
    pub id: String,
    pub name: String,
    pub kind: String,
    pub at: (f32, f32, f32),
    pub radius_m: f32,
    pub seconds: f32,
    pub needs: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct BossSpawn {
    pub at: (f32, f32, f32),
    pub weight: f32,
}

#[derive(Debug, Clone, Deserialize)]
pub struct BossData {
    pub id: String,
    pub chance: f32,
    pub spawns: Vec<BossSpawn>,
    pub patrol: Vec<(f32, f32, f32)>,
    pub hold_s: f32,
    pub loop_s: f32,
}

#[derive(Debug, Clone, Deserialize)]
pub struct MachineGroup {
    pub id: String,
    pub kind: String,
    pub count: u32,
    pub home: (f32, f32, f32),
    pub zone: (f32, f32, f32, f32, f32),
}

impl OpalineData {
    /// The embedded copy (parsed once).
    pub fn get() -> &'static OpalineData {
        static DATA: OnceLock<OpalineData> = OnceLock::new();
        DATA.get_or_init(|| {
            // the fill is in the builder's format, whose optional fields (`sides`, `steps`) are written bare
            ron::Options::default()
                .with_default_extension(ron::extensions::Extensions::IMPLICIT_SOME)
                .from_str(RON)
                .expect("game/assets/data/new_maps/opaline.ron is valid")
        })
    }

    pub fn effects(&self, mode: PowerMode) -> ModeEffects {
        *self.power.modes.iter().find(|m| m.mode == mode).expect("every power mode has its effects")
    }
}
