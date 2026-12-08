//! RIMEWELL's ground dressing (MAP.md 14, "Snow that isn't flat white everywhere"): what makes the open snow and the
//! sea ice read at player height.
//!
//! - **Decals** (flat paint a few centimetres over the ground, no shadows): wind-packed bands on the open snow, snow
//!   patches on the sea ice, the train's ruts along the traverse road and the knoll road, the leads' darker refrozen
//!   margins and their thin-ice panels (MAP.md 7.6).
//! - **Low pieces**: sastrugi fields, snow lips along the crevasses' rims, half-buried crates and drums.
//! - **Markers**: survey stakes, black flags along the crevasses and orange ones at their snow bridges.
//!
//! None of it has collision, so the solid pieces stay below a crouching player's knee ([`MAX_RISE`] over the ground
//! round them) and the stakes and flags are a pole's width: nothing here looks like cover that is not. Everything is
//! placed from a hash of its position (the same every build), clear of the collision's brushes, the roads, the pads,
//! the crevasses and the leads.

use super::{Tone, paint_for};
use crate::harbour::Paint;
use crate::harbour::mesh::{ArtMesh, hash01};
use bevy::math::{Vec2, Vec3};
use vetf_sim::level::Level;
use vetf_sim::maps::new_maps::rimewell::data::Data;
use vetf_sim::maps::new_maps::rimewell::{ground as g, ice};
use vetf_sim::movement::collision::Heightfield;

/// The most a low piece rises over the ground round it (m): below a crouching player's knee.
#[cfg_attr(not(test), allow(dead_code))]
pub const MAX_RISE: f32 = 0.45;
/// How far a decal floats over the ground (m): over the drawn ground's tolerance and a 2 m chord's sag.
pub const LIFT: f32 = 0.06;
/// The way the prevailing (katabatic) wind blows, off the ridge to the sea: degrees anticlockwise from east. The
/// sastrugi and the packed bands run along it.
const WIND_DEG: f32 = 74.0;
/// The steepest ground (degrees) that gets dressed.
const MAX_SLOPE: f32 = 6.0;

/// What was placed (the tests check the open ground is dressed).
#[derive(Debug, Default, Clone, Copy)]
pub struct Counts {
    pub bands: usize,
    pub sastrugi: usize,
    pub rut_m: f32,
    pub panels: usize,
    pub lips: usize,
    pub crevasse_flags: usize,
    pub crates: usize,
    pub stakes: usize,
}

/// The dressing, in three groups.
pub struct Dressing {
    /// Flat paint over the ground: drawn without shadows.
    pub decals: ArtMesh,
    /// The sastrugi, the lips, the crates and drums.
    pub low: ArtMesh,
    /// The stakes and flags.
    pub markers: ArtMesh,
    pub counts: Counts,
}

/// The ground's height as the collision has it (its 2 m triangles), the designed height past its edge.
pub struct Ground {
    hf: Heightfield,
}

impl Ground {
    pub fn new() -> Self {
        Ground { hf: g::field() }
    }

    pub fn z(&self, x: f32, y: f32) -> f32 {
        self.hf.height_at(Vec3::new(x, 0.0, -y)).unwrap_or_else(|| g::height(x, y))
    }

    /// The local slope (degrees) of the designed surface.
    pub fn slope(&self, x: f32, y: f32) -> f32 {
        let dx = (g::height(x + 1.0, y) - g::height(x - 1.0, y)) / 2.0;
        let dy = (g::height(x, y + 1.0) - g::height(x, y - 1.0)) / 2.0;
        dx.hypot(dy).atan().to_degrees()
    }

    /// The highest ground within `r` of `(x, y)`.
    pub fn max_near(&self, x: f32, y: f32, r: f32) -> f32 {
        let mut best = f32::NEG_INFINITY;
        for dy in [-r, 0.0, r] {
            for dx in [-r, 0.0, r] {
                best = best.max(self.z(x + dx, y + dy));
            }
        }
        best
    }
}

impl Default for Ground {
    fn default() -> Self {
        Self::new()
    }
}

