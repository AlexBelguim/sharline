//! The ground's and the big surfaces' look (DIRECTION_LOG 73-75; game/DESIGN_DELTAS.md "Ground and surface look"):
//! what the cel material ([`super::Cel`]) is told about a paint besides its colour. Every number is in
//! `game/assets/data/surface_look.ron`; [`uniform`] packs a paint's share of it for the shader (`cel.wgsl`,
//! `cel_blend_prepass.wgsl`), and [`super::material`] puts it on every cel material, so a map gets it with no code
//! of its own.
//!
//! **The blend between two ground paints** (DIRECTION_LOG 74, "wherever terrain changes happen there are weird
//! triangle artifacts"). The contract a map's art follows:
//!
//! - Where ground paint A meets paint B, A is drawn again over B's ground triangles along the border, as a skirt:
//!   a copy of each of B's triangles there, on B's very corners (so the copy has B's depth to the last bit; the
//!   skirts' pipelines carry a depth bias that makes them win, [`super::SKIRT_BIAS`]). No lift.
//! - Each skirt corner carries a weight: 1 on the border, 0 `width` metres from it, and on below 0 past that
//!   (`1 - distance / width`). `width` is [`BlendData::width`] for the pair of paints.
//! - The shader drops every skirt pixel whose weight is under a noise of its place in the world ([`blend_keeps`]),
//!   the same in the main pass, the prepass and the shadow pass. So the two colours meet along a broken, lobed,
//!   still hard edge that stays put in the world, instead of along the triangles' edges.
//!
//! ```ignore
//! // a whole ground at once: every ground triangle with its paint, and which paint lies over which
//! let look = SurfaceLook::current();
//! let rank = |p: Paint| match p { Paint::Grass => 2, Paint::Topsoil => 1, _ => 0 };
//! art.blend_ground_by(&ground_tris, rank, |over, under| look.blend.width(over, under));
//!
//! // or by hand, one of B's triangles [a, b, c] whose edge a-b is the border with A's grass, c `d` metres from it:
//! let w = look.blend.width(Paint::Grass, Paint::Sand);
//! art.tri_w(Paint::Grass, [a, b, c], Vec3::Z, [1.0, 1.0, 1.0 - d / w]);
//! ```
//!
//! A skirt goes over ground whose [`Paint::layer`] is 0 or 1. Keep the ground's triangles under a skirt to a few
//! metres where players walk: the bias is counted in steps of the triangle's nearest depth, so on a 20 m triangle
//! under the camera it is centimetres at the triangle's far end (enough to cover a boot's sole there).
//!
//! **The patterns** (DIRECTION_LOG 73, 75): a paint named in the file's `paints` table gets its kind's pattern
//! ([`Kind`]: grass, dirt, gravel, sand, snow, rock and hard ground; strokes, boards, grain and roof for built
//! surfaces), drawn by the shader from the place in the world: a broad variation in two or three tone steps and the
//! kind's fine marks, fading to the flat colour with distance. A paint not in the table stays flat (props, vehicles,
//! weapons, characters). A map's own paint ([`super::PaintDef`]) is named by its `name`. The patterns' arithmetic
//! is mirrored in [`super::pattern`].
//!
//! The functions here that mirror the shader ([`lattice`], [`value_noise`], [`blend_edge`]) are the shader's own
//! arithmetic (an integer hash, so the two agree to rounding), tested here.

use super::Paint;
use bevy::prelude::*;
use bevy::render::render_resource::ShaderType;
use serde::Deserialize;
use std::collections::BTreeMap;
use std::sync::{Arc, RwLock};

/// `surface_look.ron` `blend`: where two ground paints meet.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct BlendData {
    /// How far a skirt runs past the border (m).
    pub width_m: f32,
    /// The edge noise: the size of its big lobes and of its small breaks (m).
    pub lobe_m: f32,
    pub break_m: f32,
    /// The breaks' share of the noise (0..1).
    pub break_share: f32,
    /// How much of the skirt's width the edge wanders over (1: mostly the middle half; 2: most of it).
    pub gain: f32,
    /// The swell: a slow noise `swell_m` metres across that carries the edge in and out over the band, so a border
    /// along one straight line of triangles does not read as a ribbon along a ruler; and its share of the noise.
    pub swell_m: f32,
    pub swell_share: f32,
    /// A width for a pair of paints in place of `width_m` (grass runs further over sand than over a path).
    #[serde(default)]
    pub pairs: Vec<PairWidth>,
}

/// `surface_look.ron` `blend.pairs`: how far `over`'s skirt runs over `under`'s ground (m). Paints by their names
/// ([`paint_name`]).
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct PairWidth {
    pub over: String,
    pub under: String,
    pub width_m: f32,
}

impl BlendData {
    /// The shader's `surface.blend`: x: lobe size (m), y: break size (m), z: the breaks' share, w: gain.
    pub fn uniform(&self) -> Vec4 {
        Vec4::new(
            self.lobe_m.max(0.02),
            self.break_m.max(0.01),
            self.break_share.clamp(0.0, 1.0),
            self.gain.clamp(0.1, 4.0),
        )
    }

    /// The shader's `surface.swell`: x: the swell's size (m), y: its share of the noise.
    pub fn swell(&self) -> Vec4 {
        Vec4::new(self.swell_m.max(0.1), self.swell_share.clamp(0.0, 1.0), 0.0, 0.0)
    }

    /// How far `over`'s skirt runs over `under`'s ground (m): the pair's width if `pairs` names it, else `width_m`.
    /// What a map gives [`super::mesh::ArtMesh::blend_ground_by`].
    pub fn width(&self, over: Paint, under: Paint) -> f32 {
        let (o, u) = (paint_name(over), paint_name(under));
        self.pairs.iter().find(|p| p.over == o && p.under == u).map_or(self.width_m, |p| p.width_m)
    }
}

