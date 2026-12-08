//! A fly-through's camera path (pure maths, no world): the eye moves along a centripetal Catmull-Rom spline through
//! the keys' eyes, arc-length parameterised so its speed is even, with eased start and end; the point looked at and
//! the field of view follow their own splines through the keys at the same spline parameter, so they arrive at each
//! key together with the eye.
//!
//! "Travel" along the path is the eye's arc length plus `look_weight` times the look target's arc length: a key that
//! only turns the camera (the same eye, a new target) still takes time instead of snapping round. Timing is either
//! even (`seconds` for the whole path: constant speed between a smooth speed-up over `ease_s` and a smooth slow-down
//! over `ease_s`) or keyed (each key's `at` second: a monotone cubic through the keys' times and travels, flat at both
//! ends, so the speed changes smoothly from key to key and starts and ends at rest).
//!
//! All positions are design frame (x east, y north, z up, metres).

use bevy::math::Vec3;

/// One key of a path: the eye, the point looked at, the horizontal field of view (degrees), and when the camera is
/// there (seconds from the start; `None` with even timing).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PathKey {
    pub eye: Vec3,
    pub look: Vec3,
    pub fov: f32,
    pub at: Option<f32>,
}

/// Where the camera is at a moment of the path.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Pose {
    pub eye: Vec3,
    pub look: Vec3,
    /// Horizontal field of view, degrees.
    pub fov: f32,
    /// The spline parameter: key `i` is at `u = i`.
    pub u: f32,
}

#[derive(Debug, Clone, PartialEq)]
enum Timing {
    /// Constant speed between eased ends: total time, ease time, top speed (travel per second).
    Even { seconds: f32, ease: f32, speed: f32 },
    /// A monotone cubic through (time, travel) at the keys, with its slopes there.
    Keyed { times: Vec<f32>, travel: Vec<f32>, slopes: Vec<f32> },
}

/// A checked path, ready to be sampled at any time.
#[derive(Debug, Clone, PartialEq)]
pub struct FlyPath {
    keys: Vec<PathKey>,
    /// Travel at `u = j / samples` (`samples` steps per segment), from 0 to `total`.
    table: Vec<f32>,
    samples: usize,
    total: f32,
    timing: Timing,
    seconds: f32,
}

/// The rules for building a path (from `capture/settings.ron` `flythrough`, or a fly-through's own).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PathRules {
    /// Total time with even timing (ignored when the keys carry `at`).
    pub seconds: Option<f32>,
    /// With even timing: how long the speed-up and the slow-down take (s; at most half the path).
    pub ease_s: f32,
    /// How much the look target's travel counts next to the eye's.
    pub look_weight: f32,
    /// Arc-length samples per segment.
    pub samples: usize,
}

/// A centripetal (alpha 0.5) or uniform (alpha 0) Catmull-Rom point between `p1` (t = 0) and `p2` (t = 1), the
/// Barry-Goldman way. A zero-length middle segment stays on `p1`.
pub fn catmull_rom(p0: Vec3, p1: Vec3, p2: Vec3, p3: Vec3, t: f32, alpha: f32) -> Vec3 {
    if p1.distance_squared(p2) < 1e-12 || t <= 0.0 {
        return p1;
    }
    if t >= 1.0 {
        return p2;
    }
    let knot = |a: Vec3, b: Vec3| a.distance(b).max(1e-4).powf(alpha);
    let t0 = 0.0;
    let t1 = t0 + knot(p0, p1);
    let t2 = t1 + knot(p1, p2);
    let t3 = t2 + knot(p2, p3);
    let s = t1 + (t2 - t1) * t;
    let lerp = |a: Vec3, b: Vec3, ta: f32, tb: f32| a + (b - a) * ((s - ta) / (tb - ta));
    let a1 = lerp(p0, p1, t0, t1);
    let a2 = lerp(p1, p2, t1, t2);
    let a3 = lerp(p2, p3, t2, t3);
    let b1 = lerp(a1, a2, t0, t2);
    let b2 = lerp(a2, a3, t1, t3);
    lerp(b1, b2, t1, t2)
}

