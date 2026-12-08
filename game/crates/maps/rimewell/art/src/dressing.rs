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
use vetf_map_rimewell::{ground as g, ice};
use vetf_sim::level::Level;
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
pub(super) fn open(gr: &Ground, x: f32, y: f32, margin: f32) -> Option<g::Surface> {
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
pub(super) fn clear(level: &Level, c: Vec2, half: Vec2, z0: f32, z1: f32) -> bool {
    let centre = Vec3::new(c.x, (z0 + z1) / 2.0, -c.y);
    level.world.box_free(centre, Vec3::new(half.x, (z1 - z0) / 2.0, half.y))
}

pub(super) fn tri(m: &mut ArtMesh, paint: Paint, a: Vec3, b: Vec3, c: Vec3) {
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
    super::surface::build(&mut d, &gr, level);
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
                _ => Paint::SnowCrust,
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

/// The train's ruts up the knoll road (the traverse road's are drawn with its bed: `surface`).
fn ruts(d: &mut Dressing, gr: &Ground, level: &Level) {
    const HALF: f32 = 0.3;
    let paint = Paint::SnowRut;
    let on_road = |gr: &Ground, v: Vec2| {
        gr.slope(v.x, v.y) < 20.0
            && g::crevasse_depth(v.x, v.y).is_none()
            && clear(level, v, Vec2::splat(0.05), gr.z(v.x, v.y) + 0.1, gr.z(v.x, v.y) + 1.0)
    };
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
            // fields, not an even scatter: only where the wind scours (a broad noise), and not every cell there
            if super::surface::noise(x, y, 120.0, 35) < 0.05 || hash01(x, y, 31) > 0.7 {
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
                open_hexa(&mut d.low, Paint::SnowShade, [ma, mb, f2, f3, ca, cb, c2, c3]);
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

/// The open snow's work sites, few and far apart so each reads on its own: a flagged fuel cache (drums of one colour
/// sunk in a drift), a survey line (stakes in a row, a pennant line strung between them), an instrument mast on its
/// guys with a half-buried logger box. Nothing here is cover: the drums and boxes show under [`MAX_RISE`], the
/// stakes, poles and guys are a pole's width.
fn caches(d: &mut Dressing, gr: &Ground, level: &Level) {
    const GRID: f32 = 96.0;
    let crest = paint_for(Tone::SnowCrest);
    let drums = [paint_for(Tone::PlaneOrange), Paint::Box(0), Paint::Box(1), Paint::Box(7)];
    for gy in 0..(800.0 / GRID) as i32 + 1 {
        for gx in 0..(960.0 / GRID) as i32 + 1 {
            let (x, y) = (gx as f32 * GRID + GRID / 2.0, gy as f32 * GRID + GRID / 2.0);
            let pick = hash01(x, y, 61);
            let c = Vec2::new(x + (hash01(x, y, 62) - 0.5) * 50.0, y + (hash01(x, y, 63) - 0.5) * 50.0);
            if open(gr, c.x, c.y, 4.0).is_none() {
                continue;
            }
            let yaw = (WIND_DEG + 90.0).to_radians() + (hash01(x, y, 66) - 0.5) * 0.6;
            let (u, v) = (Vec2::from_angle(yaw), Vec2::from_angle(yaw).perp());
            if pick < 0.4 {
                // a fuel cache: two rows of drums sunk in the snow, one colour, a flag pole at its upwind end
                let paint = drums[(hash01(x, y, 64) * 4.0) as usize % 4];
                let (cols, rows) = (2 + (hash01(x, y, 65) * 3.0) as usize, 2);
                let mut any = false;
                for i in 0..cols {
                    for j in 0..rows {
                        let p = c + u * (i as f32 - (cols - 1) as f32 / 2.0) * 0.72 + v * (j as f32 - 0.5) * 0.72;
                        let z = gr.z(p.x, p.y);
                        if open(gr, p.x, p.y, 1.0).is_none() || !clear(level, p, Vec2::splat(0.6), z + 0.5, z + 2.2) {
                            continue;
                        }
                        let low = gr.max_near(p.x, p.y, 0.8);
                        let top = low + 0.26 + 0.08 * hash01(p.x, p.y, 67);
                        d.low.prism(paint, p.extend(z - 0.4), p.extend(top), 0.29, 12);
                        d.low.prism(Paint::SteelDark, p.extend(top - 0.12), p.extend(top - 0.1), 0.3, 12);
                        d.low.prism(crest, p.extend(top), p.extend(top + 0.05), 0.25, 12);
                        d.counts.crates += 1;
                        any = true;
                    }
                }
                if any {
                    let f = c - u * ((cols as f32) * 0.36 + 0.9);
                    pole(d, gr, level, f, 2.6, Some(paint_for(Tone::Beacon)));
                }
            } else if pick < 0.72 {
                // a survey line: stakes every 6 m along the wind's cross, a pennant line strung between their tops
                let n = 5 + (hash01(x, y, 68) * 4.0) as usize;
                let mut prev: Option<Vec3> = None;
                for i in 0..n {
                    let p = c + u * (i as f32 - (n - 1) as f32 / 2.0) * 6.0;
                    let Some(top) = pole(d, gr, level, p, 1.4, None) else {
                        prev = None;
                        continue;
                    };
                    // the line only where nothing stands under it
                    let strung = |a: Vec3, b: Vec3| {
                        (1..12).all(|k| {
                            let q = a.lerp(b, k as f32 / 12.0);
                            clear(level, q.truncate(), Vec2::splat(0.15), q.z - 0.35, q.z + 0.05)
                        })
                    };
                    if let Some(a) = prev.filter(|a| strung(*a, top - Vec3::Z * 0.08)) {
                        let b = top - Vec3::Z * 0.08;
                        d.markers.bar(Paint::SteelDark, a, b, 0.012);
                        let len = a.distance(b);
                        let k = (len / 1.2) as usize;
                        for s in 1..k {
                            let q = a.lerp(b, s as f32 / k as f32)
                                - Vec3::Z * 0.04 * (1.0 - (2.0 * s as f32 / k as f32 - 1.0).powi(2));
                            let paint = if s % 2 == 0 { paint_for(Tone::PlaneOrange) } else { Paint::Box(5) };
                            let dir = (b - a).normalize();
                            let tri = [q - dir * 0.09, q + dir * 0.09, q - Vec3::Z * 0.2];
                            let n = dir.cross(Vec3::Z).normalize();
                            d.markers.poly(paint, &tri, n);
                            d.markers.poly(paint, &[tri[1], tri[0], tri[2]], -n);
                        }
                    }
                    prev = Some(top - Vec3::Z * 0.08);
                }
            } else if pick < 0.88 {
                // an instrument mast: a thin three-legged lattice on its guys, a logger box sunk by its foot
                let z = gr.z(c.x, c.y);
                let h = 7.0 + 3.0 * hash01(x, y, 69);
                if !clear(level, c, Vec2::splat(h * 0.5), z + 0.1, z + h + 0.9) {
                    continue;
                }
                let legs: Vec<Vec3> = (0..3)
                    .map(|k| (c + Vec2::from_angle(k as f32 * std::f32::consts::TAU / 3.0 + yaw) * 0.16).extend(0.0))
                    .collect();
                for l in &legs {
                    d.markers.bar(
                        Paint::Steel,
                        l.with_z(z - 0.2),
                        (c.extend(0.0) + (*l - c.extend(0.0)) * 0.6).with_z(z + h),
                        0.035,
                    );
                }
                let rungs = (h / 0.9) as usize;
                for r in 1..rungs {
                    let zr = z + r as f32 * 0.9;
                    let shrink = 1.0 - 0.4 * (zr - z) / h;
                    for k in 0..3 {
                        let (a, b) = (legs[k], legs[(k + 1) % 3]);
                        let at = |p: Vec3| (c.extend(0.0) + (p - c.extend(0.0)) * shrink).with_z(zr);
                        d.markers.bar(Paint::Steel, at(a), at(b), 0.018);
                    }
                }
                // the instruments: a cup anemometer's cross and a vane at the top, a beacon
                let top = c.extend(z + h);
                d.markers.bar(Paint::SteelDark, top, top + Vec3::Z * 0.6, 0.03);
                d.markers.bar(
                    Paint::SteelDark,
                    top + Vec3::new(-0.35, 0.0, 0.5),
                    top + Vec3::new(0.35, 0.0, 0.5),
                    0.02,
                );
                d.markers.bar(
                    Paint::SteelDark,
                    top + Vec3::new(0.0, -0.35, 0.5),
                    top + Vec3::new(0.0, 0.35, 0.5),
                    0.02,
                );
                d.markers.prism(paint_for(Tone::Beacon), top + Vec3::Z * 0.6, top + Vec3::Z * 0.72, 0.05, 6);
                // the guys: three, out to anchors in the snow
                for k in 0..3 {
                    let dir = Vec2::from_angle(k as f32 * std::f32::consts::TAU / 3.0 + yaw + 0.5);
                    let anchor = c + dir * (h * 0.45);
                    let za = gr.z(anchor.x, anchor.y);
                    d.markers.bar(
                        Paint::SteelDark,
                        (c + dir * 0.1).extend(z + h * 0.8),
                        anchor.extend(za + 0.05),
                        0.01,
                    );
                    d.markers.cuboid(
                        Paint::SteelDark,
                        (anchor - Vec2::splat(0.05)).extend(za - 0.1),
                        (anchor + Vec2::splat(0.05)).extend(za + 0.12),
                    );
                }
                // the logger box, half sunk, its lid in snow
                let b = c + v * 1.6;
                let zb = gr.z(b.x, b.y);
                if open(gr, b.x, b.y, 1.0).is_some() && clear(level, b, Vec2::splat(0.6), zb + 0.5, zb + 2.0) {
                    let low = gr.max_near(b.x, b.y, 0.8);
                    let top = low + 0.3;
                    block(&mut d.low, paint_for(Tone::PlaneOrange), b, Vec2::new(0.4, 0.28), yaw, zb - 0.3, top, 0.0);
                    block(&mut d.low, crest, b, Vec2::new(0.36, 0.24), yaw, top, top + 0.05, 0.03);
                    d.counts.crates += 1;
                }
                d.counts.stakes += 1;
            }
        }
    }
}

/// A bamboo pole at `p`, `top` metres tall, an orange cap, and a flag if given: its top (`None` where it would stand
/// in something).
fn pole(d: &mut Dressing, gr: &Ground, level: &Level, p: Vec2, top: f32, flag: Option<Paint>) -> Option<Vec3> {
    let z = gr.z(p.x, p.y);
    if open(gr, p.x, p.y, 0.0).is_none() || !clear(level, p, Vec2::splat(0.6), z + 0.1, z + top + 0.3) {
        return None;
    }
    d.markers.cuboid(
        Paint::Bark,
        Vec3::new(p.x - 0.025, p.y - 0.025, z - 0.3),
        Vec3::new(p.x + 0.025, p.y + 0.025, z + top),
    );
    d.markers.cuboid(
        paint_for(Tone::PlaneOrange),
        Vec3::new(p.x - 0.035, p.y - 0.035, z + top - 0.22),
        Vec3::new(p.x + 0.035, p.y + 0.035, z + top + 0.02),
    );
    if let Some(paint) = flag {
        d.markers.cuboid(
            paint,
            Vec3::new(p.x + 0.025, p.y - 0.01, z + top - 0.6),
            Vec3::new(p.x + 0.55, p.y + 0.01, z + top - 0.28),
        );
    }
    d.counts.stakes += 1;
    Some(Vec3::new(p.x, p.y, z + top))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::harbour::mesh::to_design;
    use vetf_map_rimewell::data::Data;

    fn dressing() -> (Dressing, Level) {
        let (level, _) = vetf_map_rimewell::build_art();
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
        assert!(c.sastrugi >= 300, "{c:?}");
        assert!(c.rut_m >= road * 2.0 * 0.85, "ruts {} of {}", c.rut_m, road * 2.0);
        let panels = ice::panels(&Data::embedded().thin_ice).len();
        // all but the few on the west drift's foot
        assert!(c.panels as f32 >= panels as f32 * 0.95, "{} of {panels} thin-ice panels drawn", c.panels);
        assert!(c.lips >= 80 && c.crevasse_flags >= 20, "{c:?}");
        assert!(c.crates >= 30 && c.stakes >= 60, "{c:?}");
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
