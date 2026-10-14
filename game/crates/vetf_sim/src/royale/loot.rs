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

/// The places' and the scatter's spots (see the module doc): each place gets its rule's boxes on fitting floors within
/// its radius, the scatter's on its covers anywhere in `area`; every spot at least `min_spacing_m` from the others.
/// `cover` names the land cover at a map point. Deterministic for the plan's seed.
pub fn plan_spots(
    world: &CollisionWorld,
    water: &dyn Fn(Vec3) -> bool,
    cover: &dyn Fn(Vec2) -> Option<String>,
    area: &Area,
    plan: &LootPlan,
    pois: &[Poi],
) -> Vec<Spot> {
    let mut rng = SplitMix::from_parts(&[plan.seed, 0x4252_4c4f_4f54]);
    let mut spots: Vec<Spot> = Vec::new();
    let place = |spots: &mut Vec<Spot>,
                 rng: &mut SplitMix,
                 sample: &dyn Fn(&mut SplitMix) -> Vec2,
                 kind: &str,
                 name: &str,
                 id: &str| {
        for _ in 0..200 {
            let p = sample(rng);
            if !area.contains(p) {
                continue;
            }
            let Some(y) = find_floor(world, p) else { continue };
            // To the centimetre (the file stays readable), checked as written.
            let cm = |v: f32| (v * 100.0).round() / 100.0;
            let at = Vec3::new(cm(p.x), cm(y), cm(p.y));
            if !spot_fits(world, water, at) {
                continue;
            }
            if spots.iter().any(|s| Vec2::new(s.at[0], s.at[2]).distance(p) < plan.min_spacing_m) {
                continue;
            }
            let yaw = cm(rng.next_f32() * std::f32::consts::TAU);
            spots.push(Spot {
                id: id.to_string(),
                kind: kind.to_string(),
                at: at.to_array(),
                yaw,
                place: name.to_string(),
            });
            return;
        }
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
        let mut n = 0;
        for (kind, count) in &rule.boxes {
            for _ in 0..*count {
                n += 1;
                let id = format!("br_{}_{n:02}", poi.id.to_ascii_lowercase());
                place(&mut spots, &mut rng, &sample, kind, &poi.name, &id);
            }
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
        let mut n = 0;
        for (kind, count) in &rule.boxes {
            for _ in 0..*count {
                n += 1;
                let id = format!("br_{}_{n:03}", rule.name.to_ascii_lowercase());
                let name = rule.name.to_uppercase();
                place(&mut spots, &mut rng, &sample, kind, &name, &id);
            }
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
        if ok { Ok(()) } else { Err("battle_royale.ron loot: a spots file, place radii, boxes and covers".into()) }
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

    /// A plan puts each place's boxes within its radius on fitting floors, spaced apart, the scatter on its cover, and
    /// the same spots for the same seed.
    #[test]
    fn the_plan_places_spots_around_places_and_on_covers() {
        let w = world();
        let dry = |_: Vec3| false;
        let cover = |p: Vec2| Some(if p.x > 70.0 { "forest".to_string() } else { "meadow".to_string() });
        let area = Area::new(Vec2::new(0.0, -100.0), Vec2::new(100.0, 0.0));
        let plan = LootPlan {
            spots_file: "x.ron".into(),
            places: vec![PlaceRule {
                kind: PoiKind::Hot,
                radius_m: 20.0,
                boxes: vec![("br_supply".into(), 4), ("br_ground".into(), 6)],
            }],
            scatter: vec![ScatterRule {
                name: "woods".into(),
                covers: vec!["forest".into()],
                boxes: vec![("br_ground".into(), 5)],
            }],
            min_spacing_m: 3.0,
            seed: 9,
        };
        let pois = [Poi { id: "HUT".into(), name: "THE HUT".into(), kind: PoiKind::Hot, at: [45.0, -55.0] }];
        let spots = plan_spots(&w, &dry, &cover, &area, &plan, &pois);
        assert_eq!(spots.len(), 15);
        for (i, s) in spots.iter().enumerate() {
            assert!(spot_fits(&w, &dry, s.pos()), "{s:?}");
            for o in &spots[i + 1..] {
                assert!(Vec2::new(s.at[0], s.at[2]).distance(Vec2::new(o.at[0], o.at[2])) >= 3.0);
            }
        }
        let hut: Vec<&Spot> = spots.iter().filter(|s| s.place == "THE HUT").collect();
        assert_eq!(hut.len(), 10);
        assert!(hut.iter().all(|s| Vec2::new(s.at[0], s.at[2]).distance(Vec2::new(45.0, -55.0)) <= 20.0));
        assert!(hut.iter().any(|s| (s.at[1] - 0.3).abs() < 0.01), "some inside on its floor");
        let woods: Vec<&Spot> = spots.iter().filter(|s| s.place == "WOODS").collect();
        assert!(woods.len() == 5 && woods.iter().all(|s| s.at[0] > 70.0));
        assert_eq!(spots, plan_spots(&w, &dry, &cover, &area, &plan, &pois));
        // The file round-trips.
        let f = SpotsFile { map_id: "extraction".into(), generator: "test".into(), spots };
        assert_eq!(SpotsFile::parse(&f.to_ron()).unwrap(), f);
    }
}
