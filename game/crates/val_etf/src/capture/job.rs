//! Capture jobs: what to render (a job file, `--capture-map` flags or a job dropped into a serve folder), the
//! capture settings (`game/assets/data/capture/settings.ron`) and each map's standard shots
//! (`game/assets/data/capture/<map>.ron`). [`plan`] checks a job and resolves it into the list of shots to take;
//! anything wrong (an unknown map, state, shot or value) is an error before anything is rendered.
//!
//! Positions are in the design frame (x east, y north, z up, metres, the frame of `design/maps/` and of each map's
//! layout code). Directions: `yaw_deg` is a compass bearing (0 north, 90 east), `pitch_deg` is up from level (a
//! negative pitch looks down). `fov` is the horizontal field of view in degrees.

use super::flypath::{FlyPath, PathKey, PathRules};
use super::states::CaptureStates;
use crate::settings::{LightingStyle, Preset, Shadows};
use serde::Deserialize;
use serde::de::DeserializeOwned;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

/// The capture settings, relative to the asset folder.
pub const SETTINGS_FILE: &str = "data/capture/settings.ron";
const EMBEDDED: &str = include_str!("../../../../assets/data/capture/settings.ron");

/// Parse RON with optional fields written plainly (`eye: (1, 2, 3)`, no `Some(..)`).
pub fn parse_ron<T: DeserializeOwned>(text: &str) -> Result<T, String> {
    ron::Options::default()
        .with_default_extension(ron::extensions::Extensions::IMPLICIT_SOME)
        .from_str(text)
        .map_err(|e| e.to_string())
}

/// A shot's distance fog over the map's own: `Off`, or `Scale(m)` (the fog's distances times `m`: 3.0 starts it
/// three times as far away).
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
pub enum Fog {
    Off,
    Scale(f32),
}

impl Fog {
    /// For the sidecar: `off`, `x3`.
    pub fn label(&self) -> String {
        match self {
            Fog::Off => "off".into(),
            Fog::Scale(m) => format!("x{m}"),
        }
    }

    pub fn check(&self) -> Result<(), String> {
        match self {
            Fog::Scale(m) if !(m.is_finite() && *m > 0.0) => Err(format!("fog Scale({m}) must be above 0")),
            _ => Ok(()),
        }
    }
}

