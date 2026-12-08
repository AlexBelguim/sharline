//! Each map's raid: its adapter from the map's own data (spawns, extracts, switches) to a [`RaidPlan`], and its gate
//! (the extract kinds only the map can answer) and switch rule. `raid.ron` then adds what the maps' data leaves out
//! ([`RaidPlan::with_data`]).
//!
//! | map | spawns | extracts | switches wired here | left to the map's agent |
//! |---|---|---|---|---|
//! | LANTERN REEF | the insertion zones' team spawns | X1 rides the Glass Lift's car, X2 the Mule's hold while docked, X3 the drain lever, X4 capsules (no backpack), X5/X6 bells | the drain lever (raid.ron) | the Dry Dock's water itself |
//! | HULLFALL | the drop zones' pods | E1/E5 always, E2 a FUEL CELL, E3 the Listener after SW1b, E4 the crew pad until the third settle | none | SW1a / SW1b's panels (raid.ron), the vault doors |
//! | HOLLOW SUN | the drop pods (`raid::raid_spawns`) | all four through `raid::extract_open` | BLACK START, PURGE | the lift's call buttons, the Cask Vault door |
//! | SKYFOOT | `fill.spawns` | `fill.extracts`: X1 the climber's ride, X2 lamp power, X3, X4 a LINE CELL, X5 seeded | I1 lamp power, I2 slack lever | I3 dispatch, I4 spool room door |
//! | RIMEWELL | the insertion zones | X1/X2 always, X3 after a core pull, X4 FULL power, X5 a RELAY FUSE each | the breaker | the core pull's switch (raid.ron) |
//!
//! Landfall Valley's plan comes from its placements ([`from_placements`]), which the game holds.

use super::switches::{SwitchDef, SwitchKind, SwitchLog};
use super::{ExtractDef, ExtractKind, Gate, RaidPlan, RaidSpawn, World};
use crate::build_mode::{ExtractMarker, Placements};
use crate::level::{Level, Team};
use crate::maps::new_maps::{hollow_sun, hullfall, lantern_reef, plumb_line, rimewell};
use glam::Vec3;
use std::sync::OnceLock;

/// The plan of a code-built map, before raid.ron (`None`: not an extraction map).
pub fn plan(map: &str, level: &Level) -> Option<RaidPlan> {
    match map {
        lantern_reef::MAP_ID => Some(lantern_reef_plan()),
        hullfall::MAP_ID => Some(hullfall_plan()),
        hollow_sun::MAP_ID => Some(hollow_sun_plan(level)),
        plumb_line::MAP_ID => Some(skyfoot_plan()),
        rimewell::MAP_ID => Some(rimewell_plan()),
        _ => None,
    }
}

/// Every map with a plan here.
pub const MAPS: [&str; 5] =
    [lantern_reef::MAP_ID, hullfall::MAP_ID, hollow_sun::MAP_ID, plumb_line::MAP_ID, rimewell::MAP_ID];

fn v3(t: (f32, f32, f32)) -> Vec3 {
    Vec3::new(t.0, t.1, t.2)
}

/// Spawn points by zone: `points[i]` belongs to `zones[i / per]`.
fn zoned(points: Vec<crate::level::SpawnPoint>, zones: &[String], per: usize) -> Vec<RaidSpawn> {
    points
        .into_iter()
        .enumerate()
        .map(|(i, s)| RaidSpawn {
            pos: s.pos,
            yaw: s.yaw,
            side: s.team,
            zone: zones.get(i / per.max(1)).cloned().unwrap_or_default(),
        })
        .collect()
}

// ---------------------------------------------------------------------------------------------- builder markers

