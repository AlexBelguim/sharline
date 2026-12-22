//! The minimap: a stylized top-down picture of each map, generated from its collision and layout data (never
//! drawn by hand), and the rules and maths the HUD lays it out with.
//!
//! - [`MinimapBounds`] (`game/assets/maps/<map>/minimap.ron`, next to its `minimap.png`): the world rectangle the
//!   image covers, the playable area and the points of interest. Written by the generator
//!   (`cargo run -p vetf_sim --example make_minimaps --release`), read by the game.
//! - [`WidgetFrame`]: how a widget (the HUD minimap, or the full map on M) lays the image out: player-centred
//!   and turning with the view, or north up. World points go to widget coordinates and back through it, and the
//!   HUD's shader gets the same frame as a uniform, so the picture and the markers always agree.
//! - [`MinimapRules`] (`rules.ron` `minimap`): which modes have the minimap and what it may show. Enemies never
//!   show, except as a short red ping when they fire an unsuppressed gun close by, in the modes that allow it
//!   ([`ping_for`], [`Pings`]).
//! - [`MinimapData`] (`game/assets/data/minimap.ron`): sizes, zoom per mode, colours and the image style.
//! - [`raster`]: the renderer the generator (and the game, for a map without a cached image) draws with.
//!
//! Frames: the world is Bevy's (x east, y up, z south). The image is north up: its columns run with x, its rows
//! with z (row 0 is the north edge). Widget coordinates `n` run -1..1 from edge to edge, x right and y down.

pub mod raster;
pub mod source;

use crate::data::Mode;
use glam::{Vec2, Vec3};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

/// The bounds file format this build reads and writes.
pub const BOUNDS_SCHEMA: u32 = 1;

/// The world position on the map plane (Bevy x, z).
pub fn plane(p: Vec3) -> Vec2 {
    Vec2::new(p.x, p.z)
}

/// The folder a map's minimap lives in and its file stem: `maps/<map>/minimap` for most maps; the Showhome v3
/// variants share the `showhome_v3` folder (`minimap` for the core, `minimap_full` for ShowhomeFull).
pub fn files_for(map_id: &str) -> (PathBuf, String) {
    let id = map_id.trim().to_ascii_lowercase();
    match crate::maps::showhome_v3::canonical_id(&id) {
        Some(crate::maps::showhome_v3::FULL_MAP_ID) => (PathBuf::from("maps/showhome_v3"), "minimap_full".into()),
        Some(_) => (PathBuf::from("maps/showhome_v3"), "minimap".into()),
        None => (PathBuf::from("maps").join(id), "minimap".into()),
    }
}

/// The bounds file (`.ron`) and image (`.png`) of a map, relative to the game's `assets/` folder.
pub fn paths_for(map_id: &str) -> (PathBuf, PathBuf) {
    let (dir, stem) = files_for(map_id);
    (dir.join(format!("{stem}.ron")), dir.join(format!("{stem}.png")))
}

// ---------------------------------------------------------------------------------------------- bounds file

/// What kind of place a point of interest is (its badge on the image and its label on the full map).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
pub enum PoiKind {
    /// A contested hot zone (the best loot, the most fights).
    Hot,
    /// A named place worth a visit.
    #[default]
    Place,
    /// A small spot (a hut, a sluice house).
    Minor,
    /// A practice area (the gun range's lanes and halls).
    Practice,
}

/// A named place on the map: a badge baked into the image and a label on the full map.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Poi {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub kind: PoiKind,
    /// Bevy world (x, z).
    pub at: [f32; 2],
}

/// `maps/<map>/minimap.ron`: where the map's minimap image sits in the world.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MinimapBounds {
    pub schema: u32,
    pub map_id: String,
    /// The image, next to this file.
    pub image: String,
    /// Its size in pixels (width, height).
    pub size: [u32; 2],
    /// The world rectangle the image covers, Bevy (x, z): `min` is the image's top-left corner (north-west),
    /// `max` its bottom-right (south-east).
    pub min: [f32; 2],
    pub max: [f32; 2],
    /// The playable area (Bevy x, z min and max); the image dims everything outside it.
    pub playable: [f32; 4],
    #[serde(default)]
    pub pois: Vec<Poi>,
    /// The command that wrote this file and its image.
    #[serde(default)]
    pub generator: String,
}

#[derive(Debug, thiserror::Error)]
pub enum BoundsError {
    #[error("{0}: {1}")]
    Io(String, std::io::Error),
    #[error("{0}: {1}")]
    Parse(String, Box<ron::error::SpannedError>),
    #[error("{0}")]
    Invalid(String),
}

