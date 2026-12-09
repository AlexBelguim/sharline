//! LANTERN REEF's outbuildings and the wreck, dressed (Harbour Yard's standard: every man-made surface has detail in
//! its geometry). Nothing here collides: it is trim on the faces of the collision's own prisms (which `kit::prism`
//! still draws), a hand's width proud of them: plinths, ribs and panel seams, fascias with the district's stripe,
//! portholes and window bands lit from inside, hatches, pipe runs on brackets, wall lamps, roof kit, and growth
//! (barnacles, weed) at the foot of old walls. The wreck Kittiwake gets its plating, frames, wheelhouse windows,
//! funnel, mast, rudder and propeller, anchor and chain.

use crate::harbour::Paint;
use crate::harbour::mesh::{ArtMesh, TILE_M, hash01, to_bevy};
use bevy::prelude::*;
use vetf_map_lantern_reef::geom::{centre, dir};
use vetf_map_lantern_reef::layout::{self, BoxDef};
use vetf_map_lantern_reef::{Dist, Piece, Role};

/// A frame on the plan: an origin and two unit vectors (design frame), z up. Local (x, y, z) in metres.
#[derive(Debug, Clone, Copy)]
pub struct Fr {
    pub o: Vec3,
    pub ux: Vec2,
    pub uy: Vec2,
}

impl Fr {
    /// At `o`, its x turned `yaw_deg` counter-clockwise from east.
    pub fn new(o: Vec3, yaw_deg: f32) -> Fr {
        let (s, c) = yaw_deg.to_radians().sin_cos();
        Fr { o, ux: Vec2::new(c, s), uy: Vec2::new(-s, c) }
    }

    /// At `o`, its x along `ux` (a unit vector).
    pub fn along(o: Vec3, ux: Vec2) -> Fr {
        Fr { o, ux, uy: ux.perp() }
    }

    pub fn p(&self, x: f32, y: f32, z: f32) -> Vec3 {
        self.o + (self.ux * x + self.uy * y).extend(z)
    }

    /// A direction (no origin).
    pub fn v(&self, x: f32, y: f32, z: f32) -> Vec3 {
        (self.ux * x + self.uy * y).extend(z)
    }

    /// The same frame moved by a local offset.
    pub fn at(&self, x: f32, y: f32, z: f32) -> Fr {
        Fr { o: self.p(x, y, z), ..*self }
    }

    /// The same frame turned `deg` counter-clockwise about its origin.
    pub fn turned(&self, deg: f32) -> Fr {
        let (s, c) = deg.to_radians().sin_cos();
        Fr { o: self.o, ux: self.ux * c + self.uy * s, uy: self.uy * c - self.ux * s }
    }

    /// A box between two local corners. A long box of a paint drawn over others is cut into [`TILE_M`] pieces.
    #[allow(clippy::too_many_arguments)]
    pub fn b(&self, m: &mut ArtMesh, paint: Paint, x0: f32, y0: f32, z0: f32, x1: f32, y1: f32, z1: f32) {
        if (x1 - x0).abs() < 1e-4 || (y1 - y0).abs() < 1e-4 || (z1 - z0).abs() < 1e-4 {
            return;
        }
        let n = if paint.layer() > 0 { ((x1 - x0).abs() / TILE_M).ceil().max(1.0) as usize } else { 1 };
        for i in 0..n {
            let (a, b) = (x0 + (x1 - x0) * i as f32 / n as f32, x0 + (x1 - x0) * (i + 1) as f32 / n as f32);
            m.hexa(
                paint,
                [
                    self.p(a, y0, z0),
                    self.p(b, y0, z0),
                    self.p(b, y1, z0),
                    self.p(a, y1, z0),
                    self.p(a, y0, z1),
                    self.p(b, y0, z1),
                    self.p(b, y1, z1),
                    self.p(a, y1, z1),
                ],
            );
        }
    }

    /// A box whose top follows `top(x, y)` (a deck that lists, a gunwale that sinks).
    #[allow(clippy::too_many_arguments)]
    pub fn bz(
        &self,
        m: &mut ArtMesh,
        paint: Paint,
        x0: f32,
        y0: f32,
        x1: f32,
        y1: f32,
        bottom: &dyn Fn(f32, f32) -> f32,
        top: &dyn Fn(f32, f32) -> f32,
    ) {
        let c = [(x0, y0), (x1, y0), (x1, y1), (x0, y1)];
        let lo = c.map(|(x, y)| self.p(x, y, bottom(x, y)));
        let hi = c.map(|(x, y)| self.p(x, y, top(x, y)));
        m.hexa(paint, [lo[0], lo[1], lo[2], lo[3], hi[0], hi[1], hi[2], hi[3]]);
    }

    /// A round bar or drum between two local points.
    pub fn c(&self, m: &mut ArtMesh, paint: Paint, a: (f32, f32, f32), b: (f32, f32, f32), r: f32, sides: u32) {
        m.frustum(paint, self.p(a.0, a.1, a.2), self.p(b.0, b.1, b.2), r, r, sides);
    }

    /// A cone or taper between two local points.
    #[allow(clippy::too_many_arguments)]
    pub fn f(
        &self,
        m: &mut ArtMesh,
        paint: Paint,
        a: (f32, f32, f32),
        b: (f32, f32, f32),
        r0: f32,
        r1: f32,
        sides: u32,
    ) {
        m.frustum(paint, self.p(a.0, a.1, a.2), self.p(b.0, b.1, b.2), r0, r1, sides);
    }

    /// A square bar between two local points.
    pub fn bar(&self, m: &mut ArtMesh, paint: Paint, a: (f32, f32, f32), b: (f32, f32, f32), w: f32) {
        m.bar(paint, self.p(a.0, a.1, a.2), self.p(b.0, b.1, b.2), w);
    }
}

/// Adds `w` (built at the origin, design frame, as Harbour's prop catalog builds) at `at`, turned `yaw_deg`
/// counter-clockwise and scaled by `k`.
pub fn place(m: &mut ArtMesh, w: &ArtMesh, at: Vec3, yaw_deg: f32, k: f32) {
    // design yaw about z is Bevy's about y
    let rot = Quat::from_rotation_y(yaw_deg.to_radians());
    let t = to_bevy(at);
    for (&paint, p) in &w.parts {
        let part = m.parts.entry(paint).or_default();
        let base = part.positions.len() as u32;
        part.positions.extend(p.positions.iter().map(|v| (rot * (Vec3::from_array(*v) * k) + t).to_array()));
        part.normals.extend(p.normals.iter().map(|n| (rot * Vec3::from_array(*n)).to_array()));
        part.indices.extend(p.indices.iter().map(|i| i + base));
    }
}

/// One of Harbour's catalog props, its footprint's middle at `at` (its bottom on `at.z`), its front turned `yaw_deg`.
pub fn prop(m: &mut ArtMesh, id: &str, at: Vec3, yaw_deg: f32, k: f32) {
    let Some(p) = crate::harbour::props::CATALOG.iter().find(|p| p.id == id) else { return };
    let w = crate::harbour::props::mesh(p);
    let f = Fr::new(at, yaw_deg);
    place(m, &w, f.p(-p.size.0 * k / 2.0, -p.size.1 * k / 2.0, 0.0), yaw_deg, k);
}

