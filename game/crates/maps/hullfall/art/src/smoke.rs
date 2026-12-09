//! The Ember Field's fire smoke (DIRECTION_LOG 73): each fire sends up a column that leaves the fire narrow and fast,
//! bends away from the wind, spreads to several times its foot's width, and breaks up at its top into shreds that
//! drift off downwind, each smaller and further from the last, until they are gone. A column is one skin billowed
//! into lobes with sharp creases between them, streaked at its foot and round above; the shreds are separate lumps
//! born inside its top. All of it is opaque: nothing is see-through, so nothing reads as glass. Soot darkens only the
//! foot. It is lit in two or three cel tones, the shaded side a mid tone (the skin's normals are set for that: see
//! [`tone`]). No two fires are the same size: two are big, two are thin wisps nearly out.
//!
//! In the smoke-down (`sim::weather`) the columns lean over in the tell and lie down along the scar while it lasts.
//! The skin is rebuilt from the raid clock, twenty times a second (pure in the raid's seconds, so capture shots and
//! fly-throughs show the same smoke for the same tick).

use crate::config::CurrentLevel;
use crate::harbour::mesh::{hash01, to_bevy, to_design};
use crate::harbour::{CelMaterial, CelUniform, Paint, material};
use bevy::asset::RenderAssetUsages;
use bevy::light::{NotShadowCaster, NotShadowReceiver};
use bevy::mesh::{Indices, PrimitiveTopology, VertexAttributeValues};
use bevy::prelude::*;
use std::f32::consts::{PI, TAU};
use vetf_map_hullfall::data::HullfallData;
use vetf_map_hullfall::layout::d;
use vetf_map_hullfall::weather::{self, Smoke};

/// A column's rings from foot to top, and the points round each.
const RINGS: usize = 112;
const SIDES: usize = 50;
/// How long a row of lobes takes to rise one row (s).
const ROW_S: f32 = 1.6;
/// The share of the smoke's path the column's skin covers: past it the smoke is shreds.
const TUBE: f32 = 0.72;
/// The share of the skin from which it closes to its top.
const CAP: f32 = 0.86;
/// How far the shreds drift before they are gone, as a share of the path.
const PATH_END: f32 = 1.12;
/// A column's shreds, the rings and points of each, and how long one lives (s).
const PUFFS: usize = 12;
const PUFF_RINGS: usize = 14;
const PUFF_SIDES: usize = 28;
const PUFF_S: f32 = 14.0;

/// The soot at a column's foot, as a share of the smoke's colour.
const SOOT: [f32; 3] = [0.36, 0.34, 0.37];
/// The share of the path that is sooty.
const SOOT_REACH: f32 = 0.13;

/// The way to the sun when the level has none (tests, the first skin): low in the south-west.
pub const SUN: Vec3 = Vec3::new(-0.75, -0.5, 0.43);
/// How much of the sun's light the side away from it takes: under a stop less than the lit side, so it is a mid tone
/// and never the dark of a wall in shade.
const SHADE: f32 = 0.42;

/// How a column stands on a still day and how it lies in the smoke-down.
#[derive(Debug, Clone, Copy)]
pub struct Shape {
    /// The height its last shreds reach (m).
    pub height: f32,
    /// How far it leans downwind at its top, per metre of height.
    pub bend: f32,
    /// Its radius at the foot and at the end of its path (m).
    pub r0: f32,
    pub r1: f32,
    /// 0 standing, 1 laid down: laid down, it leaves the fire at a slant and levels off at its height.
    pub lay: f32,
}

/// Standing: tall and leaning downwind, ten times as wide at its top as at the fire.
pub const UP: Shape = Shape { height: 48.0, bend: 0.6, r0: 0.8, r1: 8.5, lay: 0.0 };
/// Laid down along the scar: a low bank, wider than it is tall.
pub const DOWN: Shape = Shape { height: 6.0, bend: 8.0, r0: 0.8, r1: 6.0, lay: 1.0 };

/// How hard each of the Ember Field's fires burns: two big, two middling, two nearly out.
const STRENGTH: [f32; 6] = [0.55, 1.25, 0.32, 0.85, 1.1, 0.4];

/// One fire's column.
#[derive(Component)]
pub struct Column {
    pub fire: usize,
}

/// How far up the skin ring `j` is (0 at the foot, 1 at its top): the rings are closer together near the foot, where
/// the column is thin and a player stands beside it.
fn up(j: usize) -> f32 {
    (j as f32 / RINGS as f32).powf(1.35)
}

/// The fires' feet (design frame), the flames' tops.
fn feet() -> Vec<Vec3> {
    super::forest::fires().into_iter().map(|p| p + Vec3::Z * 1.4).collect()
}

/// A per-fire number in 0..1.
fn salt(fire: usize, k: u32) -> f32 {
    hash01(fire as f32 * 13.7, 3.1, 900 + k)
}

fn smooth(a: f32, b: f32, x: f32) -> f32 {
    let k = ((x - a) / (b - a)).clamp(0.0, 1.0);
    k * k * (3.0 - 2.0 * k)
}

