//! A cliff along a line: its broken lip and its exact collision, for any map (the art's half is `vetf_art`'s
//! `terrain`: the ground mesher and the cliff's face). First built for SKYFOOT's Rim (DIRECTION_LOG 74).
//!
//! Give the cliff's top edge as a control line with the rock on its LEFT (design metres, x east, y north), and a
//! displacement along it. [`Lip::new`] walks each run of the control line every `step_m`, moves the edge out (toward
//! the low ground) or in by the displacement, and rounds every corner of the control line: a corner where the rock
//! is convex (a spur) loses its tip, a corner where it is concave (a bay) is filled by a buttress, and the two runs
//! meet on the corner's bisector. Behind the lip the rock is a strip `depth_m` deep (measured from the control line):
//! [`Lip::brushes`] gives it as upright convex prisms whose faces are exactly the lip's segments, so the wall that is
//! drawn (the lip's line, extruded down) is the wall that is hit.
//!
//! A height field under such a cliff cannot hold the wall itself (a 2 m cell would be a sawtooth ramp). Let the low
//! ground run on under the rock to [`Lip::signed`] = `jump`, make the samples in the next `hole_band(cell)` metres
//! holes, and start the high ground behind them: the strip's prisms stand over the holes, their tops level with the
//! high ground, so nothing of the field's step is ever seen or touched (`depth_m` must be at least
//! `jump + 2 * hole_band + the deepest inward displacement`).

use crate::movement::collision::{Brush, BrushKind, Look, Plane};
use glam::{Vec2, Vec3};

/// How a lip is cut from its control line.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Spec {
    /// The lip's vertex spacing along a run (m).
    pub step_m: f32,
    /// How far from a corner of the control line its rounding starts (m).
    pub corner_m: f32,
    /// How deep the rock strip behind the control line is (m).
    pub depth_m: f32,
}

/// A cliff's top edge and the rock strip behind it.
#[derive(Debug, Clone, Default)]
pub struct Lip {
    /// The edge, rock on the left.
    pub line: Vec<Vec2>,
    /// How far along the control line each vertex of `line` lies (m).
    pub s: Vec<f32>,
    /// The rock strip's convex pieces (each wound counter-clockwise seen from above).
    pub pieces: Vec<Vec<Vec2>>,
    /// `line` closed round the rock (for the side test).
    closed: Vec<Vec2>,
    lo: Vec2,
    hi: Vec2,
    /// The bounds of each run of [`CHUNK`] segments of `line`.
    chunks: Vec<(Vec2, Vec2)>,
}

const CHUNK: usize = 8;

/// Where a corner's two runs meet, as a share of `corner_m` from the corner: the root of (1 - v)^2 = v.
const MEET: f32 = 0.381_966;

fn left(d: Vec2) -> Vec2 {
    Vec2::new(-d.y, d.x)
}

fn ccw(mut p: Vec<Vec2>) -> Vec<Vec2> {
    let area: f32 = (0..p.len()).map(|i| p[i].perp_dot(p[(i + 1) % p.len()])).sum();
    if area < 0.0 {
        p.reverse();
    }
    p
}

fn convex(p: &[Vec2]) -> bool {
    let n = p.len();
    (0..n).all(|i| (p[(i + 1) % n] - p[i]).perp_dot(p[(i + 2) % n] - p[(i + 1) % n]) > 1e-5)
}