/// Open ground at `(x, y)`, `margin` metres clear of every feature: the surface it is (snow or sea ice), if any.
fn open(gr: &Ground, x: f32, y: f32, margin: f32) -> Option<g::Surface> {
    let (bx0, by0, bx1, by1) = g::BOUNDS;
    if x < bx0 + 3.0 || x > bx1 - 3.0 || y < by0 + 3.0 || y > by1 - 3.0 {
        return None;
    }
    if (y - g::cliff_y(x)).abs() < 8.0 + margin {
        return None;
    }
    for &((x0, y0, x1, y1), _, _) in &g::PADS {
        if x > x0 - 3.0 - margin && x < x1 + 3.0 + margin && y > y0 - 3.0 - margin && y < y1 + 3.0 + margin {
            return None;
        }
    }
    if g::SPOTS.iter().any(|&(sx, sy)| (x - sx).hypot(y - sy) < 8.0 + margin) {
        return None;
    }
    if g::along(&g::ROAD, x, y).0 < g::ROAD_W / 2.0 + 2.0 + margin {
        return None;
    }
    if (x - g::KNOLL.0).hypot(y - g::KNOLL.1) < g::KNOLL_BASE_R + 4.0 + margin {
        return None;
    }
    if g::CREVASSES.iter().any(|c| g::along(c.line, x, y).0 < c.width / 2.0 + 3.0 + margin) {
        return None;
    }
    if ice::LEADS.iter().any(|l| g::along(l, x, y).0 < 12.0 + margin) {
        return None;
    }
    if g::BLUE_ICE.iter().any(|&(cx, cy, rx, ry)| {
        ((x - cx) / (rx + 3.0 + margin)).powi(2) + ((y - cy) / (ry + 3.0 + margin)).powi(2) <= 1.0
    }) {
        return None;
    }
    let s = gr.slope(x, y);
    if s > MAX_SLOPE {
        return None;
    }
    match g::surface(x, y, s) {
        k @ (g::Surface::Snow | g::Surface::SeaIce) => Some(k),
        _ => None,
    }
}

/// Whether a box from `z0` to `z1` over the footprint (centre, half extents in design x and y) is clear of the
/// collision's brushes.
fn clear(level: &Level, c: Vec2, half: Vec2, z0: f32, z1: f32) -> bool {
    let centre = Vec3::new(c.x, (z0 + z1) / 2.0, -c.y);
    level.world.box_free(centre, Vec3::new(half.x, (z1 - z0) / 2.0, half.y))
}

fn tri(m: &mut ArtMesh, paint: Paint, a: Vec3, b: Vec3, c: Vec3) {
    let n = (b - a).cross(c - a);
    if n.length_squared() < 1e-10 {
        return;
    }
    let n = if n.z < 0.0 { -n } else { n };
    m.poly(paint, &[a, b, c], n);
}

/// A flat quad draped on the ground (`lift` over it at each corner).
fn drape(m: &mut ArtMesh, gr: &Ground, paint: Paint, q: [Vec2; 4], lift: f32) {
    let p = q.map(|v| v.extend(gr.z(v.x, v.y) + lift));
    tri(m, paint, p[0], p[1], p[2]);
    tri(m, paint, p[0], p[2], p[3]);
}

#[allow(clippy::too_many_arguments)]
/// A box turned to `yaw` (radians), from `z0` to `z1`, its top pulled in by `inset`.
fn block(m: &mut ArtMesh, paint: Paint, c: Vec2, half: Vec2, yaw: f32, z0: f32, z1: f32, inset: f32) {
    let (u, v) = (Vec2::from_angle(yaw), Vec2::from_angle(yaw).perp());
    let at = |sx: f32, sy: f32, k: f32| c + u * (half.x - k).max(0.01) * sx + v * (half.y - k).max(0.01) * sy;
    let ring = [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)];
    let b = ring.map(|(sx, sy)| at(sx, sy, 0.0).extend(z0));
    let t = ring.map(|(sx, sy)| at(sx, sy, inset).extend(z1));
    m.hexa(paint, [b[0], b[1], b[2], b[3], t[0], t[1], t[2], t[3]]);
}

