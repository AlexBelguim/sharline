//! HULLFALL's ground, drawn from the very height field the collision uses (`hullfall::terrain::field`), in 100 m
//! chunks so the far ones are culled.
//!
//! What the ground is (forest floor, meadow, the scar's torn earth and its strata, the ploughed Furrow, ash, scorch,
//! gravel, the river bed, crater glass and its cracks, rock where it is too steep to stand on, the roads and their
//! tyre tracks) is a set of regions, each a smooth field that is negative inside ([`fields`]), taken in priority
//! order. Every grid point gets its region's paint; where a cell's corners differ, its two triangles (split as the
//! collision splits them) are cut along each field's zero line, interpolated along the edges, so the boundaries run
//! smooth rather than in 1 m steps, and two cells sharing an edge cut it at the same point. Runs of cells of one
//! paint lying on one plane are merged into big quads, so the 800 000 cells come down to a budget.

use crate::harbour::Paint;
use crate::harbour::mesh::ArtMesh;
use bevy::math::{Vec2, Vec3};
use std::collections::HashSet;
use vetf_map_hullfall::layout::*;
use vetf_map_hullfall::terrain::field;
use vetf_sim::movement::collision::Heightfield;

/// A chunk's size (cells, = metres).
pub const CHUNK: usize = 100;
/// How far a merged quad may stray from the cells it covers (m): on the forest floor, where nothing stands on a
/// precise edge, and on the open ground and the play areas.
pub const FOREST_TOL: f32 = 0.15;
pub const FLAT_TOL: f32 = 0.03;

/// The tolerance for a paint's ground.
pub fn tol(paint: Paint) -> f32 {
    match paint {
        Paint::Grass | Paint::ForestFloor | Paint::MeadowDry => FOREST_TOL,
        // nobody stands on the rock (too steep), and the scar's and the gorge's floors are rough earth and gravel
        Paint::Rock => 0.25,
        Paint::Apron => 0.25,
        Paint::ScarEarth | Paint::FurrowEarth | Paint::Topsoil | Paint::Ash | Paint::Scorch => 0.12,
        _ => FLAT_TOL,
    }
}

/// One chunk of ground.
pub struct Chunk {
    pub i: usize,
    pub j: usize,
    pub mesh: ArtMesh,
}

/// A smooth 0..1 noise over the map (a few crossed waves: steady, cheap, no grid).
pub fn noise(p: Vec2, scale: f32, salt: f32) -> f32 {
    let (x, y) = (p.x / scale + salt * 1.7, p.y / scale - salt * 2.3);
    let a = (x * 1.0 + 1.3 * (y * 0.71).sin()).sin();
    let b = (y * 1.13 + 1.1 * (x * 0.63 + salt).sin()).sin();
    let c = ((x + y) * 0.57 + 0.9 * (x * 1.7 - y * 0.4).sin()).sin();
    (0.5 + 0.2 * a + 0.18 * b + 0.12 * c).clamp(0.0, 1.0)
}

/// The regions' paints, in priority order (the last, grass, holds everywhere).
pub const PAINTS: [Paint; 21] = [
    Paint::Shoal,       // 0 (none: the river's bed is under the water, the gorge's gravel)
    Paint::Rock,        // 1 too steep to stand on
    Paint::Apron,       // 2 the gorge's gravel floor
    Paint::GlassCrack,  // 3 cracks in the crater glass
    Paint::CraterGlass, // 4 the crater's glass floor
    Paint::ScarEarth,   // 5 the crater bowl's fresh earth
    Paint::Scorch,      // 6 the scorched ring round the crater's rim
    Paint::Sand,        // 7 the scar's end lips and the roads (below)
    Paint::Ash,         // 8 the Ember Field's floor
    Paint::FurrowEarth, // 9 the Furrow's ploughed floor
    Paint::Topsoil,     // 10 the scar walls' topsoil band
    Paint::ScarEarth,   // 11 the scar's floor and walls
    Paint::Scorch,      // 12 (none: the burnt woods are ash under their snags)
    Paint::Ash,         // 13 the burnt woods by the Ember Field
    Paint::MeadowDry,   // 14 singed grass round the burn
    Paint::Topsoil,     // 15 (none: the roads have no tracks drawn in the ground)
    Paint::Sand,        // 16 the roads
    Paint::Apron,       // 17 the camp's gravel yard
    Paint::MeadowDry,   // 18 (none)
    Paint::ForestFloor, // 19 the forest floor under the pines
    Paint::Grass,       // 20 grass
];
const N: usize = PAINTS.len();

