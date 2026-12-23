//! Capture mode: real pictures of a map from the game itself (the cel shader, the lighting, shadows, fog, water and
//! the map's state), for agents to check art and send to the user before a playtest. Pictures only: nobody plays,
//! nothing is measured. Agent-facing usage: `design/systems/CAPTURE_MODE.md`.
//!
//! ```text
//! val_etf --capture <job.ron>                       one job, then exit
//! val_etf --capture-map <map> [--shots a,b] [--tick N] [--state key=value].. [--lighting L] [--quality Q]
//!                             [--shadows S] [--fog off|M] [--size WxH] [--out DIR]   the map's standard shots
//!                             [--flythrough] [--flythrough-samples N] [--flythrough-at 0,12.5]
//!                                                   the map's fly-through: its frames, or stills along it
//! val_etf --capture-serve <folder>                  stay open and take jobs dropped into the folder
//! ```
//!
//! A capture run never shows a window or takes the focus (its window is created hidden and never shown; the view
//! renders into an offscreen image), plays no sound, reads and writes none of the player's own files (its config
//! folder is a scratch one), starts no friends service and opens no game port: the level is loaded straight into
//! the match state as hosting would load it, with no server, no players and no bots. The HUD is hidden.
//!
//! Exit codes: 0 every picture written; 2 the job is wrong (unknown map, state, shot or value; nothing rendered);
//! 3 a picture failed (see the sidecar); 4 the sidecar could not be written.

pub mod cast;
pub mod fly;
pub mod flypath;
pub mod harbour_front;
pub mod harbour_yard;
pub mod job;
pub mod kit_sheet;
pub mod report;
pub mod run;
pub mod serve;
pub use vetf_art::capture::states;
pub mod view;

#[cfg(test)]
mod tests;

use crate::config::{self, Cli};
use bevy::app::{RunFixedMainLoop, RunFixedMainLoopSystems};
use bevy::audio::{GlobalVolume, Volume};
use bevy::camera::CameraUpdateSystems;
use bevy::camera::visibility::VisibilitySystems;
use bevy::prelude::*;
use bevy::render::{ExtractSchedule, RenderApp};
use bevy::transform::TransformSystems;
use bevy::window::{PresentMode, WindowResolution};
use bevy::winit::{UpdateMode, WinitSettings};
use job::{CaptureSettings, Job};
use run::{Active, Kind, Phase, ServeState, Session};
use states::CaptureStatesAppExt;
use std::path::PathBuf;

/// How the capture was asked for.
#[derive(Debug, Clone, PartialEq)]
pub enum Mode {
    Once { job: Job, source: String },
    Serve { folder: PathBuf },
}

/// Whether the command line asks for capture mode.
pub fn requested(args: &[String]) -> bool {
    args.iter().any(|a| matches!(a.as_str(), "--capture" | "--capture-map" | "--capture-serve"))
}

