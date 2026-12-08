//! HOLLOW SUN's built pieces in the ink-and-cel kit. Every piece of the layout is dressed in its own prism, the way
//! Harbour Yard dresses its brushes (`dress`): walls get plinths, ribs or render, bands and framed openings; roofs a
//! fascia, seams and vents; decks a chequer plate on joists with yellow edges; steel H sections; stairs open treads;
//! rails posts and knee rails; machines louvred housings. The dam is drawn by [`super::dam`], the halls' insides by
//! [`super::halls`], the fill pass's pieces by [`super::fill`]. The rock pieces (the roofs over the halls and tunnels)
//! are drawn as rock, in strata, like the ground.

use super::dress::{self, Frame, WallBox, WallLook};
use super::rock::{ColMesh, ground_colour, strata_face, tidy};
use crate::harbour::Paint;
use crate::harbour::mesh::{ArtMesh, hash01};
use bevy::prelude::*;
use vetf_map_hollow_sun::geo::Prism;
use vetf_map_hollow_sun::layout::{Piece, Role};
use vetf_map_hollow_sun::terrain;

/// The paint a role is drawn in where it is drawn plain (rock is drawn in strata instead).
pub fn paint(role: Role) -> Option<Paint> {
    Some(match role {
        Role::Rock | Role::Clip => return None,
        Role::Concrete => Paint::Concrete,
        Role::Dam => Paint::Render,
        Role::Steel => Paint::Steel,
        Role::Grate => Paint::Deck,
        Role::Rail => Paint::CraneYellow,
        Role::Wall => Paint::Cladding,
        Role::Roof => Paint::Roof,
        Role::Glass => Paint::GlassClear,
        Role::Timber => Paint::Wood,
        Role::Machine => Paint::CraneYellow,
        Role::Barrier => Paint::QuayCap,
    })
}

/// The kit paint a fill piece's builder paint (`builder.ron`'s palette) is drawn in.
pub fn builder_paint(name: &str) -> Option<Paint> {
    Some(match name {
        "sand" => return None,
        "white" => Paint::CabWhite,
        "dark" => Paint::SteelDark,
        "brick" => Paint::RoofTerracotta,
        "wood" => Paint::Wood,
        "metal" => Paint::Steel,
        "sheet" => Paint::Cladding,
        "sage" => Paint::Olive,
        "teal" => Paint::SignTeal,
        "coral" => Paint::SignCoral,
        "accent" => Paint::CraneYellow,
        _ => Paint::Concrete,
    })
}

/// A prism's faces: (corners, outward normal), design frame. Faces lying on the ground under them are left out
/// (nobody sees them, and they would fight the ground).
pub fn faces(p: &Prism) -> Vec<(Vec<Vec3>, Vec3)> {
    let (lo, hi) = p.corners();
    let n = p.poly.len();
    let mut out = Vec::new();
    let top = Vec3::new(-p.top.b, -p.top.c, 1.0).normalize();
    out.push((hi.clone(), top));
    let g = terrain::ground();
    let buried = lo.iter().all(|c| {
        c.x >= 0.0 && c.y >= 0.0 && c.x <= terrain::SIZE.0 && c.y <= terrain::SIZE.1 && g.at(c.x, c.y) >= c.z - 0.01
    });
    if !buried {
        out.push((lo.clone(), Vec3::new(p.bottom.b, p.bottom.c, -1.0).normalize()));
    }
    for i in 0..n {
        let j = (i + 1) % n;
        let e = p.poly[j] - p.poly[i];
        let side = Vec3::new(e.y, -e.x, 0.0).normalize();
        let quad = vec![lo[i], lo[j], hi[j], hi[i]];
        if (hi[i].z - lo[i].z).max(hi[j].z - lo[j].z) > 1e-4 {
            out.push((quad, side));
        }
    }
    out
}

/// A prism drawn plain in one paint.
pub fn plain(m: &mut ArtMesh, p: &Prism, paint: Paint) {
    for (pts, n) in faces(p) {
        // (a clipped prism can repeat a corner: no zero-area slivers)
        let pts = tidy(&pts);
        if pts.len() >= 3 {
            m.poly(paint, &pts, n);
        }
    }
}

/// A rock piece in strata (its top as ground).
pub fn rock_piece(rock: &mut ColMesh, p: &Prism, fill: bool) {
    let base = p.corners().0.iter().map(|c| c.z).fold(f32::MAX, f32::min);
    rock_faces(rock, faces(p), base, fill);
}

