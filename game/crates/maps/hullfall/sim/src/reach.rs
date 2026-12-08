//! Reachability over the whole map: a walk graph on a 1 m grid (every walkable floor in each column, joined to its
//! neighbours' floors when a player-sized box can pass between them), flooded from the first spawn. Every spawn and
//! every extract must be in it, so a raid can start anywhere and end at any extract on foot. Also the fill's checks.

use super::data::HullfallData;
use super::fill;
use super::geom::bevy;
use super::layout::AREA;
use super::*;
use glam::Vec3;
use std::collections::{HashMap, HashSet, VecDeque};

/// Bevy to design.
fn design(p: Vec3) -> Vec3 {
    Vec3::new(p.x, -p.z, p.y)
}

struct Walk<'a> {
    w: &'a CollisionWorld,
    cols: HashMap<(i32, i32), Vec<f32>>,
}

impl Walk<'_> {
    /// Whether a player stands at design `(x, y)` on a floor at `h`: a box 0.56 wide from 0.35 to 1.85 over it is clear.
    fn stands(&self, x: f32, y: f32, h: f32) -> bool {
        let c = bevy(Vec3::new(x, y, h + 1.1));
        let t = self.w.trace_box(c, c + Vec3::Y * 0.02, Vec3::new(0.28, 0.75, 0.28));
        !t.start_solid
    }

    /// The walkable floors (design z) in column `(i, j)` (its middle), top down.
    fn floors(&mut self, i: i32, j: i32) -> Vec<f32> {
        if let Some(v) = self.cols.get(&(i, j)) {
            return v.clone();
        }
        let (x, y) = (i as f32 + 0.5, j as f32 + 0.5);
        let half = Vec3::new(0.25, 0.05, 0.25);
        let mut out = Vec::new();
        let mut top = 62.0;
        for _ in 0..40 {
            if top < -44.0 || out.len() >= 6 {
                break;
            }
            let t = self.w.trace_box(bevy(Vec3::new(x, y, top)), bevy(Vec3::new(x, y, -45.0)), half);
            if t.start_solid {
                top -= 0.5;
                continue;
            }
            if !t.hit() {
                break;
            }
            let h = t.end.y - half.y;
            if t.normal.y > 0.69 && self.stands(x, y, h) {
                out.push(h);
            }
            top = h - 0.3;
        }
        self.cols.insert((i, j), out.clone());
        out
    }

    /// Whether a player passes from the floor `ha` of column `a` to the floor `hb` of column `b` (neighbours).
    fn passes(&self, a: (i32, i32), ha: f32, b: (i32, i32), hb: f32) -> bool {
        if (ha - hb).abs() > 1.05 {
            return false;
        }
        let p = |c: (i32, i32), h: f32| bevy(Vec3::new(c.0 as f32 + 0.5, c.1 as f32 + 0.5, h + 1.1));
        let t = self.w.trace_box(p(a, ha), p(b, hb), Vec3::new(0.25, 0.7, 0.25));
        !t.hit() && !t.start_solid
    }
}

/// The flood from `from` (design): every node (column, floor) reached.
fn flood(l: &Level, from: Vec3) -> HashMap<(i32, i32), Vec<f32>> {
    let mut walk = Walk { w: &l.world, cols: HashMap::new() };
    let col = |p: Vec3| (p.x.floor() as i32, p.y.floor() as i32);
    let start = col(from);
    let floors = walk.floors(start.0, start.1);
    let k = (0..floors.len())
        .min_by(|&a, &b| (floors[a] - from.z).abs().total_cmp(&(floors[b] - from.z).abs()))
        .expect("a floor under the first spawn");
    let mut seen: HashSet<(i32, i32, usize)> = HashSet::new();
    let mut q = VecDeque::new();
    seen.insert((start.0, start.1, k));
    q.push_back((start.0, start.1, k));
    let (x0, y0, x1, y1) = AREA;
    while let Some((i, j, k)) = q.pop_front() {
        let h = walk.cols[&(i, j)][k];
        for (di, dj) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
            let (ni, nj) = (i + di, j + dj);
            if (ni as f32) < x0 || (nj as f32) < y0 || ni as f32 >= x1 || nj as f32 >= y1 {
                continue;
            }
            let nf = walk.floors(ni, nj);
            for (nk, &nh) in nf.iter().enumerate() {
                if !seen.contains(&(ni, nj, nk)) && walk.passes((i, j), h, (ni, nj), nh) {
                    seen.insert((ni, nj, nk));
                    q.push_back((ni, nj, nk));
                }
            }
        }
    }
    let mut out: HashMap<(i32, i32), Vec<f32>> = HashMap::new();
    for (i, j, k) in seen {
        out.entry((i, j)).or_default().push(walk.cols[&(i, j)][k]);
    }
    out
}