/// The columns' shape and the way they lean at a raid moment: the smoke-down's tell leans them over, its length lays
/// them down along the scar, and its last 20 s stand them back up.
pub fn pose(raid: &vetf_sim::raid_clock::RaidTime) -> (Shape, Vec3) {
    let w = &HullfallData::get().weather;
    let wind = w.wind_to().extend(0.0);
    let along = d().extend(0.0);
    let k = match weather::smoke_at(raid) {
        Smoke::Up => 0.0,
        Smoke::Tell { left_s } => (1.0 - left_s / w.smoke_down.tell_s).clamp(0.0, 1.0) * 0.6,
        Smoke::Down { left_s } => 0.6 + 0.4 * (left_s / 20.0).clamp(0.0, 1.0),
    };
    let k = k * k * (3.0 - 2.0 * k);
    let lerp = |a: f32, b: f32| a + (b - a) * k;
    let shape = Shape {
        height: lerp(UP.height, DOWN.height),
        bend: lerp(UP.bend, DOWN.bend),
        r0: lerp(UP.r0, DOWN.r0),
        r1: lerp(UP.r1, DOWN.r1),
        lay: k,
    };
    (shape, wind.lerp(along, k).normalize_or_zero())
}

/// One fire's own column, by how hard it burns: a big fire's is half as tall again as a middling one's and twice as
/// wide; one nearly out sends up a thin wisp.
fn own(fire: usize, shape: &Shape) -> Shape {
    let s = STRENGTH.get(fire).copied().unwrap_or(0.4 + 0.8 * salt(fire, 5)) * (0.94 + 0.12 * salt(fire, 6));
    let (h, w) = (0.5 + 0.55 * s, s.powf(1.2));
    Shape { height: shape.height * h, r0: (shape.r0 * w).max(0.3), r1: shape.r1 * w, ..*shape }
}

/// The path's centre line at `v` (0 at the fire, 1 where the last shreds are) for fire `fire` at second `t`.
/// Standing, it climbs and leans further downwind the higher it is; laid down, it leaves the fire at a slant and
/// levels off (a gentle curve: one that bent over within its own width would fold the skin into pleats).
fn line(foot: Vec3, fire: usize, shape: &Shape, wind: Vec3, t: f32, v: f32) -> Vec3 {
    let side = Vec3::Z.cross(wind).normalize_or_zero();
    let reach = shape.bend * shape.height;
    let standing = Vec2::new(reach * v * v, shape.height * v);
    let lying = Vec2::new(reach * v, shape.height * (1.0 - (-reach * v / (0.75 * shape.height)).exp()));
    let at = standing.lerp(lying, shape.lay);
    // it sways across the wind, and a slower wander along it, both more the higher up
    let sway = ((TAU * (0.07 * t + salt(fire, 1)) - 2.4 * v).sin() * 1.8
        + (TAU * (0.11 * t + salt(fire, 9)) - 6.0 * v).sin() * 0.9)
        * v
        * v.sqrt();
    let gust = (TAU * (0.031 * t + salt(fire, 7)) - 1.3 * v).sin() * 1.2 * v
        + (TAU * (0.09 * t + salt(fire, 10)) - 5.0 * v).sin() * 1.0 * v;
    foot + Vec3::Z * at.y + wind * (at.x + gust) + side * sway
}

/// The smoke's path at one moment, measured by length along it.
struct Path {
    pts: Vec<Vec3>,
    arc: Vec<f32>,
    /// Its length to where the last shreds are.
    len: f32,
}

impl Path {
    const N: usize = 200;

    fn new(foot: Vec3, fire: usize, shape: &Shape, wind: Vec3, t: f32) -> Self {
        let n = (Self::N as f32 * PATH_END).ceil() as usize + 1;
        let pts: Vec<Vec3> = (0..=n).map(|k| line(foot, fire, shape, wind, t, k as f32 / Self::N as f32)).collect();
        let mut arc = vec![0.0f32; n + 1];
        for k in 1..=n {
            arc[k] = arc[k - 1] + pts[k].distance(pts[k - 1]);
        }
        let len = arc[Self::N];
        Path { pts, arc, len }
    }

    /// The point a share `x` of the way along the path, and the way the path runs there.
    fn at(&self, x: f32) -> (Vec3, Vec3) {
        let s = (x * self.len).clamp(0.0, *self.arc.last().unwrap());
        let k = self.arc.partition_point(|&a| a < s).clamp(1, self.arc.len() - 1) - 1;
        let f = ((s - self.arc[k]) / (self.arc[k + 1] - self.arc[k]).max(1e-6)).clamp(0.0, 1.0);
        (self.pts[k].lerp(self.pts[k + 1], f), (self.pts[k + 1] - self.pts[k]).normalize_or(Vec3::Z))
    }
}

/// The smoke's radius a share `x` of the way along its path: narrow at the fire and for a while above it, then wider
/// and wider (it spreads as it slows), with slow swells that travel up it, so it is not a clean horn.
fn radius(fire: usize, shape: &Shape, t: f32, x: f32) -> f32 {
    let swell = 1.0
        + (0.12 * (TAU * (1.7 * x - t / 9.0 + salt(fire, 8))).sin()
            + 0.09 * (TAU * (4.1 * x - t / 5.3 + salt(fire, 11))).sin())
            * smooth(0.05, 0.4, x);
    (shape.r0 + (shape.r1 - shape.r0) * x.clamp(0.0, PATH_END).powf(1.6)) * swell
}

/// A row of lobes is this many radii tall where the column is wide (a lobe there is wider than tall), and this many
/// metres taller at the fire, where the smoke is fast and the lobes are drawn out into streaks.
const ROW: f32 = 0.85;
const STREAK_M: f32 = 0.4;

