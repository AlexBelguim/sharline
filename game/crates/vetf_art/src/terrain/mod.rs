//! A ground mesher for height-field ground, and a cliff's face, for any map (the collision's half is `vetf_sim`'s
//! `maps::cliff`). First built for SKYFOOT's terrain (DIRECTION_LOG 74); `vetf_map_plumb_line_art`'s `relief` is a
//! worked example.
//!
//! [`mesh`] draws a grid of height samples (the collision's own samples, so what is drawn is what is stood on):
//!
//! - **Diagonals follow the contour.** Each quad is cut along the diagonal whose two ends are nearer in height, so a
//!   slope's triangles run along it and its edge is a line, not a sawtooth. The collision cuts every quad along one
//!   fixed diagonal; where the two cuts would differ by more than [`Opts::flip_m`] at the quad's middle, the
//!   collision's is kept, so the drawn ground never leaves the ground stood on by more than that.
//! - **Colours are cut along contours, not per quad.** Every sample carries a weight for each paint ([`Mix`]); a
//!   triangle whose corners disagree on the heaviest paint is cut where the weights cross, so a patch's outline is
//!   the smooth line where one weight overtakes another, whatever the grid does. Two triangles that share an edge
//!   cut it at the same point, so the pieces meet corner to corner.
//! - **Level runs are one piece.** A run of level quads deep inside one paint is drawn as one quad.
//!
//! The result ([`Ground`]) keeps the triangles beside a change of paint apart (`border`): give them to
//! `ArtMesh::blend_ground` for the blended edges.
//!
//! [`face`] draws a cliff's face down from its lip line in beds of rock (strata), each bed's foot wandering along
//! the cliff, with a ledge wherever one bed stands out past the next.

use crate::harbour::Paint;
use crate::harbour::mesh::ArtMesh;
use bevy::math::{Vec2, Vec3};

/// How many paints one ground can mix.
pub const MAX_PAINTS: usize = 8;
/// A sample's weight for each paint of the ground's list (the heaviest is drawn).
pub type Mix = [f32; MAX_PAINTS];

/// A grid of height samples: `nx` x `ny` samples `cell` apart from `origin` (design x east, y north), and which
/// quads (by their south-west sample) are missing.
pub struct Grid<'a> {
    pub origin: [f32; 2],
    pub cell: f32,
    pub nx: usize,
    pub ny: usize,
    pub height: &'a dyn Fn(usize, usize) -> f32,
    pub hole: &'a dyn Fn(usize, usize) -> bool,
}

#[derive(Debug, Clone, Copy)]
pub struct Opts {
    /// A quad's diagonal is turned along the contour only where that moves its middle by no more than this (m).
    pub flip_m: f32,
    /// The longest run of level quads drawn as one piece (quads).
    pub run: usize,
}

/// A meshed ground: its triangles (design space, wound to face up) with their paints.
#[derive(Default)]
pub struct Ground {
    /// Triangles within one paint.
    pub plain: Vec<(Paint, [Vec3; 3])>,
    /// Triangles beside a change of paint (the cut ones and their neighbours): every corner where two paints meet is
    /// a corner of triangles in here on both sides.
    pub border: Vec<(Paint, [Vec3; 3])>,
    /// Runs of level quads deep inside one paint.
    pub level: Vec<(Paint, [Vec3; 4])>,
}

impl Ground {
    /// Draw it.
    pub fn draw(&self, m: &mut ArtMesh) {
        for (paint, t) in self.plain.iter().chain(&self.border) {
            let n = (t[1] - t[0]).cross(t[2] - t[0]);
            if n.length_squared() > 1e-10 {
                m.poly(*paint, t, if n.z < 0.0 { -n } else { n });
            }
        }
        for (paint, q) in &self.level {
            m.poly(*paint, q, Vec3::Z);
        }
    }

    pub fn triangles(&self) -> usize {
        self.plain.len() + self.border.len() + 2 * self.level.len()
    }
}

fn heaviest(w: &Mix, n: usize) -> usize {
    let mut best = 0;
    for k in 1..n {
        if w[k] > w[best] {
            best = k;
        }
    }
    best
}

