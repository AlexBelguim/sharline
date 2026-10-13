//! The minimap renderer: a stylized top-down picture of a map from its collision (every brush's footprint and the
//! height of its top), its terrain (height and land cover) and its layout (paths, points of interest).
//!
//! Each pixel (supersampled) finds the highest surface over it. Ground surfaces (grass, fields, roads, paving,
//! water) take their flat colour, with hill shading and contour lines on a terrain; a structure's top is a
//! building (taller than [`Style::building_m`] above the ground under it: a lighter fill the taller it is, roofs
//! shaded by their slope, a soft outline and a drop shadow to the south-east), low cover (a darker block) or
//! clutter (left out). Hedges and tree canopies merge into vegetation masses. Outside the playable area the
//! picture is dimmed. Points of interest get a badge (a ring and a dot, the same seen from any side, so it reads
//! on the rotating minimap too).

use super::{Hex, Poi, PoiKind};
use crate::movement::collision::{Brush, BrushKind, Heightfield, Look};
use glam::{Vec2, Vec3};
use serde::{Deserialize, Serialize};

/// The ground surfaces the picture tells apart.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[repr(u8)]
pub enum Ground {
    Grass = 1,
    Field,
    Forest,
    Dirt,
    Gravel,
    Paving,
    Asphalt,
    Water,
    Rock,
}

impl Ground {
    fn from_u8(v: u8) -> Option<Ground> {
        use Ground::*;
        [Grass, Field, Forest, Dirt, Gravel, Paving, Asphalt, Water, Rock].into_iter().find(|g| *g as u8 == v)
    }

    /// The ground a brush's look stands for, if it is ground.
    pub fn of_look(look: Look) -> Option<Ground> {
        match look {
            Look::Ground => Some(Ground::Grass),
            Look::Asphalt => Some(Ground::Asphalt),
            Look::Paving | Look::TeamA | Look::TeamB => Some(Ground::Paving),
            Look::Gravel => Some(Ground::Gravel),
            Look::Water | Look::Ice => Some(Ground::Water),
            // the fjord range: packed snow reads as the light paving, the cliffs as rock
            Look::Snow => Some(Ground::Paving),
            Look::Rock => Some(Ground::Rock),
            _ => None,
        }
    }

    /// The ground an extraction land-cover class stands for (by its name and family in `terrain.json`).
    pub fn of_cover(name: &str, family: &str) -> Ground {
        match name {
            "riverbed" => Ground::Water,
            "road_bed" | "deck" => Ground::Asphalt,
            "pad_concrete" => Ground::Paving,
            // the beds under the finish's path strips (DIRECTION_LOG 40) still draw as their paths
            "pad_gravel" | "gravel_bed" => Ground::Gravel,
            "riprap" => Ground::Rock,
            "forest" => Ground::Forest,
            "wheat" | "maize" | "ploughed" | "fallow" | "stubble" => Ground::Field,
            "dirt" | "site" | "nursery" | "path_bed" | "mud" => Ground::Dirt,
            _ => match family {
                "forest" => Ground::Forest,
                "wheat" | "maize" | "plough" | "stubble" => Ground::Field,
                "soil" | "mud" => Ground::Dirt,
                "rock" => Ground::Rock,
                "pad" => Ground::Paving,
                _ => Ground::Grass,
            },
        }
    }
}

/// One colour per ground surface.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct GroundColors {
    pub grass: Hex,
    pub field: Hex,
    pub forest: Hex,
    pub dirt: Hex,
    pub gravel: Hex,
    pub paving: Hex,
    pub asphalt: Hex,
    pub water: Hex,
    pub rock: Hex,
}

impl GroundColors {
    pub fn get(&self, g: Ground) -> Hex {
        match g {
            Ground::Grass => self.grass,
            Ground::Field => self.field,
            Ground::Forest => self.forest,
            Ground::Dirt => self.dirt,
            Ground::Gravel => self.gravel,
            Ground::Paving => self.paving,
            Ground::Asphalt => self.asphalt,
            Ground::Water => self.water,
            Ground::Rock => self.rock,
        }
    }
}

