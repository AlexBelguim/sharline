//! The open desert's art round the fill's desert clusters (`gen_fill.py`: outcrops, dune fields, wrecks, scrub,
//! pylon lines): a darker gravel apron and loose stones round every rock, a sand drift trailing west of every dune
//! (the wind comes from the east, MAP.md M7), long pale drifts and gravel pans across the open plateau so the ground
//! is not one flat ochre, two-rut tracks beside the pylon lines and out from the wrecks, and the pylons' wires.
//!
//! Art only. The paint lies flat on the ochre ground (a few millimetres up, each kind at its own height so no two
//! share a plane), the stones are ankle-high, the wires run overhead.

use crate::harbour::Paint;
use crate::harbour::mesh::{ArtMesh, hash01};
use bevy::math::Vec3;
use std::collections::BTreeMap;
use vetf_sim::build_mode::blockout::BlockoutPiece;

/// The open desert (`gen_fill.py` `DESERT`): x0, y0, x1, y1.
const DESERT: [(f32, f32, f32, f32); 6] = [
    (20.0, 420.0, 265.0, 680.0),
    (180.0, 730.0, 720.0, 835.0),
    (860.0, 30.0, 995.0, 230.0),
    (880.0, 230.0, 995.0, 760.0),
    (560.0, 20.0, 860.0, 140.0),
    (640.0, 300.0, 690.0, 440.0),
];

/// The pylon lines (`gen_fill.py` `PYLON_LINES`): their ends; a service track runs beside each.
const PYLON_LINES: [((f32, f32), (f32, f32)); 4] = [
    ((32.0, 452.0), (252.0, 668.0)),
    ((196.0, 812.0), (708.0, 800.0)),
    ((968.0, 246.0), (948.0, 746.0)),
    ((574.0, 118.0), (848.0, 34.0)),
];

/// Each kind of paint on the ground at its own height (m above the ground), so none share a plane.
const DRIFT_Z: f32 = 0.003;
const DUNE_DRIFT_Z: f32 = 0.0045;
const PAN_Z: f32 = 0.006;
const APRON_Z: f32 = 0.0075;
const RUT_Z: f32 = 0.009;

/// A desert piece: its kind (the id's tail), its pylon line if it has one, its number, where it stands.
struct Piece<'a> {
    kind: &'a str,
    line: Option<u32>,
    n: u32,
    at: Vec3,
    size: Vec3,
    yaw: f32,
}

fn parse(p: &BlockoutPiece) -> Option<Piece<'_>> {
    let rest = p.id.strip_prefix("pl_desert_")?;
    let (n, mut kind) = rest.split_once('_')?;
    let mut line = None;
    if let Some(l) = kind.strip_prefix("line") {
        let (k, tail) = l.split_once('_')?;
        line = k.parse().ok();
        kind = tail;
    }
    let [x, y, z] = p.position.map(|v| v as f32);
    let [dx, dy, dz] = p.dimensions_m.map(|v| v as f32);
    Some(Piece {
        kind,
        line,
        n: n.parse().ok()?,
        at: Vec3::new(x, y, z),
        size: Vec3::new(dx, dy, dz),
        yaw: p.yaw_deg as f32,
    })
}

/// A desert rock's (or the wash's) paint for what the catalog rock draws grey: the Rim's strata, by its spot.
pub fn rock_paint(id: &str, x: f32, y: f32) -> Option<Paint> {
    if !id.starts_with("pl_desert_") {
        return None;
    }
    let k = hash01(x, y, 61);
    Some(if k < 0.4 {
        Paint::OchreShade
    } else if k < 0.75 {
        Paint::StrataRed
    } else {
        Paint::StrataSand
    })
}

/// `w`'s parts of `from` repainted `to`.
pub fn repaint(w: &mut ArtMesh, from: Paint, to: Paint) {
    if from == to {
        return;
    }
    if let Some(part) = w.parts.remove(&from) {
        let mut other = ArtMesh::default();
        other.parts.insert(to, part);
        w.append(&other);
    }
}

