//! The SCAN skill (DIRECTION_LOG 42): every frame's way to read an enemy's shield, now that no halo shows over players.
//!
//! Hold the crosshair on an enemy (within [`ScanSpec::cone_deg`] of the aim, with a real line of sight, at any range,
//! through any scope) for [`ScanSpec::dwell_s`] and the scan completes: for [`ScanSpec::show_s`] the scanner sees the
//! target's per-part shield (tier, cores and what is left) and weight class ([`ScanReadout`]). Then it cools down for
//! [`ScanSpec::cooldown_s`]. Off the target the dwell runs back down at [`ScanSpec::decay_per_s`] instead of starting
//! over (a wobble costs a little, not everything); another enemy is taken up once the first one's dwell has drained,
//! so flicking between two never adds up to a scan. The scanned player gets a SCANNED warning with the direction it
//! came from, unless the scan is silent ([`ScanSpec::warns`], or the scanner's frame's `scan_warns`).
//!
//! Passive by default: it runs whenever it is ready (SCAN: AUTO); a player can set it to run only while the Scan key
//! is held (SCAN: HOLD KEY). Either way the host runs it: this is the deterministic maths, the host's systems are in
//! `val_etf/src/frames/scan.rs`. The host decides that a scan completed and sends the readout to the scanner alone,
//! so no client learns another player's shield unless it scanned them. Numbers in `frames.ron` `scan`.

use crate::ZoneTable;
use crate::data::WeightClass;
use glam::Vec3;
use serde::{Deserialize, Serialize};

/// The SCAN skill's numbers (`frames.ron` `scan`).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct ScanSpec {
    /// The skill is on (DESIGN_DELTAS 98: off for now, `frames.ron` `scan.enabled: false`). Off, nothing scans: the
    /// host never runs a scan, clients never arm one, and the HUD, the SCANNED warning, the Scan key's row and the SCAN
    /// setting are hidden or greyed. The rest of the numbers stay, so it comes back with this one switch. Omitted: on.
    #[serde(default = "on")]
    pub enabled: bool,
    /// How far off the aim (deg) an enemy may be and still be scanned: the cone around the crosshair.
    pub cone_deg: f32,
    /// Seconds on the target that complete a scan.
    pub dwell_s: f32,
    /// Seconds of dwell lost per second off the target (the ring runs back down).
    pub decay_per_s: f32,
    /// Seconds after a scan before the next can start.
    pub cooldown_s: f32,
    /// Seconds the scanner sees the readout.
    pub show_s: f32,
    /// Seconds the scanned player's SCANNED warning shows.
    pub warn_s: f32,
    /// Whether a scan warns the player it scanned (a frame may say otherwise: `frames.ron` `scan_warns`).
    pub warns: bool,
    /// The heights on a body (shares of its height in its stance, feet up) the cone and the line of sight look for:
    /// any one in the cone and in sight is enough.
    pub body_points: [f32; 4],
}

fn on() -> bool {
    true
}

impl ScanSpec {
    pub fn validate(&self) -> Result<(), String> {
        let n = [self.cone_deg, self.dwell_s, self.decay_per_s, self.cooldown_s, self.show_s, self.warn_s];
        if n.iter().any(|x| !x.is_finite() || *x < 0.0) {
            return Err("scan: every number finite and 0 or more".into());
        }
        if !(self.cone_deg > 0.0 && self.cone_deg <= 30.0) || self.dwell_s <= 0.0 || self.show_s <= 0.0 {
            return Err("scan: cone_deg within (0, 30], dwell_s and show_s above 0".into());
        }
        if self.body_points.iter().any(|h| !(0.0..=1.0).contains(h)) {
            return Err("scan: body_points are shares of the body's height, 0-1".into());
        }
        Ok(())
    }
}

/// How far (deg) a body point at `p` is off the aim from `eye` along `dir` (unit), allowing for the body's `radius`
/// round it: 0 when the aim passes through it. Behind the eye: 180.
pub fn off_aim_deg(eye: Vec3, dir: Vec3, p: Vec3, radius: f32) -> f32 {
    let to = p - eye;
    let dist = to.length();
    if dist <= radius.max(1e-4) {
        return 0.0;
    }
    let angle = dir.angle_between(to / dist).to_degrees();
    let spread = (radius / dist).clamp(0.0, 1.0).asin().to_degrees();
    (angle - spread).max(0.0)
}

/// One enemy the scanner might be looking at: their id and the body points ([`ScanSpec::body_points`] up their body).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Candidate {
    pub id: u64,
    pub points: [Vec3; 4],
    /// The body's radius (m) round the points.
    pub radius: f32,
}

/// The enemy the scanner keeps in the cone now: of `candidates` (living enemies), the one closest to the crosshair
/// with a body point in the cone that `sight(eye, point)` sees (the level's walls, smoke). None: nobody.
pub fn pick_target(
    eye: Vec3,
    dir: Vec3,
    cone_deg: f32,
    candidates: &[Candidate],
    sight: impl Fn(Vec3, Vec3) -> bool,
) -> Option<u64> {
    let mut best: Option<(f32, u64)> = None;
    for c in candidates {
        let mut points: Vec<(f32, Vec3)> = c
            .points
            .iter()
            .map(|p| (off_aim_deg(eye, dir, *p, c.radius), *p))
            .filter(|(d, _)| *d <= cone_deg)
            .collect();
        points.sort_by(|a, b| a.0.total_cmp(&b.0));
        let Some((off, _)) = points.into_iter().find(|(_, p)| sight(eye, *p)) else { continue };
        if best.is_none_or(|(b, _)| off < b) {
            best = Some((off, c.id));
        }
    }
    best.map(|(_, id)| id)
}