/// The capture command line (the arguments after the program name).
pub fn parse_args(args: &[String]) -> Result<Mode, String> {
    let mut it = args.iter();
    let mut mode: Option<&str> = None;
    let mut job = Job::default();
    let mut file: Option<String> = None;
    let mut folder: Option<String> = None;
    let mut flags = false;
    while let Some(a) = it.next() {
        let has_value = it.clone().next().is_some_and(|n| !n.starts_with("--"));
        let mut val = || it.next().cloned().ok_or_else(|| format!("{a} needs a value"));
        match a.as_str() {
            "--capture" | "--capture-map" | "--capture-serve" => {
                if mode.is_some() {
                    return Err("give one of --capture, --capture-map and --capture-serve".into());
                }
                mode = Some(a.as_str());
                // `--capture-serve` alone: the settings' folder (`serve.folder`)
                if a == "--capture-serve" && !has_value {
                    continue;
                }
                let v = val()?;
                match a.as_str() {
                    "--capture" => file = Some(v),
                    "--capture-map" => job.map = v,
                    _ => folder = Some(v),
                }
            }
            "--out" => (job.out, flags) = (Some(val()?), true),
            "--tick" => {
                let v = val()?;
                job.tick = v.parse().map_err(|_| format!("--tick {v}: a whole number"))?;
                flags = true;
            }
            "--state" => {
                let v = val()?;
                let (k, x) = v.split_once('=').ok_or_else(|| format!("--state {v}: write key=value"))?;
                job.states.insert(k.trim().to_string(), x.trim().to_string());
                flags = true;
            }
            "--lighting" => (job.lighting, flags) = (Some(val()?), true),
            "--quality" => (job.quality, flags) = (Some(val()?), true),
            "--shadows" => (job.shadows, flags) = (Some(val()?), true),
            "--fog" => (job.fog, flags) = (Some(job::parse_fog(&val()?)?), true),
            "--shots" => {
                job.standard =
                    Some(val()?.split(',').map(|s| s.trim().to_string()).filter(|s| !s.is_empty()).collect());
                flags = true;
            }
            "--size" => {
                let v = val()?;
                job.size = Some(parse_size(&v).ok_or_else(|| format!("--size {v}: write WxH, e.g. 1600x900"))?);
                flags = true;
            }
            "--flythrough" => {
                job.flythrough.get_or_insert_default();
                flags = true;
            }
            "--flythrough-samples" => {
                let v = val()?;
                let n = v.parse().map_err(|_| format!("--flythrough-samples {v}: a whole number"))?;
                job.flythrough.get_or_insert_default().samples = Some(n);
                flags = true;
            }
            "--flythrough-at" => {
                let v = val()?;
                let times = v
                    .split(',')
                    .map(|s| {
                        s.trim().parse::<f32>().map_err(|_| format!("--flythrough-at {v}: seconds, e.g. 0,12.5,30"))
                    })
                    .collect::<Result<Vec<_>, _>>()?;
                job.flythrough.get_or_insert_default().stills = Some(times);
                flags = true;
            }
            other => return Err(format!("unknown capture argument {other}")),
        }
    }
    match mode {
        Some("--capture") => {
            if flags {
                return Err("--capture takes everything from its job file (use --capture-map for flags)".into());
            }
            let path = file.unwrap_or_default();
            let text = std::fs::read_to_string(&path).map_err(|e| format!("{path}: {e}"))?;
            let job = Job::parse(&text).map_err(|e| format!("{path}: {e}"))?;
            Ok(Mode::Once { job, source: path })
        }
        Some("--capture-map") => Ok(Mode::Once { source: format!("--capture-map {}", job.map), job }),
        Some(_) => {
            if flags {
                return Err("--capture-serve takes its jobs from the folder".into());
            }
            Ok(Mode::Serve { folder: PathBuf::from(folder.unwrap_or_default()) })
        }
        None => Err("no capture mode given".into()),
    }
}

pub fn parse_size(s: &str) -> Option<(u32, u32)> {
    let (w, h) =
        s.trim().to_ascii_lowercase().split_once('x').map(|(w, h)| (w.trim().parse().ok(), h.trim().parse().ok()))?;
    Some((w?, h?))
}

/// The map ids capture knows by name (the error message lists them; any name the game loads works).
pub fn map_list() -> Vec<String> {
    let mut v: Vec<String> =
        ["showhome", "showhome_v3", "showhome_full", "range", "fjord_range", "harbour_yard", "extraction"]
            .iter()
            .map(|s| s.to_string())
            .collect();
    v.extend(vetf_maps::IDS.iter().map(|s| s.to_string()));
    v
}

/// Whether the game can load a map by this id (`showhome_v3::load` without its fallback to Showhome).
pub fn known_map(name: &str) -> bool {
    let n = name.trim().to_ascii_lowercase();
    crate::extraction::is_extraction(&n)
        || crate::showhome_v3::is_v3(&n)
        || vetf_sim::maps::wervik::by_name(&n).is_some()
        || vetf_maps::by_name(&n).is_some()
}

/// The repository root, where relative out folders start: `VETF_REPO` if set; else the checkout the exe was started
/// in (the current directory or a folder above it that holds `game/assets/data/rules.ron`), so an exe built from
/// another worktree still writes a job's pictures and videos into the caller's tree; else the folder above
/// `game/assets`.
pub fn repo_root() -> PathBuf {
    let env = std::env::var_os("VETF_REPO").filter(|v| !v.is_empty()).map(PathBuf::from);
    pick_repo_root(env, std::env::current_dir().ok().as_deref(), config::assets_root())
}

