//! The capture session's systems: the job's state machine ([`drive`]), the camera on the shot ([`place_camera`]), the
//! HUD hidden ([`hide_ui`]), the map's state and tick held ([`apply_states`], [`pin_tick`]), and the "is the frame
//! steady" signals ([`track_quiet`], [`count_pipelines`]): no asset finished loading, no render pipeline waiting to
//! compile and the entity count steady, for `quiet_frames` frames in a row.

use super::job::{self, CaptureSettings, Job, MapShots, Plan};
use super::report::{Report, ShotReport, unix_now};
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
    /// The last job that asked to run again on a change: the job, its name and how many runs so far.
    pub last: Option<(Job, String, u32)>,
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

/// A data file or a shader changed: a serve session runs its last job again (if it asked to).
#[derive(Resource, Default)]
pub struct RerunWanted(pub bool);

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
                        serve::write_status(&serve.folder, "idle", None);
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
            let level_in = world.get_resource::<CurrentLevel>().is_some_and(|l| l.name.eq_ignore_ascii_case(&map));
            let (quiet, reason) = (world.resource::<Quiet>().frames, world.resource::<Quiet>().reason);
            if in_game && level_in && camera && t - since >= min && quiet >= quiet_need {
                info!("capture: {map} is in ({:.1} s)", t - since);
                begin_shot(world, 0, t);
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
        Phase::Done => {}
    }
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
        serve::write_status(&s.folder, "working", active.stem.as_deref());
    }
    world.resource_mut::<Session>().job = Some(active);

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

    let reload = plan.reload.unwrap_or(serving);
    if reload {
        crate::dev_reload::reload_all(world);
    }
    let first = plan.shots.first().map(|p| (p.tick, p.states.clone())).unwrap_or_default();
    let hz = world.resource::<Session>().hz;
    world.resource_mut::<ActiveState>().0 =
        Some(MapState { map: plan.map.clone(), tick: first.0, hz, states: first.1 });
    world.resource_mut::<ActiveView>().0 = None;
    world.resource_mut::<ActiveFog>().fog = None;

    let key = plan.level_key();
    let fresh = reload || world.resource::<Session>().loaded.as_deref() != Some(key.as_str());
    if fresh {
        if let Err(e) = enter_level(world, &plan.map, plan.builder.clone().unwrap_or_default()) {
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
    // the first shot's view from the start, so its pipelines compile while the level loads
    if let Some(p) = plan.shots.first() {
        let v = resolve_view(world, &plan, 0, p);
        world.resource_mut::<ActiveView>().0 = Some(v);
        world.resource_mut::<ActiveFog>().fog = p.fog;
    }
    world.resource_mut::<Quiet>().frames = 0;
    world.resource_mut::<Session>().phase = Phase::Load { since: t };
}

/// Load the map the way hosting does and (re-)enter the match state with it: everything of the old level goes, and
/// every system that builds a level builds this one.
fn enter_level(world: &mut World, map: &str, builder: job::BuilderView) -> Result<(), String> {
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
    if i + 1 < n {
        begin_shot(world, i + 1, t);
    } else {
        finish_job(world, t);
    }
}

/// Write the sidecar (and a serve job's result), then exit (one job) or wait for the next (server).
fn finish_job(world: &mut World, t: f64) {
    let Some(a) = world.resource_mut::<Session>().job.take() else { return };
    let ok = a.errors.is_empty() && a.shots.iter().all(|s| s.ok) && !a.shots.is_empty();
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
                serve::write_status(&serve.folder, "idle", None);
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
    let rerun = std::mem::take(&mut world.resource_mut::<RerunWanted>().0);
    let (poll, idle_exit) = {
        let s = &world.resource::<Session>().settings.serve;
        (s.poll_s as f64, s.idle_exit_s as f64)
    };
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
        if rerun && let Some((job, stem, runs)) = serve.last.clone() {
            serve.last = Some((job.clone(), stem.clone(), runs + 1));
            Next::Rerun(job, stem, runs + 1)
        } else if t < serve.next_poll {
            Next::Wait
        } else {
            serve.next_poll = t + poll.max(0.05);
            let folder = serve.folder.clone();
            if serve::stop_requested(&folder) || (idle_exit > 0.0 && t - serve.idle_since > idle_exit) {
                serve::write_status(&folder, "stopped", None);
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
    let Some(path) = serve::next_job(&folder) else { return };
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
        serve.last = job.rerun_on_change.then(|| (job.clone(), stem.clone(), 1));
    }
    start_from_job(world, job, path.display().to_string(), Some(stem), 1, t);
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
            let active =
                Active { plan, source, stem, run, started_at: unix_now(), shots: Vec::new(), errors: Vec::new() };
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
    let standard = if known_map(&map) { MapShots::load(&map)? } else { None };
    let states = world.get_resource::<CaptureStates>().cloned().unwrap_or_default();
    job::plan(job, &s.settings, standard, &states, known_map, &s.repo_root)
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
    let busy_phase = matches!(session.phase, Phase::Load { .. } | Phase::Settle { .. });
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
    let data_changed = data.read().count() > 0;
    let shader_changed = shaders.read().filter(|e| matches!(e, AssetEvent::Modified { .. })).count() > 0;
    let changed = data_changed || shader_changed;
    if changed
        && let Kind::Serve(s) = &session.kind
        && s.last.is_some()
    {
        rerun.0 = true;
    }
}
