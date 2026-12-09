//! The places off the wreck dressed (MAP.md 5.8-5.14): Pinewatch's cabins, the Recovery Camp, the Fire Lookout, the
//! Sawmill, the Ranger Post, the Logging Landing, the bridges, the masts and the strays; and the fill's cover and
//! clutter (`hullfall.ron` `fill`). Each solid is still drawn in its own shape and place; the dressing is built in the
//! solid's frame (see [`super::dress`]) and lies on its faces or inside its box.
//!
//! - **Cabins**: plank walls in courses over a dark ground (so the gaps read), corner posts, framed doors (the leaf
//!   swung open inside) and windows (frame, sill, glass, shutters), a roof with fascia, standing seams and a gutter, a
//!   porch with posts and a canopy at the door, a chimney on the homes, board floors, and the furniture (beds, tables,
//!   cots, shelves of goods, counters, desks).
//! - **The camp**: site cabins, gensets, cable reels and light towers from the harbour's props, a fuel truck, steel
//!   stairs, a jointed concrete apron.
//! - **Timber work**: wooden stairs and decks with posts and bracing (the lookout, the ranger deck), the water tower's
//!   staved tank, the sawmill's trusses, saw bench and conveyor.
//! - **The fill**: rocks and boulders, crates, bushes, log piles, wrecked cars, fallen trunks, torn hull plates, tents,
//!   scrap, racks, pods, reels and barriers, each fitted into its box.

use super::dress::{Face, bake, box_of, h3, plate, same_frame, tooth};
use super::hull::{self, Kind, Rect, Sec};
use crate::harbour::Paint;
use crate::harbour::kit::{Local, merge};
use crate::harbour::mesh::{ArtMesh, to_bevy, to_design};
use crate::harbour::props;
use bevy::math::Vec3;
use std::collections::BTreeMap;
use vetf_map_hullfall::fill;
use vetf_map_hullfall::geom::{Frame, Rise, Shape};
use vetf_map_hullfall::kit::{Piece, Role};
use vetf_sim::build_mode::{BlockoutPiece, BlockoutShape};

/// Pieces grouped by frame (in the order met).
pub fn by_frame<'a>(pieces: &[&'a Piece]) -> Vec<(Frame, Vec<&'a Piece>)> {
    let mut out: Vec<(Frame, Vec<&'a Piece>)> = Vec::new();
    let mut index: BTreeMap<(i64, i64, i64), Vec<usize>> = BTreeMap::new();
    for p in pieces {
        let key = (
            (p.frame.o.x * 10.0).round() as i64,
            (p.frame.o.y * 10.0).round() as i64,
            (p.frame.o.z * 10.0).round() as i64,
        );
        let slot = index.entry(key).or_default();
        if let Some(&i) = slot.iter().find(|&&i| same_frame(&out[i].0, &p.frame)) {
            out[i].1.push(p);
        } else {
            slot.push(out.len());
            out.push((p.frame, vec![p]));
        }
    }
    out
}

/// A plain section for the machinery dressing off the wreck.
fn plain_sec() -> Sec {
    Sec { kind: Kind::Hold, broken: (false, false), z_lo: -10.0, ..hull::bow_sec() }
}

/// What a group of pieces in one frame is.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Cabin {
    /// The floor's half extents and the walls' top.
    hw: f32,
    hd: f32,
    h: f32,
    /// Its colours: the shutters and door, the roof.
    accent: Paint,
    roof: Paint,
    /// A home (a chimney), a site office (steel), a timber post.
    home: bool,
    steel: bool,
}

/// Whether a piece is part of the wall of a cabin `2 hw` x `2 hd` (`places::cabin`: 0.25 m thick, on the floor's
/// edge), and its thin axis.
fn wall_axis(p: &Piece, hw: f32, hd: f32) -> Option<usize> {
    if !matches!(p.role, Role::Timber | Role::SiteCabin) {
        return None;
    }
    let (lo, hi) = box_of(&p.shape)?;
    let near = |a: f32, b: f32| (a - b).abs() < 0.01;
    if near(hi.y - lo.y, 0.25) && (near(lo.y, -hd) || near(hi.y, hd)) && lo.z > 0.1 {
        Some(1)
    } else if near(hi.x - lo.x, 0.25) && (near(lo.x, -hw) || near(hi.x, hw)) && lo.z > 0.1 {
        Some(0)
    } else {
        None
    }
}

/// Finds a cabin built by `places::cabin` in the group: its floor and its roof.
fn cabin_of(ps: &[&Piece]) -> Option<Cabin> {
    let floor = ps.iter().find_map(|p| match (p.role, p.shape) {
        (Role::Floor, Shape::Box { lo, hi }) if (lo.z + 0.8).abs() < 0.01 && (hi.z - 0.2).abs() < 0.01 => {
            Some((lo, hi))
        }
        _ => None,
    })?;
    let (lo, hi) = floor;
    let (hw, hd) = ((hi.x - lo.x) * 0.5, (hi.y - lo.y) * 0.5);
    let walls: Vec<(Vec3, Vec3, Role)> = ps
        .iter()
        .filter_map(|p| wall_axis(p, hw, hd).map(|_| (p.shape.bounds().0, p.shape.bounds().1, p.role)))
        .collect();
    let h = walls.iter().map(|(_, b, _)| b.z).fold(0.0, f32::max);
    if h < 2.0 {
        return None;
    }
    let steel = walls.iter().any(|(_, _, r)| *r == Role::SiteCabin);
    let r = h3(lo.x + ps[0].frame.o.x, lo.y + ps[0].frame.o.y, 401);
    let accents = [Paint::SignTeal, Paint::SignCoral, Paint::Door, Paint::RoofTeal, Paint::Olive];
    let roofs = [Paint::RoofTerracotta, Paint::RoofTeal, Paint::Roof, Paint::OliveDark];
    let size = hi - lo;
    Some(Cabin {
        hw: size.x * 0.5,
        hd: size.y * 0.5,
        h,
        accent: accents[(r * 97.0) as usize % accents.len()],
        roof: if steel { Paint::Roof } else { roofs[(r * 53.0) as usize % roofs.len()] },
        home: !steel && (size.x - 8.0).abs() < 0.1 && (size.y - 6.0).abs() < 0.1,
        steel,
    })
}

/// Dresses one group of pieces in a frame (not a hull section's). Returns its art in the design frame, each part
/// with a point to file it under.
pub fn place(frame: &Frame, ps: &[&Piece]) -> Vec<(Vec3, ArtMesh)> {
    let cabin = cabin_of(ps);
    let mut w = ArtMesh::default();
    // the walls of a cabin, grouped by their thin axis and place
    let mut walls: BTreeMap<(usize, i32, i32), Vec<(Vec3, Vec3, Role)>> = BTreeMap::new();
    let mut rest: Vec<&Piece> = Vec::new();
    for p in ps {
        if let (Some(c), Some((lo, hi))) = (cabin, box_of(&p.shape))
            && let Some(k) = wall_axis(p, c.hw, c.hd)
        {
            walls
                .entry((k, (lo[k] * 100.0).round() as i32, (hi[k] * 100.0).round() as i32))
                .or_default()
                .push((lo, hi, p.role));
            continue;
        }
        rest.push(p);
    }
    let mut out = Vec::new();
    if let Some(c) = cabin {
        for ((k, _, _), pieces) in &walls {
            cabin_wall(&mut w, &c, *k, pieces);
        }
        cabin_extras(&mut w, &c);
        let mut m = ArtMesh::default();
        bake(&mut m, w, frame);
        out.push((frame.o, m));
    }
    // every other piece on its own, filed by its own middle (the forest's trunks share one frame)
    for p in rest {
        let mut w = ArtMesh::default();
        piece(&mut w, p, cabin.as_ref());
        let (lo, hi) = p.shape.bounds();
        let mut m = ArtMesh::default();
        bake(&mut m, w, frame);
        out.push((frame.p((lo + hi) * 0.5), m));
    }
    out
}

// ---------------------------------------------------------------------------------------------- cabins