/// A line a cut polygon's edge lies on: one of the triangle's edges (from corner `e` to the next), or the line
/// where the polygon's paint and paint `q` weigh the same.
#[derive(Clone, Copy, PartialEq)]
enum Line {
    Edge(usize),
    Tie(usize),
}

/// A cut polygon's corner: one of the triangle's, or where two lines cross.
#[derive(Clone, Copy)]
enum At {
    Corner(usize),
    Cross(Line, Line),
}

/// One triangle cut by its corners' weights: each paint's part goes to `out` as triangles. `ids` are the corners'
/// sample numbers. A cut corner is worked out from what it is, not from the clipping that found it: where paints
/// p and q tie on the edge between two samples, or where three paints tie inside the triangle. So the two paints
/// either side of a border, and the two triangles either side of an edge, get the very same point.
fn cut(tri: [Vec3; 3], ids: [usize; 3], w: [&Mix; 3], paints: &[Paint], out: &mut Vec<(Paint, [Vec3; 3])>) {
    let n = paints.len();
    let live: Vec<usize> = (0..n).filter(|&p| w.iter().any(|m| m[p] > 0.0)).collect();
    // how much paint a outweighs paint b at corner k (always asked with a < b, so both sides get the same number)
    let over = |k: usize, a: usize, b: usize| w[k][a] - w[k][b];
    // where paints a and b tie on the edge from corner e to the next
    let on_edge = |e: usize, a: usize, b: usize| -> Vec3 {
        let (a, b) = (a.min(b), a.max(b));
        let (mut i, mut j) = (e, (e + 1) % 3);
        if ids[i] > ids[j] {
            std::mem::swap(&mut i, &mut j);
        }
        let (di, dj) = (over(i, a, b), over(j, a, b));
        let t = if (di - dj).abs() < 1e-12 { 0.5 } else { (di / (di - dj)).clamp(0.0, 1.0) };
        tri[i] + (tri[j] - tri[i]) * t
    };
    // where three paints tie inside the triangle
    let triple = |a: usize, b: usize, c: usize| -> Vec3 {
        let mut s = [a, b, c];
        s.sort_unstable();
        let f = |k: usize| (over(k, s[0], s[1]), over(k, s[0], s[2]));
        let (f0, f1, f2) = (f(0), f(1), f(2));
        // f0 + u (f1 - f0) + v (f2 - f0) = 0, for both ties
        let (a1, b1, c1) = (f1.0 - f0.0, f2.0 - f0.0, -f0.0);
        let (a2, b2, c2) = (f1.1 - f0.1, f2.1 - f0.1, -f0.1);
        let det = a1 * b2 - a2 * b1;
        let (u, v) = if det.abs() < 1e-12 {
            (1.0 / 3.0, 1.0 / 3.0)
        } else {
            (((c1 * b2 - c2 * b1) / det).clamp(0.0, 1.0), ((a1 * c2 - a2 * c1) / det).clamp(0.0, 1.0))
        };
        tri[0] + (tri[1] - tri[0]) * u + (tri[2] - tri[0]) * v
    };
    for &p in &live {
        // the triangle clipped to where `p` outweighs every other paint: each corner with its barycentric place
        // (for the clipping), what it is (for its point), and the line its edge to the next corner lies on
        let mut poly: Vec<([f32; 3], At, Line)> = vec![
            ([1.0, 0.0, 0.0], At::Corner(0), Line::Edge(0)),
            ([0.0, 1.0, 0.0], At::Corner(1), Line::Edge(1)),
            ([0.0, 0.0, 1.0], At::Corner(2), Line::Edge(2)),
        ];
        for &q in live.iter().filter(|&&q| q != p) {
            // (a tie goes to the paint earlier in the list)
            let bias = if q < p { -1e-6 } else { 1e-6 };
            let f = |b: &[f32; 3]| (0..3).map(|k| b[k] * (w[k][p] - w[k][q])).sum::<f32>() + bias;
            let mut next = Vec::with_capacity(poly.len() + 1);
            for i in 0..poly.len() {
                let ((a, a_at, line), (b, _, _)) = (poly[i], poly[(i + 1) % poly.len()]);
                let (fa, fb) = (f(&a), f(&b));
                if fa >= 0.0 {
                    next.push((a, a_at, line));
                }
                if (fa >= 0.0) != (fb >= 0.0) {
                    let t = fa / (fa - fb);
                    let x = [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t, a[2] + (b[2] - a[2]) * t];
                    // leaving `p`'s side, the polygon goes on along the tie; coming back, along this edge's line
                    next.push((x, At::Cross(line, Line::Tie(q)), if fa >= 0.0 { Line::Tie(q) } else { line }));
                }
            }
            poly = next;
            if poly.len() < 3 {
                break;
            }
        }
        if poly.len() < 3 {
            continue;
        }
        let at = |c: &([f32; 3], At, Line)| -> Vec3 {
            match c.1 {
                At::Corner(k) => tri[k],
                At::Cross(Line::Edge(e), Line::Tie(q)) | At::Cross(Line::Tie(q), Line::Edge(e)) => on_edge(e, p, q),
                At::Cross(Line::Tie(a), Line::Tie(b)) if a != b => triple(p, a, b),
                _ => tri[0] * c.0[0] + tri[1] * c.0[1] + tri[2] * c.0[2],
            }
        };
        let pts: Vec<Vec3> = poly.iter().map(at).collect();
        for i in 1..pts.len() - 1 {
            let t = [pts[0], pts[i], pts[i + 1]];
            if (t[1] - t[0]).cross(t[2] - t[0]).length_squared() > 1e-12 {
                out.push((paints[p], t));
            }
        }
    }
}

