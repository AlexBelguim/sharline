//! The fill pass's pieces (`hollow_sun.ron` `fill`) drawn as what they stand for, not as their blockout boxes (MAP.md
//! 12, "the plateau and the floor"): scrub as low lumpy bushes in sage and olive, rocks, ridges, outcrops and hoodoos
//! as faceted boulders in the beds' colours, the washes as gravel with pebbles; cars and the convoy's trucks, the
//! haul trucks; the pylons as lattice towers with their insulators and the sagging lines between them (the fallen
//! one lying in the sand), the pump pipe on its saddles, the dishes' bowls, the mast's red and white bands, the
//! mirror field's panels, the plane as a wreck; the houses and huts with framed doors and windows, a finished wall and
//! a roof with its fascia; sheds, fences, crates, drums, tanks, transformers, the quarry's machines. Each stays inside
//! its piece's box, so what stops a player is what they see.

use super::dress::{self, Frame, WallBox, WallLook, bar_tiled};
use super::kit;
use super::rock::{self, ColMesh};
use crate::harbour::Paint;
use crate::harbour::mesh::{ArtMesh, hash01};
use bevy::prelude::*;
use std::collections::BTreeMap;
use std::f32::consts::TAU;
use vetf_map_hollow_sun::data::HollowSunData;
use vetf_map_hollow_sun::geo::Prism;
use vetf_map_hollow_sun::layout::{Piece, Role};
use vetf_map_hollow_sun::places::fill_prisms;
use vetf_map_hollow_sun::terrain;
use vetf_sim::build_mode::{BlockoutPiece, BlockoutShape};

/// What the fill draws into: the site's paints, the plants and gravel (vertex coloured), the boulders (vertex
/// coloured, in the beds' colours).
pub struct FillOut<'a> {
    pub m: &'a mut ArtMesh,
    pub plants: &'a mut ColMesh,
    pub rocks: &'a mut ColMesh,
}

/// Each fill piece's layout pieces (indices into `pieces`), in `fill`'s order; none if the layout's pieces do not
/// hold the fill as one run (then the kit draws it all, as before).
fn locate(pieces: &[Piece], fill: &[BlockoutPiece]) -> Option<Vec<Vec<usize>>> {
    let per: Vec<Vec<Prism>> = fill.iter().map(fill_prisms).collect();
    let total: usize = per.iter().map(Vec::len).sum();
    let first = per.iter().flatten().next()?;
    'start: for start in 0..(pieces.len() + 1).saturating_sub(total) {
        if pieces[start].prism != *first {
            continue;
        }
        let mut k = start;
        let mut out = Vec::with_capacity(per.len());
        for ps in &per {
            let mut v = Vec::with_capacity(ps.len());
            for q in ps {
                if pieces[k].prism != *q {
                    continue 'start;
                }
                v.push(k);
                k += 1;
            }
            out.push(v);
        }
        return Some(out);
    }
    None
}

/// A fill piece's footprint: its centre, its local x axis, half its width and depth, its bottom and height.
#[derive(Clone, Copy)]
struct Foot {
    c: Vec2,
    ax: Vec2,
    rx: f32,
    ry: f32,
    z0: f32,
    h: f32,
}

impl Foot {
    fn of(p: &BlockoutPiece) -> Foot {
        let a = (p.yaw_deg as f32).to_radians();
        Foot {
            c: Vec2::new(p.position[0] as f32, p.position[1] as f32),
            ax: Vec2::new(a.cos(), a.sin()),
            rx: p.dimensions_m[0] as f32 / 2.0,
            ry: p.dimensions_m[1] as f32 / 2.0,
            z0: p.position[2] as f32,
            h: p.dimensions_m[2] as f32,
        }
    }

    fn ay(&self) -> Vec2 {
        Vec2::new(-self.ax.y, self.ax.x)
    }

    fn world(&self, lx: f32, ly: f32) -> Vec2 {
        self.c + self.ax * lx + self.ay() * ly
    }

    /// The frame over the box, its length along the local x.
    fn frame_x(&self) -> Frame {
        Frame::new(self.world(-self.rx, -self.ry), self.ax, self.rx * 2.0, self.ry * 2.0)
    }

    /// The frame with its length along the longer side.
    fn frame(&self) -> Frame {
        let f = self.frame_x();
        if f.wid > f.len { f.turned() } else { f }
    }

    fn seed(&self) -> f32 {
        self.c.x * 0.37 + self.c.y * 1.13
    }
}

/// Draws the fill: every piece it knows is drawn here and marked in `skip`; the rest are left to the kit.
pub fn draw(pieces: &[Piece], skip: &mut [bool], out: &mut FillOut) {
    let fill = &HollowSunData::get().fill;
    let Some(at) = locate(pieces, fill) else { return };
    let mut done = vec![false; fill.len()];
    let by_id: BTreeMap<&str, usize> = fill.iter().enumerate().map(|(i, p)| (p.id.as_str(), i)).collect();
    buildings(fill, &mut done, out.m);
    pylons(fill, &by_id, &mut done, out.m);
    legs(fill, &mut done, out.m);
    for (i, p) in fill.iter().enumerate() {
        if done[i] {
            continue;
        }
        done[i] = one(p, fill, &by_id, out);
    }
    for (i, d) in done.iter().enumerate() {
        if *d {
            for &k in &at[i] {
                skip[k] = true;
            }
        }
    }
}

/// The paint a builder paint stands for on a machine or a body.
fn body_paint(name: &str) -> Paint {
    match name {
        "teal" => Paint::PlantTeal,
        "coral" => Paint::SignCoral,
        "accent" => Paint::CraneYellow,
        "white" => Paint::CabWhite,
        "dark" => Paint::SteelDark,
        "wood" => Paint::Wood,
        "metal" => Paint::Steel,
        "sage" => Paint::Olive,
        "brick" => Paint::RoofTerracotta,
        "sheet" => Paint::Cladding,
        _ => Paint::Concrete,
    }
}

