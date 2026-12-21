//! The capture session's systems: the job's state machine ([`drive`]), the camera on the shot ([`place_camera`]), the
//! HUD hidden ([`hide_ui`]), the map's state and tick held ([`apply_states`], [`pin_tick`]), and the "is the frame
//! steady" signals ([`track_quiet`], [`count_pipelines`]): no asset finished loading, no render pipeline waiting to
//! compile and the entity count steady, for `quiet_frames` frames in a row.

use super::fly::{self, FlyOut, Manifest, Writers};
use super::job::{self, CaptureSettings, Job, MapShots, Plan};
use super::report::{FlyReport, Report, ShotReport, unix_now};
use super::states::{CaptureStates, MapState};
use super::view::{self, Bounds, View};
use super::{known_map, serve};
use crate::AppState;
use crate::config::CurrentLevel;
use crate::render::{ViewCamera, Viewmodel};
use crate::settings::{Overlay, Settings, SettingsData, WindowModeChoice};
use bevy::camera::{RenderTarget, ScalingMode};
use bevy::ecs::entity::Entities;
use bevy::ecs::world::CommandQueue;
use bevy::prelude::*;
use bevy::render::render_resource::{PipelineCache, TextureFormat};
use bevy::render::view::screenshot::{Screenshot, ScreenshotCaptured};
use bevy::shader::Shader;
use bevy::window::PrimaryWindow;
use std::fs::File;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

/// What kind of session: one job then exit, or a server taking jobs from a folder.
pub enum Kind {
    Once,
    Serve(ServeState),
}

pub struct ServeState {
    pub folder: PathBuf,
    pub lock: Option<File>,
    pub next_poll: f64,
    pub idle_since: f64,
    /// The jobs that asked to run again on a change, newest last: at most `serve.reruns_per_agent` per agent.
    pub last: Vec<Rerun>,
    /// The ones of `last` (by name) a change has asked for, in order.
    pub pending: Vec<String>,
    /// How many jobs in a row went to the map that is loaded (`serve.same_map_streak`).
    pub streak: u32,
    pub note: serve::StatusNote,
}

/// A job a serve session takes again when a file it shows changes.
#[derive(Debug, Clone)]
pub struct Rerun {
    pub job: Job,
    pub stem: String,
    pub runs: u32,
}

/// Remember `job` as one to take again: an agent keeps its last `per_agent`, older ones go.
pub fn remember(last: &mut Vec<Rerun>, job: &Job, stem: &str, per_agent: u32) {
    last.retain(|r| r.stem != stem);
    last.push(Rerun { job: job.clone(), stem: stem.to_string(), runs: 1 });
    let mine: Vec<usize> = (0..last.len()).filter(|&i| last[i].job.agent == job.agent).collect();
    let over = mine.len().saturating_sub(per_agent.max(1) as usize);
    for &i in mine[..over].iter().rev() {
        last.remove(i);
    }
}

/// The remembered jobs (by name) the changes `scopes` ask for: only the ones whose map a change touches.
pub fn reruns_for(last: &[Rerun], scopes: &[crate::dev_reload::scope::Scope]) -> Vec<String> {
    last.iter().filter(|r| scopes.iter().any(|s| s.touches(&r.job.map))).map(|r| r.stem.clone()).collect()
}