/// One cabin wall (its pieces round the openings): planks outside, boarding inside, the openings framed.
fn cabin_wall(w: &mut ArtMesh, c: &Cabin, k: usize, pieces: &[(Vec3, Vec3, Role)]) {
    let (lo0, hi0) = (pieces[0].0, pieces[0].1);
    let mid = (lo0[k] + hi0[k]) * 0.5;
    // which way is out: away from the cabin's middle
    let out = if mid >= 0.0 { 1.0 } else { -1.0 };
    let rects: Vec<Rect> = pieces
        .iter()
        .map(|(lo, hi, _)| {
            let f = Face::of(*lo, *hi, k, 1.0);
            Rect { u0: f.u0, u1: f.u1, v0: f.v0, v1: f.v1 }
        })
        .collect();
    let holes = hull::gaps(&rects, true);
    for ((lo, hi, _), r) in pieces.iter().zip(&rects) {
        let base = if c.steel { Paint::BoxFrame(4) } else { Paint::WoodDark };
        w.cuboid(base, *lo, *hi);
        for sign in [-1.0, 1.0] {
            let f = Face { u0: r.u0, u1: r.u1, v0: r.v0, v1: r.v1, ..Face::of(*lo, *hi, k, sign) };
            if sign == out {
                if c.steel {
                    // cream panels between ribs
                    f.bx(w, Paint::Box(4), f.u0, f.v0, f.u1, f.v1, 0.0, 0.02);
                    let n0 = (f.u0 / 0.6).ceil() as i32;
                    let n1 = (f.u1 / 0.6).floor() as i32;
                    for n in n0..=n1 {
                        let u = n as f32 * 0.6;
                        if u - 0.04 > f.u0 && u + 0.04 < f.u1 {
                            f.bx(w, Paint::BoxGroove(4), u - 0.04, f.v0, u + 0.04, f.v1, 0.02, 0.05);
                        }
                    }
                } else {
                    // weatherboards: courses 0.28 high, each a little proud, the dark gap between them
                    let course = 0.28;
                    let mut v = 0.2;
                    let mut row = 0;
                    while v < f.v1 - 0.01 {
                        let (a, b) = (v.max(f.v0), (v + course - 0.035).min(f.v1));
                        if b - a > 0.02 {
                            let tone = h3(row as f32 + mid, c.hw + f.u0, 411);
                            let paint = if tone < 0.18 { Paint::Bark } else { Paint::Wood };
                            f.bx(w, paint, f.u0, a, f.u1, b, 0.0, 0.03);
                        }
                        v += course;
                        row += 1;
                    }
                }
            } else {
                // inside: boarded, a skirting board
                let paint = if c.steel { Paint::Wrap } else { Paint::Bark };
                f.bx(w, paint, f.u0, f.v0, f.u1, f.v1, 0.0, 0.02);
                if f.v0 < 0.3 {
                    f.bx(w, Paint::WoodDark, f.u0, 0.2, f.u1, 0.34, 0.02, 0.05);
                }
            }
        }
    }
    for r in &holes {
        let is_door = (r.v0 - 0.2).abs() < 0.1;
        let f_out = Face { u0: r.u0, u1: r.u1, v0: r.v0, v1: r.v1, ..Face::of(lo0, hi0, k, out) };
        let f_in = Face { u0: r.u0, u1: r.u1, v0: r.v0, v1: r.v1, ..Face::of(lo0, hi0, k, -out) };
        let e = 0.12;
        let trim = if c.steel { Paint::SteelDark } else { Paint::Trim };
        for f in [&f_out, &f_in] {
            f.bx(w, trim, r.u0 - e, r.v0 - if is_door { 0.0 } else { e }, r.u0, r.v1 + e, 0.0, 0.06);
            f.bx(w, trim, r.u1, r.v0 - if is_door { 0.0 } else { e }, r.u1 + e, r.v1 + e, 0.0, 0.06);
            f.bx(w, trim, r.u0, r.v1, r.u1, r.v1 + e, 0.0, 0.06);
        }
        let midf = Face { plane: (lo0[k] + hi0[k]) * 0.5, ..f_out };
        if is_door {
            // the leaf, swung open into the room against the wall
            let hinge = f_in.p(r.u0 + 0.04, r.v0 + 0.02, 0.0);
            let into = f_in.n();
            let leaf = r.w() - 0.08;
            let (a, b) = (hinge + into * 0.02, hinge + into * (leaf + 0.02) + f_in.du() * 0.06);
            let top = Vec3::Z * (r.h() - 0.05);
            w.cuboid(c.accent, a.min(b).min(a + top), a.max(b).max(a + top));
            // the knob
            let kp = hinge + into * (leaf - 0.1) + Vec3::Z * 1.0 + f_in.du() * 0.08;
            w.cuboid(Paint::Brass, kp - Vec3::splat(0.03), kp + Vec3::splat(0.03));
            // the sill
            f_out.bx(w, Paint::WoodDark, r.u0, r.v0 - 0.05, r.u1, r.v0 + 0.02, 0.0, 0.25);
        } else {
            // a sill, a pane and its cross
            f_out.bx(w, trim, r.u0 - e - 0.05, r.v0 - e - 0.06, r.u1 + e + 0.05, r.v0 - e, 0.0, 0.14);
            midf.bx(w, Paint::GlassClear, r.u0 + 0.005, r.v0 + 0.005, r.u1 - 0.005, r.v1 - 0.005, -0.01, 0.01);
            let (um, vm) = ((r.u0 + r.u1) * 0.5, (r.v0 + r.v1) * 0.5);
            midf.bx(w, Paint::WindowFrame, um - 0.03, r.v0 + 0.011, um + 0.03, r.v1 - 0.011, -0.04, 0.04);
            midf.bx(w, Paint::WindowFrame, r.u0 + 0.011, vm - 0.03, r.u1 - 0.011, vm + 0.03, -0.04, 0.04);
            // shutters on the timber cabins
            if !c.steel {
                let sw = r.w() * 0.5;
                for (a, b) in [(r.u0 - e - sw, r.u0 - e), (r.u1 + e, r.u1 + e + sw)] {
                    if f_out.covers(a, r.v0, -10.0) {
                        f_out.bx(w, c.accent, a, r.v0 - 0.05, b, r.v1 + 0.05, 0.03, 0.08);
                        for v in [r.v0 + 0.25, r.v1 - 0.25] {
                            f_out.bx(w, Paint::WoodDark, a + 0.05, v - 0.04, b - 0.05, v + 0.04, 0.08, 0.1);
                        }
                    }
                }
            }
        }
    }
}

/// A cabin's corner posts, porch and canopy, its step, its chimney.
fn cabin_extras(w: &mut ArtMesh, c: &Cabin) {
    let (hw, hd, h) = (c.hw, c.hd, c.h);
    if c.steel {
        // a steel step at the door
        let l = Local::flat(Vec3::new(-0.8, -hd - 0.9, -0.4), Vec3::new(0.8, -hd - 0.02, 0.18), Some(true));
        l.cuboid(w, Paint::SteelDark, 0.0, 0.0, -0.4, 1.6, 0.88, 0.1);
        l.cuboid(w, Paint::LineYellow, 0.0, 0.0, 0.1, 1.6, 0.06, 0.12);
        return;
    }
    // corner posts
    for (x, y) in [(-hw, -hd), (hw, -hd), (-hw, hd), (hw, hd)] {
        let (sx, sy) = (x.signum(), y.signum());
        let a = Vec3::new(x - 0.04 * sx, y - 0.04 * sy, 0.0);
        let b = Vec3::new(x + 0.1 * sx, y + 0.1 * sy, h);
        w.cuboid(Paint::WoodDark, a.min(b), a.max(b));
    }
    // a stone footing round the floor's edge
    for (a, b) in [
        (Vec3::new(-hw - 0.06, -hd - 0.06, -0.28), Vec3::new(hw + 0.06, -hd + 0.2, 0.14)),
        (Vec3::new(-hw - 0.06, hd - 0.2, -0.28), Vec3::new(hw + 0.06, hd + 0.06, 0.14)),
        (Vec3::new(-hw - 0.06, -hd + 0.2, -0.28), Vec3::new(-hw + 0.2, hd - 0.2, 0.14)),
        (Vec3::new(hw - 0.2, -hd + 0.2, -0.28), Vec3::new(hw + 0.06, hd - 0.2, 0.14)),
    ] {
        w.cuboid(Paint::Plinth, a, b);
    }
    // the porch at the door (front, -y): a deck a step down, two posts, a canopy under the roof's edge
    let pw = 2.2_f32.min(hw - 0.5);
    let y0 = -hd - 1.6;
    w.cuboid(Paint::Wood, Vec3::new(-pw, y0, -0.3), Vec3::new(pw, -hd - 0.06, 0.12));
    for i in 0..8 {
        let y = y0 + 0.2 * i as f32 + 0.17;
        if y + 0.03 < -hd - 0.06 {
            w.cuboid(Paint::WoodDark, Vec3::new(-pw + 0.02, y, 0.12), Vec3::new(pw - 0.02, y + 0.025, 0.125));
        }
    }
    w.cuboid(Paint::WoodDark, Vec3::new(-0.7, y0 - 0.45, -0.3), Vec3::new(0.7, y0, -0.02));
    for x in [-pw + 0.1, pw - 0.1] {
        w.cuboid(Paint::WoodDark, Vec3::new(x - 0.07, y0 + 0.05, 0.12), Vec3::new(x + 0.07, y0 + 0.19, h - 0.32));
        // a rail between the post and the wall
        let side = if x < 0.0 { -1.0 } else { 1.0 };
        let xa = x - side * 0.04;
        w.cuboid(Paint::WoodDark, Vec3::new(xa - 0.03, y0 + 0.19, 0.9), Vec3::new(xa + 0.03, -hd - 0.06, 0.98));
    }
    let canopy = (Vec3::new(-pw - 0.15, y0 - 0.2, h - 0.32), Vec3::new(pw + 0.15, -hd - 0.31, h - 0.16));
    w.cuboid(c.roof, canopy.0, canopy.1);
    w.cuboid(Paint::Trim, Vec3::new(-pw - 0.18, y0 - 0.24, h - 0.36), Vec3::new(pw + 0.18, y0 - 0.18, h - 0.14));
    if c.home {
        // a stone chimney through the roof at the back
        let (x, y) = (hw * 0.45, hd * 0.35);
        w.cuboid(Paint::Rock, Vec3::new(x - 0.4, y - 0.4, h + 0.3), Vec3::new(x + 0.4, y + 0.4, h + 1.5));
        w.cuboid(Paint::SteelDark, Vec3::new(x - 0.47, y - 0.47, h + 1.5), Vec3::new(x + 0.47, y + 0.47, h + 1.62));
        w.cuboid(Paint::Rock, Vec3::new(x - 0.47, y - 0.47, h + 0.3), Vec3::new(x + 0.47, y + 0.47, h + 0.45));
    }
    // a rain barrel by a back corner
    let b = Vec3::new(hw + 0.55, hd - 0.7, 0.0);
    w.prism(Paint::WoodDark, b - Vec3::Z * 0.2, b + Vec3::Z * 0.95, 0.4, 10);
    w.prism(Paint::SteelDark, b + Vec3::Z * 0.25, b + Vec3::Z * 0.32, 0.42, 10);
    w.prism(Paint::SteelDark, b + Vec3::Z * 0.7, b + Vec3::Z * 0.77, 0.42, 10);
}

/// A flat roof slab: its paint, a fascia round the edge, standing seams across it, a gutter on the low side.
fn roof(w: &mut ArtMesh, lo: Vec3, hi: Vec3, paint: Paint) {
    w.cuboid(paint, lo, hi);
    let s = hi - lo;
    if s.z > 1.0 {
        return;
    }
    let along_x = s.x >= s.y;
    let top = Face::of(lo, hi, 2, 1.0);
    // seams across the short span, every 0.6 m
    let (a0, a1) = if along_x { (lo.x, hi.x) } else { (lo.y, hi.y) };
    let n = ((a1 - a0) / 0.6).floor() as i32;
    for i in 1..n {
        let a = a0 + (a1 - a0) * i as f32 / n as f32;
        if along_x {
            top.bx(w, paint, a - 0.025, lo.y + 0.05, a + 0.025, hi.y - 0.05, 0.0, 0.05);
        } else {
            top.bx(w, paint, lo.x + 0.05, a - 0.025, hi.x - 0.05, a + 0.025, 0.0, 0.05);
        }
    }
    // the fascia
    for k in [0usize, 1] {
        for sign in [-1.0, 1.0] {
            let f = Face::of(lo, hi, k, sign);
            f.bx(w, Paint::Trim, f.u0 - 0.05, lo.z - 0.06, f.u1 + 0.05, hi.z + 0.03, 0.0, 0.05);
        }
    }
    // a gutter along the front (-y) and its down pipe
    let g = Face::of(lo, hi, 1, -1.0);
    g.bx(w, Paint::Steel, g.u0 + 0.02, lo.z - 0.12, g.u1 - 0.02, lo.z + 0.035, 0.05, 0.2);
    if hi.z > 2.0 {
        let u = g.u0 + 0.3;
        g.bx(w, Paint::Steel, u - 0.05, 0.0, u + 0.05, lo.z - 0.12, 0.12, 0.2);
    }
}

// ---------------------------------------------------------------------------------------------- the pieces