/// One piece (not part of a building, a pylon or a set of legs). Whether it was drawn.
fn one(p: &BlockoutPiece, fill: &[BlockoutPiece], by_id: &BTreeMap<&str, usize>, out: &mut FillOut) -> bool {
    let id = p.id.as_str();
    let f = Foot::of(p);
    let paint = p.paint.as_str();
    let m = &mut *out.m;
    // the plants and the rock
    if id.contains("scrub") {
        bush(out.plants, &f);
        return true;
    }
    if paint == "sand" {
        if id.contains("dune") {
            return false;
        }
        boulder(out.rocks, p.shape, p.sides, &f, true);
        return true;
    }
    if id.starts_with("wash_") && paint == "grey" {
        wash(out.plants, out.rocks, &f);
        return true;
    }
    // vehicles: a car's body and cab, a convoy truck's cab and bed (drawn with the body / the bed)
    if let Some(stem) = id.strip_suffix("_body")
        && let Some(&j) = by_id.get(format!("{stem}_cab").as_str())
    {
        let c = Foot::of(&fill[j]);
        // the bonnet points away from the cab (which sits toward the back)
        let dir = (f.c - c.c).normalize_or(f.ax);
        let along =
            if dir.dot(f.ax).abs() > 0.7 { f.ax * dir.dot(f.ax).signum() } else { f.ay() * dir.dot(f.ay()).signum() };
        let (len, wid) = if along.dot(f.ax).abs() > 0.7 { (f.rx * 2.0, f.ry * 2.0) } else { (f.ry * 2.0, f.rx * 2.0) };
        let fr = Frame::centred(f.c, along, len, wid);
        let ground = (f.z0 - 0.25).max(terrain::ground().at(f.c.x, f.c.y) - 0.05).min(f.z0);
        dress::car(m, &fr, ground, c.z0 + c.h, body_paint(paint));
        return true;
    }
    if id.ends_with("_cab") && by_id.contains_key(format!("{}_body", &id[..id.len() - 4]).as_str()) {
        return true;
    }
    if let Some(stem) = id.strip_suffix("_bed")
        && let Some(&j) = by_id.get(format!("{stem}_cab").as_str())
        && id.starts_with("convoy")
    {
        let c = Foot::of(&fill[j]);
        let dir = (c.c - f.c).normalize_or(f.ax);
        let back = f.c - dir * f.rx;
        let front = c.c + dir * c.rx;
        let fr = Frame::centred((back + front) / 2.0, dir, back.distance(front), f.ry * 2.0);
        dress::truck(m, &fr, f.z0, c.z0 + c.h, body_paint(&fill[j].paint), Paint::Steel);
        return true;
    }
    if id.starts_with("convoy") && id.ends_with("_cab") {
        return by_id.contains_key(format!("{}_bed", &id[..id.len() - 4]).as_str());
    }
    // the sheds and their roofs
    if id.ends_with("_shed") {
        shed(m, &f, paint);
        return true;
    }
    if id.ends_with("_shed_roof") {
        dress::roof_in(m, &f.frame(), f.z0, f.z0 + f.h, f.seed(), Paint::Roof);
        return true;
    }
    // the plane
    if id.starts_with("plane_") {
        plane(m, id, &f);
        return true;
    }
    // the plant's pipe and its valves
    if id.starts_with("pump_pipe") {
        if id.contains("valve") {
            valve(m, &f);
        } else {
            pipe(m, &f);
        }
        return true;
    }
    if id.starts_with("comms_dish") && id.ends_with("_dish") {
        dish(m, &f);
        return true;
    }
    if id == "comms_mast" {
        mast(m, &f);
        return true;
    }
    if id.starts_with("mirror_row") && p.shape == BlockoutShape::Ramp {
        mirror(m, &f);
        return true;
    }
    if id.ends_with("_vane") {
        vane(m, &f);
        return true;
    }
    if id.starts_with("quarry_conveyor") && p.shape == BlockoutShape::Ramp {
        conveyor(m, &f);
        return true;
    }
    if id.contains("_boat") {
        boat(m, &f, body_paint(paint));
        return true;
    }
    if id.starts_with("subst_tx") {
        if id.ends_with("_top") {
            bushings(m, &f);
        } else {
            transformer(m, &f);
        }
        return true;
    }
    // the generic shapes, by their paint and their size
    match p.shape {
        BlockoutShape::Cylinder => {
            let r = f.rx.max(f.ry);
            if r <= 0.75 && f.h <= 1.6 && !id.contains("_ins") {
                drum(m, &f, body_paint(paint));
                return true;
            }
            if r > 1.2 && f.h < 2.0 * r + 1.0 && matches!(paint, "metal" | "white" | "teal") {
                tank(m, &f, body_paint(paint));
                return true;
            }
            false
        }
        BlockoutShape::Box | BlockoutShape::Wall => {
            let fr = f.frame();
            let (z0, z1) = (f.z0, f.z0 + f.h);
            if id.contains("_rail") && fr.wid <= 0.2 {
                dress::rail(m, &fr, z0, z1, Paint::Steel);
                return true;
            }
            if fr.wid <= 0.3 && fr.len > 3.0 && f.h <= 2.6 {
                match paint {
                    "wood" => post_and_rail(m, &fr, z0, z1),
                    "sheet" | "metal" => chain_link(m, &fr, z0, z1),
                    _ => kit::concrete(m, &fr, z0, z1),
                }
                return true;
            }
            match paint {
                "concrete" | "grey" if id.starts_with("cover") && fr.wid <= 0.8 => {
                    kit::fit_prop(m, "jersey_barrier", &fr, z0, z1);
                    true
                }
                "concrete" | "grey" => {
                    kit::concrete(m, &fr, z0, z1);
                    true
                }
                "wood" if id.starts_with("cover") || (f.h <= 2.2 && fr.len <= 3.0 && fr.wid >= 0.8) => {
                    kit::fit_prop(m, "crates", &fr, z0, z1);
                    true
                }
                "metal" | "dark" if f.h > 2.5 * fr.len.max(fr.wid) && fr.len.max(fr.wid) < 1.6 => {
                    dress::steel(m, &fr, z0, z1);
                    true
                }
                "metal" | "accent" | "teal" | "coral" | "dark"
                    if fr.len > 1.4 && fr.wid > 1.2 && f.h > 1.2 && fr.len * fr.wid * f.h > 6.0 =>
                {
                    dress::housing(m, &fr, z0, z1, body_paint(paint));
                    true
                }
                _ => false,
            }
        }
        _ => false,
    }
}

// ---------------------------------------------------------------------------------------------- plants and rock

/// A scrub bush in its cylinder: one or two lumpy domes in sage or olive, darker at the foot.
fn bush(plants: &mut ColMesh, f: &Foot) {
    let seed = f.seed();
    let r = f.rx.max(f.ry);
    let tone = hash01(seed, 1.0, 3);
    let (top, foot): ([u8; 3], [u8; 3]) = if tone < 0.4 {
        ([163, 176, 122], [118, 132, 84])
    } else if tone < 0.75 {
        ([142, 152, 98], [100, 110, 70])
    } else {
        ([184, 176, 124], [140, 132, 92])
    };
    let lumps = if r > 1.1 { 2 } else { 1 };
    for k in 0..lumps {
        let (c, rr, hh) = if k == 0 {
            (f.c, r * 0.92, f.h)
        } else {
            let a = hash01(seed, 2.0, 5) * TAU;
            (f.c + Vec2::new(a.cos(), a.sin()) * r * 0.35, r * 0.6, f.h * 0.75)
        };
        lump(plants, c, f.z0 - 0.05, rr, hh, seed + k as f32 * 7.0, top, foot);
    }
}

/// A faceted dome: a foot ring, a wide middle, a narrower shoulder and a point, each corner jittered.
#[allow(clippy::too_many_arguments)]
fn lump(plants: &mut ColMesh, c: Vec2, z0: f32, r: f32, h: f32, seed: f32, top: [u8; 3], foot: [u8; 3]) {
    let n = 6;
    let rings = [(0.0, 0.62), (0.38, 1.0), (0.78, 0.7)];
    let ring = |l: usize, i: usize| {
        let (fz, fr) = rings[l];
        let a = (i as f32 + 0.5 * (l % 2) as f32) / n as f32 * TAU;
        let j = 0.84 + 0.16 * hash01(seed + l as f32, i as f32, 11);
        (c + Vec2::new(a.cos(), a.sin()) * r * fr * j).extend(z0 + h * fz)
    };
    let apex = c.extend(z0 + h);
    let centre = c.extend(z0 + h * 0.45);
    let mut tri = |a: Vec3, b: Vec3, d: Vec3, col: [u8; 3]| {
        let mut nrm = (b - a).cross(d - a).normalize_or_zero();
        if nrm.dot((a + b + d) / 3.0 - centre) < 0.0 {
            nrm = -nrm;
        }
        plants.poly(&[a, b, d], nrm, col);
    };
    for l in 0..2 {
        for i in 0..n {
            let j = (i + 1) % n;
            let col = if l == 0 { foot } else { top };
            tri(ring(l, i), ring(l, j), ring(l + 1, i), col);
            tri(ring(l, j), ring(l + 1, j), ring(l + 1, i), col);
        }
    }
    for i in 0..n {
        tri(ring(2, i), ring(2, (i + 1) % n), apex, top);
    }
}

