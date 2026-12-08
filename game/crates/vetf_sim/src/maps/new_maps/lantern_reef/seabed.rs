//! The seabed round the city: the sand (the city's square round the ring is built in `city`), the channel and the
//! moon pool's well, the reef's slope and plateau in the north, the bommies, the Pipe Road, the wreck Kittiwake, the
//! vent field, the kelp pens' anchor blocks, the two snorkel bells, and the bounds and the ceiling.

use super::city::SAND_SQUARE;
use super::geom::{Poly, Prism, Slope, dir, ngon, orect, rect, subtract_all};
use super::layout::*;
use super::water::{Cell, Surface};
use super::{Dist, Kit, Role};
use crate::movement::collision::Look;
use glam::Vec2;

fn sand(k: &mut Kit) {
    let (sx0, sy0, sx1, sy1) = SAND_SQUARE;
    let (cx0, cy0, cx1, cy1) = SUB_CHANNEL;
    let (px0, py0, px1, py1) = MOON_POOL;
    let (r0, r1) = REEF_SLOPE;
    let holes: Vec<Poly> = vec![rect(sx0, sy0, sx1, sy1), rect(cx0, cy0, cx1, cy1), rect(px0, py0, px1, py1)];
    for p in subtract_all(&rect(SITE.0, SITE.1, SITE.2, r0), &holes) {
        k.prism(Role::Sand, Look::Ground, Prism::flat(p, GROUND_BOTTOM, 0.0));
    }
    let slope = Slope::between(v(0.0, r0), 0.0, v(0.0, r1), REEF_TOP);
    k.prism(Role::Reef, Look::Ground, Prism::sloped(rect(SITE.0, r0, SITE.2, r1), Slope::flat(GROUND_BOTTOM), slope));
    k.prism(Role::Reef, Look::Ground, Prism::flat(rect(SITE.0, r1, SITE.2, SITE.3), GROUND_BOTTOM, REEF_TOP));
}

/// A rock or coral lump: two stacked octagons, sunk into the ground on a slope.
fn lump(k: &mut Kit, role: Role, look: Look, c: Vec2, r: f32, h: f32) {
    let base = seabed_z(c.y - r) - 0.3;
    let top = seabed_z(c.y) + h;
    k.prism(role, look, Prism::flat(ngon(c, r, 8, 22.5), base, top - h * 0.4));
    k.prism(role, look, Prism::flat(ngon(c, r * 0.6, 8, 0.0), top - h * 0.4, top));
}

fn pipe_road(k: &mut Kit) {
    for w in PIPE_ROAD.windows(2) {
        let (a, b) = (w[0], w[1]);
        k.prism(Role::Pipe, Look::Metal, Prism::flat(orect(a, b, 0.8), 0.3, 1.9));
        let d = (b - a).normalize();
        let len = a.distance(b);
        let mut s = 10.0;
        while s < len - 2.0 {
            let p = a + d * s;
            k.prism(Role::Saddle, Look::Concrete, Prism::flat(orect(p - d * 0.5, p + d * 0.5, 1.2), 0.0, 0.3));
            s += 20.0;
        }
    }
    // valve housings beside the pipe (north of it)
    for x in [380.0, 280.0, 240.0] {
        k.solid(Role::Valve, Look::Metal, rect(x - 1.0, 136.0, x + 1.0, 138.0), 0.0, 2.5);
    }
}