/// `--fog off` or `--fog 3` (a distance multiplier).
pub fn parse_fog(v: &str) -> Result<Fog, String> {
    let v = v.trim().to_ascii_lowercase();
    let fog = if v == "off" {
        Fog::Off
    } else {
        Fog::Scale(v.trim_start_matches('x').parse().map_err(|_| format!("fog {v}: write off or a multiplier"))?)
    };
    fog.check().map(|_| fog)
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BirdDefaults {
    pub fov: f32,
    pub yaw_deg: f32,
    pub pitch_deg: f32,
    pub margin: f32,
    /// A bird view's fog unless the shot or the job says otherwise (from high up the map's fog can swallow it all).
    #[serde(default)]
    pub fog: Option<Fog>,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ServeSettings {
    /// How often the serve folder is looked at for a new job (s).
    pub poll_s: f32,
    /// A serve session with no job for this long closes itself (s; 0: never).
    pub idle_exit_s: f32,
    /// The one folder every agent drops its jobs into (`--capture-serve` with no folder; tools/capture_job.mjs).
    pub folder: String,
    /// How many of an agent's last `rerun_on_change` jobs are kept to be taken again when a file of their map changes.
    pub reruns_per_agent: u32,
    /// Jobs for the map already loaded go first, for at most this many jobs in a row while others wait.
    pub same_map_streak: u32,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ReloadSettings {
    /// How often the data folder is scanned for changes (s), with the `dev-reload` feature.
    pub poll_s: f32,
    /// A changed file counts once it has not changed again for this long (s).
    pub debounce_s: f32,
}

/// How a fly-through's MP4 is made from its frames (`tools/flythrough_encode.mjs` reads these from the frame
/// folder's `flythrough.json`).
#[derive(Debug, Clone, PartialEq, Deserialize, serde::Serialize)]
#[serde(deny_unknown_fields)]
pub struct EncodeSettings {
    pub ffmpeg: String,
    /// H.264 encoders to try in order (the first that works).
    pub codecs: Vec<String>,
    /// The size to aim at (MB), and the range a video must land in (else it is encoded again at a corrected rate).
    pub target_mb: f32,
    pub min_mb: f32,
    pub max_mb: f32,
    /// The peak rate over the average, and the rate buffer in seconds of the average.
    pub maxrate_x: f32,
    pub bufsize_s: f32,
    /// A key frame at least every this many seconds (seeking on a phone).
    pub keyframe_s: f32,
}

/// `settings.ron` `flythrough`: how fly-throughs are rendered unless one says otherwise.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FlySettings {
    pub fps: f32,
    pub size: (u32, u32),
    /// A key's horizontal field of view when it gives none (degrees).
    pub fov: f32,
    /// With even timing: how long the speed-up and the slow-down take (s).
    pub ease_s: f32,
    /// How much the look target's travel counts next to the eye's (a pure turn still takes time).
    pub look_weight: f32,
    /// Arc-length samples per segment between two keys.
    pub samples: u32,
    /// Frames rendered at each step's pose before its picture is taken (render latency, shadow cascades), and frames
    /// in a row with no asset loading and no pipeline compiling before it may be.
    pub hold_frames: u32,
    pub quiet_frames: u32,
    /// A step that never gets quiet fails the video after this long (s).
    pub frame_timeout_s: f32,
    /// PNG writer threads, and how many pictures may wait for them.
    pub writers: u32,
    pub queue: u32,
    /// Where the frames go (`{map}`: the map id; outside the repository), and the video (relative to the repository
    /// root). `{name}` is the fly-through's name.
    pub frames: String,
    pub video: String,
    /// The eye is checked for walls and terrain along the path: how far it must stay from them (m).
    pub clearance_m: f32,
    pub encode: EncodeSettings,
}

/// `game/assets/data/capture/settings.ron`.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CaptureSettings {
    /// The picture's size in pixels when a job does not give one.
    pub size: (u32, u32),
    /// The horizontal field of view (degrees) of a shot that does not give one.
    pub fov: f32,
    pub bird: BirdDefaults,
    /// Where pictures go when a job does not say: relative to the repository root, `{map}` is the map id.
    pub out: String,
    /// After the level is in: at least this long before the first shot (s).
    pub min_load_s: f32,
    /// After the camera moves: at least this many frames and this long before the frame may be taken.
    pub settle_frames: u32,
    pub settle_s: f32,
    /// Then this many frames in a row with no asset loading, no pipeline compiling and the entity count steady.
    pub quiet_frames: u32,
    /// "Steady": the entity count moved by at most this share from one frame to the next.
    pub entity_tolerance: f32,
    /// Give up on a level that does not finish loading, a shot that never gets steady, or a picture that never
    /// comes back from the GPU (s).
    pub load_timeout_s: f32,
    pub shot_timeout_s: f32,
    pub save_timeout_s: f32,
    pub serve: ServeSettings,
    pub reload: ReloadSettings,
    pub flythrough: FlySettings,
}

impl CaptureSettings {
    pub fn parse(text: &str) -> Result<Self, String> {
        let s: Self = parse_ron(text)?;
        let f = &s.flythrough;
        let fly_ok = (1.0..=240.0).contains(&f.fps)
            && f.size.0 >= 16
            && f.size.1 >= 16
            && (10.0..=150.0).contains(&f.fov)
            && f.samples >= 4
            && f.writers >= 1
            && f.queue >= 1
            && f.encode.min_mb <= f.encode.target_mb
            && f.encode.target_mb <= f.encode.max_mb
            && [f.ease_s, f.look_weight, f.frame_timeout_s, f.clearance_m, f.encode.maxrate_x, f.encode.bufsize_s]
                .iter()
                .all(|v| v.is_finite() && *v >= 0.0);
        let ok = fly_ok
            && s.size.0 >= 16
            && s.size.1 >= 16
            && (10.0..=150.0).contains(&s.fov)
            && (10.0..=150.0).contains(&s.bird.fov)
            && s.bird.margin > 0.0
            && s.quiet_frames >= 1
            && [s.min_load_s, s.settle_s, s.load_timeout_s, s.shot_timeout_s, s.save_timeout_s, s.entity_tolerance]
                .iter()
                .all(|v| v.is_finite() && *v >= 0.0);
        if ok { Ok(s) } else { Err(format!("{SETTINGS_FILE}: a value is out of range")) }
    }

    pub fn embedded() -> Self {
        Self::parse(EMBEDDED).expect("game/assets/data/capture/settings.ron is valid")
    }

    /// The data folder's copy, else the built-in one (with a warning).
    pub fn load() -> Self {
        match std::fs::read_to_string(crate::config::assets_root().join(SETTINGS_FILE)) {
            Ok(text) => Self::parse(&text).unwrap_or_else(|e| {
                eprintln!("{e}; using the built-in capture settings");
                Self::embedded()
            }),
            Err(_) => Self::embedded(),
        }
    }
}

/// A bird's-eye view: the camera looks along `yaw_deg` (compass), `pitch_deg` down, far enough back that the whole
/// map (its drawn collision, or `bounds`: two design-frame corners) fits with `margin` to spare.
#[derive(Debug, Clone, PartialEq, Deserialize, Default)]
#[serde(deny_unknown_fields)]
pub struct Bird {
    #[serde(default)]
    pub yaw_deg: Option<f32>,
    #[serde(default)]
    pub pitch_deg: Option<f32>,
    #[serde(default)]
    pub margin: Option<f32>,
    #[serde(default)]
    pub bounds: Option<((f32, f32, f32), (f32, f32, f32))>,
}

/// `focus: (id: "blk_stairs_mid")`: which pending change of the proposal a shot frames (default: the first), and how
/// much of the picture's height it fills (default: `builder.ron` `frame.fill`).
#[derive(Debug, Clone, PartialEq, Deserialize, Default)]
#[serde(deny_unknown_fields)]
pub struct Focus {
    #[serde(default)]
    pub id: Option<String>,
    #[serde(default)]
    pub fill: Option<f32>,
}

/// One viewpoint: a name (the picture's file name), and either `eye` with `look_at` or with `yaw_deg` / `pitch_deg`,
/// or `bird`, or `ortho` (a top-down picture with no perspective). A shot may set its own `tick`, `states` and `fog`
/// (over the job's).
#[derive(Debug, Clone, PartialEq, Deserialize, Default)]
#[serde(deny_unknown_fields)]
pub struct Shot {
    pub name: String,
    #[serde(default)]
    pub eye: Option<(f32, f32, f32)>,
    #[serde(default)]
    pub look_at: Option<(f32, f32, f32)>,
    #[serde(default)]
    pub yaw_deg: Option<f32>,
    #[serde(default)]
    pub pitch_deg: Option<f32>,
    #[serde(default)]
    pub fov: Option<f32>,
    #[serde(default)]
    pub bird: Option<Bird>,
    /// Straight down with no perspective, the picture this many metres wide (0: the whole map, with the bird
    /// margin). Centred on `look_at` (x, y) or the map's middle; `yaw_deg` is the bearing at the picture's top
    /// (default 0, north up). No fog unless the shot gives `fog`.
    #[serde(default)]
    pub ortho: Option<f32>,
    /// The builder's proposal (`builder: (proposal: true)` in the job): the camera frames one pending change by
    /// itself, from where nothing hides it, with an outline round it. No `eye`, `bird`, `ortho`, `look_at`, `yaw_deg`
    /// or `pitch_deg` (it picks them).
    #[serde(default)]
    pub focus: Option<Focus>,
    /// The distance fog over the map's own: `Off` or `Scale(m)`.
    #[serde(default)]
    pub fog: Option<Fog>,
    #[serde(default)]
    pub tick: Option<u32>,
    #[serde(default)]
    pub states: BTreeMap<String, String>,
    /// What the shot is for (goes into the sidecar).
    #[serde(default)]
    pub note: String,
}

/// One key of a fly-through: where the eye is, what it looks at, maybe its field of view and its time.
#[derive(Debug, Clone, PartialEq, Deserialize, Default)]
#[serde(deny_unknown_fields)]
pub struct FlyKey {
    pub eye: (f32, f32, f32),
    pub look_at: (f32, f32, f32),
    /// Horizontal field of view (degrees; default: the fly-through's, else `settings.ron` `flythrough.fov`).
    #[serde(default)]
    pub fov: Option<f32>,
    /// When the camera is here (s from the start). Every key or none; none: `seconds` spreads them by distance.
    #[serde(default)]
    pub at: Option<f32>,
    /// What this key shows (for the reader of the file).
    #[serde(default)]
    pub note: String,
}

/// A fly-through: a camera path rendered frame by frame (then encoded to an MP4 by `tools/flythrough_encode.mjs`).
/// In a map's capture file it is the map's show-off path; in a job, `flythrough: ()` takes the map's and anything set
/// in it is put over the map's (keys replace the map's keys).
#[derive(Debug, Clone, PartialEq, Deserialize, Default)]
#[serde(deny_unknown_fields)]
pub struct Flythrough {
    /// The frames' and the video's name (`<name>_00000.png`; default `flythrough`).
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default)]
    pub fps: Option<f32>,
    /// The whole path's length (s) when the keys carry no `at`.
    #[serde(default)]
    pub seconds: Option<f32>,
    /// With `seconds`: how long the start's speed-up and the end's slow-down take.
    #[serde(default)]
    pub ease_s: Option<f32>,
    #[serde(default)]
    pub size: Option<(u32, u32)>,
    /// Every key's field of view unless it gives its own.
    #[serde(default)]
    pub fov: Option<f32>,
    #[serde(default)]
    pub fog: Option<Fog>,
    #[serde(default)]
    pub lighting: Option<String>,
    /// The sim tick at the first frame; it runs on with the video (tick = start + t x the net tick rate).
    #[serde(default)]
    pub tick: Option<u32>,
    #[serde(default)]
    pub states: BTreeMap<String, String>,
    #[serde(default)]
    pub keys: Vec<FlyKey>,
    /// The frame folder (default `settings.ron` `flythrough.frames`) and the video (`flythrough.video`).
    #[serde(default)]
    pub frames: Option<String>,
    #[serde(default)]
    pub video: Option<String>,
    /// Instead of the video: this many stills spread evenly along the path, ends included (to check the framing).
    #[serde(default)]
    pub samples: Option<u32>,
    /// Instead of the video: stills at these seconds.
    #[serde(default)]
    pub stills: Option<Vec<f32>>,
    #[serde(default)]
    pub note: String,
}