/// The job being captured.
pub struct Active {
    pub plan: Plan,
    pub source: String,
    /// A serve job's name (its result file).
    pub stem: Option<String>,
    pub run: u32,
    pub started_at: u64,
    pub shots: Vec<ShotReport>,
    pub errors: Vec<String>,
    /// The fly-through's report, once it has rendered (or failed).
    pub fly: Option<FlyReport>,
    /// The level on screen was kept for this job.
    pub level_kept: bool,
    /// When it started (the session's clock).
    pub started_t: f64,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Phase {
    /// The first frame: remember the player-default settings, then start.
    Starting,
    /// A server between jobs.
    Idle,
    /// The level is going in.
    Load {
        since: f64,
    },
    /// The camera is on shot `i`, waiting for a steady frame.
    Settle {
        i: usize,
        since: f64,
        frames: u32,
    },
    /// Shot `i`'s picture is on its way back from the GPU.
    Grab {
        i: usize,
        since: f64,
        placed: f64,
        frames: u32,
    },
    /// The camera is on the fly-through's first frame, waiting for a steady frame (the shots' rules).
    FlySettle {
        since: f64,
        frames: u32,
    },
    /// Fly-through frame `k`: `held` frames rendered at its pose so far (0: not placed yet), since when (wall clock:
    /// the game's clock runs on the video's time here).
    Fly {
        k: u32,
        held: u32,
        since: std::time::Instant,
    },
    /// Every frame asked for: waiting for the last pictures to come back and be written (`written` at `since`).
    FlyDrain {
        since: std::time::Instant,
        written: u32,
    },
    Done,
}

#[derive(Resource)]
pub struct Session {
    pub settings: CaptureSettings,
    pub kind: Kind,
    pub phase: Phase,
    pub job: Option<Active>,
    /// A one-job session's job, started on the first frame.
    pub queued: Option<Active>,
    /// The simulation's rate (`net.ron`).
    pub hz: f32,
    pub repo_root: PathBuf,
    /// The map the level was last built for.
    pub loaded: Option<String>,
    /// A new player's settings, which every job starts from.
    pub baseline: Option<Settings>,
}

/// Where the view camera goes (none: where the game put it).
#[derive(Resource, Default)]
pub struct ActiveView(pub Option<View>);

/// The map state being shown.
#[derive(Resource, Default)]
pub struct ActiveState(pub Option<MapState>);

/// The shot's fog over the map's own (none: the map's), and the fog each camera had before it was put on, to give
/// back at the start of the next frame.
#[derive(Resource, Default)]
pub struct ActiveFog {
    pub fog: Option<job::Fog>,
    saved: Vec<(Entity, DistanceFog)>,
}

/// The image the view camera renders into, and its size.
#[derive(Resource, Default)]
pub struct CaptureTarget(pub Option<(Handle<Image>, (u32, u32))>);

/// How many frames in a row nothing loaded, nothing compiled and the entity count held; and what last broke it.
#[derive(Resource, Default)]
pub struct Quiet {
    pub frames: u32,
    pub entities: u32,
    pub reason: &'static str,
}

/// Render pipelines waiting to compile (written by the render world).
#[derive(Resource, Clone, Default)]
pub struct PipelineWatch(pub Arc<AtomicUsize>);

/// The picture wanted (shot index, file) and the one that came back (shot index, a warning or an error).
#[derive(Resource, Default)]
pub struct Inbox {
    pub want: Option<(usize, PathBuf)>,
    pub got: Option<(usize, Result<Option<String>, String>)>,
}

/// The data files and shaders that changed, by what they touch: a serve session takes the jobs that show them
/// again (if they asked to).
#[derive(Resource, Default)]
pub struct RerunWanted(pub Vec<crate::dev_reload::scope::Scope>);

fn now(world: &World) -> f64 {
    world.resource::<Time<Real>>().elapsed_secs_f64()
}

/// The first frame's settings for a capture: silent, windowed, no overlay.
pub fn prepare(mut settings: ResMut<Settings>) {
    settings.audio.master = 0.0;
    settings.video.window_mode = WindowModeChoice::Windowed;
    settings.video.overlay = Overlay::Off;
}

/// The session's state machine (exclusive, `PreUpdate`).
pub fn drive(world: &mut World) {
    let t = now(world);
    respawn_on_request(world);
    let phase = world.resource::<Session>().phase;
    match phase {
        Phase::Starting => {
            let baseline = world.resource::<Settings>().clone();
            let queued = {
                let mut s = world.resource_mut::<Session>();
                s.baseline = Some(baseline);
                s.queued.take()
            };
            match queued {
                Some(active) => start_job(world, active, t),
                None => {
                    let mut s = world.resource_mut::<Session>();
                    let s = &mut *s;
                    s.phase = Phase::Idle;
                    if let Kind::Serve(serve) = &mut s.kind {
                        serve.idle_since = t;
                        serve::write_status(&serve.folder, "idle", None, &serve.note);
                        info!("capture server: waiting for jobs in {}", serve.folder.display());
                    }
                }
            }
        }
        Phase::Idle => serve_tick(world, t),
        Phase::Load { since } => {
            let camera = world.query_filtered::<(), With<ViewCamera>>().iter(world).next().is_some();
            let s = world.resource::<Session>();
            let (min, timeout, quiet_need) =
                (s.settings.min_load_s as f64, s.settings.load_timeout_s as f64, s.settings.quiet_frames);
            let map = s.job.as_ref().map(|a| a.plan.map.clone()).unwrap_or_default();
            let in_game = *world.resource::<State<AppState>>().get() == AppState::InGame;
            let level_in = crate::showhome_v3::is_loaded_as(
                world.get_resource::<CurrentLevel>().map(|l| &*l.0),
                world.get_resource::<crate::showhome_v3::LoadedMap>(),
                &map,
            );
            let (quiet, reason) = (world.resource::<Quiet>().frames, world.resource::<Quiet>().reason);
            if in_game && level_in && camera && t - since >= min && quiet >= quiet_need {
                info!("capture: {map} is in ({:.1} s)", t - since);
                check_still_path(world);
                let no_shots = world.resource::<Session>().job.as_ref().is_some_and(|a| a.plan.shots.is_empty());
                if no_shots { begin_fly(world, t) } else { begin_shot(world, 0, t) }
            } else if t - since > timeout {
                let why = if !in_game || !level_in {
                    "the level never went in".to_string()
                } else {
                    format!("it never got steady (last: {reason})")
                };
                fail_rest(world, 0, &format!("the level did not finish loading in {timeout:.0} s: {why}"));
                finish_job(world, t);
            }
        }
        Phase::Settle { i, since, frames } => {
            let frames = frames + 1;
            let s = &world.resource::<Session>().settings;
            let (need_frames, need_s, quiet_need, timeout) =
                (s.settle_frames, s.settle_s as f64, s.quiet_frames, s.shot_timeout_s as f64);
            let (quiet, reason) = (world.resource::<Quiet>().frames, world.resource::<Quiet>().reason);
            if frames >= need_frames && t - since >= need_s && quiet >= quiet_need {
                grab(world, i, since, frames, t);
            } else if t - since > timeout {
                let why = format!("the frame never got steady in {timeout:.0} s (last: {reason})");
                fail_shot(world, i, &why, frames, (t - since) as f32);
                next_shot(world, i, t);
            } else {
                world.resource_mut::<Session>().phase = Phase::Settle { i, since, frames };
            }
        }
        Phase::Grab { i, since, placed, frames } => {
            let got = world.resource_mut::<Inbox>().got.take();
            match got {
                Some((gi, result)) if gi == i => {
                    record_shot(world, i, result, frames + 1, (t - placed) as f32);
                    next_shot(world, i, t);
                }
                _ if t - since > world.resource::<Session>().settings.save_timeout_s as f64 => {
                    world.resource_mut::<Inbox>().want = None;
                    fail_shot(world, i, "the picture never came back from the GPU", frames, (t - placed) as f32);
                    next_shot(world, i, t);
                }
                _ => world.resource_mut::<Session>().phase = Phase::Grab { i, since, placed, frames: frames + 1 },
            }
        }
        Phase::FlySettle { since, frames } => fly_settle(world, since, frames + 1, t),
        Phase::Fly { k, held, since } => fly_step(world, k, held, since),
        Phase::FlyDrain { since, written } => fly_drain(world, since, written, t),
        Phase::Done => {}
    }
}

/// Stills along a fly-through: log where its path comes too close to geometry (the video's sidecar lists it too).
fn check_still_path(world: &World) {
    let Some(f) = world.resource::<Session>().job.as_ref().and_then(|a| a.plan.fly_stills.clone()) else { return };
    let Some(level) = world.get_resource::<CurrentLevel>() else { return };
    let warnings = fly::clearance(&level.0.world, &f, world.resource::<Session>().settings.flythrough.clearance_m);
    if warnings.is_empty() {
        info!("capture: fly-through {}: the path keeps clear of walls and terrain", f.name);
    }
    for w in warnings {
        warn!("capture: fly-through {}: {w}", f.name);
    }
}

/// The job's plan and its fly-through.
fn fly_plan(world: &World) -> Option<(Plan, job::PlannedFly)> {
    let plan = world.resource::<Session>().job.as_ref()?.plan.clone();
    let fly = plan.fly.clone()?;
    Some((plan, fly))
}

/// Start the fly-through: its folder, the clearance check, the camera on the first frame, then the steady wait.
fn begin_fly(world: &mut World, t: f64) {
    let Some((plan, f)) = fly_plan(world) else {
        finish_job(world, t);
        return;
    };
    let mut out = FlyOut::default();
    if let Err(e) = fly::prepare_dir(&f) {
        out.error = Some(e);
        world.insert_resource(out);
        finish_fly(world, t);
        return;
    }
    let clearance_m = world.resource::<Session>().settings.flythrough.clearance_m;
    if let Some(level) = world.get_resource::<CurrentLevel>() {
        out.clip_warnings = fly::clearance(&level.0.world, &f, clearance_m);
    }
    for w in &out.clip_warnings {
        warn!("capture: fly-through {}: {w}", f.name);
    }
    world.insert_resource(out);
    info!(
        "capture: fly-through {} ({} frames at {} fps, {:.1} s) into {}",
        f.name,
        f.frames(),
        f.fps,
        f.path.seconds(),
        f.dir.display()
    );
    place_fly(world, &plan, &f, 0);
    world.resource_mut::<Quiet>().frames = 0;
    world.resource_mut::<Session>().phase = Phase::FlySettle { since: t, frames: 0 };
}

/// Put the camera, the tick and the states on frame `k`'s pose.
fn place_fly(world: &mut World, plan: &Plan, f: &job::PlannedFly, k: u32) {
    let t = f.time(k);
    let pose = f.path.at(t);
    let aspect = plan.size.0 as f32 / plan.size.1.max(1) as f32;
    world.resource_mut::<ActiveView>().0 = Some(fly::pose_view(&pose, aspect));
    world.resource_mut::<ActiveFog>().fog = f.fog;
    let hz = world.resource::<Session>().hz;
    world.resource_mut::<ActiveState>().0 =
        Some(MapState { map: plan.map.clone(), tick: f.tick_at(t, hz), hz, states: f.states.clone() });
}

/// The game's clock for the next frame: the video's time `secs` after the first frame (plus `nudge` microseconds,
/// so a frame held on one pose never has a zero time step).
fn set_video_time(world: &mut World, secs: f32, nudge: u32) {
    let Some(base) = world.resource::<FlyOut>().base else { return };
    let at = base
        + std::time::Duration::from_secs_f64(secs as f64)
        + std::time::Duration::from_micros(nudge.min(1000) as u64);
    world.insert_resource(bevy::time::TimeUpdateStrategy::ManualInstant(at));
}

/// The first frame waits for a steady frame like a shot; then the writers start and the clock follows the video.
fn fly_settle(world: &mut World, since: f64, frames: u32, t: f64) {
    let s = &world.resource::<Session>().settings;
    let (need_frames, need_s, quiet_need, timeout) =
        (s.settle_frames, s.settle_s as f64, s.quiet_frames, s.shot_timeout_s as f64);
    let (writers, queue) = (s.flythrough.writers, s.flythrough.queue);
    let (quiet, reason) = (world.resource::<Quiet>().frames, world.resource::<Quiet>().reason);
    if frames >= need_frames && t - since >= need_s && quiet >= quiet_need {
        let Some((_, f)) = fly_plan(world) else { return };
        {
            let mut out = world.resource_mut::<FlyOut>();
            out.writers = Some(Writers::start(&f, writers, queue));
            out.started = Some(std::time::Instant::now());
            out.base = Some(bevy::platform::time::Instant::now());
        }
        set_video_time(world, 0.0, 0);
        grab_fly(world, 0);
        next_fly_frame(world, &f, 0);
    } else if t - since > timeout {
        world.resource_mut::<FlyOut>().error =
            Some(format!("the first frame never got steady in {timeout:.0} s (last: {reason})"));
        finish_fly(world, t);
    } else {
        world.resource_mut::<Session>().phase = Phase::FlySettle { since, frames };
    }
}

/// After frame `k` is asked for: the next frame, or the wait for the last pictures.
fn next_fly_frame(world: &mut World, f: &job::PlannedFly, k: u32) {
    let now = std::time::Instant::now();
    world.resource_mut::<Session>().phase = if k + 1 < f.frames() {
        Phase::Fly { k: k + 1, held: 0, since: now }
    } else {
        Phase::FlyDrain { since: now, written: 0 }
    };
}

/// One step of the fly-through: place frame `k`'s pose, hold it `hold_frames` frames with nothing loading or
/// compiling, then ask for its picture.
fn fly_step(world: &mut World, k: u32, held: u32, since: std::time::Instant) {
    let Some((plan, f)) = fly_plan(world) else { return };
    if held == 0 {
        place_fly(world, &plan, &f, k);
        set_video_time(world, f.time(k), 0);
        world.resource_mut::<Session>().phase = Phase::Fly { k, held: 1, since };
        return;
    }
    let s = &world.resource::<Session>().settings.flythrough;
    let (need_held, need_quiet, timeout) = (s.hold_frames.max(1), s.quiet_frames, s.frame_timeout_s);
    let (quiet, reason) = (world.resource::<Quiet>().frames, world.resource::<Quiet>().reason);
    if held >= need_held && quiet >= need_quiet {
        if held > need_held {
            let wait = since.elapsed().as_secs_f32();
            let mut out = world.resource_mut::<FlyOut>();
            out.waited_steps += 1;
            out.longest_wait_s = out.longest_wait_s.max(wait);
        }
        grab_fly(world, k);
        next_fly_frame(world, &f, k);
        if k % 300 == 0 {
            info!("capture: fly-through {}: frame {k} of {}", f.name, f.frames());
        }
    } else if since.elapsed().as_secs_f32() > timeout {
        world.resource_mut::<FlyOut>().error =
            Some(format!("frame {k} ({:.2} s) never got quiet in {timeout:.0} s (last: {reason})", f.time(k)));
        world.resource_mut::<Session>().phase = Phase::FlyDrain { since: std::time::Instant::now(), written: 0 };
    } else {
        set_video_time(world, f.time(k), held);
        world.resource_mut::<Session>().phase = Phase::Fly { k, held: held + 1, since };
    }
}

/// Ask for frame `k`'s picture: it comes back to the writers.
fn grab_fly(world: &mut World, k: u32) {
    let Some((handle, _)) = world.resource::<CaptureTarget>().0.clone() else { return };
    if let Some(w) = world.resource_mut::<FlyOut>().writers.as_mut() {
        w.asked += 1;
    }
    world.spawn(Screenshot::image(handle)).observe(move |ev: On<ScreenshotCaptured>, out: Res<FlyOut>| {
        if let Some(w) = &out.writers {
            w.send(k, ev.image.clone());
        }
    });
}

/// Wait for every picture asked for to come back and be written (as long as they keep coming).
fn fly_drain(world: &mut World, since: std::time::Instant, written: u32, t: f64) {
    let (drained, now_written) =
        world.resource::<FlyOut>().writers.as_ref().map_or((true, 0), |w| (w.drained(), w.written()));
    let patience = world.resource::<Session>().settings.save_timeout_s;
    if drained {
        finish_fly(world, t);
    } else if now_written != written {
        world.resource_mut::<Session>().phase =
            Phase::FlyDrain { since: std::time::Instant::now(), written: now_written };
    } else if since.elapsed().as_secs_f32() > patience {
        let missing = world.resource::<FlyOut>().writers.as_ref().map_or(0, |w| w.asked - w.received().min(w.asked));
        let mut out = world.resource_mut::<FlyOut>();
        if out.error.is_none() {
            out.error = Some(format!("{missing} pictures never came back from the GPU"));
        }
        finish_fly(world, t);
    }
}

/// The fly-through is over: the clock back to the wall's, the writers closed, its report (and on success the
/// encoder's `flythrough.json`), then the job's end.
fn finish_fly(world: &mut World, t: f64) {
    world.insert_resource(bevy::time::TimeUpdateStrategy::Automatic);
    let Some((plan, f)) = fly_plan(world) else {
        finish_job(world, t);
        return;
    };
    let (hz, encode) = {
        let s = world.resource::<Session>();
        (s.hz, s.settings.flythrough.encode.clone())
    };
    let mut out = std::mem::take(&mut *world.resource_mut::<FlyOut>());
    let (written, mut errors) = match out.writers.take() {
        Some(w) => {
            let n = w.written();
            (n, w.finish())
        }
        None => (0, Vec::new()),
    };
    let frames = f.frames();
    if out.error.is_none() && written < frames && errors.is_empty() {
        out.error = Some(format!("{written} of {frames} frames written"));
    }
    if out.error.is_none() && !errors.is_empty() {
        out.error = Some(format!("{} frames failed to write, the first: {}", errors.len(), errors.remove(0)));
    }
    let manifest = Manifest::of(&plan, &f, hz, &encode, &out.clip_warnings);
    if out.error.is_none()
        && let Err(e) = manifest.write(&f)
    {
        out.error = Some(e);
    }
    let ok = out.error.is_none();
    if ok {
        info!(
            "capture: fly-through {}: {frames} frames in {}; encode them with `node tools/flythrough_encode.mjs {}`",
            f.name,
            f.dir.display(),
            fly::manifest_path(&f).display()
        );
    } else {
        error!("capture: fly-through {} failed: {}", f.name, out.error.as_deref().unwrap_or(""));
    }
    let report = FlyReport {
        name: f.name.clone(),
        ok,
        error: out.error.clone(),
        dir: f.dir.display().to_string(),
        pattern: f.pattern(),
        frames,
        written,
        fps: f.fps,
        seconds: manifest.seconds,
        video: f.video.display().to_string(),
        tick_from: manifest.tick_from,
        tick_to: manifest.tick_to,
        note: f.note.clone(),
        clip_warnings: out.clip_warnings.clone(),
        waited_steps: out.waited_steps,
        longest_wait_s: out.longest_wait_s,
        render_s: out.started.map_or(0.0, |s| s.elapsed().as_secs_f32()),
    };
    if let Some(a) = world.resource_mut::<Session>().job.as_mut() {
        a.fly = Some(report);
    }
    finish_job(world, t);
}

/// A data change asked for the level again (dev reload): the next job (or re-run) builds it afresh.
fn respawn_on_request(world: &mut World) {
    let Some(mut r) = world.get_resource_mut::<crate::dev_reload::LevelRespawn>() else { return };
    if r.requested {
        r.requested = false;
        world.resource_mut::<Session>().loaded = None;
    }
}

/// Start a job: its settings, its picture size, fresh data if it asks, the level, then the loading wait.
fn start_job(world: &mut World, active: Active, t: f64) {
    let plan = active.plan.clone();
    info!("capture: {} ({} shots) into {}", plan.map, plan.shots.len(), plan.out.display());
    let serving = matches!(world.resource::<Session>().kind, Kind::Serve(_));
    if let Kind::Serve(s) = &world.resource::<Session>().kind {
        serve::write_status(&s.folder, "working", active.stem.as_deref(), &s.note);
    }
    world.resource_mut::<Session>().job = Some(Active { started_t: t, ..active });

    // the settings: a new player's, with the job's lighting and quality
    let mut settings =
        world.resource::<Session>().baseline.clone().unwrap_or_else(|| world.resource::<Settings>().clone());
    if let Some(p) = plan.quality {
        let presets = world.resource::<SettingsData>().presets.clone();
        settings.apply_preset(p, &presets);
    }
    if let Some(s) = plan.shadows {
        settings.video.shadows = s;
    }
    if let Some(l) = plan.lighting {
        settings.video.lighting_style = l;
    }
    *world.resource_mut::<Settings>() = settings;

    // the picture: an image the size of the job (the hidden window too, for anything that reads its size)
    let size = plan.size;
    if world.resource::<CaptureTarget>().0.as_ref().is_none_or(|(_, s)| *s != size) {
        let image = Image::new_target_texture(size.0, size.1, TextureFormat::Rgba8UnormSrgb, None);
        let handle = world.resource_mut::<Assets<Image>>().add(image);
        world.resource_mut::<CaptureTarget>().0 = Some((handle, size));
    }
    let mut windows = world.query_filtered::<&mut Window, With<PrimaryWindow>>();
    for mut w in windows.iter_mut(world) {
        if (w.resolution.physical_width(), w.resolution.physical_height()) != size {
            w.resolution.set_scale_factor_override(Some(1.0));
            w.resolution.set_physical_resolution(size.0, size.1);
        }
    }

    // A server that watches the data folder (`dev-reload`) has every change already: it keeps the level between
    // jobs of one map. Without the watcher a served job reads the data again, as before.
    let reload = plan.reload.unwrap_or(serving && !cfg!(feature = "dev-reload"));
    if reload {
        crate::dev_reload::reload_all(world);
    }
    if let Some(mut board) = world.get_resource_mut::<crate::build_pins::PinBoard>() {
        board.capture = plan.pins;
    }
    let first = plan.shots.first().map(|p| (p.tick, p.states.clone())).unwrap_or_default();
    let hz = world.resource::<Session>().hz;
    world.resource_mut::<ActiveState>().0 =
        Some(MapState { map: plan.map.clone(), tick: first.0, hz, states: first.1 });
    world.resource_mut::<ActiveView>().0 = None;
    world.resource_mut::<ActiveFog>().fog = None;

    let key = plan.level_key();
    // a kit sheet is a new bench every time
    let fresh =
        reload || plan.kit_sheet.is_some() || world.resource::<Session>().loaded.as_deref() != Some(key.as_str());
    if fresh {
        let entered = match &plan.kit_sheet {
            Some(sheet) => enter_bench(world, sheet),
            None => enter_level(world, &plan.map, plan.builder.clone().unwrap_or_default()),
        };
        if let Err(e) = entered {
            world.resource_mut::<Session>().loaded = None;
            if let Some(a) = world.resource_mut::<Session>().job.as_mut() {
                a.errors.push(format!("cannot load {}: {e}", plan.map));
            }
            fail_rest(world, 0, "the level did not load");
            finish_job(world, t);
            return;
        }
        world.resource_mut::<Session>().loaded = Some(key);
    }
    if let Some(a) = world.resource_mut::<Session>().job.as_mut() {
        a.level_kept = !fresh;
    }
    // the job's stand-ins (the last job's go, also from a level that was kept)
    super::cast::place(world, &plan.cast);
    // the first shot's view from the start, so its pipelines compile while the level loads
    if let Some(p) = plan.shots.first() {
        let v = resolve_view(world, &plan, 0, p);
        world.resource_mut::<ActiveView>().0 = Some(v);
        world.resource_mut::<ActiveFog>().fog = p.fog;
    } else if let Some(f) = &plan.fly {
        place_fly(world, &plan, f, 0);
    }
    world.resource_mut::<Quiet>().frames = 0;
    // a level that is already in has no loading wait: only the steady frames
    let min_load = world.resource::<Session>().settings.min_load_s as f64;
    world.resource_mut::<Session>().phase = Phase::Load { since: if fresh { t } else { t - min_load } };
}

/// A kit sheet's bench in place of a map: a floor, and the sheet's pieces as the level's layer.
fn enter_bench(world: &mut World, sheet: &super::kit_sheet::KitSheet) -> Result<(), String> {
    let (level, layer) = super::kit_sheet::level(sheet)?;
    world.remove_resource::<crate::extraction::CurrentExtraction>();
    if let Some(mut view) = world.get_resource_mut::<crate::build_layer::ProposalView>() {
        *view = Default::default();
    }
    info!("capture: a kit sheet of {} pieces", sheet.ids.len());
    world.remove_resource::<crate::showhome_v3::LoadedMap>();
    world.insert_resource(layer);
    world.insert_resource(CurrentLevel(Arc::new(level)));
    world.resource_mut::<NextState<AppState>>().set(AppState::InGame);
    Ok(())
}

/// Load the map the way hosting does and (re-)enter the match state with it: everything of the old level goes, and
/// every system that builds a level builds this one.
pub(crate) fn enter_level(world: &mut World, map: &str, builder: job::BuilderView) -> Result<(), String> {
    let mut queue = CommandQueue::default();
    let choice = if builder.proposal {
        let root = crate::config::assets_root().parent().and_then(|g| g.parent()).map(std::path::Path::to_path_buf);
        let base = builder.base.as_deref().map(|b| {
            let b = std::path::PathBuf::from(b);
            if b.is_absolute() { b } else { root.clone().unwrap_or_default().join(b) }
        });
        crate::build_layer::LayerChoice::ProposalApplied(base)
    } else {
        crate::build_layer::LayerChoice::Saved
    };
    let level = {
        let mut commands = Commands::new(&mut queue, world);
        crate::showhome_v3::load_with(map, &mut commands, choice)
    }?;
    queue.apply(world);
    // the proposal's ghosts (and its panel) over the picture
    if let Some(mut view) = world.get_resource_mut::<crate::build_layer::ProposalView>() {
        view.panel = builder.proposal && builder.panel;
        view.rev += 1;
    }
    info!("capture: loading {} ({} brushes)", level.name, level.world.brushes.len());
    world.insert_resource(CurrentLevel(Arc::new(level)));
    world.resource_mut::<NextState<AppState>>().set(AppState::InGame);
    Ok(())
}

fn resolve_view(world: &World, plan: &Plan, _i: usize, p: &job::Planned) -> View {
    let aspect = plan.size.0 as f32 / plan.size.1.max(1) as f32;
    let bounds = world.get_resource::<CurrentLevel>().and_then(|l| Bounds::of_level(&l.0));
    let settings = &world.resource::<Session>().settings;
    if let Some(focus) = &p.shot.focus {
        return match focus_view(world, focus, view::vertical_fov(p.fov, aspect)) {
            Ok(f) => {
                debug!(
                    "capture: shot {} frames {} from heading {:.0}, {:.0} down: {:.0}% of it in sight",
                    p.shot.name,
                    focus.id.as_deref().unwrap_or("the first pending change"),
                    f.heading_deg,
                    f.pitch_deg,
                    f.seen * 100.0
                );
                let d = |v: Vec3| {
                    let v = view::bevy_to_design(v);
                    (v.x, v.y, v.z)
                };
                let shot = job::Shot { eye: Some(d(f.eye)), look_at: Some(d(f.target)), focus: None, ..p.shot.clone() };
                view::resolve(&shot, p.fov, aspect, settings, bounds)
            }
            Err(e) => {
                debug!("capture: shot {}: {e}; a bird's-eye view instead", p.shot.name);
                let shot = job::Shot { bird: Some(job::Bird::default()), focus: None, ..p.shot.clone() };
                view::resolve(&shot, p.fov, aspect, settings, bounds)
            }
        };
    }
    view::resolve(&p.shot, p.fov, aspect, settings, bounds)
}

/// Where a focus shot's camera goes: its change (`ProposalView`) framed in the level (`build_layer::frame_box`).
fn focus_view(world: &World, focus: &job::Focus, vfov: f32) -> Result<crate::build_layer::Framed, String> {
    use crate::build_layer as bl;
    let view = world.get_resource::<bl::ProposalView>().ok_or("no proposal view")?;
    let level = world.get_resource::<CurrentLevel>().ok_or("no level")?;
    let c = bl::focus_change(&view.changes, focus.id.as_deref()).ok_or_else(|| match &focus.id {
        Some(id) => format!("the proposal has no pending change {id}"),
        None => "the proposal has no pending change".to_string(),
    })?;
    let item = bl::change_item(c).ok_or("the change has no item")?;
    let catalog = vetf_sim::build_mode::PropCatalog::load(&crate::config::assets_root().join("props/catalog.json"))
        .unwrap_or(vetf_sim::build_mode::PropCatalog { schema: 1, props: Vec::new(), extras: Default::default() });
    let (t, lo, hi) = bl::item_box(item, view.origin, &catalog);
    let rules = &world.get_resource::<bl::Palette>().ok_or("no builder data")?.0.frame;
    let fill = focus.fill.unwrap_or(rules.fill);
    Ok(bl::frame_box(&level.0.world, &t, lo, hi, vfov, fill, rules))
}

/// The change a focus shot outlines (`None` for any other shot), with the camera's distance from it.
fn set_focus(world: &mut World, p: &job::Planned, v: &View) {
    let id = p.shot.focus.as_ref().and_then(|f| {
        let view = world.get_resource::<crate::build_layer::ProposalView>()?;
        crate::build_layer::focus_change(&view.changes, f.id.as_deref()).map(|c| c.id.clone())
    });
    if let Some(f) = &p.shot.focus {
        match &id {
            Some(id) => info!("capture: shot {} frames the proposed change {id}", p.shot.name),
            None => warn!(
                "capture: shot {}: the proposal has no pending change {}; a bird's-eye view instead",
                p.shot.name,
                f.id.as_deref().unwrap_or("at all")
            ),
        }
    }
    let want = id.map(|id| (id, v.eye.distance(v.target)));
    if let Some(mut view) = world.get_resource_mut::<crate::build_layer::ProposalView>()
        && view.focus != want
    {
        view.focus = want;
        view.rev += 1;
    }
}

/// Put the camera and the map state on shot `i`, then wait for a steady frame.
fn begin_shot(world: &mut World, i: usize, t: f64) {
    let Some(plan) = world.resource::<Session>().job.as_ref().map(|a| a.plan.clone()) else { return };
    let Some(p) = plan.shots.get(i) else { return };
    let v = resolve_view(world, &plan, i, p);
    info!(
        "capture: shot {} ({}/{}) from ({:.1}, {:.1}, {:.1}) at tick {}",
        p.shot.name,
        i + 1,
        plan.shots.len(),
        v.eye.x,
        v.eye.y,
        v.eye.z,
        p.tick
    );
    set_focus(world, p, &v);
    world.resource_mut::<ActiveView>().0 = Some(v);
    world.resource_mut::<ActiveFog>().fog = p.fog;
    let hz = world.resource::<Session>().hz;
    world.resource_mut::<ActiveState>().0 =
        Some(MapState { map: plan.map.clone(), tick: p.tick, hz, states: p.states.clone() });
    world.resource_mut::<Quiet>().frames = 0;
    world.resource_mut::<Session>().phase = Phase::Settle { i, since: t, frames: 0 };
}

/// Ask for the picture of shot `i`.
fn grab(world: &mut World, i: usize, placed: f64, frames: u32, t: f64) {
    let (path, handle) = {
        let s = world.resource::<Session>();
        let Some(a) = s.job.as_ref() else { return };
        let name = &a.plan.shots[i].shot.name;
        let Some((h, _)) = world.resource::<CaptureTarget>().0.clone() else { return };
        (a.plan.out.join(format!("{name}.png")), h)
    };
    *world.resource_mut::<Inbox>() = Inbox { want: Some((i, path)), got: None };
    world.spawn(Screenshot::image(handle)).observe(on_captured);
    world.resource_mut::<Session>().phase = Phase::Grab { i, since: t, placed, frames };
}

/// The picture is back: write it as a PNG.
fn on_captured(ev: On<ScreenshotCaptured>, mut inbox: ResMut<Inbox>) {
    let Some((i, path)) = inbox.want.take() else { return };
    inbox.got = Some((i, save_png(&ev.image, &path)));
}

/// Write `image` as an RGB PNG; a warning if it is (nearly) one flat colour.
pub fn save_png(image: &Image, path: &Path) -> Result<Option<String>, String> {
    let rgb = image.clone().try_into_dynamic().map_err(|e| format!("unreadable picture: {e:?}"))?.to_rgb8();
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    }
    rgb.save(path).map_err(|e| format!("{}: {e}", path.display()))?;
    Ok(flat_share(rgb.as_raw()).filter(|s| *s >= 0.97).map(|s| {
        format!(
            "{:.0}% of the picture is one flat colour (fog swallowed the view? try `fog: Off`, or `ortho` for a \
             map overview; or nothing drew)",
            s * 100.0
        )
    }))
}

