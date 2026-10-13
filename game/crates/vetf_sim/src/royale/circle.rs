//! The circle (DIRECTION_LOG 40: "a cirlce that closes that does dm outside the cirlce alot"): about fifteen minutes
//! in six phases. It starts around the whole playable area. Each phase waits (the next circle shows on the map), then
//! the circle shrinks to the next one, which sits at random wholly inside it. Outside the circle a player takes the
//! running phase's damage per second.
//!
//! The plan is a pure function of a seed, the playable area and `battle_royale.ron`, made once by the host when the
//! pods land; [`CirclePlan::at`] says where the circle is any number of seconds after that. Positions are on the map
//! plane: Bevy (x, z).

use super::{CircleSpec, PhaseSpec};
use crate::rng::SplitMix;
use glam::Vec2;
use serde::{Deserialize, Serialize};

/// A circle on the map plane: its centre (Bevy x, z) and radius (m).
#[derive(Debug, Clone, Copy, PartialEq, Default, Serialize, Deserialize)]
pub struct Circle {
    pub centre: Vec2,
    pub radius: f32,
}

impl Circle {
    pub fn new(centre: Vec2, radius: f32) -> Self {
        Self { centre, radius: radius.max(0.0) }
    }

    /// `p` is inside (or on) the circle.
    pub fn contains(&self, p: Vec2) -> bool {
        p.distance_squared(self.centre) <= self.radius * self.radius
    }

    /// How far `p` is past the edge (0 inside).
    pub fn outside_by(&self, p: Vec2) -> f32 {
        (p.distance(self.centre) - self.radius).max(0.0)
    }

    /// This circle lies wholly inside `outer` (within `eps` metres).
    pub fn inside(&self, outer: &Circle, eps: f32) -> bool {
        self.centre.distance(outer.centre) + self.radius <= outer.radius + eps
    }

    /// The circle `s` (0..1) of the way from this one to `to`: centre and radius straight from one to the other.
    pub fn lerp(&self, to: &Circle, s: f32) -> Circle {
        let s = s.clamp(0.0, 1.0);
        Circle::new(self.centre.lerp(to.centre, s), self.radius + (to.radius - self.radius) * s)
    }
}

/// The map plane's playable rectangle (Bevy x, z).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Area {
    pub min: Vec2,
    pub max: Vec2,
}

impl Area {
    pub fn new(a: Vec2, b: Vec2) -> Self {
        Self { min: a.min(b), max: a.max(b) }
    }

    pub fn centre(&self) -> Vec2 {
        (self.min + self.max) * 0.5
    }

    pub fn size(&self) -> Vec2 {
        self.max - self.min
    }

    pub fn contains(&self, p: Vec2) -> bool {
        p.cmpge(self.min).all() && p.cmple(self.max).all()
    }

    /// The area shrunk by `m` on every side (never past its centre).
    pub fn inset(&self, m: f32) -> Area {
        let m = Vec2::splat(m.max(0.0)).min(self.size() * 0.5);
        Area { min: self.min + m, max: self.max - m }
    }

    /// The nearest point of the area to `p`.
    pub fn clamp(&self, p: Vec2) -> Vec2 {
        p.clamp(self.min, self.max)
    }

    /// A uniform random point of the area.
    pub fn random(&self, rng: &mut SplitMix) -> Vec2 {
        self.min + self.size() * Vec2::new(rng.next_f32(), rng.next_f32())
    }
}

/// What the circle is doing.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
pub enum CircleStage {
    /// Holding still; the next circle shows.
    #[default]
    Wait,
    /// Shrinking toward the next circle.
    Shrink,
    /// The last circle has closed.
    Closed,
}

/// The circle at one moment.
#[derive(Debug, Clone, Copy, PartialEq, Default, Serialize, Deserialize)]
pub struct CircleNow {
    /// The phase running, 1-based (the last one once closed).
    pub phase: u8,
    pub stage: CircleStage,
    /// Seconds until this wait or shrink ends (0 once closed).
    pub left_s: f32,
    /// The circle now: outside it hurts.
    pub now: Circle,
    /// Where it goes next (none once closed).
    pub next: Option<Circle>,
    /// The damage per second outside it.
    pub damage_per_s: f32,
}