/// A box from its 8 corners (bottom four, then top four, the same way round) without its bottom face: each face
/// faces away from the middle (as `ArtMesh::hexa`'s, which is private there).
fn open_hexa(m: &mut ArtMesh, paint: Paint, c: [Vec3; 8]) {
    let centre = c.iter().copied().sum::<Vec3>() / 8.0;
    for f in [
        [c[4], c[5], c[6], c[7]],
        [c[0], c[1], c[5], c[4]],
        [c[1], c[2], c[6], c[5]],
        [c[2], c[3], c[7], c[6]],
        [c[3], c[0], c[4], c[7]],
    ] {
        let mid = f.iter().copied().sum::<Vec3>() / 4.0;
        let n = (f[1] - f[0]).cross(f[2] - f[0]).normalize_or_zero();
        let n = if n.dot(mid - centre) < 0.0 { -n } else { n };
        m.poly(paint, &f, n);
    }
}

/// Builds the dressing.
pub fn build(level: &Level) -> Dressing {
    let gr = Ground::new();
    let mut d = Dressing {
        decals: ArtMesh::default(),
        low: ArtMesh::default(),
        markers: ArtMesh::default(),
        counts: Counts::default(),
    };
    bands(&mut d, &gr);
    ruts(&mut d, &gr, level);
    leads(&mut d, &gr);
    sastrugi(&mut d, &gr, level);
    crevasses(&mut d, &gr, level);
    caches(&mut d, &gr, level);
    d
}

// ---------------------------------------------------------------------------------------------- decals

/// Wind-packed bands on the open snow (grey crust, some whiter), white snow patches on the sea ice: long lenses
/// along the wind.
fn bands(d: &mut Dressing, gr: &Ground) {
    const GRID: f32 = 34.0;
    for gy in 0..(800.0 / GRID) as i32 + 1 {
        for gx in 0..(960.0 / GRID) as i32 + 1 {
            let (x, y) = (gx as f32 * GRID + GRID / 2.0, gy as f32 * GRID + GRID / 2.0);
            if hash01(x, y, 11) > 0.5 {
                continue;
            }
            let c = Vec2::new(x + (hash01(x, y, 12) - 0.5) * 22.0, y + (hash01(x, y, 13) - 0.5) * 22.0);
            let Some(kind) = open(gr, c.x, c.y, 0.0) else { continue };
            let len = 22.0 + 40.0 * hash01(x, y, 14);
            let hw = 1.5 + 3.5 * hash01(x, y, 15);
            let dir = Vec2::from_angle(WIND_DEG.to_radians() + (hash01(x, y, 16) - 0.5) * 0.4);
            let across = dir.perp();
            let paint = match kind {
                // depth-biased paints (layer 1), so a band never fights the ground it lies on
                g::Surface::SeaIce => paint_for(Tone::SnowCrest),
                _ if hash01(x, y, 17) < 0.3 => paint_for(Tone::SnowCrest),
                _ => Paint::QuayCap,
            };
            let n = (len / 3.0).ceil() as usize;
            let section = |k: usize| {
                let t = k as f32 / n as f32;
                let mid = c + dir * (t - 0.5) * len;
                // a lens, a little ragged
                let w = hw * (std::f32::consts::PI * t).sin().max(0.0).sqrt() * (0.8 + 0.4 * hash01(mid.x, mid.y, 18));
                [mid - across * w, mid, mid + across * w]
            };
            let ok = |v: Vec2| open(gr, v.x, v.y, -1.0) == Some(kind);
            let mut drawn = false;
            for k in 0..n {
                let (s0, s1) = (section(k), section(k + 1));
                for (a, b) in [(0, 1), (1, 2)] {
                    let q = [s0[a], s0[b], s1[b], s1[a]];
                    if q.iter().all(|v| ok(*v)) {
                        drape(&mut d.decals, gr, paint, q, LIFT);
                        drawn = true;
                    }
                }
            }
            d.counts.bands += drawn as usize;
        }
    }
}

