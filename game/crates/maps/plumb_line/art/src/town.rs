//! SKYFOOT's buildings and streets dressed to Harbour Yard's standard (the coordinator's art pass, 2026-12-08): every
//! man-made face gets its detail in geometry. Spindle's massing blocks get facades by kind ([`Facade`]): punched
//! windows with frames, sills and shutters, balconies, shop fronts with awnings and signs, ribbon windows, roller
//! doors, a plinth, string courses at the floors and a cornice. The fill pass's enterable buildings are read back from
//! their wall pieces ([`fill_buildings`]): each window hole gets a frame and a sill, each door a frame, a canopy and a
//! lamp, the big doors a drum and guide rails; the walls a plinth, string courses, corner pilasters, downpipes and a
//! coping. The streets get pavements with kerbs, centre lines and crossings, street lamps, benches, bins and palms.
//!
//! The dressing stands proud of the faces it sits on (never in their planes), and nothing here is solid: what a player
//! can stand on (balconies, parapets, roof units) is collision in the sim (`layout::spindle_extras`) and drawn by
//! [`super::kit`] in its box. Awnings, canopies and lamps hang overhead; kerbs and street furniture are low or thin.

use super::kit::{LINE_BLUE, SIGNAL};
use crate::harbour::Paint;
use crate::harbour::mesh::{ArtMesh, hash01, to_bevy, to_design};
use bevy::math::{Quat, Vec3};
use std::collections::BTreeMap;
use vetf_map_plumb_line::layout::{Facade, LOWER_Z, SPINDLE_STOREY, spindle_facade};
use vetf_sim::build_mode::blockout::BlockoutPiece;

// ---------------------------------------------------------------------------------------------- a face's frame

/// Which way a building's face looks.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Face {
    S,
    N,
    W,
    E,
}

impl Face {
    pub fn sign(self) -> f32 {
        match self {
            Face::S | Face::W => -1.0,
            Face::N | Face::E => 1.0,
        }
    }

    pub fn along_x(self) -> bool {
        matches!(self, Face::S | Face::N)
    }

    fn of(c: char) -> Option<Face> {
        match c {
            's' => Some(Face::S),
            'n' => Some(Face::N),
            'w' => Some(Face::W),
            'e' => Some(Face::E),
            _ => None,
        }
    }
}

/// A frame on one outside face: `s` along it (design x or y), `d` out from it (0 on the face), `z` up.
#[derive(Debug, Clone, Copy)]
pub struct FaceFrame {
    pub face: Face,
    /// The face's plane (design y for south and north faces, x for west and east).
    pub out: f32,
}

impl FaceFrame {
    pub fn p(&self, s: f32, d: f32, z: f32) -> Vec3 {
        let c = self.out + self.face.sign() * d;
        if self.face.along_x() { Vec3::new(s, c, z) } else { Vec3::new(c, s, z) }
    }

    #[allow(clippy::too_many_arguments)]
    pub fn cuboid(&self, m: &mut ArtMesh, paint: Paint, s0: f32, s1: f32, d0: f32, d1: f32, z0: f32, z1: f32) {
        if s1 - s0 < 1e-3 || d1 - d0 < 1e-3 || z1 - z0 < 1e-3 {
            return;
        }
        // trim that starts on the face stands off it by a few millimetres, a different gap for each paint, so the
        // backs of two trims of different paints never share the face's plane (nor, at a corner, the next face's)
        let d0 = if d0.abs() < 1e-6 { inset(paint) } else { d0 };
        let (a, b) = (self.p(s0, d0, z0), self.p(s1, d1, z1));
        m.cuboid(paint, a.min(b), a.max(b));
    }

    /// A slab whose top runs from `(d0, z0)` at the face down to `(d1, z1)` out from it, `th` thick (an awning).
    #[allow(clippy::too_many_arguments)]
    pub fn slope(&self, m: &mut ArtMesh, paint: Paint, s0: f32, s1: f32, d0: f32, z0: f32, d1: f32, z1: f32, th: f32) {
        let t = [self.p(s0, d0, z0), self.p(s1, d0, z0), self.p(s1, d1, z1), self.p(s0, d1, z1)];
        let b = t.map(|p| p - Vec3::Z * th);
        m.hexa(paint, [b[0], b[1], b[2], b[3], t[0], t[1], t[2], t[3]]);
    }

    pub fn normal(&self) -> Vec3 {
        if self.face.along_x() { Vec3::Y * self.face.sign() } else { Vec3::X * self.face.sign() }
    }
}

/// How far a paint's trim stands off the face it is on (2 to 14 mm in 2 mm steps, by the paint).
fn inset(paint: Paint) -> f32 {
    let [r, g, b] = paint.srgb();
    0.002 * (1 + (r as u32 + 3 * g as u32 + 7 * b as u32) % 7) as f32
}

// ---------------------------------------------------------------------------------------------- windows, doors, signs

/// A window's frame (jambs, head) and its sill, round the hole `s0..s1` x `z0..z1` in a face; with `glass`, a pane in
/// it (a massing block's windows: nothing behind them).
#[allow(clippy::too_many_arguments)]
pub fn window(
    m: &mut ArtMesh,
    f: &FaceFrame,
    s0: f32,
    s1: f32,
    z0: f32,
    z1: f32,
    frame: Paint,
    sill: Paint,
    glass: bool,
) {
    let w = 0.09;
    f.cuboid(m, frame, s0 - w, s0 + 0.02, 0.0, 0.06, z0 - 0.02, z1 + w);
    f.cuboid(m, frame, s1 - 0.02, s1 + w, 0.0, 0.06, z0 - 0.02, z1 + w);
    f.cuboid(m, frame, s0 + 0.02, s1 - 0.02, 0.0, 0.06, z1 - 0.02, z1 + w);
    f.cuboid(m, sill, s0 - w - 0.06, s1 + w + 0.06, 0.0, 0.16, z0 - 0.1, z0 - 0.02);
    if glass {
        f.cuboid(m, Paint::Glass, s0 + 0.02, s1 - 0.02, 0.0, 0.03, z0 - 0.02, z1 - 0.02);
        // a transom and a mullion: four lights
        let sm = (s0 + s1) / 2.0;
        f.cuboid(m, frame, sm - 0.03, sm + 0.03, 0.03, 0.05, z0 - 0.02, z1 - 0.02);
        let zt = z0 + (z1 - z0) * 0.62;
        f.cuboid(m, frame, s0 + 0.02, sm - 0.03, 0.03, 0.05, zt - 0.03, zt + 0.03);
        f.cuboid(m, frame, sm + 0.03, s1 - 0.02, 0.03, 0.05, zt - 0.03, zt + 0.03);
    }
}