impl Flythrough {
    /// `self` over `base`: every field `self` sets wins; its keys replace the base's when it has any.
    pub fn over(&self, base: &Flythrough) -> Flythrough {
        let mut states = base.states.clone();
        states.extend(self.states.clone());
        Flythrough {
            name: self.name.clone().or_else(|| base.name.clone()),
            fps: self.fps.or(base.fps),
            seconds: if self.keys.is_empty() { self.seconds.or(base.seconds) } else { self.seconds },
            ease_s: self.ease_s.or(base.ease_s),
            size: self.size.or(base.size),
            fov: self.fov.or(base.fov),
            fog: self.fog.or(base.fog),
            lighting: self.lighting.clone().or_else(|| base.lighting.clone()),
            tick: self.tick.or(base.tick),
            states,
            keys: if self.keys.is_empty() { base.keys.clone() } else { self.keys.clone() },
            frames: self.frames.clone().or_else(|| base.frames.clone()),
            video: self.video.clone().or_else(|| base.video.clone()),
            samples: self.samples.or(base.samples),
            stills: self.stills.clone().or_else(|| base.stills.clone()),
            note: if self.note.is_empty() { base.note.clone() } else { self.note.clone() },
        }
    }
}

/// A map's standard shots: `game/assets/data/capture/<map>.ron`.
#[derive(Debug, Clone, PartialEq, Deserialize, Default)]
#[serde(deny_unknown_fields)]
pub struct MapShots {
    pub shots: Vec<Shot>,
    /// The map's show-off fly-through (`--capture-map <map> --flythrough`).
    #[serde(default)]
    pub flythrough: Option<Flythrough>,
}

impl MapShots {
    /// The map's file (relative to the asset folder).
    pub fn file(map: &str) -> String {
        format!("data/capture/{map}.ron")
    }

    /// The map's file, parsed; `Ok(None)` when it has none.
    pub fn load_all(map: &str) -> Result<Option<MapShots>, String> {
        let path = crate::config::assets_root().join(Self::file(map));
        match std::fs::read_to_string(&path) {
            Ok(text) => parse_ron::<MapShots>(&text).map(Some).map_err(|e| format!("{}: {e}", path.display())),
            Err(_) => Ok(None),
        }
    }

    /// The map's standard shots from its file; `Ok(None)` when it has none.
    #[cfg_attr(not(test), allow(dead_code))]
    pub fn load(map: &str) -> Result<Option<Vec<Shot>>, String> {
        Self::load_all(map).map(|m| m.map(|m| m.shots))
    }

    /// What a map without a file gets: one bird's-eye view.
    pub fn fallback() -> Vec<Shot> {
        vec![Shot {
            name: "bird".into(),
            bird: Some(Bird::default()),
            note: "the whole map from above".into(),
            ..Default::default()
        }]
    }
}

