//! Writes a code-built map's collision brushes as JSON in the design frame (x east, y north, z up), for the Blender
//! kit builders that dress the same boxes (the fjord range: `assets/maps/fjord_range/src/build_kit.py`), so the art
//! and the collision cannot drift apart.
//!
//! With a third argument (the fjord range only), it also writes the build mode's files into that folder:
//! `map_manifest.json`, `collision.json` (the brushes as convex volumes) and `placements.json` (the spawns), so
//! `build_mode_check -- fjord_range` inspects it like an authored map.
//!
//! Run:  cd game && cargo run -p vetf_sim --example export_brushes -- fjord_range ../assets/maps/fjord_range/_work/brushes.json assets/maps/fjord_range

use serde_json::json;
use std::process::ExitCode;
use vetf_sim::maps;
use vetf_sim::movement::collision::BrushKind;

fn write_build_mode_files(dir: &std::path::Path) -> std::io::Result<()> {
    use vetf_sim::maps::fjord_range;
    std::fs::create_dir_all(dir)?;
    let pretty = |v: &serde_json::Value| serde_json::to_string_pretty(v).expect("json") + "\n";
    std::fs::write(dir.join("map_manifest.json"), pretty(&fjord_range::manifest_json()))?;
    let collision = serde_json::to_string(&fjord_range::collision_document()).expect("json") + "\n";
    std::fs::write(dir.join("collision.json"), collision)?;
    let placements = serde_json::to_value(fjord_range::placements_document()).expect("json");
    std::fs::write(dir.join("placements.json"), pretty(&placements))?;
    println!("build mode files -> {}", dir.display());
    Ok(())
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let (Some(id), Some(out)) = (args.first(), args.get(1)) else {
        eprintln!("usage: export_brushes <map id> <out.json> [build-mode folder]");
        return ExitCode::FAILURE;
    };
    if let Some(dir) = args.get(2) {
        if id != maps::fjord_range::MAP_ID {
            eprintln!("the build mode's files are written for {} only", maps::fjord_range::MAP_ID);
            return ExitCode::FAILURE;
        }
        if let Err(e) = write_build_mode_files(std::path::Path::new(dir)) {
            eprintln!("{dir}: {e}");
            return ExitCode::FAILURE;
        }
    }
    let Some(level) = maps::by_name(id) else {
        eprintln!("no code-built map {id} (vetf_sim::maps::by_name)");
        return ExitCode::FAILURE;
    };
    let brushes: Vec<_> = level
        .world
        .brushes
        .iter()
        .map(|b| {
            // Bevy (x, y, z) = design (x, z, -y).
            let min = [b.min.x, -b.max.z, b.min.y];
            let max = [b.max.x, -b.min.z, b.max.y];
            let ramp = b.ramp.map(|d| {
                if d.z < -0.5 {
                    "north"
                } else if d.z > 0.5 {
                    "south"
                } else if d.x > 0.5 {
                    "east"
                } else {
                    "west"
                }
            });
            let kind = match b.kind {
                BrushKind::Solid => "solid",
                BrushKind::SolidNonWalkable => "solid_non_walkable",
                BrushKind::PlayerClip => "player_clip",
                BrushKind::BulletOnly => "bullet_only",
            };
            json!({ "min": min, "max": max, "look": format!("{:?}", b.look), "kind": kind, "ramp": ramp })
        })
        .collect();
    let zip: Vec<_> =
        level.ziplines.iter().map(|z| json!({ "a": [z.a.x, -z.a.z, z.a.y], "b": [z.b.x, -z.b.z, z.b.y] })).collect();
    // The fjord range's kit props: the boxes the art builds detailed pieces in (fjord_range::props).
    let props: Vec<_> = if id == maps::fjord_range::MAP_ID {
        maps::fjord_range::props::kit_props()
            .iter()
            .map(|p| json!({ "kind": p.kind, "min": p.min, "max": p.max, "collide": p.collide }))
            .collect()
    } else {
        vec![]
    };
    let doc = json!({
        "map_id": level.name,
        "frame": "design: x east, y north, z up (metres)",
        "brushes": brushes,
        "ziplines": zip,
        "props": props,
    });
    if let Some(dir) = std::path::Path::new(out).parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    match std::fs::write(out, serde_json::to_string(&doc).expect("json")) {
        Ok(()) => {
            println!("{}: {} brushes -> {out}", level.name, level.world.brushes.len());
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("{out}: {e}");
            ExitCode::FAILURE
        }
    }
}