/// One ring of the column: its centre, the way the path runs, its radius (closing to nothing at the top), the share
/// of the path below it and the rows of lobes below it.
#[derive(Clone, Copy)]
struct Ring {
    c: Vec3,
    tan: Vec3,
    r: f32,
    x: f32,
    rows: f32,
}

/// The column's rings from foot to top, spaced by length along the path (closer at the foot), whatever its pose.
fn spine(path: &Path, fire: usize, shape: &Shape, wind: Vec3, t: f32) -> Vec<Ring> {
    let mut out: Vec<Ring> = Vec::with_capacity(RINGS + 1);
    let (mut rows, mut below) = (0.0, None::<(f32, f32)>);
    for j in 0..=RINGS {
        let a = up(j);
        let x = a * TUBE;
        let (c, tan) = path.at(x);
        let full = radius(fire, shape, t, x);
        // a row's height: the lobes' own, and the streaks' at the fire
        let row = ROW * full + STREAK_M * (1.0 - smooth(0.0, 0.3, x));
        if let Some((x0, row0)) = below {
            rows += (x - x0) * path.len / (0.5 * (row + row0));
        }
        below = Some((x, row));
        let k = ((a - CAP) / (1.0 - CAP)).clamp(0.0, 1.0);
        // (a dome whose rings are evenly apart on its skin, down to the point)
        out.push(Ring { c, tan, r: full * (k * 0.5 * PI).cos().max(0.0), x, rows });
    }
    // it meanders as it climbs, a bend every few widths, and the bends rise with the smoke
    let side = Vec3::Z.cross(wind).normalize_or(Vec3::Y);
    let risen = -t / ROW_S + salt(fire, 2);
    for ring in &mut out {
        let u = ring.rows + risen;
        let hold = smooth(0.0, 0.1, ring.x);
        ring.c += (side * (TAU * (u / 3.1 + salt(fire, 12))).sin() + wind * (TAU * (u / 4.3 + salt(fire, 13))).sin())
            * 0.2
            * radius(fire, shape, t, ring.x)
            * hold;
    }
    out
}

/// One layer of a column's lobes at one moment, row by row from `first`: each lobe's place (rows up, lobes round),
/// its reach (a share of a full lobe's) and its height.
struct Lobes {
    round: usize,
    /// This layer's rows per reference row.
    scale: f32,
    first: f32,
    rows: Vec<Vec<(f32, f32, f32, f32)>>,
    /// How many rows have risen past the foot.
    risen: f32,
}

/// The lobes are domes packed like a honeycomb (each row set half a lobe round from the row below), so the creases
/// between them are a net and never a ring round the column (which would read as a stack of puffs). No two are alike:
/// each is off its place and its own size, from a small knob to one that crowds its neighbours, so no row or spiral
/// of them reads as a pattern. `round` lobes go round the column; the rows rise with the smoke.
fn lobes(fire: usize, layer: u32, round: usize, rows_top: f32, t: f32) -> Lobes {
    let scale = round as f32 / 5.0;
    let risen = -t / ROW_S * scale + 400.0 + salt(fire, 20 + layer);
    let first = risen.floor() - 1.0;
    let count = (rows_top * scale).ceil() as usize + 4;
    let rows = (0..count)
        .map(|i| {
            let row = first + i as f32;
            let half = 0.5 * row.rem_euclid(2.0);
            (0..round)
                .map(|k| {
                    let h = |n: u32| hash01(row, k as f32 + 0.37 * fire as f32, 31 + n + 10 * layer);
                    let big = h(2) * h(2);
                    (
                        row + 0.5 + 0.55 * (h(0) - 0.5),
                        k as f32 + half + 0.6 * (h(1) - 0.5),
                        0.78 + 0.6 * big,
                        0.5 + 0.5 * (0.35 * h(3) + 0.65 * big),
                    )
                })
                .collect()
        })
        .collect();
    Lobes { round, scale, first, rows, risen }
}

impl Lobes {
    /// How far the skin billows out `rows_up` reference rows up the column and `th` round it: 0 in the creases, 1 on
    /// the biggest lobe's crown. Each lobe is a round dome, and where two meet the higher one wins, so the crease
    /// between them is sharp: the skin reads as separate billows pressed together, not as one rippled sheet.
    fn at(&self, rows_up: f32, th: f32) -> f32 {
        let u = rows_up * self.scale + self.risen;
        let round = self.round as f32;
        let x = th / TAU * round;
        let i = (u.floor() - self.first).max(0.0) as usize;
        let mut best = 0.0f32;
        for row in &self.rows[i.saturating_sub(1).min(self.rows.len())..(i + 2).min(self.rows.len())] {
            // the lobes whose reach can cover `x`: the one under it and its neighbours (all of a row of few)
            let near = if self.round > 4 { 4 } else { self.round };
            let k0 = if self.round > 4 { (x - 1.5).floor().rem_euclid(round) as usize } else { 0 };
            for n in 0..near {
                let (cu, cx, reach, height) = row[(k0 + n) % self.round];
                let du = (u - cu) / (0.95 * reach);
                if du.abs() >= 1.0 {
                    continue;
                }
                let dx = ((x - cx + 0.5 * round).rem_euclid(round) - 0.5 * round) / (0.88 * reach);
                let dist2 = du * du + dx * dx;
                if dist2 < 1.0 {
                    best = best.max((1.0 - dist2) * height);
                }
            }
        }
        best
    }
}

