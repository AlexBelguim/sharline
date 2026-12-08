//! HARBOUR FRONT's static art: each piece of the new sectors drawn inside its own collision box (the rule Harbour
//! Yard's kit keeps), the fences and the ship's rails on their clips. Pieces Harbour Yard's kit already draws (stacks,
//! racks, stairs, the storage decks, barriers, bollards, the quay wall) go through it.

use super::scenery;
use crate::harbour::Paint;
use crate::harbour::kit;
use crate::harbour::mesh::{ArtMesh, design_box};
use crate::harbour::traffic;
use bevy::math::{Vec2, Vec3};
use vetf_sim::maps::harbour_yard::{ArtOpening, OpeningKind, Piece, Role, dims};
use vetf_sim::maps::new_maps::harbour_front::layout::{self, FrontArt, FrontPiece, FrontRole};
use vetf_sim::movement::collision::Look;

/// Everything static: Harbour Yard through its kit, the new sectors, their openings, fences and rails.
pub fn build(art: &FrontArt, m: &mut ArtMesh) {
    kit::build(&art.yard, m);
    for p in &art.pieces {
        piece(m, p);
    }
    for o in &art.openings {
        opening(m, o);
    }
    for &(a, b) in &art.fences {
        fence(m, a, b);
    }
    for &(a, b) in &art.rails {
        rail(m, a, b);
    }
    markings(m);
}

/// Through Harbour Yard's kit, as the yard piece `role`.
fn yard(m: &mut ArtMesh, p: &FrontPiece, role: Role) {
    kit::piece(m, &Piece { role, look: p.look, min: p.min, max: p.max, ramp: p.ramp });
}

