//! The Plane (MAP.md 5): a four-engine ski cargo plane slewed off the skiway, its tail high with an orange fin, its
//! south wing a ramp down into the snow with the tip buried. Drawn whole here, inside its brushes' boxes: a rounded
//! fuselage (an outer skin and an inner one, the crew door and the tail ramp cut through both), the nose with its
//! cockpit glazing, the tail cone and fin, the wings with their seams and orange tips, the nacelles with bent props, a
//! panel torn off the north side, soot behind the engines, snow banked against the belly and lying on top.
//!
//! The brushes are boxes; the skin's rounded edges stand at most a few tenths of a metre inside them.

use super::{Tone, paint_for};
use crate::harbour::Paint;
use crate::harbour::mesh::ArtMesh;
use bevy::math::{Vec2, Vec3};
use vetf_map_rimewell::layout::FUSELAGE_TOP;

/// The fuselage's middle line (y) and its ends (x).
const MID_Y: f32 = 515.5;
const X0: f32 = 814.9;
const X1: f32 = 847.1;
/// The skin: its half width and bottom and top (the brushes' outside), the cabin's inside.
const HW: f32 = 2.65;
const BELLY: f32 = 11.8;
const IN_HW: f32 = 2.35;
const IN_FLOOR: f32 = 12.6;
const IN_TOP: f32 = 16.6;
/// The crew door (south side) and the tail ramp's opening (the west end).
const DOOR: (f32, f32, f32) = (840.0, 841.4, 14.6);
const RAMP: (f32, f32, f32) = (513.6, 517.4, 15.6);

fn silver() -> Paint {
    paint_for(Tone::PlaneSilver)
}

fn orange() -> Paint {
    paint_for(Tone::PlaneOrange)
}

/// A rounded rectangle's outline in (y, z) (y from the middle line), anticlockwise seen from the east, starting at
/// the bottom's middle; corner radii `rb` below, `rt` above.
fn outline(hw: f32, z0: f32, z1: f32, rb: f32, rt: f32) -> Vec<Vec2> {
    let mut out = vec![Vec2::new(0.0, z0)];
    let arc = |out: &mut Vec<Vec2>, c: Vec2, r: f32, a0: f32, a1: f32| {
        if r <= 0.0 {
            // the same count of points as a rounded corner, so two outlines pair up point by point
            out.extend([c; 5]);
            return;
        }
        for k in 0..=4 {
            let a = (a0 + (a1 - a0) * k as f32 / 4.0).to_radians();
            out.push(c + Vec2::new(a.cos(), a.sin()) * r);
        }
    };
    arc(&mut out, Vec2::new(hw - rb, z0 + rb), rb, -90.0, 0.0);
    arc(&mut out, Vec2::new(hw - rt, z1 - rt), rt, 0.0, 90.0);
    arc(&mut out, Vec2::new(-hw + rt, z1 - rt), rt, 90.0, 180.0);
    arc(&mut out, Vec2::new(-hw + rb, z0 + rb), rb, 180.0, 270.0);
    out
}

fn at(x: f32, p: Vec2) -> Vec3 {
    Vec3::new(x, MID_Y + p.x, p.y)
}

/// The quads between one outline at `x0` and the same at `x1`, facing away from (outer) or toward (inner) `centre`,
/// skipping edges `skip` says to.
fn loft(
    m: &mut ArtMesh,
    paint: Paint,
    ring: &[Vec2],
    x0: f32,
    x1: f32,
    outer: bool,
    skip: &dyn Fn(Vec2, Vec2) -> bool,
) {
    let centre = Vec2::new(
        0.0,
        (ring.iter().map(|p| p.y).fold(f32::INFINITY, f32::min)
            + ring.iter().map(|p| p.y).fold(f32::NEG_INFINITY, f32::max))
            / 2.0,
    );
    for k in 0..ring.len() {
        let (p, q) = (ring[k], ring[(k + 1) % ring.len()]);
        if p.distance(q) < 1e-4 || skip(p, q) {
            continue;
        }
        let d = q - p;
        let mut n = Vec2::new(d.y, -d.x).normalize_or_zero();
        if n.dot((p + q) / 2.0 - centre) < 0.0 {
            n = -n;
        }
        if !outer {
            n = -n;
        }
        m.poly(paint, &[at(x0, p), at(x1, p), at(x1, q), at(x0, q)], Vec3::new(0.0, n.x, n.y));
    }
}