/// Mesh `grid` in `paints`, each sample's weights from `mix(x, y, z)` (weights for `paints`, in its order).
pub fn mesh(grid: &Grid, paints: &[Paint], mix: &dyn Fn(f32, f32, f32) -> Mix, o: &Opts) -> Ground {
    assert!(paints.len() <= MAX_PAINTS && !paints.is_empty());
    let (nx, ny) = (grid.nx, grid.ny);
    // a sample is used when one of the quads round it is there
    let quad = |i: usize, j: usize| i + 1 < nx && j + 1 < ny && !(grid.hole)(i, j);
    let used = |i: usize, j: usize| {
        quad(i, j) || (i > 0 && quad(i - 1, j)) || (j > 0 && quad(i, j - 1)) || (i > 0 && j > 0 && quad(i - 1, j - 1))
    };
    let mut pos = vec![Vec3::ZERO; nx * ny];
    let mut weights = vec![[0.0f32; MAX_PAINTS]; nx * ny];
    // the heaviest paint at each used sample (255: unused)
    let mut top = vec![255u8; nx * ny];
    for j in 0..ny {
        for i in 0..nx {
            if !used(i, j) {
                continue;
            }
            let k = j * nx + i;
            let (x, y) = (grid.origin[0] + i as f32 * grid.cell, grid.origin[1] + j as f32 * grid.cell);
            pos[k] = Vec3::new(x, y, (grid.height)(i, j));
            weights[k] = mix(x, y, pos[k].z);
            top[k] = heaviest(&weights[k], paints.len()) as u8;
        }
    }
    // a quad is deep inside one paint when every used sample one quad round it has the same heaviest paint
    let deep = |i: usize, j: usize| -> bool {
        let p = top[j * nx + i];
        (j.saturating_sub(1)..=(j + 2).min(ny - 1)).all(|jj| {
            (i.saturating_sub(1)..=(i + 2).min(nx - 1))
                .all(|ii| matches!(top[jj * nx + ii], 255) || top[jj * nx + ii] == p)
        })
    };
    let level = |i: usize, j: usize| -> bool {
        let z = pos[j * nx + i].z;
        [(i + 1, j), (i + 1, j + 1), (i, j + 1)].iter().all(|&(a, b)| (pos[b * nx + a].z - z).abs() < 1e-4)
    };
    let mut g = Ground::default();
    for j in 0..ny - 1 {
        let mut i = 0;
        while i < nx - 1 {
            if !quad(i, j) {
                i += 1;
                continue;
            }
            let ids = [j * nx + i, j * nx + i + 1, (j + 1) * nx + i + 1, (j + 1) * nx + i];
            let c = ids.map(|k| pos[k]);
            let is_deep = deep(i, j);
            if is_deep && level(i, j) {
                let paint = paints[top[ids[0]] as usize];
                let mut k = i + 1;
                while k < nx - 1
                    && k - i < o.run.max(1)
                    && quad(k, j)
                    && deep(k, j)
                    && level(k, j)
                    && top[j * nx + k] == top[ids[0]]
                    && (pos[j * nx + k].z - c[0].z).abs() < 1e-4
                {
                    k += 1;
                }
                g.level.push((paint, [c[0], pos[j * nx + k], pos[(j + 1) * nx + k], c[3]]));
                i = k;
                continue;
            }
            // the collision's diagonal runs south-west to north-east; the other one where it follows the contour
            // better and the quad is flat enough for the two to lie close
            let (main, other) = ((c[0].z - c[2].z).abs(), (c[1].z - c[3].z).abs());
            let middle = ((c[0].z + c[2].z) - (c[1].z + c[3].z)).abs() / 2.0;
            let tris: [[usize; 3]; 2] =
                if other + 1e-4 < main && middle <= o.flip_m { [[0, 1, 3], [1, 2, 3]] } else { [[0, 1, 2], [0, 2, 3]] };
            for t in tris {
                let tops = t.map(|v| top[ids[v]]);
                let tri = t.map(|v| c[v]);
                if tops[0] == tops[1] && tops[1] == tops[2] {
                    let list = if is_deep { &mut g.plain } else { &mut g.border };
                    list.push((paints[tops[0] as usize], tri));
                } else {
                    cut(tri, t.map(|v| ids[v]), t.map(|v| &weights[ids[v]]), paints, &mut g.border);
                }
            }
            i += 1;
        }
    }
    g
}

