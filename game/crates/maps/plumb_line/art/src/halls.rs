//! SKYFOOT's big halls to Harbour Yard's warehouse standard (the coordinator's art pass, 2026-12-08): the Pod Works
//! hangar and the power plant's turbine hall, read back from the fill's wall pieces ([`super::town::fill_buildings`]).
//!
//! - **Outside:** a concrete plinth, ribbed cladding (the hangar) or precast panels with their joints (the turbine
//!   hall), a clerestory of glass high on the long walls (inside and out), a fascia with a coloured stripe, downpipes,
//!   the hangar's sliding door leaves parked beside its big doors under their track, the turbine hall's roller doors.
//! - **The roof:** standing seams, skylight strips, the hangar's ridge vents, air handlers and a guard rail round its
//!   edge (it is out of reach); the turbine hall's walkable roof keeps to low kit (seams, skylights, low vents).
//! - **Inside (overhead):** trusses across the short span with purlins, hanging lamps under them, ribs on the inner
//!   faces, the turbine hall's teal pipe runs along its long walls, lane lines on the hangar's floor.
//!
//! Nothing here is solid: it is all on the walls' faces, over the roof, or above anyone's head.

use super::kit::SIGNAL;
use super::town::{Face, FaceFrame, FillBuilding, HoleKind, Side};
use crate::harbour::Paint;
use crate::harbour::mesh::ArtMesh;
use bevy::math::Vec3;

/// How a hall is dressed.
#[derive(Debug, Clone, Copy)]
struct Hall {
    rib: Option<Paint>,
    panels: bool,
    stripe: Paint,
    /// The clerestory's bottom and top (m above the floor).
    clerestory: (f32, f32),
    /// Sliding leaves (the hangar) or roller doors at the big openings.
    sliding: bool,
    /// Its roof is out of reach (kit may stand tall on it).
    tall_roof_kit: bool,
    pipes: bool,
    truss_every: f32,
}

fn hall_of(id: &str) -> Option<Hall> {
    match id {
        "pw_hangar" => Some(Hall {
            rib: Some(Paint::BoxGroove(2)),
            panels: false,
            stripe: SIGNAL,
            clerestory: (19.0, 23.0),
            sliding: true,
            tall_roof_kit: true,
            pipes: false,
            truss_every: 12.0,
        }),
        "plant_hall" => Some(Hall {
            rib: None,
            panels: true,
            stripe: Paint::PlantTeal,
            clerestory: (12.5, 15.5),
            sliding: false,
            tall_roof_kit: false,
            pipes: true,
            truss_every: 10.0,
        }),
        _ => None,
    }
}

/// Whether a fill building is one of the big halls (dressed here, not by the town).
pub fn is_hall(id: &str) -> bool {
    hall_of(id).is_some()
}

/// The spans of `a0..a1` clear of `cuts` (each widened by `pad`).
fn clear(a0: f32, a1: f32, cuts: &[(f32, f32)], pad: f32) -> Vec<(f32, f32)> {
    let mut cs: Vec<(f32, f32)> = cuts.iter().map(|&(p, q)| (p - pad, q + pad)).collect();
    cs.sort_by(|p, q| p.0.total_cmp(&q.0));
    let mut out = Vec::new();
    let mut s = a0;
    for (p, q) in cs {
        if p > s + 1e-3 {
            out.push((s, p.min(a1)));
        }
        s = s.max(q);
    }
    if a1 > s + 1e-3 {
        out.push((s, a1));
    }
    out.into_iter().filter(|(p, q)| q - p > 0.05).collect()
}

pub fn dress_hall(m: &mut ArtMesh, b: &FillBuilding) {
    let Some(h) = hall_of(&b.id) else { return };
    for side in &b.sides {
        walls(m, &h, side);
    }
    let Some(&(rlo, rhi)) = b.roof.first() else { return };
    roof(m, &h, b, rlo, rhi);
    inside(m, &h, b, rlo.z - 0.25);
}

