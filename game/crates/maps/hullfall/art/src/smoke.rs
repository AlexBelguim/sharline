//! The Ember Field's fire smoke (DIRECTION_LOG 73): each fire sends up a column that rises, bends away from the wind,
//! widens, thins and fades out. No puffs: a column is one skin, billowed into rounded lobes that travel up it, dark
//! with soot at its foot and pale above; its lower part is solid (cel bands, an ink edge), its upper part goes
//! see-through in streamers and smooths out, and is gone at its top. It sways and meanders, so it is never still. The skin is fine enough that no face reads as a facet from the foot of the fire.
//!
//! In the smoke-down (`sim::weather`) the columns lean over in the tell and lie down along the scar while it lasts.
//! The skin is rebuilt from the raid clock, twenty times a second (pure in the raid's seconds, so capture shots and
//! fly-throughs show the same smoke for the same tick).

use crate::config::CurrentLevel;
use crate::harbour::mesh::{hash01, to_bevy};
use crate::harbour::{CelMaterial, CelUniform, Paint, PaintDef, material};
use bevy::asset::RenderAssetUsages;
use bevy::light::NotShadowCaster;
use bevy::mesh::{Indices, PrimitiveTopology, VertexAttributeValues};
use bevy::prelude::*;
use std::f32::consts::TAU;
use vetf_map_hullfall::data::HullfallData;
use vetf_map_hullfall::layout::d;
use vetf_map_hullfall::weather::{self, Smoke};

/// A column's rings from foot to top, and the points round each.
const RINGS: usize = 112;
const SIDES: usize = 50;
/// The ring where the solid part ends and the see-through part starts, and the share of the column that is solid.
const SOLID_RINGS: usize = 63;
/// How long a row of lobes takes to rise one row (s).
const ROW_S: f32 = 1.3;

/// The see-through upper smoke: the pale smoke's colour, blended (each point's own opacity is in the mesh).
pub const VEIL: Paint = Paint::Own(&PaintDef {
    name: "hullfall.smoke_veil",
    srgb: [214, 208, 204],
    roughness: 1.0,
    alpha: 0.98,
    ..PaintDef::BASE
});
/// The soot at a column's foot, as a share of the pale smoke's colour.
const SOOT: [f32; 3] = [0.34, 0.32, 0.35];

/// How a column stands on a still day and how it lies in the smoke-down.
#[derive(Debug, Clone, Copy)]
pub struct Shape {
    /// Its height (m).
    pub height: f32,
    /// How far it leans downwind at its top, per metre of height.
    pub bend: f32,
    /// Its radius at the foot and at the top (m).
    pub r0: f32,
    pub r1: f32,
    /// 0 standing, 1 laid down: laid down, it leaves the fire at a slant and levels off at its height.
    pub lay: f32,
}

/// Standing: tall and leaning downwind.
pub const UP: Shape = Shape { height: 44.0, bend: 0.6, r0: 1.0, r1: 5.5, lay: 0.0 };
/// Laid down along the scar: a low bank, wider than it is tall.
pub const DOWN: Shape = Shape { height: 6.0, bend: 8.0, r0: 0.9, r1: 5.2, lay: 1.0 };

/// One fire's column: its solid lower part or its see-through upper part.
#[derive(Component)]
pub struct Column {
    pub fire: usize,
    pub veil: bool,
}

/// How far up the column ring `j` is (0 at the foot, 1 at the top): the rings are closer together near the foot, where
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

/// One fire's own column: no two are the same height or width.
fn own(fire: usize, shape: &Shape) -> Shape {
    let (h, w) = (0.72 + 0.5 * salt(fire, 5), 0.75 + 0.45 * salt(fire, 6));
    Shape { height: shape.height * h, r0: shape.r0 * w, r1: shape.r1 * w, ..*shape }
}

/// The column's centre line at `v` (0 at the foot, 1 at the top) for fire `fire` at second `t`. Standing, it climbs
/// and leans further downwind the higher it is; laid down, it leaves the fire at a slant and levels off (a gentle
/// curve: one that bent over within its own width would fold the skin into pleats).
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