/// What the fields need besides the point.
pub struct Env {
    river: Vec<Vec2>,
    roads: Vec<Vec<Vec2>>,
    crater: Vec2,
}

impl Env {
    pub fn new() -> Env {
        Env { river: river(), roads: roads().into_iter().map(|(_, p)| p).collect(), crater: crater() }
    }
}

impl Default for Env {
    fn default() -> Self {
        Env::new()
    }
}

/// Every region's field at a grid point (`h` its height, `slope` its steepness in degrees): negative inside.
pub fn fields(e: &Env, p: Vec2, h: f32, slope: f32) -> [f32; N] {
    let mut f = [1.0f32; N];
    let n1 = noise(p, 9.0, 0.3);
    let n2 = noise(p, 31.0, 1.1);
    let (d, _) = river_dist(&e.river, p);
    // (the river's own bed lies all under the water: the gorge's gravel runs on under it)
    f[1] = 44.0 - slope;
    f[2] = (d - GORGE_RIM_HW).max(h - (GORGE_FLOOR_Z + 0.4));
    // the crater: glass on the floor with radial cracks, fresh earth up the bowl, a scorched ring over the rim
    let c = p - e.crater;
    let r = c.length();
    let glass = (r - (CRATER_FLOOR_R + 2.5 + 2.0 * n1)).max(h - (CRATER_FLOOR_Z + 1.6));
    f[4] = glass;
    let ang = c.y.atan2(c.x);
    let mut crack = f32::INFINITY;
    for k in 0..9 {
        let a = k as f32 * 0.698 + 0.31 * (k as f32 * 2.1).sin() + 0.12 * (r * 0.21 + k as f32).sin();
        let mut da = (ang - a).rem_euclid(std::f32::consts::TAU);
        if da > std::f32::consts::PI {
            da -= std::f32::consts::TAU;
        }
        crack = crack.min(r * da.abs().min(1.0));
    }
    f[3] = glass.max(crack - (0.25 + 0.012 * r)).max(4.5 - r);
    f[5] = r - (CRATER_RIM_R - 2.0 + 3.0 * n1);
    f[6] = r - (CRATER_RIM_R + 5.0 + 5.0 * n2 + 2.0 * n1);
    // the scar
    let (s, t) = st(p);
    let in_s = s > -40.0 && s < 670.0;
    if in_s {
        let sc = s.clamp(0.0, 650.0);
        let (w, fw) = (scar_w(sc), scar_floor_hw(sc));
        let tt = if s < 0.0 {
            (t * t + (s * 3.0) * (s * 3.0)).sqrt()
        } else if s > 650.0 {
            (t * t + ((s - 650.0) * 3.0).powi(2)).sqrt()
        } else {
            t.abs()
        };
        let fs = tt - (w - 0.3);
        // the wall's place, 0 at the floor's edge, 1 at the crest
        let q = ((tt - fw) / (w - fw).max(1.0)) + 0.06 * (n1 - 0.5);
        let ember = (EMBER.0 - s + 6.0 * n1).max(s - EMBER.1 + 6.0 * n1);
        let furrow = (FURROW.0 - s + 8.0 * n1).max(s - (FURROW.1 + 30.0) + 8.0 * n1);
        f[8] = fs.max(ember).max(q - 0.05);
        f[9] = fs.max(furrow).max(q);
        // the topsoil band at the top of the walls: the layer the gouge cut through
        f[10] = fs.max(0.84 - q);
        f[11] = fs;
        // the burnt woods either side of the Ember Field
        let side = tt - (w + 22.0 + 14.0 * n2);
        let along = (95.0 - s + 10.0 * n1).max(s - 262.0 + 10.0 * n1);
        f[13] = side.max(along);
        f[14] = (tt - (w + 40.0 + 16.0 * n2)).max((80.0 - s + 12.0 * n1).max(s - 280.0 + 12.0 * n1));
    }
    // the roads, their tracks
    let rd = e.roads.iter().map(|pts| polyline_dist(pts, p)).fold(f32::INFINITY, f32::min);
    let edge = rd - (ROAD_HW + 0.35 * (n1 - 0.5));
    f[16] = edge;
    // the scar's lips at its two ends: sand thrown up round the first touch and under the Bow
    if in_s {
        let lip = |s0: f32| (p - q(s0, 0.0)).length() - (14.0 + 6.0 * n1);
        f[7] = lip(-18.0).min(lip(668.0)).max(-f[11]);
    }
    // the camp's gravel yard
    f[17] = p.distance(CAMP) - (30.0 + 8.0 * n1);
    // meadow and forest floor
    let n3 = noise(p, 46.0, 1.9);
    // (no dry meadow patches of their own: the singed grass round the burn is the meadow's dry)
    f[19] = n3 - 0.34;
    f[20] = -1.0;
    f
}