pub fn piece(m: &mut ArtMesh, p: &FrontPiece) {
    let (a, b) = design_box(p.min, p.max);
    match p.role {
        FrontRole::Ground => {
            let paint = match p.look {
                Look::Concrete => Paint::Apron,
                Look::Floor => Paint::ShedFloor,
                Look::Paving => Paint::Concrete,
                Look::Gravel => Paint::Grass,
                _ => Paint::Asphalt,
            };
            m.poly(
                paint,
                &[
                    Vec3::new(a.x, a.y, b.z),
                    Vec3::new(b.x, a.y, b.z),
                    Vec3::new(b.x, b.y, b.z),
                    Vec3::new(a.x, b.y, b.z),
                ],
                Vec3::Z,
            );
        }
        FrontRole::Stack { along_x } => yard(m, p, Role::Containers { along_x }),
        FrontRole::Rack => yard(m, p, Role::Rack),
        FrontRole::Stair | FrontRole::Gangway => yard(m, p, Role::Stair),
        FrontRole::StoreDeck => yard(m, p, Role::Mezzanine),
        FrontRole::StoreRail => yard(m, p, Role::MezzRail),
        FrontRole::StorePost => yard(m, p, Role::MezzPost),
        FrontRole::Barrier => yard(m, p, Role::Barrier),
        FrontRole::Bollard => yard(m, p, Role::Bollard),
        FrontRole::QuayWall => kit::quay_wall(m, a.x, b.x),
        FrontRole::Island => {
            // a concrete kerb island with hazard noses at its ends (a dark top all along read as a hole in the road)
            let nose = 0.8_f32.min((b.x - a.x) / 4.0);
            m.cuboid(Paint::Hazard, a, Vec3::new(a.x + nose, b.y, b.z));
            m.cuboid(Paint::Concrete, Vec3::new(a.x + nose, a.y, a.z), Vec3::new(b.x - nose, b.y, b.z));
            m.cuboid(Paint::Hazard, Vec3::new(b.x - nose, a.y, a.z), b);
        }
        FrontRole::Booth => booth(m, a, b),
        FrontRole::Canopy => {
            m.cuboid(Paint::Roof, a, Vec3::new(b.x, b.y, b.z - 0.12));
            m.cuboid(Paint::Hazard, Vec3::new(a.x, a.y, b.z - 0.12), b);
            // the sign over each lane's mouth, under the slab's edge
            for x in [a.x, b.x - 0.1] {
                m.cuboid(Paint::SignTeal, Vec3::new(x, a.y + 2.0, a.z - 0.9), Vec3::new(x + 0.1, b.y - 2.0, a.z));
            }
        }
        FrontRole::CanopyColumn => m.cuboid(Paint::Steel, a, b),
        FrontRole::ShelterWall => {
            m.cuboid(Paint::GlassClear, Vec3::new(a.x + 0.1, a.y, a.z + 0.3), Vec3::new(b.x - 0.1, b.y, b.z));
            for x in [a.x, b.x - 0.1] {
                m.cuboid(Paint::Steel, Vec3::new(x, a.y, a.z), Vec3::new(x + 0.1, b.y, b.z));
            }
            m.cuboid(Paint::Steel, a, Vec3::new(b.x, b.y, a.z + 0.3));
        }
        FrontRole::ShelterRoof => m.cuboid(Paint::Roof, a, b),
        FrontRole::ParkedTrailer => {
            let mid = Vec2::new(a.x + b.x, a.y + b.y) / 2.0;
            placed_mesh(m, &traffic::trailer_mesh(None), mid, 0.0, 0.0);
        }
        FrontRole::DepotWall => {
            // a plinth along the ground, the trim along the eaves (on the pieces that reach them), cladding between
            let plinth = if a.z < 0.1 { (a.z + 0.8).min(b.z) } else { a.z };
            let eaves = if b.z > layout::DEPOT_H - 0.1 { (b.z - 0.4).max(plinth) } else { b.z };
            m.cuboid(Paint::Plinth, a, Vec3::new(b.x, b.y, plinth));
            m.cuboid(Paint::Cladding, Vec3::new(a.x, a.y, plinth), Vec3::new(b.x, b.y, eaves));
            m.cuboid(Paint::Trim, Vec3::new(a.x, a.y, eaves), b);
        }
        FrontRole::DepotRoof => {
            m.cuboid(Paint::Roof, a, b);
            // the sawtooth over it (above the roof's clip: nobody stands up there)
            let bays = 3;
            let depth = (b.y - a.y) / bays as f32;
            for i in 0..bays {
                let y0 = a.y + depth * i as f32;
                m.wedge(Paint::Roof, Vec3::new(a.x, y0, b.z), Vec3::new(b.x, y0 + depth, b.z + 3.0), Vec3::Y);
                m.cuboid(
                    Paint::Skylight,
                    Vec3::new(a.x + 0.5, y0 + depth - 0.06, b.z + 0.4),
                    Vec3::new(b.x - 0.5, y0 + depth + 0.02, b.z + 2.7),
                );
            }
        }
        FrontRole::CourtWall => {
            m.cuboid(Paint::Concrete, a, Vec3::new(b.x, b.y, b.z - 0.15));
            m.cuboid(Paint::QuayCap, Vec3::new(a.x, a.y, b.z - 0.15), b);
        }
        FrontRole::HatchCover | FrontRole::ShipCover => hatch_cover(m, a, b),
        // the scenery draws the quay cranes' legs and bogies over their collision
        FrontRole::StsLeg | FrontRole::StsBogie => {}
        FrontRole::StsBeam => {
            m.cuboid(Paint::Steel, Vec3::new(a.x, a.y, scenery::SILL_TOP), b);
            for y in [a.y, b.y - 0.06] {
                m.cuboid(
                    Paint::Hazard,
                    Vec3::new(a.x, y, scenery::SILL_TOP - 0.3),
                    Vec3::new(b.x, y + 0.06, scenery::SILL_TOP),
                );
            }
        }
        FrontRole::Landing | FrontRole::AccomDeck => {
            m.cuboid(Paint::Steel, a, Vec3::new(b.x, b.y, b.z - 0.05));
            // the gangway's foot is flush with the quay: its plate sits a hair proud so the two tops don't fight
            let top = if b.z.abs() < 1e-3 { b.z + 0.012 } else { b.z };
            m.cuboid(Paint::SteelDark, Vec3::new(a.x, a.y, b.z - 0.05), Vec3::new(b.x, b.y, top));
        }
        FrontRole::Hull => hull(m, a, b),
        FrontRole::Forecastle => forecastle(m, a, b),
        FrontRole::Accommodation => accommodation(m, a, b),
    }
}

/// A truck part's (or any) mesh built facing +x at the origin, put at `p` facing `yaw` (design), raised by `z`.
pub fn placed_mesh(m: &mut ArtMesh, part: &ArtMesh, p: Vec2, yaw: f32, z: f32) {
    // the mesh's vertices are in Bevy's frame already, so this is the truck's own transform
    let tf = traffic::placed(p, yaw, z);
    let mut w = part.clone();
    for q in w.parts.values_mut() {
        for v in &mut q.positions {
            *v = tf.transform_point(Vec3::from_array(*v)).to_array();
        }
        for n in &mut q.normals {
            *n = (tf.rotation * Vec3::from_array(*n)).to_array();
        }
    }
    kit::merge(m, w);
}

