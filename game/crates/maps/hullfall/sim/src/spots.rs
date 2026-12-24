//! The small spots round the wreck: what people had built in the valley, what they have put up since, and what fell off
//! the ship. `assets/maps/hullfall/spots.py` draws one for every [`Busy::Small`] place of the plan and, by the same
//! calls, writes what of it is solid. Each stands on the flat pad the ground has for it, its front to the nearest road.
//!
//! The eight [`Busy::Middle`] places (`places.py`) come the same way, but as the map lies: their roads run through them.

use super::geom::Frame;
use super::kit::Piece;
use super::land::{ground, land};
use super::layout::river_dist;
use super::parts::{PartData, solids};
use glam::{Vec2, Vec3};
use serde::Deserialize;
use std::sync::OnceLock;

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct Spot {
    /// Its model's node is `Spot_<id>`.
    pub id: String,
    /// The place of the plan it is.
    pub name: String,
    pub part: PartData,
    /// One of the middle places: bigger, seen from further off.
    #[serde(skip)]
    pub big: bool,
}

macro_rules! written {
    ($file:literal) => {{
        #[cfg(not(test))]
        let text = include_str!(concat!("../../../../../assets/maps/hullfall/", $file));
        #[cfg(test)]
        let text =
            &std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../../assets/maps/hullfall/", $file))
                .expect($file);
        ron::Options::default()
            .with_default_extension(ron::extensions::Extensions::IMPLICIT_SOME)
            .from_str::<Vec<Spot>>(text)
            .expect($file)
    }};
}

/// Everything the scripts wrote, read once: the small spots, then the middle places.
pub fn spots() -> &'static [Spot] {
    static S: OnceLock<Vec<Spot>> = OnceLock::new();
    S.get_or_init(|| {
        let mut all = written!("spots.ron");
        all.extend(written!("places.ron").into_iter().map(|s| Spot { big: true, ..s }));
        all
    })
}

/// Where a road crosses the gorge: along the road, as high as its higher rim. None anywhere else.
fn over_the_gorge(at: Vec2) -> Option<Frame> {
    let l = land();
    if river_dist(&l.river, at).0 > 2.0 {
        return None;
    }
    let along = l.roads.iter().flat_map(|r| r.windows(2)).find(|w| river_dist(w, at).0 < 2.0).map(|w| w[1] - w[0])?;
    let u = along.normalize();
    let z = ground(at + u * 28.0).max(ground(at - u * 28.0)) + 0.04;
    Some(Frame { o: at.extend(z), u: u.extend(0.0), v: u.perp().extend(0.0), w: Vec3::Z })
}

/// Where a spot stands: its place's middle, its front (-y) to the nearest road; a bridge lies along its road.
pub fn frame(at: Vec2) -> Frame {
    if let Some(f) = over_the_gorge(at) {
        return f;
    }
    let road = land()
        .roads
        .iter()
        .map(|r| river_dist(r, at))
        .min_by(|a, b| a.0.total_cmp(&b.0))
        .map_or(at - Vec2::Y, |(_, p)| p);
    let v = (at - road).normalize_or(Vec2::Y);
    let u = -v.perp();
    Frame { o: at.extend(ground(at)), u: u.extend(0.0), v: v.extend(0.0), w: Vec3::Z }
}

