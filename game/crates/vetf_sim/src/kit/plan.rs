//! The plan picture (`kit_check --plan`; MAP_KIT.md 5.3): a map from straight above as pixels, with no renderer.
//! The level's solids are grey (taller is lighter), kit pieces are orange in their real footprint and turn, and a
//! piece the kit does not have yet is magenta. A path piece is its line as wide as it is, an area piece its
//! outline; a placement rule's outline (its area, its path, a cluster's reach) is teal. An agent reads where its
//! dressing landed without a capture.

use super::PlacedPiece;
use super::catalog::Place;
use super::rules::RuleReport;
use crate::level::Level;
use crate::movement::collision::BrushKind;

/// An RGBA picture, rows from the north edge down.
#[derive(Debug, Clone, PartialEq)]
pub struct PlanImage {
    pub width: u32,
    pub height: u32,
    pub rgba: Vec<u8>,
    /// The design-frame point of the picture's top-left corner, and metres per pixel.
    pub west_m: f64,
    pub north_m: f64,
    pub m_per_px: f64,
}

const GROUND: [u8; 4] = [24, 27, 33, 255];
const PIECE: [u8; 4] = [255, 150, 40, 255];
const MISSING: [u8; 4] = [255, 40, 220, 255];
const RULE: [u8; 4] = [60, 220, 200, 255];

impl PlanImage {
    fn px(&self, x: f64, y: f64) -> (f64, f64) {
        ((x - self.west_m) / self.m_per_px, (self.north_m - y) / self.m_per_px)
    }

    fn set(&mut self, i: i64, j: i64, c: [u8; 4]) {
        if i >= 0 && j >= 0 && (i as u32) < self.width && (j as u32) < self.height {
            let at = (j as usize * self.width as usize + i as usize) * 4;
            self.rgba[at..at + 4].copy_from_slice(&c);
        }
    }

    /// Fill a convex quad given in design metres (at least a pixel, so a small piece still shows).
    fn quad(&mut self, corners: [[f64; 2]; 4], c: [u8; 4]) {
        let p: Vec<(f64, f64)> = corners.iter().map(|q| self.px(q[0], q[1])).collect();
        let (mut x0, mut x1, mut y0, mut y1) = (f64::MAX, f64::MIN, f64::MAX, f64::MIN);
        for &(x, y) in &p {
            (x0, x1, y0, y1) = (x0.min(x), x1.max(x), y0.min(y), y1.max(y));
        }
        let turn = |a: (f64, f64), b: (f64, f64), q: (f64, f64)| (b.0 - a.0) * (q.1 - a.1) - (b.1 - a.1) * (q.0 - a.0);
        let mut any = false;
        for j in y0.floor() as i64..=y1.ceil() as i64 {
            for i in x0.floor() as i64..=x1.ceil() as i64 {
                let q = (i as f64 + 0.5, j as f64 + 0.5);
                let s: Vec<f64> = (0..4).map(|k| turn(p[k], p[(k + 1) % 4], q)).collect();
                if s.iter().all(|v| *v >= 0.0) || s.iter().all(|v| *v <= 0.0) {
                    self.set(i, j, c);
                    any = true;
                }
            }
        }
        if !any {
            self.set(((x0 + x1) / 2.0) as i64, ((y0 + y1) / 2.0) as i64, c);
        }
    }
}

impl PlanImage {
    /// A line `width_m` wide (at least a pixel) between two design points.
    fn line(&mut self, a: [f64; 2], b: [f64; 2], width_m: f64, c: [u8; 4]) {
        let d = [b[0] - a[0], b[1] - a[1]];
        let len = (d[0] * d[0] + d[1] * d[1]).sqrt();
        if len < 1e-9 {
            return;
        }
        let half = (width_m / 2.0).max(self.m_per_px * 0.5);
        let n = [-d[1] / len * half, d[0] / len * half];
        self.quad(
            [
                [a[0] - n[0], a[1] - n[1]],
                [b[0] - n[0], b[1] - n[1]],
                [b[0] + n[0], b[1] + n[1]],
                [a[0] + n[0], a[1] + n[1]],
            ],
            c,
        );
    }
}