/// Shutters either side of a window (folded back against the face).
fn shutters(m: &mut ArtMesh, f: &FaceFrame, s0: f32, s1: f32, z0: f32, z1: f32, paint: Paint) {
    let w = (s1 - s0) * 0.5;
    for (a, b) in [(s0 - 0.12 - w, s0 - 0.12), (s1 + 0.12, s1 + 0.12 + w)] {
        f.cuboid(m, paint, a, b, 0.0, 0.04, z0, z1);
        // two louvred panels: a darker rail across the middle
        f.cuboid(m, Paint::WoodDark, a + 0.05, b - 0.05, 0.04, 0.055, (z0 + z1) / 2.0 - 0.04, (z0 + z1) / 2.0 + 0.04);
    }
}

/// A window box under a sill, with its plants.
fn window_box(m: &mut ArtMesh, f: &FaceFrame, s0: f32, s1: f32, z0: f32, salt: f32) {
    f.cuboid(m, Paint::WoodDark, s0 + 0.05, s1 - 0.05, 0.16, 0.4, z0 - 0.5, z0 - 0.12);
    let n = ((s1 - s0) / 0.4).floor().max(1.0) as usize;
    for i in 0..n {
        let a = s0 + 0.1 + (s1 - s0 - 0.2) * i as f32 / n as f32;
        let b = a + (s1 - s0 - 0.2) / n as f32 - 0.04;
        let h = 0.12 + 0.14 * hash01(a + salt, z0, 7);
        let paint = if hash01(a, z0 + salt, 11) < 0.3 { Paint::Blossom } else { Paint::LeafDark };
        f.cuboid(m, paint, a, b, 0.2, 0.36, z0 - 0.12, z0 - 0.12 + h);
    }
}

/// A door's frame, the canopy over it and the lamp beside it.
fn door(m: &mut ArtMesh, f: &FaceFrame, s0: f32, s1: f32, z0: f32, z1: f32, canopy: Option<Paint>) {
    let w = 0.1;
    f.cuboid(m, Paint::WindowFrame, s0 - w, s0 + 0.02, 0.0, 0.07, z0, z1 + w);
    f.cuboid(m, Paint::WindowFrame, s1 - 0.02, s1 + w, 0.0, 0.07, z0, z1 + w);
    f.cuboid(m, Paint::WindowFrame, s0 + 0.02, s1 - 0.02, 0.0, 0.07, z1 - 0.02, z1 + w);
    if let Some(c) = canopy {
        f.cuboid(m, c, s0 - 0.45, s1 + 0.45, 0.0, 0.9, z1 + 0.3, z1 + 0.4);
        f.cuboid(m, Paint::Trim, s0 - 0.45, s1 + 0.45, 0.9, 0.96, z1 + 0.24, z1 + 0.44);
        // its two hangers back to the face
        for s in [s0 - 0.3, s1 + 0.3] {
            m.bar(Paint::SteelDark, f.p(s, 0.02, z1 + 1.05), f.p(s, 0.85, z1 + 0.42), 0.04);
        }
    }
    f.cuboid(m, Paint::SteelDark, s1 + 0.24, s1 + 0.46, 0.0, 0.08, z1 - 0.35, z1 + 0.05);
    f.cuboid(m, Paint::Lamp, s1 + 0.27, s1 + 0.43, 0.08, 0.16, z1 - 0.3, z1);
}

/// A sign board on a face with a pictogram (no text): `kind` picks the picture.
fn sign(m: &mut ArtMesh, f: &FaceFrame, s0: f32, s1: f32, z0: f32, z1: f32, board: Paint, kind: u32) {
    f.cuboid(m, board, s0, s1, 0.0, 0.08, z0, z1);
    f.cuboid(m, Paint::Trim, s0 - 0.04, s1 + 0.04, 0.0, 0.1, z0 - 0.04, z0);
    let (sc, zc, r) = ((s0 + s1) / 2.0, (z0 + z1) / 2.0, (z1 - z0) * 0.32);
    let disc = |m: &mut ArtMesh, paint: Paint, s: f32, z: f32, r: f32, d: f32| {
        m.prism(paint, f.p(s, 0.08, z), f.p(s, 0.08 + d, z), r, 12);
    };
    match kind % 4 {
        // a loaf (the bakery, the canteens): a disc and two bars either side
        0 => {
            disc(m, Paint::Trim, sc, zc, r, 0.03);
            f.cuboid(m, Paint::Trim, sc - r * 3.2, sc - r * 1.6, 0.08, 0.11, zc - 0.05, zc + 0.05);
            f.cuboid(m, Paint::Trim, sc + r * 1.6, sc + r * 3.2, 0.08, 0.11, zc - 0.05, zc + 0.05);
        }
        // a cross (the clinic)
        1 => {
            f.cuboid(m, Paint::HullRed, sc - r, sc + r, 0.08, 0.11, zc - r * 0.32, zc + r * 0.32);
            f.cuboid(m, Paint::HullRed, sc - r * 0.32, sc + r * 0.32, 0.08, 0.11, zc - r, zc - r * 0.32);
            f.cuboid(m, Paint::HullRed, sc - r * 0.32, sc + r * 0.32, 0.08, 0.11, zc + r * 0.32, zc + r);
        }
        // a bag (the shops): a box and its handle
        2 => {
            f.cuboid(m, Paint::Trim, sc - r * 0.8, sc + r * 0.8, 0.08, 0.11, zc - r, zc + r * 0.4);
            f.cuboid(m, Paint::Trim, sc - r * 0.5, sc - r * 0.3, 0.08, 0.11, zc + r * 0.4, zc + r);
            f.cuboid(m, Paint::Trim, sc + r * 0.3, sc + r * 0.5, 0.08, 0.11, zc + r * 0.4, zc + r);
            f.cuboid(m, Paint::Trim, sc - r * 0.3, sc + r * 0.3, 0.08, 0.11, zc + r * 0.8, zc + r);
        }
        // rings (the laundry): two discs
        _ => {
            disc(m, Paint::Trim, sc - r * 0.9, zc, r * 0.8, 0.03);
            disc(m, Paint::Trim, sc + r * 0.9, zc, r * 0.8, 0.03);
        }
    }
}