/// One wall's dressing, outside and in.
fn walls(m: &mut ArtMesh, h: &Hall, side: &Side) {
    let f = &side.f;
    let (z0, z1, t) = (side.z0, side.z1, side.t);
    // the inner face: the same frame turned round
    let inner = FaceFrame {
        face: match f.face {
            Face::S => Face::N,
            Face::N => Face::S,
            Face::W => Face::E,
            Face::E => Face::W,
        },
        out: f.out - f.normal().dot(Vec3::ONE) * t,
    };
    let (r0, r1) = if f.face.along_x() { (side.s0, side.s1) } else { (side.s0 - t, side.s1 + t) };
    let floor: Vec<(f32, f32)> = side
        .holes
        .iter()
        .filter(|o| matches!(side.kind(o), HoleKind::Door | HoleKind::Big))
        .map(|o| (o.s0, o.s1))
        .collect();
    let holes_at = |za: f32, zb: f32| -> Vec<(f32, f32)> {
        side.holes.iter().filter(|o| o.z0 < zb && o.z1 > za).map(|o| (o.s0, o.s1)).collect()
    };
    let long = f.face.along_x();
    // the plinth
    for (a, bb) in clear(r0, r1, &floor, 0.2) {
        f.cuboid(m, Paint::Concrete, a, bb, 0.0, 0.05, z0, z0 + 1.2);
    }
    // the fascia and its stripe; the clerestory band on the long walls
    let (fz, sz) = (z1 - 0.9, z1 - 1.3);
    for (a, bb) in clear(r0, r1, &holes_at(sz, z1), 0.1) {
        f.cuboid(m, Paint::Trim, a, bb, 0.0, 0.07, fz, z1);
        f.cuboid(m, h.stripe, a, bb, 0.0, 0.05, sz, fz);
    }
    let (c0, c1) = (z0 + h.clerestory.0, z0 + h.clerestory.1);
    let glazed = long && c1 < sz;
    if glazed {
        for (a, bb) in clear(r0 + 2.0, r1 - 2.0, &holes_at(c0 - 0.2, c1 + 0.2), 1.0) {
            for fr in [f, &inner] {
                fr.cuboid(m, Paint::Glass, a, bb, 0.0, 0.03, c0, c1);
                fr.cuboid(m, Paint::Trim, a - 0.1, bb + 0.1, 0.0, 0.15, c0 - 0.12, c0);
                fr.cuboid(m, Paint::WindowFrame, a - 0.06, bb + 0.06, 0.0, 0.06, c1, c1 + 0.08);
                let n = ((bb - a) / 2.0).round().max(1.0) as usize;
                for i in 0..=n {
                    let s = a + (bb - a) * i as f32 / n as f32;
                    fr.cuboid(m, Paint::WindowFrame, s - 0.05, s + 0.05, 0.03, 0.06, c0, c1);
                }
            }
        }
    }
    // the cladding: ribs every 0.9 m (both faces), or precast panels' joints
    let bands: Vec<(f32, f32)> =
        if glazed { vec![(z0 + 1.2, c0 - 0.12), (c1 + 0.08, sz)] } else { vec![(z0 + 1.2, sz)] };
    for (za, zb) in bands {
        if zb - za < 0.3 {
            continue;
        }
        let cuts = holes_at(za, zb);
        if let Some(rib) = h.rib {
            let mut s = r0 + 0.45;
            while s < r1 - 0.3 {
                if !cuts.iter().any(|&(p, q)| s > p - 0.4 && s < q + 0.4) {
                    f.cuboid(m, rib, s - 0.07, s + 0.07, 0.0, 0.035, za, zb);
                    inner.cuboid(m, rib, s - 0.07, s + 0.07, 0.0, 0.035, za, zb);
                }
                s += 0.9;
            }
        }
        if h.panels {
            // horizontal joints every 3 m, vertical every 4 m
            let mut z = za + 3.0;
            while z < zb - 0.5 {
                for (a, bb) in clear(r0 + 0.2, r1 - 0.2, &holes_at(z - 0.05, z + 0.05), 0.15) {
                    f.cuboid(m, Paint::Joint, a, bb, 0.0, 0.015, z - 0.03, z + 0.03);
                }
                z += 3.0;
            }
            let mut s = r0 + 4.0;
            while s < r1 - 1.0 {
                if !cuts.iter().any(|&(p, q)| s > p - 0.3 && s < q + 0.3) {
                    f.cuboid(m, Paint::Joint, s - 0.03, s + 0.03, 0.0, 0.012, za, zb);
                }
                s += 4.0;
            }
        }
    }
    // the openings
    for o in &side.holes {
        match side.kind(o) {
            HoleKind::Big if h.sliding => sliding_leaves(m, f, o.s0, o.s1, o.z0, o.z1),
            HoleKind::Big => {
                f.cuboid(m, Paint::RollerDoor, o.s0 - 0.2, o.s1 + 0.2, 0.0, 0.6, o.z1, o.z1 + 0.7);
                f.cuboid(m, Paint::SteelDark, o.s0 - 0.22, o.s1 + 0.22, 0.0, 0.62, o.z1 + 0.7, o.z1 + 0.76);
                for (a, bb) in [(o.s0 - 0.2, o.s0), (o.s1, o.s1 + 0.2)] {
                    f.cuboid(m, Paint::SteelDark, a, bb, 0.0, 0.14, o.z0 + 1.2, o.z1);
                    for k in 0..4 {
                        let z = o.z0 + k as f32 * 0.3;
                        let p = if k % 2 == 0 { Paint::LineYellow } else { Paint::Hazard };
                        f.cuboid(m, p, a, bb, 0.0, 0.14, z, z + 0.3);
                    }
                }
            }
            HoleKind::Door => {
                let w = 0.12;
                f.cuboid(m, Paint::WindowFrame, o.s0 - w, o.s0 + 0.02, 0.0, 0.08, o.z0, o.z1 + w);
                f.cuboid(m, Paint::WindowFrame, o.s1 - 0.02, o.s1 + w, 0.0, 0.08, o.z0, o.z1 + w);
                f.cuboid(m, Paint::WindowFrame, o.s0 + 0.02, o.s1 - 0.02, 0.0, 0.08, o.z1 - 0.02, o.z1 + w);
                f.cuboid(m, Paint::SteelDark, o.s0 - 0.5, o.s1 + 0.5, 0.0, 1.0, o.z1 + 0.35, o.z1 + 0.47);
                f.cuboid(
                    m,
                    Paint::Lamp,
                    (o.s0 + o.s1) / 2.0 - 0.2,
                    (o.s0 + o.s1) / 2.0 + 0.2,
                    0.4,
                    0.6,
                    o.z1 + 0.3,
                    o.z1 + 0.35,
                );
            }
            _ => {}
        }
    }
    // downpipes from the fascia every 18 m on the long walls
    if long {
        let mut s = r0 + 3.0;
        while s < r1 - 2.0 {
            if !side.holes.iter().any(|o| s > o.s0 - 6.0 && s < o.s1 + 6.0) {
                m.bar(Paint::Trim, f.p(s, 0.14, z0 + 0.12), f.p(s, 0.14, fz), 0.14);
                f.cuboid(m, Paint::Trim, s - 0.14, s + 0.14, 0.0, 0.3, z0, z0 + 0.12);
            }
            s += 18.0;
        }
    }
}