impl MinimapBounds {
    /// Reads and checks a bounds file.
    pub fn load(path: &Path) -> Result<Self, BoundsError> {
        let text = std::fs::read_to_string(path).map_err(|e| BoundsError::Io(path.display().to_string(), e))?;
        Self::parse(&text).map_err(|e| match e {
            BoundsError::Parse(_, e) => BoundsError::Parse(path.display().to_string(), e),
            BoundsError::Invalid(m) => BoundsError::Invalid(format!("{}: {m}", path.display())),
            e => e,
        })
    }

    pub fn parse(text: &str) -> Result<Self, BoundsError> {
        let b: MinimapBounds =
            ron::from_str(text).map_err(|e| BoundsError::Parse("minimap bounds".into(), Box::new(e)))?;
        b.validate()?;
        Ok(b)
    }

    pub fn validate(&self) -> Result<(), BoundsError> {
        let bad = |m: String| Err(BoundsError::Invalid(m));
        if self.schema != BOUNDS_SCHEMA {
            return bad(format!("schema {} (this build reads {BOUNDS_SCHEMA})", self.schema));
        }
        if self.size[0] == 0 || self.size[1] == 0 {
            return bad("the image has no pixels".into());
        }
        let e = self.extent();
        if !(e.x.is_finite() && e.y.is_finite() && e.x > 0.0 && e.y > 0.0) {
            return bad(format!("empty world rectangle {:?}..{:?}", self.min, self.max));
        }
        // The image keeps the world's aspect (square pixels), within a pixel.
        let (sx, sy) = (self.size[0] as f32 / e.x, self.size[1] as f32 / e.y);
        if (sx - sy).abs() > sx.max(sy) * (1.5 / self.size[0].min(self.size[1]) as f32) + 1e-3 {
            return bad(format!("pixels are not square ({sx} x {sy} px/m)"));
        }
        let p = self.playable;
        if !(p[0] < p[2] && p[1] < p[3]) {
            return bad(format!("empty playable area {p:?}"));
        }
        Ok(())
    }

    pub fn min(&self) -> Vec2 {
        Vec2::from_array(self.min)
    }

    /// The world size the image covers (metres east, metres south).
    pub fn extent(&self) -> Vec2 {
        Vec2::from_array(self.max) - Vec2::from_array(self.min)
    }

    pub fn px_per_m(&self) -> f32 {
        self.size[0] as f32 / self.extent().x
    }

    /// Image uv (0..1, row 0 north) of a world point (x, z).
    pub fn uv(&self, p: Vec2) -> Vec2 {
        (p - self.min()) / self.extent()
    }

    /// The world point (x, z) at image uv.
    pub fn world(&self, uv: Vec2) -> Vec2 {
        self.min() + uv * self.extent()
    }

    pub fn playable_contains(&self, p: Vec2) -> bool {
        let r = self.playable;
        p.x >= r[0] && p.x <= r[2] && p.y >= r[1] && p.y <= r[3]
    }

    /// The bounds file text (RON, with a header comment).
    pub fn to_ron(&self) -> String {
        let cfg = ron::ser::PrettyConfig::new().depth_limit(3).struct_names(false);
        let body = ron::ser::to_string_pretty(self, cfg).expect("minimap bounds serialize");
        format!(
            "// The minimap image next to this file and where it sits in the world (vetf_sim::minimap::MinimapBounds).\n\
             // GENERATED from the map's collision and layout data: do not edit; run the generator instead:\n\
             //   cd game && cargo run -p vetf_sim --example make_minimaps --release\n{body}\n"
        )
    }
}

// ---------------------------------------------------------------------------------------------- widget frame

/// The outline of a map widget.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum Shape {
    Circle,
    /// A square with rounded corners; `corner` is the corner radius as a share of the half size (0..1).
    RoundedSquare {
        corner: f32,
    },
    /// A box whose right side is cut by the wordmark's slash: at the bottom it has come in by `lean` of the width.
    Slash {
        lean: f32,
    },
}

impl Shape {
    /// Signed distance (widget units: the half size is 1) of `n` to the outline, negative inside.
    pub fn sdf(self, n: Vec2) -> f32 {
        match self {
            Shape::Circle => n.length() - 1.0,
            Shape::RoundedSquare { corner } => {
                let r = corner.clamp(0.0, 1.0);
                let q = n.abs() - Vec2::splat(1.0 - r);
                q.max(Vec2::ZERO).length() + q.x.max(q.y).min(0.0) - r
            }
            Shape::Slash { lean } => {
                let right = 1.0 - lean.clamp(0.0, 0.9) * (n.y + 1.0);
                (n.y.abs() - 1.0).max(-1.0 - n.x).max(n.x - right)
            }
        }
    }

