//! HOLLOW SUN's dressing kit: Harbour Yard's way of drawing a collision piece (its core inside the brush, then the trim
//! that makes it read: frames, ribs, plinths, bands, rails, treads), on oriented footprints, since the canyon's pieces
//! follow the gorge instead of a grid. Every shape here is drawn inside the piece it dresses, or a few centimetres
//! proud of it (trim), so what looks solid is what stops a player.

use crate::harbour::Paint;
use crate::harbour::mesh::{ArtMesh, TILE_M};
use bevy::prelude::*;
use vetf_map_hollow_sun::geo::Prism;

/// An oriented rectangle in plan: `s` along `u` from `o` (0..len), `t` along `v` (0..wid).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Frame {
    pub o: Vec2,
    pub u: Vec2,
    pub v: Vec2,
    pub len: f32,
    pub wid: f32,
}

impl Frame {
    /// A frame with `v` to the left of `u`.
    pub fn new(o: Vec2, u: Vec2, len: f32, wid: f32) -> Frame {
        let u = u.normalize_or(Vec2::X);
        Frame { o, u, v: Vec2::new(-u.y, u.x), len, wid }
    }

    /// The frame centred on `c`, `len` along `dir`, `wid` across.
    pub fn centred(c: Vec2, dir: Vec2, len: f32, wid: f32) -> Frame {
        let u = dir.normalize_or(Vec2::X);
        let v = Vec2::new(-u.y, u.x);
        Frame { o: c - u * len / 2.0 - v * wid / 2.0, u, v, len, wid }
    }

    /// A rectangle's frame (four corners in order, either way round), its length along its longer side.
    pub fn rect(poly: &[Vec2]) -> Option<Frame> {
        if poly.len() != 4 {
            return None;
        }
        let (e0, e1) = (poly[1] - poly[0], poly[2] - poly[1]);
        let (l0, l1) = (e0.length(), e1.length());
        if l0 < 1e-4 || l1 < 1e-4 || e0.dot(e1).abs() > 2e-3 * l0 * l1 {
            return None;
        }
        if (poly[0] + e1 - poly[3]).length() > 2e-3 * (l0 + l1) {
            return None;
        }
        Some(if l0 >= l1 {
            Frame { o: poly[0], u: e0 / l0, v: e1 / l1, len: l0, wid: l1 }
        } else {
            Frame { o: poly[1], u: e1 / l1, v: -e0 / l0, len: l1, wid: l0 }
        })
    }

    /// The same rectangle with its length along the other side.
    pub fn turned(&self) -> Frame {
        Frame { o: self.o + self.u * self.len, u: self.v, v: -self.u, len: self.wid, wid: self.len }
    }

    pub fn xy(&self, s: f32, t: f32) -> Vec2 {
        self.o + self.u * s + self.v * t
    }

    pub fn p(&self, s: f32, t: f32, z: f32) -> Vec3 {
        self.xy(s, t).extend(z)
    }

    pub fn centre(&self) -> Vec2 {
        self.xy(self.len / 2.0, self.wid / 2.0)
    }

    /// A design point's (s, t) in this frame.
    pub fn local(&self, q: Vec2) -> Vec2 {
        let d = q - self.o;
        Vec2::new(d.dot(self.u), d.dot(self.v))
    }

    pub fn n_u(&self) -> Vec3 {
        self.u.extend(0.0)
    }

    pub fn n_v(&self) -> Vec3 {
        self.v.extend(0.0)
    }

    /// A box in the frame. A paint drawn over others ([`Paint::layer`] above 0) is cut into pieces no longer than
    /// [`TILE_M`] along `s` (its depth bias stays a hair's width, as Harbour's `cuboid`).
    pub fn obox(&self, m: &mut ArtMesh, paint: Paint, s0: f32, t0: f32, z0: f32, s1: f32, t1: f32, z1: f32) {
        let (s0, s1) = (s0.min(s1), s0.max(s1));
        let (t0, t1) = (t0.min(t1), t0.max(t1));
        let (z0, z1) = (z0.min(z1), z0.max(z1));
        if s1 - s0 < 1e-4 || t1 - t0 < 1e-4 || z1 - z0 < 1e-4 {
            return;
        }
        let n = if paint.layer() > 0 { ((s1 - s0) / TILE_M).ceil().max(1.0) as usize } else { 1 };
        for k in 0..n {
            let a = s0 + (s1 - s0) * k as f32 / n as f32;
            let b = if k + 1 == n { s1 } else { s0 + (s1 - s0) * (k + 1) as f32 / n as f32 };
            m.hexa(
                paint,
                [
                    self.p(a, t0, z0),
                    self.p(b, t0, z0),
                    self.p(b, t1, z0),
                    self.p(a, t1, z0),
                    self.p(a, t0, z1),
                    self.p(b, t0, z1),
                    self.p(b, t1, z1),
                    self.p(a, t1, z1),
                ],
            );
        }
    }

    /// A square bar between two frame points.
    pub fn bar(&self, m: &mut ArtMesh, paint: Paint, a: (f32, f32, f32), b: (f32, f32, f32), w: f32) {
        bar_tiled(m, paint, self.p(a.0, a.1, a.2), self.p(b.0, b.1, b.2), w);
    }

    /// An upright prism at (s, t).
    pub fn post(&self, m: &mut ArtMesh, paint: Paint, s: f32, t: f32, z0: f32, z1: f32, r: f32, sides: u32) {
        m.prism(paint, self.p(s, t, z0), self.p(s, t, z1), r, sides);
    }

