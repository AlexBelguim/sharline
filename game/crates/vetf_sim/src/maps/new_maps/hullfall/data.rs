//! `game/assets/data/new_maps/hullfall.ron`: HULLFALL's tunable numbers (the Settle's clock, the extracts' rules,
//! the drop zones, the boss and the machine groups). Embedded, so the host and every client agree.

use serde::Deserialize;
use std::sync::OnceLock;

const RON: &str = include_str!("../../../../../../assets/data/new_maps/hullfall.ron");

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct HullfallData {
    pub raid_s: f32,
    pub settle: Settle,
    pub extracts: Vec<Extract>,
    pub insertions: Vec<Insertion>,
    pub boss: Boss,
    pub machines: Vec<MachineGroup>,
    pub ai_starts: Vec<(f32, f32)>,
    pub ai_waves_s: Vec<f32>,
    pub ai_wave_size: u32,
    /// Cover and clutter in the builder's blockout format ([`super::fill`]).
    #[serde(default)]
    pub fill: Vec<crate::build_mode::BlockoutPiece>,
}

/// MV1, the Settle.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct Settle {
    pub times_s: Vec<f32>,
    pub warn_s: f32,
    pub move_s: f32,
    /// Stage 0 to stage `times_s.len()`.
    pub pitch_deg: Vec<f32>,
    pub slide_m: f32,
    pub pivot_s: f32,
    pub pivot_z: f32,
    pub pad_off_stage: u32,
    pub jam_stage: u32,
    pub jam_shut: Vec<String>,
    pub jam_open: Vec<String>,
    pub carry_cell_m: f32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
pub enum Side {
    West,
    East,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub enum ExtractKind {
    /// Always open.
    Always,
    /// Opens `warm_up_s` after someone puts `item` in it, then stays open `open_s` for anyone.
    Item { item: String, warm_up_s: f32, open_s: f32 },
    /// Opened by the map's event (the Listener's wake-up).
    Event { spin_up_s: f32, open_s: f32, uses: u32 },
    /// The Bow's crew pad: no backpacks, and off from the settle's `pad_off_stage`.
    CrewPad { no_backpack: bool },
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct Extract {
    pub id: String,
    pub name: String,
    /// Design (x, y); the crew pad's comes from the Bow's pose instead.
    pub at: (f32, f32),
    pub radius_m: f32,
    pub countdown_s: f32,
    pub kind: ExtractKind,
    /// The spawn side whose always-open extract it is (`None`: everyone's).
    pub for_side: Option<Side>,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct Insertion {
    pub id: String,
    pub name: String,
    pub side: Side,
    pub rect: (f32, f32, f32, f32),
    pub sixteen: bool,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct Boss {
    pub name: String,
    pub chance: f32,
    pub lairs: Vec<(String, f32)>,
    pub guards: Vec<String>,
    pub lair_rest_s: f32,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct MachineGroup {
    pub id: String,
    pub kind: String,
    pub count: u32,
    pub chance: f32,
    pub radius_m: f32,
}

impl HullfallData {
    /// The embedded copy, parsed once.
    pub fn get() -> &'static HullfallData {
        static DATA: OnceLock<HullfallData> = OnceLock::new();
        DATA.get_or_init(|| {
            // implicit `Some`, as the builder's files are read (the fill's `tilt_deg`, `steps`, `sides`)
            ron::Options::default()
                .with_default_extension(ron::extensions::Extensions::IMPLICIT_SOME)
                .from_str(RON)
                .expect("game/assets/data/new_maps/hullfall.ron is valid")
        })
    }
}
