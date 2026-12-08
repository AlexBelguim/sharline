//! The battle royale's loot points (DIRECTION_LOG 40: "loot boxes and containers, plus spawn places where it just spawns
//! on the floor"). The boxes, their tickets, rarities and pools are `loot_boxes.ron`'s (`crate::loot::boxes`); this is
//! where they stand on Landfall Valley.
//!
//! - **The plan** ([`LootPlan`], `battle_royale.ron` `loot`): how many boxes of each type and how many ground spots each
//!   kind of place gets (the hot zone most, then the sites, then the small places), within a radius of its point on the
//!   map; plus spots scattered over land covers (roads for the road stops, the woods for the camps, the fields).
//! - **The spots** ([`SpotsFile`], `game/assets/data/br_landfall_loot.ron`): every box and ground spot with its id,
//!   type and position, written by `cargo run -p vetf_sim --example make_br_loot --release` from the plan and the map
//!   (in and around buildings: a spot is the first floor under a point a little over the ground, so a house's floor
//!   counts and its roof does not). Kept in the data folder, apart from the map's own files, which its pipeline
//!   rewrites.
//! - **A spot fits** ([`spot_fits`]) when it stands on a floor or the ground, not in water, with room for a standing body
//!   over it: the map's later dressing (cars, bales, fences) is checked by the test that runs it on every spot.

use crate::minimap::{Poi, PoiKind};
use crate::movement::collision::CollisionWorld;
use crate::rng::SplitMix;
use crate::royale::circle::Area;
use glam::{Vec2, Vec3};
use serde::{Deserialize, Serialize};

/// How many of each `loot_boxes.ron` box type: (box id, count).
pub type Counts = Vec<(String, u16)>;

/// One kind of place's loot: around each map point of that kind (`minimap.ron` points of interest).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PlaceRule {
    pub kind: PoiKind,
    pub radius_m: f32,
    /// Containers (box types of kind Container) and ground spots (box types of kind Ground), per place.
    pub boxes: Counts,
}

/// Spots scattered over land covers (the terrain's cover classes, by name).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ScatterRule {
    pub name: String,
    pub covers: Vec<String>,
    pub boxes: Counts,
}

/// `battle_royale.ron` `loot`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct LootPlan {
    /// The spots file (in the data folder) the generator writes and the host reads.
    pub spots_file: String,
    pub places: Vec<PlaceRule>,
    pub scatter: Vec<ScatterRule>,
    /// No two spots nearer than this.
    pub min_spacing_m: f32,
    /// The generator's seed.
    pub seed: u64,
    /// Where on a floor a box or loose loot goes (DIRECTION_LOG 47: "the placement of the drops ... need to make
    /// sense").
    #[serde(default)]
    pub placing: Placing,
}

/// How the generator chooses among the floors it finds (see [`plan_spots`]).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Placing {
    /// The box types that are loose items on the floor; every other type is a container.
    pub ground: Vec<String>,
    /// Containers that take the hardest spots to reach first: upstairs, then indoors.
    pub prized: Vec<String>,
    /// Points tried per box of a place or a scatter rule.
    pub samples_per_box: u32,
    /// Something solid this near beside a spot (a wall, a car, a crate) is what a container stands against; it
    /// then stands `wall_gap_m` off it, its back to it.
    pub wall_reach_m: f32,
    pub wall_gap_m: f32,
    /// A spot is under a roof when something is over it within this height.
    pub roof_m: f32,
    /// Floors are looked for up to this high over the ground (the upper floors of a building).
    pub upper_m: f32,
    /// Two spots under a roof may be this near (rooms are small); any other pair keeps `min_spacing_m`.
    pub indoor_spacing_m: f32,
}

impl Default for Placing {
    fn default() -> Self {
        Self {
            ground: vec!["br_ground".into(), "br_ground_gun".into()],
            prized: vec!["br_cache".into(), "br_weapon".into()],
            samples_per_box: 80,
            wall_reach_m: 1.5,
            wall_gap_m: 0.5,
            roof_m: 7.0,
            upper_m: 11.0,
            indoor_spacing_m: 2.2,
        }
    }
}

/// Where a spot stands, from the best to the plainest (what the generator prefers, and reports).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum Standing {
    /// On an upper floor, under a roof.
    Upstairs,
    /// On the ground floor, under a roof.
    Indoors,
    /// In the open, against something solid (a wall, a car, a crate).
    Against,
    /// In the open, nothing near.
    Open,
}