/// A round window on a face: a dark ring `r` wide standing `out` (a unit vector) proud of `p`, and its glass.
pub fn porthole(m: &mut ArtMesh, p: Vec3, out: Vec3, r: f32, glass: Paint) {
    m.frustum(Paint::WindowFrame, p, p + out * 0.14, r, r * 0.94, 12);
    m.frustum(glass, p + out * 0.15, p + out * 0.18, r * 0.7, r * 0.7, 12);
}

/// A cluster of barnacles on a face at `p` (`out` its normal, `a` and `b` two unit vectors in the face).
pub fn barnacles(m: &mut ArtMesh, p: Vec3, out: Vec3, a: Vec3, b: Vec3, seed: f32) {
    let n = 4 + (hash01(seed, 1.0, 11) * 5.0) as usize;
    for i in 0..n {
        let fi = i as f32;
        let (da, db) = (hash01(seed, fi, 12) - 0.5, hash01(fi, seed, 13) - 0.5);
        let r = 0.07 + hash01(seed + fi, 3.0, 14) * 0.11;
        // each leans its own way (no two caps in one plane, none in a wall's), its foot sunk in the face
        let lean = |d: f32| (0.07 + d.abs() * 0.2).copysign(d);
        let dir = (out + a * lean(da) + b * lean(db)).normalize();
        let q = p + a * da * 0.9 + b * db * 0.7 - out * (r * 0.22);
        m.frustum(Paint::Barnacle, q, q + dir * (r * 1.12), r, r * 0.55, 6);
    }
}

/// A tuft of weed on the ground at `base`: a few short blades leaning apart.
pub fn weed(m: &mut ArtMesh, base: Vec3, h: f32, seed: f32) {
    let n = 3 + (hash01(seed, 2.0, 21) * 3.0) as usize;
    for i in 0..n {
        let fi = i as f32;
        let a = (fi / n as f32 + hash01(seed, fi, 22) * 0.3) * std::f32::consts::TAU;
        let lean = Vec3::new(a.cos(), a.sin(), 0.0) * h * (0.2 + hash01(fi, seed, 23) * 0.35);
        let hh = h * (0.6 + hash01(seed + fi, 5.0, 24) * 0.5);
        let paint = if i % 2 == 0 { Paint::Kelp } else { Paint::KelpTip };
        m.frustum(paint, base + lean * 0.2, base + lean + Vec3::Z * hh, 0.07, 0.0, 3);
    }
}

// ---------------------------------------------------------------------------------------------- the buildings

/// A building's colours and windows.
#[derive(Debug, Clone, Copy)]
pub struct Style {
    pub wall: Paint,
    pub plinth: Paint,
    pub rib: Paint,
    /// The district's stripe (the fascia's band, hatches, the wainscot's line).
    pub accent: Paint,
    /// What its windows glow with.
    pub glow: Paint,
    pub pipe: Paint,
    /// The portholes' rows (z of their middles).
    pub rows: &'static [f32],
    /// A band of windows (z from, to) instead of a row of portholes.
    pub band: Option<(f32, f32)>,
}

/// An outbuilding: its box, its district and its style.
#[derive(Debug, Clone, Copy)]
pub struct House {
    pub b: BoxDef,
    pub dist: Dist,
    pub st: Style,
}

/// The five outbuildings (MAP.md 14's palette: the Wet Dock yellow and navy, the Ventworks safety orange on warm grey,
/// the Archive ice blue and white, the capsules' orange; the Dry Dock warm grey with the city's teal band).
pub fn houses() -> [House; 5] {
    use Paint::*;
    [
        House {
            b: layout::ARCHIVE,
            dist: Dist::Archive,
            st: Style {
                wall: Render,
                plinth: Plinth,
                rib: Trim,
                accent: StsBlue,
                glow: Skylight,
                pipe: Steel,
                rows: &[],
                band: Some((9.2, 11.4)),
            },
        },
        House {
            b: layout::WET_DOCK,
            dist: Dist::WetDock,
            st: Style {
                wall: Render,
                plinth: HullBlue,
                rib: HullBlue,
                accent: CraneYellow,
                glow: Lamp,
                pipe: CraneYellow,
                rows: &[9.4],
                band: None,
            },
        },
        House {
            b: layout::DRY_DOCK,
            dist: Dist::DryDock,
            st: Style {
                wall: Apron,
                plinth: Plinth,
                rib: Roof,
                accent: SignTeal,
                glow: Lamp,
                pipe: Steel,
                rows: &[8.6, 14.4],
                band: None,
            },
        },
        House {
            b: layout::VENTWORKS,
            dist: Dist::Ventworks,
            st: Style {
                wall: Apron,
                plinth: Plinth,
                rib: Roof,
                accent: SignalOrange,
                glow: Lamp,
                pipe: SignalOrange,
                rows: &[9.6, 16.0],
                band: None,
            },
        },
        House {
            b: layout::CAPSULE_BAY,
            dist: Dist::Bubbles,
            st: Style {
                wall: Render,
                plinth: Plinth,
                rib: Steel,
                accent: CoralOrange,
                glow: Lamp,
                pipe: Steel,
                rows: &[],
                band: None,
            },
        },
    ]
}

/// The house a wall of district `dist` belongs to, if it is one's outer wall.
pub fn house_of(dist: Dist) -> Option<House> {
    houses().into_iter().find(|h| h.dist == dist)
}

/// The fascia's and the stripe's depth under a building's top.
const FASCIA: f32 = 0.9;
const STRIPE: f32 = 0.4;
/// The plinth's height and the bay between ribs.
const PLINTH: f32 = 1.2;
const BAY: f32 = 4.0;

/// Dresses every outer wall piece of the five buildings, both faces, their roofs and corners.
pub fn buildings(m: &mut ArtMesh, pieces: &[Piece]) {
    let hs = houses();
    for p in pieces {
        if p.role != Role::Wall || p.prism.pts.len() != 4 || !p.prism.top.is_flat() || !p.prism.bottom.is_flat() {
            continue;
        }
        let c = centre(&p.prism.pts);
        for h in hs.iter().filter(|h| h.dist == p.dist) {
            let (x0, y0, x1, y1) = h.b.r;
            let ds = [c.y - y0, x1 - c.x, y1 - c.y, c.x - x0];
            if ds.iter().any(|d| *d < -0.01) {
                continue;
            }
            let side = (0..4).min_by(|a, b| ds[*a].total_cmp(&ds[*b])).unwrap();
            if ds[side] > 0.45 {
                continue;
            }
            let f = face(&h.b, side);
            let local: Vec<(f32, f32)> = p
                .prism
                .pts
                .iter()
                .map(|q| ((*q - f.o.truncate()).dot(f.ux), (*q - f.o.truncate()).dot(f.uy)))
                .collect();
            let span = |outer: bool| {
                let xs: Vec<f32> = local.iter().filter(|l| (l.1 > -0.25) == outer).map(|l| l.0).collect();
                (xs.iter().copied().fold(f32::INFINITY, f32::min), xs.iter().copied().fold(f32::NEG_INFINITY, f32::max))
            };
            let (z0, z1) = (p.prism.bottom.z, p.prism.top.z);
            let (s0, s1) = span(true);
            if s1 - s0 > 0.05 {
                outer(m, &f, h, side, s0, s1, z0, z1);
            }
            let (i0, i1) = span(false);
            if i1 - i0 > 0.05 {
                let fi = Fr { o: f.p(0.0, -layout::WALL_T, 0.0), ux: f.ux, uy: -f.uy };
                inner(m, &fi, h, i0, i1, z0, z1);
            }
        }
    }
    for h in &hs {
        roof(m, h);
    }
    sea_door(m);
}

