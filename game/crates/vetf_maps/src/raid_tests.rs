//! The raid on the real maps (moved from `vetf_sim`'s raid tests, which keep the rules on made-up plans): the five
//! maps' plans and gates, the switch log on RIMEWELL's breaker, and the containers that ride movers.

use crate::{hollow_sun, hullfall, lantern_reef, plumb_line, rimewell};
use glam::Vec3;
use std::sync::OnceLock;
use vetf_sim::raid::data::RaidData;
use vetf_sim::raid::riders;
use vetf_sim::raid::switches::{SwitchLog, SwitchPress};
use vetf_sim::raid::{ExtractKind, RaidPlan, RaidRun, World, plan_for};

/// The adapters' switch ids and helpers, where they were (`vetf_sim::raid::maps`) before they moved to their maps.
mod maps {
    pub use crate::hollow_sun::raid_plan::{HOLLOW_SUN_BLACK_START, HOLLOW_SUN_PURGE, hollow_sun_power, hollow_sun_schedule};
    pub use crate::hullfall::raid_plan::HULLFALL_SW1;
    pub use crate::plumb_line::raid_plan::{SKYFOOT_LAMP, SKYFOOT_SLACK, skyfoot_log};
    pub use crate::rimewell::raid_plan::{RIMEWELL_BREAKER, rimewell_power};
}

fn log() -> SwitchLog {
    SwitchLog::default()
}

fn world(log: &SwitchLog) -> World<'_> {
    World { switches: log, seed: 7 }
}

#[test]
fn the_switch_log_round_trips_and_clients_agree_with_the_host() {
    let p = plan(rimewell::MAP_ID);
    let breaker = p.switch(maps::RIMEWELL_BREAKER).unwrap().clone();
    let mut host = log();
    host.press(&breaker, 30.0, 4, false, true).unwrap();
    host.press(&breaker, 30.0 + breaker.cooldown_s + 1.0, 5, false, true).unwrap();
    let text = ron::to_string(&host).unwrap();
    let client: SwitchLog = ron::from_str(&text).unwrap();
    assert_eq!(client, host);
    let run = RaidRun::new(&p);
    for t in [0.0, 60.0, 200.0, 400.0] {
        assert_eq!(run.statuses(&p, t, &world(&host)), run.statuses(&p, t, &world(&client)), "at {t}");
    }
    let press = SwitchPress { at_s: 1.5, switch: "I1".into(), by: 9, on: true };
    assert_eq!(ron::from_str::<SwitchPress>(&ron::to_string(&press).unwrap()).unwrap(), press);
}

// ---------------------------------------------------------------------------------------------- the maps

fn level(map: &str) -> &'static vetf_sim::level::Level {
    static LEVELS: OnceLock<std::sync::Mutex<Vec<(String, &'static vetf_sim::level::Level)>>> = OnceLock::new();
    let m = LEVELS.get_or_init(Default::default);
    let mut v = m.lock().unwrap();
    if let Some((_, l)) = v.iter().find(|(n, _)| n == map) {
        return l;
    }
    let l: &'static vetf_sim::level::Level = Box::leak(Box::new(crate::by_name(map).expect("builds")));
    v.push((map.into(), l));
    l
}

fn plan(map: &str) -> RaidPlan {
    plan_for(map, level(map)).unwrap_or_else(|| panic!("{map} has a plan"))
}

#[test]
fn raid_ron_parses_and_names_real_extracts() {
    let d = RaidData::get();
    for (map, m) in &d.maps {
        assert!(vetf_sim::raid::maps::maps().contains(&map.as_str()), "raid.ron names map {map}");
        let p = plan(map);
        for id in m.extracts.keys() {
            assert!(p.extract(id).is_some(), "raid.ron {map}: extract {id}");
        }
        for id in m.prompts.keys().chain(m.holds.keys()) {
            assert!(p.switch(id).is_some(), "raid.ron {map}: switch {id}");
        }
    }
    assert!(RaidData::parse("(below_m: -1.0, above_m: 3.0, stand_s: 8.0, hud: (title: \"\", line: \"\", ride_title: \"\", ride_line: \"\", full: \"\", out: \"\", out_line: \"\", hold: \"\"))").is_err());
}