/// One loot spot: its id (the key of its roll with the match seed), its box type, where it stands, which way it faces
/// and the place it belongs to.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Spot {
    pub id: String,
    pub kind: String,
    /// Bevy world (x, y, z): the floor under it.
    pub at: [f32; 3],
    pub yaw: f32,
    pub place: String,
}

impl Spot {
    pub fn pos(&self) -> Vec3 {
        Vec3::from_array(self.at)
    }
}

/// The spots file.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SpotsFile {
    pub map_id: String,
    #[serde(default)]
    pub generator: String,
    pub spots: Vec<Spot>,
}

impl SpotsFile {
    pub fn parse(text: &str) -> Result<Self, String> {
        ron::from_str(text).map_err(|e| format!("battle royale loot spots: {e}"))
    }

    /// The file's text (RON, with a header).
    pub fn to_ron(&self) -> String {
        let cfg = ron::ser::PrettyConfig::new().depth_limit(2).struct_names(false);
        let body = ron::ser::to_string_pretty(self, cfg).expect("loot spots serialize");
        format!(
            "// The battle royale's loot spots on Landfall Valley (vetf_sim::royale::loot; DIRECTION_LOG 40): every box and\n\
             // ground spot, its loot_boxes.ron box type and where it stands (Bevy world metres).\n\
             // GENERATED from battle_royale.ron `loot` and the map: run the generator again after the map changes:\n\
             //   cd game && cargo run -p vetf_sim --example make_br_loot --release\n\
             // (a test checks every spot still stands on open floor; hand edits are fine until the next run).\n{body}\n"
        )
    }
}

/// The standing body a spot must have room for (half sizes), and how far over the ground a floor is looked for.
const BODY_HALF: Vec3 = Vec3::new(0.3, 0.85, 0.3);
const FLOOR_PROBE_M: f32 = 2.2;

/// The first floor under map point `p` a little over the ground (a house's floor, a deck, the ground; never a roof),
/// if any.
pub fn find_floor(world: &CollisionWorld, p: Vec2) -> Option<f32> {
    let terrain = world.terrain.as_ref()?;
    let probe = Vec3::new(p.x, 0.0, p.y);
    let ground = terrain.height_at(probe);
    let top = ground.map_or(terrain.height_range().1 + 3.0, |g| g + FLOOR_PROBE_M);
    let bottom = ground.map_or(terrain.floor(), |g| g - 3.0);
    let thin = Vec3::new(0.15, 0.04, 0.15);
    let t = world.trace_box(Vec3::new(p.x, top, p.y), Vec3::new(p.x, bottom, p.y), thin);
    (t.hit() && !t.start_solid && t.normal.y > 0.8).then_some(t.end.y - thin.y)
}

/// Whether a spot at `at` (its floor point) still fits: a floor right under it, not water, and room for a standing body
/// (and so for a box or the loose items) over it.
pub fn spot_fits(world: &CollisionWorld, water: &dyn Fn(Vec3) -> bool, at: Vec3) -> bool {
    let thin = Vec3::new(0.15, 0.04, 0.15);
    let t = world.trace_box(at + Vec3::Y * 0.6, at - Vec3::Y * 0.6, thin);
    let floor = t.hit() && !t.start_solid && t.normal.y > 0.8 && ((t.end.y - thin.y) - at.y).abs() <= 0.25;
    floor && !water(at) && world.box_free(at + Vec3::Y * (BODY_HALF.y + 0.08), BODY_HALF)
}

/// The floors over map point `p`: the first one a little over the ground ([`find_floor`]), then any floor above it up
/// to `upper_m` over the ground (a building's upper storeys; also its roof, which [`standing`] tells apart: nothing is
/// over a roof).
pub fn floors_at(world: &CollisionWorld, p: Vec2, upper_m: f32) -> Vec<f32> {
    let mut floors: Vec<f32> = find_floor(world, p).into_iter().collect();
    let Some(ground) = world.terrain.as_ref().and_then(|t| t.height_at(Vec3::new(p.x, 0.0, p.y))) else {
        return floors;
    };
    let thin = Vec3::new(0.15, 0.04, 0.15);
    let stop = ground + FLOOR_PROBE_M;
    let mut top = ground + upper_m.max(FLOOR_PROBE_M);
    for _ in 0..10 {
        if top <= stop {
            break;
        }
        let t = world.trace_box(Vec3::new(p.x, top, p.y), Vec3::new(p.x, stop, p.y), thin);
        if !t.hit() {
            break;
        }
        if !t.start_solid && t.normal.y > 0.8 {
            floors.push(t.end.y - thin.y);
        }
        // On down, from under this slab.
        top = t.end.y - 0.5;
    }
    floors
}

