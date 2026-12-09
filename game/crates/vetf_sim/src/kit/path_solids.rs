//! The collision of kit pieces placed along a path or over an area (MAP_KIT.md 1.5, 2.5), in the piece's own frame
//! (its first point is the origin; the frame is not turned).
//!
//! **A Path piece's points are its posts.** Each is dropped onto the ground by itself when the piece is
//! `on_ground`, so a fence follows the terrain span by span.
//!
//! | `collision` | A Path piece | An Area piece |
//! |---|---|---|
//! | `Box` | a box per span (from point to point): the piece's width wide and its height high, leaning with the span | the outline as a prism, its height high (cut into triangles when it is not convex) |
//! | `Trunk(radius_m)` | an upright cylinder at each point: the poles | nothing |
//! | `Solids` | the piece's own function (it is given the points) | the same |
//! | `None` | nothing | nothing |

use super::KitCtx;
use super::catalog::{Collision, PieceSchema, Place};
use super::solids::{PartSolid, TRUNK_SIDES, box_solid, solids_fn};
use crate::build_mode::blockout::{BlockoutPiece, BlockoutShape, Solid};
use glam::DVec3;

/// The solids of a piece placed as `place` (`Path` or `Area`) with the points `ctx.path`. An unknown piece
/// (`None`) collides as boxes.
pub fn of(schema: Option<&PieceSchema>, place: Place, ctx: &KitCtx) -> Vec<PartSolid> {
    let collision = schema.map_or(Collision::Box, |s| s.collision);
    let pts: Vec<DVec3> = ctx.path.iter().map(|p| DVec3::new(p[0] as f64, p[1] as f64, p[2] as f64)).collect();
    let (width, height) = (ctx.size[1] as f64, ctx.size[2] as f64);
    match (collision, place) {
        (Collision::None, _) | (_, Place::Box) => Vec::new(),
        (Collision::Solids, _) => schema.and_then(|s| solids_fn(&s.id)).map(|f| f(ctx)).unwrap_or_default(),
        (Collision::Box, Place::Path) => pts
            .windows(2)
            .filter(|w| w[0].distance(w[1]) > 1e-6)
            .map(|w| PartSolid { part: 0, solid: span_box(w[0], w[1], width, height) })
            .collect(),
        (Collision::Trunk { radius_m }, Place::Path) => pts
            .iter()
            .map(|p| {
                let d = (radius_m * 2.0) as f64;
                let mut post = BlockoutPiece::new("kit", BlockoutShape::Cylinder, [0.0; 3], [d, d, height]);
                post.sides = Some(TRUNK_SIDES);
                let mut solid = post.solids().remove(0);
                for v in &mut solid.vertices {
                    *v = [v[0] + p.x, v[1] + p.y, v[2] + p.z];
                }
                PartSolid { part: 0, solid }
            })
            .collect(),
        (Collision::Box, Place::Area) => {
            let flat: Vec<[f64; 2]> = pts.iter().map(|p| [p.x, p.y]).collect();
            let low = pts.iter().map(|p| p.z).fold(f64::INFINITY, f64::min);
            let high = pts.iter().map(|p| p.z).fold(f64::NEG_INFINITY, f64::max) + height;
            convex_parts(&flat).into_iter().map(|poly| PartSolid { part: 0, solid: prism(&poly, low, high) }).collect()
        }
        (Collision::Trunk { .. }, Place::Area) => Vec::new(),
    }
}

/// A box from `a` to `b` (the middles of its ends' bottom edges), `width` wide and `height` high, leaning with the
/// span: a blockout box, turned.
fn span_box(a: DVec3, b: DVec3, width: f64, height: f64) -> Solid {
    let along = (b - a).normalize();
    let flat = DVec3::new(along.x, along.y, 0.0);
    // straight up or down: any side will do
    let side =
        if flat.length() > 1e-9 { DVec3::new(-flat.y, flat.x, 0.0).normalize() } else { DVec3::new(0.0, 1.0, 0.0) };
    let up = along.cross(side);
    let mid = (a + b) / 2.0;
    let mut solid = box_solid([a.distance(b) as f32, width as f32, height as f32]);
    for v in &mut solid.vertices {
        let p = mid + along * v[0] + side * v[1] + up * v[2];
        *v = [p.x, p.y, p.z];
    }
    solid
}

/// An upright prism of the outline `poly`, from `z0` to `z1`.
fn prism(poly: &[[f64; 2]], z0: f64, z1: f64) -> Solid {
    let n = poly.len();
    let mut vertices: Vec<[f64; 3]> = poly.iter().map(|p| [p[0], p[1], z0]).collect();
    vertices.extend(poly.iter().map(|p| [p[0], p[1], z1]));
    let mut faces = vec![(0..n).rev().collect::<Vec<_>>(), (n..2 * n).collect()];
    for i in 0..n {
        let j = (i + 1) % n;
        faces.push(vec![i, j, j + n, i + n]);
    }
    Solid { vertices, faces }
}

