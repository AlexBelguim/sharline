//! Where a battle royale bot goes, and how it gets there (DIRECTION_LOG 40: bots that "move and a bit smarter"). The
//! aiming and shooting are the test bot's ([`crate::bot`]); this is the legs:
//!
//! - **What it wants** ([`Roam::decide`]), in this order: back inside the circle when it stands outside it (or outside
//!   the next one when the shrink is near); then a few loot places, the nearest first, inside the circle it heads
//!   for; then a wander about the middle of that circle.
//! - **How it gets there**: a path over the walkable grid ([`NavGrid::path`]), walked waypoint by waypoint, sprinting
//!   on the long legs; a new path every few seconds and whenever the goal changes.
//! - **Stuck** (it barely moved for a moment): it jumps; still stuck, it steps aside to a random open spot nearby
//!   and paths again from there.
//!
//! Engine-free and deterministic for a seed: the host drives one per bot (`val_etf::royale::bots`).

use super::CircleStage;
use super::circle::{Circle, CircleNow};
use super::nav::{NavGrid, NavSpec};
use crate::rng::SplitMix;
use glam::{Vec2, Vec3};
use serde::{Deserialize, Serialize};

/// `battle_royale.ron` `bots`: how the bots roam.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BotsSpec {
    pub nav: NavSpec,
    /// How many loot places a bot visits before it only follows the circle (min, max; rolled per bot).
    pub loot_visits: (u8, u8),
    /// It heads for loot places within this far.
    pub loot_search_m: f32,
    /// Seconds it stays at a loot place (looting).
    pub loot_dwell_s: f32,
    /// How far inside a circle it aims.
    pub circle_margin_m: f32,
    /// It leaves for the next circle this long before the shrink starts.
    pub rotate_early_s: f32,
    /// Seconds between new paths.
    pub repath_s: f32,
    /// A waypoint counts as reached this close (m).
    pub arrive_m: f32,
    /// Moving less than `stuck_m` in this long is stuck.
    pub stuck_s: f32,
    pub stuck_m: f32,
    /// Most cells one path search may look at.
    pub path_budget: u32,
    /// In a fight it keeps about this far from its target, strafing, and changes side every `strafe_s`.
    pub fight_range_m: f32,
    pub strafe_s: f32,
    /// A bot picks its landing this far (at most, each way) from a random loot spot.
    pub land_near_loot_m: f32,
    /// What a bot finds at its loot places, by visit (the first visit's, the second's, ...; the last repeats).
    pub finds: Vec<BotFind>,
}

/// What a bot takes from a loot place (bots draw from these, not from the players' boxes).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BotFind {
    /// A main gun from `bots.ron` `guns` (the bot's own in turn), with this many magazines.
    #[serde(default)]
    pub gun_mags: u8,
    /// It fits a shield tank of this grade, full, if its own is worse (0: none here).
    #[serde(default)]
    pub tank: u8,
    /// Healing items it picks up: (`items.ron` id, count).
    #[serde(default)]
    pub heals: Vec<(String, u8)>,
}

impl BotsSpec {
    pub fn validate(&self) -> Result<(), String> {
        self.nav.validate()?;
        let pos = |x: f32| x.is_finite() && x > 0.0;
        let ok = self.loot_visits.0 <= self.loot_visits.1
            && pos(self.loot_search_m)
            && self.loot_dwell_s >= 0.0
            && self.circle_margin_m >= 0.0
            && self.rotate_early_s >= 0.0
            && pos(self.repath_s)
            && pos(self.arrive_m)
            && pos(self.stuck_s)
            && pos(self.stuck_m)
            && self.path_budget >= 1000
            && pos(self.fight_range_m)
            && pos(self.strafe_s);
        if ok {
            Ok(())
        } else {
            Err("battle_royale.ron bots: positive times and distances, loot_visits (min <= max)".into())
        }
    }

    /// What the `n`th visit (1-based) to a loot place gives.
    pub fn find(&self, n: u32) -> Option<&BotFind> {
        self.finds.get((n.max(1) as usize - 1).min(self.finds.len().saturating_sub(1)))
    }
}

/// What a bot is after.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Intent {
    /// Into the circle.
    Circle,
    /// Loot place `i` (an index into the loot places).
    Loot(usize),
    /// About the middle of the circle.
    Wander,
}

/// This tick's legs: the way to walk (across the ground, unit or zero) and the buttons.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Steer {
    pub dir: Vec3,
    pub jump: bool,
    pub sprint: bool,
    /// It just reached loot place `i` (it takes its find now).
    pub looted: Option<usize>,
}

