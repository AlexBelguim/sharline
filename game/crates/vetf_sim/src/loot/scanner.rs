//! The LOOT SCANNER's rules (DIRECTION_LOG 89; `game/assets/data/loot_scanner.ron`; design/systems/LOOT_SPAWNS.md).
//! Engine-free: the host asks these which parts a scan reaches and when a player may scan again.

use glam::Vec3;
use serde::{Deserialize, Serialize};

/// `loot_scanner.ron`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ScannerFile {
    /// How far a scan reaches from the scanner's eye (m).
    pub range_m: f32,
    /// How long what it found glows (s).
    pub glow_s: f32,
    /// From one scan to the next (s).
    pub cooldown_s: f32,
    /// How far a scan is heard (m).
    pub heard_m: f32,
    /// What can be opened this near a player's eye (m) is told without a scan.
    pub near_m: f32,
    pub look: ScannerLook,
}

/// How a scan looks (visual only; colours are linear light).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ScannerLook {
    pub ring_mps: f32,
    pub ring_width_m: f32,
    pub ring_tail_m: f32,
    pub ring: (f32, f32, f32),
    pub ring_strength: f32,
    pub openable: (f32, f32, f32),
    pub loose: (f32, f32, f32),
    pub fill: f32,
    pub rim: f32,
    pub rim_px: f32,
    pub rim_glow: f32,
    pub hidden: f32,
    pub dim: f32,
    pub fade_in_s: f32,
    pub fade_out_s: f32,
}

/// The host's clock is this much kinder than `cooldown_s` (s): a press the player's own clock allowed is never lost to
/// the network's jitter.
pub const COOLDOWN_GRACE_S: f32 = 0.25;

impl ScannerFile {
    pub fn validate(&self, reach_m: f32) -> Result<(), String> {
        let l = &self.look;
        let l_above = [l.ring_mps, l.ring_width_m, l.ring_tail_m, l.rim_px, l.rim_glow];
        let above = [&[self.range_m, self.glow_s, self.cooldown_s][..], &l_above].concat();
        if above.iter().any(|v| !v.is_finite() || *v <= 0.0) {
            return Err("loot_scanner: ranges, times and the ring's numbers must be above 0".into());
        }
        if self.near_m < reach_m || self.near_m > self.range_m {
            return Err(format!("loot_scanner: near_m must lie between F's reach ({reach_m}) and range_m"));
        }
        if self.cooldown_s <= COOLDOWN_GRACE_S || !(0.0..=1000.0).contains(&self.heard_m) {
            return Err("loot_scanner: cooldown_s or heard_m is out of range".into());
        }
        if [l.ring_strength, l.fill, l.rim, l.hidden, l.dim].iter().any(|v| !(0.0..=1.0).contains(v)) {
            return Err("loot_scanner: the look's strengths are shares, 0 to 1".into());
        }
        if l.fade_in_s < 0.0 || l.fade_out_s < 0.0 || l.fade_in_s + l.fade_out_s > self.glow_s {
            return Err("loot_scanner: the glow's fades must fit in glow_s".into());
        }
        Ok(())
    }

    /// How far the ring is `t` seconds after the press (m), never past the range.
    pub fn ring_at(&self, t: f32) -> f32 {
        (t.max(0.0) * self.look.ring_mps).min(self.range_m)
    }

    /// How strongly something `dist` m from the scanner glows `t` seconds after the press (0..1): from when the ring
    /// gets to it, for `glow_s`.
    pub fn glow_at(&self, dist: f32, t: f32) -> f32 {
        let since = t - dist / self.look.ring_mps;
        if since < 0.0 || since > self.glow_s || dist > self.range_m {
            return 0.0;
        }
        let up = if self.look.fade_in_s > 0.0 { (since / self.look.fade_in_s).min(1.0) } else { 1.0 };
        let left = self.glow_s - since;
        let down = if self.look.fade_out_s > 0.0 { (left / self.look.fade_out_s).min(1.0) } else { 1.0 };
        up * down
    }

