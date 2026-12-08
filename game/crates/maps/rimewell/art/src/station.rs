//! The station's buildings at Harbour Yard's depth (picture feedback 2026-12-08: "plain boxes with a few windows"):
//! every wall clad (ribs or panel seams, a plinth, a band under the eaves), windows framed with mullions, a sill and
//! snow on it, doors with their leaf, a canopy and a lamp, roller doors with their drum and guide rails, roofs with a
//! coping, a snow cap and roof kit, stairs as open steel stairs, landings as braced towers, stilts with footings and
//! knee braces, the halls' trusses and wall girts, and the services between the buildings (a power line on poles,
//! cable trays under the tubes, fuel lines, floodlights and signs).
//!
//! The rule is Harbour Yard's: solid shapes stay in their collision box; trim, frames, rails and the like stand a few
//! centimetres proud. What has no collision of its own is either thin (a pole, a cable, a rail) or low (under
//! [`super::dressing::MAX_RISE`] over what it stands on), or above head height, so nothing looks like cover that isn't.

use super::{Tone, paint_for};
use crate::harbour::Paint;
use crate::harbour::kit::Local;
use crate::harbour::mesh::{ArtMesh, design_box, hash01};
use bevy::math::{Vec2, Vec3};
use std::collections::HashMap;
use vetf_map_rimewell::ground as g;
use vetf_map_rimewell::layout::{self, ArtOpening, Bldg, OpeningKind, RimeArt, Role};
use vetf_sim::level::Level;

/// What the kit knows about the buildings: their roofs' and floors' boxes (design frame) and each building's wall
/// base and eaves.
pub struct Ctx {
    roofs: Vec<(Bldg, Vec3, Vec3)>,
    floors: Vec<(Bldg, Vec3, Vec3)>,
    base: HashMap<Bldg, f32>,
    eave: HashMap<Bldg, f32>,
    openings: Vec<ArtOpening>,
}

impl Ctx {
    pub fn new(art: &RimeArt) -> Ctx {
        let mut c = Ctx {
            roofs: vec![],
            floors: vec![],
            base: HashMap::new(),
            eave: HashMap::new(),
            openings: art.openings.clone(),
        };
        for p in &art.pieces {
            let (a, b) = design_box(p.min, p.max);
            match p.role {
                Role::Roof(bl) => c.roofs.push((bl, a, b)),
                Role::Floor(bl) => c.floors.push((bl, a, b)),
                Role::Wall(bl) => {
                    let e = c.base.entry(bl).or_insert(a.z);
                    *e = e.min(a.z);
                    let e = c.eave.entry(bl).or_insert(b.z);
                    *e = e.max(b.z);
                }
                _ => {}
            }
        }
        c
    }

    /// The outward direction (a unit design axis) of the thin vertical box `a..b` if it is in an outside wall of
    /// `bl`: a roof of `bl` covers it and that roof's edge is within a metre of it on one side. `None` for a
    /// partition wall inside a building.
    pub fn outward(&self, bl: Bldg, a: Vec3, b: Vec3) -> Option<Vec3> {
        let thin_x = b.x - a.x < b.y - a.y;
        let mid = (a + b) / 2.0;
        let mut best: Option<(f32, Vec3)> = None;
        for &(rb, ra, rbb) in &self.roofs {
            if rb != bl || mid.x < ra.x - 0.05 || mid.x > rbb.x + 0.05 || mid.y < ra.y - 0.05 || mid.y > rbb.y + 0.05 {
                continue;
            }
            let (lo, hi, at) = if thin_x { (ra.x, rbb.x, mid.x) } else { (ra.y, rbb.y, mid.y) };
            let (dlo, dhi) = (at - lo, hi - at);
            let d = dlo.min(dhi);
            if d > 1.0 {
                continue;
            }
            let axis = if thin_x { Vec3::X } else { Vec3::Y };
            let n = if dlo < dhi { -axis } else { axis };
            if best.is_none_or(|(bd, _)| d < bd) {
                best = Some((d, n));
            }
        }
        best.map(|(_, n)| n)
    }

    /// Whether `p` lies under any roof (inside a building or a tube).
    pub fn covered(&self, p: Vec3) -> bool {
        self.roofs.iter().any(|&(_, a, b)| p.x > a.x && p.x < b.x && p.y > a.y && p.y < b.y && p.z < b.z)
    }

    fn base(&self, bl: Bldg) -> f32 {
        self.base.get(&bl).copied().unwrap_or(0.0)
    }

    fn eave(&self, bl: Bldg) -> f32 {
        self.eave.get(&bl).copied().unwrap_or(0.0)
    }
}

// ---------------------------------------------------------------------------------------------- walls

/// How a building's walls are clad.
struct Style {
    body: Paint,
    /// Vertical ribs or seams on the outside face: paint, pitch, width, how far proud.
    rib: Option<(Paint, f32, f32, f32)>,
    /// The plinth along the wall's foot: paint, height.
    plinth: Option<(Paint, f32)>,
    /// The band under the eaves: paint, depth.
    band: Option<(Paint, f32)>,
}

fn style(bl: Bldg) -> Style {
    let s = |body, rib, plinth, band| Style { body, rib, plinth, band };
    match bl {
        Bldg::Module | Bldg::Tube => s(
            paint_for(Tone::Module),
            Some((Paint::ModuleSeam, 1.2, 0.07, 0.025)),
            Some((Paint::SteelDark, 0.3)),
            Some((Paint::Trim, 0.32)),
        ),
        Bldg::DrillHouse => s(
            paint_for(Tone::Derrick),
            Some((Paint::DerrickRib, 0.8, 0.14, 0.035)),
            Some((Paint::Plinth, 0.6)),
            Some((Paint::Trim, 0.45)),
        ),
        Bldg::Doghouse => {
            s(paint_for(Tone::Derrick), Some((Paint::DerrickRib, 1.0, 0.1, 0.03)), None, Some((Paint::Trim, 0.2)))
        }
        Bldg::PowerHall => s(
            paint_for(Tone::PowerBlue),
            Some((Paint::PowerRib, 0.8, 0.14, 0.035)),
            Some((Paint::Plinth, 0.6)),
            Some((Paint::Trim, 0.45)),
        ),
        Bldg::CatBarn => s(
            paint_for(Tone::BarnGreen),
            Some((Paint::BarnRib, 0.8, 0.14, 0.035)),
            Some((Paint::Plinth, 0.6)),
            Some((Paint::Trim, 0.45)),
        ),
        Bldg::Hangar => s(
            Paint::Steel,
            Some((Paint::RollerDoor, 0.7, 0.16, 0.035)),
            Some((Paint::Plinth, 0.6)),
            Some((Paint::Trim, 0.4)),
        ),
        Bldg::MetHut => s(Paint::Box(3), Some((Paint::BoxGroove(3), 0.6, 0.1, 0.03)), None, Some((Paint::Trim, 0.25))),
        Bldg::BalloonShed => s(
            Paint::Cladding,
            Some((Paint::CladdingRib, 0.8, 0.14, 0.035)),
            Some((Paint::Plinth, 0.4)),
            Some((Paint::Trim, 0.35)),
        ),
        Bldg::Dome => s(
            paint_for(Tone::Radome),
            Some((Paint::Concrete, 1.6, 0.06, 0.02)),
            Some((Paint::Plinth, 0.4)),
            Some((Paint::RadomeBand, 0.5)),
        ),
        Bldg::Tower => s(Paint::Box(7), Some((Paint::BoxGroove(7), 1.0, 0.06, 0.02)), None, Some((Paint::Trim, 0.25))),
        Bldg::Superstructure | Bldg::Bridge => {
            s(paint_for(Tone::ShipWhite), Some((Paint::Concrete, 2.4, 0.05, 0.02)), None, Some((Paint::SteelDark, 0.2)))
        }
        Bldg::Hull => s(paint_for(Tone::ShipHull), None, None, None),
        Bldg::Plane => s(paint_for(Tone::PlaneSilver), Some((Paint::Steel, 1.5, 0.04, 0.015)), None, None),
        Bldg::Platform => s(Paint::Concrete, None, None, None),
    }
}