/// One piece (not a cabin wall) in its frame's local coordinates.
fn piece(w: &mut ArtMesh, p: &Piece, cabin: Option<&Cabin>) {
    let draw_plain = |w: &mut ArtMesh| {
        super::kit::draw(w, super::kit::paint(p.role).unwrap_or(Paint::Steel), &Frame::WORLD, &p.shape);
        super::kit::details(w, &vetf_map_hullfall::geom::Solid { frame: Frame::WORLD, ..*p });
    };
    match (p.role, p.shape) {
        (Role::Roof, Shape::Box { lo, hi }) => {
            let paint = cabin.map(|c| c.roof).unwrap_or(Paint::Roof);
            roof(w, lo, hi, paint);
        }
        (Role::Roof, Shape::Wedge { lo, hi, rise }) => {
            let paint = cabin.map(|c| c.roof).unwrap_or(Paint::RoofTerracotta);
            super::kit::draw(w, paint, &Frame::WORLD, &p.shape);
            // the ridge cap on the high edge and a barge board on each gable end
            let r = rise_dir(rise);
            let ridge = if r.y > 0.5 {
                hi.y
            } else if r.y < -0.5 {
                lo.y
            } else if r.x > 0.5 {
                hi.x
            } else {
                lo.x
            };
            if r.y.abs() > 0.5 {
                w.cuboid(
                    Paint::WoodDark,
                    Vec3::new(lo.x - 0.05, ridge - 0.12, hi.z - 0.04),
                    Vec3::new(hi.x + 0.05, ridge + 0.12, hi.z + 0.1),
                );
            } else {
                w.cuboid(
                    Paint::WoodDark,
                    Vec3::new(ridge - 0.12, lo.y - 0.05, hi.z - 0.04),
                    Vec3::new(ridge + 0.12, hi.y + 0.05, hi.z + 0.1),
                );
            }
        }
        (Role::Floor, Shape::Box { lo, hi }) => floor(w, lo, hi),
        (Role::Concrete, Shape::Box { lo, hi }) => concrete(w, lo, hi),
        (Role::Stair, Shape::Slab { lo, hi, rise, thick }) => {
            crate::harbour::kit::stair(w, Vec3::new(lo.x, lo.y, lo.z + thick), hi, Some(rise_dir(rise)))
        }
        (Role::Scaffold, Shape::Slab { lo, hi, rise, thick }) => {
            crate::harbour::kit::stair(w, Vec3::new(lo.x, lo.y, lo.z + thick), hi, Some(rise_dir(rise)))
        }
        (Role::Timber, Shape::Slab { lo, hi, rise, thick }) => wood_stair(w, lo, hi, rise_dir(rise), thick),
        (Role::Timber, Shape::Box { lo, hi }) => timber(w, lo, hi, cabin.is_some()),
        (Role::SiteCabin, Shape::Box { lo, hi }) => fit_prop(w, "site_cabin", lo, hi),
        (Role::Machinery, Shape::Box { lo, hi }) => machinery(w, lo, hi, cabin.is_some()),
        (Role::Vehicle, Shape::Box { lo, hi }) => truck(w, lo, hi),
        (Role::Lattice, Shape::Box { lo, hi }) => lattice(w, lo, hi),
        (Role::Dish, Shape::Box { lo, hi }) => dish(w, lo, hi),
        (Role::BridgeDeck, Shape::Box { lo, hi }) => bridge_deck(w, lo, hi),
        (Role::Rail, Shape::Box { lo, hi }) => rail(w, lo, hi),
        (Role::Plate, Shape::Box { lo, hi }) => hull_plate(w, lo, hi, true),
        (Role::Hull, Shape::Box { lo, hi }) => lifeboat(w, lo, hi),
        (Role::Pod, Shape::Box { lo, hi }) => hull::pod(w, lo, hi),
        (Role::Logs, Shape::Box { .. }) => {
            draw_plain(w);
        }
        _ => draw_plain(w),
    }
}

fn rise_dir(rise: Rise) -> Vec3 {
    match rise {
        Rise::PosX => Vec3::X,
        Rise::NegX => Vec3::NEG_X,
        Rise::PosY => Vec3::Y,
        Rise::NegY => Vec3::NEG_Y,
    }
}

/// A board floor (a cabin's, a porch's, a partition standing on end).
fn floor(w: &mut ArtMesh, lo: Vec3, hi: Vec3) {
    let s = hi - lo;
    if s.z > 1.5 {
        // a partition: boards on both faces
        w.cuboid(Paint::WoodDark, lo, hi);
        if let Some(k) = hull::thin_axis(lo, hi) {
            for sign in [-1.0, 1.0] {
                let f = Face::of(lo, hi, k, sign);
                let n = ((f.u1 - f.u0) / 0.3).floor().max(1.0) as i32;
                for i in 0..n {
                    let a = f.u0 + (f.u1 - f.u0) * i as f32 / n as f32;
                    let b = f.u0 + (f.u1 - f.u0) * (i + 1) as f32 / n as f32 - 0.02;
                    f.bx(w, Paint::Bark, a, f.v0, b, f.v1, 0.0, 0.02);
                }
            }
        }
        return;
    }
    // the footing, the boards on top
    w.cuboid(Paint::Plinth, lo, Vec3::new(hi.x, hi.y, hi.z - 0.04));
    let along_x = s.x >= s.y;
    let (a0, a1) = if along_x { (lo.y, hi.y) } else { (lo.x, hi.x) };
    let n = ((a1 - a0) / 0.22).floor().max(1.0) as i32;
    for i in 0..n {
        let a = a0 + (a1 - a0) * i as f32 / n as f32;
        let b = a0 + (a1 - a0) * (i + 1) as f32 / n as f32 - 0.015;
        let paint = if h3(a, lo.x + lo.y, 421) < 0.2 { Paint::WoodDark } else { Paint::Wood };
        if along_x {
            w.cuboid(paint, Vec3::new(lo.x, a, hi.z - 0.04), Vec3::new(hi.x, b, hi.z));
        } else {
            w.cuboid(paint, Vec3::new(a, lo.y, hi.z - 0.04), Vec3::new(b, hi.y, hi.z));
        }
    }
    w.cuboid(
        Paint::WoodDark,
        Vec3::new(lo.x + 0.01, lo.y + 0.01, hi.z - 0.05),
        Vec3::new(hi.x - 0.01, hi.y - 0.01, hi.z - 0.035),
    );
}

/// A concrete pad or plinth: joints on a 4 m grid, a kerb round its edge.
fn concrete(w: &mut ArtMesh, lo: Vec3, hi: Vec3) {
    w.cuboid(Paint::Concrete, lo, hi);
    let top = Face::of(lo, hi, 2, 1.0);
    for k in [0usize, 1] {
        let (a0, a1) = (lo[k], hi[k]);
        let n = ((a1 - a0) / 4.0).round().max(1.0) as i32;
        for i in 1..n {
            let a = a0 + (a1 - a0) * i as f32 / n as f32;
            if k == 0 {
                top.bx(w, Paint::Joint, a - 0.02, lo.y, a + 0.02, hi.y, 0.0, 0.006);
            } else {
                top.bx(w, Paint::Joint, lo.x, a - 0.02, hi.x, a + 0.02, 0.0, 0.006);
            }
        }
    }
    // stains
    for i in 0..3 {
        let (u, v) = (h3(lo.x, i as f32, 431), h3(lo.y, i as f32, 433));
        let (cx, cy) = (lo.x + (hi.x - lo.x) * (0.2 + 0.6 * u), lo.y + (hi.y - lo.y) * (0.2 + 0.6 * v));
        let r = 0.6 + 0.8 * h3(u, v, 435);
        w.prism(Paint::AsphaltPatch, Vec3::new(cx, cy, hi.z - 0.002), Vec3::new(cx, cy, hi.z + 0.003), r, 7);
    }
}

/// A wooden stair in its slab: two stringers on the slope, treads, posts and a hand rail on both sides.
fn wood_stair(w: &mut ArtMesh, lo: Vec3, hi: Vec3, rise: Vec3, thick: f32) {
    let a = Vec3::new(lo.x, lo.y, lo.z + thick);
    let along_x = rise.x.abs() > 0.5;
    let mut l = Local::flat(a, hi, Some(along_x));
    l.flip = (along_x && rise.x < 0.0) || (!along_x && rise.y < 0.0);
    let (run, wid, h) = (l.len, l.wid, hi.z - a.z);
    let slope = |s: f32| a.z + h * s / run;
    for t in [0.06, wid - 0.06] {
        for dz in [0.08, 0.2, 0.3] {
            l.bar(w, Paint::WoodDark, (0.05, t, slope(0.05) - dz), (run - 0.02, t, slope(run - 0.02) - dz), 0.1);
        }
    }
    let n = (h / 0.2).ceil().max(1.0) as usize;
    let tread = run / n as f32;
    for k in 0..n {
        let (s0, s1) = (tread * k as f32 + 0.02, tread * (k + 1) as f32 - 0.02);
        let tz = slope(tread * (k as f32 + 0.5)).max(a.z + 0.05);
        l.cuboid(w, Paint::Wood, s0, 0.11, tz - 0.05, s1, wid - 0.11, tz);
    }
    for t in [0.06, wid - 0.06] {
        for s in [0.15, run * 0.5, run - 0.1] {
            l.bar(w, Paint::WoodDark, (s, t, slope(s) - 0.1), (s, t, slope(s) + 1.0), 0.08);
        }
        l.bar(w, Paint::Wood, (0.15, t, slope(0.15) + 1.0), (run - 0.1, t, slope(run - 0.1) + 1.0), 0.07);
    }
}