/// A point of the spline through `pts` at parameter `u` (`pts[i]` at `u = i`), the ends extended by reflection.
fn spline(pts: &[Vec3], u: f32, alpha: f32) -> Vec3 {
    let n = pts.len();
    if n == 1 {
        return pts[0];
    }
    let u = u.clamp(0.0, (n - 1) as f32);
    let i = (u.floor() as usize).min(n - 2);
    let t = u - i as f32;
    let p1 = pts[i];
    let p2 = pts[i + 1];
    let p0 = if i == 0 { p1 * 2.0 - p2 } else { pts[i - 1] };
    let p3 = if i + 2 < n { pts[i + 2] } else { p2 * 2.0 - p1 };
    catmull_rom(p0, p1, p2, p3, t, alpha)
}

/// The speed-up's share of its distance after `x` (0..1) of its time: the integral of smoothstep, over its total.
fn ease_in_distance(x: f32) -> f32 {
    let x = x.clamp(0.0, 1.0);
    // ∫ (3x² − 2x³) = x³ − x⁴/2, which is 1/2 at x = 1
    2.0 * (x * x * x - x * x * x * x * 0.5)
}

impl FlyPath {
    /// Build a path through `keys` (at least two). Either no key has `at` (then `rules.seconds` is the length), or
    /// every key has it, the first 0 and each later than the one before.
    pub fn new(keys: &[PathKey], rules: PathRules) -> Result<FlyPath, String> {
        if keys.len() < 2 {
            return Err("a fly-through needs at least two keys".into());
        }
        for (i, k) in keys.iter().enumerate() {
            if !(k.eye.is_finite() && k.look.is_finite()) {
                return Err(format!("key {i}: eye or look_at is not a number"));
            }
            if k.eye.distance(k.look) < 1e-3 {
                return Err(format!("key {i}: look_at must be a point other than the eye"));
            }
            if !(10.0..=150.0).contains(&k.fov) {
                return Err(format!("key {i}: fov {} is outside 10..150 degrees", k.fov));
            }
        }
        if !(rules.look_weight.is_finite() && rules.look_weight >= 0.0) {
            return Err("look_weight must be 0 or more".into());
        }
        if !(rules.ease_s.is_finite() && rules.ease_s >= 0.0) {
            return Err("ease_s must be 0 or more".into());
        }
        let samples = rules.samples.clamp(4, 4096);
        let eyes: Vec<Vec3> = keys.iter().map(|k| k.eye).collect();
        let looks: Vec<Vec3> = keys.iter().map(|k| k.look).collect();
        let mut table = vec![0.0f32];
        let (mut prev_e, mut prev_l) = (eyes[0], looks[0]);
        for seg in 0..keys.len() - 1 {
            let start = table.len() - 1;
            for j in 1..=samples {
                let u = seg as f32 + j as f32 / samples as f32;
                let (e, l) = (spline(&eyes, u, 0.5), spline(&looks, u, 0.5));
                let d = e.distance(prev_e) + rules.look_weight * l.distance(prev_l);
                table.push(table[table.len() - 1] + d);
                (prev_e, prev_l) = (e, l);
            }
            if table[table.len() - 1] - table[start] < 1e-3 {
                return Err(format!(
                    "keys {seg} and {} are the same place looking at the same point (the camera would not move)",
                    seg + 1
                ));
            }
        }
        let total = *table.last().unwrap_or(&0.0);
        let travel_at_key = |i: usize| table[i * samples];

        let keyed = keys.iter().filter(|k| k.at.is_some()).count();
        let (timing, seconds) = if keyed == 0 {
            let seconds = rules.seconds.ok_or("give the fly-through `seconds`, or every key an `at`")?;
            if !(seconds.is_finite() && seconds > 0.0) {
                return Err(format!("seconds {seconds} must be above 0"));
            }
            let ease = rules.ease_s.min(seconds * 0.5);
            let speed = total / (seconds - ease);
            (Timing::Even { seconds, ease, speed }, seconds)
        } else {
            if keyed != keys.len() {
                return Err("give every key an `at`, or none (and the fly-through `seconds`)".into());
            }
            if rules.seconds.is_some() {
                return Err("give either the fly-through's `seconds` or the keys' `at`, not both".into());
            }
            let times: Vec<f32> = keys.iter().map(|k| k.at.unwrap_or(0.0)).collect();
            if times[0] != 0.0 {
                return Err(format!("the first key's at is {}: it must be 0", times[0]));
            }
            if let Some(i) = (1..times.len()).find(|&i| !(times[i].is_finite() && times[i] > times[i - 1])) {
                return Err(format!("key {i}: at {} must be later than the key before ({})", times[i], times[i - 1]));
            }
            let travel: Vec<f32> = (0..keys.len()).map(travel_at_key).collect();
            let slopes = monotone_slopes(&times, &travel);
            let seconds = times[times.len() - 1];
            (Timing::Keyed { times, travel, slopes }, seconds)
        };
        Ok(FlyPath { keys: keys.to_vec(), table, samples, total, timing, seconds })
    }