/// The whole wreck.
pub fn plane(m: &mut ArtMesh) {
    fuselage(m);
    nose(m);
    tail(m);
    wings(m);
    engines(m);
    snow(m);
}

fn fuselage(m: &mut ArtMesh) {
    let outer = outline(HW, BELLY, FUSELAGE_TOP, 1.3, 0.55);
    let inner: Vec<Vec2> = outline(IN_HW, IN_FLOOR - 0.6, IN_TOP, 0.0, 0.45)
        .into_iter()
        .map(|p| Vec2::new(p.x, p.y.max(IN_FLOOR)))
        .collect();
    // the inner skin's floor edge is the floor's: no faces along it
    let walls_only = |p: Vec2, q: Vec2| p.y <= IN_FLOOR + 1e-3 && q.y <= IN_FLOOR + 1e-3;
    let in_door = |p: Vec2, q: Vec2| p.x < 0.0 && q.x < 0.0 && p.y.max(q.y) <= DOOR.2 + 1e-3;
    let door_inner =
        |p: Vec2, q: Vec2| walls_only(p, q) || in_door(p, q) || (p.x < 0.0 && q.x < 0.0 && p.y.min(q.y) < DOOR.2);
    // the outer skin's belly is under the snow
    let above = |p: Vec2, q: Vec2| p.y.max(q.y) < 12.0;
    let door_outer = |p: Vec2, q: Vec2| above(p, q) || (p.x < 0.0 && q.x < 0.0 && p.y.min(q.y) < DOOR.2);
    for (x0, x1, door) in [(X0, DOOR.0, false), (DOOR.0, DOOR.1, true), (DOOR.1, X1, false)] {
        if door {
            loft(m, silver(), &outer, x0, x1, true, &door_outer);
            loft(m, Paint::CabWhite, &inner, x0, x1, false, &door_inner);
        } else {
            loft(m, silver(), &outer, x0, x1, true, &above);
            loft(m, Paint::CabWhite, &inner, x0, x1, false, &walls_only);
        }
    }
    // the door's jambs and head: the skin's thickness round it
    let jamb = |m: &mut ArtMesh, x: f32, facing: f32| {
        m.poly(
            Paint::Steel,
            &[
                Vec3::new(x, MID_Y - HW, IN_FLOOR),
                Vec3::new(x, MID_Y - IN_HW, IN_FLOOR),
                Vec3::new(x, MID_Y - IN_HW, DOOR.2),
                Vec3::new(x, MID_Y - HW, DOOR.2),
            ],
            Vec3::X * facing,
        );
    };
    jamb(m, DOOR.0, 1.0);
    jamb(m, DOOR.1, -1.0);
    m.poly(
        Paint::Steel,
        &[
            Vec3::new(DOOR.0, MID_Y - HW, DOOR.2),
            Vec3::new(DOOR.1, MID_Y - HW, DOOR.2),
            Vec3::new(DOOR.1, MID_Y - IN_HW, DOOR.2),
            Vec3::new(DOOR.0, MID_Y - IN_HW, DOOR.2),
        ],
        -Vec3::Z,
    );
    // the door itself, hanging open on its forward hinge, a frame round the hole
    m.cuboid(
        orange(),
        Vec3::new(DOOR.0 - 0.1, MID_Y - HW - 0.04, IN_FLOOR),
        Vec3::new(DOOR.0, MID_Y - HW - 0.002, DOOR.2 + 0.1),
    );
    m.cuboid(
        orange(),
        Vec3::new(DOOR.1, MID_Y - HW - 0.04, IN_FLOOR),
        Vec3::new(DOOR.1 + 0.1, MID_Y - HW - 0.002, DOOR.2 + 0.1),
    );
    m.cuboid(
        orange(),
        Vec3::new(DOOR.0 - 0.1, MID_Y - HW - 0.04, DOOR.2),
        Vec3::new(DOOR.1 + 0.1, MID_Y - HW - 0.002, DOOR.2 + 0.1),
    );
    m.cuboid(
        silver(),
        Vec3::new(DOOR.1 + 0.1, MID_Y - HW - 1.35, IN_FLOOR + 0.05),
        Vec3::new(DOOR.1 + 0.15, MID_Y - HW - 0.04, DOOR.2),
    );

    // the ends: the west one round the tail ramp's opening, the east one under the nose
    let ring_face = |m: &mut ArtMesh, x: f32, facing: f32, wall: Paint, cut: Option<(f32, f32, f32)>| {
        let n = Vec3::X * facing;
        // between the skins: quads from each outer point to the inner point at the same angle
        let k = outer.len().min(inner.len());
        for i in 0..k {
            let (a, b) = (outer[i], outer[(i + 1) % outer.len()]);
            let (c, d) = (inner[i % inner.len()], inner[(i + 1) % inner.len()]);
            if a.y.max(b.y) < 12.0 {
                continue;
            }
            m.poly(silver(), &[at(x, a), at(x, b), at(x, d), at(x, c)], n);
        }
        // the bulkhead over and beside the opening (or whole)
        match cut {
            Some((y0, y1, z1)) => {
                let (y0, y1) = (y0 - MID_Y, y1 - MID_Y);
                m.poly(
                    wall,
                    &[
                        at(x, Vec2::new(-IN_HW, IN_FLOOR)),
                        at(x, Vec2::new(y0, IN_FLOOR)),
                        at(x, Vec2::new(y0, z1)),
                        at(x, Vec2::new(-IN_HW, z1)),
                    ],
                    n,
                );
                m.poly(
                    wall,
                    &[
                        at(x, Vec2::new(y1, IN_FLOOR)),
                        at(x, Vec2::new(IN_HW, IN_FLOOR)),
                        at(x, Vec2::new(IN_HW, z1)),
                        at(x, Vec2::new(y1, z1)),
                    ],
                    n,
                );
                // over the opening: the inner outline's part above it
                let mut top = vec![at(x, Vec2::new(IN_HW, z1))];
                top.extend(inner.iter().filter(|p| p.y > z1 + 1e-3).map(|p| at(x, *p)));
                top.push(at(x, Vec2::new(-IN_HW, z1)));
                m.poly(wall, &top, n);
            }
            None => {
                let pts: Vec<Vec3> = inner.iter().map(|p| at(x, *p)).collect();
                m.poly(wall, &pts, n);
            }
        }
    };
    ring_face(m, X0, -1.0, silver(), Some(RAMP));
    ring_face(m, X0 + 0.01, 1.0, Paint::CabWhite, Some(RAMP));
    ring_face(m, X1 - 0.01, -1.0, Paint::CabWhite, None);
    // the east end round the nose's root
    let east: Vec<Vec3> = outer.iter().filter(|p| p.y >= 12.0).map(|p| at(X1, *p)).collect();
    m.poly(silver(), &east, Vec3::X);

    // the inside: frames every 1.5 m, a strip light, cargo tie-down rails along the floor
    let mut x = X0 + 1.0;
    while x < X1 - 0.5 {
        if x < DOOR.0 - 0.1 || x > DOOR.1 + 0.1 {
            for (p, q) in [
                (Vec2::new(-IN_HW, IN_FLOOR + 0.3), Vec2::new(-IN_HW, IN_TOP - 0.4)),
                (Vec2::new(IN_HW, IN_FLOOR + 0.3), Vec2::new(IN_HW, IN_TOP - 0.4)),
            ] {
                let s = if p.x < 0.0 { 1.0 } else { -1.0 };
                m.cuboid(
                    Paint::Steel,
                    at(x - 0.06, p).min(at(x + 0.06, q + Vec2::new(s * 0.12, 0.0))),
                    at(x - 0.06, p).max(at(x + 0.06, q + Vec2::new(s * 0.12, 0.0))),
                );
            }
            m.cuboid(
                Paint::Steel,
                Vec3::new(x - 0.06, MID_Y - IN_HW + 0.3, IN_TOP - 0.12),
                Vec3::new(x + 0.06, MID_Y + IN_HW - 0.3, IN_TOP),
            );
        }
        x += 1.5;
    }
    m.cuboid(
        Paint::Lamp,
        Vec3::new(X0 + 2.0, MID_Y - 0.08, IN_TOP - 0.2),
        Vec3::new(X1 - 2.0, MID_Y + 0.08, IN_TOP - 0.12),
    );
    for y in [-1.2f32, 1.2] {
        m.cuboid(
            Paint::SteelDark,
            Vec3::new(X0 + 0.4, MID_Y + y - 0.05, IN_FLOOR),
            Vec3::new(X1 - 0.4, MID_Y + y + 0.05, IN_FLOOR + 0.02),
        );
    }

    // outside: the windows along both sides, an orange cheat line under them, panel seams
    let mut x = X0 + 3.0;
    while x < X1 - 2.0 {
        for side in [-1.0f32, 1.0] {
            if side < 0.0 && (DOOR.0 - 0.8..DOOR.1 + 0.8).contains(&x) {
                continue;
            }
            let y = MID_Y + side * (HW + 0.01);
            let y2 = MID_Y + side * (HW + 0.02);
            m.cuboid(Paint::Glass, Vec3::new(x - 0.22, y.min(y2), 15.45), Vec3::new(x + 0.22, y.max(y2), 15.85));
        }
        x += 2.2;
    }
    for side in [-1.0f32, 1.0] {
        let y = MID_Y + side * (HW + 0.004);
        let y2 = MID_Y + side * (HW + 0.016);
        for (z0, z1) in [(14.9, 15.12), (15.2, 15.26)] {
            for (xa, xb) in [(X0 + 0.2, DOOR.0 - 0.15), (DOOR.1 + 0.15, X1)] {
                if side > 0.0 && xa > X0 + 1.0 {
                    m.cuboid(orange(), Vec3::new(DOOR.0 - 0.15, y.min(y2), z0), Vec3::new(xb, y.max(y2), z1));
                } else {
                    m.cuboid(orange(), Vec3::new(xa, y.min(y2), z0), Vec3::new(xb, y.max(y2), z1));
                }
            }
        }
        // seams every 4 m
        let mut x = X0 + 4.0;
        while x < X1 {
            if !(side < 0.0 && (DOOR.0 - 0.3..DOOR.1 + 0.3).contains(&x)) {
                m.cuboid(Paint::Steel, Vec3::new(x - 0.02, y.min(y2), 13.15), Vec3::new(x + 0.02, y.max(y2), 14.85));
            }
            x += 4.0;
        }
    }
    // a skin panel torn off the north side: the frames behind it, its edge bent out
    let (tx0, tx1, tz0, tz1) = (823.0, 826.4, 13.0, 14.6);
    let y = MID_Y + HW + 0.012;
    m.cuboid(Paint::SteelDark, Vec3::new(tx0, y - 0.012, tz0), Vec3::new(tx1, y + 0.004, tz1));
    for xr in [823.6, 824.7, 825.8] {
        m.cuboid(Paint::Steel, Vec3::new(xr - 0.05, y, tz0), Vec3::new(xr + 0.05, y + 0.04, tz1));
    }
    m.poly(
        silver(),
        &[
            Vec3::new(tx1, y, tz0),
            Vec3::new(tx1, y, tz1),
            Vec3::new(tx1 + 0.6, y + 0.7, tz1 - 0.2),
            Vec3::new(tx1 + 0.5, y + 0.6, tz0 + 0.3),
        ],
        Vec3::new(-1.0, 1.0, 0.0),
    );
    m.poly(
        silver(),
        &[
            Vec3::new(tx1, y, tz0),
            Vec3::new(tx1 + 0.5, y + 0.6, tz0 + 0.3),
            Vec3::new(tx1 + 0.6, y + 0.7, tz1 - 0.2),
            Vec3::new(tx1, y, tz1),
        ],
        Vec3::new(1.0, -1.0, 0.0),
    );
}

