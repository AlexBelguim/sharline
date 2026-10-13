//! SHARD/LINE launcher. Usage:
//!
//! ```text
//! shardline_launcher [--publisher] [--profile <name>] [--data-dir <dir>] [--install-dir <dir>] [--shots <dir>]
//!                    [--create-shortcuts]
//! ```
//!
//! - `--publisher` shows the Publish tab (publisher setup) even before a release key exists. With a key in
//!   `%APPDATA%\SHARDLINE\launcher\release_key` the launcher is in publisher mode anyway.
//! - `--profile <name>` uses separate data, install and game config folders (try a "friend" launcher, or a second
//!   PC for moving an account, on the same PC).
//! - `--shots <dir>` saves a PNG of every page with made-up data and closes (no network, no files touched).
//! - `--create-shortcuts` makes (or updates) this launcher's Desktop and Start Menu shortcuts, prints what it did and
//!   exits without a window; with `--publisher` they are the publisher's ("SHARD∕LINE Launcher (publisher)",
//!   `Launcher - publisher.cmd` runs this after each build).

#![cfg_attr(windows, windows_subsystem = "windows")]

mod gui;

use std::path::PathBuf;
use std::time::{Duration, Instant};
use vetf_launcher::settings::Paths;

#[derive(Default)]
struct Args {
    publisher: bool,
    profile: Option<String>,
    data_dir: Option<PathBuf>,
    install_dir: Option<PathBuf>,
    shots: Option<PathBuf>,
    create_shortcuts: bool,
}

fn parse_args() -> Result<Args, String> {
    let mut args = Args::default();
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
            "--shots" => args.shots = Some(it.next().ok_or("--shots needs a folder")?.into()),
            "--create-shortcuts" => args.create_shortcuts = true,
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

/// `--create-shortcuts`: the shortcuts to the running launcher, then exit (1 on failure). The output reaches a
/// console when the caller redirects it (`Launcher - publisher.cmd` does).
fn create_shortcuts(paths: &Paths, publisher: bool, own_exe: Option<&std::path::Path>) -> std::process::ExitCode {
    use vetf_launcher::setup::{self, Places};
    let places = if publisher { Places::publisher() } else { Places::friend(paths) };
    let Some(exe) = own_exe else {
        println!("Can't find the launcher's own file; no shortcuts made.");
        return std::process::ExitCode::FAILURE;
    };
    match setup::create_shortcuts(exe, &places, true) {
        Ok(made) => {
            for link in made {
                println!("Shortcut: {}", link.display());
            }
            println!("They start: {} {}", exe.display(), places.args);
            std::process::ExitCode::SUCCESS
        }
        Err(e) => {
            println!("No shortcuts made: {e:#}");
            std::process::ExitCode::FAILURE
        }
    }
}

fn main() -> std::process::ExitCode {
    let (args, mut error) = match parse_args() {
        Ok(a) => (a, None),
        Err(e) => (Args::default(), Some(e)),
    };
    let shots = args.shots.clone();
    let own_exe = std::env::current_exe().ok();
    if let (Some(exe), None) = (&own_exe, &shots) {
        vetf_launcher::selfupdate::cleanup_old(exe);
    }
    let mut paths = Paths::standard(args.profile.as_deref());
    if let Some(d) = args.data_dir {
        paths.data_dir = d;
    }
    if let Some(d) = args.install_dir {
        paths.install_dir = d;
    }
    if args.create_shortcuts {
        return create_shortcuts(&paths, args.publisher, own_exe.as_deref());
    }
    // Screenshots touch nothing: no instance lock either.
    let lock = match &shots {
        Some(_) => None,
        None => match lock_instance(&paths) {
            Ok(f) => Some(f),
            Err(e) => {
                error.get_or_insert(e);
                None
            }
        },
    };
    let options = gui::native_options(shots.is_some());
    let startup = gui::Startup { paths, own_exe, publisher_flag: args.publisher, lock, error, shots };
    match eframe::run_native(
        "SHARDLINE Launcher",
        options,
        Box::new(move |cc| Ok(Box::new(gui::App::new(cc, startup)))),
    ) {
        Ok(()) => std::process::ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("{e}");
            std::process::ExitCode::FAILURE
        }
    }
}
