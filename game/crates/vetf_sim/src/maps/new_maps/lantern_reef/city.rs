//! The city: the domes (the Commons, the Greenhouse, the junction nodes, the Bubbles), the glass tubes between them,
//! the concrete buildings (the Archive, the Wet Dock, the Dry Dock, the Ventworks, the Capsule Bay) and the Undercroft
//! (the buried Ballast Ring, the Pump Hall, the sea-gate passages and the node stairs down to it), with the sand round
//! and over the ring. Every dry room is a water cell ([`super::water`]).

use super::breach;
use super::geom::{
    Poly, Prism, Slope, ccw, clip, dir, ngon, offset, orect, out_normal, rect, strip_span, subtract_all,
};
use super::layout::*;
use super::water::{Cell, Surface};
use super::{Dist, Kit, Role};
use crate::level::Zipline;
use crate::maps::design;
use crate::movement::collision::Look;
use glam::Vec2;

/// An opening in a wall's edge: metres along its inner face, and its heights.
#[derive(Debug, Clone, Copy)]
struct Cut {
    s0: f32,
    s1: f32,
    z0: f32,
    z1: f32,
}

/// The part of an edge's wall quad (inner `a`-`b`, outer `oa`-`ob`) between `s0` and `s1` along the inner face; an
/// end at the corner keeps its mitre.
fn seg(a: Vec2, b: Vec2, oa: Vec2, ob: Vec2, s0: f32, s1: f32) -> Poly {
    let l = a.distance(b);
    let u = (b - a) / l.max(1e-6);
    let mut p = ccw(vec![a, b, ob, oa]);
    if s1 < l - 1e-3 {
        p = clip(&p, a + u * s1, u);
    }
    if s0 > 1e-3 && !p.is_empty() {
        p = clip(&p, a + u * s0, -u);
    }
    p
}

/// What a wall is made of.
#[derive(Debug, Clone, Copy)]
enum Mat {
    Glass,
    Solid(Look),
}

fn put(k: &mut Kit, role: Role, mat: Mat, p: Prism) {
    match mat {
        Mat::Glass => k.glass(role, p),
        Mat::Solid(look) => k.prism(role, look, p),
    }
}

/// A flat solid on `pts` with `holes` taken out.
fn solid_minus(k: &mut Kit, role: Role, mat: Mat, pts: &Poly, z0: f32, z1: f32, holes: &[Poly]) {
    for p in subtract_all(pts, holes) {
        put(k, role, mat, Prism::flat(p, z0, z1));
    }
}

/// A ring of walls on the convex `inner` face (counter-clockwise), `t` thick outward, from `z0` to `z1`, with the
/// openings `cuts` gives for each edge (index, inner corners).
fn wall_ring(
    k: &mut Kit,
    role: Role,
    mat: Mat,
    inner: &Poly,
    t: f32,
    z0: f32,
    z1: f32,
    cuts: &dyn Fn(usize, Vec2, Vec2) -> Vec<Cut>,
) {
    let outer = offset(inner, t);
    let n = inner.len();
    for i in 0..n {
        let (a, b, oa, ob) = (inner[i], inner[(i + 1) % n], outer[i], outer[(i + 1) % n]);
        let l = a.distance(b);
        let mut cs: Vec<Cut> = cuts(i, a, b)
            .into_iter()
            .map(|c| Cut { s0: c.s0.max(0.0), s1: c.s1.min(l), ..c })
            .filter(|c| c.s1 - c.s0 > 1e-3)
            .collect();
        cs.sort_by(|x, y| x.s0.total_cmp(&y.s0));
        // overlapping openings become one
        let mut merged: Vec<Cut> = Vec::new();
        for c in cs {
            match merged.last_mut() {
                Some(m) if c.s0 <= m.s1 => {
                    m.s1 = m.s1.max(c.s1);
                    m.z0 = m.z0.min(c.z0);
                    m.z1 = m.z1.max(c.z1);
                }
                _ => merged.push(c),
            }
        }
        let mut at = 0.0;
        for c in &merged {
            if c.s0 > at + 1e-3 {
                put(k, role, mat, Prism::flat(seg(a, b, oa, ob, at, c.s0), z0, z1));
            }
            let p = seg(a, b, oa, ob, c.s0, c.s1);
            if c.z0 > z0 + 1e-3 {
                put(k, role, mat, Prism::flat(p.clone(), z0, c.z0.min(z1)));
            }
            if c.z1 < z1 - 1e-3 {
                put(k, role, mat, Prism::flat(p, c.z1.max(z0), z1));
            }
            at = c.s1;
        }
        if l - at > 1e-3 {
            put(k, role, mat, Prism::flat(seg(a, b, oa, ob, at, l), z0, z1));
        }
    }
}

fn no_cuts(_: usize, _: Vec2, _: Vec2) -> Vec<Cut> {
    Vec::new()
}

// ---------------------------------------------------------------------------------------------- rooms and tubes

/// A room a tube ends at: a dome (the tube runs to its centre) or a building's door (a point on its outer face).
#[derive(Debug, Clone, Copy)]
enum End {
    Dome(DomeDef),
    Door(BoxDef, Vec2),
}

impl End {
    fn point(&self) -> Vec2 {
        match self {
            End::Dome(d) => d.c,
            End::Door(_, p) => *p,
        }
    }

    fn inner(&self) -> Poly {
        match self {
            End::Dome(d) => dome_ring(d, 0),
            End::Door(b, _) => box_inner(b),
        }
    }

    fn outer(&self) -> Poly {
        match self {
            End::Dome(d) => offset(&dome_ring(d, 0), GLASS_T),
            End::Door(b, _) => box_outer(b),
        }
    }

    fn name(&self) -> &'static str {
        match self {
            End::Dome(d) => d.name,
            End::Door(b, _) => b.name,
        }
    }
}

/// A glass tube on stilts: inner half width, wall top (the roof is on it).
#[derive(Debug, Clone, Copy)]
struct Tube {
    a: End,
    b: End,
    half: f32,
    top: f32,
}

const SPOKE: (f32, f32) = (3.0, 8.5);
const GALLERY: (f32, f32) = (2.5, 8.5);
const LINK: (f32, f32) = (2.0, 7.5);

fn bubble(name: &str) -> DomeDef {
    *BUBBLES.iter().find(|b| b.name == name).expect("a bubble")
}

