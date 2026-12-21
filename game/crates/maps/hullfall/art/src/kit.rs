//! HULLFALL's kit: each solid of the layout drawn in exactly its shape (what you see is what you stand on), in its
//! role's paint, with a few details laid on the hulls (the hauler's orange band, hazard edges on stairs, rib lines).
//! The palette is Harbour Yard's (`harbour::Paint`); MAP.md 14.2's new colours wait for the coordinator (BUILD_NOTES),
//! so each uses the nearest paint there is.

use crate::harbour::Paint;
use crate::harbour::mesh::ArtMesh;
use bevy::math::Vec3;
use vetf_map_hullfall::geom::{Frame, Shape, Solid};
use vetf_map_hullfall::kit::{Piece, Role};

/// A role's paint (`None`: not drawn).
pub fn paint(role: Role) -> Option<Paint> {
    Some(match role {
        Role::Hull | Role::Plate => Paint::CabWhite,
        Role::Dish => Paint::ShipWhite,
        Role::Deck => Paint::Deck,
        Role::Rib | Role::Catwalk | Role::Stair | Role::Spar => Paint::Steel,
        Role::Machinery | Role::Bell => Paint::SteelDark,
        Role::Bulkhead => Paint::HullBlue,
        Role::Door => Paint::LineYellow,
        Role::Pod => Paint::Box(3),
        Role::Pad => Paint::SignTeal,
        Role::Mullion => Paint::WindowFrame,
        Role::Listener => Paint::Pearl,
        Role::Glass => Paint::CraterGlass,
        Role::Rock => Paint::Rock,
        Role::Scaffold | Role::Lattice | Role::Vehicle => Paint::CraneYellow,
        Role::BridgeDeck | Role::Timber => Paint::Wood,
        Role::Rail | Role::Floor => Paint::WoodDark,
        Role::SiteCabin => Paint::Box(4),
        Role::Roof => Paint::Roof,
        Role::Concrete => Paint::Concrete,
        Role::Logs | Role::Trunk => Paint::Trunk,
        Role::BurntTrunk => Paint::BurntTrunk,
        Role::Scrub => Paint::LeafDark,
        Role::Fence => Paint::Fence,
        Role::Clip | Role::Skin => return None,
    })
}

/// A convex shape's faces in the design frame: each face's corners in order round it, and its outward normal.
pub fn faces(frame: &Frame, shape: &Shape) -> Vec<(Vec<Vec3>, Vec3)> {
    let verts = shape.verts();
    let mut out = Vec::new();
    for (n, d) in shape.planes() {
        let on: Vec<Vec3> = verts.iter().copied().filter(|v| (v.dot(n) - d).abs() < 2e-3).collect();
        if on.len() < 3 {
            continue;
        }
        let c = on.iter().copied().sum::<Vec3>() / on.len() as f32;
        let a = (on[0] - c).normalize_or_zero();
        let b = n.cross(a);
        let mut sorted = on.clone();
        sorted.sort_by(|p, q| {
            let ap = (p - c).dot(b).atan2((p - c).dot(a));
            let aq = (q - c).dot(b).atan2((q - c).dot(a));
            ap.total_cmp(&aq)
        });
        out.push((sorted.iter().map(|v| frame.p(*v)).collect(), frame.dir(n)));
    }
    out
}

/// One solid in its paint.
pub fn solid(m: &mut ArtMesh, s: &Piece) {
    let Some(p) = paint(s.role) else { return };
    draw(m, p, &s.frame, &s.shape);
}

/// A shape in a paint.
pub fn draw(m: &mut ArtMesh, paint: Paint, frame: &Frame, shape: &Shape) {
    for (corners, n) in faces(frame, shape) {
        m.poly(paint, &corners, n);
    }
}

/// The details laid on a solid (just off its faces, so they never share a plane with them): the hauler's orange band
/// along tall hull plating, hazard edges on stair noses.
pub fn details(m: &mut ArtMesh, s: &Solid<Role>) {
    let Shape::Box { lo, hi } = s.shape else { return };
    let size = hi - lo;
    match s.role {
        // a band along a long, tall wall: 1.2 m high, a third of the way up, on both faces
        Role::Hull if size.z > 8.0 && size.x.max(size.y) > 6.0 && size.x.min(size.y) < 1.0 => {
            let z0 = lo.z + size.z * 0.62;
            let e = 0.02;
            // proud of the faces, its ends set in, so no face of it lies in one of the wall's
            let (blo, bhi) = if size.x > size.y {
                (Vec3::new(lo.x + e, lo.y - e, z0), Vec3::new(hi.x - e, hi.y + e, z0 + 1.2))
            } else {
                (Vec3::new(lo.x - e, lo.y + e, z0), Vec3::new(hi.x + e, hi.y - e, z0 + 1.2))
            };
            draw(m, Paint::Funnel, &s.frame, &Shape::Box { lo: blo, hi: bhi });
        }
        // a log stack: the cut ends of its logs, just proud of its two end faces, and its top row rounded over it
        Role::Logs if size.z > 0.6 => {
            let along_x = size.x >= size.y;
            let across = if along_x { size.y } else { size.x };
            let rows = ((size.z / 0.55).round() as usize).max(1);
            let rad = size.z / rows as f32 * 0.5;
            let per_row = ((across / (2.0 * rad)).floor() as usize).max(1);
            let pitch = across / per_row as f32;
            let p = |a: f32, c: f32, z: f32| {
                if along_x { Vec3::new(a, c, z) } else { Vec3::new(c, a, z) }
            };
            let (a0, a1) = if along_x { (lo.x, hi.x) } else { (lo.y, hi.y) };
            let c0 = if along_x { lo.y } else { lo.x };
            for row in 0..rows {
                let z = lo.z + rad * (2 * row + 1) as f32;
                for i in 0..per_row {
                    let c = c0 + pitch * (i as f32 + 0.5);
                    // the ends: short stubs out of each end face
                    let (e0, e1) = (s.frame.p(p(a0 - 0.06, c, z)), s.frame.p(p(a0 + 0.2, c, z)));
                    m.frustum(Paint::Wood, e0, e1, rad * 0.92, rad * 0.92, 7);
                    let (e0, e1) = (s.frame.p(p(a1 - 0.2, c, z)), s.frame.p(p(a1 + 0.06, c, z)));
                    m.frustum(Paint::Wood, e0, e1, rad * 0.92, rad * 0.92, 7);
                    if row + 1 == rows {
                        // the top row: a log lying along the stack, its crown over the top face
                        let zc = hi.z - rad * 0.55;
                        let (t0, t1) = (s.frame.p(p(a0 + 0.1, c, zc)), s.frame.p(p(a1 - 0.1, c, zc)));
                        m.frustum(Paint::Trunk, t0, t1, rad * 0.95, rad * 0.95, 7);
                    }
                }
            }
        }
        _ => {}
    }
}