    /// How long the path takes (s).
    pub fn seconds(&self) -> f32 {
        self.seconds
    }

    /// The whole path's travel (the eye's metres plus the weighted look target's).
    #[cfg_attr(not(test), allow(dead_code))]
    pub fn total(&self) -> f32 {
        self.total
    }

    #[cfg_attr(not(test), allow(dead_code))]
    pub fn keys(&self) -> &[PathKey] {
        &self.keys
    }

    /// The travel covered after `t` seconds.
    pub fn travel_at(&self, t: f32) -> f32 {
        let t = t.clamp(0.0, self.seconds);
        match &self.timing {
            Timing::Even { seconds, ease, speed } => {
                let (ease, speed, seconds) = (*ease, *speed, *seconds);
                if ease <= 0.0 {
                    return (speed * t).min(self.total);
                }
                let ramp = speed * ease * 0.5;
                if t < ease {
                    ramp * ease_in_distance(t / ease)
                } else if t > seconds - ease {
                    self.total - ramp * ease_in_distance((seconds - t) / ease)
                } else {
                    ramp + speed * (t - ease)
                }
            }
            Timing::Keyed { times, travel, slopes } => {
                let i = match times.iter().rposition(|&k| k <= t) {
                    Some(i) => i.min(times.len() - 2),
                    None => 0,
                };
                let h = times[i + 1] - times[i];
                let x = (t - times[i]) / h;
                let (x2, x3) = (x * x, x * x * x);
                let h00 = 2.0 * x3 - 3.0 * x2 + 1.0;
                let h10 = x3 - 2.0 * x2 + x;
                let h01 = -2.0 * x3 + 3.0 * x2;
                let h11 = x3 - x2;
                (h00 * travel[i] + h10 * h * slopes[i] + h01 * travel[i + 1] + h11 * h * slopes[i + 1])
                    .clamp(0.0, self.total)
            }
        }
    }

    /// The spline parameter where `travel` has been covered.
    pub fn u_at_travel(&self, travel: f32) -> f32 {
        let s = travel.clamp(0.0, self.total);
        let j = self.table.partition_point(|&v| v < s);
        if j == 0 {
            return 0.0;
        }
        if j >= self.table.len() {
            return (self.keys.len() - 1) as f32;
        }
        let (a, b) = (self.table[j - 1], self.table[j]);
        let f = if b > a { (s - a) / (b - a) } else { 0.0 };
        ((j - 1) as f32 + f) / self.samples as f32
    }

    /// The pose at spline parameter `u`.
    pub fn pose_at_u(&self, u: f32) -> Pose {
        let eyes: Vec<Vec3> = self.keys.iter().map(|k| k.eye).collect();
        let looks: Vec<Vec3> = self.keys.iter().map(|k| k.look).collect();
        let fovs: Vec<Vec3> = self.keys.iter().map(|k| Vec3::new(k.fov, 0.0, 0.0)).collect();
        Pose {
            eye: spline(&eyes, u, 0.5),
            look: spline(&looks, u, 0.5),
            fov: spline(&fovs, u, 0.0).x.clamp(10.0, 150.0),
            u,
        }
    }