fn tubes() -> Vec<Tube> {
    let t = |a: End, b: End, (half, top): (f32, f32)| Tube { a, b, half, top };
    let dome = End::Dome;
    let (_, pg_top) = breach::PIPE_GALLERY;
    let y = breach::PIPE_GALLERY_Y;
    vec![
        t(dome(COMMONS), dome(N_NODE), SPOKE),
        t(dome(N_NODE), End::Door(ARCHIVE, v(300.0, ARCHIVE.r.1)), SPOKE),
        t(dome(COMMONS), dome(S_NODE), SPOKE),
        t(dome(S_NODE), End::Door(WET_DOCK, v(300.0, WET_DOCK.r.3)), SPOKE),
        t(dome(COMMONS), dome(E_NODE), SPOKE),
        t(dome(E_NODE), dome(bubble("b1")), SPOKE),
        t(dome(COMMONS), dome(W_NODE), SPOKE),
        t(dome(W_NODE), dome(GREENHOUSE), SPOKE),
        t(End::Door(ARCHIVE, v(ARCHIVE.r.2, 410.0)), dome(GALLERY_NODE), GALLERY),
        t(dome(GALLERY_NODE), dome(bubble("b5")), GALLERY),
        t(End::Door(WET_DOCK, v(WET_DOCK.r.0, 86.0)), End::Door(DRY_DOCK, v(DRY_DOCK.r.2, 86.0)), LINK),
        t(End::Door(WET_DOCK, v(WET_DOCK.r.2, y)), End::Door(VENTWORKS, v(VENTWORKS.r.0, y)), (LINK.0, pg_top)),
        t(dome(bubble("b1")), dome(bubble("b2")), LINK),
        t(dome(bubble("b1")), dome(bubble("b3")), breach::BUBBLE_TUBE),
        t(dome(bubble("b2")), dome(bubble("b4")), LINK),
        t(dome(bubble("b2")), dome(bubble("b5")), LINK),
        t(dome(bubble("b3")), dome(bubble("b6")), LINK),
        t(dome(bubble("b4")), dome(bubble("b6")), LINK),
        t(dome(bubble("b6")), End::Door(CAPSULE_BAY, v(CAPSULE_BAY.r.0, 345.0)), LINK),
    ]
}

/// The openings the tubes make in room `name`'s wall edge `a`-`b`: the tube's width, from the floor to its roof.
fn tube_cuts(name: &str, a: Vec2, b: Vec2) -> Vec<Cut> {
    let mut out = Vec::new();
    let mid = (a + b) / 2.0;
    for t in tubes() {
        for (here, there) in [(t.a, t.b), (t.b, t.a)] {
            if here.name() != name {
                continue;
            }
            let (p, o) = (here.point(), there.point());
            let l = p.distance(o);
            let d = (p - o) / l;
            // the near wall only (a dome's far side is past its centre)
            if (mid - o).dot(d) > l + 1.0 {
                continue;
            }
            if let Some((s0, s1)) = strip_span(a, b, o, d, t.half) {
                out.push(Cut { s0, s1, z0: FLOOR, z1: t.top + ROOF_T });
            }
        }
    }
    out
}

/// Tier `j`'s inner corners.
fn dome_ring(d: &DomeDef, j: usize) -> Poly {
    ngon(d.c, d.tiers[j].0, d.n, d.phase)
}

fn box_outer(b: &BoxDef) -> Poly {
    let (x0, y0, x1, y1) = b.r;
    rect(x0, y0, x1, y1)
}

fn box_inner(b: &BoxDef) -> Poly {
    let (x0, y0, x1, y1) = b.r;
    rect(x0 + WALL_T, y0 + WALL_T, x1 - WALL_T, y1 - WALL_T)
}

/// A glass dome from `floor`: each tier's panels (tier 0 with `cuts`), the roof rings and the cap (less `hole`).
fn dome(k: &mut Kit, d: &DomeDef, floor: f32, cuts: &dyn Fn(usize, Vec2, Vec2) -> Vec<Cut>, hole: Option<Poly>) {
    for (j, &(_, top)) in d.tiers.iter().enumerate() {
        let inner = dome_ring(d, j);
        let outer = offset(&inner, GLASS_T);
        let z0 = if j == 0 { floor } else { d.tiers[j - 1].1 };
        let c: &dyn Fn(usize, Vec2, Vec2) -> Vec<Cut> = if j == 0 { cuts } else { &no_cuts };
        wall_ring(k, Role::Glass, Mat::Glass, &inner, GLASS_T, z0, top - ROOF_T, c);
        if j + 1 < d.tiers.len() {
            let next = dome_ring(d, j + 1);
            let n = d.n;
            for i in 0..n {
                let q = ccw(vec![next[i], next[(i + 1) % n], outer[(i + 1) % n], outer[i]]);
                k.glass(Role::GlassRoof, Prism::flat(q, top - ROOF_T, top));
            }
        } else {
            let holes: Vec<Poly> = hole.iter().cloned().collect();
            for p in subtract_all(&outer, &holes) {
                k.glass(Role::GlassRoof, Prism::flat(p, top - ROOF_T, top));
            }
        }
    }
}

/// Things the stilts keep clear of: the Pipe Road.
fn stilt_clear(p: Vec2) -> bool {
    PIPE_ROAD.windows(2).all(|w| {
        let (a, b) = (w[0], w[1]);
        let u = (b - a).normalize();
        let s = (p - a).dot(u).clamp(0.0, a.distance(b));
        (a + u * s).distance(p) > 2.0
    })
}

fn tube(k: &mut Kit, t: &Tube, weak: &[Poly]) {
    let (a, b) = (t.a.point(), t.b.point());
    let d = (b - a).normalize();
    let side = d.perp();
    let (ia, ib) = (t.a.inner(), t.b.inner());
    let (oa, ob) = (t.a.outer(), t.b.outer());
    let outers = [oa.clone(), ob.clone()];
    let band = orect(a, b, t.half + GLASS_T);
    // the deck, the roof, the side walls (less the breach's weak panels: movers)
    for p in subtract_all(&band, &outers) {
        k.prism(Role::Deck, Look::Floor, Prism::flat(p.clone(), FLOOR - 0.4, FLOOR));
        k.glass(Role::GlassRoof, Prism::flat(p, t.top, t.top + ROOF_T));
    }
    let mut holes = vec![ia.clone(), ib.clone()];
    holes.extend(weak.iter().cloned());
    for s in [1.0, -1.0] {
        let w = ccw(vec![
            a + side * s * t.half,
            b + side * s * t.half,
            b + side * s * (t.half + GLASS_T),
            a + side * s * (t.half + GLASS_T),
        ]);
        for p in subtract_all(&w, &holes) {
            k.glass(Role::Glass, Prism::flat(p, FLOOR, t.top));
        }
    }
    // stilts every 12 m, both sides, outside the rooms
    let len = a.distance(b);
    let mut s = 6.0;
    while s < len {
        let m = a + d * s;
        for q in [m + side * (t.half - 0.2), m - side * (t.half - 0.2)] {
            let foot = rect(q.x - 0.2, q.y - 0.2, q.x + 0.2, q.y + 0.2);
            let inside = outers.iter().any(|o| !super::geom::intersect(o, &offset(&foot, 0.5)).is_empty());
            if !inside && stilt_clear(q) {
                k.solid(Role::Stilt, Look::Metal, foot, 0.0, FLOOR - 0.4);
            }
        }
        s += 12.0;
    }
    for p in subtract_all(&orect(a, b, t.half), &[ia, ib]) {
        k.cell(Cell::new(p, FLOOR - 0.5, t.top, Surface::Dry));
    }
}

// ---------------------------------------------------------------------------------------------- the Undercroft

/// A node's stair down to the Ballast Ring: its head (on the node's floor), the way down (along the ring), its half
/// width and its run.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Stair {
    pub node: Vec2,
    pub a: Vec2,
    pub d: Vec2,
    pub half: f32,
    pub run: f32,
}

impl Stair {
    pub fn at(&self, s: f32) -> Vec2 {
        self.a + self.d * s
    }