/// The share of RGB pixels within a few steps of the picture's mean colour (`None`: no pixels).
pub fn flat_share(px: &[u8]) -> Option<f32> {
    let n = px.len() / 3;
    if n == 0 {
        return None;
    }
    let mut sum = [0u64; 3];
    for c in px.chunks_exact(3) {
        for k in 0..3 {
            sum[k] += c[k] as u64;
        }
    }
    let mean = sum.map(|s| (s / n as u64) as i32);
    let near = px.chunks_exact(3).filter(|c| (0..3).all(|k| (c[k] as i32 - mean[k]).abs() <= 6)).count();
    Some(near as f32 / n as f32)
}

fn shot_report(world: &World, i: usize) -> ShotReport {
    let s = world.resource::<Session>();
    let Some(a) = s.job.as_ref() else { return ShotReport::default() };
    let p = &a.plan.shots[i];
    let v = resolve_view(world, &a.plan, i, p);
    ShotReport {
        name: p.shot.name.clone(),
        standard: p.standard,
        note: p.shot.note.clone(),
        tick: p.tick,
        states: p.states.clone(),
        eye: v.eye.to_array(),
        look_at: v.target.to_array(),
        fov: p.fov,
        ortho_m: v.ortho,
        fog: p.fog.map(|f| f.label()),
        ..default()
    }
}