fn area2(poly: &[[f64; 2]]) -> f64 {
    let n = poly.len();
    (0..n).map(|i| poly[i][0] * poly[(i + 1) % n][1] - poly[(i + 1) % n][0] * poly[i][1]).sum()
}

fn turn(a: [f64; 2], b: [f64; 2], c: [f64; 2]) -> f64 {
    (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0])
}

/// The outline as convex pieces, each counter-clockwise: itself when it is convex, else its triangles (ears cut
/// one by one).
pub fn convex_parts(outline: &[[f64; 2]]) -> Vec<Vec<[f64; 2]>> {
    let mut poly: Vec<[f64; 2]> = outline.to_vec();
    poly.dedup();
    if poly.len() > 1 && poly.first() == poly.last() {
        poly.pop();
    }
    if poly.len() < 3 || area2(&poly).abs() < 1e-9 {
        return Vec::new();
    }
    if area2(&poly) < 0.0 {
        poly.reverse();
    }
    let n = poly.len();
    if (0..n).all(|i| turn(poly[i], poly[(i + 1) % n], poly[(i + 2) % n]) >= -1e-9) {
        return vec![poly];
    }
    let inside = |p: [f64; 2], a: [f64; 2], b: [f64; 2], c: [f64; 2]| {
        turn(a, b, p) > 1e-12 && turn(b, c, p) > 1e-12 && turn(c, a, p) > 1e-12
    };
    let mut out = Vec::new();
    while poly.len() > 3 {
        let n = poly.len();
        let ear = (0..n).find(|&i| {
            let (a, b, c) = (poly[(i + n - 1) % n], poly[i], poly[(i + 1) % n]);
            turn(a, b, c) > 1e-12 && !poly.iter().any(|p| *p != a && *p != b && *p != c && inside(*p, a, b, c))
        });
        // an outline that crosses itself has no ear left: stop with what is cut
        let Some(i) = ear else { return out };
        out.push(vec![poly[(i + n - 1) % n], poly[i], poly[(i + 1) % n]]);
        poly.remove(i);
    }
    if turn(poly[0], poly[1], poly[2]) > 1e-12 {
        out.push(poly);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_l_shaped_outline_is_cut_into_triangles_that_cover_it() {
        let l = [[0.0, 0.0], [4.0, 0.0], [4.0, 1.0], [1.0, 1.0], [1.0, 3.0], [0.0, 3.0]];
        let parts = convex_parts(&l);
        assert_eq!(parts.len(), 4);
        let total: f64 = parts.iter().map(|p| area2(p) / 2.0).sum();
        assert!((total - 6.0).abs() < 1e-9, "{total}");
        assert!(parts.iter().all(|p| area2(p) > 0.0));
        // clockwise and convex: one part, turned round
        let sq = [[0.0, 0.0], [0.0, 2.0], [2.0, 2.0], [2.0, 0.0]];
        let parts = convex_parts(&sq);
        assert_eq!(parts.len(), 1);
        assert!(area2(&parts[0]) > 0.0);
        assert!(convex_parts(&[[0.0, 0.0], [1.0, 1.0]]).is_empty());
    }

    #[test]
    fn a_span_box_leans_with_its_span_and_closes() {
        let s = span_box(DVec3::new(0.0, 0.0, 0.0), DVec3::new(3.0, 4.0, 1.0), 0.2, 2.0);
        // the far end's bottom edge is centred on b
        let far: Vec<_> =
            s.vertices.iter().filter(|v| (v[0] - 3.0).abs() < 0.3 && (v[1] - 4.0).abs() < 0.3 && v[2] < 1.5).collect();
        assert_eq!(far.len(), 2, "{:?}", s.vertices);
        let mid = [(far[0][0] + far[1][0]) / 2.0, (far[0][1] + far[1][1]) / 2.0, (far[0][2] + far[1][2]) / 2.0];
        assert!((mid[0] - 3.0).abs() < 1e-6 && (mid[1] - 4.0).abs() < 1e-6 && (mid[2] - 1.0).abs() < 1e-6, "{mid:?}");
        // every face's plane has the other vertices behind it: a closed convex solid
        for plane in s.planes() {
            for v in &s.vertices {
                assert!(plane[0] * v[0] + plane[1] * v[1] + plane[2] * v[2] - plane[3] <= 1e-6, "{plane:?} {v:?}");
            }
        }
    }
}