/// A blob of paint on the ground: a jittered ellipse (`rx` by `ry`, turned `rot` rad) round (x, y), fanned from its
/// middle, `lift` over the ground; only where all of it lies on the ochre earth.
#[allow(clippy::too_many_arguments)]
fn blob(
    m: &mut ArtMesh,
    paint: Paint,
    x: f32,
    y: f32,
    rx: f32,
    ry: f32,
    rot: f32,
    lift: f32,
    earth: &dyn Fn(f32, f32) -> bool,
) {
    let n = 12;
    let (c, s) = (rot.cos(), rot.sin());
    let pts: Vec<Vec3> = (0..n)
        .map(|i| {
            let t = i as f32 / n as f32 * std::f32::consts::TAU;
            let k = 0.78 + 0.34 * hash01(x + i as f32, y, 67);
            let (u, v) = (rx * k * t.cos(), ry * k * t.sin());
            Vec3::new(x + u * c - v * s, y + u * s + v * c, lift)
        })
        .collect();
    if !earth(x, y) || pts.iter().any(|p| !earth(p.x, p.y)) {
        return;
    }
    let mid = Vec3::new(x, y, lift);
    for i in 0..n {
        m.poly(paint, &[mid, pts[i], pts[(i + 1) % n]], Vec3::Z);
    }
}

/// Loose stones round (x, y), `r` out at least: `count` low lumps in the strata's paints.
fn stones(m: &mut ArtMesh, x: f32, y: f32, r: f32, count: usize, earth: &dyn Fn(f32, f32) -> bool) {
    for i in 0..count {
        let a = hash01(x, y + i as f32, 71) * std::f32::consts::TAU;
        let d = r * (1.05 + 0.8 * hash01(x + i as f32, y, 73));
        let (px, py) = (x + d * a.cos(), y + d * a.sin());
        if !earth(px, py) {
            continue;
        }
        let s = 0.12 + 0.3 * hash01(px, py, 79);
        let paint = [Paint::StrataRed, Paint::OchreShade, Paint::StrataSand][i % 3];
        // (each sunk a different depth, so two that touch never share a bottom)
        let sink = 0.04 + 0.013 * i as f32;
        m.frustum(paint, Vec3::new(px, py, -sink), Vec3::new(px, py, s * 0.8), s, s * 0.45, 5);
    }
}

/// Two wheel ruts along `pts` (a track), drawn where the ground is earth.
fn ruts(m: &mut ArtMesh, pts: &[(f32, f32)], earth: &dyn Fn(f32, f32) -> bool) {
    let (gauge, w) = (0.95, 0.32);
    for seg in pts.windows(2) {
        let (a, b) = (Vec3::new(seg[0].0, seg[0].1, RUT_Z), Vec3::new(seg[1].0, seg[1].1, RUT_Z));
        let d = b - a;
        if d.length() < 0.1 {
            continue;
        }
        let side = Vec3::new(-d.y, d.x, 0.0).normalize();
        if !earth(a.x, a.y) || !earth(b.x, b.y) {
            continue;
        }
        for k in [-1.0, 1.0] {
            let (o0, o1) = (side * (k * gauge - w / 2.0), side * (k * gauge + w / 2.0));
            m.poly(Paint::OchreShade, &[a + o0, b + o0, b + o1, a + o1], Vec3::Z);
        }
    }
}

/// A track from `a` to `b` in 2.5 m steps, wandering a little to one side and back.
fn track(a: (f32, f32), b: (f32, f32), wander: f32, seed: f32) -> Vec<(f32, f32)> {
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let len = (dx * dx + dy * dy).sqrt();
    let n = (len / 2.5).ceil().max(1.0) as usize;
    let (nx, ny) = (-dy / len, dx / len);
    (0..=n)
        .map(|i| {
            let t = i as f32 / n as f32;
            let w = wander * ((t * std::f32::consts::PI).sin()) * (t * 2.3 + seed).sin();
            (a.0 + dx * t + nx * w, a.1 + dy * t + ny * w)
        })
        .collect()
}

/// A wire sagging `sag` m between two points, in `n` pieces.
fn wire(m: &mut ArtMesh, a: Vec3, b: Vec3, sag: f32) {
    let n = 8;
    let at = |i: usize| {
        let t = i as f32 / n as f32;
        a + (b - a) * t - Vec3::Z * (sag * 4.0 * t * (1.0 - t))
    };
    for i in 0..n {
        m.bar(Paint::SteelDark, at(i), at(i + 1), 0.05);
    }
}

