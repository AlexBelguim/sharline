//! A map's whole check for agents (`docs/dev/VALIDATION.md`): the kit check (`kit_check`: kit ids, settings, ground,
//! budgets, routes) and the scene checks (`vetf_sim::build_mode::scene_check`: lights, markers, zones, machines,
//! prefabs, what is inside geometry, what cannot be walked to). Every finding names its sector file and item id.
//! No renderer, no game build: a few seconds.
//!
//!   cd game && cargo run -p vetf_maps --bin map_check -- dev_yard
//!   ... -- dev_yard --json report.json --md report.md     (the report as files too)
//!   ... -- --all                                          (every map with a base layer; exit 1 if any has errors)
//!   ... -- dev_yard --no-walk                             (skip the walk-grid test)
//!
//! Exit code 0: no errors (warnings are fine), 1: errors, 2: it could not run. Prints the Markdown summary on
//! stderr and the JSON report on stdout (with --quiet only the summary line).
use std::{env, path::PathBuf, process::ExitCode};
use vetf_sim::build_mode::{layer, scene_check};
use vetf_sim::kit::check;

const USAGE: &str = "map_check <map id>|--all [--json <file>] [--md <file>] [--no-walk] [--quiet] [--assets <dir>]";

fn main() -> ExitCode {
    let mut maps = Vec::new();
    let (mut json_to, mut md_to) = (None::<PathBuf>, None::<PathBuf>);
    let (mut all, mut quiet, mut no_walk) = (false, false, false);
    let mut assets = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../assets");
    let mut args = env::args().skip(1);
    while let Some(a) = args.next() {
        match a.as_str() {
            "--json" => json_to = args.next().map(PathBuf::from),
            "--md" => md_to = args.next().map(PathBuf::from),
            "--assets" => assets = args.next().map(PathBuf::from).unwrap_or(assets),
            "--all" => all = true,
            "--quiet" => quiet = true,
            "--no-walk" => no_walk = true,
            "-h" | "--help" => {
                println!("{USAGE}");
                return ExitCode::SUCCESS;
            }
            other => maps.push(other.to_string()),
        }
    }
    vetf_maps::register();
    vetf_sim::maps::data_map::register_all(&assets);
    if all {
        maps = std::fs::read_dir(assets.join("maps"))
            .into_iter()
            .flatten()
            .flatten()
            .filter_map(|e| e.file_name().to_str().map(str::to_string))
            .filter(|m| !layer::base_files(&assets, m).is_empty())
            .collect();
        maps.sort();
    }
    if maps.is_empty() {
        eprintln!("usage: {USAGE}");
        return ExitCode::from(2);
    }
    if no_walk {
        // the limits file is data; the flag overrides it for this run only
        unsafe { env::set_var("VETF_MAP_CHECK_NO_WALK", "1") };
    }
    let mut reports = Vec::new();
    let mut errors = 0;
    for map in &maps {
        let started = std::time::Instant::now();
        let mut report = match check::check_map(&assets, map) {
            Ok(r) => r,
            Err(e) => {
                eprintln!("{map}: the check could not run: {e}");
                return ExitCode::from(2);
            }
        };
        scene_check::check_scene(&assets, map, &mut report);
        errors += report.errors;
        let md = scene_check::markdown(&report);
        if quiet {
            eprintln!(
                "{map}: {} errors, {} warnings ({:.1} s)",
                report.errors,
                report.warnings,
                started.elapsed().as_secs_f32()
            );
        } else {
            eprintln!("{md}\n({:.1} s)\n", started.elapsed().as_secs_f32());
        }
        reports.push((report, md));
    }
    let json = if reports.len() == 1 {
        serde_json::to_string_pretty(&reports[0].0)
    } else {
        serde_json::to_string_pretty(&reports.iter().map(|r| &r.0).collect::<Vec<_>>())
    }
    .expect("the report serializes");
    if !quiet {
        println!("{json}");
    }
    let write = |to: &Option<PathBuf>, text: &str| -> Result<(), String> {
        let Some(to) = to else { return Ok(()) };
        if let Some(dir) = to.parent().filter(|d| !d.as_os_str().is_empty()) {
            std::fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
        }
        std::fs::write(to, text).map_err(|e| format!("{}: {e}", to.display()))
    };
    let md_all: String = reports.iter().map(|r| r.1.as_str()).collect::<Vec<_>>().join("\n");
    if let Err(e) = write(&json_to, &json).and_then(|_| write(&md_to, &md_all)) {
        eprintln!("the report was not written: {e}");
        return ExitCode::from(2);
    }
    if errors == 0 { ExitCode::SUCCESS } else { ExitCode::from(1) }
}
