//! HOLLOW SUN's built pieces in the ink-and-cel kit: every piece of the layout drawn exactly as its prism (what you see
//! is what you stand on and shoot at), painted by its role. The rock pieces (the roofs over the halls and tunnels)
//! are drawn as rock, in strata, like the ground.

use super::rock::{ColMesh, ground_colour, strata_face, tidy};
use crate::harbour::Paint;
use crate::harbour::mesh::ArtMesh;
use bevy::prelude::*;
use vetf_sim::maps::new_maps::hollow_sun::geo::Prism;
use vetf_sim::maps::new_maps::hollow_sun::layout::{Piece, Role};
use vetf_sim::maps::new_maps::hollow_sun::terrain;

/// The paint a role is drawn in (rock is drawn in strata instead).
pub fn paint(role: Role) -> Option<Paint> {
    Some(match role {
        Role::Rock | Role::Clip => return None,
        Role::Concrete => Paint::Concrete,
        Role::Dam => Paint::Render,
        Role::Steel => Paint::Steel,
        Role::Grate => Paint::Deck,
        Role::Rail => Paint::Rail,
        Role::Wall => Paint::Cladding,
        Role::Roof => Paint::Roof,
        Role::Glass => Paint::Glass,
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

/// Draws the pieces: built ones into `m` by paint, rock ones into `rock` in strata (their tops as ground).
pub fn draw(pieces: &[Piece], m: &mut ArtMesh, rock: &mut ColMesh) {
    for p in pieces {
        let painted = match &p.paint {
            Some(name) if p.role != Role::Rock => builder_paint(name),
            _ => paint(p.role),
        };
        match painted {
            Some(paint) => {
                for (pts, n) in faces(&p.prism) {
                    // (a clipped prism can repeat a corner: no zero-area slivers)
                    let pts = tidy(&pts);
                    if pts.len() >= 3 {
                        m.poly(paint, &pts, n);
                    }
                }
            }
            None if p.role == Role::Rock => {
                // the fill's rock on the mesas (boulders, outcrops) takes its beds from 20 m lower down: rust, salmon
                // and buff against the sand, not the pale cap rock (small pieces of cap read as white boxes)
                let base = p.prism.corners().0.iter().map(|c| c.z).fold(f32::MAX, f32::min);
                let dz = if p.paint.is_some() && base > 58.0 { 20.0 } else { 0.0 };
                for (pts, n) in faces(&p.prism) {
                    // (tops, and on the mesas the fill's gentle slopes too, are sand: the dunes' flanks)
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
            None => {}
        }
    }
}