/// A capture job (a job file, `--capture-map`, or a file in a serve folder).
#[derive(Debug, Clone, PartialEq, Deserialize, Default)]
#[serde(deny_unknown_fields)]
pub struct Job {
    pub map: String,
    /// Who asked (a map agent's name): its pictures go into their own folder under the map's (`out` not given), and
    /// its own last jobs are the ones taken again on a change.
    #[serde(default)]
    pub agent: Option<String>,
    /// Kit pieces by themselves on a neutral bench ([`super::kit_sheet`]); the job's `map` is `"kit_bench"`.
    #[serde(default)]
    pub kit_sheet: Option<super::kit_sheet::KitSheet>,
    /// A picture at each of the map's comment pins (`data/maps/<map>/comments.ron`): `"open"` or `"all"`.
    #[serde(default)]
    pub pins: Option<String>,
    /// The picture folder (relative to the repository root); default: the settings' `out`.
    #[serde(default)]
    pub out: Option<String>,
    #[serde(default)]
    pub size: Option<(u32, u32)>,
    /// The simulation tick the map's moving parts are shown at (`vetf_sim::maps::scripted_at`), at `net.ron`'s rate.
    #[serde(default)]
    pub tick: u32,
    /// LIGHTING STYLE: `vibrant`, `original` or `bright` (default: a new player's).
    #[serde(default)]
    pub lighting: Option<String>,
    /// The quality preset: `low`, `medium`, `high`, `ultra` (default: a new player's settings).
    #[serde(default)]
    pub quality: Option<String>,
    /// SHADOWS over the preset: `low`, `medium`, `high`.
    #[serde(default)]
    pub shadows: Option<String>,
    /// Map states (`capture::states`), e.g. `{ "road_trucks": "off" }`.
    #[serde(default)]
    pub states: BTreeMap<String, String>,
    /// The distance fog of every shot that does not set its own: `Off` or `Scale(m)`.
    #[serde(default)]
    pub fog: Option<Fog>,
    /// Which standard shots: `["all"]`, some names, or `[]`. Default: all of them when `shots` is empty, else none.
    #[serde(default)]
    pub standard: Option<Vec<String>>,
    #[serde(default)]
    pub shots: Vec<Shot>,
    /// Re-read the opted-in data files and rebuild the level before this job (default: on in a serve session, where
    /// the level may be left from an earlier job).
    #[serde(default)]
    pub reload: Option<bool>,
    /// Serve sessions: take this job again whenever a data file or a shader changes (needs `dev-reload`).
    #[serde(default)]
    pub rerun_on_change: bool,
    /// The builder's view (DIRECTION_LOG 55, design/systems/BUILDER_MODE.md): the map with its proposal applied and
    /// highlighted like the in-game ghosts, and the PROPOSALS panel over the picture.
    #[serde(default)]
    pub builder: Option<BuilderView>,
    /// A fly-through after the shots: `flythrough: ()` is the map's own (its capture file's), anything set in it
    /// goes over the map's. The job's `size`, `tick`, `fog` and `lighting` go over the fly-through's.
    #[serde(default)]
    pub flythrough: Option<Flythrough>,
    /// Stand-ins in the pictures ([`super::cast`]): player frames and machines put down in the level, drawn as the
    /// game draws them. Nobody hosts, so nothing moves from its place.
    #[serde(default)]
    pub cast: Cast,
}

/// A job's stand-ins. Positions: design frame, the feet on the ground.
#[derive(Debug, Clone, PartialEq, Deserialize, Default)]
#[serde(deny_unknown_fields)]
pub struct Cast {
    #[serde(default)]
    pub frames: Vec<CastFrame>,
    #[serde(default)]
    pub machines: Vec<CastMachine>,
    /// The players' hitboxes drawn over them (`render/hit_bones.rs`).
    #[serde(default)]
    pub hitboxes: bool,
    /// The map's loot, laid as a raid lays it, and maybe a loot scan over it.
    #[serde(default)]
    pub loot: Option<CastLoot>,
    /// A campaign mission's own props (its id), stood as in the mission.
    #[serde(default)]
    pub mission: Option<String>,
}

/// `loot: (seed: 7, scan: (from: (x, y, z), t: 1.0))`: what a raid of that seed lays, and a loot scan (DIRECTION_LOG 89)
/// from an eye at `from`, held `t` seconds after the key.
#[derive(Debug, Clone, PartialEq, Deserialize, Default)]
#[serde(deny_unknown_fields)]
pub struct CastLoot {
    #[serde(default)]
    pub seed: u64,
    #[serde(default)]
    pub scan: Option<CastScan>,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CastScan {
    pub from: (f32, f32, f32),
    pub t: f32,
}

impl Cast {
    pub fn is_empty(&self) -> bool {
        self.frames.is_empty() && self.machines.is_empty() && self.loot.is_none() && self.mission.is_none()
    }
}

/// A player frame standing in a picture: `(frame: "android", at: (x, y, z), heading_deg: 180)`.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CastFrame {
    /// A frame id of `frames.ron`.
    pub frame: String,
    pub at: (f32, f32, f32),
    /// The compass heading it faces (0 north, 90 east).
    #[serde(default)]
    pub heading_deg: f32,
    /// Where it looks, up from level (degrees).
    #[serde(default)]
    pub pitch_deg: f32,
    #[serde(default)]
    pub crouched: bool,
    /// Metres a second along its heading (the body plays its walk or run; it stays where it is).
    #[serde(default)]
    pub speed: f32,
    /// Its gun (`weapons.ron`); default: the default loadout's.
    #[serde(default)]
    pub weapon: Option<String>,
    /// What it is throwing, held at a moment of the throw (the palm launch).
    #[serde(default)]
    pub throw: Option<CastThrow>,
    /// This is us: no body, only our own first-person arms before the shot's camera (one per cast, and only with a
    /// `throw`: the gun is never drawn in a capture).
    #[serde(default)]
    pub own: bool,
    /// Its shield tank's grade (0-4), in its forearms.
    #[serde(default)]
    pub tank: Option<u8>,
    /// Its spare shields' grades (0: none).
    #[serde(default)]
    pub spares: (u8, u8),
    /// A refill, stopped at a moment of it: `(vial: 2, at: 0.6)` is 60% through its use time.
    #[serde(default)]
    pub refill: Option<CastRefill>,
    /// A boss at work (his crew is `bosses.ron`'s first): his hook winding up, or in the cast's first frame, and the
    /// crane swinging at that frame.
    #[serde(default)]
    pub boss: Option<CastBoss>,
    /// The pack on its back (a row of `pack_look.ron`, or "none"); default: the frame's usual one.
    #[serde(default)]
    pub pack: Option<String>,
}