/// What a surface is, for its pattern. The first seven are ground (seen from above, or from the side on steep
/// ground); the last four are built surfaces (drawn along the wall and up it).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Deserialize)]
pub enum Kind {
    /// Stroke tufts and mottling.
    Grass,
    /// Speckle, clods and a few pale stones.
    Dirt,
    /// Pebble dots.
    Gravel,
    /// Ripples across the wind, in patches.
    Sand,
    /// Soft drift light and shade, slightly darker hollows, wind streaks.
    Snow,
    /// Strata by world height, and cracks.
    Rock,
    /// Concrete and asphalt underfoot: a faint grain only.
    Hard,
    /// Walls and panels: long brush strokes.
    Strokes,
    /// Boards: seams, a tone per board, grain along it.
    Boards,
    /// Concrete walls and decks: specks and faint streaks.
    Grain,
    /// Roofs: courses of sheets.
    Roof,
}

impl Kind {
    pub const ALL: [Kind; 11] = [
        Kind::Grass,
        Kind::Dirt,
        Kind::Gravel,
        Kind::Sand,
        Kind::Snow,
        Kind::Rock,
        Kind::Hard,
        Kind::Strokes,
        Kind::Boards,
        Kind::Grain,
        Kind::Roof,
    ];

    /// The kind's id in the uniform (`kind.x`; 0: none), as cel.wgsl and [`super::pattern`] name them.
    pub fn id(self) -> f32 {
        use super::pattern as p;
        match self {
            Kind::Grass => p::GRASS,
            Kind::Dirt => p::DIRT,
            Kind::Gravel => p::GRAVEL,
            Kind::Sand => p::SAND,
            Kind::Snow => p::SNOW,
            Kind::Rock => p::ROCK,
            Kind::Hard => p::HARD,
            Kind::Strokes => p::STROKES,
            Kind::Boards => p::BOARDS,
            Kind::Grain => p::GRAIN,
            Kind::Roof => p::ROOF,
        }
    }

    pub fn is_ground(self) -> bool {
        self.id() < super::pattern::STROKES
    }
}

/// `surface_look.ron` `kinds`: one kind's pattern. Tones are in stops (1 stop: twice as bright; -0.15 is a tenth
/// darker), before the look's strength.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
pub struct KindData {
    /// The fine marks' size (m): a tuft, a pebble's cell, a ripple's spacing, a stratum's thickness, a board's width.
    pub scale_m: f32,
    /// The tone of the first marks (the darker ones: tufts, specks, troughs, hollows, seams) and of the second
    /// (the lighter ones: tips, pale stones, crests, streaks; for rock, boards and roofs the step between two beds',
    /// boards' or sheets' tones).
    pub fine: f32,
    pub second: f32,
    /// How many marks there are (0..1).
    pub density: f32,
    /// The broad variation: its patches' size (m), the tone of one step, how many steps (2 or 3), and how much
    /// longer than wide a patch is along the wind (1: round).
    pub broad_m: f32,
    pub broad: f32,
    pub broad_steps: u8,
    pub stretch: f32,
    /// The fine marks fade out between these distances from the eye (m)...
    pub fade_m: (f32, f32),
    /// ...and where one pixel covers this share of `scale_m` (a bird's-eye view stays clean, nothing shimmers).
    pub pixel_fade: f32,
    /// The broad variation is gone at this distance (m).
    pub broad_fade_m: f32,
    /// The darker tones' tint (snow's hollows a little blue).
    pub shade: (f32, f32, f32),
}

/// Which way a built surface's grain runs: along the wall (level) or up it. On a flat top: along the wind's line
/// or across it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Deserialize)]
pub enum GrainDir {
    #[default]
    Along,
    Up,
}

/// `surface_look.ron` `paints`: one paint's look.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
pub struct PaintLook {
    pub kind: Kind,
    /// This paint's share of the kind's tones (1: all of it).
    #[serde(default = "one")]
    pub amount: f32,
    #[serde(default)]
    pub grain: GrainDir,
    /// What grows or lies on this paint's ground near the camera (the game's `ground_cover`): none if left out.
    #[serde(default)]
    pub cover: Option<Cover>,
}

/// The 3D ground cover a ground paint gets near the camera (DIRECTION_LOG 73; the game's `ground_cover` module
/// builds and draws it: art only, low, no collision).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Deserialize)]
pub enum Cover {
    /// Grass blades in clumps.
    Grass,
    /// Grass with a few flowers.
    Meadow,
    /// Sparse dry tufts and a few stones (sand, earth).
    Dry,
    /// Small stones (gravel).
    Stones,
}

impl Cover {
    pub const ALL: [Cover; 4] = [Cover::Grass, Cover::Meadow, Cover::Dry, Cover::Stones];

    /// The cover's id in the surface uniform (`swell.z`; 0: none).
    pub fn id(self) -> f32 {
        match self {
            Cover::Grass => 1.0,
            Cover::Meadow => 2.0,
            Cover::Dry => 3.0,
            Cover::Stones => 4.0,
        }
    }

    pub fn from_id(id: f32) -> Option<Cover> {
        Cover::ALL.into_iter().find(|c| (c.id() - id).abs() < 0.5)
    }
}

