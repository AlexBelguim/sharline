//! SKYFOOT's ground relief (design/maps/tether_base/STORY_LAYOUT.md 4.1, 8, 12 "Terrain").
//!
//! The map's ground is flat slabs (the plateau at 0, the lower terrace at -14) except inside the `terrain` regions of
//! `plumb_line.ron` ([`super::data::Terrain`]), where it is one height field on a [`CELL`] grid: the named open zones
//! fold under two noise layers (so they have low ground to lie in), flats keep the relief off the roads, the pads, the
//! spawns and everything built, the Camp Wash cuts its 8 m channel from the bluff's foot down to the Rim, and the West
//! Road crosses the wash on a culvert, a 1.5 m hump in the road.
//!
//! Outside the regions the field is a hole and the slabs are the ground; [`layout`](super::layout) cuts the regions
//! out of the slabs, so the two meet edge to edge at the same height (the relief fades to nothing at a region's edge).
//! Over the culvert the field is a hole too: the bank over the pipe is [`culvert_banks`], boxes beside and over the
//! pipe, and the culvert itself (headwalls, pipe) is a kit piece in the dressing.
//!
//! [`height`] is the designed surface; [`field`] samples it into the collision height field, and the art meshes the
//! same samples, so what is drawn is what is stood on.

use super::data::{PlumbData, Terrain};
use crate::movement::collision::Heightfield;
use std::sync::OnceLock;

/// The field's sample spacing (m), its south-west sample and its size (the whole map, 1000 x 880 m).
pub const CELL: f32 = 2.0;
pub const ORIGIN: [f32; 2] = [0.0, 0.0];
pub const NX: usize = 501;
pub const NY: usize = 441;

fn t() -> &'static Terrain {
    &PlumbData::embedded().terrain
}

pub fn smoothstep(e0: f32, e1: f32, x: f32) -> f32 {
    let k = ((x - e0) / (e1 - e0)).clamp(0.0, 1.0);
    k * k * (3.0 - 2.0 * k)
}

/// Distance from `(x, y)` to a polyline, how far along it (m) the nearest point is, and its length.
pub fn along(line: &[(f32, f32)], x: f32, y: f32) -> (f32, f32, f32) {
    let (mut best, mut at, mut s) = (f32::INFINITY, 0.0, 0.0);
    for w in line.windows(2) {
        let ((x0, y0), (x1, y1)) = (w[0], w[1]);
        let (dx, dy) = (x1 - x0, y1 - y0);
        let len = (dx * dx + dy * dy).sqrt().max(1e-6);
        let k = (((x - x0) * dx + (y - y0) * dy) / (len * len)).clamp(0.0, 1.0);
        let d = (x - x0 - dx * k).hypot(y - y0 - dy * k);
        if d < best {
            best = d;
            at = s + k * len;
        }
        s += len;
    }
    (best, at, s)
}

/// How far inside the polygon `(x, y)` lies (0 outside it).
fn depth_inside(poly: &[(f32, f32)], x: f32, y: f32) -> f32 {
    let mut inside = false;
    let n = poly.len();
    for i in 0..n {
        let ((xi, yi), (xj, yj)) = (poly[i], poly[(i + n - 1) % n]);
        if (yi > y) != (yj > y) && x < (xj - xi) * (y - yi) / (yj - yi) + xi {
            inside = !inside;
        }
    }
    if !inside {
        return 0.0;
    }
    let mut closed = poly.to_vec();
    closed.push(poly[0]);
    along(&closed, x, y).0
}

fn in_rect(r: (f32, f32, f32, f32), x: f32, y: f32) -> bool {
    x >= r.0 && x <= r.2 && y >= r.1 && y <= r.3
}

fn rect_distance(r: (f32, f32, f32, f32), x: f32, y: f32) -> f32 {
    let dx = (r.0 - x).max(x - r.2).max(0.0);
    let dy = (r.1 - y).max(y - r.3).max(0.0);
    dx.hypot(dy)
}