/// The frame of a building's side (0 south, 1 east, 2 north, 3 west): x along the wall in world metres, y outward
/// from the outer face, z up from the sand.
fn face(b: &BoxDef, side: usize) -> Fr {
    let (x0, y0, x1, y1) = b.r;
    match side {
        0 => Fr { o: Vec3::new(0.0, y0, 0.0), ux: Vec2::X, uy: Vec2::NEG_Y },
        1 => Fr { o: Vec3::new(x1, 0.0, 0.0), ux: Vec2::Y, uy: Vec2::X },
        2 => Fr { o: Vec3::new(0.0, y1, 0.0), ux: Vec2::X, uy: Vec2::Y },
        _ => Fr { o: Vec3::new(x0, 0.0, 0.0), ux: Vec2::Y, uy: Vec2::NEG_X },
    }
}

/// The ribs' places along a wall between `s0` and `s1` (world metres along it, the same on every piece of the wall).
fn ribs(s0: f32, s1: f32, inset: f32) -> impl Iterator<Item = f32> {
    let k0 = ((s0 + inset - 2.0) / BAY).ceil() as i32;
    let k1 = ((s1 - inset - 2.0) / BAY).floor() as i32;
    (k0..=k1).map(|k| k as f32 * BAY + 2.0)
}

/// The bays' middles along a wall (between the ribs).
fn bays(s0: f32, s1: f32, inset: f32) -> impl Iterator<Item = f32> {
    let k0 = ((s0 + inset) / BAY).ceil() as i32;
    let k1 = ((s1 - inset) / BAY).floor() as i32;
    (k0..=k1).map(|k| k as f32 * BAY)
}

#[allow(clippy::too_many_arguments)]
fn outer(m: &mut ArtMesh, f: &Fr, h: &House, side: usize, s0: f32, s1: f32, z0: f32, z1: f32) {
    let st = &h.st;
    let top = h.b.top;
    let salt = side as u32 + 40;
    // the plinth
    if z0 < PLINTH {
        f.b(m, st.plinth, s0 + 0.012, -0.02, z0 + 0.012, s1 - 0.012, 0.14, (z1 - 0.011).min(PLINTH));
        f.b(m, Paint::SteelDark, s0, 0.125, (z1 - 0.011).min(PLINTH) - 0.1, s1, 0.17, (z1 - 0.011).min(PLINTH));
    }
    // the fascia and the district's stripe under it
    let (fz, sz) = (top - FASCIA, top - FASCIA - STRIPE);
    if z1 > fz {
        f.b(m, Paint::Trim, s0 + 0.013, -0.03, fz.max(z0 + 0.011), s1 - 0.013, 0.22, z1 - 0.011);
    }
    if z1 > sz && z0 < fz {
        f.b(m, st.accent, s0 + 0.014, -0.04, sz.max(z0 + 0.011), s1 - 0.014, 0.12, fz.min(z1 - 0.011));
    }
    // ribs from the plinth to the stripe
    let (r0, r1) = (z0.max(PLINTH), (z1 - 0.011).min(sz));
    if r1 - r0 > 0.3 {
        for s in ribs(s0, s1, 0.3) {
            f.b(m, st.rib, s - 0.2, -0.05, r0 + 0.011, s + 0.2, 0.18, r1 - 0.011);
            // a wall lamp on every other rib, under the stripe
            let k = ((s - 2.0) / BAY).round() as i32;
            if k.rem_euclid(2) == 0 && r1 > sz - 0.01 && r1 - r0 > 2.5 {
                let z = sz - 0.9;
                f.b(m, Paint::SteelDark, s - 0.3, 0.18, z, s + 0.3, 0.75, z + 0.14);
                f.b(m, Paint::SteelDark, s - 0.06, 0.18, z - 0.4, s + 0.06, 0.3, z);
                f.b(m, Paint::Lamp, s - 0.22, 0.32, z - 0.08, s + 0.22, 0.7, z);
            }
        }
        // panel seams between the ribs
        let mut z = PLINTH + 3.1;
        while z < r1 - 0.6 {
            if z > r0 + 0.3 {
                f.b(m, Paint::CladdingRib, s0 + 0.03, -0.06, z, s1 - 0.03, 0.045, z + 0.09);
            }
            z += 3.1;
        }
    }
    // windows: a row of portholes in every bay, or a band of glazing
    if let Some((b0, b1)) = st.band {
        if z0 < b0 - 0.2 && z1 > b1 + 0.2 {
            for s in bays(s0, s1, 1.9) {
                f.b(m, Paint::WindowFrame, s - 1.7, -0.07, b0 - 0.12, s + 1.7, 0.1, b1 + 0.12);
                for (a, b) in [(-1.58, -0.06), (0.06, 1.58)] {
                    let lit = hash01(s + a, top, salt) < 0.8;
                    f.b(m, if lit { st.glow } else { Paint::Glass }, s + a, 0.1, b0, s + b, 0.13, b1);
                }
                f.b(m, Paint::Trim, s - 1.8, -0.08, b0 - 0.3, s + 1.8, 0.2, b0 - 0.12);
            }
        }
    } else {
        for &rz in st.rows {
            if z0 < rz - 1.0 && z1 > rz + 1.0 && rz < sz - 0.9 {
                for s in bays(s0, s1, 1.0) {
                    let lit = hash01(s, rz, salt) < 0.65;
                    porthole(m, f.p(s, 0.0, rz), f.v(0.0, 1.0, 0.0), 0.72, if lit { st.glow } else { Paint::Glass });
                }
            }
        }
    }
    if z0 > 0.01 {
        return;
    }
    // at the ground: a hatch now and then, a pipe run on brackets with a riser at each end, growth at the foot
    let len = s1 - s0;
    for s in bays(s0, s1, 1.2) {
        let k = (s / BAY).round() as i32;
        if k.rem_euclid(4) != 1 || z1 < 4.0 {
            continue;
        }
        f.b(m, Paint::SteelDark, s - 0.8, -0.09, PLINTH, s + 0.8, 0.12, PLINTH + 2.2);
        f.b(m, st.accent, s - 0.66, 0.12, PLINTH + 0.14, s + 0.66, 0.17, PLINTH + 2.06);
        m.frustum(Paint::Steel, f.p(s, 0.17, PLINTH + 1.1), f.p(s, 0.25, PLINTH + 1.1), 0.3, 0.3, 8);
        m.frustum(Paint::SteelDark, f.p(s, 0.25, PLINTH + 1.1), f.p(s, 0.31, PLINTH + 1.1), 0.09, 0.09, 6);
        for hz in [PLINTH + 0.5, PLINTH + 1.7] {
            f.b(m, Paint::SteelDark, s - 0.8, 0.125, hz, s - 0.6, 0.2, hz + 0.16);
        }
        f.b(m, Paint::SteelDark, s - 0.9, -0.1, PLINTH - 0.16, s + 0.9, 0.4, PLINTH);
    }
    if len > 6.0 && z1 > 5.0 {
        let pz = 4.3;
        let (a, b) = (s0 + 0.5, s1 - 0.5);
        f.c(m, st.pipe, (a, 0.42, pz), (b, 0.42, pz), 0.17, 8);
        for e in [a, b] {
            f.c(m, st.pipe, (e, 0.42, 0.02), (e, 0.42, pz + 0.17), 0.17, 8);
            f.c(m, Paint::SteelDark, (e, 0.42, 0.0), (e, 0.42, 0.25), 0.3, 8);
        }
        for s in ribs(s0, s1, 0.6) {
            f.b(m, Paint::SteelDark, s - 0.07, 0.18, pz - 0.3, s + 0.07, 0.62, pz - 0.2);
            f.c(m, Paint::SteelDark, (s - 0.09, 0.42, pz), (s + 0.09, 0.42, pz), 0.22, 8);
        }
        // a thin cable under it, clipped to the wall
        f.bar(m, Paint::Hazard, (a, 0.24, pz - 0.75), (b, 0.24, pz - 0.75), 0.06);
    }
    let n = (len / 2.6).floor() as i32;
    for i in 0..n {
        let s = s0 + (i as f32 + 0.2 + hash01(s0, i as f32, salt) * 0.6) * len / n as f32;
        let r = hash01(s, top, salt + 1);
        if r < 0.5 {
            let z = 0.25 + hash01(s, 2.0, salt) * 1.3;
            let y = if z < PLINTH { 0.14 } else { 0.0 };
            barnacles(m, f.p(s, y, z), f.v(0.0, 1.0, 0.0), f.v(1.0, 0.0, 0.0), Vec3::Z, s + z);
        } else if r < 0.86 {
            weed(m, f.p(s, 0.3 + hash01(s, 4.0, salt) * 0.5, 0.0), 0.5 + hash01(s, 5.0, salt) * 0.9, s);
        }
    }
}