    /// A drum whose axis runs across (t0..t1) at (s, z).
    pub fn drum(&self, m: &mut ArtMesh, paint: Paint, s: f32, z: f32, t0: f32, t1: f32, r: f32, sides: u32) {
        m.prism(paint, self.p(s, t0, z), self.p(s, t1, z), r, sides);
    }

    /// A drum whose axis runs along (s0..s1) at (t, z).
    pub fn drum_s(&self, m: &mut ArtMesh, paint: Paint, t: f32, z: f32, s0: f32, s1: f32, r: f32, sides: u32) {
        m.prism(paint, self.p(s0, t, z), self.p(s1, t, z), r, sides);
    }

    /// A flat quad on a level `z` (a mark): (s0, t0)..(s1, t1), facing up.
    pub fn mark(&self, m: &mut ArtMesh, paint: Paint, s0: f32, t0: f32, s1: f32, t1: f32, z: f32) {
        let z = z + crate::harbour::mesh::mark_lift(paint);
        let n = ((s1 - s0).abs() / TILE_M).ceil().max(1.0) as usize;
        for k in 0..n {
            let a = s0 + (s1 - s0) * k as f32 / n as f32;
            let b = if k + 1 == n { s1 } else { s0 + (s1 - s0) * (k + 1) as f32 / n as f32 };
            m.poly(paint, &[self.p(a, t0, z), self.p(b, t0, z), self.p(b, t1, z), self.p(a, t1, z)], Vec3::Z);
        }
    }
}

/// A bar cut into pieces no longer than 8 m (no hair-thin slivers, and the depth bias of a trim paint stays small).
pub fn bar_tiled(m: &mut ArtMesh, paint: Paint, a: Vec3, b: Vec3, w: f32) {
    let n = (a.distance(b) / TILE_M).ceil().max(1.0) as usize;
    for k in 0..n {
        let p0 = a.lerp(b, k as f32 / n as f32);
        let p1 = a.lerp(b, (k + 1) as f32 / n as f32);
        m.bar(paint, p0, p1, w);
    }
}

/// A flat-sided piece's plan rectangle and its bottom and top heights, if it is an upright box.
pub fn upright(p: &Prism) -> Option<(Frame, f32, f32)> {
    if p.top.b != 0.0 || p.top.c != 0.0 || p.bottom.b != 0.0 || p.bottom.c != 0.0 {
        return None;
    }
    Some((Frame::rect(&p.poly)?, p.bottom.a, p.top.a))
}

// ---------------------------------------------------------------------------------------------- openings

/// A wall piece: an upright thin box (its `t` across the wall).
#[derive(Debug, Clone, Copy)]
pub struct WallBox {
    pub f: Frame,
    pub z0: f32,
    pub z1: f32,
}

/// A hole through a wall: its span along the wall (`f`'s s), the wall's thickness (`f`'s t), bottom and top.
#[derive(Debug, Clone, Copy)]
pub struct Opening {
    pub f: Frame,
    pub z0: f32,
    pub z1: f32,
    pub door: bool,
}

/// `b`'s extent in `a`'s frame: (s0, s1, t0, t1), if it lies on the same wall line (parallel, the same thickness).
fn on_line(a: &Frame, b: &Frame) -> Option<(f32, f32, f32, f32)> {
    if a.u.dot(b.u).abs() < 0.999 {
        return None;
    }
    let pts = [b.xy(0.0, 0.0), b.xy(b.len, 0.0), b.xy(b.len, b.wid), b.xy(0.0, b.wid)].map(|q| a.local(q));
    let (s0, s1) = pts.iter().fold((f32::MAX, f32::MIN), |(lo, hi), q| (lo.min(q.x), hi.max(q.x)));
    let (t0, t1) = pts.iter().fold((f32::MAX, f32::MIN), |(lo, hi), q| (lo.min(q.y), hi.max(q.y)));
    ((t0.abs() < 0.02) && ((t1 - a.wid).abs() < 0.02)).then_some((s0, s1, t0, t1))
}

/// The holes in a set of wall pieces, as `Kit::wall` (and the fill's houses) leave them: a piece over a hole (a
/// lintel) with a piece of the same span under it (a sill: a window), or with the pieces beside it reaching lower (a
/// door, down to their foot).
pub fn openings(walls: &[WallBox]) -> Vec<Opening> {
    let mut out = Vec::new();
    for (i, l) in walls.iter().enumerate() {
        if l.f.wid > 0.7 || l.f.len < 0.4 {
            continue;
        }
        let mut sill: Option<f32> = None;
        let mut foot: Option<f32> = None;
        for (j, w) in walls.iter().enumerate() {
            if i == j {
                continue;
            }
            let Some((s0, s1, _, _)) = on_line(&l.f, &w.f) else { continue };
            if (s0).abs() < 0.03 && (s1 - l.f.len).abs() < 0.03 && w.z1 < l.z0 - 0.25 {
                sill = Some(sill.map_or(w.z1, |z: f32| z.max(w.z1)));
            }
            let touches = (s1.abs() < 0.03) || ((s0 - l.f.len).abs() < 0.03);
            if touches && w.z0 < l.z0 - 1.2 && w.z1 >= l.z0 - 1e-3 {
                foot = Some(foot.map_or(w.z0, |z: f32| z.min(w.z0)));
            }
        }
        let (z0, door) = match (sill, foot) {
            (Some(z), _) => (z, false),
            (None, Some(z)) => (z, true),
            _ => continue,
        };
        let h = l.z0 - z0;
        if h < 0.4 || h > 7.0 || (door && (h < 1.7 || l.f.len > 8.5)) {
            continue;
        }
        out.push(Opening { f: l.f, z0, z1: l.z0, door });
    }
    out
}