fn nose(m: &mut ArtMesh) {
    // from the fuselage's outline at x 847.15 to a blunt round tip at 852, the cockpit glazing on its upper slope
    let base = outline(2.0, BELLY, 16.0, 1.0, 0.7);
    let rings = [(847.15f32, 1.0f32, 0.0f32), (849.5, 0.86, 0.12), (851.2, 0.55, 0.45), (852.0, 0.2, 0.9)];
    let shape =
        |s: f32, lift: f32, p: Vec2| Vec2::new(p.x * s, BELLY + 0.2 + (p.y - BELLY - 0.2) * s + lift * (1.0 - s));
    for w in rings.windows(2) {
        let ((xa, sa, la), (xb, sb, lb)) = (w[0], w[1]);
        for k in 0..base.len() {
            let (p, q) = (base[k], base[(k + 1) % base.len()]);
            if p.y.max(q.y) < 12.0 {
                continue;
            }
            let (pa, qa, pb, qb) = (shape(sa, la, p), shape(sa, la, q), shape(sb, lb, p), shape(sb, lb, q));
            let corners = [at(xa, pa), at(xb, pb), at(xb, qb), at(xa, qa)];
            let mid = corners.iter().copied().sum::<Vec3>() / 4.0;
            let centre = Vec3::new((xa + xb) / 2.0 - 1.0, MID_Y, 13.6);
            let n = (corners[1] - corners[0]).cross(corners[3] - corners[0]).normalize_or_zero();
            let n = if n.dot(mid - centre) < 0.0 { -n } else { n };
            // the glazing: the upper band of the second ring
            let glass = xa > 849.0 && xa < 850.0 && p.y > 14.7 && q.y > 14.7 && p.y < 15.95 && q.y < 15.95;
            m.poly(if glass { Paint::Glass } else { silver() }, &corners, n);
        }
    }
    let tip: Vec<Vec3> = base.iter().filter(|p| p.y >= 12.0).map(|p| at(852.0, shape(0.2, 0.9, *p))).collect();
    m.poly(silver(), &tip, Vec3::X);
    // a dark nose band (the radome) and the nose ski's strut
    m.cuboid(Paint::SteelDark, Vec3::new(851.0, MID_Y - 0.5, 13.1), Vec3::new(851.3, MID_Y + 0.5, 13.6));
}