    /// The pose `t` seconds in.
    pub fn at(&self, t: f32) -> Pose {
        self.pose_at_u(self.u_at_travel(self.travel_at(t)))
    }

    /// When the camera passes key `i` (s).
    #[cfg_attr(not(test), allow(dead_code))]
    pub fn key_time(&self, i: usize) -> f32 {
        match &self.timing {
            Timing::Keyed { times, .. } => times[i.min(times.len() - 1)],
            Timing::Even { .. } => {
                // invert travel_at by bisection (it is monotone)
                let want = self.table[(i * self.samples).min(self.table.len() - 1)];
                let (mut lo, mut hi) = (0.0f32, self.seconds);
                for _ in 0..60 {
                    let mid = (lo + hi) * 0.5;
                    if self.travel_at(mid) < want { lo = mid } else { hi = mid }
                }
                (lo + hi) * 0.5
            }
        }
    }

    /// How many video frames at `fps` cover the path, the last one on the end pose.
    pub fn frame_count(&self, fps: f32) -> u32 {
        (self.seconds * fps).round() as u32 + 1
    }

    /// The time of frame `k` at `fps` (the last frame is the end).
    pub fn frame_time(&self, k: u32, fps: f32) -> f32 {
        (k as f32 / fps).min(self.seconds)
    }
}

/// Slopes for a monotone cubic Hermite through increasing `ys` at increasing `xs` (Fritsch-Carlson), flat at both
/// ends so the motion starts and ends at rest.
fn monotone_slopes(xs: &[f32], ys: &[f32]) -> Vec<f32> {
    let n = xs.len();
    let secant: Vec<f32> = (0..n - 1).map(|i| (ys[i + 1] - ys[i]) / (xs[i + 1] - xs[i])).collect();
    let mut m = vec![0.0; n];
    for i in 1..n - 1 {
        let (a, b) = (secant[i - 1], secant[i]);
        m[i] = if a <= 0.0 || b <= 0.0 {
            0.0
        } else {
            // the weighted harmonic mean keeps the curve monotone
            let (h0, h1) = (xs[i] - xs[i - 1], xs[i + 1] - xs[i]);
            let (w1, w2) = (2.0 * h1 + h0, h1 + 2.0 * h0);
            (w1 + w2) / (w1 / a + w2 / b)
        };
    }
    // clamp so no segment overshoots (alpha² + beta² <= 9)
    for i in 0..n - 1 {
        let d = secant[i];
        if d <= 0.0 {
            m[i] = 0.0;
            m[i + 1] = 0.0;
            continue;
        }
        let (a, b) = (m[i] / d, m[i + 1] / d);
        let r = a * a + b * b;
        if r > 9.0 {
            let tau = 3.0 / r.sqrt();
            m[i] = tau * a * d;
            m[i + 1] = tau * b * d;
        }
    }
    m
}

#[cfg(test)]
mod tests {
    use super::*;

    fn key(e: (f32, f32, f32), l: (f32, f32, f32)) -> PathKey {
        PathKey { eye: Vec3::new(e.0, e.1, e.2), look: Vec3::new(l.0, l.1, l.2), fov: 80.0, at: None }
    }

    fn rules(seconds: f32, ease_s: f32) -> PathRules {
        PathRules { seconds: Some(seconds), ease_s, look_weight: 0.2, samples: 256 }
    }

    /// A winding path: a rise, a bend, a dip and a long run.
    fn winding() -> Vec<PathKey> {
        vec![
            key((0.0, 0.0, 30.0), (50.0, 50.0, 0.0)),
            key((40.0, 10.0, 20.0), (60.0, 60.0, 2.0)),
            key((80.0, 40.0, 8.0), (90.0, 90.0, 4.0)),
            key((90.0, 90.0, 4.0), (60.0, 120.0, 4.0)),
            key((40.0, 140.0, 25.0), (100.0, 60.0, 0.0)),
        ]
    }

