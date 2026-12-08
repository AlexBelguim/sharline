//! SKYFOOT's raid: its adapter from the map's data (`fill.spawns`, `fill.extracts`, the switches) to a [`RaidPlan`],
//! its gate and switch rule, and the containers that ride the climber's car. `vetf_sim::raid` finds them through the
//! map registry ([`super::DEF`]).
//!
//! `fill.spawns`; `fill.extracts`: X1 the climber's ride, X2 lamp power, X3, X4 a LINE CELL, X5 seeded; I1 lamp power
//! and I2 the slack lever wired here (I3 dispatch and I4 the spool room door are the map's).

use glam::Vec3;
use vetf_sim::build_mode::LootSpot;
use vetf_sim::level::Level;
use vetf_sim::raid::maps::{from_marker, marker_side};
use vetf_sim::raid::riders::Mover;
use vetf_sim::raid::switches::{SwitchDef, SwitchKind, SwitchLog};
use vetf_sim::raid::{ExtractDef, ExtractKind, Gate, RaidPlan, RaidSpawn, World};

/// SKYFOOT's switch ids (MAP.md 8, `features::SWITCHES`).
pub const SKYFOOT_LAMP: &str = "I1";
pub const SKYFOOT_SLACK: &str = "I2";

/// The climber's own switch log from the raid's (I1 on / off, I2 pulls).
pub fn skyfoot_log(log: &SwitchLog) -> super::climber::SwitchLog {
    use super::climber::{SwitchEvent, SwitchKind as C};
    let events = log
        .events
        .iter()
        .filter_map(|e| {
            let kind = match e.switch.as_str() {
                SKYFOOT_LAMP if e.on => C::LampOn,
                SKYFOOT_LAMP => C::LampOff,
                SKYFOOT_SLACK => C::SlackPulled,
                _ => return None,
            };
            Some(SwitchEvent { at_s: e.at_s as f64, kind })
        })
        .collect();
    super::climber::SwitchLog { events }
}

/// The plan before raid.ron.
pub fn plan(_: &Level) -> RaidPlan {
    skyfoot_plan()
}

fn skyfoot_plan() -> RaidPlan {
    use super::data::PlumbData;
    let d = PlumbData::embedded();
    let mut p = RaidPlan::new(super::MAP_ID);
    let ours = |mode: &str| mode == "all" || mode == "extraction";
    p.spawns = d
        .fill
        .spawns
        .iter()
        .filter(|s| ours(&s.mode))
        .map(|s| RaidSpawn {
            pos: vetf_sim::maps::design(s.position[0] as f32, s.position[1] as f32, s.position[2] as f32),
            yaw: vetf_sim::maps::design_yaw(s.yaw_deg as f32),
            side: marker_side(s.team.as_deref()),
            zone: s.group.clone().unwrap_or_default(),
        })
        .collect();
    let e = &d.extracts;
    for m in d.fill.extracts.iter().filter(|m| ours(&m.mode)) {
        let mut x = from_marker(m, [0.0; 3]);
        // MAP.md 9: the kinds and times are plumb_line.ron's `extracts`
        let (kind, stand) = match m.id.as_str() {
            "X1" => (ExtractKind::Ride, 0.0),
            "X2" => (ExtractKind::Switch { switch: SKYFOOT_LAMP.into(), delay_s: 0.0, open_s: None }, e.lamp_house_s),
            "X3" => (ExtractKind::Always, e.freight_gate_s),
            "X4" => (
                ExtractKind::Item { item: "line_cell".into(), warm_up_s: 0.0, open_s: e.balloon_open_s, each: false },
                e.balloon_s,
            ),
            "X5" => (ExtractKind::Seeded { chance: e.clinic_open_chance }, e.clinic_s),
            _ => (x.kind.clone(), x.stand_s),
        };
        x.kind = kind;
        x.stand_s = stand;
        p.extracts.push(x);
    }
    let s = &d.switches;
    for f in &super::features::SWITCHES {
        let at = (f.at.x, f.at.y, f.at.z);
        let def = match f.id {
            SKYFOOT_LAMP => {
                let mut def =
                    SwitchDef::new(f.id, f.name, "Throw the lamp power", at, 2.0, s.lamp_hold_s, SwitchKind::Toggle);
                def.cooldown_s = s.lamp_cooldown_s;
                def
            }
            SKYFOOT_SLACK => {
                SwitchDef::new(f.id, f.name, "Pull the slack lever", at, 2.0, s.slack_hold_s, SwitchKind::Button)
            }
            // I3 (the dispatch console) and I4 (the spool room's door): the map's agent wires them
            _ => continue,
        };
        p.switches.push(def);
    }
    p.gate = skyfoot_gate;
    p.accepts = skyfoot_accepts;
    p
}

