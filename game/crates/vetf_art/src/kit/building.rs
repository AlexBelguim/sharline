//! `building_shell` (MAP_KIT.md 2.1; KR-097; DIRECTION_LOG 76): an enterable building drawn on the shell its
//! collision is cut from (`vetf_sim::kit::building::Shell`): joined blocks, each with its storeys and its roof, the
//! walls with their openings, and the things that make a wall a building's: a plinth, courses that mark the storeys,
//! sills and lintels, frames, shutters, doors with a porch or a canopy, shop fronts with a fascia and an awning,
//! roller doors, a loading dock, a stair outside, eaves with fascias and gutters, downpipes, chimneys, a parapet's
//! coping and the roof's plant. The approach is SKYFOOT's town's (`town::dress_building`), made a piece.

use super::paints::*;
use super::{KitArt, KitBuild, KitOut};
use crate::harbour::Paint;
use crate::harbour::kit::Local;
use crate::harbour::mesh::ArtMesh;
use bevy::math::Vec3;
use std::cell::RefCell;
use vetf_sim::kit::KitCtx;
use vetf_sim::kit::building::{
    Block, LANE, OpenKind, Opening, OutStair, Pad, PlantKind, Porch, ROOF_THICK, Roof, STEP_THICK, Shell, Side, Style,
    TREAD, Use, gaps, unit, wall_spans,
};

pub fn pieces() -> Vec<KitArt> {
    vec![KitArt { id: "building_shell", build: KitBuild::Code(building_shell) }]
}

/// One side of a block: `a` along its wall, `out` from the wall's outside face, `z` up.
struct Face<'a> {
    l: &'a Local,
    side: Side,
    base: f32,
    /// The plates on this face, kept until the wall has them all ([`Face::flush`]).
    trim: RefCell<Trim>,
}

/// A wall face's flat trim. Two plates that lay over one another, or a plate under a box that stands on the wall,
/// would share planes along their edges and flicker there, so the plates are drawn last, each cut back to where
/// nothing prouder covers it.
#[derive(Default)]
struct Trim {
    /// Paint, `(a0, a1, z0, z1)` on the face, how proud.
    plates: Vec<(Paint, [f32; 4], f32)>,
    /// What stands on the face, and how far out: no plate as thin as that is drawn under it.
    keep: Vec<([f32; 4], f32)>,
}

/// Rectangle `r` without `c`: up to four rectangles, `(a0, a1, z0, z1)` each.
fn minus(r: [f32; 4], c: [f32; 4]) -> Vec<[f32; 4]> {
    const E: f32 = 1e-4;
    if c[0] >= r[1] - E || c[1] <= r[0] + E || c[2] >= r[3] - E || c[3] <= r[2] + E {
        return vec![r];
    }
    let mut out = Vec::new();
    if c[0] > r[0] + E {
        out.push([r[0], c[0], r[2], r[3]]);
    }
    if c[1] < r[1] - E {
        out.push([c[1], r[1], r[2], r[3]]);
    }
    let (a0, a1) = (r[0].max(c[0]), r[1].min(c[1]));
    if c[2] > r[2] + E {
        out.push([a0, a1, r[2], c[2]]);
    }
    if c[3] < r[3] - E {
        out.push([a0, a1, c[3], r[3]]);
    }
    out
}

/// Whether a front's or a back's wall ends at a corner of the block that stands free (`high`: its far end): no
/// neighbour stands against the side round that corner.
fn free_corner(b: &Block, side: Side, high: bool) -> bool {
    let round = match (side.along_s(), high) {
        (true, false) => Side::W,
        (true, true) => Side::E,
        (false, false) => Side::S,
        (false, true) => Side::N,
    };
    let k = if round.along_s() { 0 } else { 1 };
    let at = if side.low() { b.lo[k] } else { b.hi[k] };
    !b.skip[round.index()] && !b.joined.iter().any(|j| j.side == round && j.a0 <= at + 0.4 && j.a1 >= at - 0.4)
}

impl Face<'_> {
    fn of<'a>(l: &'a Local, b: &Block, side: Side) -> Face<'a> {
        let base = match side {
            Side::S => b.lo[1],
            Side::N => b.hi[1],
            Side::W => b.lo[0],
            Side::E => b.hi[0],
        };
        Face { l, side, base, trim: RefCell::default() }
    }
    fn p(&self, a: f32, out: f32, z: f32) -> Vec3 {
        let c = if self.side.low() { self.base - out } else { self.base + out };
        if self.side.along_s() { self.l.p(a, c, z) } else { self.l.p(c, a, z) }
    }
    fn n(&self) -> Vec3 {
        self.p(0.0, 1.0, 0.0) - self.p(0.0, 0.0, 0.0)
    }
    fn bx(&self, m: &mut ArtMesh, paint: Paint, a: (f32, f32), z: (f32, f32), out: (f32, f32)) {
        if a.1 - a.0 > 1e-3 && z.1 - z.0 > 1e-3 {
            m.cuboid(paint, self.p(a.0, out.0, z.0), self.p(a.1, out.1, z.1));
            // it stands on the wall: the trim under it is not drawn
            if out.0 <= 1e-3 && out.1 > 1e-3 {
                self.trim.borrow_mut().keep.push(([a.0, a.1, z.0, z.1], out.1));
            }
        }
    }
    /// A plate on the wall, `proud` of it: drawn by [`Face::flush`].
    fn plate(&self, _: &mut ArtMesh, paint: Paint, a: (f32, f32), z: (f32, f32), proud: f32) {
        if a.1 - a.0 > 1e-3 && z.1 - z.0 > 1e-3 {
            self.trim.borrow_mut().plates.push((paint, [a.0, a.1, z.0, z.1], proud));
        }
    }
    /// Draw the face's plates: each where no prouder plate (or, as proud, a later one) and nothing standing on the
    /// wall covers it; its face and its four edges. A plate has no back, and nothing of it is in the wall.
    fn flush(&self, m: &mut ArtMesh) {
        let trim = self.trim.take();
        let along = self.p(1.0, 0.0, 0.0) - self.p(0.0, 0.0, 0.0);
        for (i, (paint, r, proud)) in trim.plates.iter().enumerate() {
            let mut parts = vec![*r];
            let mut cut = |c: &[f32; 4]| parts = parts.iter().flat_map(|p| minus(*p, *c)).collect();
            for (k, out) in &trim.keep {
                if *out >= *proud - 1e-4 {
                    cut(k);
                }
            }
            for (j, (_, o, other)) in trim.plates.iter().enumerate() {
                if j != i && (*other > *proud + 1e-4 || ((*other - *proud).abs() <= 1e-4 && j > i)) {
                    cut(o);
                }
            }
            for [a0, a1, z0, z1] in parts {
                if a1 - a0 < 2e-3 || z1 - z0 < 2e-3 {
                    continue;
                }
                let q = |a: f32, out: f32, z: f32| self.p(a, out, z);
                m.poly(*paint, &[q(a0, *proud, z0), q(a1, *proud, z0), q(a1, *proud, z1), q(a0, *proud, z1)], self.n());
                for (zz, n) in [(z0, -Vec3::Z), (z1, Vec3::Z)] {
                    m.poly(*paint, &[q(a0, 0.0, zz), q(a1, 0.0, zz), q(a1, *proud, zz), q(a0, *proud, zz)], n);
                }
                for (aa, n) in [(a0, -along), (a1, along)] {
                    m.poly(*paint, &[q(aa, 0.0, z0), q(aa, *proud, z0), q(aa, *proud, z1), q(aa, 0.0, z1)], n);
                }
            }
        }
    }
    fn bar(&self, m: &mut ArtMesh, paint: Paint, p: (f32, f32, f32), q: (f32, f32, f32), w: f32) {
        m.bar(paint, self.p(p.0, p.1, p.2), self.p(q.0, q.1, q.2), w);
    }
}

/// The building's paints.
struct Look {
    wall: Paint,
    trim: Paint,
    line: Paint,
    plinth: Paint,
    roof: Paint,
    floor: Paint,
    door: Paint,
    accent: Paint,
}

fn look(ctx: &KitCtx, shell: &Shell) -> Look {
    let wall = match ctx.settings.text("colour") {
        "teal" => BLD_TEAL,
        "coral" => BLD_CORAL,
        "sand" => BLD_SAND,
        "grey" => BLD_GREY,
        "white" => BLD_WHITE,
        "brick" => BLD_BRICK,
        "green" => BLD_GREEN,
        "blue" => BLD_BLUE,
        _ => BLD_CREAM,
    };
    let roof = match (ctx.settings.text("roof_colour"), shell.style) {
        ("tile", _) => BLD_TILE,
        ("slate", _) => BLD_SLATE,
        ("sheet", _) => BLD_SHEET,
        ("green", _) => BLD_ROOF_GREEN,
        (_, Style::Ribbed | Style::Precast) => BLD_SHEET,
        (_, Style::Plank) => BLD_SLATE,
        _ => BLD_TILE,
    };
    let doors = [BLD_DOOR_RED, BLD_DOOR_BLUE, BLD_DOOR_GREEN, BLD_DOOR_WOOD];
    let pick = (unit(shell.seed, 90) * 4.0) as usize % 4;
    Look {
        wall,
        trim: if wall == BLD_WHITE { BLD_GREY } else { BLD_WHITE },
        line: BLD_LINE,
        plinth: CONCRETE,
        roof,
        floor: if matches!(shell.usage, Use::House | Use::Terrace) { BLD_BOARDS } else { BLD_SCREED },
        door: doors[pick],
        accent: doors[(pick + 1) % 4],
    }
}