/// A wall piece: its core, the plinth and band (full depth, a few centimetres proud outside), the ribs on its
/// outside face. Inside walls (`outward` none) are plain.
pub fn wall(ctx: &Ctx, m: &mut ArtMesh, bl: Bldg, a: Vec3, b: Vec3) {
    let st = style(bl);
    let Some(out) = ctx.outward(bl, a, b) else {
        // a partition: its top a hair under the piece's (a roof running over it never shares its plane)
        m.cuboid(st.body, a, Vec3::new(b.x, b.y, b.z - 0.004));
        return;
    };
    let along_x = out.y.abs() > 0.5;
    let l = Local::flat(a, b, Some(along_x));
    let (len, wid) = (l.len, l.wid);
    // `t` grows toward +y (along x) or +x: outside is the high side when `out` is positive
    let out_high = out.x + out.y > 0.0;
    let proud = |d: f32| if out_high { (0.0, wid + d) } else { (-d, wid) };
    let face = |d0: f32, d1: f32| if out_high { (wid + d0, wid + d1) } else { (-d1, -d0) };
    let (base, eave) = (ctx.base(bl), ctx.eave(bl));
    let plinth_top = st.plinth.map(|(_, h)| base + h);
    let band_low = st.band.map(|(_, h)| eave - h);
    let core0 = match plinth_top {
        Some(pt) if a.z < pt => b.z.min(pt),
        _ => a.z,
    };
    let core1 = match band_low {
        Some(bz) if b.z > bz => bz.max(a.z),
        _ => b.z,
    };
    if core1 > core0 + 1e-3 {
        l.cuboid(m, st.body, 0.0, 0.0, core0, len, wid, core1);
    }
    if let (Some((p, _)), Some(pt)) = (st.plinth, plinth_top)
        && a.z < pt
    {
        let (t0, t1) = proud(0.03);
        // its foot a hair over the floor (a partition's foot stands in the same plane)
        l.cuboid(m, p, 0.0, t0, a.z + 0.002, len, t1, b.z.min(pt));
    }
    if let (Some((p, _)), Some(bz)) = (st.band, band_low)
        && b.z > bz
    {
        let (t0, t1) = proud(0.04);
        l.cuboid(m, p, 0.0, t0, bz.max(a.z), len, t1, b.z);
    }
    if let Some((rp, pitch, w, pr)) = st.rib {
        let (r0, r1) = (core0 + 0.003, core1);
        if r1 - r0 > 0.3 && len > w + 0.1 {
            let n = (len / pitch).floor().max(1.0) as usize;
            // (a hair off the face: their backs never share a plane with a stair or a deck against the wall)
            let (t0, t1) = face(0.002, pr);
            for i in 0..n {
                let s = len * (i as f32 + 0.5) / n as f32;
                l.cuboid(m, rp, s - w / 2.0, t0, r0, s + w / 2.0, t1, r1);
            }
        }
    }
}

// ---------------------------------------------------------------------------------------------- openings

/// Whether the span `s0..s1` (design coordinate along the wall) on the wall line `at` is clear of the building's
/// other openings and of its corners, for a door's leaf.
fn wall_free(ctx: &Ctx, o: &ArtOpening, along_x: bool, at: f32, s0: f32, s1: f32) -> bool {
    for p in &ctx.openings {
        let (a, b) = design_box(p.min, p.max);
        let p_along_x = b.x - a.x >= b.y - a.y;
        if p_along_x != along_x || p == o {
            continue;
        }
        let (pc, ps0, ps1) = if along_x { ((a.y + b.y) / 2.0, a.x, b.x) } else { ((a.x + b.x) / 2.0, a.y, b.y) };
        if (pc - at).abs() < 0.6 && ps0 < s1 + 0.3 && ps1 > s0 - 0.3 {
            return false;
        }
    }
    // the wall carries on under the leaf: a roof of the building covers it
    let mid = (s0 + s1) / 2.0;
    let p = if along_x { Vec3::new(mid, at, 0.0) } else { Vec3::new(at, mid, 0.0) };
    let (q0, q1) = if along_x {
        (Vec3::new(s0, at, 0.0), Vec3::new(s1, at, 0.0))
    } else {
        (Vec3::new(at, s0, 0.0), Vec3::new(at, s1, 0.0))
    };
    let under =
        |q: Vec3| ctx.roofs.iter().any(|&(bl, a, b)| bl == o.bldg && q.x > a.x && q.x < b.x && q.y > a.y && q.y < b.y);
    under(p) && under(q0) && under(q1)
}