/// `surface_look.ron` `cover.kinds`: one kind of cover.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
pub struct CoverKind {
    /// Items (a clump, a stone, a flower) per square metre.
    pub per_m2: f32,
    /// The share of the items that are stones, and that are flowers; the rest are clumps of blades.
    pub stones: f32,
    pub flowers: f32,
    /// Blades in a clump, and a clump's radius (m).
    pub blades: u8,
    pub spread_m: f32,
    /// A blade's height (m), from and to.
    pub height_m: (f32, f32),
    /// The blades' colour: the ground paint's times this.
    pub tint: (f32, f32, f32),
    /// Tall grass (DIRECTION_LOG 77): the share of the clumps that are tufts of long blades, a tuft's blades and
    /// their height (m, from and to). Tufts stand where the grass is long ([`CoverData::patch_m`]).
    #[serde(default)]
    pub tufts: f32,
    #[serde(default)]
    pub tuft_blades: u8,
    #[serde(default)]
    pub tuft_height_m: (f32, f32),
    /// Weeds: the share of the items that are a stalk with broad leaves (some with a head in a flower's colour), and
    /// their height (m, from and to).
    #[serde(default)]
    pub weeds: f32,
    #[serde(default)]
    pub weed_height_m: (f32, f32),
}

impl CoverKind {
    /// The tallest thing this kind grows (m).
    pub fn tallest_m(&self) -> f32 {
        let tuft = if self.tufts > 0.0 { self.tuft_height_m.1 } else { 0.0 };
        let weed = if self.weeds > 0.0 { self.weed_height_m.1 } else { 0.0 };
        self.height_m.1.max(tuft).max(weed)
    }
}

/// `surface_look.ron` `cover`: the 3D ground cover near the camera.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct CoverData {
    pub enabled: bool,
    /// The ground is covered cell by cell (m), the cells within `range_m` of the camera.
    pub cell_m: f32,
    pub range_m: f32,
    /// Each item shrinks into the ground at a distance of its own between these two (m), over `shrink_m`: the
    /// cover thins out and is gone at the second.
    pub fade_m: (f32, f32),
    pub shrink_m: f32,
    /// Cells built in one frame at most (all of them after a jump of the camera).
    pub builds_per_frame: u32,
    /// The least a ground triangle's normal points up for cover to stand on it.
    pub min_up: f32,
    /// Cover does not grow where another up-facing face lies over the ground within this height (m): a road painted
    /// on the grass, a slab, a pallet.
    pub clear_m: f32,
    /// The wind: how far a blade's tip sways (m), how fast (rad/s), and the length of a gust's wave (m).
    pub sway_m: f32,
    pub sway_speed: f32,
    pub wave_m: f32,
    /// A blade's width at its root (m), how far its tip leans out (share of its height), and the three tones blades
    /// come in (stops against the ground's colour).
    pub blade_width_m: f32,
    pub lean: f32,
    pub tones: (f32, f32, f32),
    /// A stone's size (m), from and to, its colour, and how much of the ground's colour it keeps (0..1).
    pub stone_m: (f32, f32),
    pub stone: (f32, f32, f32),
    pub stone_ground: f32,
    /// A flower head's size (m) and the colours flowers come in.
    pub flower_m: f32,
    pub flower_colours: Vec<(f32, f32, f32)>,
    /// The grass is long in patches and short between them (DIRECTION_LOG 77): a patch's size (m) and how high a
    /// blade stands in the shortest grass (a share of its height in the longest). Tufts and weeds stand in the long.
    #[serde(default = "default_patch_m")]
    pub patch_m: f32,
    #[serde(default = "default_patch_low")]
    pub patch_low: f32,
    pub kinds: BTreeMap<Cover, CoverKind>,
}

fn default_patch_m() -> f32 {
    7.0
}

fn default_patch_low() -> f32 {
    1.0
}

/// The tallest any cover may stand (m): under half a crouched player (movement.ron's crouched capsule is 1.25 m), so
/// tall grass and weeds hide nobody (DIRECTION_LOG 77; the tests hold `surface_look.ron` to it).
pub const COVER_TALLEST_M: f32 = 0.6;

impl CoverData {
    /// How long the grass is at a place (world x, z): 0 in the shortest patches, 1 in the longest.
    pub fn long_at(&self, x: f32, z: f32) -> f32 {
        let m = self.patch_m.max(0.5);
        let n = value_noise(Vec3::new(x / m, 3.7, z / m)) * 0.65
            + value_noise(Vec3::new(x / m * 2.3, 9.1, z / m * 2.3)) * 0.35;
        let k = ((n - 0.3) / 0.4).clamp(0.0, 1.0);
        k * k * (3.0 - 2.0 * k)
    }

    /// The tallest any cover stands (m).
    pub fn tallest_m(&self) -> f32 {
        self.kinds.values().map(|k| k.tallest_m().max(k.height_m.0)).fold(0.0, f32::max).max(self.stone_m.1 * 0.5)
    }
}

fn one() -> f32 {
    1.0
}

/// How strong the patterns are: the user picks from a comparison sheet (DIRECTION_LOG 75).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Deserialize)]
pub enum Strength {
    Off,
    Subtle,
    Strong,
}

impl Strength {
    /// As a capture job's `surface_look` state names it.
    pub fn named(name: &str) -> Option<Self> {
        match name {
            "off" => Some(Strength::Off),
            "subtle" => Some(Strength::Subtle),
            "strong" => Some(Strength::Strong),
            _ => None,
        }
    }
}

/// `surface_look.ron` `levels`: what each [`Strength`] multiplies every tone by.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
pub struct Levels {
    pub off: f32,
    pub subtle: f32,
    pub strong: f32,
}

/// `game/assets/data/surface_look.ron`.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct SurfaceLook {
    pub strength: Strength,
    pub levels: Levels,
    /// The compass bearing the wind comes from (0 north, 90 east), where a map does not say: snow's streaks and
    /// drifts run along it, sand's ripples lie across it.
    pub wind_from_deg: f32,
    pub blend: BlendData,
    pub cover: CoverData,
    pub kinds: BTreeMap<Kind, KindData>,
    /// Paint name (the enum's, or a map's own paint's `name`) to its look. Paints not named stay flat.
    pub paints: BTreeMap<String, PaintLook>,
}