/// A timber box: in a cabin, furniture by its size; outside, a post, a beam, a deck or a tank.
fn timber(w: &mut ArtMesh, lo: Vec3, hi: Vec3, in_cabin: bool) {
    let s = hi - lo;
    let along_x = s.x >= s.y;
    let l = Local::of(lo, hi, Some(along_x));
    let (len, wid, h) = (l.len, l.wid, s.z);
    if in_cabin && h < 2.0 {
        if h < 0.6 && len > 1.9 && wid > 1.0 {
            // a bed: frame, mattress, blanket, pillow
            l.cuboid(w, Paint::WoodDark, 0.0, 0.0, 0.0, len, wid, h * 0.5);
            l.cuboid(w, Paint::WoodDark, 0.0, 0.0, 0.0, 0.08, wid, h + 0.35);
            l.cuboid(w, Paint::Wrap, 0.08, 0.04, h * 0.5, len - 0.04, wid - 0.04, h - 0.06);
            l.cuboid(w, Paint::SignCoral, len * 0.35, 0.02, h * 0.5 + 0.05, len - 0.02, wid - 0.02, h);
            l.cuboid(w, Paint::CabWhite, 0.15, wid * 0.2, h - 0.06, 0.6, wid * 0.8, h + 0.08);
            return;
        }
        if h < 0.9 && len < 1.8 {
            // a table or desk: a top on four legs, things on it
            l.cuboid(w, Paint::Wood, 0.0, 0.0, h - 0.06, len, wid, h);
            for (sa, ta) in [(0.04, 0.04), (len - 0.1, 0.04), (0.04, wid - 0.1), (len - 0.1, wid - 0.1)] {
                l.cuboid(w, Paint::WoodDark, sa, ta, 0.0, sa + 0.06, ta + 0.06, h - 0.06);
            }
            l.cuboid(w, Paint::CabWhite, len * 0.15, wid * 0.2, h, len * 0.45, wid * 0.6, h + 0.01);
            let c = l.p(len * 0.7, wid * 0.5, 0.0);
            w.prism(Paint::SignTeal, Vec3::new(c.x, c.y, lo.z + h), Vec3::new(c.x, c.y, lo.z + h + 0.12), 0.05, 6);
            return;
        }
        if h > 1.5 {
            // shelves of goods
            l.cuboid(w, Paint::WoodDark, 0.0, 0.0, 0.0, 0.06, wid, h);
            l.cuboid(w, Paint::WoodDark, len - 0.06, 0.0, 0.0, len, wid, h);
            l.cuboid(w, Paint::Wood, 0.06, wid - 0.04, 0.0, len - 0.06, wid, h);
            for (i, z) in [0.05, 0.6, 1.15, h - 0.05].iter().enumerate() {
                l.cuboid(w, Paint::Wood, 0.06, 0.0, *z - 0.04, len - 0.06, wid - 0.04, *z);
                if i < 3 {
                    let mut s = 0.15;
                    let mut j = 0;
                    while s < len - 0.4 {
                        let bw = 0.25 + 0.35 * h3(s, *z, 441 + j);
                        let bh = 0.2 + 0.25 * h3(s, *z, 443 + j);
                        let paint =
                            [Paint::Cardboard, Paint::SignCoral, Paint::Door, Paint::LineYellow, Paint::CabWhite]
                                [(h3(s, *z + 1.0, 447) * 5.0) as usize % 5];
                        l.cuboid(w, paint, s, 0.06, *z, (s + bw).min(len - 0.1), wid - 0.1, *z + bh);
                        s += bw + 0.08;
                        j += 1;
                    }
                }
            }
            return;
        }
        // a counter: a panelled front, a top, a till
        l.cuboid(w, Paint::WoodDark, 0.0, 0.0, 0.0, len, wid, h - 0.05);
        l.cuboid(w, Paint::Wood, -0.03, -0.03, h - 0.05, len + 0.03, wid + 0.03, h);
        let n = (len / 0.6).floor().max(1.0) as usize;
        for i in 0..n {
            let s0 = len * i as f32 / n as f32 + 0.06;
            let s1 = len * (i + 1) as f32 / n as f32 - 0.06;
            l.cuboid(w, Paint::Wood, s0, -0.02, 0.1, s1, 0.0, h - 0.15);
        }
        l.cuboid(w, Paint::SteelDark, len * 0.6, wid * 0.25, h, len * 0.85, wid * 0.75, h + 0.18);
        return;
    }
    if h > 2.0 && len < 0.8 {
        // a post (a water tower's leg, the sawmill's, the lookout cab's): bracing at its top end
        l.cuboid(w, Paint::Wood, 0.0, 0.0, 0.0, len, wid, h);
        l.cuboid(w, Paint::WoodDark, -0.02, -0.02, 0.3, len + 0.02, wid + 0.02, 0.45);
        return;
    }
    if h > 3.0 && len > 4.0 && wid > 4.0 {
        // the water tower's tank: staves and hoops, a cap
        tank(w, lo, hi);
        return;
    }
    if h < 0.5 && len > 3.0 {
        // a deck: planks across, a rim joist, rails on the open sides
        w.cuboid(Paint::WoodDark, lo, hi);
        let n = (len / 0.2).floor().max(1.0) as usize;
        for i in 0..n {
            let s0 = len * i as f32 / n as f32;
            let s1 = len * (i + 1) as f32 / n as f32 - 0.02;
            l.cuboid(w, Paint::Wood, s0, 0.0, h - 0.04, s1, wid, h + 0.005);
        }
        // up in the air (the lookout's landings and platform): posts at its corners down into the ground
        if lo.z > 2.5 {
            for (s, t) in [(0.05, 0.05), (len - 0.3, 0.05), (0.05, wid - 0.3), (len - 0.3, wid - 0.3)] {
                l.cuboid(w, Paint::WoodDark, s, t, -lo.z - 2.0, s + 0.25, t + 0.25, 0.0);
            }
        }
        return;
    }
    // a bench, a block, a beam: wood with darker ends
    l.cuboid(w, Paint::Wood, 0.0, 0.0, 0.0, len, wid, h);
    l.cuboid(w, Paint::WoodDark, -0.02, -0.02, 0.0, 0.06, wid + 0.02, h + 0.02);
    l.cuboid(w, Paint::WoodDark, len - 0.06, -0.02, 0.0, len + 0.02, wid + 0.02, h + 0.02);
}

/// A staved wooden tank on a timber deck, with steel hoops and a conical cap.
fn tank(w: &mut ArtMesh, lo: Vec3, hi: Vec3) {
    let c = (lo + hi) * 0.5;
    let r = (hi.x - lo.x).min(hi.y - lo.y) * 0.5;
    w.cuboid(Paint::WoodDark, lo, Vec3::new(hi.x, hi.y, lo.z + 0.3));
    let (z0, z1) = (lo.z + 0.3, hi.z);
    w.prism(Paint::Wood, Vec3::new(c.x, c.y, z0), Vec3::new(c.x, c.y, z1), r * 0.98, 16);
    for k in 0..16 {
        let a = std::f32::consts::TAU * (k as f32 + 0.5) / 16.0;
        let p = Vec3::new(c.x + a.cos() * r * 0.99, c.y + a.sin() * r * 0.99, 0.0);
        w.bar(Paint::WoodDark, Vec3::new(p.x, p.y, z0), Vec3::new(p.x, p.y, z1), 0.05);
    }
    for t in [0.2, 0.5, 0.8] {
        let z = z0 + (z1 - z0) * t;
        w.prism(Paint::SteelDark, Vec3::new(c.x, c.y, z), Vec3::new(c.x, c.y, z + 0.1), r * 1.0 + 0.03, 16);
    }
    w.frustum(Paint::RoofTerracotta, Vec3::new(c.x, c.y, z1), Vec3::new(c.x, c.y, z1 + 1.4), r * 1.05, 0.15, 16);
}

/// A machine off the wreck: a genset, a cable reel, a drum, the sawmill's saw bench and conveyor, a cot in a cabin.
fn machinery(w: &mut ArtMesh, lo: Vec3, hi: Vec3, in_cabin: bool) {
    let s = hi - lo;
    let (len, wid) = (s.x.max(s.y), s.x.min(s.y));
    if in_cabin && s.z < 1.0 {
        // a cot: a steel frame, a mattress, a blanket
        let along_x = s.x >= s.y;
        let l = Local::of(lo, hi, Some(along_x));
        for (sa, ta) in [(0.0, 0.0), (len - 0.05, 0.0), (0.0, wid - 0.05), (len - 0.05, wid - 0.05)] {
            l.cuboid(w, Paint::Steel, sa, ta, 0.0, sa + 0.05, ta + 0.05, s.z - 0.15);
        }
        l.cuboid(w, Paint::Steel, 0.0, 0.0, s.z - 0.2, len, wid, s.z - 0.15);
        l.cuboid(w, Paint::Wrap, 0.03, 0.03, s.z - 0.15, len - 0.03, wid - 0.03, s.z - 0.02);
        l.cuboid(w, Paint::Door, len * 0.4, 0.0, s.z - 0.1, len, wid, s.z);
        return;
    }
    if (len - 3.2).abs() < 0.4 && (wid - 1.4).abs() < 0.3 {
        return fit_prop(w, "genset", lo, hi);
    }
    if (len - 2.0).abs() < 0.2 && (wid - 2.0).abs() < 0.2 && s.z < 2.2 {
        return fit_prop(w, "cable_reel", lo, hi);
    }
    if len < 0.9 {
        // a fuel drum
        let c = (lo + hi) * 0.5;
        let paint = if h3(lo.x, lo.y, 451) < 0.5 { Paint::SignCoral } else { Paint::Door };
        w.prism(paint, Vec3::new(c.x, c.y, lo.z), Vec3::new(c.x, c.y, hi.z - 0.02), wid * 0.48, 10);
        for z in [0.3, 0.65] {
            w.prism(
                Paint::SteelDark,
                Vec3::new(c.x, c.y, lo.z + s.z * z),
                Vec3::new(c.x, c.y, lo.z + s.z * z + 0.05),
                wid * 0.5,
                10,
            );
        }
        w.prism(Paint::SteelDark, Vec3::new(c.x, c.y, hi.z - 0.02), Vec3::new(c.x, c.y, hi.z), wid * 0.4, 10);
        return;
    }
    if len > 8.0 && s.z < 1.2 {
        return saw_bench(w, lo, hi);
    }
    if len > 8.0 {
        return conveyor(w, lo, hi);
    }
    hull::machine(w, &plain_sec(), lo, hi)
}

/// The sawmill's bench: a steel table on legs, roller beds either side, the big blade standing through it.
fn saw_bench(w: &mut ArtMesh, lo: Vec3, hi: Vec3) {
    let s = hi - lo;
    let l = Local::of(lo, hi, Some(s.x >= s.y));
    let (len, wid, h) = (l.len, l.wid, s.z);
    l.cuboid(w, Paint::Steel, 0.0, 0.0, h - 0.12, len, wid, h);
    let n = (len / 2.0).round().max(1.0) as usize;
    for i in 0..=n {
        let sx = (len * i as f32 / n as f32).clamp(0.0, len - 0.12);
        for t in [0.0, wid - 0.12] {
            l.cuboid(w, Paint::SteelDark, sx, t, 0.0, sx + 0.12, t + 0.12, h - 0.12);
        }
        l.cuboid(w, Paint::SteelDark, sx, 0.0, 0.25, sx + 0.12, wid, 0.35);
    }
    // rollers along the bed
    let m = (len / 0.5).floor() as usize;
    for i in 1..m {
        let sx = len * i as f32 / m as f32;
        if (sx - len * 0.5).abs() < 0.8 {
            continue;
        }
        l.drum(w, Paint::SteelDark, sx, h + 0.02, 0.15, wid - 0.15, 0.07, 6);
    }
    // the blade, its guard, a log on the bed
    let c = l.p(len * 0.5, wid * 0.5, h + 0.2);
    w.prism(Paint::Steel, c - l.p(0.0, 0.02, 0.0) + l.o, c + l.p(0.0, 0.02, 0.0) - l.o, 0.55, 16);
    l.cuboid(
        w,
        Paint::CraneYellow,
        len * 0.5 - 0.35,
        wid * 0.5 - 0.12,
        h + 0.55,
        len * 0.5 + 0.35,
        wid * 0.5 + 0.12,
        h + 0.8,
    );
    w.prism(Paint::Trunk, l.p(0.4, wid * 0.5, h + 0.3), l.p(len * 0.5 - 0.7, wid * 0.5, h + 0.3), 0.28, 8);
    l.cuboid(w, Paint::Wood, len * 0.5 + 0.7, wid * 0.3, h, len - 0.4, wid * 0.7, h + 0.18);
}