/// The region `(x, y)` lies in (edges included): its base height.
pub fn region_z(x: f32, y: f32) -> Option<f32> {
    t().regions.iter().find(|r| in_rect(r.rect, x, y)).map(|r| r.z)
}

/// Whether the field is the ground at `(x, y)` (inside a region, outside the culvert's footprint).
pub fn is_field(x: f32, y: f32) -> bool {
    region_z(x, y).is_some() && !in_rect(culvert_rect(), x, y)
}

/// The culvert's footprint (x0, y0, x1, y1): the field's hole, the banks' boxes, the kit piece's box.
pub fn culvert_rect() -> (f32, f32, f32, f32) {
    let c = t().culvert;
    (c.x - c.length_m / 2.0, c.y - c.width_m / 2.0, c.x + c.length_m / 2.0, c.y + c.width_m / 2.0)
}

/// The wash's floor under the culvert (the culvert's base).
pub fn culvert_floor() -> f32 {
    let c = t().culvert;
    base_height(c.x, c.y)
}

/// The bank over the culvert's pipe (design x0, y0, x1, y1, z0, z1): a box each side of the pipe from the wash's
/// floor to the road, one over the pipe, and the pipe's bed (the wash's floor through it: the field is a hole there).
/// The kit culvert's headwalls close their ends.
pub fn culvert_banks() -> [(f32, f32, f32, f32, f32, f32); 4] {
    let c = t().culvert;
    let (x0, y0, x1, y1) = culvert_rect();
    let (floor, top) = (culvert_floor(), region_z(c.x, c.y).unwrap_or(0.0) + c.hump_m);
    let (p0, p1) = (c.x - c.r - c.pipe_wall_m, c.x + c.r + c.pipe_wall_m);
    [
        (x0, y0, p0, y1, floor, top),
        (p1, y0, x1, y1, floor, top),
        (p0, y0, p1, y1, floor + 2.0 * c.r + c.pipe_wall_m, top),
        (p0, y0, p1, y1, floor - 0.5, floor),
    ]
}

/// A lattice value in -1..1.
fn lattice(i: i32, j: i32, seed: u32) -> f32 {
    let mut h =
        (i as u32).wrapping_mul(0x8da6_b343) ^ (j as u32).wrapping_mul(0xd816_3841) ^ seed.wrapping_mul(0xcb1a_b31f);
    h ^= h >> 13;
    h = h.wrapping_mul(0x5bd1_e995);
    h ^= h >> 15;
    (h & 0xffff) as f32 / 32767.5 - 1.0
}

/// Smooth value noise in -1..1 with features `wl` metres across.
fn value_noise(x: f32, y: f32, wl: f32, seed: u32) -> f32 {
    let (u, v) = (x / wl, y / wl);
    let (i, j) = (u.floor() as i32, v.floor() as i32);
    let (fu, fv) = (u - i as f32, v - j as f32);
    let q = |f: f32| f * f * f * (f * (f * 6.0 - 15.0) + 10.0);
    let (a, b) = (q(fu), q(fv));
    let l = |di, dj| lattice(i + di, j + dj, seed);
    let bottom = l(0, 0) + (l(1, 0) - l(0, 0)) * a;
    let top = l(0, 1) + (l(1, 1) - l(0, 1)) * a;
    bottom + (top - bottom) * b
}

