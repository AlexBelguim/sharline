//! The port's power (`game/assets/data/new_maps/harbour_front_power.ron`): three districts, each with a switch a mission
//! can throw. A district is a mover with one script, [`OFF`] (`vetf_sim::movers`): the run's start is the moment of the
//! cut, so the host and every client know from one small record which lamps are out and where the machines stopped.
//!
//! The yard's crane is on the town's supply; the trucks, the gantries and the quay cranes share the quay's, because
//! they run on one clock and are only ever right about each other on it. After the cut a clock runs down over
//! [`PowerData::roll_s`] and stands.

use crate::movement::collision::Brush;
use crate::port;
use glam::Vec3;
use serde::Deserialize;
use std::sync::OnceLock;
use vetf_sim::maps::harbour_yard::crane;
use vetf_sim::movers::MoverRuns;
use vetf_sim::raid_clock::RaidTime;

const RON: &str = include_str!("../../../../../assets/data/new_maps/harbour_front_power.ron");

/// The script that cuts a district's power.
pub const OFF: &str = "off";

/// The districts, by their place in [`PowerData::districts`].
pub const TOWN: usize = 0;
pub const QUAY: usize = 1;
pub const SHIP: usize = 2;

type P3 = (f32, f32, f32);

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PowerData {
    pub roll_s: f32,
    pub dark_mps: f32,
    pub flicker: Vec<(f32, f32)>,
    pub districts: [District; 3],
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct District {
    /// The mover a mission names it by.
    pub mover: String,
    /// Where its switch is: the dark runs out from there.
    pub switch: P3,
    /// Boxes (lowest and highest corner); the first district's is everything else.
    pub areas: Vec<(P3, P3)>,
}

/// The file, read once.
pub fn data() -> &'static PowerData {
    static D: OnceLock<PowerData> = OnceLock::new();
    D.get_or_init(|| ron::from_str(RON).expect("game/assets/data/new_maps/harbour_front_power.ron is valid"))
}

/// The district a point (design frame) is in.
pub fn district_at(p: Vec3) -> usize {
    let within = |&(a, b): &(P3, P3)| p.cmpge(Vec3::from(a)).all() && p.cmplt(Vec3::from(b)).all();
    data().districts.iter().position(|d| d.areas.iter().any(within)).unwrap_or(TOWN)
}

/// Whether the match is one with the switches in it (the mission lists the districts as movers that wait).
pub fn switchable(runs: &MoverRuns) -> bool {
    data().districts.iter().any(|d| runs.cycle_off(&d.mover) || runs.run(&d.mover).is_some())
}

/// Seconds since a district's power went at raid tick `tick` (plus `frac` of a tick); `None` while it is on.
pub fn out_for(runs: &MoverRuns, district: usize, tick: u32, frac: f32, hz: f32) -> Option<f32> {
    let run = runs.run(&data().districts[district].mover)?;
    (tick >= run.start_tick).then(|| ((tick - run.start_tick) as f32 + frac) / hz.max(1.0))
}

/// How far a machine's clock still runs in the `s` seconds after the cut: at full pace at first, then slower, half of
/// [`PowerData::roll_s`] in all.
pub fn rolled(s: f32) -> f32 {
    let d = data().roll_s.max(1e-3);
    let s = s.clamp(0.0, d);
    s - s * s / (2.0 * d)
}

/// How much of its light a lamp gives `s` seconds after the cut, `far` metres from the switch.
pub fn lamp_level(s: f32, far: f32) -> f32 {
    let d = data();
    let s = s - far / d.dark_mps.max(1.0);
    d.flicker.iter().take_while(|(at, _)| *at <= s).last().map_or(1.0, |(_, level)| *level)
}

/// A machine's clock (`secs`: the loop's seconds at a tick and a share of the next) on a district's supply.
fn clock(runs: &MoverRuns, district: usize, tick: u32, frac: f32, hz: f32, secs: impl Fn(u32, f32, f32) -> f32) -> f32 {
    match (out_for(runs, district, tick, frac, hz), runs.run(&data().districts[district].mover)) {
        (Some(s), Some(run)) => secs(run.start_tick, 0.0, hz) + rolled(s),
        _ => secs(tick, frac, hz),
    }
}

/// The yard crane's time into its loop (`crane::classic`).
pub fn yard_secs(runs: &MoverRuns, tick: u32, frac: f32, hz: f32) -> f32 {
    clock(runs, TOWN, tick, frac, hz, |t, f, hz| crane::classic().secs(t, f, hz))
}

/// The working port's master time ([`port::Port::pose`]).
pub fn port_secs(runs: &MoverRuns, tick: u32, frac: f32, hz: f32) -> f32 {
    clock(runs, QUAY, tick, frac, hz, |t, f, hz| port::port().secs(t, f, hz))
}

/// Every mover at `tick` with the mission's cuts, in [`crate::movers_at`]'s order.
pub fn movers_at(tick: u32, hz: f32, runs: &MoverRuns) -> (Vec<Brush>, Vec<Vec3>) {
    let prev = tick.saturating_sub(1);
    let (mut brushes, mut moved) = match out_for(runs, TOWN, tick, 0.0, hz) {
        Some(_) => crane::classic().brushes_between(yard_secs(runs, tick, 0.0, hz), yard_secs(runs, prev, 0.0, hz)),
        None => crane::classic_brushes_at(tick, hz),
    };
    let (b, m) = match out_for(runs, QUAY, tick, 0.0, hz) {
        Some(_) => port::brushes_between(port::port(), port_secs(runs, tick, 0.0, hz), port_secs(runs, prev, 0.0, hz)),
        None => port::brushes_at(tick, hz),
    };
    brushes.extend(b);
    moved.extend(m);
    (brushes, moved)
}

