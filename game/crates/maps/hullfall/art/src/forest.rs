//! HULLFALL's forest and the small things on the ground (MAP.md 14, STORY_LAYOUT 4): the old stand's trees of three
//! kinds (pines, tall spruces, pale broadleaves), each drawn round its collision trunk so the trunk never shows
//! through its crown; the planted rows' slim pines with their dead lower branches; the Burn's snags; the cut blocks'
//! stumps; ferns, bushes, stumps, fallen logs and mossy stones under the trees;
//! the scar's debris (stones, clods, torn plate) and the Ember Field's fires and smoke; glass shards round the
//! crater's floor. Nothing here has collision: all of it is low (under half a metre where a player walks) or stands
//! round a trunk that does.

use super::ground::{Env, PAINTS, fields, noise};
use crate::harbour::Paint;
use crate::harbour::mesh::{ArtMesh, hash01};
use bevy::math::{Vec2, Vec3};
use vetf_map_hullfall::layout::*;
use vetf_map_hullfall::places::{BURNT_TRUNK, ROW_TRUNK, TRUNK, Tree, TreeKind, in_patch};
use vetf_map_hullfall::story::{self, Story};
use vetf_map_hullfall::terrain::ground;

/// The tree kinds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Pine,
    Spruce,
    Broadleaf,
}

/// A tree's kind: by its stand (a slow noise over the map), a few strays of the others among them.
pub fn kind_of(t: &Tree) -> Kind {
    let n = noise(t.at.truncate(), 70.0, 4.2);
    let stray = hash01(t.at.x, t.at.y, 503);
    let k = if stray < 0.12 { (n + 0.4).fract() } else { n };
    if k < 0.4 {
        Kind::Spruce
    } else if k < 0.68 {
        Kind::Pine
    } else {
        Kind::Broadleaf
    }
}

/// How far the trees by the scar lean, as a slope (run per metre up) at its very edge, and how far out they lean at
/// all (m): the ship's passing shoved them over, away from it and along its way.
pub const LEAN: f32 = 0.2;
pub const LEAN_REACH: f32 = 45.0;

/// The way and the share (0..1) by which the ship's passing shoved what stands at `p`: outward from the scar and
/// along it, nothing past [`LEAN_REACH`] from its edge.
pub fn shove(p: Vec2) -> Vec3 {
    let (s, t) = st(p);
    if !(-30.0..665.0).contains(&s) {
        return Vec3::ZERO;
    }
    let off = (t.abs() - scar_w(s.clamp(0.0, 650.0))).max(0.0);
    if off > LEAN_REACH {
        return Vec3::ZERO;
    }
    let (d, n) = (q(1.0, 0.0) - q(0.0, 0.0), q(0.0, 1.0) - q(0.0, 0.0));
    let way = (n * t.signum() * 0.8 + d * 0.6).normalize_or_zero();
    let k = (1.0 - off / LEAN_REACH).powf(1.5) * (0.35 + 0.65 * hash01(p.x, p.y, 977));
    way.extend(0.0) * k
}