    #[test]
    fn the_path_passes_through_every_key() {
        for keys in [winding(), winding().into_iter().take(2).collect()] {
            let p = FlyPath::new(&keys, rules(40.0, 3.0)).unwrap();
            for (i, k) in keys.iter().enumerate() {
                let pose = p.at(p.key_time(i));
                assert!(pose.eye.distance(k.eye) < 0.05, "key {i}: eye {:?} vs {:?}", pose.eye, k.eye);
                assert!(pose.look.distance(k.look) < 0.1, "key {i}: look {:?} vs {:?}", pose.look, k.look);
            }
            assert_eq!(p.at(0.0).eye, keys[0].eye);
            assert!(p.at(p.seconds()).eye.distance(keys[keys.len() - 1].eye) < 1e-3);
        }
    }

    #[test]
    fn the_speed_is_even_between_the_eased_ends() {
        // the look target travels with the eye, so travel is the eye's arc length times a constant
        let mut keys = winding();
        for k in &mut keys {
            k.look = k.eye + Vec3::new(10.0, 5.0, -3.0);
        }
        let (seconds, ease) = (40.0, 4.0);
        let p = FlyPath::new(&keys, rules(seconds, ease)).unwrap();
        let dt = 1.0 / 30.0;
        let speed = |t: f32| p.at(t + dt).eye.distance(p.at(t).eye) / dt;
        let mid: Vec<f32> = (0..200).map(|i| ease + 0.5 + i as f32 * (seconds - 2.0 * ease - 1.0) / 200.0).collect();
        let speeds: Vec<f32> = mid.iter().map(|&t| speed(t)).collect();
        let mean = speeds.iter().sum::<f32>() / speeds.len() as f32;
        for (t, v) in mid.iter().zip(&speeds) {
            assert!((v - mean).abs() < mean * 0.03, "at {t:.2} s: {v:.2} m/s against {mean:.2}");
        }
        // the eye's length over the cruising time, near enough
        assert!(mean > 1.0);
    }

    #[test]
    fn the_start_and_end_are_eased() {
        let p = FlyPath::new(&winding(), rules(40.0, 4.0)).unwrap();
        let dt = 1.0 / 30.0;
        let travel_speed = |t: f32| (p.travel_at(t + dt) - p.travel_at(t)) / dt;
        let cruise = travel_speed(20.0);
        assert!(travel_speed(0.0) < cruise * 0.01, "starts at rest");
        assert!(travel_speed(p.seconds() - dt) < cruise * 0.01, "ends at rest");
        // speeds up and slows down smoothly, never past the cruise
        let mut last = 0.0;
        for i in 0..=120 {
            let v = travel_speed(i as f32 * 4.0 / 120.0 - if i == 120 { dt } else { 0.0 });
            assert!(v + 1e-3 >= last && v <= cruise * 1.001, "speeding up at step {i}: {v} after {last}");
            last = v;
        }
        assert!((travel_speed(10.0) - cruise).abs() < cruise * 1e-3, "cruising after the ease");
        assert!((p.travel_at(p.seconds()) - p.total()).abs() < 1e-3 && p.travel_at(0.0) == 0.0);
    }