/// A window's or a door's frame in its hole (both faces), the window's mullion and sill, and outside (toward `out`, a
/// sign on `t`, when known) a sunshade over a window.
pub fn opening(m: &mut ArtMesh, o: &Opening, out: Option<f32>) {
    let f = &o.f;
    let (len, wid) = (f.len, f.wid);
    let (z0, z1) = (o.z0, o.z1);
    let w = 0.1;
    let lip = 0.02;
    let fp = Paint::WindowFrame;
    // jambs and head, standing a little proud of both faces (in front of the wall's cut faces, not on them)
    for (s0, s1) in [(-w, lip), (len - lip, len + w)] {
        f.obox(m, fp, s0, -0.04, z0, s1, wid + 0.04, z1 + w);
    }
    f.obox(m, fp, -w, -0.04, z1 - lip, len + w, wid + 0.04, z1 + w);
    if o.door {
        // a steel threshold
        f.obox(m, Paint::Steel, lip, -0.02, z0, len - lip, wid + 0.02, z0 + 0.025);
        if let Some(sign) = out {
            // a small canopy and its lamp outside
            let (c0, c1) = if sign > 0.0 { (wid, wid + 0.7) } else { (-0.7, 0.0) };
            // (its top a little under the eaves' band, which a door's head 0.4 under it would put it in)
            f.obox(m, Paint::SteelDark, -0.25, c0, z1 + 0.28, len + 0.25, c1, z1 + 0.37);
            let (h0, h1) = if sign > 0.0 { (wid + 0.2, wid + 0.45) } else { (-0.45, -0.2) };
            f.obox(m, Paint::Lamp, len / 2.0 - 0.18, h0, z1 + 0.23, len / 2.0 + 0.18, h1, z1 + 0.28);
        }
        return;
    }
    // the sill (both sides), the frame's foot, a mullion in a wide window, a transom
    f.obox(m, Paint::Trim, -w - 0.05, -0.12, z0 - 0.08, len + w + 0.05, wid + 0.12, z0 + lip);
    let panes = (len / 1.2).round().max(1.0) as usize;
    let mid = wid / 2.0;
    for k in 1..panes {
        let sk = len * k as f32 / panes as f32;
        f.obox(m, fp, sk - 0.04, mid - 0.05, z0, sk + 0.04, mid + 0.05, z1);
    }
    if z1 - z0 > 1.0 {
        let zt = z1 - (z1 - z0) * 0.3;
        f.obox(m, fp, lip, mid - 0.04, zt - 0.03, len - lip, mid + 0.04, zt + 0.03);
    }
    if let Some(sign) = out {
        // the sunshade: a sloped steel hood on two brackets
        let (a, b) = if sign > 0.0 { (wid + 0.02, wid + 0.6) } else { (-0.6, -0.02) };
        let (near, far) = if sign > 0.0 { (a, b) } else { (b, a) };
        let zh = z1 + 0.18;
        m.hexa(
            Paint::SteelDark,
            [
                f.p(-0.15, near, zh),
                f.p(len + 0.15, near, zh),
                f.p(len + 0.15, far, zh - 0.18),
                f.p(-0.15, far, zh - 0.18),
                f.p(-0.15, near, zh + 0.06),
                f.p(len + 0.15, near, zh + 0.06),
                f.p(len + 0.15, far, zh - 0.12),
                f.p(-0.15, far, zh - 0.12),
            ],
        );
    }
}

// ---------------------------------------------------------------------------------------------- walls and roofs

/// How a wall is finished.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WallLook {
    pub core: Paint,
    /// Ribs (sheet cladding) in this paint, if any.
    pub rib: Option<Paint>,
    /// The band along its top (a fascia), and a stripe under it, if any.
    pub band: Option<(Paint, Option<Paint>)>,
}

/// A wall piece with its look: the core set in from both faces, a plinth at its foot when it stands on the building's
/// floor (`base`), ribs over both faces, the band at the top when it reaches the eaves (`top`).
pub fn wall(m: &mut ArtMesh, w: &WallBox, look: WallLook, base: f32, top: f32) {
    let f = &w.f;
    let (len, wid) = (f.len, f.wid);
    let (za, zb) = (w.z0, w.z1);
    let plinth_h = base + 0.35;
    let band_h = if look.band.is_some() { top - 0.45 } else { f32::INFINITY };
    let core_z0 = if za < plinth_h - 1e-3 && (za - base).abs() < 0.05 { zb.min(plinth_h) } else { za };
    // (a stripe under the band wraps the whole thickness: the core stops under it, so no face of the core lies in
    // the stripe's planes)
    let striped = matches!(look.band, Some((_, Some(_))));
    let core_top = if striped { band_h - 0.3 } else { band_h };
    let core_z1 = if zb > core_top { core_top.max(za) } else { zb };
    if core_z1 > core_z0 {
        f.obox(m, look.core, 0.0, 0.035, core_z0, len, wid - 0.035, core_z1);
    }
    if core_z0 > za + 1e-4 {
        // (its ends a hair short of the wall's: where a stair or a fitting meets the wall's end, the plinth's proud
        // end would lie in its face)
        // (its foot a hair over the floor, where a stair's or a door frame's foot lies)
        f.obox(m, Paint::Plinth, 0.003, -0.03, za + 0.004, len - 0.003, wid + 0.03, core_z0);
    }
    if let Some(rib) = look.rib
        && len > 0.5
    {
        // (the ribs' ends a hair inside the core's, so their tops and feet never lie in its)
        let (r0, r1) = (core_z0 + 0.005, core_z1 - 0.01);
        if r1 - r0 > 0.3 {
            let n = (len / 0.8).floor().max(1.0) as usize;
            for i in 0..n {
                let s = len * (i as f32 + 0.5) / n as f32;
                for (t0, t1) in [(0.0, 0.035), (wid - 0.035, wid)] {
                    f.obox(m, rib, s - 0.07, t0, r0, s + 0.07, t1, r1);
                }
            }
        }
    }
    if let Some((band, stripe)) = look.band
        && zb > core_top
    {
        if zb > band_h {
            f.obox(m, band, 0.0, -0.04, band_h.max(za), len, wid + 0.04, zb);
        }
        if let Some(stripe) = stripe
            && za < band_h
        {
            f.obox(m, stripe, 0.0, -0.045, (band_h - 0.3).max(za), len, wid + 0.045, band_h.min(zb));
        }
    }
}