/// A column's skin: its points (Bevy frame), their normals (set for the cel tones: see [`tone`]) and their colours
/// (a share of the smoke's colour), the column's rings from the foot, `SIDES` to a ring, then its shreds.
pub struct Skin {
    pub pos: Vec<[f32; 3]>,
    pub nor: Vec<[f32; 3]>,
    pub col: Vec<[f32; 4]>,
}

/// The points of a column's skin, of one shred, and of the skin and its shreds together.
const TUBE_POINTS: usize = (RINGS + 1) * SIDES;
const PUFF_POINTS: usize = (PUFF_RINGS + 1) * PUFF_SIDES;
const POINTS: usize = TUBE_POINTS + PUFFS * PUFF_POINTS;

/// The way a grid of points (rings of `sides`) faces at each point (design frame), from the grid itself, so the lobes
/// shade round. `along` is the way the grid's rings run, for a ring that has closed to a point.
fn outward(p: &[Vec3], sides: usize, along: impl Fn(usize) -> Vec3) -> Vec<Vec3> {
    let rings = p.len() / sides;
    let g = |j: usize, i: usize| p[j * sides + i % sides];
    let mut out = Vec::with_capacity(p.len());
    for j in 0..rings {
        for i in 0..sides {
            let round = g(j, i + 1) - g(j, i + sides - 1);
            let up = g((j + 1).min(rings - 1), i) - g(j.saturating_sub(1), i);
            let n = round.cross(up);
            out.push(if n.length_squared() > 1e-10 {
                n.normalize()
            } else if j * 2 > rings {
                along(j)
            } else {
                -along(j)
            });
        }
    }
    out
}

/// The normal the shader is given for a point that faces `out`, with the sun at `sun`. Smoke is not a solid: light
/// goes into it and the sky lights it from all round, so its side away from the sun is never as dark as a wall's. The
/// shader steps its light into cel bands by the angle between the normal and the sun, so the normal is set to that
/// angle: full on the sun's side and on the crowns that face the sky, [`SHADE`] at the least. That gives two or three
/// tones, with the shader's own crisp edges between them.
fn tone(out: Vec3, sun: Vec3) -> Vec3 {
    let key = 0.7 * out.dot(sun) + 0.4 * out.z;
    let v = SHADE + (1.0 - SHADE) * smooth(-0.3, 0.4, key);
    let rest = (Vec3::Z - sun * sun.z).normalize_or(Vec3::X);
    sun * v + rest * (1.0 - v * v).max(0.0).sqrt()
}