    /// The stair's footprint from `s0` to `s1`, `half` either side.
    pub fn strip(&self, s0: f32, s1: f32, half: f32) -> Poly {
        orect(self.at(s0), self.at(s1), half)
    }

    pub fn surface(&self) -> Slope {
        Slope::between(self.a, FLOOR, self.at(self.run), RING_FLOOR)
    }

    /// Where the hood over its open part ends (the ring's roof is over it from there).
    pub fn hood_end(&self) -> f32 {
        let slope = (FLOOR - RING_FLOOR) / self.run;
        // headroom of 2 m under the ring's roof for a whole player box on the slope (its back is higher)
        (FLOOR - (RING_ROOF - 2.0)) / slope + 1.2
    }

    /// The door across its head (shut while the water moves: a mover).
    pub fn door(&self) -> Prism {
        Prism::flat(self.strip(-0.25, -0.05, self.half), FLOOR, FLOOR + 2.4)
    }
}

/// The ring's centre line and a point on it at `deg`.
const RING_MID: f32 = (RING_IN + RING_OUT) / 2.0;

fn ring_point(r: f32, deg: f32) -> Vec2 {
    COMMONS.c + dir(deg) * r
}

/// The four junction nodes' stairs.
pub fn junction_stairs() -> Vec<Stair> {
    JUNCTIONS
        .iter()
        .map(|n| {
            let rel = n.c - COMMONS.c;
            let deg = rel.y.atan2(rel.x).to_degrees();
            let step = 360.0 / RING_N as f32;
            let d = (ring_point(RING_MID, deg + step) - ring_point(RING_MID, deg)).normalize();
            let radial = rel.normalize();
            Stair { node: n.c, a: n.c - radial * 1.2 + d * 3.2, d, half: 1.1, run: 11.0 }
        })
        .collect()
}

/// A passage from the ring (or the Pump Hall) out to a sea gate's mouth on the sand: its start and mouth, the floor's
/// slope and where its roof (and gate) ends.
#[derive(Debug, Clone, Copy)]
struct Passage {
    a: Vec2,
    b: Vec2,
    floor: f32,
    roof_end: f32,
}

impl Passage {
    fn at(&self, s: f32) -> Vec2 {
        self.a + (self.b - self.a).normalize() * s
    }

    fn slope(&self) -> Slope {
        Slope::between(self.a, self.floor, self.b, 0.0)
    }
}

fn hall_in() -> Poly {
    let (d0, d1) = PUMP_DEG;
    let (r0, r1) = PUMP_R;
    ccw(vec![ring_point(r0, d0), ring_point(r1, d0), ring_point(r1, d1), ring_point(r0, d1)])
}

fn passages() -> Vec<Passage> {
    let mut out = Vec::new();
    for &g in &SEA_GATES {
        let (start, floor, mouth) = if (g - 135.0).abs() < 1e-3 {
            // the Pump Hall's own: from its outer wall
            let apothem = PUMP_R.1 * ((PUMP_DEG.1 - PUMP_DEG.0) / 2.0).to_radians().cos();
            (apothem + 0.4, PUMP_FLOOR, GATE_MOUTH_R + 2.0)
        } else {
            (RING_OUT + 0.4, RING_FLOOR, GATE_MOUTH_R)
        };
        let a = ring_point(start, g);
        let b = ring_point(mouth, g);
        let len = mouth - start;
        // 1.2 m short of where the slope meets 2 m under the roof: a player's head clears its edge
        let roof_end = (RING_ROOF - 2.0 - floor) / (0.0 - floor) * len - 1.2;
        out.push(Passage { a, b, floor, roof_end });
    }
    out
}

/// The sea gates (movers: open only while the ring is flooded).
pub fn sea_gates() -> Vec<Prism> {
    passages()
        .iter()
        .map(|p| {
            Prism::sloped(
                orect(p.at(p.roof_end - 0.6), p.at(p.roof_end - 0.2), GATE_HALF),
                p.slope(),
                Slope::flat(RING_ROOF),
            )
        })
        .collect()
}

/// A trapezoid between two polygons with the same corners' rays.
fn trap(p: &Poly, q: &Poly, i: usize) -> Poly {
    let n = p.len();
    ccw(vec![p[i], p[(i + 1) % n], q[(i + 1) % n], q[i]])
}

/// The square round the ring where the sand is built here (the seabed builds the rest).
pub const SAND_SQUARE: (f32, f32, f32, f32) = (214.0, 154.0, 386.0, 326.0);

