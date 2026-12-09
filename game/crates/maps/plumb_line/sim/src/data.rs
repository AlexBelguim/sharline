//! `game/assets/data/new_maps/plumb_line.ron`: SKYFOOT's gameplay numbers (timetable, climber, sledges, switches,
//! extracts, the boss). Embedded at build time, so the host and every client run the same timetable.

use crate::build_mode::blockout::BlockoutPiece;
use crate::build_mode::{ExtractMarker, SpawnMarker};
use serde::Deserialize;

const EMBEDDED: &str = include_str!("../../../../../assets/data/new_maps/plumb_line.ron");

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct PlumbData {
    pub timetable: Timetable,
    pub climber: Climber,
    pub sledges: Sledges,
    pub switches: Switches,
    pub extracts: Extracts,
    pub dispatcher: Dispatcher,
    pub machines: Vec<MachineChance>,
    /// The fill pass: enterable buildings, furniture and cover as builder blockout pieces, the raid's markers and the
    /// nav graph the tests walk.
    #[serde(default)]
    pub fill: Fill,
    /// The ground's relief in the open zones, the Camp Wash and the culvert's hump (STORY_LAYOUT.md 12, "Terrain";
    /// [`super::terrain`]).
    #[serde(default)]
    pub terrain: Terrain,
    /// The Rim's two lifts (STORY_LAYOUT.md 8): the Shift Incline (a mover) and the stuck Camp Hoist
    /// ([`super::incline`]).
    #[serde(default)]
    pub incline: Incline,
    #[serde(default)]
    pub hoist: Incline,
}

/// An inclined lift up the Rim's face: a stair beside a track, a level car on the track. Its car runs a cycle: up
/// over `up_s`, `top_s` at the top, down over `down_s`, `bottom_s` at the foot (a pure function of the raid's time);
/// a stuck one stands at `stuck_at` of the way up (0 the foot, 1 the head) for ever.
#[derive(Debug, Clone, Copy, Default, PartialEq, Deserialize)]
pub struct Incline {
    /// The stair's lane and the track's (design x0, x1).
    pub stair_x: (f32, f32),
    pub track_x: (f32, f32),
    /// The foot (on the lower terrace) and the head (at the Rim's edge), design y.
    pub foot_y: f32,
    pub head_y: f32,
    pub foot_z: f32,
    pub head_z: f32,
    /// The car's length along the track, its deck's thickness and its side rails' height.
    pub car_len_m: f32,
    pub deck_t: f32,
    pub rail_h: f32,
    pub up_s: f32,
    pub top_s: f32,
    pub down_s: f32,
    pub bottom_s: f32,
    #[serde(default)]
    pub stuck_at: Option<f32>,
}

/// The ground's relief (design/maps/tether_base/STORY_LAYOUT.md 4.1, 8, 12): where the ground is a height field
/// rather than the flat slabs, the two noise layers in the named open zones, the flats they keep off, the Camp Wash
/// and the West Road's culvert. Design metres (x east, y north, z up).
#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
pub struct Terrain {
    /// Where the ground is the height field: rects on even metres (the field's 2 m grid). Its base height there is
    /// the plateau's (0) behind the Rim's lip and the lower terrace's (-14) in front of it. Two regions that touch
    /// overlap or meet edge to edge.
    pub regions: Vec<TerrainRegion>,
    /// The Rim: its broken lip, its rock face and the talus at its foot (DIRECTION_LOG 74).
    pub rim: Rim,
    /// Graded ground (the Rim Road's bench): the field is lifted to each line, with a fill bank falling from its
    /// edges.
    #[serde(default)]
    pub grades: Vec<Grade>,
    /// The scree rib under each lift's track: how far under the track's bed its crest lies, and its flanks' slope.
    pub rib_drop_m: f32,
    pub rib_fill_deg: f32,
    /// The named open zones (4.1): the only ground the noise lifts and folds; it fades out over `edge_m` inside each.
    pub open_zones: Vec<OpenZone>,
    pub edge_m: f32,
    /// The relief: value noise, each layer a wavelength and an amplitude (m either way).
    pub noise: Vec<NoiseLayer>,
    pub seed: u32,
    /// Flat ground (pads, spawn zones, drop zones): rects, and lines with a width (roads and tracks). The relief rises
    /// from them over `flat_margin_m`. Every fill piece, drop zone, extract and nav node in a region gets a flat of its
    /// own (`piece_flat_m` round a piece, `point_flat_m` round a point).
    pub flats: Vec<(f32, f32, f32, f32)>,
    pub flat_lines: Vec<FlatLine>,
    pub flat_margin_m: f32,
    pub piece_flat_m: f32,
    pub point_flat_m: f32,
    pub wash: Wash,
    pub culvert: Culvert,
    /// Built banks (STORY_LAYOUT 8: the spoil bank beside the Tension Hall), lifted out of the field.
    #[serde(default)]
    pub banks: Vec<Bank>,
}