fn booth(m: &mut ArtMesh, a: Vec3, b: Vec3) {
    let band = (a.z + 1.1, b.z - 0.5);
    m.cuboid(Paint::CabWhite, a, Vec3::new(b.x, b.y, band.0));
    // the glass runs a hair into the walls above and below, so its ends don't share the corner posts' ends
    m.cuboid(
        Paint::Glass,
        Vec3::new(a.x + 0.05, a.y + 0.05, band.0 - 0.01),
        Vec3::new(b.x - 0.05, b.y - 0.05, band.1 + 0.01),
    );
    for (x, y) in [(a.x, a.y), (b.x - 0.12, a.y), (a.x, b.y - 0.12), (b.x - 0.12, b.y - 0.12)] {
        m.cuboid(Paint::WindowFrame, Vec3::new(x, y, band.0), Vec3::new(x + 0.12, y + 0.12, band.1));
    }
    m.cuboid(Paint::CabWhite, Vec3::new(a.x, a.y, band.1), Vec3::new(b.x, b.y, b.z - 0.1));
    m.cuboid(Paint::Trim, Vec3::new(a.x, a.y, b.z - 0.1), b);
}

fn hatch_cover(m: &mut ArtMesh, a: Vec3, b: Vec3) {
    let h = b.z - a.z;
    m.cuboid(Paint::HullBlue, a, Vec3::new(b.x, b.y, b.z - 0.05));
    m.cuboid(Paint::SteelDark, Vec3::new(a.x, a.y, b.z - 0.05), b);
    // panel seams across it
    let along_x = b.x - a.x >= b.y - a.y;
    let (len, s0) = if along_x { (b.x - a.x, a.x) } else { (b.y - a.y, a.y) };
    let n = (len / 3.2).round().max(1.0) as usize;
    for k in 1..n {
        let s = s0 + len * k as f32 / n as f32;
        if along_x {
            m.cuboid(
                Paint::SteelDark,
                Vec3::new(s - 0.04, a.y - 0.02, a.z + 0.1),
                Vec3::new(s + 0.04, b.y + 0.02, a.z + h - 0.05),
            );
        } else {
            m.cuboid(
                Paint::SteelDark,
                Vec3::new(a.x - 0.02, s - 0.04, a.z + 0.1),
                Vec3::new(b.x + 0.02, s + 0.04, a.z + h - 0.05),
            );
        }
    }
}

/// The berth ship's hull inside its box: the scenery's hull outline (square stern, the bow narrowing to its stem),
/// the red boot topping, the blue sides, the deck.
fn hull(m: &mut ArtMesh, a: Vec3, b: Vec3) {
    let plan = clip_west(&ship_plan(), a.x);
    let boot = (dims::WATER_Z + 2.0).clamp(a.z, b.z);
    scenery::plan_prism(m, Paint::HullRed, &plan, a.z, boot, false);
    scenery::plan_prism(m, Paint::HullBlue, &plan, boot, b.z - 0.6, false);
    scenery::plan_prism(m, Paint::ShipWhite, &plan, b.z - 0.6, b.z, false);
    let pts: Vec<Vec3> = plan.iter().map(|p| Vec3::new(p.x, p.y, b.z)).collect();
    m.poly(Paint::Deck, &pts, Vec3::Z);
    // the draught marks on the quay side, a hair inside the side (the hull's box is its collision)
    for k in 0..4 {
        let x = a.x + 6.0 + k as f32 * 0.9;
        let z = boot + 0.6 + k as f32 * 1.0;
        m.cuboid(Paint::LineWhite, Vec3::new(x, a.y, z), Vec3::new(x + 0.6, a.y + 0.02, z + 0.25));
    }
}

/// The berth ship's outline: its collision is a box, so only the corners are cut (small at the stern, larger at the
/// bow), so nobody stands on much air.
fn ship_plan() -> Vec<Vec2> {
    let [x0, y0, x1, y1] = layout::HULL_BOX;
    let (stern, bow) = (2.5, 5.0);
    vec![
        Vec2::new(x0, y0 + stern),
        Vec2::new(x0 + stern, y0),
        Vec2::new(x1 - bow, y0),
        Vec2::new(x1, y0 + bow),
        Vec2::new(x1, y1 - bow),
        Vec2::new(x1 - bow, y1),
        Vec2::new(x0 + stern, y1),
        Vec2::new(x0, y1 - stern),
    ]
}