fn pick_repo_root(env: Option<PathBuf>, cwd: Option<&std::path::Path>, assets: &std::path::Path) -> PathBuf {
    if let Some(env) = env {
        return env;
    }
    let held = cwd.and_then(|c| c.ancestors().find(|a| a.join("game/assets/data/rules.ron").is_file()));
    if let Some(root) = held {
        return root.to_path_buf();
    }
    let above = assets.parent().and_then(|g| g.parent()).map(PathBuf::from);
    above.unwrap_or_else(|| cwd.unwrap_or(assets).to_path_buf())
}

#[cfg(test)]
mod root_tests {
    use super::pick_repo_root;
    use std::path::{Path, PathBuf};

    #[test]
    fn a_jobs_out_folder_starts_in_the_callers_checkout() {
        let tmp = std::env::temp_dir().join(format!("vetf_repo_root_{}", std::process::id()));
        let (mine, other) = (tmp.join("mine"), tmp.join("worktree"));
        for r in [&mine, &other] {
            std::fs::create_dir_all(r.join("game/assets/data")).unwrap();
            std::fs::write(r.join("game/assets/data/rules.ron"), "()").unwrap();
        }
        let built = other.join("game/assets");
        // started in a checkout (or a folder inside it): that checkout, wherever the exe was built
        assert_eq!(pick_repo_root(None, Some(&mine.join("game")), &built), mine);
        assert_eq!(pick_repo_root(None, Some(&mine), &built), mine);
        // started elsewhere: the tree the assets are read from
        assert_eq!(pick_repo_root(None, Some(&tmp), &built), other);
        // VETF_REPO wins
        assert_eq!(pick_repo_root(Some(PathBuf::from("C:/x")), Some(&mine), &built), Path::new("C:/x"));
        std::fs::remove_dir_all(&tmp).ok();
    }
}

/// Keep the run off the player's things: a scratch config folder (settings, profile, friends), no friends service.
pub(crate) fn isolate() {
    let dir = std::env::temp_dir().join("vetf_capture").join("config");
    let _ = std::fs::create_dir_all(&dir);
    // SAFETY: called first thing in `main`, before any other thread exists.
    unsafe {
        std::env::set_var("VETF_CONFIG_DIR", &dir);
        std::env::set_var("VETF_FRIENDS", "0");
    }
}

