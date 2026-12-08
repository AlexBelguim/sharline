//! HOLLOW SUN's raid: its adapter from the map's data (spawns, extracts, switches) to a [`RaidPlan`], its gate (the
//! extract kinds only the map can answer) and its switch rule. `vetf_sim::raid::plan_for` finds it through the map
//! registry ([`super::DEF`]).
//!
//! The drop pods (`raid::raid_spawns`); all four extracts through `raid::extract_open`; BLACK START and PURGE wired
//! here (the lift's call buttons and the Cask Vault door are the map's).

use vetf_sim::level::{Level, Team};
use vetf_sim::raid::maps::zoned;
use vetf_sim::raid::switches::{SwitchDef, SwitchKind, SwitchLog};
use vetf_sim::raid::{ExtractDef, ExtractKind, Gate, RaidPlan, World};
use glam::Vec3;

pub const HOLLOW_SUN_BLACK_START: &str = "hs_black_start";
pub const HOLLOW_SUN_PURGE: &str = "hs_purge";

/// The plan before raid.ron.
pub fn plan(level: &Level) -> RaidPlan {
    hollow_sun_plan(level)
}

fn hollow_sun_plan(level: &Level) -> RaidPlan {
    use super::data::{ExtractKind as K, HollowSunData, Side};
    let d = HollowSunData::get();
    let mut p = RaidPlan::new(super::MAP_ID);
    let zones: Vec<String> = super::raid::insertion_points(level).into_iter().map(|(z, _, _)| z).collect();
    p.spawns = zoned(super::raid::raid_spawns(level), &zones, 1);
    for e in &d.raid.extracts {
        let z = super::raid::surface(level, e.at.0, e.at.1, 130.0).unwrap_or(0.0);
        let mut x = ExtractDef::new(&e.id, &e.name, Vec3::new(e.at.0, e.at.1, z), e.radius_m);
        x.stand_s = e.stand_s;
        x.recharge_s = e.recharge_s;
        x.for_side = match e.for_side {
            Side::West => Some(Team::A),
            Side::East => Some(Team::B),
            Side::Both => None,
        };
        x.kind = match e.kind {
            K::PowerGated => ExtractKind::PowerGated,
            K::Ride => ExtractKind::Ride,
            K::Timed => ExtractKind::Timed { windows: vec![] },
            K::WaterGated => ExtractKind::WaterGated,
        };
        p.extracts.push(x);
    }
    // the gallery's consoles: BLACK START's panel at the north end, PURGE in the middle (places.rs)
    let purge = d.vent.purge.console.unwrap_or((711.0, 729.5, 41.1));
    let mut black = SwitchDef::new(
        HOLLOW_SUN_BLACK_START,
        "BLACK START",
        "Throw BLACK START",
        (purge.0, purge.1 + 11.5, purge.2),
        2.0,
        d.black_start.hold_s,
        SwitchKind::Toggle,
    );
    black.cooldown_s = d.black_start.relock_s;
    p.switches.push(black);
    p.switches.push(SwitchDef::new(HOLLOW_SUN_PURGE, "PURGE", "Press PURGE", purge, 2.0, 0.0, SwitchKind::Button));
    p.gate = hollow_sun_gate;
    p.accepts = hollow_sun_accepts;
    p
}

/// The vent clock as the PURGE presses in the log move it.
pub fn hollow_sun_schedule(log: &SwitchLog, t: f32) -> super::vent::Schedule {
    super::vent::Schedule { purges: log.presses(HOLLOW_SUN_PURGE, t).map(|e| e.at_s).collect() }
}

/// Whether HOLLOW SUN has power at `t`: BLACK START on and the uplink charged since.
pub fn hollow_sun_power(log: &SwitchLog, t: f32) -> bool {
    let charge = super::data::HollowSunData::get().black_start.uplink_charge_s;
    log.on_since(HOLLOW_SUN_BLACK_START, false, t).is_some_and(|s| t >= s + charge)
}

fn hollow_sun_gate(x: &ExtractDef, t: f32, w: &World) -> Gate {
    let schedule = hollow_sun_schedule(w.switches, t);
    let open = super::raid::extract_open(&x.id, t, hollow_sun_power(w.switches, t), &schedule);
    let fires_in = match x.kind {
        // the Overland Tram leaves with whoever is aboard at the end of its call
        ExtractKind::Timed { .. } if open => {
            let tram = &super::data::HollowSunData::get().overland_tram;
            tram.calls_s.iter().find(|&&c| t >= c && t < c + tram.dwell_s).map(|c| c + tram.dwell_s - t)
        }
        _ => None,
    };
    Gate { open, at: None, fires_in }
}

/// BLACK START is locked in the vent's lock window; a PURGE counts only if it moves the clock.
fn hollow_sun_accepts(s: &SwitchDef, t: f32, w: &World) -> bool {
    let schedule = hollow_sun_schedule(w.switches, t);
    match s.id.as_str() {
        HOLLOW_SUN_BLACK_START => !super::vent::VentState::at(&schedule, t).black_start_locked(),
        HOLLOW_SUN_PURGE => schedule.accepts(t),
        _ => true,
    }
}