/// Rock faces in strata (their tops as ground), standing on `base`.
pub fn rock_faces(rock: &mut ColMesh, faces: Vec<(Vec<Vec3>, Vec3)>, base: f32, fill: bool) {
    // the fill's rock on the mesas takes its beds from 20 m lower down: rust, salmon and buff against the sand, not
    // the pale cap rock
    let dz = if fill && base > 58.0 { 20.0 } else { 0.0 };
    for (pts, n) in faces {
        if n.z > 0.98 || (dz > 0.0 && n.z > 0.75) {
            let c = pts.iter().copied().sum::<Vec3>() / pts.len() as f32;
            rock.poly(&pts, n, ground_colour(c.x, c.y, c.z));
        } else if dz > 0.0 {
            let low: Vec<Vec3> = pts.iter().map(|q| *q - Vec3::Z * dz).collect();
            let mut part = ColMesh::default();
            strata_face(&mut part, &low, n);
            rock.append_raised(part, dz);
        } else {
            strata_face(rock, &pts, n);
        }
    }
}

/// The layout's buildings: each roof and the walls under it.
struct Buildings {
    /// (roof piece, its frame, its bottom, its top)
    roofs: Vec<(usize, Frame, f32, f32)>,
    /// Per wall piece (index into `walls`): its building (index into `roofs`).
    of_wall: Vec<Option<usize>>,
    walls: Vec<(usize, WallBox)>,
}

impl Buildings {
    fn find(pieces: &[Piece], skip: &[bool]) -> Buildings {
        let mut roofs = Vec::new();
        let mut walls = Vec::new();
        for (i, p) in pieces.iter().enumerate() {
            if skip[i] || p.paint.is_some() {
                continue;
            }
            let Some((f, z0, z1)) = dress::upright(&p.prism) else { continue };
            match p.role {
                Role::Roof => roofs.push((i, f, z0, z1)),
                Role::Wall if f.wid <= 0.7 => walls.push((i, WallBox { f, z0, z1 })),
                _ => {}
            }
        }
        let of_wall = walls
            .iter()
            .map(|(_, w)| {
                let c = w.f.centre();
                roofs.iter().position(|(_, f, z0, _)| {
                    let l = f.local(c);
                    l.x > -0.6
                        && l.y > -0.6
                        && l.x < f.len + 0.6
                        && l.y < f.wid + 0.6
                        && *z0 >= w.z1 - 0.2
                        && *z0 <= w.z1 + 1.0
                })
            })
            .collect::<Vec<Option<usize>>>();
        // a wall with no roof of its own that touches one with a building takes that building's look (two looks
        // meeting at a corner would fight on their shared faces)
        let mut of_wall = of_wall;
        let corners = |f: &Frame| [f.xy(0.0, 0.0), f.xy(f.len, 0.0), f.xy(f.len, f.wid), f.xy(0.0, f.wid)];
        let bbox = |f: &Frame| corners(f).iter().fold((Vec2::MAX, Vec2::MIN), |(a, b), q| (a.min(*q), b.max(*q)));
        for _ in 0..3 {
            for k in 0..walls.len() {
                if of_wall[k].is_some() {
                    continue;
                }
                let (a0, a1) = bbox(&walls[k].1.f);
                let found = (0..walls.len()).find_map(|j| {
                    let r = of_wall[j]?;
                    let (b0, b1) = bbox(&walls[j].1.f);
                    let touch =
                        a0.x <= b1.x + 0.01 && b0.x <= a1.x + 0.01 && a0.y <= b1.y + 0.01 && b0.y <= a1.y + 0.01;
                    let zs = walls[k].1.z0 <= walls[j].1.z1 && walls[j].1.z0 <= walls[k].1.z1;
                    (touch && zs).then_some(r)
                });
                of_wall[k] = found;
            }
        }
        Buildings { roofs, of_wall, walls }
    }

    /// A building's look: the halls in Harbour's warehouse cladding, the rest in a few renders and claddings.
    fn look(&self, b: usize) -> WallLook {
        let (_, f, _, _) = self.roofs[b];
        if f.len * f.wid > 900.0 {
            return WallLook {
                core: Paint::Cladding,
                rib: Some(Paint::CladdingRib),
                band: Some((Paint::Trim, Some(Paint::SignTeal))),
            };
        }
        let c = f.centre();
        match (hash01(c.x.round(), c.y.round(), 5) * 5.0) as usize {
            0 => WallLook { core: Paint::HouseCream, rib: None, band: Some((Paint::Trim, Some(Paint::SignCoral))) },
            1 => WallLook { core: Paint::Cladding, rib: Some(Paint::CladdingRib), band: Some((Paint::Trim, None)) },
            2 => WallLook { core: Paint::Render, rib: None, band: Some((Paint::Trim, Some(Paint::RoofTeal))) },
            3 => WallLook {
                core: Paint::RollerDoor,
                rib: Some(Paint::Roof),
                band: Some((Paint::Trim, Some(Paint::SignCoral))),
            },
            _ => WallLook { core: Paint::Shoal, rib: None, band: Some((Paint::Trim, None)) },
        }
    }
}

