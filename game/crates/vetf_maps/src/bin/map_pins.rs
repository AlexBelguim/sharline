//! A map's comment pins for its agent (DIRECTION_LOG 64; `vetf_sim::kit::pins`): the user drops them in the builder
//! (F8, then F9 on a spot), this lists them with their pictures and closes them with a reply.
//!
//! Run:  cd game && cargo run -p vetf_maps --bin map_pins -- rimewell            (the open pins, as JSON)
//!       ... -- rimewell --all                                                   (the done ones too)
//!       ... -- rimewell --close pin_3 --reply "sunk the barrier 0.2 m"          (answer and close)
//!       ... -- rimewell --reopen pin_3
//! Pictures: `node tools/capture_job.mjs --map rimewell --pins open --agent <name>` takes one per open pin
//! (`pin_3.png`); the newest picture of each pin under the map's capture folder is listed with it.
//! Exit code 0; 1 when the pin is not there; 2 when the file does not load.
use std::path::{Path, PathBuf};
use std::{env, process::ExitCode};
use vetf_sim::kit::pins::{PinStatus, Pins};

const USAGE: &str = "map_pins <map id> [--all] [--close <id> --reply <text>] [--reopen <id>] [--assets <dir>]";

fn main() -> ExitCode {
    let mut assets = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../assets");
    let (mut map, mut all, mut close, mut reopen, mut reply) = (None, false, None, None, None);
    let mut args = env::args().skip(1);
    while let Some(a) = args.next() {
        match a.as_str() {
            "--all" => all = true,
            "--close" => close = args.next(),
            "--reopen" => reopen = args.next(),
            "--reply" => reply = args.next(),
            "--assets" => assets = args.next().map(PathBuf::from).unwrap_or(assets),
            "-h" | "--help" => {
                println!("{USAGE}");
                return ExitCode::SUCCESS;
            }
            other => map = Some(other.to_string()),
        }
    }
    let Some(map) = map else {
        eprintln!("usage: {USAGE}");
        return ExitCode::from(2);
    };
    let mut pins = match Pins::load(&assets, &map) {
        Ok(p) => p,
        Err(e) => {
            eprintln!("{e}");
            return ExitCode::from(2);
        }
    };
    let change = match (&close, &reopen) {
        (Some(id), _) => Some((id.clone(), PinStatus::Done)),
        (None, Some(id)) => Some((id.clone(), PinStatus::Open)),
        _ => None,
    };
    if let Some((id, status)) = change {
        if !pins.set_status(&id, status, reply.as_deref()) {
            eprintln!("{map} has no pin {id}");
            return ExitCode::from(1);
        }
        if let Err(e) = pins.save(&assets) {
            eprintln!("{e}");
            return ExitCode::from(2);
        }
    }
    let pictures = pictures_dir(&assets, &pins.map_id);
    let list: Vec<serde_json::Value> = pins
        .pins
        .iter()
        .filter(|p| all || p.status == PinStatus::Open)
        .map(|p| {
            serde_json::json!({
                "id": p.id,
                "status": if p.status == PinStatus::Open { "open" } else { "done" },
                "note": p.note,
                "position": p.position,
                "eye": p.eye,
                "time": p.time,
                "reply": p.reply,
                "picture": newest(&pictures, &format!("{}.png", p.shot_name())).map(|f| f.display().to_string()),
            })
        })
        .collect();
    let out = serde_json::json!({
        "map": pins.map_id,
        "file": vetf_sim::kit::pins::path(&assets, &pins.map_id).display().to_string(),
        "open": pins.open().count(),
        "pins": list,
    });
    println!("{}", serde_json::to_string_pretty(&out).expect("the list serializes"));
    ExitCode::SUCCESS
}

/// The map's capture folder (`capture/settings.ron` `out`, relative to the repository).
fn pictures_dir(assets: &Path, map: &str) -> PathBuf {
    let settings = std::fs::read_to_string(assets.join("data/capture/settings.ron")).unwrap_or_default();
    let out = settings
        .lines()
        .find_map(|l| l.trim().strip_prefix("out:"))
        .and_then(|v| v.split('"').nth(1))
        .unwrap_or("art/mocks/capture/{map}")
        .replace("{map}", map);
    let out = PathBuf::from(out);
    if out.is_absolute() { out } else { assets.join("../..").join(out) }
}

/// The newest file called `name` under `dir` (two folders deep: the map's, and each agent's).
fn newest(dir: &Path, name: &str) -> Option<PathBuf> {
    let mut found: Vec<(std::time::SystemTime, PathBuf)> = Vec::new();
    let mut look = |d: &Path| {
        let f = d.join(name);
        if let Ok(m) = std::fs::metadata(&f) {
            found.push((m.modified().unwrap_or(std::time::UNIX_EPOCH), f));
        }
    };
    look(dir);
    for sub in std::fs::read_dir(dir).ok()?.flatten().filter(|e| e.path().is_dir()) {
        look(&sub.path());
    }
    found.sort();
    found.pop().map(|(_, f)| f)
}