fn inner(m: &mut ArtMesh, f: &Fr, h: &House, s0: f32, s1: f32, z0: f32, z1: f32) {
    let st = &h.st;
    let (floor, top) = (h.b.floor, h.b.top);
    if z1 <= floor + 0.05 {
        return;
    }
    let lo = z0.max(floor);
    // the wainscot and its line
    if lo < floor + 1.1 {
        f.b(m, st.rib, s0 + 0.012, -0.02, lo + 0.012, s1 - 0.012, 0.06, (z1 - 0.011).min(floor + 1.1));
    }
    if lo < floor + 1.24 && z1 > floor + 1.1 {
        f.b(m, st.accent, s0 + 0.013, -0.03, lo.max(floor + 1.1), s1 - 0.013, 0.08, (z1 - 0.011).min(floor + 1.24));
    }
    // the cornice
    if z1 > top - 0.5 {
        f.b(m, Paint::Trim, s0 + 0.014, -0.04, (top - 0.5).max(lo), s1 - 0.014, 0.12, z1 - 0.011);
    }
    // pilasters, a conduit, wall lamps
    let (r0, r1) = (lo.max(floor + 1.24), (z1 - 0.011).min(top - 0.5));
    if r1 - r0 > 0.3 {
        for s in ribs(s0, s1, 0.3) {
            f.b(m, st.plinth, s - 0.16, -0.055, r0 + 0.011, s + 0.16, 0.13, r1 - 0.011);
            let k = ((s - 2.0) / BAY).round() as i32;
            let lz = floor + 4.3;
            if k.rem_euclid(2) == 1 && r0 < lz - 0.5 && r1 > lz + 0.6 {
                f.b(m, Paint::SteelDark, s - 0.24, 0.13, lz, s + 0.24, 0.42, lz + 0.1);
                f.b(m, Paint::Lamp, s - 0.2, 0.15, lz - 0.34, s + 0.2, 0.36, lz);
            }
        }
        let cz = floor + 3.3;
        if r0 < cz && r1 > cz + 0.2 {
            f.bar(m, Paint::SteelDark, (s0, 0.07, cz), (s1, 0.07, cz), 0.07);
        }
    }
}

/// A raised skylight: a curb, a frame and glass lit from the room below.
fn skylight(m: &mut ArtMesh, f: &Fr, x0: f32, y0: f32, x1: f32, y1: f32, z: f32, glow: Paint) {
    f.b(m, Paint::Trim, x0, y0, z, x1, y1, z + 0.35);
    f.b(m, Paint::WindowFrame, x0 + 0.12, y0 + 0.12, z + 0.35, x1 - 0.12, y1 - 0.12, z + 0.55);
    let n = ((x1 - x0) / 1.6).round().max(1.0) as usize;
    for i in 0..n {
        let (a, b) = (
            x0 + 0.24 + (x1 - x0 - 0.48) * i as f32 / n as f32,
            x0 + 0.24 + (x1 - x0 - 0.48) * (i + 1) as f32 / n as f32,
        );
        f.b(m, glow, a + 0.05, y0 + 0.24, z + 0.55, b - 0.05, y1 - 0.24, z + 0.6);
    }
}

/// A vent stack: a banded cylinder with a cap.
fn stack(m: &mut ArtMesh, p: Vec3, r: f32, h: f32, paint: Paint) {
    m.frustum(Paint::SteelDark, p, p + Vec3::Z * 0.4, r * 1.35, r * 1.2, 12);
    m.frustum(paint, p + Vec3::Z * 0.4, p + Vec3::Z * h, r, r * 0.92, 12);
    for k in [0.3, 0.62] {
        m.frustum(Paint::Trim, p + Vec3::Z * (h * k), p + Vec3::Z * (h * k + 0.35), r * 1.04, r * 1.04, 12);
    }
    m.frustum(Paint::SteelDark, p + Vec3::Z * h, p + Vec3::Z * (h + 0.3), r * 1.12, r * 1.12, 12);
}

/// A tank lying on two saddles along the frame's x.
fn tank(m: &mut ArtMesh, f: &Fr, len: f32, r: f32, paint: Paint) {
    let z = r + 0.3;
    f.c(m, paint, (-len / 2.0, 0.0, z), (len / 2.0, 0.0, z), r, 12);
    for e in [-1.0, 1.0] {
        f.f(m, paint, (e * len / 2.0, 0.0, z), (e * (len / 2.0 + r * 0.45), 0.0, z), r, r * 0.55, 12);
        f.b(m, Paint::SteelDark, e * len * 0.3 - 0.2, -r * 0.9, 0.0, e * len * 0.3 + 0.2, r * 0.9, z - r * 0.5);
        f.c(m, Paint::SteelDark, (e * len * 0.3 - 0.1, 0.0, z), (e * len * 0.3 + 0.1, 0.0, z), r * 1.04, 12);
    }
    f.c(m, Paint::SteelDark, (0.0, 0.0, z + r), (0.0, 0.0, z + r + 0.3), 0.25, 8);
}

/// A mast with a dish and a red light on top.
fn mast(m: &mut ArtMesh, p: Vec3, h: f32) {
    m.frustum(Paint::SteelDark, p, p + Vec3::Z * 0.3, 0.5, 0.4, 8);
    m.frustum(Paint::Steel, p + Vec3::Z * 0.3, p + Vec3::Z * h, 0.14, 0.08, 6);
    for (k, w) in [(0.55, 1.6), (0.8, 1.0)] {
        m.bar(Paint::Steel, p + Vec3::new(-w / 2.0, 0.0, h * k), p + Vec3::new(w / 2.0, 0.0, h * k), 0.07);
    }
    let d = p + Vec3::new(0.0, 0.3, h * 0.42);
    m.frustum(Paint::Trim, d, d + Vec3::new(0.0, 0.35, 0.2), 0.12, 0.7, 10);
    m.frustum(Paint::TailRed, p + Vec3::Z * h, p + Vec3::Z * (h + 0.3), 0.14, 0.1, 6);
}