/// A tree the ship's passing snapped: its stump as high as its collision trunk, the break splintered and pale, and
/// its top lying where it fell, away from the scar: a bare stem with a few stubs and a low heap of brush (under half
/// a metre: nothing of it collides).
pub fn snapped(m: &mut ArtMesh, t: &Tree) {
    let (at, s, h) = (t.at, t.seed, t.snap_m);
    let row = t.kind == TreeKind::Row;
    let (r, bark) = if row { (0.26, Paint::Trunk) } else { (0.5, if s > 0.5 { Paint::Trunk } else { Paint::Bark }) };
    m.frustum(bark, at - Vec3::Z * 0.4, at + Vec3::Z * h, r, r * 0.84, 7);
    // the break: pale splinters standing off its rim, the longest on the side it hinged on
    let fall = shove(at.truncate()).normalize_or_zero();
    let fall = if fall == Vec3::ZERO { Vec3::X } else { fall };
    let side = Vec3::new(-fall.y, fall.x, 0.0);
    for k in 0..4 {
        let a = std::f32::consts::TAU * (k as f32 / 4.0 + s);
        let d = (Vec3::new(a.cos(), a.sin(), 0.0) - fall * 0.5) * r * 0.5;
        let base = at + Vec3::Z * (h - 0.05) + d;
        let len = 0.35 + 0.9 * hash01(s, k as f32, 517);
        m.frustum(Paint::Wood, base, base + Vec3::Z * len - fall * 0.1, r * 0.34, 0.0, 4);
    }
    // the top, where it fell
    let len = if row { 5.0 + 2.0 * s } else { 6.5 + 3.5 * s };
    let turn = (hash01(at.x, at.y, 521) - 0.5) * 0.9;
    let along = (fall + side * turn).normalize();
    let a = at.truncate() + along.truncate() * (r + 0.6);
    let b = a + along.truncate() * len;
    let (pa, pb) = (on_ground(a) + Vec3::Z * r * 0.45, on_ground(b) + Vec3::Z * 0.12);
    m.frustum(bark, pa, pb, r * 0.62, 0.07, 6);
    m.frustum(Paint::Wood, pa, pa - along * 0.04, r * 0.5, r * 0.4, 6);
    let across = Vec3::new(-along.y, along.x, 0.0);
    for k in 0..4 {
        let f = 0.35 + 0.17 * k as f32;
        let c = pa.lerp(pb, f);
        let out = across * if k % 2 == 0 { 1.0 } else { -1.0 };
        m.bar(Paint::BurntTrunk, c, c + out * (0.9 - 0.15 * k as f32) + along * 0.3 + Vec3::Z * 0.25, 0.05);
    }
    // the brush of its crown, flat on the ground and browning
    let green = if s > 0.5 { Paint::Pine } else { Paint::MeadowDry };
    let c = on_ground(a + along.truncate() * len * 0.72);
    m.frustum(green, c - Vec3::Z * 0.1, c + Vec3::Z * 0.42, if row { 1.0 } else { 1.7 }, 0.5, 6);
}

/// A live tree: its trunk (round the collision box: wide enough that the box's corners stay inside) and its crown,
/// which covers the trunk's top.
pub fn tree(m: &mut ArtMesh, t: &Tree) {
    if t.snap_m > 0.0 {
        return snapped(m, t);
    }
    if t.kind == TreeKind::Row {
        return row_tree(m, t);
    }
    old_tree(m, t, shove(t.at.truncate()) * LEAN);
}

/// An old stand's tree, leaning by `lean` (run per metre up).
pub fn old_tree(m: &mut ArtMesh, t: &Tree, lean: Vec3) {
    let up = Vec3::Z + lean;
    let at = t.at;
    // a few centimetres up or down by place, so two crowns that overlap never share a plane
    let lift = Vec3::Z * 0.06 * (hash01(at.x, at.y, 993) - 0.5);
    let at = at + lift;
    let s = t.seed;
    let top = TRUNK.1;
    match kind_of(t) {
        Kind::Pine => {
            let k = 1.0 + 0.25 * s;
            let paint = if s > 0.55 { Paint::Pine } else { Paint::PineLight };
            m.frustum(Paint::Trunk, at - up * 0.4, at + up * 3.4 * k, 0.5, 0.42, 7);
            m.frustum(paint, at + up * 3.0 * k, at + up * 8.6 * k, 2.7 * k, 1.1 * k, 7);
            m.frustum(paint, at + up * 7.2 * k, at + up * (top + 2.0) * k, 2.0 * k, 0.05, 7);
        }
        Kind::Spruce => {
            let k = 1.0 + 0.3 * s;
            let paint = if s > 0.5 { Paint::LeafDark } else { Paint::Pine };
            m.frustum(Paint::Trunk, at - up * 0.4, at + up * 2.6 * k, 0.5, 0.44, 7);
            m.frustum(paint, at + up * 2.2 * k, at + up * 6.8 * k, 2.3 * k, 0.8 * k, 8);
            m.frustum(paint, at + up * 5.6 * k, at + up * 10.4 * k, 1.9 * k, 0.6 * k, 8);
            m.frustum(paint, at + up * 9.2 * k, at + up * 15.5 * k, 1.5 * k, 0.03, 8);
        }
        Kind::Broadleaf => {
            let k = 1.0 + 0.2 * s;
            let (main, lump) = if s > 0.5 { (Paint::LeafLight, Paint::Leaf) } else { (Paint::Leaf, Paint::LeafLight) };
            m.frustum(Paint::Bark, at - up * 0.4, at + up * 5.2, 0.5, 0.42, 7);
            // two branches into the crown
            for a in [0.6f32, 3.4] {
                let d = Vec3::new(a.cos(), a.sin(), 0.0);
                m.bar(Paint::Bark, at + up * 4.2, at + up * 6.4 + d * 1.2, 0.2);
            }
            m.frustum(main, at + up * 4.6 * k, at + up * 8.6 * k, 1.8 * k, 3.4 * k, 8);
            m.frustum(main, at + up * 8.6 * k, at + up * (top + 2.6) * k, 3.4 * k, 0.9 * k, 8);
            let a = s * std::f32::consts::TAU;
            let off = Vec3::new(a.cos(), a.sin(), 0.0) * 1.8 * k;
            m.frustum(lump, at + off + up * 6.0 * k, at + off + up * 8.4 * k, 1.2 * k, 2.2 * k, 7);
            m.frustum(lump, at + off + up * 8.4 * k, at + off + up * 10.6 * k, 2.2 * k, 0.6 * k, 7);
        }
    }
}