fn tail(m: &mut ArtMesh) {
    // the cone: up and narrowing from the fuselage's top over the ramp's opening to 806
    let rings = [(814.85f32, 1.5f32, 15.6f32, 17.0f32), (811.0, 1.1, 16.0, 17.3), (806.2, 0.35, 16.7, 17.45)];
    let prof = |hw: f32, z0: f32, z1: f32| outline(hw, z0, z1, (z1 - z0) * 0.45, (z1 - z0) * 0.3);
    for w in rings.windows(2) {
        let ((xa, ha, za0, za1), (xb, hb, zb0, zb1)) = (w[0], w[1]);
        let (ra, rb) = (prof(ha, za0, za1), prof(hb, zb0, zb1));
        for k in 0..ra.len() {
            let (p, q) = (ra[k], ra[(k + 1) % ra.len()]);
            let (s, t) = (rb[k], rb[(k + 1) % rb.len()]);
            let corners = [at(xa, p), at(xb, s), at(xb, t), at(xa, q)];
            let mid = corners.iter().copied().sum::<Vec3>() / 4.0;
            let centre = Vec3::new((xa + xb) / 2.0, MID_Y, (za0 + za1 + zb0 + zb1) / 4.0);
            let n = (corners[1] - corners[0]).cross(corners[3] - corners[0]).normalize_or_zero();
            let n = if n.dot(mid - centre) < 0.0 { -n } else { n };
            m.poly(silver(), &corners, n);
        }
    }
    let end: Vec<Vec3> = prof(0.35, 16.7, 17.45).iter().map(|p| at(806.2, *p)).collect();
    m.poly(silver(), &end, -Vec3::X);
    // the fin: swept back, orange, a white band near its top
    let (y0, y1) = (515.3, 515.7);
    let foot = (806.0, 810.0, 17.45);
    let top = (806.0, 807.6, 23.0);
    let side = |y: f32| {
        [
            Vec3::new(foot.0, y, foot.2),
            Vec3::new(foot.1, y, foot.2),
            Vec3::new(top.1, y, top.2),
            Vec3::new(top.0, y, top.2),
        ]
    };
    m.poly(orange(), &side(y0), -Vec3::Y);
    m.poly(orange(), &side(y1), Vec3::Y);
    let (s0, s1) = (side(y0), side(y1));
    m.poly(orange(), &[s0[1], s1[1], s1[2], s0[2]], Vec3::new(1.0, 0.0, 0.3));
    m.poly(orange(), &[s0[0], s0[3], s1[3], s1[0]], -Vec3::X);
    m.poly(orange(), &[s0[3], s0[2], s1[2], s1[3]], Vec3::Z);
    // the white band and the fin's beacon
    for y in [y0 - 0.01, y1 + 0.01] {
        let k = |z: f32| foot.1 + (top.1 - foot.1) * (z - foot.2) / (top.2 - foot.2);
        let n = if y < MID_Y { -Vec3::Y } else { Vec3::Y };
        m.poly(
            paint_for(Tone::ShipWhite),
            &[
                Vec3::new(806.0, y, 21.2),
                Vec3::new(k(21.2), y, 21.2),
                Vec3::new(k(21.7), y, 21.7),
                Vec3::new(806.0, y, 21.7),
            ],
            n,
        );
    }
    m.cuboid(paint_for(Tone::Beacon), Vec3::new(806.3, 515.4, 23.0), Vec3::new(806.6, 515.6, 23.15));
    // the tailplane stubs either side of the cone
    for (ya, yb) in [(511.4, 515.3), (515.7, 519.6)] {
        m.cuboid(silver(), Vec3::new(807.0, ya, 17.1), Vec3::new(809.6, yb, 17.3));
        let tip = if ya < MID_Y { (ya, ya + 0.8) } else { (yb - 0.8, yb) };
        m.cuboid(orange(), Vec3::new(807.0, tip.0, 17.3), Vec3::new(809.6, tip.1, 17.32));
    }
}