/// Gives every vertex of `m` (a ground drawn from `grid`, its blend skirts with it) the ground's own slope there as
/// its normal, in place of its triangle's. Light then falls off across a fold in a curve; with each triangle's own
/// normal, a fold that crosses the grid at an angle is lit triangle by triangle, a sawtooth along it (and a cel
/// shader's hard steps of light make every tooth plain). A sample's slope comes from its neighbours' heights, and
/// only from neighbours it shares a quad with: across a hole lies other ground (a cliff's top and its foot).
pub fn shade(m: &mut ArtMesh, grid: &Grid) {
    let (nx, ny) = (grid.nx as isize, grid.ny as isize);
    let quad =
        |i: isize, j: isize| i >= 0 && j >= 0 && i < nx - 1 && j < ny - 1 && !(grid.hole)(i as usize, j as usize);
    let h = |i: isize, j: isize| (grid.height)(i as usize, j as usize);
    let mut normals = vec![Vec3::Z; grid.nx * grid.ny];
    for j in 0..ny {
        for i in 0..nx {
            let (east, west) = (quad(i, j) || quad(i, j - 1), quad(i - 1, j) || quad(i - 1, j - 1));
            let (north, south) = (quad(i, j) || quad(i - 1, j), quad(i, j - 1) || quad(i - 1, j - 1));
            let slope = |fwd: bool, back: bool, di: isize, dj: isize| {
                let a = if back { h(i - di, j - dj) } else { h(i, j) };
                let b = if fwd { h(i + di, j + dj) } else { h(i, j) };
                let n = fwd as u8 + back as u8;
                if n == 0 { 0.0 } else { (b - a) / (n as f32 * grid.cell) }
            };
            let (sx, sy) = (slope(east, west, 1, 0), slope(north, south, 0, 1));
            normals[j as usize * grid.nx + i as usize] = Vec3::new(-sx, -sy, 1.0).normalize();
        }
    }
    for part in m.parts.values_mut() {
        for (p, n) in part.positions.iter().zip(part.normals.iter_mut()) {
            // (the mesh is in Bevy space: x east, y up, -z north)
            let (u, v) = ((p[0] - grid.origin[0]) / grid.cell, (-p[2] - grid.origin[1]) / grid.cell);
            let (i, j) =
                ((u.floor() as isize).clamp(0, nx - 2) as usize, (v.floor() as isize).clamp(0, ny - 2) as usize);
            let (fu, fv) = ((u - i as f32).clamp(0.0, 1.0), (v - j as f32).clamp(0.0, 1.0));
            let at = |di: usize, dj: usize| normals[(j + dj) * grid.nx + i + di];
            let sum = at(0, 0) * (1.0 - fu) * (1.0 - fv)
                + at(1, 0) * fu * (1.0 - fv)
                + at(0, 1) * (1.0 - fu) * fv
                + at(1, 1) * fu * fv;
            let s = sum.normalize_or(Vec3::Z);
            *n = [s.x, s.z, -s.y];
        }
    }
}