/// A planted row's pine, about fifteen years older than the thickets: a slim trunk with dead lower branches (stubs
/// along the row and across it), a narrow crown from about head height and a half up.
fn row_tree(m: &mut ArtMesh, t: &Tree) {
    let at = t.at + Vec3::Z * 0.05 * ((t.at.x * 0.37 + t.at.y * 0.71).fract() - 0.5);
    let up = Vec3::Z + shove(t.at.truncate()) * LEAN;
    let s = t.seed;
    let k = 0.9 + 0.2 * s;
    let top = ROW_TRUNK.1;
    // the box is 0.28 wide: an octagon of 0.24 keeps its corners inside
    // (up into the lower crown, its top cap between the crowns' caps whatever the tree's size: no faces fight)
    m.frustum(Paint::Trunk, at - up * 0.4, at + up * 5.5 * k, 0.26, 0.2, 7);
    // the dead lower branches: grey stubs every metre or so, turning round the trunk
    for i in 0..4 {
        let a = t.row_deg.to_radians() + i as f32 * 1.9 + s * 3.0;
        let d = Vec3::new(a.cos(), a.sin(), 0.0);
        let z = 1.4 + 0.75 * i as f32;
        m.bar(Paint::BurntTrunk, at + up * z, at + up * (z - 0.2) + d * (0.7 + 0.2 * s), 0.05);
    }
    let paint = if s > 0.5 { Paint::Pine } else { Paint::LeafDark };
    m.frustum(paint, at + up * 3.9 * k, at + up * 7.4 * k, 1.6 * k, 0.9 * k, 7);
    m.frustum(paint, at + up * 6.6 * k, at + up * (top + 1.6) * k, 1.2 * k, 0.04, 7);
}

/// The cut blocks' stumps (STORY_LAYOUT 9): felled the season of the Hush, half a metre high, on a loose 6 m grid,
/// none on a road. Filed one by one.
pub fn cut_stumps() -> Vec<(Vec3, ArtMesh)> {
    let s = Story::get();
    let roads: Vec<(f32, Vec<Vec2>)> = s.roads.iter().map(|r| (r.width_m * 0.5, story::line(&r.line))).collect();
    let mut out = Vec::new();
    for c in &s.cuts {
        let (lo, hi) = c.outline.iter().fold((Vec2::splat(f32::MAX), Vec2::splat(f32::MIN)), |(lo, hi), &q| {
            (lo.min(story::v(q)), hi.max(story::v(q)))
        });
        let cell = 6.0;
        let (nx, ny) = (((hi.x - lo.x) / cell) as i32, ((hi.y - lo.y) / cell) as i32);
        for j in 0..=ny {
            for i in 0..=nx {
                let h = |salt: u32| hash01(i as f32 + lo.x, j as f32 + lo.y, salt);
                let p = lo + Vec2::new((i as f32 + 0.2 + 0.6 * h(701)) * cell, (j as f32 + 0.2 + 0.6 * h(703)) * cell);
                if h(705) < 0.3 || !in_patch(p, &c.outline) {
                    continue;
                }
                if roads.iter().any(|(hw, pts)| polyline_dist(pts, p) < hw + 1.0) {
                    continue;
                }
                let mut m = ArtMesh::default();
                stump(&mut m, on_ground(p), 0.24 + 0.14 * h(707));
                out.push((p.extend(0.0), m));
            }
        }
    }
    out
}

