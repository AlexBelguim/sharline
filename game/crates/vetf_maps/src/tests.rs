//! Tests across every map: the raid clock moves every map's schedules (moved from `vetf_sim`'s `raid_clock`).

use vetf_sim::raid_clock::{RaidClock, RaidTime};

/// A raid that starts late (the lobby ran first) poses every map's movers as one that started on the level's tick
/// 0 does at the same raid time: the schedules (HULLFALL's settles, HOLLOW SUN's vents, the lifts and trams) land at
/// their RON's times after the raid's start, not after the level's.
#[test]
fn a_late_start_moves_every_schedule_with_it() {
    crate::register();
    let hz = 60.0;
    let start = 7_777;
    let clock = RaidClock::started(start, 42);
    let mut ids: Vec<&str> = crate::IDS.to_vec();
    ids.push(vetf_sim::maps::harbour_yard::MAP_ID);
    for id in ids {
        for secs in [0.0, 1.0 / hz, 5.0, 61.5, 245.0, 400.0] {
            let k = (secs * hz) as u32;
            let late = vetf_sim::maps::scripted_at(id, &clock.at(start + k, hz));
            let fresh = vetf_sim::maps::scripted_at(id, &RaidTime::new(k, hz).with_seed(42));
            assert_eq!(late, fresh, "{id} at {secs} s into the raid");
        }
        // before the raid starts (the lobby) the movers wait at the raid's start
        assert_eq!(
            vetf_sim::maps::scripted_at(id, &clock.at(start / 2, hz)),
            vetf_sim::maps::scripted_at(id, &RaidTime::new(0, hz).with_seed(42)),
            "{id} in the lobby"
        );
    }
    // HULLFALL's first settle lands at the RON's time after the raid's start, not after the level's tick 0
    use crate::hullfall::{bow, data::HullfallData};
    let s = &HullfallData::get().settle;
    let done = s.times_s[0] + s.move_s + 1.0;
    let at = |t: RaidTime| bow::settle_at(bow::raid_time(t.tick, t.hz)).stage;
    assert_eq!(at(clock.at(start + (done * hz) as u32, hz)), 1, "settled once {done} s into the raid");
    assert_eq!(at(clock.at(start + ((s.times_s[0] - 1.0) * hz) as u32, hz)), 0, "not before its time");
    // a raid that starts as late as the first settle's end: its Bow is upright at its start, not settled
    let late = RaidClock::started((done * hz) as u32, 0);
    assert_eq!(at(late.at(late.start_tick, hz)), 0);
    assert_eq!(at(RaidTime::new(late.start_tick, hz)), 1, "the level's clock would have it settled");
    let fresh = vetf_sim::maps::scripted_at("hullfall", &late.at(late.start_tick, hz));
    let unshifted = vetf_sim::maps::scripted_at("hullfall", &RaidTime::new(late.start_tick, hz));
    assert_ne!(fresh, unshifted, "the start tick matters");
    // HOLLOW SUN's first vent: the gallery doors shut `first_at_s` into the raid
    use crate::hollow_sun::{data::HollowSunData, vent};
    let first = HollowSunData::get().vent.first_at_s;
    let doors = |t: RaidTime| vent::VentState::at(&vent::Schedule::default(), t.seconds()).gallery_doors();
    assert_eq!(doors(clock.at(start + ((first + 30.0) * hz) as u32, hz)), 1.0);
    assert_eq!(doors(clock.at(start + ((first - 100.0) * hz) as u32, hz)), 0.0);
}


/// Every new map has a card in PLAY for team deathmatch and free-for-all (the 2026-12-10 ask: walk around them), so
/// each must seat both teams: at least one spawn either team may use.
#[test]
fn every_map_seats_both_teams() {
    use vetf_sim::level::Team;
    for id in super::IDS {
        let level = super::by_name(id).unwrap_or_else(|| panic!("{id} builds"));
        for team in [Team::A, Team::B] {
            let n = level.spawns_for(Some(team)).count();
            assert!(n > 0, "{id}: no spawn for {team:?}");
        }
    }
}