/// Draws the pieces (a mover's parts too): each dressed by its role, rock in strata. Pieces with `skip` set are left
/// to another module.
pub fn draw(pieces: &[Piece], m: &mut ArtMesh, rock: &mut ColMesh) {
    draw_with(pieces, &vec![false; pieces.len()], m, rock);
}

pub fn draw_with(pieces: &[Piece], skip: &[bool], m: &mut ArtMesh, rock: &mut ColMesh) {
    let b = Buildings::find(pieces, skip);
    // the walls: each in its building's look, with its building's floor and eaves
    let mut wall_done = vec![false; pieces.len()];
    let mut span: Vec<(f32, f32)> = vec![(f32::MAX, f32::MIN); b.roofs.len()];
    for (k, (_, w)) in b.walls.iter().enumerate() {
        if let Some(r) = b.of_wall[k] {
            span[r] = (span[r].0.min(w.z0), span[r].1.max(w.z1));
        }
    }
    for (k, (i, w)) in b.walls.iter().enumerate() {
        let (look, base, top) = match b.of_wall[k] {
            Some(r) => (b.look(r), span[r].0, span[r].1),
            None => (WallLook { core: Paint::Cladding, rib: None, band: None }, w.z0, w.z1),
        };
        dress::wall(m, w, look, base, top);
        wall_done[*i] = true;
    }
    // the openings, their sunshades and canopies outside (away from their building's middle)
    let boxes: Vec<WallBox> = b.walls.iter().map(|(_, w)| *w).collect();
    let holes = dress::openings(&boxes);
    for o in &holes {
        let c = o.f.centre();
        let k = b.walls.iter().position(|(_, w)| w.f == o.f);
        let out = k.and_then(|k| b.of_wall[k]).map(|r| {
            let mid = b.roofs[r].1.centre();
            if (mid - c).dot(o.f.v) > 0.0 { -1.0 } else { 1.0 }
        });
        dress::opening(m, o, out);
    }
    // an air conditioner and a sign on each small building's long walls, outside
    for (r, (_, f, z0, _)) in b.roofs.iter().enumerate() {
        let area = f.len * f.wid;
        if !(10.0..400.0).contains(&area) || span[r].0 == f32::MAX {
            continue;
        }
        let base = span[r].0;
        let seed = f.centre().x + f.centre().y * 3.0;
        // the wall at t = 0 faces -v; its outside face lies 0.25 in from the roof's edge (walls 0.3 thick on the
        // building's edge, the roof 0.4 over it)
        let face = 0.247;
        // nothing over a door or a window on that wall
        let clear = |s0: f32, s1: f32, za: f32, zb: f32| {
            holes.iter().all(|o| {
                let (a, b) = (f.local(o.f.xy(0.0, o.f.wid / 2.0)), f.local(o.f.xy(o.f.len, o.f.wid / 2.0)));
                let on_wall = a.y.max(b.y) < 0.6 && a.y.min(b.y) > -0.1;
                let (oa, ob) = (a.x.min(b.x) - 0.3, a.x.max(b.x) + 0.3);
                !(on_wall && oa < s1 && ob > s0 && o.z0 < zb + 0.2 && o.z1 > za - 0.2)
            })
        };
        if f.len > 4.0 && *z0 - base > 2.6 {
            let s = f.len * (0.25 + 0.15 * hash01(seed, 1.0, 3));
            if clear(s - 0.45, s + 0.45, base + 1.75, base + 2.5) {
                dress::ac_unit(m, f, s, face, -1.0, base + 1.9);
            }
            let w = (f.len * 0.3).min(3.0);
            let s = f.len * 0.7;
            // (its foot a hair over the wall's stripe's, which lies 0.75 under the eaves)
            if clear(s - w / 2.0, s + w / 2.0, *z0 - 0.73, *z0 - 0.2) {
                let paint = [Paint::SignTeal, Paint::SignCoral, Paint::Door][(hash01(seed, 2.0, 9) * 3.0) as usize % 3];
                dress::sign_board(m, f, s, face, -1.0, *z0 - 0.73, w, paint);
            }
        }
    }
    for (i, p) in pieces.iter().enumerate() {
        if skip[i] || wall_done[i] {
            continue;
        }
        piece(m, rock, p);
    }
}