/// A burnt snag round its collision trunk: charred and tapering, its top broken into spikes, a few branch stubs;
/// some keep a charred stump of crown.
pub fn snag(m: &mut ArtMesh, t: &Tree) {
    let at = t.at;
    let s = t.seed;
    let h = BURNT_TRUNK.1;
    // the box is 0.44 wide: an octagon of 0.36 keeps its corners inside up to the top
    m.frustum(Paint::BurntTrunk, at - Vec3::Z * 0.4, at + Vec3::Z * (h + 0.3), 0.5, 0.36, 8);
    for k in 0..3 {
        let a = std::f32::consts::TAU * (k as f32 / 3.0 + s);
        let d = Vec3::new(a.cos(), a.sin(), 0.0);
        let base = at + Vec3::Z * (h + 0.2) + d * 0.18;
        let up = 0.6 + 1.0 * hash01(s, k as f32, 511);
        m.frustum(Paint::BurntTrunk, base, base + Vec3::Z * up + d * 0.15, 0.16, 0.0, 4);
    }
    for k in 0..3 {
        let a = std::f32::consts::TAU * (k as f32 * 0.37 + s * 2.0);
        let d = Vec3::new(a.cos(), a.sin(), 0.0);
        let z = 3.0 + 1.3 * k as f32;
        m.bar(Paint::BurntTrunk, at + Vec3::Z * z, at + Vec3::Z * (z + 0.5) + d * (0.8 + 0.5 * s), 0.1);
    }
    // the char at its foot
    m.frustum(Paint::Scorch, at - Vec3::Z * 0.3, at + Vec3::Z * 1.1, 0.56, 0.5, 8);
    if s > 0.62 {
        m.frustum(Paint::Scorch, at + Vec3::Z * 4.2, at + Vec3::Z * 6.4, 1.2, 0.3, 6);
    }
}

/// Whether the ground at `p` is woodland a fern or a stone may stand on.
fn woodland(e: &Env, p: Vec2) -> bool {
    let h = ground(p.x, p.y);
    let f = fields(e, p, h, 0.0);
    let class = f.iter().position(|&v| v < 0.0).unwrap_or(PAINTS.len() - 1);
    matches!(PAINTS[class], Paint::Grass | Paint::ForestFloor | Paint::MeadowDry)
}

fn on_ground(p: Vec2) -> Vec3 {
    // a few centimetres up or down by place, so two things on flat ground never share a plane
    p.extend(ground(p.x, p.y) + 0.05 * (hash01(p.x, p.y, 977) - 0.5))
}

/// A fern: five fronds fanned out of the ground.
pub(crate) fn fern(m: &mut ArtMesh, c: Vec3, r: f32, paint: Paint, seed: f32) {
    for k in 0..5 {
        let a = std::f32::consts::TAU * (k as f32 / 5.0 + seed);
        let d = Vec3::new(a.cos(), a.sin(), 0.0);
        let side = Vec3::new(-d.y, d.x, 0.0) * 0.13 * r;
        let base = c + Vec3::Z * 0.05;
        let mid = c + d * 0.55 * r + Vec3::Z * 0.45 * r;
        let tip = c + d * 1.05 * r + Vec3::Z * 0.2 * r;
        for (p0, p1) in [(base, mid), (mid, tip)] {
            let n = (p1 - p0).cross(side).normalize_or_zero();
            let n = if n.z < 0.0 { -n } else { n };
            m.poly(paint, &[p0 - side, p0 + side, p1 + side * 0.6, p1 - side * 0.6], n);
            m.poly(paint, &[p1 - side * 0.6, p1 + side * 0.6, p0 + side, p0 - side], -n);
        }
    }
}