/// A paint's name in the `paints` table: the enum's (`Grass`, `Box(3)`), or a map's own paint's `name`.
pub fn paint_name(paint: Paint) -> String {
    match paint {
        Paint::Own(d) => d.name.to_string(),
        p => format!("{p:?}"),
    }
}

const LOOK_RON: &str = include_str!("../../../../assets/data/surface_look.ron");

/// The data in use: read on first use, and again by [`SurfaceLook::reload`].
static CURRENT: RwLock<Option<Arc<SurfaceLook>>> = RwLock::new(None);

impl SurfaceLook {
    pub fn embedded() -> Self {
        ron::from_str(LOOK_RON).expect("game/assets/data/surface_look.ron is valid")
    }

    /// From the data folder (tunable without a rebuild), else the built-in copy.
    pub fn load() -> Self {
        let path = crate::config::assets_root().join("data").join("surface_look.ron");
        match std::fs::read_to_string(&path).map(|t| ron::from_str(&t)) {
            Ok(Ok(d)) => d,
            Ok(Err(e)) => {
                error!("{} is invalid ({e}); using the built-in copy", path.display());
                Self::embedded()
            }
            Err(_) => Self::embedded(),
        }
    }

    /// The data in use (read from the data folder the first time).
    pub fn current() -> Arc<SurfaceLook> {
        if let Some(d) = CURRENT.read().unwrap_or_else(|e| e.into_inner()).as_ref() {
            return d.clone();
        }
        Self::reload()
    }

    /// Reads the data folder's file again: materials made from now on take the new numbers.
    pub fn reload() -> Arc<SurfaceLook> {
        let d = Arc::new(Self::load());
        *CURRENT.write().unwrap_or_else(|e| e.into_inner()) = Some(d.clone());
        d
    }

    /// What `strength` multiplies every tone by.
    pub fn level(&self, strength: Strength) -> f32 {
        match strength {
            Strength::Off => self.levels.off,
            Strength::Subtle => self.levels.subtle,
            Strength::Strong => self.levels.strong,
        }
        .clamp(0.0, 4.0)
    }

    /// The look of `paint`, if the table names it and its kind has numbers.
    pub fn of(&self, paint: Paint) -> Option<(PaintLook, KindData)> {
        let look = *self.paints.get(&paint_name(paint))?;
        Some((look, *self.kinds.get(&look.kind)?))
    }

    /// The way the wind blows, as a unit vector in Bevy's ground plane (x east, z south).
    pub fn wind_dir(&self) -> Vec2 {
        wind_dir(self.wind_from_deg)
    }

    /// The uniform of `paint` at `level` (a [`Self::level`]).
    pub fn uniform_at(&self, paint: Paint, level: f32) -> SurfaceUniform {
        let (blend, mut swell) = (self.blend.uniform(), self.blend.swell());
        let Some((look, k)) = self.of(paint) else { return SurfaceUniform { blend, swell, ..default() } };
        swell.z = look.cover.map_or(0.0, Cover::id);
        let amount = look.amount.clamp(0.0, 4.0);
        let dir = self.wind_dir();
        SurfaceUniform {
            blend,
            swell,
            kind: Vec4::new(look.kind.id(), level, dir.x, dir.y),
            fine: Vec4::new(k.scale_m.max(0.01), k.fine * amount, k.second * amount, k.density.clamp(0.0, 1.0)),
            broad: Vec4::new(
                k.broad_m.max(0.1),
                k.broad * amount,
                if k.broad_steps >= 3 { 3.0 } else { 2.0 },
                k.stretch.clamp(0.25, 16.0),
            ),
            fade: Vec4::new(
                k.fade_m.0.max(0.0),
                k.fade_m.1.max(k.fade_m.0 + 0.1),
                k.broad_fade_m.max(1.0),
                k.pixel_fade.clamp(0.05, 4.0),
            ),
            shade: Vec4::new(k.shade.0, k.shade.1, k.shade.2, if look.grain == GrainDir::Up { 1.0 } else { 0.0 }),
        }
    }
}

/// The shader's `Surface` uniform (binding 101 of the cel material; see cel.wgsl). All zero: nothing but the paint's
/// flat colour, and no blend cut.
#[derive(Clone, Copy, Debug, Default, PartialEq, ShaderType, Reflect)]
pub struct SurfaceUniform {
    /// The blend edge's noise ([`BlendData::uniform`]); x = 0: a mesh's vertex colours cut nothing.
    pub blend: Vec4,
    /// x: the pattern's kind ([`Kind::id`]; 0: none, the flat colour), y: the strength every tone is multiplied by
    /// (0: off), z, w: the way the wind blows (a unit vector in Bevy's x, z).
    pub kind: Vec4,
    /// x: the fine marks' size (m), y: the first marks' tone (stops), z: the second marks' tone, w: how many (0..1).
    pub fine: Vec4,
    /// The broad variation. x: its patches' size (m), y: one step's tone (stops), z: steps (2 or 3), w: stretch
    /// along the wind.
    pub broad: Vec4,
    /// x, y: the fine marks fade out between these distances (m), z: the broad variation is gone at this distance,
    /// w: the fine marks are gone where a pixel covers this share of their size.
    pub fade: Vec4,
    /// rgb: the darker tones' tint, w: 1 = a built surface's grain runs up the wall (0: along it).
    pub shade: Vec4,
    /// The blend edge's swell ([`BlendData::swell`]: x: its size (m), y: its share); z: the paint's ground cover
    /// ([`Cover::id`]; the shader does not read it, the game's `ground_cover` does).
    pub swell: Vec4,
}