/// What is solid beside a spot, within `reach`: the way to the nearest of eight directions (on the map plane, unit)
/// and how far it is. A wall, a car, a crate: anything a body cannot walk through at knee height.
pub fn beside(world: &CollisionWorld, at: Vec3, reach: f32) -> Option<(Vec2, f32)> {
    let half = Vec3::new(0.08, 0.2, 0.08);
    let from = at + Vec3::Y * 0.6;
    let mut best: Option<(Vec2, f32)> = None;
    for k in 0..8 {
        let a = k as f32 * std::f32::consts::FRAC_PI_4;
        let dir = Vec2::new(a.cos(), a.sin());
        let t = world.trace_box(from, from + Vec3::new(dir.x, 0.0, dir.y) * reach, half);
        if t.hit() && !t.start_solid && t.normal.y.abs() < 0.5 {
            let d = t.fraction * reach;
            if best.is_none_or(|(_, b)| d < b) {
                best = Some((dir, d));
            }
        }
    }
    best
}

/// Whether something is over a spot within `roof_m` (a ceiling, a roof, a deck).
pub fn roofed(world: &CollisionWorld, at: Vec3, roof_m: f32) -> bool {
    let thin = Vec3::new(0.1, 0.04, 0.1);
    let from = at + Vec3::Y * (BODY_HALF.y * 2.0 + 0.15);
    let t = world.trace_box(from, at + Vec3::Y * roof_m.max(2.5), thin);
    t.hit() && !t.start_solid
}

/// The floor goes on level around a spot (half a pace each way): not the top of a cabinet, a car or a beam.
fn level_around(world: &CollisionWorld, at: Vec3) -> bool {
    let thin = Vec3::new(0.1, 0.04, 0.1);
    [Vec2::X, Vec2::NEG_X, Vec2::Y, Vec2::NEG_Y].iter().all(|d| {
        let q = at + Vec3::new(d.x, 0.0, d.y) * 0.45;
        let t = world.trace_box(q + Vec3::Y * 0.5, q - Vec3::Y * 0.5, thin);
        t.hit() && !t.start_solid && t.normal.y > 0.8 && ((t.end.y - thin.y) - at.y).abs() <= 0.12
    })
}

/// Where a spot stands (see [`Standing`]). `ground` is the terrain's height under it, if there is terrain.
pub fn standing(world: &CollisionWorld, placing: &Placing, at: Vec3) -> Standing {
    let ground = world.terrain.as_ref().and_then(|t| t.height_at(at));
    let under_roof = roofed(world, at, placing.roof_m);
    let upper = ground.is_some_and(|g| at.y > g + FLOOR_PROBE_M);
    match (under_roof, upper) {
        (true, true) => Standing::Upstairs,
        (true, false) => Standing::Indoors,
        _ if beside(world, at, placing.wall_reach_m).is_some() => Standing::Against,
        _ => Standing::Open,
    }
}

/// A floor point the generator may use, with what it found there.
#[derive(Debug, Clone, Copy)]
struct Candidate {
    at: Vec3,
    standing: Standing,
    /// The way to what is solid beside it, and how far.
    beside: Option<(Vec2, f32)>,
}

/// A box's yaw with its back to what is `toward`: its front (local +Z, the art's front) faces away from it.
fn yaw_away_from(toward: Vec2) -> f32 {
    (-toward.x).atan2(-toward.y).rem_euclid(std::f32::consts::TAU)
}