/// The part of a convex plan east of `x`.
fn clip_west(plan: &[Vec2], x: f32) -> Vec<Vec2> {
    let mut out = Vec::new();
    for i in 0..plan.len() {
        let (p, q) = (plan[i], plan[(i + 1) % plan.len()]);
        if p.x >= x {
            out.push(p);
        }
        if (p.x < x) != (q.x < x) {
            let t = (x - p.x) / (q.x - p.x);
            out.push(p + (q - p) * t);
        }
    }
    out.dedup_by(|a, b| a.distance(*b) < 1e-3);
    out
}

/// The forecastle on the bow: the hull's outline east of its west end, white bulwark, deck on top.
fn forecastle(m: &mut ArtMesh, a: Vec3, b: Vec3) {
    let plan = clip_west(&ship_plan(), a.x);
    scenery::plan_prism(m, Paint::HullBlue, &plan, a.z, b.z - 0.4, false);
    scenery::plan_prism(m, Paint::ShipWhite, &plan, b.z - 0.4, b.z, false);
    let pts: Vec<Vec3> = plan.iter().map(|p| Vec3::new(p.x, p.y, b.z)).collect();
    m.poly(Paint::Deck, &pts, Vec3::Z);
    // its west face, white, a hair proud of the blue the plan's cut edge draws there
    let x = a.x - 0.02;
    m.poly(
        Paint::ShipWhite,
        &[Vec3::new(x, a.y, a.z), Vec3::new(x, b.y, a.z), Vec3::new(x, b.y, b.z), Vec3::new(x, a.y, b.z)],
        -Vec3::X,
    );
}

fn accommodation(m: &mut ArtMesh, a: Vec3, b: Vec3) {
    m.cuboid(Paint::ShipWhite, a, b);
    // window bands on the long faces, a hair proud
    let mut z = a.z + 1.2;
    while z + 1.0 < b.z {
        for (y, d) in [(a.y - 0.02, 0.02), (b.y, 0.02)] {
            m.cuboid(Paint::Glass, Vec3::new(a.x + 0.8, y, z), Vec3::new(b.x - 0.8, y + d, z + 0.9));
        }
        z += 2.8;
    }
}

/// A chain-link fence on a clip's middle line: posts every 2.5 m, the mesh panel, two rails.
fn fence(m: &mut ArtMesh, min: Vec3, max: Vec3) {
    let (a, b) = design_box(min, max);
    let along_x = b.x - a.x >= b.y - a.y;
    let (p, q) = if along_x {
        let y = (a.y + b.y) / 2.0;
        (Vec2::new(a.x, y), Vec2::new(b.x, y))
    } else {
        let x = (a.x + b.x) / 2.0;
        (Vec2::new(x, a.y), Vec2::new(x, b.y))
    };
    let len = p.distance(q);
    if len < 0.5 {
        return;
    }
    let dir = (q - p) / len;
    let n = (len / 2.5).ceil() as usize;
    let across = Vec2::new(-dir.y, dir.x) * 0.02;
    for i in 0..=n {
        let c = p + dir * (len * i as f32 / n as f32);
        m.cuboid(Paint::FencePost, Vec3::new(c.x - 0.06, c.y - 0.06, 0.0), Vec3::new(c.x + 0.06, c.y + 0.06, 2.55));
        if i < n {
            let d = p + dir * (len * (i + 1) as f32 / n as f32);
            let (lo, hi) = ((c - across).min(d + across), (c - across).max(d + across));
            m.cuboid(Paint::Fence, Vec3::new(lo.x, lo.y, 0.1), Vec3::new(hi.x, hi.y, 2.4));
            for z in [0.6, 2.0] {
                let (lo, hi) = ((c - across * 3.0).min(d + across * 3.0), (c - across * 3.0).max(d + across * 3.0));
                m.cuboid(Paint::FencePost, Vec3::new(lo.x, lo.y, z), Vec3::new(hi.x, hi.y, z + 0.08));
            }
        }
    }
}