/// The column's radius a share `a` of the way along it: wider all the way, with slow swells that travel up it, so it
/// is not a clean cone.
fn radius(fire: usize, shape: &Shape, t: f32, a: f32) -> f32 {
    let swell = 1.0
        + (0.12 * (TAU * (1.7 * a - t / 9.0 + salt(fire, 8))).sin()
            + 0.09 * (TAU * (4.1 * a - t / 5.3 + salt(fire, 11))).sin())
            * smooth(0.05, 0.4, a);
    (shape.r0 + (shape.r1 - shape.r0) * a.powf(0.7)) * swell
}

/// A row of the reference lobes (five round the column) is this many radii tall: a lobe is a little wider than tall.
const ROW: f32 = 0.9;

/// One ring of the column: its centre, its radius, the share of the column's length below it, and the rows of lobes
/// below it (a row is as tall as the column is wide there, so the rows are short at the thin foot and tall above).
struct Ring {
    c: Vec3,
    r: f32,
    a: f32,
    rows: f32,
}

/// The column's rings from foot to top, spaced by length along it (closer at the foot), whatever its pose.
fn spine(foot: Vec3, fire: usize, shape: &Shape, wind: Vec3, t: f32) -> Vec<Ring> {
    const N: usize = 200;
    let pts: Vec<Vec3> = (0..=N).map(|k| line(foot, fire, shape, wind, t, k as f32 / N as f32)).collect();
    let mut arc = vec![0.0f32; N + 1];
    for k in 1..=N {
        arc[k] = arc[k - 1] + pts[k].distance(pts[k - 1]);
    }
    let mut out: Vec<Ring> = Vec::with_capacity(RINGS + 1);
    let (mut k, mut rows, mut below) = (0, 0.0, None::<(f32, f32)>);
    for j in 0..=RINGS {
        let a = up(j);
        let s = a * arc[N];
        while k + 2 <= N && arc[k + 1] < s {
            k += 1;
        }
        let f = ((s - arc[k]) / (arc[k + 1] - arc[k]).max(1e-6)).clamp(0.0, 1.0);
        let r = radius(fire, shape, t, a);
        if let Some((s0, r0)) = below {
            rows += (s - s0) / (ROW * 0.5 * (r + r0));
        }
        below = Some((s, r));
        out.push(Ring { c: pts[k].lerp(pts[k + 1], f), r, a, rows });
    }
    // it meanders as it climbs, a bend every few widths, and the bends rise with the smoke
    let side = Vec3::Z.cross(wind).normalize_or(Vec3::Y);
    let risen = -t / ROW_S + salt(fire, 2);
    for ring in &mut out {
        let u = ring.rows + risen;
        let hold = smooth(0.0, 0.1, ring.a);
        ring.c += (side * (TAU * (u / 3.1 + salt(fire, 12))).sin() + wind * (TAU * (u / 4.3 + salt(fire, 13))).sin())
            * 0.2
            * ring.r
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
                        0.72 + 0.6 * big,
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
    /// the biggest lobe's crown.
    fn at(&self, rows_up: f32, th: f32) -> f32 {
        let u = rows_up * self.scale + self.risen;
        let round = self.round as f32;
        let x = th / TAU * round;
        let i = (u.floor() - self.first).max(0.0) as usize;
        let mut sum = 0.0;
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
                if dist2 >= 1.0 {
                    continue;
                }
                // a dome with no edge: level on its crown and level where it ends, so the skin has no kink
                let dome = (1.0 - dist2 * (3.0 - 2.0 * dist2.sqrt())) * height;
                sum += dome.powi(4);
            }
        }
        sum.sqrt().sqrt().min(1.0)
    }
}

/// A column's skin: its points (Bevy frame), their normals, and their colours (rgb a share of the smoke's colour, a
/// the opacity), ring by ring from the foot, `SIDES` to a ring.
pub struct Skin {
    pub pos: Vec<[f32; 3]>,
    pub nor: Vec<[f32; 3]>,
    pub col: Vec<[f32; 4]>,
}

/// How far the skin's normals are turned up. Smoke is not a solid: light goes into it, so its shaded side is never as
/// dark as a wall's. Turned up, a column takes the sky's light all round and keeps its bands.
const SKYWARD: f32 = 0.7;