/// A faceted boulder in a piece's box (a rock, a ridge's block, an outcrop's wedge, a hoodoo): rings from its foot
/// to a narrower top, each corner pulled in a little at random, so its silhouette stays inside the box; each facet in
/// the colour of its bed (the mesas' from 20 m lower down, as the kit's fill rock), the tops paler.
fn boulder(rocks: &mut ColMesh, shape: BlockoutShape, sides: Option<u32>, f: &Foot, fill: bool) {
    let seed = f.seed();
    // the footprint and the height at a point (a wedge's ridge, a ramp's slope, else flat)
    let sides = match shape {
        BlockoutShape::Cylinder => sides.unwrap_or(7).clamp(5, 8) as usize,
        _ => 7,
    };
    let local = |q: Vec2| {
        let d = q - f.c;
        Vec2::new(d.dot(f.ax), d.dot(f.ay()))
    };
    let top_at = |q: Vec2| {
        let l = local(q);
        let k = match shape {
            BlockoutShape::Wedge => 1.0 - (l.x.abs() / f.rx).min(1.0),
            BlockoutShape::Ramp => ((l.x + f.rx) / (2.0 * f.rx)).clamp(0.0, 1.0),
            _ => 1.0,
        };
        f.z0 + f.h * k.max(0.08)
    };
    let corner = |i: usize| -> Vec2 {
        let a = (i as f32 + 0.5) / sides as f32 * TAU;
        if shape == BlockoutShape::Cylinder {
            f.world(f.rx * a.cos(), f.ry * a.sin())
        } else {
            // a box's footprint as an octagon with its corners cut
            let (cx, cy) = (a.cos(), a.sin());
            let k = 1.0 / cx.abs().max(cy.abs());
            f.world(f.rx * (cx * k).clamp(-0.82, 0.82) / 0.82, f.ry * (cy * k).clamp(-0.82, 0.82) / 0.82)
        }
    };
    let levels: [(f32, f32); 4] = [(0.0, 0.97), (0.35, 1.0), (0.75, 0.84), (1.0, 0.52)];
    let pt = |l: usize, i: usize| {
        let (fz, fr) = levels[l];
        let j = 0.86 + 0.14 * hash01(seed + l as f32 * 3.1, i as f32, 23);
        let q = f.c + (corner(i) - f.c) * fr * j;
        let zt = top_at(q);
        let z = if l == 0 { f.z0 - 0.3 } else { f.z0 + (zt - f.z0) * fz * if l == 3 { 1.0 } else { 0.97 + 0.03 * j } };
        q.extend(z)
    };
    let centre = f.c.extend(f.z0 + f.h * 0.4);
    let dz = if fill && f.z0 > 58.0 { 20.0 } else { 0.0 };
    let colour = |c: Vec3, n: Vec3| {
        let b = rock::bed(c.z - dz + rock::dip(c.x, c.y));
        rock::rock_colour(b, n.z > 0.72)
    };
    let mut tri = |a: Vec3, b: Vec3, d: Vec3| {
        let mut nrm = (b - a).cross(d - a).normalize_or_zero();
        if nrm.dot((a + b + d) / 3.0 - centre) < 0.0 {
            nrm = -nrm;
        }
        let c = (a + b + d) / 3.0;
        rocks.poly(&[a, b, d], nrm, colour(c, nrm));
    };
    for l in 0..3 {
        for i in 0..sides {
            let j = (i + 1) % sides;
            tri(pt(l, i), pt(l, j), pt(l + 1, i));
            tri(pt(l, j), pt(l + 1, j), pt(l + 1, i));
        }
    }
    let cap = {
        let q = f.c;
        q.extend(top_at(q))
    };
    for i in 0..sides {
        tri(pt(3, i), pt(3, (i + 1) % sides), cap);
    }
}

/// A wash's gravel strip: a rounded patch of pale gravel a hair over the ground, a few pebbles on it.
fn wash(plants: &mut ColMesh, rocks: &mut ColMesh, f: &Foot) {
    let seed = f.seed();
    let g = terrain::ground();
    let n = 10;
    let z = |q: Vec2| g.at(q.x, q.y) + 0.04;
    let rim: Vec<Vec2> = (0..n)
        .map(|i| {
            let a = (i as f32 + 0.5) / n as f32 * TAU;
            let j = 0.85 + 0.15 * hash01(seed, i as f32, 31);
            f.world(f.rx * 1.05 * a.cos() * j, f.ry * 1.1 * a.sin() * j)
        })
        .collect();
    let tone = 176.0 + 18.0 * hash01(seed, 0.0, 7);
    let col = [tone as u8, (tone * 0.93) as u8, (tone * 0.82) as u8];
    let c = f.c.extend(z(f.c));
    for i in 0..n {
        let (a, b) = (rim[i].extend(z(rim[i])), rim[(i + 1) % n].extend(z(rim[(i + 1) % n])));
        let nrm = (a - c).cross(b - c).normalize_or_zero();
        let nrm = if nrm.z < 0.0 { -nrm } else { nrm };
        plants.poly(&[c, a, b], nrm, col);
    }
    // pebbles: small low boulders (no collision of their own; under the shin)
    for k in 0..3 {
        if hash01(seed, k as f32, 41) < 0.4 {
            continue;
        }
        let q =
            f.world(f.rx * (hash01(seed, k as f32, 43) - 0.5) * 1.4, f.ry * (hash01(seed, k as f32, 47) - 0.5) * 1.2);
        let r = 0.18 + 0.2 * hash01(seed, k as f32, 53);
        let peb = Foot { c: q, ax: f.ax, rx: r, ry: r * 0.8, z0: g.at(q.x, q.y), h: r * 0.9 };
        boulder(rocks, BlockoutShape::Cylinder, Some(6), &peb, false);
    }
}

// ---------------------------------------------------------------------------------------------- buildings

