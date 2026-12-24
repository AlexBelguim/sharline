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
use crate::harbour::mesh::{ArtMesh, Part, to_design};
use bevy::math::{Vec2, Vec3};
use std::collections::HashSet;
use vetf_map_hullfall::layout::*;
use vetf_map_hullfall::places::{BURN_SHORT, stray};
use vetf_map_hullfall::story::{self, Story, Yard};
use vetf_map_hullfall::terrain::{Shaping, field};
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
        // (the berms' tables, dozer cuts and spoil heaps make the scar's edges busy: 0.22 m is still under a boot)
        Paint::ScarEarth | Paint::FurrowEarth | Paint::Topsoil | Paint::Ash | Paint::Scorch => 0.22,
        // the forest roads and the scar's sand lips follow the ground's rolls
        Paint::Sand => 0.1,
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
    Paint::Scorch,      // 12 the scorch licked out over the scar's berms, widest by the Ember Field
    Paint::Ash,         // 13 the Burn: ash under its snags
    Paint::MeadowDry,   // 14 (none: the Burn's edge is the snags')
    Paint::Topsoil,     // 15 the cut blocks' churned ground round the slash
    Paint::Sand,        // 16 the roads in use
    Paint::Apron,       // 17 the camp's gravel yard
    Paint::MeadowDry,   // 18 the old tracks, grassed over
    Paint::ForestFloor, // 19 the forest floor under the pines
    Paint::Grass,       // 20 grass
];
pub const N: usize = PAINTS.len();

/// What the fields need besides the point.
pub struct Env {
    river: Vec<Vec2>,
    /// The roads in use and the old tracks, each with its half width.
    used: Vec<(f32, Vec<Vec2>)>,
    old: Vec<(f32, Vec<Vec2>)>,
    crater: Vec2,
    burn: Poly,
    screen: Poly,
    cuts: Vec<Poly>,
    camp: Yard,
    shaping: Shaping,
}

/// An outline with its bounds (a point far outside them is far from it: the fields only need it near).
struct Poly {
    pts: Vec<Vec2>,
    lo: Vec2,
    hi: Vec2,
}

impl Poly {
    fn new(pts: Vec<Vec2>) -> Poly {
        let lo = pts.iter().fold(Vec2::splat(f32::MAX), |a, &b| a.min(b));
        let hi = pts.iter().fold(Vec2::splat(f32::MIN), |a, &b| a.max(b));
        Poly { pts, lo, hi }
    }

    /// The signed distance to its edge (negative inside); beyond 30 m out, the distance to its bounds.
    fn field(&self, p: Vec2) -> f32 {
        let out = (self.lo - p).max(p - self.hi).max(Vec2::ZERO).length();
        if out > 30.0 { out } else { poly_field(&self.pts, p) }
    }
}

impl Env {
    pub fn new() -> Env {
        let s = Story::get();
        let road = |used: bool| {
            s.roads.iter().filter(|r| r.used == used).map(|r| (r.width_m * 0.5, story::line(&r.line))).collect()
        };
        Env {
            river: river(),
            used: road(true),
            old: road(false),
            crater: crater(),
            burn: Poly::new(story::line(&s.burn)),
            screen: Poly::new(story::line(&s.screen)),
            cuts: s.cuts.iter().map(|c| Poly::new(story::line(&c.outline))).collect(),
            camp: s.yards.iter().find(|y| y.id == "camp").expect("the camp's yard").clone(),
            shaping: Shaping::new(vetf_map_hullfall::hulls::aprons()),
        }
    }
}

