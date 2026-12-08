//! The builder's headless check for agents (`design/systems/BUILDER_MODE.md`): validates a map's placements layer and
//! tests its blockout pieces against the map (spawns taken up or closed in, floating or buried pieces, pieces outside
//! the map). Prints a JSON report; exit code 0 with no errors, 1 with errors, 2 when it cannot run.
//!
//! Run:  cd game && cargo run -p vetf_sim --example builder_check -- harbour_yard
//!       ... -- harbour_yard --saved          (the user's saved layer only, not the proposal)
//!       ... -- harbour_yard --assets <dir>   (another asset folder)
use std::{env, path::PathBuf, process::ExitCode};

fn main() -> ExitCode {
    let mut map = None;
    let mut saved = false;
    let mut assets = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../assets");
    let mut args = env::args().skip(1);
    while let Some(a) = args.next() {
        match a.as_str() {
            "--saved" => saved = true,
            "--assets" => assets = args.next().map(PathBuf::from).unwrap_or(assets),
            "-h" | "--help" => {
                println!("builder_check <map id> [--saved] [--assets <dir>]");
                return ExitCode::SUCCESS;
            }
            other => map = Some(other.to_string()),
        }
    }
    let Some(map) = map else {
        eprintln!("usage: builder_check <map id> [--saved] [--assets <dir>]");
        return ExitCode::from(2);
    };
    match vetf_sim::build_mode::check::check_map(&assets, &map, !saved) {
        Ok(report) => {
            println!("{}", serde_json::to_string_pretty(&report).expect("the report serializes"));
            if report.errors == 0 { ExitCode::SUCCESS } else { ExitCode::from(1) }
        }
        Err(error) => {
            eprintln!("builder check of {map} could not run: {error}");
            ExitCode::from(2)
        }
    }
}