/// The boxes (x0, y0, x1, y1) of what stands on the field's ground and so needs it flat: the fill's pieces, the drop
/// zones' pods, the extracts, the nav graph's nodes (each grown by its margin).
fn built_flats() -> &'static Vec<(f32, f32, f32, f32)> {
    static FLATS: OnceLock<Vec<(f32, f32, f32, f32)>> = OnceLock::new();
    FLATS.get_or_init(|| {
        let d = PlumbData::embedded();
        let t = &d.terrain;
        let mut v = vec![];
        let near_ground = |x: f32, y: f32, z: f32| region_z(x, y).is_some_and(|b| z <= b + 0.5);
        for p in &d.fill.pieces {
            let [x, y, z] = p.position.map(|v| v as f32);
            let [dx, dy, _] = p.dimensions_m.map(|v| v as f32);
            let a = (p.yaw_deg as f32).to_radians();
            let (hx, hy) = (
                (dx * a.cos()).abs() / 2.0 + (dy * a.sin()).abs() / 2.0,
                (dx * a.sin()).abs() / 2.0 + (dy * a.cos()).abs() / 2.0,
            );
            let r = (x - hx, y - hy, x + hx, y + hy);
            let touches = t
                .regions
                .iter()
                .any(|g| r.0 <= g.rect.2 && r.2 >= g.rect.0 && r.1 <= g.rect.3 && r.3 >= g.rect.1 && z <= g.z + 0.5);
            if touches {
                let m = t.piece_flat_m;
                v.push((r.0 - m, r.1 - m, r.2 + m, r.3 + m));
            }
        }
        let mut points: Vec<(f32, f32, f32)> = vec![];
        for z in &super::features::DROP_ZONES {
            points.push((z.centre.x, z.centre.y, z.centre.z));
            points.extend(z.pods.iter().map(|p| (p.x, p.y, p.z)));
        }
        points.extend(super::features::EXTRACTS.iter().map(|e| (e.at.x, e.at.y, e.at.z)));
        points.extend(d.fill.nav.nodes.iter().map(|n| n.at));
        let m = t.point_flat_m;
        for (x, y, z) in points {
            if near_ground(x, y, z) {
                v.push((x - m, y - m, x + m, y + m));
            }
        }
        v
    })
}

/// How much of the relief stands at `(x, y)`: 0 on a flat, rising to 1 over `flat_margin_m` from it.
fn off_flat(t: &Terrain, x: f32, y: f32) -> f32 {
    let mut d = f32::INFINITY;
    for &r in t.flats.iter().chain(built_flats()) {
        d = d.min(rect_distance(r, x, y));
    }
    for l in &t.flat_lines {
        d = d.min((along(&l.points, x, y).0 - l.width_m / 2.0).max(0.0));
    }
    smoothstep(0.0, t.flat_margin_m, d)
}

/// How deep in the wash `(x, y)` lies (0 out of it, 1 on its floor at full depth).
pub fn wash_depth(x: f32, y: f32) -> f32 {
    let w = &t().wash;
    let (d, s, len) = along(&w.line, x, y);
    if d >= w.width_m / 2.0 {
        return 0.0;
    }
    let across = 1.0 - smoothstep(w.floor_m / 2.0, w.width_m / 2.0, d);
    let ends = smoothstep(0.0, w.taper_m, s) * smoothstep(0.0, w.taper_m, len - s);
    across * ends
}

/// The ground without the culvert's hump.
fn base_height(x: f32, y: f32) -> f32 {
    let t = t();
    let Some(base) = region_z(x, y) else { return 0.0 };
    let open =
        t.open_zones.iter().map(|z| smoothstep(0.0, t.edge_m, depth_inside(&z.outline, x, y))).fold(0.0, f32::max);
    let mut h = base;
    if open > 0.0 {
        let k = open * off_flat(t, x, y);
        if k > 0.0 {
            let n: f32 = t
                .noise
                .iter()
                .enumerate()
                .map(|(i, l)| l.amp_m * value_noise(x, y, l.wavelength_m, t.seed.wrapping_add(i as u32 * 101)))
                .sum();
            h += n * k;
        }
    }
    h - t.wash.depth_m * wash_depth(x, y)
}