/// A railing along the frame's x from `x0` to `x1` at `y`, standing on `z`.
pub fn railing(m: &mut ArtMesh, f: &Fr, x0: f32, x1: f32, y: f32, z: f32, paint: Paint) {
    let n = ((x1 - x0).abs() / 2.0).round().max(1.0) as usize;
    for i in 0..=n {
        let x = x0 + (x1 - x0) * i as f32 / n as f32;
        f.b(m, paint, x - 0.04, y - 0.04, z, x + 0.04, y + 0.04, z + 1.05);
    }
    for rz in [0.55, 1.05] {
        f.bar(m, paint, (x0, y, z + rz), (x1, y, z + rz), 0.07);
    }
}

fn roof(m: &mut ArtMesh, h: &House) {
    let st = &h.st;
    let (x0, y0, x1, y1) = h.b.r;
    let top = h.b.top;
    let rz = top + 0.5;
    let f = Fr { o: Vec3::new(x0, y0, 0.0), ux: Vec2::X, uy: Vec2::Y };
    let (w, d) = (x1 - x0, y1 - y0);
    // the coping round the roof's edge and the corner posts
    let (o, t) = (0.22, 0.55);
    f.b(m, Paint::Trim, -o, -o, top, w + o, t, rz + 0.3);
    f.b(m, Paint::Trim, -o, d - t, top, w + o, d + o, rz + 0.3);
    f.b(m, Paint::Trim, -o, t, top, t, d - t, rz + 0.3);
    f.b(m, Paint::Trim, w - t, t, top, w + o, d - t, rz + 0.3);
    for (cx, cy) in [(0.0, 0.0), (w, 0.0), (w, d), (0.0, d)] {
        f.b(m, st.rib, cx - 0.3, cy - 0.3, -0.03, cx + 0.3, cy + 0.3, top - FASCIA - STRIPE);
    }
    match h.dist {
        Dist::Ventworks => {
            // the three orange stacks (the landmark), bubbles rising from them; tanks, a pipe manifold, air handlers
            for (i, y) in [16.0, 32.0, 48.0].into_iter().enumerate() {
                let p = f.p(w - 9.0, y, rz);
                stack(m, p, 1.7, 9.0 + i as f32 * 1.5, Paint::SignalOrange);
                plume(m, p + Vec3::Z * (9.4 + i as f32 * 1.5), 1.3, 9, p.y);
                f.c(m, st.pipe, (w - 9.0, y, rz + 1.2), (w - 22.0, y, rz + 1.2), 0.35, 8);
                f.c(m, st.pipe, (w - 22.0, y, rz), (w - 22.0, y, rz + 1.55), 0.35, 8);
            }
            f.c(m, st.pipe, (w - 22.0, 12.0, rz + 0.6), (w - 22.0, 52.0, rz + 0.6), 0.3, 8);
            for (x, y) in [(14.0, 14.0), (14.0, 26.0)] {
                tank(m, &f.at(x, y, rz), 12.0, 2.0, Paint::Apron);
            }
            for (x, y) in [(30.0, 10.0), (38.0, 10.0), (46.0, 10.0), (12.0, 52.0), (22.0, 52.0)] {
                prop(m, "hvac", f.p(x, y, rz), 0.0, 1.5);
            }
            for x in [14.0, 28.0, 42.0] {
                skylight(m, &f, x - 4.0, 36.0, x + 4.0, 42.0, rz, st.glow);
            }
            mast(m, f.p(6.0, d - 6.0, rz), 9.0);
            railing(m, &f, 1.5, w - 1.5, 1.2, rz + 0.3, Paint::CraneYellow);
        }
        Dist::WetDock => {
            // a row of skylights over the moon pool, navy tanks, the dock's mast, air handlers
            for i in 0..6 {
                let x = 23.0 + i as f32 * 6.0;
                skylight(m, &f, x, 13.0, x + 4.6, 23.0, rz, st.glow);
            }
            for x in [8.0, w - 8.0] {
                tank(m, &f.at(x, 18.0, rz).turned(90.0), 9.0, 1.6, Paint::HullBlue);
            }
            for x in [26.0, 40.0, 54.0] {
                prop(m, "hvac", f.p(x, 30.0, rz), 0.0, 1.4);
            }
            mast(m, f.p(w - 5.0, d - 5.0, rz), 11.0);
            stack(m, f.p(5.0, d - 5.0, rz), 0.9, 4.0, Paint::CraneYellow);
            // hazard chevrons along the south coping
            let mut x = 1.0;
            while x < w - 2.0 {
                f.b(m, Paint::CraneYellow, x, -o - 0.03, top + 0.1, x + 1.0, -o, rz + 0.2);
                x += 2.0;
            }
        }
        Dist::DryDock => {
            // two rows of skylights along the hangar, a winch house, a mast, vents
            for i in 0..7 {
                let x = 6.0 + i as f32 * 10.0;
                for y in [7.0, 20.0] {
                    skylight(m, &f, x, y, x + 6.0, y + 5.0, rz, st.glow);
                }
            }
            f.b(m, Paint::Apron, 36.0, 13.0, rz, 44.0, 19.0, rz + 2.6);
            f.b(m, Paint::Roof, 35.7, 12.7, rz + 2.6, 44.3, 19.3, rz + 2.9);
            f.c(m, Paint::SteelDark, (37.0, 16.0, rz + 3.4), (43.0, 16.0, rz + 3.4), 0.7, 10);
            for x in [37.2, 42.8] {
                f.b(m, Paint::CraneYellow, x - 0.15, 15.2, rz + 2.9, x + 0.15, 16.8, rz + 4.2);
            }
            mast(m, f.p(4.0, d - 4.0, rz), 10.0);
            for x in [14.0, 66.0] {
                stack(m, f.p(x, d - 4.0, rz), 0.8, 3.0, Paint::SignTeal);
            }
            railing(m, &f, 1.5, w - 1.5, d - 1.2, rz + 0.3, Paint::Steel);
        }
        Dist::Archive => {
            // a lantern of skylights over the vault, a dish, air handlers
            for (x, y) in [(19.0, 12.0), (29.0, 12.0), (39.0, 12.0)] {
                skylight(m, &f, x, y, x + 8.0, y + 12.0, rz, st.glow);
            }
            for x in [8.0, w - 10.0] {
                prop(m, "hvac", f.p(x, 8.0, rz), 0.0, 1.4);
            }
            mast(m, f.p(w - 5.0, d - 6.0, rz), 8.0);
            let p = f.p(8.0, d - 8.0, rz);
            m.frustum(Paint::SteelDark, p, p + Vec3::Z * 1.4, 0.5, 0.3, 8);
            m.frustum(Paint::Trim, p + Vec3::Z * 1.4, p + Vec3::new(0.6, -0.9, 2.6), 0.3, 2.2, 12);
        }
        _ => {
            // the Capsule Bay: a launch collar over each capsule, a beacon
            for x in [538.0, 544.0, 550.0] {
                let p = Vec3::new(x, 350.0, rz);
                m.frustum(Paint::SteelDark, p, p + Vec3::Z * 0.25, 1.9, 1.9, 12);
                m.frustum(Paint::CoralOrange, p + Vec3::Z * 0.25, p + Vec3::Z * 0.9, 1.7, 1.55, 12);
                m.frustum(Paint::Trim, p + Vec3::Z * 0.9, p + Vec3::Z * 1.1, 1.62, 1.2, 12);
                m.frustum(Paint::Lamp, p + Vec3::Z * 1.1, p + Vec3::Z * 1.16, 0.5, 0.5, 8);
            }
            mast(m, f.p(3.0, 3.0, rz), 6.0);
            prop(m, "hvac", f.p(10.0, 5.0, rz), 0.0, 1.2);
        }
    }
}