/// A door's or window's frame in its hole: windows with mullions, a sill and snow on it, glass and its glint; doors
/// with their leaf held open against the outside wall, a canopy and a lamp; roller doors with their drum and guide
/// rails (Harbour Yard's openings, in RIMEWELL's paints). An opening between two rooms gets its frame only.
pub fn opening(ctx: &Ctx, m: &mut ArtMesh, o: &ArtOpening) {
    let (a, b) = design_box(o.min, o.max);
    let along_x = b.x - a.x >= b.y - a.y;
    let l = Local::flat(a, b, Some(along_x));
    let (len, wid) = (l.len, l.wid);
    let (z0, z1) = (a.z, b.z);
    let mid = (a + b) * 0.5;
    if o.bldg == Bldg::Hull {
        // the breach: torn plates bent outward round it, no frame
        breach(m, a, b);
        return;
    }
    let out = ctx.outward(o.bldg, a, b);
    let outside = out.filter(|n| !ctx.covered(Vec3::new(mid.x, mid.y, (z0 + z1) / 2.0) + *n * (wid / 2.0 + 0.8)));
    let out_high = out.is_some_and(|n| n.x + n.y > 0.0);
    let w = 0.12;
    let lip = 0.02;
    let fp = Paint::WindowFrame;
    match o.kind {
        OpeningKind::Window => {
            for (s0, s1) in [(-w, lip), (len - lip, len + w)] {
                l.cuboid(m, fp, s0, -0.05, z0 - 0.05, s1, wid + 0.05, z1 + w);
            }
            l.cuboid(m, fp, -w, -0.05, z1 - lip, len + w, wid + 0.05, z1 + w);
            l.cuboid(m, fp, -w, -0.05, z0 - w, len + w, wid + 0.05, z0 + lip);
            if outside.is_some() {
                // the sill outside, snow on it
                let (s0, s1) = if out_high { (wid + 0.05, wid + 0.2) } else { (-0.2, -0.05) };
                l.cuboid(m, Paint::Trim, -w - 0.05, s0, z0 - 0.1, len + w + 0.05, s1, z0 - 0.02);
                let (c0, c1) = if out_high { (wid + 0.06, wid + 0.19) } else { (-0.19, -0.06) };
                l.cuboid(m, paint_for(Tone::SnowCrest), -w, c0, z0 - 0.02, len + w, c1, z0 + 0.05);
            }
            let tm = wid / 2.0;
            l.cuboid(m, Paint::GlassClear, lip, tm - 0.01, z0 + lip, len - lip, tm + 0.01, z1 - lip);
            let panes = (len / 1.1).round().max(1.0) as usize;
            for k in 1..panes {
                let sk = len * k as f32 / panes as f32;
                l.cuboid(m, fp, sk - 0.03, tm - 0.04, z0, sk + 0.03, tm + 0.04, z1);
            }
            if z1 - z0 > 1.6 {
                let zt = z1 - (z1 - z0) * 0.3;
                l.cuboid(m, fp, lip - 0.01, tm - 0.04, zt - 0.03, len - lip + 0.01, tm + 0.04, zt + 0.03);
            }
            let pane = len / panes as f32;
            for k in 0..panes {
                let s0 = pane * k as f32 + pane * 0.2;
                let rise = (z1 - z0) * 0.6;
                for f in [tm + 0.012, tm - 0.012] {
                    let n = if f > tm { 1.0 } else { -1.0 };
                    let pts = [
                        l.p(s0, f, z0 + 0.1),
                        l.p(s0 + 0.09, f, z0 + 0.1),
                        l.p(s0 + 0.09 + rise * 0.5, f, z0 + 0.1 + rise),
                        l.p(s0 + rise * 0.5, f, z0 + 0.1 + rise),
                    ];
                    m.poly(Paint::GlassGlint, &pts, l.t_dir() * n);
                }
            }
        }
        OpeningKind::Door => {
            for (s0, s1) in [(-w, lip), (len - lip, len + w)] {
                l.cuboid(m, fp, s0, -0.04, z0, s1, wid + 0.04, z1 + w);
            }
            l.cuboid(m, fp, -w, -0.04, z1 - lip, len + w, wid + 0.04, z1 + w);
            l.cuboid(m, Paint::Steel, lip, -0.02, z0, len - lip, wid + 0.02, z0 + 0.025);
            if outside.is_none() {
                return;
            }
            // the leaf, swung open flat against the outside wall on whichever side is free
            let at = if along_x { mid.y } else { mid.x };
            let (ds0, ds1) = if along_x { (a.x, b.x) } else { (a.y, b.y) };
            let side = if wall_free(ctx, o, along_x, at, ds1 + w, ds1 + w + len) {
                Some((len + w + 0.02, len + w + len - 0.02))
            } else if wall_free(ctx, o, along_x, at, ds0 - w - len, ds0 - w) {
                Some((-w - len + 0.02, -w - 0.02))
            } else {
                None
            };
            let (f0, f1) = if out_high { (wid + 0.05, wid + 0.095) } else { (-0.095, -0.05) };
            let fc = if out_high { f1 } else { f0 };
            let door = match o.bldg {
                Bldg::Module | Bldg::Tube | Bldg::Tower => Paint::Trim,
                Bldg::Superstructure | Bldg::Bridge => Paint::Steel,
                _ => Paint::Door,
            };
            if let Some((l0, l1)) = side {
                l.cuboid(m, door, l0, f0, z0 + 0.02, l1, f1, z1 - 0.02);
                let (d0, d1) = if out_high { (fc, fc + 0.006) } else { (fc - 0.006, fc) };
                for (p0, p1) in [(z0 + 0.35, z0 + 0.95), (z0 + 1.35, z1 - 0.3)] {
                    if p1 > p0 + 0.2 {
                        l.cuboid(m, Paint::DoorDark, l0 + 0.15, d0, p0, l1 - 0.15, d1, p1);
                    }
                }
                let (k0, k1) = if out_high { (fc, fc + 0.06) } else { (fc - 0.06, fc) };
                l.cuboid(m, Paint::SteelDark, l0 + 0.1, k0, z0 + 0.98, l0 + 0.3, k1, z0 + 1.06);
            }
            // a canopy over the door, its lamp under it
            // (a centimetre off the wall: its back face never lies in the cladding ribs' plane)
            let (c0, c1) = if out_high { (wid + 0.01, wid + 0.8) } else { (-0.8, -0.01) };
            l.cuboid(m, Paint::SteelDark, -0.3, c0, z1 + 0.3, len + 0.3, c1, z1 + 0.42);
            l.cuboid(m, paint_for(Tone::SnowCrest), -0.25, c0 + 0.05, z1 + 0.42, len + 0.25, c1 - 0.05, z1 + 0.5);
            for sb in [-0.2, len + 0.15] {
                let (k0, k1) = if out_high { (wid, wid + 0.7) } else { (-0.7, 0.0) };
                l.bar(
                    m,
                    Paint::SteelDark,
                    (sb, (k0 + k1) / 2.0, z1 + 0.31),
                    (sb, if out_high { wid } else { 0.0 }, z1 + 0.0 + 0.9),
                    0.05,
                );
                let _ = k1;
            }
            let (h0, h1) = if out_high { (wid + 0.3, wid + 0.55) } else { (-0.55, -0.3) };
            l.cuboid(m, paint_for(Tone::Lamp), len / 2.0 - 0.22, h0, z1 + 0.24, len / 2.0 + 0.22, h1, z1 + 0.3);
        }
        OpeningKind::Roller => {
            if o.bldg == Bldg::Plane {
                // the tail ramp's opening: a frame only
                for (s0, s1) in [(-w, lip), (len - lip, len + w)] {
                    l.cuboid(m, fp, s0, -0.04, z0, s1, wid + 0.04, z1 + w);
                }
                return;
            }
            // the guide rails both sides, hazard stripes at their feet; the drum box over the door outside
            let (r0, r1) = if out_high { (wid, wid + 0.12) } else { (-0.12, 0.0) };
            for (s0, s1) in [(-0.16, 0.0), (len, len + 0.16)] {
                l.cuboid(m, Paint::SteelDark, s0, r0, z0 + 1.2, s1, r1, z1);
                for k in 0..4 {
                    let z = z0 + k as f32 * 0.3;
                    let paint = if k % 2 == 0 { Paint::LineYellow } else { Paint::Hazard };
                    l.cuboid(m, paint, s0, r0, z, s1, r1, z + 0.3);
                }
            }
            let (d0, d1) = if out_high { (wid + 0.06, wid + 0.55) } else { (-0.55, -0.06) };
            l.cuboid(m, Paint::RollerDoor, -0.2, d0, z1, len + 0.2, d1, z1 + 0.6);
            let (e0, e1) = (d0.min(d1) - 0.01, d0.max(d1) + 0.01);
            l.cuboid(m, Paint::SteelDark, -0.22, e0, z1 + 0.6, len + 0.22, e1, z1 + 0.66);
            l.cuboid(
                m,
                paint_for(Tone::SnowCrest),
                -0.2,
                d0.min(d1) + 0.03,
                z1 + 0.66,
                len + 0.2,
                d0.max(d1) - 0.03,
                z1 + 0.74,
            );
            l.cuboid(m, Paint::RollerDoor, 0.0, 0.08, z1 - 0.18, len, wid - 0.08, z1);
            // the bay's number board beside it
            if outside.is_some() && len > 6.0 {
                let (b0, b1) = if out_high { (wid + 0.05, wid + 0.08) } else { (-0.08, -0.05) };
                l.cuboid(m, Paint::Trim, -1.6, b0, z1 - 1.6, -0.5, b1, z1 - 0.4);
                l.cuboid(m, Paint::SteelDark, -1.45, b0 - 0.005, z1 - 1.4, -0.65, b1 + 0.005, z1 - 0.6);
            }
        }
    }
}

/// The ship's breach: torn plates bent outward round the hole.
fn breach(m: &mut ArtMesh, a: Vec3, b: Vec3) {
    let y = a.y - 0.02;
    let n = 7;
    for k in 0..n {
        let t0 = k as f32 / n as f32;
        let t1 = (k + 1) as f32 / n as f32;
        let x0 = a.x + (b.x - a.x) * t0;
        let x1 = a.x + (b.x - a.x) * t1;
        let jag = 0.3 + 0.5 * hash01(x0, y, 3);
        // the top edge's teeth, bent out
        let top = [Vec3::new(x0, y, b.z), Vec3::new(x1, y, b.z), Vec3::new((x0 + x1) / 2.0, y - 0.35 * jag, b.z - jag)];
        m.poly(paint_for(Tone::ShipHull), &top, -Vec3::Y);
    }
    for (x, s) in [(a.x, 1.0), (b.x, -1.0)] {
        let mut z = a.z;
        while z < b.z - 0.4 {
            let j = 0.25 + 0.4 * hash01(x, z, 4);
            let tri = [Vec3::new(x, y, z), Vec3::new(x, y, z + 0.6), Vec3::new(x + s * j, y - 0.3 * j, z + 0.3)];
            m.poly(paint_for(Tone::ShipHull), &tri, -Vec3::Y);
            z += 0.6;
        }
    }
}