fn wings(m: &mut ArtMesh) {
    // the north wing (flat, at 14.6-15): seams, the flap line, the orange tip
    let (x0, x1, y0, y1, z0, z1) = (828.0, 836.0, 518.15, 540.0, 14.6, 15.0);
    m.cuboid(silver(), Vec3::new(x0, y0, z0), Vec3::new(x1, y1 - 2.0, z1));
    m.cuboid(orange(), Vec3::new(x0, y1 - 2.0, z0), Vec3::new(x1, y1, z1));
    m.cuboid(Paint::Steel, Vec3::new(x0 + 0.1, y0, z1), Vec3::new(x0 + 1.6, y1 - 2.1, z1 + 0.01));
    let mut y = y0 + 3.0;
    while y < y1 - 2.0 {
        m.cuboid(Paint::Steel, Vec3::new(x0 + 1.6, y - 0.02, z1), Vec3::new(x1, y + 0.02, z1 + 0.01));
        y += 3.5;
    }
    // soot behind the engines (the fire that ended it), on the wing's top
    for yc in [524.0f32, 534.0] {
        m.poly(
            Paint::Soot,
            &[
                Vec3::new(x1 - 0.3, yc - 1.2, z1 + 0.012),
                Vec3::new(x1 - 0.3, yc + 1.2, z1 + 0.012),
                Vec3::new(x0 + 1.7, yc + 0.6, z1 + 0.012),
                Vec3::new(x0 + 1.7, yc - 0.5, z1 + 0.012),
            ],
            Vec3::Z,
        );
    }
    // the south wing: a ramp from the snow (its tip buried at y 492) up to the fuselage's side; its top drawn by the
    // ramp, here only its tip's orange and the seams across it
    let rise = |y: f32| 11.8 + (15.0 - 11.8) * (y - 492.0) / (512.85 - 492.0);
    let strip = |m: &mut ArtMesh, paint: Paint, xa: f32, xb: f32, ya: f32, yb: f32, lift: f32| {
        m.poly(
            paint,
            &[
                Vec3::new(xa, ya, rise(ya) + lift),
                Vec3::new(xb, ya, rise(ya) + lift),
                Vec3::new(xb, yb, rise(yb) + lift),
                Vec3::new(xa, yb, rise(yb) + lift),
            ],
            Vec3::new(0.0, -(15.0 - 11.8), 512.85 - 492.0),
        );
    };
    strip(m, orange(), x0, x1, 494.0, 496.0, 0.012);
    let mut y = 499.0;
    while y < 512.0 {
        strip(m, Paint::Steel, x0 + 1.6, x1, y - 0.02, y + 0.02, 0.012);
        y += 3.5;
    }
    strip(m, Paint::Steel, x0 + 0.1, x0 + 1.6, 497.0, 512.5, 0.012);
}