fn record_shot(world: &mut World, i: usize, result: Result<Option<String>, String>, frames: u32, secs: f32) {
    let mut r = shot_report(world, i);
    r.frames = frames;
    r.secs = secs;
    match result {
        Ok(warning) => {
            r.ok = true;
            r.file = Some(format!("{}.png", r.name));
            if let Some(w) = &warning {
                warn!("capture: shot {}: {w}", r.name);
            }
            r.warning = warning;
        }
        Err(e) => {
            error!("capture: shot {} failed: {e}", r.name);
            r.error = Some(e);
        }
    }
    if let Some(a) = world.resource_mut::<Session>().job.as_mut() {
        a.shots.push(r);
    }
}

fn fail_shot(world: &mut World, i: usize, why: &str, frames: u32, secs: f32) {
    record_shot(world, i, Err(why.to_string()), frames, secs);
}

/// Every shot from `from` on fails with `why`.
fn fail_rest(world: &mut World, from: usize, why: &str) {
    let n = world.resource::<Session>().job.as_ref().map_or(0, |a| a.plan.shots.len());
    for i in from..n {
        fail_shot(world, i, why, 0, 0.0);
    }
}

fn next_shot(world: &mut World, i: usize, t: f64) {
    let n = world.resource::<Session>().job.as_ref().map_or(0, |a| a.plan.shots.len());
    let fly = world.resource::<Session>().job.as_ref().is_some_and(|a| a.plan.fly.is_some());
    if i + 1 < n {
        begin_shot(world, i + 1, t);
    } else if fly {
        begin_fly(world, t);
    } else {
        finish_job(world, t);
    }
}