// ---------------------------------------------------------------------------------------------- roofs

/// A flat roof slab: the roof's paint, a coping round its outer edges (not where another piece of the same roof
/// carries on), a snow cap inside the coping.
pub fn flat_roof(ctx: &Ctx, m: &mut ArtMesh, bl: Bldg, paint: Paint, a: Vec3, b: Vec3, coping: Paint) {
    // (a few millimetres over 0.12: the cap's foot never lies level with a wall top the roof runs over)
    let cap = 0.123;
    let h = b.z - a.z;
    if h <= cap * 1.2 {
        m.cuboid(paint_for(Tone::SnowCrest), a, b);
        return;
    }
    let c = 0.18f32.min((b.x - a.x) / 4.0).min((b.y - a.y) / 4.0);
    m.cuboid(paint, a, Vec3::new(b.x, b.y, b.z - cap));
    // an edge carries on when a piece of the same roof lies just past its middle
    let mid = (a + b) / 2.0;
    let on = |x: f32, y: f32| {
        ctx.roofs.iter().any(|&(rb, ra, rbb)| {
            rb == bl && (rbb.z - b.z).abs() < 0.05 && x > ra.x && x < rbb.x && y > ra.y && y < rbb.y
        })
    };
    let open = [!on(mid.x, a.y - 0.3), !on(mid.x, b.y + 0.3), !on(a.x - 0.3, mid.y), !on(b.x + 0.3, mid.y)];
    let (s0, s1, w0, e1) = (
        if open[0] { c } else { 0.0 },
        if open[1] { c } else { 0.0 },
        if open[2] { c } else { 0.0 },
        if open[3] { c } else { 0.0 },
    );
    let z0 = b.z - cap;
    if open[0] {
        m.cuboid(coping, Vec3::new(a.x, a.y, z0), Vec3::new(b.x, a.y + c, b.z));
    }
    if open[1] {
        m.cuboid(coping, Vec3::new(a.x, b.y - c, z0), Vec3::new(b.x, b.y, b.z));
    }
    if open[2] {
        m.cuboid(coping, Vec3::new(a.x, a.y + s0, z0), Vec3::new(a.x + c, b.y - s1, b.z));
    }
    if open[3] {
        m.cuboid(coping, Vec3::new(b.x - c, a.y + s0, z0), Vec3::new(b.x, b.y - s1, b.z));
    }
    m.cuboid(paint_for(Tone::SnowCrest), Vec3::new(a.x + w0, a.y + s0, z0), Vec3::new(b.x - e1, b.y - s1, b.z - 0.01));
}

/// Roof kit on a roof (above its top `z`): low vents and hatches, thin flues, antennas and dishes on poles (never
/// more than knee high unless thin).
pub fn roof_kit(m: &mut ArtMesh, bl: Bldg, a: Vec3, b: Vec3) {
    let z = b.z;
    let (w, d) = (b.x - a.x, b.y - a.y);
    if w < 3.0 || d < 3.0 {
        return;
    }
    let along_x = w >= d;
    let l = Local::flat(a, b, Some(along_x));
    let (len, wid) = (l.len, l.wid);
    let seed = a.x * 0.37 + a.y * 0.11;
    match bl {
        Bldg::Module => {
            // two mushroom vents, a hatch, an antenna and a small dish on its pole at the far end
            for s in [len * 0.25, len * 0.62] {
                let c = l.p(s, wid * 0.5, z);
                m.prism(Paint::Steel, c, c + Vec3::Z * 0.32, 0.18, 8);
                m.frustum(Paint::SteelDark, c + Vec3::Z * 0.32, c + Vec3::Z * 0.42, 0.3, 0.1, 8);
            }
            l.cuboid(m, Paint::SteelDark, len * 0.42, wid * 0.3, z, len * 0.42 + 0.9, wid * 0.3 + 0.9, z + 0.18);
            l.cuboid(
                m,
                Paint::Steel,
                len * 0.42 + 0.06,
                wid * 0.3 + 0.06,
                z + 0.18,
                len * 0.42 + 0.84,
                wid * 0.3 + 0.84,
                z + 0.22,
            );
            let p = l.p(len - 1.2, wid * 0.7, z);
            m.bar(Paint::Steel, p, p + Vec3::Z * 4.5, 0.06);
            for k in 0..3 {
                let zz = p.z + 2.5 + k as f32 * 0.6;
                let half = 0.5 - k as f32 * 0.12;
                m.bar(Paint::Steel, Vec3::new(p.x - half, p.y, zz), Vec3::new(p.x + half, p.y, zz), 0.04);
            }
            if hash01(seed, 1.0, 3) < 0.6 {
                let q = l.p(1.3, wid * 0.3, z);
                m.bar(Paint::SteelDark, q, q + Vec3::Z * 2.2, 0.08);
                let dir = Vec3::new(0.6, -0.5, 0.6).normalize();
                m.frustum(paint_for(Tone::Radome), q + Vec3::Z * 2.2, q + Vec3::Z * 2.2 + dir * 0.35, 0.12, 0.55, 12);
            }
        }
        Bldg::DrillHouse | Bldg::PowerHall | Bldg::CatBarn => {
            // a row of low vents along the ridge line, roof hatches, a cable tray to the edge
            let n = (len / 9.0).floor().max(1.0) as usize;
            for k in 0..n {
                let s = len * (k as f32 + 0.5) / n as f32;
                let t = wid * (0.35 + 0.3 * hash01(seed, k as f32, 5));
                l.cuboid(m, Paint::Steel, s - 0.6, t - 0.6, z, s + 0.6, t + 0.6, z + 0.35);
                l.cuboid(m, Paint::SteelDark, s - 0.5, t - 0.5, z + 0.35, s + 0.5, t + 0.5, z + 0.42);
                l.cuboid(m, paint_for(Tone::SnowCrest), s - 0.45, t - 0.45, z + 0.42, s + 0.45, t + 0.45, z + 0.45);
            }
            // the cable tray along one long edge, on low stands
            l.cuboid(m, Paint::SteelDark, 1.0, wid - 1.6, z + 0.2, len - 1.0, wid - 1.1, z + 0.28);
            let mut s = 1.5;
            while s < len - 1.0 {
                l.cuboid(m, Paint::SteelDark, s - 0.04, wid - 1.4, z, s + 0.04, wid - 1.3, z + 0.2);
                s += 3.0;
            }
            // an aerial mast
            let p = l.p(len * 0.85, wid * 0.2, z);
            m.bar(Paint::Steel, p, p + Vec3::Z * 6.0, 0.08);
            m.prism(paint_for(Tone::Beacon), p + Vec3::Z * 6.0, p + Vec3::Z * 6.25, 0.09, 6);
        }
        Bldg::Hangar | Bldg::Tube | Bldg::Plane | Bldg::Hull | Bldg::Superstructure => {}
        _ => {
            let c = l.p(len * 0.5, wid * 0.5, z);
            m.prism(Paint::Steel, c, c + Vec3::Z * 0.3, 0.15, 8);
        }
    }
}

