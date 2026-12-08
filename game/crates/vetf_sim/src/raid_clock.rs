//! The raid clock: when the raid (the match) started and its seed.
//!
//! A map's scripted movers and schedules (Harbour Yard's crane, HULLFALL's Bow, HOLLOW SUN's vent clock, LANTERN REEF's
//! flood loop) are pure functions of the time since the raid started, so the host and every client pose them alike
//! without sending anything. The simulation tick keeps running through the lobby, so "the raid's tick 0" is not the
//! level's tick 0: the host stamps a [`RaidClock`] when the match goes live (its `start_tick` and a fresh `seed`),
//! replicates it with the match (late joiners get it with the match entity), and everyone poses the map at
//! [`RaidClock::at`] the current tick.
//!
//! - [`RaidClock`]: what the host sets and replicates (two numbers). The default (start 0, seed 0) is the behaviour from
//!   before the clock existed: the raid starts at the level's tick 0.
//! - [`RaidTime`]: one moment of a raid as a map sees it: the raid-relative tick, the tick rate and the seed.
//!   `crate::maps::scripted_at` and every map's `scripted_at` take it; [`RaidTime::seconds`] is "seconds into the
//!   raid", what the maps' schedules count in.
//! - A map that should open part-way through its schedule (SKYFOOT's climber already docked) shifts the time it is
//!   given by a lead in its own data: [`RaidTime::ahead`].

use serde::{Deserialize, Serialize};

/// When the raid started (a simulation tick) and its seed. Set by the host when the match goes live and replicated with
/// the match state; see the module doc.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
pub struct RaidClock {
    /// The simulation tick the raid started on: its tick 0.
    pub start_tick: u32,
    /// The raid's seed: what a map may vary per raid (a flood's phase, a breach's site). 0 before any raid.
    pub seed: u64,
}

impl RaidClock {
    /// A raid that started on `start_tick` with `seed`.
    pub const fn started(start_tick: u32, seed: u64) -> Self {
        Self { start_tick, seed }
    }

    /// A raid starting on `start_tick`, its seed drawn from the tick and `entropy` (the host passes something that
    /// differs between raids it hosts, e.g. the wall clock; tests pass a constant).
    pub fn start(start_tick: u32, entropy: u64) -> Self {
        let seed = crate::rng::SplitMix::from_parts(&[start_tick as u64, entropy, 0x5241_4944]).next_u64();
        Self { start_tick, seed }
    }

    /// Ticks since the raid started (0 before it, as at its start).
    pub fn raid_tick(&self, tick: u32) -> u32 {
        tick.saturating_sub(self.start_tick)
    }

    /// The raid as a map sees it at simulation tick `tick` (`hz` ticks a second).
    pub fn at(&self, tick: u32, hz: f32) -> RaidTime {
        RaidTime { tick: self.raid_tick(tick), hz, seed: self.seed }
    }
}

/// One moment of a raid: `tick` ticks since it started, at `hz` ticks a second, with its seed. What every map's
/// `scripted_at` and environment hooks are given.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RaidTime {
    /// Ticks since the raid started.
    pub tick: u32,
    /// Ticks a second.
    pub hz: f32,
    /// The raid's seed ([`RaidClock::seed`]).
    pub seed: u64,
}

impl Default for RaidTime {
    /// The raid's start at 60 Hz, seed 0.
    fn default() -> Self {
        Self { tick: 0, hz: 60.0, seed: 0 }
    }
}

impl RaidTime {
    /// `tick` ticks into a raid with seed 0 (tests, tools, previews).
    pub const fn new(tick: u32, hz: f32) -> Self {
        Self { tick, hz, seed: 0 }
    }

    /// The same moment with another seed.
    pub const fn with_seed(self, seed: u64) -> Self {
        Self { seed, ..self }
    }

    /// Seconds into the raid.
    pub fn seconds(&self) -> f32 {
        self.tick as f32 / self.hz.max(1e-3)
    }

    /// The tick before (the raid's start stays at its start): what a mover's "moved since the tick before" compares.
    pub fn prev(&self) -> Self {
        Self { tick: self.tick.saturating_sub(1), ..*self }
    }