/// The log conveyor: a steel frame on legs, a belt with cleats, a log riding it.
fn conveyor(w: &mut ArtMesh, lo: Vec3, hi: Vec3) {
    let s = hi - lo;
    let l = Local::of(lo, hi, Some(s.x >= s.y));
    let (len, wid, h) = (l.len, l.wid, s.z);
    for t in [0.0, wid - 0.15] {
        l.cuboid(w, Paint::CraneYellow, 0.0, t, h - 0.45, len, t + 0.15, h - 0.1);
    }
    l.cuboid(w, Paint::Rubber, 0.0, 0.15, h - 0.2, len, wid - 0.15, h - 0.08);
    let m = (len / 0.8).floor() as usize;
    for i in 0..m {
        let sx = len * (i as f32 + 0.5) / m as f32;
        l.cuboid(w, Paint::SteelDark, sx - 0.04, 0.2, h - 0.08, sx + 0.04, wid - 0.2, h);
    }
    let n = (len / 3.0).round().max(1.0) as usize;
    for i in 0..=n {
        let sx = (len * i as f32 / n as f32).clamp(0.0, len - 0.15);
        for t in [0.05, wid - 0.2] {
            l.cuboid(w, Paint::SteelDark, sx, t, 0.0, sx + 0.15, t + 0.15, h - 0.45);
        }
        l.bar(w, Paint::SteelDark, (sx + 0.07, 0.12, 0.3), (sx + 0.07, wid - 0.12, h - 0.5), 0.06);
    }
    w.prism(Paint::Trunk, l.p(len * 0.2, wid * 0.5, h + 0.25), l.p(len * 0.6, wid * 0.5, h + 0.25), 0.3, 8);
}

/// A truck in its box: a cab at the front, a chassis, a fuel tank behind, wheels, lights.
fn truck(w: &mut ArtMesh, lo: Vec3, hi: Vec3) {
    let s = hi - lo;
    let l = Local::of(lo, hi, Some(s.x >= s.y));
    let (len, wid, h) = (l.len, l.wid, s.z);
    let ground = 0.3;
    let r = 0.5;
    // chassis and bumper
    l.cuboid(w, Paint::SteelDark, 0.3, 0.35, ground + 0.45, len - 0.1, wid - 0.35, ground + 0.75);
    l.cuboid(w, Paint::SteelDark, len - 0.12, 0.1, ground + 0.3, len, wid - 0.1, ground + 0.7);
    // the cab
    let c0 = len - 2.3;
    l.cuboid(w, Paint::SignCoral, c0, 0.05, ground + 0.75, len - 0.12, wid - 0.05, h - 0.05);
    l.cuboid(w, Paint::Glass, len - 0.13, 0.2, h - 1.0, len - 0.1, wid - 0.2, h - 0.3);
    for t in [0.03, wid - 0.06] {
        l.cuboid(w, Paint::Glass, len - 1.4, t, h - 0.95, len - 0.4, t + 0.03, h - 0.35);
    }
    l.cuboid(w, Paint::CabWhite, c0, 0.03, h - 0.1, len - 0.12, wid - 0.03, h);
    for t in [0.25, wid - 0.45] {
        l.cuboid(w, Paint::Lamp, len - 0.11, t, ground + 0.95, len - 0.08, t + 0.2, ground + 1.1);
    }
    l.cuboid(w, Paint::SteelDark, len - 0.11, wid * 0.3, ground + 0.8, len - 0.09, wid * 0.7, ground + 1.15);
    // the tank
    let t0 = 0.4;
    let t1 = c0 - 0.2;
    let tr = (wid * 0.5 - 0.1).min((h - ground - 0.85) * 0.5);
    let tz = ground + 0.8 + tr;
    w.prism(Paint::Steel, l.p(t0, wid * 0.5, tz), l.p(t1, wid * 0.5, tz), tr, 12);
    for k in 0..3 {
        let sx = t0 + (t1 - t0) * (0.2 + 0.3 * k as f32);
        w.prism(Paint::SteelDark, l.p(sx, wid * 0.5, tz), l.p(sx + 0.1, wid * 0.5, tz), tr + 0.03, 12);
    }
    l.cuboid(w, Paint::LineYellow, t0 + 0.6, wid * 0.5 - tr - 0.04, tz - 0.15, t1 - 0.6, wid * 0.5 - tr, tz + 0.15);
    l.cuboid(w, Paint::TailRed, 0.0, 0.2, ground + 0.6, 0.05, 0.4, ground + 0.75);
    l.cuboid(w, Paint::TailRed, 0.0, wid - 0.4, ground + 0.6, 0.05, wid - 0.2, ground + 0.75);
    // wheels
    for sx in [0.9, 2.1, len - 1.4] {
        for (ta, tb) in [(0.02, 0.38), (wid - 0.38, wid - 0.02)] {
            l.drum(w, Paint::Rubber, sx, ground + r - 0.1, ta, tb, r, 12);
            let (ha, hb) = if ta < 0.1 { (ta - 0.01, ta + 0.02) } else { (tb - 0.02, tb + 0.01) };
            l.drum(w, Paint::Steel, sx, ground + r - 0.1, ha, hb, r * 0.55, 8);
        }
    }
}

/// A lattice mast in its box: four legs, zigzag bracing on every face, a head (lamps on a light tower, an antenna on a
/// tall mast).
fn lattice(w: &mut ArtMesh, lo: Vec3, hi: Vec3) {
    let s = hi - lo;
    let h = s.z;
    let leg = (s.x.min(s.y) * 0.12).clamp(0.06, 0.14);
    let paint = Paint::CraneYellow;
    let corners = [(lo.x, lo.y), (hi.x - leg, lo.y), (hi.x - leg, hi.y - leg), (lo.x, hi.y - leg)];
    for (x, y) in corners {
        w.cuboid(paint, Vec3::new(x, y, lo.z), Vec3::new(x + leg, y + leg, hi.z));
    }
    let bay = (s.x.max(s.y) * 1.2).clamp(0.8, 1.6);
    let n = (h / bay).floor().max(1.0) as usize;
    for i in 0..4 {
        let (x0, y0) = corners[i];
        let (x1, y1) = corners[(i + 1) % 4];
        let a = Vec3::new(x0 + leg * 0.5, y0 + leg * 0.5, 0.0);
        let b = Vec3::new(x1 + leg * 0.5, y1 + leg * 0.5, 0.0);
        for k in 0..n {
            let (z0, z1) = (lo.z + bay * k as f32 + 0.3, lo.z + bay * (k + 1) as f32 + 0.3);
            if z1 > hi.z - 0.2 {
                break;
            }
            let (p, q) = if k % 2 == 0 { (a, b) } else { (b, a) };
            w.bar(paint, p + Vec3::Z * z0, q + Vec3::Z * z1, leg * 0.45);
            w.bar(paint, a + Vec3::Z * z1, b + Vec3::Z * z1, leg * 0.45);
        }
    }
    let c = (lo + hi) * 0.5;
    if h < 10.0 && s.x > 1.2 {
        // a light tower: a lamp bar of four heads, a box at its foot
        let top = hi.z;
        w.cuboid(
            Paint::SteelDark,
            Vec3::new(c.x - 1.0, c.y - 0.06, top - 0.3),
            Vec3::new(c.x + 1.0, c.y + 0.06, top - 0.18),
        );
        for k in 0..4 {
            let x = c.x - 0.8 + 0.53 * k as f32;
            w.cuboid(
                Paint::SteelDark,
                Vec3::new(x - 0.2, c.y - 0.2, top - 0.55),
                Vec3::new(x + 0.2, c.y + 0.12, top - 0.05),
            );
            w.cuboid(
                Paint::Lamp,
                Vec3::new(x - 0.16, c.y + 0.12, top - 0.5),
                Vec3::new(x + 0.16, c.y + 0.16, top - 0.1),
            );
        }
        w.cuboid(
            Paint::CraneYellow,
            Vec3::new(lo.x - 0.1, lo.y - 0.1, lo.z),
            Vec3::new(hi.x + 0.1, hi.y + 0.1, lo.z + 0.9),
        );
        w.cuboid(
            Paint::SteelDark,
            Vec3::new(lo.x - 0.12, lo.y + 0.3, lo.z + 0.3),
            Vec3::new(lo.x - 0.1, hi.y - 0.3, lo.z + 0.7),
        );
    } else if h > 10.0 {
        // an antenna and a red light
        w.bar(Paint::Steel, Vec3::new(c.x, c.y, hi.z), Vec3::new(c.x, c.y, hi.z + 3.0), 0.06);
        w.prism(Paint::EmergencyRed, Vec3::new(c.x, c.y, hi.z + 3.0), Vec3::new(c.x, c.y, hi.z + 3.2), 0.12, 6);
        for z in [hi.z - 2.0, hi.z - 4.0] {
            w.cuboid(
                Paint::CabWhite,
                Vec3::new(c.x - 0.15, lo.y - 0.35, z - 0.6),
                Vec3::new(c.x + 0.15, lo.y - 0.05, z + 0.6),
            );
        }
    }
}