/// Write the sidecar (and a serve job's result), then exit (one job) or wait for the next (server).
fn finish_job(world: &mut World, t: f64) {
    let Some(mut a) = world.resource_mut::<Session>().job.take() else { return };
    if let (Some(f), None) = (&a.plan.fly, &a.fly) {
        a.fly = Some(FlyReport {
            name: f.name.clone(),
            error: Some("not rendered (the level did not load)".into()),
            dir: f.dir.display().to_string(),
            frames: f.frames(),
            ..default()
        });
    }
    let ok = a.errors.is_empty()
        && a.shots.iter().all(|s| s.ok)
        && (!a.shots.is_empty() || a.fly.is_some())
        && a.fly.as_ref().is_none_or(|f| f.ok);
    let mut report = Report {
        map: a.plan.map.clone(),
        source: a.source.clone(),
        started_at: a.started_at,
        finished_at: unix_now(),
        run: a.run,
        ok,
        exit_code: if ok { 0 } else { 3 },
        size: [a.plan.size.0, a.plan.size.1],
        lighting: a.plan.lighting.map(|l| l.label().to_ascii_lowercase()),
        quality: a.plan.quality.map(|q| q.label().to_ascii_lowercase()),
        shadows: a.plan.shadows.map(|s| s.label().to_ascii_lowercase()),
        out: a.plan.out.display().to_string(),
        shots: a.shots,
        errors: a.errors,
        agent: a.plan.agent.clone(),
        warnings: world
            .get_resource::<crate::build_layer::MapLayer>()
            .map(|l| l.warnings())
            .unwrap_or_default(),
        level_kept: a.level_kept,
        seconds: (t - a.started_t) as f32,
        flythrough: a.fly,
    };
    if let Err(e) = report.write(&a.plan.out) {
        error!("capture: cannot write the sidecar: {e}");
        report.errors.push(e);
        report.ok = false;
        report.exit_code = 4;
    }
    let good = report.shots.iter().filter(|s| s.ok).count();
    info!(
        "capture: {good} of {} pictures in {} (exit code {})",
        report.shots.len(),
        a.plan.out.display(),
        report.exit_code
    );
    let exit = {
        let mut s = world.resource_mut::<Session>();
        let s = &mut *s;
        match &mut s.kind {
            Kind::Once => {
                s.phase = Phase::Done;
                true
            }
            Kind::Serve(serve) => {
                if let Some(stem) = &a.stem {
                    let _ = report.write_json(&serve::result_path(&serve.folder, stem));
                }
                serve.idle_since = t;
                serve.note.map = Some(report.map.clone());
                if let Some(stem) = &a.stem {
                    serve.note.last = Some((stem.clone(), report.seconds, report.level_kept));
                }
                serve::write_status(&serve.folder, "idle", None, &serve.note);
                s.phase = Phase::Idle;
                false
            }
        }
    };
    if exit {
        world.write_message(AppExit::from_code(report.exit_code));
    }
}

