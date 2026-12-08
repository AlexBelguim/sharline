//! The big halls' walls and floors at Harbour Yard's warehouse depth: a dado band and a bump rail round the walls, a
//! cable tray at door-head height, fittings between the doors (fire points, tool boards, switch panels, hose reels),
//! chain hoists from the trusses over the bays, oil stains and drain channels on the floor.
//!
//! Everything on a wall stands at most a quarter of a metre proud of it and is skipped where a brush stands against the
//! wall (a rack, a stair, a bench) or an opening is; nothing here is cover.

use crate::harbour::Paint;
use crate::harbour::mesh::{ArtMesh, hash01};
use bevy::math::{Vec2, Vec3};
use vetf_map_rimewell::layout::{self, ArtOpening, Bldg};
use vetf_sim::level::Level;

/// One hall: its building, its inside (x0, y0, x1, y1), its floor and the trusses' underside, its dado's paint.
struct Hall {
    bldg: Bldg,
    inside: (f32, f32, f32, f32),
    floor: f32,
    top: f32,
    dado: Paint,
    /// Where chain hoists hang (x, y).
    hoists: &'static [(f32, f32)],
}

/// The halls' dressing.
pub fn build(m: &mut ArtMesh, level: &Level, openings: &[ArtOpening]) {
    let halls = [
        Hall {
            bldg: Bldg::CatBarn,
            inside: (575.2, 300.2, 644.8, 349.8),
            floor: layout::BARN_FLOOR,
            top: layout::BARN_TOP,
            dado: Paint::BarnRib,
            hoists: &[(586.0, 318.0), (634.0, 318.0), (610.0, 326.0)],
        },
        Hall {
            bldg: Bldg::DrillHouse,
            inside: (450.2, 395.2, 519.8, 451.8),
            floor: layout::DRILL_FLOOR,
            top: layout::DRILL_ROOF.0,
            dado: Paint::DerrickRib,
            hoists: &[(506.0, 412.0), (470.0, 432.0)],
        },
        Hall {
            bldg: Bldg::Hangar,
            inside: (830.2, 262.2, 884.8, 303.8),
            floor: layout::BARN_FLOOR,
            top: layout::HANGAR_EAVES,
            dado: Paint::PowerRib,
            hoists: &[(865.0, 270.0)],
        },
    ];
    for h in &halls {
        let mine: Vec<&ArtOpening> = openings.iter().filter(|o| o.bldg == h.bldg).collect();
        walls(m, level, h, &mine);
        floor(m, level, h);
        hoists(m, h);
    }
}

/// Whether the box `lo..hi` (design frame) is clear of every brush.
fn free(level: &Level, lo: Vec3, hi: Vec3) -> bool {
    let c = (lo + hi) / 2.0;
    let half = (hi - lo) / 2.0;
    level.world.box_free(Vec3::new(c.x, c.z, -c.y), Vec3::new(half.x, half.z, half.y))
}

/// The four walls: (along x?, the wall's inner face, the way into the hall, from, to).
fn sides(h: &Hall) -> [(bool, f32, f32, f32, f32); 4] {
    let (x0, y0, x1, y1) = h.inside;
    [(true, y0, 1.0, x0, x1), (true, y1, -1.0, x0, x1), (false, x0, 1.0, y0, y1), (false, x1, -1.0, y0, y1)]
}