/// A builder extract marker (`placements.ron`, SKYFOOT's `fill.extracts`) as an extract: a box or a cylinder, its
/// stand time (`duration_seconds`), its kind from the marker's (`always`; `timed` from `opens_at_seconds`; `item`
/// with `required_item`; a "no backpack" condition), anything else a [`ExtractKind::Condition`] the map's gate answers.
pub fn from_marker(m: &ExtractMarker, origin: [f64; 3]) -> ExtractDef {
    let at = Vec3::new(
        (m.position[0] - origin[0]) as f32,
        (m.position[1] - origin[1]) as f32,
        (m.position[2] - origin[2]) as f32,
    );
    let mut x = ExtractDef::new(&m.id, &m.name, at, m.radius_m as f32);
    if m.shape == "box"
        && let Some(s) = m.size_m
    {
        x.half_xy = Some((s[0] as f32 / 2.0, s[1] as f32 / 2.0));
        x.above_m = s[2] as f32;
    }
    let p = &m.parameters;
    if let Some(s) = p.duration_seconds.filter(|_| m.kind != "timed" && m.kind != "item") {
        x.stand_s = s as f32;
    }
    let condition = p.condition.as_deref().unwrap_or("").to_ascii_lowercase();
    x.kind = match m.kind.as_str() {
        "always" => ExtractKind::Always,
        "timed" => {
            let from = p.opens_at_seconds.unwrap_or(0.0) as f32;
            let to = p.duration_seconds.map_or(f32::MAX, |d| from + d as f32);
            ExtractKind::Timed { windows: vec![(from, to)] }
        }
        "item" => match &p.required_item {
            Some(item) => ExtractKind::Item {
                item: item.clone(),
                warm_up_s: 0.0,
                open_s: p.duration_seconds.map_or(f32::MAX, |d| d as f32),
                each: false,
            },
            None => ExtractKind::Condition,
        },
        _ if condition.contains("no backpack") => {
            x.no_backpack = true;
            ExtractKind::Always
        }
        _ => ExtractKind::Condition,
    };
    x
}

/// A builder spawn marker's side: `team` "a"/"west"/"north"/"sea" is side A, "b"/"east"/"south"/"land" side B.
fn marker_side(team: Option<&str>) -> Option<Team> {
    match team.map(str::to_ascii_lowercase).as_deref() {
        Some("a" | "west" | "north" | "sea") => Some(Team::A),
        Some("b" | "east" | "south" | "land") => Some(Team::B),
        _ => None,
    }
}

/// The plan of a map whose raid is all builder markers (Landfall Valley's `placements.ron`): its `extraction` (and
/// `all`) spawns and extracts.
pub fn from_placements(map: &str, p: &Placements) -> RaidPlan {
    let mut plan = RaidPlan::new(map);
    let ours = |mode: &str| mode == "all" || mode == "extraction";
    plan.spawns = p
        .spawns
        .iter()
        .filter(|s| ours(&s.mode))
        .map(|s| {
            let [x, y, z] = crate::build_mode::collision::design_to_bevy(s.position, p.origin);
            RaidSpawn {
                pos: Vec3::new(x as f32, y as f32, z as f32),
                yaw: crate::maps::design_yaw(s.yaw_deg as f32),
                side: marker_side(s.team.as_deref()),
                zone: s.group.clone().unwrap_or_default(),
            }
        })
        .collect();
    plan.extracts = p.extracts.iter().filter(|e| ours(&e.mode)).map(|e| from_marker(e, p.origin)).collect();
    plan
}

// ---------------------------------------------------------------------------------------------- LANTERN REEF

fn reef_side(s: &str) -> Option<Team> {
    match s {
        "north" => Some(Team::A),
        "south" => Some(Team::B),
        _ => None,
    }
}

