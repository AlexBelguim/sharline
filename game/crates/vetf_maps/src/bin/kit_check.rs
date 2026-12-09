//! The map kit's headless check for agents (`design/systems/MAP_KIT.md` 5.3): a map's base layer (its dressing
//! files) against the kit catalog and the map itself. Kit ids, settings and sizes in range, pieces on the ground,
//! fake cover, blocked routes, a part with no material, the triangle budgets. Prints a JSON report; exit code 0 with
//! no errors, 1 with errors, 2 when it cannot run. No renderer: it runs in a couple of seconds.
//!
//! Run:  cd game && cargo run -p vetf_maps --bin kit_check -- rimewell
//!       ... -- rimewell --plan C:/vetf-target/cap/rimewell_plan.png   (and the map from above as a picture)
//!       ... -- rimewell --plan out.png --plan-px 2048
//!       ... -- --catalog                                               (the kit's pieces: ids, sizes, materials)
use std::{env, path::PathBuf, process::ExitCode};
use vetf_sim::build_mode::layer;
use vetf_sim::kit::{Catalog, check, piece, plan};

const USAGE: &str = "kit_check <map id> [--plan <file.png>] [--plan-px <n>] [--assets <dir>] | kit_check --catalog";

fn main() -> ExitCode {
    let mut map = None;
    let mut plan_to: Option<PathBuf> = None;
    let mut plan_px = 1536u32;
    let mut catalog_only = false;
    let mut assets = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../assets");
    let mut args = env::args().skip(1);
    while let Some(a) = args.next() {
        match a.as_str() {
            "--plan" => plan_to = args.next().map(PathBuf::from),
            "--plan-px" => plan_px = args.next().and_then(|v| v.parse().ok()).unwrap_or(plan_px).clamp(64, 8192),
            "--assets" => assets = args.next().map(PathBuf::from).unwrap_or(assets),
            "--catalog" => catalog_only = true,
            "-h" | "--help" => {
                println!("{USAGE}");
                return ExitCode::SUCCESS;
            }
            other => map = Some(other.to_string()),
        }
    }
    vetf_maps::register();
    if catalog_only {
        return match Catalog::try_load(&assets) {
            Ok(c) => {
                let pieces: Vec<_> = c.pieces.values().collect();
                println!("{}", serde_json::to_string_pretty(&pieces).expect("the catalog serializes"));
                ExitCode::SUCCESS
            }
            Err(e) => {
                eprintln!("data/kit does not load: {e}");
                ExitCode::from(1)
            }
        };
    }
    let Some(map) = map else {
        eprintln!("usage: {USAGE}");
        return ExitCode::from(2);
    };
    let report = match check::check_map(&assets, &map) {
        Ok(r) => r,
        Err(error) => {
            eprintln!("kit check of {map} could not run: {error}");
            return ExitCode::from(2);
        }
    };
    println!("{}", serde_json::to_string_pretty(&report).expect("the report serializes"));
    if let Some(to) = plan_to {
        if let Err(e) = write_plan(&assets, &map, &to, plan_px) {
            eprintln!("the plan picture was not written: {e}");
            return ExitCode::from(2);
        }
        eprintln!("plan: {}", to.display());
    }
    if report.errors == 0 { ExitCode::SUCCESS } else { ExitCode::from(1) }
}

fn write_plan(assets: &std::path::Path, map: &str, to: &std::path::Path, px: u32) -> Result<(), String> {
    let level = layer::code_level(assets, map).ok_or_else(|| format!("{map} is not a code-built map"))?;
    let catalog = Catalog::try_load(assets).map_err(|e| e.to_string())?;
    let doc = layer::load_base(assets, map).map_err(|e| e.to_string())?;
    let placed = doc.as_ref().map_or_else(Vec::new, |d| {
        let ground = |x: f64, y: f64| layer::ground_z(&level.world, d.origin, x, y, catalog.kit.ground_probe_m);
        piece::place(&d.pieces, d.seed, &catalog, &ground).0
    });
    let img = plan::plan(&level, &placed, doc.map_or([0.0; 3], |d| d.origin), px);
    if let Some(dir) = to.parent() {
        std::fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    }
    let file = std::fs::File::create(to).map_err(|e| format!("{}: {e}", to.display()))?;
    let mut enc = png::Encoder::new(std::io::BufWriter::new(file), img.width, img.height);
    enc.set_color(png::ColorType::Rgba);
    enc.set_depth(png::BitDepth::Eight);
    let mut w = enc.write_header().map_err(|e| e.to_string())?;
    w.write_image_data(&img.rgba).map_err(|e| e.to_string())
}
