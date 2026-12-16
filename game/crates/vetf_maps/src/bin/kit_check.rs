//! The map kit's headless check for agents (`design/systems/MAP_KIT.md` 5.3): a map's base layer (its dressing
//! files) against the kit catalog and the map itself. Kit ids, settings and sizes in range, pieces on the ground,
//! fake cover, blocked routes, a part with no material, the triangle budgets. Prints a JSON report; exit code 0 with
//! no errors, 1 with errors, 2 when it cannot run. No renderer: it runs in a couple of seconds.
//!
//! `--expand` also prints what every placement rule produced (the ids of its pieces, why spots stayed empty) and
//! writes the document with its rules expanded to `assets/maps/<map>/.expanded.ron` (ignored by git), for reading.
//!
//! Run:  cd game && cargo run -p vetf_maps --bin kit_check -- rimewell
//!       ... -- rimewell --expand                                       (what each rule placed; .expanded.ron)
//!       ... -- rimewell --plan C:/vetf-target/cap/rimewell_plan.png   (and the map from above as a picture)
//!       ... -- rimewell --plan out.png --plan-px 2048
//!       ... -- --catalog                                               (the kit's pieces: ids, sizes, materials)
use std::{env, path::PathBuf, process::ExitCode};
use vetf_sim::build_mode::layer;
use vetf_sim::kit::rules::Tools;
use vetf_sim::kit::{Catalog, check, expand, plan};

const USAGE: &str =
    "kit_check <map id> [--expand] [--plan <file.png>] [--plan-px <n>] [--assets <dir>] | kit_check --catalog";

fn main() -> ExitCode {
    let mut map = None;
    let mut plan_to: Option<PathBuf> = None;
    let mut plan_px = 1536u32;
    let mut catalog_only = false;
    let mut expand_too = false;
    let mut assets = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../assets");
    let mut args = env::args().skip(1);
    while let Some(a) = args.next() {
        match a.as_str() {
            "--plan" => plan_to = args.next().map(PathBuf::from),
            "--plan-px" => plan_px = args.next().and_then(|v| v.parse().ok()).unwrap_or(plan_px).clamp(64, 8192),
            "--assets" => assets = args.next().map(PathBuf::from).unwrap_or(assets),
            "--catalog" => catalog_only = true,
            "--expand" => expand_too = true,
            "-h" | "--help" => {
                println!("{USAGE}");
                return ExitCode::SUCCESS;
            }
            other => map = Some(other.to_string()),
        }
    }
    vetf_maps::register();
    vetf_sim::maps::data_map::register_all(&assets);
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
    let mut report = match check::check_map(&assets, &map) {
        Ok(r) => r,
        Err(error) => {
            eprintln!("kit check of {map} could not run: {error}");
            return ExitCode::from(2);
        }
    };
    if expand_too {
        match write_expanded(&assets, &map) {
            Ok(Some(to)) => eprintln!("expanded: {}", to.display()),
            Ok(None) => eprintln!("expanded: {map} has no dressing"),
            Err(e) => {
                eprintln!("the expanded document was not written: {e}");
                return ExitCode::from(2);
            }
        }
    } else {
        // the counts are enough without --expand
        for r in &mut report.rules {
            r.ids.clear();
            r.outline.clear();
        }
    }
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
    let tools = Tools::try_load(assets)?;
    let doc = layer::load_base(assets, map).map_err(|e| e.to_string())?;
    let (placed, rules) = doc.as_ref().map_or_else(Default::default, |d| {
        let ground = |x: f64, y: f64| layer::ground_z(&level.world, d.origin, x, y, catalog.kit.ground_probe_m);
        let built = |x: f64, y: f64| layer::built_height(&level.world, d.origin, x, y, catalog.kit.ground_probe_m);
        let (placed, _, rules) =
            expand::placed_on(d, &catalog, &tools, expand::Site { ground: &ground, built: &built });
        (placed, rules)
    });
    let img = plan::plan_with_rules(&level, &placed, &rules, doc.map_or([0.0; 3], |d| d.origin), px);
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

/// Write map `map`'s base layer with its rules expanded (every piece explicit, no rules) beside its dressing.
fn write_expanded(assets: &std::path::Path, map: &str) -> Result<Option<PathBuf>, String> {
    let Some(mut doc) = layer::load_base(assets, map).map_err(|e| e.to_string())? else { return Ok(None) };
    let catalog = Catalog::try_load(assets)?;
    let tools = Tools::try_load(assets)?;
    let level = layer::code_level(assets, map);
    let ground = |x: f64, y: f64| match &level {
        Some(l) => layer::ground_z(&l.world, doc.origin, x, y, catalog.kit.ground_probe_m),
        None => Some(0.0),
    };
    let built = |x: f64, y: f64| match &level {
        Some(l) => layer::built_height(&l.world, doc.origin, x, y, catalog.kit.ground_probe_m),
        None => 0.0,
    };
    let pieces = expand::expand_on(&doc, &catalog, &tools, expand::Site { ground: &ground, built: &built }).pieces;
    doc.pieces = pieces;
    doc.rules.clear();
    let text = doc.to_ron().map_err(|e| e.to_string())?;
    let paths = layer::layer_paths(assets, map).ok_or_else(|| format!("map {map} has no layer"))?;
    let to = paths.user.with_file_name(".expanded.ron");
    let head = format!(
        "// {map}'s dressing with its placement rules expanded (kit_check --expand; rules_version {}). For reading: \n\
         // the game never loads it, git ignores it.\n",
        catalog.kit.rules_version
    );
    std::fs::write(&to, head + &text).map_err(|e| format!("{}: {e}", to.display()))?;
    Ok(Some(to))
}