/// How the images are drawn (`minimap.ron` `style`). Colours are sRGB; px are the final image's pixels.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Style {
    /// Each final pixel is the average of `supersample` x `supersample` samples (smooth edges).
    pub supersample: u32,
    /// Where there is nothing at all.
    pub background: Hex,
    pub ground: GroundColors,
    /// A structure's top this far above the ground under it is low cover; from `building_m` it is a building.
    pub cover_m: f32,
    pub building_m: f32,
    pub cover: Hex,
    /// Building fill from `building_m` up (low) to `building_high_m` and over (high).
    pub building_low: Hex,
    pub building_high: Hex,
    pub building_high_m: f32,
    /// Sloped roofs: how much their slope shades them (0: flat colour).
    pub roof_shade: f32,
    /// A flat structure at ground level (a deck over a basement, a slab, a kerb).
    pub deck: Hex,
    /// The soft line around buildings (its alpha is its strength) and its width.
    pub building_outline: Hex,
    pub outline_px: f32,
    /// The drop shadow buildings cast to the south-east: its colour (alpha = strength) and its length in metres.
    pub shadow: Hex,
    pub shadow_m: f32,
    /// Hedges and tree canopies, and the lighter line inside their edge. Canopies closer than
    /// `vegetation_close_m` merge into one mass (over grass, fields and dirt; never over a road or water).
    pub vegetation: Hex,
    pub vegetation_rim: Hex,
    pub vegetation_close_m: f32,
    /// The bank line inside water, and the edge line of asphalt roads.
    pub water_edge: Hex,
    pub road_edge: Hex,
    /// Terrain relief: hill shading strength (0: none) and its vertical exaggeration.
    pub hillshade: f32,
    pub relief: f32,
    /// Contour lines on a terrain every `contour_m` metres (0: none), in `contour` (alpha = strength).
    pub contour_m: f32,
    pub contour: Hex,
    /// Ground higher than the map's usual ground level is lighter, lower darker: by up to `elevation_tint` at
    /// `elevation_m` above or below (berms, embankments, cuttings, a river bed).
    pub elevation_tint: f32,
    pub elevation_m: f32,
    /// Where the ground steps by more than `ledge_m` (a berm's or a platform's edge), a line in `ledge`.
    pub ledge_m: f32,
    pub ledge: Hex,
    /// The size (m) of the cells the local ground level is measured over: a structure counts from it, not from the
    /// surface right under it (a deck over a basement is at ground level, not a building).
    pub ground_cell_m: f32,
    /// Outside the playable area the picture is darkened by this share, and the area's edge is a dashed line.
    pub outside_dim: f32,
    pub bounds_line: Hex,
    /// Points of interest: badge radius (px) and colours (a hot zone, any other place).
    pub poi_px: f32,
    pub poi: Hex,
    pub poi_hot: Hex,
    /// A faint per-pixel grain (0: none), so large flat areas do not look like a vector drawing.
    pub grain: f32,
}

/// A path drawn onto the ground (a track the collision does not show): world (x, z) points, its width and surface.
#[derive(Debug, Clone, PartialEq)]
pub struct Path {
    pub points: Vec<Vec2>,
    pub width_m: f32,
    pub ground: Ground,
}

/// A terrain under the map: its heights and what covers each spot.
pub struct Terrain<'a> {
    pub height: &'a Heightfield,
    /// The ground at a world point (x, z), if the terrain has a cover there.
    pub cover: Box<dyn Fn(Vec2) -> Option<Ground> + 'a>,
}

/// Everything the picture is drawn from.
pub struct Scene<'a> {
    pub brushes: &'a [Brush],
    pub terrain: Option<Terrain<'a>>,
    /// Tree canopies without collision: world (x, z), radius.
    pub canopies: Vec<(Vec2, f32)>,
    pub paths: Vec<Path>,
    /// The playable area, Bevy (x, z) min and max.
    pub playable: [f32; 4],
    pub pois: Vec<Poi>,
}

/// An RGBA8 picture, row 0 at the top (north).
#[derive(Debug, Clone, PartialEq)]
pub struct Picture {
    pub width: u32,
    pub height: u32,
    pub rgba: Vec<u8>,
}

impl Picture {
    pub fn pixel(&self, x: u32, y: u32) -> [u8; 4] {
        let i = ((y * self.width + x) * 4) as usize;
        [self.rgba[i], self.rgba[i + 1], self.rgba[i + 2], self.rgba[i + 3]]
    }
}

/// The image size for a world rectangle at `px_per_m` (at least 1 x 1).
pub fn image_size(min: Vec2, max: Vec2, px_per_m: f32) -> [u32; 2] {
    let e = (max - min) * px_per_m;
    [(e.x.round() as u32).max(1), (e.y.round() as u32).max(1)]
}

/// The vertical span `(lo, hi)` of a convex brush along the vertical line through (x, z), if the line meets it.
pub fn column(b: &Brush, x: f32, z: f32) -> Option<(f32, f32)> {
    if x < b.min.x || x > b.max.x || z < b.min.z || z > b.max.z {
        return None;
    }
    let (mut lo, mut hi) = (b.min.y, b.max.y);
    for p in &b.planes {
        let a = p.normal.y;
        let rest = p.dist - p.normal.x * x - p.normal.z * z;
        if a.abs() < 1e-6 {
            if rest < -1e-4 {
                return None;
            }
        } else if a > 0.0 {
            hi = hi.min(rest / a);
        } else {
            lo = lo.max(rest / a);
        }
        if lo > hi + 1e-4 {
            return None;
        }
    }
    Some((lo, hi))
}

const NONE: u8 = 0;
const GROUND: u8 = 1;
const STRUCTURE: u8 = 2;
const VEGETATION: u8 = 3;

/// What a brush is on the map.
enum Kind {
    Ground(Ground),
    Structure,
    Vegetation,
}

fn kind_of(b: &Brush) -> Option<Kind> {
    if b.kind == BrushKind::PlayerClip || b.look == Look::Invisible {
        return None;
    }
    if b.look == Look::Hedge {
        return Some(Kind::Vegetation);
    }
    Some(Ground::of_look(b.look).map_or(Kind::Structure, Kind::Ground))
}