fn walls(m: &mut ArtMesh, level: &Level, h: &Hall, openings: &[&ArtOpening]) {
    for (along_x, face, into, from, to) in sides(h) {
        // the openings in this wall: their span along it and their sill and head
        let holes: Vec<(f32, f32, f32, f32)> = openings
            .iter()
            .filter(|o| {
                let mid = if along_x { (o.min.y + o.max.y) / 2.0 } else { (o.min.x + o.max.x) / 2.0 };
                (mid - face).abs() < 0.6
            })
            .map(|o| if along_x { (o.min.x, o.max.x, o.min.z, o.max.z) } else { (o.min.y, o.max.y, o.min.z, o.max.z) })
            .collect();
        // a box against the wall: `s0..s1` along it, `d0..d1` out from its face, `z0..z1`
        let place = |s0: f32, s1: f32, d0: f32, d1: f32, z0: f32, z1: f32| -> (Vec3, Vec3) {
            let (c0, c1) = (face + into * d0, face + into * d1);
            let (c0, c1) = (c0.min(c1), c0.max(c1));
            if along_x {
                (Vec3::new(s0, c0, z0), Vec3::new(s1, c1, z1))
            } else {
                (Vec3::new(c0, s0, z0), Vec3::new(c1, s1, z1))
            }
        };
        // the runs of the wall clear of openings between `z0` and `z1`
        let runs = |z0: f32, z1: f32| -> Vec<(f32, f32)> {
            let mut cuts: Vec<(f32, f32)> = holes
                .iter()
                .filter(|&&(_, _, hz0, hz1)| hz0 < z1 && hz1 > z0)
                .map(|&(a, b, _, _)| (a - 0.15, b + 0.15))
                .collect();
            cuts.sort_by(|a, b| a.0.total_cmp(&b.0));
            let mut out = Vec::new();
            let mut s = from + 0.3;
            for (a, b) in cuts {
                if a > s + 0.3 {
                    out.push((s, a));
                }
                s = s.max(b);
            }
            if to - 0.3 > s + 0.3 {
                out.push((s, to - 0.3));
            }
            out
        };
        // pieces of a run where nothing stands against the wall (split every 2 m and tested)
        let clear_runs = |s0: f32, s1: f32, d1: f32, z0: f32, z1: f32| -> Vec<(f32, f32)> {
            let mut out: Vec<(f32, f32)> = Vec::new();
            let n = ((s1 - s0) / 2.0).ceil().max(1.0) as usize;
            for k in 0..n {
                let (a, b) = (s0 + (s1 - s0) * k as f32 / n as f32, s0 + (s1 - s0) * (k + 1) as f32 / n as f32);
                let (lo, hi) = place(a, b, 0.06, d1 + 0.05, z0 + 0.02, z1);
                if free(level, lo, hi) {
                    match out.last_mut() {
                        Some(last) if (last.1 - a).abs() < 1e-3 => last.1 = b,
                        _ => out.push((a, b)),
                    }
                }
            }
            out
        };
        let f = h.floor;
        // the dado band and the bump rail on it
        for (s0, s1) in runs(f, f + 1.1) {
            for (a, b) in clear_runs(s0, s1, 0.12, f, f + 1.1) {
                let (lo, hi) = place(a, b, 0.03, 0.05, f, f + 1.1);
                m.cuboid(h.dado, lo, hi);
                let (lo, hi) = place(a, b, 0.05, 0.12, f + 0.85, f + 0.97);
                m.cuboid(Paint::CraneYellow, lo, hi);
            }
        }
        // the cable tray at door-head height, a conduit under it
        let zt = f + 5.2;
        for (s0, s1) in runs(zt - 0.4, zt + 0.15) {
            for (a, b) in clear_runs(s0, s1, 0.35, zt - 0.4, zt + 0.15) {
                let (lo, hi) = place(a, b, 0.03, 0.35, zt, zt + 0.12);
                m.cuboid(Paint::SteelDark, lo, hi);
                let (lo, hi) = place(a, b, 0.03, 0.09, zt - 0.32, zt - 0.26);
                m.cuboid(Paint::Steel, lo, hi);
            }
        }
        // fittings every 7 m or so where the wall is clear
        for (s0, s1) in runs(f + 1.0, f + 2.7) {
            let mut s = s0 + 1.5;
            while s < s1 - 1.5 {
                let pick = hash01(s, face, 91);
                let kind = (pick * 4.0) as usize;
                let (w, d, z0, z1) = match kind {
                    0 => (0.6, 0.2, f + 1.1, f + 2.0),
                    1 => (2.4, 0.06, f + 1.25, f + 2.45),
                    2 => (0.9, 0.25, f + 1.2, f + 2.5),
                    _ => (0.8, 0.3, f + 1.2, f + 2.0),
                };
                let (lo, hi) = place(s - w / 2.0, s + w / 2.0, 0.05, d + 0.05, z0, z1);
                if free(level, lo - Vec3::splat(0.02), hi + Vec3::splat(0.02)) {
                    fitting(m, kind, &place, s, w, d, z0, z1);
                }
                s += 6.0 + 2.0 * hash01(s, face, 92);
            }
        }
    }
}