/// A flat roof slab: the slab set in, a fascia round its edge, a low parapet coping, and on a big roof its standing
/// seams; roof vents and a hatch (all under knee height, so what you stand on stays flat).
pub fn roof(m: &mut ArtMesh, f: &Frame, z0: f32, z1: f32, seed: f32) {
    roof_in(m, f, z0, z1, seed, Paint::Roof);
}

/// As [`roof`], the slab and its seams in `paint`.
pub fn roof_in(m: &mut ArtMesh, f: &Frame, z0: f32, z1: f32, seed: f32, paint: Paint) {
    let (len, wid) = (f.len, f.wid);
    let e = 0.08;
    f.obox(m, paint, e, e, z0, len - e, wid - e, z1);
    for (s0, t0, s1, t1) in
        [(0.0, 0.0, len, e), (0.0, wid - e, len, wid), (0.0, e, e, wid - e), (len - e, e, len, wid - e)]
    {
        f.obox(m, Paint::Trim, s0, t0, z0 - 0.04, s1, t1, z1 + 0.1);
    }
    let area = len * wid;
    if area > 60.0 {
        // standing seams across the short side
        let mut s = 0.9;
        while s < len - 0.5 {
            f.obox(m, paint, s - 0.04, e + 0.05, z1 - 0.01, s + 0.04, wid - e - 0.05, z1 + 0.05);
            s += 0.9;
        }
    }
    if area > 12.0 && len > 2.5 && wid > 2.0 {
        // two mushroom vents and a hatch
        let r = |k: u32| crate::harbour::mesh::hash01(seed, k as f32, 41);
        for k in 0..2u32 {
            let (s, t) = (len * (0.2 + 0.6 * r(k)), wid * (0.25 + 0.5 * r(k + 7)));
            let c = f.p(s, t, z1 + 0.05);
            m.prism(Paint::Steel, c, c + Vec3::Z * 0.35, 0.09, 6);
            m.prism(Paint::SteelDark, c + Vec3::Z * 0.35, c + Vec3::Z * 0.43, 0.2, 6);
        }
        let s = len * (0.15 + 0.2 * r(3));
        f.obox(m, Paint::SteelDark, s, wid * 0.6, z1 - 0.01, s + 0.9, wid * 0.6 + 0.9, z1 + 0.12);
        f.obox(m, Paint::Steel, s + 0.08, wid * 0.6 + 0.08, z1 + 0.12, s + 0.82, wid * 0.6 + 0.82, z1 + 0.16);
    }
}

/// A wall-mounted air conditioner on the face at `t` (outside toward `sign`), its sill at `z`.
pub fn ac_unit(m: &mut ArtMesh, f: &Frame, s: f32, t: f32, sign: f32, z: f32) {
    let (a, b) = if sign > 0.0 { (t, t + 0.32) } else { (t - 0.32, t) };
    f.obox(m, Paint::CabWhite, s - 0.42, a, z, s + 0.42, b, z + 0.56);
    // the fan's grille and the louvres
    let face = if sign > 0.0 { b } else { a };
    let (g0, g1) = if sign > 0.0 { (face, face + 0.015) } else { (face - 0.015, face) };
    f.obox(m, Paint::SteelDark, s - 0.32, g0, z + 0.08, s + 0.08, g1, z + 0.48);
    for k in 0..3 {
        let zz = z + 0.14 + k as f32 * 0.12;
        f.obox(m, Paint::Steel, s + 0.14, g0, zz, s + 0.36, g1, zz + 0.04);
    }
    // the brackets and the pipe run into the wall
    for ss in [s - 0.3, s + 0.3] {
        f.obox(m, Paint::SteelDark, ss - 0.02, a, z - 0.12, ss + 0.02, b, z);
    }
}

/// A sign board on the face at `t` (toward `sign`), `w` wide, its foot at `z`: a coloured board, a white band.
pub fn sign_board(m: &mut ArtMesh, f: &Frame, s: f32, t: f32, sign: f32, z: f32, w: f32, paint: Paint) {
    let (a, b) = if sign > 0.0 { (t, t + 0.05) } else { (t - 0.05, t) };
    f.obox(m, paint, s - w / 2.0, a, z, s + w / 2.0, b, z + 0.55);
    let (c, d) = if sign > 0.0 { (b, b + 0.01) } else { (a - 0.01, a) };
    f.obox(m, Paint::LineWhite, s - w / 2.0 + 0.12, c, z + 0.22, s + w / 2.0 - 0.12, d, z + 0.33);
}

// ---------------------------------------------------------------------------------------------- steel