/// The train's ruts: two dark strips along the traverse road and the knoll road.
fn ruts(d: &mut Dressing, gr: &Ground, level: &Level) {
    const HALF: f32 = 0.3;
    const STEP: f32 = 2.0;
    let paint = Paint::Rock;
    let on_road = |gr: &Ground, v: Vec2| {
        gr.slope(v.x, v.y) < 20.0
            && g::crevasse_depth(v.x, v.y).is_none()
            && clear(level, v, Vec2::splat(0.05), gr.z(v.x, v.y) + 0.1, gr.z(v.x, v.y) + 1.0)
    };
    for w in g::ROAD.windows(2) {
        let (a, b) = (Vec2::from(w[0]), Vec2::from(w[1]));
        let len = a.distance(b);
        let dir = (b - a) / len;
        let n = dir.perp();
        let steps = (len / STEP).ceil() as usize;
        for side in [-1.4, 1.4] {
            for k in 0..steps {
                let (t0, t1) = (k as f32 * len / steps as f32, (k + 1) as f32 * len / steps as f32);
                let (p0, p1) = (a + dir * t0 + n * side, a + dir * t1 + n * side);
                // wobble a little, as tracks do
                let wob = |p: Vec2| p + n * (hash01(p.x.round(), p.y.round(), 21) - 0.5) * 0.12;
                let q = [wob(p0) - n * HALF, wob(p1) - n * HALF, wob(p1) + n * HALF, wob(p0) + n * HALF];
                if q.iter().all(|v| on_road(gr, *v)) {
                    drape(&mut d.decals, gr, paint, q, LIFT);
                    d.counts.rut_m += t1 - t0;
                }
            }
        }
    }
    // the knoll road: a spiral terrace, the ruts a metre either side of its middle
    let steps = 240;
    for k in 0..steps {
        let (s0, s1) = (k as f32 / steps as f32, (k + 1) as f32 / steps as f32);
        let (x0, y0, r0, _) = g::knoll_road(s0);
        let (x1, y1, r1, _) = g::knoll_road(s1);
        let (a0, a1) =
            (Vec2::new(x0 - g::KNOLL.0, y0 - g::KNOLL.1) / r0, Vec2::new(x1 - g::KNOLL.0, y1 - g::KNOLL.1) / r1);
        let k0 = Vec2::from(g::KNOLL);
        for off in [-1.0, 1.0] {
            let q = [
                k0 + a0 * (r0 + off - HALF),
                k0 + a1 * (r1 + off - HALF),
                k0 + a1 * (r1 + off + HALF),
                k0 + a0 * (r0 + off + HALF),
            ];
            if q.iter().all(|v| on_road(gr, *v)) {
                drape(&mut d.decals, gr, paint, q, LIFT);
                d.counts.rut_m += Vec2::new(x0, y0).distance(Vec2::new(x1, y1));
            }
        }
    }
}

/// The leads: a darker blue-grey margin of refrozen ice round every thin-ice panel, the panels darker still, with a
/// crack showing the margin between them. The panels are drawn whole; when the game breaks them (a request for the
/// coordinator) these become per-panel pieces.
fn leads(d: &mut Dressing, gr: &Ground) {
    let data = Data::embedded().thin_ice;
    let flat = |v: Vec2| (gr.z(v.x, v.y) - g::SEA_ICE).abs() < 0.01;
    for p in ice::panels(&data) {
        let c = Vec2::new(p.x, p.y);
        let square = |h: f32| [c + Vec2::new(-h, -h), c + Vec2::new(h, -h), c + Vec2::new(h, h), c + Vec2::new(-h, h)];
        let margin = square(p.half + 3.0);
        if margin.iter().all(|v| flat(*v)) {
            let z = g::SEA_ICE + LIFT * 0.5;
            d.decals.poly(Paint::Steel, &margin.map(|v| v.extend(z)), Vec3::Z);
        }
        let panel = square(p.half - 0.25);
        if panel.iter().all(|v| flat(*v)) {
            d.decals.poly(Paint::Roof, &panel.map(|v| v.extend(g::SEA_ICE + LIFT)), Vec3::Z);
            d.counts.panels += 1;
        }
    }
}

// ---------------------------------------------------------------------------------------------- low pieces