fn building_shell(out: &mut KitOut, ctx: &KitCtx, l: &Local) {
    let m = &mut out.mesh;
    let shell = Shell::of(ctx);
    let k = look(ctx, &shell);
    for (bi, b) in shell.blocks.iter().enumerate() {
        for side in Side::ALL {
            if !b.skip[side.index()] {
                wall(m, l, &shell, b, side, &k, bi == 0);
            }
        }
        // the floors, the ceiling under a pitched roof or the deck of a flat one, a finish on the ground inside
        for (r, z, thick, deck) in shell.slabs(bi) {
            let paint = if deck && b.roof == Roof::Flat { BLD_DECK } else { k.floor };
            l.cuboid(m, paint, r[0], r[1], z - thick, r[2], r[3], z);
        }
        if b.z0 == 0.0 {
            let w = shell.wall - 0.01;
            l.cuboid(m, k.floor, b.lo[0] + w, b.lo[1] + w, 0.004, b.hi[0] - w, b.hi[1] - w, 0.03);
        }
        roof(m, l, &shell, b, &k);
        if shell.open_roof(bi) {
            frames(m, l, &shell, b);
        }
    }
    stairs(m, l, &shell);
    if let Some(st) = shell.out_stair {
        out_stair(m, l, &shell, &st);
    }
    for p in &shell.pads {
        pad(m, l, &shell, p, &k);
    }
    for c in &shell.chimneys {
        l.cuboid(m, BLD_BRICK, c[0], c[1], c[4], c[2], c[3], c[5] - 0.12);
        l.cuboid(m, CONCRETE, c[0] - 0.06, c[1] - 0.06, c[5] - 0.12, c[2] + 0.06, c[3] + 0.06, c[5]);
        for f in [0.3f32, 0.7] {
            let (s, t) = (c[0] + (c[2] - c[0]) * f, (c[1] + c[3]) / 2.0);
            m.prism(BLD_TILE, l.p(s, t, c[5]), l.p(s, t, c[5] + 0.3), 0.1, 6);
        }
    }
    plant(m, l, &shell);
}

/// One wall: its strips between the openings, what stands on it above the eave, and its trim.
fn wall(m: &mut ArtMesh, l: &Local, shell: &Shell, b: &Block, side: Side, k: &Look, main: bool) {
    let f = Face::of(l, b, side);
    let t = shell.wall;
    let (a0, a1, ..) = b.wall_run(side, t);
    let top = b.wall_top();
    for [p, q, z0, z1] in wall_spans(a0, a1, b.z0, b.eave, &b.holes(side)) {
        f.bx(m, k.wall, (p, q), (z0, z1), (-t, 0.0));
    }
    for (p, q) in b.parapets(side, t) {
        f.bx(m, k.wall, (p, q), (b.eave, top), (-t, 0.0));
    }
    let axis = if side.along_s() { 0 } else { 1 };
    for crown in b.crowns(side) {
        for (out, n) in [(0.0, f.n()), (-t, -f.n())] {
            let pts: Vec<Vec3> = crown.iter().map(|c| f.p(c[0], out, c[1])).collect();
            m.poly(k.wall, &pts, n);
        }
        // a louvre under a gable's peak
        if crown.len() == 3 && b.roof == Roof::Pitched && b.rise > 1.3 {
            let mid = (b.lo[axis] + b.hi[axis]) / 2.0;
            let z = b.eave + b.rise * 0.45;
            f.plate(m, k.trim, (mid - 0.32, mid + 0.32), (z - 0.3, z + 0.3), 0.03);
            for i in 0..3 {
                let zz = z - 0.2 + 0.17 * i as f32;
                f.plate(m, k.line, (mid - 0.25, mid + 0.25), (zz, zz + 0.07), 0.05);
            }
        }
    }
    // the wall's own trim, on the stretches nothing stands against
    let holes = b.holes(side);
    let masonry = matches!(shell.style, Style::Render | Style::Brick | Style::Precast);
    // (a boarded or a clad wall's openings have a trim round them: the wall's trim stops at it)
    let by = if masonry { 0.02 } else { 0.08 };
    let cut_at = |z0: f32, z1: f32| -> Vec<(f32, f32)> {
        holes.iter().filter(|h| h[2] < z1 - 0.02 && h[3] > z0 + 0.02).map(|h| (h[0] - by, h[1] + by)).collect()
    };
    let ground = b.z0 == 0.0;
    let plinth = if ground { 0.45 } else { 0.0 };
    let (r0, r1, ..) = b.wall_run(side, t);
    // an end wall's trim runs on to the block's corner; a front's or a back's turns a free corner by its own depth
    let ends = |p: f32, q: f32| {
        let (lo, hi) = ((p - r0).abs() < 1e-3, (q - r1).abs() < 1e-3);
        if side.along_s() {
            (p, q, lo && free_corner(b, side, false), hi && free_corner(b, side, true))
        } else {
            (
                p - if lo && !b.skip[Side::S.index()] { t } else { 0.0 },
                q + if hi && !b.skip[Side::N.index()] { t } else { 0.0 },
                false,
                false,
            )
        }
    };
    for (p, q) in b.free(side, b.z0 + 0.2, t) {
        let (p, q, turn_lo, turn_hi) = ends(p, q);
        let run = |proud: f32| (p - if turn_lo { proud } else { 0.0 }, q + if turn_hi { proud } else { 0.0 });
        if ground {
            let (c0, c1) = run(0.05);
            for (c, d) in gaps(c0, c1, &cut_at(0.0, plinth)) {
                f.plate(m, k.plinth, (c, d), (0.0, plinth), 0.05);
            }
        }
        match shell.style {
            Style::Render | Style::Brick | Style::Precast => {
                // a course at every floor, a cornice under the eave or a band under the parapet
                for j in 1..b.floors {
                    let z = b.z0 + j as f32 * b.floor_h;
                    let (c0, c1) = run(0.04);
                    for (c, d) in gaps(c0, c1, &cut_at(z - 0.12, z + 0.06)) {
                        f.plate(m, k.trim, (c, d), (z - 0.12, z + 0.06), 0.04);
                    }
                }
                let z = b.eave;
                f.plate(m, k.trim, run(0.06), (z - 0.22, z - 0.06), 0.06);
                if shell.style == Style::Brick {
                    f.plate(m, k.wall, run(0.026), (z - 0.36, z - 0.22), 0.026);
                }
                // corner piers, or a precast wall's joints at every bay
                if shell.style == Style::Precast {
                    let n = ((q - p) / 3.0).round().max(1.0) as u32;
                    for i in 0..=n {
                        let a = p + (q - p) * i as f32 / n as f32;
                        let (c, d) = ((a - 0.09).max(p), (a + 0.09).min(q));
                        for (z0, z1) in gaps(b.z0 + plinth, z - 0.22, &holes_z(&holes, c, d)) {
                            f.plate(m, k.line, (c, d), (z0, z1), 0.022);
                        }
                    }
                } else {
                    let (c0, c1) = run(0.035);
                    for (c, d) in [(c0, p + 0.36), (q - 0.36, c1)] {
                        for (z0, z1) in gaps(b.z0 + plinth, z - 0.22, &holes_z(&holes, c, d)) {
                            f.plate(
                                m,
                                if shell.style == Style::Brick { k.trim } else { k.wall },
                                (c, d),
                                (z0, z1),
                                0.035,
                            );
                        }
                    }
                }
            }
            Style::Plank => {
                // the boards' shadow lines, corner boards
                let n = ((top - b.z0 - plinth) / 0.55).floor() as u32;
                for i in 1..=n {
                    let z = b.z0 + plinth + 0.55 * i as f32;
                    if z > top - 0.2 {
                        break;
                    }
                    for (c, d) in gaps(p + 0.14, q - 0.14, &cut_at(z - 0.02, z + 0.02)) {
                        f.plate(m, k.line, (c, d), (z - 0.02, z + 0.02), 0.012);
                    }
                }
                let (c0, c1) = run(0.03);
                for (c, d) in [(c0, p + 0.14), (q - 0.14, c1)] {
                    for (z0, z1) in gaps(b.z0 + plinth, top, &holes_z(&holes, c, d)) {
                        f.plate(m, k.trim, (c, d), (z0, z1), 0.03);
                    }
                }
            }
            Style::Ribbed => {
                // the cladding's ribs, a flashing at its foot and a trim at its head
                let n = ((q - p) / 0.9).floor().max(1.0) as u32;
                for i in 0..=n {
                    let a = p + 0.06 + (q - p - 0.12) * i as f32 / n as f32;
                    for (z0, z1) in gaps(b.z0 + plinth + 0.08, top - 0.14, &holes_z(&holes, a - 0.06, a + 0.06)) {
                        f.plate(m, k.line, (a - 0.04, a + 0.04), (z0, z1), 0.03);
                    }
                }
                let (c0, c1) = run(0.045);
                for (c, d) in gaps(c0, c1, &cut_at(b.z0 + plinth, b.z0 + plinth + 0.08)) {
                    f.plate(m, GALV, (c, d), (b.z0 + plinth, b.z0 + plinth + 0.08), 0.045);
                }
                f.plate(m, k.trim, run(0.046), (top - 0.14, top), 0.046);
            }
        }
    }
    // a flat roof's coping, where nothing stands on the wall
    if b.roof == Roof::Flat {
        for (p, q) in b.free(side, top + 0.02, t) {
            let (p, q, ..) = ends(p, q);
            f.bx(m, k.trim, (p, q), (top, top + 0.07), (-t - 0.04, 0.07));
        }
    }
    for o in b.openings.iter().filter(|o| o.side == side) {
        opening(m, &f, shell, b, o, k, main);
    }
    // a downpipe at the wall's end, from the gutter or the parapet's outlet to the plinth
    let drains = match b.roof {
        Roof::Flat => side == Side::N || side == Side::W,
        Roof::Pitched | Roof::Hipped => side.along_s() == b.ridge_s,
        Roof::Mono => side == b.high.opposite(),
        Roof::Sawtooth => side.along_s() == b.ridge_s,
    };
    if drains && ground {
        for (p, q) in b.free(side, b.eave - 0.3, t) {
            if q - p < 2.0 {
                continue;
            }
            let a = q - 0.22;
            // all the way down: no opening in its way, no lower neighbour under it
            let down = b.free(side, b.z0 + 0.5, t).iter().any(|(c, d)| *c <= a - 0.3 && *d >= a + 0.3);
            if down && holes_z(&holes, a - 0.2, a + 0.2).is_empty() {
                f.bar(m, GALV, (a, 0.1, 0.25), (a, 0.1, b.eave - 0.12), 0.09);
                f.bx(m, GALV, (a - 0.09, a + 0.09), (b.eave - 0.3, b.eave - 0.12), (0.0, 0.2));
                for z in [0.9f32, b.eave * 0.5, b.eave - 0.7] {
                    f.bx(m, STEEL_DARK, (a - 0.08, a + 0.08), (z, z + 0.05), (0.0, 0.16));
                }
                f.bar(m, GALV, (a, 0.1, 0.25), (a, 0.3, 0.12), 0.09);
            }
        }
    }
    // a block that stands on another: the lower one's parapet and coping meet its end walls at the back
    if b.z0 > 0.0 && !side.along_s() {
        let base = &shell.blocks[0];
        if base.wall_top() > base.eave + 1e-3 && (b.hi[1] - base.hi[1]).abs() < 0.01 {
            f.trim
                .borrow_mut()
                .keep
                .push(([base.hi[1] - t - 0.04, base.hi[1] + 0.2, base.eave, base.wall_top() + 0.07], 10.0));
        }
    }
    // a door's step or a dock's apron stands against the wall's foot
    for pad in shell.pads.iter().filter(|p| p.side == side) {
        let (axis, c) = if side.along_s() { (0, 1) } else { (1, 0) };
        let at = if side.low() { pad.hi[c] } else { pad.lo[c] };
        if (at - f.base).abs() < 0.05 {
            f.trim.borrow_mut().keep.push(([pad.lo[axis], pad.hi[axis], 0.0, pad.h], 10.0));
        }
    }
    f.flush(m);
}