    /// `n` pulled in along its ray from the centre until it is `inset` (widget units) inside the outline;
    /// unchanged (and `false`) when it already is. A marker beyond the edge rides the rim in its direction.
    pub fn clamp(self, n: Vec2, inset: f32) -> (Vec2, bool) {
        if self.sdf(n) <= -inset {
            return (n, false);
        }
        if n.length_squared() < 1e-12 {
            return (n, false);
        }
        let (mut lo, mut hi) = (0.0f32, 1.0f32);
        for _ in 0..32 {
            let mid = 0.5 * (lo + hi);
            if self.sdf(n * mid) <= -inset {
                lo = mid;
            } else {
                hi = mid;
            }
        }
        (n * lo, true)
    }
}

/// How a widget lays the map image out: image uv at widget point `n` (x right, y down, -1..1 edge to edge) is
/// `centre_uv + n.x * axis_x + n.y * axis_y`. The HUD's minimap shader gets these three as its uniform.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WidgetFrame {
    pub centre_uv: Vec2,
    pub axis_x: Vec2,
    pub axis_y: Vec2,
}

impl WidgetFrame {
    /// A view centred on the world point `centre` (x, z), turned by `turn` (radians, the sim's yaw convention: 0 is
    /// north up; the player's yaw puts their facing up), `half_m` metres from the centre to the widget's side and
    /// bottom edges.
    pub fn view(bounds: &MinimapBounds, centre: Vec2, turn: f32, half_m: Vec2) -> Self {
        // Widget offset (metres, x right, y down) = rot(turn) * world offset; so world = rot(-turn) * widget.
        let (s, c) = turn.sin_cos();
        let ext = bounds.extent();
        WidgetFrame {
            centre_uv: bounds.uv(centre),
            axis_x: Vec2::new(c, -s) * half_m.x / ext,
            axis_y: Vec2::new(s, c) * half_m.y / ext,
        }
    }

    /// The whole image, north up, filling the widget.
    pub fn whole() -> Self {
        WidgetFrame { centre_uv: Vec2::splat(0.5), axis_x: Vec2::new(0.5, 0.0), axis_y: Vec2::new(0.0, 0.5) }
    }

    pub fn uv(&self, n: Vec2) -> Vec2 {
        self.centre_uv + n.x * self.axis_x + n.y * self.axis_y
    }

    /// The widget point showing image uv `uv` (the inverse of [`Self::uv`]).
    pub fn n_of_uv(&self, uv: Vec2) -> Vec2 {
        let d = uv - self.centre_uv;
        let det = self.axis_x.perp_dot(self.axis_y);
        if det.abs() < 1e-12 {
            return Vec2::ZERO;
        }
        Vec2::new(d.perp_dot(self.axis_y), self.axis_x.perp_dot(d)) / det
    }

    /// The widget point of a world point (x, z).
    pub fn n_of_world(&self, bounds: &MinimapBounds, p: Vec2) -> Vec2 {
        self.n_of_uv(bounds.uv(p))
    }

    /// The direction (unit, widget units: x right, y down) a player with the sim yaw `yaw` faces on this widget.
    pub fn facing(&self, bounds: &MinimapBounds, yaw: f32) -> Vec2 {
        let f = Vec2::new(-yaw.sin(), -yaw.cos());
        let a = self.n_of_world(bounds, Vec2::ZERO);
        let b = self.n_of_world(bounds, f);
        (b - a).normalize_or(Vec2::NEG_Y)
    }
}

/// The clockwise angle (radians) from the widget's up to the direction `dir` (x right, y down): how far to turn an
/// up-pointing arrow so it points along `dir`.
pub fn clockwise_from_up(dir: Vec2) -> f32 {
    dir.x.atan2(-dir.y)
}

// ---------------------------------------------------------------------------------------------- rules

/// Which rule set the minimap follows: the match's mode, except that the extraction map always plays by the
/// extraction rules (its size, its extracts, its quieter information).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Profile {
    Tdm,
    Ffa,
    Range,
    Extraction,
    /// The battle royale (on any map, the extraction map included: no extracts, its own zoom).
    Br,
    /// FRONTLINE (DIRECTION_LOG 50): team deathmatch's information, its posts instead of fixed spawn areas, a wider zoom.
    Frontline,
}