/// A rail in its thin box (Harbour's): posts, a top rail, a knee rail and a kick plate.
pub fn rail(m: &mut ArtMesh, f: &Frame, z0: f32, z1: f32, paint: Paint) {
    let (len, wid, h) = (f.len, f.wid, z1 - z0);
    let t = wid / 2.0;
    let w = wid.min(0.12);
    let n = (len / 1.2).ceil().max(1.0) as usize;
    for i in 0..=n {
        let s = (len * i as f32 / n as f32).clamp(0.04, (len - 0.04).max(0.04));
        f.bar(m, paint, (s, t, z0), (s, t, z0 + h - 0.04), w * 0.6);
    }
    f.bar(m, paint, (0.0, t, z0 + h - 0.04), (len, t, z0 + h - 0.04), w * 0.75);
    f.bar(m, paint, (0.0, t, z0 + h * 0.5), (len, t, z0 + h * 0.5), w * 0.5);
    f.obox(m, paint, 0.0, t - w * 0.25, z0, len, t + w * 0.25, z0 + 0.15);
}

/// A grated deck in its slab: a chequer plate on top, yellow channels along its long edges, joists under it.
pub fn grate(m: &mut ArtMesh, f: &Frame, z0: f32, z1: f32) {
    let (len, wid) = (f.len, f.wid);
    let e = 0.1f32.min(wid * 0.2);
    f.obox(m, Paint::Deck, 0.0, e, (z1 - 0.06).max(z0), len, wid - e, z1);
    for (t0, t1) in [(0.0, e), (wid - e, wid)] {
        f.obox(m, Paint::CraneYellow, 0.0, t0, z0, len, t1, z1);
    }
    if z1 - z0 > 0.12 {
        let n = (len / 1.2).round().max(1.0) as usize;
        for k in 0..=n {
            let s = (len * k as f32 / n as f32).clamp(0.05, len - 0.05);
            f.obox(m, Paint::SteelDark, s - 0.05, e, z0, s + 0.05, wid - e, z1 - 0.06);
        }
    }
    // the plate's seams
    let n = (len / 1.5).round().max(1.0) as usize;
    for k in 1..n {
        let s = len * k as f32 / n as f32;
        f.obox(m, Paint::SteelDark, s - 0.015, e, z1, s + 0.015, wid - e, z1 + 0.012);
    }
}

/// A steel member in its box: a column or a beam as an H section, anything else a plate box with a darker skirt.
pub fn steel(m: &mut ArtMesh, f: &Frame, z0: f32, z1: f32) {
    let (len, wid, h) = (f.len, f.wid, z1 - z0);
    let fl = |x: f32| (x * 0.18).clamp(0.03, 0.12);
    if h > 2.5 * len.max(wid) && len.max(wid) < 1.6 {
        // a column: flanges at both ends of its length, the web between
        let k = fl(len);
        f.obox(m, Paint::Steel, 0.0, 0.0, z0, k, wid, z1);
        f.obox(m, Paint::Steel, len - k, 0.0, z0, len, wid, z1);
        f.obox(m, Paint::Steel, k, wid * 0.4, z0, len - k, wid * 0.6, z1);
        // base and cap plates
        f.obox(m, Paint::SteelDark, -0.03, -0.03, z0, len + 0.03, wid + 0.03, z0 + 0.04);
        f.obox(m, Paint::SteelDark, -0.02, -0.02, z1 - 0.03, len + 0.02, wid + 0.02, z1);
        return;
    }
    if len > 3.0 * h.max(wid) && h < 2.0 && h > 0.25 {
        // a beam: flanges top and bottom, the web between, stiffeners every metre and a half
        let k = fl(h);
        f.obox(m, Paint::Steel, 0.0, 0.0, z0, len, wid, z0 + k);
        f.obox(m, Paint::Steel, 0.0, 0.0, z1 - k, len, wid, z1);
        f.obox(m, Paint::Steel, 0.0, wid * 0.4, z0 + k, len, wid * 0.6, z1 - k);
        let n = (len / 1.5).round().max(1.0) as usize;
        for i in 1..n {
            let s = len * i as f32 / n as f32;
            f.obox(m, Paint::SteelDark, s - 0.02, wid * 0.08, z0 + k, s + 0.02, wid * 0.92, z1 - k);
        }
        return;
    }
    f.obox(m, Paint::Steel, 0.0, 0.0, z0, len, wid, z1);
    if h > 0.6 && len > 0.6 && wid > 0.6 {
        // a skirt and a lid: anything chunkier reads as a housing
        f.obox(m, Paint::SteelDark, -0.02, -0.02, z0, len + 0.02, wid + 0.02, z0 + 0.12);
        f.obox(m, Paint::SteelDark, -0.02, -0.02, z1 - 0.06, len + 0.02, wid + 0.02, z1);
    }
}

/// An open steel stair in its sloped slab (Harbour's): channel stringers along both long edges, grating treads with
/// yellow nosings, hand rails. `rise` is the slab's top: its height at (s) runs from `za` at s = 0 to `zb` at len.
pub fn stair(m: &mut ArtMesh, f: &Frame, za: f32, zb: f32, rails: bool) {
    let (run, wid) = (f.len, f.wid);
    let h = zb - za;
    let slope = |s: f32| za + h * s / run;
    let sw = 0.1f32.min(wid * 0.1);
    for t in [sw / 2.0, wid - sw / 2.0] {
        for dz in [0.06, 0.16, 0.26] {
            f.bar(m, Paint::CraneYellow, (0.05, t, slope(0.05) - dz), (run - 0.05, t, slope(run - 0.05) - dz), sw);
        }
    }
    let n = (h.abs() / 0.2).ceil().max(1.0) as usize;
    let tread = run / n as f32;
    for k in 0..n {
        let s0 = tread * k as f32 + 0.02;
        let s1 = tread * (k + 1) as f32 - 0.02;
        let tz = slope(tread * (k as f32 + 0.5));
        f.obox(m, Paint::Steel, s0, sw, tz - 0.04, s1, wid - sw, tz);
        let nose = if h > 0.0 { s0 } else { s1 - 0.05 };
        f.obox(m, Paint::LineYellow, nose, sw, tz - 0.04, nose + 0.05, wid - sw, tz + 0.005);
    }
    if rails {
        for t in [sw / 2.0, wid - sw / 2.0] {
            let posts = [0.2, run * 0.5, run - 0.1];
            for s in posts {
                f.bar(m, Paint::CraneYellow, (s, t, slope(s)), (s, t, slope(s) + 1.0), 0.05);
            }
            f.bar(m, Paint::CraneYellow, (0.2, t, slope(0.2) + 1.0), (run - 0.1, t, slope(run - 0.1) + 1.0), 0.06);
            f.bar(m, Paint::CraneYellow, (0.2, t, slope(0.2) + 0.5), (run - 0.1, t, slope(run - 0.1) + 0.5), 0.04);
        }
    }
}