/// The culvert's hump in the road at `(x, y)` (over the region's base): full over the culvert, down to nothing
/// `ramp_m` along the road each side; beside the culvert, the road's embankment falls away over 4 m. The pipe's two
/// mouths stay at the wash's floor.
fn hump(x: f32, y: f32) -> f32 {
    let c = t().culvert;
    let (dx, dy) = ((x - c.x).abs(), (y - c.y).abs());
    let (hl, hw) = (c.length_m / 2.0, c.width_m / 2.0);
    let a = 1.0 - smoothstep(hl, hl + c.ramp_m, dx);
    let b = if dx <= hl {
        // over the wash: square to the headwalls, and nothing in front of the pipe's mouths
        if dy > hw || (dy >= hw - 1e-3 && dx <= c.r + 1.0 + 1e-3) { 0.0 } else { 1.0 }
    } else {
        1.0 - smoothstep(hw, hw + 4.0, dy)
    };
    c.hump_m * a * b
}

/// How high the built banks stand at `(x, y)` (STORY_LAYOUT 8: the spoil bank): their crest's height out to
/// `crest_half_m` from the crest line, falling to nothing at `foot_m` (eased at the crest and the foot).
pub fn bank(x: f32, y: f32) -> f32 {
    t().banks
        .iter()
        .map(|b| {
            let (d, _, _) = along(&b.crest, x, y);
            b.height_m * (1.0 - smoothstep(b.crest_half_m, b.foot_m, d))
        })
        .fold(0.0, f32::max)
}

/// The ground's height at design `(x, y)` inside a region (the region's base height elsewhere: the slabs are there).
pub fn height(x: f32, y: f32) -> f32 {
    let Some(base) = region_z(x, y) else { return 0.0 };
    let mut h = base_height(x, y);
    if let k @ 0.001.. = bank(x, y) {
        h = h.max(base + k);
    }
    match hump(x, y) {
        k if k > 0.0 => h.max(base + k),
        _ => h,
    }
}

/// The collision height field: [`height`] every [`CELL`] metres from [`ORIGIN`], a hole outside the regions and over
/// the culvert (a sample inside its footprint, so exactly its quads).
pub fn field() -> Heightfield {
    let (x0, y0, x1, y1) = culvert_rect();
    let at = |k: usize| (ORIGIN[0] + (k % NX) as f32 * CELL, ORIGIN[1] + (k / NX) as f32 * CELL);
    let h: Vec<f32> = (0..NX * NY).map(|k| at(k)).map(|(x, y)| height(x, y)).collect();
    Heightfield::new(ORIGIN, CELL, NX, NY, h, |k| {
        let (x, y) = at(k);
        region_z(x, y).is_none() || (x > x0 && x < x1 && y > y0 && y < y1)
    })
    .expect("SKYFOOT's height field")
}

