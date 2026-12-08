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

    /// The nearest point to `p` that is `margin` inside the circle (its centre when the circle is smaller than that).
    pub fn clamp(&self, p: Vec2, margin: f32) -> Vec2 {
        let r = (self.radius - margin.max(0.0)).max(0.0);
        self.centre + (p - self.centre).clamp_length_max(r)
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

/// The start circle for `robots` in the match ([`super::FitSpec`]): each robot gets the same ground whatever the lobby,
/// so a few robots start in one part of the map and a full lobby on all of it. It sits around one of the `anchors` at
/// random (the loot spots: there is something to find in it), a different part of the map each match, its centre on
/// the playable area and where `land` allows. The whole map ([`start_circle`]) without a fit, or when the fit is no
/// smaller.
pub fn fitted_start(
    area: &Area,
    spec: &CircleSpec,
    robots: usize,
    seed: u64,
    anchors: &[Vec2],
    land: &dyn Fn(Vec2) -> bool,
) -> Circle {
    let whole = start_circle(area, spec.start_margin_m);
    let Some(fit) = spec.fit else { return whole };
    let radius = (fit.per_robot_radius_m * (robots.max(1) as f32).sqrt()).max(fit.min_radius_m);
    if radius >= whole.radius {
        return whole;
    }
    let mut rng = SplitMix::from_parts(&[seed, 0x0053_5441_5254]);
    // Its centre keeps half a radius inside the area, so most of the circle is map.
    let inner = area.inset(radius * 0.5);
    for _ in 0..64 {
        let c = if anchors.is_empty() {
            inner.random(&mut rng)
        } else {
            let a = anchors[(rng.next_u64() % anchors.len() as u64) as usize];
            let d = radius * 0.35 * rng.next_f32().sqrt();
            let turn = rng.next_f32() * std::f32::consts::TAU;
            inner.clamp(a + Vec2::new(turn.cos(), turn.sin()) * d)
        };
        if land(c) {
            return Circle::new(c, radius);
        }
    }
    Circle::new(inner.clamp(area.centre()), radius)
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
    /// How many of `battle_royale.ron`'s phases a fitted start left out: `phases[0]` is phase `first_phase + 1`.
    #[serde(default)]
    pub first_phase: u8,
}

impl CirclePlan {
    /// The plan for `seed` over `area`, its times scaled by `time_mult` (the CIRCLE SPEED); `land` says where a
    /// circle's centre may go (see [`next_circle`]).
    pub fn new(spec: &CircleSpec, area: &Area, time_mult: f32, seed: u64, land: &dyn Fn(Vec2) -> bool) -> Self {
        Self::from_start(spec, area, start_circle(area, spec.start_margin_m), time_mult, seed, land)
    }

    /// [`CirclePlan::new`] from a given start circle ([`fitted_start`]). With a fit, the first phases whose circle
    /// is not clearly smaller than the start are left out (`skip_within`), always keeping the last two: a small
    /// lobby's match is shorter as well as smaller. The phases keep their numbers and their damage.
    pub fn from_start(
        spec: &CircleSpec,
        area: &Area,
        start: Circle,
        time_mult: f32,
        seed: u64,
        land: &dyn Fn(Vec2) -> bool,
    ) -> Self {
        let mut rng = SplitMix::from_parts(&[seed, 0x4349_5243_4c45]);
        let mut circles = vec![start];
        let m = if time_mult.is_finite() && time_mult > 0.0 { time_mult } else { 1.0 };
        let skip = spec.fit.map_or(0, |f| {
            let keep_from = spec.phases.len().saturating_sub(2);
            spec.phases.iter().take(keep_from).take_while(|p| p.radius_m >= start.radius * f.skip_within).count()
        });
        let mut phases = Vec::with_capacity(spec.phases.len() - skip);
        for p in &spec.phases[skip..] {
            let prev = *circles.last().expect("the start circle");
            circles.push(next_circle(&prev, p.radius_m, area, &mut rng, land));
            phases.push(PhaseSpec { wait_s: p.wait_s * m, shrink_s: p.shrink_s * m, ..*p });
        }
        Self { circles, phases, first_phase: skip as u8 }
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
            let phase = self.first_phase + (i + 1) as u8;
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
            phase: self.first_phase + self.phases.len() as u8,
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

    /// The start circle fits the lobby: the same ground per robot, no less than the least, the whole map for a big
    /// lobby or without a fit; around one of the anchors, its centre on the area; the same for the same seed.
    #[test]
    fn the_start_circle_fits_the_lobby() {
        let f = RoyaleFile::embedded();
        let fit = f.circle.fit.expect("battle_royale.ron fits the start circle");
        let a = area();
        let whole = start_circle(&a, f.circle.start_margin_m);
        let anchors = [Vec2::new(350.0, -650.0), Vec2::new(850.0, -370.0), Vec2::new(1150.0, -840.0)];
        let land = |_: Vec2| true;
        let eight = fitted_start(&a, &f.circle, 8, 1, &anchors, &land);
        assert!((eight.radius - fit.per_robot_radius_m * 8f32.sqrt()).abs() < 0.01, "{}", eight.radius);
        assert!(eight.radius < whole.radius * 0.5 && a.contains(eight.centre));
        assert!(
            anchors.iter().any(|p| eight.centre.distance(*p) <= eight.radius * 0.36),
            "around some loot: {eight:?}"
        );
        assert_eq!(fitted_start(&a, &f.circle, 2, 1, &anchors, &land).radius, fit.min_radius_m, "never less");
        assert_eq!(fitted_start(&a, &f.circle, 1, 1, &anchors, &land).radius, fit.min_radius_m);
        let sixteen = fitted_start(&a, &f.circle, 16, 1, &anchors, &land);
        assert!(sixteen.radius > eight.radius && sixteen.radius < whole.radius);
        assert_eq!(fitted_start(&a, &f.circle, 60, 1, &anchors, &land), whole, "a full map for a big lobby");
        let mut none = f.circle.clone();
        none.fit = None;
        assert_eq!(fitted_start(&a, &none, 8, 1, &anchors, &land), whole, "no fit: the whole map");
        assert_eq!(eight, fitted_start(&a, &f.circle, 8, 1, &anchors, &land), "the same for the same seed");
        let centres: std::collections::HashSet<(i32, i32)> = (0..40)
            .map(|seed| fitted_start(&a, &f.circle, 8, seed, &anchors, &land).centre)
            .map(|c| (c.x as i32, c.y as i32))
            .collect();
        assert!(centres.len() > 20, "a different part of the map each match");
        // Without anchors, anywhere on the area; never where `land` refuses while it allows somewhere.
        let east = |p: Vec2| p.x > 650.0;
        for seed in 0..20 {
            let c = fitted_start(&a, &f.circle, 8, seed, &[], &east);
            assert!(a.contains(c.centre) && c.centre.x > 650.0, "{c:?}");
        }
        // A point is kept inside a circle by a margin.
        let c = Circle::new(Vec2::new(100.0, -100.0), 50.0);
        assert_eq!(c.clamp(Vec2::new(110.0, -100.0), 10.0), Vec2::new(110.0, -100.0));
        assert!((c.clamp(Vec2::new(400.0, -100.0), 10.0) - Vec2::new(140.0, -100.0)).length() < 1e-4);
        assert_eq!(c.clamp(Vec2::new(400.0, -100.0), 80.0), c.centre);
    }

    /// A match from a fitted start leaves out the first phases that would not shrink it for real, keeps the phases'
    /// numbers and damage, is shorter, and every circle still sits inside the one before; a big lobby's is as before.
    #[test]
    fn a_small_lobby_starts_at_a_later_phase() {
        let f = RoyaleFile::embedded();
        let a = area();
        let land = |_: Vec2| true;
        let anchors = [Vec2::new(350.0, -650.0)];
        let full = CirclePlan::new(&f.circle, &a, 1.0, 7, &land);
        assert_eq!((full.first_phase, full.phases.len()), (0, 6), "the whole map plays all six phases");
        let start = fitted_start(&a, &f.circle, 8, 7, &anchors, &land);
        let p = CirclePlan::from_start(&f.circle, &a, start, 1.0, 7, &land);
        assert_eq!(p.circles[0], start);
        assert_eq!(p.first_phase, 1, "8 robots: phase 1's 520 m is no smaller than the start");
        assert_eq!(p.phases.len(), 5);
        assert_eq!(p.circles.len(), 6);
        let first = p.at(0.0);
        assert_eq!((first.phase, first.stage), (2, CircleStage::Wait));
        assert_eq!(first.damage_per_s, f.circle.phases[1].damage_per_s, "phase 2's damage");
        assert!(first.next.is_some_and(|n| n.radius == f.circle.phases[1].radius_m));
        assert!(p.total_s() < full.total_s() - 100.0, "shorter: {} vs {}", p.total_s(), full.total_s());
        for w in p.circles.windows(2) {
            assert!(w[1].inside(&w[0], 0.01), "{:?} inside {:?}", w[1], w[0]);
        }
        let end = p.at(p.total_s() + 5.0);
        assert_eq!((end.phase, end.stage), (6, CircleStage::Closed), "the phases keep their numbers");
        // Two robots start two phases in; the last two phases always play.
        let two = fitted_start(&a, &f.circle, 2, 7, &anchors, &land);
        let p2 = CirclePlan::from_start(&f.circle, &a, two, 1.0, 7, &land);
        assert_eq!(p2.first_phase, 2);
        let tiny = CirclePlan::from_start(&f.circle, &a, Circle::new(two.centre, 20.0), 1.0, 7, &land);
        assert_eq!((tiny.first_phase, tiny.phases.len()), (4, 2));
        // Without a fit nothing is left out, whatever the start.
        let mut none = f.circle.clone();
        none.fit = None;
        assert_eq!(CirclePlan::from_start(&none, &a, two, 1.0, 7, &land).first_phase, 0);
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
