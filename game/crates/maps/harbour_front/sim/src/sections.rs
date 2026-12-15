//! The port's deathmatch sections (`game/assets/data/new_maps/harbour_front_sections.ron`): each is a map id of its own
//! whose level is the whole port's, closed round a part of it. The level keeps the port's name, so its art, light,
//! minimap and movers are the port's; the closed gates are the section's own dressing
//! ([`crate::maps::registry::MapDef::base`]).

use crate::level::{Level, SpawnPoint, Team};
use crate::maps::registry::{self, MapDef};
use crate::maps::{Rect, design};
use crate::movement::collision::{Brush, BrushKind};
use glam::{Vec2, Vec3};
use serde::Deserialize;

const RON: &str = include_str!("../../../../../assets/data/new_maps/harbour_front_sections.ron");
/// How far the clip round a section reaches under the ground and the hold, its thickness.
const LOW: f32 = -6.0;
const CLIP_T: f32 = 0.3;
/// A standing player's eyes over their feet.
const EYE_M: f32 = 1.6;

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Sections {
    pub spawn_gap_m: f32,
    pub spawns_a_team: usize,
    pub sections: Vec<Section>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Section {
    pub id: String,
    pub area: Vec<(f32, f32, f32, f32)>,
    pub a: Vec<(f32, f32, f32, f32, f32)>,
    pub b: Vec<(f32, f32, f32, f32, f32)>,
}

impl Sections {
    pub fn embedded() -> Self {
        ron::from_str(RON).expect("game/assets/data/new_maps/harbour_front_sections.ron is valid")
    }
}

impl Section {
    pub fn rects(&self) -> Vec<Rect> {
        self.area.iter().map(|&(x0, y0, x1, y1)| Rect::new(x0, y0, x1, y1)).collect()
    }

    /// The clip round the area: a strip outside every edge, left out where another of its rects is.
    pub fn outline(&self) -> Vec<Rect> {
        let area = self.rects();
        let t = CLIP_T;
        let mut out = Vec::new();
        for r in &area {
            let mut strips = vec![
                Rect::new(r.x0 - t, r.y0 - t, r.x1 + t, r.y0),
                Rect::new(r.x0 - t, r.y1, r.x1 + t, r.y1 + t),
                Rect::new(r.x0 - t, r.y0, r.x0, r.y1),
                Rect::new(r.x1, r.y0, r.x1 + t, r.y1),
            ];
            for o in &area {
                strips = strips.iter().flat_map(|s| s.subtract(o)).collect();
            }
            out.extend(strips);
        }
        out
    }

    fn spawns(&self, level: &Level, data: &Sections) -> Vec<SpawnPoint> {
        // a standing player's box
        let half = Vec3::new(0.35, 0.9, 0.35);
        let area = self.rects();
        let n = area.len() as f32;
        let mid = area.iter().fold(Vec2::ZERO, |m, r| m + Vec2::new(r.x0 + r.x1, r.y0 + r.y1) / 2.0 / n);
        let mut free: [Vec<(Vec3, Vec2)>; 2] = Default::default();
        for (free, rects) in free.iter_mut().zip([&self.a, &self.b]) {
            for &(x0, y0, x1, y1, z) in rects {
                let steps = |len: f32| (len / data.spawn_gap_m).floor() as usize;
                for i in 0..=steps(x1 - x0) {
                    for j in 0..=steps(y1 - y0) {
                        let (x, y) = (x0 + i as f32 * data.spawn_gap_m, y0 + j as f32 * data.spawn_gap_m);
                        let feet = design(x, y, z);
                        let at = feet + Vec3::Y * (half.y + 0.05);
                        let floor = level.world.trace_box(at, at - Vec3::Y * 0.2, half);
                        if level.world.box_free(at, half + Vec3::new(0.2, 0.0, 0.2)) && floor.hit() && floor.walkable {
                            free.push((feet, Vec2::new(x, y)));
                        }
                    }
                }
            }
        }
        drop_seen(level, &mut free);
        let mut out = Vec::new();
        for (team, free) in [Team::A, Team::B].into_iter().zip(&free) {
            // evenly through what is free
            let k = data.spawns_a_team.min(free.len());
            for i in 0..k {
                let (pos, at) = free[i * free.len() / k];
                let to = mid - at;
                let yaw = crate::maps::design_yaw(to.y.atan2(to.x).to_degrees());
                out.push(SpawnPoint { pos, yaw, team: Some(team) });
            }
        }
        out
    }
}

/// Leaves out the points that see one of the other team's, the worst first, until none does.
fn drop_seen(level: &Level, free: &mut [Vec<(Vec3, Vec2)>; 2]) {
    let eye = Vec3::Y * EYE_M;
    let [a, b] = free;
    let mut pairs: Vec<(usize, usize)> = (0..a.len())
        .flat_map(|i| (0..b.len()).map(move |j| (i, j)))
        .filter(|&(i, j)| level.world.line_of_sight(a[i].0 + eye, b[j].0 + eye))
        .collect();
    let (mut out_a, mut out_b) = (vec![false; a.len()], vec![false; b.len()]);
    while !pairs.is_empty() {
        let seen_a = |i: usize| pairs.iter().filter(|p| p.0 == i).count();
        let seen_b = |j: usize| pairs.iter().filter(|p| p.1 == j).count();
        let i = (0..a.len()).max_by_key(|&i| seen_a(i)).unwrap_or(0);
        let j = (0..b.len()).max_by_key(|&j| seen_b(j)).unwrap_or(0);
        if seen_a(i) >= seen_b(j) {
            out_a[i] = true;
            pairs.retain(|p| p.0 != i);
        } else {
            out_b[j] = true;
            pairs.retain(|p| p.1 != j);
        }
    }
    let mut k = out_a.iter();
    a.retain(|_| !k.next().unwrap());
    let mut k = out_b.iter();
    b.retain(|_| !k.next().unwrap());
}

/// The area of the section `level` is (by the clip round it), none for the whole port.
pub fn area_of(level: &Level) -> Option<Vec<Rect>> {
    let s = Sections::embedded().sections.into_iter().find(|s| {
        let first = s.outline()[0].bevy_box(LOW, super::layout::CEILING);
        level.world.brushes.iter().any(|b| b.kind == BrushKind::PlayerClip && (b.min, b.max) == first)
    })?;
    Some(s.rects())
}

/// The section `id`'s level.
pub fn build(id: &str) -> Option<Level> {
    let data = Sections::embedded();
    let s = data.sections.iter().find(|s| s.id == id)?;
    let mut level = super::build()?;
    if !s.a.is_empty() {
        // a truck standing in the way at the start is no cover: it drives off
        level.world.set_scripted(Vec::new(), Vec::new());
        level.spawns = s.spawns(&level, &data);
        let (brushes, moved) = super::movers_at(0, 60.0);
        level.world.set_scripted(brushes, moved);
    }
    for r in s.outline() {
        let (a, b) = r.bevy_box(LOW, super::layout::CEILING);
        level.world.push(Brush::cuboid(a, b, BrushKind::PlayerClip));
    }
    level.world.build_index();
    Some(level)
}

macro_rules! section {
    ($id:literal) => {
        MapDef { id: $id, build: || build($id), base: Some(super::MAP_ID), ..super::DEF }
    };
}

/// The sections as the map registry knows them, in the RON's order.
pub static DEFS: [MapDef; 5] = [
    section!("harbour_front_yard"),
    section!("harbour_front_customs"),
    section!("harbour_front_ship"),
    section!("harbour_front_cranes"),
    section!("harbour_front_freight"),
];

pub(super) fn register() {
    for d in &DEFS {
        registry::register(d);
    }
}