impl Lip {
    /// The lip of `control` (rock on its left). `disp(point, s)` is how far the edge moves OUT at the control
    /// line's point `s` metres along it (negative: in, toward the rock); it is faded to nothing toward each corner,
    /// where the rounding takes over. `behind` closes the control line round the rock (any points far behind it, in
    /// order from the line's end back to its start).
    pub fn new(control: &[Vec2], behind: &[Vec2], spec: &Spec, disp: impl Fn(Vec2, f32) -> f32) -> Lip {
        let runs = control.len().saturating_sub(1);
        let mut lip = Lip::default();
        // each corner's turn (positive: a left turn, the rock is convex there, a spur) and its bisector slope
        let turn = |k: usize| -> Option<(f32, f32)> {
            if k == 0 || k >= runs {
                return None;
            }
            let (a, b) = ((control[k] - control[k - 1]).normalize(), (control[k + 1] - control[k]).normalize());
            let angle = a.perp_dot(b).atan2(a.dot(b));
            Some((angle.signum(), ((std::f32::consts::PI - angle.abs()) / 2.0).tan()))
        };
        let mut s0 = 0.0;
        // the last run's end: its lip point and its back point
        let mut joint: Option<(Vec2, Vec2)> = None;
        for k in 0..runs {
            let (a, b) = (control[k], control[k + 1]);
            let len = (b - a).length();
            let d = (b - a) / len;
            let n = left(d);
            let r = spec.corner_m.min(len / 2.0);
            let (c0, c1) = (turn(k), turn(k + 1));
            // how far out the edge lies `t` metres along this run
            let out = |t: f32| -> f32 {
                let mut fade = 1.0;
                let mut o = 0.0;
                for (c, u) in [(c0, t), (c1, len - t)] {
                    if let Some((sign, slope)) = c {
                        let q = (1.0 - u / r).max(0.0);
                        // a spur's tip is cut back, a bay is filled
                        o -= sign * slope * r * q * q;
                        fade *= ((u - r) / r).clamp(0.0, 1.0);
                    }
                }
                o + fade * fade * (3.0 - 2.0 * fade) * disp(a + d * t, s0 + t)
            };
            let (t0, t1) = (if c0.is_some() { MEET * r } else { 0.0 }, len - if c1.is_some() { MEET * r } else { 0.0 });
            let count = ((t1 - t0) / spec.step_m).ceil().max(1.0) as usize;
            let mut last: Option<(Vec2, Vec2)> = None;
            for i in 0..=count {
                let t = t0 + (t1 - t0) * i as f32 / count as f32;
                let p = a + d * t - n * out(t);
                let back = a + d * t + n * spec.depth_m;
                if i == 0 {
                    if let Some((jp, jb)) = joint.take() {
                        // the corner's piece: the meeting point, the two runs' back points, the back lines' corner
                        let prev = left((a - control[k - 1]).normalize());
                        let inner = a + (prev + n) * spec.depth_m / (1.0 + prev.dot(n)).max(0.2);
                        lip.pieces.push(ccw(vec![jp, jb, inner, back]));
                    }
                }
                // (the first vertex of a later run is the last one of the run before it)
                if i > 0 || k == 0 {
                    lip.line.push(p);
                    lip.s.push(s0 + t);
                }
                if let Some((lp, lb)) = last {
                    let quad = ccw(vec![lp, p, back, lb]);
                    if convex(&quad) {
                        lip.pieces.push(quad);
                    } else {
                        lip.pieces.push(ccw(vec![lp, p, back]));
                        lip.pieces.push(ccw(vec![lp, back, lb]));
                    }
                }
                last = Some((p, back));
            }
            joint = last;
            s0 += len;
        }
        lip.closed = lip.line.iter().chain(behind).copied().collect();
        lip.lo = lip.line.iter().fold(Vec2::splat(f32::INFINITY), |m, p| m.min(*p));
        lip.hi = lip.line.iter().fold(Vec2::splat(f32::NEG_INFINITY), |m, p| m.max(*p));
        let segments = lip.line.len().saturating_sub(1);
        lip.chunks = (0..segments.div_ceil(CHUNK))
            .map(|c| {
                let pts = &lip.line[c * CHUNK..=((c + 1) * CHUNK).min(segments)];
                (
                    pts.iter().fold(Vec2::splat(f32::INFINITY), |m, p| m.min(*p)),
                    pts.iter().fold(Vec2::splat(f32::NEG_INFINITY), |m, p| m.max(*p)),
                )
            })
            .collect();
        lip
    }