/// One wall fitting: 0 a fire point, 1 a tool board, 2 a switch panel, 3 a hose reel.
#[allow(clippy::too_many_arguments)]
fn fitting(
    m: &mut ArtMesh,
    kind: usize,
    place: &dyn Fn(f32, f32, f32, f32, f32, f32) -> (Vec3, Vec3),
    s: f32,
    w: f32,
    d: f32,
    z0: f32,
    z1: f32,
) {
    let (a, b) = (s - w / 2.0, s + w / 2.0);
    let mut put = |paint: Paint, s0: f32, s1: f32, d0: f32, d1: f32, za: f32, zb: f32| {
        let (lo, hi) = place(s0, s1, d0, d1, za, zb);
        m.cuboid(paint, lo, hi);
    };
    match kind {
        0 => {
            // a red board, the extinguisher on it, a sign over it
            put(Paint::Box(0), a, b, 0.05, 0.08, z0, z1);
            put(Paint::Box(0), s - 0.12, s + 0.12, 0.08, d + 0.05, z0 + 0.1, z1 - 0.25);
            put(Paint::SteelDark, s - 0.06, s + 0.06, 0.08, 0.2, z1 - 0.25, z1 - 0.15);
            put(Paint::CabWhite, a + 0.05, b - 0.05, 0.08, 0.09, z1 + 0.05, z1 + 0.3);
        }
        1 => {
            // a pegboard with tools hung on it
            put(Paint::SteelDark, a, b, 0.05, 0.08, z0, z1);
            let mut t = a + 0.2;
            let mut k = 0;
            while t < b - 0.2 {
                let len = 0.25 + 0.3 * hash01(t, s, 93);
                let paint = [Paint::Steel, Paint::Box(0), Paint::CraneYellow, Paint::Steel][k % 4];
                put(paint, t - 0.03, t + 0.03, 0.08, 0.11, z1 - 0.2 - len, z1 - 0.15);
                t += 0.22;
                k += 1;
            }
        }
        2 => {
            // a grey switch panel, its door seam and a warning plate
            put(Paint::Steel, a, b, 0.05, d + 0.05, z0, z1);
            put(Paint::SteelDark, s - 0.01, s + 0.01, d + 0.05, d + 0.06, z0 + 0.05, z1 - 0.05);
            put(Paint::CraneYellow, s + 0.1, s + 0.3, d + 0.05, d + 0.06, z1 - 0.35, z1 - 0.15);
        }
        _ => {
            // a hose reel: its bracket and the red drum
            put(Paint::SteelDark, a + 0.1, b - 0.1, 0.05, 0.08, z0, z1);
            let (lo, hi) = place(s, s, 0.08, d + 0.05, (z0 + z1) / 2.0, (z0 + z1) / 2.0);
            let (c0, c1) = (lo, hi);
            m.prism(Paint::Box(0), c0, c1, 0.33, 12);
            m.prism(Paint::SteelDark, (c0 + c1) / 2.0, c1 + (c1 - c0) * 0.05, 0.08, 8);
        }
    }
}