/// A low bush: two stacked frusta.
pub(crate) fn bush(m: &mut ArtMesh, c: Vec3, r: f32, paint: Paint) {
    m.frustum(paint, c - Vec3::Z * 0.1, c + Vec3::Z * 0.45 * r, 0.7 * r, r, 6);
    m.frustum(paint, c + Vec3::Z * 0.45 * r, c + Vec3::Z * 0.95 * r, r, 0.3 * r, 6);
}

/// A mossy stone.
pub(crate) fn stone(m: &mut ArtMesh, c: Vec3, r: f32, moss: bool) {
    m.frustum(Paint::Rock, c - Vec3::Z * 0.15, c + Vec3::Z * 0.35 * r, r, 0.75 * r, 6);
    m.frustum(
        if moss { Paint::OliveDark } else { Paint::Rock },
        c + Vec3::Z * 0.35 * r,
        c + Vec3::Z * 0.6 * r,
        0.75 * r,
        0.3 * r,
        6,
    );
}

/// A stump: cut flat, its rings on top.
pub(crate) fn stump(m: &mut ArtMesh, c: Vec3, r: f32) {
    m.frustum(Paint::Trunk, c - Vec3::Z * 0.2, c + Vec3::Z * 0.45, r * 1.25, r, 7);
    m.frustum(Paint::Wood, c + Vec3::Z * 0.45, c + Vec3::Z * 0.48, r * 0.92, r * 0.85, 7);
}

/// A fallen log from `a` to `b` on the ground, its ends cut.
pub(crate) fn log(m: &mut ArtMesh, a: Vec2, b: Vec2, r: f32, paint: Paint) {
    let (pa, pb) = (on_ground(a) + Vec3::Z * (r * 0.7), on_ground(b) + Vec3::Z * (r * 0.7));
    m.frustum(paint, pa, pb, r, r * 0.8, 7);
    let d = (pb - pa).normalize_or_zero();
    // the cut ends: rings of pale wood just outside the bark's ends
    m.frustum(Paint::Wood, pa, pa - d * 0.04, r * 0.85, r * 0.72, 7);
    m.frustum(Paint::Wood, pb, pb + d * 0.04, r * 0.68, r * 0.56, 7);
}

/// The undergrowth round the trees (each thing filed under the tree it stands by: returns (where, what)).
pub fn undergrowth(trees: &[Tree]) -> Vec<(Vec3, ArtMesh)> {
    let e = Env::new();
    let mut out = Vec::new();
    // (no undergrowth under the Burn's snags, nor in the rows' shade)
    let bare = |t: &Tree| t.burnt || (t.kind == TreeKind::Row && hash01(t.at.x, t.at.y, 599) < 0.7);
    // every bush first (where it stands, its size), on a 4 m grid: a stump by one tree stays out of a bush by the
    // next (their tops at one height would fight)
    let mut bushes: std::collections::HashMap<(i32, i32), Vec<(Vec2, f32)>> = Default::default();
    for t in trees.iter().filter(|t| !bare(t)) {
        let r = |salt: u32| hash01(t.at.x, t.at.y, salt);
        let roll = r(601);
        if roll > 0.35 && roll < 0.62 {
            let a = r(621) * std::f32::consts::TAU;
            let p = t.at.truncate() + Vec2::new(a.cos(), a.sin()) * (2.0 + 1.8 * r(622));
            bushes
                .entry(((p.x / 4.0).floor() as i32, (p.y / 4.0).floor() as i32))
                .or_default()
                .push((p, 0.6 + 0.5 * r(625)));
        }
    }
    let near_bush = |p: Vec2, r: f32| {
        let (ci, cj) = ((p.x / 4.0).floor() as i32, (p.y / 4.0).floor() as i32);
        (ci - 1..=ci + 1).any(|i| {
            (cj - 1..=cj + 1).any(|j| {
                bushes.get(&(i, j)).is_some_and(|v| v.iter().any(|(q, br)| q.distance(p) < br * 1.6 + r * 1.3))
            })
        })
    };
    for t in trees {
        if bare(t) {
            continue;
        }
        let mut m = ArtMesh::default();
        let r = |salt: u32| hash01(t.at.x, t.at.y, salt);
        let place = |salt: u32, d0: f32, d1: f32| {
            let a = r(salt) * std::f32::consts::TAU;
            let d = d0 + (d1 - d0) * r(salt + 1);
            t.at.truncate() + Vec2::new(a.cos(), a.sin()) * d
        };
        let roll = r(601);
        if roll < 0.5 {
            let p = place(611, 1.4, 3.2);
            if woodland(&e, p) {
                let paint = if r(613) < 0.5 { Paint::PineLight } else { Paint::LeafLight };
                fern(&mut m, on_ground(p), 0.7 + 0.5 * r(615), paint, r(617));
            }
        }
        if roll > 0.35 && roll < 0.62 {
            let p = place(621, 2.0, 3.8);
            if woodland(&e, p) {
                let paint = if r(623) < 0.5 { Paint::LeafDark } else { Paint::Leaf };
                bush(&mut m, on_ground(p), 0.6 + 0.5 * r(625), paint);
            }
        }
        if roll > 0.9 {
            let p = place(631, 3.0, 4.2);
            if woodland(&e, p) && !near_bush(p, 0.32 + 0.15 * r(633)) {
                stump(&mut m, on_ground(p), 0.32 + 0.15 * r(633));
            }
        }
        if (0.62..0.7).contains(&roll) {
            let p = place(641, 1.8, 3.6);
            if woodland(&e, p) {
                stone(&mut m, on_ground(p), 0.4 + 0.4 * r(643), r(645) < 0.6);
            }
        }
        if (0.7..0.74).contains(&roll) {
            // a fallen log beside the tree, along a direction away from it
            let a = place(651, 2.0, 2.4);
            let dir = (a - t.at.truncate()).normalize_or_zero().perp();
            let b = a + dir * (3.5 + 2.5 * r(653));
            if woodland(&e, a) && woodland(&e, b) {
                log(&mut m, a, b, 0.28 + 0.1 * r(655), Paint::Trunk);
            }
        }
        if m.triangles() > 0 {
            out.push((t.at, m));
        }
    }
    out
}

