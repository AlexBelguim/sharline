//! Flat geometry for the placement tools (design x east, y north): footprints, lines, outlines and the distances
//! between them. Only `+ - * /` and `sqrt` ([`super::super::rng`] has the angles), so `avoid` decides the same on
//! every machine.

use crate::kit::rng::sin_cos_deg;

pub type P = [f64; 2];

pub fn sub(a: P, b: P) -> P {
    [a[0] - b[0], a[1] - b[1]]
}
pub fn add(a: P, b: P) -> P {
    [a[0] + b[0], a[1] + b[1]]
}
pub fn scale(a: P, k: f64) -> P {
    [a[0] * k, a[1] * k]
}
pub fn dot(a: P, b: P) -> f64 {
    a[0] * b[0] + a[1] * b[1]
}
pub fn cross(a: P, b: P) -> f64 {
    a[0] * b[1] - a[1] * b[0]
}
pub fn len(a: P) -> f64 {
    dot(a, a).sqrt()
}
pub fn dist(a: P, b: P) -> f64 {
    len(sub(a, b))
}
/// `v` turned by `deg` counter-clockwise.
pub fn turn(v: P, deg: f64) -> P {
    let (s, c) = sin_cos_deg(deg);
    [v[0] * c - v[1] * s, v[0] * s + v[1] * c]
}
/// The unit vector of `v` (+X for no length).
pub fn unit(v: P) -> P {
    let l = len(v);
    if l > 1e-12 { [v[0] / l, v[1] / l] } else { [1.0, 0.0] }
}

/// Whether `p` is inside the closed outline `poly` (even-odd; an edge counts as inside or outside, never both).
pub fn in_polygon(p: P, poly: &[P]) -> bool {
    let mut inside = false;
    let n = poly.len();
    let mut j = n.wrapping_sub(1);
    for i in 0..n {
        let (a, b) = (poly[i], poly[j]);
        if (a[1] > p[1]) != (b[1] > p[1]) && p[0] < (b[0] - a[0]) * (p[1] - a[1]) / (b[1] - a[1]) + a[0] {
            inside = !inside;
        }
        j = i;
    }
    inside
}

/// The point of the segment `a..b` nearest to `p`, and how far along it is (0..1).
pub fn nearest_on_seg(p: P, a: P, b: P) -> (P, f64) {
    let ab = sub(b, a);
    let l2 = dot(ab, ab);
    let t = if l2 > 0.0 { (dot(sub(p, a), ab) / l2).clamp(0.0, 1.0) } else { 0.0 };
    (add(a, scale(ab, t)), t)
}

pub fn dist_point_seg(p: P, a: P, b: P) -> f64 {
    dist(p, nearest_on_seg(p, a, b).0)
}

fn segs_cross(a: P, b: P, c: P, d: P) -> bool {
    let (d1, d2) = (cross(sub(b, a), sub(c, a)), cross(sub(b, a), sub(d, a)));
    let (d3, d4) = (cross(sub(d, c), sub(a, c)), cross(sub(d, c), sub(b, c)));
    ((d1 > 0.0) != (d2 > 0.0)) && ((d3 > 0.0) != (d4 > 0.0))
}

pub fn dist_seg_seg(a: P, b: P, c: P, d: P) -> f64 {
    if segs_cross(a, b, c, d) {
        return 0.0;
    }
    dist_point_seg(a, c, d).min(dist_point_seg(b, c, d)).min(dist_point_seg(c, a, b)).min(dist_point_seg(d, a, b))
}

/// The segments of `pts`: joined end to start when `closed`.
pub fn segments(pts: &[P], closed: bool) -> impl Iterator<Item = (P, P)> + '_ {
    let n = pts.len();
    let count = if n < 2 {
        0
    } else if closed {
        n
    } else {
        n - 1
    };
    (0..count).map(move |i| (pts[i], pts[(i + 1) % n]))
}