/// The places' and the scatter's spots (see the module doc): each place gets its rule's boxes on fitting floors within
/// its radius, the scatter's on its covers anywhere in `area`.
///
/// Loot lies where someone would have put it (`plan.placing`):
/// - **Containers** stand against something, their back to it: indoors against a wall first, then on an upper floor,
///   then outdoors against a wall, a car or a crate; in the open only where a place has nothing else. The **prized**
///   ones (the high-tier case, the weapon case) take the upper floors first, then the rooms.
/// - **Loose loot** lies under a roof first, then beside something, then in the open.
/// - **The scatter** (road stops, the woods, the fields) stays outdoors: beside something (a car, a shelter, a bale, a
///   trunk) first, then in the open. The places have the buildings.
/// - A roof top is never a floor (nothing is over it), nor is the top of a cabinet or a car.
/// - Spots keep `min_spacing_m` apart; two under a roof may be `indoor_spacing_m` apart.
///
/// `cover` names the land cover at a map point. Deterministic for the plan's seed.
pub fn plan_spots(
    world: &CollisionWorld,
    water: &dyn Fn(Vec3) -> bool,
    cover: &dyn Fn(Vec2) -> Option<String>,
    area: &Area,
    plan: &LootPlan,
    pois: &[Poi],
) -> Vec<Spot> {
    let placing = &plan.placing;
    let mut rng = SplitMix::from_parts(&[plan.seed, 0x4252_4c4f_4f54]);
    let mut spots: Vec<Spot> = Vec::new();
    // Which spots are under a roof (for the spacing).
    let mut under_roof: Vec<bool> = Vec::new();
    // To the centimetre (the file stays readable), checked as written.
    let cm = |v: f32| (v * 100.0).round() / 100.0;
    let cm3 = |v: Vec3| Vec3::new(cm(v.x), cm(v.y), cm(v.z));

    // Every fitting floor over the points `sample` gives, with what stands there.
    let candidates = |rng: &mut SplitMix, sample: &dyn Fn(&mut SplitMix) -> Vec2, points: u32| -> Vec<Candidate> {
        let mut out = Vec::new();
        for _ in 0..points {
            let p = sample(rng);
            if !area.contains(p) {
                continue;
            }
            for y in floors_at(world, p, placing.upper_m) {
                let at = cm3(Vec3::new(p.x, y, p.y));
                if !spot_fits(world, water, at) || !level_around(world, at) {
                    continue;
                }
                let st = standing(world, placing, at);
                let upper =
                    world.terrain.as_ref().and_then(|t| t.height_at(at)).is_some_and(|g| at.y > g + FLOOR_PROBE_M);
                // Up there without a roof over it: a roof top, a truck, a tank.
                if upper && st != Standing::Upstairs {
                    continue;
                }
                out.push(Candidate { at, standing: st, beside: beside(world, at, placing.wall_reach_m) });
            }
        }
        out
    };

    // The classes a box of `kind` takes its spot from, best first: (where it stands, whether it must be beside
    // something).
    // The scatter is outdoors (road stops, the woods' clearings, the fields): the places have the buildings.
    let wants = |kind: &str, outdoors: bool| -> Vec<(Standing, bool)> {
        use Standing::*;
        if outdoors {
            vec![(Against, true), (Open, false)]
        } else if placing.ground.iter().any(|g| g == kind) {
            vec![(Indoors, false), (Upstairs, false), (Against, true), (Open, false)]
        } else if placing.prized.iter().any(|g| g == kind) {
            vec![(Upstairs, true), (Upstairs, false), (Indoors, true), (Indoors, false), (Against, true), (Open, false)]
        } else {
            vec![(Indoors, true), (Upstairs, true), (Against, true), (Indoors, false), (Upstairs, false), (Open, false)]
        }
    };

    // Put one box of `kind` on the best free candidate; a container moves up to what it stands against.
    let mut put = |spots: &mut Vec<Spot>,
                   rng: &mut SplitMix,
                   pool: &mut Vec<Candidate>,
                   kind: &str,
                   (name, id, outdoors): (&str, &str, bool)| {
        let container = !placing.ground.iter().any(|g| g == kind);
        for (want, need_beside) in wants(kind, outdoors) {
            let mut i = 0;
            while i < pool.len() {
                let c = pool[i];
                i += 1;
                if c.standing != want || (need_beside && c.beside.is_none()) {
                    continue;
                }
                let (mut at, mut yaw) = (c.at, cm(rng.next_f32() * std::f32::consts::TAU));
                if let (true, Some((toward, dist))) = (container, c.beside) {
                    // Up to it, its back to it.
                    let step = dist - placing.wall_gap_m;
                    let moved = cm3(c.at + Vec3::new(toward.x, 0.0, toward.y) * step);
                    if spot_fits(world, water, moved) {
                        at = moved;
                    } else if !spot_fits(world, water, at) {
                        continue;
                    }
                    yaw = cm(yaw_away_from(toward));
                }
                let roof = c.standing <= Standing::Indoors;
                let p = Vec2::new(at.x, at.z);
                let near = spots.iter().zip(under_roof.iter()).any(|(s, s_roof)| {
                    let gap = if roof && *s_roof { placing.indoor_spacing_m } else { plan.min_spacing_m };
                    // Floors over one another are apart.
                    Vec2::new(s.at[0], s.at[2]).distance(p) < gap && (s.at[1] - at.y).abs() < 2.0
                });
                if near {
                    continue;
                }
                pool.swap_remove(i - 1);
                spots.push(Spot {
                    id: id.to_string(),
                    kind: kind.to_string(),
                    at: at.to_array(),
                    yaw,
                    place: name.to_string(),
                });
                under_roof.push(roof);
                return;
            }
        }
    };

    // The prized containers choose first, then the other containers, then the loose loot.
    let order = |boxes: &Counts| -> Vec<(usize, String)> {
        let rank = |k: &str| {
            if placing.prized.iter().any(|g| g == k) {
                0
            } else if placing.ground.iter().any(|g| g == k) {
                2
            } else {
                1
            }
        };
        let mut all: Vec<(usize, String)> = Vec::new();
        let mut n = 0;
        for (kind, count) in boxes {
            for _ in 0..*count {
                n += 1;
                all.push((n, kind.clone()));
            }
        }
        all.sort_by_key(|(n, k)| (rank(k), *n));
        all
    };

    for poi in pois {
        let Some(rule) = plan.places.iter().find(|r| r.kind == poi.kind) else { continue };
        let centre = Vec2::from_array(poi.at);
        let r = rule.radius_m;
        let sample = |rng: &mut SplitMix| {
            let d = r * rng.next_f32().sqrt();
            let a = rng.next_f32() * std::f32::consts::TAU;
            centre + Vec2::new(a.cos(), a.sin()) * d
        };
        let total: u32 = rule.boxes.iter().map(|(_, c)| *c as u32).sum();
        let mut pool = candidates(&mut rng, &sample, total * placing.samples_per_box.max(1));
        for (n, kind) in order(&rule.boxes) {
            let id = format!("br_{}_{n:02}", poi.id.to_ascii_lowercase());
            put(&mut spots, &mut rng, &mut pool, &kind, (&poi.name, &id, false));
        }
    }
    for rule in &plan.scatter {
        let sample = |rng: &mut SplitMix| {
            for _ in 0..400 {
                let p = area.random(rng);
                if cover(p).is_some_and(|c| rule.covers.contains(&c)) {
                    return p;
                }
            }
            area.random(rng)
        };
        let total: u32 = rule.boxes.iter().map(|(_, c)| *c as u32).sum();
        let mut pool = candidates(&mut rng, &sample, total * placing.samples_per_box.max(1));
        let name = rule.name.to_uppercase();
        for (n, kind) in order(&rule.boxes) {
            let id = format!("br_{}_{n:03}", rule.name.to_ascii_lowercase());
            put(&mut spots, &mut rng, &mut pool, &kind, (&name, &id, true));
        }
    }
    spots
}