fn lantern_reef_plan() -> RaidPlan {
    use lantern_reef::data::{ExtractKind as K, ReefData};
    let d = ReefData::get();
    let mut p = RaidPlan::new(lantern_reef::MAP_ID);
    let zones: Vec<String> = d.raid.insertions.iter().map(|z| z.id.clone()).collect();
    p.spawns = zoned(lantern_reef::raid::team_spawns(), &zones, lantern_reef::raid::PER_ZONE);
    for e in &d.raid.extracts {
        let mut x = ExtractDef::new(&e.id, &e.name, v3(e.at), e.radius);
        x.stand_s = e.secs;
        x.capacity = e.capacity;
        x.for_side = reef_side(&e.for_side);
        x.kind = match e.kind {
            K::Ride => ExtractKind::Ride,
            K::Timed => ExtractKind::Timed { windows: vec![] },
            // the lever's numbers are raid.ron's (MAP.md M10); without them, open while it was ever pulled
            K::Drain => ExtractKind::Switch { switch: "lr_drain".into(), delay_s: 0.0, open_s: None },
            K::NoPack => ExtractKind::NoBackpack,
            K::Always => ExtractKind::Always,
        };
        p.extracts.push(x);
    }
    p.gate = lantern_reef_gate;
    p
}

/// X1 (Ride): the Glass Lift's car. Its volume rides the car's floor; it carries from the doors shutting at the island
/// to the top (the ride is the countdown). X2 (Timed): the Mule's hold, open while docked until the hatch shuts.
fn lantern_reef_gate(x: &ExtractDef, t: f32, _: &World) -> Gate {
    use lantern_reef::data::ReefData;
    let d = ReefData::get();
    match x.kind {
        ExtractKind::Ride => {
            let l = d.lift;
            let (z, _) = lantern_reef::movers::lift_at(t);
            let at = Some(Vec3::new(x.at.x, x.at.y, z));
            if t < l.opens_at_s {
                return Gate { at, ..Gate::SHUT };
            }
            let u = (t - l.opens_at_s) % l.period();
            let riding = u >= l.board_s && u < l.board_s + l.up_s;
            Gate { open: riding, at, fires_in: riding.then(|| l.board_s + l.up_s - u) }
        }
        ExtractKind::Timed { .. } => {
            let m = &d.mule;
            for &dock in &m.docks_at_s {
                let (from, to) = (dock + m.surface_s, dock + m.surface_s + m.docked_s - m.hatch_shuts_before_s);
                if t >= from && t < to {
                    return Gate { open: true, at: None, fires_in: Some(to - t) };
                }
            }
            Gate::SHUT
        }
        _ => Gate::SHUT,
    }
}

// ---------------------------------------------------------------------------------------------- HULLFALL

/// HULLFALL's Listener opens after this switch (SW1b, the junction; the map's agent places SW1a and SW1b).
pub const HULLFALL_SW1: &str = "hf_sw1b";

fn hullfall_plan() -> RaidPlan {
    use hullfall::data::{ExtractKind as K, HullfallData, Side};
    let d = HullfallData::get();
    let mut p = RaidPlan::new(hullfall::MAP_ID);
    let zones: Vec<String> = d.insertions.iter().map(|z| z.id.clone()).collect();
    p.spawns = zoned(hullfall::raid::spawns(), &zones, 3);
    let side = |s: Option<Side>| match s {
        Some(Side::West) => Some(Team::A),
        Some(Side::East) => Some(Team::B),
        None => None,
    };
    for e in &d.extracts {
        let at = hullfall::raid::extract_at(&e.id).unwrap_or(Vec3::new(e.at.0, e.at.1, 0.0));
        let mut x = ExtractDef::new(&e.id, &e.name, at, e.radius_m);
        x.stand_s = e.countdown_s;
        x.for_side = side(e.for_side);
        x.kind = match &e.kind {
            K::Always => ExtractKind::Always,
            K::Item { item, warm_up_s, open_s } => {
                ExtractKind::Item { item: item.clone(), warm_up_s: *warm_up_s, open_s: *open_s, each: false }
            }
            K::Event { spin_up_s, open_s, uses } => {
                x.uses = *uses;
                ExtractKind::Switch { switch: HULLFALL_SW1.into(), delay_s: *spin_up_s, open_s: Some(*open_s) }
            }
            K::CrewPad { no_backpack } => {
                x.no_backpack = *no_backpack;
                ExtractKind::DeadAfter
            }
        };
        p.extracts.push(x);
    }
    p.gate = hullfall_gate;
    p
}