fn undercroft(k: &mut Kit) {
    k.dist = Dist::Undercroft;
    let c = COMMONS.c;
    let ring_in = ngon(c, RING_IN, RING_N, 0.0);
    let ring_out = ngon(c, RING_OUT, RING_N, 0.0);
    let d_in = offset(&ring_in, -0.4);
    let d_out = offset(&ring_out, 0.4);
    let hin = hall_in();
    let hout = offset(&hin, 0.4);
    let stairs = junction_stairs();
    let pass = passages();
    let pass_holes: Vec<Poly> = pass.iter().map(|p| orect(p.at(-0.6), p.b, GATE_HALF)).collect();
    let stair_holes: Vec<Poly> = stairs.iter().map(|s| s.strip(0.0, s.hood_end(), s.half)).collect();
    let step = 360.0 / RING_N as f32;
    let concrete = Mat::Solid(Look::Concrete);
    for i in 0..RING_N {
        let deg = (i as f32 + 0.5) * step;
        if deg > PUMP_DEG.0 && deg < PUMP_DEG.1 {
            continue;
        }
        let hall = [hout.clone()];
        solid_minus(k, Role::Floor, concrete, &trap(&d_in, &d_out, i), GROUND_BOTTOM, RING_FLOOR, &hall);
        solid_minus(k, Role::Wall, concrete, &trap(&d_in, &ring_in, i), RING_FLOOR, RING_ROOF, &hall);
        let mut outer_holes = pass_holes.clone();
        outer_holes.push(hout.clone());
        solid_minus(k, Role::Wall, concrete, &trap(&ring_out, &d_out, i), RING_FLOOR, RING_ROOF, &outer_holes);
        let mut roof_holes = stair_holes.clone();
        roof_holes.push(hout.clone());
        solid_minus(k, Role::Roof, concrete, &trap(&d_in, &d_out, i), RING_ROOF, 0.0, &roof_holes);
        for p in subtract_all(&trap(&ring_in, &ring_out, i), &[hin.clone()]) {
            k.cell(Cell::new(p, RING_FLOOR, RING_ROOF, Surface::Flood));
        }
    }
    // the Pump Hall: walls with the ring's tunnel through its two radial ends and its passage out, ramps down
    let (d0, d1) = PUMP_DEG;
    let hall_pass = pass.iter().find(|p| (p.floor - PUMP_FLOOR).abs() < 1e-3).copied();
    let radial_ends =
        [(ring_point(RING_IN, d0), ring_point(RING_OUT, d0)), (ring_point(RING_IN, d1), ring_point(RING_OUT, d1))];
    let hall_cuts = move |_: usize, a: Vec2, b: Vec2| -> Vec<Cut> {
        let u = (b - a).normalize();
        let mut out = Vec::new();
        for (p, q) in radial_ends {
            if (p - a).perp_dot(u).abs() < 0.05 && (q - a).perp_dot(u).abs() < 0.05 {
                let (s0, s1) = ((p - a).dot(u), (q - a).dot(u));
                out.push(Cut { s0: s0.min(s1), s1: s0.max(s1), z0: RING_FLOOR, z1: RING_ROOF });
            }
        }
        if let Some(h) = hall_pass {
            let d = (h.b - h.a).normalize();
            if let Some((s0, s1)) = strip_span(a, b, h.b, -d, GATE_HALF) {
                out.push(Cut { s0, s1, z0: PUMP_FLOOR, z1: RING_ROOF });
            }
        }
        out
    };
    wall_ring(k, Role::Wall, concrete, &hin, 0.4, PUMP_FLOOR, RING_ROOF, &hall_cuts);
    k.solid(Role::Floor, Look::Concrete, hout.clone(), GROUND_BOTTOM, PUMP_FLOOR);
    k.solid(Role::Roof, Look::Concrete, hout.clone(), RING_ROOF, 0.0);
    let hc = super::geom::centre(&hin);
    for (p, q) in radial_ends {
        let n = {
            let e = (q - p).normalize();
            let n = e.perp();
            if (hc - p).dot(n) > 0.0 { n } else { -n }
        };
        let foot = ccw(vec![p, q, q + n * 5.0, p + n * 5.0]);
        let top = Slope::between(p, RING_FLOOR, p + n * 5.0, PUMP_FLOOR);
        k.prism(Role::Ramp, Look::Concrete, Prism::sloped(foot, Slope::flat(PUMP_FLOOR), top));
    }
    k.cell(Cell::new(hin.clone(), PUMP_FLOOR, RING_ROOF, Surface::Flood));
    // the passages: a ramp up to the sand, roofed as far as the gate
    for p in &pass {
        let foot = orect(p.a, p.b, GATE_HALF);
        k.prism(Role::Ramp, Look::Concrete, Prism::sloped(foot, Slope::flat(GROUND_BOTTOM), p.slope()));
        k.solid(Role::Roof, Look::Concrete, orect(p.a, p.at(p.roof_end), GATE_HALF), RING_ROOF, 0.0);
        k.cell(Cell::new(
            orect(p.at(-0.6), p.at(p.roof_end - 0.2), GATE_HALF),
            p.floor - 0.1,
            RING_ROOF,
            Surface::Flood,
        ));
    }
    // the node stairs: a solid flight down along the ring, a hood over the part outside the node
    for s in &stairs {
        let node = JUNCTIONS.iter().find(|n| n.c == s.node).expect("a node");
        let node_out = offset(&dome_ring(node, 0), GLASS_T);
        k.prism(
            Role::Stair,
            Look::Concrete,
            Prism::sloped(s.strip(0.0, s.run, s.half), Slope::flat(RING_FLOOR), s.surface()),
        );
        let he = s.hood_end();
        // high enough that a player walking up the stair's last steps clears it
        let hood_top = FLOOR + 2.6;
        for side in [1.0, -1.0] {
            let w = ccw(vec![
                s.at(0.0) + s.d.perp() * side * s.half,
                s.at(he) + s.d.perp() * side * s.half,
                s.at(he) + s.d.perp() * side * (s.half + 0.3),
                s.at(0.0) + s.d.perp() * side * (s.half + 0.3),
            ]);
            solid_minus(k, Role::Wall, concrete, &w, 0.0, hood_top, &[node_out.clone()]);
        }
        solid_minus(k, Role::Roof, concrete, &s.strip(0.0, he, s.half), hood_top, hood_top + 0.3, &[node_out.clone()]);
        k.solid(Role::Wall, Look::Concrete, s.strip(he, he + 0.3, s.half + 0.3), 0.0, hood_top);
        k.cell(Cell::new(s.strip(-0.3, s.run, s.half + 0.3), RING_FLOOR, FLOOR + 0.5, Surface::Flood));
    }
    // the sand inside the square: the disc in the ring, and the wedges between the ring and the square
    k.dist = Dist::Seabed;
    let (x0, y0, x1, y1) = SAND_SQUARE;
    let sq = rect(x0, y0, x1, y1);
    let mut holes = vec![hout.clone()];
    // from inside the ring's outer wall: the wall's faces are a polygon's, the passage's start a straight line
    holes.extend(pass.iter().map(|p| orect(p.at(-1.0), p.b, GATE_HALF)));
    solid_minus(k, Role::Sand, Mat::Solid(Look::Ground), &d_in, GROUND_BOTTOM, 0.0, &holes);
    for i in 0..RING_N {
        let (pa, pb) = (d_out[i], d_out[(i + 1) % RING_N]);
        let (da, db) = ((pa - c).normalize(), (pb - c).normalize());
        let mut w = clip(&sq, c, -da.perp());
        if !w.is_empty() {
            w = clip(&w, c, db.perp());
        }
        if !w.is_empty() {
            w = clip(&w, pa, -out_normal(pa, pb));
        }
        if !w.is_empty() {
            solid_minus(k, Role::Sand, Mat::Solid(Look::Ground), &w, GROUND_BOTTOM, 0.0, &holes);
        }
    }
}

// ---------------------------------------------------------------------------------------------- the Commons

/// The Commons' ziplines: from the promenade (west and east) down to the island.
pub fn ziplines() -> Vec<Zipline> {
    [180.0, 0.0]
        .iter()
        .map(|&deg| {
            let a = COMMONS.c + dir(deg) * 41.3;
            let b = COMMONS.c + dir(deg) * 6.0;
            Zipline { a: design(a.x, a.y, 14.4), b: design(b.x, b.y, 8.2) }
        })
        .collect()
}

/// The arcade's passage sectors (every fourth; the others are shops).
fn is_passage(j: usize) -> bool {
    j % 4 == 0
}

/// The promenade's stairs: (vertex index, angle).
fn promenade_stairs() -> Vec<(usize, f32)> {
    let step = 360.0 / COMMONS.n as f32;
    PROMENADE_STAIRS.iter().map(|&a| (((a - COMMONS.phase) / step).round() as usize, a)).collect()
}