/// A heaped bank: its crest line, its height, how far either side of the crest stays at full height, and how far
/// from the crest its foot lies.
#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
pub struct Bank {
    pub name: String,
    pub crest: Vec<(f32, f32)>,
    pub height_m: f32,
    pub crest_half_m: f32,
    pub foot_m: f32,
}

#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
pub struct TerrainRegion {
    pub name: String,
    pub rect: (f32, f32, f32, f32),
}

/// The Rim (`super::cliff`): the control line of its top edge with the plateau on its left, how the edge is broken
/// into bays and spurs, where it must stay on the control line, and the talus at its foot.
#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
pub struct Rim {
    pub control: Vec<(f32, f32)>,
    /// Points closing the control line round the plateau (from the line's end back to its start).
    pub behind: Vec<(f32, f32)>,
    pub step_m: f32,
    pub corner_m: f32,
    pub depth_m: f32,
    /// How far behind the lip the field's low ground runs on under the rock before the plateau starts.
    pub jump_m: f32,
    /// The edge's wander: a long wave and a rough one (its share of the long one's size), and how far a bay cuts
    /// into the plateau at most. How far a spur stands out is each station's.
    pub wavelength_m: f32,
    pub rough_wavelength_m: f32,
    pub rough: f32,
    pub bay_m: f32,
    pub seed: u32,
    /// Stations along the control line: between two of them a spur's reach and the talus's height run evenly from
    /// one's to the other's.
    pub stations: Vec<RimStation>,
    /// Where the edge stays on the control line (x, y, radius): what is built at the Rim's edge. The wander comes
    /// back over `pin_fade_m` beyond the radius.
    pub pins: Vec<(f32, f32, f32)>,
    pub pin_fade_m: f32,
    /// The talus: its slope, and how much its height wanders along the Rim (a share either way).
    pub talus_deg: f32,
    pub talus_wander: f32,
    pub talus_wavelength_m: f32,
    /// How much height a heap's foot (the talus's, the Rim Road's bank's, a lift's rib's) is rounded over.
    pub foot_round_m: f32,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Deserialize)]
pub struct RimStation {
    pub at: (f32, f32),
    pub spur_m: f32,
    pub talus_m: f32,
}

/// A graded line (a road's bench): its centre line with heights, how far either side of it the ground lies at the
/// line's height (the road and its shoulders), and the fill bank's slope beyond.
#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
pub struct Grade {
    pub name: String,
    pub line: Vec<(f32, f32, f32)>,
    pub half_m: f32,
    pub fill_deg: f32,
}

#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
pub struct OpenZone {
    pub name: String,
    pub outline: Vec<(f32, f32)>,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Deserialize)]
pub struct NoiseLayer {
    pub wavelength_m: f32,
    pub amp_m: f32,
}

#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
pub struct FlatLine {
    pub name: String,
    pub points: Vec<(f32, f32)>,
    pub width_m: f32,
}

/// A dry wash: its centre line, its width at the top, its floor's width, its depth, and how far its ends take to
/// rise to the ground; and how much of the open ground's relief is left at its banks (`calm`), back to all of it
/// `calm_m` out from them: a wash runs where the ground is gentle, and its banks are steep enough alone.
#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
pub struct Wash {
    pub line: Vec<(f32, f32)>,
    pub width_m: f32,
    pub floor_m: f32,
    pub depth_m: f32,
    pub taper_m: f32,
    pub calm: f32,
    pub calm_m: f32,
}

/// The culvert under a road where it crosses the wash: its footprint's centre, its length across the wash (x) and
/// along it (y, the pipe's length), the pipe's radius and wall, and the hump it puts in the road (its height, and how
/// far the road takes to come down from it each side).
#[derive(Debug, Clone, Copy, Default, PartialEq, Deserialize)]
pub struct Culvert {
    pub x: f32,
    pub y: f32,
    pub length_m: f32,
    pub width_m: f32,
    pub r: f32,
    pub pipe_wall_m: f32,
    pub hump_m: f32,
    pub ramp_m: f32,
}

/// The fill pass (BUILD_NOTES.md), in the builder's own formats (`design/systems/BUILDER_MODE.md`).
#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
pub struct Fill {
    /// Massing the fill replaces with enterable buildings (design x0, y0, x1, y1): a block whose middle lies in one
    /// is not built.
    #[serde(default)]
    pub hollow: Vec<(f32, f32, f32, f32)>,
    /// Blockout pieces: walls, floors, stairs, furniture, cover (ground-centre pivots, design metres).
    #[serde(default)]
    pub pieces: Vec<BlockoutPiece>,
    /// The extraction raid's drop pods (MAP.md 10.1), grouped by drop zone.
    #[serde(default)]
    pub spawns: Vec<SpawnMarker>,
    /// The extraction raid's extracts (MAP.md 9).
    #[serde(default)]
    pub extracts: Vec<ExtractMarker>,
    /// Each furnished building's key light, one a storey (the art's point lights; the sim ignores them).
    #[serde(default)]
    pub lights: Vec<FillLight>,
    #[serde(default)]
    pub nav: Nav,
}