impl Profile {
    pub const ALL: [Profile; 6] =
        [Profile::Tdm, Profile::Ffa, Profile::Range, Profile::Extraction, Profile::Br, Profile::Frontline];

    pub fn of(mode: Mode, map: &str) -> Profile {
        match mode {
            Mode::Br => return Profile::Br,
            Mode::Frontline => return Profile::Frontline,
            _ => {}
        }
        if crate::maps::extraction::is_extraction(map) {
            return Profile::Extraction;
        }
        match mode {
            // The campaign shows what team deathmatch shows (the squad, no enemies off the map).
            Mode::Tdm | Mode::Campaign => Profile::Tdm,
            Mode::Ffa => Profile::Ffa,
            Mode::Range => Profile::Range,
            Mode::Br => Profile::Br,
            Mode::Frontline => Profile::Frontline,
        }
    }
}

/// What the minimap may show in one mode (`rules.ron` `minimap`).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct ProfileRules {
    /// The HUD minimap and the full map (M).
    pub minimap: bool,
    /// The host can switch the minimap off for the match (a lobby setting, on by default). The players' own
    /// SHOW MINIMAP setting still hides it for themselves.
    #[serde(default)]
    pub host_setting: bool,
    /// An enemy's unsuppressed shot within `ping_radius_m` of you shows as a red ping for `ping_s`. A suppressor
    /// hides it. Enemies never show otherwise.
    pub gunfire_pings: bool,
    pub ping_radius_m: f32,
    pub ping_s: f32,
    /// Teammates as arrows in the ally colour (modes with sides).
    pub teammates: bool,
    /// The map's extracts, with their names on the full map.
    pub extracts: bool,
    /// The spawn areas (team deathmatch: yours in the ally colour, theirs in the enemy colour).
    pub spawn_zones: bool,
    /// A kill streak's bounty (free-for-all), already shown to everyone through walls, is shown here too.
    pub bounty: bool,
}

/// `rules.ron` `minimap`: per mode.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct MinimapRules {
    pub tdm: ProfileRules,
    pub ffa: ProfileRules,
    pub range: ProfileRules,
    /// The extraction map (and the extraction mode to come).
    pub extraction: ProfileRules,
    /// The battle royale: no extracts, no teammates (solo), close gunfire pings.
    #[serde(default = "MinimapRules::default_br")]
    pub br: ProfileRules,
    /// FRONTLINE: as team deathmatch, but the spawn areas move with the front (the posts show instead).
    #[serde(default = "MinimapRules::default_frontline")]
    pub frontline: ProfileRules,
}

impl Default for MinimapRules {
    /// The shipped rules (the same as `rules.ron`), for a rules file without a `minimap` section.
    fn default() -> Self {
        let deathmatch = ProfileRules {
            minimap: true,
            host_setting: false,
            gunfire_pings: true,
            ping_radius_m: 50.0,
            ping_s: 2.0,
            teammates: true,
            extracts: false,
            spawn_zones: true,
            bounty: true,
        };
        MinimapRules {
            tdm: deathmatch,
            ffa: ProfileRules { spawn_zones: false, ..deathmatch },
            range: ProfileRules { gunfire_pings: false, spawn_zones: false, bounty: false, ..deathmatch },
            extraction: ProfileRules {
                host_setting: true,
                gunfire_pings: false,
                extracts: true,
                spawn_zones: false,
                bounty: false,
                ..deathmatch
            },
            br: Self::default_br(),
            frontline: Self::default_frontline(),
        }
    }
}

impl MinimapRules {
    /// The battle royale's shipped rules (the same as `rules.ron`).
    pub fn default_br() -> ProfileRules {
        ProfileRules {
            minimap: true,
            host_setting: false,
            gunfire_pings: true,
            ping_radius_m: 60.0,
            ping_s: 2.0,
            teammates: false,
            extracts: false,
            spawn_zones: false,
            bounty: false,
        }
    }

    /// FRONTLINE's shipped rules (the same as `rules.ron`).
    pub fn default_frontline() -> ProfileRules {
        ProfileRules {
            minimap: true,
            host_setting: false,
            gunfire_pings: true,
            ping_radius_m: 50.0,
            ping_s: 2.0,
            teammates: true,
            extracts: false,
            spawn_zones: false,
            bounty: true,
        }
    }