/// One bot's legs between ticks.
#[derive(Debug, Clone)]
pub struct Roam {
    pub intent: Option<Intent>,
    pub goal: Option<Vec3>,
    pub path: Vec<Vec3>,
    pub next: usize,
    repath_in: f32,
    dwell_s: f32,
    pub visited: Vec<usize>,
    pub visits_wanted: u8,
    stuck_for: f32,
    stuck_from: Vec3,
    stuck_hits: u32,
    /// A step aside while stuck: walk here first.
    detour: Option<Vec3>,
    rng: SplitMix,
}

/// The circle a bot heads for: the next one once the shrink is near (or on), else the one now.
pub fn heading_circle(c: &CircleNow, rotate_early_s: f32) -> Circle {
    match (c.next, c.stage) {
        (Some(next), CircleStage::Shrink) => next,
        (Some(next), CircleStage::Wait) if c.left_s <= rotate_early_s => next,
        _ => c.now,
    }
}

/// A point `margin` inside `circle` on the side nearest `p` (its centre when it is smaller than the margin).
pub fn inside_point(circle: &Circle, p: Vec2, margin: f32) -> Vec2 {
    let room = circle.radius - margin;
    if room <= 0.0 {
        return circle.centre;
    }
    let d = p - circle.centre;
    if d.length() <= room {
        return p;
    }
    circle.centre + d.normalize_or(Vec2::X) * room
}

fn flat(p: Vec3) -> Vec2 {
    Vec2::new(p.x, p.z)
}

impl Roam {
    pub fn new(spec: &BotsSpec, seed: u64) -> Self {
        let mut rng = SplitMix::from_parts(&[seed, 0x524f_414d]);
        let (lo, hi) = spec.loot_visits;
        let visits_wanted = lo + (rng.next_u64() % (hi.saturating_sub(lo) as u64 + 1)) as u8;
        Self {
            intent: None,
            goal: None,
            path: Vec::new(),
            next: 0,
            repath_in: 0.0,
            dwell_s: 0.0,
            visited: Vec::new(),
            visits_wanted,
            stuck_for: 0.0,
            stuck_from: Vec3::ZERO,
            stuck_hits: 0,
            detour: None,
            rng,
        }
    }

    /// Standing outside the circle now: the circle comes before any fight.
    pub fn urgent(c: &CircleNow, pos: Vec3) -> bool {
        !c.now.contains(flat(pos))
    }

    /// What it wants now, and where that is. `loot` holds the loot places; `island` keeps goals to where it can walk.
    pub fn decide(
        &mut self,
        spec: &BotsSpec,
        nav: &NavGrid,
        loot: &[Vec3],
        c: &CircleNow,
        pos: Vec3,
    ) -> (Intent, Vec3) {
        let here = flat(pos);
        let target = heading_circle(c, spec.rotate_early_s);
        let island = Some(nav.island_at(pos)).filter(|k| *k != 0);
        let reachable = |p: Vec2| match island {
            Some(k) => nav.index_of(p).is_some_and(|i| nav.component(i) == k),
            None => true,
        };
        let safe = Circle::new(target.centre, (target.radius - spec.circle_margin_m).max(0.0));
        if !safe.contains(here) && target.radius > 0.0 {
            let to = inside_point(&target, here, spec.circle_margin_m * 1.25);
            let at = nav.nearest_open(to, 8, island).map_or(Vec3::new(to.x, pos.y, to.y), |i| nav.point(i));
            return (Intent::Circle, at);
        }
        if (self.visited.len() as u8) < self.visits_wanted {
            let best = loot
                .iter()
                .enumerate()
                .filter(|(i, _)| !self.visited.contains(i))
                .filter(|(_, p)| safe.contains(flat(**p)) && reachable(flat(**p)))
                .map(|(i, p)| (i, flat(*p).distance(here), *p))
                .filter(|(_, d, _)| *d <= spec.loot_search_m)
                .min_by(|a, b| a.1.total_cmp(&b.1));
            if let Some((i, _, p)) = best {
                return (Intent::Loot(i), p);
            }
        }
        // A wander about the middle of the circle.
        let r = safe.radius * 0.6 * self.rng.next_f32().sqrt();
        let a = self.rng.next_f32() * std::f32::consts::TAU;
        let to = safe.centre + Vec2::new(a.cos(), a.sin()) * r;
        let at = nav.nearest_open(to, 10, island).map_or(Vec3::new(to.x, pos.y, to.y), |i| nav.point(i));
        (Intent::Wander, at)
    }