/// The switches a plan's extracts name that the per-map agents still place (raid.ron says so).
const HOOKED: [&str; 2] = [maps::HULLFALL_SW1, "rw_core_pull"];

#[test]
fn the_five_maps_load_their_spawns_and_extracts() {
    let expect = [
        (lantern_reef::MAP_ID, lantern_reef::data::ReefData::get().raid.extracts.len()),
        (hullfall::MAP_ID, 5),
        (hollow_sun::MAP_ID, hollow_sun::data::HollowSunData::get().raid.extracts.len()),
        (plumb_line::MAP_ID, 5),
        (rimewell::MAP_ID, 6),
    ];
    for (map, n) in expect {
        let p = plan(map);
        assert_eq!(p.extracts.len(), n, "{map}'s extracts");
        assert!(p.spawns.len() >= 4, "{map}: {} spawns", p.spawns.len());
        assert!(p.spawns.iter().all(|s| s.pos.is_finite() && !s.zone.is_empty()), "{map}: spawns with zones");
        let mut ids: Vec<&str> = p.extracts.iter().map(|x| x.id.as_str()).collect();
        ids.sort();
        ids.dedup();
        assert_eq!(ids.len(), n, "{map}: unique extract ids");
        for x in &p.extracts {
            assert!(x.at.is_finite() && x.radius_m > 0.0 && x.stand_s >= 0.0, "{map} {}", x.id);
            assert!(x.kind != ExtractKind::Condition, "{map} {}: every kind is known", x.id);
            // the one upgrade-gated extract so far: RIMEWELL's Cliff Relay (ICE SPIKES; STORY_LAYOUT 11.3)
            let gated = map == rimewell::MAP_ID && x.id == "X6";
            assert_eq!(x.requires_upgrade.is_some(), gated, "{map} {}: upgrade-gated extracts", x.id);
            if let ExtractKind::Switch { switch, .. } = &x.kind {
                assert!(p.switch(switch).is_some() || HOOKED.contains(&switch.as_str()), "{map} {}: {switch}", x.id);
            }
        }
        for s in &p.switches {
            s.check().unwrap();
        }
        // every key item it names is a loot.ron key (the inventory's keys carry it)
        let keys = &vetf_sim::GameData::embedded().loot.keys;
        let is_key = |id: &str| keys.iter().any(|k| k.id == id);
        for x in &p.extracts {
            if let ExtractKind::Item { item, .. } = &x.kind {
                assert!(is_key(item), "{map} {}: {item} is a loot.ron key", x.id);
            }
        }
        for k in &p.keys {
            assert!(is_key(&k.key), "{map}: {} is a loot.ron key", k.key);
        }
        // the keys lie on the map's own loot spots
        let loot = vetf_sim::build_mode::Placements::from_ron(
            &std::fs::read_to_string(
                std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/maps").join(map).join("loot.ron"),
            )
            .unwrap(),
        )
        .unwrap();
        for k in &p.keys {
            for s in &k.spots {
                assert!(loot.loot_spots.iter().any(|l| &l.id == s), "{map}: key {} on spot {s}", k.key);
            }
        }
    }
}