    pub fn get(&self, p: Profile) -> &ProfileRules {
        match p {
            Profile::Tdm => &self.tdm,
            Profile::Ffa => &self.ffa,
            Profile::Range => &self.range,
            Profile::Extraction => &self.extraction,
            Profile::Br => &self.br,
            Profile::Frontline => &self.frontline,
        }
    }

    /// Whether the mode shows the minimap: its rule, and where the host has the say, the host's choice (`None`:
    /// not set, so on).
    pub fn shown(&self, p: Profile, host_choice: Option<bool>) -> bool {
        let r = self.get(p);
        r.minimap && (!r.host_setting || host_choice.unwrap_or(true))
    }

    pub fn problem(&self) -> Option<String> {
        for p in Profile::ALL {
            let r = self.get(p);
            if r.gunfire_pings && !(r.ping_radius_m > 0.0 && r.ping_s > 0.0) {
                return Some(format!("minimap {p:?}: pings need a radius and a duration"));
            }
        }
        None
    }
}

// ---------------------------------------------------------------------------------------------- gunfire pings

/// Someone else's shot, as the client hears of it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Gunshot {
    pub shooter: u64,
    /// Where it was fired from.
    pub at: Vec3,
    /// Through a suppressor.
    pub suppressed: bool,
}

/// Whether `shot` pings on the minimap of a player at `listener`: the mode allows pings, the shooter is an
/// enemy (`hostile`: not you, not a teammate) and fired without a suppressor, within the ping radius.
pub fn ping_for(rules: &ProfileRules, shot: &Gunshot, listener: Vec3, hostile: bool) -> bool {
    rules.minimap
        && rules.gunfire_pings
        && hostile
        && !shot.suppressed
        && shot.at.distance_squared(listener) <= rules.ping_radius_m * rules.ping_radius_m
}

/// One shooter's ping: where they last fired from and how long ago.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Ping {
    pub shooter: u64,
    pub at: Vec3,
    pub age_s: f32,
}

/// The pings on the minimap. One per shooter: another shot moves it and starts it again.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Pings(pub Vec<Ping>);

impl Pings {
    pub fn add(&mut self, shooter: u64, at: Vec3) {
        match self.0.iter_mut().find(|p| p.shooter == shooter) {
            Some(p) => *p = Ping { shooter, at, age_s: 0.0 },
            None => self.0.push(Ping { shooter, at, age_s: 0.0 }),
        }
    }

    /// Ages the pings by `dt`; a ping `life_s` old is gone.
    pub fn tick(&mut self, dt: f32, life_s: f32) {
        for p in &mut self.0 {
            p.age_s += dt;
        }
        self.0.retain(|p| p.age_s < life_s);
    }

    pub fn clear(&mut self) {
        self.0.clear();
    }
}

/// A ping's strength `age_s` into a `life_s` life: full for the first half, then fading out.
pub fn ping_alpha(age_s: f32, life_s: f32) -> f32 {
    if life_s <= 0.0 || age_s >= life_s {
        return 0.0;
    }
    let t = (age_s / life_s).clamp(0.0, 1.0);
    if t < 0.5 { 1.0 } else { 1.0 - (t - 0.5) * 2.0 }
}

// ---------------------------------------------------------------------------------------------- look data

/// A colour, `"#RRGGBB"` or `"#RRGGBBAA"` (sRGB).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct Hex(pub [u8; 4]);

impl Hex {
    pub const fn rgb(r: u8, g: u8, b: u8) -> Self {
        Hex([r, g, b, 255])
    }

    pub fn rgb_f32(self) -> [f32; 3] {
        [self.0[0] as f32 / 255.0, self.0[1] as f32 / 255.0, self.0[2] as f32 / 255.0]
    }

    pub fn alpha(self) -> f32 {
        self.0[3] as f32 / 255.0
    }
}

impl TryFrom<String> for Hex {
    type Error = String;
    fn try_from(s: String) -> Result<Self, String> {
        let h = s.trim().trim_start_matches('#');
        let byte =
            |i: usize| u8::from_str_radix(h.get(i..i + 2).unwrap_or("x"), 16).map_err(|_| format!("bad colour {s}"));
        match h.len() {
            6 => Ok(Hex([byte(0)?, byte(2)?, byte(4)?, 255])),
            8 => Ok(Hex([byte(0)?, byte(2)?, byte(4)?, byte(6)?])),
            _ => Err(format!("bad colour {s} (#RRGGBB or #RRGGBBAA)")),
        }
    }
}