/// What a boss in a picture is doing: `Some((hook: "drag", swing_s: Some(2.2)))`.
#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct CastBoss {
    /// "windup" or "drag" (default: the hook in his hand).
    pub hook: Option<String>,
    /// The crane's swing, this many seconds in.
    pub swing_s: Option<f32>,
}

/// A vial held in the frame's left forearm, `at` (0..1) through its use.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CastRefill {
    pub vial: u8,
    pub at: f32,
}

/// A throw held still: `(item: Knife, act: Charge)`.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CastThrow {
    pub item: vetf_sim::throwable::ThrowKind,
    pub act: CastThrowAct,
}

/// In hand, drawn back at a full charge, the palm out as the thing leaves, just after, and a spike's stab.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
pub enum CastThrowAct {
    Hold,
    Charge,
    Fire,
    After,
    Stab,
}

/// A machine standing in a picture: `(kind: Hound, at: (x, y, z), heading_deg: 90, mind: "engaged")`.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CastMachine {
    pub kind: vetf_sim::machines::Kind,
    pub at: (f32, f32, f32),
    #[serde(default)]
    pub heading_deg: f32,
    /// Its head's turn from its heading (degrees) and its crouch (0..1).
    #[serde(default)]
    pub look_deg: f32,
    #[serde(default)]
    pub crouch: f32,
    /// `idle`, `suspicious`, `engaged`, `searching`, `stunned` or `destroyed` (default idle).
    #[serde(default)]
    pub mind: Option<String>,
    /// `burst` (the pod up) or `melee` (the wind-up before a lunge or a leap).
    #[serde(default)]
    pub act: Option<String>,
    /// Its broken parts (bit i: part i of the kind's `parts`).
    #[serde(default)]
    pub broken: u16,
}

/// `builder: (proposal: true, panel: true)` in a job.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Default)]
#[serde(deny_unknown_fields)]
pub struct BuilderView {
    /// Load the map's layer with `placements.proposal.ron`'s pending changes accepted, and show their ghosts (added
    /// green, changed yellow, removed red).
    #[serde(default)]
    pub proposal: bool,
    /// The PROPOSALS panel over the picture (the rest of the UI stays hidden).
    #[serde(default)]
    pub panel: bool,
    /// A layer file (relative to the repository root) to stand in for the map's saved `placements.ron` in this
    /// picture: read only, for a proposal against a layer that is not saved.
    #[serde(default)]
    pub base: Option<String>,
}

impl Job {
    pub fn parse(text: &str) -> Result<Job, String> {
        parse_ron(text)
    }
}

/// One shot to take: the shot, and the tick and states it is taken at.
#[derive(Debug, Clone, PartialEq)]
pub struct Planned {
    pub shot: Shot,
    pub fov: f32,
    pub tick: u32,
    pub states: BTreeMap<String, String>,
    pub standard: bool,
    /// The fog over the map's (`None`: the map's own).
    pub fog: Option<Fog>,
}

/// A checked job.
#[derive(Debug, Clone, PartialEq)]
pub struct Plan {
    pub map: String,
    pub agent: Option<String>,
    /// The job asked for the comment pins' pictures: their markers show.
    pub pins: bool,
    pub kit_sheet: Option<super::kit_sheet::KitSheet>,
    pub out: PathBuf,
    pub size: (u32, u32),
    pub lighting: Option<LightingStyle>,
    pub quality: Option<Preset>,
    pub shadows: Option<Shadows>,
    pub shots: Vec<Planned>,
    pub reload: Option<bool>,
    pub rerun_on_change: bool,
    pub builder: Option<BuilderView>,
    /// The fly-through to render after the shots (none: no video, or its stills are among the shots).
    pub fly: Option<PlannedFly>,
    /// A fly-through rendered as stills: its path, for the clearance check when the level is in.
    pub fly_stills: Option<PlannedFly>,
    /// The job's stand-ins.
    pub cast: Cast,
}

/// A checked fly-through.
#[derive(Debug, Clone, PartialEq)]
pub struct PlannedFly {
    pub name: String,
    pub path: FlyPath,
    pub fps: f32,
    /// The tick at the first frame (it runs on at `hz` ticks a second of video).
    pub tick: u32,
    pub states: BTreeMap<String, String>,
    pub fog: Option<Fog>,
    /// The frame folder and the video the encoder writes.
    pub dir: PathBuf,
    pub video: PathBuf,
    pub note: String,
}

impl PlannedFly {
    pub fn frames(&self) -> u32 {
        self.path.frame_count(self.fps)
    }

    pub fn time(&self, k: u32) -> f32 {
        self.path.frame_time(k, self.fps)
    }

    /// The sim tick `t` seconds in.
    pub fn tick_at(&self, t: f32, hz: f32) -> u32 {
        self.tick.saturating_add((t.max(0.0) * hz).round() as u32)
    }

    /// Frame `k`'s file name.
    pub fn frame_file(&self, k: u32) -> String {
        format!("{}_{k:05}.png", self.name)
    }