/// The heights the holes take out of a wall between `a0` and `a1`.
fn holes_z(holes: &[[f32; 4]], a0: f32, a1: f32) -> Vec<(f32, f32)> {
    holes.iter().filter(|h| h[0] < a1 + 0.03 && h[1] > a0 - 0.03).map(|h| (h[2] - 0.2, h[3] + 0.2)).collect()
}

/// What stands in and round an opening.
fn opening(m: &mut ArtMesh, f: &Face, shell: &Shell, b: &Block, o: &Opening, k: &Look, main: bool) {
    let t = shell.wall;
    let (a0, a1, z0, z1) = (o.a0, o.a1, o.z0, o.z1);
    let (w, mid) = (a1 - a0, (a0 + a1) / 2.0);
    let frame = Paint::WindowFrame;
    let masonry = matches!(shell.style, Style::Render | Style::Brick | Style::Precast);
    // the frame in the reveal: two jambs and a head
    let reveal = (-t * 0.55 - 0.03, -t * 0.55 + 0.04);
    let framed = |m: &mut ArtMesh, paint: Paint, e: f32| {
        f.bx(m, paint, (a0, a0 + e), (z0, z1), reveal);
        f.bx(m, paint, (a1 - e, a1), (z0, z1), reveal);
        f.bx(m, paint, (a0 + e, a1 - e), (z1 - e, z1), reveal);
    };
    let pane = |m: &mut ArtMesh, a: (f32, f32), z: (f32, f32)| {
        let c = -t * 0.55;
        let pts = [f.p(a.0, c, z.0), f.p(a.1, c, z.0), f.p(a.1, c, z.1), f.p(a.0, c, z.1)];
        m.poly(Paint::GlassClear, &pts, f.n());
        let back: Vec<Vec3> = pts.iter().rev().copied().collect();
        m.poly(Paint::GlassClear, &back, -f.n());
    };
    let lintel = |m: &mut ArtMesh, grow: f32, h: f32| {
        if masonry {
            f.plate(
                m,
                if shell.style == Style::Brick { k.trim } else { k.wall },
                (a0 - grow, a1 + grow),
                (z1, z1 + h),
                0.03,
            );
        } else {
            f.plate(m, k.trim, (a0 - 0.08, a1 + 0.08), (z1, z1 + 0.09), 0.03);
            f.plate(m, k.trim, (a0 - 0.08, a0), (z0, z1), 0.03);
            f.plate(m, k.trim, (a1, a1 + 0.08), (z0, z1), 0.03);
        }
    };
    // a light on its bracket, `z` the bracket's foot: under the eave, and not where it has no room over `clear`
    let lamp = |m: &mut ArtMesh, a: f32, z: f32, clear: f32| {
        let z = z.min(b.eave - 0.1);
        if z - 0.12 < clear - 1e-3 {
            return;
        }
        f.bx(m, STEEL_DARK, (a - 0.085, a + 0.085), (z, z + 0.06), (0.0, 0.2));
        f.bx(m, LAMP, (a - 0.065, a + 0.065), (z - 0.12, z), (0.0, 0.18));
    };
    match o.kind {
        OpenKind::Window => {
            framed(m, frame, 0.06);
            pane(m, (a0 + 0.06, a1 - 0.06), (z0, z1 - 0.06));
            if w > 0.95 {
                f.bx(m, frame, (mid - 0.025, mid + 0.025), (z0, z1 - 0.06), reveal);
            }
            if z1 - z0 > 1.25 {
                let z = z0 + (z1 - z0) * 0.62;
                f.bx(m, frame, (a0 + 0.06, a1 - 0.06), (z - 0.025, z + 0.025), reveal);
            }
            // the sill stands out of the wall, the lintel over the head
            f.bx(
                m,
                if masonry { CONCRETE } else { k.trim },
                (a0 - 0.09, a1 + 0.09),
                (z0 - 0.08, z0 + 0.012),
                (-t * 0.55, 0.09),
            );
            lintel(m, 0.14, 0.18);
            // shutters on a house, a unit under an office's or a shop's window now and then
            let homely = matches!(shell.usage, Use::House | Use::Terrace) && w < 1.4;
            let n = (a0 * 7.3 + z0 * 3.1) as u32;
            if homely && matches!(shell.style, Style::Render | Style::Plank) {
                for (c, d) in [(a0 - 0.1 - w * 0.42, a0 - 0.1), (a1 + 0.1, a1 + 0.1 + w * 0.42)] {
                    f.plate(m, k.accent, (c, d), (z0, z1), 0.025);
                    f.plate(m, k.line, (c + 0.04, d - 0.04), (z0 + (z1 - z0) * 0.48, z0 + (z1 - z0) * 0.52), 0.035);
                }
            } else if matches!(shell.usage, Use::Office | Use::Shop)
                && o.floor > 0
                && unit(shell.seed, 500 + n) < 0.3
                && b.free(o.side, z0 - 0.7, t).iter().any(|(p, q)| *p < mid - 0.5 && *q > mid + 0.5)
            {
                f.bx(m, CAB_TRIM, (mid - 0.38, mid + 0.38), (z0 - 0.62, z0 - 0.14), (0.0, 0.3));
                f.plate(m, STEEL_DARK, (mid - 0.3, mid + 0.3), (z0 - 0.54, z0 - 0.22), 0.31);
            }
        }
        OpenKind::Door | OpenKind::Pass => {
            framed(m, frame, 0.07);
            if o.kind == OpenKind::Pass {
                return;
            }
            // the leaf stands open, folded back flat against the wall inside (it hides nobody), where the wall is
            // whole; a light over the head, a number plate beside it
            let (l0, l1) = (a0 - w + 0.1, a0 - 0.03);
            let (r0, r1, ..) = b.wall_run(o.side, t);
            let clear = l0 > r0 + 0.05
                && l1 < r1
                && !b
                    .openings
                    .iter()
                    .any(|x| x.side == o.side && x.a0 < l1 + 0.1 && x.a1 > l0 - 0.1 && x.z0 < z1 && x.z1 > z0);
            if clear {
                f.bx(m, k.door, (l0, l1), (z0 + 0.02, z1 - 0.07), (-t - 0.055, -t - 0.01));
                f.bx(m, GALV, (l0 + 0.08, l0 + 0.2), (z0 + 0.98, z0 + 1.06), (-t - 0.1, -t - 0.055));
            }
            lintel(m, 0.16, 0.2);
            if b.z0 == 0.0 && o.floor == 0 {
                lamp(m, mid, z1 + 0.42, z1 + 0.05);
                if o.side == shell.door_side && main {
                    f.plate(m, k.trim, (a1 + 0.16, a1 + 0.36), (z0 + 1.45, z0 + 1.6), 0.02);
                    porch(m, f, shell, o, k);
                }
            } else {
                lamp(m, mid, z1 + 0.3, z1 + 0.05);
            }
        }
        OpenKind::Shop => {
            framed(m, STEEL_DARK, 0.07);
            pane(m, (a0 + 0.07, a1 - 0.07), (z0, z1 - 0.07));
            let n = (w / 1.3).round().max(1.0) as u32;
            for i in 1..n {
                let a = a0 + w * i as f32 / n as f32;
                f.bx(m, STEEL_DARK, (a - 0.03, a + 0.03), (z0, z1 - 0.07), reveal);
            }
            f.bx(m, CONCRETE, (a0 - 0.06, a1 + 0.06), (z0 - 0.07, z0 + 0.012), (-t * 0.55, 0.08));
            // the fascia with its sign's letters, and the awning on its arms
            f.plate(m, k.accent, (a0 - 0.12, a1 + 0.12), (z1 + 0.42, z1 + 0.9), 0.06);
            let letters = (w / 0.34).floor() as u32;
            for i in 1..letters.saturating_sub(1) {
                if unit(shell.seed, 700 + i + (a0 * 3.0) as u32) < 0.8 {
                    let a = a0 + 0.34 * i as f32;
                    f.plate(m, k.trim, (a, a + 0.22), (z1 + 0.56, z1 + 0.78), 0.075);
                }
            }
            let stripes = (w / 0.5).round().max(2.0) as u32;
            for i in 0..stripes {
                let (c, d) = (
                    a0 - 0.1 + (w + 0.2) * i as f32 / stripes as f32,
                    a0 - 0.1 + (w + 0.2) * (i + 1) as f32 / stripes as f32,
                );
                let paint = if i % 2 == 0 { k.accent } else { k.trim };
                let pts = [
                    f.p(c, 0.02, z1 + 0.38),
                    f.p(d, 0.02, z1 + 0.38),
                    f.p(d, 1.15, z1 + 0.04),
                    f.p(c, 1.15, z1 + 0.04),
                ];
                let up = (pts[1] - pts[0]).cross(pts[3] - pts[0]).normalize();
                let up = if up.z < 0.0 { -up } else { up };
                m.poly(paint, &pts, up);
                let under: Vec<Vec3> = pts.iter().rev().map(|p| *p - up * 0.03).collect();
                m.poly(paint, &under, -up);
                f.bx(m, paint, (c, d), (z1 - 0.1, z1 + 0.04), (1.15, 1.17));
            }
            for a in [a0 - 0.06, a1 + 0.06] {
                f.bar(m, STEEL_DARK, (a, 0.02, z1 + 0.05), (a, 1.14, z1 + 0.02), 0.04);
            }
        }
        OpenKind::BigDoor | OpenKind::Dock => {
            // a roller door, most of the way up: its drum's housing, the guides with their hazard feet, the curtain's
            // last slats, a bollard each side
            let hang = o.curtain();
            f.bx(m, STEEL_DARK, (a0 - 0.14, a1 + 0.14), (z1, z1 + 0.36), (0.0, 0.3));
            f.plate(m, GALV, (a0 - 0.1, a1 + 0.1), (z1 + 0.06, z1 + 0.3), 0.31);
            for (c, d) in [(a0 - 0.12, a0), (a1, a1 + 0.12)] {
                f.plate(m, STEEL_DARK, (c, d), (z0 + 1.2, z1), 0.08);
                for i in 0..4 {
                    let z = z0 + 0.3 * i as f32;
                    f.plate(m, if i % 2 == 0 { Paint::LineYellow } else { Paint::Hazard }, (c, d), (z, z + 0.3), 0.08);
                }
            }
            f.bx(m, Paint::RollerDoor, (a0, a1), (z1 - hang, z1), (-t * 0.5 - 0.028, -t * 0.5 + 0.028));
            for i in 0..3 {
                let z = z1 - hang + hang * i as f32 / 3.0;
                f.bx(m, STEEL_DARK, (a0, a1), (z, z + 0.04), (-t * 0.5 + 0.03, -t * 0.5 + 0.05));
            }
            for a in [a0 - 0.45, a1 + 0.45] {
                let p = |z: f32| f.p(a, 0.55, z);
                m.prism(Paint::LineYellow, p(z0), p(z0 + 0.95), 0.085, 8);
                m.prism(Paint::Hazard, p(z0 + 0.6), p(z0 + 0.75), 0.092, 8);
            }
            // the light over the drum's housing (under a dock's canopy)
            lamp(m, mid, if o.kind == OpenKind::Dock { z1 + 0.54 } else { z1 + 0.62 }, z1 + 0.36);
            if o.kind == OpenKind::Dock {
                // the canopy over the dock on its ties
                f.bx(m, k.roof, (a0 - 1.0, a1 + 1.0), (z1 + 0.62, z1 + 0.7), (0.0, 1.9));
                f.bx(m, k.trim, (a0 - 1.0, a1 + 1.0), (z1 + 0.54, z1 + 0.62), (1.82, 1.9));
                for a in [a0 - 0.8, a1 + 0.8] {
                    f.bar(m, GALV, (a, 0.0, z1 + 1.4), (a, 1.7, z1 + 0.7), 0.04);
                }
            }
        }
    }
}