/// The hangar's gable roof (a sloped slab): standing seams down the slope, a ridge cap, snow on the slope's lower
/// half and a gutter at the eaves.
pub fn hangar_roof(m: &mut ArtMesh, a: Vec3, b: Vec3, rise: Vec3) {
    m.wedge(Paint::Roof, a, b, rise);
    let north = rise.y > 0.5;
    // the slope's height at y (from the eaves at the low side to the ridge)
    let (y_lo, y_hi) = if north { (a.y, b.y) } else { (b.y, a.y) };
    let zat = |y: f32| a.z + (b.z - a.z) * ((y - y_lo) / (y_hi - y_lo)).clamp(0.0, 1.0);
    let mut x = a.x + 0.5;
    while x < b.x - 0.3 {
        let (p0, p1) = (Vec3::new(x, y_lo, zat(y_lo) + 0.02), Vec3::new(x, y_hi, zat(y_hi) + 0.02));
        m.bar(Paint::Steel, p0, p1, 0.07);
        x += 1.2;
    }
    // snow lying on the lower part of the slope: a thin sheet over it
    let snow_to = y_lo + (y_hi - y_lo) * 0.55;
    let s = [Vec3::new(a.x + 0.3, y_lo, zat(y_lo) + 0.06), Vec3::new(b.x - 0.3, y_lo, zat(y_lo) + 0.06)];
    let t = [Vec3::new(b.x - 0.3, snow_to, zat(snow_to) + 0.06), Vec3::new(a.x + 0.3, snow_to, zat(snow_to) + 0.06)];
    let up = Vec3::new(0.0, if north { -1.0 } else { 1.0 } * (b.z - a.z), (y_hi - y_lo).abs()).normalize();
    m.poly(paint_for(Tone::SnowCrest), &[s[0], s[1], t[0], t[1]], up);
    // the ridge cap and the gutter
    m.cuboid(
        Paint::Trim,
        Vec3::new(a.x, y_hi.min(y_hi - 0.0) - 0.15, b.z - 0.05),
        Vec3::new(b.x, y_hi + 0.15, b.z + 0.08),
    );
    let (g0, g1) = if north { (a.y - 0.2, a.y) } else { (b.y, b.y + 0.2) };
    m.cuboid(Paint::Trim, Vec3::new(a.x, g0, a.z - 0.15), Vec3::new(b.x, g1, a.z + 0.05));
}

// ---------------------------------------------------------------------------------------------- stairs and landings

/// An open steel stair in its wedge's box: channel stringers on the slope, grating treads with yellow nosings and
/// open risers, hand rails both sides (Harbour Yard's stair, galvanised).
pub fn steel_stair(m: &mut ArtMesh, a: Vec3, b: Vec3, rise: Vec3) {
    let along_x = rise.x.abs() > 0.5;
    let mut l = Local::flat(a, b, Some(along_x));
    l.flip = (along_x && rise.x < 0.0) || (!along_x && rise.y < 0.0);
    let (run, wid, h) = (l.len, l.wid, b.z - a.z);
    let slope = |s: f32| a.z + h * s / run;
    let sw = 0.08;
    for t in [sw / 2.0, wid - sw / 2.0] {
        for dz in [0.05, 0.13, 0.21, 0.29] {
            let s0 = ((dz + 0.04) * run / h).min(run);
            l.bar(m, Paint::SteelDark, (s0, t, slope(s0) - dz), (run - 0.03, t, slope(run - 0.03) - dz), sw);
        }
        l.cuboid(m, Paint::SteelDark, 0.0, t - sw / 2.0, a.z, 0.4, t + sw / 2.0, a.z + 0.03);
    }
    let n = (h / 0.2).ceil().max(1.0) as usize;
    let tread = run / n as f32;
    for k in 0..n {
        let s0 = tread * k as f32 + 0.02;
        let s1 = tread * (k + 1) as f32 - 0.02;
        let tz = slope(tread * (k as f32 + 0.5)).max(a.z + 0.05);
        l.cuboid(m, Paint::Steel, s0, sw, tz - 0.04, s1, wid - sw, tz);
        l.cuboid(m, Paint::LineYellow, s0, sw, tz - 0.04, s0 + 0.05, wid - sw, tz + 0.005);
        for q in [0.3, 0.7] {
            let tq = sw + (wid - 2.0 * sw) * q;
            l.cuboid(m, Paint::SteelDark, s0, tq - 0.015, tz - 0.08, s1, tq + 0.015, tz - 0.04);
        }
        // snow in the back of every few treads outside
        if k % 3 == 1 {
            l.cuboid(m, paint_for(Tone::SnowCrest), s1 - 0.08, sw + 0.02, tz, s1 - 0.01, wid - sw - 0.02, tz + 0.04);
        }
    }
    for t in [sw / 2.0, wid - sw / 2.0] {
        let posts = [0.2, run * 0.35, run * 0.68, run - 0.08];
        for s in posts {
            l.bar(m, Paint::CraneYellow, (s, t, slope(s)), (s, t, slope(s) + 1.0), 0.05);
        }
        l.bar(m, Paint::CraneYellow, (0.2, t, slope(0.2) + 1.0), (run - 0.08, t, slope(run - 0.08) + 1.0), 0.06);
        l.bar(m, Paint::CraneYellow, (0.2, t, slope(0.2) + 0.5), (run - 0.08, t, slope(run - 0.08) + 0.5), 0.04);
    }
}

/// A concrete stair in its wedge's box: solid steps (each tread's top on the slope at its middle), a darker
/// nosing strip, cheek walls both sides with a steel rail on them.
pub fn concrete_stair(m: &mut ArtMesh, a: Vec3, b: Vec3, rise: Vec3) {
    let along_x = rise.x.abs() > 0.5;
    let mut l = Local::flat(a, b, Some(along_x));
    l.flip = (along_x && rise.x < 0.0) || (!along_x && rise.y < 0.0);
    let (run, wid, h) = (l.len, l.wid, b.z - a.z);
    let slope = |s: f32| a.z + h * s / run;
    let cheek = 0.3;
    let n = (h / 0.18).ceil().max(1.0) as usize;
    let tread = run / n as f32;
    for k in 0..n {
        let s0 = tread * k as f32;
        let s1 = tread * (k + 1) as f32;
        let tz = slope(tread * (k as f32 + 0.5));
        l.cuboid(m, Paint::Concrete, s0, cheek, a.z, s1, wid - cheek, tz);
        l.cuboid(m, Paint::SteelDark, s0, cheek + 0.02, tz, s0 + 0.06, wid - cheek - 0.02, tz + 0.005);
        if k % 2 == 0 {
            l.cuboid(m, paint_for(Tone::SnowCrest), s1 - 0.12, cheek, tz, s1 - 0.005, wid - cheek, tz + 0.05);
        }
    }
    // the cheeks: a sloped wall each side, a rail on posts over it
    for (t0, t1) in [(0.0, cheek), (wid - cheek, wid)] {
        let c = l.p(0.0, t0, 0.0);
        let _ = c;
        let corners = [
            l.p(0.0, t0, a.z),
            l.p(run, t0, a.z),
            l.p(run, t1, a.z),
            l.p(0.0, t1, a.z),
            l.p(0.0, t0, slope(0.0) + 0.35),
            l.p(run, t0, b.z + 0.35),
            l.p(run, t1, b.z + 0.35),
            l.p(0.0, t1, slope(0.0) + 0.35),
        ];
        m.hexa(Paint::Plinth, corners);
        let tc = (t0 + t1) / 2.0;
        for s in [0.3, run * 0.5, run - 0.2] {
            l.bar(m, Paint::CraneYellow, (s, tc, slope(s) + 0.35), (s, tc, slope(s) + 1.1), 0.05);
        }
        l.bar(m, Paint::CraneYellow, (0.3, tc, slope(0.3) + 1.1), (run - 0.2, tc, slope(run - 0.2) + 1.1), 0.06);
    }
}