/// The way a wind from the compass bearing `from_deg` (0 north, 90 east) blows, as a unit vector in Bevy's ground
/// plane (x east, z south).
pub fn wind_dir(from_deg: f32) -> Vec2 {
    let from = from_deg.to_radians();
    // it comes from (sin, cos) in the design frame (x east, y north) and blows the other way; Bevy's z is -y
    Vec2::new(-from.sin(), from.cos())
}

impl SurfaceUniform {
    /// The same on a map whose wind comes from `from_deg` (a compass bearing; the data's `wind_from_deg` is for
    /// maps that do not say): its snow's streaks and its sand's ripples follow the map's own wind.
    pub fn in_wind(mut self, from_deg: f32) -> Self {
        let dir = wind_dir(from_deg);
        (self.kind.z, self.kind.w) = (dir.x, dir.y);
        self
    }
}

/// What the cel material of `paint` is told about its surface: its pattern from the table, at the data's strength
/// (or the one a capture job asked for, [`set_strength`]).
pub fn uniform(paint: Paint) -> SurfaceUniform {
    let look = SurfaceLook::current();
    look.uniform_at(paint, level_in_use(&look))
}

/// A thing's that takes no pattern (a mover, a prop on its own): the blend edge's numbers only.
pub fn flat() -> SurfaceUniform {
    let look = SurfaceLook::current();
    SurfaceUniform { blend: look.blend.uniform(), swell: look.blend.swell(), ..default() }
}

/// A strength in place of the data's (`None`: the data's again): a capture job's `surface_look` state. Materials made
/// from now on take it; [`apply_strength`] puts it on the ones there are.
static STRENGTH: RwLock<Option<Strength>> = RwLock::new(None);

pub fn set_strength(strength: Option<Strength>) {
    *STRENGTH.write().unwrap_or_else(|e| e.into_inner()) = strength;
}

/// The level every tone is multiplied by right now.
pub fn level_in_use(look: &SurfaceLook) -> f32 {
    let asked = *STRENGTH.read().unwrap_or_else(|e| e.into_inner());
    look.level(asked.unwrap_or(look.strength))
}

/// Puts the level in use on every cel material with a pattern that has another (cheap when none has).
pub fn apply_strength(materials: &mut Assets<super::CelMaterial>) {
    let level = level_in_use(&SurfaceLook::current());
    let stale: Vec<_> = materials
        .iter()
        .filter(|(_, m)| m.extension.surface.kind.x > 0.0 && m.extension.surface.kind.y != level)
        .map(|(id, _)| id)
        .collect();
    for id in stale {
        if let Some(mut m) = materials.get_mut(id) {
            m.extension.surface.kind.y = level;
        }
    }
}

/// Capture mode's states for every map (design/systems/CAPTURE_MODE.md): `surface_look = off | subtle | strong`
/// shows the patterns at that strength in a shot (without it: the data's).
pub fn capture_states() -> crate::capture::states::MapStates {
    use crate::capture::states::{EVERY_MAP, MapStates, StateKey};
    MapStates {
        map: EVERY_MAP,
        keys: &[StateKey {
            key: "surface_look",
            values: &["off", "subtle", "strong"],
            about: "the ground's and big surfaces' patterns: off, subtle or strong (default: surface_look.ron's)",
        }],
        apply: |world, state| {
            set_strength(state.get("surface_look").and_then(Strength::named));
            if let Some(mut materials) = world.get_resource_mut::<Assets<super::CelMaterial>>() {
                // only a material that changes is marked changed (`apply_strength` writes through `get_mut`)
                apply_strength(materials.bypass_change_detection());
            }
        },
    }
}

// ---------------------------------------------------------------------------------------------- the shader's mirrors

/// A 0..1 value on an integer lattice point (cel.wgsl `lattice`): an integer hash, so the shader and this agree.
pub fn lattice(i: IVec3) -> f32 {
    let (x, y, z) = (i.x as u32, i.y as u32, i.z as u32);
    let mut h = x.wrapping_mul(0x8da6_b343) ^ y.wrapping_mul(0xd816_3841) ^ z.wrapping_mul(0xcb1a_b31f);
    h ^= h >> 16;
    h = h.wrapping_mul(0x7feb_352d);
    h ^= h >> 15;
    h = h.wrapping_mul(0x846c_a68b);
    h ^= h >> 16;
    (h & 0x00ff_ffff) as f32 / 16_777_216.0
}

/// Value noise over the lattice, 0..1, smooth (cel.wgsl `value_noise`): one lobe per unit.
pub fn value_noise(p: Vec3) -> f32 {
    let i = p.floor();
    let f = p - i;
    let u = f * f * (Vec3::splat(3.0) - 2.0 * f);
    let i = i.as_ivec3();
    let at = |x: i32, y: i32, z: i32| lattice(i + IVec3::new(x, y, z));
    let lerp = |a: f32, b: f32, t: f32| a + (b - a) * t;
    let x00 = lerp(at(0, 0, 0), at(1, 0, 0), u.x);
    let x10 = lerp(at(0, 1, 0), at(1, 1, 0), u.x);
    let x01 = lerp(at(0, 0, 1), at(1, 0, 1), u.x);
    let x11 = lerp(at(0, 1, 1), at(1, 1, 1), u.x);
    lerp(lerp(x00, x10, u.y), lerp(x01, x11, u.y), u.z)
}