/// A ground floor door's porch (posts, a little roof, a step) or its canopy on stays.
fn porch(m: &mut ArtMesh, f: &Face, shell: &Shell, o: &Opening, k: &Look) {
    let (a0, a1, z1) = (o.a0, o.a1, o.z1);
    match shell.porch {
        Porch::None => {}
        Porch::Canopy => {
            f.bx(m, k.trim, (a0 - 0.3, a1 + 0.3), (z1 + 0.18, z1 + 0.26), (0.0, 0.9));
            f.bx(m, k.roof, (a0 - 0.33, a1 + 0.33), (z1 + 0.26, z1 + 0.3), (0.0, 0.93));
            for a in [a0 - 0.22, a1 + 0.22] {
                f.bar(m, STEEL_DARK, (a, 0.0, z1 + 0.85), (a, 0.82, z1 + 0.3), 0.035);
            }
        }
        Porch::Porch => {
            let (p, q, deep) = (a0 - 0.45, a1 + 0.45, 1.3);
            for a in [p + 0.07, q - 0.07] {
                f.bx(m, k.trim, (a - 0.06, a + 0.06), (0.1, z1 + 0.2), (deep - 0.16, deep - 0.04));
                f.bar(m, k.trim, (a, deep - 0.1, z1 - 0.25), (a, deep - 0.45, z1 + 0.2), 0.06);
            }
            f.bx(m, k.trim, (p, q), (z1 + 0.2, z1 + 0.32), (deep - 0.18, deep - 0.02));
            // its roof falls away from the wall
            let (zh, zl) = (z1 + 0.78, z1 + 0.34);
            let pts = [
                f.p(p - 0.12, deep + 0.14, zl),
                f.p(q + 0.12, deep + 0.14, zl),
                f.p(q + 0.12, 0.0, zh),
                f.p(p - 0.12, 0.0, zh),
            ];
            slab(m, &pts, 0.07, k.roof, k.trim);
            for (a, s) in [(p - 0.02, -1.0f32), (q + 0.02, 1.0)] {
                let tri = [f.p(a, 0.0, z1 + 0.32), f.p(a, deep - 0.02, z1 + 0.32), f.p(a, 0.0, zh - 0.08)];
                m.poly(k.wall, &tri, (f.p(1.0, 0.0, 0.0) - f.p(0.0, 0.0, 0.0)) * s);
                let back: Vec<Vec3> = tri.iter().rev().copied().collect();
                m.poly(k.wall, &back, (f.p(1.0, 0.0, 0.0) - f.p(0.0, 0.0, 0.0)) * -s);
            }
        }
    }
}