/// The way the skin faces at each of its points (design frame), from the skin itself, so the lobes shade round.
fn outward(p: &[Vec3]) -> Vec<Vec3> {
    let g = |j: usize, i: usize| p[j * SIDES + i % SIDES];
    let mut out = Vec::with_capacity(p.len());
    for j in 0..=RINGS {
        for i in 0..SIDES {
            let round = g(j, i + 1) - g(j, i + SIDES - 1);
            let up = g((j + 1).min(RINGS), i) - g(j.saturating_sub(1), i);
            out.push(round.cross(up).normalize_or(Vec3::Z));
        }
    }
    out
}

/// Fire `fire`'s whole skin at second `t`.
pub fn skin(foot: Vec3, fire: usize, shape: &Shape, wind: Vec3, t: f32) -> Skin {
    let shape = own(fire, shape);
    let n = (RINGS + 1) * SIDES;
    let mut p: Vec<Vec3> = Vec::with_capacity(n);
    let mut col = Vec::with_capacity(n);
    let side = Vec3::Z.cross(wind).normalize_or(Vec3::Y);
    let spine = spine(foot, fire, &shape, wind, t);
    let rows_top = spine[RINGS].rows;
    // the billows, five round the column, and under them the column's own girth: fuller on one side, leaner on
    // another
    let (billows, girth) = (lobes(fire, 0, 5, rows_top, t), lobes(fire, 1, 2, rows_top, t));
    let round: Vec<(f32, f32)> = (0..SIDES).map(|i| (TAU * i as f32 / SIDES as f32).sin_cos()).collect();
    // laid down it is a bank: wider across than it is tall
    let (wide, tall) = (1.0 + 0.5 * shape.lay, 1.0 - 0.4 * shape.lay);
    for j in 0..=RINGS {
        let Ring { c, r, a: along, rows } = spine[j];
        let tan = (spine[(j + 1).min(RINGS)].c - spine[j.saturating_sub(1)].c).normalize_or(Vec3::Z);
        // the ring's frame: across the wind and square to the column (one frame all the way up, so the skin never twists)
        let a = (side - tan * side.dot(tan)).normalize_or(Vec3::Y);
        let b = tan.cross(a);
        // soot at the foot, pale above; the upper part thins and is gone at the top
        let soot = smooth(0.02, 0.28, along);
        let fade = 1.0 - smooth(up(SOLID_RINGS), 1.0, along);
        // the billows are shallow at the foot (a tight rope of smoke) and deep higher up, and they smooth out as the
        // smoke thins (see-through lobes one over another would read as glass balls)
        let depth = (0.24 + 0.2 * smooth(0.0, 0.3, along)) * (0.35 + 0.65 * fade) * (1.0 - 0.25 * shape.lay);
        let twist = 4.0 * (TAU * (1.3 * along + salt(fire, 14))).sin() + TAU * salt(fire, 15);
        for i in 0..SIDES {
            let th = TAU * i as f32 / SIDES as f32;
            let l = billows.at(rows, th);
            let full = 0.82 + 0.36 * girth.at(rows, th) * smooth(0.03, 0.2, along);
            let (sin, cos) = round[i];
            p.push(c + (a * cos * wide + b * sin * tall) * r * full * (1.0 - depth + 1.5 * depth * l));
            // it thins in streamers that run up the column: some of its round is gone well before the rest
            let streamer = 0.7 * (0.5 + 0.5 * (3.0 * th + twist).sin()) + 0.3 * l.min(1.0);
            let alpha = ((0.6 * streamer + 0.4 - (1.0 - fade)) / 0.4).clamp(0.0, 1.0) * (0.3 + 0.7 * fade);
            // the creases a shade darker, painted in: the billows read on the side away from the sun too
            let shade = 0.8 + 0.2 * l.min(1.0);
            let k = |s: f32| (s + (1.0 - s) * soot) * shade;
            col.push([k(SOOT[0]), k(SOOT[1]), k(SOOT[2]), alpha]);
        }
    }
    let nor = outward(&p)
        .into_iter()
        .map(|out| to_bevy((out + Vec3::Z * SKYWARD).normalize_or(Vec3::Z)).to_array())
        .collect();
    Skin { pos: p.into_iter().map(|q| to_bevy(q).to_array()).collect(), nor, col }
}