/// A hangar door's sliding leaves parked open beside it, two a side on their track, the track beam over the door, and
/// hazard bands up the jambs.
fn sliding_leaves(m: &mut ArtMesh, f: &FaceFrame, s0: f32, s1: f32, z0: f32, z1: f32) {
    let leaf = (s1 - s0) / 4.0;
    f.cuboid(m, Paint::SteelDark, s0 - 2.0 * leaf - 0.4, s1 + 2.0 * leaf + 0.4, 0.0, 0.9, z1 + 0.05, z1 + 0.65);
    for (k, d) in [(0usize, 0.15f32), (1, 0.5)] {
        for left in [true, false] {
            let (a, bb) = if left {
                (s0 - leaf * (k + 1) as f32 + 0.05, s0 - leaf * k as f32 - 0.05)
            } else {
                (s1 + leaf * k as f32 + 0.05, s1 + leaf * (k + 1) as f32 - 0.05)
            };
            f.cuboid(m, Paint::RollerDoor, a, bb, d, d + 0.25, z0 + 0.1, z1);
            // its ribs, a hazard foot
            let mut z = z0 + 1.5;
            while z < z1 - 0.5 {
                f.cuboid(m, Paint::Steel, a + 0.1, bb - 0.1, d + 0.25, d + 0.29, z, z + 0.12);
                z += 1.5;
            }
            f.cuboid(m, Paint::Hazard, a + 0.02, bb - 0.02, d + 0.25, d + 0.28, z0 + 0.15, z0 + 0.6);
        }
    }
    for (a, bb) in [(s0 - 0.35, s0 - 0.05), (s1 + 0.05, s1 + 0.35)] {
        for k in 0..8 {
            let z = z0 + k as f32 * 0.4;
            let p = if k % 2 == 0 { Paint::LineYellow } else { Paint::Hazard };
            f.cuboid(m, p, a, bb, 0.0, 0.03, z, z + 0.4);
        }
    }
}