/// A concrete ramp in its sloped slab: the slab, kerbs along both edges and grooves across it.
pub fn ramp(m: &mut ArtMesh, f: &Frame, za: f32, zb: f32, base: (f32, f32), paint: Paint) {
    let (run, wid) = (f.len, f.wid);
    let h = zb - za;
    let at = |s: f32| za + h * s / run;
    let (ba, bb) = base;
    let c = |s: f32, t: f32, z: f32| f.p(s, t, z);
    m.hexa(
        paint,
        [
            c(0.0, 0.0, ba),
            c(run, 0.0, bb),
            c(run, wid, bb),
            c(0.0, wid, ba),
            c(0.0, 0.0, za),
            c(run, 0.0, zb),
            c(run, wid, zb),
            c(0.0, wid, za),
        ],
    );
    // grooves across (lying a hair over the slope)
    let n = (run / 0.6).floor() as usize;
    for k in 1..n {
        let s = run * k as f32 / n as f32;
        let (z0, z1) = (at(s - 0.03) + 0.004, at(s + 0.03) + 0.004);
        m.poly(
            Paint::Joint,
            &[c(s - 0.03, 0.12, z0), c(s + 0.03, 0.12, z1), c(s + 0.03, wid - 0.12, z1), c(s - 0.03, wid - 0.12, z0)],
            Vec3::new(-f.u.x * h / run, -f.u.y * h / run, 1.0),
        );
    }
}

/// A plank deck (a timber bridge or a boardwalk) in its slab: boards across, a darker gap between them, two
/// stringers under it.
pub fn planks(m: &mut ArtMesh, f: &Frame, z0: f32, z1: f32) {
    let (len, wid) = (f.len, f.wid);
    let n = (len / 0.3).floor().max(1.0) as usize;
    let pitch = len / n as f32;
    for k in 0..n {
        let s = pitch * k as f32;
        let paint = if k % 5 == 2 { Paint::WoodDark } else { Paint::Wood };
        f.obox(m, paint, s + 0.015, 0.0, (z1 - 0.08).max(z0), s + pitch - 0.015, wid, z1);
    }
    if z1 - z0 > 0.12 {
        for t in [wid * 0.15, wid * 0.85] {
            f.obox(m, Paint::WoodDark, 0.0, t - 0.1, z0, len, t + 0.1, z1 - 0.08);
        }
    }
}

/// A glass screen in its box: the pane, posts every metre and a half, a top rail and a foot.
pub fn glass(m: &mut ArtMesh, f: &Frame, z0: f32, z1: f32) {
    let (len, wid) = (f.len, f.wid);
    let mid = wid / 2.0;
    // (its edges sunk in the rails, so none of its faces lies in a rail's or a post's plane)
    f.obox(m, Paint::WindowFrame, 0.0, 0.0, z0, len, wid, z0 + 0.1);
    f.obox(m, Paint::WindowFrame, 0.0, 0.0, z1 - 0.06, len, wid, z1);
    let n = (len / 1.5).ceil().max(1.0) as usize;
    let post = |k: usize| (len * k as f32 / n as f32).clamp(0.03, len - 0.03);
    for k in 0..=n {
        let s = post(k);
        f.obox(m, Paint::WindowFrame, s - 0.03, 0.0, z0 + 0.1, s + 0.03, wid, z1 - 0.06);
        // a pane per bay, its edges sunk in the posts and the rails (so none of its faces lies in a rail's or a
        // post's plane, and a long screen's tiles never cut the panes and the rails at the same place)
        if k < n {
            f.obox(m, Paint::GlassClear, s + 0.02, mid - 0.012, z0 + 0.05, post(k + 1) - 0.02, mid + 0.012, z1 - 0.03);
        }
    }
}

/// A machine housing in its box: a skirt, louvres down the long faces, a hazard band at the foot of the ends, a lid.
pub fn housing(m: &mut ArtMesh, f: &Frame, z0: f32, z1: f32, body: Paint) {
    let (len, wid, h) = (f.len, f.wid, z1 - z0);
    f.obox(m, body, 0.04, 0.04, z0 + 0.15, len - 0.04, wid - 0.04, z1 - 0.08);
    f.obox(m, Paint::SteelDark, 0.0, 0.0, z0, len, wid, z0 + 0.15);
    f.obox(m, Paint::SteelDark, 0.0, 0.0, z1 - 0.08, len, wid, z1);
    if h > 0.8 && len > 1.2 {
        // louvre panels on both long faces
        let panels = (len / 1.6).floor().max(1.0) as usize;
        for p in 0..panels {
            let s0 = len * (p as f32 + 0.2) / panels as f32;
            let s1 = len * (p as f32 + 0.8) / panels as f32;
            let n = ((h - 0.5) / 0.14).floor().clamp(1.0, 8.0) as usize;
            for k in 0..n {
                let z = z0 + 0.3 + k as f32 * 0.14;
                if z + 0.06 > z1 - 0.2 {
                    break;
                }
                for (t0, t1) in [(0.02, 0.045), (wid - 0.045, wid - 0.02)] {
                    f.obox(m, Paint::SteelDark, s0, t0, z, s1, t1, z + 0.06);
                }
            }
        }
        // hazard stripes on both ends' feet
        // (standing proud of the skirt's ends, so no stripe face lies in or near the body's)
        for (s0, s1) in [(-0.03, 0.0), (len, len + 0.03)] {
            let k = (wid / 0.3).floor().max(1.0) as usize;
            for i in 0..k {
                if i % 2 == 0 {
                    let t = wid * i as f32 / k as f32;
                    f.obox(m, Paint::Hazard, s0, t, z0 + 0.15, s1, t + wid / k as f32, z0 + 0.45);
                }
            }
        }
    }
}