/// From `p` to the line or outline `pts` (its edge: a point inside an outline is still some way from it).
pub fn dist_point_line(p: P, pts: &[P], closed: bool) -> f64 {
    if pts.len() == 1 {
        return dist(p, pts[0]);
    }
    segments(pts, closed).map(|(a, b)| dist_point_seg(p, a, b)).fold(f64::INFINITY, f64::min)
}

/// A shape something keeps clear of.
#[derive(Debug, Clone, PartialEq)]
pub enum Shape {
    /// A point with a radius (a spawn, an extract's zone).
    Disc(P, f64),
    /// A line with half its width (a road, a fence).
    Line(Vec<P>, f64),
    /// A closed outline, filled (an area, a piece's footprint).
    Fill(Vec<P>),
}

impl Shape {
    /// A circle that holds the whole shape: its middle and radius (a cheap first test).
    pub fn bounds(&self) -> (P, f64) {
        match self {
            Shape::Disc(c, r) => (*c, *r),
            Shape::Line(pts, half) => {
                let (c, r) = circle(pts);
                (c, r + half)
            }
            Shape::Fill(pts) => circle(pts),
        }
    }

    /// How far the convex footprint `foot` is from this shape (0 when they touch or overlap).
    pub fn clearance(&self, foot: &[P]) -> f64 {
        match self {
            Shape::Disc(c, r) => {
                if in_polygon(*c, foot) {
                    0.0
                } else {
                    (dist_point_line(*c, foot, true) - r).max(0.0)
                }
            }
            Shape::Line(pts, half) => (line_gap(foot, pts, false) - half).max(0.0),
            Shape::Fill(pts) => line_gap(foot, pts, true),
        }
    }
}

fn circle(pts: &[P]) -> (P, f64) {
    let n = pts.len().max(1) as f64;
    let c = scale(pts.iter().fold([0.0, 0.0], |a, p| add(a, *p)), 1.0 / n);
    (c, pts.iter().map(|p| dist(c, *p)).fold(0.0, f64::max))
}

/// From the filled footprint `foot` to the line `pts` (or, `filled`, to the outline `pts` with its inside).
fn line_gap(foot: &[P], pts: &[P], filled: bool) -> f64 {
    if pts.is_empty() {
        return f64::INFINITY;
    }
    if pts.iter().any(|p| in_polygon(*p, foot)) || (filled && foot.iter().any(|p| in_polygon(*p, pts))) {
        return 0.0;
    }
    if pts.len() == 1 {
        return dist_point_line(pts[0], foot, true);
    }
    let mut best = f64::INFINITY;
    for (a, b) in segments(foot, true) {
        for (c, d) in segments(pts, filled) {
            best = best.min(dist_seg_seg(a, b, c, d));
        }
    }
    best
}

/// The corners of a box footprint: its middle, half its length (along its yaw) and half its width.
pub fn footprint(centre: P, half: P, yaw_deg: f64) -> [P; 4] {
    let (s, c) = sin_cos_deg(yaw_deg);
    let (ax, ay) = ([c * half[0], s * half[0]], [-s * half[1], c * half[1]]);
    [
        [centre[0] - ax[0] - ay[0], centre[1] - ax[1] - ay[1]],
        [centre[0] + ax[0] - ay[0], centre[1] + ax[1] - ay[1]],
        [centre[0] + ax[0] + ay[0], centre[1] + ax[1] + ay[1]],
        [centre[0] - ax[0] + ay[0], centre[1] - ax[1] + ay[1]],
    ]
}

/// A line measured along its length on the map (heights carried, not measured).
#[derive(Debug, Clone, PartialEq)]
pub struct Line {
    pub pts: Vec<[f64; 3]>,
    /// The length up to each point.
    pub cum: Vec<f64>,
}

impl Line {
    pub fn new(pts: &[[f64; 3]]) -> Self {
        let mut cum = Vec::with_capacity(pts.len());
        let mut total = 0.0;
        for (i, p) in pts.iter().enumerate() {
            if i > 0 {
                total += dist([p[0], p[1]], [pts[i - 1][0], pts[i - 1][1]]);
            }
            cum.push(total);
        }
        Line { pts: pts.to_vec(), cum }
    }

