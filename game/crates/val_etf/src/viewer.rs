//! The map viewer (docs/dev/VIEWER.md): a window on one map with the game's own renderer, lighting and geometry, a
//! free-flying (or walking) camera, live reload and debug overlays. For people and agents working on maps.
//!
//! ```text
//! val_etf --view <map> [--sector <file stem>] [--only-sector] [--camera <shot name>] [--size WxH]
//!                      [--lighting vibrant|original|bright] [--shot <name> --exit]
//! ```
//!
//! It starts the way capture mode does (`capture.rs`): no menu, no network, no server, no players, no bots, a scratch
//! config folder; the level is loaded straight into the match state. Unlike capture the window is shown and the
//! camera is yours. With the `dev-reload` feature a changed dressing, prefab, kit catalog, lighting or material file
//! shows within a second (the dressing is put on the level where it stands; the camera stays where it is); F5 reloads
//! by hand in any build. A file that does not load keeps the last good state, and the panel shows the error with its
//! file and line.
//!
//! Development only: the viewer never hosts or joins, so a live edit can never reach another player's game.
//!
//! Keys (F1 shows them): WASD move, Space / Ctrl up and down, hold the right mouse button to look, the wheel sets the
//! speed, Shift is fast. V walks (the player's collision) or flies. 1-9 and Tab / Shift+Tab: the map's named cameras
//! (`data/capture/<map>.ron` and the viewer's bookmarks), sectors and markers. Left click inspects what is under the
//! cursor. F2 collision, F3 markers (spawns, extracts, lights, zones, markers), F4 wireframe, F5 reload, F10 the walk
//! grid, F11 the stats panel, K line-of-sight from the camera to every spawn and marker, L the lighting style,
//! `,` `.` turn the sun, `-` `=` raise and lower it, F12 a screenshot, Shift+F12 mark "before", Ctrl+F12 "after" and a
//! side-by-side comparison. Ctrl+B saves a bookmark, Ctrl+C copies the camera (or the selection) as RON.

pub mod inspect;
pub mod overlay;

use crate::capture::job::{CaptureSettings, MapShots};
use crate::capture::view::{self, Bounds};
use crate::config::{self, Cli, CurrentLevel};
use crate::render::{ViewCamera, Viewmodel};
use crate::settings::Settings;
use bevy::camera::CameraUpdateSystems;
use bevy::camera::visibility::VisibilitySystems;
use bevy::input::mouse::{AccumulatedMouseMotion, AccumulatedMouseScroll};
use bevy::prelude::*;
use bevy::transform::TransformSystems;
use bevy::window::{PresentMode, WindowResolution};
use bevy::winit::{UpdateMode, WinitSettings};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use vetf_art::lighting::LightingStyle;

/// Whether the command line asks for the viewer.
pub fn requested(args: &[String]) -> bool {
    args.iter().any(|a| a == "--view")
}

/// The viewer's command line.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ViewerArgs {
    pub map: String,
    pub sector: Option<String>,
    pub only_sector: bool,
    pub camera: Option<String>,
    pub size: (u32, u32),
    pub lighting: Option<LightingStyle>,
    /// Take this screenshot (`<name>.png`) once the view is steady, then exit (`--shot`, with `--exit`).
    pub shot: Option<String>,
    pub exit: bool,
    /// A picture from every named camera, bookmark and sector, then exit (`--capture-all`).
    pub capture_all: bool,
}

pub fn parse_args(args: &[String]) -> Result<ViewerArgs, String> {
    let mut out = ViewerArgs { size: (1600, 900), ..Default::default() };
    let mut it = args.iter();
    while let Some(a) = it.next() {
        let mut val = || it.next().cloned().ok_or_else(|| format!("{a} needs a value"));
        match a.as_str() {
            "--view" => out.map = val()?.trim().to_ascii_lowercase(),
            "--sector" => out.sector = Some(val()?),
            "--only-sector" => out.only_sector = true,
            "--camera" => out.camera = Some(val()?),
            "--size" => {
                let v = val()?;
                out.size = crate::capture::parse_size(&v).ok_or_else(|| format!("--size {v}: write WxH"))?;
            }
            "--lighting" => out.lighting = Some(crate::capture::job::lighting_style(&val()?)?),
            "--shot" => out.shot = Some(val()?),
            "--exit" => out.exit = true,
            "--capture-all" => out.capture_all = true,
            // the dev script's own flags, harmless here
            "--watch" => {}
            other => return Err(format!("unknown viewer argument {other} (see docs/dev/VIEWER.md)")),
        }
    }
    if out.map.is_empty() {
        return Err("--view needs a map id".into());
    }
    if out.only_sector && out.sector.is_none() {
        return Err("--only-sector needs --sector <name>".into());
    }
    if let Some(s) = &out.shot
        && !crate::capture::job::valid_name(s)
    {
        return Err(format!("--shot {s}: lowercase letters, digits, _ and -"));
    }
    Ok(out)
}