/// The region a grid point is in.
fn class(fs: &[f32; N]) -> u8 {
    fs.iter().position(|&v| v < 0.0).unwrap_or(N - 1) as u8
}

/// The ground's paint at a design point (the minimap and the tests read it).
pub fn paint_at(p: Vec2) -> Paint {
    let f = field();
    let h = f.height_at(Vec3::new(p.x, 0.0, -p.y)).unwrap_or(0.0);
    PAINTS[class(&fields(&Env::new(), p, h, 0.0)) as usize]
}

/// The field values at every grid point, and each point's region.
struct Grid {
    nx: usize,
    vals: Vec<[f32; N]>,
    class: Vec<u8>,
}

fn grid(f: &Heightfield) -> Grid {
    let e = Env::new();
    let (nx, ny) = (f.nx, f.ny);
    let mut vals = Vec::with_capacity(nx * ny);
    for j in 0..ny {
        for i in 0..nx {
            let h = f.sample(i, j);
            // the slope over two cells each way (steadier than the next cells', so the rock's edge runs smooth)
            let hx = f.sample((i + 2).min(nx - 1), j) - f.sample(i.saturating_sub(2), j);
            let hy = f.sample(i, (j + 2).min(ny - 1)) - f.sample(i, j.saturating_sub(2));
            let dx = ((i + 2).min(nx - 1) - i.saturating_sub(2)) as f32 * f.cell;
            let dy = ((j + 2).min(ny - 1) - j.saturating_sub(2)) as f32 * f.cell;
            let slope = Vec2::new(hx / dx, hy / dy).length().atan().to_degrees();
            let p = Vec2::new(f.origin[0] + i as f32 * f.cell, f.origin[1] + j as f32 * f.cell);
            vals.push(fields(&e, p, h, slope));
        }
    }
    let class = vals.iter().map(class).collect();
    Grid { nx, vals, class }
}

/// A run of cells drawn as one piece (`paint` none: a cell whose corners differ, cut along the boundaries).
struct Block {
    paint: Option<Paint>,
    i0: usize,
    j0: usize,
    i1: usize,
    j1: usize,
}

struct Ctx<'a> {
    f: &'a Heightfield,
    g: &'a Grid,
}