/// The supersampled layers: per sample the top surface's height and class, and the ground under it.
struct Layers {
    w: usize,
    h: usize,
    top: Vec<f32>,
    class: Vec<u8>,
    ground_h: Vec<f32>,
    ground: Vec<u8>,
}

/// Draws `scene` over the world rectangle `min..max` (Bevy x, z; north-west to south-east) at `size` pixels.
pub fn render(scene: &Scene, style: &Style, min: Vec2, max: Vec2, size: [u32; 2]) -> Picture {
    let s = style.supersample.clamp(1, 4) as usize;
    let (w, h) = (size[0] as usize * s, size[1] as usize * s);
    let step = (max - min) / Vec2::new(w as f32, h as f32);
    let at = |i: usize, j: usize| min + Vec2::new((i as f32 + 0.5) * step.x, (j as f32 + 0.5) * step.y);
    let n = w * h;
    let mut l = Layers {
        w,
        h,
        top: vec![f32::NEG_INFINITY; n],
        class: vec![NONE; n],
        ground_h: vec![f32::NEG_INFINITY; n],
        ground: vec![0; n],
    };

    // 1. the terrain: its height and cover everywhere it reaches
    if let Some(t) = &scene.terrain {
        for j in 0..h {
            for i in 0..w {
                let p = at(i, j);
                let Some(height) = t.height.height_at(Vec3::new(p.x, 0.0, p.y)) else { continue };
                let k = j * w + i;
                let g = (t.cover)(p).unwrap_or(Ground::Grass);
                l.top[k] = height;
                l.ground_h[k] = height;
                l.class[k] = GROUND;
                l.ground[k] = g as u8;
            }
        }
    }
    // 2. paths painted on whatever ground is there
    for path in &scene.paths {
        let r = path.width_m * 0.5;
        for seg in path.points.windows(2) {
            let (a, b) = (seg[0], seg[1]);
            let lo = a.min(b) - Vec2::splat(r);
            let hi = a.max(b) + Vec2::splat(r);
            let (i0, j0, i1, j1) = pixel_box(lo, hi, min, step, w, h);
            for j in j0..j1 {
                for i in i0..i1 {
                    let p = at(i, j);
                    let ab = b - a;
                    let t = ((p - a).dot(ab) / ab.length_squared().max(1e-6)).clamp(0.0, 1.0);
                    if p.distance(a + ab * t) <= r {
                        let k = j * w + i;
                        if l.class[k] == GROUND && l.ground[k] != Ground::Water as u8 {
                            l.ground[k] = path.ground as u8;
                        }
                    }
                }
            }
        }
    }
    // 3. every brush: the highest top wins
    for b in scene.brushes {
        let Some(kind) = kind_of(b) else { continue };
        let (i0, j0, i1, j1) = pixel_box(Vec2::new(b.min.x, b.min.z), Vec2::new(b.max.x, b.max.z), min, step, w, h);
        for j in j0..j1 {
            for i in i0..i1 {
                let p = at(i, j);
                let Some((_, top)) = column(b, p.x, p.y) else { continue };
                let k = j * w + i;
                match kind {
                    Kind::Ground(g) => {
                        if top > l.ground_h[k] {
                            l.ground_h[k] = top;
                            l.ground[k] = g as u8;
                        }
                        if top >= l.top[k] - 0.02 {
                            l.top[k] = top;
                            l.class[k] = GROUND;
                        }
                    }
                    Kind::Structure | Kind::Vegetation => {
                        if top > l.top[k] + 0.02 {
                            l.top[k] = top;
                            l.class[k] = if matches!(kind, Kind::Vegetation) { VEGETATION } else { STRUCTURE };
                        }
                    }
                }
            }
        }
    }
    // 4. canopies without collision, a little above the ground under them
    for (c, r) in &scene.canopies {
        let (i0, j0, i1, j1) = pixel_box(*c - Vec2::splat(*r), *c + Vec2::splat(*r), min, step, w, h);
        for j in j0..j1 {
            for i in i0..i1 {
                let k = j * w + i;
                if at(i, j).distance(*c) <= *r && l.class[k] != STRUCTURE {
                    l.top[k] = l.ground_h[k].max(l.top[k]) + 4.0;
                    l.class[k] = VEGETATION;
                }
            }
        }
    }
    shade(&l, scene, style, min, step, size, s)
}

/// The sample rectangle (i0, j0, i1, j1; end exclusive) covering world `lo..hi`.
fn pixel_box(lo: Vec2, hi: Vec2, min: Vec2, step: Vec2, w: usize, h: usize) -> (usize, usize, usize, usize) {
    let a = ((lo - min) / step).floor();
    let b = ((hi - min) / step).ceil();
    let c = |v: f32, n: usize| (v.max(0.0) as usize).min(n);
    (c(a.x, w), c(a.y, h), c(b.x, w), c(b.y, h))
}