/// The viewer's `main`.
pub fn main(args: &[String]) -> AppExit {
    crate::capture::isolate();
    let args = match parse_args(args) {
        Ok(a) => a,
        Err(e) => {
            eprintln!("viewer: {e}");
            return AppExit::from_code(2);
        }
    };
    if !crate::capture::known_map(&args.map) {
        eprintln!("viewer: unknown map \"{}\" (known: {})", args.map, crate::capture::map_list().join(", "));
        return AppExit::from_code(2);
    }
    if args.only_sector {
        // read by `vetf_sim::build_mode::layer::base_files`; this process only (it never hosts)
        // SAFETY: before any other thread exists.
        unsafe { std::env::set_var("VETF_SECTORS", args.sector.clone().unwrap_or_default()) };
    }
    vetf_sim::maps::data::set_assets_root(config::assets_root());
    let scripted = args.shot.is_some() || args.capture_all;
    let data = config::load_game_data();
    crate::big_stack_task_pools(std::env::var("VETF_THREADS").ok().as_deref());
    let mut app = App::new();
    app.add_plugins(
        DefaultPlugins
            .set(crate::render::executor::task_pools(std::env::var("VETF_THREADS").ok().as_deref()))
            .set(WindowPlugin {
                primary_window: Some(Window {
                    title: format!("SHARD/LINE viewer: {}", args.map),
                    resolution: WindowResolution::new(args.size.0, args.size.1),
                    present_mode: PresentMode::AutoVsync,
                    // a scripted picture run (--shot, --capture-all) renders hidden, like capture mode, and never
                    // takes the keyboard
                    visible: !scripted,
                    focused: !scripted,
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
    let cli =
        Cli { width: args.size.0, height: args.size.1, name: "VIEWER".into(), name_given: true, ..Cli::default() };
    crate::add_game(&mut app, cli, data);
    app.insert_resource(Viewer::new(args));
    app.add_plugins(ViewerPlugin);
    app.run()
}

/// The camera you drive.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FlyCam {
    /// Bevy frame.
    pub pos: Vec3,
    /// Radians: yaw about +Y (0 looks down -Z), pitch up from level.
    pub yaw: f32,
    pub pitch: f32,
    /// Metres a second.
    pub speed: f32,
    /// Horizontal field of view, degrees.
    pub fov_h: f32,
    pub walk: bool,
    /// Walking: the fall speed (m/s, Bevy +Y up).
    pub fall: f32,
}

impl FlyCam {
    pub fn transform(&self) -> Transform {
        Transform::from_translation(self.pos).with_rotation(Quat::from_euler(EulerRot::YXZ, self.yaw, self.pitch, 0.0))
    }
    /// Stand at `eye` looking at `target` (Bevy frame).
    pub fn look(&mut self, eye: Vec3, target: Vec3) {
        let d = (target - eye).normalize_or(Vec3::NEG_Z);
        self.pos = eye;
        self.yaw = (-d.x).atan2(-d.z);
        self.pitch = d.y.clamp(-1.0, 1.0).asin();
    }
    pub fn forward(&self) -> Vec3 {
        self.transform().forward().as_vec3()
    }
    /// The camera in design frame: eye, compass bearing (0 north, 90 east) and pitch, degrees.
    pub fn design(&self) -> (Vec3, f32, f32) {
        let eye = view::bevy_to_design(self.pos);
        let f = view::bevy_to_design(self.forward());
        let bearing = f.x.atan2(f.y).to_degrees().rem_euclid(360.0);
        (eye, bearing, self.pitch.to_degrees())
    }
}

/// A place to jump to.
#[derive(Debug, Clone, PartialEq)]
pub struct Teleport {
    pub name: String,
    /// `camera`, `bookmark`, `sector`, `marker`, `spawn`, `extract`.
    pub kind: &'static str,
    /// Bevy frame.
    pub eye: Vec3,
    pub target: Vec3,
}

/// The overlays that are on.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Overlays {
    pub help: bool,
    pub collision: bool,
    pub markers: bool,
    pub wireframe: bool,
    pub nav: bool,
    pub stats: bool,
    pub sight: bool,
}

/// The viewer's state.
#[derive(Resource)]
pub struct Viewer {
    pub args: ViewerArgs,
    pub cam: FlyCam,
    /// The camera has been placed (from `--camera`, the sector, or the map's first shot).
    pub placed: bool,
    pub entered: bool,
    pub frames: u32,
    pub teleports: Vec<Teleport>,
    pub tp: usize,
    pub overlays: Overlays,
    /// A line for the panel and how long it stays (seconds of `Time<Real>`).
    pub status: Option<(String, f64)>,
    pub selection: Option<inspect::Selection>,
    /// The sun's turn and lift over the map's (degrees).
    pub sun_yaw: f32,
    pub sun_lift: f32,
    pub shot_pending: bool,
    /// `--capture-all`: the teleports still to photograph (indices) and the frame the camera moved on.
    pub all_queue: Option<Vec<usize>>,
    pub all_moved_at: u32,
    /// The level's walk grid for F10 (built on a thread), keyed by the level's brush count.
    pub nav: overlay::NavCache,
    pub stats: overlay::Stats,
}

impl Viewer {
    pub fn new(args: ViewerArgs) -> Self {
        let cam = FlyCam {
            pos: Vec3::new(0.0, 20.0, 0.0),
            yaw: 0.0,
            pitch: -0.4,
            speed: 12.0,
            fov_h: 80.0,
            walk: false,
            fall: 0.0,
        };
        let shot_pending = args.shot.is_some();
        Self {
            args,
            cam,
            placed: false,
            entered: false,
            frames: 0,
            teleports: Vec::new(),
            tp: 0,
            overlays: Overlays { stats: true, help: true, ..default() },
            status: None,
            selection: None,
            sun_yaw: 0.0,
            sun_lift: 0.0,
            shot_pending,
            all_queue: None,
            all_moved_at: 0,
            nav: default(),
            stats: default(),
        }
    }

    pub fn say(&mut self, now: f64, line: impl Into<String>) {
        let line = line.into();
        info!("viewer: {line}");
        self.status = Some((line, now + 6.0));
    }
}

/// The viewer's systems.
pub struct ViewerPlugin;

impl Plugin for ViewerPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(WinitSettings {
            focused_mode: UpdateMode::Continuous,
            unfocused_mode: UpdateMode::Continuous,
        })
        .insert_resource(crate::dev_reload::LevelRespawn { allowed: true, requested: false })
        .add_plugins(bevy::pbr::wireframe::WireframePlugin::default())
        .add_systems(Startup, overlay::spawn_panel)
        .add_systems(PreUpdate, drive)
        // Esc clears the selection, before the match's own Esc (the pause menu) can see it
        .add_systems(
            Update,
            esc_clears_selection
                .after(crate::screens::EscSystems::Back)
                .before(crate::screens::EscSystems::Base),
        )
        .add_systems(
            Update,
            (
                crate::capture::run::keep_paused,
                keys,
                fly,
                inspect::click,
                overlay::toggle_wireframe,
                overlay::sun,
                overlay::update_stats,
                overlay::panel_text,
                overlay::draw,
            )
                .chain(),
        )
        .add_systems(
            PostUpdate,
            (place_camera, crate::capture::run::hide_ui)
                .chain()
                .before(TransformSystems::Propagate)
                .before(CameraUpdateSystems)
                .before(VisibilitySystems::VisibilityPropagate),
        );
    }
}

/// Enter the level once the app is up, and again when a level file changed (`dev_reload` asks); place the camera.
fn drive(world: &mut World) {
    let now = world.resource::<Time<Real>>().elapsed_secs_f64();
    let respawn = world.get_resource::<crate::dev_reload::LevelRespawn>().is_some_and(|r| r.requested);
    {
        let mut v = world.resource_mut::<Viewer>();
        v.frames += 1;
        if v.frames < 3 {
            return;
        }
    }
    let entered = world.resource::<Viewer>().entered;
    if !entered || respawn {
        if let Some(mut r) = world.get_resource_mut::<crate::dev_reload::LevelRespawn>() {
            r.requested = false;
        }
        let map = world.resource::<Viewer>().args.map.clone();
        if let Some(style) = world.resource::<Viewer>().args.lighting
            && let Some(mut s) = world.get_resource_mut::<Settings>()
        {
            s.video.lighting_style = style;
        }
        match crate::capture::run::enter_level(world, &map, Default::default()) {
            Ok(()) => {
                let mut v = world.resource_mut::<Viewer>();
                v.entered = true;
                let line = if respawn { "level rebuilt (a level file changed); camera kept" } else { "level loaded" };
                v.say(now, line);
            }
            Err(e) => {
                let mut v = world.resource_mut::<Viewer>();
                v.entered = true;
                v.say(now, format!("cannot load {map}: {e}"));
            }
        }
        return;
    }
    // the teleports follow the level and its layer
    let level_changed = world.get_resource_ref::<CurrentLevel>().is_some_and(|l| l.is_changed());
    let layer_changed = world.get_resource_ref::<crate::build_layer::MapLayer>().is_some_and(|l| l.is_changed());
    if level_changed || layer_changed || world.resource::<Viewer>().teleports.is_empty() {
        let tps = teleports(world);
        let mut v = world.resource_mut::<Viewer>();
        v.teleports = tps;
        v.tp = v.tp.min(v.teleports.len().saturating_sub(1));
    }
    if !world.resource::<Viewer>().placed && world.get_resource::<CurrentLevel>().is_some() {
        let pick = {
            let v = world.resource::<Viewer>();
            let want = v.args.camera.clone().or_else(|| v.args.sector.clone());
            match want {
                Some(name) => v.teleports.iter().position(|t| t.name == name).ok_or(name),
                None => Ok(0),
            }
        };
        let mut v = world.resource_mut::<Viewer>();
        match pick {
            Ok(i) if i < v.teleports.len() => {
                let t = v.teleports[i].clone();
                v.cam.look(t.eye, t.target);
                v.tp = i;
                v.say(now, format!("at {} ({})", t.name, t.kind));
            }
            Ok(_) => {}
            Err(name) => {
                let known: Vec<String> = v.teleports.iter().map(|t| t.name.clone()).collect();
                v.say(now, format!("no camera or sector {name:?}; known: {}", known.join(", ")));
            }
        }
        v.placed = true;
    }
}

/// The viewer's bookmarks: `assets/maps/<map>/viewer_cameras.ron`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Bookmarks {
    #[serde(default)]
    pub cameras: Vec<Bookmark>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Bookmark {
    pub name: String,
    /// Design frame.
    pub eye: (f32, f32, f32),
    pub look_at: (f32, f32, f32),
}

pub fn bookmarks_path(map: &str) -> PathBuf {
    config::assets_root().join("maps").join(map).join("viewer_cameras.ron")
}

pub fn load_bookmarks(map: &str) -> Bookmarks {
    std::fs::read_to_string(bookmarks_path(map))
        .ok()
        .and_then(|t| ron::from_str::<Bookmarks>(&t).ok())
        .unwrap_or_default()
}

/// Every place to jump to: the map's named shots, the bookmarks, then each sector, spawn, extract and marker.
fn teleports(world: &World) -> Vec<Teleport> {
    let map = world.resource::<Viewer>().args.map.clone();
    let settings = CaptureSettings::load();
    let window = world.resource::<Viewer>().args.size;
    let aspect = window.0 as f32 / window.1.max(1) as f32;
    let bounds = world.get_resource::<CurrentLevel>().and_then(|l| Bounds::of_level(&l.0));
    let mut out = Vec::new();
    let shots = MapShots::load(&map).ok().flatten().unwrap_or_else(MapShots::fallback);
    for s in shots.iter().filter(|s| s.focus.is_none() && s.ortho.is_none()) {
        let v =
            view::resolve(s, s.fov.unwrap_or(if s.bird.is_some() { 50.0 } else { 80.0 }), aspect, &settings, bounds);
        let eye = view::design_to_bevy(v.eye);
        let target = view::design_to_bevy(v.target);
        out.push(Teleport { name: s.name.clone(), kind: "camera", eye, target });
    }
    for b in load_bookmarks(&map).cameras {
        let p = |t: (f32, f32, f32)| view::design_to_bevy(Vec3::new(t.0, t.1, t.2));
        out.push(Teleport { name: b.name.clone(), kind: "bookmark", eye: p(b.eye), target: p(b.look_at) });
    }
    let Some(layer) = world.get_resource::<crate::build_layer::MapLayer>() else { return out };
    let root = config::assets_root();
    // a sector: its file's items, framed from the south-west above
    for (name, lo, hi) in inspect::sector_boxes(root, &layer.map) {
        let centre = (lo + hi) * 0.5;
        let size = (hi - lo).max(Vec3::splat(4.0));
        let r = size.length() * 0.6;
        let eye_d = centre + Vec3::new(-r * 0.6, -r * 0.8, r * 0.7);
        let eye = view::design_to_bevy(eye_d);
        out.push(Teleport { name, kind: "sector", eye, target: view::design_to_bevy(centre) });
    }
    let docs = [layer.base.as_ref(), layer.doc.as_ref()];
    let eye_at = |p: [f64; 3], yaw: f64, back: f32, up: f32| {
        let p = Vec3::new(p[0] as f32, p[1] as f32, p[2] as f32);
        let f = vetf_sim::build_mode::scene::facing(yaw, 0.0);
        let dir = Vec3::new(f[0] as f32, f[1] as f32, 0.0);
        let eye = p - dir * back + Vec3::Z * up;
        (view::design_to_bevy(eye), view::design_to_bevy(p + Vec3::Z * 1.0))
    };
    for d in docs.into_iter().flatten() {
        for s in &d.spawns {
            let (eye, target) = eye_at(s.position, s.yaw_deg, 3.0, 2.2);
            out.push(Teleport { name: s.id.clone(), kind: "spawn", eye, target });
        }
        for x in &d.extracts {
            let (eye, target) = eye_at(x.position, x.yaw_deg, 6.0, 3.0);
            out.push(Teleport { name: x.id.clone(), kind: "extract", eye, target });
        }
        for m in &d.markers {
            let (eye, target) = eye_at(m.position, m.yaw_deg + 180.0, 3.0, 1.2);
            out.push(Teleport { name: m.id.clone(), kind: "marker", eye, target });
        }
    }
    out
}

fn jump(v: &mut Viewer, i: usize, now: f64) {
    if let Some(t) = v.teleports.get(i).cloned() {
        v.tp = i;
        v.cam.look(t.eye, t.target);
        v.cam.fall = 0.0;
        v.say(now, format!("[{}/{}] {} ({})", i + 1, v.teleports.len(), t.name, t.kind));
    }
}

/// The viewer's keys (F1 lists them).
#[allow(clippy::too_many_arguments)]
fn keys(
    keyboard: Res<ButtonInput<KeyCode>>,
    time: Res<Time<Real>>,
    mut viewer: ResMut<Viewer>,
    mut settings: Option<ResMut<Settings>>,
    mut commands: Commands,
    level: Option<Res<CurrentLevel>>,
    mut clipboard: Option<ResMut<bevy::clipboard::Clipboard>>,
) {
    let now = time.elapsed_secs_f64();
    let v = &mut *viewer;
    let ctrl = keyboard.any_pressed([KeyCode::ControlLeft, KeyCode::ControlRight]);
    let shift = keyboard.any_pressed([KeyCode::ShiftLeft, KeyCode::ShiftRight]);
    let digits = [
        KeyCode::Digit1,
        KeyCode::Digit2,
        KeyCode::Digit3,
        KeyCode::Digit4,
        KeyCode::Digit5,
        KeyCode::Digit6,
        KeyCode::Digit7,
        KeyCode::Digit8,
        KeyCode::Digit9,
    ];
    for (i, k) in digits.iter().enumerate() {
        if keyboard.just_pressed(*k) {
            jump(v, i, now);
        }
    }
    if keyboard.just_pressed(KeyCode::Tab) && !v.teleports.is_empty() {
        let n = v.teleports.len();
        let i = if shift { (v.tp + n - 1) % n } else { (v.tp + 1) % n };
        jump(v, i, now);
    }
    let toggle = |k: KeyCode, flag: &mut bool, name: &str, v_status: &mut Option<(String, f64)>| {
        if keyboard.just_pressed(k) {
            *flag = !*flag;
            *v_status = Some((format!("{name} {}", if *flag { "on" } else { "off" }), now + 3.0));
        }
    };
    let mut o = v.overlays;
    let mut st = v.status.take();
    toggle(KeyCode::F1, &mut o.help, "help", &mut st);
    toggle(KeyCode::F2, &mut o.collision, "collision", &mut st);
    toggle(KeyCode::F3, &mut o.markers, "markers", &mut st);
    toggle(KeyCode::F4, &mut o.wireframe, "wireframe", &mut st);
    toggle(KeyCode::F10, &mut o.nav, "walk grid", &mut st);
    toggle(KeyCode::F11, &mut o.stats, "stats", &mut st);
    toggle(KeyCode::KeyK, &mut o.sight, "line of sight", &mut st);
    v.overlays = o;
    v.status = st;
    if keyboard.just_pressed(KeyCode::KeyV) {
        v.cam.walk = !v.cam.walk;
        v.cam.fall = 0.0;
        let line = if v.cam.walk { "walking (the player's collision)" } else { "flying" };
        v.say(now, line);
    }
    if keyboard.just_pressed(KeyCode::KeyL)
        && let Some(s) = settings.as_mut()
    {
        let all = LightingStyle::ALL;
        let i = all.iter().position(|x| *x == s.video.lighting_style).unwrap_or(0);
        s.video.lighting_style = all[(i + 1) % all.len()];
        let line = format!("lighting style {:?}", s.video.lighting_style);
        v.say(now, line);
    }
    if keyboard.just_pressed(KeyCode::Comma) {
        v.sun_yaw -= 10.0;
    }
    if keyboard.just_pressed(KeyCode::Period) {
        v.sun_yaw += 10.0;
    }
    if keyboard.just_pressed(KeyCode::Minus) {
        v.sun_lift -= 5.0;
    }
    if keyboard.just_pressed(KeyCode::Equal) {
        v.sun_lift += 5.0;
    }
    if !cfg!(feature = "dev-reload") && keyboard.just_pressed(KeyCode::F5) {
        commands.queue(|world: &mut World| {
            crate::dev_reload::reload_all(world);
            let r = crate::build_layer::reload_dressing(world);
            let now = world.resource::<Time<Real>>().elapsed_secs_f64();
            let mut v = world.resource_mut::<Viewer>();
            match r {
                Ok(_) => v.say(now, "reloaded (F5): data, dressing, prefabs"),
                Err(e) => v.say(now, format!("reload failed ({e}); rebuilding the level")),
            }
        });
    }
    if keyboard.just_pressed(KeyCode::F12) {
        let tag = if ctrl {
            inspect::Shot::After
        } else if shift {
            inspect::Shot::Before
        } else {
            inspect::Shot::Plain
        };
        inspect::screenshot(&mut commands, &v.args.map, tag.clone());
        v.say(now, format!("screenshot ({tag:?}) asked for"));
    }
    if ctrl && keyboard.just_pressed(KeyCode::KeyB) {
        let (eye, ..) = v.cam.design();
        let target = view::bevy_to_design(v.cam.pos + v.cam.forward() * 10.0);
        let mut b = load_bookmarks(&v.args.map);
        let name = format!("bookmark_{}", b.cameras.len() + 1);
        b.cameras.push(Bookmark { name: name.clone(), eye: eye.into(), look_at: target.into() });
        let path = bookmarks_path(&v.args.map);
        let text = ron::ser::to_string_pretty(&b, ron::ser::PrettyConfig::default()).unwrap_or_default();
        match std::fs::write(&path, text) {
            Ok(()) => v.say(now, format!("saved {name} to {}", crate::build_layer::shown_path(&path))),
            Err(e) => v.say(now, format!("bookmark not saved: {e}")),
        }
        v.teleports.clear();
    }
    if ctrl && keyboard.just_pressed(KeyCode::KeyC) {
        let line = match &v.selection {
            Some(s) => s.ron_line(),
            None => {
                let (eye, ..) = v.cam.design();
                let t = view::bevy_to_design(v.cam.pos + v.cam.forward() * 10.0);
                format!(
                    "(name: \"view\", eye: ({:.1}, {:.1}, {:.1}), look_at: ({:.1}, {:.1}, {:.1}), fov: {:.0}),",
                    eye.x, eye.y, eye.z, t.x, t.y, t.z, v.cam.fov_h
                )
            }
        };
        let copied = clipboard.as_mut().is_some_and(|cb| cb.set_text(line.clone()).is_ok());
        v.say(now, if copied { format!("copied: {line}") } else { format!("(clipboard unavailable) {line}") });
    }
    // the --shot run: once the level has been in long enough
    if v.shot_pending && level.is_some() && v.placed && v.frames > 240 {
        v.shot_pending = false;
        let name = v.args.shot.clone().unwrap_or_default();
        inspect::screenshot(&mut commands, &v.args.map, inspect::Shot::Named(name, v.args.exit));
    }
    // --capture-all: each camera, bookmark and sector in turn; the last picture exits
    if v.args.capture_all && level.is_some() && v.placed && v.frames > 240 {
        if v.all_queue.is_none() {
            let q: Vec<usize> = v
                .teleports
                .iter()
                .enumerate()
                .filter(|(_, t)| matches!(t.kind, "camera" | "bookmark" | "sector"))
                .map(|(i, _)| i)
                .rev()
                .collect();
            v.say(now, format!("capture-all: {} pictures", q.len()));
            if q.is_empty() {
                inspect::screenshot(&mut commands, &v.args.map, inspect::Shot::Named("view".into(), true));
            }
            v.all_queue = Some(q);
            v.all_moved_at = 0;
        }
        let frames = v.frames;
        let next = v.all_queue.as_ref().and_then(|q| q.last().copied());
        if let Some(i) = next {
            if v.all_moved_at == 0 {
                let t = v.teleports[i].clone();
                v.cam.look(t.eye, t.target);
                v.all_moved_at = frames;
            } else if frames >= v.all_moved_at + 45 {
                // the picture is taken where the camera is now; the last one ends the run
                let t = v.teleports[i].clone();
                let last = v.all_queue.as_ref().is_some_and(|q| q.len() == 1);
                let name = format!("{}_{}", t.kind, t.name.replace(['/', ' ', '#'], "_").to_ascii_lowercase());
                inspect::screenshot(&mut commands, &v.args.map, inspect::Shot::Named(name, last));
                if let Some(q) = v.all_queue.as_mut() {
                    q.pop();
                }
                v.all_moved_at = 0;
            }
        }
    }
}

/// Esc (through the screens' routing, `screens::EscPress`): drop the selection when there is one; otherwise the
/// press goes on to the match's own handler.
fn esc_clears_selection(mut esc: ResMut<crate::screens::EscPress>, mut viewer: ResMut<Viewer>) {
    if viewer.selection.is_some() && esc.take() {
        viewer.selection = None;
    }
}

/// Move the camera: fly, or walk on the level's collision.
fn fly(
    keyboard: Res<ButtonInput<KeyCode>>,
    mouse: Res<ButtonInput<MouseButton>>,
    motion: Res<AccumulatedMouseMotion>,
    scroll: Res<AccumulatedMouseScroll>,
    time: Res<Time<Real>>,
    level: Option<Res<CurrentLevel>>,
    data: Res<config::Data>,
    mut viewer: ResMut<Viewer>,
) {
    let dt = time.delta_secs().min(0.1);
    let c = &mut viewer.cam;
    if mouse.pressed(MouseButton::Right) {
        let k = 0.003;
        c.yaw -= motion.delta.x * k;
        c.pitch = (c.pitch - motion.delta.y * k).clamp(-1.55, 1.55);
    }
    if scroll.delta.y != 0.0 {
        c.speed = (c.speed * 1.2f32.powf(scroll.delta.y.signum())).clamp(0.5, 400.0);
    }
    let axis = |pos: KeyCode, neg: KeyCode| keyboard.pressed(pos) as i32 as f32 - keyboard.pressed(neg) as i32 as f32;
    let fwd = axis(KeyCode::KeyW, KeyCode::KeyS);
    let side = axis(KeyCode::KeyD, KeyCode::KeyA);
    let up = keyboard.pressed(KeyCode::Space) as i32 as f32
        - keyboard.any_pressed([KeyCode::ControlLeft, KeyCode::KeyQ]) as i32 as f32;
    let fast = if keyboard.any_pressed([KeyCode::ShiftLeft, KeyCode::ShiftRight]) { 4.0 } else { 1.0 };
    let rot = Quat::from_euler(EulerRot::YXZ, c.yaw, c.pitch, 0.0);
    if !c.walk {
        let dir = rot * Vec3::new(side, 0.0, -fwd) + Vec3::Y * up;
        c.pos += dir.normalize_or_zero() * c.speed * fast * dt;
        return;
    }
    // walking: the player's box against the level, a step up, gravity (movement.ron's numbers where they fit)
    let Some(level) = level else { return };
    let world = &level.0.world;
    let mv = &data.movement;
    let half = Vec3::new(mv.capsule.radius, mv.capsule.height_stand * 0.5, mv.capsule.radius);
    let eye_h = mv.eye_height.stand;
    let flat = Quat::from_rotation_y(c.yaw);
    let wish = (flat * Vec3::new(side, 0.0, -fwd)).normalize_or_zero() * 4.5 * fast.min(1.6);
    // the feet's box centre
    let mut centre = c.pos - Vec3::Y * (eye_h - half.y);
    let step = 0.45;
    let horiz = wish * dt;
    if horiz != Vec3::ZERO {
        // try level, then stepped up
        let t = world.trace_box(centre, centre + horiz, half);
        if !t.hit() {
            centre += horiz;
        } else {
            let lifted = centre + Vec3::Y * step;
            let up_ok = !world.trace_box(centre, lifted, half).hit();
            if up_ok && !world.trace_box(lifted, lifted + horiz, half).hit() {
                centre = lifted + horiz;
            } else {
                centre += horiz * t.fraction.max(0.0);
            }
        }
    }
    c.fall = (c.fall - 18.0 * dt).max(-40.0);
    let drop = Vec3::Y * c.fall * dt;
    let t = world.trace_box(centre, centre + drop, half);
    if t.hit() {
        centre += drop * t.fraction.max(0.0);
        c.fall = 0.0;
    } else {
        centre += drop;
    }
    if keyboard.just_pressed(KeyCode::Space) && c.fall == 0.0 {
        c.fall = 5.5;
    }
    if centre.y < level.0.kill_y {
        c.fall = 0.0;
        centre.y = level.0.kill_y + 30.0;
    }
    c.pos = centre + Vec3::Y * (eye_h - half.y);
}

/// The view camera at the viewer's camera (after the game's camera systems; the first-person gun hidden).
fn place_camera(
    viewer: Res<Viewer>,
    mut cameras: Query<(&mut Transform, &mut Projection), With<ViewCamera>>,
    mut guns: Query<&mut Visibility, With<Viewmodel>>,
    windows: Query<&Window, With<bevy::window::PrimaryWindow>>,
) {
    let aspect = windows.single().map(|w| w.width() / w.height().max(1.0)).unwrap_or(16.0 / 9.0);
    for (mut tf, mut projection) in &mut cameras {
        let t = viewer.cam.transform();
        if *tf != t {
            *tf = t;
        }
        if let Projection::Perspective(p) = &mut *projection {
            let vfov = view::vertical_fov(viewer.cam.fov_h, aspect);
            if (p.fov - vfov).abs() > 1e-4 {
                p.fov = vfov;
            }
            p.far = p.far.max(4000.0);
        }
    }
    for mut v in &mut guns {
        v.set_if_neq(Visibility::Hidden);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args(s: &str) -> Vec<String> {
        s.split_whitespace().map(String::from).collect()
    }

    #[test]
    fn the_command_line_reads_every_flag() {
        let a =
            parse_args(&args("--view Harbour_Front --sector ship --camera bridge --size 1280x720 --lighting bright"))
                .unwrap();
        assert_eq!(a.map, "harbour_front");
        assert_eq!(a.sector.as_deref(), Some("ship"));
        assert_eq!(a.camera.as_deref(), Some("bridge"));
        assert_eq!(a.size, (1280, 720));
        assert_eq!(a.lighting, Some(LightingStyle::Bright));
        assert!(parse_args(&args("--view x --only-sector")).is_err(), "--only-sector needs a sector");
        assert!(parse_args(&args("--view x --nope")).is_err());
        assert!(parse_args(&args("--sector ship")).is_err(), "a map is needed");
        assert!(parse_args(&args("--view x --shot Bad!")).is_err());
        assert!(requested(&args("--view dev_yard")) && !requested(&args("--capture-map dev_yard")));
    }

    #[test]
    fn a_camera_looks_where_it_was_told() {
        let mut c = Viewer::new(ViewerArgs::default()).cam;
        c.look(Vec3::ZERO, Vec3::new(0.0, 0.0, -10.0));
        assert!((c.forward() - Vec3::NEG_Z).length() < 1e-5);
        c.look(Vec3::ZERO, Vec3::new(10.0, 10.0, 0.0));
        assert!((c.forward() - Vec3::new(1.0, 1.0, 0.0).normalize()).length() < 1e-4);
        // design frame: east is Bevy +X, so the bearing is 90
        c.look(Vec3::ZERO, Vec3::new(10.0, 0.0, 0.0));
        let (_, bearing, pitch) = c.design();
        assert!((bearing - 90.0).abs() < 1e-3 && pitch.abs() < 1e-3, "{bearing} {pitch}");
    }
}