/// A striped awning over `s0..s1` on a face, its top against the face at `zt`, 1 m deep, with a valance and two arms.
fn awning(m: &mut ArtMesh, f: &FaceFrame, s0: f32, s1: f32, zt: f32, a: Paint, b: Paint) {
    let (depth, drop) = (0.95, 0.42);
    let n = ((s1 - s0) / 0.45).round().max(1.0) as usize;
    for i in 0..n {
        let (p, q) = (s0 + (s1 - s0) * i as f32 / n as f32, s0 + (s1 - s0) * (i + 1) as f32 / n as f32);
        let paint = if i % 2 == 0 { a } else { b };
        f.slope(m, paint, p, q, 0.0, zt, depth, zt - drop, 0.05);
        f.cuboid(m, paint, p, q, depth - 0.05, depth, zt - drop - 0.28, zt - drop - 0.05);
    }
    for s in [s0 + 0.1, s1 - 0.1] {
        m.bar(Paint::SteelDark, f.p(s, 0.02, zt - 0.9), f.p(s, depth - 0.08, zt - drop - 0.07), 0.035);
    }
}

/// A roller door's drum box over a big opening and its guide rails, hazard-striped at their feet.
fn roller(m: &mut ArtMesh, f: &FaceFrame, s0: f32, s1: f32, z0: f32, z1: f32, shut: bool) {
    f.cuboid(m, Paint::RollerDoor, s0 - 0.2, s1 + 0.2, 0.0, 0.55, z1, z1 + 0.6);
    f.cuboid(m, Paint::SteelDark, s0 - 0.22, s1 + 0.22, 0.0, 0.57, z1 + 0.6, z1 + 0.66);
    if shut {
        // a door rolled down (a massing block's): its slats
        // it hangs in front of the block's plinth
        f.cuboid(m, Paint::RollerDoor, s0, s1, 0.045, 0.065, z0, z1);
        let mut z = z0 + 0.3;
        while z < z1 - 0.1 {
            f.cuboid(m, Paint::Steel, s0 + 0.02, s1 - 0.02, 0.065, 0.085, z, z + 0.05);
            z += 0.32;
        }
    }
    for (a, b) in [(s0 - 0.16, s0), (s1, s1 + 0.16)] {
        // (up into the head box: their tops clear the string course level with the door's head)
        f.cuboid(m, Paint::SteelDark, a, b, 0.0, 0.12, z0 + 1.19, z1 + 0.012);
        for k in 0..4 {
            let z = z0 + k as f32 * 0.3;
            let paint = if k % 2 == 0 { Paint::LineYellow } else { Paint::Hazard };
            f.cuboid(m, paint, a, b, 0.0, 0.12, z, z + 0.3);
        }
    }
}

/// The spans of `a0..a1` left after cutting out `cuts` (each widened by `pad`).
fn spans(a0: f32, a1: f32, cuts: &[(f32, f32)], pad: f32) -> Vec<(f32, f32)> {
    let mut cs: Vec<(f32, f32)> = cuts.iter().map(|&(p, q)| (p - pad, q + pad)).collect();
    cs.sort_by(|p, q| p.0.total_cmp(&q.0));
    let mut out = Vec::new();
    let mut s = a0;
    for (p, q) in cs {
        if p > s + 1e-3 {
            out.push((s, p.min(a1)));
        }
        s = s.max(q);
        if s >= a1 {
            break;
        }
    }
    if a1 > s + 1e-3 {
        out.push((s, a1));
    }
    out.into_iter().filter(|(p, q)| q - p > 0.05).collect()
}

// ---------------------------------------------------------------------------------------------- the massing blocks

/// Spindle's colours, soft (MAP.md 14).
pub const SPINDLE: [Paint; 4] = [Paint::SpindleCoral, Paint::SpindleMint, Paint::SpindleButter, Paint::SpindleSky];

/// Accents that read against each wall colour: shutters, awnings and signs.
fn accent(colour: u8, k: u32) -> Paint {
    let sets: [[Paint; 3]; 4] = [
        [Paint::SignTeal, LINE_BLUE, Paint::Trim],
        [Paint::SignCoral, LINE_BLUE, SIGNAL],
        [LINE_BLUE, Paint::SignTeal, Paint::SignCoral],
        [SIGNAL, Paint::SignCoral, Paint::SignTeal],
    ];
    sets[colour as usize % 4][k as usize % 3]
}

