//! The placement tools' random numbers and their angle maths (MAP_KIT.md 4.2). Everything here is written out so
//! an expansion is the same bytes on every machine: integer hashing, and floats with nothing beyond `+ - * /`,
//! `sqrt` and `floor` (all exact by IEEE 754). No `rand`, no hash-map order, no platform `sin` or `atan2`.
//!
//! A draw is `hash(map seed, rule id, rule seed, candidate, n)`: a candidate is two integers (a scatter's cell, a
//! path's station and side), `n` says which of the candidate's numbers it is. Nothing is drawn "next": a draw never
//! depends on how many came before it, which is what keeps a rule stable when its area or its numbers change.

use super::fnv;

/// SplitMix64's finisher: every bit of `z` reaches every bit of the result.
pub fn mix(mut z: u64) -> u64 {
    z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    z ^ (z >> 31)
}

/// One rule's numbers in one map.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Stream {
    key: u64,
}

impl Stream {
    pub fn new(map_seed: u32, rule_id: &str, rule_seed: u32) -> Self {
        let id = fnv(rule_id.as_bytes(), map_seed as u64);
        Stream { key: mix(id ^ mix((rule_seed as u64).wrapping_add(0x9e37_79b9_7f4a_7c15))) }
    }

    /// The same rule's numbers for another purpose (a noise field, the cover pass).
    pub fn fork(&self, what: u64) -> Self {
        Stream { key: mix(self.key ^ mix(what.wrapping_mul(0xd6e8_feb8_6659_fd93))) }
    }

    pub fn bits(&self, a: i64, b: i64, n: u32) -> u64 {
        let c =
            mix((a as u64).wrapping_mul(0x9e37_79b9_7f4a_7c15) ^ mix((b as u64).wrapping_add(0x6a09_e667_f3bc_c909)));
        mix(self.key ^ c ^ mix((n as u64).wrapping_mul(0xc2b2_ae3d_27d4_eb4f)))
    }

    /// In `0..1` (never 1).
    pub fn unit(&self, a: i64, b: i64, n: u32) -> f64 {
        (self.bits(a, b, n) >> 11) as f64 / (1u64 << 53) as f64
    }

    /// In `lo..hi`.
    pub fn range(&self, a: i64, b: i64, n: u32, lo: f64, hi: f64) -> f64 {
        lo + (hi - lo) * self.unit(a, b, n)
    }

    /// In `-1..1`.
    pub fn signed(&self, a: i64, b: i64, n: u32) -> f64 {
        self.unit(a, b, n) * 2.0 - 1.0
    }

    /// A whole number in `lo..=hi`.
    pub fn int(&self, a: i64, b: i64, n: u32, lo: u32, hi: u32) -> u32 {
        if hi <= lo {
            return lo;
        }
        let span = (hi - lo) as u64 + 1;
        lo + (((self.bits(a, b, n) >> 32) * span) >> 32) as u32
    }

    /// An index into `weights` in proportion to them (0 when they add up to nothing).
    pub fn pick(&self, a: i64, b: i64, n: u32, weights: &[f64]) -> usize {
        let total: f64 = weights.iter().map(|w| w.max(0.0)).sum();
        if !(total > 0.0) {
            return 0;
        }
        let mut at = self.unit(a, b, n) * total;
        for (i, w) in weights.iter().enumerate() {
            let w = w.max(0.0);
            if at < w {
                return i;
            }
            at -= w;
        }
        weights.len() - 1
    }