/// A column of bubbles rising from `p`: flat-faced white beads, bigger and further apart as they rise.
pub fn plume(m: &mut ArtMesh, p: Vec3, spread: f32, n: usize, seed: f32) {
    let mut z = 0.3;
    for i in 0..n {
        let fi = i as f32;
        let r = 0.14 + fi * 0.035 + hash01(seed, fi, 31) * 0.1;
        let a = hash01(fi, seed, 32) * std::f32::consts::TAU;
        let off = Vec3::new(a.cos(), a.sin(), 0.0) * spread * (0.15 + fi / n as f32) * hash01(seed + fi, 1.0, 33);
        let c = p + off + Vec3::Z * z;
        m.frustum(Paint::GlassGlint, c - Vec3::Z * r, c, r * 0.45, r, 6);
        m.frustum(Paint::GlassGlint, c, c + Vec3::Z * r, r, r * 0.45, 6);
        z += 0.7 + fi * 0.22 + hash01(seed, fi + 9.0, 34) * 0.6;
    }
}

/// The Dry Dock's sea door (the opening in its south wall, x 154-166, to z 6): a hazard-striped frame, guide rails,
/// the door's leaf rolled up over it, a lamp either side.
fn sea_door(m: &mut ArtMesh) {
    let b = layout::DRY_DOCK;
    let f = face(&b, 0);
    let (a, c, top) = (154.0, 166.0, 6.0);
    for x in [a, c] {
        let (x0, x1) = if x == a { (x - 0.5, x + 0.012) } else { (x - 0.012, x + 0.5) };
        f.b(m, Paint::SteelDark, x0, -0.11, 0.0, x1, 0.3, top + 1.4);
        let mut z = 0.3;
        while z < top {
            f.b(m, Paint::CraneYellow, x0, 0.3, z, x1, 0.34, z + 0.5);
            z += 1.0;
        }
        let lx = if x == a { x - 1.6 } else { x + 1.6 };
        f.b(m, Paint::SteelDark, lx - 0.3, 0.2, top + 0.5, lx + 0.3, 0.7, top + 0.64);
        f.b(m, Paint::Lamp, lx - 0.22, 0.26, top + 0.42, lx + 0.22, 0.64, top + 0.5);
    }
    f.b(m, Paint::SteelDark, a - 0.5, -0.12, top + 0.012, c + 0.5, 0.34, top + 0.5);
    f.c(m, Paint::RollerDoor, (a - 0.2, 0.55, top + 1.0), (c + 0.2, 0.55, top + 1.0), 0.55, 10);
    for x in [a - 0.3, c + 0.3] {
        f.b(m, Paint::SteelDark, x - 0.12, 0.2, top + 0.4, x + 0.12, 1.15, top + 1.6);
    }
    for i in 0..6 {
        let x = a + 1.0 + i as f32 * 2.0;
        f.b(m, Paint::CraneYellow, x - 0.5, 0.34, top + 0.06, x + 0.5, 0.37, top + 0.44);
    }
}

// ---------------------------------------------------------------------------------------------- the wreck