/// Whether the flood reached a floor within `r` (horizontally) and 1.5 m (up or down) of design point `p`.
fn reached(map: &HashMap<(i32, i32), Vec<f32>>, p: Vec3, r: f32) -> bool {
    let n = r.ceil() as i32 + 1;
    let (ci, cj) = (p.x.floor() as i32, p.y.floor() as i32);
    (-n..=n).any(|di| {
        (-n..=n).any(|dj| {
            let c = (ci + di, cj + dj);
            let mid = glam::Vec2::new(c.0 as f32 + 0.5, c.1 as f32 + 0.5);
            mid.distance(p.truncate()) <= r && map.get(&c).is_some_and(|hs| hs.iter().any(|h| (h - p.z).abs() < 1.5))
        })
    })
}

#[test]
#[cfg_attr(not(feature = "slow-tests"), ignore = "slow: cargo test -p vetf_map_hullfall --features slow-tests")]
fn every_extract_can_be_reached_from_every_spawn() {
    let l = build().expect("hullfall builds");
    let spawns: Vec<Vec3> = raid::spawns().iter().map(|s| design(s.pos)).collect();
    let started = std::time::Instant::now();
    let map = flood(&l, spawns[0]);
    eprintln!("the walk graph: {} columns reached in {:.1} s", map.len(), started.elapsed().as_secs_f32());
    for (i, s) in spawns.iter().enumerate() {
        assert!(reached(&map, *s, 1.5), "spawn {i} at {s} is cut off from spawn 0");
    }
    for e in &HullfallData::get().extracts {
        let p = raid::extract_at(&e.id).unwrap_or_else(|| panic!("{} has a place", e.id));
        assert!(reached(&map, p, e.radius_m.max(2.0)), "extract {} ({}) at {p} cannot be reached", e.id, e.name);
    }
}

#[test]
fn the_fill_is_valid_builder_pieces_in_known_paints() {
    let fill = &HullfallData::get().fill;
    assert!(fill.len() >= 40, "the fill has {} pieces", fill.len());
    let mut ids = HashSet::new();
    for p in fill {
        p.validate().unwrap_or_else(|e| panic!("{e:?}"));
        assert!(ids.insert(p.id.as_str()), "{} twice", p.id);
        assert!(fill::role_of(&p.paint).is_some(), "{}: paint {} is not in the builder palette", p.id, p.paint);
        assert!(p.collides, "{}: the fill is cover, so it collides", p.id);
        let (x, y) = (p.position[0] as f32, p.position[1] as f32);
        let (x0, y0, x1, y1) = AREA;
        assert!(x > x0 && x < x1 && y > y0 && y < y1, "{} is off the map", p.id);
        // sat on the ground (its pivot within a metre under to 0.2 over the ground there)
        let g = terrain::ground(x, y);
        let z = p.position[2] as f32;
        assert!(z <= g + 0.2 && z >= g - 1.5, "{}: its bottom {z} against the ground {g}", p.id);
        let mut out = Vec::new();
        fill::solids_of(p, &mut out);
        assert!(!out.is_empty(), "{} makes no solid", p.id);
    }
}

#[test]
fn no_spawn_stands_in_the_fill() {
    let mut out = Vec::new();
    fill::pieces(&mut out);
    let mut w = CollisionWorld::default();
    for p in &out {
        w.push(p.brush());
    }
    for s in raid::spawns() {
        let c = s.pos + Vec3::Y * 1.0;
        let t = w.trace_box(c, c + Vec3::Y * 0.02, Vec3::new(1.5, 0.9, 1.5));
        assert!(!t.start_solid, "a fill piece stands on the spawn at {}", design(s.pos));
    }
}