/// Whether a scar point is clear of the hull sections and the Bow (their own art and aprons are there).
fn off_hulls(s: f32, t: f32) -> bool {
    [TAIL, AFT, FORE, BOW].iter().all(|&(s0, s1, t0, t1)| s < s0 - 6.0 || s > s1 + 6.0 || t < t0 - 6.0 || t > t1 + 6.0)
}

/// How much the crash strewed at scar point (s, t), 0..1: thick where the hull broke (round each section's two ends,
/// most at its torn ends) and where it first touched, thin between; clods along the walls' feet where earth rolled
/// down. (DIRECTION_LOG 66: the debris tells what happened, it is not spread evenly.)
fn strewn(s: f32, t: f32, hw: f32) -> (f32, f32) {
    let mut breaks = 0.0f32;
    for &(s0, s1, _, _) in &[TAIL, AFT, FORE, BOW] {
        for end in [s0, s1] {
            breaks = breaks.max(1.0 - ((s - end).abs() / 28.0));
        }
    }
    // the first touch: earth and plate thrown wide
    breaks = breaks.max(1.0 - (s - 8.0).abs() / 30.0);
    let walls = (1.0 - (hw - t.abs()) / 4.0).clamp(0.0, 1.0);
    (breaks.clamp(0.0, 1.0), walls)
}