    /// When the last glow of a scan is out (s after the press).
    pub fn ends_s(&self) -> f32 {
        self.range_m / self.look.ring_mps + self.glow_s
    }
}

/// A player's rest between scans.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Rest(pub f32);

impl Rest {
    pub fn step(&mut self, dt: f32) {
        self.0 = (self.0 - dt).max(0.0);
    }

    /// A press: whether a scan may start now (and then the rest starts). `grace` is what may be left of the last one.
    pub fn press(&mut self, cooldown_s: f32, grace: f32) -> bool {
        let ready = self.0 <= grace;
        if ready {
            self.0 = cooldown_s;
        }
        ready
    }
}

/// Which of a container's parts (bit k: part k) are within `range` of `from`: `parts` gives each part's middle and
/// whether to count it.
pub fn reached(parts: impl IntoIterator<Item = (Vec3, bool)>, from: Vec3, range: f32) -> u32 {
    parts
        .into_iter()
        .take(32)
        .enumerate()
        .filter(|(_, (at, counts))| *counts && at.distance_squared(from) <= range * range)
        .fold(0, |mask, (k, _)| mask | 1 << k)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn file() -> ScannerFile {
        crate::GameData::embedded().scanner
    }

    #[test]
    fn only_what_counts_and_is_in_range_is_reached() {
        let at = |x: f32| Vec3::new(x, 0.0, 0.0);
        let parts = [(at(1.0), true), (at(2.0), false), (at(15.0), true), (at(15.1), true)];
        assert_eq!(reached(parts, Vec3::ZERO, 15.0), 0b0101);
        assert_eq!(reached(parts, at(100.0), 15.0), 0);
        // a mask has 32 bits; more parts than that are left out, never wrapped round
        assert_eq!(reached((0..40).map(|_| (at(0.0), true)), Vec3::ZERO, 1.0), u32::MAX);
    }

    #[test]
    fn a_scan_needs_its_rest() {
        let f = file();
        let mut r = Rest::default();
        assert!(r.press(f.cooldown_s, 0.0), "the first is free");
        assert!(!r.press(f.cooldown_s, 0.0));
        r.step(f.cooldown_s - 0.1);
        assert!(!r.press(f.cooldown_s, 0.0));
        assert!(r.press(f.cooldown_s, COOLDOWN_GRACE_S), "the host forgives the jitter");
        // ... and pressing while resting never makes the rest longer
        r.step(5.0);
        let left = r.0;
        assert!(!r.press(f.cooldown_s, 0.0) && r.0 == left);
    }

    #[test]
    fn the_glow_starts_with_the_ring_and_ends() {
        let f = file();
        let d = 8.0;
        let there = d / f.look.ring_mps;
        assert_eq!(f.glow_at(d, there - 0.01), 0.0, "not before the ring gets there");
        assert!((f.ring_at(there) - d).abs() < 1e-4);
        assert_eq!(f.glow_at(d, there + f.glow_s * 0.5), 1.0);
        assert!(f.glow_at(d, there + f.glow_s - 0.1) < 0.2, "it dies away");
        assert_eq!(f.glow_at(d, there + f.glow_s + 0.01), 0.0);
        assert_eq!(f.glow_at(f.range_m + 0.1, 3.0), 0.0, "nothing past the range");
        assert_eq!(f.glow_at(f.range_m, f.ends_s() + 0.01), 0.0);
        assert_eq!(f.ring_at(1e3), f.range_m);
    }

    #[test]
    fn a_bad_file_is_refused() {
        let d = crate::GameData::embedded();
        let reach = d.interact.reach_m;
        assert!(file().validate(reach).is_ok());
        assert!(ScannerFile { near_m: reach - 0.1, ..file() }.validate(reach).is_err());
        assert!(ScannerFile { range_m: 0.0, ..file() }.validate(reach).is_err());
        assert!(ScannerFile { glow_s: 1.0, ..file() }.validate(reach).is_err(), "the fades do not fit");
    }
}