    #[test]
    fn the_look_target_moves_continuously_even_when_only_turning() {
        // key 2 keeps the eye and turns the camera: it still takes time
        let mut keys = winding();
        keys.insert(3, PathKey { look: Vec3::new(140.0, 90.0, 4.0), ..keys[2] });
        let p = FlyPath::new(&keys, rules(50.0, 3.0)).unwrap();
        let dt = 1.0 / 30.0;
        let (mut worst_look, mut worst_eye) = (0.0f32, 0.0f32);
        let n = (p.seconds() / dt) as usize;
        for i in 0..n {
            let (a, b) = (p.at(i as f32 * dt), p.at((i + 1) as f32 * dt));
            worst_look = worst_look.max(a.look.distance(b.look));
            worst_eye = worst_eye.max(a.eye.distance(b.eye));
        }
        assert!(worst_look < 1.5, "the look target jumps {worst_look} m in a frame");
        assert!(worst_eye < 1.0, "the eye jumps {worst_eye} m in a frame");
        assert!(p.key_time(3) - p.key_time(2) > 1.0, "the turn takes time: {} s", p.key_time(3) - p.key_time(2));
        // the field of view follows its keys
        let mut keys = winding();
        keys[2].fov = 50.0;
        let p = FlyPath::new(&keys, rules(40.0, 3.0)).unwrap();
        assert!((p.at(p.key_time(2)).fov - 50.0).abs() < 0.1);
        assert!((p.at(p.key_time(0)).fov - 80.0).abs() < 1e-3);
    }

    #[test]
    fn keyed_times_put_the_camera_on_each_key_at_its_second() {
        let mut keys = winding();
        for (k, at) in keys.iter_mut().zip([0.0, 6.0, 15.0, 30.0, 42.0]) {
            k.at = Some(at);
        }
        let p = FlyPath::new(&keys, PathRules { seconds: None, ease_s: 3.0, look_weight: 0.2, samples: 256 }).unwrap();
        assert_eq!(p.seconds(), 42.0);
        for (i, k) in keys.iter().enumerate() {
            let pose = p.at(k.at.unwrap());
            assert!(pose.eye.distance(k.eye) < 0.05, "key {i}");
            assert_eq!(p.key_time(i), k.at.unwrap());
        }
        // monotone, at rest at both ends
        let mut last = -1.0;
        for i in 0..=420 {
            let s = p.travel_at(i as f32 * 0.1);
            assert!(s >= last - 1e-4, "travel goes back at {} s", i as f32 * 0.1);
            last = s;
        }
        let dt = 0.01;
        let cruise = p.total() / p.seconds();
        assert!((p.travel_at(dt) - p.travel_at(0.0)) / dt < cruise * 0.05);
        assert!((p.travel_at(42.0) - p.travel_at(42.0 - dt)) / dt < cruise * 0.05);
    }

    #[test]
    fn wrong_paths_are_refused() {
        let r = rules(30.0, 2.0);
        assert!(FlyPath::new(&winding()[..1], r).is_err(), "one key");
        let mut same = winding();
        same[1] = same[0];
        assert!(FlyPath::new(&same, r).is_err(), "two keys in one place looking at one point");
        let mut keyed = winding();
        keyed[0].at = Some(0.0);
        assert!(FlyPath::new(&keyed, r).is_err(), "some keys timed, some not");
        let mut keyed = winding();
        for (k, at) in keyed.iter_mut().zip([0.0, 5.0, 5.0, 9.0, 12.0]) {
            k.at = Some(at);
        }
        let no_seconds = PathRules { seconds: None, ..r };
        assert!(FlyPath::new(&keyed, no_seconds).is_err(), "times must increase");
        keyed[2].at = Some(7.0);
        assert!(FlyPath::new(&keyed, no_seconds).is_ok());
        assert!(FlyPath::new(&keyed, r).is_err(), "seconds and at together");
        assert!(FlyPath::new(&winding(), no_seconds).is_err(), "no timing at all");
        let mut wide = winding();
        wide[1].fov = 170.0;
        assert!(FlyPath::new(&wide, r).is_err());
        let mut blind = winding();
        blind[1].look = blind[1].eye;
        assert!(FlyPath::new(&blind, r).is_err());
    }

    #[test]
    fn frames_cover_the_path_end_to_end() {
        let p = FlyPath::new(&winding(), rules(10.0, 1.0)).unwrap();
        assert_eq!(p.frame_count(30.0), 301);
        assert_eq!(p.frame_time(0, 30.0), 0.0);
        assert_eq!(p.frame_time(300, 30.0), 10.0);
        assert_eq!(p.frame_time(400, 30.0), 10.0);
    }
}