    /// The same raid `lead_s` seconds further on: a map whose schedule should open part-way through (SKYFOOT's car
    /// already docked) poses its movers at `raid.ahead(its_lead_s)`. Negative leads are clamped at the raid's start.
    pub fn ahead(&self, lead_s: f32) -> Self {
        let lead = (lead_s.max(0.0) * self.hz).round() as u32;
        Self { tick: self.tick.saturating_add(lead), ..*self }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_raid_counts_from_its_start() {
        let c = RaidClock::started(1000, 7);
        assert_eq!(c.raid_tick(999), 0, "before the start it is the start");
        assert_eq!(c.raid_tick(1000), 0);
        assert_eq!(c.raid_tick(1600), 600);
        let t = c.at(1600, 60.0);
        assert_eq!((t.tick, t.seed), (600, 7));
        assert!((t.seconds() - 10.0).abs() < 1e-6);
        assert_eq!(t.prev().tick, 599);
        assert_eq!(RaidTime::new(0, 60.0).prev().tick, 0);
        assert_eq!(t.ahead(2.0).tick, 720);
        assert_eq!(t.ahead(-5.0).tick, 600);
        // the default clock is the old behaviour: the level's tick is the raid's
        assert_eq!(RaidClock::default().at(1234, 60.0), RaidTime::new(1234, 60.0));
    }

    /// A raid that starts late (the lobby ran first) poses every map's movers as one that started on the level's tick
    /// 0 does at the same raid time: the schedules (HULLFALL's settles, HOLLOW SUN's vents, the lifts and trams) land at
    /// their RON's times after the raid's start, not after the level's.
    #[test]
    fn a_late_start_moves_every_schedule_with_it() {
        let hz = 60.0;
        let start = 7_777;
        let clock = RaidClock::started(start, 42);
        let mut ids: Vec<&str> = crate::maps::new_maps::IDS.to_vec();
        ids.push(crate::maps::harbour_yard::MAP_ID);
        for id in ids {
            for secs in [0.0, 1.0 / hz, 5.0, 61.5, 245.0, 400.0] {
                let k = (secs * hz) as u32;
                let late = crate::maps::scripted_at(id, &clock.at(start + k, hz));
                let fresh = crate::maps::scripted_at(id, &RaidTime::new(k, hz).with_seed(42));
                assert_eq!(late, fresh, "{id} at {secs} s into the raid");
            }
            // before the raid starts (the lobby) the movers wait at the raid's start
            assert_eq!(
                crate::maps::scripted_at(id, &clock.at(start / 2, hz)),
                crate::maps::scripted_at(id, &RaidTime::new(0, hz).with_seed(42)),
                "{id} in the lobby"
            );
        }
        // HULLFALL's first settle lands at the RON's time after the raid's start, not after the level's tick 0
        use crate::maps::new_maps::hullfall::{bow, data::HullfallData};
        let s = &HullfallData::get().settle;
        let done = s.times_s[0] + s.move_s + 1.0;
        let at = |t: RaidTime| bow::settle_at(bow::raid_time(t.tick, t.hz)).stage;
        assert_eq!(at(clock.at(start + (done * hz) as u32, hz)), 1, "settled once {done} s into the raid");
        assert_eq!(at(clock.at(start + ((s.times_s[0] - 1.0) * hz) as u32, hz)), 0, "not before its time");
        // a raid that starts as late as the first settle's end: its Bow is upright at its start, not settled
        let late = RaidClock::started((done * hz) as u32, 0);
        assert_eq!(at(late.at(late.start_tick, hz)), 0);
        assert_eq!(at(RaidTime::new(late.start_tick, hz)), 1, "the level's clock would have it settled");
        let fresh = crate::maps::scripted_at("hullfall", &late.at(late.start_tick, hz));
        let unshifted = crate::maps::scripted_at("hullfall", &RaidTime::new(late.start_tick, hz));
        assert_ne!(fresh, unshifted, "the start tick matters");
        // HOLLOW SUN's first vent: the gallery doors shut `first_at_s` into the raid
        use crate::maps::new_maps::hollow_sun::{data::HollowSunData, vent};
        let first = HollowSunData::get().vent.first_at_s;
        let doors = |t: RaidTime| vent::VentState::at(&vent::Schedule::default(), t.seconds()).gallery_doors();
        assert_eq!(doors(clock.at(start + ((first + 30.0) * hz) as u32, hz)), 1.0);
        assert_eq!(doors(clock.at(start + ((first - 100.0) * hz) as u32, hz)), 0.0);
    }

    #[test]
    fn every_raid_gets_its_own_seed() {
        let a = RaidClock::start(500, 1);
        assert_eq!(a, RaidClock::start(500, 1), "a pure function of its inputs");
        assert_ne!(a.seed, RaidClock::start(501, 1).seed);
        assert_ne!(a.seed, RaidClock::start(500, 2).seed);
        assert_eq!(a.start_tick, 500);
    }
}