/// The signed distance to a polygon's edge: negative inside.
fn poly_field(poly: &[Vec2], p: Vec2) -> f32 {
    let n = poly.len();
    let mut d = f32::INFINITY;
    let mut inside = false;
    for i in 0..n {
        let (a, b) = (poly[i], poly[(i + n - 1) % n]);
        d = d.min(polyline_dist(&[a, b], p));
        if (a.y > p.y) != (b.y > p.y) && p.x < a.x + (p.y - a.y) * (b.x - a.x) / (b.y - a.y) {
            inside = !inside;
        }
    }
    if inside { -d } else { d }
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
    // the scar: the very cross-section the ground was shaped by, so the paint's edges are the ground's
    let (s, t) = st(p);
    let side = e.shaping.scar_side(p);
    // the scorch along the scar's edges: tongues over the berms and into the grass, long where the Tail and the
    // Ember Field burnt, short by the Furrow, none at the two ends
    if s > -20.0 && s < 600.0 {
        let off = t.abs() - scar_w(s.clamp(0.0, 650.0));
        let heat = (1.0 - 0.75 * smooth(180.0, 520.0, s)) * smooth(-20.0, 10.0, s) * (1.0 - smooth(560.0, 600.0, s));
        let tongue = (noise(p, 27.0, 5.3) - 0.42).max(0.0);
        f[12] = off - heat * (2.0 + 66.0 * tongue);
    }
    if let Some(c) = side {
        let fs = c.out - (c.crest_hw - 0.3);
        // the wall's place, 0 at the floor's edge, 1 at the crest
        let q = c.up_wall() + 0.06 * (n1 - 0.5);
        let ember = (EMBER.0 - s + 6.0 * n1).max(s - EMBER.1 + 6.0 * n1);
        let furrow = (FURROW.0 - s + 8.0 * n1).max(s - (FURROW.1 + 30.0) + 8.0 * n1);
        f[8] = fs.max(ember).max(q - 0.05);
        f[9] = fs.max(furrow).max(q);
        // the topsoil band at the top of the walls: the layer the gouge cut through
        f[10] = fs.max(0.84 - q);
        f[11] = fs;
    }
    // the Burn (STORY_LAYOUT 4): ash under the snags, the Screen the fire missed. Their edges stray from the
    // surveyed outlines exactly as the trees' do (`places::in_patch`): no ruler-straight sides, no sharp corners
    let stray = stray(p);
    // (`places::in_burn`)
    f[13] = (e.burn.field(p) - stray + BURN_SHORT.0).max(stray + BURN_SHORT.1 - e.screen.field(p));
    // the cut blocks' churned ground
    let cut = e.cuts.iter().map(|c| c.field(p)).fold(f32::INFINITY, f32::min);
    f[15] = cut - stray + 2.0 * (n2 - 0.5);
    // the roads in use, the old tracks grassed over (a narrower, plain band)
    let road = |rs: &[(f32, Vec<Vec2>)], k: f32| {
        rs.iter().map(|(hw, pts)| polyline_dist(pts, p) - hw * k).fold(f32::INFINITY, f32::min)
    };
    f[16] = road(&e.used, 1.0) - 0.35 * (n1 - 0.5);
    f[18] = road(&e.old, 0.6);
    // the scar's lips at its two ends: sand thrown up round the first touch and under the Bow
    if side.is_some() {
        let lip = |s0: f32| (p - q(s0, 0.0)).length() - (14.0 + 6.0 * n1);
        f[7] = lip(-18.0).min(lip(668.0)).max(-f[11]);
    }
    // the camp's gravel yard
    f[17] = e.camp.outside(p) + 4.0 * n1 - 2.0;
    // meadow and forest floor
    let n3 = noise(p, 46.0, 1.9);
    // (no dry meadow patches of their own: the singed grass round the burn is the meadow's dry)
    f[19] = n3 - 0.34;
    f[20] = -1.0;
    f
}