/// A landing block (solid from the ground to its deck): drawn as a braced steel tower, its deck a grating with a
/// toe plate, corner posts, girts and X braces on every face so it reads as solid as it is.
pub fn landing(m: &mut ArtMesh, a: Vec3, b: Vec3) {
    let deck = 0.15;
    m.cuboid(Paint::Deck, Vec3::new(a.x, a.y, b.z - deck), b);
    m.cuboid(
        Paint::SteelDark,
        Vec3::new(a.x - 0.02, a.y - 0.02, b.z - deck - 0.12),
        Vec3::new(b.x + 0.02, b.y + 0.02, b.z - deck),
    );
    let p = 0.16;
    let corners = [(a.x, a.y), (b.x - p, a.y), (b.x - p, b.y - p), (a.x, b.y - p)];
    for (x, y) in corners {
        m.cuboid(Paint::Steel, Vec3::new(x, y, a.z), Vec3::new(x + p, y + p, b.z - deck - 0.12));
    }
    // the faces: girts every 1.5 m and an X in each bay, inside the box
    let lo = a.z + 0.3;
    let top = b.z - deck - 0.12;
    let bays = ((top - lo) / 1.6).ceil().max(1.0) as usize;
    let i = 0.06;
    let faces = [
        (Vec3::new(a.x + p, a.y + i, 0.0), Vec3::new(b.x - p, a.y + i, 0.0)),
        (Vec3::new(a.x + p, b.y - i, 0.0), Vec3::new(b.x - p, b.y - i, 0.0)),
        (Vec3::new(a.x + i, a.y + p, 0.0), Vec3::new(a.x + i, b.y - p, 0.0)),
        (Vec3::new(b.x - i, a.y + p, 0.0), Vec3::new(b.x - i, b.y - p, 0.0)),
    ];
    for (u, v) in faces {
        for k in 0..bays {
            let z0 = lo + (top - lo) * k as f32 / bays as f32;
            let z1 = lo + (top - lo) * (k + 1) as f32 / bays as f32;
            m.bar(Paint::SteelDark, u.with_z(z1), v.with_z(z1), 0.08);
            m.bar(Paint::Steel, u.with_z(z0 + 0.05), v.with_z(z1 - 0.05), 0.06);
            m.bar(Paint::Steel, v.with_z(z0 + 0.05), u.with_z(z1 - 0.05), 0.06);
        }
    }
}

// ---------------------------------------------------------------------------------------------- stilts

/// A stilt: a footing in the snow, a base plate, the steel post, a cap plate; knee braces from it up to the floor it
/// carries (above head height), toward the floor's middle.
pub fn stilt(ctx: &Ctx, m: &mut ArtMesh, a: Vec3, b: Vec3) {
    let c = (a + b) / 2.0;
    let r = (b.x - a.x).min(b.y - a.y) / 2.0;
    let ground = g::height(c.x, c.y);
    m.cuboid(
        Paint::Concrete,
        Vec3::new(c.x - r - 0.15, c.y - r - 0.15, a.z),
        Vec3::new(c.x + r + 0.15, c.y + r + 0.15, ground + 0.15),
    );
    m.cuboid(
        Paint::SteelDark,
        Vec3::new(c.x - r - 0.06, c.y - r - 0.06, ground + 0.15),
        Vec3::new(c.x + r + 0.06, c.y + r + 0.06, ground + 0.2),
    );
    m.cuboid(Paint::Steel, Vec3::new(a.x, a.y, ground + 0.2), Vec3::new(b.x, b.y, b.z - 0.06));
    m.cuboid(Paint::SteelDark, Vec3::new(a.x - 0.04, a.y - 0.04, b.z - 0.06), Vec3::new(b.x + 0.04, b.y + 0.04, b.z));
    // snow banked round its foot (low)
    m.frustum(
        paint_for(Tone::SnowCrest),
        Vec3::new(c.x, c.y, ground - 0.1),
        Vec3::new(c.x, c.y, ground + 0.3),
        r + 0.6,
        r + 0.25,
        8,
    );
    // knee braces toward the floor's middle, both ways
    let Some(&(_, fa, fb)) = ctx.floors.iter().find(|(_, fa, fb)| {
        c.x > fa.x - 0.5 && c.x < fb.x + 0.5 && c.y > fa.y - 0.5 && c.y < fb.y + 0.5 && (fa.z - b.z).abs() < 0.6
    }) else {
        return;
    };
    let fc = (fa + fb) / 2.0;
    let k = 1.1;
    if b.z - k < ground + 2.2 {
        return;
    }
    for d in [Vec3::new((fc.x - c.x).signum(), 0.0, 0.0), Vec3::new(0.0, (fc.y - c.y).signum(), 0.0)] {
        let reach = if d.x != 0.0 { (fc.x - c.x).abs() } else { (fc.y - c.y).abs() };
        if reach < k + 0.5 {
            continue;
        }
        m.bar(Paint::Steel, Vec3::new(c.x, c.y, b.z - k) + d * r, Vec3::new(c.x, c.y, b.z - 0.04) + d * (k + r), 0.1);
    }
}

/// The girders under a module's or a tube's floor (above head height), along its length over the stilt lines.
pub fn floor_girders(m: &mut ArtMesh, a: Vec3, b: Vec3) {
    let along_x = b.x - a.x >= b.y - a.y;
    let l = Local::flat(a, b, Some(along_x));
    let (len, wid) = (l.len, l.wid);
    for t in [0.15, wid / 2.0 - 0.07, wid - 0.29] {
        l.cuboid(m, Paint::SteelDark, 0.1, t, a.z - 0.32, len - 0.1, t + 0.14, a.z);
    }
    // the floor's edge as a steel channel, the floor's top in its own paint
    let n = (len / 2.4).floor().max(1.0) as usize;
    for k in 1..n {
        let s = len * k as f32 / n as f32;
        l.cuboid(m, Paint::SteelDark, s - 0.06, 0.15, a.z - 0.22, s + 0.06, wid - 0.15, a.z);
    }
}

// ---------------------------------------------------------------------------------------------- inside