/// The fill's houses and huts: their walls (`<house>_wall<n>`) finished in a look per house, the doors and windows
/// in their holes framed, and their roofs (`<house>_roof<n>`) with a fascia, in terracotta for the brick ones.
fn buildings(fill: &[BlockoutPiece], done: &mut [bool], m: &mut ArtMesh) {
    fn part(id: &str) -> Option<(&str, bool)> {
        for (key, roof) in [("_wall", false), ("_roof", true)] {
            if let Some(pos) = id.rfind(key) {
                let tail = &id[pos + key.len()..];
                if tail.chars().all(|c| c.is_ascii_digit()) && (roof || !tail.is_empty()) {
                    return Some((&id[..pos], roof));
                }
            }
        }
        None
    }
    struct House {
        walls: Vec<(usize, WallBox, String)>,
        roofs: Vec<(usize, Frame, f32, f32, String)>,
    }
    let mut houses: BTreeMap<&str, House> = BTreeMap::new();
    for (i, p) in fill.iter().enumerate() {
        let Some((stem, roof)) = part(&p.id) else { continue };
        if stem.ends_with("_shed") || p.shape != BlockoutShape::Box {
            continue;
        }
        let f = Foot::of(p);
        let h = houses.entry(stem).or_insert(House { walls: vec![], roofs: vec![] });
        if roof {
            h.roofs.push((i, f.frame(), f.z0, f.z0 + f.h, p.paint.clone()));
        } else {
            let fr = f.frame();
            if fr.wid <= 0.7 {
                h.walls.push((i, WallBox { f: fr, z0: f.z0, z1: f.z0 + f.h }, p.paint.clone()));
            }
        }
    }
    for (stem, h) in &houses {
        if h.walls.is_empty() {
            continue;
        }
        let seed = stem.bytes().fold(0.0f32, |a, b| a * 1.7 + b as f32) % 997.0;
        let paint = h.walls[0].2.as_str();
        let look = match paint {
            "sheet" => {
                WallLook { core: Paint::Cladding, rib: Some(Paint::CladdingRib), band: Some((Paint::Trim, None)) }
            }
            "white" => WallLook { core: Paint::Render, rib: None, band: Some((Paint::Trim, Some(Paint::SignTeal))) },
            "brick" => WallLook { core: Paint::RoofTerracotta, rib: None, band: Some((Paint::Trim, None)) },
            _ => match (hash01(seed, 1.0, 13) * 4.0) as usize {
                0 => WallLook { core: Paint::HouseCream, rib: None, band: Some((Paint::Trim, Some(Paint::SignCoral))) },
                1 => WallLook { core: Paint::SpindleButter, rib: None, band: Some((Paint::Trim, None)) },
                2 => WallLook { core: Paint::Sage, rib: None, band: Some((Paint::Trim, Some(Paint::RoofTeal))) },
                _ => WallLook { core: Paint::Render, rib: None, band: Some((Paint::Trim, Some(Paint::SignCoral))) },
            },
        };
        let base = h.walls.iter().map(|w| w.1.z0).fold(f32::MAX, f32::min);
        let top = h.walls.iter().map(|w| w.1.z1).fold(f32::MIN, f32::max);
        for (i, w, _) in &h.walls {
            dress::wall(m, w, look, base, top);
            done[*i] = true;
        }
        let mid = h.walls.iter().map(|w| w.1.f.centre()).sum::<Vec2>() / h.walls.len() as f32;
        let boxes: Vec<WallBox> = h.walls.iter().map(|w| w.1).collect();
        for o in dress::openings(&boxes) {
            let out = if (mid - o.f.centre()).dot(o.f.v) > 0.0 { -1.0 } else { 1.0 };
            dress::opening(m, &o, Some(out));
        }
        for (i, f, z0, z1, paint) in &h.roofs {
            let p = if paint == "brick" { Paint::RoofTerracotta } else { Paint::Roof };
            dress::roof_in(m, f, *z0, *z1, seed + *z0, p);
            done[*i] = true;
        }
    }
}

/// A shed in its box: corrugated walls (or boards), a door and a small window on a long side.
fn shed(m: &mut ArtMesh, f: &Foot, paint: &str) {
    let fr = f.frame();
    let (z0, z1) = (f.z0, f.z0 + f.h);
    let (core, rib) = if paint == "wood" { (Paint::Wood, Paint::WoodDark) } else { (Paint::RollerDoor, Paint::Roof) };
    fr.obox(m, core, 0.03, 0.03, z0, fr.len - 0.03, fr.wid - 0.03, z1);
    fr.obox(m, Paint::SteelDark, 0.0, 0.0, z0, fr.len, fr.wid, z0 + 0.12);
    let n = (fr.len / 0.35).floor() as usize;
    for k in 0..n {
        let s = fr.len * (k as f32 + 0.5) / n as f32;
        for (t0, t1) in [(0.0, 0.03), (fr.wid - 0.03, fr.wid)] {
            fr.obox(m, rib, s - 0.05, t0, z0 + 0.12, s + 0.05, t1, z1 - 0.02);
        }
    }
    let ds = fr.len * (0.25 + 0.3 * hash01(f.seed(), 1.0, 3));
    fr.obox(m, Paint::Door, ds - 0.5, -0.03, z0 + 0.05, ds + 0.5, 0.01, z0 + 2.1);
    fr.obox(m, Paint::WindowFrame, ds + 1.1, -0.03, z0 + 1.2, ds + 1.9, 0.01, z0 + 1.9);
    fr.obox(m, Paint::Glass, ds + 1.18, -0.04, z0 + 1.28, ds + 1.82, 0.0, z0 + 1.82);
}

// ---------------------------------------------------------------------------------------------- towers and lines

/// A lattice: four corner legs at the frame's corners from `z0` to `z1`, girts round every panel, a cross in each
/// face's panel.
fn lattice_up(m: &mut ArtMesh, f: &Frame, z0: f32, z1: f32, paint: Paint, leg: f32) {
    let c = [(0.0, 0.0), (f.len, 0.0), (f.len, f.wid), (0.0, f.wid)];
    for &(s, t) in &c {
        bar_tiled(m, paint, f.p(s, t, z0), f.p(s, t, z1), leg);
    }
    let panel = (f.len.max(f.wid) * 1.1).clamp(1.2, 3.5);
    let n = ((z1 - z0) / panel).round().max(1.0) as usize;
    for k in 0..=n {
        let z = z0 + (z1 - z0) * k as f32 / n as f32;
        for e in 0..4 {
            let (a, b) = (c[e], c[(e + 1) % 4]);
            m.bar(paint, f.p(a.0, a.1, z), f.p(b.0, b.1, z), leg * 0.55);
            if k < n {
                let z2 = z0 + (z1 - z0) * (k + 1) as f32 / n as f32;
                m.bar(paint, f.p(a.0, a.1, z), f.p(b.0, b.1, z2), leg * 0.4);
                m.bar(paint, f.p(b.0, b.1, z), f.p(a.0, a.1, z2), leg * 0.4);
            }
        }
    }
}

/// A lattice lying along a frame (a fallen mast): four chords along it, girts and crosses every panel.
fn lattice_lying(m: &mut ArtMesh, f: &Frame, z0: f32, z1: f32, paint: Paint) {
    let e = 0.15;
    let corners = [(e, z0 + e), (f.wid - e, z0 + e), (f.wid - e, z1 - e), (e, z1 - e)];
    for &(t, z) in &corners {
        bar_tiled(m, paint, f.p(0.0, t, z), f.p(f.len, t, z), 0.22);
    }
    let n = (f.len / 2.4).round().max(1.0) as usize;
    for k in 0..=n {
        let s = f.len * k as f32 / n as f32;
        for e in 0..4 {
            let (a, b) = (corners[e], corners[(e + 1) % 4]);
            m.bar(paint, f.p(s, a.0, a.1), f.p(s, b.0, b.1), 0.12);
            if k < n {
                let s2 = f.len * (k + 1) as f32 / n as f32;
                m.bar(paint, f.p(s, a.0, a.1), f.p(s2, b.0, b.1), 0.09);
            }
        }
    }
}