/// Sastrugi: fields of low, sharp wind-cut ridges, their blunt ends to the wind.
fn sastrugi(d: &mut Dressing, gr: &Ground, level: &Level) {
    const GRID: f32 = 22.0;
    // the ridges drawn so far (ends and half width): two never overlap (their faces would share planes)
    let mut drawn: Vec<(Vec2, Vec2, f32)> = Vec::new();
    let apart = |a: Vec2, b: Vec2, w: f32, drawn: &[(Vec2, Vec2, f32)]| {
        drawn.iter().all(|&(c, d, v)| {
            if c.distance((a + b) / 2.0) > c.distance(d) / 2.0 + a.distance(b) / 2.0 + w + v + 1.0 {
                return true;
            }
            (0..=8).all(|i| {
                let p = a.lerp(b, i as f32 / 8.0);
                (0..=8).all(|j| p.distance(c.lerp(d, j as f32 / 8.0)) > w + v + 0.15)
            })
        })
    };
    for gy in 0..(800.0 / GRID) as i32 + 1 {
        for gx in 0..(960.0 / GRID) as i32 + 1 {
            let (x, y) = (gx as f32 * GRID + GRID / 2.0, gy as f32 * GRID + GRID / 2.0);
            if hash01(x, y, 31) > 0.55 {
                continue;
            }
            let c = Vec2::new(x + (hash01(x, y, 32) - 0.5) * 14.0, y + (hash01(x, y, 33) - 0.5) * 14.0);
            let Some(kind) = open(gr, c.x, c.y, 1.0) else { continue };
            let count = 5 + (hash01(x, y, 34) * 8.0) as usize;
            for i in 0..count {
                let s = i as u32 * 7 + 40;
                let p = c + Vec2::new(hash01(x, y, s) - 0.5, hash01(x, y, s + 1) - 0.5) * 18.0;
                let len = 2.5 + 4.5 * hash01(x, y, s + 2);
                let w = 0.6 + 0.8 * hash01(x, y, s + 3);
                let h = 0.15 + 0.23 * hash01(x, y, s + 4);
                let dir = Vec2::from_angle(WIND_DEG.to_radians() + (hash01(x, y, s + 5) - 0.5) * 0.4);
                let across = dir.perp();
                let (a, b) = (p - dir * len / 2.0, p + dir * len / 2.0);
                if [a, p, b].iter().any(|v| open(gr, v.x, v.y, 0.0) != Some(kind)) {
                    continue;
                }
                let zc = gr.z(p.x, p.y);
                if !clear(level, p, Vec2::splat(len / 2.0 + 0.3), zc + 0.6, zc + 2.2) || !apart(a, b, w / 2.0, &drawn) {
                    continue;
                }
                drawn.push((a, b, w / 2.0));
                let foot = [a - across * w / 2.0, b - across * w / 2.0, b + across * w / 2.0, a + across * w / 2.0];
                let base = foot.iter().map(|v| gr.z(v.x, v.y)).fold(f32::INFINITY, f32::min) - 0.12;
                // the crest: from just inside the upwind end, tapering out before the downwind end
                let (ta, tb) = (a + dir * len * 0.08, b - dir * len * 0.35);
                let tw = w * 0.12;
                let top = |v: Vec2| v.extend(gr.z(v.x, v.y) + h);
                let crest = [ta - across * tw, tb - across * tw, tb + across * tw, ta + across * tw];
                let [c0, c1, c2, c3] = crest.map(top);
                let [f0, f1, f2, f3] = foot.map(|v| v.extend(base));
                // two tones: the sunward half snow, the lee half the periwinkle of snow in shade (MAP.md 14)
                // (no bottoms: they are under the snow, and two overlapping ridges' bottoms would share a plane)
                let (ma, mb) = (a.extend(base), b.extend(base));
                let (ca, cb) = (top(ta), top(tb));
                open_hexa(&mut d.low, paint_for(Tone::Snow), [f0, f1, mb, ma, c0, c1, cb, ca]);
                open_hexa(&mut d.low, Paint::Shell, [ma, mb, f2, f3, ca, cb, c2, c3]);
                d.counts.sastrugi += 1;
            }
        }
    }
}

