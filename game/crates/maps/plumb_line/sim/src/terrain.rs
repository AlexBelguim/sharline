//! SKYFOOT's ground relief (design/maps/tether_base/STORY_LAYOUT.md 4.1, 8, 12 "Terrain"; DIRECTION_LOG 74).
//!
//! The map's ground is flat slabs (the plateau at 0, the lower terrace at -14) except inside the `terrain` regions of
//! `plumb_line.ron` ([`super::data::Terrain`]), where it is one height field on a [`CELL`] grid: the named open zones
//! fold under two noise layers (so they have low ground to lie in), flats keep the relief off the roads, the pads, the
//! spawns and everything built, the Camp Wash cuts its 8 m channel from the bluff's foot down to the Rim, and the West
//! Road crosses the wash on a culvert, a 1.5 m hump in the road.
//!
//! The Rim is in the field's regions too ([`rim`]): its lip is a broken line of bays and spurs
//! ([`crate::maps::cliff::Lip`]), its face is the rock strip's prisms behind that line (the level's brushes), and the field
//! is the ground on both sides of it: the plateau behind, and in front the lower terrace with a talus apron heaped
//! against the face. The Rim Road is graded into the field ([`super::data::Grade`]): a bench up the face on a fill
//! bank. Each lift's track lies on a scree rib.
//!
//! Outside the regions the field is a hole and the slabs are the ground; [`layout`](super::layout) cuts the regions
//! out of the slabs, so the two meet edge to edge at the same height (the relief fades to nothing at a region's edge).
//! Over the culvert the field is a hole too: the bank over the pipe is [`culvert_banks`], boxes beside and over the
//! pipe, and the culvert itself (headwalls, pipe) is a kit piece in the dressing.
//!
//! [`height`] is the designed surface; [`field`] samples it into the collision height field, and the art meshes the
//! same samples, so what is drawn is what is stood on.

use super::data::{PlumbData, Terrain};
use super::layout::LOWER_Z;
use crate::maps::cliff::{self, Lip};
use crate::movement::collision::Heightfield;
use glam::Vec2;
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

/// Whether `(x, y)` lies in a region (edges included).
pub fn in_region(x: f32, y: f32) -> bool {
    t().regions.iter().any(|r| in_rect(r.rect, x, y))
}

/// The region `(x, y)` lies in (edges included): its base height, the plateau's or the lower terrace's.
pub fn region_z(x: f32, y: f32) -> Option<f32> {
    in_region(x, y).then(|| base_z(x, y))
}

/// Whether the field is the ground at `(x, y)` (inside a region, outside the culvert's footprint and the Rim's rock).
pub fn is_field(x: f32, y: f32) -> bool {
    in_region(x, y) && !in_rect(culvert_rect(), x, y) && !rim_signed(x, y).is_some_and(|(sd, _)| in_hole_band(sd))
}

// ---------------------------------------------------------------------------------------------- the Rim

/// The Rim: its lip, and the stations along its control line (arc length, a spur's reach, the talus's height).
pub struct RimModel {
    pub lip: Lip,
    stations: Vec<(f32, f32, f32)>,
}

/// How much the low ground falls per metre it runs on under the rock.
const UNDER_ROCK_DIP: f32 = 0.15;
/// How far from the lip the Rim shapes the ground at most (its talus and its rock strip).
const RIM_REACH: f32 = 40.0;

impl RimModel {
    /// A spur's reach and the talus's height `s` metres along the control line.
    fn station(&self, s: f32) -> (f32, f32) {
        let st = &self.stations;
        let i = st.partition_point(|q| q.0 <= s);
        if i == 0 {
            return (st[0].1, st[0].2);
        }
        if i == st.len() {
            return (st[i - 1].1, st[i - 1].2);
        }
        let (a, b) = (st[i - 1], st[i]);
        let k = (s - a.0) / (b.0 - a.0).max(1e-3);
        (a.1 + (b.1 - a.1) * k, a.2 + (b.2 - a.2) * k)
    }