/// Oil stains and a drain channel on the floor, clear of the brushes on it.
fn floor(m: &mut ArtMesh, level: &Level, h: &Hall) {
    let (x0, y0, x1, y1) = h.inside;
    let z = h.floor + 0.0015;
    let mut placed = 0;
    for k in 0..40 {
        if placed >= 9 {
            break;
        }
        let c = Vec2::new(
            x0 + 3.0 + (x1 - x0 - 6.0) * hash01(x0, k as f32, 95),
            y0 + 3.0 + (y1 - y0 - 6.0) * hash01(y0, k as f32, 96),
        );
        let r = Vec2::new(0.6 + 1.2 * hash01(c.x, c.y, 97), 0.4 + 0.8 * hash01(c.y, c.x, 98));
        let lo = (c - r).extend(h.floor + 0.02);
        let hi = (c + r).extend(h.floor + 0.5);
        if !free(level, lo, hi) {
            continue;
        }
        let pts: Vec<Vec3> = (0..12)
            .map(|i| {
                let a = i as f32 / 12.0 * std::f32::consts::TAU;
                let wob = 0.8 + 0.2 * hash01(c.x + i as f32, c.y, 99);
                (c + Vec2::new(a.cos() * r.x, a.sin() * r.y) * wob).extend(z)
            })
            .collect();
        m.poly(Paint::Soot, &pts, Vec3::Z);
        placed += 1;
    }
    // a drain channel down the hall's middle: a dark slot with a grating's bars
    let along_x = x1 - x0 >= y1 - y0;
    let (cx, cy) = ((x0 + x1) / 2.0, (y0 + y1) / 2.0);
    let (s0, s1) = if along_x { (x0 + 4.0, x1 - 4.0) } else { (y0 + 4.0, y1 - 4.0) };
    let mut s = s0;
    while s < s1 {
        let e = (s + 2.0).min(s1);
        let (lo, hi) = if along_x {
            (Vec3::new(s, cy + 3.0, h.floor + 0.02), Vec3::new(e, cy + 3.3, h.floor + 0.3))
        } else {
            (Vec3::new(cx + 3.0, s, h.floor + 0.02), Vec3::new(cx + 3.3, e, h.floor + 0.3))
        };
        if free(level, lo, hi) {
            let (a, b) = (lo.truncate(), hi.truncate());
            m.mark(Paint::SteelDark, a.x, a.y, b.x, b.y, h.floor);
            let mut k = if along_x { a.x } else { a.y } + 0.1;
            let end = if along_x { b.x } else { b.y };
            while k < end - 0.05 {
                if along_x {
                    m.mark(Paint::Rail, k, a.y, k + 0.04, b.y, h.floor);
                } else {
                    m.mark(Paint::Rail, a.x, k, b.x, k + 0.04, h.floor);
                }
                k += 0.15;
            }
        }
        s = e;
    }
}

/// Chain hoists hanging from the trusses: a trolley, the chain, the yellow block and hook, well over head height.
fn hoists(m: &mut ArtMesh, h: &Hall) {
    for &(x, y) in h.hoists {
        let top = h.top - 0.9;
        let low = h.floor + 3.4;
        m.cuboid(Paint::SteelDark, Vec3::new(x - 0.3, y - 0.2, top - 0.25), Vec3::new(x + 0.3, y + 0.2, top));
        m.bar(Paint::Steel, Vec3::new(x - 0.08, y, top - 0.25), Vec3::new(x - 0.08, y, low + 0.5), 0.03);
        m.bar(Paint::Steel, Vec3::new(x + 0.08, y, top - 0.25), Vec3::new(x + 0.08, y, low + 0.9), 0.03);
        m.cuboid(
            Paint::CraneYellow,
            Vec3::new(x - 0.18, y - 0.12, low + 0.5),
            Vec3::new(x + 0.18, y + 0.12, low + 0.9),
        );
        m.bar(Paint::SteelDark, Vec3::new(x, y, low + 0.5), Vec3::new(x, y, low + 0.15), 0.05);
        m.bar(Paint::SteelDark, Vec3::new(x, y, low + 0.15), Vec3::new(x + 0.12, y, low + 0.05), 0.04);
    }
}