/// The map's movers with a mission's runs (`vetf_sim::maps::registry`).
pub fn scripted_at_runs(raid: &RaidTime, runs: &MoverRuns) -> Option<(Vec<Brush>, Vec<Vec3>)> {
    Some(movers_at(raid.tick, raid.hz, runs))
}

/// The scripts a mission can start here: each district's [`OFF`], as long as its machines take to stop.
pub fn scripts(mover: &str) -> Vec<(&'static str, f32)> {
    data().districts.iter().filter(|d| d.mover == mover).map(|_| (OFF, data().roll_s)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    const HZ: f32 = 120.0;

    fn cut(district: usize, tick: u32) -> MoverRuns {
        let mut runs =
            MoverRuns { cycles_off: data().districts.iter().map(|d| d.mover.clone()).collect(), ..Default::default() };
        runs.start(&data().districts[district].mover, OFF, tick);
        runs
    }

    fn middle(b: &Brush) -> Vec3 {
        (b.min + b.max) / 2.0
    }

    #[test]
    fn with_the_power_on_nothing_changes() {
        let mut waiting = cut(TOWN, 0);
        waiting.runs.clear();
        assert!(switchable(&waiting) && !switchable(&MoverRuns::default()));
        for tick in [0, 1, 777, 25_200, 57_599, 57_600, 200_000] {
            let want = crate::movers_at(tick, HZ);
            assert_eq!(movers_at(tick, HZ, &waiting), want, "tick {tick}");
            assert_eq!(movers_at(tick, HZ, &cut(TOWN, tick + 1)), want, "a cut still to come, tick {tick}");
        }
    }

    /// Through a cut at any moment of the loop every machine slows down smoothly, never jumps, and then stands: what
    /// it reports as its motion is what it did.
    #[test]
    fn the_machines_roll_to_a_stop_and_stay() {
        for district in [TOWN, QUAY] {
            for start in (500..57_600).step_by(6_100) {
                let runs = cut(district, start);
                let end = start + (data().roll_s * HZ) as u32;
                let (mut before, _) = movers_at(start - 1, HZ, &runs);
                for tick in start..=end + 3 {
                    let (now, moved) = movers_at(tick, HZ, &runs);
                    let (free, _) = crate::movers_at(start, HZ);
                    assert_eq!(now.len(), free.len());
                    for (i, (a, b)) in now.iter().zip(&before).enumerate() {
                        let d = middle(a) - middle(b);
                        if d.length() < 1.0 {
                            assert!(d.length() < 0.12, "piece {i} jumps {d} at {tick}, cut at {start}");
                            assert!((d - moved[i]).length() < 1e-3, "piece {i} at {tick}: {d} but says {}", moved[i]);
                        } else {
                            assert_eq!(moved[i], Vec3::ZERO);
                        }
                    }
                    before = now;
                }
                let yard = crane::PIECES;
                let (now, moved) = movers_at(end + 9_000, HZ, &runs);
                let (then, _) = movers_at(end, HZ, &runs);
                let own = if district == TOWN { 0..yard } else { yard..now.len() };
                assert_eq!(now[own.clone()], then[own.clone()], "district {district} still moves");
                assert!(moved[own].iter().all(|m| *m == Vec3::ZERO));
                let (free, _) = crate::movers_at(end + 9_000, HZ);
                let other = if district == TOWN { yard..now.len() } else { 0..yard };
                assert_eq!(now[other.clone()], free[other], "the other district works on");
            }
        }
    }

    #[test]
    fn a_clock_runs_down_without_a_step() {
        let d = data().roll_s;
        assert_eq!(rolled(0.0), 0.0);
        assert!((rolled(0.01) - 0.01).abs() < 1e-3, "still at full pace");
        assert!((rolled(d) - d / 2.0).abs() < 1e-5);
        assert_eq!(rolled(d), rolled(d + 500.0));
        assert!(rolled(d) - rolled(d - 0.01) < 1e-4, "it ends softly");
    }

    #[test]
    fn the_dark_runs_out_from_the_switch_and_stays() {
        assert_eq!(lamp_level(-1.0, 0.0), 1.0);
        assert_eq!(lamp_level(0.5, 200.0), 1.0, "far lamps are still lit");
        let last = data().flicker.last().unwrap();
        assert_eq!(last.1, 0.0);
        assert!(data().flicker.windows(2).all(|w| w[0].0 < w[1].0));
        assert_eq!(lamp_level(last.0, 0.0), 0.0);
        assert_eq!(lamp_level(600.0, 300.0), 0.0);
    }

    #[test]
    fn each_place_is_on_its_own_supply() {
        for (i, d) in data().districts.iter().enumerate() {
            assert_eq!(district_at(Vec3::from(d.switch)), i, "{} throws its own switch", d.mover);
            assert_eq!(scripts(&d.mover), [(OFF, data().roll_s)]);
        }
        assert!(scripts("yard_crane").is_empty());
        for (p, want) in [
            ((53.0, 34.0, 8.0), TOWN),
            ((100.0, -6.0, 3.0), TOWN),
            ((41.0, -34.5, 1.7), TOWN),
            ((146.0, -33.4, 7.8), TOWN),
            ((126.0, 24.0, 10.0), QUAY),
            ((275.0, 48.5, -3.6), QUAY),
            ((166.0, 80.0, 30.0), QUAY),
            ((185.0, 70.0, 4.0), SHIP),
            ((130.0, 78.0, 19.3), SHIP),
        ] {
            assert_eq!(district_at(Vec3::from(p)), want, "{p:?}");
        }
    }
}