/// The halls' roof structure: trusses across the short span every 6 m, a lamp fitting's rods kept clear, purlins
/// along; wall columns as shallow pilasters and a girt round the walls at 3 m.
#[allow(clippy::too_many_arguments)]
pub fn hall_trusses(
    level: &Level,
    m: &mut ArtMesh,
    (x0, y0, x1, y1): (f32, f32, f32, f32),
    top: f32,
    floor: f32,
    skip: &[(f32, f32)],
    gable: Option<f32>,
) {
    let along_x = x1 - x0 >= y1 - y0;
    let a = Vec3::new(x0 + 0.22, y0 + 0.22, floor);
    let b = Vec3::new(x1 - 0.22, y1 - 0.22, top);
    let l = Local::flat(a, b, Some(along_x));
    let (len, wid) = (l.len, l.wid);
    let depth = 0.85;
    let mut s = 3.0;
    while s < len - 1.0 {
        let here = l.p(s, 0.0, 0.0);
        let u = if along_x { here.x } else { here.y };
        if skip.iter().any(|&(k0, k1)| u > k0 - 0.5 && u < k1 + 0.5) {
            s += 6.0;
            continue;
        }
        l.bar(m, Paint::SteelDark, (s, 0.0, top - 0.12), (s, wid, top - 0.12), 0.16);
        l.bar(m, Paint::SteelDark, (s, 0.0, top - depth), (s, wid, top - depth), 0.14);
        let n = (wid / 2.2).round().max(2.0) as usize;
        for i in 0..n {
            let t0 = wid * i as f32 / n as f32;
            let t1 = wid * (i + 1) as f32 / n as f32;
            let (za, zb) = if i % 2 == 0 { (top - depth, top - 0.12) } else { (top - 0.12, top - depth) };
            l.bar(m, Paint::SteelDark, (s, t0, za), (s, t1, zb), 0.08);
        }
        // a gable's rafters and king post over the tie
        if let Some(ridge) = gable {
            l.bar(m, Paint::SteelDark, (s, 0.0, top - 0.05), (s, wid / 2.0, ridge - 0.25), 0.16);
            l.bar(m, Paint::SteelDark, (s, wid, top - 0.05), (s, wid / 2.0, ridge - 0.25), 0.16);
            l.bar(m, Paint::SteelDark, (s, wid / 2.0, top - depth), (s, wid / 2.0, ridge - 0.25), 0.12);
        }
        // the columns at the truss's ends: pilasters against the walls, where nothing else stands
        for t in [0.0, wid - 0.18] {
            let (p, q) = (l.p(s - 0.15, t, floor + 0.05), l.p(s + 0.15, t + 0.18, top - 0.2));
            let (lo, hi) = (p.min(q), p.max(q));
            let c = (lo + hi) / 2.0;
            let half = (hi - lo) / 2.0 + Vec3::splat(0.03);
            if level.world.box_free(Vec3::new(c.x, c.z, -c.y), Vec3::new(half.x, half.z, half.y)) {
                l.cuboid(m, Paint::SteelDark, s - 0.15, t, floor, s + 0.15, t + 0.18, top - 0.12);
            }
        }
        s += 6.0;
    }
    // purlins along the hall between the trusses' top chords
    let n = (wid / 4.0).round().max(2.0) as usize;
    for i in 1..n {
        let t = wid * i as f32 / n as f32;
        l.bar(m, Paint::Steel, (0.0, t, top - 0.25), (len, t, top - 0.25), 0.1);
    }
}

/// Yellow marks on a hall's floor (lanes, bays).
pub fn floor_lines(m: &mut ArtMesh, lines: &[(f32, f32, f32, f32)], z: f32) {
    for &(x0, y0, x1, y1) in lines {
        m.mark(Paint::LineYellow, x0, y0, x1, y1, z);
    }
}

/// The ship's hold: frames (ribs) up its walls, deck beams across under the deck, plate seams in the floor.
pub fn hold_frames(m: &mut ArtMesh) {
    let (x0, y0, x1, y1, top) = layout::hold_inside();
    let z0 = layout::HOLD_FLOOR;
    let mut x = x0 + 1.5;
    while x < x1 - 1.0 {
        // the south wall has the breach at 318-324
        if !(317.0..=325.0).contains(&x) {
            m.cuboid(Paint::SteelDark, Vec3::new(x - 0.08, y0 + 0.02, z0), Vec3::new(x + 0.08, y0 + 0.16, top));
        } else {
            m.cuboid(Paint::SteelDark, Vec3::new(x - 0.08, y0 + 0.02, 5.0), Vec3::new(x + 0.08, y0 + 0.16, top));
        }
        if !(311.0..=313.0).contains(&x) && !(339.0..=341.0).contains(&x) {
            m.cuboid(Paint::SteelDark, Vec3::new(x - 0.08, y1 - 0.16, z0), Vec3::new(x + 0.08, y1 - 0.02, top));
        }
        // the deck beam across (clear of the hatch at 336-348)
        if !(335.5..=348.5).contains(&x) {
            m.cuboid(Paint::Steel, Vec3::new(x - 0.1, y0 + 0.16, top - 0.35), Vec3::new(x + 0.1, y1 - 0.16, top));
        }
        x += 3.0;
    }
    let mut y = y0 + 3.0;
    while y < y1 - 1.0 {
        m.mark(Paint::SteelDark, x0 + 0.3, y - 0.02, x1 - 0.3, y + 0.02, z0);
        y += 3.0;
    }
}

// ---------------------------------------------------------------------------------------------- services

/// A power line on poles from the Power Plant to the drill, the Stilts and the Cat Barn (along the hand lines, a
/// few metres off them), the cables sagging between the crossarms; floodlights on the yards; fuel lines from the
/// tank farm to the hall; cable trays under the tubes; signs on the buildings.
pub fn services(ctx: &Ctx, m: &mut ArtMesh, level: &Level) {
    let free = |x: f32, y: f32, h: f32| {
        let z = g::height(x, y);
        level.world.box_free(Vec3::new(x, z + 0.2 + h / 2.0, -y), Vec3::new(0.4, h / 2.0, 0.4))
            && g::crevasse_depth(x, y).is_none()
            && g::along(&g::ROAD, x, y).0 > g::ROAD_W / 2.0 + 1.0
    };
    // the power line
    let routes: [&[(f32, f32)]; 4] = [
        &[(272.0, 349.0), (300.0, 366.0), (360.0, 386.0), (424.0, 398.0), (444.0, 401.0)],
        &[(440.0, 456.0), (444.0, 470.0)],
        &[(526.0, 436.0), (548.0, 404.0), (568.0, 376.0), (585.0, 356.0)],
        &[(330.0, 236.0), (304.0, 288.0), (268.0, 316.0)],
    ];
    for route in routes {
        let mut poles: Vec<Vec3> = Vec::new();
        for w in route.windows(2) {
            let (p0, p1) = (Vec2::from(w[0]), Vec2::from(w[1]));
            let len = p0.distance(p1);
            let n = (len / 24.0).ceil().max(1.0) as usize;
            for k in 0..=n {
                if k == 0 && !poles.is_empty() {
                    continue;
                }
                let p = p0.lerp(p1, k as f32 / n as f32);
                if free(p.x, p.y, 9.0) {
                    poles.push(p.extend(g::height(p.x, p.y)));
                }
            }
        }
        let mut arms: Vec<[Vec3; 3]> = Vec::new();
        for (i, p) in poles.iter().enumerate() {
            let next =
                poles.get(i + 1).or(i.checked_sub(1).and_then(|j| poles.get(j))).copied().unwrap_or(*p + Vec3::X);
            let dir = (next - *p).with_z(0.0).normalize_or(Vec3::X);
            let across = Vec3::new(-dir.y, dir.x, 0.0);
            let top = *p + Vec3::Z * 8.5;
            m.prism(Paint::Bark, *p - Vec3::Z * 0.3, top, 0.13, 8);
            m.bar(Paint::SteelDark, top - Vec3::Z * 0.5 - across * 1.1, top - Vec3::Z * 0.5 + across * 1.1, 0.1);
            let arm =
                [top - Vec3::Z * 0.33 - across * 0.95, top + Vec3::Z * 0.12, top - Vec3::Z * 0.33 + across * 0.95];
            for q in arm {
                m.prism(Paint::Trim, q - Vec3::Z * 0.12, q, 0.04, 6);
            }
            // a lamp on every other pole, facing along the line
            if i % 2 == 0 {
                let lp = *p + Vec3::Z * 6.0 + across * 0.3;
                m.bar(Paint::SteelDark, *p + Vec3::Z * 6.0, lp, 0.05);
                m.cuboid(paint_for(Tone::Lamp), lp - Vec3::new(0.15, 0.15, 0.08), lp + Vec3::new(0.15, 0.15, 0.0));
            }
            arms.push(arm);
        }
        for w in arms.windows(2) {
            for k in 0..3 {
                sag(m, w[0][k], w[1][k], 0.5);
            }
        }
    }
    // cable trays under the tubes' floors, on hangers (above head height)
    for &(bl, a, b) in &ctx.floors {
        if bl != Bldg::Tube {
            continue;
        }
        let along_x = b.x - a.x >= b.y - a.y;
        let l = Local::flat(a, b, Some(along_x));
        let (len, wid) = (l.len, l.wid);
        let z = a.z - 0.55;
        l.cuboid(m, Paint::SteelDark, 0.2, wid * 0.2, z - 0.04, len - 0.2, wid * 0.2 + 0.5, z);
        l.cuboid(m, Paint::Box(6), 0.25, wid * 0.2 + 0.08, z, len - 0.25, wid * 0.2 + 0.42, z + 0.1);
        // the insulated water and heat pipes beside it
        for (t, r) in [(wid * 0.65, 0.16), (wid * 0.82, 0.12)] {
            m.prism(Paint::Trim, l.p(0.2, t, z + 0.05), l.p(len - 0.2, t, z + 0.05), r, 8);
        }
        let mut s = 1.0;
        while s < len - 0.5 {
            for t in [wid * 0.2, wid * 0.2 + 0.5] {
                l.bar(m, Paint::SteelDark, (s, t, z - 0.04), (s, t, a.z), 0.03);
            }
            s += 2.0;
        }
    }
    // fuel lines from the tank farm into the Power Plant's west wall, on low sleepers (knee high)
    let fuel: [&[(f32, f32)]; 2] = [
        &[(190.0, 330.0), (214.0, 330.0), (222.5, 320.5), (226.0, 320.5)],
        &[(208.0, 306.5), (208.0, 318.0), (214.0, 330.0)],
    ];
    for line in fuel {
        for w in line.windows(2) {
            let (p0, p1) = (Vec2::from(w[0]), Vec2::from(w[1]));
            let z = g::SHELF + 0.32;
            for (k, r) in [(0.0f32, 0.11f32), (0.35, 0.08)] {
                let d = (p1 - p0).normalize().perp() * k;
                m.prism(Paint::Box(6), (p0 + d).extend(z + k * 0.1), (p1 + d).extend(z + k * 0.1), r, 8);
            }
            let len = p0.distance(p1);
            let n = (len / 3.0).ceil() as usize;
            for i in 0..=n {
                let p = p0.lerp(p1, i as f32 / n as f32);
                let d = (p1 - p0).normalize().perp();
                let (q0, q1) = (p - d * 0.3, p + d * 0.6);
                m.bar(Paint::WoodDark, q0.extend(g::SHELF + 0.12), q1.extend(g::SHELF + 0.12), 0.16);
            }
        }
    }
    floodlights(m, level);
    signs(m);
}