impl From<Hex> for String {
    fn from(h: Hex) -> String {
        let [r, g, b, a] = h.0;
        if a == 255 { format!("#{r:02X}{g:02X}{b:02X}") } else { format!("#{r:02X}{g:02X}{b:02X}{a:02X}") }
    }
}

/// The HUD minimap's box (px at 1080p and HUD scale 100 %).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct WidgetLook {
    /// Its width, and its height too unless `height_px` says otherwise.
    pub size_px: f32,
    #[serde(default)]
    pub height_px: Option<f32>,
    pub shape: Shape,
    /// The rim line.
    pub border_px: f32,
    /// The map fades into the panel colour over this much inside the rim.
    pub edge_fade_px: f32,
    /// The line under the map: the map's name and NORTH UP / ROTATING.
    pub footer: bool,
    /// Markers outside the view ride the rim this far inside it (px).
    pub rim_inset_px: f32,
}

impl WidgetLook {
    /// Its box (px).
    pub fn size(&self) -> Vec2 {
        Vec2::new(self.size_px, self.height_px.unwrap_or(self.size_px))
    }

    /// Half the metres the box shows across and down, `across_m` metres wide.
    pub fn half_m(&self, across_m: f32) -> Vec2 {
        self.size() * (0.5 * across_m / self.size_px.max(1.0))
    }
}

/// Metres across the minimap per mode (its zoom).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Zoom {
    pub tdm: f32,
    pub ffa: f32,
    pub range: f32,
    pub extraction: f32,
    /// The battle royale (a big map, but fights are close: tighter than the raid's).
    #[serde(default = "Zoom::default_br")]
    pub br: f32,
    /// FRONTLINE: a long map, its active area two or three sectors wide.
    #[serde(default = "Zoom::default_frontline")]
    pub frontline: f32,
}

impl Zoom {
    pub fn get(&self, p: Profile) -> f32 {
        match p {
            Profile::Tdm => self.tdm,
            Profile::Ffa => self.ffa,
            Profile::Range => self.range,
            Profile::Extraction => self.extraction,
            Profile::Br => self.br,
            Profile::Frontline => self.frontline,
        }
    }

    fn default_br() -> f32 {
        180.0
    }

    fn default_frontline() -> f32 {
        110.0
    }
}

/// The full map on M.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FullMapLook {
    /// The map's height on screen (px at 1080p); its width follows the image's aspect, up to `max_width_px`.
    pub height_px: f32,
    pub max_width_px: f32,
    /// The extraction info column beside the map.
    pub side_px: f32,
    /// The dim over the game behind it.
    pub dim: Hex,
}

/// Marker sizes (px at 1080p) and when names show.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MarkerLook {
    pub self_px: f32,
    pub ally_px: f32,
    /// A teammate's name shows on the minimap within this distance of you (always on the full map).
    pub ally_name_m: f32,
    pub name_font_px: f32,
    pub ping_px: f32,
    /// The ping's ring grows to this size over its life.
    pub ping_ring_px: f32,
    pub extract_px: f32,
    pub spawn_px: f32,
    pub bounty_px: f32,
    /// The full map draws markers this much bigger.
    pub full_map_scale: f32,
}

/// Colours that do not follow TEAM COLOURS (the ally and enemy ones do).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MarkerColors {
    pub you: Hex,
    pub extract: Hex,
    pub extract_closed: Hex,
    pub bounty: Hex,
    pub outside: Hex,
    pub border: Hex,
    pub north: Hex,
    pub poi_label: Hex,
}

/// The EMP's scramble on the minimap (the HUD scramble hook).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ScrambleLook {
    /// Markers jump around by up to this many px while scrambled, and vanish above `hide_above`.
    pub jitter_px: f32,
    pub hide_above: f32,
    /// The scramble eases off over its last this many seconds.
    pub fade_s: f32,
}

/// `game/assets/data/minimap.ron`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MinimapData {
    pub widget: WidgetLook,
    pub zoom: Zoom,
    pub full_map: FullMapLook,
    pub markers: MarkerLook,
    pub colors: MarkerColors,
    pub scramble: ScrambleLook,
    /// How the generator draws the images.
    pub style: raster::Style,
}

impl MinimapData {
    pub const EMBEDDED: &'static str = include_str!("../../../../assets/data/minimap.ron");

    pub fn embedded() -> Self {
        ron::from_str(Self::EMBEDDED).expect("game/assets/data/minimap.ron is valid")
    }

    pub fn parse(text: &str) -> Result<Self, ron::error::SpannedError> {
        ron::from_str(text)
    }
}

#[cfg(test)]
mod tests;