impl Ctx<'_> {
    fn point(&self, i: usize, j: usize) -> Vec3 {
        Vec3::new(
            self.f.origin[0] + i as f32 * self.f.cell,
            self.f.origin[1] + j as f32 * self.f.cell,
            self.f.sample(i, j),
        )
    }

    /// The cell's paint if its four corners share one region.
    fn cell(&self, i: usize, j: usize) -> Option<Paint> {
        let nx = self.g.nx;
        let c = self.g.class[j * nx + i];
        let same = [(i + 1, j), (i, j + 1), (i + 1, j + 1)].iter().all(|&(a, b)| self.g.class[b * nx + a] == c);
        same.then_some(PAINTS[c as usize])
    }

    /// Whether the cells `i0..i1` x `j0..j1` share one paint and lie on the plane through the block's corners.
    fn flat(&self, i0: usize, j0: usize, i1: usize, j1: usize) -> Option<Paint> {
        let paint = self.cell(i0, j0)?;
        let (a, b, c) = (self.f.sample(i0, j0), self.f.sample(i1, j0), self.f.sample(i0, j1));
        let (di, dj) = ((i1 - i0) as f32, (j1 - j0) as f32);
        for j in j0..=j1 {
            for i in i0..=i1 {
                if i < i1 && j < j1 && self.cell(i, j) != Some(paint) {
                    return None;
                }
                let want = a + (b - a) * (i - i0) as f32 / di + (c - a) * (j - j0) as f32 / dj;
                if (self.f.sample(i, j) - want).abs() > tol(paint) {
                    return None;
                }
            }
        }
        Some(paint)
    }

    /// Splits the block into flat runs (merged where flat, else halved along the longer side down to single cells).
    fn split(&self, out: &mut Vec<Block>, i0: usize, j0: usize, i1: usize, j1: usize) {
        if i1 - i0 == 1 && j1 - j0 == 1 {
            out.push(Block { paint: self.cell(i0, j0), i0, j0, i1, j1 });
            return;
        }
        if let Some(paint) = self.flat(i0, j0, i1, j1) {
            out.push(Block { paint: Some(paint), i0, j0, i1, j1 });
            return;
        }
        if i1 - i0 >= j1 - j0 {
            let im = (i0 + i1) / 2;
            self.split(out, i0, j0, im, j1);
            self.split(out, im, j0, i1, j1);
        } else {
            let jm = (j0 + j1) / 2;
            self.split(out, i0, j0, i1, jm);
            self.split(out, i0, jm, i1, j1);
        }
    }

    /// Draws a block. Its border carries every grid point where another block (in this chunk or the next) has a
    /// corner, so neighbours meet at exactly the same vertices: no T-junctions, no cracks. With no such point it is
    /// two triangles; with some, a fan from its middle round them all. A mixed cell is cut along its boundaries.
    fn draw(&self, m: &mut ArtMesh, b: &Block, corners: &HashSet<(usize, usize)>) {
        let (i0, j0, i1, j1) = (b.i0, b.j0, b.i1, b.j1);
        let Some(paint) = b.paint else {
            self.cut_cell(m, i0, j0);
            return;
        };
        let mut ring = Vec::with_capacity(8);
        let mut keep = |i: usize, j: usize, corner: bool| {
            if corner || corners.contains(&(i, j)) {
                ring.push(self.point(i, j));
            }
        };
        for i in i0..i1 {
            keep(i, j0, i == i0);
        }
        for j in j0..j1 {
            keep(i1, j, j == j0);
        }
        for i in (i0 + 1..=i1).rev() {
            keep(i, j1, i == i1);
        }
        for j in (j0 + 1..=j1).rev() {
            keep(i0, j, j == j1);
        }
        if ring.len() == 4 {
            self.quad(m, paint, i0, j0, i1, j1);
            return;
        }
        // a corner whose two sides carry no other point: a fan from it covers the block in the fewest triangles
        let n = ring.len();
        let is_corner =
            |p: Vec3| [self.point(i0, j0), self.point(i1, j0), self.point(i1, j1), self.point(i0, j1)].contains(&p);
        if let Some(c) =
            (0..n).find(|&k| is_corner(ring[k]) && is_corner(ring[(k + 1) % n]) && is_corner(ring[(k + n - 1) % n]))
        {
            for k in 1..n - 1 {
                let t = [ring[c], ring[(c + k) % n], ring[(c + k + 1) % n]];
                let nrm = (t[1] - t[0]).cross(t[2] - t[0]);
                if nrm.length_squared() > 1e-12 {
                    m.poly(paint, &t, nrm);
                }
            }
            return;
        }
        let mut c = (self.point(i0, j0) + self.point(i1, j0) + self.point(i0, j1) + self.point(i1, j1)) * 0.25;
        // the middle on the ground itself
        c.z = self.f.height_at(Vec3::new(c.x, 0.0, -c.y)).unwrap_or(c.z);
        for k in 0..ring.len() {
            let t = [c, ring[k], ring[(k + 1) % ring.len()]];
            let n = (t[1] - t[0]).cross(t[2] - t[0]);
            if n.length_squared() > 1e-12 {
                m.poly(paint, &t, n);
            }
        }
    }

    /// Two triangles split as the collision splits a cell (corner (i0, j0) to (i1, j1)).
    fn quad(&self, m: &mut ArtMesh, paint: Paint, i0: usize, j0: usize, i1: usize, j1: usize) {
        let (p00, p10, p01, p11) = (self.point(i0, j0), self.point(i1, j0), self.point(i0, j1), self.point(i1, j1));
        for t in [[p00, p10, p11], [p00, p11, p01]] {
            let n = (t[1] - t[0]).cross(t[2] - t[0]);
            if n.length_squared() > 1e-12 {
                m.poly(paint, &t, n);
            }
        }
    }

    /// A cell whose corners lie in different regions: each of its two triangles cut along the regions' zero lines in
    /// priority order (each line interpolated along the edges, so a neighbour cuts the shared edge at the same point).
    fn cut_cell(&self, m: &mut ArtMesh, i: usize, j: usize) {
        let nx = self.g.nx;
        let v = |a: usize, b: usize| (self.point(a, b), self.g.vals[b * nx + a]);
        let (c00, c10, c01, c11) = (v(i, j), v(i + 1, j), v(i, j + 1), v(i + 1, j + 1));
        // a cell all but flat is cut whole (fewer pieces); else each of its two triangles, as the collision has them
        let warp = (c00.0.z + c11.0.z - c10.0.z - c01.0.z).abs() * 0.5;
        // (and no region's line may cross all four sides: a saddle has no one straight cut)
        let ring = [c00.1, c10.1, c11.1, c01.1];
        let saddle = (0..N).any(|k| (0..4).filter(|&q| (ring[q][k] < 0.0) != (ring[(q + 1) % 4][k] < 0.0)).count() > 2);
        let polys: Vec<Vec<(Vec3, [f32; N])>> = if warp < 0.12 && !saddle {
            vec![vec![c00, c10, c11, c01]]
        } else {
            vec![vec![c00, c10, c11], vec![c00, c11, c01]]
        };
        for tri in polys {
            let mut poly: Vec<(Vec3, [f32; N])> = tri;
            for k in 0..N {
                if poly.len() < 3 {
                    break;
                }
                let inside = poly.iter().filter(|p| p.1[k] < 0.0).count();
                if inside == 0 {
                    continue;
                }
                if inside == poly.len() || k == N - 1 {
                    emit(m, PAINTS[k], &poly);
                    poly.clear();
                    break;
                }
                let (a, b) = clip(&poly, k);
                emit(m, PAINTS[k], &a);
                poly = b;
            }
        }
    }
}