    /// The talus's height against the face `s` metres along the control line.
    pub fn talus_top(&self, s: f32) -> f32 {
        let r = &t().rim;
        let wander = value_noise(s, 7.3, r.talus_wavelength_m, r.seed.wrapping_add(31));
        self.station(s).1 * (1.0 + r.talus_wander * wander)
    }
}

/// The Rim's model (built once from `terrain.rim`).
pub fn rim() -> &'static RimModel {
    static RIM: OnceLock<RimModel> = OnceLock::new();
    RIM.get_or_init(|| {
        let r = &t().rim;
        let v = |p: &(f32, f32)| Vec2::new(p.0, p.1);
        let control: Vec<Vec2> = r.control.iter().map(v).collect();
        let behind: Vec<Vec2> = r.behind.iter().map(v).collect();
        let mut stations: Vec<(f32, f32, f32)> =
            r.stations.iter().map(|q| (along(&r.control, q.at.0, q.at.1).1, q.spur_m, q.talus_m)).collect();
        stations.sort_by(|a, b| a.0.total_cmp(&b.0));
        let mut model = RimModel { lip: Lip::default(), stations };
        let spec = cliff::Spec { step_m: r.step_m, corner_m: r.corner_m, depth_m: r.depth_m };
        let lip = Lip::new(&control, &behind, &spec, |p, s| {
            let pin = r
                .pins
                .iter()
                .map(|&(x, y, radius)| smoothstep(radius, radius + r.pin_fade_m, (p - Vec2::new(x, y)).length()))
                .fold(1.0, f32::min);
            let n = value_noise(s, 0.0, r.wavelength_m, r.seed)
                + r.rough * value_noise(s, 3.1, r.rough_wavelength_m, r.seed.wrapping_add(17));
            let n = (n * 1.6).clamp(-1.0, 1.0);
            pin * if n > 0.0 { model.station(s).0 * n } else { r.bay_m * n }
        });
        model.lip = lip;
        model
    })
}

/// How far `(x, y)` lies behind the Rim's lip (negative in front of the face) and how far along the control line,
/// within the Rim's reach.
pub fn rim_signed(x: f32, y: f32) -> Option<(f32, f32)> {
    rim().lip.signed(Vec2::new(x, y), RIM_REACH)
}

/// Whether a sample `sd` metres behind the lip is one of the field's holes under the rock strip.
fn in_hole_band(sd: f32) -> bool {
    let jump = t().rim.jump_m;
    sd >= jump && sd < jump + cliff::hole_band(CELL)
}

/// Whether `(x, y)` is the lower terrace's ground (in front of the Rim; the field's low ground runs on `jump_m` under
/// the rock).
pub fn is_low(x: f32, y: f32) -> bool {
    match rim_signed(x, y) {
        Some((sd, _)) => sd < t().rim.jump_m,
        // (clear of the lip, the control line's side says it)
        None => super::layout::lower(x, y),
    }
}

/// The flat ground's height at `(x, y)`: the plateau's or the lower terrace's.
pub fn base_z(x: f32, y: f32) -> f32 {
    if is_low(x, y) { LOWER_Z } else { 0.0 }
}

/// The talus at `(x, y)`: how high over the lower terrace its straight slope lies (0 clear of it; the ground
/// itself rounds its foot, [`height`]).
pub fn talus(x: f32, y: f32) -> f32 {
    talus_slope(x, y).map_or(0.0, |h| h.max(0.0))
}

/// The talus's straight slope over the lower terrace at `(x, y)`, on past its foot (negative there); `None` where
/// the Rim has no talus.
fn talus_slope(x: f32, y: f32) -> Option<f32> {
    let (sd, s) = rim_signed(x, y)?;
    let r = &t().rim;
    let top = rim().talus_top(s);
    (sd < r.jump_m && top > 0.01).then(|| top - (-sd).max(0.0) * r.talus_deg.to_radians().tan())
}