/// X1 (Ride): the climber's car. Its volume rides the deck; from the car docking to the lock (the beam takes everyone
/// aboard, MAP.md 9.1) it carries, and it arrives at the lock.
fn skyfoot_gate(x: &ExtractDef, t: f32, w: &World) -> Gate {
    use super::climber::{Phase, State};
    let d = super::data::PlumbData::embedded();
    match x.kind {
        ExtractKind::Ride => {
            let s = State::at(d, t as f64, &skyfoot_log(w.switches));
            let at = Some(Vec3::new(x.at.x, x.at.y, s.deck_z));
            let carrying = matches!(s.phase, Phase::Docked | Phase::Ascending);
            let fires_in = carrying.then(|| (s.departure.lock_s(d) - t as f64).max(0.0) as f32);
            Gate { open: carrying, at, fires_in }
        }
        _ => Gate::SHUT,
    }
}

/// The slack lever only inside its cycle's window, once a cycle (`climber::SwitchLog::slack_allowed`).
fn skyfoot_accepts(s: &SwitchDef, t: f32, w: &World) -> bool {
    match s.id.as_str() {
        SKYFOOT_SLACK => skyfoot_log(w.switches).slack_allowed(super::data::PlumbData::embedded(), t as f64),
        _ => true,
    }
}

// ---------------------------------------------------------------------------------------------- riders

/// The ids of SKYFOOT's two CARGO PODs aboard the climber's car. loot.ron does not list them, the car carries them
/// ([`extra_spots`]); they open only after the car has left, until the lock (MAP.md 9.1, `climber::State::pods_open`).
pub const POD_IDS: [&str; 2] = ["pl_climber_pod_1", "pl_climber_pod_2"];
/// The container the pods are (CONTAINERS.md).
pub const POD_CONTAINER: &str = "climber_pod";

/// SKYFOOT's climber car (it docks, climbs and leaves).
pub const CAR: Mover = Mover { name: "SkyfootCar", carried: car_carried, openable: car_openable };

/// What spot `spot_id` rides, if anything.
pub fn mover_of(spot_id: &str) -> Option<Mover> {
    POD_IDS.contains(&spot_id).then_some(CAR)
}

/// The pods, where they stand with the car docked.
pub fn extra_spots() -> Vec<LootSpot> {
    let (cx, cy) = super::layout::CRADLE;
    let z = super::data::PlumbData::embedded().climber.dock_z;
    super::climber::PODS
        .iter()
        .zip(POD_IDS)
        .map(|(&(dx, dy), id)| {
            let mut s = LootSpot::new(id, [(cx + dx) as f64, (cy + dy) as f64, z as f64], "");
            // the pods face the car's middle along x
            s.yaw_deg = Some(0.0);
            s.choices.insert(POD_CONTAINER.into(), 1.0);
            s
        })
        .collect()
}

/// Where a point on the car (given with the car docked) is at `t`: the climber's timetable moves with I1 and I2.
fn car_carried(start: Vec3, t: f32, log: &SwitchLog) -> Vec3 {
    let d = super::data::PlumbData::embedded();
    let s = super::climber::State::at(d, t as f64, &skyfoot_log(log));
    start + Vec3::Z * (s.deck_z - d.climber.dock_z)
}

/// The pods open only on the climb.
fn car_openable(t: f32, log: &SwitchLog) -> bool {
    let d = super::data::PlumbData::embedded();
    super::climber::State::at(d, t as f64, &skyfoot_log(log)).pods_open(d)
}