/// A server between jobs: a stop file, the idle limit, a re-run after a change, or the next job file.
fn serve_tick(world: &mut World, t: f64) {
    let changed = std::mem::take(&mut world.resource_mut::<RerunWanted>().0);
    let (poll, idle_exit, per_agent, max_streak) = {
        let s = &world.resource::<Session>().settings.serve;
        (s.poll_s as f64, s.idle_exit_s as f64, s.reruns_per_agent, s.same_map_streak)
    };
    let loaded = world.resource::<Session>().loaded.clone();
    enum Next {
        Wait,
        Rerun(Job, String, u32),
        Stop,
        Look(PathBuf),
    }
    let next = {
        let mut session = world.resource_mut::<Session>();
        let session = &mut *session;
        let Kind::Serve(serve) = &mut session.kind else { return };
        for stem in reruns_for(&serve.last, &changed) {
            if !serve.pending.contains(&stem) {
                serve.pending.push(stem);
            }
        }
        // the job for the level on screen first: it needs no loading
        let at = serve.pending.iter().position(|stem| {
            serve.last.iter().any(|r| &r.stem == stem && same_level(&r.job, loaded.as_deref()))
        });
        let next_rerun = (!serve.pending.is_empty()).then(|| serve.pending.remove(at.unwrap_or(0)));
        if let Some(r) = next_rerun.and_then(|stem| serve.last.iter_mut().find(|r| r.stem == stem)) {
            r.runs += 1;
            Next::Rerun(r.job.clone(), r.stem.clone(), r.runs)
        } else if t < serve.next_poll {
            Next::Wait
        } else {
            serve.next_poll = t + poll.max(0.05);
            let folder = serve.folder.clone();
            if serve::stop_requested(&folder) || (idle_exit > 0.0 && t - serve.idle_since > idle_exit) {
                serve::write_status(&folder, "stopped", None, &serve.note);
                if let Some(lock) = serve.lock.take() {
                    serve::release_lock(lock);
                }
                session.phase = Phase::Done;
                Next::Stop
            } else {
                Next::Look(folder)
            }
        }
    };
    let folder = match next {
        Next::Wait => return,
        Next::Rerun(job, stem, runs) => {
            info!("capture server: a file changed, taking {stem} again");
            start_from_job(world, job, format!("{stem} (re-run after a change)"), Some(stem), runs, t);
            return;
        }
        Next::Stop => {
            info!("capture server: stopping");
            world.write_message(AppExit::Success);
            return;
        }
        Next::Look(folder) => folder,
    };
    let streak = match &world.resource::<Session>().kind {
        Kind::Serve(s) => s.streak,
        Kind::Once => 0,
    };
    let Some(path) = serve::pick_job(&folder, loaded.as_deref(), streak, max_streak) else { return };
    let (text, stem) = match serve::take(&path) {
        Ok(x) => x,
        Err(e) => {
            error!("capture server: {e}");
            return;
        }
    };
    let job = match Job::parse(&text) {
        Ok(j) => j,
        Err(e) => {
            refuse(&folder, &stem, &path.display().to_string(), &format!("the job does not parse: {e}"));
            return;
        }
    };
    if let Kind::Serve(serve) = &mut world.resource_mut::<Session>().kind {
        if job.rerun_on_change {
            remember(&mut serve.last, &job, &stem, per_agent);
        } else {
            serve.last.retain(|r| r.stem != stem);
        }
        serve.streak = if same_level(&job, loaded.as_deref()) { serve.streak + 1 } else { 0 };
    }
    start_from_job(world, job, path.display().to_string(), Some(stem), 1, t);
}