    pub fn len(&self) -> f64 {
        self.cum.last().copied().unwrap_or(0.0)
    }

    pub fn is_empty(&self) -> bool {
        self.pts.len() < 2 || self.len() <= 0.0
    }

    pub fn flat(&self) -> Vec<P> {
        self.pts.iter().map(|p| [p[0], p[1]]).collect()
    }

    /// The point `s` metres along (clamped to the line), its height, and the direction of travel there.
    pub fn at(&self, s: f64) -> (P, f64, P) {
        let s = s.clamp(0.0, self.len());
        let mut i = 1;
        while i + 1 < self.pts.len() && self.cum[i] < s {
            i += 1;
        }
        let (a, b) = (self.pts[i - 1], self.pts[i.min(self.pts.len() - 1)]);
        let seg = self.cum[i.min(self.cum.len() - 1)] - self.cum[i - 1];
        let t = if seg > 0.0 { (s - self.cum[i - 1]) / seg } else { 0.0 };
        let dir = unit([b[0] - a[0], b[1] - a[1]]);
        ([a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t], a[2] + (b[2] - a[2]) * t, dir)
    }

    /// The point of the line nearest to `p`.
    pub fn nearest(&self, p: P) -> P {
        let flat = self.flat();
        let mut best = (f64::INFINITY, flat.first().copied().unwrap_or(p));
        for (a, b) in segments(&flat, false) {
            let q = nearest_on_seg(p, a, b).0;
            let d = dist(p, q);
            if d < best.0 {
                best = (d, q);
            }
        }
        best.1
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn distances_between_footprints_lines_and_outlines() {
        let sq = footprint([0.0, 0.0], [1.0, 1.0], 0.0);
        assert!(in_polygon([0.5, 0.5], &sq) && !in_polygon([1.5, 0.5], &sq));
        // a point, 3 m east of the square's edge, with a 1 m radius
        assert!((Shape::Disc([4.0, 0.0], 1.0).clearance(&sq) - 2.0).abs() < 1e-12);
        assert_eq!(Shape::Disc([0.2, 0.2], 0.0).clearance(&sq), 0.0);
        // a road 4 m wide passing 5 m north of the middle: 5 - 1 - 2
        let road = Shape::Line(vec![[-10.0, 5.0], [10.0, 5.0]], 2.0);
        assert!((road.clearance(&sq) - 2.0).abs() < 1e-12);
        // a line through the square
        assert_eq!(Shape::Line(vec![[-10.0, 0.0], [10.0, 0.0]], 0.0).clearance(&sq), 0.0);
        // another footprint, turned 45 degrees, its corner pointing at the square
        let other = footprint([4.0, 0.0], [1.0, 1.0], 45.0);
        let gap = Shape::Fill(other.to_vec()).clearance(&sq);
        assert!((gap - (3.0 - 2.0f64.sqrt())).abs() < 1e-9, "{gap}");
        // inside a big area: no clearance at all
        let area = Shape::Fill(vec![[-50.0, -50.0], [50.0, -50.0], [50.0, 50.0], [-50.0, 50.0]]);
        assert_eq!(area.clearance(&sq), 0.0);
        // a turned footprint's corners
        let f = footprint([10.0, 0.0], [2.0, 1.0], 90.0);
        assert!(dist(f[1], [11.0, 2.0]) < 1e-12, "{f:?}");
        // a line's stations
        let line = Line::new(&[[0.0, 0.0, 0.0], [10.0, 0.0, 2.0], [10.0, 10.0, 2.0]]);
        assert_eq!(line.len(), 20.0);
        let (p, z, dir) = line.at(15.0);
        assert_eq!((p, z, dir), ([10.0, 5.0], 2.0, [0.0, 1.0]));
        assert_eq!(line.at(5.0).1, 1.0);
        assert_eq!(line.nearest([4.0, -3.0]), [4.0, 0.0]);
    }
}