#[test]
fn lantern_reef_lift_and_mule() {
    let p = plan(lantern_reef::MAP_ID);
    let d = lantern_reef::data::ReefData::get();
    let (i, _) = p.extracts.iter().enumerate().find(|(_, x)| x.kind == ExtractKind::Ride).unwrap();
    let l = log();
    let run = RaidRun::new(&p);
    let at = |t: f32| p.status(i, &run, t, &world(&l), &|_| false);
    assert!(!at(d.lift.opens_at_s - 1.0).open, "not before the lift runs");
    let t = d.lift.opens_at_s + d.lift.board_s + 1.0;
    let s = at(t);
    assert!(s.open);
    assert!((s.fires_in.unwrap() - (d.lift.up_s - 1.0)).abs() < 1e-3);
    assert!((s.at.z - lantern_reef::movers::lift_at(t).0).abs() < 1e-4, "the volume rides the car");
    let (j, _) = p.extracts.iter().enumerate().find(|(_, x)| matches!(x.kind, ExtractKind::Timed { .. })).unwrap();
    let dock = d.mule.docks_at_s[0] + d.mule.surface_s;
    assert!(!p.status(j, &run, dock - 1.0, &world(&l), &|_| false).open);
    assert!(p.status(j, &run, dock + 1.0, &world(&l), &|_| false).open, "the Mule's hold while docked");
    // the drain lever opens the Dry Dock 60 s after it is pulled (raid.ron)
    let (k, x) = p.extracts.iter().enumerate().find(|(_, x)| matches!(x.kind, ExtractKind::Switch { .. })).unwrap();
    let ExtractKind::Switch { switch, delay_s, .. } = &x.kind else { unreachable!() };
    let mut l = log();
    l.press(p.switch(switch).unwrap(), 100.0, 1, false, true).unwrap();
    assert!(!p.status(k, &run, 100.0 + delay_s - 1.0, &world(&l), &|_| false).open);
    assert!(p.status(k, &run, 100.0 + delay_s + 1.0, &world(&l), &|_| false).open);
}

#[test]
fn hullfall_crew_pad_dies_with_the_settles_and_the_listener_waits_for_sw1b() {
    let p = plan(hullfall::MAP_ID);
    let s = &hullfall::data::HullfallData::get().settle;
    let (i, x) = p.extracts.iter().enumerate().find(|(_, x)| x.kind == ExtractKind::DeadAfter).unwrap();
    assert!(x.no_backpack);
    let l = log();
    let run = RaidRun::new(&p);
    assert!(p.status(i, &run, 1.0, &world(&l), &|_| false).open, "works at the start");
    let off = s.times_s[(s.pad_off_stage as usize).saturating_sub(1)] + s.move_s + 1.0;
    assert!(!p.status(i, &run, off, &world(&l), &|_| false).open, "dead after its stage");
    let moving = s.times_s[0] + s.move_s / 2.0;
    let st = p.status(i, &run, moving, &world(&l), &|_| false);
    assert!(!st.open, "not while the Bow moves");
    assert!(st.at.distance(x.at) > 0.01, "its volume rides the pad");
    let (j, _) = p
        .extracts
        .iter()
        .enumerate()
        .find(|(_, x)| matches!(&x.kind, ExtractKind::Switch { switch, .. } if switch == maps::HULLFALL_SW1))
        .unwrap();
    assert!(!p.status(j, &run, 600.0, &world(&l), &|_| false).open, "the Listener sleeps until SW1b");
    assert!(p.extracts.iter().any(|x| matches!(&x.kind, ExtractKind::Item { item, .. } if item == "fuel_cell")));
}