/// Whether `job` wants the level that is loaded.
fn same_level(job: &Job, loaded: Option<&str>) -> bool {
    loaded.is_some_and(|l| l.eq_ignore_ascii_case(&job.level_key()))
}

/// A serve job that cannot run: its result says why.
fn refuse(folder: &Path, stem: &str, source: &str, why: &str) {
    error!("capture server: {stem}: {why}");
    let report = Report {
        source: source.to_string(),
        started_at: unix_now(),
        finished_at: unix_now(),
        exit_code: 2,
        errors: vec![why.to_string()],
        ..default()
    };
    let _ = report.write_json(&serve::result_path(folder, stem));
}

/// Check a job and start it, or refuse it (a serve job's result says why).
fn start_from_job(world: &mut World, job: Job, source: String, stem: Option<String>, run: u32, t: f64) {
    let planned = plan_job(world, &job);
    match planned {
        Ok(plan) => {
            let active = Active {
                plan,
                source,
                stem,
                run,
                started_at: unix_now(),
                shots: Vec::new(),
                errors: Vec::new(),
                fly: None,
                level_kept: false,
                started_t: t,
            };
            start_job(world, active, t);
        }
        Err(e) => {
            if let (Kind::Serve(serve), Some(stem)) = (&world.resource::<Session>().kind, &stem) {
                refuse(&serve.folder, stem, &source, &e);
            }
        }
    }
}

/// Check a job against the maps, their standard shots and their registered states.
pub fn plan_job(world: &World, job: &Job) -> Result<Plan, String> {
    let s = world.resource::<Session>();
    let map = job.map.trim().to_ascii_lowercase();
    let sheet = job.kit_sheet.as_ref();
    if sheet.is_some() != (map == super::kit_sheet::MAP) {
        return Err(format!("a kit_sheet job's map is \"{}\" (and only a kit_sheet job's)", super::kit_sheet::MAP));
    }
    let file = if known_map(&map) && sheet.is_none() { MapShots::load_all(&map)? } else { None };
    let (standard, map_fly) = match file {
        Some(f) => (Some(f.shots), f.flythrough),
        None => (None, None),
    };
    let states = world.get_resource::<CaptureStates>().cloned().unwrap_or_default();
    // a picture at each comment pin (DIRECTION_LOG 64), named by the pin
    let mut with_pins = job.clone();
    if let Some(which) = job.pins.as_deref() {
        use vetf_sim::kit::pins::{PinStatus, Pins};
        let all = match which.trim().to_ascii_lowercase().as_str() {
            "open" => false,
            "all" => true,
            other => return Err(format!("pins: \"{other}\" (write \"open\" or \"all\")")),
        };
        let root = crate::config::assets_root();
        let pins = Pins::load(root, &map)?;
        let rules = vetf_sim::kit::Catalog::load(root).kit.pins;
        for p in pins.pins.iter().filter(|p| all || p.status == PinStatus::Open) {
            let (e, at) = (p.view_eye(&rules), p.position);
            with_pins.shots.push(job::Shot {
                name: p.shot_name(),
                eye: Some((e[0] as f32, e[1] as f32, e[2] as f32)),
                look_at: Some((at[0] as f32, at[1] as f32, at[2] as f32)),
                fov: Some(rules.fov_deg),
                note: format!("{} ({}): {}", p.id, if p.status == PinStatus::Open { "open" } else { "done" }, p.note),
                ..default()
            });
        }
        if with_pins.shots.is_empty() && job.standard.as_ref().is_some_and(Vec::is_empty) {
            return Err(format!("{map} has no {} pins", if all { "comment" } else { "open" }));
        }
    }
    if let Some(sheet) = sheet {
        let catalog = vetf_sim::kit::Catalog::try_load(crate::config::assets_root()).map_err(|e| format!("data/kit: {e}"))?;
        with_pins.shots.extend(super::kit_sheet::layout(sheet, &catalog)?.shots);
        with_pins.standard = Some(Vec::new());
    }
    let job = &with_pins;
    if let Some(data) = world.get_resource::<crate::config::Data>() {
        super::cast::check(&job.cast, &data.0)?;
    }
    let known = |m: &str| (sheet.is_some() && m == super::kit_sheet::MAP) || known_map(m);
    job::plan_with(job, &s.settings, standard, map_fly.as_ref(), s.hz, &states, known, &s.repo_root)
}

/// Hold the simulation clock at the shot's tick (after the fixed steps, before `Update` draws from it).
pub fn pin_tick(state: Res<ActiveState>, timeline: Option<ResMut<lightyear::prelude::LocalTimeline>>) {
    let (Some(s), Some(mut timeline)) = (state.0.as_ref(), timeline) else { return };
    let delta = s.tick.wrapping_sub(timeline.tick().0) as i32;
    if delta != 0 {
        timeline.apply_delta(delta);
    }
}

/// The view camera renders into the capture image from the shot's place; the first-person gun is hidden.
pub fn place_camera(
    mut commands: Commands,
    view: Res<ActiveView>,
    target: Res<CaptureTarget>,
    mut cameras: Query<
        (Entity, &mut Transform, &mut Projection, &mut RenderTarget, Has<bevy::camera::ShadowLodOrigin>),
        With<ViewCamera>,
    >,
    mut guns: Query<&mut Visibility, With<Viewmodel>>,
    mut perspective: Local<Option<PerspectiveProjection>>,
) {
    for (entity, mut tf, mut projection, mut render_target, lod_origin) in &mut cameras {
        // No camera renders to the window, so say which one point and spot light shadows take their detail from.
        if !lod_origin {
            commands.entity(entity).insert(bevy::camera::ShadowLodOrigin);
        }
        if let Some((handle, _)) = &target.0
            && render_target.as_image() != Some(handle)
        {
            *render_target = RenderTarget::Image(handle.clone().into());
        }
        let Some(v) = &view.0 else { continue };
        if *tf != v.transform {
            *tf = v.transform;
        }
        match (v.ortho, &*projection) {
            (Some(width), _) => {
                // Keep the game's own perspective (its near plane) to go back to after the overview.
                if let Projection::Perspective(p) = &*projection {
                    *perspective = Some(p.clone());
                }
                let same = matches!(&*projection, Projection::Orthographic(o)
                    if o.far == v.far
                        && matches!(o.scaling_mode, ScalingMode::FixedHorizontal { viewport_width } if viewport_width == width));
                if !same {
                    *projection = Projection::Orthographic(OrthographicProjection {
                        scaling_mode: ScalingMode::FixedHorizontal { viewport_width: width },
                        near: 0.0,
                        far: v.far,
                        ..OrthographicProjection::default_3d()
                    });
                }
            }
            (None, Projection::Perspective(p)) => {
                if p.fov != v.vfov || p.far < v.far {
                    if let Projection::Perspective(p) = &mut *projection {
                        p.fov = v.vfov;
                        p.far = p.far.max(v.far);
                    }
                }
            }
            (None, _) => {
                let mut p = perspective.clone().unwrap_or_default();
                p.fov = v.vfov;
                p.far = p.far.max(v.far);
                *projection = Projection::Perspective(p);
            }
        }
    }
    for mut v in &mut guns {
        v.set_if_neq(Visibility::Hidden);
    }
}