/// One bed of a cliff's face: where its top lies below the cliff's top (m), its paint, and how far its face stands
/// out from the lip's line (m; negative: set back into the rock).
#[derive(Debug, Clone, Copy)]
pub struct Bed {
    pub below_top: f32,
    pub paint: Paint,
    pub out_m: f32,
}

/// A cliff's face down from its lip `line` (design x east / y north, the rock on its left) at height `top`: the
/// beds one under the other (the first bed's top is the cliff's), the last one down to `foot(i)` at the line's
/// vertex `i` (the ground at the face's foot; the face is drawn a little into it). `wander(bed, i)` moves a bed's
/// top up or down at a vertex, so the strata are not ruled lines. Ledges and overhangs are closed where one bed
/// stands out past its neighbour. The face is lit round its turns, not segment by segment: a corner's normal is
/// the mean of its two segments'.
pub fn face(
    m: &mut ArtMesh,
    line: &[Vec2],
    top: f32,
    beds: &[Bed],
    foot: &dyn Fn(usize) -> f32,
    wander: &dyn Fn(usize, usize) -> f32,
) {
    let n = line.len();
    if n < 2 || beds.is_empty() {
        return;
    }
    // each vertex's outward direction (the right of the line's heading, averaged over its two segments)
    let right = |d: Vec2| Vec2::new(d.y, -d.x);
    let out: Vec<Vec2> = (0..n)
        .map(|i| {
            let a = if i > 0 { (line[i] - line[i - 1]).normalize_or_zero() } else { Vec2::ZERO };
            let b = if i + 1 < n { (line[i + 1] - line[i]).normalize_or_zero() } else { Vec2::ZERO };
            right((a + b).normalize_or_zero())
        })
        .collect();
    let feet: Vec<f32> = (0..n).map(|i| foot(i) - 0.6).collect();
    // a bed's top at a vertex (the first bed's is the cliff's top; none lies under the foot)
    let bed_top = |b: usize, i: usize| -> f32 {
        if b == 0 { top } else { (top - beds[b].below_top + wander(b, i)).min(top - 0.2).max(feet[i]) }
    };
    let at = |b: usize, i: usize, z: f32| -> Vec3 {
        let p = line[i] + out[i] * beds[b].out_m;
        Vec3::new(p.x, p.y, z)
    };
    for i in 0..n - 1 {
        let seg = right((line[i + 1] - line[i]).normalize_or_zero());
        let normal = Vec3::new(seg.x, seg.y, 0.0);
        for b in 0..beds.len() {
            let (t0, t1) = (bed_top(b, i), bed_top(b, i + 1));
            let (b0, b1) =
                if b + 1 < beds.len() { (bed_top(b + 1, i), bed_top(b + 1, i + 1)) } else { (feet[i], feet[i + 1]) };
            if t0 - b0 > 1e-3 || t1 - b1 > 1e-3 {
                let before = m.parts.get(&beds[b].paint).map_or(0, |p| p.positions.len());
                m.poly(
                    beds[b].paint,
                    &[at(b, i, t0), at(b, i + 1, t1), at(b, i + 1, b1.min(t1)), at(b, i, b0.min(t0))],
                    normal,
                );
                // each corner's normal is its end of the segment's (the mesh is in Bevy space: x east, -z north)
                let (pa, pb) = (at(b, i, 0.0), at(b, i + 1, 0.0));
                let part = m.parts.get_mut(&beds[b].paint).expect("the bed's part");
                for k in before..part.positions.len() {
                    let p = Vec2::new(part.positions[k][0], -part.positions[k][2]);
                    let end =
                        if p.distance_squared(pa.truncate()) <= p.distance_squared(pb.truncate()) { i } else { i + 1 };
                    if out[end] != Vec2::ZERO {
                        part.normals[k] = [out[end].x, 0.0, -out[end].y];
                    }
                }
            }
            // the ledge (or the overhang's underside) between this bed and the next
            if b + 1 < beds.len()
                && (beds[b].out_m - beds[b + 1].out_m).abs() > 1e-3
                && (b0 > feet[i] || b1 > feet[i + 1])
            {
                let up = beds[b + 1].out_m > beds[b].out_m;
                let paint = if up { beds[b + 1].paint } else { beds[b].paint };
                m.poly(
                    paint,
                    &[at(b, i, b0), at(b, i + 1, b1), at(b + 1, i + 1, b1), at(b + 1, i, b0)],
                    if up { Vec3::Z } else { -Vec3::Z },
                );
            }
        }
    }
}