#[test]
fn hollow_sun_black_start_powers_the_uplink_and_purge_moves_the_vent() {
    let p = plan(hollow_sun::MAP_ID);
    let d = hollow_sun::data::HollowSunData::get();
    let black = p.switch(maps::HOLLOW_SUN_BLACK_START).unwrap().clone();
    let (i, _) = p.extracts.iter().enumerate().find(|(_, x)| x.kind == ExtractKind::PowerGated).unwrap();
    let run = RaidRun::new(&p);
    // a moment BLACK START is not locked
    let free =
        (0..3000).map(|s| s as f32).find(|&t| p.accepts(&black, t, &world(&log()))).expect("BLACK START can be thrown");
    let mut l = log();
    l.press(&black, free, 1, false, true).unwrap();
    assert!(!p.status(i, &run, free + d.black_start.uplink_charge_s - 1.0, &world(&l), &|_| false).open, "charging");
    assert!(p.status(i, &run, free + d.black_start.uplink_charge_s + 1.0, &world(&l), &|_| false).open, "powered");
    assert!(maps::hollow_sun_power(&l, free + d.black_start.uplink_charge_s + 1.0));
    // some moment refuses it (the vent's lock window) if the vent has one
    let locked = (0..3000).map(|s| s as f32).find(|&t| !p.accepts(&black, t, &world(&log())));
    if let Some(t) = locked {
        assert!(hollow_sun::vent::VentState::at(&Default::default(), t).black_start_locked());
    }
    // a PURGE the clock takes moves it
    let purge = p.switch(maps::HOLLOW_SUN_PURGE).unwrap().clone();
    if let Some(t) = (0..3000).map(|s| s as f32).find(|&t| p.accepts(&purge, t, &world(&log()))) {
        let mut l = log();
        l.press(&purge, t, 1, false, true).unwrap();
        assert_ne!(maps::hollow_sun_schedule(&l, t + 1.0), Default::default());
    }
}

#[test]
fn skyfoot_ride_lamp_and_switch_log() {
    let p = plan(plumb_line::MAP_ID);
    let d = plumb_line::data::PlumbData::embedded();
    let (i, x) = p.extracts.iter().enumerate().find(|(_, x)| x.kind == ExtractKind::Ride).unwrap();
    assert_eq!(x.id, "X1");
    let l = log();
    let run = RaidRun::new(&p);
    let state = |t: f32| plumb_line::climber::State::at(d, t as f64, &plumb_line::climber::SwitchLog::default());
    let span = (d.timetable.period_s * 2.0) as u32;
    let docked = (0..span).map(|s| s as f32).find(|&t| state(t).phase == plumb_line::climber::Phase::Docked).unwrap();
    let gone = (0..span).map(|s| s as f32).find(|&t| state(t).phase == plumb_line::climber::Phase::Gone).unwrap();
    let st = p.status(i, &run, docked, &world(&l), &|_| false);
    assert!(st.open && st.fires_in.unwrap() > 0.0, "aboard while docked; it leaves at the lock");
    assert!((st.at.z - d.climber.dock_z).abs() < 1e-3);
    assert!(!p.status(i, &run, gone, &world(&l), &|_| false).open, "no car, no ride");
    // X2 opens with the lamp power on
    let (j, _) = p.extract("X2").unwrap();
    let lamp = p.switch(maps::SKYFOOT_LAMP).unwrap().clone();
    let mut l = log();
    assert!(!p.status(j, &run, 50.0, &world(&l), &|_| false).open);
    l.press(&lamp, 50.0, 1, false, true).unwrap();
    assert!(p.status(j, &run, 51.0, &world(&l), &|_| false).open);
    assert_eq!(p.extracts[j].capacity, 2, "raid.ron");
    // the climber's own log from the raid's
    let slack = p.switch(maps::SKYFOOT_SLACK).unwrap().clone();
    l.events.push(SwitchPress { at_s: 60.0, switch: slack.id.clone(), by: 1, on: true });
    l.press(&lamp, 50.0 + lamp.cooldown_s + 1.0, 1, false, true).unwrap();
    let c = maps::skyfoot_log(&l);
    use plumb_line::climber::SwitchKind as C;
    let kinds: Vec<C> = c.events.iter().map(|e| e.kind).collect();
    assert_eq!(kinds, vec![C::LampOn, C::SlackPulled, C::LampOff]);
}