/// A cable from `a` to `b` sagging `sag` metres in its middle, in six straight pieces.
fn sag(m: &mut ArtMesh, a: Vec3, b: Vec3, sag: f32) {
    let n = 6;
    let at = |k: usize| {
        let t = k as f32 / n as f32;
        a.lerp(b, t) - Vec3::Z * sag * 4.0 * t * (1.0 - t)
    };
    for k in 0..n {
        m.bar(Paint::SteelDark, at(k), at(k + 1), 0.035);
    }
}

/// Floodlight masts at the corners of the yards: a lattice of three legs is too much; a tapered pole, a head frame
/// with four lamps, a ladder up one side.
fn floodlights(m: &mut ArtMesh, level: &Level) {
    let spots = [
        (424.0, 372.0),
        (581.0, 372.0),
        (424.0, 468.0),
        (581.0, 468.0),
        (306.0, 470.0),
        (446.0, 566.0),
        (571.0, 296.0),
        (651.0, 354.0),
        (220.0, 316.0),
        (273.0, 346.0),
        (826.0, 258.0),
        (826.0, 308.0),
        (742.0, 392.0),
    ];
    for (x, y) in spots {
        let z = g::height(x, y);
        if !level.world.box_free(Vec3::new(x, z + 6.0, -y), Vec3::new(0.3, 5.5, 0.3)) {
            continue;
        }
        let p = Vec3::new(x, y, z);
        m.cuboid(Paint::Concrete, p - Vec3::new(0.35, 0.35, 0.3), p + Vec3::new(0.35, 0.35, 0.2));
        m.frustum(Paint::Steel, p + Vec3::Z * 0.2, p + Vec3::Z * 12.0, 0.16, 0.09, 8);
        let h = p + Vec3::Z * 12.0;
        m.cuboid(Paint::SteelDark, h + Vec3::new(-0.9, -0.08, 0.0), h + Vec3::new(0.9, 0.08, 0.12));
        for k in [-0.65f32, -0.22, 0.22, 0.65] {
            let c = h + Vec3::new(k, 0.0, 0.3);
            m.cuboid(Paint::SteelDark, c - Vec3::new(0.18, 0.12, 0.18), c + Vec3::new(0.18, 0.06, 0.18));
            // the lamp faces the yard: toward the station's middle
            m.cuboid(paint_for(Tone::Lamp), c - Vec3::new(0.14, 0.14, 0.14), c + Vec3::new(0.14, -0.11, 0.14));
        }
        // the ladder's rails
        for k in [-0.2, 0.2] {
            m.bar(Paint::SteelDark, p + Vec3::new(k, 0.25, 2.5), p + Vec3::new(k, 0.2, 11.5), 0.035);
        }
    }
}

/// The buildings' name boards (a white board, a coloured band, a dark bar where the lettering would be) on their
/// outside walls, a few centimetres proud of the ribs.
fn signs(m: &mut ArtMesh) {
    // the board's span along its wall, the wall's outside face (the coordinate across it) and outward sign, z0, z1,
    // the band's paint; `along_x` whether the wall runs along x
    let boards: [(bool, f32, f32, f32, f32, f32, f32, Paint); 6] = [
        (true, 470.0, 488.0, 452.2, 1.0, 21.6, 23.2, Paint::Hazard),
        (true, 236.0, 250.0, 342.2, 1.0, 19.8, 21.2, paint_for(Tone::PowerBlue)),
        (true, 602.0, 618.0, 350.2, 1.0, 20.1, 21.3, paint_for(Tone::BarnGreen)),
        (true, 602.0, 618.0, 299.8, -1.0, 20.1, 21.3, paint_for(Tone::BarnGreen)),
        (true, 848.0, 866.0, 304.2, 1.0, 17.2, 18.8, Paint::SteelDark),
        (true, 579.0, 591.0, 143.2, 1.0, 36.2, 37.3, paint_for(Tone::RadomeBand)),
    ];
    for (along_x, s0, s1, face, out, z0, z1, band) in boards {
        // (s0..s1 along, d0..d1 out from the face, z0..z1) as a design box
        let bx = |m: &mut ArtMesh, p: Paint, s0: f32, s1: f32, d0: f32, d1: f32, z0: f32, z1: f32| {
            let (c0, c1) = (face + out * d0, face + out * d1);
            let (c0, c1) = (c0.min(c1), c0.max(c1));
            if along_x {
                m.cuboid(p, Vec3::new(s0, c0, z0), Vec3::new(s1, c1, z1));
            } else {
                m.cuboid(p, Vec3::new(c0, s0, z0), Vec3::new(c1, s1, z1));
            }
        };
        let h = z1 - z0;
        let w = s1 - s0;
        bx(m, Paint::Trim, s0, s1, 0.06, 0.1, z0, z1);
        bx(m, band, s0, s1, 0.1, 0.11, z0, z0 + h * 0.22);
        bx(m, Paint::SteelDark, s0 + w * 0.08, s0 + w * 0.7, 0.1, 0.11, z0 + h * 0.42, z0 + h * 0.78);
        bx(m, band, s0 + w * 0.76, s0 + w * 0.92, 0.1, 0.11, z0 + h * 0.42, z0 + h * 0.78);
        // its brackets back to the wall
        for s in [s0 + 0.3, s1 - 0.3] {
            bx(m, Paint::SteelDark, s - 0.04, s + 0.04, 0.0, 0.06, z0 + h * 0.3, z0 + h * 0.7);
        }
    }
}