/// A dish in its box (thin along local y): a shallow bowl facing -y, its rim, a feed on struts, a hub behind.
fn dish(w: &mut ArtMesh, lo: Vec3, hi: Vec3) {
    let c = (lo + hi) * 0.5;
    let r = (hi.x - lo.x).min(hi.z - lo.z) * 0.5;
    let (yb, yf) = (hi.y, lo.y);
    w.frustum(Paint::ShipWhite, Vec3::new(c.x, yb, c.z), Vec3::new(c.x, yf + 0.05, c.z), r * 0.45, r, 16);
    w.frustum(Paint::Steel, Vec3::new(c.x, yf + 0.05, c.z), Vec3::new(c.x, yf, c.z), r, r, 16);
    let feed = Vec3::new(c.x, yf - r * 0.6, c.z);
    w.prism(Paint::SteelDark, feed, feed + Vec3::Y * 0.3, 0.15, 8);
    for a in [0.0f32, 2.1, 4.2] {
        let rim = Vec3::new(c.x + a.cos() * r * 0.9, yf + 0.03, c.z + a.sin() * r * 0.9);
        w.bar(Paint::Steel, rim, feed, 0.05);
    }
    w.prism(Paint::SteelDark, Vec3::new(c.x, yb, c.z), Vec3::new(c.x, yb + 0.25, c.z), r * 0.3, 8);
}

/// A bridge's deck: planks across, the stringers under it.
fn bridge_deck(w: &mut ArtMesh, lo: Vec3, hi: Vec3) {
    let s = hi - lo;
    let along_x = s.x >= s.y;
    let l = Local::of(lo, hi, Some(along_x));
    let (len, wid, h) = (l.len, l.wid, s.z);
    l.cuboid(w, Paint::WoodDark, 0.0, 0.0, 0.0, len, wid, h - 0.06);
    let n = (len / 0.3).floor().max(1.0) as usize;
    for i in 0..n {
        let s0 = len * i as f32 / n as f32;
        let s1 = len * (i + 1) as f32 / n as f32 - 0.03;
        let paint = if h3(s0, lo.x, 461) < 0.15 { Paint::Bark } else { Paint::Wood };
        l.cuboid(w, paint, s0, 0.0, h - 0.06, s1, wid, h);
    }
    for t in [wid * 0.2, wid * 0.8] {
        l.cuboid(w, Paint::WoodDark, 0.0, t - 0.15, -0.35, len, t + 0.15, 0.0);
    }
}

/// A rail or kerb: posts, a top rail and a mid rail (a low kerb stays a beam).
fn rail(w: &mut ArtMesh, lo: Vec3, hi: Vec3) {
    let s = hi - lo;
    let along_x = s.x >= s.y;
    let l = Local::of(lo, hi, Some(along_x));
    let (len, wid, h) = (l.len, l.wid, s.z);
    if h < 0.5 {
        l.cuboid(w, Paint::WoodDark, 0.0, 0.0, 0.0, len, wid, h);
        return;
    }
    let n = (len / 1.8).round().max(1.0) as usize;
    for i in 0..=n {
        let sx = (len * i as f32 / n as f32).clamp(0.0, len - 0.12);
        l.cuboid(w, Paint::WoodDark, sx, 0.0, 0.0, sx + 0.12, wid, h);
    }
    l.cuboid(w, Paint::Wood, 0.0, -0.01, h - 0.12, len, wid + 0.01, h);
    l.cuboid(w, Paint::Wood, 0.0, 0.0, h * 0.5 - 0.05, len, wid, h * 0.5 + 0.05);
}

/// A torn hull plate standing in the ground (or lying in the scar): plated faces, the orange band if tall, a torn top
/// edge, scorch at the foot.
pub fn hull_plate(w: &mut ArtMesh, lo: Vec3, hi: Vec3, band: bool) {
    w.cuboid(Paint::HullSeam, lo, hi);
    // its thinnest side across
    let s = hi - lo;
    let k = hull::thin_axis(lo, hi).unwrap_or(if s.x <= s.y && s.x <= s.z {
        0
    } else if s.y <= s.z {
        1
    } else {
        2
    });
    let salt = (lo.x * 7.0 + hi.y * 3.0).abs() as u32;
    for sign in [-1.0, 1.0] {
        let f = Face::of(lo, hi, k, sign);
        let (pu, pv) = (2.0, 1.6);
        let nu = ((f.u1 - f.u0) / pu).ceil() as i32;
        let nv = ((f.v1 - f.v0) / pv).ceil() as i32;
        for i in 0..nu {
            for j in 0..nv {
                let (u0, u1) = (f.u0 + i as f32 * pu + 0.05, (f.u0 + (i + 1) as f32 * pu - 0.05).min(f.u1));
                let (v0, v1) = (f.v0 + j as f32 * pv + 0.05, (f.v0 + (j + 1) as f32 * pv - 0.05).min(f.v1));
                if u1 - u0 < 0.05 || v1 - v0 < 0.05 {
                    continue;
                }
                let low = 1.0 - (j as f32 + 0.5) / nv as f32;
                let n = h3(i as f32 + salt as f32 * 0.01, j as f32, salt + 3);
                let kk = 0.45 * low + n * 0.75;
                let paint = if kk > 0.85 {
                    Paint::HullScorch
                } else if kk > 0.6 {
                    Paint::HullSoot
                } else {
                    Paint::CabWhite
                };
                f.bx(w, paint, u0, v0, u1, v1, 0.0, 0.03);
            }
        }
        if band && f.v1 - f.v0 > 2.2 {
            let vb = f.v0 + (f.v1 - f.v0) * 0.55;
            f.bx(w, Paint::Funnel, f.u0 + 0.05, vb, f.u1 - 0.05, vb + 0.5, 0.03, 0.05);
        }
    }
    // the torn top: teeth standing off the top edge
    let mid = Face { plane: (lo[k] + hi[k]) * 0.5, ..Face::of(lo, hi, k, 1.0) };
    let half = (hi[k] - lo[k]) * 0.5;
    let mut u = mid.u0;
    let mut i = 0u32;
    while u < mid.u1 - 0.3 {
        i += 1;
        let bw = (0.4 + 0.8 * h3(u, mid.v1, salt + i)).min(mid.u1 - u);
        let len = 0.2 + 0.6 * h3(u, mid.v1 + 1.0, salt + 2 * i);
        let tip = u + bw * (0.2 + 0.6 * h3(mid.v1, u, salt + 3 * i));
        let paint = if h3(u, 3.0, salt + i) < 0.5 { Paint::HullScorch } else { Paint::HullSoot };
        tooth(
            w,
            paint,
            &mid,
            (u, mid.v1 - 0.05),
            (u + bw, mid.v1 - 0.05),
            (tip, mid.v1 + len),
            -half * 0.6,
            half * 0.6,
        );
        u += bw;
    }
}

/// The lifeboat: a white capsule with an orange band, a hatch, portholes, scorched along its foot.
fn lifeboat(w: &mut ArtMesh, lo: Vec3, hi: Vec3) {
    w.cuboid(Paint::CabWhite, lo, hi);
    let s = hi - lo;
    // rounded ends
    for (x, d) in [(lo.x, -1.0), (hi.x, 1.0)] {
        let c = Vec3::new(x, (lo.y + hi.y) * 0.5, (lo.z + hi.z) * 0.5 + 0.2);
        w.frustum(Paint::CabWhite, c, c + Vec3::X * d * 0.6, s.y * 0.5, s.y * 0.3, 10);
    }
    for sign in [-1.0, 1.0] {
        let f = Face::of(lo, hi, 1, sign);
        f.bx(w, Paint::Funnel, f.u0, hi.z - 1.4, f.u1, hi.z - 0.9, 0.0, 0.04);
        f.bx(w, Paint::HullSoot, f.u0, lo.z, f.u1, lo.z + 1.3, 0.0, 0.03);
        for k in 0..3 {
            let u = f.u0 + 1.6 + 2.2 * k as f32;
            f.disc(w, Paint::SteelDark, u, hi.z - 0.55, 0.28, 0.0, 0.06, 10);
            f.disc(w, Paint::GlassClear, u, hi.z - 0.55, 0.2, 0.06, 0.08, 10);
        }
        if sign < 0.0 {
            let u = (f.u0 + f.u1) * 0.5;
            f.bx(w, Paint::SteelDark, u - 0.7, lo.z + 0.9, u + 0.7, hi.z - 1.5, 0.0, 0.08);
            f.bx(w, Paint::LineYellow, u - 0.55, lo.z + 1.05, u + 0.55, hi.z - 1.65, 0.08, 0.1);
        }
    }
    let top = Face::of(lo, hi, 2, 1.0);
    top.bx(
        w,
        Paint::Funnel,
        top.u0 + 0.5,
        -0.3 + (lo.y + hi.y) * 0.5,
        top.u1 - 0.5,
        0.3 + (lo.y + hi.y) * 0.5,
        0.0,
        0.04,
    );
}

// ---------------------------------------------------------------------------------------------- props

/// A harbour prop fitted into the box `lo..hi` (local), its front along the box's long side.
pub fn fit_prop(w: &mut ArtMesh, id: &str, lo: Vec3, hi: Vec3) {
    let Some(prop) = props::CATALOG.iter().find(|p| p.id == id) else { return };
    let m = props::mesh(prop);
    let (plo, phi) = if id == "rock" {
        match m.bounds() {
            Some((a, b)) => {
                let (a, b) = (to_design(a), to_design(b));
                let (a, b) = (a.min(b), a.max(b));
                (Vec3::new(a.x, a.y, 0.0), b)
            }
            None => return,
        }
    } else {
        (Vec3::ZERO, Vec3::new(prop.size.0, prop.size.1, prop.size.2))
    };
    let s = hi - lo;
    let along_x = s.x >= s.y;
    let psize = (phi - plo).max(Vec3::splat(1e-3));
    let mut out = m;
    for part in out.parts.values_mut() {
        for (v, n) in part.positions.iter_mut().zip(part.normals.iter_mut()) {
            let d = to_design(Vec3::from_array(*v)) - plo;
            let nd = to_design(Vec3::from_array(*n));
            let (p, nn) = if along_x {
                (
                    Vec3::new(lo.x + d.x / psize.x * s.x, lo.y + d.y / psize.y * s.y, lo.z + d.z / psize.z * s.z),
                    Vec3::new(nd.x / s.x * psize.x, nd.y / s.y * psize.y, nd.z / s.z * psize.z),
                )
            } else {
                (
                    Vec3::new(lo.x + d.y / psize.y * s.x, lo.y + d.x / psize.x * s.y, lo.z + d.z / psize.z * s.z),
                    Vec3::new(nd.y / s.x * psize.y, nd.x / s.y * psize.x, nd.z / s.z * psize.z),
                )
            };
            *v = to_bevy(p).to_array();
            *n = to_bevy(nn.normalize_or_zero()).to_array();
        }
    }
    merge(w, out);
}

// ---------------------------------------------------------------------------------------------- the fill

/// Whether a static piece is one of the fill's (drawn by [`fill_art`] instead).
pub struct FillIndex {
    frames: Vec<(Frame, Role)>,
}

impl FillIndex {
    pub fn new(fill_pieces: &[BlockoutPiece]) -> FillIndex {
        let frames = fill_pieces
            .iter()
            .filter(|p| p.collides)
            .filter_map(|p| fill::role_of(&p.paint).map(|r| (fill::frame_of(p), r)))
            .collect();
        FillIndex { frames }
    }