/// The plan of `level` with `placed` on it, its longer side `max_px` pixels. `origin`: the layer's.
pub fn plan(level: &Level, placed: &[PlacedPiece], origin: [f64; 3], max_px: u32) -> PlanImage {
    plan_with_rules(level, placed, &[], origin, max_px)
}

/// [`plan`], with the placement rules' outlines.
pub fn plan_with_rules(
    level: &Level,
    placed: &[PlacedPiece],
    rules: &[RuleReport],
    origin: [f64; 3],
    max_px: u32,
) -> PlanImage {
    // design x is Bevy x, design y is Bevy -z
    let solids: Vec<_> = level.world.brushes.iter().filter(|b| b.kind != BrushKind::PlayerClip).collect();
    let (mut w, mut e, mut s, mut n) = (f64::MAX, f64::MIN, f64::MAX, f64::MIN);
    let mut grow = |x: f64, y: f64| (w, e, s, n) = (w.min(x), e.max(x), s.min(y), n.max(y));
    for b in &solids {
        grow(b.min.x as f64 + origin[0], -(b.max.z as f64) + origin[1]);
        grow(b.max.x as f64 + origin[0], -(b.min.z as f64) + origin[1]);
    }
    for p in placed {
        let c = p.pivot();
        grow(c[0], c[1]);
    }
    if w > e {
        (w, e, s, n) = (0.0, 1.0, 0.0, 1.0);
    }
    let span = (e - w).max(n - s).max(1.0);
    let m_per_px = span / max_px.max(16) as f64;
    let size = |m: f64| ((m / m_per_px).ceil() as u32).clamp(1, max_px.max(16));
    let (width, height) = (size(e - w), size(n - s));
    let mut img = PlanImage {
        width,
        height,
        rgba: GROUND.repeat(width as usize * height as usize),
        west_m: w,
        north_m: n,
        m_per_px,
    };
    // low solids first, so what is on top shows
    let (lo, hi) = solids.iter().fold((f32::MAX, f32::MIN), |(l, h), b| (l.min(b.max.y), h.max(b.max.y)));
    let mut order: Vec<_> = solids.iter().filter(|b| (b.max.x - b.min.x) as f64 <= span * 0.98).collect();
    order.sort_by(|a, b| a.max.y.total_cmp(&b.max.y));
    for b in order {
        let t = if hi > lo { (b.max.y - lo) / (hi - lo) } else { 0.5 };
        let g = (52.0 + 120.0 * t) as u8;
        let (x0, x1) = (b.min.x as f64 + origin[0], b.max.x as f64 + origin[0]);
        let (y0, y1) = (-(b.max.z as f64) + origin[1], -(b.min.z as f64) + origin[1]);
        img.quad([[x0, y0], [x1, y0], [x1, y1], [x0, y1]], [g, g, (g as f32 * 1.08).min(255.0) as u8, 255]);
    }
    for r in rules {
        let n = r.outline.len();
        for i in 0..if r.closed { n } else { n.saturating_sub(1) } {
            img.line(r.outline[i], r.outline[(i + 1) % n], 0.0, RULE);
        }
    }
    for p in placed {
        let colour = if p.drawn.as_deref() == Some(p.kit.as_str()) { PIECE } else { MISSING };
        if p.place != Place::Box {
            let pivot = p.pivot();
            let pts: Vec<[f64; 2]> = p.path.iter().map(|q| [pivot[0] + q[0] as f64, pivot[1] + q[1] as f64]).collect();
            let (closed, width) = if p.place == Place::Area { (true, 0.0) } else { (false, p.size[1] as f64) };
            for i in 0..if closed { pts.len() } else { pts.len().saturating_sub(1) } {
                img.line(pts[i], pts[(i + 1) % pts.len()], width, colour);
            }
            continue;
        }
        let m = p.design_matrix();
        let (hl, hw) = (p.size[0] as f64 / 2.0, p.size[1] as f64 / 2.0);
        let corner = |s: f64, t: f64| {
            let q = m.transform_point3(glam::DVec3::new(s, t, 0.0));
            [q.x, q.y]
        };
        img.quad([corner(-hl, -hw), corner(hl, -hw), corner(hl, hw), corner(-hl, hw)], colour);
    }
    img
}