/// A ship's or a gangway's rail on its clip: stanchions every 2 m, a top rail and a knee rail.
fn rail(m: &mut ArtMesh, min: Vec3, max: Vec3) {
    let (a, b) = design_box(min, max);
    let along_x = b.x - a.x >= b.y - a.y;
    let (z0, z1) = (a.z.max(0.0), b.z);
    let (s0, s1, t) = if along_x { (a.x, b.x, (a.y + b.y) / 2.0) } else { (a.y, b.y, (a.x + b.x) / 2.0) };
    let at = |s: f32, t: f32, z: f32| if along_x { Vec3::new(s, t, z) } else { Vec3::new(t, s, z) };
    let n = ((s1 - s0) / 2.0).ceil().max(1.0) as usize;
    let top = z1 - 0.05;
    for i in 0..=n {
        let s = s0 + (s1 - s0) * i as f32 / n as f32;
        m.bar(Paint::Hazard, at(s, t, z0.max(top - 1.0)), at(s, t, top), 0.05);
    }
    for z in [top, top - 0.5] {
        m.bar(Paint::Hazard, at(s0, t, z), at(s1, t, z), 0.05);
    }
}

/// A door or roller in a new wall: a frame round the hole (a hair proud), the drum over a roller.
fn opening(m: &mut ArtMesh, o: &ArtOpening) {
    let (a, b) = design_box(o.min, o.max);
    let f = 0.12;
    let thin_x = b.x - a.x < b.y - a.y;
    let side = |m: &mut ArtMesh, s: f32| {
        if thin_x {
            m.cuboid(Paint::Trim, Vec3::new(a.x - 0.03, s, a.z), Vec3::new(b.x + 0.03, s + f, b.z));
        } else {
            m.cuboid(Paint::Trim, Vec3::new(s, a.y - 0.03, a.z), Vec3::new(s + f, b.y + 0.03, b.z));
        }
    };
    let (s0, s1) = if thin_x { (a.y, b.y) } else { (a.x, b.x) };
    side(m, s0);
    side(m, s1 - f);
    m.cuboid(Paint::Trim, Vec3::new(a.x - 0.03, a.y - 0.03, b.z - f), Vec3::new(b.x + 0.03, b.y + 0.03, b.z));
    if o.kind == OpeningKind::Roller {
        // the rolled-up door's drum just under the head
        m.cuboid(
            Paint::RollerDoor,
            Vec3::new(a.x - 0.01, a.y - 0.01, b.z - 0.55),
            Vec3::new(b.x + 0.01, b.y + 0.01, b.z - f),
        );
    }
}

/// The paint on the new ground: the port gate's stop lines and the block's transfer lane.
fn markings(m: &mut ArtMesh) {
    let c = layout::CANOPY_BOX;
    for y in [-9.6, -2.4] {
        m.mark(Paint::LineWhite, c[0] - 1.0, y - 0.15, c[0] - 0.6, y + 0.15, 0.0);
    }
    let mut y = 2.0;
    while y < 42.0 {
        m.mark(Paint::LineYellow, 112.9, y, 113.05, y + 2.0, 0.0);
        m.mark(Paint::LineYellow, 117.15, y, 117.3, y + 2.0, 0.0);
        y += 4.0;
    }
    let b = layout::BLOCK_BOX;
    for x in layout::GANTRY_RAILS {
        rail_along_y(m, x, b[1] + 0.5, b[3] - 0.5, 0.6);
    }
}

/// A gantry rail along y at `x` (Harbour Yard's `crane_rail` turned a quarter: that one runs along x).
fn rail_along_y(m: &mut ArtMesh, x: f32, y0: f32, y1: f32, clip: f32) {
    m.mark(Paint::Joint, x - 0.24, y0 - 0.1, x + 0.24, y1 + 0.1, 0.0);
    m.cuboid(Paint::SteelDark, Vec3::new(x - 0.13, y0, 0.0), Vec3::new(x + 0.13, y1, 0.016));
    m.cuboid(Paint::Rail, Vec3::new(x - 0.022, y0, 0.016), Vec3::new(x + 0.022, y1, 0.045));
    m.cuboid(Paint::Steel, Vec3::new(x - 0.04, y0, 0.045), Vec3::new(x + 0.04, y1, 0.07));
    let n = ((y1 - y0) / clip).floor() as usize;
    for i in 0..=n {
        let y = (y0 + 0.1 + i as f32 * clip).min(y1 - 0.1);
        for side in [-1.0, 1.0] {
            let (t0, t1) = (x + side * 0.03, x + side * 0.115);
            m.cuboid(Paint::SteelDark, Vec3::new(t0.min(t1), y - 0.05, 0.016), Vec3::new(t0.max(t1), y + 0.05, 0.038));
        }
    }
}