/// One piece dressed by its role.
pub fn piece(m: &mut ArtMesh, rock: &mut ColMesh, p: &Piece) {
    if let Some(name) = &p.paint
        && p.role != Role::Rock
    {
        // the painted pieces (the halls' machines, the purge button): plain in their paint; the halls dress them
        if let Some(paint) = builder_paint(name) {
            plain(m, &p.prism, paint);
        }
        return;
    }
    let up = dress::upright(&p.prism);
    match p.role {
        Role::Clip => {}
        Role::Rock => rock_piece(rock, &p.prism, p.paint.is_some()),
        Role::Rail => match up {
            Some((f, z0, z1)) => dress::rail(m, &f, z0, z1, Paint::CraneYellow),
            None => plain(m, &p.prism, Paint::CraneYellow),
        },
        Role::Grate => match up {
            Some((f, z0, z1)) => dress::grate(m, &f, z0, z1),
            None => plain(m, &p.prism, Paint::Deck),
        },
        Role::Steel => match (up, sloped(&p.prism)) {
            (Some((f, z0, z1)), _) => dress::steel(m, &f, z0, z1),
            (None, Some((f, za, zb, _))) if f.wid >= 0.8 => dress::stair(m, &f, za, zb, true),
            _ => plain(m, &p.prism, Paint::Steel),
        },
        Role::Concrete => match (up, sloped(&p.prism)) {
            (Some((f, z0, z1)), _) => concrete(m, &f, z0, z1),
            (None, Some((f, za, zb, base))) if f.len < 30.0 => dress::ramp(m, &f, za, zb, base, Paint::Concrete),
            _ => plain(m, &p.prism, Paint::Concrete),
        },
        Role::Roof => match up {
            Some((f, z0, z1)) => {
                let c = f.centre();
                dress::roof(m, &f, z0, z1, c.x + c.y);
            }
            None => plain(m, &p.prism, Paint::Roof),
        },
        Role::Glass => match up {
            Some((f, z0, z1)) => dress::glass(m, &f, z0, z1),
            None => plain(m, &p.prism, Paint::GlassClear),
        },
        Role::Timber => match up {
            Some((f, z0, z1)) => dress::planks(m, &f, z0, z1),
            None => plain(m, &p.prism, Paint::Wood),
        },
        Role::Machine => match up {
            Some((f, z0, z1)) => dress::housing(m, &f, z0, z1, Paint::CraneYellow),
            None if p.prism.poly.len() > 6 => tank(m, &p.prism),
            None => plain(m, &p.prism, Paint::CraneYellow),
        },
        Role::Barrier => match up {
            Some((f, z0, z1)) => fit_prop(m, "jersey_barrier", &f, z0, z1),
            None => plain(m, &p.prism, Paint::QuayCap),
        },
        Role::Wall => plain(m, &p.prism, Paint::Cladding),
        Role::Dam => plain(m, &p.prism, Paint::Render),
    }
}

/// A sloped rectangular slab (a ramp or a stair's flight): its frame along the slope, the top's height at its low and
/// high ends (s = 0 and len, in the middle of its width), and its bottom's.
pub fn sloped(p: &Prism) -> Option<(Frame, f32, f32, (f32, f32))> {
    let f = Frame::rect(&p.poly)?;
    let g = Vec2::new(p.top.b, p.top.c);
    if g.length() < 1e-4 {
        return None;
    }
    // the slope runs along the frame's length or its width
    let f = if g.normalize().dot(f.u).abs() > 0.99 {
        f
    } else if g.normalize().dot(f.v).abs() > 0.99 {
        f.turned()
    } else {
        return None;
    };
    // s grows uphill
    let f = if g.dot(f.u) < 0.0 { Frame::new(f.xy(f.len, f.wid), -f.u, f.len, f.wid) } else { f };
    let at = |pl: &vetf_map_hollow_sun::geo::ZPlane, s: f32| {
        let q = f.xy(s, f.wid / 2.0);
        pl.at(q.x, q.y)
    };
    Some((f, at(&p.top, 0.0), at(&p.top, f.len), (at(&p.bottom, 0.0), at(&p.bottom, f.len))))
}