    /// Whether `p` lies on the rock's side of the lip.
    pub fn in_rock(&self, p: Vec2) -> bool {
        let q = &self.closed;
        let mut inside = false;
        for i in 0..q.len() {
            let (a, b) = (q[i], q[(i + q.len() - 1) % q.len()]);
            if (a.y > p.y) != (b.y > p.y) && p.x < (b.x - a.x) * (p.y - a.y) / (b.y - a.y) + a.x {
                inside = !inside;
            }
        }
        inside
    }

    /// How far `p` lies behind the lip (positive in the rock, negative in front of the face), and how far along the
    /// control line the nearest point of the lip is. `None` farther than `reach` from the lip.
    pub fn signed(&self, p: Vec2, reach: f32) -> Option<(f32, f32)> {
        if p.cmplt(self.lo - reach).any() || p.cmpgt(self.hi + reach).any() {
            return None;
        }
        let (mut best, mut at) = (reach * reach, 0.0);
        for (c, (lo, hi)) in self.chunks.iter().enumerate() {
            // (a chunk of the line whose box is farther than the best so far holds nothing nearer)
            if (*lo - p).max(p - *hi).max(Vec2::ZERO).length_squared() >= best {
                continue;
            }
            let from = c * CHUNK;
            for i in from..(from + CHUNK).min(self.line.len() - 1) {
                let (a, e) = (self.line[i], self.line[i + 1] - self.line[i]);
                let k = ((p - a).dot(e) / e.length_squared().max(1e-9)).clamp(0.0, 1.0);
                let d = (p - a - e * k).length_squared();
                if d < best {
                    best = d;
                    at = self.s[i] + (self.s[i + 1] - self.s[i]) * k;
                }
            }
        }
        if best >= reach * reach {
            return None;
        }
        let d = best.sqrt();
        Some((if self.in_rock(p) { d } else { -d }, at))
    }

    /// The rock strip as collision: an upright prism per piece, from `z0` up to `z1` (design heights).
    pub fn brushes(&self, z0: f32, z1: f32, look: Look) -> Vec<Brush> {
        self.pieces.iter().map(|p| prism(p, z0, z1, look)).collect()
    }
}

/// How wide a band of hole samples a field on a `cell` grid needs behind a cliff's `jump` line, so that no quad
/// joins the low ground to the high: a little over a cell's diagonal.
pub fn hole_band(cell: f32) -> f32 {
    cell * std::f32::consts::SQRT_2 + 0.07
}