/// A massing Spindle block's facade on its four faces (the block's box `a..b`, design frame); its roof cap, parapet,
/// roof units and balconies are pieces of their own.
pub fn massing_block(m: &mut ArtMesh, a: Vec3, b: Vec3, colour: u8) {
    let h = b.z - a.z;
    let facade = spindle_facade(a.x, a.y, h);
    let storeys = (h / SPINDLE_STOREY).floor().max(1.0) as usize;
    let salt = a.x * 0.13 + a.y * 0.71;
    let acc = |k: u32| accent(colour, k + (hash01(a.x, a.y, 3) * 3.0) as u32);
    for face in [Face::S, Face::N, Face::W, Face::E] {
        let f = FaceFrame {
            face,
            out: match face {
                Face::S => a.y,
                Face::N => b.y,
                Face::W => a.x,
                Face::E => b.x,
            },
        };
        let (s0, s1) = if face.along_x() { (a.x, b.x) } else { (a.y, b.y) };
        let long = face.along_x();
        let len = s1 - s0;
        // the plinth, the cornice under the parapet, corner pilasters
        // sunk a little below grade so its underside clears the rails and shoes standing on the same ground
        f.cuboid(m, Paint::Plinth, s0, s1, 0.0, 0.04, a.z - 0.013, a.z + 0.5);
        f.cuboid(m, Paint::Trim, s0 - 0.08, s1 + 0.08, 0.0, 0.14, b.z - 0.32, b.z - 0.04);
        f.cuboid(m, Paint::Trim, s0 - 0.08, s1 + 0.08, 0.0, 0.08, b.z - 0.5, b.z - 0.32);
        for (p, q) in [(s0, s0 + 0.35), (s1 - 0.35, s1)] {
            f.cuboid(m, Paint::Trim, p, q, 0.0, 0.07, a.z + 0.5, b.z - 0.5);
        }
        // string courses at the floors above the ground (a shop front's sign board takes the first)
        for k in 1..storeys {
            let z = a.z + SPINDLE_STOREY * k as f32;
            if z > b.z - 1.0 {
                break;
            }
            f.cuboid(m, Paint::Trim, s0 + 0.35, s1 - 0.35, 0.0, 0.05, z - 0.08, z + 0.1);
        }
        // the ground floor
        let shop_front = facade == Facade::Shops && long;
        let depot = facade == Facade::Depot && long;
        if shop_front {
            shop(m, &f, s0 + 1.0, s1 - 1.0, a.z, acc(0), acc(1), hash01(a.x, a.y, 5));
        } else if depot {
            // two roller doors and a side door (one roller on a terrace's short join)
            let w = 3.6;
            let rollers: &[f32] = if len < 14.0 { &[0.4] } else { &[0.3, 0.7] };
            for &k in rollers {
                let c = s0 + len * k;
                roller(m, &f, c - w / 2.0, c + w / 2.0, a.z, a.z + 3.6, true);
            }
            let ds = s1 - 1.6;
            f.cuboid(m, Paint::Door, ds - 0.48, ds + 0.48, 0.0, 0.05, a.z, a.z + 2.2);
            door(m, &f, ds - 0.5, ds + 0.5, a.z, a.z + 2.2, None);
        } else {
            // punched windows on the ground floor, a door in the middle of the long faces
            let door_at =
                if long { Some(s0 + len * (0.35 + 0.3 * hash01(a.x, a.y + face as u8 as f32, 9))) } else { None };
            if let Some(ds) = door_at {
                f.cuboid(m, acc(1), ds - 0.53, ds + 0.53, 0.0, 0.05, a.z, a.z + 2.28);
                f.cuboid(m, Paint::Glass, ds - 0.35, ds + 0.35, 0.05, 0.06, a.z + 1.3, a.z + 2.0);
                door(m, &f, ds - 0.55, ds + 0.55, a.z, a.z + 2.3, Some(Paint::SteelDark));
            }
            punched(m, &f, s0, s1, a.z, door_at, facade, acc(0), salt);
        }
        // the floors above
        for k in 1..storeys {
            let z = a.z + SPINDLE_STOREY * k as f32;
            if z + 2.4 > b.z - 0.5 {
                break;
            }
            match facade {
                Facade::Offices => ribbon(m, &f, s0 + 0.8, s1 - 0.8, z + 0.9, z + 2.5),
                Facade::Depot => ribbon(m, &f, s0 + 1.2, s1 - 1.2, z + 1.6, z + 2.4),
                _ => punched(m, &f, s0, s1, z, None, facade, acc(0), salt + k as f32),
            }
        }
        if facade == Facade::Depot && storeys == 1 {
            // a strip of high windows under the cornice
            ribbon(m, &f, s0 + 1.2, s1 - 1.2, b.z - 1.6, b.z - 0.8);
        }
        // a downpipe from the cornice at one end of the long faces
        if long {
            let s = s0 + 0.62;
            m.bar(Paint::Steel, f.p(s, 0.083, a.z + 0.1), f.p(s, 0.083, b.z - 0.5), 0.1);
            f.cuboid(m, Paint::Steel, s - 0.12, s + 0.12, 0.0, 0.22, a.z - 0.021, a.z + 0.15);
        }
    }
}

/// A storey of punched windows (1.4 wide, sill 1.0 up) along `s0..s1`, clear of a door at `door`.
#[allow(clippy::too_many_arguments)]
fn punched(
    m: &mut ArtMesh,
    f: &FaceFrame,
    s0: f32,
    s1: f32,
    z: f32,
    door: Option<f32>,
    facade: Facade,
    accent: Paint,
    salt: f32,
) {
    let len = s1 - s0;
    let n = ((len - 2.0) / 3.2).floor().max(1.0) as usize;
    let pitch = (len - 2.0) / n as f32;
    for i in 0..n {
        let c = s0 + 1.0 + pitch * (i as f32 + 0.5);
        if door.is_some_and(|d| (c - d).abs() < 1.6) {
            continue;
        }
        let (w0, w1) = (c - 0.7, c + 0.7);
        let (z0, z1) = (z + 1.0, z + 2.3);
        window(m, f, w0, w1, z0, z1, Paint::WindowFrame, Paint::Trim, true);
        if facade == Facade::Flats && pitch > 2.9 {
            shutters(m, f, w0, w1, z0, z1, accent);
        }
        if z > LOWER_Z + 1.0 && hash01(c + salt, z, 13) < 0.3 {
            window_box(m, f, w0, w1, z0, salt);
        }
    }
}

/// A band of glass with mullions every 1.5 m between `z0` and `z1`.
fn ribbon(m: &mut ArtMesh, f: &FaceFrame, s0: f32, s1: f32, z0: f32, z1: f32) {
    if s1 - s0 < 1.0 {
        return;
    }
    f.cuboid(m, Paint::Glass, s0, s1, 0.0, 0.03, z0, z1);
    f.cuboid(m, Paint::WindowFrame, s0 - 0.08, s1 + 0.08, 0.0, 0.06, z1, z1 + 0.08);
    f.cuboid(m, Paint::Trim, s0 - 0.12, s1 + 0.12, 0.0, 0.14, z0 - 0.1, z0);
    let n = ((s1 - s0) / 1.5).round().max(1.0) as usize;
    for i in 0..=n {
        let s = s0 + (s1 - s0) * i as f32 / n as f32;
        f.cuboid(m, Paint::WindowFrame, s - 0.04, s + 0.04, 0.03, 0.06, z0, z1);
    }
}

/// A shop front on the ground floor of `s0..s1`: a glazed front with a door, a sign board and an awning.
#[allow(clippy::too_many_arguments)]
fn shop(m: &mut ArtMesh, f: &FaceFrame, s0: f32, s1: f32, z: f32, board: Paint, stripe: Paint, k: f32) {
    let (g0, g1) = (z + 0.45, z + 2.55);
    let ds = s0 + (s1 - s0) * (0.3 + 0.4 * k);
    f.cuboid(m, Paint::Glass, s0, s1, 0.0, 0.03, g0, g1);
    // the stall riser under the glass, cut for the door
    for (p, q) in spans(s0 - 0.15, s1 + 0.15, &[(ds - 0.55, ds + 0.55)], 0.0) {
        f.cuboid(m, Paint::Trim, p, q, 0.0, 0.12, z, g0);
    }
    f.cuboid(m, Paint::WindowFrame, s0 - 0.1, s1 + 0.1, 0.0, 0.07, g1, g1 + 0.1);
    f.cuboid(m, Paint::Door, ds - 0.55, ds + 0.55, 0.03, 0.07, z + 0.02, z + 2.3);
    f.cuboid(m, Paint::Glass, ds - 0.35, ds + 0.35, 0.07, 0.08, z + 0.9, z + 2.0);
    let mut s = s0;
    while s <= s1 + 1e-3 {
        if (s - ds).abs() > 0.7 {
            f.cuboid(m, Paint::WindowFrame, s - 0.05, s + 0.05, 0.03, 0.07, g0, g1);
        }
        s += (s1 - s0) / ((s1 - s0) / 1.6).round().max(1.0);
    }
    // goods on show behind the glass: shelves' edges, a few boxes
    sign(m, f, s0 + 0.4, s1 - 0.4, z + 3.05, z + 3.4 + 0.15, board, (k * 7.0) as u32);
    awning(m, f, s0 + 0.2, s1 - 0.2, z + 2.95, stripe, Paint::Trim);
}