    /// The frames' file pattern for ffmpeg.
    pub fn pattern(&self) -> String {
        format!("{}_%05d.png", self.name)
    }
}

impl Plan {
    /// What the level loads as: the map, and with the builder's proposal applied or not (a change of either loads it
    /// again).
    pub fn level_key(&self) -> String {
        match &self.builder {
            Some(b) if b.proposal => format!("{}+proposal+{}", self.map, b.base.as_deref().unwrap_or("")),
            _ => self.map.clone(),
        }
    }
}

fn pick<T: Copy>(what: &str, value: &str, options: &[(&str, T)]) -> Result<T, String> {
    let v = value.trim().to_ascii_lowercase();
    options.iter().find(|(n, _)| *n == v).map(|(_, t)| *t).ok_or_else(|| {
        let names: Vec<&str> = options.iter().map(|(n, _)| *n).collect();
        format!("unknown {what} \"{value}\" (one of: {})", names.join(", "))
    })
}

pub fn lighting_style(v: &str) -> Result<LightingStyle, String> {
    pick(
        "lighting",
        v,
        &[
            ("vibrant", LightingStyle::Vibrant),
            ("original", LightingStyle::Original),
            ("bright", LightingStyle::Bright),
        ],
    )
}

pub fn preset(v: &str) -> Result<Preset, String> {
    pick(
        "quality",
        v,
        &[("low", Preset::Low), ("medium", Preset::Medium), ("high", Preset::High), ("ultra", Preset::Ultra)],
    )
}

pub fn shadows(v: &str) -> Result<Shadows, String> {
    pick("shadows", v, &[("low", Shadows::Low), ("medium", Shadows::Medium), ("high", Shadows::High)])
}

/// A shot name is its file name: lowercase letters, digits, `_` and `-`.
pub fn valid_name(name: &str) -> bool {
    !name.is_empty()
        && name.len() <= 64
        && name.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_' || b == b'-')
}

fn finite3(p: (f32, f32, f32)) -> bool {
    p.0.is_finite() && p.1.is_finite() && p.2.is_finite()
}

/// Whether a shot names one view: `bird`, `ortho`, or `eye` with `look_at` or with `yaw_deg` (and maybe
/// `pitch_deg`).
pub fn check_view(s: &Shot) -> Result<(), String> {
    let n = &s.name;
    if let Some(fov) = s.fov
        && !(10.0..=150.0).contains(&fov)
    {
        return Err(format!("shot {n}: fov {fov} is outside 10..150 degrees"));
    }
    if let Some(f) = s.fog {
        f.check().map_err(|e| format!("shot {n}: {e}"))?;
    }
    if let Some(f) = &s.focus {
        if s.eye.is_some()
            || s.bird.is_some()
            || s.ortho.is_some()
            || s.look_at.is_some()
            || s.yaw_deg.is_some()
            || s.pitch_deg.is_some()
        {
            return Err(format!(
                "shot {n}: a focus shot places its own camera: no eye, bird, ortho, look_at, yaw_deg or pitch_deg"
            ));
        }
        if f.fill.is_some_and(|v| !(0.05..=0.9).contains(&v)) {
            return Err(format!("shot {n}: focus fill is a share of the picture, 0.05..0.9"));
        }
        if f.id.as_deref().is_some_and(|i| i.trim().is_empty()) {
            return Err(format!("shot {n}: focus id is empty"));
        }
        return Ok(());
    }
    if let Some(w) = s.ortho {
        if !(w.is_finite() && w >= 0.0) {
            return Err(format!("shot {n}: ortho {w} must be a width in metres (0: the whole map)"));
        }
        if s.eye.is_some() || s.bird.is_some() || s.pitch_deg.is_some() || s.fov.is_some() {
            return Err(format!(
                "shot {n}: an ortho view looks straight down: no eye, bird, pitch_deg or fov (look_at centres it, \
                 yaw_deg turns it)"
            ));
        }
        if s.look_at.is_some_and(|p| !finite3(p)) || s.yaw_deg.is_some_and(|y| !y.is_finite()) {
            return Err(format!("shot {n}: look_at or yaw_deg is not a number"));
        }
        return Ok(());
    }
    match (&s.bird, s.eye) {
        (Some(b), None) => {
            if s.look_at.is_some() || s.yaw_deg.is_some() || s.pitch_deg.is_some() {
                return Err(format!("shot {n}: a bird view takes its yaw and pitch inside `bird: (..)`"));
            }
            if let Some(p) = b.pitch_deg
                && !(5.0..=90.0).contains(&p)
            {
                return Err(format!("shot {n}: bird pitch_deg {p} is outside 5..90 (degrees down)"));
            }
            if b.margin.is_some_and(|m| !(m > 0.0 && m.is_finite())) {
                return Err(format!("shot {n}: bird margin must be above 0"));
            }
            if let Some((a, c)) = b.bounds
                && !(finite3(a) && finite3(c) && a.0 < c.0 && a.1 < c.1 && a.2 <= c.2)
            {
                return Err(format!("shot {n}: bird bounds must be (low corner), (high corner)"));
            }
            Ok(())
        }
        (Some(_), Some(_)) => Err(format!("shot {n}: give either `eye` or `bird`, not both")),
        (None, None) => Err(format!("shot {n}: give `eye` (with `look_at` or `yaw_deg`), `bird` or `ortho`")),
        (None, Some(eye)) => {
            if !finite3(eye) {
                return Err(format!("shot {n}: eye is not a number"));
            }
            match (s.look_at, s.yaw_deg) {
                (Some(_), Some(_)) => Err(format!("shot {n}: give either `look_at` or `yaw_deg`, not both")),
                (None, None) => Err(format!("shot {n}: an eye needs `look_at` or `yaw_deg`")),
                (Some(at), None) if !finite3(at) || at == eye => {
                    Err(format!("shot {n}: look_at must be a point other than the eye"))
                }
                (Some(_), None) if s.pitch_deg.is_some() => {
                    Err(format!("shot {n}: pitch_deg goes with yaw_deg, not with look_at"))
                }
                _ if s.pitch_deg.is_some_and(|p| !(-89.0..=89.0).contains(&p)) => {
                    Err(format!("shot {n}: pitch_deg is outside -89..89"))
                }
                _ => Ok(()),
            }
        }
    }
}