/// The higher of two heights, rounded over `e` where they are close: a heap's foot on the ground, or two heaps
/// meeting, is a curve and not a crease (a crease at an angle to the grid is a sawtooth in a height field, to walk
/// on and to look at).
fn smax(a: f32, b: f32, e: f32) -> f32 {
    a.max(b) + (e - (a - b).abs()).max(0.0).powi(2) / (4.0 * e)
}

/// A graded line: its points with heights, the level strip's half width, the fill bank's slope (rise per metre),
/// and its bounds grown by its bank's reach.
struct GradeLine {
    line: Vec<(f32, f32, f32)>,
    half: f32,
    fill: f32,
    bounds: (f32, f32, f32, f32),
}

/// The graded lines: the data's, and a scree rib under each lift's track (`rib_drop_m` under its bed).
fn grades() -> &'static Vec<GradeLine> {
    static GRADES: OnceLock<Vec<GradeLine>> = OnceLock::new();
    GRADES.get_or_init(|| {
        let d = PlumbData::embedded();
        let t = &d.terrain;
        let mut v: Vec<(Vec<(f32, f32, f32)>, f32, f32)> =
            t.grades.iter().map(|g| (g.line.clone(), g.half_m, g.fill_deg)).collect();
        for i in [&d.incline, &d.hoist] {
            let (r, z0, z1) = super::incline::bed(i);
            let x = (r.x0 + r.x1) / 2.0;
            v.push((
                vec![(x, r.y0, z0 - t.rib_drop_m), (x, r.y1, z1 - t.rib_drop_m)],
                (r.x1 - r.x0) / 2.0,
                t.rib_fill_deg,
            ));
        }
        v.into_iter()
            .map(|(line, half, deg)| {
                let fill = deg.to_radians().tan();
                let top = line.iter().map(|p| p.2).fold(f32::NEG_INFINITY, f32::max);
                let reach = half + (top - LOWER_Z).max(0.0) / fill + 1.0;
                let b =
                    line.iter().fold((f32::INFINITY, f32::INFINITY, f32::NEG_INFINITY, f32::NEG_INFINITY), |b, p| {
                        (b.0.min(p.0), b.1.min(p.1), b.2.max(p.0), b.3.max(p.1))
                    });
                GradeLine { line, half, fill, bounds: (b.0 - reach, b.1 - reach, b.2 + reach, b.3 + reach) }
            })
            .collect()
    })
}

/// How high the graded lines lift the ground at `(x, y)` (the highest of them, rounded where two meet; far below
/// the ground clear of them).
pub fn graded(x: f32, y: f32) -> f32 {
    let mut h = -1e6f32;
    for g in grades().iter().filter(|g| in_rect(g.bounds, x, y)) {
        let (mut best, mut z) = (f32::INFINITY, 0.0);
        for w in g.line.windows(2) {
            let ((x0, y0, z0), (x1, y1, z1)) = (w[0], w[1]);
            let (dx, dy) = (x1 - x0, y1 - y0);
            let k = (((x - x0) * dx + (y - y0) * dy) / (dx * dx + dy * dy).max(1e-6)).clamp(0.0, 1.0);
            let d = (x - x0 - dx * k).hypot(y - y0 - dy * k);
            if d < best {
                best = d;
                z = z0 + (z1 - z0) * k;
            }
        }
        h = smax(h, z - (best - g.half).max(0.0) * g.fill, t().rim.foot_round_m);
    }
    h
}