/// An upright prism on a convex polygon (counter-clockwise seen from above, design x east / y north), from `z0` to
/// `z1`: its sides, its top and bottom, and its bounding box's planes as bevels (they cut nothing off it, and keep a
/// box swept past one of its sharp corners from catching on the corner's planes where they run on past it).
pub fn prism(poly: &[Vec2], z0: f32, z1: f32, look: Look) -> Brush {
    let mut planes = Vec::with_capacity(poly.len() + 6);
    let (mut min, mut max) = (Vec3::splat(f32::INFINITY), Vec3::splat(f32::NEG_INFINITY));
    for (i, a) in poly.iter().enumerate() {
        let b = poly[(i + 1) % poly.len()];
        let e = (b - *a).normalize_or_zero();
        // (design (x, y) is Bevy (x, -z))
        let normal = Vec3::new(e.y, 0.0, e.x);
        for z in [z0, z1] {
            let c = Vec3::new(a.x, z, -a.y);
            min = min.min(c);
            max = max.max(c);
        }
        if e != Vec2::ZERO {
            planes.push(Plane { normal, dist: normal.dot(Vec3::new(a.x, z0, -a.y)) });
        }
    }
    for (n, d) in [(Vec3::X, max.x), (Vec3::Y, max.y), (Vec3::Z, max.z)] {
        planes.push(Plane { normal: n, dist: d });
    }
    for (n, d) in [(Vec3::X, min.x), (Vec3::Y, min.y), (Vec3::Z, min.z)] {
        planes.push(Plane { normal: -n, dist: -d });
    }
    Brush { planes, min, max, kind: BrushKind::Solid, look, ramp: None, phys: None }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn square_bay() -> Lip {
        // rock north of y = 0 for x < 0 and east of x = 0... : a run east, a corner north (a bay), a run north
        let control = [Vec2::new(-60.0, 0.0), Vec2::new(0.0, 0.0), Vec2::new(0.0, -60.0), Vec2::new(60.0, -60.0)];
        let behind = [Vec2::new(60.0, 200.0), Vec2::new(-60.0, 200.0)];
        Lip::new(&control, &behind, &Spec { step_m: 4.0, corner_m: 8.0, depth_m: 11.0 }, |p, _| {
            1.5 * (p.x * 0.3).sin() + 1.0 * (p.y * 0.2).cos()
        })
    }

    fn solid(b: &Brush, p: Vec3) -> bool {
        b.planes.iter().all(|pl| pl.normal.dot(p) <= pl.dist + 1e-4)
    }

    /// The strip's prisms are exactly the rock behind the lip: a point just behind the face is in one, a point just
    /// in front of it is in none, everywhere along the lip (corners included), and so is every point down to the
    /// strip's depth.
    #[test]
    fn the_prisms_are_the_rock_behind_the_lip() {
        let lip = square_bay();
        let brushes = lip.brushes(-14.0, 0.0, Look::Rock);
        let inside = |p: Vec2| brushes.iter().any(|b| solid(b, Vec3::new(p.x, -5.0, -p.y)));
        let mut checked = 0;
        // (a point behind the line's very ends is past the strip's end)
        for w in lip.line.windows(2).filter(|w| w[0].x > -52.0 && w[1].x < 52.0) {
            let n = left((w[1] - w[0]).normalize());
            for k in [0.1, 0.5, 0.9] {
                let p = w[0] + (w[1] - w[0]) * k;
                assert!(inside(p + n * 0.05), "just behind the face at {p}");
                assert!(!inside(p - n * 0.05), "just in front of the face at {p}");
                assert!(lip.in_rock(p + n * 0.05) && !lip.in_rock(p - n * 0.05), "the side test at {p}");
                for back in [1.0, 3.0, 6.0, 7.5] {
                    assert!(inside(p + n * back), "{back} m behind the face at {p}");
                }
                checked += 1;
            }
        }
        assert!(checked > 80);
    }

    /// No right angles: the lip turns by less than 50 degrees at any vertex, and it never crosses itself.
    #[test]
    fn the_lip_has_no_sharp_corner() {
        let lip = square_bay();
        for w in lip.line.windows(3) {
            let (a, b) = ((w[1] - w[0]).normalize(), (w[2] - w[1]).normalize());
            assert!(a.dot(b) > 50f32.to_radians().cos(), "a turn of {} deg at {}", a.dot(b).acos().to_degrees(), w[1]);
        }
        for i in 0..lip.line.len() - 1 {
            for j in i + 2..lip.line.len() - 1 {
                let (p, r) = (lip.line[i], lip.line[i + 1] - lip.line[i]);
                let (q, s) = (lip.line[j], lip.line[j + 1] - lip.line[j]);
                let den = r.perp_dot(s);
                if den.abs() < 1e-6 {
                    continue;
                }
                let (t, u) = ((q - p).perp_dot(s) / den, (q - p).perp_dot(r) / den);
                assert!(!(t > 0.0 && t < 1.0 && u > 0.0 && u < 1.0), "segments {i} and {j} cross");
            }
        }
    }

    #[test]
    fn the_signed_distance_is_positive_in_the_rock() {
        let lip = square_bay();
        let (d, _) = lip.signed(Vec2::new(-30.0, 6.0), 40.0).unwrap();
        assert!(d > 3.0 && d < 9.0, "{d}");
        let (d, _) = lip.signed(Vec2::new(-30.0, -6.0), 40.0).unwrap();
        assert!(d < -3.0 && d > -9.0, "{d}");
        assert!(lip.signed(Vec2::new(-30.0, 300.0), 40.0).is_none());
    }
}