/// The crevasses: a snow lip along each rim (white, the throat's blue below it), black flags every few metres a
/// little back from the edge, and orange flags at both ends of every snow bridge, on both rims.
fn crevasses(d: &mut Dressing, gr: &Ground, level: &Level) {
    const STEP: f32 = 2.5;
    let crest = paint_for(Tone::SnowCrest);
    let flag = |m: &mut ArtMesh, v: Vec2, paint: Paint, gr: &Ground| {
        let z = gr.z(v.x, v.y);
        if !clear(level, v, Vec2::splat(0.1), z + 0.1, z + 2.2) {
            return false;
        }
        m.cuboid(Paint::Bark, Vec3::new(v.x - 0.03, v.y - 0.03, z - 0.2), Vec3::new(v.x + 0.03, v.y + 0.03, z + 1.9));
        m.cuboid(paint, Vec3::new(v.x + 0.03, v.y - 0.01, z + 1.45), Vec3::new(v.x + 0.55, v.y + 0.01, z + 1.85));
        true
    };
    for c in &g::CREVASSES {
        let mut walked = 0.0;
        let mut next_flag = 4.0;
        for w in c.line.windows(2) {
            let (a, b) = (Vec2::from(w[0]), Vec2::from(w[1]));
            let len = a.distance(b);
            let dir = (b - a) / len;
            let n = dir.perp();
            let steps = (len / STEP).ceil() as usize;
            for k in 0..steps {
                let (t0, t1) = (k as f32 * len / steps as f32, (k + 1) as f32 * len / steps as f32);
                let (p0, p1) = (a + dir * t0, a + dir * t1);
                let mid = (p0 + p1) / 2.0;
                let deep = g::crevasse_depth(mid.x, mid.y).unwrap_or(0.0) >= 0.35
                    && g::crevasse_depth(p0.x, p0.y).is_some()
                    && g::crevasse_depth(p1.x, p1.y).is_some();
                if deep {
                    for side in [-1.0f32, 1.0] {
                        let inner = c.width / 2.0 + 0.2;
                        let outer = inner + 0.9 + 0.8 * hash01(mid.x, mid.y, 51 + (side > 0.0) as u32);
                        let q = [
                            p0 + n * side * inner,
                            p1 + n * side * inner,
                            p1 + n * side * outer,
                            p0 + n * side * outer,
                        ];
                        let zs = q.map(|v| gr.z(v.x, v.y));
                        let lo = zs.iter().copied().fold(f32::INFINITY, f32::min);
                        // the shelf's own height beside the crevasse (the drawn rim dips with the 2 m cells)
                        let far = mid + n * side * (c.width / 2.0 + 5.0);
                        let shelf = g::height(far.x, far.y);
                        let rise = 0.22 + 0.08 * hash01(mid.x, mid.y, 53);
                        if shelf + rise - lo > 3.0 {
                            continue;
                        }
                        let base = lo - 0.1;
                        // the lip's top: over the shelf, never more than a knee over the ground round it; rounded,
                        // the outer edge lower and pulled in
                        let top =
                            |v: Vec2, drop: f32| v.extend((shelf + rise - drop).min(gr.max_near(v.x, v.y, 1.5) + 0.4));
                        let t = [
                            top(q[0], 0.0),
                            top(q[1], 0.0),
                            top(q[2] - n * side * 0.3, 0.1),
                            top(q[3] - n * side * 0.3, 0.1),
                        ];
                        d.low.hexa(
                            crest,
                            [
                                q[0].extend(base),
                                q[1].extend(base),
                                q[2].extend(base),
                                q[3].extend(base),
                                t[0],
                                t[1],
                                t[2],
                                t[3],
                            ],
                        );
                        d.counts.lips += 1;
                    }
                }
                // black flags, alternating rims, every 12 m where the crevasse is open
                if walked + t1 >= next_flag {
                    next_flag += 12.0;
                    if deep {
                        let side = if (next_flag / 12.0) as i32 % 2 == 0 { 1.0 } else { -1.0 };
                        let v = mid + n * side * (c.width / 2.0 + 3.5);
                        if open_for_flag(v) && flag(&mut d.markers, v, Paint::Hazard, gr) {
                            d.counts.crevasse_flags += 1;
                        }
                    }
                }
            }
            walked += len;
        }
        // the snow bridges: an orange flag at each corner, the safe way over
        for &(bx, by) in c.bridges {
            let (_, s, _) = g::along(c.line, bx, by);
            for ds in [-g::BRIDGE_HALF - 0.5, g::BRIDGE_HALF + 0.5] {
                let Some((p, dir)) = point_along(c.line, s + ds) else { continue };
                for side in [-1.0, 1.0] {
                    let v = p + dir.perp() * side * (c.width / 2.0 + 1.0);
                    if flag(&mut d.markers, v, paint_for(Tone::PlaneOrange), gr) {
                        d.counts.crevasse_flags += 1;
                    }
                }
            }
        }
    }
}