/// The rings a part of the column takes from the skin: the solid part up to `SOLID_RINGS`, the veil from there.
fn rings(veil: bool) -> std::ops::RangeInclusive<usize> {
    if veil { SOLID_RINGS..=RINGS } else { 0..=SOLID_RINGS }
}

/// The triangles of a part with `rings` rings of quads, facing out.
fn indices(rings: usize) -> Vec<u32> {
    let mut idx = Vec::with_capacity(rings * SIDES * 6);
    let s = SIDES as u32;
    for j in 0..rings as u32 {
        for i in 0..s {
            let (a, b) = (j * s + i, j * s + (i + 1) % s);
            let (c, e) = (a + s, b + s);
            idx.extend([a, b, c, b, e, c]);
        }
    }
    idx
}

/// A part's share of a skin's points.
fn part<T: Copy>(all: &[T], veil: bool) -> Vec<T> {
    let r = rings(veil);
    all[r.start() * SIDES..(r.end() + 1) * SIDES].to_vec()
}

/// Spawns every fire's column under `root`.
pub fn spawn(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<CelMaterial>,
    cel: CelUniform,
    root: Entity,
) {
    let solid = materials.add(material(Paint::Smoke, cel));
    let see_through = materials.add(material(VEIL, cel));
    let raid = vetf_sim::raid_clock::RaidTime { tick: 0, hz: 120.0, seed: 0 };
    let (shape, wind) = pose(&raid);
    for (fire, foot) in feet().into_iter().enumerate() {
        let s = skin(foot, fire, &shape, wind, 0.0);
        for veil in [false, true] {
            let r = rings(veil);
            let pos = part(&s.pos, veil);
            let uvs = vec![[0.0f32, 0.0]; pos.len()];
            let mesh = Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::default())
                .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, pos)
                .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, part(&s.nor, veil))
                .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, uvs)
                .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, part(&s.col, veil))
                .with_inserted_indices(Indices::U32(indices(r.end() - r.start())));
            commands.spawn((
                Name::new(format!("Smoke column {fire}{}", if veil { " (veil)" } else { "" })),
                Column { fire, veil },
                Mesh3d(meshes.add(mesh)),
                MeshMaterial3d(if veil { see_through.clone() } else { solid.clone() }),
                Transform::default(),
                NotShadowCaster,
                ChildOf(root),
            ));
        }
    }
}

/// How often a column's skin is rebuilt (a second). Smoke is slow, and a skin is some thousand points: each column
/// takes its turn, so no frame rebuilds them all.
const REBUILD_HZ: f32 = 20.0;

/// The skins rebuilt this frame, by fire (`None`: not its turn), from [`build`] for [`animate`].
#[derive(Resource, Default)]
pub struct Skins(Vec<Option<Skin>>);

/// Builds the skins due at the raid's second: each column `REBUILD_HZ` times a second, in turn; all at once when the
/// clock jumps (a capture shot's tick), so a picture shows the smoke of its own moment. It touches no asset, so it
/// runs beside the frame's other systems.
pub fn build(
    level: Option<Res<CurrentLevel>>,
    columns: Query<(), With<Column>>,
    mut skins: ResMut<Skins>,
    mut turns: Local<(f32, Vec<f32>)>,
) {
    skins.0.clear();
    let Some(level) = level else { return };
    if !super::draws_own_art(&level.name) || columns.is_empty() {
        return;
    }
    let raid = level.world.raid_time();
    let t = raid.seconds();
    let feet = feet();
    let (before, turn) = &mut *turns;
    let jumped = (t - *before).abs() > 0.1 || turn.len() != feet.len();
    *before = t;
    turn.resize(feet.len(), f32::NAN);
    let (shape, wind) = pose(&raid);
    skins.0 = feet
        .iter()
        .enumerate()
        .map(|(fire, foot)| {
            let now = (t * REBUILD_HZ + fire as f32 / feet.len() as f32).floor();
            let due = jumped || turn[fire] != now;
            turn[fire] = now;
            due.then(|| skin(*foot, fire, &shape, wind, t))
        })
        .collect();
}