/// A concrete slab, wall or plinth: the block, and on a big top its expansion joints.
pub fn concrete(m: &mut ArtMesh, f: &Frame, z0: f32, z1: f32) {
    f.obox(m, Paint::Concrete, 0.0, 0.0, z0, f.len, f.wid, z1);
    if f.len * f.wid > 40.0 && f.wid > 3.0 {
        let n = (f.len / 6.0).round().max(1.0) as usize;
        for k in 1..n {
            let s = f.len * k as f32 / n as f32;
            f.mark(m, Paint::Joint, s - 0.03, 0.05, s + 0.03, f.wid - 0.05, z1);
        }
        let n = (f.wid / 6.0).round().max(1.0) as usize;
        for k in 1..n {
            let t = f.wid * k as f32 / n as f32;
            f.mark(m, Paint::Joint, 0.05, t - 0.03, f.len - 0.05, t + 0.03, z1);
        }
    } else if z1 - z0 > 0.6 && f.wid < 1.2 {
        // a low wall: its coping
        f.obox(m, Paint::QuayCap, -0.03, -0.03, z1 - 0.08, f.len + 0.03, f.wid + 0.03, z1);
    }
}

/// A round tank (Swallow Row's water tanks on their stilts): the drum, its bands, a conical lid and a ladder.
pub fn tank(m: &mut ArtMesh, p: &Prism) {
    let c = p.poly.iter().copied().sum::<Vec2>() / p.poly.len() as f32;
    let r = p.poly.iter().map(|q| q.distance(c)).fold(0.0f32, f32::max) * 0.96;
    let (z0, z1) = (p.bottom.at(c.x, c.y), p.top.at(c.x, c.y));
    let h = z1 - z0;
    let leg = h * 0.35;
    for k in 0..4 {
        let a = std::f32::consts::FRAC_PI_4 + k as f32 * std::f32::consts::FRAC_PI_2;
        let q = c + Vec2::new(a.cos(), a.sin()) * r * 0.7;
        m.bar(Paint::SteelDark, q.extend(z0), q.extend(z0 + leg + 0.05), 0.1);
    }
    m.prism(Paint::SteelDark, c.extend(z0 + leg - 0.1), c.extend(z0 + leg), r * 0.9, 8);
    m.prism(Paint::CabWhite, c.extend(z0 + leg), c.extend(z1 - 0.35), r, 12);
    for z in [z0 + leg + (h - leg) * 0.3, z0 + leg + (h - leg) * 0.65] {
        m.prism(Paint::Steel, c.extend(z), c.extend(z + 0.08), r + 0.02, 12);
    }
    m.frustum(Paint::Steel, c.extend(z1 - 0.35), c.extend(z1), r + 0.04, 0.15, 12);
}

/// A catalog prop (Harbour's `props::CATALOG`) fitted into a frame's box, its front toward +s.
pub fn fit_prop(m: &mut ArtMesh, id: &str, f: &Frame, z0: f32, z1: f32) {
    use crate::harbour::mesh::{to_bevy, to_design};
    let Some(prop) = crate::harbour::props::CATALOG.iter().find(|p| p.id == id) else { return };
    let mut w = crate::harbour::props::mesh(prop);
    let size = Vec3::new(prop.size.0, prop.size.1, prop.size.2).max(Vec3::splat(1e-3));
    let scale = Vec3::new(f.len, f.wid, z1 - z0) / size;
    let (u, v) = (f.n_u(), f.n_v());
    for part in w.parts.values_mut() {
        for (p, n) in part.positions.iter_mut().zip(part.normals.iter_mut()) {
            let d = to_design(Vec3::from_array(*p)) * scale;
            let q = f.o.extend(z0) + u * d.x + v * d.y + Vec3::Z * d.z;
            *p = to_bevy(q).to_array();
            let nd = to_design(Vec3::from_array(*n)) / scale;
            let nn = (u * nd.x + v * nd.y + Vec3::Z * nd.z).normalize_or_zero();
            // a frame with v to the right of u mirrors the prop: its faces then wind the other way round
            *n = to_bevy(nn).to_array();
        }
        if u.cross(v).z < 0.0 {
            for t in part.indices.chunks_mut(3) {
                t.swap(1, 2);
            }
        }
        // the catalogue's meshes have a few faces of no area (a corner pinched to a point): left out
        let at = |i: u32| Vec3::from_array(part.positions[i as usize]);
        let kept: Vec<u32> = part
            .indices
            .chunks(3)
            .filter(|t| (at(t[1]) - at(t[0])).cross(at(t[2]) - at(t[0])).length() > 2e-6)
            .flatten()
            .copied()
            .collect();
        part.indices = kept;
    }
    crate::harbour::kit::merge(m, w);
}