#[cfg(test)]
mod shade_tests {
    use super::*;

    /// A ramp that crosses the grid at an angle is lit as one slope: every vertex on it has the slope's normal,
    /// whichever way its triangle was cut; and a cliff's top and foot do not bend each other's light.
    #[test]
    fn a_fold_across_the_grid_is_lit_as_one_slope() {
        // a plane rising along (1, 0.4), and a shelf 10 m up behind a row of holes
        let height = |i: usize, j: usize| if j >= 12 { 10.0 } else { 0.3 * (i as f32 + 0.4 * j as f32) * 2.0 };
        let hole = |_: usize, j: usize| j == 10 || j == 11;
        let grid = Grid { origin: [0.0, 0.0], cell: 2.0, nx: 16, ny: 16, height: &height, hole: &hole };
        let g = mesh(&grid, &[Paint::Ochre], &|_, _, _| [1.0; MAX_PAINTS], &Opts { flip_m: 0.2, run: 8 });
        let mut m = ArtMesh::default();
        g.draw(&mut m);
        shade(&mut m, &grid);
        let slope = Vec3::new(-0.3, -0.12, 1.0).normalize();
        let part = &m.parts[&Paint::Ochre];
        assert!(part.positions.len() > 300);
        for (p, n) in part.positions.iter().zip(&part.normals) {
            let want = if -p[2] > 23.9 { Vec3::Z } else { slope };
            let got = Vec3::new(n[0], -n[2], n[1]);
            assert!(got.distance(want) < 1e-3, "at {p:?}: {got:?}, not {want:?}");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn area(t: &[Vec3; 3]) -> f32 {
        (t[1] - t[0]).truncate().perp_dot((t[2] - t[0]).truncate()).abs() / 2.0
    }

    /// A slope with a colour change across it at an angle to the grid: the pieces cover the grid exactly once, and
    /// the border between the two paints is a straight line (every cut corner lies on it), not a sawtooth of cells.
    #[test]
    fn colours_are_cut_along_the_contour_and_cover_the_ground_once() {
        let (nx, ny, cell) = (21usize, 17usize, 2.0f32);
        let h = |i: usize, j: usize| 0.3 * i as f32 + 0.1 * j as f32;
        let grid = Grid { origin: [10.0, 20.0], cell, nx, ny, height: &h, hole: &|_, _| false };
        // paint 1 takes over where x + 0.5 y > 50
        let line = |x: f32, y: f32| x + 0.5 * y - 50.0;
        let mix = |x: f32, y: f32, _z: f32| {
            let mut w = [0.0; MAX_PAINTS];
            w[0] = 0.5;
            w[1] = 0.5 + line(x, y) * 0.1;
            w
        };
        let g = mesh(&grid, &[Paint::Ochre, Paint::DuneSand], &mix, &Opts { flip_m: 0.15, run: 16 });
        let total: f32 = g.plain.iter().chain(&g.border).map(|(_, t)| area(t)).sum::<f32>()
            + g.level.iter().map(|(_, q)| (q[1].x - q[0].x) * (q[3].y - q[0].y)).sum::<f32>();
        assert!((total - 40.0 * 32.0).abs() < 0.01, "the pieces cover {total} m2 of {}", 40.0 * 32.0);
        let (mut on, mut sand) = (0, 0);
        for (paint, t) in &g.border {
            for v in t {
                let d = line(v.x, v.y);
                // every corner is a grid sample on its own side, or a cut on the line
                if *paint == Paint::DuneSand {
                    assert!(d > -1e-3, "a sand corner {d} on the ochre side at {v}");
                    sand += 1;
                } else {
                    assert!(d < 1e-3, "an ochre corner {d} on the sand side at {v}");
                }
                on += usize::from(d.abs() < 1e-3);
            }
        }
        assert!(on > 30 && sand > 30, "{on} corners on the line");
    }

    /// A slope's foot running north-west to south-east, across the collision's diagonal: its quads are cut along
    /// it, so no triangle lies half on the flat and half on the slope; and a strongly twisted quad keeps the
    /// collision's diagonal.
    #[test]
    fn diagonals_follow_the_contour_where_the_ground_allows() {
        let h = |i: usize, j: usize| (0.05 * (i as f32 + j as f32 - 8.0)).max(0.0);
        let grid = Grid { origin: [0.0, 0.0], cell: 2.0, nx: 9, ny: 9, height: &h, hole: &|_, _| false };
        let mix = |_: f32, _: f32, _: f32| [1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0];
        let g = mesh(&grid, &[Paint::Ochre], &mix, &Opts { flip_m: 0.15, run: 16 });
        assert!(g.plain.len() + g.border.len() > 60 && !g.level.is_empty());
        for (_, t) in g.plain.iter().chain(&g.border) {
            // (the foot is the line x + y = 16)
            let side: Vec<f32> = t.iter().map(|v| v.x + v.y - 16.0).filter(|d| d.abs() > 1e-3).collect();
            assert!(side.iter().all(|d| d.signum() == side[0].signum()), "a triangle crosses the foot: {t:?}");
        }
        // a steep twist: the other diagonal would move the middle by a metre, so the collision's stays
        let h = |i: usize, j: usize| if i == 1 && j == 1 { 2.0 } else { 0.0 };
        let grid = Grid { origin: [0.0, 0.0], cell: 2.0, nx: 2, ny: 2, height: &h, hole: &|_, _| false };
        let g = mesh(&grid, &[Paint::Ochre], &mix, &Opts { flip_m: 0.15, run: 16 });
        let all: Vec<_> = g.plain.iter().chain(&g.border).collect();
        assert_eq!(all.len(), 2);
        assert!(
            all.iter().all(|(_, t)| t.contains(&Vec3::new(0.0, 0.0, 0.0)) && t.contains(&Vec3::new(2.0, 2.0, 2.0)))
        );
    }

    #[test]
    fn a_face_is_drawn_in_beds_down_to_its_foot() {
        let line = [Vec2::new(0.0, 0.0), Vec2::new(4.0, 0.0), Vec2::new(8.0, 1.0)];
        let beds = [
            Bed { below_top: 0.0, paint: Paint::StrataCream, out_m: 0.0 },
            Bed { below_top: 2.0, paint: Paint::StrataRed, out_m: -0.3 },
            Bed { below_top: 6.0, paint: Paint::StrataSand, out_m: 0.0 },
        ];
        let mut m = ArtMesh::default();
        face(&mut m, &line, 0.0, &beds, &|_| -10.0, &|_, _| 0.0);
        let (lo, hi) = m.bounds().unwrap();
        assert!((hi.z - 0.0).abs() < 1e-4 && (lo.z + 10.6).abs() < 1e-4, "{lo} {hi}");
        // three beds and two ledges on two segments
        assert_eq!(m.triangles(), 2 * (3 * 2 + 2 * 2));
        // a foot above a bed: that bed and the ones under it are not drawn there
        let mut m = ArtMesh::default();
        face(&mut m, &line, 0.0, &beds, &|_| -1.0, &|_, _| 0.0);
        assert_eq!(m.triangles(), 2 * 2);
    }
}