/// The scar's floor debris where the crash left it: shards of hull plate and thrown earth round the breaks, clods
/// rolled to the walls' feet, a few stones in the Furrow's turned earth; the Ember Field's fires with their smoke.
/// (where, what) per piece.
pub fn scar_debris() -> Vec<(Vec3, ArtMesh)> {
    let mut out = Vec::new();
    let step = 4.0;
    let mut s = 5.0_f32;
    while s < 655.0 {
        let hw = scar_floor_hw(s.clamp(0.0, 650.0));
        let mut t = -hw + 1.0;
        while t < hw - 1.0 {
            let (js, jt) = (hash01(s, t, 701), hash01(t, s, 703));
            let (ss, tt) = (s + (js - 0.5) * step, t + (jt - 0.5) * step);
            let (breaks, walls) = strewn(ss, tt, hw);
            let furrow = ss > FURROW.0 && ss < FURROW.1;
            let roll = hash01(ss, tt, 707);
            let keep = hash01(tt, ss, 705);
            let what = if keep < breaks * 0.7 {
                // round a break: mostly plate, some earth
                if roll < 0.6 { 2 } else { 1 }
            } else if keep < walls * 0.35 {
                1
            } else if furrow && keep < 0.06 {
                0
            } else {
                -1
            };
            if what >= 0 && off_hulls(ss, tt) && tt.abs() < hw - 0.8 {
                let at = on_ground(q(ss, tt));
                let mut m = ArtMesh::default();
                match what {
                    0 => stone(&mut m, at, 0.25 + 0.35 * hash01(ss, tt, 709), false),
                    1 => {
                        let paint = if hash01(ss, tt, 711) < 0.5 { Paint::Topsoil } else { Paint::FurrowEarth };
                        let r = 0.3 + 0.3 * hash01(ss, tt, 713);
                        m.frustum(paint, at - Vec3::Z * 0.1, at + Vec3::Z * 0.3 * r, r, 0.4 * r, 5);
                    }
                    _ => shard(&mut m, at, ss, tt),
                }
                if m.triangles() > 0 {
                    out.push((at, m));
                }
            }
            t += step;
        }
        s += step;
    }
    // the Ember Field's fires: smouldering wreckage and flames (their smoke is `smoke.rs`'s, animated)
    for (k, at) in fires().into_iter().enumerate() {
        let mut m = ArtMesh::default();
        fire(&mut m, at, k as u32);
        out.push((at, m));
    }
    out
}

/// The Furrow's ploughed ridges: low banks of turned topsoil along the scar's floor, where the hull dragged its keel
/// plates through the field. (where, what) per run of a ridge.
pub fn furrows() -> Vec<(Vec3, ArtMesh)> {
    let mut out = Vec::new();
    let (s0, s1, step) = (FURROW.0 + 10.0, FURROW.1 + 22.0, 3.0);
    let line = |k: i32, s: f32| 3.4 * k as f32 - 0.6 * (s / 23.0).sin() * 3.4 / std::f32::consts::TAU;
    for k in -12..=12 {
        // the cross-sections along the ridge, broken where it leaves the floor or meets a hull
        let mut runs: Vec<Vec<(Vec3, Vec3, Vec3)>> = vec![Vec::new()];
        let mut s = s0;
        while s <= s1 {
            let t = line(k, s);
            let hw = scar_floor_hw(s.clamp(0.0, 650.0));
            let ok = t.abs() < hw - 1.5 && off_hulls(s, t);
            if ok {
                let c = q(s, t);
                let along = (q(s + 1.0, line(k, s + 1.0)) - c).normalize_or_zero();
                let side = along.perp();
                // wider and higher in the middle of the field, each ridge its own
                let w = 0.45 + 0.12 * hash01(k as f32, s, 761);
                let h = 0.16 + 0.08 * hash01(s, k as f32, 763);
                let at = |p: Vec2, dz: f32| p.extend(ground(p.x, p.y) + dz);
                runs.last_mut().unwrap().push((at(c - side * w, -0.1), at(c, h), at(c + side * w, -0.1)));
            } else if !runs.last().unwrap().is_empty() {
                runs.push(Vec::new());
            }
            s += step;
        }
        for run in runs.iter().filter(|r| r.len() >= 2) {
            let segs = run.len() - 1;
            for c0 in (0..segs).step_by(8) {
                let c1 = (c0 + 8).min(segs);
                let mut m = ArtMesh::default();
                for i in c0..c1 {
                    let ((l0, t0, r0), (l1, t1, r1)) = (run[i], run[i + 1]);
                    for (quad, out_dir) in [([l0, l1, t1, t0], l0 - t0), ([t0, t1, r1, r0], r0 - t0)] {
                        let n = (quad[1] - quad[0]).cross(quad[3] - quad[0]);
                        let n = if n.dot(out_dir + Vec3::Z) < 0.0 { -n } else { n };
                        m.poly(Paint::Topsoil, &quad, n);
                    }
                }
                // the ridge's two ends
                let fwd = (run[segs].1 - run[0].1).normalize_or_zero();
                if c0 == 0 {
                    m.poly(Paint::Topsoil, &[run[0].0, run[0].1, run[0].2], -fwd);
                }
                if c1 == segs {
                    m.poly(Paint::Topsoil, &[run[segs].0, run[segs].1, run[segs].2], fwd);
                }
                out.push((run[(c0 + c1) / 2].1, m));
            }
        }
    }
    out
}