fn commons(k: &mut Kit) {
    k.dist = Dist::Commons;
    let d = COMMONS;
    let c = d.c;
    let n = d.n;
    let shaft = rect(c.x - 2.75, c.y - 2.75, c.x + 2.75, c.y + 2.75);
    dome(k, &d, FLOOR, &|_, a, b| tube_cuts(d.name, a, b), Some(shaft.clone()));
    let pond = ngon(c, POND_R, n, d.phase);
    let rim_out = offset(&pond, RIM_T);
    let dome_out = offset(&dome_ring(&d, 0), GLASS_T);
    let porch = |deg: f32, r0: f32, r1: f32| orect(c + dir(deg) * r0, c + dir(deg) * r1, PORCH_HALF);
    // the plinth (the park's and the arcade's floor), less the wet porches
    let porch_slots: Vec<Poly> = COMMONS_PORCHES.iter().map(|&g| porch(g, 42.5, 51.0)).collect();
    for i in 0..n {
        solid_minus(k, Role::Plinth, Mat::Solid(Look::Paving), &trap(&rim_out, &dome_out, i), 0.0, FLOOR, &porch_slots);
    }
    // each porch: the sand runs in under the glass (4 m of headroom), then a ramp climbs out of the pool to the floor
    for &g in &COMMONS_PORCHES {
        let top = Slope::between(c + dir(g) * 42.5, FLOOR, c + dir(g) * PORCH_RAMP_FOOT, 0.0);
        k.prism(Role::Ramp, Look::Concrete, Prism::sloped(porch(g, 42.5, PORCH_RAMP_FOOT), Slope::flat(0.0), top));
    }
    // the pond: floor, rim (gaps for the bridges), the island with the lift's pit, the bridges
    k.prism(Role::PondFloor, Look::Concrete, Prism::flat(pond.clone(), 0.0, POND_FLOOR));
    let bridge_edges: Vec<usize> = (0..4).map(|q| q * n / 4).collect();
    let rim_cuts = move |i: usize, a: Vec2, b: Vec2| -> Vec<Cut> {
        if bridge_edges.contains(&i) {
            let l = a.distance(b);
            vec![Cut { s0: l / 2.0 - 1.5, s1: l / 2.0 + 1.5, z0: POND_FLOOR, z1: RIM_TOP }]
        } else {
            Vec::new()
        }
    };
    wall_ring(k, Role::PondRim, Mat::Solid(Look::Concrete), &pond, RIM_T, 0.0, RIM_TOP, &rim_cuts);
    let island = ngon(c, ISLAND_R, 16, -11.25);
    let pit = rect(c.x - 2.25, c.y - 2.25, c.x + 2.25, c.y + 2.25);
    solid_minus(k, Role::Island, Mat::Solid(Look::Paving), &island, POND_FLOOR, ISLAND_Z, &[pit.clone()]);
    k.solid(Role::Island, Look::Concrete, pit, POND_FLOOR, ISLAND_Z - 0.4);
    let island_ap = ISLAND_R * (11.25f32).to_radians().cos();
    let rim_ap = POND_R * (180.0 / n as f32).to_radians().cos() + RIM_T;
    for q in 0..4 {
        let g = 90.0 * q as f32;
        let (p0, p1) = (c + dir(g) * island_ap, c + dir(g) * rim_ap);
        k.prism(
            Role::Bridge,
            Look::Paving,
            Prism::sloped(orect(p0, p1, 1.5), Slope::flat(POND_FLOOR), Slope::between(p0, ISLAND_Z, p1, FLOOR)),
        );
    }
    // the Glass Lift's cage posts and sleeve
    for (sx, sy) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
        let (x, y) = (c.x + sx * 2.6, c.y + sy * 2.6);
        k.solid(Role::LiftCage, Look::Metal, rect(x - 0.15, y - 0.15, x + 0.15, y + 0.15), ISLAND_Z, 16.0);
    }
    let (o, i) = (2.75, SHAFT_HALF);
    for p in [
        rect(c.x - o, c.y - o, c.x - i, c.y + o),
        rect(c.x + i, c.y - o, c.x + o, c.y + o),
        rect(c.x - i, c.y - o, c.x + i, c.y - i),
        rect(c.x - i, c.y + i, c.x + i, c.y + o),
    ] {
        k.glass(Role::LiftSleeve, Prism::flat(p, 16.0, SLEEVE_TOP));
    }
    k.glass(Role::LiftSleeve, Prism::flat(shaft.clone(), SLEEVE_TOP, SLEEVE_TOP + 0.4));
    // the Arcade: shop fronts with doors, the walls between, the promenade on top, its railing and stairs
    let front = ngon(c, ARCADE_R, n, d.phase);
    let front_out = offset(&front, 0.3);
    let back = dome_ring(&d, 0);
    let stairs = promenade_stairs();
    let stair_verts: Vec<usize> = stairs.iter().map(|s| s.0).collect();
    for j in 0..n {
        let (a, b) = (front[j], front[(j + 1) % n]);
        let l = a.distance(b);
        if !is_passage(j) {
            for (s0, s1, z0, z1) in [
                (0.0, l / 2.0 - 0.9, FLOOR, SHOP_TOP),
                (l / 2.0 + 0.9, l, FLOOR, SHOP_TOP),
                (l / 2.0 - 0.9, l / 2.0 + 0.9, 6.4, SHOP_TOP),
            ] {
                k.prism(
                    Role::ShopWall,
                    Look::Wall,
                    Prism::flat(seg(a, b, front_out[j], front_out[(j + 1) % n], s0, s1), z0, z1),
                );
            }
        }
        if !(is_passage(j) && is_passage((j + n - 1) % n)) {
            k.prism(Role::ShopWall, Look::Wall, Prism::flat(orect(front_out[j], back[j], 0.15), FLOOR, SHOP_TOP));
        }
        k.prism(Role::Promenade, Look::Concrete, Prism::flat(trap(&front, &back, j), SHOP_TOP, PROMENADE_Z));
        // the railing, with gaps at the stairs' heads and the ziplines' starts
        let mut gaps: Vec<(f32, f32)> = Vec::new();
        if stair_verts.contains(&j) {
            gaps.push((0.0, 1.6));
        }
        if stair_verts.contains(&((j + 1) % n)) {
            gaps.push((l - 1.6, l));
        }
        if j == 0 || j == n / 2 {
            gaps.push((l / 2.0 - 1.5, l / 2.0 + 1.5));
        }
        let rail_in = front.clone();
        let rail_out = offset(&front, 0.15);
        gaps.sort_by(|x, y| x.0.total_cmp(&y.0));
        let mut at = 0.0;
        for (g0, g1) in gaps.iter().copied().chain(std::iter::once((l, l))) {
            if g0 > at + 0.05 {
                k.prism(
                    Role::Railing,
                    Look::Metal,
                    Prism::flat(
                        seg(rail_in[j], rail_in[(j + 1) % n], rail_out[j], rail_out[(j + 1) % n], at, g0),
                        PROMENADE_Z,
                        PROMENADE_Z + 1.0,
                    ),
                );
            }
            at = g1;
        }
    }
    for &(_, g) in &stairs {
        let (p0, p1) = (c + dir(g) * STAIR_FOOT_R, c + dir(g) * ARCADE_R);
        k.prism(
            Role::Stair,
            Look::Concrete,
            Prism::sloped(orect(p0, p1, 1.5), Slope::flat(FLOOR), Slope::between(p0, FLOOR, p1, PROMENADE_Z)),
        );
    }
    // planters round the park
    for q in 0..8 {
        let p = c + dir(22.5 + 45.0 * q as f32) * 33.0;
        k.prism(Role::Planter, Look::Hedge, Prism::flat(ngon(p, 1.2, 8, 22.5), FLOOR, FLOOR + 0.9));
    }
    // water: the lift's shaft is dry above the sea, the pond, the porches' pools, the dome
    k.cell(Cell::new(
        rect(c.x - SHAFT_HALF, c.y - SHAFT_HALF, c.x + SHAFT_HALF, c.y + SHAFT_HALF),
        ISLAND_Z - 1.0,
        SLEEVE_TOP,
        Surface::Dry,
    ));
    k.cell(Cell::new(pond, 0.0, RIM_TOP, Surface::Fixed(ReefWater::pond())));
    for &g in &COMMONS_PORCHES {
        k.cell(Cell::new(porch(g, 42.5, 50.4), -1.0, FLOOR + 0.5, Surface::Fixed(FLOOR)));
    }
    k.cell(Cell::new(dome_ring(&d, 0), 0.0, 31.0, Surface::Dry));
}

