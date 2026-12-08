//! `game/assets/data/new_maps/lantern_reef.ron`: every gameplay number of LANTERN REEF (timers, water rules, the
//! breach, the raid's insertions, extracts, boss and machines). Embedded, so the simulation and its tests agree.

use serde::Deserialize;
use std::sync::OnceLock;

const RON: &str = include_str!("../../../../../../assets/data/new_maps/lantern_reef.ron");

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct ReefData {
    pub name: String,
    pub sea_z: f32,
    pub water: WaterRules,
    pub lift: Lift,
    pub mule: Mule,
    pub flood: Flood,
    pub carousels: Carousels,
    pub breach: Breach,
    pub raid: Raid,
    /// The fill pass: cover, furniture and interiors as the builder's blockout pieces ([`super::fill`]).
    #[serde(default)]
    pub pieces: Vec<crate::build_mode::blockout::BlockoutPiece>,
}

#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
pub struct Wading {
    pub speed_mult: f32,
    pub slide: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
pub struct Deep {
    pub speed_mult: f32,
    pub gravity_mult: f32,
    pub jetpack: bool,
    pub slide: bool,
    pub terminal_mps: f32,
    pub fall_damage: bool,
    /// Seconds a frame's seal holds under water (DIRECTION_LOG 60).
    pub deep_seal_s: f32,
    /// Seconds out of deep water to refill an empty seal.
    pub deep_seal_recover_s: f32,
    /// Damage a second to health once the seal is spent.
    pub deep_shorts_hp_per_s: f32,
}

#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
pub struct WaterRules {
    pub waist_m: f32,
    pub deep_m: f32,
    pub waist: Wading,
    pub deep: Deep,
    pub pond_z: f32,
    pub dry_dock_z: f32,
    pub bullet_loss_per_m: f32,
    pub bullet_stop_m: f32,
}

#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
pub struct Lift {
    pub opens_at_s: f32,
    pub board_s: f32,
    pub up_s: f32,
    pub top_s: f32,
    pub down_s: f32,
    pub z_bottom: f32,
    pub z_top: f32,
    pub cage_top_z: f32,
    pub capacity: u32,
}

impl Lift {
    pub fn period(&self) -> f32 {
        self.board_s + self.up_s + self.top_s + self.down_s
    }
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct Mule {
    pub docks_at_s: Vec<f32>,
    pub surface_s: f32,
    pub docked_s: f32,
    pub hatch_shuts_before_s: f32,
    pub dive_s: f32,
    pub deck_z: f32,
    pub well_floor_z: f32,
    pub capacity: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
pub struct Flood {
    pub period_s: f32,
    pub dry_s: f32,
    pub fill_s: f32,
    pub full_s: f32,
    pub drain_s: f32,
    pub floor_z: f32,
    pub full_z: f32,
    pub phase_s: f32,
}

#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
pub struct Carousels {
    pub lap_s: f32,
    pub trays: u32,
    pub alternate: bool,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct Breach {
    pub sites: Vec<String>,
    pub scripted_window_s: (f32, f32),
    pub warn_s: f32,
    pub fill_s: f32,
    pub water_z: f32,
    pub seal_after_s: f32,
    pub seal_close_s: f32,
    pub unpatched_reopen_s: f32,
    pub panel_hp: f32,
    pub explosive_mult: f32,
    pub jet_s: f32,
    pub jet_len_m: f32,
    pub jet_half_width_m: f32,
    pub jet_push_mps: f32,
    pub eels_pvp: u32,
    pub eels_pve: (u32, u32),
    pub pve_second_pulse_s: f32,
    pub patch_s: f32,
    pub drain_s: f32,
    pub stays_flooded_if_unpatched: bool,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct Raid {
    pub length_s: f32,
    pub insertions: Vec<Insertion>,
    pub extracts: Vec<Extract>,
    pub boss: Boss,
    pub machines: Vec<MachineGroup>,
    /// SKATE's lanes and spawns (DIRECTION_LOG 58); the machine's code is a separate job.
    #[serde(default)]
    pub skate: Option<Skate>,
}

/// SKATE, the aquatic drone: it glides `glide_m` over the ground along lanes.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct Skate {
    pub glide_m: f32,
    pub speed_mps: f32,
    /// How many come in at a breach's burst (from its lane's spawns).
    pub on_breach: u32,
    pub lanes: Vec<SkateLane>,
    pub spawns: Vec<SkateSpawn>,
}

/// A patrol lane: design points (z: its height there), closed when `loops`. Either a machine group's (`group`, its
/// SKATE units start on it) or a breach site's (`breach`, flown round the hole while the breach is live).
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct SkateLane {
    pub id: String,
    #[serde(default)]
    pub group: Option<String>,
    #[serde(default)]
    pub breach: Option<String>,
    pub loops: bool,
    pub points: Vec<(f32, f32, f32)>,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct SkateSpawn {
    pub id: String,
    pub lane: String,
    pub at: (f32, f32, f32),
}

/// A spawn zone on the seabed (design rect `x0, y0, x1, y1`).
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct Insertion {
    pub id: String,
    pub name: String,
    pub side: String,
    pub rect: (f32, f32, f32, f32),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
pub enum ExtractKind {
    /// The volume rides a mover (the Glass Lift's car).
    Ride,
    /// A mover's timetable (the Mule's hold while it is docked).
    Timed,
    /// Live while a switch holds it open (the Dry Dock drained).
    Drain,
    /// No backpack; each capsule once a raid.
    NoPack,
    Always,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct Extract {
    pub id: String,
    pub name: String,
    pub kind: ExtractKind,
    pub at: (f32, f32, f32),
    pub radius: f32,
    pub for_side: String,
    pub secs: f32,
    pub capacity: u32,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct Lair {
    pub id: String,
    pub at: (f32, f32, f32),
    pub weight: f32,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct Boss {
    pub chance: f32,
    pub wakes_s: f32,
    pub lairs: Vec<Lair>,
    pub patrol: Vec<(f32, f32, f32)>,
    pub hears_m: f32,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct MachineGroup {
    pub id: String,
    pub at: (f32, f32, f32),
    pub radius: f32,
    pub units: Vec<(String, u32)>,
}

impl ReefData {
    /// The built-in copy (parsed once).
    pub fn get() -> &'static ReefData {
        static DATA: OnceLock<ReefData> = OnceLock::new();
        // the fill pieces' `steps` and `sides` are written bare, as the builder's own files are
        DATA.get_or_init(|| {
            ron::Options::default()
                .with_default_extension(ron::extensions::Extensions::IMPLICIT_SOME)
                .from_str(RON)
                .expect("game/assets/data/new_maps/lantern_reef.ron is valid")
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_data_parses_and_its_loops_add_up() {
        let d = ReefData::get();
        assert_eq!(d.name, "LANTERN REEF");
        assert!((d.lift.period() - 100.0).abs() < 1e-3, "the lift's loop is 100 s");
        let f = d.flood;
        assert!((f.dry_s + f.fill_s + f.full_s + f.drain_s - f.period_s).abs() < 1e-3);
        assert!(f.full_z > f.floor_z);
        assert!(
            d.water.deep_m > d.water.waist_m && d.breach.water_z >= d.water.deep_m,
            "a breach floods to seabed rules"
        );
        assert_eq!(d.breach.sites.len(), 3);
        assert!(d.breach.scripted_window_s.0 < d.breach.scripted_window_s.1);
        assert!(d.breach.seal_after_s > d.breach.fill_s, "the seals shut after the street has filled");
        let ins = &d.raid.insertions;
        assert_eq!(ins.iter().filter(|i| i.side == "north").count(), 3);
        assert_eq!(ins.iter().filter(|i| i.side == "south").count(), 3);
        assert_eq!(d.raid.extracts.len(), 6);
        assert!(d.mule.docks_at_s.windows(2).all(|w| w[1] - w[0] > d.mule.surface_s + d.mule.docked_s + d.mule.dive_s));
    }
}
