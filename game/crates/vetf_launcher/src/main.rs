//! SHARD/LINE launcher. Usage:
//!
//! ```text
//! shardline_launcher [--publisher] [--profile <name>] [--data-dir <dir>] [--install-dir <dir>]
//! ```
//!
//! - `--publisher` shows the Publish tab (publisher setup) even before a release key exists. With a key in
//!   `%APPDATA%\SHARDLINE\launcher\release_key` the launcher is in publisher mode anyway.
//! - `--profile <name>` uses separate data and install folders (try a "friend" launcher on the same PC).

#![cfg_attr(windows, windows_subsystem = "windows")]

mod gui;

use std::path::PathBuf;
use std::time::{Duration, Instant};
use vetf_launcher::settings::Paths;

struct Args {
    publisher: bool,
    profile: Option<String>,
    data_dir: Option<PathBuf>,
    install_dir: Option<PathBuf>,
}

fn parse_args() -> Result<Args, String> {
    let mut args = Args { publisher: false, profile: None, data_dir: None, install_dir: None };
    let mut it = std::env::args().skip(1);
    while let Some(a) = it.next() {
        match a.as_str() {
            "--publisher" => args.publisher = true,
            "--profile" => {
                let p = it.next().ok_or("--profile needs a name")?;
                if p.is_empty() || !p.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_') {
                    return Err("--profile takes letters, digits, - and _".into());
                }
                args.profile = Some(p);
            }
            "--data-dir" => args.data_dir = Some(it.next().ok_or("--data-dir needs a folder")?.into()),
            "--install-dir" => args.install_dir = Some(it.next().ok_or("--install-dir needs a folder")?.into()),
            other => return Err(format!("unknown option {other}")),
        }
    }
    Ok(args)
}

/// One launcher per data folder (two would share an identity and fight over the install folder). A just
/// restarted launcher waits a moment for the old one to exit.
fn lock_instance(paths: &Paths) -> Result<std::fs::File, String> {
    std::fs::create_dir_all(&paths.data_dir).map_err(|e| format!("{}: {e}", paths.data_dir.display()))?;
    let file = std::fs::OpenOptions::new()
        .create(true)
        .truncate(false)
        .write(true)
        .open(paths.lock_file())
        .map_err(|e| format!("{}: {e}", paths.lock_file().display()))?;
    let deadline = Instant::now() + Duration::from_secs(6);
    loop {
        match file.try_lock() {
            Ok(()) => return Ok(file),
            Err(_) if Instant::now() < deadline => std::thread::sleep(Duration::from_millis(200)),
            Err(_) => return Err("The SHARD/LINE launcher is already running (look in the taskbar).".into()),
        }
    }
}

fn main() -> eframe::Result {
    let own_exe = std::env::current_exe().ok();
    if let Some(exe) = &own_exe {
        vetf_launcher::selfupdate::cleanup_old(exe);
    }
    let (args, mut error) = match parse_args() {
        Ok(a) => (a, None),
        Err(e) => (Args { publisher: false, profile: None, data_dir: None, install_dir: None }, Some(e)),
    };
    let mut paths = Paths::standard(args.profile.as_deref());
    if let Some(d) = args.data_dir {
        paths.data_dir = d;
    }
    if let Some(d) = args.install_dir {
        paths.install_dir = d;
    }
    let lock = match lock_instance(&paths) {
        Ok(f) => Some(f),
        Err(e) => {
            error.get_or_insert(e);
            None
        }
    };
    let startup = gui::Startup { paths, own_exe, publisher_flag: args.publisher, lock, error };
    eframe::run_native(
        "SHARDLINE Launcher",
        gui::native_options(),
        Box::new(move |cc| Ok(Box::new(gui::App::new(cc, startup)))),
    )
}
