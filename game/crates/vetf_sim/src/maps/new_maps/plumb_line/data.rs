//! `game/assets/data/new_maps/plumb_line.ron`: PLUMB LINE's gameplay numbers (timetable, climber, sledges, switches,
//! extracts, the boss). Embedded at build time, so the host and every client run the same timetable.

use serde::Deserialize;

const EMBEDDED: &str = include_str!("../../../../../../assets/data/new_maps/plumb_line.ron");

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct PlumbData {
    pub timetable: Timetable,
    pub climber: Climber,
    pub sledges: Sledges,
    pub switches: Switches,
    pub extracts: Extracts,
    pub dispatcher: Dispatcher,
    pub machines: Vec<MachineChance>,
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
    pub chance: f32,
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
        DATA.get_or_init(|| ron::from_str(EMBEDDED).expect("assets/data/new_maps/plumb_line.ron is valid"))
    }
}
