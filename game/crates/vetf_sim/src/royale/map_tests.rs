//! The battle royale on the real Landfall Valley: the loot spots still stand on open floor (the map's dressing moves on:
//! cars, bales, fences), pods land on open ground, and the bots' grid crosses the river.

use super::RoyaleFile;
use super::landing::{Pick, cover_at, extraction_area, landing_at, place_pods, river_at};
use super::loot::{SpotsFile, spot_fits};
use super::nav::NavGrid;
use crate::maps::extraction::{ExtractionMap, load};
use glam::{Vec2, Vec3};
use std::path::PathBuf;
use std::sync::OnceLock;

fn assets() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../assets")
}

fn map() -> &'static ExtractionMap {
    static MAP: OnceLock<ExtractionMap> = OnceLock::new();
    MAP.get_or_init(|| load(&assets()).expect("the extraction map loads"))
}

fn water(p: Vec3) -> bool {
    river_at(map(), p)
}

/// The river's middle on the map row `z` (Bevy): the middle of the first run of riverbed cells along it.
fn river_on_row(z: f32) -> Option<f32> {
    let xs: Vec<f32> =
        (0..1300).map(|x| x as f32).filter(|x| cover_at(map(), Vec3::new(*x, 0.0, z)) == Some("riverbed")).collect();
    let first = *xs.first()?;
    let run: Vec<f32> = xs.iter().copied().take_while(|x| *x - first < 40.0).collect();
    Some((run[0] + run[run.len() - 1]) * 0.5)
}

/// Every spot of `br_landfall_loot.ron` stands on open floor of the map as it is now: a floor right under it, not in
/// water, and room for a body over it (nothing the map's dressing put there since: a car, a bale, a fence).
#[test]
fn every_loot_spot_stands_on_open_floor() {
    let text = std::fs::read_to_string(assets().join("data").join(&RoyaleFile::embedded().loot.spots_file))
        .expect("the battle royale's loot spots");
    let f = SpotsFile::parse(&text).unwrap();
    assert_eq!(f.map_id, crate::maps::extraction::MAP_ID);
    let world = &map().level.world;
    let area = extraction_area(map());
    let bad: Vec<String> = f
        .spots
        .iter()
        .filter(|s| !area.contains(Vec2::new(s.at[0], s.at[2])) || !spot_fits(world, &water, s.pos()))
        .map(|s| format!("{} at {:?}", s.id, s.at))
        .collect();
    assert!(bad.is_empty(), "{} loot spots no longer stand on open floor (run make_br_loot again): {bad:?}", bad.len());
}

/// Pods land on Landfall Valley's open ground: a pick in the river moves onto a bank; picks on the Showhome estate's
/// street stay on it; many picks on one spot spread out.
#[test]
fn pods_land_on_landfall_valley() {
    let world = &map().level.world;
    let rules = RoyaleFile::embedded().landing;
    let area = extraction_area(map());
    let land = |q: Vec2| landing_at(world, &water, &rules, q);
    let z = -550.0;
    let river = river_on_row(z).expect("the river crosses the map");
    assert!(land(Vec2::new(river, z)).is_none(), "no landing in the river at x {river}");
    let mut picks = vec![Pick { id: 1, at: Some(Vec2::new(river, z)) }];
    // The estate's public street (design y 673-681): Bevy z -677.
    for id in 2..8 {
        picks.push(Pick { id, at: Some(Vec2::new(370.0, -677.0)) });
    }
    let placed = place_pods(&picks, &area, &rules, 3, &land);
    assert_eq!(placed.len(), picks.len(), "everyone lands");
    let wet = placed[0].1;
    assert!(!water(wet) && (wet.x - river).abs() < rules.search_radius_m, "by the river, dry: {wet}");
    for (id, p) in &placed[1..] {
        assert!(Vec2::new(p.x, p.z).distance(Vec2::new(370.0, -677.0)) < 60.0, "{id}: near its pick: {p}");
    }
    for (i, (_, a)) in placed.iter().enumerate() {
        for (_, b) in &placed[i + 1..] {
            assert!(Vec2::new(a.x, a.z).distance(Vec2::new(b.x, b.z)) >= rules.min_spacing_m - 1e-3);
        }
    }
}

/// The bots' grid of the whole map: most of the open map is one island; a bot walks from one bank of the river to the
/// other (over a bridge), from the Showhome estate to the water treatment plant.
#[test]
fn the_bots_grid_crosses_landfall_valley() {
    let world = &map().level.world;
    let spec = RoyaleFile::embedded().bots.nav;
    let started = std::time::Instant::now();
    let threads = std::thread::available_parallelism().map_or(4, |n| n.get()).clamp(2, 12);
    let g = NavGrid::build(world, &extraction_area(map()), &spec, &|p| water(p), threads);
    let secs = started.elapsed().as_secs_f32();
    let (walkable, islands) = g.stats();
    eprintln!("Landfall Valley's grid: {walkable} walkable cells, {islands} islands, {secs:.1} s");
    assert!(walkable > 80_000, "{walkable} walkable cells");
    let z = -550.0;
    let river = river_on_row(z).unwrap();
    let west = g.nearest_open(Vec2::new(river - 120.0, z), 10, None).map(|c| g.point(c)).unwrap();
    let east = g.nearest_open(Vec2::new(river + 120.0, z), 10, None).map(|c| g.point(c)).unwrap();
    let cross = g.path(west, Vec2::new(east.x, east.z), 400_000).expect("over the river by a bridge");
    assert!(cross.len() >= 2);
    for leg in cross.windows(2) {
        for k in 0..=10 {
            let p = leg[0].lerp(leg[1], k as f32 / 10.0);
            // Over the river only on a deck (above the banks), never wading.
            assert!(!water(p) || p.y > map().terrain_header.water.bank_top - 0.3, "wading the river at {p}");
        }
    }
    let showhome = g.nearest_open(Vec2::new(370.0, -677.0), 10, None).map(|c| g.point(c)).unwrap();
    let plant = Vec2::new(847.0, -373.0);
    assert!(g.path(showhome, plant, 400_000).is_some(), "the estate to the plant");
    let island = g.island_at(showhome);
    let main = (0..g.len()).filter(|c| g.component(*c) == island).count();
    assert!(main * 10 >= walkable * 7, "one island holds most of the map: {main} of {walkable}");
}