// ---------------------------------------------------------------------------------------------- the fill's buildings

/// A hole in a fill building's wall: along the face, and up.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Hole {
    pub s0: f32,
    pub s1: f32,
    pub z0: f32,
    pub z1: f32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HoleKind {
    Window,
    Door,
    /// A big opening from the floor (a hangar's doors).
    Big,
    /// Open to the wall's top (a parapet's gap at a stair's head).
    Notch,
}

/// One outside face of a fill building: its frame, the wall's thickness, extent and holes.
#[derive(Debug, Clone)]
pub struct Side {
    pub f: FaceFrame,
    pub t: f32,
    pub s0: f32,
    pub s1: f32,
    pub z0: f32,
    pub z1: f32,
    pub holes: Vec<Hole>,
}

impl Side {
    pub fn kind(&self, h: &Hole) -> HoleKind {
        if h.z1 >= self.z1 - 0.01 {
            HoleKind::Notch
        } else if h.z0 <= self.z0 + 0.01 {
            if h.s1 - h.s0 > 2.6 { HoleKind::Big } else { HoleKind::Door }
        } else {
            HoleKind::Window
        }
    }
}

/// A fill building read back from its wall pieces (`pl_<id>_wall_<side><n>`) and its roof (`pl_<id>_roof_<n>`).
#[derive(Debug, Clone)]
pub struct FillBuilding {
    pub id: String,
    pub lo: Vec3,
    pub hi: Vec3,
    pub sides: Vec<Side>,
    /// The roof pieces' boxes (design frame).
    pub roof: Vec<(Vec3, Vec3)>,
}

/// A fill piece's design box, if it is upright and square to the axes.
pub fn piece_box(p: &BlockoutPiece) -> Option<(Vec3, Vec3)> {
    if p.yaw_deg.rem_euclid(90.0).abs() > 1e-6 || p.tilt_deg.is_some_and(|t| t != [0.0, 0.0]) {
        return None;
    }
    let [x, y, z] = p.position.map(|v| v as f32);
    let [mut dx, mut dy, dz] = p.dimensions_m.map(|v| v as f32);
    if (p.yaw_deg.rem_euclid(180.0) - 90.0).abs() < 1e-6 {
        std::mem::swap(&mut dx, &mut dy);
    }
    Some((Vec3::new(x - dx / 2.0, y - dy / 2.0, z), Vec3::new(x + dx / 2.0, y + dy / 2.0, z + dz)))
}

pub fn fill_buildings(fill: &[BlockoutPiece]) -> Vec<FillBuilding> {
    let mut walls: BTreeMap<String, Vec<(Face, Vec3, Vec3)>> = BTreeMap::new();
    let mut roofs: BTreeMap<String, Vec<(Vec3, Vec3)>> = BTreeMap::new();
    for p in fill {
        let Some(rest) = p.id.strip_prefix("pl_") else { continue };
        let Some(bx) = piece_box(p) else { continue };
        if let Some((id, tail)) = rest.split_once("_wall_") {
            if let Some(face) = tail.chars().next().and_then(Face::of) {
                walls.entry(id.to_string()).or_default().push((face, bx.0, bx.1));
            }
        } else if let Some((id, tail)) = rest.rsplit_once("_roof_")
            && tail.chars().all(|c| c.is_ascii_digit())
        {
            roofs.entry(id.to_string()).or_default().push(bx);
        }
    }
    let mut out = Vec::new();
    for (id, pieces) in walls {
        let lo = pieces.iter().fold(Vec3::splat(f32::MAX), |a, p| a.min(p.1));
        let hi = pieces.iter().fold(Vec3::splat(f32::MIN), |a, p| a.max(p.2));
        let mut sides = Vec::new();
        for face in [Face::S, Face::N, Face::W, Face::E] {
            let ps: Vec<&(Face, Vec3, Vec3)> = pieces.iter().filter(|p| p.0 == face).collect();
            if ps.is_empty() {
                continue;
            }
            let along = |v: Vec3| if face.along_x() { v.x } else { v.y };
            let across = |v: Vec3| if face.along_x() { v.y } else { v.x };
            let out_at = match face {
                Face::S | Face::W => ps.iter().map(|p| across(p.1)).fold(f32::MAX, f32::min),
                Face::N | Face::E => ps.iter().map(|p| across(p.2)).fold(f32::MIN, f32::max),
            };
            let t = ps.iter().map(|p| across(p.2) - across(p.1)).fold(0.0, f32::max);
            let s0 = ps.iter().map(|p| along(p.1)).fold(f32::MAX, f32::min);
            let s1 = ps.iter().map(|p| along(p.2)).fold(f32::MIN, f32::max);
            let z0 = ps.iter().map(|p| p.1.z).fold(f32::MAX, f32::min);
            let z1 = ps.iter().map(|p| p.2.z).fold(f32::MIN, f32::max);
            // the holes: split along the face at every piece's ends; in each slice, the gaps between the solid spans
            let mut cuts: Vec<f32> = ps.iter().flat_map(|p| [along(p.1), along(p.2)]).collect();
            cuts.sort_by(f32::total_cmp);
            cuts.dedup_by(|x, y| (*x - *y).abs() < 1e-3);
            let mut holes: Vec<Hole> = Vec::new();
            let mut open: Vec<Hole> = Vec::new();
            for w in cuts.windows(2) {
                let (a, b) = (w[0], w[1]);
                let mid = (a + b) / 2.0;
                let mut solid: Vec<(f32, f32)> =
                    ps.iter().filter(|p| along(p.1) < mid && along(p.2) > mid).map(|p| (p.1.z, p.2.z)).collect();
                solid.sort_by(|p, q| p.0.total_cmp(&q.0));
                let mut gaps = Vec::new();
                let mut z = z0;
                for (p, q) in solid {
                    if p > z + 0.05 {
                        gaps.push((z, p));
                    }
                    z = z.max(q);
                }
                if z1 > z + 0.05 {
                    gaps.push((z, z1));
                }
                // carry on the holes the slice before had at the same heights
                let mut next = Vec::new();
                for (g0, g1) in gaps {
                    if let Some(i) = open
                        .iter()
                        .position(|h| (h.z0 - g0).abs() < 1e-3 && (h.z1 - g1).abs() < 1e-3 && (h.s1 - a).abs() < 1e-3)
                    {
                        let mut h = open.remove(i);
                        h.s1 = b;
                        next.push(h);
                    } else {
                        next.push(Hole { s0: a, s1: b, z0: g0, z1: g1 });
                    }
                }
                holes.append(&mut open);
                open = next;
            }
            holes.append(&mut open);
            holes.retain(|h| h.s1 - h.s0 > 0.3);
            sides.push(Side { f: FaceFrame { face, out: out_at }, t, s0, s1, z0, z1, holes });
        }
        let roof = roofs.remove(&id).unwrap_or_default();
        out.push(FillBuilding { id, lo, hi, sides, roof });
    }
    out
}