/// A flag stands on the shelf, never in another crevasse.
fn open_for_flag(v: Vec2) -> bool {
    g::crevasse_depth(v.x, v.y).is_none()
        && g::CREVASSES.iter().all(|c| g::along(c.line, v.x, v.y).0 > c.width / 2.0 + 1.0)
}

/// The point `s` metres along a polyline and its direction there.
fn point_along(line: &[(f32, f32)], s: f32) -> Option<(Vec2, Vec2)> {
    let mut walked = 0.0;
    for w in line.windows(2) {
        let (a, b) = (Vec2::from(w[0]), Vec2::from(w[1]));
        let len = a.distance(b);
        if s >= walked && s <= walked + len {
            let dir = (b - a) / len;
            return Some((a + dir * (s - walked), dir));
        }
        walked += len;
    }
    None
}

/// Half-buried crates and drums with snow on their tops, and lone survey stakes with orange tops.
fn caches(d: &mut Dressing, gr: &Ground, level: &Level) {
    const GRID: f32 = 38.0;
    let bodies = [Paint::WoodDark, Paint::Box(2), Paint::Box(5), Paint::RackBlue];
    let drums = [paint_for(Tone::PlaneOrange), Paint::HullRed, Paint::RackBlue, Paint::Olive];
    let crest = paint_for(Tone::SnowCrest);
    for gy in 0..(800.0 / GRID) as i32 + 1 {
        for gx in 0..(960.0 / GRID) as i32 + 1 {
            let (x, y) = (gx as f32 * GRID + GRID / 2.0, gy as f32 * GRID + GRID / 2.0);
            let pick = hash01(x, y, 61);
            let c = Vec2::new(x + (hash01(x, y, 62) - 0.5) * 24.0, y + (hash01(x, y, 63) - 0.5) * 24.0);
            if pick < 0.22 {
                // a small cache: one to three pieces
                if open(gr, c.x, c.y, 2.0).is_none() {
                    continue;
                }
                let n = 1 + (hash01(x, y, 64) * 3.0) as usize;
                let mut placed: Vec<Vec2> = Vec::new();
                for i in 0..n {
                    let s = 70 + i as u32 * 5;
                    let p = c + Vec2::new(hash01(x, y, s) - 0.5, hash01(x, y, s + 1) - 0.5) * 3.5;
                    // apart, so no two pieces share a face
                    if placed.iter().any(|q| q.distance(p) < 1.6) {
                        continue;
                    }
                    placed.push(p);
                    let z = gr.z(p.x, p.y);
                    if open(gr, p.x, p.y, 1.0).is_none() || !clear(level, p, Vec2::splat(1.0), z + 0.6, z + 2.2) {
                        continue;
                    }
                    let low = gr.max_near(p.x, p.y, 0.8);
                    let vis = 0.22 + 0.12 * hash01(x, y, s + 2);
                    let foot = z - 0.35 - 0.03 * i as f32;
                    let colour = (hash01(x, y, s + 3) * 4.0) as usize % 4;
                    if hash01(x, y, s + 4) < 0.6 {
                        let half = Vec2::splat(0.45 + 0.2 * hash01(x, y, s + 5));
                        let yaw = hash01(x, y, s + 6) * std::f32::consts::TAU;
                        let top = low + vis;
                        block(&mut d.low, bodies[colour], p, half, yaw, foot, top, 0.0);
                        block(&mut d.low, crest, p, half - Vec2::splat(0.05), yaw, top, top + 0.07, 0.04);
                    } else {
                        let top = low + vis;
                        d.low.prism(drums[colour], p.extend(foot), p.extend(top), 0.3, 10);
                        d.low.prism(crest, p.extend(top), p.extend(top + 0.06), 0.26, 10);
                    }
                    d.counts.crates += 1;
                }
            } else if pick < 0.6 {
                // a survey stake, or (one in three) a tall marker pole with a flag: the open snow's vertical breakup
                let z = gr.z(c.x, c.y);
                let tall = hash01(x, y, 65) < 0.35;
                let top = if tall { 2.8 } else { 1.3 };
                if open(gr, c.x, c.y, 0.0).is_none() || !clear(level, c, Vec2::splat(0.6), z + 0.1, z + top + 0.3) {
                    continue;
                }
                d.markers.cuboid(
                    Paint::Bark,
                    Vec3::new(c.x - 0.025, c.y - 0.025, z - 0.3),
                    Vec3::new(c.x + 0.025, c.y + 0.025, z + top),
                );
                d.markers.cuboid(
                    paint_for(Tone::PlaneOrange),
                    Vec3::new(c.x - 0.035, c.y - 0.035, z + top - 0.25),
                    Vec3::new(c.x + 0.035, c.y + 0.035, z + top + 0.02),
                );
                if tall {
                    d.markers.cuboid(
                        paint_for(Tone::Beacon),
                        Vec3::new(c.x + 0.025, c.y - 0.01, z + top - 0.6),
                        Vec3::new(c.x + 0.5, c.y + 0.01, z + top - 0.3),
                    );
                }
                d.counts.stakes += 1;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::harbour::mesh::to_design;

    fn dressing() -> (Dressing, Level) {
        let (level, _) = vetf_sim::maps::new_maps::rimewell::build_art();
        (build(&level), level)
    }

    fn verts(m: &ArtMesh) -> impl Iterator<Item = Vec3> + '_ {
        m.parts.values().flat_map(|p| p.positions.iter()).map(|v| to_design(Vec3::from_array(*v)))
    }

    /// The open ground is dressed: bands, sastrugi fields, ruts along most of the road, every thin-ice panel, lips
    /// and flags along the crevasses, caches and stakes.
    #[test]
    fn the_open_ground_is_dressed() {
        let (d, _) = dressing();
        let c = d.counts;
        eprintln!("{c:?}");
        let road: f32 = g::ROAD.windows(2).map(|w| Vec2::from(w[0]).distance(Vec2::from(w[1]))).sum();
        assert!(c.bands >= 60, "{c:?}");
        assert!(c.sastrugi >= 600, "{c:?}");
        assert!(c.rut_m >= road * 2.0 * 0.85, "ruts {} of {}", c.rut_m, road * 2.0);
        let panels = ice::panels(&Data::embedded().thin_ice).len();
        // all but the few on the west drift's foot
        assert!(c.panels as f32 >= panels as f32 * 0.95, "{} of {panels} thin-ice panels drawn", c.panels);
        assert!(c.lips >= 80 && c.crevasse_flags >= 20, "{c:?}");
        assert!(c.crates >= 15 && c.stakes >= 30, "{c:?}");
    }

    /// Nothing without collision looks like cover: every low piece stays under [`MAX_RISE`] over the ground round it.
    #[test]
    fn the_dressing_is_never_cover() {
        let (d, _) = dressing();
        let gr = Ground::new();
        for v in verts(&d.low) {
            let over = v.z - gr.max_near(v.x, v.y, 1.5);
            assert!(over <= MAX_RISE + 0.01, "a low piece rises {over:.2} m at {v}");
        }
    }

    /// The dressing stands clear of every brush (nothing of it pokes into a wall, a drift or a sledge).
    #[test]
    fn the_dressing_stands_clear_of_the_brushes() {
        let (d, level) = dressing();
        let gr = Ground::new();
        for v in verts(&d.low).chain(verts(&d.markers)) {
            if v.z > gr.z(v.x, v.y) + 0.05 {
                assert!(
                    level.world.box_free(Vec3::new(v.x, v.z, -v.y), Vec3::splat(0.004)),
                    "the dressing is inside a brush at {v}"
                );
            }
        }
    }

    /// The decals float just over the drawn ground everywhere (never under it, never visibly off it).
    #[test]
    fn the_decals_lie_on_the_ground() {
        let (d, _) = dressing();
        let gr = Ground::new();
        for v in verts(&d.decals) {
            let over = v.z - gr.z(v.x, v.y);
            assert!((0.025..=0.08).contains(&over), "a decal at {v} is {over:.3} m over the ground");
        }
    }
}