/// The data's water lines.
struct ReefWater;

impl ReefWater {
    fn pond() -> f32 {
        super::data::ReefData::get().water.pond_z
    }

    fn dry_dock() -> f32 {
        super::data::ReefData::get().water.dry_dock_z
    }
}

// ---------------------------------------------------------------------------------------------- the Greenhouse

fn greenhouse(k: &mut Kit) {
    k.dist = Dist::Greenhouse;
    let g = GREENHOUSE;
    let ring = breach::greenhouse_ring();
    let site = &breach::sites()[1];
    let weak_cuts = move |i: usize, a: Vec2, b: Vec2| -> Vec<Cut> {
        let mut out = tube_cuts(g.name, a, b);
        if breach::GREENHOUSE_WEAK_EDGES.contains(&i) {
            let l = a.distance(b);
            out.push(Cut {
                s0: breach::GREENHOUSE_WEAK_INSET,
                s1: l - breach::GREENHOUSE_WEAK_INSET,
                z0: FLOOR,
                z1: breach::GREENHOUSE_WEAK_TOP,
            });
        }
        out
    };
    dome(k, &g, FLOOR, &weak_cuts, None);
    k.prism(Role::Plinth, Look::Paving, Prism::flat(offset(&ring, GLASS_T), 0.0, FLOOR));
    // the partition behind the west aisle (a breach site): low under the tier-0 roof, high under tier 1, two doors
    let (p0, p1) = breach::PARTITION;
    let strip = |poly: &Poly| clip(&clip(poly, v(p1, 0.0), Vec2::X), v(p0, 0.0), Vec2::NEG_X);
    let low = strip(&ring);
    let high = strip(&dome_ring(&g, 1));
    let doors: Vec<Poly> = site.seals.to_vec();
    let low_top = g.tiers[0].1 - ROOF_T;
    solid_minus(k, Role::Wall, Mat::Glass, &low, FLOOR, low_top, &doors);
    for d in &doors {
        k.glass(Role::Wall, Prism::flat(d.clone(), site.top, low_top));
    }
    k.glass(Role::Wall, Prism::flat(high, low_top, g.tiers[1].1 - ROOF_T));
    // the carousels' rack posts, the gantry, the grow-bed terrace up toward the gantry's cross-link
    for &(cx, cy) in &RACKS {
        for (sx, sy) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
            let (x, y) = (cx + sx * 4.2, cy + sy * 1.4);
            k.solid(Role::RackPost, Look::Metal, rect(x - 0.15, y - 0.15, x + 0.15, y + 0.15), FLOOR, 16.5);
        }
    }
    for &(x0, y0, x1, y1) in &GANTRY {
        k.solid(Role::Gantry, Look::Metal, rect(x0, y0, x1, y1), GANTRY_Z - 0.3, GANTRY_Z);
    }
    for (x0, y0, x1, y1, z0, z1) in [
        (176.0, 296.0, 188.0, 304.0, FLOOR, 5.1),
        (178.0, 297.0, 188.0, 303.0, 5.1, 6.2),
        (180.0, 297.5, 188.0, 302.5, 6.2, 7.3),
        (182.0, 297.5, 188.0, 302.5, 7.3, 8.4),
        (182.0, 298.0, 185.5, 302.0, 8.4, 9.5),
    ] {
        k.solid(Role::GrowBed, Look::Hedge, rect(x0, y0, x1, y1), z0, z1);
    }
    for (x0, x1) in [(137.0, 145.0), (153.0, 167.0)] {
        k.solid(Role::GrowBed, Look::Hedge, rect(x0, 298.0, x1, 302.0), FLOOR, FLOOR + 0.9);
    }
    k.cell(Cell::new(site.area.clone(), FLOOR - 0.5, 18.0, Surface::Breach(1)));
    k.cell(Cell::new(ring, 0.0, 23.0, Surface::Dry));
}

// ---------------------------------------------------------------------------------------------- nodes and bubbles

fn node(k: &mut Kit, d: &DomeDef, stair: Option<&Stair>) {
    dome(k, d, FLOOR, &|_, a, b| tube_cuts(d.name, a, b), None);
    let out = offset(&dome_ring(d, 0), GLASS_T);
    let holes: Vec<Poly> = stair.iter().map(|s| s.strip(0.0, s.run, s.half)).collect();
    solid_minus(k, Role::Plinth, Mat::Solid(Look::Paving), &out, 0.0, FLOOR, &holes);
    k.cell(Cell::new(dome_ring(d, 0), 0.0, d.tiers[d.tiers.len() - 1].1, Surface::Dry));
}

fn bubbles(k: &mut Kit) {
    k.dist = Dist::Bubbles;
    for b in &BUBBLES {
        let ring = dome_ring(b, 0);
        dome(k, b, FLOOR, &|_, p, q| tube_cuts(b.name, p, q), None);
        k.prism(Role::Plinth, Look::Paving, Prism::flat(offset(&ring, GLASS_T), 0.0, FLOOR));
        if BUBBLE_UPPER.contains(&b.name) {
            let (cx, cy) = (b.c.x, b.c.y);
            let slab = clip(&ring, b.c, Vec2::NEG_Y);
            k.prism(Role::Floor, Look::Floor, Prism::flat(slab, BUBBLE_UPPER_Z - 0.3, BUBBLE_UPPER_Z));
            let (p0, p1) = (v(cx, cy - 8.5), v(cx, cy));
            k.prism(
                Role::Stair,
                Look::Prop,
                Prism::sloped(
                    rect(cx - 1.25, cy - 8.5, cx + 1.25, cy),
                    Slope::flat(FLOOR),
                    Slope::between(p0, FLOOR, p1, BUBBLE_UPPER_Z),
                ),
            );
        }
    }
    let lane = &breach::sites()[2];
    k.cell(Cell::new(lane.area.clone(), FLOOR - 0.5, lane.top, Surface::Breach(2)));
    for b in &BUBBLES {
        k.cell(Cell::new(dome_ring(b, 0), 0.0, 15.0, Surface::Dry));
    }
}

// ---------------------------------------------------------------------------------------------- the buildings

/// A building's walls (`b.r` is the outside) from z 0 to its top, with the tubes' doors and `extra` openings
/// (edge index of the inner rectangle: 0 south, 1 east, 2 north, 3 west; from, to along it; z0, z1), and its roof.
fn building(k: &mut Kit, b: &BoxDef, extra: &[(usize, f32, f32, f32, f32)]) {
    let inner = box_inner(b);
    let name = b.name;
    let extra = extra.to_vec();
    let cuts = move |i: usize, p: Vec2, q: Vec2| -> Vec<Cut> {
        let mut out = tube_cuts(name, p, q);
        for &(e, s0, s1, z0, z1) in &extra {
            if e == i {
                out.push(Cut { s0, s1, z0, z1 });
            }
        }
        out
    };
    wall_ring(k, Role::Wall, Mat::Solid(Look::Wall), &inner, WALL_T, 0.0, b.top, &cuts);
    k.solid(Role::Roof, Look::Roof, box_outer(b), b.top, b.top + 0.5);
}