fn smooth(a: f32, b: f32, x: f32) -> f32 {
    let k = ((x - a) / (b - a)).clamp(0.0, 1.0);
    k * k * (3.0 - 2.0 * k)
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

fn grid(f: &Heightfield, fields: &dyn Fn(Vec2, f32, f32) -> [f32; N]) -> Grid {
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
            vals.push(fields(p, h, slope));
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

    /// Whether the cells `i0..i1` x `j0..j1` share one paint and lie on the block's two triangles.
    fn flat(&self, i0: usize, j0: usize, i1: usize, j1: usize) -> Option<Paint> {
        let paint = self.cell(i0, j0)?;
        let (a, b, c) = (self.f.sample(i0, j0), self.f.sample(i1, j0), self.f.sample(i0, j1));
        let d = self.f.sample(i1, j1);
        let (di, dj) = ((i1 - i0) as f32, (j1 - j0) as f32);
        for j in j0..=j1 {
            for i in i0..=i1 {
                if i < i1 && j < j1 && self.cell(i, j) != Some(paint) {
                    return None;
                }
                // against the two triangles the block is drawn as (split from (i0, j0) to (i1, j1)), not one plane: a
                // twisted block (a curved wall across the grid) still merges
                // (the rock is a cliff: there one plane, as a twisted block's long triangles cut across steep cells)
                let want = |u: f32, v: f32| {
                    if paint == Paint::Rock {
                        a + (b - a) * u + (c - a) * v
                    } else if u >= v {
                        a + (b - a) * u + (d - b) * v
                    } else {
                        a + (c - a) * v + (d - c) * u
                    }
                };
                let (u, v) = ((i - i0) as f32 / di, (j - j0) as f32 / dj);
                if (self.f.sample(i, j) - want(u, v)).abs() > tol(paint) {
                    return None;
                }
                // and the cell's middle (a block one cell wide has no samples inside it: a cliff's cells are steep)
                if i < i1 && j < j1 {
                    let (x, y) = (i as f32 + 0.5, j as f32 + 0.5);
                    let at = Vec3::new(self.f.origin[0] + x * self.f.cell, 0.0, -(self.f.origin[1] + y * self.f.cell));
                    let (u, v) = ((x - i0 as f32) / di, (y - j0 as f32) / dj);
                    if self.f.height_at(at).is_some_and(|h| (h - want(u, v)).abs() > tol(paint)) {
                        return None;
                    }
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
        // the points on each side: other blocks' corners, and the block's own
        let side = |pts: &mut dyn Iterator<Item = (usize, usize)>| -> Vec<Vec3> {
            pts.filter(|&(i, j)| corners.contains(&(i, j))).map(|(i, j)| self.point(i, j)).collect()
        };
        let low = side(&mut (i0 + 1..i1).map(|i| (i, j0)));
        let right = side(&mut (j0 + 1..j1).map(|j| (i1, j)));
        let high = side(&mut (i0 + 1..i1).map(|i| (i, j1)));
        let left = side(&mut (j0 + 1..j1).map(|j| (i0, j)));
        if low.is_empty() && right.is_empty() && high.is_empty() && left.is_empty() {
            self.quad(m, paint, i0, j0, i1, j1);
            return;
        }
        // each of the block's two triangles (split from (i0, j0) to (i1, j1), as `flat` measured the ground against
        // them) stitched between its two outer sides from the corner they share: every triangle then lies in one of
        // the two, and every point on a side is a corner of it (no T-junctions)
        let (p00, p10, p01, p11) = (self.point(i0, j0), self.point(i1, j0), self.point(i0, j1), self.point(i1, j1));
        let rev = |v: &[Vec3]| v.iter().rev().copied().collect::<Vec<_>>();
        // corner (i1, j0): back along the low side to (i0, j0), up the right side to (i1, j1)
        let mut a = vec![p10];
        a.extend(rev(&low));
        a.push(p00);
        let mut b = vec![p10];
        b.extend(right.iter().copied());
        b.push(p11);
        stitch(m, paint, &a, &b);
        // corner (i0, j1): up the left side's far end to (i0, j0), along the high side to (i1, j1)
        let mut a = vec![p01];
        a.extend(rev(&left));
        a.push(p00);
        let mut b = vec![p01];
        b.extend(high.iter().copied());
        b.push(p11);
        stitch(m, paint, &a, &b);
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

/// Triangles between two chains of points that start at the same corner (`a[0] == b[0]`) and end at the two ends of
/// a block's diagonal: a zip from the corner outward, always stepping along the chain that is behind.
fn stitch(m: &mut ArtMesh, paint: Paint, a: &[Vec3], b: &[Vec3]) {
    let tri = |m: &mut ArtMesh, t: [Vec3; 3]| {
        let n = (t[1] - t[0]).cross(t[2] - t[0]);
        if n.length_squared() > 1e-12 {
            m.poly(paint, &t, if n.z < 0.0 { -n } else { n });
        }
    };
    let (la, lb) = (a.len() - 1, b.len() - 1);
    tri(m, [a[0], a[1], b[1]]);
    let (mut i, mut j) = (1, 1);
    while i < la || j < lb {
        // how far along each chain (0..1)
        let (fa, fb) = (i as f32 / la as f32, j as f32 / lb as f32);
        if j == lb || (i < la && fa <= fb) {
            tri(m, [a[i], a[i + 1], b[j]]);
            i += 1;
        } else {
            tri(m, [a[i], b[j], b[j + 1]]);
            j += 1;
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
    let e = Env::new();
    build_from(&field(), &|p, h, slope| fields(&e, p, h, slope))
}

/// Any height field's ground in chunks, its paints by the regions `fields` gives ([`PAINTS`]).
pub fn build_from(f: &Heightfield, fields: &dyn Fn(Vec2, f32, f32) -> [f32; N]) -> Vec<Chunk> {
    let g = grid(f, fields);
    let ctx = Ctx { f, g: &g };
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
    let drawn: Vec<Chunk> = chunks
        .into_iter()
        .map(|(i, j, blocks)| {
            let mut mesh = ArtMesh::default();
            for b in &blocks {
                ctx.draw(&mut mesh, b, &corners);
            }
            Chunk { i, j, mesh }
        })
        .collect();
    skirts(drawn, f)
}

/// Which ground lies over which where two meet (DIRECTION_LOG 74): the higher one's edge runs out over the lower
/// one, broken and hard. Two of one rank keep their line.
fn rank(paint: Paint) -> i32 {
    match paint {
        Paint::Grass => 6,
        Paint::ForestFloor => 5,
        Paint::MeadowDry => 4,
        Paint::Scorch | Paint::Ash => 3,
        Paint::Topsoil | Paint::ScarEarth | Paint::FurrowEarth | Paint::Sand => 2,
        Paint::Apron => 1,
        _ => 0,
    }
}

/// How far `over`'s edge runs out over `under` (m): nothing onto the cliffs' rock or the crater's glass; a little
/// onto a road; the most where grass meets the forest floor, ash and scorch.
fn skirt_m(over: Paint, under: Paint) -> f32 {
    match (over, under) {
        (_, Paint::Rock | Paint::CraterGlass | Paint::GlassCrack | Paint::Shoal) => 0.0,
        (_, Paint::Sand) => 0.9,
        (_, Paint::Apron) => 1.2,
        (Paint::Grass | Paint::ForestFloor | Paint::MeadowDry, Paint::ForestFloor | Paint::Ash | Paint::Scorch) => 3.0,
        // (the scar's walls are busy enough: the scorch and the ash keep their line on its bare earth)
        (Paint::Scorch | Paint::Ash, Paint::Topsoil | Paint::ScarEarth | Paint::FurrowEarth) => 0.0,
        (Paint::Scorch | Paint::Ash, _) => 2.4,
        _ => 1.8,
    }
}

/// A mesh's triangles with their paints, in design metres.
fn triangles(m: &ArtMesh) -> Vec<(Paint, [Vec3; 3])> {
    let mut out = Vec::new();
    for (paint, p) in &m.parts {
        for t in p.indices.chunks(3) {
            out.push((*paint, [0, 1, 2].map(|k| to_design(Vec3::from_array(p.positions[t[k] as usize])))));
        }
    }
    out
}

/// Adds every chunk's blend skirts (`ArtMesh::blend_ground_by`), then shades the lot by the ground's lie. A chunk's
/// skirts are found with its neighbours' triangles along its sides, so a border that crosses from one chunk to the
/// next keeps its broken edge; each skirt piece is filed with the chunk its ground triangle is in.
fn skirts(mut chunks: Vec<Chunk>, f: &Heightfield) -> Vec<Chunk> {
    let tris: Vec<Vec<(Paint, [Vec3; 3])>> = chunks.iter().map(|c| triangles(&c.mesh)).collect();
    let size = CHUNK as f32 * f.cell;
    let rect = |c: &Chunk| {
        let lo = Vec2::new(f.origin[0] + c.i as f32 * size, f.origin[1] + c.j as f32 * size);
        (lo, lo + Vec2::splat(size))
    };
    let near = 4.0;
    let mut add: Vec<ArtMesh> = Vec::new();
    for c in &chunks {
        let (lo, hi) = rect(c);
        let mut list = Vec::new();
        for (o, ts) in chunks.iter().zip(&tris) {
            if o.i.abs_diff(c.i) > 1 || o.j.abs_diff(c.j) > 1 {
                continue;
            }
            let own = o.i == c.i && o.j == c.j;
            list.extend(ts.iter().filter(|(_, t)| {
                own || t
                    .iter()
                    .any(|p| p.x > lo.x - near && p.x < hi.x + near && p.y > lo.y - near && p.y < hi.y + near)
            }));
        }
        let mut all = ArtMesh::default();
        all.blend_ground_by(&list, rank, skirt_m);
        // only the pieces on this chunk's own ground
        let mut mine = ArtMesh::default();
        for (paint, p) in &all.parts {
            let mut part = Part::default();
            for t in p.indices.chunks(3) {
                let mid = t.iter().map(|&i| to_design(Vec3::from_array(p.positions[i as usize]))).sum::<Vec3>() / 3.0;
                if mid.x < lo.x || mid.x >= hi.x || mid.y < lo.y || mid.y >= hi.y {
                    continue;
                }
                for &i in t {
                    part.indices.push(part.positions.len() as u32);
                    part.positions.push(p.positions[i as usize]);
                    part.normals.push(p.normals[i as usize]);
                    part.weights.push(p.weight(i as usize));
                }
            }
            if !part.indices.is_empty() {
                mine.parts.insert(*paint, part);
            }
        }
        add.push(mine);
    }
    for (c, mine) in chunks.iter_mut().zip(&add) {
        c.mesh.append(mine);
        round(&mut c.mesh, f);
    }
    chunks
}

/// How far either side of a point the ground's lie is measured for its shading (m).
const ROUND_M: f32 = 1.0;

/// The way the ground itself faces at a design point: from the height field either side of it, not from the triangle
/// the point happens to be a corner of.
pub fn facing(f: &Heightfield, p: Vec2) -> Option<Vec3> {
    // (at the field's edge, from the ground inside it)
    let lo = Vec2::new(f.origin[0], f.origin[1]) + Vec2::splat(0.01);
    let hi = lo + Vec2::new((f.nx - 1) as f32, (f.ny - 1) as f32) * f.cell - Vec2::splat(0.02);
    let h = |q: Vec2| f.height_at(Vec3::new(q.x, 0.0, -q.y));
    let (x0, x1) = ((p - Vec2::X * ROUND_M).clamp(lo, hi), (p + Vec2::X * ROUND_M).clamp(lo, hi));
    let (y0, y1) = ((p - Vec2::Y * ROUND_M).clamp(lo, hi), (p + Vec2::Y * ROUND_M).clamp(lo, hi));
    let dx = (h(x1)? - h(x0)?) / (x1.x - x0.x).max(1e-3);
    let dy = (h(y1)? - h(y0)?) / (y1.y - y0.y).max(1e-3);
    Some(Vec3::new(-dx, -dy, 1.0).normalize())
}

/// Shades the drawn ground by the ground's own lie (DIRECTION_LOG 73: no triangle artifacts where the ground
/// steepens). The field is a 1 m grid, every cell split the same way, and flat runs are merged into big pieces: lit
/// triangle by triangle, a slope that runs across the grid (a scar wall, a berm, the crater's rim, a river bank)
/// showed as a sawtooth of light and dark triangles, and the merged pieces as long slivers. With every corner lit by
/// the field's slope at that point, the light's bands follow the ground's contours, and the triangles do not show.
pub fn round(m: &mut ArtMesh, f: &Heightfield) {
    for part in m.parts.values_mut() {
        for (pos, nor) in part.positions.iter().zip(part.normals.iter_mut()) {
            // (Bevy's frame: x east, y up, z south)
            if let Some(n) = facing(f, Vec2::new(pos[0], -pos[2])) {
                *nor = [n.x, n.z, -n.y];
            }
        }
    }
}

/// The river's water: a flat strip over its bed, a little under the gravel bars.
pub fn water(m: &mut ArtMesh) {
    strip(m, &river(), RIVER_HW - 0.3, WATER_Z);
}

/// A flat strip of water along a line.
pub fn strip(m: &mut ArtMesh, r: &[Vec2], hw: f32, z: f32) {
    for w in r.windows(2) {
        let (a, b) = (w[0], w[1]);
        let side = Vec2::new(-(b - a).y, (b - a).x).normalize() * hw;
        // overlap the joints so the bends have no gaps
        let along = (b - a).normalize() * hw;
        let (a, b) = (a - along, b + along);
        let c = [a - side, b - side, b + side, a + side].map(|p| p.extend(z));
        m.poly(Paint::Water, &c, Vec3::Z);
    }
}