/// A room's key light: where (design frame), its colour (0-1), its strength (lux at 3 m) and its reach (m).
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
pub struct FillLight {
    pub at: (f32, f32, f32),
    pub colour: (f32, f32, f32),
    pub lux: f32,
    pub range: f32,
}

impl Fill {
    /// Whether a block centred at (x, y) gives way to the fill.
    pub fn is_hollow(&self, x: f32, y: f32) -> bool {
        self.hollow.iter().any(|&(x0, y0, x1, y1)| x >= x0 && x <= x1 && y >= y0 && y <= y1)
    }
}

/// The routes the tests walk with the real controller: spawns, extracts and the hubs between them.
#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
pub struct Nav {
    pub nodes: Vec<NavNode>,
    /// Open on purpose (drop zones, team spawn areas, the Processional): the cover rule skips them.
    #[serde(default)]
    pub open: Vec<(f32, f32, f32, f32)>,
    pub edges: Vec<NavEdge>,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct NavNode {
    pub id: String,
    /// Design x, y and the floor's height.
    pub at: (f32, f32, f32),
    /// "spawn", "extract" or "" (a hub or a building's point).
    #[serde(default)]
    pub kind: String,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct NavEdge {
    pub from: String,
    pub to: String,
    /// Design x, y points between them.
    #[serde(default)]
    pub via: Vec<(f32, f32)>,
    /// A main route out of doors: cover at least every ~25 m along it.
    #[serde(default)]
    pub cover: bool,
}

/// A machine group's members and spawn chance (its spawn point is in `features::MACHINES`).
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct MachineChance {
    pub id: String,
    pub members: String,
    pub chance: f32,
}

#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
pub struct Timetable {
    pub period_s: f32,
    pub first_departure_s: f32,
    /// Departures in an extraction raid (the raid's own clock; the map's movers keep cycling past them).
    pub departures: u32,
    pub raid_s: f32,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct Climber {
    pub dock_z: f32,
    pub lock_z: f32,
    pub gone_z: f32,
    /// (seconds from the departure, deck height): coming down, to the dock.
    pub descent: Vec<(f32, f32)>,
    pub ascent: Vec<(f32, f32)>,
    pub ascent_express: Vec<(f32, f32)>,
    pub release_s: f32,
    /// (seconds after the lock, deck height): on out of sight.
    pub after_lock: Vec<(f32, f32)>,
    pub gates: Gates,
    pub car: Car,
    pub pods_open_from_s: f32,
    pub leap_until_s: f32,
}

#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
pub struct Gates {
    pub open_s: f32,
    pub close_s: f32,
    pub slide_s: f32,
}

/// The car's shape (metres; heights above its deck).
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
pub struct Car {
    pub half_w: f32,
    pub floor_t: f32,
    pub roof_z: f32,
    pub roof_t: f32,
    pub panel_h: f32,
    pub gap_w: f32,
    pub drive_half: f32,
    pub drive_top: f32,
    pub rail_h: f32,
}

#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
pub struct Sledges {
    pub travel_m: f32,
    pub up: (f32, f32),
    pub down: (f32, f32),
}

#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
pub struct Switches {
    pub lamp_hold_s: f32,
    pub lamp_cooldown_s: f32,
    pub slack_hold_s: f32,
    pub slack_window: (f32, f32),
    pub slack_delay_s: f32,
    pub console_hold_s: f32,
    pub release_stores_hold_s: f32,
}

#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
pub struct Extracts {
    pub lamp_house_s: f32,
    pub freight_gate_s: f32,
    pub balloon_s: f32,
    pub balloon_open_s: f32,
    pub clinic_s: f32,
    pub clinic_open_chance: f32,
}

#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
pub struct Dispatcher {
    /// The chance he spawns in a PvP extraction raid (about a third).
    pub chance: f32,
    /// Raid seconds at which a lured Dispatcher (a boss lure used at the raid's start) spawns at
    /// `features::BOSS_LATE_SPAWN`, before the second departure's boarding window.
    pub lure_spawn_s: f32,
    /// Whether he boards the climber in a PvP raid: never (a ride is player against player); the campaign finale
    /// sends him aboard on its own.
    pub boards_car_in_raids: bool,
    pub tower_spawn_chance: f32,
    pub to_platform_s: f32,
    pub fires_on_car_until_s: f32,
    pub back_to_tower_s: f32,
    pub chase_m: f32,
}

impl PlumbData {
    /// The built-in copy (the sim's movers always use it: every peer must agree).
    pub fn embedded() -> &'static PlumbData {
        static DATA: std::sync::OnceLock<PlumbData> = std::sync::OnceLock::new();
        DATA.get_or_init(|| Self::parse(EMBEDDED).expect("assets/data/new_maps/plumb_line.ron is valid"))
    }

    /// Parse the file (as the builder reads its documents: an `Option` field takes a bare value, `steps: 14`).
    pub fn parse(text: &str) -> Result<PlumbData, ron::error::SpannedError> {
        ron::Options::default().with_default_extension(ron::extensions::Extensions::IMPLICIT_SOME).from_str(text)
    }
}
