//! Writes the battle royale's loot spots on Landfall Valley (`game/assets/data/br_landfall_loot.ron`) from the plan in
//! `game/assets/data/battle_royale.ron` `loot`, the map's points of interest (`maps/extraction/minimap.ron`) and the map
//! itself (`vetf_sim::royale::loot::plan_spots`: floors in and around buildings, open ground, not water, room to stand,
//! spaced apart). Run it after the map or the plan changes:
//!
//! ```text
//! cd game && cargo run -p vetf_sim --example make_br_loot --release
//! ```

use glam::Vec2;
use std::path::PathBuf;
use std::process::ExitCode;
use vetf_sim::maps::extraction;
use vetf_sim::minimap::MinimapBounds;
use vetf_sim::royale::RoyaleFile;
use vetf_sim::royale::landing::{cover_at, extraction_area, river_at};
use vetf_sim::royale::loot::{SpotsFile, plan_spots};

const GENERATOR: &str = "cd game && cargo run -p vetf_sim --example make_br_loot --release";

fn main() -> ExitCode {
    let assets = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../assets");
    let data = assets.join("data");
    let royale = match std::fs::read_to_string(data.join("battle_royale.ron")).map(|t| RoyaleFile::parse(&t)) {
        Ok(Ok(f)) => f,
        Ok(Err(e)) => {
            eprintln!("{e}");
            return ExitCode::FAILURE;
        }
        Err(e) => {
            eprintln!("battle_royale.ron: {e}");
            return ExitCode::FAILURE;
        }
    };
    let bounds = match MinimapBounds::load(&assets.join("maps/extraction/minimap.ron")) {
        Ok(b) => b,
        Err(e) => {
            eprintln!("{e}");
            return ExitCode::FAILURE;
        }
    };
    let started = std::time::Instant::now();
    let map = match extraction::load(&assets) {
        Ok(m) => m,
        Err(e) => {
            eprintln!("the extraction map: {e}");
            return ExitCode::FAILURE;
        }
    };
    println!("map loaded in {:.1} s", started.elapsed().as_secs_f32());
    let water = |p: glam::Vec3| river_at(&map, p);
    let cover = |p: Vec2| cover_at(&map, glam::Vec3::new(p.x, 0.0, p.y)).map(str::to_string);
    let spots = plan_spots(&map.level.world, &water, &cover, &extraction_area(&map), &royale.loot, &bounds.pois);
    let mut by_kind = std::collections::BTreeMap::<&str, usize>::new();
    for s in &spots {
        *by_kind.entry(s.kind.as_str()).or_default() += 1;
    }
    println!("{} spots: {by_kind:?}", spots.len());
    let file = SpotsFile { map_id: extraction::MAP_ID.into(), generator: GENERATOR.into(), spots };
    let out = data.join(&royale.loot.spots_file);
    if let Err(e) = std::fs::write(&out, file.to_ron()) {
        eprintln!("{}: {e}", out.display());
        return ExitCode::FAILURE;
    }
    println!("wrote {} in {:.1} s", out.display(), started.elapsed().as_secs_f32());
    ExitCode::SUCCESS
}