    /// A slow noise in `0..1` at `(x, y)` whose features are about `scale_m` across (a scatter's clumps and
    /// clearings): hashed corners of a grid, blended smoothly.
    pub fn noise(&self, x: f64, y: f64, scale_m: f64) -> f64 {
        let (u, v) = (x / scale_m, y / scale_m);
        let (iu, iv) = (u.floor(), v.floor());
        let (fu, fv) = (u - iu, v - iv);
        let (su, sv) = (fu * fu * (3.0 - 2.0 * fu), fv * fv * (3.0 - 2.0 * fv));
        let at = |di: i64, dj: i64| self.unit(iu as i64 + di, iv as i64 + dj, NOISE);
        let low = at(0, 0) + (at(1, 0) - at(0, 0)) * su;
        let high = at(0, 1) + (at(1, 1) - at(0, 1)) * su;
        low + (high - low) * sv
    }
}

/// The draw a noise field's corners use (the tools' own draws count from 0).
const NOISE: u32 = 0x6e6f_6973;

pub const PI: f64 = 3.141_592_653_589_793;

/// `v` to three decimals (a millimetre, a thousandth of a degree): what an expansion writes.
pub fn round3(v: f64) -> f64 {
    (v * 1000.0).round() / 1000.0
}

/// An angle in `0..360`.
pub fn wrap_deg(deg: f64) -> f64 {
    let d = deg - 360.0 * (deg / 360.0).floor();
    if d >= 360.0 { 0.0 } else { d }
}

/// The sine and cosine of an angle in degrees, by series (to the last bits, and the same everywhere).
pub fn sin_cos_deg(deg: f64) -> (f64, f64) {
    let d = wrap_deg(deg);
    let q = (d / 90.0).floor();
    let r = d - 90.0 * q;
    // inside one eighth of a turn the series are short
    let (s, c) = if r <= 45.0 {
        let x = r * PI / 180.0;
        (sin_series(x), cos_series(x))
    } else {
        let x = (90.0 - r) * PI / 180.0;
        (cos_series(x), sin_series(x))
    };
    match q as i64 {
        0 => (s, c),
        1 => (c, -s),
        2 => (-s, -c),
        _ => (-c, s),
    }
}

fn sin_series(x: f64) -> f64 {
    let x2 = x * x;
    let mut term = x;
    let mut sum = x;
    let mut k = 1.0;
    while k < 19.0 {
        term = -term * x2 / ((k + 1.0) * (k + 2.0));
        sum += term;
        k += 2.0;
    }
    sum
}

fn cos_series(x: f64) -> f64 {
    let x2 = x * x;
    let mut term = 1.0;
    let mut sum = 1.0;
    let mut k = 0.0;
    while k < 18.0 {
        term = -term * x2 / ((k + 1.0) * (k + 2.0));
        sum += term;
        k += 2.0;
    }
    sum
}

/// The arctangent of a number in `0..=1`, radians.
fn atan_unit(t: f64) -> f64 {
    // halve the angle twice (atan t = 2 atan(t / (1 + sqrt(1 + t^2)))), then the series is short
    let h1 = t / (1.0 + (1.0 + t * t).sqrt());
    let h2 = h1 / (1.0 + (1.0 + h1 * h1).sqrt());
    let x2 = h2 * h2;
    let mut power = h2;
    let mut sum = h2;
    let mut k = 3.0;
    while k < 30.0 {
        power = -power * x2;
        sum += power / k;
        k += 2.0;
    }
    4.0 * sum
}

/// The angle of the direction `(x, y)` in degrees, counter-clockwise from +X, in `-180..=180` (0 for no direction).
pub fn atan2_deg(y: f64, x: f64) -> f64 {
    let (ax, ay) = (x.abs(), y.abs());
    if !(ax > 0.0 || ay > 0.0) {
        return 0.0;
    }
    let first = if ay <= ax { atan_unit(ay / ax) } else { PI / 2.0 - atan_unit(ax / ay) } * 180.0 / PI;
    match (x >= 0.0, y >= 0.0) {
        (true, true) => first,
        (false, true) => 180.0 - first,
        (false, false) => first - 180.0,
        (true, false) => -first,
    }
}