fn engines(m: &mut ArtMesh) {
    for yc in [524.0f32, 534.0] {
        let (x0, x1, zc, r) = (830.0, 834.0, 13.9, 0.68);
        m.frustum(silver(), Vec3::new(x0, yc, zc), Vec3::new(x1 - 0.4, yc, zc), r * 0.7, r, 12);
        m.prism(Paint::SteelDark, Vec3::new(x1 - 0.4, yc, zc), Vec3::new(x1, yc, zc), r, 12);
        m.frustum(Paint::Soot, Vec3::new(x0 - 0.01, yc, zc), Vec3::new(x0 + 0.6, yc, zc), r * 0.5, r * 0.72, 12);
        // the spinner and three blades, bent back where they struck the snow
        m.frustum(Paint::SteelDark, Vec3::new(x1, yc, zc), Vec3::new(x1 + 0.5, yc, zc), 0.25, 0.05, 8);
        for k in 0..3 {
            let a = (k as f32 * 120.0 + 25.0 + yc).to_radians();
            let dir = Vec3::new(0.0, a.cos(), a.sin());
            let root = Vec3::new(x1 + 0.15, yc, zc) + dir * 0.2;
            // a blade pointing up is broken off short of the wing over it
            let len = if dir.z > 0.05 { 1.5f32.min((14.45 - root.z) / dir.z) } else { 1.5 };
            let mut tip = root + dir * len;
            // a blade pointing down hit the snow: bent back along the nacelle
            if dir.z < -0.3 {
                tip = root + dir * 0.6 + Vec3::new(-0.8, 0.0, -0.1);
            }
            let w = Vec3::X.cross(dir).normalize_or_zero() * 0.1;
            m.poly(Paint::SteelDark, &[root - w, root + w, tip + w * 0.6, tip - w * 0.6], Vec3::X);
            m.poly(Paint::SteelDark, &[root - w, tip - w * 0.6, tip + w * 0.6, root + w], -Vec3::X);
        }
    }
}