/// A mask grown by `r` samples (a square neighbourhood), in two running-count passes.
fn dilate(mask: &[bool], w: usize, h: usize, r: usize) -> Vec<bool> {
    if r == 0 {
        return mask.to_vec();
    }
    let mut rows = vec![false; w * h];
    for j in 0..h {
        let row = &mask[j * w..(j + 1) * w];
        let mut count = row[..r.min(w)].iter().filter(|v| **v).count();
        for i in 0..w {
            if i + r < w && row[i + r] {
                count += 1;
            }
            if i > r && row[i - r - 1] {
                count -= 1;
            }
            rows[j * w + i] = count > 0;
        }
    }
    let mut out = vec![false; w * h];
    for i in 0..w {
        let mut count = (0..r.min(h)).filter(|j| rows[j * w + i]).count();
        for j in 0..h {
            if j + r < h && rows[(j + r) * w + i] {
                count += 1;
            }
            if j > r && rows[(j - r - 1) * w + i] {
                count -= 1;
            }
            out[j * w + i] = count > 0;
        }
    }
    out
}

/// The samples of `mask` within `r` of its edge (inside).
fn inner_edge(mask: &[bool], w: usize, h: usize, r: usize) -> Vec<bool> {
    let inv: Vec<bool> = mask.iter().map(|v| !v).collect();
    let grown = dilate(&inv, w, h, r);
    mask.iter().zip(grown).map(|(m, g)| *m && g).collect()
}

/// Averages `v` over a (2r + 1) square window (outside counts as 0), in two running-sum passes.
fn box_blur(v: &mut [f32], w: usize, h: usize, r: usize) {
    let norm = 1.0 / (2 * r + 1) as f32;
    let mut line = vec![0.0f32; w.max(h)];
    for j in 0..h {
        let row = &mut v[j * w..(j + 1) * w];
        let mut sum: f32 = row[..r.min(w)].iter().sum();
        for i in 0..w {
            if i + r < w {
                sum += row[i + r];
            }
            if i > r {
                sum -= row[i - r - 1];
            }
            line[i] = sum * norm;
        }
        row.copy_from_slice(&line[..w]);
    }
    for i in 0..w {
        let mut sum: f32 = (0..r.min(h)).map(|j| v[j * w + i]).sum();
        for j in 0..h {
            if j + r < h {
                sum += v[(j + r) * w + i];
            }
            if j > r {
                sum -= v[(j - r - 1) * w + i];
            }
            line[j] = sum * norm;
        }
        for j in 0..h {
            v[j * w + i] = line[j];
        }
    }
}

/// The local ground level on a grid of `cell` x `cell` samples: the median height of the ground samples in each
/// cell; a cell without any (under a big roof or a deck) takes its neighbours'. Returns the grid, its width and
/// height, and the median over the whole map.
fn ground_level(l: &Layers, cell: usize) -> (Vec<f32>, usize, usize, f32) {
    let cell = cell.max(1);
    let (cw, ch) = (l.w.div_ceil(cell), l.h.div_ceil(cell));
    let mut vals: Vec<Vec<f32>> = vec![Vec::new(); cw * ch];
    let stride = (cell / 4).max(1);
    for j in (0..l.h).step_by(stride) {
        for i in (0..l.w).step_by(stride) {
            let k = j * l.w + i;
            if l.class[k] == GROUND && l.top[k].is_finite() {
                vals[(j / cell) * cw + i / cell].push(l.top[k]);
            }
        }
    }
    let median = |v: &mut Vec<f32>| {
        let m = v.len() / 2;
        v.select_nth_unstable_by(m, f32::total_cmp);
        v[m]
    };
    let mut all: Vec<f32> = Vec::new();
    let mut grid: Vec<Option<f32>> = vals
        .into_iter()
        .map(|mut v| {
            if v.is_empty() {
                None
            } else {
                let m = median(&mut v);
                all.push(m);
                Some(m)
            }
        })
        .collect();
    let base = if all.is_empty() { 0.0 } else { median(&mut all) };
    // fill the cells without ground from their neighbours, ring by ring
    loop {
        let before = grid.clone();
        let mut changed = false;
        for cj in 0..ch {
            for ci in 0..cw {
                if before[cj * cw + ci].is_some() {
                    continue;
                }
                let (mut sum, mut n) = (0.0, 0);
                for (dx, dy) in [(-1, 0), (1, 0), (0, -1), (0, 1), (-1, -1), (1, 1), (-1, 1), (1, -1)] {
                    let (x, y) = (ci as isize + dx, cj as isize + dy);
                    if x >= 0
                        && y >= 0
                        && (x as usize) < cw
                        && (y as usize) < ch
                        && let Some(v) = before[y as usize * cw + x as usize]
                    {
                        sum += v;
                        n += 1;
                    }
                }
                if n > 0 {
                    grid[cj * cw + ci] = Some(sum / n as f32);
                    changed = true;
                }
            }
        }
        if !changed {
            break;
        }
    }
    (grid.into_iter().map(|v| v.unwrap_or(base)).collect(), cw, ch, base)
}