impl CircleNow {
    /// The damage per second at `p` (0 inside the circle).
    pub fn damage_at(&self, p: Vec2) -> f32 {
        if self.now.contains(p) { 0.0 } else { self.damage_per_s }
    }

    /// The HUD's line: "CIRCLE CLOSES IN 1:20", "CIRCLE CLOSING 0:35", "CIRCLE CLOSED".
    pub fn headline(&self) -> String {
        match self.stage {
            CircleStage::Wait => format!("CIRCLE CLOSES IN {}", clock(self.left_s)),
            CircleStage::Shrink => format!("CIRCLE CLOSING {}", clock(self.left_s)),
            CircleStage::Closed => "CIRCLE CLOSED".into(),
        }
    }
}

/// `m:ss`, rounded up (a countdown never shows 0:00 while time is left).
pub fn clock(s: f32) -> String {
    let s = s.max(0.0).ceil() as u32;
    format!("{}:{:02}", s / 60, s % 60)
}

/// The first circle: around the whole area (its centre, out to a corner) plus `margin`.
pub fn start_circle(area: &Area, margin: f32) -> Circle {
    Circle::new(area.centre(), area.size().length() * 0.5 + margin.max(0.0))
}

/// Where a circle of `radius` inside `prev` goes: at random, wholly inside `prev` (its centre at most
/// `prev.radius - radius` from `prev`'s), with its centre inside the playable area and where `land` says it may be (open
/// land, not the river) if any of a few dozen tries finds one; else inside the area; else as near the area's centre as
/// `prev` allows.
pub fn next_circle(prev: &Circle, radius: f32, area: &Area, rng: &mut SplitMix, land: &dyn Fn(Vec2) -> bool) -> Circle {
    let radius = radius.clamp(0.0, prev.radius);
    let room = (prev.radius - radius).max(0.0);
    let sample = |rng: &mut SplitMix| {
        let r = room * rng.next_f32().sqrt();
        let a = rng.next_f32() * std::f32::consts::TAU;
        prev.centre + Vec2::new(a.cos(), a.sin()) * r
    };
    for _ in 0..48 {
        let c = sample(rng);
        if area.contains(c) && land(c) {
            return Circle::new(c, radius);
        }
    }
    for _ in 0..48 {
        let c = sample(rng);
        if area.contains(c) {
            return Circle::new(c, radius);
        }
    }
    // Toward the area's centre, no further than the room allows.
    let to = area.centre() - prev.centre;
    let step = to.clamp_length_max(room);
    Circle::new(prev.centre + step, radius)
}

/// A match's circles: the start one, then one per phase, with the phases' times at the match's speed.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CirclePlan {
    /// `circles[0]` is the start; `circles[i]` is where phase `i` ends.
    pub circles: Vec<Circle>,
    /// The phases, their waits and shrinks scaled to the match's speed.
    pub phases: Vec<PhaseSpec>,
}

impl CirclePlan {
    /// The plan for `seed` over `area`, its times scaled by `time_mult` (the CIRCLE SPEED); `land` says where a
    /// circle's centre may go (see [`next_circle`]).
    pub fn new(spec: &CircleSpec, area: &Area, time_mult: f32, seed: u64, land: &dyn Fn(Vec2) -> bool) -> Self {
        let mut rng = SplitMix::from_parts(&[seed, 0x4349_5243_4c45]);
        let mut circles = vec![start_circle(area, spec.start_margin_m)];
        let m = if time_mult.is_finite() && time_mult > 0.0 { time_mult } else { 1.0 };
        let mut phases = Vec::with_capacity(spec.phases.len());
        for p in &spec.phases {
            let prev = *circles.last().expect("the start circle");
            circles.push(next_circle(&prev, p.radius_m, area, &mut rng, land));
            phases.push(PhaseSpec { wait_s: p.wait_s * m, shrink_s: p.shrink_s * m, ..*p });
        }
        Self { circles, phases }
    }

    /// Seconds from the landing until the last circle has closed.
    pub fn total_s(&self) -> f32 {
        self.phases.iter().map(|p| p.wait_s + p.shrink_s).sum()
    }