/// A roof's sheet from its top face: the top in `top`, its edges and underside in `edge`.
fn slab(m: &mut ArtMesh, pts: &[Vec3], thick: f32, top: Paint, edge: Paint) {
    let n = pts.len();
    let mut up = Vec3::ZERO;
    for i in 0..n {
        up += pts[i].cross(pts[(i + 1) % n]);
    }
    let up = up.normalize_or_zero();
    let (pts, up): (Vec<Vec3>, Vec3) =
        if up.dot(Vec3::Z) < 0.0 { (pts.iter().rev().copied().collect(), -up) } else { (pts.to_vec(), up) };
    let down = |p: Vec3| p - Vec3::Z * thick;
    m.poly(top, &pts, up);
    let under: Vec<Vec3> = pts.iter().rev().map(|p| down(*p)).collect();
    m.poly(edge, &under, -up);
    let mid = pts.iter().copied().sum::<Vec3>() / n as f32;
    for i in 0..n {
        let (a, b) = (pts[i], pts[(i + 1) % n]);
        let out = (b - a).cross(Vec3::Z);
        let out = if out.dot((a + b) / 2.0 - mid) < 0.0 { -out } else { out };
        m.poly(edge, &[a, b, down(b), down(a)], out.normalize_or_zero());
    }
}

/// A block's roof: its slopes with their courses or seams, a ridge, gutters; a sawtooth's lights.
fn roof(m: &mut ArtMesh, l: &Local, shell: &Shell, b: &Block, k: &Look) {
    let sheet = k.roof == BLD_SHEET || k.roof == BLD_ROOF_GREEN;
    for slope in b.slopes(shell.over) {
        let pts: Vec<Vec3> = slope.iter().map(|p| l.p(p[0], p[1], p[2])).collect();
        slab(m, &pts, ROOF_THICK, k.roof, k.trim);
        // its low edge and what is above it: the corners in order of height
        let n = pts.len();
        let low = (0..n)
            .min_by(|&i, &j| (pts[i].z + pts[(i + 1) % n].z).total_cmp(&(pts[j].z + pts[(j + 1) % n].z)))
            .unwrap();
        let (l0, l1) = (pts[low], pts[(low + 1) % n]);
        let (h1, h0) =
            if n == 3 { (pts[(low + 2) % n], pts[(low + 2) % n]) } else { (pts[(low + 2) % n], pts[(low + 3) % n]) };
        let up = (l1 - l0).cross(h0 - l0).normalize_or_zero();
        let up = if up.z < 0.0 { -up } else { up };
        let (fall, wide) = ((h0 - l0).length().max((h1 - l1).length()), (l1 - l0).length());
        if sheet {
            // standing seams up the slope
            let seams = (wide / 1.0).round().max(1.0) as u32;
            for i in 1..seams {
                let f = i as f32 / seams as f32;
                let (p, q) = (l0.lerp(l1, f), h0.lerp(h1, f));
                m.bar(k.line, p + up * 0.02 + (q - p) * 0.02, q + up * 0.02 - (q - p) * 0.02, 0.05);
            }
        } else {
            // the tiles' courses across it
            let rows = (fall / 0.75).round().max(1.0) as u32;
            for i in 1..rows {
                let f = i as f32 / rows as f32;
                let (p, q) = (l0.lerp(h0, f), l1.lerp(h1, f));
                if (q - p).length() > 0.3 {
                    m.bar(k.line, p + up * 0.015 + (q - p) * 0.01, q + up * 0.015 - (q - p) * 0.01, 0.045);
                }
            }
        }
        // the gutter under the low edge, on its brackets
        if b.roof != Roof::Sawtooth {
            let d = (l1 - l0).normalize_or_zero();
            let out = d.cross(Vec3::Z);
            let out = if out.dot(l0 - h0) < 0.0 { -out } else { out };
            let g = |p: Vec3| p + out * 0.07 - Vec3::Z * (ROOF_THICK + 0.02);
            m.bar(GALV, g(l0 + d * 0.02), g(l1 - d * 0.02), 0.11);
        }
    }
    let (e, r) = (b.eave, b.rise);
    let (ku, kv) = if b.ridge_s { (0, 1) } else { (1, 0) };
    let at = |u: f32, v: f32, z: f32| if b.ridge_s { l.p(u, v, z) } else { l.p(v, u, z) };
    let vm = (b.lo[kv] + b.hi[kv]) / 2.0;
    match b.roof {
        Roof::Pitched | Roof::Hipped => {
            // the ridge's cap
            // as far as the roof's own sheet at a gable (a little short of its edge), to the hip's head at a hip, and
            // short of the neighbour's own ridge where the roof runs into a neighbour's
            let run = |side: Side| {
                let i = side.index();
                if b.into[i] > 0.0 {
                    0.03 - b.into[i]
                } else if b.roof == Roof::Hipped {
                    ((b.hi[kv] - b.lo[kv]) / 2.0).min((b.hi[ku] - b.lo[ku]) / 2.0 - 0.05)
                } else if b.joined.iter().any(|j| j.side == side) {
                    0.02 - b.verge.min(0.1)
                } else {
                    0.02 - b.verge
                }
            };
            let (lo_side, hi_side) = if b.ridge_s { (Side::W, Side::E) } else { (Side::S, Side::N) };
            let (u0, u1) = (b.lo[ku] + run(lo_side), b.hi[ku] - run(hi_side));
            if u1 - u0 > 0.2 {
                m.bar(k.line, at(u0, vm, e + r + 0.03), at(u1, vm, e + r + 0.03), 0.16);
            }
        }
        Roof::Sawtooth => {
            // the north lights: glass between mullions, a head and a sill, a gutter in each valley
            for [u, v0, v1, z0, z1] in b.lights() {
                let bx = |m: &mut ArtMesh, paint: Paint, v: (f32, f32), z: (f32, f32), d: (f32, f32)| {
                    m.cuboid(paint, at(u + d.0, v.0, z.0), at(u + d.1, v.1, z.1));
                };
                bx(m, Paint::WindowFrame, (v0, v1), (z0, z0 + 0.1), (0.0, 0.12));
                bx(m, Paint::WindowFrame, (v0, v1), (z1 - 0.12, z1), (0.0, 0.12));
                let n = ((v1 - v0) / 1.4).round().max(1.0) as u32;
                for i in 0..=n {
                    let v = v0 + (v1 - v0 - 0.08) * i as f32 / n as f32;
                    bx(m, Paint::WindowFrame, (v, v + 0.08), (z0 + 0.1, z1 - 0.12), (0.0, 0.12));
                }
                let pts = [
                    at(u + 0.06, v0, z0 + 0.1),
                    at(u + 0.06, v1, z0 + 0.1),
                    at(u + 0.06, v1, z1 - 0.12),
                    at(u + 0.06, v0, z1 - 0.12),
                ];
                let n = at(u - 1.0, v0, 0.0) - at(u, v0, 0.0);
                m.poly(Paint::GlassClear, &pts, n);
                let back: Vec<Vec3> = pts.iter().rev().copied().collect();
                m.poly(Paint::GlassClear, &back, -n);
                if u > b.lo[ku] + 0.1 {
                    // the valley's gutter, as long as the roof is wide (the roof stops at a neighbour's wall)
                    let (lo_side, hi_side) = if b.ridge_s { (Side::S, Side::N) } else { (Side::W, Side::E) };
                    let over = |side: Side| {
                        if b.joined.iter().any(|j| j.side == side) { shell.over.min(0.1) } else { shell.over }
                    };
                    m.bar(
                        GALV,
                        at(u - 0.1, v0 - over(lo_side) + 0.03, e + 0.04),
                        at(u - 0.1, v1 + over(hi_side) - 0.03, e + 0.04),
                        0.14,
                    );
                }
            }
        }
        _ => {}
    }
}