fn wreck(k: &mut Kit) {
    let (x, y, len, beam, heading) = WRECK;
    let c = v(x, y);
    let d = dir(heading);
    let side = d.perp();
    let at = |s: f32| c + d * s;
    let h = beam / 2.0;
    let (s0, s1) = (-len / 2.0 + 18.0, len / 2.0 - 16.0);
    // the stern: the hull's block and the wheelhouse on it, set to one side
    k.prism(Role::WreckHull, Look::Metal, Prism::flat(orect(at(-len / 2.0), at(s0), h), 0.0, 8.0));
    k.prism(
        Role::WreckHull,
        Look::Metal,
        Prism::flat(orect(at(-len / 2.0 + 3.0) + side * 1.5, at(s0 - 4.0) + side * 1.5, h - 3.0), 8.0, 12.0),
    );
    // the hold: the two sides, open between, their tops sinking toward the break (the keel lies tilted), each side
    // holed where the plates rotted through (gaps to walk in by)
    let top = Slope::between(at(s0), 7.5, at(s1), 4.5);
    for (s, gaps) in [(1.0, [(-6.0, -3.0), (4.0, 7.0)]), (-1.0, [(-1.5, 1.5), (8.0, 11.0)])] {
        let mut cuts = vec![s0];
        for (g0, g1) in gaps {
            cuts.extend([g0, g1]);
        }
        cuts.push(s1);
        for w in cuts.chunks(2) {
            let (a, b) = (at(w[0]) + side * s * (h - 0.3), at(w[1]) + side * s * (h - 0.3));
            k.prism(Role::WreckHull, Look::Metal, Prism::sloped(orect(a, b, 0.3), Slope::flat(0.0), top));
        }
    }
    // the bow: broken off 2 m past the hold, knocked 9 degrees round, its deck sloping down to the stem
    let d2 = dir(heading + 9.0);
    let side2 = d2.perp();
    let root = at(s1 + 2.0);
    let tip = root + d2 * (len / 2.0 - s1 - 2.0);
    let bow = super::geom::ccw(vec![root + side2 * h, root - side2 * h, tip - side2 * 1.5, tip + side2 * 1.5]);
    k.prism(Role::WreckHull, Look::Metal, Prism::sloped(bow, Slope::flat(0.0), Slope::between(root, 6.5, tip, 2.5)));
}

fn bells(k: &mut Kit) {
    for (i, &(x, y, z)) in BELLS.iter().enumerate() {
        let c = v(x, y);
        let ring = ngon(c, BELL_R, 12, 15.0);
        // the door faces the city: south for the north bell, north for the south one
        let door = if i == 0 { 270.0 } else { 90.0 };
        let ring_out = super::geom::offset(&ring, 0.3);
        let n = ring.len();
        for j in 0..n {
            let mid = ((j as f32 + 0.5) * 30.0 + 15.0).rem_euclid(360.0);
            let q = super::geom::ccw(vec![ring[j], ring[(j + 1) % n], ring_out[(j + 1) % n], ring_out[j]]);
            let off = (mid - door + 540.0).rem_euclid(360.0) - 180.0;
            let z0 = if off.abs() < 20.0 { z + 2.4 } else { z };
            k.prism(Role::Bell, Look::Metal, Prism::flat(q, z0, z + 6.0));
        }
        k.prism(Role::Bell, Look::Metal, Prism::flat(ring_out.clone(), z + 6.0, z + 6.3));
        // the air pocket's platform and a step up to it
        k.prism(Role::Bell, Look::Metal, Prism::flat(ngon(c, 2.0, 12, 15.0), z, z + BELL_POCKET));
        let s = c + dir(door) * 2.6;
        k.prism(
            Role::Bell,
            Look::Metal,
            Prism::flat(orect(s - dir(door) * 0.5, s + dir(door) * 0.4, 0.9), z, z + BELL_POCKET / 2.0),
        );
        k.cell(Cell::new(ring, z - 0.5, z + 6.0, Surface::Fixed(z + BELL_POCKET)));
    }
}

fn bounds(k: &mut Kit) {
    let (x0, y0, x1, y1) = (SITE.0, SITE.1, PLAY_X1, SITE.3);
    let (zb, zt) = (GROUND_BOTTOM, CEILING + 1.0);
    k.clip(rect(x0 - 1.0, y0 - 1.0, x0, y1 + 1.0), zb, zt);
    k.clip(rect(x1, y0 - 1.0, x1 + 1.0, y1 + 1.0), zb, zt);
    k.clip(rect(x0, y0 - 1.0, x1, y0), zb, zt);
    k.clip(rect(x0, y1, x1, y1 + 1.0), zb, zt);
    let c = COMMONS.c;
    let shaft = rect(c.x - 2.75, c.y - 2.75, c.x + 2.75, c.y + 2.75);
    for p in subtract_all(&rect(x0, y0, x1, y1), &[shaft]) {
        k.clip(p, CEILING, CEILING + 1.0);
    }
}

pub(super) fn build(k: &mut Kit) {
    k.dist = Dist::Seabed;
    sand(k);
    for &(x, y, r) in &BOMMIES {
        lump(k, Role::Coral, Look::Rock, v(x, y), r * 0.5, 3.0 + r * 0.25);
    }
    for p in VENTS {
        lump(k, Role::Rock, Look::Rock, p, 1.6, 6.0);
    }
    for p in PENS {
        k.solid(Role::AnchorBlock, Look::Concrete, rect(p.x - 1.0, p.y - 1.0, p.x + 1.0, p.y + 1.0), 0.0, 1.5);
    }
    pipe_road(k);
    wreck(k);
    bells(k);
    bounds(k);
}
