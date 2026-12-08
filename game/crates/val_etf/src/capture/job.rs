//! Capture jobs: what to render (a job file, `--capture-map` flags or a job dropped into a serve folder), the
//! capture settings (`game/assets/data/capture/settings.ron`) and each map's standard shots
//! (`game/assets/data/capture/<map>.ron`). [`plan`] checks a job and resolves it into the list of shots to take;
//! anything wrong (an unknown map, state, shot or value) is an error before anything is rendered.
//!
//! Positions are in the design frame (x east, y north, z up, metres, the frame of `design/maps/` and of each map's
//! layout code). Directions: `yaw_deg` is a compass bearing (0 north, 90 east), `pitch_deg` is up from level (a
//! negative pitch looks down). `fov` is the horizontal field of view in degrees.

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
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ReloadSettings {
    /// How often the data folder is scanned for changes (s), with the `dev-reload` feature.
    pub poll_s: f32,
    /// A changed file counts once it has not changed again for this long (s).
    pub debounce_s: f32,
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
}

impl CaptureSettings {
    pub fn parse(text: &str) -> Result<Self, String> {
        let s: Self = parse_ron(text)?;
        let ok = s.size.0 >= 16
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

/// A map's standard shots: `game/assets/data/capture/<map>.ron`.
#[derive(Debug, Clone, PartialEq, Deserialize, Default)]
#[serde(deny_unknown_fields)]
pub struct MapShots {
    pub shots: Vec<Shot>,
}

impl MapShots {
    /// The map's file (relative to the asset folder).
    pub fn file(map: &str) -> String {
        format!("data/capture/{map}.ron")
    }

    /// The map's standard shots from its file; `Ok(None)` when it has none.
    pub fn load(map: &str) -> Result<Option<Vec<Shot>>, String> {
        let path = crate::config::assets_root().join(Self::file(map));
        match std::fs::read_to_string(&path) {
            Ok(text) => {
                parse_ron::<MapShots>(&text).map(|m| Some(m.shots)).map_err(|e| format!("{}: {e}", path.display()))
            }
            Err(_) => Ok(None),
        }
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
    pub out: PathBuf,
    pub size: (u32, u32),
    pub lighting: Option<LightingStyle>,
    pub quality: Option<Preset>,
    pub shadows: Option<Shadows>,
    pub shots: Vec<Planned>,
    pub reload: Option<bool>,
    pub rerun_on_change: bool,
    pub builder: Option<BuilderView>,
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
        if s.eye.is_some() || s.bird.is_some() || s.ortho.is_some() || s.look_at.is_some() || s.yaw_deg.is_some()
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
pub fn plan(
    job: &Job,
    settings: &CaptureSettings,
    standard: Option<Vec<Shot>>,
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
    let size = job.size.unwrap_or(settings.size);
    if !(16..=8192).contains(&size.0) || !(16..=8192).contains(&size.1) {
        return Err(format!("size {}x{} is outside 16..8192 pixels", size.0, size.1));
    }
    if let Some(f) = job.fog {
        f.check()?;
    }
    let lighting = job.lighting.as_deref().map(lighting_style).transpose()?;
    let quality = job.quality.as_deref().map(preset).transpose()?;
    let shadow = job.shadows.as_deref().map(shadows).transpose()?;

    let standard = standard.unwrap_or_else(MapShots::fallback);
    let want: Vec<String> = match &job.standard {
        Some(names) => names.iter().map(|n| n.trim().to_ascii_lowercase()).collect(),
        None if job.shots.is_empty() => vec!["all".into()],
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
    if picked.is_empty() {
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

    let out = job.out.clone().unwrap_or_else(|| settings.out.clone()).replace("{map}", &map);
    let out = PathBuf::from(out);
    let out = if out.is_absolute() { out } else { repo_root.join(out) };
    Ok(Plan {
        map,
        out,
        size,
        lighting,
        quality,
        shadows: shadow,
        shots,
        reload: job.reload,
        rerun_on_change: job.rerun_on_change,
        builder: job.builder.clone(),
    })
}