/// Sets of four legs (`<thing>_leg<ij>`, `<thing>_leg_<ij>`): a lattice through them (the pylons are drawn with
/// their arms in [`pylons`]).
fn legs(fill: &[BlockoutPiece], done: &mut [bool], m: &mut ArtMesh) {
    let mut sets: BTreeMap<String, Vec<usize>> = BTreeMap::new();
    for (i, p) in fill.iter().enumerate() {
        if done[i] {
            continue;
        }
        let id = p.id.as_str();
        let Some(pos) = id.rfind("_leg") else { continue };
        let tail = id[pos + 4..].trim_start_matches('_');
        if tail.len() == 2 && tail.chars().all(|c| c.is_ascii_digit()) {
            sets.entry(id[..pos].to_string()).or_default().push(i);
        }
    }
    for ids in sets.values() {
        if ids.len() != 4 {
            continue;
        }
        let feet: Vec<Foot> = ids.iter().map(|&i| Foot::of(&fill[i])).collect();
        let c = feet.iter().map(|f| f.c).sum::<Vec2>() / 4.0;
        // the corners in order round the middle
        let mut pts: Vec<Vec2> = feet.iter().map(|f| f.c).collect();
        pts.sort_by(|a, b| (*a - c).to_angle().total_cmp(&(*b - c).to_angle()));
        let Some(fr) = Frame::rect(&pts) else { continue };
        let (z0, z1) = (feet[0].z0, feet[0].z0 + feet[0].h);
        let paint = if fill[ids[0]].paint == "wood" { Paint::Wood } else { Paint::Steel };
        lattice_up(m, &fr, z0, z1, paint, feet[0].rx.min(0.3) * 1.2);
        for &i in ids {
            done[i] = true;
        }
    }
}

/// The power line's pylons (`pylon_<w|e><n>_...`): a lattice through the legs, the arm as a truss, strings of discs
/// for the insulators, and the lines sagging between one pylon's insulators and the next's. The fallen one lies as
/// a lattice in the sand.
fn pylons(fill: &[BlockoutPiece], by_id: &BTreeMap<&str, usize>, done: &mut [bool], m: &mut ArtMesh) {
    struct Pylon {
        ins: Vec<Vec3>,
        fallen: bool,
    }
    let mut lines: BTreeMap<(char, u32), Pylon> = BTreeMap::new();
    for (i, p) in fill.iter().enumerate() {
        let Some(rest) = p.id.strip_prefix("pylon_") else { continue };
        let mut ch = rest.chars();
        let Some(side) = ch.next() else { continue };
        let num: String = ch.clone().take_while(|c| c.is_ascii_digit()).collect();
        let Ok(n) = num.parse::<u32>() else { continue };
        let part = &rest[1 + num.len()..];
        let f = Foot::of(p);
        let py = lines.entry((side, n)).or_insert(Pylon { ins: vec![], fallen: false });
        match part {
            "_arm" => {
                let fr = f.frame();
                if f.h > 1.5 {
                    lattice_lying(m, &fr, f.z0, f.z0 + f.h, Paint::Steel);
                } else {
                    // the arm: a flat truss, two chords along each edge, crosses between
                    let (z0, z1) = (f.z0, f.z0 + f.h);
                    for t in [0.1, fr.wid - 0.1] {
                        bar_tiled(m, Paint::Steel, fr.p(0.0, t, z1 - 0.08), fr.p(fr.len, t, z1 - 0.08), 0.14);
                        bar_tiled(m, Paint::Steel, fr.p(0.0, t, z0 + 0.08), fr.p(fr.len, t, z0 + 0.08), 0.12);
                    }
                    let k = (fr.len / 1.2).round().max(1.0) as usize;
                    for j in 0..k {
                        let (s0, s1) = (fr.len * j as f32 / k as f32, fr.len * (j + 1) as f32 / k as f32);
                        for t in [0.1, fr.wid - 0.1] {
                            m.bar(Paint::Steel, fr.p(s0, t, z0 + 0.08), fr.p(s1, t, z1 - 0.08), 0.07);
                        }
                        m.bar(Paint::Steel, fr.p(s1, 0.1, z1 - 0.08), fr.p(s1, fr.wid - 0.1, z1 - 0.08), 0.07);
                    }
                }
                done[i] = true;
            }
            "_mast" => {
                lattice_lying(m, &f.frame(), f.z0, f.z0 + f.h, Paint::Steel);
                py.fallen = true;
                done[i] = true;
            }
            p if p.starts_with("_ins") => {
                // a string of discs on a rod under the arm
                let top = f.z0 + f.h;
                let c = f.c;
                m.prism(Paint::SteelDark, c.extend(f.z0 - 0.05), c.extend(top), 0.04, 6);
                let k = 6;
                for j in 0..k {
                    let z = f.z0 + 0.1 + (f.h - 0.2) * j as f32 / (k - 1) as f32;
                    m.prism(Paint::CabWhite, c.extend(z - 0.03), c.extend(z + 0.03), f.rx.max(0.15) * 1.0, 8);
                }
                py.ins.push(c.extend(f.z0 - 0.05));
                done[i] = true;
            }
            _ => {}
        }
    }
    // the legs of the standing ones: a lattice (as `legs`, with the pylon's own taper of bracing)
    for (&(side, n), py) in &lines {
        let ids: Vec<usize> = ["00", "01", "10", "11"]
            .iter()
            .filter_map(|ij| by_id.get(format!("pylon_{side}{n}_leg{ij}").as_str()).copied())
            .collect();
        if ids.len() == 4 && !py.fallen {
            let feet: Vec<Foot> = ids.iter().map(|&i| Foot::of(&fill[i])).collect();
            let c = feet.iter().map(|f| f.c).sum::<Vec2>() / 4.0;
            let mut pts: Vec<Vec2> = feet.iter().map(|f| f.c).collect();
            pts.sort_by(|a, b| (*a - c).to_angle().total_cmp(&(*b - c).to_angle()));
            if let Some(fr) = Frame::rect(&pts) {
                lattice_up(m, &fr, feet[0].z0, feet[0].z0 + feet[0].h, Paint::Steel, 0.32);
                for &i in &ids {
                    done[i] = true;
                }
            }
        }
    }
    // the lines between neighbours: each insulator to the nearest of the next pylon's
    let keys: Vec<(char, u32)> = lines.keys().copied().collect();
    for w in keys.windows(2) {
        let (a, b) = (&lines[&w[0]], &lines[&w[1]]);
        if w[0].0 != w[1].0 || w[1].1 != w[0].1 + 1 || a.fallen || b.fallen {
            continue;
        }
        for &p in &a.ins {
            let Some(&q) = b.ins.iter().min_by(|x, y| x.distance(p).total_cmp(&y.distance(p))) else { continue };
            let span = p.distance(q);
            if span > 160.0 {
                continue;
            }
            let sag = 0.035 * span;
            let k = ((span / 6.0).ceil() as usize).max(2);
            let at = |t: f32| p.lerp(q, t) - Vec3::Z * sag * 4.0 * t * (1.0 - t);
            for j in 0..k {
                m.bar(Paint::SteelDark, at(j as f32 / k as f32), at((j + 1) as f32 / k as f32), 0.05);
            }
        }
    }
}