/// The roof's seams, skylights, vents and edge.
fn roof(m: &mut ArtMesh, h: &Hall, b: &FillBuilding, lo: Vec3, hi: Vec3) {
    let z = hi.z;
    let (x0, y0, x1, y1) = (lo.x, lo.y, hi.x, hi.y);
    // skylight strips across the short way, every 15 m (hangar) or 10 m
    let every = if h.tall_roof_kit { 15.0 } else { 10.0 };
    let mut lights = Vec::new();
    let mut x = x0 + every / 2.0;
    while x + 1.6 < x1 - 2.0 {
        lights.push((x, x + 1.6));
        x += every;
    }
    let (ly0, ly1) = (y0 + 5.0, y1 - 5.0);
    for &(a, bb) in &lights {
        m.cuboid(Paint::Skylight, Vec3::new(a, ly0, z), Vec3::new(bb, ly1, z + 0.14));
        m.cuboid(Paint::Trim, Vec3::new(a - 0.08, ly0 - 0.08, z), Vec3::new(a, ly1 + 0.08, z + 0.2));
        m.cuboid(Paint::Trim, Vec3::new(bb, ly0 - 0.08, z), Vec3::new(bb + 0.08, ly1 + 0.08, z + 0.2));
        m.cuboid(Paint::Trim, Vec3::new(a, ly0 - 0.08, z), Vec3::new(bb, ly0, z + 0.2));
        m.cuboid(Paint::Trim, Vec3::new(a, ly1, z), Vec3::new(bb, ly1 + 0.08, z + 0.2));
    }
    // standing seams the short way, every 1.2 m, clear of the skylights
    let mut x = x0 + 0.6;
    while x < x1 - 0.3 {
        if !lights.iter().any(|&(a, bb)| x > a - 0.2 && x < bb + 0.2) {
            m.cuboid(Paint::Deck, Vec3::new(x - 0.04, y0 + 0.1, z), Vec3::new(x + 0.04, y1 - 0.1, z + 0.06));
        } else {
            m.cuboid(Paint::Deck, Vec3::new(x - 0.04, y0 + 0.1, z), Vec3::new(x + 0.04, ly0 - 0.2, z + 0.06));
            m.cuboid(Paint::Deck, Vec3::new(x - 0.04, ly1 + 0.2, z), Vec3::new(x + 0.04, y1 - 0.1, z + 0.06));
        }
        x += 1.2;
    }
    let ym = (y0 + y1) / 2.0;
    if h.tall_roof_kit {
        // ridge vents along the middle, between the skylights
        for w in lights.windows(2) {
            let (a, bb) = (w[0].1 + 2.5, w[1].0 - 2.5);
            if bb - a < 3.0 {
                continue;
            }
            m.cuboid(Paint::Steel, Vec3::new(a, ym - 0.9, z - 0.02), Vec3::new(bb, ym + 0.9, z + 0.9));
            m.cuboid(Paint::Roof, Vec3::new(a - 0.15, ym - 1.1, z + 0.9), Vec3::new(bb + 0.15, ym + 1.1, z + 1.05));
            let mut s = a + 0.3;
            while s < bb - 0.3 {
                for (ya, yb) in [(ym - 0.94, ym - 0.9), (ym + 0.9, ym + 0.94)] {
                    m.cuboid(Paint::SteelDark, Vec3::new(s, ya, z + 0.2), Vec3::new(s + 0.25, yb, z + 0.75));
                }
                s += 0.45;
            }
        }
        // air handlers near the east end, and a guard rail round the edge with posts every 2.4 m
        for (k, y) in [ym - 14.0, ym + 12.0, ym + 30.0].into_iter().enumerate() {
            // (their skids a little into the roof, clear of the skylights' curbs)
            super::town::put(m, "hvac", Vec3::new(x1 - 8.0 - 6.0 * k as f32, y, z - 0.015), 0.0);
        }
        let (e0, e1) = (Vec3::new(x0 + 0.3, y0 + 0.3, z), Vec3::new(x1 - 0.3, y1 - 0.3, z));
        let corners =
            [Vec3::new(e0.x, e0.y, z), Vec3::new(e1.x, e0.y, z), Vec3::new(e1.x, e1.y, z), Vec3::new(e0.x, e1.y, z)];
        for i in 0..4 {
            let (p, q) = (corners[i], corners[(i + 1) % 4]);
            m.bar(SIGNAL, p + Vec3::Z * 1.1, q + Vec3::Z * 1.1, 0.06);
            m.bar(SIGNAL, p + Vec3::Z * 0.55, q + Vec3::Z * 0.55, 0.04);
            let n = (p.distance(q) / 2.4).ceil() as usize;
            for k in 0..n {
                let c = p + (q - p) * k as f32 / n as f32;
                m.bar(Paint::SteelDark, c + Vec3::Z * 0.06, c + Vec3::Z * 1.1, 0.05);
            }
        }
    } else {
        // low vents along the middle of the walkable roof
        let mut x = x0 + 6.0;
        while x < x1 - 6.0 {
            if !lights.iter().any(|&(a, bb)| x > a - 1.0 && x < bb + 1.0) {
                m.cuboid(Paint::Steel, Vec3::new(x - 0.4, ym - 0.4, z - 0.02), Vec3::new(x + 0.4, ym + 0.4, z + 0.3));
                m.cuboid(
                    Paint::SteelDark,
                    Vec3::new(x - 0.5, ym - 0.5, z + 0.3),
                    Vec3::new(x + 0.5, ym + 0.5, z + 0.38),
                );
            }
            x += 9.0;
        }
    }
    let _ = b;
}