/// The ground level at sample (i, j), between the cell centres.
fn level_at(grid: &[f32], cw: usize, ch: usize, cell: usize, i: usize, j: usize) -> f32 {
    let f = |v: usize, n: usize| -> (usize, usize, f32) {
        let x = (v as f32 + 0.5) / cell as f32 - 0.5;
        let a = x.floor().clamp(0.0, (n - 1) as f32);
        let b = (a + 1.0).min((n - 1) as f32);
        (a as usize, b as usize, (x - a).clamp(0.0, 1.0))
    };
    let (x0, x1, tx) = f(i, cw);
    let (y0, y1, ty) = f(j, ch);
    let top = grid[y0 * cw + x0] * (1.0 - tx) + grid[y0 * cw + x1] * tx;
    let bottom = grid[y1 * cw + x0] * (1.0 - tx) + grid[y1 * cw + x1] * tx;
    top * (1.0 - ty) + bottom * ty
}

fn lin(c: Hex) -> Vec3 {
    Vec3::from_array(c.rgb_f32())
}

fn mix(a: Vec3, b: Vec3, t: f32) -> Vec3 {
    a + (b - a) * t.clamp(0.0, 1.0)
}

/// A cheap repeatable hash of a sample position, 0..1.
fn hash(i: usize, j: usize) -> f32 {
    let mut x = (i as u32).wrapping_mul(0x9E37_79B1) ^ (j as u32).wrapping_mul(0x85EB_CA77);
    x ^= x >> 15;
    x = x.wrapping_mul(0x2C1B_3C6D);
    x ^= x >> 12;
    (x & 0xFFFF) as f32 / 65535.0
}

/// The light for hill shading: from the north-west, 45 degrees up (Bevy: -x, +y, -z).
fn light() -> Vec3 {
    Vec3::new(-1.0, std::f32::consts::SQRT_2, -1.0).normalize()
}

/// How lit a surface with height gradient (dh/dx, dh/dz) is, 1 on the flat.
fn lit(dx: f32, dz: f32) -> f32 {
    let n = Vec3::new(-dx, 1.0, -dz).normalize();
    n.dot(light()) / Vec3::Y.dot(light())
}

