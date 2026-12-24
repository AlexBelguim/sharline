//! Tests only: a player on foot in a small stretch of a place, step by step on a fine grid. The tests' coarse walks run
//! over a whole deck or village; this takes the last metres to a box they did not get to, through a doorway or up a
//! stair little wider than a player.

use crate::geom::bevy;
use crate::movement::collision::CollisionWorld;
use glam::{Vec2, Vec3};
use std::collections::{HashMap, HashSet, VecDeque};

/// The grid.
const CELL: f32 = 0.07;
/// Half a player's width.
const HALF: f32 = 0.31;
/// How far a jump carries over a gap or off a ledge.
const HOP: f32 = 0.6;

pub struct Foot<'a> {
    pub w: &'a CollisionWorld,
    /// The highest floor there may be, and the lowest.
    pub top: f32,
    pub low: f32,
    /// Whether the lowest is open ground, not a pit.
    pub ground: bool,
}

impl Foot<'_> {
    fn stands(&self, p: Vec3) -> bool {
        [(1.1, 0.75), (0.85, 0.48)].iter().any(|&(up, half)| {
            let c = bevy(p + Vec3::Z * up);
            !self.w.trace_box(c, c + Vec3::Y * 0.02, Vec3::new(HALF, half, HALF)).start_solid
        })
    }

    fn floors(&self, at: Vec2) -> Vec<f32> {
        let (mut out, mut top) = (Vec::new(), self.top);
        while top > self.low + 0.03 {
            let (a, b) = (bevy(at.extend(top)), bevy(at.extend(self.low)));
            let t = self.w.trace_box(a, b, Vec3::new(0.2, 0.02, 0.2));
            if t.start_solid {
                top -= 0.1;
                continue;
            }
            if !t.hit() && !self.ground {
                break;
            }
            let h = if t.hit() { t.end.y - 0.02 } else { self.low };
            if self.stands(at.extend(h)) && (!t.hit() || t.normal.y > 0.69) {
                out.push(h);
            }
            if !t.hit() {
                break;
            }
            // always further down, also where it met something from below
            top = (h - 0.1).min(top - 0.1);
        }
        out
    }

    /// Where somebody gets to from `from` within `r` of `mid`, both ways and up and down.
    pub fn walk(&self, from: impl IntoIterator<Item = Vec3>, mid: Vec3, r: f32) -> Vec<Vec3> {
        let near = Foot { top: self.top.min(mid.z + r), low: if self.ground { self.low } else { mid.z - r }, ..*self };
        let at = |c: (i32, i32)| Vec2::new(c.0 as f32, c.1 as f32) * CELL;
        let key = |c: (i32, i32), h: f32| (c.0, c.1, (h * 20.0).round() as i32);
        let mut cols: HashMap<(i32, i32), Vec<f32>> = HashMap::new();
        let (mut seen, mut q, mut out) = (HashSet::new(), VecDeque::new(), Vec::new());
        for p in from.into_iter().filter(|p| p.truncate().distance(mid.truncate()) < r) {
            let c = ((p.x / CELL).round() as i32, (p.y / CELL).round() as i32);
            for &h in cols.entry(c).or_insert_with(|| near.floors(at(c))).iter() {
                if (h - p.z).abs() < 0.2 && seen.insert(key(c, h)) {
                    q.push_back((c, h));
                }
            }
        }
        while let Some((c, h)) = q.pop_front() {
            out.push(at(c).extend(h));
            for far in 1..=(HOP / CELL) as i32 {
                for d in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                    let n = (c.0 + d.0 * far, c.1 + d.1 * far);
                    if at(n).distance(mid.truncate()) > r {
                        continue;
                    }
                    for nh in cols.entry(n).or_insert_with(|| near.floors(at(n))).clone() {
                        let up = nh - h;
                        // a step onto the next square; further only as a jump up (1 m) or a drop, through clear air
                        let ok = match up {
                            _ if seen.contains(&key(n, nh)) => false,
                            _ if up.abs() <= 0.45 => far == 1,
                            _ if up > 0.0 => up < 1.0 && near.stands(at(c).extend(nh)),
                            _ => up > -4.0 && near.stands(at(n).extend(h)),
                        };
                        if ok {
                            seen.insert(key(n, nh));
                            q.push_back((n, nh));
                        }
                    }
                }
            }
        }
        out
    }
}