/// The wreck Kittiwake dressed as a ship (its prisms are `seabed::wreck`'s): the stern's plating, portholes, rudder
/// and propeller; the wheelhouse's windows, its funnel and broken mast; the hold's frames, gunwales and torn plates;
/// the bow's stem, windlass, anchor and chain; barnacles along the old waterline, weed and coral on the decks.
pub fn wreck(m: &mut ArtMesh) {
    let (x, y, len, beam, heading) = layout::WRECK;
    let w = Fr::along(Vec3::new(x, y, 0.0), dir(heading));
    let h = beam / 2.0;
    let (stern, s0, s1) = (-len / 2.0, -len / 2.0 + 18.0, len / 2.0 - 16.0);
    let rust = Paint::HullRust;
    // --- the stern block (z 0-8): boot topping, waterline, seams, a rub rail, portholes, both sides
    for sy in [-1.0, 1.0] {
        let y0 = sy * h;
        let out = |d: f32| y0 + sy * d;
        w.b(m, rust, stern, y0, 0.0, s0, out(0.06), 2.6);
        w.b(m, Paint::Trim, stern, y0, 2.6, s0, out(0.08), 2.85);
        w.b(m, Paint::SteelDark, stern, y0, 7.1, s0, out(0.16), 7.4);
        let mut s = stern + 3.0;
        while s < s0 - 0.5 {
            w.b(m, rust, s - 0.05, y0, 2.85, s + 0.05, out(0.05), 7.1);
            porthole(m, w.p(s + 1.5, y0, 5.3), w.v(0.0, sy, 0.0), 0.42, Paint::Glass);
            s += 3.0;
        }
        for i in 0..7 {
            let s = stern + 1.5 + i as f32 * 2.4;
            let z = 2.2 + hash01(s, sy, 51) * 1.2;
            barnacles(m, w.p(s, out(0.06), z), w.v(0.0, sy, 0.0), w.v(1.0, 0.0, 0.0), Vec3::Z, s * sy);
            weed(m, w.p(s + 0.8, out(0.4), 0.0), 0.7 + hash01(s, sy, 52), s + sy);
        }
        // the bulwark along the deck's edge, with a gap
        for (a, b) in [(stern, stern + 6.0), (stern + 8.5, s0)] {
            w.b(m, rust, a, y0 - sy * 0.18, 8.0, b, y0, 8.75);
            w.b(m, Paint::SteelDark, a, y0 - sy * 0.24, 8.75, b, out(0.06), 8.85);
        }
    }
    // the transom: plating, the name board, the rudder and the propeller behind it
    w.b(m, rust, stern - 0.06, -h, 0.0, stern, h, 2.6);
    w.b(m, Paint::Trim, stern - 0.08, -h, 2.6, stern, h, 2.85);
    w.b(m, Paint::Trim, stern - 0.1, -2.6, 5.6, stern, 2.6, 6.5);
    w.b(m, Paint::SteelDark, stern - 0.12, -2.3, 5.8, stern - 0.1, 2.3, 6.3);
    w.b(m, Paint::SteelDark, stern - 0.2, -h, 7.1, stern, h, 7.4);
    w.b(m, Paint::SteelDark, stern - 1.9, -0.12, 0.2, stern - 0.3, 0.12, 3.4);
    w.c(m, Paint::SteelDark, (stern - 0.3, 0.0, 0.2), (stern - 0.3, 0.0, 4.2), 0.14, 6);
    w.c(m, Paint::Brass, (stern - 0.25, 1.9, 1.5), (stern - 0.95, 1.9, 1.5), 0.3, 8);
    for k in 0..3 {
        let a = (k as f32 * 120.0 + 20.0).to_radians();
        let tip = (stern - 0.6, 1.9 + a.cos() * 1.25, 1.5 + a.sin() * 1.25);
        w.f(m, Paint::Brass, (stern - 0.6, 1.9, 1.5), tip, 0.22, 0.42, 4);
    }
    // --- the wheelhouse (z 8-12, set to port): a window band, its door, the roof's rail, the funnel, the mast
    let (wa, wb, wy0, wy1) = (stern + 3.0, s0 - 4.0, 1.5 - (h - 3.0), 1.5 + (h - 3.0));
    for sy in [-1.0, 1.0] {
        let yy = if sy < 0.0 { wy0 } else { wy1 };
        w.b(m, Paint::WindowFrame, wa + 0.4, yy, 9.8, wb - 0.4, yy + sy * 0.08, 11.3);
        let mut s = wa + 0.6;
        while s < wb - 1.6 {
            let broken = hash01(s, sy, 53) < 0.3;
            w.b(
                m,
                if broken { Paint::Hazard } else { Paint::Glass },
                s,
                yy + sy * 0.08,
                9.95,
                s + 1.3,
                yy + sy * 0.11,
                11.15,
            );
            s += 1.55;
        }
        w.b(m, Paint::Trim, wa, yy, 8.0, wb, yy + sy * 0.05, 8.5);
    }
    for (sx, xx) in [(-1.0, wa), (1.0, wb)] {
        w.b(m, Paint::WindowFrame, xx, wy0 + 0.4, 9.8, xx + sx * 0.08, wy1 - 0.4, 11.3);
        let mut t = wy0 + 0.6;
        while t < wy1 - 1.4 {
            w.b(m, Paint::Glass, xx + sx * 0.08, t, 9.95, xx + sx * 0.11, t + 1.2, 11.15);
            t += 1.45;
        }
    }
    w.b(m, Paint::Door, wb, 0.4, 8.012, wb + 0.07, 1.5, 10.0);
    w.b(m, Paint::Trim, wa - 0.25, wy0 - 0.25, 12.0, wb + 0.25, wy1 + 0.25, 12.18);
    railing(m, &w, wa + 0.3, wb - 0.3, wy0 + 0.2, 12.18, Paint::Steel);
    // the funnel, leaning aft, its dark band
    let fb = w.p(wa + 2.6, 1.5, 12.18);
    let ft = w.p(wa + 1.6, 1.5, 16.6);
    m.frustum(Paint::Funnel, fb, ft, 1.35, 1.15, 10);
    m.frustum(Paint::SteelDark, fb.lerp(ft, 0.72), fb.lerp(ft, 0.9), 1.24, 1.2, 10);
    m.frustum(Paint::SteelDark, ft, ft + (ft - fb).normalize() * 0.25, 1.2, 1.05, 10);
    // the mast: snapped, its top hanging over the side
    let mb = w.p(wb - 1.6, 1.5, 12.18);
    let mk = mb + Vec3::Z * 5.2;
    m.frustum(Paint::Steel, mb, mk, 0.2, 0.15, 6);
    m.frustum(Paint::Steel, mk, mk + w.v(1.6, -3.4, -1.9), 0.15, 0.08, 6);
    m.bar(Paint::Steel, mb + Vec3::Z * 3.6 + w.v(0.0, -1.4, 0.0), mb + Vec3::Z * 3.6 + w.v(0.0, 1.4, 0.0), 0.1);
    m.bar(Paint::Hazard, mk, w.p(wa + 1.0, wy0 + 0.3, 12.2), 0.04);
    // on the after deck: a winch, bollards, a hatch, a ventilator
    w.c(m, Paint::SteelDark, (stern + 1.6, -1.2, 8.7), (stern + 1.6, 1.2, 8.7), 0.55, 10);
    for sy in [-1.3, 1.3] {
        w.b(m, Paint::CraneYellow, stern + 1.1, sy - 0.12, 8.0, stern + 2.1, sy + 0.12, 9.0);
    }
    for (bx, by) in [(stern + 0.8, -4.6), (stern + 0.8, 4.6), (s0 - 1.0, -4.8), (s0 - 1.0, 4.8)] {
        for d in [-0.3, 0.3] {
            w.c(m, Paint::SteelDark, (bx + d, by, 8.0), (bx + d, by, 8.55), 0.16, 8);
            w.c(m, Paint::SteelDark, (bx + d, by, 8.55), (bx + d, by, 8.65), 0.22, 8);
        }
    }
    w.b(m, rust, s0 - 3.4, -4.6, 8.0, s0 - 0.8, -2.2, 8.35);
    w.b(m, Paint::SteelDark, s0 - 3.3, -4.5, 8.35, s0 - 0.9, -2.3, 8.42);
    let vp = w.p(s0 - 2.2, 4.0, 8.0);
    m.frustum(Paint::Trim, vp, vp + Vec3::Z * 1.3, 0.3, 0.3, 8);
    m.frustum(Paint::Trim, vp + Vec3::Z * 1.3, vp + Vec3::Z * 1.3 + w.v(0.5, 0.0, 0.35), 0.3, 0.5, 8);
    // --- the hold: frames inside, seams and boot topping outside, a gunwale on the sinking top, deck beam stubs
    let top = |s: f32| 7.5 + (4.5 - 7.5) * (s - s0) / (s1 - s0);
    for (sy, gaps) in [(1.0, [(-6.0, -3.0), (4.0, 7.0)]), (-1.0, [(-1.5, 1.5), (8.0, 11.0)])] {
        let mut cuts = vec![s0];
        for (g0, g1) in gaps {
            cuts.extend([g0, g1]);
        }
        cuts.push(s1);
        let (yo, yi) = (sy * h, sy * (h - 0.6));
        for c in cuts.chunks(2) {
            let (a, b) = (c[0], c[1]);
            w.b(m, rust, a, yo, 0.0, b, yo + sy * 0.06, 2.6_f32.min(top(b) - 0.3));
            w.bz(m, Paint::SteelDark, a, yi - sy * 0.1, b, yo + sy * 0.1, &|x, _| top(x), &|x, _| top(x) + 0.14);
            let mut s = (a / 2.0).ceil() * 2.0;
            if s < a + 0.2 {
                s += 2.0;
            }
            while s < b - 0.2 {
                // a frame inside, a seam outside, a beam stub at every other frame
                w.b(m, rust, s - 0.09, yi - sy * 0.28, 0.0, s + 0.09, yi, top(s) - 0.05);
                w.b(m, rust, s - 0.05, yo, 2.6_f32.min(top(s) - 0.3), s + 0.05, yo + sy * 0.05, top(s) - 0.1);
                if ((s / 2.0).round() as i32).rem_euclid(2) == 0 {
                    let l = 0.9 + hash01(s, sy, 54) * 1.3;
                    w.b(m, rust, s - 0.1, yi - sy * l, top(s) - 0.4, s + 0.1, yi, top(s) - 0.12);
                }
                s += 2.0;
            }
            for i in 0..((b - a) / 2.2) as i32 {
                let s = a + 0.8 + i as f32 * 2.2;
                let z = 1.9 + hash01(s, sy, 55) * 1.3;
                barnacles(
                    m,
                    w.p(s, yo + sy * 0.06, z.min(top(s) - 0.4)),
                    w.v(0.0, sy, 0.0),
                    w.v(1.0, 0.0, 0.0),
                    Vec3::Z,
                    s * sy + 3.0,
                );
                if i % 2 == 0 {
                    weed(m, w.p(s + 0.5, yo + sy * 0.5, 0.0), 0.6 + hash01(s, sy, 56) * 0.9, s - sy);
                }
            }
            // torn plate at each rotted gap's edge
            for (e, d) in [(a, -1.0), (b, 1.0)] {
                if (e - s0).abs() < 0.01 || (e - s1).abs() < 0.01 {
                    continue;
                }
                let z = top(e);
                m.poly(
                    rust,
                    &[w.p(e, yo, z * 0.25), w.p(e + d * 0.9, yo + sy * 0.25, z * 0.5), w.p(e, yo, z * 0.8)],
                    w.v(0.0, sy, 0.0),
                );
                m.poly(
                    rust,
                    &[w.p(e, yo, z * 0.25), w.p(e + d * 0.9, yo + sy * 0.25, z * 0.5), w.p(e, yo, z * 0.8)],
                    w.v(0.0, -sy, 0.0),
                );
            }
        }
    }
    // the keelson and the floors across the hold, low in the sand
    w.b(m, rust, s0, -0.3, 0.0, s1, 0.3, 0.32);
    let mut s = s0 + 2.0;
    while s < s1 - 0.5 {
        w.b(m, rust, s - 0.1, -(h - 0.6), 0.0, s + 0.1, h - 0.6, 0.2);
        s += 4.0;
    }
    // the bulkhead's remains where the hold meets the stern: a doorway's frame on the stern block's face
    w.b(m, Paint::SteelDark, s0, -1.0, 0.0, s0 + 0.08, 1.0, 2.3);
    w.b(m, Paint::Hazard, s0 + 0.08, -0.8, 0.0, s0 + 0.1, 0.8, 2.1);
    for sy in [-3.4, 3.4] {
        porthole(m, w.p(s0, sy, 5.6), w.v(1.0, 0.0, 0.0), 0.5, Paint::Glass);
    }
    // --- the bow: broken off, knocked round 9 degrees
    let root = w.p(s1 + 2.0, 0.0, 0.0);
    let bl = len / 2.0 - s1 - 2.0;
    let b = Fr::along(root, dir(heading + 9.0));
    let deck = |s: f32| 6.5 + (2.5 - 6.5) * s / bl;
    let half = |s: f32| h + (1.5 - h) * s / bl;
    for sy in [-1.0, 1.0] {
        // the flared side: boot topping, seams, a gunwale
        let n = 5;
        for i in 0..n {
            let (a, c) = (bl * i as f32 / n as f32, bl * (i + 1) as f32 / n as f32);
            let (ya, yc) = (sy * half(a), sy * half(c));
            let o = sy * 0.07;
            let q = |s: f32, y: f32, z: f32| b.p(s, y, z);
            let zt = |s: f32| deck(s).min(2.6);
            m.hexa(
                rust,
                [
                    q(a, ya, 0.0),
                    q(c, yc, 0.0),
                    q(c, yc + o, 0.0),
                    q(a, ya + o, 0.0),
                    q(a, ya, zt(a)),
                    q(c, yc, zt(c)),
                    q(c, yc + o, zt(c)),
                    q(a, ya + o, zt(a)),
                ],
            );
            m.hexa(
                Paint::SteelDark,
                [
                    q(a, ya - sy * 0.2, deck(a)),
                    q(c, yc - sy * 0.2, deck(c)),
                    q(c, yc + sy * 0.1, deck(c)),
                    q(a, ya + sy * 0.1, deck(a)),
                    q(a, ya - sy * 0.2, deck(a) + 0.5),
                    q(c, yc - sy * 0.2, deck(c) + 0.5),
                    q(c, yc + sy * 0.1, deck(c) + 0.5),
                    q(a, ya + sy * 0.1, deck(a) + 0.5),
                ],
            );
            let mid = (a + c) / 2.0;
            let ym = sy * half(mid);
            barnacles(m, q(mid, ym + o, 1.6), b.v(0.0, sy, 0.0), b.v(1.0, 0.0, 0.0), Vec3::Z, mid * sy + 7.0);
            weed(m, q(mid, ym + sy * 0.5, 0.0), 0.8, mid + sy);
        }
        // the hawse pipe and the anchor's chain down to the sand
        porthole(
            m,
            b.p(bl - 3.2, sy * (half(bl - 3.2) + 0.02), 2.4),
            b.v(0.25, sy, 0.0).normalize(),
            0.36,
            Paint::Hazard,
        );
    }
    // the stem post and the jack staff
    b.b(m, Paint::SteelDark, bl - 0.1, -0.25, 0.0, bl + 0.3, 0.25, deck(bl) + 1.0);
    m.frustum(Paint::Steel, b.p(bl - 0.5, 0.0, deck(bl - 0.5)), b.p(bl + 0.4, 0.0, deck(bl) + 2.6), 0.07, 0.04, 5);
    // the windlass and a hatch on the foredeck (they list with it)
    let dz = deck(4.0);
    b.c(m, Paint::SteelDark, (4.0, -1.3, dz + 0.55), (4.0, 1.3, dz + 0.55), 0.5, 10);
    for sy in [-1.45, 1.45] {
        b.b(m, Paint::CraneYellow, 3.5, sy - 0.15, dz - 0.3, 4.5, sy + 0.15, dz + 1.0);
    }
    b.b(m, rust, 7.0, -1.4, deck(7.0) - 0.4, 9.4, 1.4, deck(8.2) + 0.3);
    // the chain: from the port hawse pipe along the sand to the anchor
    let (sy, mut prev) = (1.0, b.p(bl - 3.2, half(bl - 3.2) + 0.1, 2.3));
    let anchor = b.p(bl + 5.5, 8.5, 0.12);
    for i in 1..=9 {
        let t = i as f32 / 9.0;
        let flat = b.p(bl - 3.2, half(bl - 3.2) + 0.1, 0.0).lerp(anchor, t);
        let z = (2.3 * (1.0 - t * 2.4).max(0.0).powi(2)).max(0.1);
        let next = Vec3::new(flat.x, flat.y, z);
        m.bar(Paint::SteelDark, prev, next, if i % 2 == 0 { 0.16 } else { 0.11 });
        prev = next;
    }
    let a = Fr::along(anchor, (anchor.truncate() - root.truncate()).normalize());
    a.bar(m, Paint::SteelDark, (0.0, 0.0, 0.0), (2.4, 0.0, 0.1), 0.22);
    a.c(m, Paint::SteelDark, (0.1, 0.0, 0.0), (0.1, 0.0, 0.5), 0.25, 6);
    for s in [-1.0, 1.0] {
        a.bar(m, Paint::SteelDark, (2.4, 0.0, 0.1), (1.5, s * 1.1, 0.5 + s * 0.2), 0.2);
        a.f(m, Paint::SteelDark, (1.5, s * 1.1, 0.5 + s * 0.2), (1.0, s * 1.3, 0.7 + s * 0.25), 0.28, 0.02, 4);
    }
    let _ = sy;
    // --- the break: frames and plates sticking out between the hold and the bow
    for (i, yy) in [-4.6_f32, -2.4, 0.4, 2.9, 4.8].into_iter().enumerate() {
        let l = 0.8 + hash01(yy, 1.0, 57) * 1.4;
        let z = 0.6 + i as f32 * 0.8;
        w.bar(m, rust, (s1, yy, z), (s1 + l, yy + 0.2, z - 0.3), 0.18);
        b.bar(m, rust, (0.0, yy, z + 0.6), (-l * 0.7, yy - 0.2, z + 0.3), 0.16);
    }
}