/// Capture mode's `main`: the game's plugins with a hidden window, plus [`CapturePlugin`].
pub fn main(args: &[String]) -> AppExit {
    isolate();
    let mode = match parse_args(args) {
        Ok(m) => m,
        Err(e) => {
            eprintln!("capture: {e}");
            return AppExit::from_code(2);
        }
    };
    let settings = CaptureSettings::load();
    // `--capture-serve` with no folder: the one every agent drops its jobs into
    let mode = match mode {
        Mode::Serve { folder } if folder.as_os_str().is_empty() => {
            Mode::Serve { folder: PathBuf::from(&settings.serve.folder) }
        }
        m => m,
    };
    // A capture session reads the maps' data from the asset folder, so a changed file shows without a restart
    // (`vetf_sim::maps::data`); a played game keeps the copy it was built with.
    vetf_sim::maps::data::set_assets_root(config::assets_root());
    let (size, lock) = match &mode {
        Mode::Once { job, .. } => {
            if job.kit_sheet.is_none() && !known_map(&job.map) {
                eprintln!("capture: unknown map \"{}\" (known: {})", job.map, map_list().join(", "));
                return AppExit::from_code(2);
            }
            (job.size.unwrap_or(settings.size), None)
        }
        Mode::Serve { folder } => {
            if let Err(e) = std::fs::create_dir_all(folder) {
                eprintln!("capture: {}: {e}", folder.display());
                return AppExit::from_code(2);
            }
            match serve::acquire_lock(folder) {
                Ok(l) => (settings.size, Some(l)),
                Err(e) => {
                    eprintln!("capture: {e}");
                    return AppExit::from_code(2);
                }
            }
        }
    };

    let data = config::load_game_data();
    let hz = data.net.tick_hz as f32;
    crate::big_stack_task_pools(std::env::var("VETF_THREADS").ok().as_deref());
    let mut app = App::new();
    app.add_plugins(
        DefaultPlugins
            .set(crate::render::executor::task_pools(std::env::var("VETF_THREADS").ok().as_deref()))
            .set(WindowPlugin {
                primary_window: Some(Window {
                    title: "SHARD/LINE capture".into(),
                    resolution: WindowResolution::new(size.0, size.1).with_scale_factor_override(1.0),
                    present_mode: PresentMode::AutoNoVsync,
                    // Never shown, never focused, not on the taskbar: the view renders into an image.
                    visible: false,
                    focused: false,
                    skip_taskbar: true,
                    ..default()
                }),
                ..default()
            })
            .set(AssetPlugin { file_path: config::assets_root().to_string_lossy().into_owned(), ..default() })
            .set(bevy::log::LogPlugin {
                filter: "info,wgpu=error,naga=warn,lightyear=warn,bevy_replicon=warn".into(),
                ..default()
            }),
    );
    let cli = Cli { width: size.0, height: size.1, name: "CAPTURE".into(), name_given: true, ..Cli::default() };
    crate::add_game(&mut app, cli, data);

    let kind = match &mode {
        Mode::Once { .. } => Kind::Once,
        Mode::Serve { folder } => {
            Kind::Serve(ServeState {
                folder: folder.clone(),
                lock,
                next_poll: 0.0,
                idle_since: 0.0,
                last: Vec::new(),
                pending: Vec::new(),
                streak: 0,
                note: Default::default(),
            })
        }
    };
    app.insert_resource(Session {
        settings,
        kind,
        phase: Phase::Starting,
        job: None,
        queued: None,
        hz,
        repo_root: repo_root(),
        loaded: None,
        baseline: None,
    });
    app.add_plugins(CapturePlugin);

    if let Mode::Once { job, source } = mode {
        let planned = run::plan_job(app.world(), &job);
        match planned {
            Ok(plan) => {
                let active = Active {
                    plan,
                    source,
                    stem: None,
                    run: 1,
                    started_at: report::unix_now(),
                    shots: Vec::new(),
                    errors: Vec::new(),
                    fly: None,
                    level_kept: false,
                    started_t: 0.0,
                };
                app.world_mut().resource_mut::<Session>().queued = Some(active);
            }
            Err(e) => {
                eprintln!("capture: {e}");
                return AppExit::from_code(2);
            }
        }
    }
    app.run()
}

/// The capture session's systems (needs [`Session`]).
pub struct CapturePlugin;

impl Plugin for CapturePlugin {
    fn build(&self, app: &mut App) {
        let watch = run::PipelineWatch::default();
        app.insert_resource(GlobalVolume { volume: Volume::SILENT })
            .insert_resource(WinitSettings {
                focused_mode: UpdateMode::Continuous,
                unfocused_mode: UpdateMode::Continuous,
            })
            .insert_resource(crate::dev_reload::LevelRespawn { allowed: true, requested: false })
            .insert_resource(watch.clone())
            .init_resource::<run::ActiveView>()
            .init_resource::<run::ActiveState>()
            .init_resource::<run::CaptureTarget>()
            .init_resource::<run::Quiet>()
            .init_resource::<run::Inbox>()
            .init_resource::<run::RerunWanted>()
            .init_resource::<run::ActiveFog>()
            .init_resource::<fly::FlyOut>()
            .add_capture_states(harbour_yard::states())
            .add_capture_states(harbour_front::states())
            .add_systems(Startup, run::prepare)
            .add_systems(First, run::fog_back)
            .add_systems(PreUpdate, run::drive)
            .add_systems(RunFixedMainLoop, run::pin_tick.in_set(RunFixedMainLoopSystems::AfterFixedMainLoop))
            .add_systems(
                PostUpdate,
                (run::apply_states, run::place_camera, run::hide_ui)
                    .chain()
                    .before(TransformSystems::Propagate)
                    .before(CameraUpdateSystems)
                    .before(VisibilitySystems::VisibilityPropagate),
            )
            // after the interiors' fog blend, the last writer of the camera's fog
            .add_systems(PostUpdate, run::fog_on.after(crate::render::interior::InteriorSystems))
            .add_systems(Update, (run::keep_paused, run::note_changes))
            .add_systems(Last, run::track_quiet);
        if let Some(render) = app.get_sub_app_mut(RenderApp) {
            render.insert_resource(watch).add_systems(ExtractSchedule, run::count_pipelines);
        }
    }
}