/// Trusses across the short span with purlins, lamps under them; pipe runs and floor lines.
fn inside(m: &mut ArtMesh, h: &Hall, b: &FillBuilding, top: f32) {
    let t = 0.7;
    let (x0, y0, x1, y1) = (b.lo.x + t, b.lo.y + t, b.hi.x - t, b.hi.y - t);
    let (zt, zb) = (top - 0.15, top - 2.2);
    let mut x = x0 + h.truss_every / 2.0;
    while x < x1 - 1.0 {
        m.bar(Paint::SteelDark, Vec3::new(x, y0, zt), Vec3::new(x, y1, zt), 0.22);
        m.bar(Paint::SteelDark, Vec3::new(x, y0 + 1.0, zb), Vec3::new(x, y1 - 1.0, zb), 0.2);
        let n = ((y1 - y0 - 2.0) / 4.0).round().max(1.0) as usize;
        for i in 0..n {
            let ya = y0 + 1.0 + (y1 - y0 - 2.0) * i as f32 / n as f32;
            let yb = y0 + 1.0 + (y1 - y0 - 2.0) * (i + 1) as f32 / n as f32;
            let (za, zc) = if i % 2 == 0 { (zb, zt) } else { (zt, zb) };
            m.bar(Paint::SteelDark, Vec3::new(x, ya, za), Vec3::new(x, yb, zc), 0.1);
            m.bar(Paint::SteelDark, Vec3::new(x, ya, zb), Vec3::new(x, ya, zt), 0.08);
        }
        // lamps under the bottom chord every 12 m
        let mut y = y0 + 6.0;
        while y < y1 - 3.0 {
            m.bar(Paint::SteelDark, Vec3::new(x, y, zb - 0.1), Vec3::new(x, y, zb - 1.2), 0.03);
            m.cuboid(Paint::SteelDark, Vec3::new(x - 0.3, y - 1.0, zb - 1.35), Vec3::new(x + 0.3, y + 1.0, zb - 1.2));
            m.cuboid(Paint::Lamp, Vec3::new(x - 0.22, y - 0.9, zb - 1.4), Vec3::new(x + 0.22, y + 0.9, zb - 1.35));
            y += 12.0;
        }
        x += h.truss_every;
    }
    // purlins on the trusses every 6 m
    let mut y = y0 + 3.0;
    while y < y1 - 1.0 {
        m.bar(Paint::Steel, Vec3::new(x0, y, zt + 0.02), Vec3::new(x1, y, zt + 0.02), 0.12);
        y += 6.0;
    }
    if h.pipes {
        // three teal pipes along each long wall on brackets, clear of the openings
        for side in b.sides.iter().filter(|s| s.f.face.along_x()) {
            let inward = -side.f.normal();
            let wall_in = side.f.out + inward.y * side.t;
            let cuts: Vec<(f32, f32)> =
                side.holes.iter().filter(|o| o.z1 > 4.5 && o.z0 < 6.6).map(|o| (o.s0, o.s1)).collect();
            for (a, bb) in clear(side.s0 + 1.5, side.s1 - 1.5, &cuts, 0.8) {
                for (k, zp) in [4.9f32, 5.5, 6.1].into_iter().enumerate() {
                    let yp = wall_in + inward.y * (0.35 + 0.25 * k as f32);
                    let paint = if k == 1 { SIGNAL } else { Paint::PlantTeal };
                    m.prism(paint, Vec3::new(a, yp, zp), Vec3::new(bb, yp, zp), 0.12, 8);
                }
                let mut s = a + 1.0;
                while s < bb - 0.5 {
                    let (ya, yc) = (wall_in, wall_in + inward.y * 1.05);
                    m.cuboid(
                        Paint::SteelDark,
                        Vec3::new(s - 0.05, ya.min(yc), 4.65),
                        Vec3::new(s + 0.05, ya.max(yc), 4.73),
                    );
                    s += 4.0;
                }
            }
        }
    } else {
        // the hangar floor's walkway lines along its length, a metre in from the galleries' posts
        for y in [y0 + 6.5, y1 - 6.5] {
            m.mark(Paint::LineYellow, x0 + 20.0, y - 0.08, x1 - 4.0, y + 0.08, b.lo.z);
        }
        hangar_floor(m, b, (x0, y0, x1, y1));
    }
}