#[allow(clippy::too_many_arguments)]
fn shade(l: &Layers, scene: &Scene, style: &Style, min: Vec2, step: Vec2, size: [u32; 2], s: usize) -> Picture {
    let (w, h) = (l.w, l.h);
    let n = w * h;
    let px_m = step.x * s as f32; // metres per final pixel
    // How far each structure's top stands above the local ground level.
    let cell = ((style.ground_cell_m / step.x).round() as usize).max(4);
    let (grid, cw, ch, base) = ground_level(l, cell);
    let mut above = vec![0.0f32; n];
    for j in 0..h {
        for i in 0..w {
            let k = j * w + i;
            if l.class[k] == STRUCTURE {
                above[k] = l.top[k] - level_at(&grid, cw, ch, cell, i, j);
            }
        }
    }
    let building: Vec<bool> = (0..n).map(|k| l.class[k] == STRUCTURE && above[k] >= style.building_m).collect();
    // Canopies close together merge into one mass, over soft ground only.
    let canopy: Vec<bool> = (0..n).map(|k| l.class[k] == VEGETATION).collect();
    let close_r = (style.vegetation_close_m / step.x).round() as usize;
    let soft_ground = |k: usize| {
        l.class[k] == GROUND
            && matches!(
                Ground::from_u8(l.ground[k]),
                Some(Ground::Grass | Ground::Field | Ground::Forest | Ground::Dirt)
            )
    };
    let vegetation: Vec<bool> = if close_r > 0 {
        // a soft density of canopy (blurred twice: round, smooth masses), its outer reach filled in
        let mut density: Vec<f32> = canopy.iter().map(|v| if *v { 1.0 } else { 0.0 }).collect();
        let r = (close_r / 2).max(1);
        box_blur(&mut density, w, h, r);
        box_blur(&mut density, w, h, r);
        // a forest's floor is part of its mass too
        let forest = |k: usize| l.class[k] == GROUND && l.ground[k] == Ground::Forest as u8;
        (0..n).map(|k| canopy[k] || forest(k) || (density[k] >= 0.3 && soft_ground(k))).collect()
    } else {
        canopy
    };
    // Steps in the ground (a berm's or a platform's edge).
    let mut ledge = vec![false; n];
    if style.ledge_m > 0.0 {
        for j in 0..h {
            for i in 0..w {
                let k = j * w + i;
                if l.class[k] != GROUND {
                    continue;
                }
                let step_to = |o: usize| l.class[o] == GROUND && (l.top[o] - l.top[k]).abs() > style.ledge_m;
                if (i + 1 < w && step_to(k + 1)) || (j + 1 < h && step_to(k + w)) {
                    ledge[k] = true;
                }
            }
        }
        ledge = dilate(&ledge, w, h, s / 2);
    }
    let water: Vec<bool> = (0..n).map(|k| l.class[k] == GROUND && l.ground[k] == Ground::Water as u8).collect();
    let asphalt: Vec<bool> = (0..n).map(|k| l.class[k] == GROUND && l.ground[k] == Ground::Asphalt as u8).collect();
    let outline_r = ((style.outline_px * s as f32).round() as usize).max(1);
    let building_edge = inner_edge(&building, w, h, outline_r);
    let veg_edge = inner_edge(&vegetation, w, h, (1.5 * s as f32).round() as usize);
    let water_edge = inner_edge(&water, w, h, s.max(1));
    let road_edge = inner_edge(&asphalt, w, h, (0.75 * s as f32).round().max(1.0) as usize);
    // The drop shadow: buildings moved south-east by shadow_m, softened.
    let shift = ((style.shadow_m / step.x).round() as isize, (style.shadow_m / step.y).round() as isize);
    let mut cast = vec![false; n];
    for j in 0..h {
        for i in 0..w {
            let (si, sj) = (i as isize - shift.0, j as isize - shift.1);
            if si >= 0 && sj >= 0 && (si as usize) < w && (sj as usize) < h {
                cast[j * w + i] = building[sj as usize * w + si as usize];
            }
        }
    }
    let soft = dilate(&cast, w, h, s);

    let ground_col = |g: u8| Ground::from_u8(g).map_or(lin(style.background), |g| lin(style.ground.get(g)));
    let has_terrain = scene.terrain.is_some();
    let grad = |v: &[f32], k: usize, i: usize, j: usize, same: &dyn Fn(usize) -> bool| -> (f32, f32) {
        let pick = |a: Option<usize>, b: Option<usize>, d: f32| -> f32 {
            match (a.filter(|x| same(*x)), b.filter(|x| same(*x))) {
                (Some(a), Some(b)) => (v[b] - v[a]) / (2.0 * d),
                (Some(a), None) => (v[k] - v[a]) / d,
                (None, Some(b)) => (v[b] - v[k]) / d,
                _ => 0.0,
            }
        };
        let xa = (i > 0).then(|| k - 1);
        let xb = (i + 1 < w).then(|| k + 1);
        let za = (j > 0).then(|| k - w);
        let zb = (j + 1 < h).then(|| k + w);
        (pick(xa, xb, step.x), pick(za, zb, step.y))
    };

    let (fw, fh) = (size[0] as usize, size[1] as usize);
    let mut acc = vec![Vec3::ZERO; fw * fh];
    let outside = |p: Vec2| {
        let r = scene.playable;
        p.x < r[0] || p.x > r[2] || p.y < r[1] || p.y > r[3]
    };
    for j in 0..h {
        for i in 0..w {
            let k = j * w + i;
            let p = min + Vec2::new((i as f32 + 0.5) * step.x, (j as f32 + 0.5) * step.y);
            let mut c = match l.class[k] {
                GROUND if vegetation[k] => {
                    // a gap between canopies, filled in: the mass's colour, a shade darker
                    let mut c = lin(style.vegetation) * 0.9;
                    if veg_edge[k] {
                        c = mix(c, lin(style.vegetation_rim), style.vegetation_rim.alpha());
                    }
                    c
                }
                GROUND => {
                    let mut c = ground_col(l.ground[k]);
                    if style.elevation_tint > 0.0 && l.ground[k] != Ground::Water as u8 {
                        let t = ((l.top[k] - base) / style.elevation_m.max(0.1)).clamp(-1.0, 1.0);
                        c *= 1.0 + style.elevation_tint * t;
                    }
                    if ledge[k] {
                        c = mix(c, lin(style.ledge), style.ledge.alpha());
                    }
                    if has_terrain && style.hillshade > 0.0 {
                        let (dx, dz) =
                            grad(&l.ground_h, k, i, j, &|x| l.class[x] == GROUND || l.ground_h[x].is_finite());
                        let s = lit(dx * style.relief, dz * style.relief);
                        c *= 1.0 + style.hillshade * (s - 1.0);
                    }
                    if road_edge[k] {
                        c = mix(c, lin(style.road_edge), style.road_edge.alpha());
                    }
                    if water_edge[k] {
                        c = mix(c, lin(style.water_edge), style.water_edge.alpha());
                    }
                    c
                }
                STRUCTURE => {
                    let above = above[k];
                    if building[k] {
                        let t = (above - style.building_m) / (style.building_high_m - style.building_m).max(0.1);
                        let mut c = mix(lin(style.building_low), lin(style.building_high), t);
                        if style.roof_shade > 0.0 {
                            let (dx, dz) = grad(&l.top, k, i, j, &|x| building[x]);
                            let s = lit(dx.clamp(-3.0, 3.0), dz.clamp(-3.0, 3.0));
                            c *= 1.0 + style.roof_shade * (s - 1.0);
                        }
                        if building_edge[k] {
                            c = mix(c, lin(style.building_outline), style.building_outline.alpha());
                        }
                        c
                    } else if above >= style.cover_m {
                        lin(style.cover)
                    } else {
                        lin(style.deck)
                    }
                }
                VEGETATION => {
                    let lift = ((l.top[k] - l.ground_h[k].max(-100.0)) / 15.0).clamp(0.0, 1.0);
                    let mut c = lin(style.vegetation) * (0.92 + 0.16 * lift);
                    if veg_edge[k] {
                        c = mix(c, lin(style.vegetation_rim), style.vegetation_rim.alpha());
                    }
                    c
                }
                _ => lin(style.background),
            };
            // contour lines on the terrain
            if has_terrain && style.contour_m > 0.0 && l.class[k] == GROUND && l.ground[k] != Ground::Water as u8 {
                let band = |x: usize| (l.ground_h[x] / style.contour_m).floor();
                let me = band(k);
                let edge = (i + 1 < w && l.ground_h[k + 1].is_finite() && band(k + 1) != me)
                    || (j + 1 < h && l.ground_h[k + w].is_finite() && band(k + w) != me);
                if edge {
                    c = mix(c, lin(style.contour), style.contour.alpha());
                }
            }
            // the buildings' shadow on what is not a building
            if !building[k] && (cast[k] || soft[k]) {
                let a = style.shadow.alpha() * if cast[k] { 1.0 } else { 0.5 };
                c = mix(c, lin(style.shadow), a);
            }
            if style.grain > 0.0 {
                c *= 1.0 + style.grain * (hash(i, j) - 0.5);
            }
            if outside(p) {
                c *= 1.0 - style.outside_dim;
            }
            acc[(j / s) * fw + i / s] += c;
        }
    }

    let norm = 1.0 / (s * s) as f32;
    let mut out = vec![0u8; fw * fh * 4];
    for (k, c) in acc.iter().enumerate() {
        let c = *c * norm;
        out[k * 4] = to_u8(c.x);
        out[k * 4 + 1] = to_u8(c.y);
        out[k * 4 + 2] = to_u8(c.z);
        out[k * 4 + 3] = 255;
    }
    let mut pic = Picture { width: size[0], height: size[1], rgba: out };
    let to_px = |p: Vec2| (p - min) / px_m;
    dashed_rect(
        &mut pic,
        to_px(Vec2::new(scene.playable[0], scene.playable[1])),
        to_px(Vec2::new(scene.playable[2], scene.playable[3])),
        style.bounds_line,
    );
    for poi in &scene.pois {
        let colour = if poi.kind == PoiKind::Hot { style.poi_hot } else { style.poi };
        let r = match poi.kind {
            PoiKind::Hot => style.poi_px * 1.25,
            PoiKind::Minor => style.poi_px * 0.8,
            _ => style.poi_px,
        };
        badge(&mut pic, to_px(Vec2::from_array(poi.at)), r, colour, style.background);
    }
    pic
}