/// What carries a roof nothing hides from inside: a beam under each of a sawtooth's lights; under any other roof a
/// tie beam every few metres, with a post to the ridge and two struts where the roof has one.
fn frames(m: &mut ArtMesh, l: &Local, shell: &Shell, b: &Block) {
    let t = shell.wall;
    let (e, r) = (b.eave, b.rise);
    let z = e - 0.11;
    match b.roof {
        Roof::Flat => {}
        Roof::Sawtooth => {
            let at = |u: f32, v: f32, z: f32| if b.ridge_s { l.p(u, v, z) } else { l.p(v, u, z) };
            let (ku, kv) = if b.ridge_s { (0, 1) } else { (1, 0) };
            for [u, ..] in b.lights() {
                if u > b.lo[ku] + 0.5 {
                    m.bar(STEEL_DARK, at(u + 0.06, b.lo[kv] + t, z), at(u + 0.06, b.hi[kv] - t, z), 0.2);
                }
            }
        }
        Roof::Pitched | Roof::Hipped => {
            let at = |u: f32, v: f32, z: f32| if b.ridge_s { l.p(u, v, z) } else { l.p(v, u, z) };
            let (ku, kv) = if b.ridge_s { (0, 1) } else { (1, 0) };
            let (v0, v1) = (b.lo[kv] + t, b.hi[kv] - t);
            let (vm, half) = ((v0 + v1) / 2.0, (v1 - v0) / 2.0);
            let long = b.hi[ku] - b.lo[ku];
            let n = (long / 3.5).round().max(1.0) as u32;
            // (a hipped roof's ends come down: the frames keep clear of them)
            let clear = if b.roof == Roof::Hipped { half + t + 0.4 } else { 0.0 };
            for i in 1..n {
                let u = b.lo[ku] + long * i as f32 / n as f32;
                if u < b.lo[ku] + clear || u > b.hi[ku] - clear {
                    continue;
                }
                m.bar(BLD_DOOR_WOOD, at(u, v0, z), at(u, v1, z), 0.14);
                if r > 0.9 {
                    m.bar(BLD_DOOR_WOOD, at(u, vm, z + 0.07), at(u, vm, e + r - 0.3), 0.1);
                    for s in [-1.0f32, 1.0] {
                        m.bar(
                            BLD_DOOR_WOOD,
                            at(u, vm + s * half * 0.5, z + 0.07),
                            at(u, vm + s * 0.05, e + r * 0.6),
                            0.08,
                        );
                    }
                }
            }
        }
        Roof::Mono => {
            // across the fall, wall to wall
            let s_fall = !b.high.along_s();
            let at = |u: f32, v: f32, z: f32| if s_fall { l.p(v, u, z) } else { l.p(u, v, z) };
            let (ku, kv) = if s_fall { (1, 0) } else { (0, 1) };
            let long = b.hi[ku] - b.lo[ku];
            let n = (long / 3.5).round().max(1.0) as u32;
            for i in 1..n {
                let u = b.lo[ku] + long * i as f32 / n as f32;
                m.bar(BLD_DOOR_WOOD, at(u, b.lo[kv] + t, z), at(u, b.hi[kv] - t, z), 0.14);
            }
        }
    }
}

/// The stairs in their well: every storey's two half flights on their stringers, the landing between them, rails
/// on the open sides, and a guard round the well on the top floor.
fn stairs(m: &mut ArtMesh, l: &Local, shell: &Shell) {
    let Some(st) = shell.stair else { return };
    let rise = st.rise();
    let ((b0, b1), (a0, a1)) = (st.lane(0), st.lane(1));
    let rail = |m: &mut ArtMesh, p: (f32, f32, f32), q: (f32, f32, f32)| {
        l.bar(m, STEEL_DARK, (p.0, p.1, p.2 + 0.95), (q.0, q.1, q.2 + 0.95), 0.05);
        l.bar(m, STEEL_DARK, (p.0, p.1, p.2 + 0.5), (q.0, q.1, q.2 + 0.5), 0.03);
        for e in [p, q] {
            l.bar(m, STEEL_DARK, e, (e.0, e.1, e.2 + 0.95), 0.045);
        }
    };
    for k in 0..st.flights {
        for i in 0..2 * st.half {
            let [s0, s1, t0, t1, z] = st.step(k, i);
            l.cuboid(m, BLD_SCREED, s0, t0 + 0.05, (z - rise - STEP_THICK + 0.02).max(0.002), s1, t1 - 0.05, z);
        }
        let (r, z) = st.landing(k);
        l.cuboid(m, BLD_SCREED, r[0], r[1], z - STEP_THICK, r[2], r[3], z);
        let (base, mid, top) = (k as f32 * st.floor_h, z, (k + 1) as f32 * st.floor_h);
        let (near, far, end) = (st.at(0.0), st.at(st.run), st.at(st.run + LANE));
        for t in [a0 + 0.025, a1 - 0.025] {
            l.bar(m, STEEL_DARK, (near, t, base - 0.08), (far, t, mid - 0.08), 0.05);
        }
        for t in [b0 + 0.025, b1 - 0.025] {
            l.bar(m, STEEL_DARK, (far, t, mid - 0.08), (near, t, top - 0.08), 0.05);
        }
        // rails: the first half's on the room's side, round the landing, the second half's between the lanes
        rail(m, (near, a0 + 0.06, base), (far, a0 + 0.06, mid));
        rail(m, (far, a0 + 0.06, mid), (end - st.dir * 0.06, a0 + 0.06, mid));
        rail(m, (far, a1, mid), (near, a1, top));
    }
    // the guard on the top floor: along the well's side, and across the lane nothing climbs from
    let top = st.flights as f32 * st.floor_h;
    let (near, end) = (st.at(0.0), st.at(st.run + LANE - 0.06));
    let n = ((st.run + LANE) / 1.3).ceil().max(1.0) as u32;
    for i in 0..n {
        let (p, q) = (near + (end - near) * i as f32 / n as f32, near + (end - near) * (i + 1) as f32 / n as f32);
        rail(m, (p, a0 - 0.04, top), (q, a0 - 0.04, top));
    }
    rail(m, (near - st.dir * 0.04, a0 - 0.04, top), (near - st.dir * 0.04, a1 - 0.06, top));
}

/// The steel stair outside: treads on two stringers, a landing on posts, a rail on its open side.
fn out_stair(m: &mut ArtMesh, l: &Local, shell: &Shell, st: &OutStair) {
    let f = Face::of(l, &shell.blocks[0], st.side);
    let (near, far) = (0.03, 0.03 + (st.c1 - st.c0));
    let rise = st.top / st.steps as f32;
    for i in 0..st.steps {
        let z = rise * (i + 1) as f32;
        f.bx(
            m,
            GALV,
            (st.a0 + i as f32 * TREAD, st.a0 + (i + 1) as f32 * TREAD + 0.02),
            (z - 0.05, z),
            (near + 0.05, far - 0.05),
        );
    }
    let (end, top) = (st.a0 + st.run, st.top);
    for c in [near + 0.03, far - 0.03] {
        f.bar(m, STEEL_DARK, (st.a0, c, 0.0), (end, c, top - 0.08), 0.1);
        f.bar(m, STEEL_DARK, (end + 0.012, c, top - 0.08), (end + st.landing - 0.012, c, top - 0.08), 0.1);
    }
    f.bx(m, GALV, (end, end + st.landing), (top - 0.05, top), (near, far));
    for a in [end + 0.08, end + st.landing - 0.08] {
        f.bar(m, STEEL_DARK, (a, far - 0.06, 0.08), (a, far - 0.06, top - 0.1), 0.09);
        f.bx(m, CONCRETE, (a - 0.14, a + 0.14), (0.0, 0.08), (far - 0.2, far + 0.08));
    }
    f.bar(m, STEEL_DARK, (end + 0.08, far - 0.06, top * 0.45), (end + st.landing - 0.08, far - 0.06, top - 0.2), 0.05);
    // the rail: along the flight, round the landing
    let c = far - 0.03;
    f.bar(m, Paint::LineYellow, (st.a0, c, 1.0), (end, c, top + 1.0), 0.05);
    f.bar(m, STEEL_DARK, (st.a0, c, 0.5), (end, c, top + 0.5), 0.035);
    f.bar(m, Paint::LineYellow, (end, c, top + 1.0), (end + st.landing, c, top + 1.0), 0.05);
    f.bar(m, STEEL_DARK, (end, c, top + 0.5), (end + st.landing, c, top + 0.5), 0.035);
    f.bar(m, Paint::LineYellow, (end + st.landing, c, top + 1.0), (end + st.landing, near, top + 1.0), 0.05);
    f.bar(m, STEEL_DARK, (end + st.landing, c, top + 0.5), (end + st.landing, near, top + 0.5), 0.035);
    let posts = (st.run / 1.3).round().max(1.0) as u32;
    for i in 0..=posts {
        let g = i as f32 / posts as f32;
        f.bar(m, STEEL_DARK, (st.a0 + st.run * g, c, top * g), (st.a0 + st.run * g, c, top * g + 1.0), 0.045);
    }
    for a in [end + st.landing] {
        f.bar(m, STEEL_DARK, (a, c, top), (a, c, top + 1.0), 0.045);
        f.bar(m, STEEL_DARK, (a, near, top), (a, near, top + 1.0), 0.045);
    }
}

/// A dock's apron with its hazard edge and bumpers, or a door's step.
fn pad(m: &mut ArtMesh, l: &Local, shell: &Shell, p: &Pad, k: &Look) {
    l.cuboid(m, CONCRETE, p.lo[0], p.lo[1], 0.0, p.hi[0], p.hi[1], p.h);
    if !p.dock {
        return;
    }
    let base = match p.side {
        Side::S => p.hi[1],
        Side::N => p.lo[1],
        Side::W => p.hi[0],
        Side::E => p.lo[0],
    };
    let f = Face { l, side: p.side, base, trim: RefCell::default() };
    let axis = if p.side.along_s() { 0 } else { 1 };
    let (a0, a1) = (p.lo[axis], p.hi[axis]);
    let deep = if p.side.along_s() { p.hi[1] - p.lo[1] } else { p.hi[0] - p.lo[0] };
    let n = ((a1 - a0) / 0.5).round().max(2.0) as u32;
    for i in 0..n {
        let (c, d) = (a0 + (a1 - a0) * i as f32 / n as f32, a0 + (a1 - a0) * (i + 1) as f32 / n as f32);
        f.bx(
            m,
            if i % 2 == 0 { Paint::LineYellow } else { Paint::Hazard },
            (c, d),
            (p.h, p.h + 0.012),
            (deep - 0.22, deep - 0.02),
        );
    }
    for a in [a0 + 0.7, a1 - 0.7] {
        f.bx(m, RUBBER, (a - 0.15, a + 0.15), (0.02, p.h - 0.02), (deep, deep + 0.09));
    }
    // a ramp up its end and a rail post at each corner
    let pts = [f.p(a0 - 1.1, 0.3, 0.0), f.p(a0, 0.3, p.h), f.p(a0, deep - 0.3, p.h), f.p(a0 - 1.1, deep - 0.3, 0.0)];
    slab(m, &pts, 0.0, CONCRETE, CONCRETE);
    for (a, c) in [(a0 - 1.1, 0.3), (a0 - 1.1, deep - 0.3)] {
        let side = [f.p(a, c, 0.0), f.p(a0, c, 0.0), f.p(a0, c, p.h)];
        let n = (f.p(0.0, 1.0, 0.0) - f.p(0.0, 0.0, 0.0)) * if c < 1.0 { -1.0 } else { 1.0 };
        m.poly(CONCRETE, &side, n);
    }
    let _ = (k, shell);
}