/// A truck (a flat, chunky hauler) in its box, the cab at the front (s = len): wheels, a ribbed tipper bed or a
/// box, the cab's windscreen and lamps. `cab` is the cab's paint.
pub fn truck(m: &mut ArtMesh, f: &Frame, z0: f32, z1: f32, cab: Paint, bed: Paint) {
    let (len, wid, h) = (f.len, f.wid, z1 - z0);
    let r = (h * 0.17).clamp(0.4, 0.75);
    let cab_len = (len * 0.27).clamp(1.8, 3.0);
    let tw = (wid * 0.16).min(0.5);
    // chassis and wheels
    f.obox(m, Paint::SteelDark, 0.3, wid * 0.2, z0 + r * 0.6, len - 0.2, wid * 0.8, z0 + r * 1.25);
    for s in [r * 1.4, r * 3.7, len - cab_len * 0.55] {
        if s + r > len {
            continue;
        }
        for (t0, t1) in [(0.02, 0.02 + tw), (wid - 0.02 - tw, wid - 0.02)] {
            f.drum(m, Paint::Rubber, s, z0 + r, t0, t1, r, 10);
            let (h0, h1) = if t0 < wid / 2.0 { (t0 - 0.01, t0 + 0.03) } else { (t1 - 0.03, t1 + 0.01) };
            f.drum(m, Paint::Steel, s, z0 + r, h0, h1, r * 0.55, 8);
        }
    }
    // the bed: a tipper box with ribs down its sides
    let bz = z0 + r * 1.25;
    let bed_end = len - cab_len - 0.15;
    f.obox(m, bed, 0.05, 0.05, bz, bed_end, wid - 0.05, (z0 + h * 0.72).max(bz + 0.6));
    let top = (z0 + h * 0.72).max(bz + 0.6);
    let n = (bed_end / 1.0).floor().max(1.0) as usize;
    for k in 0..=n {
        let s = 0.1 + (bed_end - 0.2) * k as f32 / n as f32;
        for (t0, t1) in [(0.0, 0.05), (wid - 0.05, wid)] {
            f.obox(m, Paint::SteelDark, s - 0.06, t0, bz, s + 0.06, t1, top);
        }
    }
    f.obox(m, Paint::SteelDark, 0.0, 0.0, top - 0.12, bed_end, wid, top);
    // the cab: body, windscreen and side windows, roof, bumper, lamps
    let cs = len - cab_len;
    f.obox(m, cab, cs, 0.08, bz - 0.2, len - 0.1, wid - 0.08, z1 - 0.1);
    f.obox(m, cab, cs + 0.1, 0.1, z1 - 0.1, len - 0.3, wid - 0.1, z1);
    let wz0 = bz + (z1 - bz) * 0.48;
    f.obox(m, Paint::Glass, len - 0.12, 0.25, wz0, len - 0.08, wid - 0.25, z1 - 0.3);
    for (t0, t1) in [(0.06, 0.08), (wid - 0.08, wid - 0.06)] {
        f.obox(m, Paint::Glass, cs + 0.35, t0, wz0, len - 0.45, t1, z1 - 0.3);
    }
    f.obox(m, Paint::SteelDark, len - 0.12, 0.05, z0 + r * 0.5, len, wid - 0.05, z0 + r * 1.2);
    for t in [0.35, wid - 0.35] {
        f.obox(m, Paint::Lamp, len - 0.06, t - 0.16, z0 + r * 1.35, len + 0.01, t + 0.16, z0 + r * 1.55);
        f.obox(m, Paint::TailRed, -0.01, t - 0.14, z0 + r * 1.3, 0.05, t + 0.14, z0 + r * 1.5);
    }
    // the exhaust stack behind the cab
    let c = f.p(cs - 0.08, wid - 0.25, bz);
    m.prism(Paint::SteelDark, c, c + Vec3::Z * (z1 + 0.3 - bz), 0.07, 6);
}

