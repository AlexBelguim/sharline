//! Triggered movers (`design/systems/CAMPAIGN.md` 6.2): machinery a mission starts, pauses and resumes.
//!
//! A map's **cycle** movers (Harbour Yard's crane loop) are pure functions of the raid tick and need nothing sent. A
//! **triggered** mover plays one script from the moment it was started: its pose is a function of the ticks since its
//! start, less the ticks it spent paused. The host sends one small record per mover when it starts, pauses, resumes or
//! switches script ([`MoverRun`]); host and every client pose it from that record and the tick, so collision agrees
//! and rollback re-poses it like a cycle.
//!
//! [`MoverRuns`] is what a map's `scripted_at` is given besides the raid moment: the mission's runs, and the movers
//! whose own cycle the mission switched off (they rest until called). Outside the campaign it is empty and every map
//! behaves as before.
//!
//! Ticks here are **raid ticks** ([`crate::raid_clock::RaidTime::tick`]): the same count the map's cycles use.

use serde::{Deserialize, Serialize};

/// One triggered mover's run: which mover, which of its scripts, when it started, and its pauses.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MoverRun {
    /// The mover's id on its map (`"yard_crane"`).
    pub mover: String,
    /// The script it plays (`"middle_shift"`).
    pub script: String,
    /// The raid tick it started on.
    pub start_tick: u32,
    /// Ticks spent paused before the current pause (if any).
    pub paused_ticks: u32,
    /// Paused since this raid tick (`None`: running).
    pub paused_at: Option<u32>,
}

impl MoverRun {
    /// A run of `script` starting on raid tick `start_tick`.
    pub fn start(mover: &str, script: &str, start_tick: u32) -> Self {
        Self { mover: mover.into(), script: script.into(), start_tick, paused_ticks: 0, paused_at: None }
    }

    /// Ticks it has played by raid tick `tick` (paused time left out; 0 before its start). The record answers for ticks
    /// from its last pause or resume on: it keeps no history, and needs none (every machine poses the present tick).
    pub fn played_ticks(&self, tick: u32) -> u32 {
        let now = self.paused_at.map_or(tick, |p| p.min(tick));
        now.saturating_sub(self.start_tick).saturating_sub(self.paused_ticks)
    }

    /// Seconds it has played by raid tick `tick` at `hz` ticks a second (plus `frac` of a tick while running, for
    /// drawing between ticks).
    pub fn played_s(&self, tick: u32, frac: f32, hz: f32) -> f32 {
        let frac = if self.paused_at.is_some() { 0.0 } else { frac };
        (self.played_ticks(tick) as f32 + frac) / hz.max(1.0)
    }

    pub fn paused(&self) -> bool {
        self.paused_at.is_some()
    }

    /// Pause on raid tick `tick` (already paused: nothing).
    pub fn pause(&mut self, tick: u32) {
        if self.paused_at.is_none() {
            self.paused_at = Some(tick.max(self.start_tick));
        }
    }

    /// Resume on raid tick `tick` (running: nothing).
    pub fn resume(&mut self, tick: u32) {
        if let Some(p) = self.paused_at.take() {
            self.paused_ticks = self.paused_ticks.saturating_add(tick.max(p) - p);
        }
    }
}

/// The mission's movers: the runs, and the movers whose cycle is off (they rest until a run starts).
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct MoverRuns {
    pub runs: Vec<MoverRun>,
    /// Movers whose own cycle is switched off for the mission: without a run they stand at rest.
    pub cycles_off: Vec<String>,
}

impl MoverRuns {
    /// No runs and every cycle on: the map as it is outside the campaign.
    pub fn is_empty(&self) -> bool {
        self.runs.is_empty() && self.cycles_off.is_empty()
    }

    /// Whether `mover`'s own cycle is off (it waits until called).
    pub fn cycle_off(&self, mover: &str) -> bool {
        self.cycles_off.iter().any(|m| m == mover)
    }

    /// The run of `mover`, if one was started.
    pub fn run(&self, mover: &str) -> Option<&MoverRun> {
        self.runs.iter().find(|r| r.mover == mover)
    }

    pub fn run_mut(&mut self, mover: &str) -> Option<&mut MoverRun> {
        self.runs.iter_mut().find(|r| r.mover == mover)
    }

    /// Start (or restart with another script) `mover`'s run on raid tick `tick`.
    pub fn start(&mut self, mover: &str, script: &str, tick: u32) {
        let run = MoverRun::start(mover, script, tick);
        match self.run_mut(mover) {
            Some(r) => *r = run,
            None => self.runs.push(run),
        }
    }

    pub fn pause(&mut self, mover: &str, tick: u32) {
        if let Some(r) = self.run_mut(mover) {
            r.pause(tick);
        }
    }

    pub fn resume(&mut self, mover: &str, tick: u32) {
        if let Some(r) = self.run_mut(mover) {
            r.resume(tick);
        }
    }
}

/// A map's triggered scripts, as the mission machine needs them: each script's length (s). The poses themselves are
/// the map's ([`crate::maps::scripted_at_runs`]).
pub fn script_secs(map: &str, mover: &str, script: &str) -> Option<f32> {
    if map == crate::maps::harbour_yard::MAP_ID && mover == crate::maps::harbour_yard::crane::MOVER_ID {
        return crate::maps::harbour_yard::crane::stop_script(script).map(|s| s.period);
    }
    None
}

/// A map's movers that a mission can call, with their scripts (the data check).
pub fn scripts_of(map: &str, mover: &str) -> Vec<&'static str> {
    if map == crate::maps::harbour_yard::MAP_ID && mover == crate::maps::harbour_yard::crane::MOVER_ID {
        return crate::maps::harbour_yard::crane::STOP_SCRIPTS.to_vec();
    }
    Vec::new()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_run_counts_from_its_start_less_its_pauses() {
        let mut r = MoverRun::start("m", "s", 100);
        assert_eq!(r.played_ticks(50), 0, "before its start it is at its start");
        assert_eq!(r.played_ticks(160), 60);
        r.pause(160);
        assert_eq!(r.played_ticks(400), 60, "paused: it stays");
        assert_eq!(r.played_s(400, 0.7, 60.0), 1.0, "no drawing ahead while paused");
        r.resume(400);
        assert_eq!(r.played_ticks(400), 60);
        assert_eq!(r.played_ticks(430), 90);
        r.pause(430);
        r.pause(500);
        r.resume(520);
        assert_eq!(r.played_ticks(520), 90, "a second pause adds its own length");
        assert_eq!(r.paused_ticks, 240 + 90);
    }

    #[test]
    fn runs_start_restart_and_pause_by_mover() {
        let mut m = MoverRuns { cycles_off: vec!["crane".into()], ..Default::default() };
        assert!(m.cycle_off("crane") && !m.cycle_off("tram") && !m.is_empty());
        m.start("crane", "a", 10);
        m.pause("crane", 20);
        assert!(m.run("crane").unwrap().paused());
        m.start("crane", "b", 30);
        assert_eq!(m.runs.len(), 1);
        assert_eq!(m.run("crane").unwrap(), &MoverRun::start("crane", "b", 30));
        m.pause("nothing", 1);
        assert!(MoverRuns::default().is_empty());
    }
}
