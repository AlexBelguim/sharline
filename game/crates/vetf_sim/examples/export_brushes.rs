//! Writes a code-built map's collision brushes as JSON in the design frame (x east, y north, z up), for the Blender
//! kit builders that dress the same boxes (the fjord range: `assets/maps/fjord_range/src/build_kit.py`), so the art
//! and the collision cannot drift apart.
//!
//! Run:  cd game && cargo run -p vetf_sim --example export_brushes -- fjord_range ../assets/maps/fjord_range/_work/brushes.json

use serde_json::json;
use std::process::ExitCode;
use vetf_sim::maps;
use vetf_sim::movement::collision::BrushKind;

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let (Some(id), Some(out)) = (args.first(), args.get(1)) else {
        eprintln!("usage: export_brushes <map id> <out.json>");
        return ExitCode::FAILURE;
    };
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
    let doc = json!({ "map_id": level.name, "frame": "design: x east, y north, z up (metres)", "brushes": brushes, "ziplines": zip });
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