/// Puts the skins built this frame into the columns' meshes.
pub fn animate(mut meshes: ResMut<Assets<Mesh>>, columns: Query<(&Mesh3d, &Column)>, skins: Res<Skins>) {
    if !skins.0.iter().any(Option::is_some) {
        return;
    }
    for (mesh, col) in &columns {
        let Some(Some(s)) = skins.0.get(col.fire) else { continue };
        let Some(mut m) = meshes.get_mut(&mesh.0) else { continue };
        if let Some(VertexAttributeValues::Float32x3(p)) = m.attribute_mut(Mesh::ATTRIBUTE_POSITION) {
            *p = part(&s.pos, col.veil);
        }
        if let Some(VertexAttributeValues::Float32x3(n)) = m.attribute_mut(Mesh::ATTRIBUTE_NORMAL) {
            *n = part(&s.nor, col.veil);
        }
        if let Some(VertexAttributeValues::Float32x4(c)) = m.attribute_mut(Mesh::ATTRIBUTE_COLOR) {
            *c = part(&s.col, col.veil);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::harbour::mesh::to_design;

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

    /// A column rises, leans downwind, widens upward, is solid below and gone at its top, and moves.
    #[test]
    fn a_column_rises_bends_widens_thins_and_fades() {
        let wind = Vec3::X;
        for fire in 0..6 {
            for t in [0.0, 3.7, 41.0] {
                let s = skin(Vec3::ZERO, fire, &UP, wind, t);
                let (low, mid, top) = (ring(&s, 8), ring(&s, RINGS * 2 / 3), ring(&s, RINGS));
                assert!(centre(&top).z > 30.0 && centre(&mid).z > centre(&low).z + 15.0);
                assert!(centre(&top).x > centre(&low).x + 12.0, "it leans downwind");
                assert!(width(&mid) > 1.8 * width(&low), "it widens");
                // solid up to the seam, then thinner and thinner, and nothing at the top
                assert!(s.col[..=SOLID_RINGS * SIDES].iter().all(|c| c[3] == 1.0));
                let a = |j: usize| (0..SIDES).map(|i| s.col[j * SIDES + i][3]).sum::<f32>() / SIDES as f32;
                assert!(a(RINGS * 3 / 4) < 0.75 && a(RINGS * 3 / 4) > a(RINGS * 9 / 10));
                assert!(s.col[RINGS * SIDES..].iter().all(|c| c[3] == 0.0));
                // sooty at the foot, the smoke's own colour above
                assert!(s.col[0][0] < 0.4 && s.col[SOLID_RINGS * SIDES][0] > 0.75);
            }
            let (a, b) = (skin(Vec3::ZERO, fire, &UP, wind, 10.0), skin(Vec3::ZERO, fire, &UP, wind, 10.5));
            assert!(a.pos.iter().zip(&b.pos).any(|(p, q)| Vec3::from_array(*p).distance(Vec3::from_array(*q)) > 0.2));
        }
        // laid down in the smoke-down, it stays low and runs a long way
        let s = skin(Vec3::ZERO, 0, &DOWN, wind, 5.0);
        let top = centre(&ring(&s, RINGS));
        assert!(top.z < 12.0 && top.x > 25.0, "{top}");
    }

    /// No face of a column is large, so none reads as a facet: under half a metre in the first metres over the fire
    /// (where a player stands beside it), under 1.5 m where the column is solid, and under 2.2 m anywhere.
    #[test]
    fn no_big_facets() {
        for (shape, fire, t) in [(UP, 2, 7.0), (UP, 5, 120.3), (DOWN, 1, 33.0)] {
            let s = skin(Vec3::ZERO, fire, &shape, Vec3::X, t);
            let p: Vec<Vec3> = s.pos.iter().map(|a| Vec3::from_array(*a)).collect();
            for j in 0..RINGS {
                let most = if j < 10 {
                    0.5
                } else if j < SOLID_RINGS {
                    1.5
                } else {
                    2.2
                };
                for i in 0..SIDES {
                    let a = p[j * SIDES + i];
                    let (round, along) =
                        (a.distance(p[j * SIDES + (i + 1) % SIDES]), a.distance(p[(j + 1) * SIDES + i]));
                    assert!(round < most && along < most, "{shape:?} ring {j}: {round} round, {along} along");
                }
            }
        }
    }

    /// Every face looks outward (Bevy culls the others) and the skin's own normals point the way the faces do.
    #[test]
    fn the_skin_faces_out() {
        let s = skin(Vec3::new(5.0, 9.0, 0.0), 3, &UP, Vec3::X, 12.0);
        let p: Vec<Vec3> = s.pos.iter().map(|a| Vec3::from_array(*a)).collect();
        let nor: Vec<Vec3> = outward(&p.iter().map(|q| to_design(*q)).collect::<Vec<_>>());
        let idx = indices(RINGS);
        let mut inward = 0;
        for t in idx.chunks(3) {
            let [a, b, c] = [t[0], t[1], t[2]].map(|i| p[i as usize]);
            let face = (b - a).cross(c - a);
            // (not the slivers deep in a crease)
            if face.length() < 0.05 {
                continue;
            }
            let j = t[0] as usize / SIDES;
            let mid: Vec3 = (0..SIDES).map(|i| p[j * SIDES + i]).sum::<Vec3>() / SIDES as f32;
            let out = (a + b + c) / 3.0 - mid;
            if face.dot(out) < 0.0 {
                inward += 1;
            }
            let dot = to_bevy(nor[t[0] as usize]).dot(face.normalize());
            assert!(dot > -0.2, "a normal against its face: {dot} at ring {j}, face {}", face.length());
            // the shaded normal is the same one turned up: never below the skin
            let shaded = Vec3::from_array(s.nor[t[0] as usize]);
            assert!(shaded.dot(to_bevy(nor[t[0] as usize])) > 0.0);
        }
        assert!(inward * 50 < idx.len() / 3, "{inward} faces of {} look inward", idx.len() / 3);
    }

    /// Writes two fires' columns at three moments as OBJ for a look in Blender (`SMOKE_PREVIEW=<folder>`): the solid
    /// part, and the veil where it is more than a third opaque (an OBJ has no opacity).
    #[test]
    #[ignore = "SMOKE_PREVIEW=<folder> cargo test -p vetf_map_hullfall_art export_smoke_preview -- --ignored"]
    fn export_smoke_preview() {
        let dir = std::path::PathBuf::from(std::env::var("SMOKE_PREVIEW").expect("SMOKE_PREVIEW=<folder>"));
        let (mut pos, mut nor, mut idx, mut vpos, mut vnor, mut vidx) =
            (vec![], vec![], vec![], vec![], vec![], vec![]);
        for (k, (fire, t, shape)) in
            [(0, 0.0, UP), (1, 7.0, UP), (2, 33.0, UP), (3, 12.0, DOWN)].into_iter().enumerate()
        {
            let s = skin(Vec3::new(k as f32 * 26.0, 0.0, 0.0), fire, &shape, Vec3::X, t);
            for veil in [false, true] {
                let (p, n, c) = (part(&s.pos, veil), part(&s.nor, veil), part(&s.col, veil));
                let r = rings(veil);
                let (op, on, oi) =
                    if veil { (&mut vpos, &mut vnor, &mut vidx) } else { (&mut pos, &mut nor, &mut idx) };
                let base = op.len() as u32;
                for t in indices(r.end() - r.start()).chunks(3) {
                    if t.iter().all(|&i| c[i as usize][3] > 0.33) {
                        oi.extend(t.iter().map(|i| i + base));
                    }
                }
                op.extend(p);
                on.extend(n);
            }
        }
        crate::preview::write_raw_obj(
            &dir,
            "smoke",
            &[("solid", [0.66, 0.62, 0.6], &pos, &nor, &idx), ("veil", [0.8, 0.78, 0.76], &vpos, &vnor, &vidx)],
        );
    }

    /// How long a frame's six skins take (it is rebuilt every frame).
    #[test]
    #[ignore = "prints a time"]
    fn time_a_frame() {
        let start = std::time::Instant::now();
        for k in 0..20 {
            for fire in 0..6 {
                std::hint::black_box(skin(Vec3::ZERO, fire, &UP, Vec3::X, k as f32 * 0.37));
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