fn snow(m: &mut ArtMesh) {
    // banked against the belly along both sides, a skin of it on the top and the wings
    let crest = paint_for(Tone::SnowCrest);
    let snow = paint_for(Tone::Snow);
    for side in [-1.0f32, 1.0] {
        let y = MID_Y + side * HW;
        let mut x = X0 + 0.5;
        while x < X1 - 0.5 {
            let x2 = (x + 4.0).min(X1 - 0.5);
            if side < 0.0 && x2 > DOOR.0 - 0.5 && x < DOOR.1 + 0.5 {
                x = DOOR.1 + 0.5;
                continue;
            }
            if side > 0.0 && x2 > 827.5 && x < 836.5 {
                // under the north wing the snow lies lower
                x = 836.5;
                continue;
            }
            let h = 0.35 + 0.25 * ((x * 0.7).sin() * 0.5 + 0.5);
            let foot = y + side * (1.4 + h);
            // the bank's top meets the skin where the belly curves in (its 1.3 m corner)
            let z = 12.0 + h;
            let skin = MID_Y + side * (HW - 1.3 + (1.3f32.powi(2) - (BELLY + 1.3 - z).powi(2)).max(0.0).sqrt() - 0.03);
            let prof = [
                Vec2::new(skin, 11.9),
                Vec2::new(skin, z),
                Vec2::new(y + side * 0.5, 12.0 + h * 0.6),
                Vec2::new(foot, 11.9),
            ];
            for k in 1..3 {
                let (p, q) = (prof[k], prof[k + 1]);
                let n = Vec3::new(0.0, side * (q.y - p.y).abs().max(0.1), 1.0);
                m.poly(
                    snow,
                    &[Vec3::new(x, p.x, p.y), Vec3::new(x2, p.x, p.y), Vec3::new(x2, q.x, q.y), Vec3::new(x, q.x, q.y)],
                    n,
                );
            }
            for (xe, f) in [(x, -1.0f32), (x2, 1.0)] {
                m.poly(snow, &prof.map(|p| Vec3::new(xe, p.x, p.y)), Vec3::X * f);
            }
            x = x2 + 0.6;
        }
    }
    // a skin of snow on the fuselage's top, in patches
    let mut x = X0 + 1.0;
    while x < X1 - 1.0 {
        let len = 3.0 + 2.0 * ((x * 1.3).sin() * 0.5 + 0.5);
        m.cuboid(
            crest,
            Vec3::new(x, MID_Y - 1.6, FUSELAGE_TOP),
            Vec3::new((x + len).min(X1 - 1.0), MID_Y + 1.5, FUSELAGE_TOP + 0.06),
        );
        x += len + 1.5;
    }
    // drifted over the buried tip of the south wing
    let rise = |y: f32| 11.8 + (15.0 - 11.8) * (y - 492.0) / (512.85 - 492.0);
    let (x0, x1) = (827.6, 836.4);
    let pts = [(491.0, 11.9), (492.0, 12.25), (493.6, rise(493.6) + 0.06), (495.0, rise(495.0) + 0.02)];
    for k in 0..3 {
        let ((ya, za), (yb, zb)) = (pts[k], pts[k + 1]);
        m.poly(
            snow,
            &[Vec3::new(x0, ya, za), Vec3::new(x1, ya, za), Vec3::new(x1, yb, zb), Vec3::new(x0, yb, zb)],
            Vec3::new(0.0, za - zb, yb - ya),
        );
    }
    for (xe, f) in [(x0, -1.0f32), (x1, 1.0)] {
        let face: Vec<Vec3> =
            pts.iter().map(|&(y, z)| Vec3::new(xe, y, z)).chain([Vec3::new(xe, 495.0, 11.9)]).collect();
        m.poly(snow, &face, Vec3::X * f);
    }
}