/// Check a job and resolve its shots. `standard` is the map's standard shots (`None`: the map has no file, so the
/// bird's-eye fallback); `known_map` says whether the game can load a map id; relative `out` folders are taken
/// from `repo_root`.
#[cfg_attr(not(test), allow(dead_code))]
pub fn plan(
    job: &Job,
    settings: &CaptureSettings,
    standard: Option<Vec<Shot>>,
    states: &CaptureStates,
    known_map: impl Fn(&str) -> bool,
    repo_root: &Path,
) -> Result<Plan, String> {
    plan_with(job, settings, standard, None, 120.0, states, known_map, repo_root)
}

impl Job {
    /// What level this job needs, as [`Plan::level_key`] gives it once planned (lower case).
    pub fn level_key(&self) -> String {
        let map = self.map.trim().to_ascii_lowercase();
        match &self.builder {
            Some(b) if b.proposal => format!("{map}+proposal+{}", b.base.as_deref().unwrap_or("")),
            _ => map,
        }
    }
}

/// An agent's name as a folder name (letters, digits, `-` and `_`; anything else is `_`).
pub fn agent_folder(agent: Option<&str>) -> Option<String> {
    let a: String = agent?
        .trim()
        .chars()
        .take(48)
        .map(|c| if c.is_ascii_alphanumeric() || c == '-' || c == '_' { c.to_ascii_lowercase() } else { '_' })
        .collect();
    (!a.is_empty()).then_some(a)
}

/// A path relative to the repository root, or absolute; `{map}` and `{name}` filled in.
fn place(template: &str, map: &str, name: &str, repo_root: &Path) -> PathBuf {
    let p = PathBuf::from(template.replace("{map}", map).replace("{name}", name));
    if p.is_absolute() { p } else { repo_root.join(p) }
}

/// Check a job's fly-through (`job.flythrough` over the map's `map_fly`).
fn plan_fly(
    job: &Job,
    map: &str,
    settings: &CaptureSettings,
    map_fly: Option<&Flythrough>,
    states: &CaptureStates,
    repo_root: &Path,
) -> Result<Option<(PlannedFly, Flythrough)>, String> {
    let Some(jf) = &job.flythrough else { return Ok(None) };
    let fs = &settings.flythrough;
    let f = jf.over(&map_fly.cloned().unwrap_or_default());
    if f.keys.is_empty() {
        return Err(format!(
            "{map} has no fly-through (add `flythrough: (..)` to data/capture/{map}.ron, or give the job's keys)"
        ));
    }
    let name = f.name.clone().unwrap_or_else(|| "flythrough".into());
    if !valid_name(&name) {
        return Err(format!("fly-through name \"{name}\": use lowercase letters, digits, _ and -"));
    }
    let fps = f.fps.unwrap_or(fs.fps);
    if !(1.0..=240.0).contains(&fps) {
        return Err(format!("fly-through fps {fps} is outside 1..240"));
    }
    let fov = f.fov.unwrap_or(fs.fov);
    let keys: Vec<PathKey> = f
        .keys
        .iter()
        .map(|k| PathKey {
            eye: bevy::math::Vec3::new(k.eye.0, k.eye.1, k.eye.2),
            look: bevy::math::Vec3::new(k.look_at.0, k.look_at.1, k.look_at.2),
            fov: k.fov.unwrap_or(fov),
            at: k.at,
        })
        .collect();
    let rules = PathRules {
        seconds: f.seconds,
        ease_s: f.ease_s.unwrap_or(fs.ease_s),
        look_weight: fs.look_weight,
        samples: fs.samples as usize,
    };
    let path = FlyPath::new(&keys, rules).map_err(|e| format!("fly-through {name}: {e}"))?;
    let mut st = f.states.clone();
    st.extend(job.states.clone());
    states.check(map, &st).map_err(|e| format!("fly-through {name}: {e}"))?;
    let fog = job.fog.or(f.fog);
    if let Some(fog) = fog {
        fog.check()?;
    }
    let fly = PlannedFly {
        tick: if job.tick != 0 { job.tick } else { f.tick.unwrap_or(0) },
        states: st,
        fog,
        dir: place(f.frames.as_deref().unwrap_or(&fs.frames), map, &name, repo_root),
        video: place(f.video.as_deref().unwrap_or(&fs.video), map, &name, repo_root),
        note: f.note.clone(),
        name,
        path,
        fps,
    };
    Ok(Some((fly, f)))
}