    /// The circle `t` seconds after the landing.
    pub fn at(&self, t: f32) -> CircleNow {
        let t = t.max(0.0);
        let mut start = 0.0;
        for (i, p) in self.phases.iter().enumerate() {
            let (from, to) = (self.circles[i], self.circles[i + 1]);
            let phase = (i + 1) as u8;
            if t < start + p.wait_s {
                return CircleNow {
                    phase,
                    stage: CircleStage::Wait,
                    left_s: start + p.wait_s - t,
                    now: from,
                    next: Some(to),
                    damage_per_s: p.damage_per_s,
                };
            }
            let shrink_end = start + p.wait_s + p.shrink_s;
            if t < shrink_end {
                let s = (t - start - p.wait_s) / p.shrink_s.max(1e-6);
                return CircleNow {
                    phase,
                    stage: CircleStage::Shrink,
                    left_s: shrink_end - t,
                    now: from.lerp(&to, s),
                    next: Some(to),
                    damage_per_s: p.damage_per_s,
                };
            }
            start = shrink_end;
        }
        CircleNow {
            phase: self.phases.len() as u8,
            stage: CircleStage::Closed,
            left_s: 0.0,
            now: *self.circles.last().expect("the start circle"),
            next: None,
            damage_per_s: self.phases.last().map_or(0.0, |p| p.damage_per_s),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::royale::RoyaleFile;

    fn area() -> Area {
        // Landfall Valley's playable rect (Bevy x, z).
        Area::new(Vec2::new(0.0, -1100.0), Vec2::new(1300.0, 0.0))
    }

    fn plan(seed: u64) -> CirclePlan {
        let f = RoyaleFile::embedded();
        CirclePlan::new(&f.circle, &area(), 1.0, seed, &|_| true)
    }

    /// The start circle covers the whole area; each phase waits, then shrinks to its circle; the last one closes.
    #[test]
    fn the_phases_wait_shrink_and_close() {
        let f = RoyaleFile::embedded();
        let p = plan(7);
        let a = area();
        for corner in [a.min, a.max, Vec2::new(a.min.x, a.max.y), Vec2::new(a.max.x, a.min.y)] {
            assert!(p.circles[0].contains(corner), "the start circle covers {corner}");
        }
        assert_eq!(p.circles.len(), f.circle.phases.len() + 1);
        assert_eq!(f.circle.phases.len(), 6, "six phases (DIRECTION_LOG 40)");
        let total = p.total_s();
        assert!((800.0..=960.0).contains(&total), "about fifteen minutes with the drop: {total} s");
        let first = f.circle.phases[0];
        let now = p.at(0.0);
        assert_eq!((now.phase, now.stage), (1, CircleStage::Wait));
        assert_eq!(now.now, p.circles[0]);
        assert_eq!(now.next, Some(p.circles[1]));
        assert!((now.left_s - first.wait_s).abs() < 1e-3);
        assert_eq!(now.damage_per_s, first.damage_per_s);
        // Halfway through the first shrink: halfway between the two circles.
        let mid = p.at(first.wait_s + first.shrink_s * 0.5);
        assert_eq!(mid.stage, CircleStage::Shrink);
        let want = (p.circles[0].radius + p.circles[1].radius) * 0.5;
        assert!((mid.now.radius - want).abs() < 0.01, "{} vs {want}", mid.now.radius);
        assert!((mid.left_s - first.shrink_s * 0.5).abs() < 1e-3);
        // The second phase's wait: the first circle, the second showing, more damage.
        let second = p.at(first.wait_s + first.shrink_s + 1.0);
        assert_eq!((second.phase, second.stage), (2, CircleStage::Wait));
        assert_eq!(second.now, p.circles[1]);
        assert!(second.damage_per_s > first.damage_per_s);
        // The end: closed, nothing next, the last phase's damage.
        let end = p.at(total + 5.0);
        assert_eq!((end.phase, end.stage, end.next, end.left_s), (6, CircleStage::Closed, None, 0.0));
        assert_eq!(end.now.radius, 0.0, "the last circle closes completely");
        assert_eq!(end.damage_per_s, f.circle.phases[5].damage_per_s);
        // The radius only ever shrinks over time.
        let mut last = f32::INFINITY;
        for k in 0..=(total as u32 + 10) {
            let r = p.at(k as f32).now.radius;
            assert!(r <= last + 1e-3, "at {k} s the circle grew: {r} > {last}");
            last = r;
        }
    }

    /// Every next circle sits wholly inside the one before, its centre inside the area, for many seeds; the circle
    /// mid-shrink is inside the one it shrinks from too.
    #[test]
    fn each_next_circle_lies_inside_the_one_before() {
        let a = area();
        for seed in 0..300 {
            let p = plan(seed);
            for w in p.circles.windows(2) {
                assert!(w[1].inside(&w[0], 1e-2), "seed {seed}: {:?} not inside {:?}", w[1], w[0]);
                assert!(a.contains(w[1].centre), "seed {seed}: centre {} off the area", w[1].centre);
            }
            let t: f32 = p.phases[0].wait_s + p.phases[0].shrink_s * 0.3;
            assert!(p.at(t).now.inside(&p.circles[0], 1e-2));
        }
        // Not always the same place: the final circles of different seeds spread over the map.
        let ends: Vec<Vec2> = (0..40).map(|s| plan(s).circles.last().unwrap().centre).collect();
        let spread = ends.iter().map(|c| c.distance(ends[0])).fold(0.0, f32::max);
        assert!(spread > 200.0, "the end moves around the map: {spread} m");
        assert_eq!(plan(5), plan(5), "the same seed, the same circles");
    }

    /// A circle's centre keeps off what `land` refuses (the river) when it can, and still lies inside the one before.
    #[test]
    fn circle_centres_keep_to_open_land() {
        let f = RoyaleFile::embedded();
        // A river along z = -550 +- 30.
        let land = |c: Vec2| (c.y + 550.0).abs() > 30.0;
        for seed in 0..100 {
            let p = CirclePlan::new(&f.circle, &area(), 1.0, seed, &land);
            for (i, c) in p.circles.iter().enumerate().skip(1) {
                assert!(land(c.centre), "seed {seed} circle {i} centred in the river: {}", c.centre);
                assert!(c.inside(&p.circles[i - 1], 1e-2));
            }
        }
        // Nowhere allowed: still a circle inside the last one, in the area.
        let p = CirclePlan::new(&f.circle, &area(), 1.0, 3, &|_| false);
        for w in p.circles.windows(2) {
            assert!(w[1].inside(&w[0], 1e-2) && area().contains(w[1].centre));
        }
    }

    /// CIRCLE SPEED scales every wait and shrink, never the circles.
    #[test]
    fn the_speed_scales_the_times() {
        let f = RoyaleFile::embedded();
        let normal =
            CirclePlan::new(&f.circle, &area(), f.circle.time_mult(super::super::CircleSpeed::Normal), 9, &|_| true);
        let fast =
            CirclePlan::new(&f.circle, &area(), f.circle.time_mult(super::super::CircleSpeed::Fast), 9, &|_| true);
        assert_eq!(normal.circles, fast.circles);
        assert!(fast.total_s() < normal.total_s());
        let k = f.circle.time_mult(super::super::CircleSpeed::Fast);
        assert!((fast.total_s() - normal.total_s() * k).abs() < 0.01);
        assert!((f.circle.total_s(super::super::CircleSpeed::Normal) - normal.total_s()).abs() < 0.01);
    }

    /// Inside the circle no damage; outside the running phase's.
    #[test]
    fn damage_is_outside_only() {
        let now = CircleNow {
            phase: 2,
            stage: CircleStage::Wait,
            left_s: 10.0,
            now: Circle::new(Vec2::ZERO, 100.0),
            next: None,
            damage_per_s: 8.0,
        };
        assert_eq!(now.damage_at(Vec2::new(50.0, 0.0)), 0.0);
        assert_eq!(now.damage_at(Vec2::new(0.0, 100.0)), 0.0, "on the edge is inside");
        assert_eq!(now.damage_at(Vec2::new(0.0, 100.5)), 8.0);
        assert!((Circle::new(Vec2::ZERO, 100.0).outside_by(Vec2::new(130.0, 0.0)) - 30.0).abs() < 1e-4);
        assert_eq!(now.headline(), "CIRCLE CLOSES IN 0:10");
        assert_eq!(CircleNow { stage: CircleStage::Shrink, left_s: 80.2, ..now }.headline(), "CIRCLE CLOSING 1:21");
        assert_eq!(CircleNow { stage: CircleStage::Closed, ..now }.headline(), "CIRCLE CLOSED");
        assert_eq!(clock(0.0), "0:00");
        assert_eq!(clock(59.01), "1:00");
    }
}