/// A convex polygon cut by field `k`'s zero line: the part inside (negative), the part outside.
#[allow(clippy::type_complexity)]
fn clip(poly: &[(Vec3, [f32; N])], k: usize) -> (Vec<(Vec3, [f32; N])>, Vec<(Vec3, [f32; N])>) {
    let (mut inside, mut outside) = (Vec::new(), Vec::new());
    for idx in 0..poly.len() {
        let (a, b) = (&poly[idx], &poly[(idx + 1) % poly.len()]);
        let (fa, fb) = (a.1[k], b.1[k]);
        if fa < 0.0 {
            inside.push(*a);
        } else {
            outside.push(*a);
        }
        if (fa < 0.0) != (fb < 0.0) {
            let t = fa / (fa - fb);
            let mut vals = [0.0; N];
            for (n, v) in vals.iter_mut().enumerate() {
                *v = a.1[n] + (b.1[n] - a.1[n]) * t;
            }
            // exactly on the line: neither side may count it inside the next field by rounding
            vals[k] = 0.0;
            let p = (a.0 + (b.0 - a.0) * t, vals);
            inside.push(p);
            outside.push(p);
        }
    }
    (inside, outside)
}

/// A convex polygon as a fan of triangles facing up.
fn emit(m: &mut ArtMesh, paint: Paint, poly: &[(Vec3, [f32; N])]) {
    for k in 1..poly.len().saturating_sub(1) {
        let t = [poly[0].0, poly[k].0, poly[k + 1].0];
        let n = (t[1] - t[0]).cross(t[2] - t[0]);
        if n.length_squared() > 1e-10 {
            m.poly(paint, &t, if n.z < 0.0 { -n } else { n });
        }
    }
}

/// The ground in chunks.
pub fn build() -> Vec<Chunk> {
    let f = field();
    let g = grid(&f);
    let ctx = Ctx { f: &f, g: &g };
    let (nx, ny) = (f.nx - 1, f.ny - 1);
    // every chunk's runs first, so each run knows where all the others have corners
    let mut chunks = Vec::new();
    for cj in (0..ny).step_by(CHUNK) {
        for ci in (0..nx).step_by(CHUNK) {
            let mut blocks = Vec::new();
            ctx.split(&mut blocks, ci, cj, (ci + CHUNK).min(nx), (cj + CHUNK).min(ny));
            chunks.push((ci / CHUNK, cj / CHUNK, blocks));
        }
    }
    let mut corners = HashSet::new();
    for b in chunks.iter().flat_map(|c| c.2.iter()) {
        corners.extend([(b.i0, b.j0), (b.i1, b.j0), (b.i0, b.j1), (b.i1, b.j1)]);
    }
    chunks
        .into_iter()
        .map(|(i, j, blocks)| {
            let mut mesh = ArtMesh::default();
            for b in &blocks {
                ctx.draw(&mut mesh, b, &corners);
            }
            Chunk { i, j, mesh }
        })
        .collect()
}

/// The river's water: a flat strip over its bed, a little under the gravel bars.
pub fn water(m: &mut ArtMesh) {
    let r = river();
    let hw = RIVER_HW - 0.3;
    for w in r.windows(2) {
        let (a, b) = (w[0], w[1]);
        let side = Vec2::new(-(b - a).y, (b - a).x).normalize() * hw;
        // overlap the joints so the bends have no gaps
        let along = (b - a).normalize() * hw;
        let (a, b) = (a - along, b + along);
        let c = [a - side, b - side, b + side, a + side].map(|p| p.extend(WATER_Z));
        m.poly(Paint::Water, &c, Vec3::Z);
    }
}