/// Everything here for the fill's pieces; `earth(x, y)`: whether the ground there is the plateau's bare ochre.
pub fn dress(m: &mut ArtMesh, fill: &[BlockoutPiece], earth: &dyn Fn(f32, f32) -> bool) {
    let pieces: Vec<Piece> = fill.iter().filter_map(parse).collect();
    // the drifts and gravel pans across the open plateau, a few per hectare
    for (i, &(x0, y0, x1, y1)) in DESERT.iter().enumerate() {
        let area = (x1 - x0) * (y1 - y0);
        let n = (area / 2600.0) as usize;
        for k in 0..n {
            let (h1, h2, h3) =
                (hash01(i as f32, k as f32, 81), hash01(k as f32, i as f32, 83), hash01(i as f32 + k as f32, 1.0, 87));
            let (x, y) = (x0 + (x1 - x0) * h1, y0 + (y1 - y0) * h2);
            if k % 3 == 2 {
                blob(m, Paint::OchreShade, x, y, 7.0 + 9.0 * h3, 5.0 + 7.0 * h1, h2 * 3.0, PAN_Z, earth);
            } else {
                // long and thin across the wind (east-west), a little askew
                blob(m, Paint::DuneSand, x, y, 18.0 + 24.0 * h3, 4.0 + 7.0 * h1, (h2 - 0.5) * 0.35, DRIFT_Z, earth);
            }
        }
    }
    let mut lines: BTreeMap<u32, Vec<&Piece>> = BTreeMap::new();
    for p in &pieces {
        let (x, y) = (p.at.x, p.at.y);
        let half = (p.size.x * p.size.x + p.size.y * p.size.y).sqrt() / 2.0;
        match p.kind {
            "outcrop_rock" => {
                blob(m, Paint::OchreShade, x, y, half * 1.7, half * 1.45, p.yaw.to_radians(), APRON_Z, earth);
                stones(m, x, y, half * 1.1, 8, earth);
            }
            "small_rock" | "wash_rock" => {
                blob(m, Paint::OchreShade, x, y, half * 1.5, half * 1.3, p.yaw.to_radians(), APRON_Z, earth);
                stones(m, x, y, half * 1.0, 3, earth);
            }
            // the drift trails west, downwind of the dune
            "dune" => blob(
                m,
                Paint::DuneSand,
                x - p.size.x * 0.7,
                y,
                p.size.x * 1.25,
                p.size.y * 0.75,
                0.0,
                DUNE_DRIFT_Z,
                earth,
            ),
            // the wreck's last track, out from behind it
            "hauler_terminal_tractor" => {
                let a = p.yaw.to_radians();
                let back = (x - a.cos() * 4.0, y - a.sin() * 4.0);
                let far = (x - a.cos() * 34.0 + a.sin() * 8.0, y - a.sin() * 34.0 - a.cos() * 8.0);
                ruts(m, &track(back, far, 5.0, x * 0.1), earth);
            }
            "pylon" => {
                if let Some(l) = p.line {
                    lines.entry(l).or_default().push(p);
                }
            }
            _ => {}
        }
    }
    // the pylons' three wires (from the arm's two tips and the pole's top) and the service track beside each line
    for (l, mut ps) in lines {
        ps.sort_by_key(|p| p.n);
        let tips = |p: &Piece| {
            let a = p.yaw.to_radians();
            let (c, s) = (a.cos(), a.sin());
            [
                Vec3::new(p.at.x + c * 2.3, p.at.y + s * 2.3, 11.15),
                Vec3::new(p.at.x - c * 2.3, p.at.y - s * 2.3, 11.15),
                Vec3::new(p.at.x, p.at.y, p.size.z),
            ]
        };
        for w in ps.windows(2) {
            let (a, b) = (tips(w[0]), tips(w[1]));
            for k in 0..3 {
                let sag = 0.025 * a[k].distance(b[k]);
                wire(m, a[k], b[k], sag);
            }
        }
        // insulators hanging under the arm's tips
        for p in &ps {
            for t in &tips(p)[..2] {
                m.cuboid(Paint::Glass, *t + Vec3::new(-0.08, -0.08, 0.0), *t + Vec3::new(0.08, 0.08, 0.45));
            }
        }
        let ((ax, ay), (bx, by)) = PYLON_LINES[l as usize % PYLON_LINES.len()];
        let len = ((bx - ax).powi(2) + (by - ay).powi(2)).sqrt();
        let (nx, ny) = (-(by - ay) / len * 7.0, (bx - ax) / len * 7.0);
        ruts(m, &track((ax + nx, ay + ny), (bx + nx, by + ny), 3.0, l as f32), earth);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_desert_pieces_parse() {
        let (_, art) = vetf_map_plumb_line::build_art();
        let ps: Vec<Piece> = art.fill.iter().filter_map(parse).collect();
        assert!(ps.iter().filter(|p| p.kind == "outcrop_rock").count() > 10);
        assert!(ps.iter().filter(|p| p.kind == "pylon" && p.line.is_some()).count() > 10);
        let mut m = ArtMesh::default();
        dress(&mut m, &art.fill, &|_, _| true);
        assert!(m.triangles() > 2_000, "{}", m.triangles());
        assert!(m.fighting_faces(20).is_empty(), "{:#?}", m.fighting_faces(20));
    }
}