/// The shared field (the level's and the art's).
pub fn shared_field() -> &'static std::sync::Arc<Heightfield> {
    static FIELD: OnceLock<std::sync::Arc<Heightfield>> = OnceLock::new();
    FIELD.get_or_init(|| std::sync::Arc::new(field()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_regions_lie_on_the_grid_and_in_the_map() {
        for r in &t().regions {
            let (x0, y0, x1, y1) = r.rect;
            for v in [x0, y0, x1, y1] {
                assert!((v / CELL).fract().abs() < 1e-4, "{}: {v} is off the grid", r.name);
            }
            assert!(x0 >= 0.0 && y0 >= 0.0 && x1 <= (NX - 1) as f32 * CELL && y1 <= (NY - 1) as f32 * CELL);
        }
        let (x0, y0, x1, y1) = culvert_rect();
        for v in [x0, y0, x1, y1] {
            assert!((v / CELL).fract().abs() < 1e-4, "the culvert's {v} is off the grid");
        }
    }

    /// The relief fades out at every region's edge, so the field meets the slabs at their height.
    #[test]
    fn the_field_meets_the_slabs_at_the_regions_edges() {
        let regions = &t().regions;
        for r in regions {
            let (x0, y0, x1, y1) = r.rect;
            // (where another region goes on, this edge is no edge of the field)
            let other = |x: f32, y: f32| regions.iter().any(|q| q.name != r.name && in_rect(q.rect, x, y));
            let mut s = 0.0;
            while s <= 1.0 {
                for (x, y) in [
                    (x0 + (x1 - x0) * s, y0),
                    (x0 + (x1 - x0) * s, y1),
                    (x0, y0 + (y1 - y0) * s),
                    (x1, y0 + (y1 - y0) * s),
                ] {
                    // (the wash's ends and the culvert's hump lie inside the regions)
                    if other(x, y) {
                        continue;
                    }
                    assert!((height(x, y) - r.z).abs() < 0.02, "{} at ({x}, {y}): {}", r.name, height(x, y));
                }
                s += 0.01;
            }
        }
    }

    #[test]
    fn the_open_zones_have_folds_and_the_flats_stay_flat() {
        let t = t();
        // the West Flat's relief reaches a metre either way somewhere
        let (mut lo, mut hi) = (0.0f32, 0.0f32);
        for i in 0..120 {
            for j in 0..30 {
                let (x, y) = (60.0 + i as f32 * 1.7, 430.0 + j as f32 * 1.5);
                if wash_depth(x, y) == 0.0 && off_flat(t, x, y) > 0.99 {
                    lo = lo.min(height(x, y));
                    hi = hi.max(height(x, y));
                }
            }
        }
        assert!(hi - lo > 1.0, "the West Flat's relief is only {lo}..{hi}");
        // the roads and the drop zones lie at their region's height
        for l in &t.flat_lines {
            for w in l.points.windows(2) {
                for k in 0..=10 {
                    let (x, y) =
                        (w[0].0 + (w[1].0 - w[0].0) * k as f32 / 10.0, w[0].1 + (w[1].1 - w[0].1) * k as f32 / 10.0);
                    let Some(z) = region_z(x, y) else { continue };
                    if wash_depth(x, y) > 0.0 || hump(x, y) > 0.0 {
                        continue;
                    }
                    assert!((height(x, y) - z).abs() < 1e-3, "{} at ({x}, {y}): {}", l.name, height(x, y));
                }
            }
        }
        for z in &super::super::features::DROP_ZONES {
            for p in z.pods.iter().chain([&z.centre]).filter(|p| region_z(p.x, p.y).is_some()) {
                assert!((height(p.x, p.y) - p.z).abs() < 1e-3, "{} at ({}, {})", z.id, p.x, p.y);
            }
        }
    }

    #[test]
    fn the_wash_is_eight_metres_wide_and_up_to_1_8_m_deep() {
        let w = &t().wash;
        // its middle, on its floor
        let (x, y) = w.line[2];
        assert!((wash_depth(x, y) - 1.0).abs() < 1e-3);
        // its south end at the Rim and its north end at the bluff rise to the ground
        for &(x, y) in [w.line[0], *w.line.last().unwrap()].iter() {
            assert!(wash_depth(x, y) < 1e-3, "({x}, {y})");
        }
        // a frame walks out of it: no slope across it steeper than 45 degrees on the 2 m grid
        let mut worst = 0.0f32;
        for j in 201..372 {
            for i in 42..72 {
                let (x, y) = (i as f32 * CELL, j as f32 * CELL);
                if in_rect(culvert_rect(), x, y)
                    || in_rect(culvert_rect(), x + CELL, y)
                    || in_rect(culvert_rect(), x, y + CELL)
                {
                    continue;
                }
                let h = height(x, y);
                worst = worst.max((height(x + CELL, y) - h).abs()).max((height(x, y + CELL) - h).abs());
            }
        }
        assert!(worst <= CELL, "a step of {worst} m on the 2 m grid");
    }

    #[test]
    fn the_culvert_is_a_hump_in_the_road_with_a_pipe_under_it() {
        let c = t().culvert;
        assert!((height(c.x - c.length_m / 2.0, c.y) - c.hump_m).abs() < 1e-3);
        assert!((culvert_floor() + t().wash.depth_m).abs() < 1e-3, "the culvert stands on the wash's floor");
        // the road comes down to the plateau `ramp_m` along it each side
        assert!(height(c.x - c.length_m / 2.0 - c.ramp_m, c.y).abs() < 1e-3);
        // the pipe's mouths are clear: the ground in front of them is the wash's floor
        for y in [c.y - c.width_m / 2.0, c.y + c.width_m / 2.0, c.y - c.width_m / 2.0 - CELL] {
            for x in [c.x - CELL, c.x, c.x + CELL] {
                assert!((height(x, y) - culvert_floor()).abs() < 0.05, "({x}, {y}): {}", height(x, y));
            }
        }
        // the banks' tops are the road, the bed's the wash's floor
        let banks = culvert_banks();
        for b in &banks[..3] {
            assert!((b.5 - c.hump_m).abs() < 1e-3);
        }
        assert!((banks[3].5 - culvert_floor()).abs() < 1e-3);
        let hf = field();
        let q = |x: f32, y: f32| hf.height_at(glam::Vec3::new(x, 0.0, -y));
        assert!(q(c.x, c.y).is_none(), "a hole over the culvert");
        assert!(q(c.x - c.length_m / 2.0 - 1.0, c.y).is_some());
        assert!(q(c.x, c.y - c.width_m / 2.0 - 1.0).is_some());
    }

    /// STORY_LAYOUT 8: the spoil bank is 6 m high along its crest, 160 m long, its foot inside its region, and a
    /// frame walks up its sides (no cell steeper than the controller's `max_slope_deg`).
    #[test]
    fn the_spoil_bank_stands_6_m_and_its_sides_are_walkable() {
        let b = t().banks.iter().find(|b| b.name == "spoil_bank").expect("the spoil bank");
        let (a, c) = (b.crest[0], b.crest[1]);
        let length = (a.0 - c.0).hypot(a.1 - c.1) + 2.0 * b.foot_m;
        assert!((length - 178.0).abs() < 25.0, "about 160 m long: {length}");
        for &(x, y) in &b.crest {
            assert!((height(x, y) - b.height_m).abs() < 1e-3, "the crest at ({x}, {y}): {}", height(x, y));
        }
        let max_slope = vetf_sim::data::GameData::embedded().movement.ground.max_slope_deg.to_radians().tan();
        let r = t().regions.iter().find(|r| r.name == "spoil_bank").unwrap().rect;
        let mut steepest = 0.0f32;
        let mut y = r.1;
        while y <= r.3 {
            let mut x = r.0;
            while x <= r.2 {
                let edge = x == r.0 || x == r.2 || y == r.1 || y == r.3;
                if edge {
                    assert!(bank(x, y) == 0.0, "the bank's foot is inside its region at ({x}, {y})");
                }
                let dx = (height(x + CELL, y) - height(x, y)).abs() / CELL;
                let dy = (height(x, y + CELL) - height(x, y)).abs() / CELL;
                steepest = steepest.max(dx.hypot(dy));
                x += CELL;
            }
            y += CELL;
        }
        assert!(steepest < max_slope, "steepest {:.1} deg", steepest.atan().to_degrees());
    }

    #[test]
    fn the_field_is_a_hole_outside_the_regions() {
        let hf = field();
        let q = |x: f32, y: f32| hf.height_at(glam::Vec3::new(x, 0.0, -y));
        assert!(q(500.0, 470.0).is_none(), "the anchor");
        assert!(q(220.0, 640.0).is_none(), "the camp");
        assert!(q(150.0, 450.0).is_some(), "the West Flat");
        assert!(q(400.0, 40.0).is_some_and(|z| (z + 14.0).abs() < 3.0), "the Terrace Foot");
    }
}