/// A shard of hull plate half buried, tilted.
fn shard(m: &mut ArtMesh, at: Vec3, s: f32, t: f32) {
    let a = hash01(s, t, 721) * std::f32::consts::TAU;
    let d = Vec3::new(a.cos(), a.sin(), 0.0);
    let side = Vec3::new(-d.y, d.x, 0.0);
    let (len, h) = (0.8 + 0.8 * hash01(s, t, 723), 0.25 + 0.2 * hash01(s, t, 725));
    let paint = [Paint::CabWhite, Paint::HullSoot, Paint::HullScorch][(hash01(t, s, 727) * 3.0) as usize % 3];
    let pts = [
        at - d * len * 0.5 - Vec3::Z * 0.15,
        at + d * len * 0.5 - Vec3::Z * 0.15,
        at + d * len * 0.2 + Vec3::Z * h,
        at - d * len * 0.3 + Vec3::Z * h * 0.8,
    ];
    super::dress::plate(m, paint, &pts, side, -0.03, 0.03);
}

/// The Ember Field's fires, (s, t) on the scar.
pub const FIRES: [(f32, f32); 6] =
    [(128.0, -9.0), (152.0, 12.0), (171.0, -4.0), (196.0, 15.0), (214.0, -13.0), (236.0, 6.0)];

/// Where each of the Ember Field's fires burns, on the ground.
pub fn fires() -> Vec<Vec3> {
    FIRES.iter().map(|&(s, t)| on_ground(q(s, t))).collect()
}

/// A fire: charred wreckage and a flame of two cones.
fn fire(m: &mut ArtMesh, at: Vec3, k: u32) {
    let r = |salt: u32| hash01(at.x, at.y, salt + k);
    for i in 0..3 {
        let a = std::f32::consts::TAU * (i as f32 / 3.0 + r(731));
        let d = Vec3::new(a.cos(), a.sin(), 0.0);
        m.bar(Paint::BurntTrunk, at - d * 1.0 + Vec3::Z * 0.1, at + d * 0.9 + Vec3::Z * 0.35, 0.22);
    }
    // (its foot an odd depth down: kit pieces sunk 0.1 m beside a fire keep their own plane)
    m.frustum(Paint::HullScorch, at - Vec3::Z * 0.137, at + Vec3::Z * 0.25, 1.3, 1.0, 8);
    m.frustum(Paint::Flame, at + Vec3::Z * 0.2, at + Vec3::Z * 1.9, 0.75, 0.0, 6);
    m.frustum(Paint::FireCore, at + Vec3::Z * 0.23, at + Vec3::Z * 1.1, 0.45, 0.0, 6);
    for (dx, h) in [(0.5, 1.2), (-0.4, 0.9)] {
        let p = at + Vec3::new(dx, 0.2 * dx, 0.2);
        m.frustum(Paint::Flame, p, p + Vec3::Z * h, 0.3, 0.0, 5);
    }
}

/// Glass shards standing round the crater's floor.
pub fn crater_shards() -> Vec<(Vec3, ArtMesh)> {
    let c = crater();
    let mut m = ArtMesh::default();
    for k in 0..34 {
        let a = std::f32::consts::TAU * (k as f32 / 34.0 + 0.3 * hash01(k as f32, 1.0, 741));
        let rr = CRATER_FLOOR_R - 3.0 + 7.0 * hash01(k as f32, 2.0, 743);
        let p = c + Vec2::new(a.cos(), a.sin()) * rr;
        let at = on_ground(p);
        let lean = Vec3::new(a.cos(), a.sin(), 0.0) * (0.25 + 0.3 * hash01(k as f32, 3.0, 745));
        let h = 0.4 + 0.45 * hash01(k as f32, 4.0, 747);
        let paint = if k % 3 == 0 { Paint::GlassCrack } else { Paint::CraterGlass };
        m.frustum(
            paint,
            at - Vec3::Z * 0.2,
            at + Vec3::Z * h + lean * h,
            0.28 + 0.2 * hash01(k as f32, 5.0, 749),
            0.0,
            4,
        );
    }
    vec![(c.extend(CRATER_FLOOR_Z), m)]
}