/// The arcsine of `v` (clamped to `-1..=1`) in degrees.
pub fn asin_deg(v: f64) -> f64 {
    let v = v.clamp(-1.0, 1.0);
    atan2_deg(v, (1.0 - v * v).sqrt())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_angle_maths_match_the_platforms_to_a_hair() {
        let mut worst = 0.0f64;
        for i in -7200..=7200 {
            let deg = i as f64 * 0.1;
            let (s, c) = sin_cos_deg(deg);
            worst = worst.max((s - deg.to_radians().sin()).abs()).max((c - deg.to_radians().cos()).abs());
        }
        assert!(worst < 1e-13, "sin/cos off by {worst}");
        assert_eq!(sin_cos_deg(0.0), (0.0, 1.0));
        assert_eq!(sin_cos_deg(90.0), (1.0, 0.0));
        assert_eq!(sin_cos_deg(180.0), (0.0, -1.0));
        assert_eq!(sin_cos_deg(-90.0), (-1.0, 0.0));
        let mut worst = 0.0f64;
        for i in 0..3600 {
            let a = (i as f64 * 0.1 - 180.0).to_radians();
            let (y, x) = (a.sin() * 3.7, a.cos() * 3.7);
            worst = worst.max((atan2_deg(y, x) - y.atan2(x).to_degrees()).abs());
        }
        assert!(worst < 1e-10, "atan2 off by {worst} degrees");
        assert_eq!(atan2_deg(0.0, 0.0), 0.0);
        assert!((atan2_deg(1.0, 0.0) - 90.0).abs() < 1e-12 && (atan2_deg(0.0, -1.0) - 180.0).abs() < 1e-12);
        assert!((asin_deg(0.5) - 30.0).abs() < 1e-10 && (asin_deg(-1.0) + 90.0).abs() < 1e-10);
        assert_eq!(wrap_deg(-90.0), 270.0);
        assert_eq!(round3(1.23456), 1.235);
    }

    #[test]
    fn draws_are_even_and_do_not_depend_on_each_other() {
        let s = Stream::new(4107, "rw_open_snow", 11);
        assert_eq!(s.bits(3, -2, 1), Stream::new(4107, "rw_open_snow", 11).bits(3, -2, 1));
        assert_ne!(s.bits(3, -2, 1), s.bits(-2, 3, 1));
        assert_ne!(s.bits(3, -2, 1), s.bits(3, -2, 2));
        assert_ne!(s.bits(3, -2, 1), Stream::new(4107, "rw_open_snow", 12).bits(3, -2, 1));
        assert_ne!(s.bits(3, -2, 1), Stream::new(4108, "rw_open_snow", 11).bits(3, -2, 1));
        assert_ne!(s.bits(3, -2, 1), Stream::new(4107, "rw_open_snow_s", 11).bits(3, -2, 1));
        // a fixed value: the generator itself must never change under a map (bump `rules_version` if it does)
        assert_eq!(s.bits(3, -2, 1), 0x38a2_6883_21f9_45b1, "{:#x}", s.bits(3, -2, 1));
        let n = 20_000;
        let mean = (0..n).map(|i| s.unit(i, i / 7, 0)).sum::<f64>() / n as f64;
        assert!((mean - 0.5).abs() < 0.01, "{mean}");
        let mut counts = [0usize; 3];
        for i in 0..n {
            counts[s.pick(i, 0, 5, &[5.0, 2.0, 1.0])] += 1;
            let k = s.int(i, 1, 6, 2, 4);
            assert!((2..=4).contains(&k));
        }
        assert!((counts[0] as f64 / n as f64 - 0.625).abs() < 0.02, "{counts:?}");
        assert!((counts[2] as f64 / n as f64 - 0.125).abs() < 0.02, "{counts:?}");
        // the noise is smooth and inside 0..1
        let (a, b) = (s.noise(100.0, 50.0, 70.0), s.noise(100.5, 50.0, 70.0));
        assert!((0.0..=1.0).contains(&a) && (a - b).abs() < 0.05, "{a} {b}");
    }
}