fn to_u8(v: f32) -> u8 {
    (v.clamp(0.0, 1.0) * 255.0 + 0.5) as u8
}

/// Blends `c` (alpha `a`) into pixel (x, y).
fn blend(pic: &mut Picture, x: i64, y: i64, c: Vec3, a: f32) {
    if x < 0 || y < 0 || x >= pic.width as i64 || y >= pic.height as i64 || a <= 0.0 {
        return;
    }
    let i = ((y as u32 * pic.width + x as u32) * 4) as usize;
    for (ch, v) in [c.x, c.y, c.z].into_iter().enumerate() {
        let old = pic.rgba[i + ch] as f32 / 255.0;
        pic.rgba[i + ch] = to_u8(old + (v - old) * a.clamp(0.0, 1.0));
    }
}

/// The playable area's edge: a 1 px dashed line (6 on, 4 off).
fn dashed_rect(pic: &mut Picture, a: Vec2, b: Vec2, c: Hex) {
    let (x0, y0, x1, y1) = (a.x.round() as i64, a.y.round() as i64, b.x.round() as i64, b.y.round() as i64);
    let col = lin(c);
    for x in x0..=x1 {
        if (x - x0) % 10 < 6 {
            blend(pic, x, y0, col, c.alpha());
            blend(pic, x, y1, col, c.alpha());
        }
    }
    for y in y0..=y1 {
        if (y - y0) % 10 < 6 {
            blend(pic, x0, y, col, c.alpha());
            blend(pic, x1, y, col, c.alpha());
        }
    }
}