impl LootPlan {
    pub fn validate(&self) -> Result<(), String> {
        let ok = self.min_spacing_m >= 0.0
            && !self.spots_file.trim().is_empty()
            && self.places.iter().all(|p| p.radius_m > 0.0 && !p.boxes.is_empty())
            && self.scatter.iter().all(|s| !s.covers.is_empty() && !s.boxes.is_empty());
        if !ok {
            return Err("battle_royale.ron loot: a spots file, place radii, boxes and covers".into());
        }
        let p = &self.placing;
        let pos = |x: f32| x.is_finite() && x > 0.0;
        let placing_ok = p.samples_per_box >= 1
            && pos(p.wall_reach_m)
            && pos(p.wall_gap_m)
            && p.wall_gap_m < p.wall_reach_m
            && p.wall_gap_m >= BODY_HALF.x
            && pos(p.roof_m)
            && pos(p.upper_m)
            && p.indoor_spacing_m.is_finite()
            && p.indoor_spacing_m >= 0.0;
        if placing_ok {
            Ok(())
        } else {
            Err("battle_royale.ron loot.placing: samples_per_box 1 or more, wall_gap_m at least a body's half width and \
                 under wall_reach_m, roof_m and upper_m above 0"
                .into())
        }
    }

    /// Every box type the plan names (to check against `loot_boxes.ron`).
    pub fn box_types(&self) -> impl Iterator<Item = &str> {
        self.places
            .iter()
            .flat_map(|p| p.boxes.iter())
            .chain(self.scatter.iter().flat_map(|s| s.boxes.iter()))
            .map(|(k, _)| k.as_str())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::movement::collision::{Brush, BrushKind, Heightfield, TerrainRef};
    use std::sync::Arc;

    /// A 100 x 100 m flat map with a closed hut (floor raised 0.3 m, a roof at 3 m) and a car.
    fn world() -> CollisionWorld {
        let n = 101;
        let hf = Heightfield::new([0.0, 0.0], 1.0, n, n, vec![0.0; n * n], |_| false).unwrap();
        let mut w = CollisionWorld::default();
        w.terrain = Some(TerrainRef(Arc::new(hf)));
        w.push(Brush::cuboid(Vec3::new(40.0, 0.0, -60.0), Vec3::new(50.0, 0.3, -50.0), BrushKind::Solid));
        w.push(Brush::cuboid(Vec3::new(40.0, 3.0, -60.0), Vec3::new(50.0, 3.3, -50.0), BrushKind::Solid));
        w.push(Brush::cuboid(Vec3::new(20.0, 0.0, -21.0), Vec3::new(24.5, 1.5, -19.0), BrushKind::Solid));
        w.build_index();
        w
    }

    /// A floor is the ground in the open and the hut's floor inside it (not its roof); a spot fits in the open and in
    /// the hut, not in the car, not in water, and not off its floor.
    #[test]
    fn spots_stand_on_floors_with_room() {
        let w = world();
        let dry = |_: Vec3| false;
        assert!((find_floor(&w, Vec2::new(10.0, -10.0)).unwrap() - 0.0).abs() < 0.01);
        assert!((find_floor(&w, Vec2::new(45.0, -55.0)).unwrap() - 0.3).abs() < 0.01, "the hut's floor, not its roof");
        assert!(spot_fits(&w, &dry, Vec3::new(10.0, 0.0, -10.0)));
        assert!(spot_fits(&w, &dry, Vec3::new(45.0, 0.3, -55.0)), "inside the hut");
        assert!(!spot_fits(&w, &dry, Vec3::new(22.0, 0.0, -20.0)), "inside the car");
        assert!(!spot_fits(&w, &dry, Vec3::new(10.0, 1.0, -10.0)), "floating");
        assert!(!spot_fits(&w, &|_| true, Vec3::new(10.0, 0.0, -10.0)), "water");
    }

    /// [`world`] with a two-storey house in place of the hut (walls all round, a floor at 0.3 m, an upper floor at
    /// 3.3 m, a roof at 6.3 m) and a van 20 m from it.
    fn town() -> CollisionWorld {
        let n = 101;
        let hf = Heightfield::new([0.0, 0.0], 1.0, n, n, vec![0.0; n * n], |_| false).unwrap();
        let mut w = CollisionWorld::default();
        w.terrain = Some(TerrainRef(Arc::new(hf)));
        let slab =
            |y0: f32, y1: f32| Brush::cuboid(Vec3::new(40.0, y0, -60.0), Vec3::new(50.0, y1, -50.0), BrushKind::Solid);
        for (y0, y1) in [(0.0, 0.3), (3.0, 3.3), (6.0, 6.3)] {
            w.push(slab(y0, y1));
        }
        let wall = |a: Vec3, b: Vec3| Brush::cuboid(a, b, BrushKind::Solid);
        w.push(wall(Vec3::new(40.0, 0.3, -60.0), Vec3::new(40.3, 6.0, -50.0)));
        w.push(wall(Vec3::new(49.7, 0.3, -60.0), Vec3::new(50.0, 6.0, -50.0)));
        w.push(wall(Vec3::new(40.0, 0.3, -60.0), Vec3::new(50.0, 6.0, -59.7)));
        w.push(wall(Vec3::new(40.0, 0.3, -50.3), Vec3::new(50.0, 6.0, -50.0)));
        w.push(wall(Vec3::new(30.0, 0.0, -41.0), Vec3::new(34.5, 1.8, -39.0)));
        w.build_index();
        w
    }

    fn plan_of(places: Vec<PlaceRule>, scatter: Vec<ScatterRule>) -> LootPlan {
        LootPlan {
            spots_file: "x.ron".into(),
            places,
            scatter,
            min_spacing_m: 3.0,
            seed: 9,
            placing: Placing::default(),
        }
    }

    fn xz(s: &Spot) -> Vec2 {
        Vec2::new(s.at[0], s.at[2])
    }

    /// The floors over a point, and where a spot stands: in the house the ground floor and the upper floor (and the
    /// roof top, which is no place for loot: nothing is over it); beside a wall or the van; in the open.
    #[test]
    fn floors_and_where_a_spot_stands() {
        let w = town();
        let p = Placing::default();
        let floors = floors_at(&w, Vec2::new(45.0, -55.0), p.upper_m);
        let has = |y: f32| floors.iter().any(|f| (f - y).abs() < 0.02);
        assert!(has(0.3) && has(3.3) && has(6.3), "{floors:?}");
        assert_eq!(floors_at(&w, Vec2::new(10.0, -10.0), p.upper_m).len(), 1, "open ground: one floor");
        assert_eq!(standing(&w, &p, Vec3::new(45.0, 0.3, -55.0)), Standing::Indoors);
        assert_eq!(standing(&w, &p, Vec3::new(45.0, 3.3, -55.0)), Standing::Upstairs);
        assert_ne!(standing(&w, &p, Vec3::new(45.0, 6.3, -55.0)), Standing::Upstairs, "the roof top");
        assert_eq!(standing(&w, &p, Vec3::new(29.2, 0.0, -40.0)), Standing::Against, "beside the van");
        assert_eq!(standing(&w, &p, Vec3::new(10.0, 0.0, -10.0)), Standing::Open);
        // Beside the west wall: the way to it and how far.
        let (toward, d) = beside(&w, Vec3::new(41.2, 0.3, -55.0), p.wall_reach_m).expect("the west wall");
        assert!(toward.x < -0.9 && (d - 0.82).abs() < 0.1, "{toward} {d}");
        assert!(beside(&w, Vec3::new(45.0, 0.3, -55.0), p.wall_reach_m).is_none(), "the middle of the room");
        // A box with its back to a wall to its west faces east (+X): its front is local +Z turned by its yaw.
        let yaw = yaw_away_from(Vec2::NEG_X);
        assert!((Vec2::new(yaw.sin(), yaw.cos()) - Vec2::X).length() < 1e-5);
    }

    /// Loot lies where someone would have put it: the prized cases upstairs against a wall, the other containers
    /// indoors against a wall with their backs to it, the loose loot under the roof; never on the roof top; and
    /// spaced apart (closer under a roof).
    #[test]
    fn loot_stands_where_it_makes_sense() {
        let w = town();
        let dry = |_: Vec3| false;
        let cover = |_: Vec2| Some("meadow".to_string());
        let area = Area::new(Vec2::new(0.0, -100.0), Vec2::new(100.0, 0.0));
        let plan = plan_of(
            vec![PlaceRule {
                kind: PoiKind::Hot,
                radius_m: 9.0,
                boxes: vec![
                    ("br_supply".into(), 3),
                    ("br_cache".into(), 1),
                    ("br_weapon".into(), 1),
                    ("br_ground".into(), 4),
                ],
            }],
            vec![],
        );
        let pois = [Poi { id: "HOUSE".into(), name: "THE HOUSE".into(), kind: PoiKind::Hot, at: [45.0, -55.0] }];
        let spots = plan_spots(&w, &dry, &cover, &area, &plan, &pois);
        assert_eq!(spots.len(), 9);
        let p = &plan.placing;
        for s in &spots {
            assert!(spot_fits(&w, &dry, s.pos()), "{s:?}");
            assert!(s.at[1] < 6.0, "never on the roof: {s:?}");
            let st = standing(&w, p, s.pos());
            let against = beside(&w, s.pos(), p.wall_reach_m);
            match s.kind.as_str() {
                "br_cache" | "br_weapon" => assert_eq!(st, Standing::Upstairs, "{s:?}"),
                "br_supply" => assert_eq!(st, Standing::Indoors, "{s:?}"),
                _ => assert!(st <= Standing::Indoors, "loose loot under the roof: {s:?}"),
            }
            if s.kind != "br_ground" {
                let (toward, d) = against.unwrap_or_else(|| panic!("{s:?} stands against a wall"));
                assert!((d - p.wall_gap_m).abs() < 0.25, "{s:?}: {d} m off the wall");
                let front = Vec2::new(s.yaw.sin(), s.yaw.cos());
                assert!(front.dot(toward) < -0.6, "{s:?}: its back to the wall");
            }
        }
        for (i, a) in spots.iter().enumerate() {
            for b in &spots[i + 1..] {
                let same_floor = (a.at[1] - b.at[1]).abs() < 2.0;
                assert!(!same_floor || xz(a).distance(xz(b)) >= p.indoor_spacing_m - 0.01, "{a:?} {b:?}");
            }
        }
        // The ids keep the plan's order (they key the rolls), whoever chose first.
        assert!(spots.iter().any(|s| s.id == "br_house_04" && s.kind == "br_cache"));
        assert_eq!(spots, plan_spots(&w, &dry, &cover, &area, &plan, &pois), "the same spots for the same seed");
    }

    /// A place without a building: containers stand against what there is (the van), then in the open; a scatter
    /// rule's spots lie on its cover.
    #[test]
    fn without_a_building_loot_stands_against_what_there_is() {
        let w = town();
        let dry = |_: Vec3| false;
        let cover = |p: Vec2| Some(if p.x > 70.0 { "forest".to_string() } else { "meadow".to_string() });
        let area = Area::new(Vec2::new(0.0, -100.0), Vec2::new(100.0, 0.0));
        let plan = plan_of(
            vec![PlaceRule { kind: PoiKind::Minor, radius_m: 8.0, boxes: vec![("br_supply".into(), 2)] }],
            vec![ScatterRule {
                name: "woods".into(),
                covers: vec!["forest".into()],
                boxes: vec![("br_ground".into(), 5)],
            }],
        );
        let pois = [Poi { id: "VAN".into(), name: "THE VAN".into(), kind: PoiKind::Minor, at: [32.0, -40.0] }];
        let spots = plan_spots(&w, &dry, &cover, &area, &plan, &pois);
        assert_eq!(spots.len(), 7);
        let van: Vec<&Spot> = spots.iter().filter(|s| s.place == "THE VAN").collect();
        assert_eq!(van.len(), 2);
        for s in &van {
            assert_eq!(standing(&w, &plan.placing, s.pos()), Standing::Against, "{s:?}");
            assert!(xz(s).distance(Vec2::new(32.0, -40.0)) <= 8.0 + plan.placing.wall_reach_m);
        }
        let woods: Vec<&Spot> = spots.iter().filter(|s| s.place == "WOODS").collect();
        assert!(woods.len() == 5 && woods.iter().all(|s| s.at[0] > 70.0));
        // The scatter stays outdoors, even on a cover a building stands on.
        let town_cover = |_: Vec2| Some("pad".to_string());
        let roads = plan_of(
            vec![],
            vec![ScatterRule { name: "road".into(), covers: vec!["pad".into()], boxes: vec![("br_supply".into(), 6)] }],
        );
        let on_pads = plan_spots(&w, &dry, &town_cover, &area, &roads, &[]);
        assert_eq!(on_pads.len(), 6);
        for s in &on_pads {
            assert!(standing(&w, &roads.placing, s.pos()) >= Standing::Against, "outdoors: {s:?}");
        }
        for (i, a) in spots.iter().enumerate() {
            for b in &spots[i + 1..] {
                assert!(xz(a).distance(xz(b)) >= 3.0, "{a:?} {b:?}");
            }
        }
        // The file round-trips.
        let f = SpotsFile { map_id: "extraction".into(), generator: "test".into(), spots };
        assert_eq!(SpotsFile::parse(&f.to_ron()).unwrap(), f);
        // The placing's numbers are checked.
        let mut bad = plan.clone();
        bad.placing.wall_gap_m = 2.0;
        assert!(plan.validate().is_ok() && bad.validate().is_err());
    }
}