/// A player's SCAN as the host runs it (never replicated: the scanner hears its progress, [`ScanState::progress`]).
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct ScanState {
    /// Seconds of dwell on `target` (0 up to `dwell_s`).
    pub dwell_s: f32,
    /// The enemy the dwell is on.
    pub target: Option<u64>,
    /// Seconds until the next scan can start (0: ready).
    pub cooldown_s: f32,
}

impl ScanState {
    /// Ready to scan (no cooldown left).
    pub fn ready(&self) -> bool {
        self.cooldown_s <= 0.0
    }

    /// The dwell as a share of a full scan (the ring round the crosshair), 0..1.
    pub fn frac(&self, spec: &ScanSpec) -> f32 {
        (self.dwell_s / spec.dwell_s.max(1e-6)).clamp(0.0, 1.0)
    }

    /// One host tick of `dt` s. `seen`: the enemy in the cone and in sight now ([`pick_target`]); `active`: the scan
    /// may run (alive, and SCAN: AUTO or the Scan key held). The target of a scan that completed this tick, if one did:
    /// the cooldown then starts.
    pub fn step(&mut self, spec: &ScanSpec, active: bool, seen: Option<u64>, dt: f32) -> Option<u64> {
        if !self.ready() {
            self.cooldown_s = (self.cooldown_s - dt).max(0.0);
            self.dwell_s = 0.0;
            self.target = None;
            return None;
        }
        let seen = seen.filter(|_| active);
        match (seen, self.target) {
            (Some(t), Some(on)) if t == on => self.dwell_s += dt,
            (Some(t), None) => {
                self.target = Some(t);
                self.dwell_s = dt;
            }
            // Off the target (or on another one): the dwell drains first; the next enemy is taken up after.
            _ => {
                self.dwell_s = (self.dwell_s - spec.decay_per_s * dt).max(0.0);
                if self.dwell_s <= 0.0 {
                    self.target = None;
                }
            }
        }
        // A tick's worth of float slack: 60 ticks of 1/60 s are a second.
        if self.target.is_some() && self.dwell_s >= spec.dwell_s - 1e-4 {
            self.dwell_s = 0.0;
            self.cooldown_s = spec.cooldown_s;
            return self.target.take();
        }
        None
    }

    /// The player died (or the match reset): the dwell goes; a cooldown keeps running.
    pub fn drop_dwell(&mut self) {
        self.dwell_s = 0.0;
        self.target = None;
    }

    /// What the scanner's HUD needs, in steps, so it is sent only when it moves on: the dwell in 1/[`DWELL_STEPS`]
    /// of a scan, the cooldown in whole seconds left (rounded up).
    pub fn progress(&self, spec: &ScanSpec) -> ScanProgress {
        ScanProgress {
            target: self.target,
            dwell: (self.frac(spec) * DWELL_STEPS as f32).round() as u8,
            cooldown_s: self.cooldown_s.ceil() as u8,
        }
    }
}

/// The steps the dwell is sent in (the ring has as many).
pub const DWELL_STEPS: u8 = 24;

/// A scanner's progress as its HUD hears it ([`ScanState::progress`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct ScanProgress {
    /// The enemy the dwell is on.
    pub target: Option<u64>,
    /// The dwell, 0..=[`DWELL_STEPS`].
    pub dwell: u8,
    /// Whole seconds of cooldown left (0: ready).
    pub cooldown_s: u8,
}

impl ScanProgress {
    /// The dwell as a share of a full scan, 0..1.
    pub fn frac(&self) -> f32 {
        (self.dwell as f32 / DWELL_STEPS as f32).clamp(0.0, 1.0)
    }
}

/// One body part of a scanned shield.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct ScanPart {
    /// Its tier, I-IV (0: no shield on it).
    pub tier: u8,
    /// Its halo cores (DIRECTION_LOG 41). 0 until the halo-core model is in: the readout shows the tier alone.
    pub cores: u8,
    /// Its shield left at the scan, in percent of full (0: broken, or none).
    pub left_pct: u8,
}

/// What a scan shows of its target: each part's shield, and the weight class.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct ScanReadout {
    pub parts: ZoneTable<ScanPart>,
    pub weight: WeightClass,
}

/// The readout of a target from its halo as the host has it ([`crate::player::Loadout::halo_readout`]: each body
/// part's HALO CORES, tier, shield now and at full, and the weight class). The one place a scan reads a shield.
pub fn readout(h: &crate::player::HaloReadout) -> ScanReadout {
    ScanReadout {
        parts: h.tiers.map(|z, t| {
            let cap = h.capacity[z];
            let left = if cap > 0.0 { (h.shield[z] / cap).clamp(0.0, 1.0) } else { 0.0 };
            ScanPart { tier: *t, cores: h.cores[z], left_pct: (left * 100.0).round() as u8 }
        }),
        weight: h.weight,
    }
}

#[cfg(test)]
#[path = "scan_tests.rs"]
mod tests;