/// Fire `fire`'s whole skin at second `t`, with the wind blowing to `wind` and the sun at `sun`.
pub fn skin(foot: Vec3, fire: usize, shape: &Shape, wind: Vec3, sun: Vec3, t: f32) -> Skin {
    let shape = own(fire, shape);
    let sun = sun.normalize_or(Vec3::Z);
    let mut p: Vec<Vec3> = Vec::with_capacity(POINTS);
    let mut col = Vec::with_capacity(POINTS);
    let side = Vec3::Z.cross(wind).normalize_or(Vec3::Y);
    let path = Path::new(foot, fire, &shape, wind, t);
    let spine = spine(&path, fire, &shape, wind, t);
    let rows_top = spine[RINGS].rows;
    // the billows, five round the column, and under them the column's own girth: fuller on one side, leaner on
    // another
    let (billows, girth) = (lobes(fire, 0, 5, rows_top, t), lobes(fire, 1, 2, rows_top, t));
    let round: Vec<(f32, f32)> = (0..SIDES).map(|i| (TAU * i as f32 / SIDES as f32).sin_cos()).collect();
    // laid down it is a bank: wider across than it is tall
    let (wide, tall) = (1.0 + 0.5 * shape.lay, 1.0 - 0.4 * shape.lay);
    for ring in &spine {
        let Ring { c, tan, r, x, rows } = *ring;
        // the ring's frame: across the wind and square to the column (one frame all the way up, so the skin never twists)
        let a = (side - tan * side.dot(tan)).normalize_or(Vec3::Y);
        let b = tan.cross(a);
        // soot at the foot only
        let soot = smooth(0.0, SOOT_REACH, x);
        // the billows are shallow at the foot (a tight rope of smoke) and deeper and deeper above: at its top the
        // column is broken into lumps
        let depth = (0.3 + 0.22 * smooth(0.0, 0.55 * TUBE, x)) * (1.0 - 0.25 * shape.lay);
        for i in 0..SIDES {
            let th = TAU * i as f32 / SIDES as f32;
            let l = billows.at(rows, th);
            let full = 0.82 + 0.36 * girth.at(rows, th) * smooth(0.03, 0.2, x);
            let (sin, cos) = round[i];
            p.push(c + (a * cos * wide + b * sin * tall) * r * full * (1.0 - depth + 1.5 * depth * l));
            // the creases a shade darker, painted in: the billows read from every side
            let shade = 0.82 + 0.18 * l;
            let k = |s: f32| (s + (1.0 - s) * soot) * shade;
            col.push([k(SOOT[0]), k(SOOT[1]), k(SOOT[2]), 1.0]);
        }
    }
    let mut out = outward(&p, SIDES, |j| spine[j].tan);
    // the shreds: lumps born inside the column's top, that drift on along the path, spread out, shrink and are gone
    for i in 0..PUFFS {
        // (not evenly apart: each is up to most of a place early or late)
        let cycle = t / PUFF_S + (i as f32 + 0.8 * hash01(i as f32, fire as f32, 77)) / PUFFS as f32 + salt(fire, 40);
        let (born, age) = (cycle.floor(), cycle - cycle.floor());
        let h = |n: u32| hash01(born, i as f32 + 0.37 * fire as f32, 200 + n);
        let x0 = TUBE * 0.86;
        let x = x0 + (PATH_END - 0.02 - x0) * age.powf(1.2);
        let (on, tan) = path.at(x);
        let r = radius(fire, &shape, t, x);
        let (e1, e2) = (tan, (side - tan * side.dot(tan)).normalize_or(Vec3::Y));
        let e3 = e1.cross(e2);
        let c = on + (e2 * (h(1) - 0.5) * 2.2 * wide + e3 * (h(2) - 0.5) * 1.6 * tall) * r * smooth(0.0, 0.4, age);
        // some are big torn-off lumps, more are scraps beside them
        let own = 0.4 + 0.75 * h(3) * h(3);
        let size = r * own * shred_size(age);
        // its lumps: a few domes over a ball, the higher winning where two meet; they turn slowly as it tumbles
        let turn = (h(4) - 0.5) * 3.0 * age;
        let (ts, tc) = turn.sin_cos();
        let lumps: Vec<(Vec3, f32, f32)> = (0..10u32)
            .map(|k| {
                let (z, az) = (2.0 * h(10 + 3 * k) - 1.0, TAU * h(11 + 3 * k));
                let q = Vec3::new(z, (1.0 - z * z).sqrt() * az.cos(), (1.0 - z * z).sqrt() * az.sin());
                let q = Vec3::new(q.x * tc - q.z * ts, q.y, q.x * ts + q.z * tc);
                (q, (0.62 + 0.5 * h(12 + 3 * k)).powi(2), 0.5 + 0.5 * h(50 + k))
            })
            .collect();
        // drawn out along the wind, the more the longer it has drifted
        let long = 1.1 + 0.7 * age * h(5);
        let first = p.len();
        for m in 0..=PUFF_RINGS {
            let (sin, cos) = (PI * m as f32 / PUFF_RINGS as f32).sin_cos();
            for k in 0..PUFF_SIDES {
                let (ps, pc) = (TAU * k as f32 / PUFF_SIDES as f32).sin_cos();
                let dir = Vec3::new(-cos, sin * pc, sin * ps);
                let l = lumps
                    .iter()
                    .map(|&(q, w2, height)| height * (1.0 - (2.0 - 2.0 * dir.dot(q)) / w2))
                    .fold(0.0f32, f32::max);
                let reach = size * (0.5 + 0.7 * l);
                p.push(c + (e1 * dir.x * long + e2 * dir.y * wide + e3 * dir.z * 0.8 * tall.sqrt()) * reach);
                let shade = 0.9 + 0.1 * l;
                col.push([shade, shade, shade, 1.0]);
            }
        }
        out.extend(outward(&p[first..], PUFF_SIDES, |_| e1));
    }
    let nor = out.into_iter().map(|out| to_bevy(tone(out, sun)).to_array()).collect();
    Skin { pos: p.into_iter().map(|q| to_bevy(q).to_array()).collect(), nor, col }
}

/// A shred's size at a share `age` of its life, as a share of the smoke's radius where it is: it grows out of the
/// column's top, is biggest soon after, shrinks as it drifts and is gone at the end.
fn shred_size(age: f32) -> f32 {
    (0.8 - 0.6 * age) * smooth(0.0, 0.12, age) * (1.0 - smooth(0.8, 1.0, age))
}

/// The triangles of a column's skin and shreds, facing out.
fn indices() -> Vec<u32> {
    let mut idx = Vec::with_capacity((RINGS * SIDES + PUFFS * PUFF_RINGS * PUFF_SIDES) * 6);
    let mut grid = |base: u32, rings: u32, s: u32| {
        for j in 0..rings {
            for i in 0..s {
                let (a, b) = (base + j * s + i, base + j * s + (i + 1) % s);
                let (c, e) = (a + s, b + s);
                idx.extend([a, b, c, b, e, c]);
            }
        }
    };
    grid(0, RINGS as u32, SIDES as u32);
    for k in 0..PUFFS {
        grid((TUBE_POINTS + k * PUFF_POINTS) as u32, PUFF_RINGS as u32, PUFF_SIDES as u32);
    }
    idx
}

/// Spawns every fire's column under `root`.
pub fn spawn(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<CelMaterial>,
    cel: CelUniform,
    root: Entity,
) {
    let smoke = materials.add(material(Paint::Smoke, cel));
    let raid = vetf_sim::raid_clock::RaidTime { tick: 0, hz: 120.0, seed: 0 };
    let (shape, wind) = pose(&raid);
    for (fire, foot) in feet().into_iter().enumerate() {
        let s = skin(foot, fire, &shape, wind, SUN, 0.0);
        let uvs = vec![[0.0f32, 0.0]; s.pos.len()];
        let mesh = Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::default())
            .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, s.pos)
            .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, s.nor)
            .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, uvs)
            .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, s.col)
            .with_inserted_indices(Indices::U32(indices()));
        // (it takes no shadow: a hull's shadow across it would be the one dark tone it must not have)
        commands.spawn((
            Name::new(format!("Smoke column {fire}")),
            Column { fire },
            Mesh3d(meshes.add(mesh)),
            MeshMaterial3d(smoke.clone()),
            Transform::default(),
            NotShadowCaster,
            NotShadowReceiver,
            ChildOf(root),
        ));
    }
}