/// How a fill building is dressed (by its id).
#[derive(Debug, Clone, Copy)]
struct Dress {
    plinth: Option<Paint>,
    pilasters: bool,
    string: bool,
    shutters: Option<Paint>,
    boxes: bool,
    canopy: Option<Paint>,
    /// A shop's awnings over its ground floor (stripe, ground) and its sign.
    shop: Option<(Paint, Paint, u32)>,
    downpipes: bool,
    roof_kit: bool,
}

fn dress_of(id: &str) -> Option<Dress> {
    let plain = Dress {
        plinth: Some(Paint::Plinth),
        pilasters: true,
        string: true,
        shutters: None,
        boxes: false,
        canopy: Some(Paint::SteelDark),
        shop: None,
        downpipes: true,
        roof_kit: false,
    };
    let k = (hash01(id.len() as f32, id.as_bytes()[id.len() / 2] as f32, 21) * 3.0) as u32;
    Some(match id {
        "sp_hostel" | "sp_flats_ne" | "sp_flats_nw" | "sp_rim_flats" | "sp_depot_house" => Dress {
            shutters: Some([LINE_BLUE, Paint::SignTeal, Paint::Wood][k as usize % 3]),
            boxes: true,
            roof_kit: true,
            ..plain
        },
        "sp_shop_w" | "sp_shop_e" | "sp_bakery" | "sp_laundry" | "sp_canteen_s" => {
            let pic = match id {
                "sp_bakery" | "sp_canteen_s" => 0,
                "sp_laundry" => 3,
                _ => 2,
            };
            let stripe = [Paint::SignCoral, Paint::SignTeal, LINE_BLUE, SIGNAL][(k as usize + id.len()) % 4];
            Dress { canopy: None, shop: Some((stripe, Paint::Trim, pic)), roof_kit: true, ..plain }
        }
        "sp_school" => Dress { roof_kit: true, ..plain },
        "sp_clinic" => Dress { shop: Some((Paint::SignTeal, Paint::Trim, 1)), canopy: Some(Paint::Trim), ..plain },
        "camp_canteen" | "camp_dorm_e" | "camp_dorm_w" | "camp_wash_e" | "camp_wash_w" => {
            Dress { plinth: None, pilasters: false, string: false, ..plain }
        }
        "ws_station" | "pw_office" | "yd_shed" => plain,
        _ => return None,
    })
}

/// A fill building's outside dressing.
pub fn dress_building(m: &mut ArtMesh, b: &FillBuilding) {
    let Some(d) = dress_of(&b.id) else { return };
    let salt = b.lo.x * 0.3 + b.lo.y * 0.7;
    for side in &b.sides {
        let f = &side.f;
        let windows: Vec<&Hole> = side.holes.iter().filter(|h| side.kind(h) == HoleKind::Window).collect();
        let doors: Vec<&Hole> = side.holes.iter().filter(|h| side.kind(h) == HoleKind::Door).collect();
        let bigs: Vec<&Hole> = side.holes.iter().filter(|h| side.kind(h) == HoleKind::Big).collect();
        let notches: Vec<(f32, f32)> =
            side.holes.iter().filter(|h| side.kind(h) == HoleKind::Notch).map(|h| (h.s0, h.s1)).collect();
        let floor_cuts: Vec<(f32, f32)> = doors.iter().chain(&bigs).map(|h| (h.s0, h.s1)).collect();
        // the face's whole run: the west and east faces' corners belong to the south and north walls
        let (r0, r1) = if f.face.along_x() { (side.s0, side.s1) } else { (side.s0 - side.t, side.s1 + side.t) };
        if let Some(p) = d.plinth {
            for (a, bb) in spans(r0, r1, &floor_cuts, 0.12) {
                f.cuboid(m, p, a, bb, 0.0, 0.04, side.z0 - 0.013, side.z0 + 0.45);
            }
        }
        // the coping on the wall's top (both faces and over it), where no gap is cut
        for (a, bb) in spans(side.s0, side.s1, &notches, 0.0) {
            f.cuboid(m, Paint::Trim, a, bb, -side.t - 0.03, 0.06, side.z1, side.z1 + 0.08);
        }
        if d.pilasters {
            for (a, bb) in [(r0 - 0.07, r0 + 0.35), (r1 - 0.35, r1 + 0.07)] {
                f.cuboid(m, Paint::Trim, a, bb, 0.0, 0.07, side.z0 + 0.45, side.z1);
            }
        }
        // string courses at the floors above the ground (a floor is 1 m under its windows' sills)
        if d.string {
            let mut floors: Vec<f32> =
                windows.iter().map(|h| h.z0 - 1.0).filter(|z| *z > side.z0 + 1.0 && *z < side.z1 - 1.0).collect();
            floors.sort_by(f32::total_cmp);
            floors.dedup_by(|x, y| (*x - *y).abs() < 0.05);
            for z in floors {
                let cuts: Vec<(f32, f32)> =
                    side.holes.iter().filter(|h| h.z0 < z + 0.12 && h.z1 > z - 0.1).map(|h| (h.s0, h.s1)).collect();
                for (a, bb) in spans(r0 + 0.35, r1 - 0.35, &cuts, 0.12) {
                    f.cuboid(m, Paint::Trim, a, bb, 0.0, 0.05, z - 0.08, z + 0.1);
                }
            }
        }
        for h in &windows {
            window(m, f, h.s0, h.s1, h.z0, h.z1, Paint::WindowFrame, Paint::Trim, false);
            // shutters want 0.9 m clear either side
            let room = side
                .holes
                .iter()
                .all(|o| o == *h || o.z1 < h.z0 || o.z0 > h.z1 || o.s1 < h.s0 - 0.95 || o.s0 > h.s1 + 0.95);
            if let Some(p) = d.shutters
                && room
                && h.s0 - 0.9 > r0 + 0.35
                && h.s1 + 0.9 < r1 - 0.35
            {
                shutters(m, f, h.s0, h.s1, h.z0, h.z1, p);
            }
            if d.boxes && h.z0 > side.z0 + 2.0 && hash01(h.s0 + salt, h.z0, 17) < 0.45 {
                window_box(m, f, h.s0, h.s1, h.z0, salt);
            }
        }
        for h in &doors {
            door(m, f, h.s0, h.s1, h.z0, h.z1, d.canopy);
        }
        for h in &bigs {
            roller(m, f, h.s0, h.s1, h.z0, h.z1, false);
        }
        // a shop: awnings over its ground floor's doors and windows, the sign over its door
        if let Some((stripe, under, pic)) = d.shop {
            let ground: Vec<&Hole> =
                side.holes.iter().filter(|h| h.z0 < side.z0 + 1.5 && side.kind(h) != HoleKind::Notch).collect();
            for h in &ground {
                awning(m, f, h.s0 - 0.3, h.s1 + 0.3, side.z0 + 2.95, stripe, under);
            }
            for h in &doors {
                let w = (h.s1 - h.s0).max(1.2);
                let c = (h.s0 + h.s1) / 2.0;
                sign(m, f, c - w * 1.1, c + w * 1.1, side.z0 + 3.0, side.z0 + 3.4, stripe, pic);
            }
        }
        // downpipes beside the pilasters of the long faces
        if d.downpipes && f.face.along_x() {
            for s in [r0 + 0.62, r1 - 0.62] {
                if side.holes.iter().any(|h| s > h.s0 - 0.4 && s < h.s1 + 0.4) {
                    continue;
                }
                m.bar(Paint::Steel, f.p(s, 0.083, side.z0 + 0.1), f.p(s, 0.083, side.z1 - 0.05), 0.1);
                f.cuboid(m, Paint::Steel, s - 0.12, s + 0.12, 0.0, 0.22, side.z0 - 0.021, side.z0 + 0.15);
            }
        }
    }
    if d.roof_kit {
        roof_kit(m, b);
    }
}