/// [`plan`] with the map's fly-through (`map_fly`) and the sim's tick rate (`hz`, for a fly-through's stills).
#[allow(clippy::too_many_arguments)]
pub fn plan_with(
    job: &Job,
    settings: &CaptureSettings,
    standard: Option<Vec<Shot>>,
    map_fly: Option<&Flythrough>,
    hz: f32,
    states: &CaptureStates,
    known_map: impl Fn(&str) -> bool,
    repo_root: &Path,
) -> Result<Plan, String> {
    let map = job.map.trim().to_ascii_lowercase();
    if map.is_empty() {
        return Err("the job names no map".into());
    }
    if !known_map(&map) {
        return Err(format!("unknown map \"{}\" (known: {})", job.map, super::map_list().join(", ")));
    }
    let fly = plan_fly(job, &map, settings, map_fly, states, repo_root)?;
    let size =
        job.size.or(fly.as_ref().map(|(_, f)| f.size.unwrap_or(settings.flythrough.size))).unwrap_or(settings.size);
    if !(16..=8192).contains(&size.0) || !(16..=8192).contains(&size.1) {
        return Err(format!("size {}x{} is outside 16..8192 pixels", size.0, size.1));
    }
    if let Some(f) = job.fog {
        f.check()?;
    }
    let fly_lighting = fly.as_ref().and_then(|(_, f)| f.lighting.clone());
    let lighting = job.lighting.clone().or(fly_lighting).as_deref().map(lighting_style).transpose()?;
    let quality = job.quality.as_deref().map(preset).transpose()?;
    let shadow = job.shadows.as_deref().map(shadows).transpose()?;

    // A fly-through's stills (`samples` or `stills`) are shots along its path instead of the video.
    let mut stills: Vec<Shot> = Vec::new();
    let fly = match fly {
        Some((p, f)) if f.samples.is_some() || f.stills.is_some() => {
            let secs = p.path.seconds();
            let mut times: Vec<f32> = f.stills.clone().unwrap_or_default();
            if let Some(n) = f.samples {
                let n = n.max(2);
                times.extend((0..n).map(|i| secs * i as f32 / (n - 1) as f32));
            }
            for t in times {
                if !(t.is_finite() && (0.0..=secs + 1e-3).contains(&t)) {
                    return Err(format!("fly-through {}: a still at {t} s is outside 0..{secs:.1} s", p.name));
                }
                let pose = p.path.at(t);
                let tenths = (t * 10.0).round() as u32;
                let name = format!("{}_t{:03}_{}", p.name, tenths / 10, tenths % 10);
                if stills.iter().any(|s| s.name == name) {
                    continue;
                }
                stills.push(Shot {
                    name,
                    eye: Some(pose.eye.into()),
                    look_at: Some(pose.look.into()),
                    fov: Some(pose.fov),
                    fog: p.fog,
                    tick: Some(p.tick_at(t, hz)),
                    states: p.states.clone(),
                    note: format!("{:.1} s into the fly-through {}", t, p.name),
                    ..Default::default()
                });
            }
            // the stills go next to the frames unless the job says where
            Some((p, true))
        }
        Some((p, _)) => Some((p, false)),
        None => None,
    };

    let standard = standard.unwrap_or_else(MapShots::fallback);
    let want: Vec<String> = match &job.standard {
        Some(names) => names.iter().map(|n| n.trim().to_ascii_lowercase()).collect(),
        None if job.shots.is_empty() && fly.is_none() => vec!["all".into()],
        None => Vec::new(),
    };
    let mut picked: Vec<(Shot, bool)> = Vec::new();
    if want.iter().any(|n| n == "all" || n == "*") {
        picked.extend(standard.iter().cloned().map(|s| (s, true)));
    } else {
        for n in &want {
            let Some(s) = standard.iter().find(|s| &s.name == n) else {
                let names: Vec<&str> = standard.iter().map(|s| s.name.as_str()).collect();
                return Err(format!("{map} has no standard shot \"{n}\" (it has: {})", names.join(", ")));
            };
            picked.push((s.clone(), true));
        }
    }
    picked.extend(job.shots.iter().cloned().map(|s| (s, false)));
    let own_shots = !picked.is_empty();
    picked.extend(stills.into_iter().map(|s| (s, false)));
    if picked.is_empty() && fly.is_none() {
        return Err("the job has no shots".into());
    }

    let mut shots = Vec::new();
    for (shot, std) in picked {
        if !valid_name(&shot.name) {
            return Err(format!(
                "shot name \"{}\": use lowercase letters, digits, _ and - (it is the file name)",
                shot.name
            ));
        }
        if shots.iter().any(|p: &Planned| p.shot.name == shot.name) {
            return Err(format!("two shots are named \"{}\"", shot.name));
        }
        check_view(&shot)?;
        if shot.focus.is_some() && !job.builder.as_ref().is_some_and(|b| b.proposal) {
            return Err(format!(
                "shot {}: a focus shot frames a proposed change: give the job `builder: (proposal: true)`",
                shot.name
            ));
        }
        let mut st = job.states.clone();
        st.extend(shot.states.clone());
        states.check(&map, &st).map_err(|e| format!("shot {}: {e}", shot.name))?;
        let fov = shot.fov.unwrap_or(if shot.bird.is_some() { settings.bird.fov } else { settings.fov });
        // The shot's own fog, else none for an ortho view, else the job's, else a bird view's default.
        let fog = match (shot.fog, shot.ortho) {
            (Some(f), _) => Some(f),
            (None, Some(_)) => Some(Fog::Off),
            (None, None) => job.fog.or(if shot.bird.is_some() { settings.bird.fog } else { None }),
        };
        shots.push(Planned { tick: shot.tick.unwrap_or(job.tick), states: st, fov, standard: std, fog, shot });
    }

    // A fly-through job with no shots of its own keeps its sidecar (and its stills) with the frames, away from the
    // map's standard pictures.
    let out = match (&job.out, &fly) {
        (Some(o), _) => place(o, &map, "", repo_root),
        (None, Some((p, true))) if !own_shots => p.dir.join("stills"),
        (None, Some((p, false))) if !own_shots => p.dir.clone(),
        _ => {
            let dir = place(&settings.out, &map, "", repo_root);
            match agent_folder(job.agent.as_deref()) {
                Some(a) => dir.join(a),
                None => dir,
            }
        }
    };
    Ok(Plan {
        map,
        agent: job.agent.clone(),
        pins: job.pins.is_some(),
        kit_sheet: job.kit_sheet.clone(),
        out,
        size,
        lighting,
        quality,
        shadows: shadow,
        shots,
        reload: job.reload,
        rerun_on_change: job.rerun_on_change,
        builder: job.builder.clone(),
        fly_stills: fly.as_ref().and_then(|(p, stills)| stills.then(|| p.clone())),
        fly: fly.and_then(|(p, stills)| (!stills).then_some(p)),
        cast: job.cast.clone(),
    })
}
