//! Extraction raids on the wire (`vetf_sim::raid`: the plan, the extract kinds, the switch log).
//!
//! - [`RaidState`], on the match entity while a raid runs on a map with a plan: the map, the **switch log** (every
//!   press the host took, so a client's schedules agree with the host's), and the extracts' counters (uses spent,
//!   key items fed, last use). With the replicated raid clock (`MatchClock`) and the plan every client builds from
//!   the same embedded data, a client knows when each extract is open and where a ride's volume is, without the host
//!   sending it every tick: the state changes only when something happens.
//! - [`RaidSeat`], on every player in the raid: out or not (and through which extract), their countdown in an extract,
//!   a full extract keeping them waiting, their hold on a switch (the hold bar), and the frame upgrade an extract they
//!   stand in needs.
//! - [`FrameUpgrades`], on every player: the stand-in for frame upgrades an extract may require.

use bevy::prelude::*;
use lightyear::prelude::*;
use serde::{Deserialize, Serialize};
use vetf_sim::raid::RaidRun;
use vetf_sim::raid::switches::SwitchLog;

/// The raid, on the match entity.
#[derive(Component, Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
pub struct RaidState {
    /// A raid runs (the match is live on a map with a plan, with world loot on).
    pub active: bool,
    /// The map's id (its plan: `vetf_sim::raid::plan_for`).
    pub map: String,
    /// Every switch press the host took.
    pub log: SwitchLog,
    /// Per extract (the plan's order): players out through it.
    pub used: Vec<u32>,
    /// Per extract: when its key item was brought (raid seconds).
    pub fed: Vec<Option<f32>>,
    /// Per extract: its last use (raid seconds).
    pub last_use: Vec<Option<f32>>,
}

impl RaidState {
    /// The counters as a raid run (what `RaidPlan::status` reads), without anyone standing.
    pub fn run(&self) -> RaidRun {
        RaidRun {
            used: self.used.clone(),
            fed: self.fed.clone(),
            last_use: self.last_use.clone(),
            ..Default::default()
        }
    }

    /// The host's copy of a run's counters.
    pub fn set_counters(&mut self, run: &RaidRun) {
        if self.used != run.used {
            self.used = run.used.clone();
        }
        if self.fed != run.fed {
            self.fed = run.fed.clone();
        }
        if self.last_use != run.last_use {
            self.last_use = run.last_use.clone();
        }
    }
}

/// One player's countdown in an extract.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq)]
pub struct SeatCountdown {
    /// The extract (the plan's index).
    pub extract: u16,
    /// Seconds stood in it.
    pub stood_s: f32,
}

/// One player in a raid.
#[derive(Component, Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
pub struct RaidSeat {
    /// Out of the raid through this extract (the plan's index): they watch.
    pub out: Option<u16>,
    /// Counting down in an extract.
    pub countdown: Option<SeatCountdown>,
    /// A full extract keeps them waiting.
    pub waiting: Option<u16>,
    /// Holding F at a switch: its id and how far (0..1).
    pub hold: Option<(String, f32)>,
    /// Standing in an extract their frame may not use: the upgrade it needs (DIRECTION_LOG 61).
    pub needs: Option<String>,
}

/// A player's frame upgrades (ids), on the player: an extract's `requires_upgrade` reads them (DIRECTION_LOG 61). Empty
/// by default.
///
/// TODO(design/systems/FRAME_UPGRADES.md): a stand-in until frame upgrades exist in the sim (where they come from, how
/// they are fitted, whether they live on the loadout or the frame state); then this follows them.
#[derive(Component, Serialize, Deserialize, Clone, Debug, PartialEq, Eq, Default)]
pub struct FrameUpgrades(pub Vec<String>);

/// Registers the raid's replicated components (called by the protocol plugin, in its order).
pub fn register(app: &mut App) {
    app.component::<RaidState>().replicate();
    app.component::<RaidSeat>().replicate();
    app.component::<FrameUpgrades>().replicate();
}

#[cfg(test)]
mod tests {
    use super::*;
    use vetf_sim::raid::switches::{SwitchDef, SwitchKind};

    fn roundtrip<T: Serialize + for<'de> Deserialize<'de> + PartialEq + std::fmt::Debug>(v: &T) -> Vec<u8> {
        let bytes = postcard::to_allocvec(v).unwrap();
        let back: T = postcard::from_bytes(&bytes).unwrap();
        assert_eq!(&back, v);
        bytes
    }

    /// The raid's state with a switch log, and the seats, survive the wire; a client's copy of the log answers the
    /// switch the same as the host's.
    #[test]
    fn the_raid_types_roundtrip_and_clients_agree() {
        let breaker =
            SwitchDef::new("rw_breaker", "BREAKER", "Throw", (226.4, 331.5, 12.2), 2.0, 2.0, SwitchKind::Toggle);
        let mut log = SwitchLog::default();
        log.press(&breaker, 31.5, 7, false, true).unwrap();
        log.press(&breaker, 120.0, 9, false, true).unwrap();
        let state = RaidState {
            active: true,
            map: "rimewell".into(),
            log,
            used: vec![0, 2, 0, 1, 0],
            fed: vec![None, None, Some(200.5), None, None],
            last_use: vec![None, Some(300.0), None, Some(410.25), None],
        };
        let bytes = roundtrip(&state);
        assert!(bytes.len() < 160, "small: {} bytes", bytes.len());
        let client: RaidState = postcard::from_bytes(&bytes).unwrap();
        for t in [0.0, 40.0, 130.0] {
            assert_eq!(client.log.is_on("rw_breaker", false, t), state.log.is_on("rw_breaker", false, t), "at {t}");
        }
        assert_eq!(client.run().used, state.used);
        roundtrip(&RaidState::default());
        roundtrip(&RaidSeat {
            out: None,
            countdown: Some(SeatCountdown { extract: 3, stood_s: 4.25 }),
            waiting: None,
            hold: Some(("I1".into(), 0.5)),
            needs: None,
        });
        roundtrip(&RaidSeat { needs: Some("deep_seal".into()), ..Default::default() });
        roundtrip(&RaidSeat { out: Some(1), ..Default::default() });
        roundtrip(&RaidSeat::default());
        roundtrip(&FrameUpgrades(vec!["deep_seal".into()]));
        roundtrip(&FrameUpgrades::default());
    }

    /// The host copies a run's counters only when they changed (so the state is not re-sent every tick).
    #[test]
    fn counters_follow_the_run() {
        let mut s = RaidState::default();
        let run = RaidRun {
            used: vec![1, 0],
            fed: vec![None, Some(3.0)],
            last_use: vec![Some(2.0), None],
            ..Default::default()
        };
        s.set_counters(&run);
        assert_eq!(
            (s.used.clone(), s.fed.clone(), s.last_use.clone()),
            (run.used.clone(), run.fed.clone(), run.last_use)
        );
    }
}