/// The comms mast in its cylinder: red and white bands, a platform and its beacon at the top.
fn mast(m: &mut ArtMesh, f: &Foot) {
    let r = f.rx.max(f.ry) * 0.9;
    let n = (f.h / 4.5).round().max(1.0) as usize;
    for k in 0..n {
        let (a, b) = (f.z0 + f.h * k as f32 / n as f32, f.z0 + f.h * (k + 1) as f32 / n as f32);
        let paint = if k % 2 == 0 { Paint::SignCoral } else { Paint::CabWhite };
        m.frustum(
            paint,
            f.c.extend(a),
            f.c.extend(b),
            r * (1.0 - 0.35 * k as f32 / n as f32),
            r * (1.0 - 0.35 * (k + 1) as f32 / n as f32),
            8,
        );
    }
    let top = f.z0 + f.h;
    m.prism(Paint::SteelDark, f.c.extend(top - 6.0), f.c.extend(top - 5.8), r * 1.4, 8);
    m.prism(Paint::TailRed, f.c.extend(top), f.c.extend(top + 0.4), 0.2, 8);
}

// ---------------------------------------------------------------------------------------------- the plant's things

/// A length of the pump pipe in its box: the pipe, a flange at its start, two concrete saddles.
fn pipe(m: &mut ArtMesh, f: &Foot) {
    let fr = f.frame();
    let r = (fr.wid * 0.42).min(f.h * 0.33);
    let zc = f.z0 + f.h - r - 0.02;
    let t = fr.wid / 2.0;
    fr.drum_s(m, Paint::PlantTeal, t, zc, 0.0, fr.len, r, 10);
    fr.drum_s(m, Paint::SteelDark, t, zc, 0.02, 0.14, r + 0.07, 10);
    for s in [fr.len * 0.25, fr.len * 0.75] {
        fr.obox(m, Paint::Concrete, s - 0.3, t - r * 0.9, f.z0 - 0.1, s + 0.3, t + r * 0.9, zc - r * 0.6);
        fr.obox(m, Paint::SteelDark, s - 0.08, t - r * 1.02, zc - r * 0.75, s + 0.08, t + r * 1.02, zc + r * 0.2);
    }
}

/// A valve on the pipe: its body, a stem and the hand wheel.
fn valve(m: &mut ArtMesh, f: &Foot) {
    let r = f.rx.max(f.ry);
    let top = f.z0 + f.h;
    m.prism(Paint::SignCoral, f.c.extend(f.z0), f.c.extend(top - 0.35), r * 0.75, 8);
    m.prism(Paint::SteelDark, f.c.extend(top - 0.35), f.c.extend(top - 0.08), 0.05, 6);
    m.prism(Paint::SignCoral, f.c.extend(top - 0.08), f.c.extend(top), r * 0.95, 10);
    m.prism(Paint::SteelDark, f.c.extend(top - 0.1), f.c.extend(top + 0.01), r * 0.25, 6);
}

/// A dish in its flat disc: a bowl, its rim, the feed on three struts.
fn dish(m: &mut ArtMesh, f: &Foot) {
    let r = f.rx.max(f.ry);
    let (z0, z1) = (f.z0, f.z0 + f.h);
    m.frustum(Paint::CabWhite, f.c.extend(z0), f.c.extend(z1 - 0.06), r * 0.3, r * 0.98, 20);
    m.prism(Paint::Steel, f.c.extend(z1 - 0.08), f.c.extend(z1), r, 20);
    let feed = f.c.extend(z1 + r * 0.45);
    for k in 0..3 {
        let a = k as f32 / 3.0 * TAU + 0.3;
        let p = (f.c + Vec2::new(a.cos(), a.sin()) * r * 0.92).extend(z1);
        m.bar(Paint::SteelDark, p, feed, 0.08);
    }
    m.prism(Paint::SteelDark, feed - Vec3::Z * 0.3, feed + Vec3::Z * 0.2, 0.25, 8);
}

/// A row of mirrors in its sloped slab: panels on a frame, posts under the low and the high edge.
fn mirror(m: &mut ArtMesh, f: &Foot) {
    // the ramp rises along its local +x (the frame's s from -rx), runs along y
    let fr = Frame::new(f.world(-f.rx, -f.ry), f.ax, f.rx * 2.0, f.ry * 2.0);
    let rise = |s: f32| f.z0 + f.h * s / fr.len;
    let panel = |m: &mut ArtMesh, paint: Paint, s0: f32, s1: f32, t0: f32, t1: f32, dz0: f32, dz1: f32| {
        m.hexa(
            paint,
            [
                fr.p(s0, t0, rise(s0) - dz0),
                fr.p(s1, t0, rise(s1) - dz0),
                fr.p(s1, t1, rise(s1) - dz0),
                fr.p(s0, t1, rise(s0) - dz0),
                fr.p(s0, t0, rise(s0) - dz1),
                fr.p(s1, t0, rise(s1) - dz1),
                fr.p(s1, t1, rise(s1) - dz1),
                fr.p(s0, t1, rise(s0) - dz1),
            ],
        );
    };
    // the frame under the glass, the glass in panes 1.5 m wide
    panel(m, Paint::SteelDark, 0.0, fr.len, 0.0, fr.wid, 0.12, 0.04);
    let n = (fr.wid / 1.5).round().max(1.0) as usize;
    for k in 0..n {
        let (t0, t1) = (fr.wid * k as f32 / n as f32 + 0.04, fr.wid * (k + 1) as f32 / n as f32 - 0.04);
        panel(m, Paint::SpindleSky, 0.06, fr.len - 0.06, t0, t1, 0.04, 0.0);
    }
    let posts = (fr.wid / 3.0).round().max(1.0) as usize;
    for k in 0..=posts {
        let t = (fr.wid * k as f32 / posts as f32).clamp(0.1, fr.wid - 0.1);
        for s in [0.3, fr.len - 0.3] {
            fr.post(m, Paint::Steel, s, t, f.z0 - 0.1, rise(s) - 0.12, 0.06, 6);
        }
    }
}

/// A windmill's wheel in its disc: blades round a hub, the tail vane behind.
fn vane(m: &mut ArtMesh, f: &Foot) {
    let r = f.rx.max(f.h / 2.0);
    let c = f.c.extend(f.z0 + f.h / 2.0);
    let across = f.ay().extend(0.0);
    let side = f.ax.extend(0.0);
    for k in 0..12 {
        let a = k as f32 / 12.0 * TAU;
        let d = side * a.cos() + Vec3::Z * a.sin();
        m.bar(Paint::CabWhite, c + d * 0.35, c + d * r * 0.95, 0.16);
    }
    m.prism(Paint::SteelDark, c - across * 0.2, c + across * 0.2, 0.35, 8);
    m.bar(Paint::SteelDark, c + across * 0.2, c + across * 2.2, 0.08);
    m.hexa(Paint::SignCoral, dress_quad(c + across * 1.6, across, Vec3::Z, 1.0, 0.8, 0.03));
}

/// A thin plate's 8 corners: centred on `c`, `a` long along `u`, `b` tall along `v`, `t` thick.
fn dress_quad(c: Vec3, u: Vec3, v: Vec3, a: f32, b: f32, t: f32) -> [Vec3; 8] {
    let w = u.cross(v).normalize_or_zero() * t / 2.0;
    let (hu, hv) = (u * a / 2.0, v * b / 2.0);
    [
        c - hu - hv - w,
        c + hu - hv - w,
        c + hu + hv - w,
        c - hu + hv - w,
        c - hu - hv + w,
        c + hu - hv + w,
        c + hu + hv + w,
        c - hu + hv + w,
    ]
}