#[test]
fn rimewell_breaker_powers_x4_after_its_warm_up() {
    let p = plan(rimewell::MAP_ID);
    let breaker = p.switch(maps::RIMEWELL_BREAKER).unwrap().clone();
    let (i, _) = p.extracts.iter().enumerate().find(|(_, x)| x.kind == ExtractKind::PowerGated).unwrap();
    let run = RaidRun::new(&p);
    let mut l = log();
    if breaker.start_on {
        l.press(&breaker, 1.0, 1, false, true).unwrap();
    }
    let t0 = 1.0 + breaker.cooldown_s + 1.0;
    assert!(!p.status(i, &run, t0, &world(&l), &|_| false).open, "no power");
    l.press(&breaker, t0, 1, false, true).unwrap();
    assert!(!p.status(i, &run, t0 + 1.0, &world(&l), &|_| false).open, "spinning up");
    let open = (0..600).map(|s| t0 + s as f32).find(|&t| p.status(i, &run, t, &world(&l), &|_| false).open);
    assert!(open.is_some(), "X4 opens once FULL power warms it up");
    let st = maps::rimewell_power(&l, open.unwrap());
    assert_eq!(st.x4, rimewell::power::X4::Open);
    assert!(
        p.extracts
            .iter()
            .any(|x| matches!(&x.kind, ExtractKind::Item { item, each: true, .. } if item == "relay_fuse"))
    );
}

// ---------------------------------------------------------------------------------------------- riders

#[test]
fn containers_ride_the_bow_and_the_climber() {
    crate::register();
    assert_eq!(riders::mover_of(hullfall::MAP_ID, "hf_bow_crew_locker"), Some(hullfall::raid_plan::BOW));
    assert_eq!(riders::mover_of(hullfall::MAP_ID, "hf_tail_cells_1"), None);
    assert_eq!(riders::mover_of(plumb_line::MAP_ID, plumb_line::raid_plan::POD_IDS[0]), Some(plumb_line::raid_plan::CAR));
    assert_eq!(riders::mover_of(rimewell::MAP_ID, plumb_line::raid_plan::POD_IDS[0]), None);

    let l = log();
    let start = hullfall::bow::pad_at(hullfall::bow::stage_pose(0));
    assert!(riders::carried(hullfall::raid_plan::BOW, start, 0.0, &l).distance(start) < 1e-3, "at rest at the start");
    let s = &hullfall::data::HullfallData::get().settle;
    let after = s.times_s.last().unwrap() + s.move_s + 1.0;
    let stage = s.times_s.len() as u32;
    let want = hullfall::bow::carried_from_start(start, stage);
    assert!(riders::carried(hullfall::raid_plan::BOW, start, after, &l).distance(want) < 1e-2, "after the last settle");

    let pods = riders::extra_spots(plumb_line::MAP_ID);
    assert_eq!(pods.len(), 2);
    assert!(riders::extra_spots(hullfall::MAP_ID).is_empty());
    assert!(pods.iter().all(|s| s.choices.contains_key(plumb_line::raid_plan::POD_CONTAINER)));
    let d = plumb_line::data::PlumbData::embedded();
    let start = Vec3::new(pods[0].position[0] as f32, pods[0].position[1] as f32, pods[0].position[2] as f32);
    let state = |t: f32| plumb_line::climber::State::at(d, t as f64, &plumb_line::climber::SwitchLog::default());
    let span = (d.timetable.period_s * 2.0) as u32;
    let docked = (0..span).map(|s| s as f32).find(|&t| state(t).phase == plumb_line::climber::Phase::Docked).unwrap();
    assert!(riders::carried(plumb_line::raid_plan::CAR, start, docked, &l).distance(start) < 1e-3);
    assert!(!riders::openable(plumb_line::raid_plan::CAR, docked, &l), "shut while docked");
    let climbing = (0..span)
        .map(|s| s as f32)
        .find(|&t| state(t).pods_open(d) && state(t).deck_z > d.climber.dock_z + 5.0)
        .expect("the pods open on the climb");
    assert!(riders::openable(plumb_line::raid_plan::CAR, climbing, &l));
    let up = riders::carried(plumb_line::raid_plan::CAR, start, climbing, &l);
    assert!((up.z - state(climbing).deck_z).abs() < 1e-3 && up.truncate() == start.truncate());
}