    pub fn contains(&self, p: &Piece) -> bool {
        self.frames.iter().any(|(f, r)| *r == p.role && (f.o - p.frame.o).length() < 1e-3 && same_frame(f, &p.frame))
            || self.frames.iter().any(|(f, r)| {
                // a cylinder's frame is turned upright (its x up)
                *r == p.role && (f.o - p.frame.o).length() < 1e-3 && (f.w - p.frame.u).length() < 1e-4
            })
    }
}

/// One fill piece dressed in its box: (where to file it, its art).
pub fn fill_art(p: &BlockoutPiece) -> Option<(Vec3, ArtMesh)> {
    if !p.collides {
        return None;
    }
    let role = fill::role_of(&p.paint)?;
    let f = fill::frame_of(p);
    let [dx, dy, dz] = p.dimensions_m.map(|v| v as f32);
    let (lo, hi) = (Vec3::new(-dx * 0.5, -dy * 0.5, 0.0), Vec3::new(dx * 0.5, dy * 0.5, dz));
    let mut w = ArtMesh::default();
    let salt = (p.position[0] * 3.0 + p.position[1] * 7.0).abs() as u32;
    match (p.shape, p.paint.as_str()) {
        (BlockoutShape::Box, "grey") => boulder(&mut w, lo, hi, salt),
        (BlockoutShape::Box, "wood") if dz > 1.7 && dx < 2.0 => {
            // a crate stack
            let l = Local::of(lo, hi, Some(true));
            hull::crate_box(&mut w, &l, 0.0, 0.0, 0.0, dx, dy, dz * 0.55);
            let l2 = Local::of(lo, hi, Some(true));
            hull::crate_box(&mut w, &l2, dx * 0.1, dy * 0.08, dz * 0.55, dx * 0.85, dy * 0.92, dz);
        }
        (BlockoutShape::Box, "wood") if dx > 6.0 && dy < 1.2 => fallen_trunk(&mut w, lo, hi, salt),
        (BlockoutShape::Box, "wood") if dx > 4.0 => log_pile(&mut w, lo, hi),
        (BlockoutShape::Box, "wood") => woodpile(&mut w, lo, hi, salt),
        (BlockoutShape::Box, "accent") => wrecked_car(&mut w, lo, hi, salt),
        (BlockoutShape::Box, "dark") if dy < 1.0 => shelf_rack(&mut w, lo, hi, salt),
        (BlockoutShape::Box, "dark") => scrap(&mut w, lo, hi, salt),
        (BlockoutShape::Box, "coral") => hull::pod(&mut w, lo, hi),
        (BlockoutShape::Wall, "white") => hull_plate(&mut w, lo, hi, dz > 2.2),
        (BlockoutShape::Wall, "concrete") => fit_prop(&mut w, "jersey_barrier", lo, hi),
        (BlockoutShape::Cylinder, "sage") => bush(&mut w, lo, hi, salt),
        (BlockoutShape::Cylinder, "wood") => spool(&mut w, lo, hi),
        (BlockoutShape::Wedge, "coral") => tent(&mut w, lo, hi, salt),
        _ => {
            let mut out = Vec::new();
            fill::solids_of(p, &mut out);
            let mut m = ArtMesh::default();
            for s in &out {
                super::kit::solid(&mut m, s);
            }
            return Some((f.o, m));
        }
    }
    let _ = role;
    let mut m = ArtMesh::default();
    bake(&mut m, w, &f);
    Some((f.o, m))
}

/// A boulder filling its box: a few faceted lumps of rock, moss on top, sunk into the ground.
fn boulder(w: &mut ArtMesh, lo: Vec3, hi: Vec3, salt: u32) {
    let s = hi - lo;
    let c = (lo + hi) * 0.5;
    // the main lump: an octagonal frustum stack, jittered
    let rings = [(lo.z - 0.3, 0.92), (lo.z + s.z * 0.35, 1.0), (lo.z + s.z * 0.75, 0.82), (hi.z, 0.45)];
    let n = 8;
    let ring = |z: f32, k: f32, ri: usize| -> Vec<Vec3> {
        (0..n)
            .map(|i| {
                let a = std::f32::consts::TAU * (i as f32 + 0.5 * (ri % 2) as f32) / n as f32;
                let j = 0.85 + 0.15 * h3(i as f32, ri as f32, salt);
                Vec3::new(c.x + a.cos() * s.x * 0.5 * k * j, c.y + a.sin() * s.y * 0.5 * k * j, z)
            })
            .collect()
    };
    let rs: Vec<Vec<Vec3>> = rings.iter().enumerate().map(|(i, (z, k))| ring(*z, *k, i)).collect();
    w.poly(Paint::Rock, &rs[0].iter().rev().copied().collect::<Vec<_>>(), -Vec3::Z);
    w.poly(Paint::Rock, &rs[3], Vec3::Z);
    for r in 0..3 {
        for i in 0..n {
            let j = (i + 1) % n;
            let q = [rs[r][i], rs[r][j], rs[r + 1][j], rs[r + 1][i]];
            let nrm = (q[1] - q[0]).cross(q[3] - q[0]);
            let paint = if r == 2 && h3(i as f32, r as f32, salt + 5) < 0.5 { Paint::OliveDark } else { Paint::Rock };
            // two triangles (a jittered quad need not be flat)
            w.poly(paint, &[q[0], q[1], q[2]], (q[1] - q[0]).cross(q[2] - q[0]).normalize_or(nrm));
            w.poly(paint, &[q[0], q[2], q[3]], (q[2] - q[0]).cross(q[3] - q[0]).normalize_or(nrm));
        }
    }
    // a smaller stone at its foot
    let a = h3(1.0, 2.0, salt) * std::f32::consts::TAU;
    let p = Vec3::new(c.x + a.cos() * s.x * 0.55, c.y + a.sin() * s.y * 0.55, lo.z - 0.1);
    w.frustum(Paint::Rock, p, p + Vec3::Z * s.z * 0.3, s.x.min(s.y) * 0.22, s.x.min(s.y) * 0.1, 6);
}

/// A pile of logs in its box: logs along its length in rows, their cut ends, chocks at the ends.
fn log_pile(w: &mut ArtMesh, lo: Vec3, hi: Vec3) {
    let s = hi - lo;
    let along_x = s.x >= s.y;
    let l = Local::of(lo, hi, Some(along_x));
    let (len, wid, h) = (l.len, l.wid, s.z);
    let rows = ((h / 0.55).round() as usize).max(1);
    let rad = h / rows as f32 * 0.5;
    for row in 0..rows {
        let per = ((wid / (2.0 * rad)).floor() as usize).max(1) - if row % 2 == 1 { 1 } else { 0 };
        let per = per.max(1);
        let pitch = wid / (per as f32 + if row % 2 == 1 { 1.0 } else { 0.0 });
        let off = if row % 2 == 1 { pitch } else { pitch * 0.5 };
        for i in 0..per {
            let t = off + pitch * i as f32;
            let z = rad * (2 * row + 1) as f32 * 0.95;
            let jut = 0.15 * h3(t, z, 471);
            w.prism(Paint::Trunk, l.p(-jut, t, z), l.p(len + jut * 0.5, t, z), rad * 0.95, 7);
            w.frustum(Paint::Wood, l.p(-jut, t, z), l.p(-jut - 0.04, t, z), rad * 0.8, rad * 0.66, 7);
            w.frustum(
                Paint::Wood,
                l.p(len + jut * 0.5, t, z),
                l.p(len + jut * 0.5 + 0.04, t, z),
                rad * 0.8,
                rad * 0.66,
                7,
            );
        }
    }
    for sx in [0.3, len - 0.5] {
        l.cuboid(w, Paint::WoodDark, sx, -0.1, -0.2, sx + 0.2, 0.05, h * 0.6);
        l.cuboid(w, Paint::WoodDark, sx, wid - 0.05, -0.2, sx + 0.2, wid + 0.1, h * 0.6);
    }
}

/// Split firewood stacked between two posts, a chopping block beside it.
fn woodpile(w: &mut ArtMesh, lo: Vec3, hi: Vec3, salt: u32) {
    let s = hi - lo;
    let l = Local::of(lo, hi, Some(s.x >= s.y));
    let (len, wid, h) = (l.len, l.wid, s.z);
    l.cuboid(w, Paint::WoodDark, 0.0, 0.0, 0.0, len, wid, 0.12);
    let rows = ((h - 0.12) / 0.22).floor() as usize;
    for r in 0..rows {
        let z = 0.12 + r as f32 * 0.22;
        let n = (len / 0.24).floor() as usize;
        for i in 0..n {
            let sx = len * i as f32 / n as f32;
            let paint = if h3(i as f32, r as f32, salt) < 0.3 { Paint::Bark } else { Paint::Wood };
            l.cuboid(w, paint, sx + 0.01, 0.02, z, sx + len / n as f32 - 0.01, wid - 0.02, z + 0.2);
        }
    }
    for sx in [0.0, len - 0.1] {
        l.cuboid(w, Paint::WoodDark, sx, -0.02, 0.0, sx + 0.1, wid + 0.02, h);
    }
    l.cuboid(w, Paint::Roof, -0.1, -0.15, h, len + 0.1, wid + 0.15, h + 0.06);
}

/// A fallen trunk along its box: tapering, its root plate at one end, a few broken branches.
fn fallen_trunk(w: &mut ArtMesh, lo: Vec3, hi: Vec3, salt: u32) {
    let s = hi - lo;
    let l = Local::of(lo, hi, Some(s.x >= s.y));
    let (len, wid, h) = (l.len, l.wid, s.z);
    let r = wid.min(h) * 0.5;
    let burnt = h3(1.0, 1.0, salt) < 0.4;
    let (bark, inner) = if burnt { (Paint::BurntTrunk, Paint::Scorch) } else { (Paint::Trunk, Paint::Wood) };
    w.frustum(bark, l.p(0.6, wid * 0.5, r * 0.9), l.p(len, wid * 0.5, r * 0.7), r * 0.95, r * 0.55, 8);
    w.frustum(inner, l.p(len, wid * 0.5, r * 0.7), l.p(len + 0.04, wid * 0.5, r * 0.7), r * 0.45, r * 0.36, 8);
    // the root plate: a disc of earth and roots standing up at the foot
    w.frustum(Paint::Topsoil, l.p(0.0, wid * 0.5, r * 0.9), l.p(0.6, wid * 0.5, r * 0.9), (h * 0.9).max(r * 1.6), r, 9);
    for k in 0..3 {
        let sx = len * (0.35 + 0.2 * k as f32);
        let side = if k % 2 == 0 { 1.0 } else { -1.0 };
        let up = 0.3 + 0.4 * h3(sx, 1.0, salt);
        w.bar(bark, l.p(sx, wid * 0.5, r), l.p(sx + 0.5, wid * 0.5 + side * 0.6, r + up), 0.12);
    }
}