/// How often a column's skin is rebuilt (a second). Smoke is slow, and a skin is some thousand points: each column
/// takes its turn, so no frame rebuilds them all.
const REBUILD_HZ: f32 = 20.0;

/// The skins rebuilt this frame, by fire (`None`: not its turn), from [`build`] for [`animate`].
#[derive(Resource, Default)]
pub struct Skins(Vec<Option<Skin>>);

/// Builds the skins due at the raid's second: each column `REBUILD_HZ` times a second, in turn; all at once when the
/// clock jumps (a capture shot's tick) or the sun moves, so a picture shows the smoke of its own moment. It touches
/// no asset, so it runs beside the frame's other systems.
pub fn build(
    level: Option<Res<CurrentLevel>>,
    columns: Query<(), With<Column>>,
    suns: Query<(&GlobalTransform, &DirectionalLight)>,
    mut skins: ResMut<Skins>,
    mut turns: Local<(f32, Vec<f32>, Vec3)>,
) {
    skins.0.clear();
    let Some(level) = level else { return };
    if !super::draws_own_art(&level.name) || columns.is_empty() {
        return;
    }
    let raid = level.world.raid_time();
    let t = raid.seconds();
    let feet = feet();
    // the way to the level's sun (its brightest directional light)
    let sun = suns
        .iter()
        .max_by(|a, b| a.1.illuminance.total_cmp(&b.1.illuminance))
        .map(|(at, _)| to_design(at.back().as_vec3()))
        .filter(|s| s.z > 0.05)
        .unwrap_or(SUN);
    let (before, turn, sun_before) = &mut *turns;
    let jumped = (t - *before).abs() > 0.1 || turn.len() != feet.len() || sun.distance(*sun_before) > 0.02;
    (*before, *sun_before) = (t, sun);
    turn.resize(feet.len(), f32::NAN);
    let (shape, wind) = pose(&raid);
    skins.0 = feet
        .iter()
        .enumerate()
        .map(|(fire, foot)| {
            let now = (t * REBUILD_HZ + fire as f32 / feet.len() as f32).floor();
            let due = jumped || turn[fire] != now;
            turn[fire] = now;
            due.then(|| skin(*foot, fire, &shape, wind, sun, t))
        })
        .collect();
}

