//! `game/assets/data/new_maps/harbour_front.ron`: the working port's numbers (truck paces, routes and stops, the
//! cranes' paces and sites). Embedded, so the host and every client build the same loop.

use serde::Deserialize;

const RON: &str = include_str!("../../../../../../assets/data/new_maps/harbour_front.ron");

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct PortData {
    pub trucks: TruckPace,
    pub port_run: PortRun,
    pub depot_run: DepotRun,
    pub gantry: CranePace,
    pub gantry_sites: [GantrySite; 2],
    pub sts: CranePace,
    pub sts_sites: [StsSite; 2],
}

#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
pub struct TruckPace {
    pub cruise_mps: f32,
    pub turn_mps: f32,
    pub reverse_mps: f32,
    pub ease_s: f32,
    pub corner_m: f32,
    pub warn_s: f32,
    pub sim_hz: f32,
}

/// What a truck stops for.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Deserialize)]
pub enum StopKind {
    Gate,
    Gantry,
    StsWest,
    StsEast,
    Dock,
    /// Under Harbour Yard's crane, in its truck lane (`harbour_yard::trucks`).
    YardCrane,
}

#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
pub struct StopDef {
    pub what: StopKind,
    /// Where the trailer's middle stands.
    pub at: (f32, f32),
    pub secs: f32,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct PortRun {
    pub trips: usize,
    pub spacing_s: f32,
    pub offset_s: f32,
    pub gantry_of_trip: Vec<usize>,
    pub route: Vec<(f32, f32)>,
    pub stops: Vec<StopDef>,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct LegDef {
    pub reverse: bool,
    pub route: Vec<(f32, f32)>,
    /// How long it stands at the leg's end.
    pub end_s: f32,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct DepotRun {
    pub trips: usize,
    pub offset_s: f32,
    pub legs: Vec<LegDef>,
}

#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
pub struct CranePace {
    pub drive: (f32, f32),
    pub trolley: (f32, f32),
    pub hoist: (f32, f32),
    pub latch_s: f32,
    pub high_m: f32,
    pub margin_s: f32,
    pub rest_after_s: f32,
}

#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
pub struct GantrySite {
    pub rest_y: f32,
    pub job_y: f32,
    pub lane_x: f32,
    pub buffer_x: f32,
    pub buffer_z: f32,
}

#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
pub struct StsSite {
    pub cx: f32,
    pub lane_y: f32,
    pub cell_y: f32,
    pub cell_z: f32,
}

impl PortData {
    pub fn embedded() -> Self {
        ron::from_str(RON).expect("game/assets/data/new_maps/harbour_front.ron is valid")
    }
}