/// The quarry's conveyor in its sloped slab: the belt's frame up the slope, the belt, legs down to the ground.
fn conveyor(m: &mut ArtMesh, f: &Foot) {
    let fr = Frame::new(f.world(-f.rx, -f.ry), f.ax, f.rx * 2.0, f.ry * 2.0);
    let rise = |s: f32| f.z0 + f.h * s / fr.len;
    for t in [0.05, fr.wid - 0.05] {
        bar_tiled(m, Paint::SteelDark, fr.p(0.0, t, rise(0.0) - 0.15), fr.p(fr.len, t, rise(fr.len) - 0.15), 0.14);
    }
    bar_tiled(
        m,
        Paint::Rubber,
        fr.p(0.0, fr.wid / 2.0, rise(0.0) - 0.08),
        fr.p(fr.len, fr.wid / 2.0, rise(fr.len) - 0.08),
        fr.wid * 0.7,
    );
    let g = terrain::ground();
    let n = (fr.len / 3.5).floor() as usize;
    for k in 1..=n {
        let s = fr.len * k as f32 / (n + 1) as f32;
        for t in [0.1, fr.wid - 0.1] {
            let q = fr.xy(s, t);
            m.bar(Paint::CraneYellow, q.extend(g.at(q.x, q.y) - 0.1), q.extend(rise(s) - 0.2), 0.12);
        }
        m.bar(Paint::CraneYellow, fr.p(s, 0.1, rise(s) - 0.4), fr.p(s, fr.wid - 0.1, rise(s) - 0.4), 0.1);
    }
}

/// A boat on its trailer or the sand: a hull pointed at the bow, a gunwale, a small console.
fn boat(m: &mut ArtMesh, f: &Foot, paint: Paint) {
    let fr = f.frame();
    let (z0, z1) = (f.z0, f.z0 + f.h);
    let (len, wid) = (fr.len, fr.wid);
    let bow = len * 0.78;
    m.hexa(
        paint,
        [
            fr.p(0.1, wid * 0.2, z0),
            fr.p(bow, wid * 0.2, z0),
            fr.p(bow, wid * 0.8, z0),
            fr.p(0.1, wid * 0.8, z0),
            fr.p(0.0, 0.0, z1 - 0.12),
            fr.p(bow, 0.0, z1 - 0.12),
            fr.p(bow, wid, z1 - 0.12),
            fr.p(0.0, wid, z1 - 0.12),
        ],
    );
    m.hexa(
        paint,
        [
            fr.p(bow, wid * 0.2, z0),
            fr.p(len - 0.05, wid * 0.47, z0 + 0.3),
            fr.p(len - 0.05, wid * 0.53, z0 + 0.3),
            fr.p(bow, wid * 0.8, z0),
            fr.p(bow, 0.0, z1 - 0.12),
            fr.p(len, wid * 0.47, z1 - 0.12),
            fr.p(len, wid * 0.53, z1 - 0.12),
            fr.p(bow, wid, z1 - 0.12),
        ],
    );
    fr.obox(m, Paint::CabWhite, 0.0, 0.0, z1 - 0.12, bow, 0.1, z1);
    fr.obox(m, Paint::CabWhite, 0.0, wid - 0.1, z1 - 0.12, bow, wid, z1);
    fr.obox(m, Paint::Steel, len * 0.45, wid * 0.35, z1 - 0.12, len * 0.6, wid * 0.65, z1 + 0.6);
}

/// A transformer in its box: the tank, radiator fins down both long sides, a lid.
fn transformer(m: &mut ArtMesh, f: &Foot) {
    let fr = f.frame();
    let (z0, z1) = (f.z0, f.z0 + f.h);
    fr.obox(m, Paint::RollerDoor, 0.35, 0.3, z0 + 0.15, fr.len - 0.35, fr.wid - 0.3, z1 - 0.1);
    fr.obox(m, Paint::SteelDark, 0.2, 0.2, z0, fr.len - 0.2, fr.wid - 0.2, z0 + 0.15);
    fr.obox(m, Paint::Steel, 0.3, 0.25, z1 - 0.1, fr.len - 0.3, fr.wid - 0.25, z1);
    let n = (fr.len / 0.25).floor() as usize;
    for k in 1..n {
        let s = fr.len * k as f32 / n as f32;
        if s < 0.45 || s > fr.len - 0.45 {
            continue;
        }
        for (t0, t1) in [(0.0, 0.3), (fr.wid - 0.3, fr.wid)] {
            fr.obox(m, Paint::Steel, s - 0.03, t0, z0 + 0.4, s + 0.03, t1, z1 - 0.5);
        }
    }
}

/// A transformer's bushings in their cylinder: three insulator stacks in a row.
fn bushings(m: &mut ArtMesh, f: &Foot) {
    for k in 0..3 {
        let c = f.c + f.ax * (k as f32 - 1.0) * 0.7;
        let n = 5;
        for j in 0..n {
            let z = f.z0 + f.h * j as f32 / n as f32;
            m.prism(Paint::CabWhite, c.extend(z), c.extend(z + f.h / n as f32 * 0.7), 0.16, 8);
        }
        m.prism(Paint::SteelDark, c.extend(f.z0), c.extend(f.z0 + f.h + 0.1), 0.05, 6);
    }
}

/// A drum in its cylinder: the barrel, two rolling hoops, a lid.
fn drum(m: &mut ArtMesh, f: &Foot, paint: Paint) {
    let r = f.rx.max(f.ry);
    let (z0, z1) = (f.z0, f.z0 + f.h);
    m.prism(paint, f.c.extend(z0), f.c.extend(z1 - 0.03), r * 0.96, 10);
    for z in [z0 + f.h * 0.33, z0 + f.h * 0.66] {
        m.prism(Paint::SteelDark, f.c.extend(z - 0.03), f.c.extend(z + 0.03), r, 10);
    }
    m.prism(Paint::SteelDark, f.c.extend(z1 - 0.03), f.c.extend(z1), r * 0.9, 10);
}

/// A tank in its cylinder: the shell, bands, a shallow cone lid and a ladder.
fn tank(m: &mut ArtMesh, f: &Foot, paint: Paint) {
    let r = f.rx.max(f.ry);
    let (z0, z1) = (f.z0, f.z0 + f.h);
    let lid = (r * 0.25).min(f.h * 0.3);
    m.prism(paint, f.c.extend(z0), f.c.extend(z1 - lid), r * 0.98, 14);
    for k in 1..3 {
        let z = z0 + (f.h - lid) * k as f32 / 3.0;
        m.prism(Paint::SteelDark, f.c.extend(z - 0.04), f.c.extend(z + 0.04), r, 14);
    }
    m.frustum(Paint::Steel, f.c.extend(z1 - lid), f.c.extend(z1), r, 0.2, 14);
    let d = f.ax;
    let q = f.c + d * r;
    for side in [-0.22f32, 0.22] {
        let a = q + f.ay() * side;
        m.bar(Paint::CraneYellow, a.extend(z0 + 0.2), a.extend(z1 - lid + 0.3), 0.05);
    }
}