/// Puts the skins built this frame into the columns' meshes.
pub fn animate(mut meshes: ResMut<Assets<Mesh>>, columns: Query<(&Mesh3d, &Column)>, mut skins: ResMut<Skins>) {
    if !skins.0.iter().any(Option::is_some) {
        return;
    }
    for (mesh, col) in &columns {
        let Some(s) = skins.0.get_mut(col.fire).and_then(Option::take) else { continue };
        let Some(mut m) = meshes.get_mut(&mesh.0) else { continue };
        if let Some(VertexAttributeValues::Float32x3(p)) = m.attribute_mut(Mesh::ATTRIBUTE_POSITION) {
            *p = s.pos;
        }
        if let Some(VertexAttributeValues::Float32x3(n)) = m.attribute_mut(Mesh::ATTRIBUTE_NORMAL) {
            *n = s.nor;
        }
        if let Some(VertexAttributeValues::Float32x4(c)) = m.attribute_mut(Mesh::ATTRIBUTE_COLOR) {
            *c = s.col;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ring(s: &Skin, j: usize) -> Vec<Vec3> {
        (0..SIDES).map(|i| to_design(Vec3::from_array(s.pos[j * SIDES + i]))).collect()
    }

    fn centre(r: &[Vec3]) -> Vec3 {
        r.iter().copied().sum::<Vec3>() / r.len() as f32
    }

    fn width(r: &[Vec3]) -> f32 {
        let c = centre(r);
        r.iter().map(|p| p.distance(c)).sum::<f32>() / r.len() as f32
    }

    /// The shreds of a skin: each one's points (design frame).
    fn shreds(s: &Skin) -> Vec<Vec<Vec3>> {
        s.pos[TUBE_POINTS..]
            .chunks(PUFF_POINTS)
            .map(|c| c.iter().map(|p| to_design(Vec3::from_array(*p))).collect())
            .collect()
    }

    /// A column rises, leans downwind, is narrow at the fire and several times wider at its top, closes there, and
    /// sends shreds on downwind that are smaller the further they have gone. It is all opaque, sooty only at its foot,
    /// and it moves.
    #[test]
    fn a_column_rises_bends_widens_and_breaks_into_shreds() {
        let wind = Vec3::X;
        for fire in 0..6 {
            let height = own(fire, &UP).height;
            for t in [0.0, 3.7, 41.0] {
                let s = skin(Vec3::ZERO, fire, &UP, wind, SUN, t);
                assert_eq!((s.pos.len(), s.nor.len(), s.col.len()), (POINTS, POINTS, POINTS));
                let (low, wide, top) = (ring(&s, 8), ring(&s, RINGS * 3 / 4), ring(&s, RINGS));
                assert!(centre(&top).z > 0.5 * height && centre(&wide).z > centre(&low).z + 0.25 * height);
                assert!(centre(&top).x > centre(&low).x + 0.15 * height, "it leans downwind");
                assert!(width(&wide) > 3.0 * width(&low), "fire {fire}: {} to {}", width(&low), width(&wide));
                assert!(width(&top) < 1e-3, "it closes at its top");
                // nothing see-through
                assert!(s.col.iter().all(|c| c[3] == 1.0));
                // sooty at the foot, the smoke's own colour from a little way up
                assert!(s.col[0][0] < 0.42 && s.col[RINGS / 2 * SIDES..].iter().all(|c| c[0] > 0.85));
                // the shreds: none as wide as the column, and some of them past its top
                let sh: Vec<(Vec3, f32)> = shreds(&s).iter().map(|p| (centre(p), width(p))).collect();
                let widest = (0..RINGS).map(|j| width(&ring(&s, j))).fold(0.0f32, f32::max);
                assert!(sh.iter().all(|a| a.1 < 1.1 * widest), "fire {fire} at {t}: {widest} {sh:?}");
                let past = |a: &&(Vec3, f32)| a.1 > 0.05 && (a.0.z > centre(&top).z || a.0.x > centre(&top).x);
                assert!(sh.iter().filter(past).count() >= 3, "fire {fire} at {t}: {:?} {sh:?}", centre(&top));
            }
            let (a, b) = (skin(Vec3::ZERO, fire, &UP, wind, SUN, 10.0), skin(Vec3::ZERO, fire, &UP, wind, SUN, 10.5));
            assert!(a.pos.iter().zip(&b.pos).any(|(p, q)| Vec3::from_array(*p).distance(Vec3::from_array(*q)) > 0.2));
        }
        // laid down in the smoke-down, it stays low and runs a long way
        let s = skin(Vec3::ZERO, 0, &DOWN, wind, SUN, 5.0);
        let top = centre(&ring(&s, RINGS));
        assert!(top.z < 12.0 && top.x > 15.0, "{top}");
    }

    /// A shred starts from nothing, is biggest early, shrinks from then on and ends as nothing.
    #[test]
    fn a_shred_shrinks_as_it_drifts() {
        assert!(shred_size(0.0) == 0.0 && shred_size(1.0) == 0.0);
        let sizes: Vec<f32> = (0..=20).map(|k| shred_size(k as f32 / 20.0)).collect();
        let most = sizes.iter().copied().fold(0.0f32, f32::max);
        let at = sizes.iter().position(|&s| s == most).unwrap();
        assert!(at <= 4 && most > 0.6, "{sizes:?}");
        assert!(sizes[at..].windows(2).all(|w| w[1] <= w[0]), "{sizes:?}");
    }

    /// The fires are not one size: the biggest column is over three times as wide as the smallest and half as tall
    /// again.
    #[test]
    fn no_two_fires_are_the_same() {
        let shapes: Vec<Shape> = (0..6).map(|fire| own(fire, &UP)).collect();
        let most = |f: fn(&Shape) -> f32| shapes.iter().map(f).fold(0.0f32, f32::max);
        let least = |f: fn(&Shape) -> f32| shapes.iter().map(f).fold(f32::MAX, f32::min);
        assert!(most(|s| s.r1) > 3.0 * least(|s| s.r1));
        assert!(most(|s| s.height) > 1.5 * least(|s| s.height));
        for (i, a) in shapes.iter().enumerate() {
            for b in &shapes[i + 1..] {
                assert!((a.r1 - b.r1).abs() > 0.4, "{a:?} and {b:?}");
            }
        }
    }

    /// The tones: every normal is at least [`SHADE`] to the sun (so no part of the smoke falls to the dark of a wall
    /// in shade), the side to the sun is lit full, and the side away is the mid tone.
    #[test]
    fn the_shaded_side_is_a_mid_tone() {
        for sun in [SUN.normalize(), Vec3::new(0.3, 0.8, 0.52).normalize()] {
            let s = skin(Vec3::ZERO, 4, &UP, Vec3::X, sun, 9.0);
            let to_sun = to_bevy(sun);
            let lit: Vec<f32> = s.nor.iter().map(|n| Vec3::from_array(*n).dot(to_sun)).collect();
            assert!(lit.iter().all(|&v| v > SHADE - 1e-3 && v < 1.0 + 1e-3));
            assert!(s.nor.iter().all(|n| (Vec3::from_array(*n).length() - 1.0).abs() < 1e-3));
            let share = |f: fn(f32) -> bool| lit.iter().filter(|&&v| f(v)).count() as f32 / lit.len() as f32;
            assert!(share(|v| v > 0.9) > 0.25, "the lit share: {}", share(|v| v > 0.9));
            assert!(share(|v| v < 0.55) > 0.15, "the shaded share: {}", share(|v| v < 0.55));
        }
    }

    /// No face of a column is large, so none reads as a facet: under half a metre in the first metres over the fire
    /// (where a player stands beside it), under 1.5 m in its lower half, and under 2.6 m anywhere (its top and its
    /// shreds, tens of metres up).
    #[test]
    fn no_big_facets() {
        for (shape, fire, t) in [(UP, 1, 7.0), (UP, 5, 120.3), (DOWN, 1, 33.0)] {
            let s = skin(Vec3::ZERO, fire, &shape, Vec3::X, SUN, t);
            let p: Vec<Vec3> = s.pos.iter().map(|a| Vec3::from_array(*a)).collect();
            for j in 0..RINGS {
                let most = if j < 10 {
                    0.5
                } else if j < RINGS / 2 {
                    1.5
                } else {
                    2.6
                };
                for i in 0..SIDES {
                    let a = p[j * SIDES + i];
                    let (round, along) =
                        (a.distance(p[j * SIDES + (i + 1) % SIDES]), a.distance(p[(j + 1) * SIDES + i]));
                    assert!(round < most && along < most, "{shape:?} ring {j}: {round} round, {along} along");
                }
            }
            for t in indices()[RINGS * SIDES * 6..].chunks(3) {
                let [a, b, c] = [t[0], t[1], t[2]].map(|i| p[i as usize]);
                let long = a.distance(b).max(b.distance(c)).max(c.distance(a));
                assert!(long < 2.6, "{shape:?}: a shred's edge of {long} m");
            }
        }
    }

    /// Every face looks outward (Bevy culls the others): the column's from its ring's middle, a shred's from its own.
    #[test]
    fn the_skin_faces_out() {
        for (fire, t) in [(3, 12.0), (1, 40.3)] {
            let s = skin(Vec3::new(5.0, 9.0, 0.0), fire, &UP, Vec3::X, SUN, t);
            let p: Vec<Vec3> = s.pos.iter().map(|a| Vec3::from_array(*a)).collect();
            let idx = indices();
            let (mut inward, mut faces) = (0, 0);
            for t in idx.chunks(3) {
                let [a, b, c] = [t[0], t[1], t[2]].map(|i| p[i as usize]);
                let face = (b - a).cross(c - a);
                // (not the slivers deep in a crease, at the column's closed top or at a shred's poles)
                if face.length() < 0.02 {
                    continue;
                }
                let first = t[0] as usize;
                let mid: Vec3 = if first < TUBE_POINTS {
                    let j = first / SIDES;
                    (0..SIDES).map(|i| p[j * SIDES + i]).sum::<Vec3>() / SIDES as f32
                } else {
                    let at = TUBE_POINTS + (first - TUBE_POINTS) / PUFF_POINTS * PUFF_POINTS;
                    p[at..at + PUFF_POINTS].iter().copied().sum::<Vec3>() / PUFF_POINTS as f32
                };
                faces += 1;
                if face.dot((a + b + c) / 3.0 - mid) < 0.0 {
                    inward += 1;
                }
            }
            assert!(inward * 40 < faces, "{inward} faces of {faces} look inward");
        }
    }

    /// Writes columns at several moments as OBJ for a look in Blender (`SMOKE_PREVIEW=<folder>`): a big fire's, a
    /// middling one's, a wisp, another, and a laid-down one. The normals written are the shader's (see [`tone`]).
    #[test]
    #[ignore = "SMOKE_PREVIEW=<folder> cargo test -p vetf_map_hullfall_art export_smoke_preview -- --ignored"]
    fn export_smoke_preview() {
        let dir = std::path::PathBuf::from(std::env::var("SMOKE_PREVIEW").expect("SMOKE_PREVIEW=<folder>"));
        let (mut pos, mut nor, mut idx, mut ppos, mut pnor, mut pidx) =
            (vec![], vec![], vec![], vec![], vec![], vec![]);
        for (k, (fire, t, shape)) in
            [(1, 0.0, UP), (3, 7.0, UP), (2, 33.0, UP), (0, 21.0, UP), (4, 12.0, DOWN)].into_iter().enumerate()
        {
            let s = skin(Vec3::new(k as f32 * 34.0, 0.0, 0.0), fire, &shape, Vec3::X, SUN, t);
            let all = indices();
            let (tube, puffs) = all.split_at(RINGS * SIDES * 6);
            let base = pos.len() as u32;
            idx.extend(tube.iter().map(|i| i + base));
            pos.extend(&s.pos[..TUBE_POINTS]);
            nor.extend(&s.nor[..TUBE_POINTS]);
            let base = ppos.len() as u32;
            pidx.extend(puffs.iter().map(|i| i - TUBE_POINTS as u32 + base));
            ppos.extend(&s.pos[TUBE_POINTS..]);
            pnor.extend(&s.nor[TUBE_POINTS..]);
        }
        crate::preview::write_raw_obj(
            &dir,
            "smoke",
            &[("solid", [0.78, 0.76, 0.75], &pos, &nor, &idx), ("shreds", [0.8, 0.78, 0.76], &ppos, &pnor, &pidx)],
        );
    }

    /// How long a frame's six skins take (it is rebuilt every frame).
    #[test]
    #[ignore = "prints a time"]
    fn time_a_frame() {
        let start = std::time::Instant::now();
        for k in 0..20 {
            for fire in 0..6 {
                std::hint::black_box(skin(Vec3::ZERO, fire, &UP, Vec3::X, SUN, k as f32 * 0.37));
            }
        }
        println!("six skins: {:?}", start.elapsed() / 20);
    }

    /// Prints when the smoke lies down in a raid of seed 0 (capture mode's raid), for a capture job's tick.
    #[test]
    #[ignore = "prints the smoke-downs"]
    fn print_smoke_downs() {
        for seed in 0..3 {
            println!("seed {seed}: the smoke lies down at {:?} s", weather::schedule(seed));
        }
    }
}