// ---------------------------------------------------------------------------------------------- the culvert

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
    let (floor, top) = (culvert_floor(), base_z(c.x, c.y) + c.hump_m);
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
pub fn value_noise(x: f32, y: f32, wl: f32, seed: u32) -> f32 {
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
        // (the plain plateau or terrace height, by the control line: the Rim's own model is not needed for this)
        let flat_z = |x: f32, y: f32| if super::layout::lower(x, y) { LOWER_Z } else { 0.0 };
        // (what stands by the Rim's edge needs no flat: the ground is level over the rock strip, and nothing folds
        // at the Rim's foot)
        let by_rim = |x: f32, y: f32| along(&t.rim.control, x, y).0 < t.rim.depth_m + 4.5;
        let near_ground = |x: f32, y: f32, z: f32| in_region(x, y) && z <= flat_z(x, y) + 0.5 && !by_rim(x, y);
        for p in &d.fill.pieces {
            let [x, y, z] = p.position.map(|v| v as f32);
            let [dx, dy, _] = p.dimensions_m.map(|v| v as f32);
            let a = (p.yaw_deg as f32).to_radians();
            let (hx, hy) = (
                (dx * a.cos()).abs() / 2.0 + (dy * a.sin()).abs() / 2.0,
                (dx * a.sin()).abs() / 2.0 + (dy * a.cos()).abs() / 2.0,
            );
            let r = (x - hx, y - hy, x + hx, y + hy);
            let touches = z <= flat_z(x, y) + 0.5
                && !by_rim(x, y)
                && t.regions.iter().any(|g| r.0 <= g.rect.2 && r.2 >= g.rect.0 && r.1 <= g.rect.3 && r.3 >= g.rect.1);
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

/// The ground without the culvert's hump, the banks, the talus and the graded lines.
fn base_height(x: f32, y: f32) -> f32 {
    let t = t();
    let Some(base) = region_z(x, y) else { return 0.0 };
    let open =
        t.open_zones.iter().map(|z| smoothstep(0.0, t.edge_m, depth_inside(&z.outline, x, y))).fold(0.0, f32::max);
    let mut h = base;
    if open > 0.0 {
        let w = &t.wash;
        let by_wash = smoothstep(w.width_m / 2.0, w.width_m / 2.0 + w.calm_m, along(&w.line, x, y).0);
        let k = open * off_flat(t, x, y) * (w.calm + (1.0 - w.calm) * by_wash);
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

/// The ground's height at design `(x, y)` inside a region (the flat ground's height elsewhere: the slabs are there).
/// In front of the Rim the talus and the graded lines lie on the lower terrace; the low ground runs on under the
/// rock's face (`rim.jump_m`), where the rock strip's prisms stand over it.
pub fn height(x: f32, y: f32) -> f32 {
    let base = base_z(x, y);
    if !in_region(x, y) {
        return base;
    }
    let mut h = base_height(x, y);
    if let k @ 0.001.. = bank(x, y) {
        h = h.max(base + k);
    }
    if let k @ 0.0001.. = hump(x, y) {
        h = h.max(base + k);
    }
    if base < -1.0 {
        h += heaped_on(x, y, h);
        // under the rock the low ground dips away, so it never lies in the plane of the rock strip's top (where
        // the Rim Road comes up level with the plateau)
        if let Some((sd, _)) = rim_signed(x, y).filter(|(sd, _)| *sd > 0.0) {
            h -= UNDER_ROCK_DIP * sd;
        }
    } else if rim_signed(x, y).is_some() {
        // the plateau is level over the Rim's rock strip (its prisms' tops are the ground there): the relief and the
        // wash's end come in over 4 m behind it
        let r = &t().rim;
        h = base + (h - base) * smoothstep(r.depth_m + 0.5, r.depth_m + 4.5, along(&r.control, x, y).0);
    }
    h
}

/// How high the talus and the graded lines (the Rim Road's bank, the lifts' ribs) are heaped at `(x, y)` on ground
/// that lies at `h` without them: their feet are rounded into it.
fn heaped_on(x: f32, y: f32, h: f32) -> f32 {
    let e = t().rim.foot_round_m;
    let mut heap = graded(x, y);
    if let Some(k) = talus_slope(x, y) {
        heap = smax(heap, LOWER_Z + k, e);
    }
    smax(h, heap, e) - h
}

/// How far the heaps' own surface (the talus's slope, the graded lines' banks, unrounded at the foot) stands over
/// the lower terrace's ground at `(x, y)`, and how far under it past their feet (negative; -6 at the least and clear
/// of them all). It crosses 0 on the heap's foot in a straight slope, so a colour's border read from it between two
/// samples lies on the foot (read from [`heaped`], which is 0 all the way outside, it steps along the grid).
pub fn heap_over(x: f32, y: f32) -> f32 {
    if !in_region(x, y) || !is_low(x, y) {
        return -6.0;
    }
    let mut heap = graded(x, y);
    if let Some(k) = talus_slope(x, y) {
        heap = heap.max(LOWER_Z + k);
    }
    (heap - base_height(x, y)).max(-6.0)
}

/// How high the talus and the graded lines are heaped on the lower terrace's ground at `(x, y)` (0 on the plateau).
pub fn heaped(x: f32, y: f32) -> f32 {
    if !in_region(x, y) || !is_low(x, y) {
        return 0.0;
    }
    heaped_on(x, y, base_height(x, y))
}

/// The collision height field: [`height`] every [`CELL`] metres from [`ORIGIN`], a hole outside the regions, over
/// the culvert (a sample inside its footprint, so exactly its quads) and in a band under the Rim's rock strip, so no
/// quad joins the lower terrace's ground to the plateau's ([`cliff::hole_band`]).
pub fn field() -> Heightfield {
    let (x0, y0, x1, y1) = culvert_rect();
    let at = |k: usize| (ORIGIN[0] + (k % NX) as f32 * CELL, ORIGIN[1] + (k / NX) as f32 * CELL);
    let h: Vec<f32> = (0..NX * NY).map(|k| at(k)).map(|(x, y)| height(x, y)).collect();
    Heightfield::new(ORIGIN, CELL, NX, NY, h, |k| {
        let (x, y) = at(k);
        !in_region(x, y)
            || (x > x0 && x < x1 && y > y0 && y < y1)
            || rim_signed(x, y).is_some_and(|(sd, _)| in_hole_band(sd))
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
                    // (the wash's ends and the culvert's hump lie inside the regions; the Rim runs off the map's
                    // west and south edges, and nothing joins the field under its rock strip)
                    if other(x, y) || x <= 0.0 || y <= 0.0 || rim_signed(x, y).is_some_and(|(sd, _)| in_hole_band(sd)) {
                        continue;
                    }
                    let z = base_z(x, y);
                    assert!((height(x, y) - z).abs() < 0.02, "{} at ({x}, {y}): {} for {z}", r.name, height(x, y));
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
                    if wash_depth(x, y) > 0.0 || hump(x, y) > 0.0 || heaped(x, y) > 0.0 {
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

    /// The open zones roll, 3 m or more from hollow to swell, and nowhere steeper than a walk (the Rim's band, the
    /// wash, the banks and the culvert's hump have their own tests).
    #[test]
    fn the_open_desert_rolls_and_stays_walkable() {
        let t = t();
        let (mut lo, mut hi, mut steepest) = (0.0f32, 0.0f32, 0.0f32);
        for z in &t.open_zones {
            let (x0, x1) = z.outline.iter().fold((f32::MAX, f32::MIN), |a, p| (a.0.min(p.0), a.1.max(p.0)));
            let (y0, y1) = z.outline.iter().fold((f32::MAX, f32::MIN), |a, p| (a.0.min(p.1), a.1.max(p.1)));
            let (mut x, mut any) = (x0, false);
            while x < x1 {
                let mut y = y0;
                while y < y1 {
                    let plain = |x: f32, y: f32| {
                        in_region(x, y)
                            && wash_depth(x, y) == 0.0
                            && hump(x, y) == 0.0
                            && bank(x, y) == 0.0
                            && rim_signed(x, y).is_none()
                    };
                    if plain(x, y) && plain(x + 1.0, y) && plain(x, y + 1.0) {
                        let h = height(x, y) - base_z(x, y);
                        (lo, hi, any) = (lo.min(h), hi.max(h), any || h.abs() > 1.0);
                        let (dx, dy) = (height(x + 1.0, y) - height(x, y), height(x, y + 1.0) - height(x, y));
                        steepest = steepest.max(dx.hypot(dy));
                    }
                    y += 1.0;
                }
                x += 1.0;
            }
            assert!(any, "{} is flat", z.name);
        }
        assert!(hi > 1.5 && lo < -1.5, "the desert's relief is only {lo}..{hi}");
        assert!(steepest.atan().to_degrees() < 24.0, "{} degrees", steepest.atan().to_degrees());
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
        // (north of the Rim's rock strip, where the wash's end comes up to the plateau)
        for j in 208..372 {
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

    /// DIRECTION_LOG 74: the Rim's lip is a broken line. It leaves the control line by metres (bays and spurs), stays
    /// on it at the pins, and never by more than its stations allow.
    #[test]
    fn the_rims_lip_is_broken_into_bays_and_spurs_and_pinned_where_things_are_built() {
        let r = &t().rim;
        let lip = &rim().lip;
        assert!(lip.line.len() > 200, "{} vertices", lip.line.len());
        let (mut out, mut into) = (0.0f32, 0.0f32);
        for (p, s) in lip.line.iter().zip(&lip.s) {
            // (its offset from the control line: out is on the lower terrace's side)
            let d = along(&r.control, p.x, p.y).0 * if super::super::layout::lower(p.x, p.y) { 1.0 } else { -1.0 };
            out = out.max(d);
            into = into.min(d);
            for &(x, y, radius) in &r.pins {
                if (*p - Vec2::new(x, y)).length() < radius {
                    assert!(d.abs() < 0.01, "the lip is {d} m off the control line at the pin ({x}, {y}), s {s}");
                }
            }
        }
        assert!(out > 3.0 && out < 6.0, "the longest spur stands {out} m out");
        // (a spur corner of the control line is cut back by up to 0.38 of the corner's radius)
        assert!(into < -1.0 && into > -(r.bay_m.max(0.4 * r.corner_m) + 0.3), "the deepest bay cuts {into} m in");
    }

    /// The rock strip's prisms stand over every hole of the field under the Rim, and no quad of the field joins the
    /// lower terrace's ground to the plateau's.
    #[test]
    fn the_rock_strip_covers_the_fields_holes_and_no_quad_climbs_the_rim() {
        let hf = field();
        let strip = rim().lip.brushes(LOWER_Z - 2.0, 0.0, crate::movement::collision::Look::Rock);
        let covered = |x: f32, y: f32| {
            let p = glam::Vec3::new(x, -1.0, -y);
            strip.iter().any(|b| b.planes.iter().all(|pl| pl.normal.dot(p) <= pl.dist + 1e-3))
        };
        let (mut holes, mut low_quads) = (0, 0);
        for j in 0..NY - 1 {
            for i in 0..NX - 1 {
                let (x, y) = (i as f32 * CELL, j as f32 * CELL);
                if !in_region(x, y) || !in_region(x + CELL, y + CELL) {
                    continue;
                }
                let Some((sd, _)) = rim_signed(x + CELL / 2.0, y + CELL / 2.0) else { continue };
                if hf.is_hole(i, j) {
                    if sd.abs() < 12.0 && !in_rect(culvert_rect(), x + 1.0, y + 1.0) {
                        for (dx, dy) in [(0.05, 0.05), (1.0, 1.0), (1.95, 0.05), (0.05, 1.95), (1.95, 1.95)] {
                            assert!(covered(x + dx, y + dy), "a hole of the field at ({x}, {y}) is open");
                        }
                        holes += 1;
                    }
                    continue;
                }
                let corners = [(x, y), (x + CELL, y), (x, y + CELL), (x + CELL, y + CELL)];
                let low = corners.iter().filter(|c| is_low(c.0, c.1)).count();
                assert!(low == 0 || low == 4, "the quad at ({x}, {y}) joins the terrace to the plateau");
                low_quads += usize::from(low == 4);
                // the plateau's ground behind the strip is level with the strip's top
                if low == 0 && corners.iter().all(|c| along(&t().rim.control, c.0, c.1).0 < t().rim.depth_m + 0.5) {
                    for c in corners {
                        assert!(
                            height(c.0, c.1).abs() < 1e-4,
                            "the plateau at {c:?} behind the Rim: {}",
                            height(c.0, c.1)
                        );
                    }
                }
            }
        }
        assert!(holes > 500 && low_quads > 2000, "{holes} holes, {low_quads} low quads");
    }

    /// The talus lies against the face at its stations' heights and falls at its slope; no cell of the lower
    /// terrace's ground by the Rim is steeper than the controller walks.
    #[test]
    fn the_talus_is_heaped_against_the_face_and_walkable() {
        let r = &t().rim;
        // on the open west run it stands metres high at the face and is gone 20 m out
        let (sd, _) = rim_signed(60.0, 396.0).expect("by the west run");
        assert!(sd < 0.0, "(60, 396) is in front of the face: {sd}");
        let mut top = 0.0f32;
        for k in 0..40 {
            top = top.max(talus(60.0, 404.0 - k as f32 * 0.25));
        }
        assert!(top > 5.0 && top < 9.0, "the talus at the west run: {top}");
        assert!(talus(60.0, 380.0) == 0.0 && heaped(60.0, 380.0) < 1e-4);
        // none along the Rim Road
        assert!(talus(539.0, 100.0) == 0.0);
        let max_slope = vetf_sim::data::GameData::embedded().movement.ground.max_slope_deg.to_radians().tan();
        let hf = field();
        let mut steepest = 0.0f32;
        for j in 0..NY - 1 {
            for i in 0..NX - 1 {
                let (x, y) = (i as f32 * CELL, j as f32 * CELL);
                if hf.is_hole(i, j) || !is_low(x, y) || rim_signed(x, y).is_none_or(|(sd, _)| sd > 0.0) {
                    continue;
                }
                let h = [height(x, y), height(x + CELL, y), height(x + CELL, y + CELL), height(x, y + CELL)];
                // (the collision's two triangles: south-east and north-west of the SW-NE diagonal)
                for (gx, gy) in [(h[1] - h[0], h[2] - h[1]), (h[2] - h[3], h[3] - h[0])] {
                    steepest = steepest.max((gx / CELL).hypot(gy / CELL));
                }
            }
        }
        assert!(steepest < max_slope, "steepest {:.1} deg", steepest.atan().to_degrees());
        assert!(
            steepest > (r.talus_deg - 6.0).to_radians().tan(),
            "steepest only {:.1} deg",
            steepest.atan().to_degrees()
        );
    }

    /// The Rim Road is a bench in the field: its 11 % grade from the Low Road to the plateau, level across the road
    /// and its shoulders, a fill bank falling away west of it.
    #[test]
    fn the_rim_road_is_graded_into_the_rims_face() {
        let g = t().grades.iter().find(|g| g.name == "rim_road").expect("the Rim Road's grade");
        let (a, b) = (g.line[0], g.line[1]);
        assert!(((b.2 - a.2) / (b.1 - a.1) - 0.11).abs() < 0.01, "about 11 %");
        assert!((height(536.0, 26.0) - LOWER_Z).abs() < 0.1, "the Low Road at its foot: {}", height(536.0, 26.0));
        // (its foot is rounded into the Low Road: the grade is exact from 1.5 m up)
        for k in 3..=13 {
            let y = a.1 + (b.1 - a.1) * k as f32 / 13.0;
            let z = a.2 + (b.2 - a.2) * k as f32 / 13.0;
            for x in [532.0, 534.0, 536.0, 538.0, 540.0] {
                assert!((height(x, y) - z).abs() < 0.02, "the road at ({x}, {y}): {} for {z}", height(x, y));
            }
            // its bank falls away to the west, no steeper than its fill
            let fall = height(530.0, y) - height(524.0, y);
            assert!(fall >= -1e-3 && fall <= 6.0 * g.fill_deg.to_radians().tan() + 0.01, "the bank at y {y}: {fall}");
        }
        assert!((height(536.0, 166.0)).abs() < 1e-3, "the road's head is level with the plateau");
        assert!(height(520.0, 150.0) < -5.0 && height(505.0, 150.0) < -13.0, "the bank reaches the terrace");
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