/// Along a building's inner edge `e` from its start corner, for a coordinate `x` (south/north edges) or `y`.
fn along(b: &BoxDef, e: usize, at: f32) -> f32 {
    let i = box_inner(b);
    match e {
        0 => at - i[0].x,
        1 => at - i[1].y,
        2 => i[2].x - at,
        _ => i[3].y - at,
    }
}

fn opening(b: &BoxDef, e: usize, a0: f32, a1: f32, z0: f32, z1: f32) -> (usize, f32, f32, f32, f32) {
    let (s0, s1) = (along(b, e, a0), along(b, e, a1));
    (e, s0.min(s1), s0.max(s1), z0, z1)
}

fn wet_dock(k: &mut Kit) {
    k.dist = Dist::WetDock;
    let b = WET_DOCK;
    building(k, &b, &[]);
    let inner = box_inner(&b);
    let (px0, py0, px1, py1) = MOON_POOL;
    let pool = rect(px0, py0, px1, py1);
    solid_minus(k, Role::Plinth, Mat::Solid(Look::Concrete), &inner, 0.0, FLOOR, &[pool.clone()]);
    // the well under the moon pool, the channel out under the south wall, the exit ramp
    k.solid(Role::Floor, Look::Concrete, pool.clone(), GROUND_BOTTOM, MULE_WELL_FLOOR);
    let (cx0, cy0, cx1, cy1) = SUB_CHANNEL;
    k.solid(Role::Floor, Look::Concrete, rect(cx0, cy0, cx1, cy1), GROUND_BOTTOM, CHANNEL_Z);
    let (rx0, ry0, rx1, ry1) = POOL_RAMP;
    let ym = (ry0 + ry1) / 2.0;
    k.prism(
        Role::Ramp,
        Look::Concrete,
        Prism::sloped(
            rect(rx0, ry0, rx1, ry1),
            Slope::flat(MULE_WELL_FLOOR),
            Slope::between(v(rx0, ym), CHANNEL_Z, v(rx1, ym), POOL_RAMP_TOP),
        ),
    );
    // the mezzanine over the south-east corner and its stair, the workshop counter, cargo pods
    k.solid(Role::Floor, Look::Metal, rect(318.5, 67.5, 339.5, 73.0), 8.7, 9.0);
    k.prism(
        Role::Stair,
        Look::Metal,
        Prism::sloped(
            rect(320.0, 73.0, 322.5, 82.0),
            Slope::flat(FLOOR),
            Slope::between(v(321.25, 82.0), FLOOR, v(321.25, 73.0), 9.0),
        ),
    );
    k.solid(Role::Counter, Look::Metal, rect(337.0, 93.0, 339.5, 101.0), FLOOR, FLOOR + 1.0);
    for (x, y) in [(268.0, 95.0), (272.0, 74.0), (330.0, 96.0), (327.0, 78.0)] {
        k.solid(Role::CargoPod, Look::Vehicle, rect(x - 1.5, y - 1.2, x + 1.5, y + 1.2), FLOOR, FLOOR + 2.6);
    }
    k.cell(Cell::new(pool, MULE_WELL_FLOOR, b.top, Surface::Fixed(ReefWater::pond())));
    k.cell(Cell::new(inner, 0.0, b.top, Surface::Dry));
}

/// The well's floor under the moon pool (the Mule sits on it while away is not drawn).
pub const MULE_WELL_FLOOR: f32 = -14.0;

fn dry_dock(k: &mut Kit) {
    k.dist = Dist::DryDock;
    let b = DRY_DOCK;
    let sea_door = opening(&b, 0, 154.0, 166.0, 0.0, 6.0);
    building(k, &b, &[sea_door]);
    // the pump room: a dry room on a solid base against the east wall, a stair up from the hangar link's door
    let (x0, y0, x1, y1) = PUMP_ROOM;
    k.solid(Role::Plinth, Look::Concrete, rect(x0, y0, x1, y1), 0.0, FLOOR);
    let wt = 0.3;
    for p in [
        rect(x0 + wt, y0, x1, y0 + wt),
        rect(x0 + wt, y1 - wt, x1, y1),
        rect(x0, y0, x0 + wt, 85.0),
        rect(x0, 87.0, x0 + wt, y1),
    ] {
        k.solid(Role::Wall, Look::Wall, p, FLOOR, PUMP_ROOM_TOP);
    }
    k.solid(Role::Wall, Look::Wall, rect(x0, 85.0, x0 + wt, 87.0), FLOOR, PUMP_ROOM_Z);
    k.solid(Role::Wall, Look::Wall, rect(x0, 85.0, x0 + wt, 87.0), PUMP_ROOM_Z + 2.4, PUMP_ROOM_TOP);
    k.solid(Role::Roof, Look::Roof, rect(x0, y0, x1, y1), PUMP_ROOM_TOP, PUMP_ROOM_TOP + 0.3);
    k.solid(Role::Floor, Look::Concrete, rect(x0 + wt, y0 + wt, 192.0, y1 - wt), FLOOR, PUMP_ROOM_Z);
    k.prism(
        Role::Stair,
        Look::Concrete,
        Prism::sloped(
            rect(192.0, 84.5, x1, 87.5),
            Slope::flat(FLOOR),
            Slope::between(v(x1, 86.0), FLOOR, v(192.0, 86.0), PUMP_ROOM_Z),
        ),
    );
    k.solid(Role::Machinery, Look::Metal, rect(188.0, 89.0, 191.0, 93.0), PUMP_ROOM_Z, PUMP_ROOM_Z + 1.6);
    // the Pelican on its cradles
    for x in [134.0, 158.0] {
        k.solid(Role::Cradle, Look::Metal, rect(x, 82.0, x + 2.0, 90.0), 0.0, 2.0);
    }
    k.solid(Role::Pelican, Look::Vehicle, rect(130.0, 81.0, 166.0, 91.0), 2.0, 8.0);
    k.solid(Role::Pelican, Look::Vehicle, rect(141.0, 84.0, 150.0, 88.0), 8.0, 10.5);
    k.cell(Cell::new(rect(x0 + wt, y0 + wt, x1, y1 - wt), FLOOR - 0.5, PUMP_ROOM_TOP, Surface::Dry));
    k.cell(Cell::new(box_inner(&b), -1.0, b.top, Surface::Fixed(ReefWater::dry_dock())));
}