/// Every spot with its frame in the map.
pub fn placed() -> &'static [(&'static Spot, Frame)] {
    static P: OnceLock<Vec<(&'static Spot, Frame)>> = OnceLock::new();
    P.get_or_init(|| {
        let of = |p: &super::land::Place| {
            let s = spots().iter().find(|s| s.name == p.name)?;
            let as_it_lies = Frame { o: p.at.extend(ground(p.at)), ..Frame::WORLD };
            Some((s, if s.big { as_it_lies } else { frame(p.at) }))
        };
        land().places.iter().filter_map(of).collect()
    })
}

/// What is solid of them all.
pub fn pieces(out: &mut Vec<Piece>) {
    for (s, f) in placed() {
        solids(&s.part, *f, out);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::foot::Foot;
    use crate::geom::bevy;
    use crate::land::Busy;
    use crate::movement::collision::CollisionWorld;
    use std::collections::{HashSet, VecDeque};

    #[test]
    fn every_small_and_middle_place_of_the_plan_is_drawn() {
        let drawn = |n: &str| spots().iter().any(|s| s.name == n);
        let to_do: Vec<_> = land().places.iter().filter(|p| p.kind != Busy::Hot && !drawn(&p.name)).collect();
        assert!(to_do.is_empty(), "not drawn: {to_do:?}");
        for s in spots() {
            assert!(land().places.iter().any(|p| p.name == s.name), "{} is not in the plan", s.name);
        }
    }

    #[test]
    fn a_spot_faces_its_road_and_stands_on_flat_ground() {
        for (s, f) in placed().iter().filter(|(s, _)| !s.big) {
            assert!((f.u.cross(f.v) - Vec3::Z).length() < 1e-4, "{} is mirrored", s.id);
            if super::over_the_gorge(f.o.truncate()).is_some() {
                continue;
            }
            for i in 0..16 {
                let p = f.p(Vec3::new(7.0, 0.0, 0.0).rotate_z(i as f32 * 0.3927));
                let off = ground(p.truncate()) - f.o.z;
                assert!(off.abs() < 0.6, "{}: the ground is {off} off at {p}", s.name);
            }
        }
    }

    /// Everybody can walk in from the front to whatever there is to search, in every spot.
    #[test]
    fn every_box_of_a_spot_can_be_walked_to() {
        // a bridge from its own deck: there is nothing but the gorge in front of it
        let walked = |s: &Spot| match s.name.ends_with(" bridge") {
            true => out_of_reach(s, 36, Vec2::Y),
            false => out_of_reach(s, 11, Vec2::new(0.0, -10.0)),
        };
        let cut: Vec<_> = spots().iter().filter(|s| !s.big).flat_map(walked).collect();
        assert!(cut.is_empty(), "out of reach:\n{}", cut.join("\n"));
    }

    /// The same in the middle places, from a spot on the road through each (or beside it).
    #[test]
    fn every_box_of_a_middle_place_can_be_walked_to() {
        let from = |id: &str| match id {
            // the crater's floor, clear of the hull in its middle
            "listener" => Vec2::new(0.0, -10.0),
            "sawmill" => Vec2::new(8.0, 14.0),
            "dam" => Vec2::new(-18.0, -20.0),
            _ => Vec2::ZERO,
        };
        let cut: Vec<_> = std::thread::scope(|t| {
            let big = spots().iter().filter(|s| s.big);
            let runs: Vec<_> = big.map(|s| t.spawn(move || out_of_reach(s, 54, from(&s.id)))).collect();
            runs.into_iter().flat_map(|r| r.join().unwrap()).collect()
        });
        assert!(cut.is_empty(), "out of reach:\n{}", cut.join("\n"));
    }

    /// What there is to search in `s` that nobody can walk to from `from`, staying within `reach` of its middle.
    fn out_of_reach(s: &Spot, reach: i32, from: Vec2) -> Vec<String> {
        const CELL: f32 = 0.25;
        let mut cut = Vec::new();
        {
            let mut ps = Vec::new();
            solids(&s.part, Frame::WORLD, &mut ps);
            let mut w = CollisionWorld::default();
            ps.iter().for_each(|p| w.push(p.brush()));
            w.build_index();
            let mid = |c: (i32, i32)| (c.0 as f32 * CELL, c.1 as f32 * CELL);
            // in the column's middle, or a hand's width beside it: a doorway is little wider than a player
            let beside = |(dx, dy): (f32, f32), c: (i32, i32)| {
                let (x, y) = mid(c);
                let (x, y) = (x + dx, y + dy);
                let (mut out, mut top) = (vec![], if s.big { 14.0 } else { 16.0 });
                while top > -0.2 {
                    let t =
                        w.trace_box(bevy(Vec3::new(x, y, top)), bevy(Vec3::new(x, y, 0.0)), Vec3::new(0.2, 0.05, 0.2));
                    if t.start_solid {
                        top -= 0.3;
                        continue;
                    }
                    let h = if t.hit() { t.end.y - 0.05 } else { 0.0 };
                    let c = bevy(Vec3::new(x, y, h + 1.1));
                    let stands = !w.trace_box(c, c + Vec3::Y * 0.02, Vec3::new(0.28, 0.75, 0.28)).start_solid;
                    if stands && (!t.hit() || t.normal.y > 0.69) {
                        out.push(h);
                    }
                    if !t.hit() {
                        break;
                    }
                    top = h - 0.3;
                }
                out
            };
            let floors = |c: (i32, i32)| {
                let mut out = beside((0.0, 0.0), c);
                for d in [(0.1, 0.0), (-0.1, 0.0), (0.0, 0.1), (0.0, -0.1)] {
                    for h in beside(d, c) {
                        if !out.iter().any(|o: &f32| (o - h).abs() < 0.2) {
                            out.push(h);
                        }
                    }
                }
                out
            };
            let key = |c: (i32, i32), h: f32| (c.0, c.1, (h * 20.0).round() as i32);
            let start = ((from.x / CELL) as i32, (from.y / CELL) as i32);
            let mut seen = HashSet::from([key(start, 0.0)]);
            let mut q = VecDeque::from([(start, 0.0f32)]);
            let mut walked = vec![];
            let mut cols = std::collections::HashMap::new();
            while let Some((c, h)) = q.pop_front() {
                walked.push(mid(c).into_vec(h));
                for d in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                    let n = (c.0 + d.0, c.1 + d.1);
                    if n.0.abs().max(n.1.abs()) > reach * 4 {
                        continue;
                    }
                    for &nh in cols.entry(n).or_insert_with(|| floors(n)).iter() {
                        // a step or a jump up, a drop down
                        if !(-4.0..0.95).contains(&(nh - h)) || !seen.insert(key(n, nh)) {
                            continue;
                        }
                        q.push_back((n, nh));
                    }
                }
            }
            for f in s.part.loot.iter().filter(|f| !f.lies()) {
                let at = f.at.truncate() + Vec2::from_angle(f.yaw_deg.to_radians()) * 0.5;
                // within F's reach, its front in sight
                let front = f.at + Vec2::from_angle(f.yaw_deg.to_radians()).extend(0.0) * 0.2;
                let opens = |p: &Vec3| {
                    p.truncate().distance(at) < 1.6 && p.z < f.at.z + 0.15 && p.z > f.at.z - 1.6 && {
                        let t = w.trace_box(bevy(*p + Vec3::Z * 1.55), bevy(front), Vec3::splat(0.02));
                        !t.start_solid && t.end.distance(bevy(front)) < 0.35
                    }
                };
                // through a doorway or up a stair that this grid is too coarse for
                let foot = Foot { w: &w, top: 16.0, low: 0.0, ground: true };
                if !walked.iter().any(opens) && !foot.walk(walked.iter().copied(), f.at, 9.0).iter().any(opens) {
                    cut.push(format!("{}: {} at {} facing {}", s.id, f.kind, f.at, f.yaw_deg));
                }
            }
        }
        cut
    }

    trait Up {
        fn into_vec(self, h: f32) -> Vec3;
    }

    impl Up for (f32, f32) {
        fn into_vec(self, h: f32) -> Vec3 {
            Vec3::new(self.0, self.1, h)
        }
    }
}