/// The hangar floor's paint: the slab's joints every 6 m, assembly bays outlined down its middle, and hazard bands
/// across the aprons inside its big doors. All flat: nothing here stands in anyone's way.
fn hangar_floor(m: &mut ArtMesh, b: &FillBuilding, (x0, y0, x1, y1): (f32, f32, f32, f32)) {
    let z = b.lo.z;
    let mut x = x0 + 6.0;
    while x < x1 - 1.0 {
        m.mark(Paint::Joint, x - 0.03, y0, x + 0.03, y1, z);
        x += 6.0;
    }
    let mut y = y0 + 6.0;
    while y < y1 - 1.0 {
        m.mark(Paint::Joint, x0, y - 0.03, x1, y + 0.03, z);
        y += 6.0;
    }
    // the bays: 16 x 12 m outlines along the middle, a bar across each one's door end
    let ym = (y0 + y1) / 2.0;
    let mut bx = x0 + 24.0;
    while bx + 16.0 < x1 - 8.0 {
        let (a, c) = (bx, bx + 16.0);
        let (p, q) = (ym - 6.0, ym + 6.0);
        let w = 0.12;
        m.mark(Paint::LineYellow, a, p, c, p + w, z);
        m.mark(Paint::LineYellow, a, q - w, c, q, z);
        m.mark(Paint::LineYellow, a, p + w, a + w, q - w, z);
        m.mark(Paint::LineYellow, c - w, p + w, c, q - w, z);
        m.mark(Paint::LineYellow, a + 0.6, p + 0.6, a + 1.2, q - 0.6, z);
        bx += 24.0;
    }
    // hazard bands on the aprons inside the big doors: 3 m deep, yellow and black-and-yellow by turns
    for side in &b.sides {
        let f = &side.f;
        let inward = -f.normal();
        for o in side.holes.iter().filter(|o| side.kind(o) == HoleKind::Big) {
            let face_in = f.p(0.0, -side.t, 0.0);
            let n = 5;
            for k in 0..n {
                let (d0, d1) = (0.6 * k as f32, 0.6 * (k + 1) as f32);
                let paint = if k % 2 == 0 { Paint::Hazard } else { Paint::LineYellow };
                let (pa, pb) = if f.face.along_x() {
                    let ya = face_in.y + inward.y * d0;
                    let yb = face_in.y + inward.y * d1;
                    ((o.s0, ya), (o.s1, yb))
                } else {
                    let xa = face_in.x + inward.x * d0;
                    let xb = face_in.x + inward.x * d1;
                    ((xa, o.s0), (xb, o.s1))
                };
                m.mark(paint, pa.0, pa.1, pb.0, pb.1, z);
            }
        }
    }
}