    /// This tick's legs for a bot at `pos` (its feet).
    pub fn think(&mut self, spec: &BotsSpec, nav: &NavGrid, loot: &[Vec3], c: &CircleNow, pos: Vec3, dt: f32) -> Steer {
        let mut out = Steer::default();
        if self.dwell_s > 0.0 {
            self.dwell_s -= dt;
            // Looting: stands still unless the circle calls.
            if !Self::urgent(c, pos) {
                return out;
            }
            self.dwell_s = 0.0;
        }
        self.repath_in -= dt;
        let path_done = self.next >= self.path.len();
        if self.repath_in <= 0.0 || path_done || self.intent.is_none() {
            let (intent, goal) = self.decide(spec, nav, loot, c, pos);
            let moved = self.goal.is_none_or(|g| g.distance(goal) > spec.arrive_m) || Some(intent) != self.intent;
            if moved || self.repath_in <= 0.0 || path_done {
                let from = self.detour.unwrap_or(pos);
                self.path = nav.path(from, flat(goal), spec.path_budget as usize).unwrap_or_default();
                if let Some(d) = self.detour {
                    self.path.insert(0, d);
                }
                self.next = 0;
            }
            self.intent = Some(intent);
            self.goal = Some(goal);
            self.repath_in = spec.repath_s;
        }
        // Skip the waypoints already reached.
        while self.next < self.path.len() && flat(self.path[self.next]).distance(flat(pos)) <= spec.arrive_m {
            if self.detour.is_some_and(|d| d == self.path[self.next]) {
                self.detour = None;
            }
            self.next += 1;
        }
        let goal = self.goal.unwrap_or(pos);
        if self.next >= self.path.len() {
            // At the goal (or no way there).
            if flat(goal).distance(flat(pos)) <= spec.arrive_m * 2.0
                && let Some(Intent::Loot(i)) = self.intent
                && !self.visited.contains(&i)
            {
                self.visited.push(i);
                self.dwell_s = spec.loot_dwell_s;
                out.looted = Some(i);
            }
            self.intent = None;
            return out;
        }
        let wp = self.path[self.next];
        let to = Vec3::new(wp.x - pos.x, 0.0, wp.z - pos.z);
        out.dir = to.normalize_or_zero();
        let left: f32 = flat(goal).distance(flat(pos));
        out.sprint = left > 12.0;
        // Stuck: barely moved for a while.
        self.stuck_for += dt;
        if self.stuck_for >= spec.stuck_s {
            if flat(pos).distance(flat(self.stuck_from)) < spec.stuck_m {
                self.stuck_hits += 1;
                out.jump = true;
                if self.stuck_hits >= 3 {
                    // Step aside to a random open cell nearby, then path on from there.
                    let a = self.rng.next_f32() * std::f32::consts::TAU;
                    let to = flat(pos) + Vec2::new(a.cos(), a.sin()) * nav.cell * 3.0;
                    let island = Some(nav.island_at(pos)).filter(|k| *k != 0);
                    self.detour = nav.nearest_open(to, 3, island).map(|i| nav.point(i));
                    self.repath_in = 0.0;
                    self.stuck_hits = 0;
                }
            } else {
                self.stuck_hits = 0;
            }
            self.stuck_for = 0.0;
            self.stuck_from = pos;
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::movement::collision::{Brush, BrushKind, CollisionWorld, Heightfield, TerrainRef};
    use crate::royale::RoyaleFile;
    use crate::royale::circle::Area;
    use std::sync::Arc;

    fn spec() -> BotsSpec {
        let mut s = RoyaleFile::embedded().bots;
        s.nav.cell_m = 2.0;
        s
    }

    /// 160 x 160 m flat, a long wall across the middle with a gap at the north end.
    fn nav() -> NavGrid {
        let n = 161;
        let hf = Heightfield::new([0.0, 0.0], 1.0, n, n, vec![0.0; n * n], |_| false).unwrap();
        let mut w = CollisionWorld::default();
        w.terrain = Some(TerrainRef(Arc::new(hf)));
        w.push(Brush::cuboid(Vec3::new(79.5, -1.0, -160.0), Vec3::new(80.5, 4.0, -20.0), BrushKind::Solid));
        w.build_index();
        NavGrid::build(&w, &Area::new(Vec2::new(0.0, -160.0), Vec2::new(160.0, 0.0)), &spec().nav, &|_| false, 4)
    }

    fn circle(centre: Vec2, radius: f32, stage: CircleStage, left_s: f32, next: Option<Circle>) -> CircleNow {
        CircleNow { phase: 1, stage, left_s, now: Circle::new(centre, radius), next, damage_per_s: 5.0 }
    }

    /// Walk a point bot at `speed` along its steering until `done` or `secs` run out; the wall stops it (it never
    /// passes through).
    fn walk(r: &mut Roam, nav: &NavGrid, loot: &[Vec3], c: &CircleNow, mut pos: Vec3, secs: f32) -> (Vec3, Vec<usize>) {
        let s = spec();
        let dt = 0.05;
        let mut looted = Vec::new();
        for _ in 0..(secs / dt) as u32 {
            let st = r.think(&s, nav, loot, c, pos, dt);
            if let Some(i) = st.looted {
                looted.push(i);
            }
            let speed = if st.sprint { 7.0 } else { 4.5 };
            let next = pos + st.dir * speed * dt;
            let crosses = (pos.x - 80.0).signum() != (next.x - 80.0).signum() && next.z < -20.0;
            if !crosses {
                pos = next;
            }
        }
        (pos, looted)
    }

    /// Outside the circle a bot walks into it, round the wall; inside it goes for the loot within reach, nearest
    /// first, then wanders without leaving the circle.
    #[test]
    fn a_bot_walks_into_the_circle_and_loots_on_the_way() {
        let nav = nav();
        let s = spec();
        // The circle is east of the wall; the bot starts west of it.
        let c = circle(Vec2::new(120.0, -100.0), 35.0, CircleStage::Wait, 100.0, None);
        let mut r = Roam::new(&s, 7);
        r.visits_wanted = 2;
        let loot = [Vec3::new(125.0, 0.0, -95.0), Vec3::new(115.0, 0.0, -110.0), Vec3::new(20.0, 0.0, -20.0)];
        let start = Vec3::new(40.0, 0.0, -100.0);
        assert_eq!(r.decide(&s, &nav, &loot, &c, start).0, Intent::Circle, "outside the circle: in first");
        let (end, looted) = walk(&mut r, &nav, &loot, &c, start, 90.0);
        assert!(c.now.contains(Vec2::new(end.x, end.z)), "ended inside the circle at {end}");
        assert_eq!(looted.len(), 2, "two loot places: {looted:?}");
        assert!(!looted.contains(&2), "never the loot outside the circle");
        // Done looting: it wanders, inside.
        let (intent, at) = r.decide(&s, &nav, &loot, &c, end);
        assert_eq!(intent, Intent::Wander);
        assert!(c.now.contains(Vec2::new(at.x, at.z)));
    }

    /// The shrink coming (or on): it heads for the next circle; standing outside the circle now is urgent.
    #[test]
    fn a_bot_rotates_to_the_next_circle_before_the_shrink() {
        let nav = nav();
        let s = spec();
        let next = Circle::new(Vec2::new(30.0, -40.0), 20.0);
        let mut r = Roam::new(&s, 3);
        r.visits_wanted = 0;
        let far = circle(Vec2::new(80.0, -80.0), 75.0, CircleStage::Wait, s.rotate_early_s + 50.0, Some(next));
        let pos = Vec3::new(100.0, 0.0, -100.0);
        assert_eq!(r.decide(&s, &nav, &[], &far, pos).0, Intent::Wander, "time enough: stays");
        let soon = CircleNow { left_s: s.rotate_early_s - 1.0, ..far };
        let (intent, at) = r.decide(&s, &nav, &[], &soon, pos);
        assert_eq!(intent, Intent::Circle);
        assert!(next.contains(Vec2::new(at.x, at.z)), "into the next circle: {at}");
        assert!(Roam::urgent(&far, Vec3::new(159.0, 0.0, -1.0)) && !Roam::urgent(&far, pos));
        assert_eq!(heading_circle(&CircleNow { stage: CircleStage::Shrink, ..far }, 0.0), next);
        assert_eq!(inside_point(&Circle::new(Vec2::ZERO, 10.0), Vec2::new(30.0, 0.0), 2.0), Vec2::new(8.0, 0.0));
        assert_eq!(inside_point(&Circle::new(Vec2::ZERO, 1.0), Vec2::new(30.0, 0.0), 2.0), Vec2::ZERO);
    }

    /// Stuck against something the grid does not know about: it jumps, then steps aside and paths on.
    #[test]
    fn a_stuck_bot_jumps_then_steps_aside() {
        let nav = nav();
        let s = spec();
        let c = circle(Vec2::new(40.0, -100.0), 30.0, CircleStage::Wait, 100.0, None);
        let mut r = Roam::new(&s, 11);
        r.visits_wanted = 0;
        let pos = Vec3::new(40.0, 0.0, -20.0);
        let mut jumps = 0;
        for _ in 0..((s.stuck_s * 4.0) / 0.05) as u32 {
            if r.think(&s, &nav, &[], &c, pos, 0.05).jump {
                jumps += 1;
            }
        }
        assert!(jumps >= 2, "{jumps}");
        assert!(r.detour.is_some() || !r.path.is_empty(), "a step aside");
    }
}