/// A point-of-interest badge: a dark disc with a ring and a centre dot, anti-aliased.
fn badge(pic: &mut Picture, at: Vec2, r: f32, c: Hex, dark: Hex) {
    let (col, bg) = (lin(c), lin(dark));
    let ext = (r + 2.0).ceil() as i64;
    let (cx, cy) = (at.x.floor() as i64, at.y.floor() as i64);
    for y in cy - ext..=cy + ext {
        for x in cx - ext..=cx + ext {
            let d = Vec2::new(x as f32 + 0.5, y as f32 + 0.5).distance(at);
            let cover = |edge: f32| (edge - d + 0.5).clamp(0.0, 1.0);
            // the disc, then the ring (its outer 1.6 px), then the dot
            blend(pic, x, y, bg, 0.72 * cover(r));
            let ring = cover(r) * (1.0 - cover(r - 1.6));
            blend(pic, x, y, col, ring);
            blend(pic, x, y, col, cover(r * 0.34));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::movement::collision::Brush;

    fn style() -> Style {
        crate::minimap::MinimapData::embedded().style
    }

    #[test]
    fn a_column_through_a_box_and_a_ramp() {
        let b = Brush::cuboid(Vec3::new(0.0, 0.0, 0.0), Vec3::new(2.0, 3.0, 2.0), BrushKind::Solid);
        assert_eq!(column(&b, 1.0, 1.0), Some((0.0, 3.0)));
        assert_eq!(column(&b, 3.0, 1.0), None);
        let r = Brush::ramp(Vec3::ZERO, Vec3::new(4.0, 2.0, 4.0), Vec3::X, BrushKind::Solid);
        let (_, top) = column(&r, 1.0, 2.0).unwrap();
        assert!((top - 0.5).abs() < 1e-3, "{top}");
        let (_, top) = column(&r, 3.0, 2.0).unwrap();
        assert!((top - 1.5).abs() < 1e-3, "{top}");
    }

    #[test]
    fn dilate_grows_a_point_into_a_square() {
        let (w, h) = (7, 7);
        let mut m = vec![false; w * h];
        m[3 * w + 3] = true;
        let d = dilate(&m, w, h, 2);
        let count = d.iter().filter(|v| **v).count();
        assert_eq!(count, 25);
        assert!(d[w + 1] && !d[0] && !d[6 * w + 6]);
        let e = inner_edge(&d, w, h, 1);
        assert_eq!(e.iter().filter(|v| **v).count(), 16, "the ring around a 5 x 5 square");
    }

    #[test]
    fn a_building_on_a_lawn_draws_lighter_than_the_lawn_with_its_shadow_to_the_south_east() {
        let st = style();
        let lawn = Brush::cuboid(Vec3::new(-20.0, -1.0, -20.0), Vec3::new(20.0, 0.0, 20.0), BrushKind::Solid)
            .with_look(Look::Ground);
        let house =
            Brush::cuboid(Vec3::new(-4.0, 0.0, -4.0), Vec3::new(4.0, 6.0, 4.0), BrushKind::Solid).with_look(Look::Wall);
        let clip = Brush::cuboid(Vec3::new(-20.0, 0.0, -20.0), Vec3::new(20.0, 9.0, -18.0), BrushKind::PlayerClip);
        let brushes = [lawn, house, clip];
        let scene = Scene {
            brushes: &brushes,
            terrain: None,
            canopies: vec![],
            paths: vec![],
            playable: [-20.0, -20.0, 20.0, 20.0],
            pois: vec![],
        };
        let (min, max) = (Vec2::splat(-20.0), Vec2::splat(20.0));
        let pic = render(&scene, &st, min, max, image_size(min, max, 2.0));
        assert_eq!((pic.width, pic.height), (80, 80));
        let luma = |p: [u8; 4]| p[0] as u32 + p[1] as u32 + p[2] as u32;
        let roof = luma(pic.pixel(40, 40));
        let lawn_far = luma(pic.pixel(10, 70));
        assert!(roof > lawn_far, "roof {roof} vs lawn {lawn_far}");
        // the shadow falls south-east of the house (right and down), not north-west
        let se = luma(pic.pixel(50, 50));
        let nw = luma(pic.pixel(29, 29));
        assert!(se < nw, "south-east {se} vs north-west {nw}");
        // the clip is invisible: the lawn under it looks like the lawn elsewhere (outside the shadow)
        let under_clip = luma(pic.pixel(70, 2));
        assert!(under_clip.abs_diff(luma(pic.pixel(70, 30))) < 30);
    }

    #[test]
    fn outside_the_playable_area_is_dimmed() {
        let st = style();
        let lawn = Brush::cuboid(Vec3::new(-20.0, -1.0, -20.0), Vec3::new(20.0, 0.0, 20.0), BrushKind::Solid)
            .with_look(Look::Ground);
        let brushes = [lawn];
        let scene = Scene {
            brushes: &brushes,
            terrain: None,
            canopies: vec![],
            paths: vec![],
            playable: [-10.0, -10.0, 10.0, 10.0],
            pois: vec![],
        };
        let (min, max) = (Vec2::splat(-20.0), Vec2::splat(20.0));
        let pic = render(&scene, &st, min, max, [40, 40]);
        let luma = |p: [u8; 4]| p[0] as u32 + p[1] as u32 + p[2] as u32;
        assert!(luma(pic.pixel(2, 20)) < luma(pic.pixel(20, 20)));
    }

    #[test]
    fn cover_classes_map_to_ground() {
        assert_eq!(Ground::of_cover("riverbed", "soil"), Ground::Water);
        assert_eq!(Ground::of_cover("road_bed", "pad"), Ground::Asphalt);
        assert_eq!(Ground::of_cover("forest", "forest"), Ground::Forest);
        assert_eq!(Ground::of_cover("wheat", "wheat"), Ground::Field);
        assert_eq!(Ground::of_cover("meadow", "grass"), Ground::Grass);
        assert_eq!(Ground::of_cover("something_new", "soil"), Ground::Dirt);
    }
}