/// E4 (DeadAfter): the Bow's crew pad works until the settle's `pad_off_stage` (`bow::pad_works`), not while the Bow
/// moves; its volume rides the pad.
fn hullfall_gate(x: &ExtractDef, t: f32, _: &World) -> Gate {
    use hullfall::bow;
    match x.kind {
        ExtractKind::DeadAfter => {
            let s = bow::settle_at(t);
            Gate { open: bow::pad_works(s.stage) && !s.moving, at: Some(bow::pad_at(s.pose)), fires_in: None }
        }
        _ => Gate::SHUT,
    }
}

// ---------------------------------------------------------------------------------------------- HOLLOW SUN

pub const HOLLOW_SUN_BLACK_START: &str = "hs_black_start";
pub const HOLLOW_SUN_PURGE: &str = "hs_purge";

fn hollow_sun_plan(level: &Level) -> RaidPlan {
    use hollow_sun::data::{ExtractKind as K, HollowSunData, Side};
    let d = HollowSunData::get();
    let mut p = RaidPlan::new(hollow_sun::MAP_ID);
    let zones: Vec<String> = hollow_sun::raid::insertion_points(level).into_iter().map(|(z, _, _)| z).collect();
    p.spawns = zoned(hollow_sun::raid::raid_spawns(level), &zones, 1);
    for e in &d.raid.extracts {
        let z = hollow_sun::raid::surface(level, e.at.0, e.at.1, 130.0).unwrap_or(0.0);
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
pub fn hollow_sun_schedule(log: &SwitchLog, t: f32) -> hollow_sun::vent::Schedule {
    hollow_sun::vent::Schedule { purges: log.presses(HOLLOW_SUN_PURGE, t).map(|e| e.at_s).collect() }
}

/// Whether HOLLOW SUN has power at `t`: BLACK START on and the uplink charged since.
pub fn hollow_sun_power(log: &SwitchLog, t: f32) -> bool {
    let charge = hollow_sun::data::HollowSunData::get().black_start.uplink_charge_s;
    log.on_since(HOLLOW_SUN_BLACK_START, false, t).is_some_and(|s| t >= s + charge)
}

fn hollow_sun_gate(x: &ExtractDef, t: f32, w: &World) -> Gate {
    let schedule = hollow_sun_schedule(w.switches, t);
    let open = hollow_sun::raid::extract_open(&x.id, t, hollow_sun_power(w.switches, t), &schedule);
    let fires_in = match x.kind {
        // the Overland Tram leaves with whoever is aboard at the end of its call
        ExtractKind::Timed { .. } if open => {
            let tram = &hollow_sun::data::HollowSunData::get().overland_tram;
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
        HOLLOW_SUN_BLACK_START => !hollow_sun::vent::VentState::at(&schedule, t).black_start_locked(),
        HOLLOW_SUN_PURGE => schedule.accepts(t),
        _ => true,
    }
}

// ---------------------------------------------------------------------------------------------- SKYFOOT

/// SKYFOOT's switch ids (MAP.md 8, `features::SWITCHES`).
pub const SKYFOOT_LAMP: &str = "I1";
pub const SKYFOOT_SLACK: &str = "I2";

/// The climber's own switch log from the raid's (I1 on / off, I2 pulls).
pub fn skyfoot_log(log: &SwitchLog) -> plumb_line::climber::SwitchLog {
    use plumb_line::climber::{SwitchEvent, SwitchKind as C};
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
    plumb_line::climber::SwitchLog { events }
}

fn skyfoot_plan() -> RaidPlan {
    use plumb_line::data::PlumbData;
    let d = PlumbData::embedded();
    let mut p = RaidPlan::new(plumb_line::MAP_ID);
    let ours = |mode: &str| mode == "all" || mode == "extraction";
    p.spawns = d
        .fill
        .spawns
        .iter()
        .filter(|s| ours(&s.mode))
        .map(|s| RaidSpawn {
            pos: crate::maps::design(s.position[0] as f32, s.position[1] as f32, s.position[2] as f32),
            yaw: crate::maps::design_yaw(s.yaw_deg as f32),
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
    for f in &plumb_line::features::SWITCHES {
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
    use plumb_line::climber::{Phase, State};
    let d = plumb_line::data::PlumbData::embedded();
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
        SKYFOOT_SLACK => skyfoot_log(w.switches).slack_allowed(plumb_line::data::PlumbData::embedded(), t as f64),
        _ => true,
    }
}

// ---------------------------------------------------------------------------------------------- RIMEWELL

pub const RIMEWELL_BREAKER: &str = "rw_breaker";

fn rimewell_data() -> &'static rimewell::data::Data {
    static D: OnceLock<rimewell::data::Data> = OnceLock::new();
    D.get_or_init(rimewell::data::Data::embedded)
}

fn rimewell_plan() -> RaidPlan {
    use rimewell::data::{Breaker, ExtractKind as K, Side};
    let d = rimewell_data();
    let mut p = RaidPlan::new(rimewell::MAP_ID);
    let zones: Vec<String> = d.features.insertion.iter().map(|z| z.id.clone()).collect();
    p.spawns = zoned(rimewell::spawns(), &zones, 4);
    for e in &d.features.extracts {
        let mut x = ExtractDef::new(&e.id, &e.name, v3(e.at), e.radius_m);
        x.for_side = e.for_side.map(|s| match s {
            Side::Sea => Team::A,
            Side::Land => Team::B,
        });
        x.kind = match e.kind {
            K::Always => ExtractKind::Always,
            // the core pull's numbers and switch are raid.ron's
            K::AfterCorePull => ExtractKind::Switch { switch: "rw_core_pull".into(), delay_s: 0.0, open_s: None },
            K::StationPower => ExtractKind::PowerGated,
            K::RelayFuse => ExtractKind::Item { item: "relay_fuse".into(), warm_up_s: 0.0, open_s: 0.0, each: true },
        };
        p.extracts.push(x);
    }
    let b = rimewell::layout::BREAKER;
    let mut breaker = SwitchDef::new(
        RIMEWELL_BREAKER,
        "STATION BREAKER",
        "Throw the breaker",
        b,
        2.0,
        d.power.hold_s,
        SwitchKind::Toggle,
    );
    breaker.cooldown_s = d.power.cooldown_s;
    breaker.start_on = d.power.start == Breaker::Full;
    p.switches.push(breaker);
    p.gate = rimewell_gate;
    p
}

/// The tick rate the breaker's log is kept in (its `PowerLog` counts ticks).
const POWER_HZ: f32 = 60.0;

/// The station's breaker log from the raid's switch log.
pub fn rimewell_power(log: &SwitchLog, t: f32) -> rimewell::power::PowerState {
    use rimewell::data::Breaker;
    use rimewell::power::{PowerLog, Throw};
    let tick = |s: f32| (s * POWER_HZ).round().max(0.0) as u32;
    let throws = log
        .presses(RIMEWELL_BREAKER, t)
        .map(|e| Throw { tick: tick(e.at_s), to: if e.on { Breaker::Full } else { Breaker::Off } })
        .collect();
    PowerLog { throws }.state_at(tick(t), POWER_HZ, &rimewell_data().power)
}

/// X4 (PowerGated): open once FULL power has warmed it up.
fn rimewell_gate(x: &ExtractDef, t: f32, w: &World) -> Gate {
    match x.kind {
        ExtractKind::PowerGated => Gate::open(rimewell_power(w.switches, t).x4 == rimewell::power::X4::Open),
        _ => Gate::SHUT,
    }
}