/// The roof's plant: cooling units on their feet, a tank on a frame, the stair's head.
fn plant(m: &mut ArtMesh, l: &Local, shell: &Shell) {
    for p in &shell.plant {
        let (lo, hi) = (p.lo, p.hi);
        let (ms, mt) = ((lo[0] + hi[0]) / 2.0, (lo[1] + hi[1]) / 2.0);
        match p.kind {
            PlantKind::Ac => {
                for s in [lo[0] + 0.08, hi[0] - 0.2] {
                    l.cuboid(m, STEEL_DARK, s, lo[1] + 0.05, lo[2], s + 0.12, hi[1] - 0.05, lo[2] + 0.12);
                }
                l.cuboid(m, CAB_TRIM, lo[0], lo[1], lo[2] + 0.12, hi[0], hi[1], hi[2]);
                m.prism(STEEL_DARK, l.p(ms, mt, hi[2]), l.p(ms, mt, hi[2] + 0.05), (hi[1] - lo[1]) * 0.42, 10);
                m.prism(GALV, l.p(ms, mt, hi[2] + 0.05), l.p(ms, mt, hi[2] + 0.07), 0.1, 6);
                for i in 0..4 {
                    let z = lo[2] + 0.28 + 0.14 * i as f32;
                    l.cuboid(m, STEEL_DARK, lo[0] + 0.1, lo[1] - 0.012, z, hi[0] - 0.1, lo[1], z + 0.07);
                }
                l.bar(m, GALV, (hi[0], mt, lo[2] + 0.3), (hi[0] + 0.35, mt, lo[2] + 0.05), 0.07);
            }
            PlantKind::Tank => {
                let r = (hi[0] - lo[0]) / 2.0;
                for (s, t) in [
                    (lo[0] + 0.1, lo[1] + 0.1),
                    (hi[0] - 0.1, lo[1] + 0.1),
                    (hi[0] - 0.1, hi[1] - 0.1),
                    (lo[0] + 0.1, hi[1] - 0.1),
                ] {
                    l.bar(m, STEEL_DARK, (s, t, lo[2]), (s, t, lo[2] + 0.4), 0.09);
                }
                l.cuboid(m, STEEL_DARK, lo[0], lo[1], lo[2] + 0.4, hi[0], hi[1], lo[2] + 0.48);
                m.prism(GALV, l.p(ms, mt, lo[2] + 0.48), l.p(ms, mt, hi[2] - 0.1), r * 0.96, 10);
                m.frustum(GALV, l.p(ms, mt, hi[2] - 0.1), l.p(ms, mt, hi[2]), r * 0.96, r * 0.3, 10);
                m.prism(STEEL_DARK, l.p(ms, mt, lo[2] + 0.9), l.p(ms, mt, lo[2] + 0.98), r, 10);
                l.bar(m, VALVE, (ms, lo[1] - 0.02, lo[2] + 0.62), (ms, lo[1] - 0.3, lo[2] + 0.1), 0.08);
            }
            PlantKind::Head => {
                // the stair's head: a little house with a door and its own cap
                l.cuboid(m, BLD_GREY, lo[0], lo[1], lo[2], hi[0], hi[1], hi[2] - 0.12);
                l.cuboid(m, BLD_WHITE, lo[0] - 0.1, lo[1] - 0.1, hi[2] - 0.12, hi[0] + 0.1, hi[1] + 0.1, hi[2]);
                l.cuboid(m, BLD_DOOR_BLUE, ms - 0.45, lo[1] - 0.02, lo[2] + 0.05, ms + 0.45, lo[1], lo[2] + 2.0);
                l.cuboid(m, LAMP, ms - 0.08, lo[1] - 0.12, lo[2] + 2.06, ms + 0.08, lo[1], lo[2] + 2.16);
                l.cuboid(m, STEEL_DARK, hi[0], mt - 0.3, lo[2] + 1.2, hi[0] + 0.02, mt + 0.3, lo[2] + 1.7);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::harbour::Paint;
    use crate::harbour::mesh::ArtMesh;
    use crate::kit::{build_local, shared};
    use bevy::math::Vec3;
    use vetf_sim::kit::catalog::Catalog;
    use vetf_sim::kit::piece::{KitPiece, place};
    use vetf_sim::kit::{Detail, Env};

    pub(super) fn flat(_: f64, _: f64) -> Option<f64> {
        Some(0.0)
    }

    /// A building's mesh in its own frame (the pivot under the footprint's middle).
    pub(super) fn built(size: [f64; 3], settings: &str) -> ArtMesh {
        let c = Catalog::embedded();
        let kit = shared();
        let art = kit.iter().find(|a| a.id == "building_shell").unwrap();
        let mut p = KitPiece::new("b", "building_shell", [0.0; 3]);
        p.dimensions_m = Some(size);
        p.settings = ron::from_str(settings).unwrap();
        let piece = &place(&[p], 3, &c, &flat).0[0];
        build_local(Some(art), &piece.ctx(&Env::default(), Detail::Full), &c.kit.request).mesh
    }

    /// The sheet's buildings: name, size, settings.
    pub(super) const SHEET: &[(&str, [f64; 3], &str)] = &[
        (
            "house",
            [11.0, 10.0, 8.5],
            r#"{ "use": "house", "form": "l", "style": "render", "colour": "cream", "roof": "pitched", "chimneys": 1, "wing_share": 0.42 }"#,
        ),
        (
            "terrace",
            [6.0, 10.0, 9.5],
            r#"{ "use": "terrace", "style": "brick", "colour": "brick", "roof": "pitched", "roof_colour": "slate", "chimneys": 1 }"#,
        ),
        (
            "shop",
            [13.0, 10.0, 8.5],
            r#"{ "use": "shop", "style": "render", "colour": "teal", "roof": "hipped", "outside_stair": "e" }"#,
        ),
        (
            "works",
            [30.0, 18.0, 10.5],
            r#"{ "use": "works", "form": "annex", "style": "ribbed", "colour": "grey", "roof": "sawtooth", "floor_h_m": 6.0, "bay_m": 5.0, "wing_share": 0.22 }"#,
        ),
        (
            "office",
            [20.0, 15.0, 14.5],
            r#"{ "use": "office", "form": "setback", "style": "precast", "colour": "sand", "roof": "flat", "floor_h_m": 3.3, "plant": 0.9 }"#,
        ),
        (
            "shed",
            [10.0, 6.5, 4.6],
            r#"{ "use": "shed", "form": "lean_to", "style": "plank", "colour": "green", "roof": "pitched", "wing_share": 0.32, "pitch_deg": 28.0 }"#,
        ),
    ];

    /// A software picture of a mesh for its author (no GPU, no game): flat faces in two tones, a depth buffer.
    fn picture(mesh: &ArtMesh, azimuth_deg: f32, w: usize, h: usize) -> Vec<u8> {
        let (az, el) = (azimuth_deg.to_radians(), 24.0f32.to_radians());
        // the eye looks along `fwd`; z is up
        let fwd = Vec3::new(az.cos() * el.cos(), az.sin() * el.cos(), -el.sin());
        let right = fwd.cross(Vec3::Z).normalize();
        let up = right.cross(fwd);
        let sun = Vec3::new(-0.5, -0.65, 0.75).normalize();
        // the mesh is in the game's frame (x, up, -y): back to the piece's
        let pts = |p: &[f32; 3]| Vec3::new(p[0], -p[2], p[1]);
        let (mut lo, mut hi) = (Vec3::splat(f32::MAX), Vec3::splat(f32::MIN));
        for part in mesh.parts.values() {
            for p in &part.positions {
                let q = pts(p);
                let v = Vec3::new(q.dot(right), q.dot(up), q.dot(fwd));
                lo = lo.min(v);
                hi = hi.max(v);
            }
        }
        let scale = ((w as f32 - 20.0) / (hi.x - lo.x)).min((h as f32 - 20.0) / (hi.y - lo.y));
        let mut rgb = vec![0u8; w * h * 3];
        for (i, px) in rgb.chunks_mut(3).enumerate() {
            let y = i / w;
            px.copy_from_slice(if y > h * 3 / 4 { &[150, 158, 120] } else { &[150, 180, 215] });
        }
        let mut depth = vec![f32::MAX; w * h];
        let mut parts: Vec<(&Paint, &crate::harbour::mesh::Part)> = mesh.parts.iter().collect();
        parts.sort_by_key(|(p, _)| matches!(p, Paint::GlassClear));
        for (paint, part) in parts {
            let c = paint.srgb();
            let glass = matches!(paint, Paint::GlassClear);
            for t in part.indices.chunks(3) {
                let v: Vec<Vec3> = t.iter().map(|&i| pts(&part.positions[i as usize])).collect();
                let n = (v[1] - v[0]).cross(v[2] - v[0]).normalize_or_zero();
                if n.dot(fwd) > 0.0 {
                    continue;
                }
                let tone = if n.dot(sun) > 0.15 {
                    1.0
                } else if n.z > 0.5 {
                    0.85
                } else {
                    0.66
                };
                let s: Vec<(f32, f32, f32)> = v
                    .iter()
                    .map(|q| {
                        ((q.dot(right) - lo.x) * scale + 10.0, h as f32 - 10.0 - (q.dot(up) - lo.y) * scale, q.dot(fwd))
                    })
                    .collect();
                let (x0, x1) = (
                    s.iter().map(|p| p.0).fold(f32::MAX, f32::min).floor().max(0.0) as usize,
                    s.iter().map(|p| p.0).fold(0.0, f32::max).ceil().min(w as f32 - 1.0) as usize,
                );
                let (y0, y1) = (
                    s.iter().map(|p| p.1).fold(f32::MAX, f32::min).floor().max(0.0) as usize,
                    s.iter().map(|p| p.1).fold(0.0, f32::max).ceil().min(h as f32 - 1.0) as usize,
                );
                let area = (s[1].0 - s[0].0) * (s[2].1 - s[0].1) - (s[2].0 - s[0].0) * (s[1].1 - s[0].1);
                if area.abs() < 1e-6 {
                    continue;
                }
                for y in y0..=y1 {
                    for x in x0..=x1 {
                        let (px, py) = (x as f32 + 0.5, y as f32 + 0.5);
                        let a = ((s[1].0 - px) * (s[2].1 - py) - (s[2].0 - px) * (s[1].1 - py)) / area;
                        let b = ((s[2].0 - px) * (s[0].1 - py) - (s[0].0 - px) * (s[2].1 - py)) / area;
                        let g = 1.0 - a - b;
                        if a < 0.0 || b < 0.0 || g < 0.0 {
                            continue;
                        }
                        let z = a * s[0].2 + b * s[1].2 + g * s[2].2;
                        let i = y * w + x;
                        if z < depth[i] {
                            for k in 0..3 {
                                let new = c[k] as f32 * tone;
                                rgb[i * 3 + k] =
                                    if glass { (rgb[i * 3 + k] as f32 * 0.55 + new * 0.45) as u8 } else { new as u8 };
                            }
                            if !glass {
                                depth[i] = z;
                            }
                        }
                    }
                }
            }
        }
        rgb
    }

    /// Nothing a body could hide behind is drawn where nothing stops a shot: every upright face of the building that
    /// is at least 0.4 m across both ways, and not glass, has a solid of its collision within a forearm's reach.
    #[test]
    fn the_building_draws_no_fake_cover() {
        use vetf_sim::kit::piece::export;
        let c = Catalog::embedded();
        let mut cases: Vec<(String, [f64; 3], String)> =
            SHEET.iter().map(|(n, s, t)| (n.to_string(), *s, t.to_string())).collect();
        for form in ["box", "l", "t", "u", "annex", "lean_to", "setback"] {
            for roof in ["flat", "pitched", "hipped", "mono", "sawtooth"] {
                cases.push((
                    format!("{form} {roof}"),
                    [16.0, 12.0, 10.0],
                    format!(r#"{{ "form": "{form}", "roof": "{roof}", "outside_stair": "n", "chimneys": 2 }}"#),
                ));
            }
        }
        let mut bad = Vec::new();
        for (name, size, settings) in &cases {
            let mut p = KitPiece::new("b", "building_shell", [0.0; 3]);
            p.dimensions_m = Some(*size);
            p.settings = ron::from_str(settings).unwrap();
            let piece = &place(&[p], 3, &c, &flat).0[0];
            let solids = export(piece, &c, &Env::default(), "m", [0.0; 3]).unwrap();
            let mesh = built(*size, settings);
            for (paint, part) in &mesh.parts {
                if matches!(paint, Paint::GlassClear | Paint::GlassGlint) {
                    continue;
                }
                for t in part.indices.chunks(3) {
                    let v: Vec<Vec3> = t.iter().map(|&i| Vec3::from_array(part.positions[i as usize])).collect();
                    let n = (v[1] - v[0]).cross(v[2] - v[0]);
                    let area2 = n.length();
                    let longest = (v[1] - v[0]).length().max((v[2] - v[1]).length()).max((v[0] - v[2]).length());
                    // the mesh and the solids are both in the game's frame: y is up
                    let top = v.iter().map(|q| q.y).fold(f32::MIN, f32::max);
                    if area2 < 1e-6 || (n.y / area2).abs() > 0.5 || area2 / longest < 0.4 || top < 0.3 {
                        continue;
                    }
                    let mid = (v[0] + v[1] + v[2]) / 3.0;
                    let near = solids.iter().any(|s| {
                        let (lo, hi) = (s.volume.aabb.min, s.volume.aabb.max);
                        (0..3).all(|i| mid[i] as f64 > lo[i] - 0.35 && (mid[i] as f64) < hi[i] + 0.35)
                    });
                    if !near {
                        bad.push(format!("{name}: {paint:?} at {mid:.2}"));
                    }
                }
            }
        }
        bad.dedup();
        assert!(bad.is_empty(), "{} faces: {:#?}", bad.len(), &bad[..bad.len().min(30)]);
    }

    /// The sheet's buildings and every form under every roof keep to the budget and hold no fighting faces.
    #[test]
    fn every_form_and_roof_is_in_budget_and_does_not_flicker() {
        let c = Catalog::embedded();
        let budget = c.pieces["building_shell"].budget_tris as usize;
        let mut cases: Vec<(String, [f64; 3], String)> =
            SHEET.iter().map(|(n, s, t)| (n.to_string(), *s, t.to_string())).collect();
        for form in ["box", "l", "t", "u", "annex", "lean_to", "setback"] {
            for roof in ["flat", "pitched", "hipped", "mono", "sawtooth"] {
                for (usage, style) in [
                    ("house", "render"),
                    ("shop", "brick"),
                    ("works", "ribbed"),
                    ("office", "precast"),
                    ("shed", "plank"),
                    ("terrace", "brick"),
                ] {
                    cases.push((
                        format!("{form} {roof} {usage}"),
                        [18.0, 13.0, 11.0],
                        format!(r#"{{ "form": "{form}", "roof": "{roof}", "use": "{usage}", "style": "{style}", "outside_stair": "n", "chimneys": 2, "vary": 0.5 }}"#),
                    ));
                }
            }
        }
        let mut fights = Vec::new();
        // `KIT_FIGHTS=<file>` lists every one of them
        let all = std::env::var("KIT_FIGHTS").ok();
        for (name, size, settings) in &cases {
            let mesh = built(*size, settings);
            assert!(mesh.triangles() <= budget, "{name}: {} triangles, the budget is {budget}", mesh.triangles());
            let limit = if all.is_some() { 400 } else { 4 };
            fights.extend(mesh.fighting_faces(limit).into_iter().map(|f| format!("{name}: {f}")));
        }
        if let Some(file) = all {
            std::fs::write(
                file,
                fights.join(
                    "
",
                ),
            )
            .unwrap();
        }
        // one line a pair of paints and a case
        let mut seen = std::collections::BTreeSet::new();
        let short: Vec<&String> =
            fights.iter().filter(|f| seen.insert(f.split(" at ").next().unwrap().to_string())).collect();
        assert!(
            fights.is_empty(),
            "{} fights, {} kinds: {:#?}",
            fights.len(),
            short.len(),
            &short[..short.len().min(60)]
        );
    }

    /// `KIT_PREVIEW=<folder>` writes the sheet's buildings as pictures (PPM), front and back; without it, nothing.
    #[test]
    fn preview() {
        let Ok(dir) = std::env::var("KIT_PREVIEW") else { return };
        let (w, h) = (900, 600);
        for (name, size, settings) in SHEET {
            let mesh = built(*size, settings);
            for (view, az) in [("front", 62.0), ("back", 242.0), ("side", 152.0)] {
                let mut out = format!("P6\n{w} {h}\n255\n").into_bytes();
                out.extend(picture(&mesh, az, w, h));
                std::fs::write(format!("{dir}/{name}_{view}.ppm"), out).unwrap();
            }
            println!("{name}: {} triangles", mesh.triangles());
        }
    }
}