/// A post-and-rail fence in its thin box.
fn post_and_rail(m: &mut ArtMesh, f: &Frame, z0: f32, z1: f32) {
    let t = f.wid / 2.0;
    let n = (f.len / 2.4).ceil().max(1.0) as usize;
    for k in 0..=n {
        let s = (f.len * k as f32 / n as f32).clamp(0.06, f.len - 0.06);
        f.obox(m, Paint::WoodDark, s - 0.06, t - 0.06, z0 - 0.1, s + 0.06, t + 0.06, z1);
    }
    for z in [z1 - 0.15, z0 + (z1 - z0) * 0.5] {
        f.obox(m, Paint::Wood, 0.0, t - 0.03, z - 0.06, f.len, t + 0.03, z + 0.06);
    }
}

/// A chain-link fence in its thin box: posts, a top rail, the mesh.
fn chain_link(m: &mut ArtMesh, f: &Frame, z0: f32, z1: f32) {
    let t = f.wid / 2.0;
    let n = (f.len / 3.0).ceil().max(1.0) as usize;
    for k in 0..=n {
        let s = (f.len * k as f32 / n as f32).clamp(0.04, f.len - 0.04);
        f.post(m, Paint::FencePost, s, t, z0 - 0.05, z1, 0.04, 6);
    }
    f.bar(m, Paint::FencePost, (0.0, t, z1 - 0.04), (f.len, t, z1 - 0.04), 0.05);
    f.obox(m, Paint::Fence, 0.0, t - 0.008, z0 + 0.05, f.len, t + 0.008, z1 - 0.08);
}

// ---------------------------------------------------------------------------------------------- the plane

/// The wrecked plane: the fuselage broken behind the wing, its windows; the wings, the fin, the engine lying.
fn plane(m: &mut ArtMesh, id: &str, f: &Foot) {
    let fr = f.frame_x();
    let (z0, z1) = (f.z0, f.z0 + f.h);
    let part = id.trim_start_matches("plane_");
    if part == "body" {
        let r = (f.ry).min(f.h / 2.0) * 0.98;
        let zc = z0 + f.h / 2.0;
        let t = fr.wid / 2.0;
        let brk = fr.len * 0.36;
        // the tail section (a little narrower), the break's dark ring, the front with its nose
        fr.drum_s(m, Paint::CabWhite, t, zc, 0.4, brk - 0.25, r * 0.92, 10);
        fr.drum_s(m, Paint::SteelDark, t, zc, brk - 0.25, brk - 0.05, r * 0.85, 10);
        fr.drum_s(m, Paint::CabWhite, t, zc, brk, fr.len - 2.0, r, 10);
        m.frustum(Paint::CabWhite, fr.p(fr.len - 2.0, t, zc), fr.p(fr.len - 0.05, t, zc - r * 0.25), r, r * 0.3, 10);
        // the cheat line and the windows down the side
        fr.drum_s(m, Paint::SignCoral, t, zc - r * 0.15, brk + 0.1, fr.len - 2.1, r * 1.01, 10);
        let mut s = brk + 0.6;
        while s < fr.len - 2.6 {
            for side in [-1.0f32, 1.0] {
                let tt = t + side * (r * 0.99);
                let (a, b) = if side < 0.0 { (tt - 0.02, tt + 0.03) } else { (tt - 0.03, tt + 0.02) };
                fr.obox(m, Paint::Glass, s - 0.15, a, zc + r * 0.25, s + 0.15, b, zc + r * 0.5);
            }
            s += 0.9;
        }
        fr.obox(m, Paint::Glass, fr.len - 1.7, t - r * 0.5, zc + r * 0.35, fr.len - 1.2, t + r * 0.5, zc + r * 0.62);
        return;
    }
    if part.starts_with("wing") {
        // a tapered wing, a coral tip, lying a little skew
        let (len, wid) = (fr.len, fr.wid);
        let (along, l) = if wid > len { (fr.turned(), wid) } else { (fr, len) };
        let w = along.wid;
        let zt = z1 - 0.1;
        m.hexa(
            Paint::CabWhite,
            [
                along.p(0.0, 0.0, z0 + 0.1),
                along.p(l, w * 0.25, z0 + 0.25),
                along.p(l, w * 0.75, z0 + 0.25),
                along.p(0.0, w, z0 + 0.1),
                along.p(0.0, 0.0, zt),
                along.p(l, w * 0.25, zt - 0.2),
                along.p(l, w * 0.75, zt - 0.2),
                along.p(0.0, w, zt),
            ],
        );
        along.obox(m, Paint::SignCoral, l - 0.6, w * 0.27, z0 + 0.3, l - 0.05, w * 0.73, zt - 0.15);
        return;
    }
    if part == "tail" {
        // the fin: swept, its tip cut
        let (len, wid) = (fr.len, fr.wid);
        m.hexa(
            Paint::SignCoral,
            [
                fr.p(0.0, 0.0, z0),
                fr.p(len, 0.0, z0),
                fr.p(len, wid, z0),
                fr.p(0.0, wid, z0),
                fr.p(len * 0.55, wid * 0.2, z1),
                fr.p(len, wid * 0.2, z1),
                fr.p(len, wid * 0.8, z1),
                fr.p(len * 0.55, wid * 0.8, z1),
            ],
        );
        return;
    }
    if part == "engine" {
        // the engine lying on its side in its cylinder's box
        let r = f.rx.max(f.ry) * 0.48;
        let c = f.c;
        let a = c - f.ax * (f.rx - 0.05);
        let b = c + f.ax * (f.rx - 0.05);
        let zc = z0 + r + 0.05;
        m.prism(Paint::SteelDark, a.extend(zc), b.extend(zc), r, 10);
        m.prism(Paint::Steel, b.extend(zc), (b + f.ax * 0.04).extend(zc), r * 0.7, 10);
    }
}

// ---------------------------------------------------------------------------------------------- the haul trucks

/// The haul trucks at their stops (`places::haul_trucks`: a bed, a cab and a skirt each) drawn as trucks.
pub fn haul_trucks(pieces: &[Piece], skip: &mut [bool], m: &mut ArtMesh) {
    let Some(h) = &HollowSunData::get().haul_trucks else { return };
    let g = terrain::ground();
    let (len, wid, tall) = h.size_m;
    for (k, s) in h.stops.iter().enumerate() {
        let c = Vec2::new(s.at.0, s.at.1);
        let dir = Vec2::from_angle(s.yaw_deg.to_radians());
        let z = g.at(c.x, c.y);
        let cab = 2.6;
        let want = [
            Prism::oriented(c - dir * cab / 2.0, dir, len - cab, wid, z + 0.3, z + tall * 0.7),
            Prism::oriented(c + dir * (len - cab) / 2.0, dir, cab, wid, z + 0.3, z + tall),
            Prism::oriented(c, dir, len - 1.0, wid - 0.6, z, z + 0.3),
        ];
        let found: Vec<Option<usize>> = want
            .iter()
            .map(|w| pieces.iter().position(|p| p.prism == *w && p.paint.is_none() && p.role != Role::Clip))
            .collect();
        if found.iter().all(Option::is_some) {
            for i in found.into_iter().flatten() {
                skip[i] = true;
            }
            let fr = Frame::centred(c, dir, len, wid);
            let cab_paint = [Paint::CraneYellow, Paint::SignCoral, Paint::CabWhite][k % 3];
            dress::truck(m, &fr, z, z + tall, cab_paint, Paint::Steel);
        }
    }
}