fn archive(k: &mut Kit) {
    k.dist = Dist::Archive;
    let b = ARCHIVE;
    let f = b.floor;
    let porch = opening(&b, 3, 405.0, 409.0, 0.0, 8.0);
    building(k, &b, &[porch]);
    let inner = box_inner(&b);
    let (vx0, vy0, vx1, vy1) = VAULT;
    let vault = rect(vx0, vy0, vx1, vy1);
    let i = &inner;
    let south = rect(297.0, i[0].y, 303.0, 400.0);
    let east = rect(327.0, 407.5, i[1].x, 412.5);
    let west = rect(i[0].x, 405.0, 275.0, 409.0);
    solid_minus(
        k,
        Role::Plinth,
        Mat::Solid(Look::Concrete),
        &inner,
        0.0,
        f,
        &[vault.clone(), south.clone(), east.clone(), west],
    );
    k.prism(
        Role::Ramp,
        Look::Concrete,
        Prism::sloped(south, Slope::flat(0.0), Slope::between(v(300.0, i[0].y), FLOOR, v(300.0, 400.0), f)),
    );
    k.prism(
        Role::Ramp,
        Look::Concrete,
        Prism::sloped(east, Slope::flat(0.0), Slope::between(v(i[1].x, 410.0), FLOOR, v(327.0, 410.0), f)),
    );
    k.prism(
        Role::Ramp,
        Look::Concrete,
        Prism::sloped(
            rect(252.0, 405.0, 275.0, 409.0),
            Slope::flat(0.0),
            Slope::between(v(252.0, 407.0), 0.0, v(275.0, 407.0), f),
        ),
    );
    // the vault: a bridge over it and a stair down each side
    k.solid(Role::Bridge, Look::Metal, rect(298.0, vy0, 302.0, vy1), f - 0.4, f);
    for (x0, x1) in [(vx0, vx0 + 2.5), (vx1 - 2.5, vx1)] {
        let xm = (x0 + x1) / 2.0;
        k.prism(
            Role::Stair,
            Look::Concrete,
            Prism::sloped(rect(x0, 410.5, x1, vy1), Slope::flat(0.0), Slope::between(v(xm, vy1), f, v(xm, 410.5), 0.0)),
        );
    }
    for (x0, x1) in [(268.0, 290.0), (310.0, 332.0)] {
        k.solid(Role::Drawers, Look::Prop, rect(x0, 425.5, x1, i[2].y), f, f + 2.2);
    }
    k.solid(Role::Drawers, Look::Prop, rect(i[0].x, 412.0, i[0].x + 1.5, 424.0), f, f + 2.2);
    k.solid(Role::Counter, Look::Prop, rect(318.0, 396.0, 326.0, 398.0), f, f + 1.0);
    k.cell(Cell::new(rect(252.0, 405.0, 275.0, 409.0), -1.0, f + 0.5, Surface::Fixed(f)));
    k.cell(Cell::new(vault, -0.5, b.top, Surface::Dry));
    k.cell(Cell::new(inner, 0.0, b.top, Surface::Dry));
}

fn ventworks(k: &mut Kit) {
    k.dist = Dist::Ventworks;
    let b = VENTWORKS;
    let south = opening(&b, 0, 458.0, 462.0, 0.0, 7.0);
    let east = opening(&b, 1, 120.0, 124.0, 0.0, 7.0);
    building(k, &b, &[south, east]);
    let inner = box_inner(&b);
    let i = &inner;
    let s_slot = rect(458.0, i[0].y, 462.0, 92.0);
    let e_slot = rect(494.0, 120.0, i[1].x, 124.0);
    solid_minus(k, Role::Plinth, Mat::Solid(Look::Concrete), &inner, 0.0, FLOOR, &[s_slot, e_slot]);
    k.prism(
        Role::Ramp,
        Look::Concrete,
        Prism::sloped(
            rect(458.0, 75.0, 462.0, 92.0),
            Slope::flat(0.0),
            Slope::between(v(460.0, 75.0), 0.0, v(460.0, 92.0), FLOOR),
        ),
    );
    k.prism(
        Role::Ramp,
        Look::Concrete,
        Prism::sloped(
            rect(494.0, 120.0, 515.0, 124.0),
            Slope::flat(0.0),
            Slope::between(v(515.0, 122.0), 0.0, v(494.0, 122.0), FLOOR),
        ),
    );
    for x in [452.0, 468.0] {
        k.prism(Role::Turbine, Look::Metal, Prism::flat(ngon(v(x, 122.0), 6.0, 8, 22.5), FLOOR, 13.0));
    }
    for (x0, y0, x1, y1) in [
        (440.0, 108.0, 480.0, 110.5),
        (440.0, 133.5, 480.0, 136.0),
        (440.0, 110.5, 442.5, 133.5),
        (477.5, 110.5, 480.0, 133.5),
    ] {
        k.solid(Role::Catwalk, Look::Metal, rect(x0, y0, x1, y1), 9.7, 10.0);
    }
    k.prism(
        Role::Stair,
        Look::Metal,
        Prism::sloped(
            rect(428.0, 108.0, 440.0, 110.5),
            Slope::flat(FLOOR),
            Slope::between(v(428.0, 109.25), FLOOR, v(440.0, 109.25), 10.0),
        ),
    );
    for (x0, y0, x1, y1, h) in
        [(425.0, 125.0, 427.0, 145.0, 3.0), (432.0, 125.0, 434.0, 145.0, 3.0), (488.0, 95.0, 497.0, 97.0, 2.5)]
    {
        k.solid(Role::MembraneRack, Look::Metal, rect(x0, y0, x1, y1), FLOOR, FLOOR + h);
    }
    k.cell(Cell::new(rect(458.0, 75.0, 462.0, 92.0), -1.0, FLOOR + 0.5, Surface::Fixed(FLOOR)));
    k.cell(Cell::new(rect(494.0, 120.0, 515.0, 124.0), -1.0, FLOOR + 0.5, Surface::Fixed(FLOOR)));
    k.cell(Cell::new(inner, 0.0, b.top, Surface::Dry));
}

fn capsule_bay(k: &mut Kit) {
    k.dist = Dist::Bubbles;
    let b = CAPSULE_BAY;
    building(k, &b, &[]);
    let inner = box_inner(&b);
    k.prism(Role::Plinth, Look::Concrete, Prism::flat(inner.clone(), 0.0, FLOOR));
    for x in [538.0, 544.0, 550.0] {
        k.prism(Role::Capsule, Look::Vehicle, Prism::flat(ngon(v(x, 350.0), 1.2, 8, 22.5), FLOOR, FLOOR + 3.0));
    }
    k.cell(Cell::new(inner, 0.0, b.top, Surface::Dry));
}

// ---------------------------------------------------------------------------------------------- the city

pub(super) fn build(k: &mut Kit) {
    // breach streets and wet rooms first: the first cell that holds a point wins
    let pipe = &breach::sites()[0];
    k.cell(Cell::new(pipe.area.clone(), FLOOR - 0.5, pipe.top, Surface::Breach(0)));
    commons(k);
    greenhouse(k);
    wet_dock(k);
    dry_dock(k);
    archive(k);
    ventworks(k);
    undercroft(k);
    k.dist = Dist::Tubes;
    let stairs = junction_stairs();
    for (n, s) in JUNCTIONS.iter().zip(stairs.iter()) {
        node(k, n, Some(s));
    }
    node(k, &GALLERY_NODE, None);
    let weak: Vec<Poly> =
        breach::sites().iter().filter(|s| s.id != "greenhouse_west").flat_map(|s| s.weak.clone()).collect();
    for t in tubes() {
        tube(k, &t, &weak);
    }
    bubbles(k);
    capsule_bay(k);
}

#[cfg(test)]
pub(super) fn tube_ends() -> Vec<(&'static str, &'static str)> {
    tubes().iter().map(|t| (t.a.name(), t.b.name())).collect()
}