/// A camera's fog with a shot's override: `Off` draws none, `Scale(m)` puts every distance `m` times as far.
pub fn fog_with(fog: &DistanceFog, over: job::Fog) -> DistanceFog {
    let mut f = fog.clone();
    match over {
        job::Fog::Off => {
            f.falloff = FogFalloff::Linear { start: 1.0e7, end: 2.0e7 };
            f.color.set_alpha(0.0);
            f.directional_light_color.set_alpha(0.0);
        }
        job::Fog::Scale(m) => {
            let m = m.max(1e-3);
            f.falloff = match f.falloff {
                FogFalloff::Linear { start, end } => FogFalloff::Linear { start: start * m, end: end * m },
                FogFalloff::Exponential { density } => FogFalloff::Exponential { density: density / m },
                FogFalloff::ExponentialSquared { density } => FogFalloff::ExponentialSquared { density: density / m },
                FogFalloff::Atmospheric { extinction, inscattering } => {
                    FogFalloff::Atmospheric { extinction: extinction / m, inscattering: inscattering / m }
                }
            };
        }
    }
    f
}

/// (PostUpdate, after every system that writes the fog.) The shot's fog goes on the view camera for this frame's
/// picture. It is written past change detection and given back in [`fog_back`] before the next frame, so the game's
/// own fog systems (the lighting, the interiors' fog blend) never see it: they go on from the map's fog.
pub fn fog_on(mut active: ResMut<ActiveFog>, mut cameras: Query<(Entity, &mut DistanceFog), With<ViewCamera>>) {
    let Some(over) = active.fog else { return };
    for (entity, mut fog) in &mut cameras {
        active.saved.push((entity, fog.clone()));
        *fog.bypass_change_detection() = fog_with(&fog, over);
    }
}

/// (First.) Give the cameras their own fog back (see [`fog_on`]).
pub fn fog_back(mut active: ResMut<ActiveFog>, mut cameras: Query<&mut DistanceFog, With<ViewCamera>>) {
    for (entity, saved) in active.saved.drain(..) {
        if let Ok(mut fog) = cameras.get_mut(entity) {
            *fog.bypass_change_detection() = saved;
        }
    }
}

/// The match stays paused (in `Update`, after entering the match resets it): no input is read, and the pointer is
/// never grabbed or hidden (`screens::apply_cursor` frees it while paused), so the hidden window never confines the
/// user's mouse.
pub fn keep_paused(control: Option<ResMut<crate::client::LocalControl>>) {
    if let Some(mut c) = control
        && !c.paused
    {
        c.paused = true;
    }
}

/// No HUD, menus or prompts in a picture: every UI root is hidden.
pub fn hide_ui(
    mut roots: Query<&mut Visibility, (With<Node>, Without<ChildOf>, Without<crate::build_layer::KeepInCapture>)>,
) {
    for mut v in &mut roots {
        v.set_if_neq(Visibility::Hidden);
    }
}

/// The map's registered states for the shot (`capture::states`).
pub fn apply_states(world: &mut World) {
    let Some(state) = world.resource::<ActiveState>().0.clone() else { return };
    if world.get_resource::<CurrentLevel>().is_none() {
        return;
    }
    let Some(registry) = world.get_resource::<CaptureStates>().cloned() else { return };
    registry.apply(world, &state);
}

/// Counts the frames in a row with nothing loading or compiling and the entity count steady.
pub fn track_quiet(
    mut images: MessageReader<AssetEvent<Image>>,
    mut meshes: MessageReader<AssetEvent<Mesh>>,
    mut materials: MessageReader<AssetEvent<StandardMaterial>>,
    mut shaders: MessageReader<AssetEvent<Shader>>,
    mut gltfs: MessageReader<AssetEvent<bevy::gltf::Gltf>>,
    entities: &Entities,
    watch: Res<PipelineWatch>,
    session: Res<Session>,
    mut quiet: ResMut<Quiet>,
) {
    fn loaded<A: Asset>(r: &mut MessageReader<AssetEvent<A>>) -> usize {
        r.read().filter(|e| matches!(e, AssetEvent::Added { .. } | AssetEvent::LoadedWithDependencies { .. })).count()
    }
    let assets = loaded(&mut images) + loaded(&mut meshes) + loaded(&mut materials) + loaded(&mut gltfs);
    let shader_changes = shaders.read().count();
    let waiting = watch.0.load(Ordering::Relaxed);
    let busy_phase = matches!(session.phase, Phase::Load { .. } | Phase::Settle { .. } | Phase::FlySettle { .. });
    let count = if busy_phase { entities.count_spawned() } else { quiet.entities };
    let tol = session.settings.entity_tolerance;
    let moved = (count as f32 - quiet.entities as f32).abs() > tol * quiet.entities.max(1) as f32;
    quiet.entities = count;
    let reason = if assets > 0 || shader_changes > 0 {
        Some("assets still loading")
    } else if waiting > 0 {
        Some("render pipelines compiling")
    } else if moved {
        Some("entities still spawning")
    } else {
        None
    };
    match reason {
        Some(r) => {
            quiet.frames = 0;
            quiet.reason = r;
        }
        None => quiet.frames = quiet.frames.saturating_add(1),
    }
}

/// (Render world.) How many pipelines wait to compile.
pub fn count_pipelines(cache: Res<PipelineCache>, watch: Res<PipelineWatch>) {
    watch.0.store(cache.waiting_pipelines().count(), Ordering::Relaxed);
}

/// A changed data file or shader asks a server to run its last job again.
pub fn note_changes(
    mut data: MessageReader<crate::dev_reload::DataFileChanged>,
    mut shaders: MessageReader<AssetEvent<Shader>>,
    session: Res<Session>,
    mut rerun: ResMut<RerunWanted>,
) {
    use crate::dev_reload::scope::{self, Scope};
    let mut scopes: Vec<Scope> = data.read().map(|c| scope::of(&c.0)).collect();
    if shaders.read().filter(|e| matches!(e, AssetEvent::Modified { .. })).count() > 0 {
        scopes.push(Scope::All);
    }
    if let Kind::Serve(s) = &session.kind
        && !s.last.is_empty()
    {
        for s in scopes {
            if !rerun.0.contains(&s) {
                rerun.0.push(s);
            }
        }
    }
}