/// A car in its box (body and cabin as one), the bonnet at s = len.
pub fn car(m: &mut ArtMesh, f: &Frame, z0: f32, z1: f32, body: Paint) {
    let (len, wid) = (f.len, f.wid);
    let h = z1 - z0;
    let r = 0.33f32.min(h * 0.25);
    let wheels = [len * 0.18, len * 0.8];
    for s in wheels {
        // (in arches: no face of the body lies over a tyre's, whose small faces far from the origin have rough normals)
        for (t0, t1) in [(-0.02, 0.2), (wid - 0.2, wid + 0.02)] {
            f.drum(m, Paint::Rubber, s, z0 + r, t0, t1, r, 10);
            let (h0, h1) = if t0 < wid / 2.0 { (t0 - 0.04, t0 + 0.02) } else { (t1 - 0.02, t1 + 0.04) };
            f.drum(m, Paint::Steel, s, z0 + r, h0, h1, r * 0.6, 8);
        }
    }
    let belt = z0 + (h * 0.55).max(0.75);
    // the body over the wheels, and under it between and beyond the arches
    let arch = z0 + 2.0 * r + 0.03;
    f.obox(m, body, 0.02, 0.1, arch, len - 0.02, wid - 0.1, belt);
    let gap = r + 0.08;
    for (a, b) in [(0.02, wheels[0] - gap), (wheels[0] + gap, wheels[1] - gap), (wheels[1] + gap, len - 0.02)] {
        if b > a + 0.05 {
            f.obox(m, body, a, 0.1, z0 + r * 0.6, b, wid - 0.1, arch);
        }
    }
    // the cabin, narrower, its glass round it and its roof
    let (c0, c1) = (len * 0.25, len * 0.68);
    let roof = z1;
    m.hexa(
        Paint::Glass,
        [
            f.p(c0 - 0.35, 0.16, belt),
            f.p(c1 + 0.45, 0.16, belt),
            f.p(c1 + 0.45, wid - 0.16, belt),
            f.p(c0 - 0.35, wid - 0.16, belt),
            f.p(c0, 0.24, roof - 0.06),
            f.p(c1, 0.24, roof - 0.06),
            f.p(c1, wid - 0.24, roof - 0.06),
            f.p(c0, wid - 0.24, roof - 0.06),
        ],
    );
    f.obox(m, body, c0 - 0.02, 0.22, roof - 0.08, c1 + 0.02, wid - 0.22, roof);
    // pillars
    for s in [c0 + 0.05, (c0 + c1) / 2.0] {
        for (t0, t1) in [(0.2, 0.26), (wid - 0.26, wid - 0.2)] {
            f.obox(m, body, s - 0.04, t0, belt + 0.01, s + 0.04, t1, roof - 0.07);
        }
    }
    for t in [0.32, wid - 0.32] {
        f.obox(m, Paint::Lamp, len - 0.04, t - 0.14, belt - 0.22, len + 0.01, t + 0.14, belt - 0.1);
        f.obox(m, Paint::TailRed, -0.01, t - 0.14, belt - 0.22, 0.04, t + 0.14, belt - 0.1);
    }
    f.obox(m, Paint::SteelDark, -0.03, 0.08, z0 + r * 0.6, 0.06, wid - 0.08, z0 + r * 1.1);
    f.obox(m, Paint::SteelDark, len - 0.06, 0.08, z0 + r * 0.6, len + 0.03, wid - 0.08, z0 + r * 1.1);
}

/// The paint of a car or a truck's cab: a few desert-dusted colours by a seed.
pub fn vehicle_paint(seed: f32) -> Paint {
    [Paint::SignCoral, Paint::CabWhite, Paint::StsBlue, Paint::CraneYellow, Paint::Olive, Paint::SignTeal]
        [(crate::harbour::mesh::hash01(seed, 3.0, 17) * 6.0) as usize % 6]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_frame_finds_a_rectangle_either_way_round() {
        let r = [Vec2::new(0.0, 0.0), Vec2::new(4.0, 0.0), Vec2::new(4.0, 1.0), Vec2::new(0.0, 1.0)];
        let f = Frame::rect(&r).unwrap();
        assert!((f.len - 4.0).abs() < 1e-5 && (f.wid - 1.0).abs() < 1e-5);
        let mut cw = r;
        cw.reverse();
        let g = Frame::rect(&cw).unwrap();
        assert!((g.len - 4.0).abs() < 1e-5);
        // every corner of the rectangle is a corner of the frame
        for q in r {
            let l = g.local(q);
            assert!((l.x.abs() < 1e-4 || (l.x - 4.0).abs() < 1e-4) && (l.y.abs() < 1e-4 || (l.y - 1.0).abs() < 1e-4));
        }
        let tall = [Vec2::new(0.0, 0.0), Vec2::new(1.0, 0.0), Vec2::new(1.0, 5.0), Vec2::new(0.0, 5.0)];
        assert!((Frame::rect(&tall).unwrap().len - 5.0).abs() < 1e-5);
        assert!(Frame::rect(&[Vec2::ZERO, Vec2::X, Vec2::new(2.0, 1.0), Vec2::Y]).is_none());
    }

    #[test]
    fn a_wall_with_a_door_and_a_window_has_both_holes() {
        // Kit::wall's pieces along x: a jamb, the door's lintel, a pier, the window's sill and lintel, a jamb
        let piece = |x0: f32, x1: f32, z0: f32, z1: f32| WallBox {
            f: Frame::rect(&[Vec2::new(x0, -0.15), Vec2::new(x1, -0.15), Vec2::new(x1, 0.15), Vec2::new(x0, 0.15)])
                .unwrap(),
            z0,
            z1,
        };
        let walls = [
            piece(0.0, 2.0, 0.0, 3.0),
            piece(2.0, 3.2, 2.4, 3.0),
            piece(3.2, 5.0, 0.0, 3.0),
            piece(5.0, 7.0, 0.0, 1.2),
            piece(5.0, 7.0, 2.4, 3.0),
            piece(7.0, 9.0, 0.0, 3.0),
        ];
        let o = openings(&walls);
        assert_eq!(o.len(), 2, "{o:?}");
        let door = o.iter().find(|o| o.door).expect("a door");
        assert!((door.z0 - 0.0).abs() < 1e-4 && (door.z1 - 2.4).abs() < 1e-4);
        let win = o.iter().find(|o| !o.door).expect("a window");
        assert!((win.z0 - 1.2).abs() < 1e-4 && (win.z1 - 2.4).abs() < 1e-4);
    }
}