/// Low kit on a walkable roof (nothing a player would stand on or behind): a hatch, vent caps, a dish on the parapet.
fn roof_kit(m: &mut ArtMesh, b: &FillBuilding) {
    // the biggest roof piece
    let Some(&(lo, hi)) = b.roof.iter().max_by(|p, q| {
        let a = |r: &(Vec3, Vec3)| (r.1.x - r.0.x) * (r.1.y - r.0.y);
        a(p).total_cmp(&a(q))
    }) else {
        return;
    };
    if hi.x - lo.x < 5.0 || hi.y - lo.y < 4.0 {
        return;
    }
    let z = hi.z + 0.01;
    // the hatch
    let (hx, hy) = (hi.x - 2.4, hi.y - 2.2);
    m.cuboid(Paint::Steel, Vec3::new(hx, hy, z), Vec3::new(hx + 1.0, hy + 1.0, z + 0.22));
    m.cuboid(Paint::SteelDark, Vec3::new(hx + 0.1, hy + 0.1, z + 0.22), Vec3::new(hx + 0.9, hy + 0.9, z + 0.26));
    // vent caps: thin pipes with hoods
    for (k, (x, y)) in [(lo.x + 2.0, lo.y + 1.6), (lo.x + 4.5, hi.y - 1.8)].into_iter().enumerate() {
        m.prism(Paint::Steel, Vec3::new(x, y, z), Vec3::new(x, y, z + 0.55 + 0.1 * k as f32), 0.07, 8);
        m.frustum(
            Paint::SteelDark,
            Vec3::new(x, y, z + 0.5 + 0.1 * k as f32),
            Vec3::new(x, y, z + 0.68 + 0.1 * k as f32),
            0.2,
            0.05,
            8,
        );
    }
    // a dish on its pole by the parapet
    let (dx, dy) = (lo.x + 0.8, (lo.y + hi.y) / 2.0);
    m.prism(Paint::SteelDark, Vec3::new(dx, dy, z), Vec3::new(dx, dy, z + 1.4), 0.04, 6);
    m.frustum(Paint::CabWhite, Vec3::new(dx + 0.05, dy, z + 1.35), Vec3::new(dx + 0.28, dy, z + 1.5), 0.05, 0.42, 10);
}

// ---------------------------------------------------------------------------------------------- the streets

/// A catalog prop (`harbour::props`) centred on `at` (its floor there), turned `yaw_deg` from its front toward +x.
pub fn put(m: &mut ArtMesh, id: &str, at: Vec3, yaw_deg: f32) {
    let Some(p) = crate::harbour::props::CATALOG.iter().find(|p| p.id == id) else { return };
    let mut w = crate::harbour::props::mesh(p);
    let (len, wid, _) = p.size;
    let rot = Quat::from_rotation_z(yaw_deg.to_radians());
    let half = Vec3::new(len / 2.0, wid / 2.0, 0.0);
    for part in w.parts.values_mut() {
        for (v, n) in part.positions.iter_mut().zip(part.normals.iter_mut()) {
            let d = to_design(Vec3::from_array(*v)) - half;
            *v = to_bevy(at + rot * d).to_array();
            *n = to_bevy(rot * to_design(Vec3::from_array(*n))).to_array();
        }
    }
    crate::harbour::kit::merge(m, w);
}