/// A wrecked car in its box: a body on its wheels, a crumpled bonnet, glass gone, scorched.
pub(crate) fn wrecked_car(w: &mut ArtMesh, lo: Vec3, hi: Vec3, salt: u32) {
    let s = hi - lo;
    let l = Local::of(lo, hi, Some(s.x >= s.y));
    let (len, wid, h) = (l.len, l.wid, s.z);
    let colours = [Paint::Door, Paint::SignCoral, Paint::Olive, Paint::CabWhite, Paint::LineYellow];
    let body = colours[(h3(1.0, 2.0, salt) * 5.0) as usize % 5];
    let r = 0.36;
    for sx in [0.75, len - 0.85] {
        for (ta, tb) in [(0.03, 0.28), (wid - 0.28, wid - 0.03)] {
            l.drum(w, Paint::Rubber, sx, r, ta, tb, r, 10);
        }
    }
    l.cuboid(w, body, 0.05, 0.08, 0.3, len - 0.05, wid - 0.08, 0.95);
    l.cuboid(w, Paint::SteelDark, 0.0, 0.1, 0.25, 0.08, wid - 0.1, 0.55);
    l.cuboid(w, Paint::SteelDark, len - 0.08, 0.1, 0.25, len, wid - 0.1, 0.55);
    // the cabin: pillars and a roof, the glass dark
    let (c0, c1) = (len * 0.3, len * 0.78);
    l.cuboid(w, Paint::Glass, c0 + 0.1, 0.18, 0.96, c1 - 0.1, wid - 0.18, h - 0.11);
    for sx in [c0, (c0 + c1) * 0.5, c1 - 0.1] {
        for t in [0.15, wid - 0.25] {
            l.cuboid(w, body, sx, t, 0.95, sx + 0.1, t + 0.1, h - 0.08);
        }
    }
    l.cuboid(w, body, c0 - 0.05, 0.12, h - 0.1, c1 + 0.05, wid - 0.12, h);
    // the bonnet buckled, soot over it
    let pts =
        [l.p(len - 0.05, 0.1, 0.95), l.p(c1, 0.1, 0.95), l.p(c1, wid - 0.1, 0.95), l.p(len - 0.05, wid - 0.1, 0.95)];
    plate(w, Paint::HullSoot, &[pts[0], pts[1], (pts[1] + pts[2]) * 0.5 + Vec3::Z * 0.18, pts[3]], Vec3::Z, 0.0, 0.04);
    for t in [0.2, wid - 0.45] {
        l.cuboid(w, Paint::Lamp, len - 0.06, t, 0.65, len - 0.03, t + 0.25, 0.8);
    }
}

/// A low steel shelf rack (under the height the Harbour's pallet racks need): uprights, shelves of planks, cartons and
/// a drum on them.
fn shelf_rack(w: &mut ArtMesh, lo: Vec3, hi: Vec3, salt: u32) {
    let s = hi - lo;
    let l = Local::of(lo, hi, Some(s.x >= s.y));
    let (len, wid, h) = (l.len, l.wid, s.z);
    let bays = (len / 1.2).round().max(1.0) as usize;
    for i in 0..=bays {
        let x = (len * i as f32 / bays as f32).clamp(0.0, len - 0.07);
        for t in [0.0, wid - 0.07] {
            l.cuboid(w, Paint::RackBlue, x, t, 0.0, x + 0.07, t + 0.07, h);
        }
    }
    let levels = [0.12, h * 0.42, h * 0.8];
    for (k, &z) in levels.iter().enumerate() {
        l.cuboid(w, Paint::Wood, 0.07, 0.03, z, len - 0.07, wid - 0.03, z + 0.05);
        let top = levels.get(k + 1).copied().unwrap_or(h) - 0.08;
        for i in 0..bays {
            let (x0, x1) = (len * i as f32 / bays as f32 + 0.12, len * (i + 1) as f32 / bays as f32 - 0.12);
            let n = h3(i as f32, k as f32, salt);
            if n < 0.5 {
                // two cartons, each its own height
                let xm = (x0 + x1) * 0.5;
                for (j, (a, b)) in [(x0, xm - 0.03), (xm + 0.03, x1)].into_iter().enumerate() {
                    let hh = ((top - z - 0.05) * (0.55 + 0.1 * j as f32 + 0.25 * n)).max(0.1);
                    l.cuboid(w, Paint::Cardboard, a, 0.1, z + 0.05, b, wid - 0.1, z + 0.05 + hh);
                }
            } else if n < 0.8 && top - z > 0.6 {
                let c = l.p((x0 + x1) * 0.5, wid * 0.5, z + 0.05);
                w.prism(Paint::SignCoral, c, c + Vec3::Z * (top - z - 0.12).min(0.85), (wid * 0.5 - 0.08).min(0.3), 10);
            }
        }
    }
}

/// Scrap: twisted panels, a drum and a crate in a heap.
fn scrap(w: &mut ArtMesh, lo: Vec3, hi: Vec3, salt: u32) {
    let s = hi - lo;
    let l = Local::of(lo, hi, Some(s.x >= s.y));
    let (len, wid, h) = (l.len, l.wid, s.z);
    l.cuboid(w, Paint::SteelDark, 0.0, 0.0, 0.0, len, wid, h * 0.45);
    hull::crate_box(w, &l, 0.1, 0.1, h * 0.45, len * 0.5, wid * 0.6, h);
    let c = l.p(len * 0.75, wid * 0.4, h * 0.45);
    w.prism(Paint::SignCoral, c, c + Vec3::Z * (h * 0.5), 0.3, 10);
    for i in 0..3 {
        let a = l.p(len * (0.1 + 0.3 * i as f32), wid * 0.85, h * 0.4);
        let b = l.p(
            len * (0.3 + 0.3 * i as f32),
            wid * (0.5 + 0.3 * h3(i as f32, 0.0, salt)),
            h * (0.7 + 0.25 * h3(i as f32, 1.0, salt)),
        );
        let paint = [Paint::CabWhite, Paint::HullSoot, Paint::Steel][i];
        w.bar(paint, a, b, 0.25);
    }
}

/// A bush in its cylinder: two or three faceted clumps, a grass skirt.
fn bush(w: &mut ArtMesh, lo: Vec3, hi: Vec3, salt: u32) {
    let s = hi - lo;
    let c = (lo + hi) * 0.5;
    let r = s.x.min(s.y) * 0.5;
    let paints = [Paint::LeafDark, Paint::Leaf, Paint::Pine];
    for k in 0..3 {
        let a = std::f32::consts::TAU * (k as f32 / 3.0 + h3(k as f32, 0.0, salt));
        let off = if k == 0 { 0.0 } else { r * 0.35 };
        // each lump a little higher than the last and its own height, so no two share a plane
        let p = Vec3::new(c.x + a.cos() * off, c.y + a.sin() * off, lo.z + 0.03 * k as f32);
        let rr = r * if k == 0 { 0.95 } else { 0.6 };
        let hh = s.z * [1.0, 0.75, 0.66][k];
        let paint = paints[(k + salt as usize) % 3];
        w.frustum(paint, p - Vec3::Z * 0.1, p + Vec3::Z * hh * 0.55, rr * 0.75, rr, 7);
        w.frustum(paint, p + Vec3::Z * hh * 0.55, p + Vec3::Z * hh, rr, rr * 0.35, 7);
    }
}

/// A cable spool standing on end: two flanges and a core wound with cable.
fn spool(w: &mut ArtMesh, lo: Vec3, hi: Vec3) {
    let s = hi - lo;
    let c = Vec3::new((lo.x + hi.x) * 0.5, (lo.y + hi.y) * 0.5, lo.z);
    let r = s.x.min(s.y) * 0.5;
    w.prism(Paint::Wood, c, c + Vec3::Z * 0.12, r, 12);
    w.prism(Paint::Wood, c + Vec3::Z * (s.z - 0.12), c + Vec3::Z * s.z, r, 12);
    w.prism(Paint::Rubber, c + Vec3::Z * 0.12, c + Vec3::Z * (s.z - 0.12), r * 0.75, 12);
    w.prism(Paint::WoodDark, c + Vec3::Z * s.z, c + Vec3::Z * (s.z + 0.02), r * 0.2, 8);
}

/// A ridge tent on its wedge pair: the canvas, a ridge pole, a dark door, guy lines and pegs.
fn tent(w: &mut ArtMesh, lo: Vec3, hi: Vec3, salt: u32) {
    let colours = [Paint::SignCoral, Paint::Funnel, Paint::Olive, Paint::Door];
    let canvas = colours[(h3(0.0, 1.0, salt) * 4.0) as usize % 4];
    let (cx, h) = ((lo.x + hi.x) * 0.5, hi.z);
    w.wedge(canvas, Vec3::new(lo.x, lo.y, lo.z), Vec3::new(cx, hi.y, h), Vec3::X);
    w.wedge(canvas, Vec3::new(cx, lo.y, lo.z), Vec3::new(hi.x, hi.y, h), Vec3::NEG_X);
    w.cuboid(Paint::WoodDark, Vec3::new(cx - 0.04, lo.y - 0.15, h - 0.04), Vec3::new(cx + 0.04, hi.y + 0.15, h + 0.04));
    for y in [lo.y - 0.12, hi.y + 0.06] {
        w.cuboid(Paint::WoodDark, Vec3::new(cx - 0.03, y, lo.z), Vec3::new(cx + 0.03, y + 0.06, h));
    }
    // the door: a dark triangle on the front gable
    let d = [
        Vec3::new(cx - 0.5, lo.y - 0.02, lo.z),
        Vec3::new(cx + 0.5, lo.y - 0.02, lo.z),
        Vec3::new(cx, lo.y - 0.02, h * 0.7),
    ];
    plate(w, Paint::Hazard, &d, -Vec3::Y, 0.0, 0.015);
    for (x, side) in [(lo.x, -1.0), (hi.x, 1.0)] {
        for y in [lo.y + 0.3, hi.y - 0.3] {
            let peg = Vec3::new(x + side * 0.5, y, lo.z);
            w.bar(Paint::Wrap, Vec3::new(cx, y, h - 0.1), peg + Vec3::Z * 0.1, 0.02);
            w.cuboid(Paint::SteelDark, peg - Vec3::new(0.03, 0.03, 0.05), peg + Vec3::new(0.03, 0.03, 0.12));
        }
    }
}