/// The weight under which a skirt pixel at `world` (Bevy frame, metres) is dropped (cel.wgsl `blend_edge`), for the
/// uniform's `blend` and `swell`: big lobes with smaller breaks on a slow swell, kept between 0.03 and 0.97 (bent
/// toward them, not clamped: a clamp would draw the band's own straight edge) so a weight of 1 always stays and a
/// weight of 0 always goes.
pub fn blend_edge(world: Vec3, blend: Vec4, swell: Vec4) -> f32 {
    let a = value_noise(world / blend.x);
    let b = value_noise(world / blend.y + Vec3::new(19.7, 7.3, 31.1));
    let c = value_noise(world / swell.x + Vec3::new(5.3, 41.9, 11.7));
    let n = a + (b - a) * blend.z;
    let n = n + (c - n) * swell.y;
    let t = (n - 0.5) * blend.w * 2.0;
    0.5 + 0.47 * t / (1.0 + t * t).sqrt()
}

/// Whether a skirt pixel of weight `w` at `world` (Bevy frame) is drawn (cel.wgsl `blend_drops`, turned round).
pub fn blend_keeps(w: f32, world: Vec3, blend: Vec4, swell: Vec4) -> bool {
    w >= 0.03 && w >= blend_edge(world, blend, swell)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_data_loads_and_the_blend_is_a_narrow_skirt() {
        let d = SurfaceLook::embedded();
        assert!((0.5..=1.0).contains(&d.blend.width_m), "{:?}", d.blend);
        assert!(d.blend.swell_m > 2.0 * d.blend.lobe_m && (0.0..=0.8).contains(&d.blend.swell_share), "{:?}", d.blend);
        // a pair's own width: wider than the default, a few metres at most, and of paints there are
        let names = paint_names();
        for p in &d.blend.pairs {
            assert!((0.3..=4.0).contains(&p.width_m), "{p:?}");
            assert!(names.contains(&p.over) && names.contains(&p.under) && p.over != p.under, "{p:?}");
        }
        assert_eq!(d.blend.width(Paint::Grass, Paint::Asphalt), d.blend.width_m);
        assert!(d.blend.width(Paint::Grass, Paint::Sand) > d.blend.width_m, "grass runs further over sand");
        assert!(d.blend.lobe_m > d.blend.break_m && d.blend.break_m > 0.05, "{:?}", d.blend);
        let u = uniform(Paint::Grass);
        assert!(u.blend.x > 0.0, "every paint's material can cut a skirt");
        assert_eq!(SurfaceUniform::default().blend, Vec4::ZERO, "the default cuts nothing");
    }

    /// The names of the `Paint` enum's variants, from its source.
    fn paint_names() -> Vec<String> {
        let src = include_str!("mod.rs").replace(
            "
", "
",
        );
        let from = src.find("pub enum Paint {").expect("the Paint enum");
        let body = &src[from..from
            + src[from..]
                .find(
                    "
}",
                )
                .expect("its end")];
        body.lines()
            .skip(1)
            .filter_map(|l| l.strip_prefix("    "))
            .filter(|l| l.starts_with(|c: char| c.is_ascii_uppercase()))
            .map(|l| l.chars().take_while(|c| c.is_alphanumeric()).collect())
            .collect()
    }

    /// The table: every kind has its numbers, every paint it names exists (an enum paint by its name, a map's own
    /// paint as `map.paint`), the numbers stay a cel look (the darkest or lightest a mark can be, the broad step
    /// under it included, is within 0.6 stops of the paint at Subtle and within a stop at the
    /// strongest: never a second colour), the default is Strong (the user's pick from the comparison sheet, DIRECTION_LOG 77), and the things the user
    /// named are in: grass, snow, rock, sand, a board fence, concrete.
    #[test]
    fn the_table_names_real_paints_and_gentle_tones() {
        let d = SurfaceLook::embedded();
        assert_eq!(d.level(Strength::Off), 0.0);
        assert!(d.level(Strength::Subtle) > 0.0 && d.level(Strength::Strong) > d.level(Strength::Subtle));
        assert_eq!(d.strength, Strength::Strong);
        for kind in Kind::ALL {
            let k = d.kinds.get(&kind).unwrap_or_else(|| panic!("{kind:?} has no numbers"));
            assert!(k.scale_m > 0.02 && k.scale_m < 2.0, "{kind:?}");
            assert!((5.0..=20.0).contains(&k.broad_m), "{kind:?}: the broad variation is across 5-20 m");
            assert!(k.broad_steps == 2 || k.broad_steps == 3, "{kind:?}");
            // a pixel is in a darker mark or a lighter one, never both, over one broad step
            let most = k.fine.abs().max(k.second.abs()) + k.broad.abs();
            let (subtle, strongest) = (most * d.level(Strength::Subtle), most * d.level(Strength::Strong));
            assert!(subtle < 0.6 && strongest < 1.0, "{kind:?}: {subtle} stops at subtle, {strongest} at most");
            assert!(k.fade_m.0 < k.fade_m.1 && k.fade_m.1 <= k.broad_fade_m, "{kind:?}");
        }
        let names = paint_names();
        assert!(names.len() > 100 && names.contains(&"Grass".to_string()), "{names:?}");
        for (name, look) in &d.paints {
            let own = name.split_once('.').is_some_and(|(map, paint)| !map.is_empty() && !paint.is_empty());
            let base = name.split('(').next().unwrap();
            assert!(own || names.iter().any(|n| n == base), "surface_look.ron names {name}, which is no paint");
            assert!(d.kinds.contains_key(&look.kind) && look.amount > 0.0 && look.amount <= 2.0, "{name}");
        }
        for (paint, kind) in [
            (Paint::Grass, Kind::Grass),
            (Paint::Snow, Kind::Snow),
            (Paint::Rock, Kind::Rock),
            (Paint::Sand, Kind::Sand),
            (Paint::WoodDark, Kind::Boards),
            (Paint::Concrete, Kind::Grain),
        ] {
            // (not `uniform`: another test sets the strength in use meanwhile)
            let u = d.uniform_at(paint, d.level(Strength::Subtle));
            assert_eq!(u.kind.x, kind.id(), "{paint:?}");
            assert!(u.kind.y > 0.0 && (Vec2::new(u.kind.z, u.kind.w).length() - 1.0).abs() < 1e-4);
        }
        // props, vehicles, weapons and characters stay flat: their paints are out, and a mover's material is flat
        for paint in [Paint::Steel, Paint::SteelDark, Paint::Rubber, Paint::HullBlue] {
            assert_eq!(d.uniform_at(paint, 1.0).kind, Vec4::ZERO, "{paint:?}");
        }
        assert_eq!(flat().kind, Vec4::ZERO);
        // the wind: from the west it blows east; from the north it blows south (Bevy's +z)
        assert!((wind_dir(270.0) - Vec2::X).length() < 1e-5 && (wind_dir(0.0) - Vec2::Y).length() < 1e-5);
        let snow = d.uniform_at(Paint::Snow, 1.0).in_wind(180.0);
        assert!((Vec2::new(snow.kind.z, snow.kind.w) - Vec2::NEG_Y).length() < 1e-5 && snow.kind.x == Kind::Snow.id());
        assert_eq!(flat().blend, uniform(Paint::Grass).blend);
        // the kinds' ids are 1..=11 in order, the ground kinds first
        for (i, kind) in Kind::ALL.iter().enumerate() {
            assert_eq!(kind.id(), i as f32 + 1.0);
            assert_eq!(kind.is_ground(), i < 7);
        }
    }

    /// The ground cover's numbers: low (it must not hide a player: blades 0.35 m at most, tall grass and weeds
    /// [`COVER_TALLEST_M`]), gone by about 50 m, built a
    /// little further than it shows, every kind there, and only ground paints carry it.
    #[test]
    fn the_cover_is_low_near_and_on_ground_paints_only() {
        let d = SurfaceLook::embedded();
        let c = &d.cover;
        assert!(c.tallest_m() <= COVER_TALLEST_M, "{} m tall", c.tallest_m());
        assert!(c.patch_m >= 2.0 && (0.2..=1.0).contains(&c.patch_low));
        assert!((40.0..=60.0).contains(&c.fade_m.1) && c.fade_m.0 < c.fade_m.1 && c.range_m >= c.fade_m.1);
        assert!((4.0..=16.0).contains(&c.cell_m) && c.builds_per_frame >= 1 && (0.6..1.0).contains(&c.min_up));
        assert!(c.clear_m >= c.tallest_m(), "cover grows through what lies {} m over the ground", c.clear_m);
        for kind in Cover::ALL {
            let k = c.kinds.get(&kind).unwrap_or_else(|| panic!("{kind:?} has no numbers"));
            assert!(k.per_m2 > 0.0 && k.per_m2 <= 12.0 && k.stones + k.flowers + k.weeds <= 1.0, "{kind:?}");
            assert!(k.height_m.0 >= 0.1 && k.height_m.0 <= k.height_m.1 && k.height_m.1 <= 0.35, "{kind:?}");
            // tall grass and weeds are the few, and taller than the blades they stand in
            assert!(k.tufts <= 0.2 && k.weeds <= 0.1, "{kind:?}");
            assert!(k.tufts == 0.0 || (k.tuft_blades >= 2 && k.tuft_height_m.0 >= k.height_m.1), "{kind:?}");
            assert!(k.weeds == 0.0 || k.weed_height_m.0 <= k.weed_height_m.1, "{kind:?}");
            assert_eq!(Cover::from_id(kind.id()), Some(kind));
        }
        assert_eq!(Cover::from_id(0.0), None);
        assert!(!c.flower_colours.is_empty());
        let mut covered = 0;
        for (name, look) in &d.paints {
            if look.cover.is_some() {
                covered += 1;
                assert!(look.kind.is_ground(), "{name}: cover on a built surface");
            }
        }
        assert!(covered >= 4);
        assert_eq!(d.uniform_at(Paint::Grass, 0.0).swell.z, Cover::Grass.id(), "cover does not wait for the patterns");
        assert_eq!(d.uniform_at(Paint::Asphalt, 1.0).swell.z, 0.0);
        assert_eq!(flat().swell.z, 0.0, "nothing grows on a mover");
    }

    /// The strength a capture job asks for is the one materials are made with and the one put on the ones there are.
    #[test]
    fn a_capture_state_sets_the_strength() {
        let d = SurfaceLook::embedded();
        let mut materials = Assets::<crate::harbour::CelMaterial>::default();
        let cel = crate::harbour::CelUniform::default();
        let grass = materials.add(crate::harbour::material(Paint::Grass, cel));
        let steel = materials.add(crate::harbour::material(Paint::Steel, cel));
        for (state, strength) in [("strong", Strength::Strong), ("off", Strength::Off), ("subtle", Strength::Subtle)] {
            set_strength(Strength::named(state));
            apply_strength(&mut materials);
            assert_eq!(materials.get(&grass).unwrap().extension.surface.kind.y, d.level(strength), "{state}");
            assert_eq!(materials.get(&steel).unwrap().extension.surface.kind, Vec4::ZERO);
            assert_eq!(uniform(Paint::Snow).kind.y, d.level(strength));
        }
        set_strength(None);
        apply_strength(&mut materials);
        assert_eq!(materials.get(&grass).unwrap().extension.surface.kind.y, d.level(d.strength));
        assert_eq!(Strength::named("loud"), None);
        let states = capture_states();
        assert_eq!((states.map, states.keys[0].key), (crate::capture::states::EVERY_MAP, "surface_look"));
    }

    #[test]
    fn the_noise_is_steady_smooth_and_spread() {
        assert_eq!(lattice(IVec3::new(3, -4, 5)), lattice(IVec3::new(3, -4, 5)));
        assert_ne!(lattice(IVec3::new(3, -4, 5)), lattice(IVec3::new(3, -4, 6)));
        // on a lattice point the noise is that point's value
        let p = IVec3::new(-7, 2, 11);
        assert!((value_noise(p.as_vec3()) - lattice(p)).abs() < 1e-6);
        // smooth: a millimetre's step moves it by little, also across a cell's border and through zero
        let (mut lo, mut hi, mut sum) = (1.0f32, 0.0f32, 0.0f32);
        let n = 4000;
        for k in 0..n {
            let p = Vec3::new(k as f32 * 0.137 - 200.0, (k % 37) as f32 * 0.41 - 3.0, k as f32 * 0.071 - 150.0);
            let v = value_noise(p);
            assert!((0.0..=1.0).contains(&v));
            assert!((value_noise(p + Vec3::splat(0.001)) - v).abs() < 0.01, "a jump at {p}");
            lo = lo.min(v);
            hi = hi.max(v);
            sum += v;
        }
        assert!(lo < 0.15 && hi > 0.85, "{lo}..{hi}");
        assert!((sum / n as f32 - 0.5).abs() < 0.03, "mean {}", sum / n as f32);
    }

    /// The blend edge: the border (weight 1) is never cut and the outer edge (weight 0) always is; in between about
    /// half stays, in runs (lobes), not as single-pixel dither; and it is the same wherever the camera is (a function
    /// of the place alone).
    #[test]
    fn the_blend_edge_is_broken_hard_and_fixed_in_the_world() {
        let (blend, swell) = (SurfaceLook::embedded().blend.uniform(), SurfaceLook::embedded().blend.swell());
        let (mut kept, mut flips, n) = (0, 0, 20_000);
        let mut last = false;
        for k in 0..n {
            // along a border, a centimetre a step, in the skirt's middle
            let p = Vec3::new(k as f32 * 0.01 - 60.0, 3.2, 41.5);
            assert!(blend_keeps(1.0, p, blend, swell) && !blend_keeps(0.0, p, blend, swell));
            assert!(
                blend_keeps(crate::harbour::mesh::SKIRT_FULL, p, blend, swell) && !blend_keeps(-3.0, p, blend, swell)
            );
            let e = blend_edge(p, blend, swell);
            assert!((0.03..=0.97).contains(&e));
            let keep = blend_keeps(0.5, p, blend, swell);
            kept += keep as u32;
            flips += (k > 0 && keep != last) as u32;
            last = keep;
        }
        let share = kept as f32 / n as f32;
        assert!((0.35..=0.65).contains(&share), "{share} of the skirt's middle is kept");
        // 200 m of border: the edge crosses the middle some hundreds of times (lobes of decimetres), not thousands
        assert!((60..1500).contains(&flips), "{flips} crossings in 200 m");
        // the edge wanders over most of the width: some places keep a weight of 0.2, some drop one of 0.8
        let far = (0..n).filter(|&k| blend_keeps(0.2, Vec3::new(k as f32 * 0.01, 0.0, 7.0), blend, swell)).count();
        let near = (0..n).filter(|&k| !blend_keeps(0.8, Vec3::new(k as f32 * 0.01, 0.0, 7.0), blend, swell)).count();
        assert!(far > 0 && near > 0 && far < n as usize / 3 && near < n as usize / 3, "{far} {near}");
        // the swell: averaged over a metre (the lobes and breaks out), the edge still moves from place to place
        let mean = |x0: f32| {
            (0..100).map(|k| blend_edge(Vec3::new(x0 + k as f32 * 0.01, 0.0, 7.0), blend, swell)).sum::<f32>() / 100.0
        };
        let means: Vec<f32> = (0..60).map(|i| mean(i as f32 * 3.0)).collect();
        let (lo, hi) = means.iter().fold((1.0f32, 0.0f32), |(lo, hi), &m| (lo.min(m), hi.max(m)));
        assert!(hi - lo > 0.25, "the edge's metre-mean runs from {lo} to {hi} along 180 m");
    }

    /// Draws a border for a look without the game: `<folder>/blend_edge.ppm`, 24 m of a straight grass border over
    /// sand seen from above, at the default width (top) and at the grass-over-sand pair's width (bottom).
    #[test]
    #[ignore = "SURFACE_PREVIEW=<folder> cargo test -p vetf_art export_blend_preview -- --ignored"]
    fn export_blend_preview() {
        let dir = std::path::PathBuf::from(std::env::var("SURFACE_PREVIEW").expect("SURFACE_PREVIEW=<folder>"));
        let d = SurfaceLook::embedded().blend;
        let (blend, swell) = (d.uniform(), d.swell());
        let (w, h, px) = (1600usize, 300usize, 0.015f32);
        let mut img = Vec::with_capacity(w * h * 2 * 3);
        for width in [d.width_m, d.width(Paint::Grass, Paint::Sand)] {
            for y in 0..h {
                for x in 0..w {
                    // the border 0.6 m from the panel's top; grass above it, the skirt below
                    let out = y as f32 * px - 0.6;
                    let world = Vec3::new(x as f32 * px + 200.0, 1.0, y as f32 * px - 80.0);
                    let grass = out <= 0.0 || blend_keeps(1.0 - out / width, world, blend, swell);
                    img.extend(if grass { Paint::Grass.srgb() } else { Paint::Sand.srgb() });
                }
            }
        }
        let mut out = format!("P6\n{w} {}\n255\n", h * 2).into_bytes();
        out.extend(img);
        std::fs::write(dir.join("blend_edge.ppm"), out).unwrap();
    }
}