/// Spindle's streets round its blocks (`blocks`: every Spindle block's footprint, design x0, y0, x1, y1): pavements
/// with kerbs, the streets' centre dashes and the market's crossings, street lamps, and benches, bins and palms on
/// the market square. `clear(x0, y0, x1, y1)` says whether a spot is free of the fill's solid pieces.
pub fn streets(m: &mut ArtMesh, blocks: &[(f32, f32, f32, f32)], clear: &dyn Fn(f32, f32, f32, f32) -> bool) {
    let z = LOWER_Z;
    let pw = 2.0;
    for &(x0, y0, x1, y1) in blocks {
        // the pavement (a paler slab, flush) and its kerb
        m.mark(Paint::QuayCap, x0 - pw, y0 - pw, x1 + pw, y0, z);
        m.mark(Paint::QuayCap, x0 - pw, y1, x1 + pw, y1 + pw, z);
        m.mark(Paint::QuayCap, x0 - pw, y0, x0, y1, z);
        m.mark(Paint::QuayCap, x1, y0, x1 + pw, y1, z);
        let k = 0.18;
        let (a, b) = (Vec3::new(x0 - pw, y0 - pw, z), Vec3::new(x1 + pw, y1 + pw, z + 0.1));
        m.cuboid(Paint::Concrete, a, Vec3::new(b.x, a.y + k, b.z));
        m.cuboid(Paint::Concrete, Vec3::new(a.x, b.y - k, a.z), b);
        m.cuboid(Paint::Concrete, Vec3::new(a.x, a.y + k, a.z), Vec3::new(a.x + k, b.y - k, b.z));
        m.cuboid(Paint::Concrete, Vec3::new(b.x - k, a.y + k, a.z), Vec3::new(b.x, b.y - k, b.z));
        // a street lamp on the pavement at two corners, its arm over the road
        for (x, y, yaw) in [(x0 + 3.5, y0 - pw + 0.45, -90.0), (x1 - 3.5, y1 + pw - 0.45, 90.0)] {
            if clear(x - 0.4, y - 0.4, x + 0.4, y + 0.4) {
                put(m, "street_lamp", Vec3::new(x, y, z), yaw);
            }
        }
    }
    // the centre dashes between neighbouring blocks, both ways
    let near = |p: f32, q: f32| (p - q).abs() < 0.5;
    for &(ax0, ay0, ax1, ay1) in blocks {
        for &(bx0, by0, bx1, by1) in blocks {
            // a block east of this one, in the same row
            if near(ay0, by0) && bx0 > ax1 && bx0 - ax1 < 20.0 {
                let c = (ax1 + bx0) / 2.0;
                dashes(m, c, ay0 - pw, ay1 + pw, false, z);
            }
            // a block north of this one, in the same column
            if near(ax0, bx0) && by0 > ay1 && by0 - ay1 < 20.0 {
                let c = (ay1 + by0) / 2.0;
                dashes(m, c, ax0 - pw, ax1 + pw, true, z);
            }
            let _ = (bx1, by1);
        }
    }
    // the market square (between the blocks round 236..282 x 166..208): crossings at its corners, benches, bins and
    // four palms
    let (mx0, my0, mx1, my1) = (236.0, 166.0, 282.0, 208.0);
    // (the streets into the square: west and east of it, south and north of it)
    let (cx, cy) = ((mx0 + mx1) / 2.0, (my0 + my1) / 2.0);
    for (x, y, runs_x) in [(mx0 - 5.0, cy, false), (mx1 + 9.0, cy, false), (cx, my0 - 7.0, true), (cx, my1 + 7.0, true)]
    {
        zebra(m, x, y, runs_x, z);
    }
    for (x, y, yaw) in [
        (mx0 + 3.0, my0 + 1.2, 0.0f32),
        (mx1 - 3.0, my1 - 1.2, 180.0),
        (mx0 + 1.2, my1 - 4.0, -90.0),
        (mx1 - 1.2, my0 + 4.0, 90.0),
    ] {
        if clear(x - 1.0, y - 1.0, x + 1.0, y + 1.0) {
            put(m, "bench", Vec3::new(x, y, z), yaw);
        }
        let bin = Vec3::new(x, y, z) + Quat::from_rotation_z(yaw.to_radians()) * Vec3::new(1.5, 0.0, 0.0);
        if clear(bin.x - 0.4, bin.y - 0.4, bin.x + 0.4, bin.y + 0.4) {
            put(m, "litter_bin", bin, yaw);
        }
    }
    for (x, y) in [(mx0 + 1.5, my0 + 1.5), (mx1 - 1.5, my0 + 1.5), (mx0 + 1.5, my1 - 1.5), (mx1 - 1.5, my1 - 1.5)] {
        if clear(x - 1.2, y - 1.2, x + 1.2, y + 1.2) {
            m.cuboid(Paint::Concrete, Vec3::new(x - 0.9, y - 0.9, z), Vec3::new(x + 0.9, y + 0.9, z + 0.45));
            m.cuboid(Paint::Grass, Vec3::new(x - 0.75, y - 0.75, z + 0.45), Vec3::new(x + 0.75, y + 0.75, z + 0.5));
            put(m, "tree_palm", Vec3::new(x, y, z + 0.5), hash01(x, y, 3) * 360.0);
        }
    }
}

/// Centre dashes along a street at `c` (x for a north-south street) from `a0` to `a1`.
fn dashes(m: &mut ArtMesh, c: f32, a0: f32, a1: f32, along_x: bool, z: f32) {
    let mut a = a0 + 1.0;
    while a + 2.0 < a1 {
        if along_x {
            m.mark(Paint::LineWhite, a, c - 0.07, a + 2.0, c + 0.07, z);
        } else {
            m.mark(Paint::LineWhite, c - 0.07, a, c + 0.07, a + 2.0, z);
        }
        a += 4.0;
    }
}

/// A zebra crossing centred on (x, y) across a street that runs along x (`runs_x`) or y: its stripes lie along the
/// street, a metre apart across it.
fn zebra(m: &mut ArtMesh, x: f32, y: f32, runs_x: bool, z: f32) {
    for k in -3..=3 {
        let o = k as f32 * 1.0;
        if runs_x {
            m.mark(Paint::LineWhite, x - 1.6, y + o - 0.25, x + 1.6, y + o + 0.25, z);
        } else {
            m.mark(Paint::LineWhite, x + o - 0.25, y - 1.6, x + o + 0.25, y + 1.6, z);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_fill_buildings_read_back_with_their_holes() {
        let (_, art) = vetf_map_plumb_line::build_art();
        let all = fill_buildings(&art.fill);
        let hostel = all.iter().find(|b| b.id == "sp_hostel").expect("the hostel");
        assert_eq!(hostel.sides.len(), 4);
        let windows: usize =
            hostel.sides.iter().map(|s| s.holes.iter().filter(|h| s.kind(h) == HoleKind::Window).count()).sum();
        let doors: usize =
            hostel.sides.iter().map(|s| s.holes.iter().filter(|h| s.kind(h) == HoleKind::Door).count()).sum();
        assert!(windows >= 12, "{windows} windows");
        assert!(doors >= 1, "{doors} doors");
        for s in &hostel.sides {
            for h in &s.holes {
                assert!(h.s1 > h.s0 && h.z1 > h.z0 && h.s0 >= s.s0 - 1e-3 && h.s1 <= s.s1 + 1e-3, "{h:?}");
            }
        }
        assert!(!hostel.roof.is_empty());
        assert!(all.iter().any(|b| b.id == "pw_hangar"));
    }

    #[test]
    fn spans_cut_round_the_holes() {
        assert_eq!(spans(0.0, 10.0, &[(2.0, 3.0), (5.0, 6.0)], 0.0), vec![(0.0, 2.0), (3.0, 5.0), (6.0, 10.0)]);
        assert_eq!(spans(0.0, 10.0, &[(-1.0, 3.0)], 0.0), vec![(3.0, 10.0)]);
        assert!(spans(0.0, 1.0, &[(0.0, 1.0)], 0.0).is_empty());
    }
}
