//! HARBOUR YARD's art (DIRECTION_LOG 48: the first map finished in the ink-and-cel style).
//!
//! The map is code-built (`vetf_sim::maps::harbour_yard`), and its art is code-built from the same layout: every
//! collision brush carries a role ([`vetf_sim::maps::harbour_yard::Role`]) and the kit ([`kit`]) models that role in
//! exactly that box, so what you see is what you stand on and shoot at. Around the site, [`surroundings`] builds the
//! port beyond the fence (container yards, a moored ship, quay cranes, the sea, islands and the town on the hill).
//!
//! The look is ink and cel: flat palette colours ([`Paint`]), lighting banded in equal steps of light by the cel
//! material (`assets/shaders/cel.wgsl`, numbers in `assets/data/harbour_art.ron`), and the ink outlines of Settings > VIDEO
//! STYLIZED OUTLINES (`render/ink.rs`) on every edge. The geometry is chunky and bevelled into real edges on purpose:
//! the ink draws what the geometry gives it.
//!
//! Everything is built once when the match starts, merged into one mesh per paint (the site and the surroundings
//! apart, so the far port casts no shadows into the yard).

pub mod containers;
pub mod cranes;
pub mod kit;
pub mod mesh;
pub mod pattern;
pub mod props;
pub mod sky;
pub mod surface;
pub mod surroundings;
pub mod traffic;
pub mod water;
pub mod yard_trucks;

use crate::AppState;
use crate::capture::states::CaptureStatesAppExt;
use crate::config::CurrentLevel;
use bevy::asset::uuid_handle;
use bevy::light::NotShadowCaster;
use bevy::mesh::MeshVertexBufferLayoutRef;
use bevy::pbr::{ExtendedMaterial, MaterialExtension, MaterialExtensionKey, MaterialExtensionPipeline, MaterialPlugin};
use bevy::prelude::*;
use bevy::render::render_resource::{
    AsBindGroup, FragmentState, RenderPipelineDescriptor, ShaderType, SpecializedMeshPipelineError,
};
use bevy::shader::{Shader, ShaderRef};
use mesh::ArtMesh;
use serde::Deserialize;
use std::collections::HashMap;
use surface::SurfaceUniform;

pub use vetf_sim::maps::harbour_yard::MAP_ID;

pub struct HarbourPlugin;

impl Plugin for HarbourPlugin {
    fn build(&self, app: &mut App) {
        // the blend skirts' prepass (built in: `Cel::specialize` names it by this handle)
        if let Some(mut shaders) = app.world_mut().get_resource_mut::<Assets<Shader>>() {
            let _ = shaders.insert(BLEND_PREPASS.id(), Shader::from_wgsl(BLEND_PREPASS_WGSL, BLEND_PREPASS_PATH));
        }
        app.add_plugins((
            MaterialPlugin::<CelMaterial>::default(),
            MaterialPlugin::<water::WaterMaterial>::default(),
            MaterialPlugin::<sky::SkyMaterial>::default(),
            yard_trucks::YardTrucksArt,
        ))
        .init_resource::<YardMovers>()
        .add_capture_states(surface::capture_states())
        .add_systems(OnEnter(AppState::InGame), spawn_harbour)
        .add_systems(
            Update,
            (sky::follow_view, cranes::animate_cranes, cranes::animate_yard_crane, traffic::animate_road).run_if(in_state(AppState::InGame)),
        );
    }
}

/// What the yard crane and its trucks follow besides the tick: the match's raid clock start (their collision runs on
/// the raid's ticks, `vetf_sim::maps::scripted_at`) and a campaign mission's mover runs (the crane runs the script the
/// mission calls and rests while its cycle is off; the trucks stay away meanwhile). The game fills it; the default is
/// a raid from tick 0 and the crane's loop.
#[derive(Resource, Debug, Clone, Default, PartialEq)]
pub struct YardMovers {
    pub start_tick: u32,
    pub runs: vetf_sim::movers::MoverRuns,
}

impl YardMovers {
    /// The raid tick at simulation tick `tick`.
    pub fn raid_tick(&self, tick: u32) -> u32 {
        tick.saturating_sub(self.start_tick)
    }
}

/// Whether the level is Harbour Yard (its brushes are collision only: the kit draws it).
pub fn is_harbour(name: &str) -> bool {
    name == MAP_ID
}

// ---------------------------------------------------------------------------------------------- the palette

/// The palette: one flat colour per surface. Never pure black (the ink is the darkest thing on screen).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Paint {
    // the ground
    Asphalt,
    AsphaltPatch,
    Apron,
    ShedFloor,
    SpawnA,
    SpawnB,
    LineWhite,
    LineYellow,
    Joint,
    Rail,
    // containers: body and frame per palette entry
    Box(u8),
    BoxFrame(u8),
    /// The grooves between a box's ribs.
    BoxGroove(u8),
    // metal
    Steel,
    SteelDark,
    CraneYellow,
    Hazard,
    CabWhite,
    Glass,
    /// Window glass you see through (alpha blended), and the glint drawn on it.
    GlassClear,
    GlassGlint,
    /// Window and door frames.
    WindowFrame,
    // the warehouse
    Cladding,
    CladdingRib,
    Trim,
    Plinth,
    Roof,
    Skylight,
    RollerDoor,
    Door,
    DoorDark,
    RackBlue,
    RackOrange,
    Cardboard,
    Wrap,
    Wood,
    WoodDark,
    Deck,
    // the quay and the props
    Concrete,
    QuayCap,
    Rubber,
    ForkliftBody,
    Render,
    SignTeal,
    SignCoral,
    Lamp,
    Water,
    Shoal,
    Fence,
    FencePost,
    // the surroundings
    HullBlue,
    HullRed,
    ShipWhite,
    Funnel,
    StsBlue,
    Grass,
    Sand,
    Rock,
    HouseCream,
    RoofTerracotta,
    RoofTeal,
    Leaf,
    Trunk,
    /// The props' plants: shaded and sunlit foliage, blossom, and the paler bark of young trees.
    LeafDark,
    LeafLight,
    Blossom,
    Bark,
    /// Trucks' tail and marker lights.
    TailRed,
    // the loot containers (`containers.rs`)
    /// The inside of an opened container: one paint for every box, so an opened one reads at a glance.
    Inside,
    /// Case foam.
    Foam,
    /// Military drab, and its darker trim.
    Olive,
    OliveDark,
    /// The frames' own civilisation: its pale lilac ceramic, the darker trim, the link's violet light.
    Shell,
    ShellTrim,
    LinkGlow,
    /// A reactor's blue (fuel rods).
    CoreGlow,
    Cash,
    Brass,
    /// Frost, ice cores, frosted glass.
    Ice,
    Mahogany,
    /// Hydroponics' pink grow light.
    GrowLight,
    // SKYFOOT's own (design/maps/tether_base/MAP.md 14)
    /// The plateau's ochre earth, its shade (worn tracks, the far plain) and the drifts' paler sand.
    Ochre,
    OchreShade,
    DuneSand,
    /// The Authority's Line blue and signal orange.
    LineBlue,
    SignalOrange,
    /// The Rim's rock strata: terracotta, sand and cream.
    StrataRed,
    StrataSand,
    StrataCream,
    /// The power plant's teal (pipes and roofs).
    PlantTeal,
    /// Spindle's soft walls: coral, mint, butter and sky.
    SpindleCoral,
    SpindleMint,
    SpindleButter,
    SpindleSky,
    /// Dry scrub.
    Sage,
    /// The skyline's mesas seen through the dust (drawn without fog, tinted toward the horizon): their strata.
    HazeRed,
    HazeSand,
    HazeCream,
    // LANTERN REEF's own (design/maps/deep_city/MAP.md 14; `new_maps/lantern_reef`)
    /// The seabed's cream sand, its darker patches and the ripples' light crests.
    ReefSand,
    ReefSandShade,
    ReefRipple,
    /// Kelp and its lighter tips.
    Kelp,
    KelpTip,
    /// Coral: pink, orange, violet and sun yellow.
    CoralPink,
    CoralOrange,
    CoralViolet,
    CoralYellow,
    /// Aqua sea glass (portholes, floats, bubbles' rims).
    SeaGlass,
    /// Barnacles and pale growth on old surfaces; the wreck's rusted plating.
    Barnacle,
    HullRust,
    // RIMEWELL's own (design/maps/ice_station/MAP.md 14; `new_maps/rimewell`)
    /// Open snow, fresh crests and caps, the wind-packed crust, snow in its own shade (the sastrugi's lee).
    Snow,
    SnowCrest,
    SnowCrust,
    SnowShade,
    /// The packed road and pads, and the tracks and ruts in them.
    SnowPacked,
    SnowRut,
    /// Sea ice; blue glare ice, its deeper middle and its cracks.
    SeaIce,
    BlueIce,
    BlueIceDeep,
    IceCrack,
    /// Brine-stained snow by the drill: ochre and rust.
    Brine,
    BrineRust,
    /// Slate rock (the ridge, the knoll).
    Slate,
    /// A crevasse's throat: blue at the lip, navy at the floor.
    Throat,
    ThroatDeep,
    /// The station's buildings: each colour and the darker one of its ribs and seams.
    ModuleRed,
    ModuleSeam,
    DerrickYellow,
    DerrickRib,
    PowerBlue,
    PowerRib,
    BarnGreen,
    BarnRib,
    Radome,
    RadomeBand,
    PlaneSilver,
    PlaneOrange,
    /// Soot by the stacks and exhausts.
    Soot,
    // HULLFALL's own (design/maps/colony_wreck/MAP.md 14; `new_maps/hullfall`)
    /// The hull's plate seams, its sooted and its scorched plating, and the ash about the burns.
    HullSeam,
    HullSoot,
    HullScorch,
    Ash,
    /// The scar's torn earth, the ploughed furrow, the topsoil under the grass and the forest floor.
    ScarEarth,
    FurrowEarth,
    Topsoil,
    ForestFloor,
    /// Dry meadow grass and scorched ground.
    MeadowDry,
    Scorch,
    /// The pines' needles (dark and light) and a burnt trunk.
    Pine,
    PineLight,
    BurntTrunk,
    /// The Listener's crater glass and the cracks in it.
    CraterGlass,
    GlassCrack,
    /// The Listener's pearl shell, the relay's mint light and the hulls' emergency red.
    Pearl,
    RelayTeal,
    EmergencyRed,
    /// Fires and their smoke.
    FireCore,
    Flame,
    Smoke,
    SmokeShade,
    /// A paint a map defines in its own crate ([`PaintDef`]): adding one edits only that map.
    Own(&'static PaintDef),
}


/// A paint a map defines in its own crate, so adding one edits only that map (not this enum, which every map's art
/// and the game build on): `Paint::Own(&MY_PAINT)`, with a name unique across the maps (`"<map>.<paint>"`), for
/// example
///
/// ```ignore
/// use vetf_art::harbour::{Paint, PaintDef};
/// /// HULLFALL's moss on the hull plates.
/// pub const MOSS: Paint = Paint::Own(&PaintDef { name: "hullfall.moss", srgb: [96, 132, 78], ..PaintDef::BASE });
/// assert_eq!(MOSS.srgb(), [96, 132, 78]);
/// ```
///
/// Two paints are the same paint (one material) when their names are; they sort after every paint of the enum, by
/// name.
#[derive(Debug, Clone, Copy)]
pub struct PaintDef {
    pub name: &'static str,
    /// sRGB colour (never near black: the ink is the darkest thing on screen).
    pub srgb: [u8; 3],
    /// Perceptual roughness ([`Paint::roughness`]).
    pub roughness: f32,
    /// Which paint wins where two lie in the same plane ([`Paint::layer`]).
    pub layer: u8,
    /// Light it gives off, as a multiple of its colour (0: none; the containers' lights are 3).
    pub glow: f32,
    /// Opacity: 1 is opaque; below 1 it is see-through (blended), as the window glass.
    pub alpha: f32,
}

impl PaintDef {
    /// A plain surface: the cel look's roughness, layer 0, no light, opaque.
    pub const BASE: PaintDef =
        PaintDef { name: "", srgb: [128, 128, 128], roughness: 0.9, layer: 0, glow: 0.0, alpha: 1.0 };
}

impl PartialEq for PaintDef {
    fn eq(&self, other: &Self) -> bool {
        self.name == other.name
    }
}

impl Eq for PaintDef {}

impl std::hash::Hash for PaintDef {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.name.hash(state);
    }
}

impl PartialOrd for PaintDef {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for PaintDef {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.name.cmp(other.name)
    }
}

/// The container colours (sRGB): red, blue, teal, orange, cream, green, yellow, grey-blue.
pub const BOX_COLOURS: [[u8; 3]; 8] = [
    [206, 82, 62],
    [56, 108, 176],
    [44, 156, 144],
    [238, 152, 52],
    [232, 226, 210],
    [104, 156, 74],
    [242, 198, 70],
    [118, 132, 156],
];

impl Paint {
    /// sRGB colour.
    pub fn srgb(self) -> [u8; 3] {
        use Paint::*;
        let dim = |c: [u8; 3], k: f32| c.map(|v| (v as f32 * k).round() as u8);
        match self {
            Asphalt => [98, 104, 120],
            AsphaltPatch => [86, 92, 108],
            Apron => [190, 186, 174],
            ShedFloor => [168, 162, 150],
            SpawnA => [62, 164, 152],
            SpawnB => [226, 116, 94],
            LineWhite => [240, 238, 230],
            LineYellow => [246, 202, 64],
            Joint => [76, 80, 94],
            Rail => [92, 96, 108],
            Box(i) => BOX_COLOURS[i as usize % BOX_COLOURS.len()],
            Own(d) => d.srgb,
            BoxFrame(i) => dim(BOX_COLOURS[i as usize % BOX_COLOURS.len()], 0.74),
            BoxGroove(i) => dim(BOX_COLOURS[i as usize % BOX_COLOURS.len()], 0.82),
            Steel => [150, 158, 170],
            SteelDark => [68, 72, 84],
            CraneYellow => [250, 192, 44],
            Hazard => [40, 42, 54],
            CabWhite => [236, 234, 226],
            Glass => [52, 82, 118],
            GlassClear => [150, 196, 224],
            GlassGlint => [236, 244, 250],
            WindowFrame => [64, 74, 92],
            Cladding => [208, 136, 98],
            CladdingRib => [184, 114, 82],
            Trim => [238, 234, 224],
            Plinth => [150, 148, 142],
            Roof => [122, 128, 142],
            Skylight => [170, 206, 224],
            RollerDoor => [164, 176, 190],
            Door => [60, 120, 176],
            DoorDark => [46, 96, 146],
            RackBlue => [62, 98, 168],
            RackOrange => [238, 124, 46],
            Cardboard => [204, 162, 110],
            Wrap => [214, 224, 230],
            Wood => [200, 156, 100],
            WoodDark => [150, 108, 70],
            Deck => [112, 118, 132],
            Concrete => [204, 200, 190],
            QuayCap => [222, 218, 208],
            Rubber => [52, 54, 64],
            ForkliftBody => [244, 172, 40],
            Render => [240, 236, 226],
            SignTeal => [40, 160, 150],
            SignCoral => [232, 108, 86],
            Lamp => [255, 244, 210],
            Water => [44, 168, 182],
            Shoal => [120, 206, 196],
            Fence => [128, 156, 128],
            FencePost => [92, 112, 98],
            HullBlue => [46, 70, 120],
            HullRed => [184, 66, 56],
            ShipWhite => [240, 238, 232],
            Funnel => [238, 152, 52],
            StsBlue => [84, 150, 206],
            Grass => [112, 172, 92],
            Sand => [232, 214, 168],
            Rock => [150, 144, 136],
            HouseCream => [236, 226, 204],
            RoofTerracotta => [204, 110, 80],
            RoofTeal => [64, 150, 146],
            Leaf => [86, 150, 82],
            Trunk => [120, 90, 66],
            LeafDark => [58, 120, 78],
            LeafLight => [150, 192, 92],
            Blossom => [238, 150, 170],
            Bark => [166, 140, 112],
            TailRed => [222, 58, 52],
            Inside => [86, 94, 120],
            Foam => [72, 74, 92],
            Olive => [120, 130, 82],
            OliveDark => [90, 98, 64],
            Shell => [220, 216, 242],
            ShellTrim => [108, 98, 156],
            LinkGlow => [184, 146, 255],
            CoreGlow => [110, 196, 255],
            Cash => [164, 204, 146],
            Brass => [218, 176, 86],
            Ice => [206, 232, 246],
            Mahogany => [138, 78, 60],
            GrowLight => [240, 120, 226],
            Ochre => [201, 154, 91],
            OchreShade => [169, 120, 90],
            DuneSand => [222, 186, 128],
            LineBlue => [47, 111, 181],
            SignalOrange => [240, 138, 36],
            StrataRed => [184, 100, 62],
            StrataSand => [217, 178, 122],
            StrataCream => [234, 220, 192],
            PlantTeal => [47, 163, 154],
            SpindleCoral => [229, 140, 115],
            SpindleMint => [140, 207, 180],
            SpindleButter => [240, 210, 122],
            SpindleSky => [141, 184, 224],
            Sage => [163, 176, 122],
            HazeRed => [204, 160, 136],
            HazeSand => [218, 192, 160],
            HazeCream => [230, 220, 204],
            // LANTERN REEF
            ReefSand => [242, 221, 176],
            ReefSandShade => [226, 200, 150],
            ReefRipple => [250, 238, 204],
            Kelp => [111, 166, 90],
            KelpTip => [169, 212, 126],
            CoralPink => [255, 138, 122],
            CoralOrange => [255, 138, 91],
            CoralViolet => [156, 123, 234],
            CoralYellow => [255, 210, 90],
            SeaGlass => [143, 227, 224],
            Barnacle => [216, 208, 186],
            HullRust => [150, 74, 54],
            // RIMEWELL: cold snow (picture feedback 2026-12-08: the warm cream read as sand)
            Snow => [226, 236, 248],
            SnowCrest => [244, 248, 255],
            SnowCrust => [196, 211, 232],
            SnowShade => [200, 220, 242],
            SnowPacked => [176, 189, 210],
            SnowRut => [136, 151, 178],
            SeaIce => [210, 226, 244],
            BlueIce => [143, 211, 236],
            BlueIceDeep => [98, 172, 222],
            IceCrack => [62, 112, 170],
            Brine => [201, 138, 75],
            BrineRust => [168, 90, 50],
            Slate => [96, 106, 128],
            Throat => [95, 168, 224],
            ThroatDeep => [36, 68, 110],
            ModuleRed => [232, 85, 58],
            ModuleSeam => [192, 64, 46],
            DerrickYellow => [242, 179, 58],
            DerrickRib => [212, 148, 38],
            PowerBlue => [95, 143, 207],
            PowerRib => [70, 114, 176],
            BarnGreen => [62, 143, 122],
            BarnRib => [44, 110, 94],
            Radome => [251, 246, 234],
            RadomeBand => [232, 106, 80],
            PlaneSilver => [207, 214, 223],
            PlaneOrange => [240, 138, 36],
            Soot => [91, 96, 112],
            // HULLFALL
            HullSeam => [126, 132, 146],
            HullSoot => [180, 172, 162],
            HullScorch => [112, 92, 84],
            Ash => [196, 190, 180],
            ScarEarth => [206, 156, 100],
            FurrowEarth => [178, 126, 82],
            Topsoil => [126, 94, 68],
            ForestFloor => [90, 140, 80],
            MeadowDry => [150, 178, 96],
            Scorch => [96, 84, 78],
            Pine => [52, 110, 82],
            PineLight => [84, 144, 92],
            BurntTrunk => [96, 82, 76],
            CraterGlass => [166, 221, 213],
            GlassCrack => [107, 184, 176],
            Pearl => [244, 247, 242],
            RelayTeal => [127, 232, 189],
            EmergencyRed => [232, 70, 60],
            FireCore => [255, 214, 92],
            Flame => [246, 130, 48],
            Smoke => [214, 208, 204],
            SmokeShade => [156, 150, 152],
        }
    }

    pub fn color(self) -> Color {
        let [r, g, b] = self.srgb();
        Color::srgb_u8(r, g, b)
    }

    /// Perceptual roughness: the cel look wants little shine, water and glass a little.
    pub fn roughness(self) -> f32 {
        match self {
            Paint::Water => 0.18,
            Paint::Glass | Paint::Skylight => 0.3,
            Paint::Steel | Paint::SteelDark | Paint::Rail => 0.6,
            Paint::Own(d) => d.roughness,
            _ => 0.9,
        }
    }

    /// Which paint wins where two lie in the same plane (higher wins): detail drawn on a surface (a groove, a frame, a
    /// line, a hinge) beats the surface. The art keeps details off the surfaces they sit on wherever it can; this is
    /// the backstop (a depth bias per layer, so faces that still tie never flicker).
    pub fn layer(self) -> u8 {
        use Paint::*;
        match self {
            // LANTERN REEF: the sand's patches and ripples lie on the sand
            ReefSandShade => 1,
            ReefRipple => 2,
            BoxGroove(_) | Joint | AsphaltPatch | QuayCap | Rock | Sand | WoodDark | RackOrange | SteelDark | Trim
            | CladdingRib => 1,
            // RIMEWELL: what lies on the snow, and the buildings' ribs and seams
            SnowCrest | SnowCrust | SnowPacked | BlueIce | BrineRust | ModuleSeam | DerrickRib | PowerRib
            | BarnRib | RadomeBand | Soot => 1,
            SnowRut | BlueIceDeep => 2,
            IceCrack => 3,
            BoxFrame(_) | Hazard | FencePost | SpawnA | SpawnB | Rail | WindowFrame | SignTeal | SignCoral | CraneYellow
            | Rubber | Glass | GlassClear | Lamp | TailRed => 2,
            LineWhite | LineYellow | GlassGlint => 3,
            Own(d) => d.layer,
            _ => 0,
        }
    }

    /// Light it gives off (lamps), in the material's emissive units.
    pub fn emissive(self) -> LinearRgba {
        match self {
            Paint::Lamp => LinearRgba::rgb(6.0, 5.2, 3.6),
            // daylight through the warehouse's skylights, seen from inside
            Paint::Skylight => LinearRgba::rgb(1.4, 1.6, 1.8),
            // the containers' lights (DIRECTION_LOG 53): a frame's link cell, a fuel cask's rods, a grow lamp
            Paint::LinkGlow | Paint::CoreGlow | Paint::GrowLight => LinearRgba::from(self.color()) * 3.0,
            // HULLFALL's lit paints: the relay's mint, the hulls' emergency red, the fires
            Paint::RelayTeal | Paint::EmergencyRed => LinearRgba::from(self.color()) * 3.0,
            Paint::FireCore => LinearRgba::from(self.color()) * 4.0,
            Paint::Flame => LinearRgba::from(self.color()) * 2.5,
            Paint::Own(d) if d.glow > 0.0 => LinearRgba::from(self.color()) * d.glow,
            _ => LinearRgba::BLACK,
        }
    }
}

// ---------------------------------------------------------------------------------------------- the cel material

pub type CelMaterial = ExtendedMaterial<StandardMaterial, Cel>;

const SHADER: &str = "shaders/cel.wgsl";

/// `game/assets/data/harbour_art.ron` `cel`: how the cel material bands the light.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
pub struct CelData {
    /// The width of one light band, in stops (1 = each band twice as bright as the one below).
    pub band_stops: f32,
    /// How soft a band's edge is, as a share of a band (0 = a hard step).
    pub softness: f32,
    /// 0 = plain lighting, 1 = fully banded.
    pub strength: f32,
    /// Lifts the darkest light toward the band above (0 = none): keeps shadow sides readable.
    pub shadow_lift: f32,
    /// The light's tint in full sun (sRGB-free factors near 1).
    pub warm: (f32, f32, f32),
    /// The light's tint in shadow, `shade_stops` stops below full sun and darker.
    pub cool: (f32, f32, f32),
    /// Full sun's light on a face square to it, in the shader's units (lit colour over albedo).
    pub sun_light: f32,
    pub shade_stops: f32,
    /// Faces turned up lighter, turned down darker, by this much (0 = off).
    pub hemisphere: f32,
    /// Sides darken toward the ground within `contact_m` of it, by up to `contact`.
    pub contact: f32,
    pub contact_m: f32,
}

/// The warehouse's ceiling lamps.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
pub struct ShedLamps {
    pub lux: f32,
    pub at_m: f32,
    pub range_m: f32,
    pub color: (f32, f32, f32),
}

impl ShedLamps {
    /// Bevy's point-light lumens for `lux` at `at_m` metres.
    pub fn lumens(&self) -> f32 {
        self.lux * self.at_m * self.at_m * 4.0 * std::f32::consts::PI
    }
}

/// `game/assets/data/harbour_art.ron`.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
pub struct HarbourArtData {
    pub cel: CelData,
    pub shed_lamps: ShedLamps,
    pub water: water::WaterData,
    pub sky: sky::SkyData,
}

const ART_RON: &str = include_str!("../../../../assets/data/harbour_art.ron");

impl HarbourArtData {
    pub fn embedded() -> Self {
        ron::from_str(ART_RON).expect("game/assets/data/harbour_art.ron is valid")
    }

    /// From the data folder (tunable without a rebuild; read when a match starts), else the built-in copy.
    pub fn load() -> Self {
        let path = crate::config::assets_root().join("data").join("harbour_art.ron");
        match std::fs::read_to_string(&path).map(|t| ron::from_str(&t)) {
            Ok(Ok(d)) => d,
            Ok(Err(e)) => {
                error!("{} is invalid ({e}); using the built-in copy", path.display());
                Self::embedded()
            }
            Err(_) => Self::embedded(),
        }
    }
}

impl CelData {
    pub fn uniform(&self) -> CelUniform {
        let tint = |c: (f32, f32, f32)| Vec3::new(c.0, c.1, c.2).clamp(Vec3::splat(0.5), Vec3::splat(1.5));
        CelUniform {
            bands: Vec4::new(
                self.band_stops.max(0.05),
                self.softness.clamp(0.0, 0.5),
                self.strength.clamp(0.0, 1.0),
                self.shadow_lift.clamp(0.0, 1.0),
            ),
            warm: tint(self.warm).extend(self.sun_light.max(0.01)),
            cool: tint(self.cool).extend(self.shade_stops.max(0.05)),
            ground: Vec4::new(self.contact.clamp(0.0, 0.9), self.contact_m.max(0.05), 0.0, self.hemisphere.clamp(0.0, 1.0)),
        }
    }
}

/// The shader's `Cel` uniform (see cel.wgsl).
#[derive(Clone, Copy, Debug, Default, PartialEq, ShaderType, Reflect)]
pub struct CelUniform {
    /// x: stops per band, y: edge softness, z: strength, w: shadow lift.
    pub bands: Vec4,
    /// rgb: the tint in full sun, w: full sun's light.
    pub warm: Vec4,
    /// rgb: the tint in shadow, w: stops from full sun to full shadow tint.
    pub cool: Vec4,
    /// x: contact darkening, y: its height (m), z: the ground's height (Bevy y), w: the hemisphere's strength.
    pub ground: Vec4,
}

/// Bindless: on a card that can, every cel material lies in one bind group (its two blocks in arrays at 103 and 104,
/// found through the index table at 102), so meshes of different paints draw in one go. The base's index table is
/// 0..31 at binding 0; ours must not meet it. Elsewhere the two are uniforms at 100 and 101.
#[derive(Asset, AsBindGroup, Reflect, Debug, Clone, Default)]
#[data(100, CelUniform, binding_array(103))]
#[data(101, SurfaceUniform, binding_array(104))]
#[bindless(index_table(range(100..102), binding(102)))]
pub struct Cel {
    pub cel: CelUniform,
    /// What the shader is told about the surface besides its colour ([`surface`]): [`material`] fills it from the
    /// paint. The default is a plain flat colour (bodies, armour, machines: `Cel { cel, ..default() }`).
    pub surface: SurfaceUniform,
}

impl From<&Cel> for CelUniform {
    fn from(c: &Cel) -> Self {
        c.cel
    }
}

impl From<&Cel> for SurfaceUniform {
    fn from(c: &Cel) -> Self {
        c.surface
    }
}

/// The prepass of the blend skirts (`assets/shaders/cel_blend_prepass.wgsl`, compiled in).
const BLEND_PREPASS: Handle<Shader> = uuid_handle!("6f0d7c1e-5a0b-4c39-9d0e-7a51c2b8e4f3");
const BLEND_PREPASS_PATH: &str = "shaders/cel_blend_prepass.wgsl";
const BLEND_PREPASS_WGSL: &str = include_str!("../../../../assets/shaders/cel_blend_prepass.wgsl");

impl MaterialExtension for Cel {
    fn fragment_shader() -> ShaderRef {
        SHADER.into()
    }

    /// A mesh with vertex colours is a blend skirt ([`mesh::ArtMesh::poly_w`]): its pipelines take the skirts' depth
    /// bias ([`SKIRT_BIAS`]), and its prepass and shadow pipelines take the prepass that cuts it as the main pass
    /// does (cel.wgsl cuts by itself). Every other mesh's pipelines are Bevy's, untouched.
    fn specialize(
        _pipeline: &MaterialExtensionPipeline,
        descriptor: &mut RenderPipelineDescriptor,
        layout: &MeshVertexBufferLayoutRef,
        _key: MaterialExtensionKey<Self>,
    ) -> Result<(), SpecializedMeshPipelineError> {
        skirt_pipeline(descriptor, layout.0.contains(Mesh::ATTRIBUTE_COLOR));
        Ok(())
    }
}

/// The depth bias of every blend skirt's pipelines, in the depth buffer's steps, in place of its paint's own
/// ([`Paint::layer`] times [`DEPTH_BIAS_STEP`]): a step and a half. A skirt is drawn on the very corners of the ground
/// triangle under it ([`mesh::ArtMesh::poly_w`]), so the two have the same depth and count the bias in the same
/// steps, and the skirt wins by half a step's worth or more over a ground of layer 0 or 1 wherever the camera is;
/// what is painted on the ground (layer 2 and up: lines, ruts) still lies over the skirt. All skirts share it, so
/// two skirts on one triangle are kept apart by [`mesh::SKIRT_STEP`] alone. (RIMEWELL's own material copy steps by
/// 500 a layer: a skirt there needs its ground at layer 0.)
pub const SKIRT_BIAS: i32 = (DEPTH_BIAS_STEP * 1.5) as i32;

/// See [`Cel::specialize`]: every pipeline of a mesh with vertex colours gets the skirts' depth bias; its prepass
/// pipelines (the depth and normal prepass, a shadow pass) get the skirts' fragment shader too, and one that had no
/// fragment stage (depth only) gets one with no targets.
pub fn skirt_pipeline(descriptor: &mut RenderPipelineDescriptor, vertex_colours: bool) {
    if !vertex_colours {
        return;
    }
    if let Some(depth) = descriptor.depth_stencil.as_mut() {
        depth.bias.constant = SKIRT_BIAS;
    }
    if !descriptor.vertex.shader_defs.contains(&"PREPASS_PIPELINE".into()) {
        return;
    }
    match descriptor.fragment.as_mut() {
        Some(fragment) => fragment.shader = BLEND_PREPASS,
        None => {
            descriptor.fragment = Some(FragmentState {
                shader: BLEND_PREPASS,
                shader_defs: descriptor.vertex.shader_defs.clone(),
                ..default()
            });
        }
    }
}

/// The depth bias between two [`Paint::layer`]s, in the depth buffer's smallest steps (of a triangle's nearest depth).
/// Enough to settle a tie between two faces in one plane (their depths differ by a step or two in rounding), and,
/// with long faces cut into [`mesh::TILE_M`] pieces, under a millimetre at 100 m: it must never lift a painted line
/// over a truck's tyre or a player's boot. It was 500, which on the long road lines grew to tens of centimetres.
pub const DEPTH_BIAS_STEP: f32 = 32.0;

/// The most a bias of `steps` moves a surface toward the camera, in metres, `at_m` from the eye on a triangle whose
/// nearest point is `nearest_m` away. The GPU counts a constant bias on a float depth buffer in steps of the
/// triangle's largest depth (2^(exponent - 23)); Bevy's depth is near / distance, so a step there is at most
/// 2^-23 of near / `nearest_m`, which `at_m` away is `at_m` / `nearest_m` times that share of its own depth.
pub fn paint_bias_m(steps: f32, nearest_m: f32, at_m: f32) -> f32 {
    let share = steps * 2f32.powi(-23) * at_m / nearest_m.min(at_m).max(1e-3);
    at_m * share
}

/// The cel material of `paint` for the world's fixed surfaces: with its surface pattern, if `surface_look.ron`
/// gives the paint one ([`surface`]). Things that move take [`prop_material`].
pub fn material(paint: Paint, cel: CelUniform) -> CelMaterial {
    material_with(paint, cel, surface::uniform(paint))
}

/// The cel material of `paint` for a thing that moves or is small (a crane's trolley, a truck, a prop spawned on its
/// own): the flat colour whatever the paint, since a pattern is fixed in the world and would slide over a mover
/// (DIRECTION_LOG 75: props and vehicles keep flat colours).
pub fn prop_material(paint: Paint, cel: CelUniform) -> CelMaterial {
    material_with(paint, cel, surface::flat())
}

fn material_with(paint: Paint, cel: CelUniform, surface: SurfaceUniform) -> CelMaterial {
    // window glass is see-through: the windows are holes in the collision, so whatever is behind must show
    let (base_color, alpha_mode) = match paint {
        Paint::GlassClear => (paint.color().with_alpha(0.22), AlphaMode::Blend),
        Paint::GlassGlint => (paint.color().with_alpha(0.55), AlphaMode::Blend),
        Paint::Own(d) if d.alpha < 1.0 => (paint.color().with_alpha(d.alpha), AlphaMode::Blend),
        _ => (paint.color(), AlphaMode::Opaque),
    };
    ExtendedMaterial {
        base: StandardMaterial {
            base_color,
            alpha_mode,
            perceptual_roughness: paint.roughness(),
            reflectance: 0.3,
            emissive: paint.emissive(),
            depth_bias: paint.layer() as f32 * DEPTH_BIAS_STEP,
            ..default()
        },
        extension: Cel { cel, surface },
    }
}

// ---------------------------------------------------------------------------------------------- spawning

/// The finished art: the site (casts shadows) and the surroundings (no shadows).
pub struct HarbourMeshes {
    pub site: ArtMesh,
    pub far: ArtMesh,
}

/// Builds the whole map's art (pure: the tests run it).
pub fn build_art() -> HarbourMeshes {
    let (_, art) = vetf_sim::maps::harbour_yard::harbour_yard_art();
    let mut site = ArtMesh::default();
    kit::build(&art, &mut site);
    let mut far = ArtMesh::default();
    surroundings::build(&mut far);
    HarbourMeshes { site, far }
}

fn spawn_harbour(
    mut commands: Commands,
    level: Res<CurrentLevel>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<CelMaterial>>,
    (mut water_materials, mut sky_materials): (ResMut<Assets<water::WaterMaterial>>, ResMut<Assets<sky::SkyMaterial>>),
) {
    if !is_harbour(&level.name) {
        return;
    }
    let data = HarbourArtData::load();
    let cel = data.cel.uniform();
    let art = build_art();
    info!("harbour yard art: {} triangles in the site, {} around it", art.site.triangles(), art.far.triangles());
    let root = commands
        .spawn((
            Name::new("Harbour Yard art"),
            Transform::default(),
            Visibility::default(),
            DespawnOnExit(AppState::InGame),
        ))
        .id();
    let mut mats: HashMap<Paint, Handle<CelMaterial>> = HashMap::new();
    let sea = water_materials.add(water::material(&data.water, cel));
    for (far, group) in [(false, art.site), (true, art.far)] {
        for (paint, mesh) in group.into_meshes() {
            let mesh = meshes.add(mesh);
            if paint == Paint::Water {
                commands.spawn((
                    Name::new("Sea"),
                    Mesh3d(mesh),
                    MeshMaterial3d(sea.clone()),
                    Transform::default(),
                    NotShadowCaster,
                    ChildOf(root),
                ));
                continue;
            }
            let m = mats.entry(paint).or_insert_with(|| materials.add(material(paint, cel))).clone();
            let mut e = commands.spawn((
                Name::new(format!("{paint:?}")),
                Mesh3d(mesh),
                MeshMaterial3d(m),
                Transform::default(),
                ChildOf(root),
            ));
            // the skylights' glass lets the sun through (the roof has holes under it)
            if far
                || matches!(paint, Paint::Skylight | Paint::GlassClear | Paint::GlassGlint)
                || paint.emissive() != LinearRgba::BLACK
            {
                e.insert(NotShadowCaster);
            }
        }
    }
    sky::spawn(&mut commands, &mut meshes, &mut sky_materials, &data.sky, root);
    cranes::spawn(&mut commands, &mut meshes, &mut materials, &mut mats, cel, root);
    // the warehouse's lamps, over its two aisles
    let lamps = data.shed_lamps;
    let (r, g, b) = lamps.color;
    for at in kit::shed_lamp_spots() {
        commands.spawn((
            Name::new("Warehouse lamp"),
            PointLight {
                color: Color::linear_rgb(r, g, b),
                intensity: lamps.lumens(),
                range: lamps.range_m,
                shadow_maps_enabled: false,
                ..default()
            },
            Transform::from_translation(mesh::to_bevy(at)),
            ChildOf(root),
        ));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A map's own paint carries its numbers into the material, and is one paint by name.
    #[test]
    fn a_maps_own_paint_is_its_numbers() {
        const MOSS: PaintDef = PaintDef { name: "test.moss", srgb: [96, 132, 78], ..PaintDef::BASE };
        const LAMP: PaintDef = PaintDef { name: "test.lamp", srgb: [250, 220, 160], layer: 2, glow: 3.0, ..PaintDef::BASE };
        const PANE: PaintDef = PaintDef { name: "test.pane", srgb: [180, 220, 230], roughness: 0.3, alpha: 0.4, ..PaintDef::BASE };
        let (moss, lamp, pane) = (Paint::Own(&MOSS), Paint::Own(&LAMP), Paint::Own(&PANE));
        assert_eq!(moss.srgb(), [96, 132, 78]);
        assert_eq!((moss.roughness(), moss.layer(), moss.emissive()), (0.9, 0, LinearRgba::BLACK));
        assert_eq!(lamp.layer(), 2);
        assert_eq!(lamp.emissive(), LinearRgba::from(lamp.color()) * 3.0);
        let cel = HarbourArtData::embedded().cel.uniform();
        let m = material(pane, cel);
        assert_eq!((m.base.alpha_mode, m.base.perceptual_roughness), (AlphaMode::Blend, 0.3));
        assert_eq!(material(moss, cel).base.alpha_mode, AlphaMode::Opaque);
        // the same name is the same paint (one material); paints of the enum sort first
        const AGAIN: PaintDef = PaintDef { srgb: [1, 2, 3], ..MOSS };
        assert_eq!(Paint::Own(&AGAIN), moss);
        assert!(Paint::Soot < moss && lamp < moss);
    }

    #[test]
    fn the_cel_data_parses_and_clamps() {
        let d = HarbourArtData::embedded().cel;
        assert!(d.band_stops > 0.2 && d.band_stops < 3.0, "{d:?}");
        assert!((0.0..=0.5).contains(&d.softness) && (0.0..=1.0).contains(&d.strength));
        let wild = CelData {
            band_stops: -1.0,
            softness: 4.0,
            strength: 9.0,
            shadow_lift: -2.0,
            warm: (9.0, 0.0, 1.0),
            cool: (1.0, 1.0, 1.0),
            sun_light: -1.0,
            shade_stops: 0.0,
            hemisphere: 3.0,
            contact: 2.0,
            contact_m: 0.0,
        }
        .uniform();
        assert_eq!(wild.bands, Vec4::new(0.05, 0.5, 1.0, 0.0));
        assert_eq!(wild.warm, Vec4::new(1.5, 0.5, 1.0, 0.01));
        assert_eq!(wild.ground, Vec4::new(0.9, 0.05, 0.0, 1.0));
        // the shipped tints are near white, warm in the sun and cool in the shade
        let u = d.uniform();
        assert!(u.warm.x > u.warm.z && u.cool.z > u.cool.x, "{u:?}");
        let lamps = HarbourArtData::embedded().shed_lamps;
        assert!(lamps.lumens() > 1e5 && lamps.range_m > lamps.at_m, "{lamps:?}");
        assert!(kit::shed_lamp_spots().len() >= 6);
    }

    #[test]
    fn the_cel_shader_is_where_the_material_looks() {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets").join(SHADER);
        let src = std::fs::read_to_string(&path).expect("cel.wgsl exists");
        assert!(src.contains("@binding(100) var<uniform> cel: Cel"));
        assert!(src.contains("apply_pbr_lighting") && src.contains("main_pass_post_lighting_processing"));
        // the shadows, cleanly: lit without them, the sun's put back as a snapped step, no contact shadows
        assert!(src.contains("& ~MESH_FLAGS_SHADOW_RECEIVER_BIT"), "lit with no shadows first");
        assert!(src.contains("fetch_directional_shadow") && src.contains("smoothstep(0.5 - SHADOW_EDGE"));
    }

    /// cel.wgsl compiles and validates (naga, as Bevy builds it). Bevy's modules are stood in for by stubs with the
    /// signatures and the struct fields of Bevy 0.19.1's (`forward_io`, `pbr_types`, `pbr_fragment`, `pbr_functions`,
    /// the view bindings and types, `mesh_types`, `lighting`, `shadows`), so a typo, a wrong type or a call that does
    /// not match Bevy's fails here, not as a magenta map in play.
    #[test]
    fn the_cel_shader_compiles() {
        const STUBS: &[&str] = &[
            "#define_import_path bevy_pbr::forward_io
            struct VertexOutput {
                @builtin(position) position: vec4<f32>,
                @location(0) world_position: vec4<f32>,
                @location(1) world_normal: vec3<f32>,
            #ifdef VERTEX_UVS_A
                @location(2) uv: vec2<f32>,
            #endif
            #ifdef VERTEX_COLORS
                @location(5) color: vec4<f32>,
            #endif
                @location(6) @interpolate(flat) instance_index: u32,
            }
            struct FragmentOutput { @location(0) color: vec4<f32>, }",
            "#define_import_path bevy_pbr::pbr_types
            struct StandardMaterial {
                base_color: vec4<f32>,
                emissive: vec4<f32>,
                reflectance: vec3<f32>,
                perceptual_roughness: f32,
                metallic: f32,
                diffuse_transmission: f32,
                specular_transmission: f32,
                flags: u32,
            }
            struct PbrInput {
                material: StandardMaterial,
                diffuse_occlusion: vec3<f32>,
                specular_occlusion: f32,
                frag_coord: vec4<f32>,
                world_position: vec4<f32>,
                world_normal: vec3<f32>,
                N: vec3<f32>,
                V: vec3<f32>,
                is_orthographic: bool,
                flags: u32,
            }",
            "#define_import_path bevy_pbr::mesh_bindings
            struct Mesh { material_and_lightmap_bind_group_slot: u32, }
            @group(2) @binding(0) var<storage> mesh: array<Mesh>;",
            "#define_import_path bevy_pbr::mesh_types
            const MESH_FLAGS_SHADOW_RECEIVER_BIT: u32 = 1u << 29u;",
            "#define_import_path bevy_pbr::mesh_view_types
            struct DirectionalLight { color: vec4<f32>, direction_to_light: vec3<f32>, flags: u32, }
            struct Lights { directional_lights: array<DirectionalLight, 10u>, n_directional_lights: u32, }
            const DIRECTIONAL_LIGHT_FLAGS_SHADOWS_ENABLED_BIT: u32 = 1u << 0u;",
            "#define_import_path bevy_pbr::mesh_view_bindings
            #import bevy_pbr::mesh_view_types as types
            struct View { view_from_world: mat4x4<f32>, world_position: vec3<f32>, exposure: f32, }
            @group(0) @binding(0) var<uniform> view: View;
            @group(0) @binding(1) var<uniform> lights: types::Lights;",
            "#define_import_path bevy_pbr::lighting
            #import bevy_pbr::mesh_view_bindings as view_bindings
            const LAYER_BASE: u32 = 0;
            struct LayerLightingInput { N: vec3<f32>, R: vec3<f32>, NdotV: f32, perceptual_roughness: f32, roughness: f32, }
            struct LightingInput {
                layers: array<LayerLightingInput, 1>,
                P: vec3<f32>,
                V: vec3<f32>,
                diffuse_color: vec3<f32>,
                metallic: f32,
                F0_dielectric: vec3<f32>,
                F0_metallic: vec3<f32>,
                F_ab: vec2<f32>,
            }
            fn F_AB(perceptual_roughness: f32, NdotV: f32) -> vec2<f32> { return vec2(perceptual_roughness, NdotV); }
            fn perceptualRoughnessToRoughness(perceptualRoughness: f32) -> f32 { return perceptualRoughness; }
            fn directional_light(light_id: u32, input: ptr<function, LightingInput>, enable_diffuse: bool) -> vec3<f32> {
                let light = &view_bindings::lights.directional_lights[light_id];
                return (*input).diffuse_color * (*light).color.rgb
                    * max(dot((*input).layers[LAYER_BASE].N, (*light).direction_to_light), 0.0);
            }",
            "#define_import_path bevy_pbr::shadows
            fn fetch_directional_shadow(
                light_id: u32,
                frag_position: vec4<f32>,
                surface_normal: vec3<f32>,
                view_z: f32,
                frag_coord_xy: vec2<f32>,
            ) -> f32 {
                return fract(frag_position.x + view_z + f32(light_id) + surface_normal.y + frag_coord_xy.x);
            }",
            "#define_import_path bevy_pbr::pbr_fragment
            #import bevy_pbr::{forward_io::VertexOutput, pbr_types}
            fn pbr_input_from_standard_material(in: VertexOutput, is_front: bool) -> pbr_types::PbrInput {
                var p: pbr_types::PbrInput;
                p.world_position = in.world_position;
                p.world_normal = in.world_normal;
                p.N = select(-in.world_normal, in.world_normal, is_front);
                p.frag_coord = in.position;
                p.flags = 1u << 29u;
                return p;
            }",
            "#define_import_path bevy_pbr::pbr_functions
            #import bevy_pbr::pbr_types
            fn alpha_discard(material: pbr_types::StandardMaterial, output_color: vec4<f32>) -> vec4<f32> {
                return output_color;
            }
            fn apply_pbr_lighting(in: pbr_types::PbrInput) -> vec4<f32> {
                return in.material.base_color * f32(in.flags & 1u);
            }
            fn main_pass_post_lighting_processing(pbr_input: pbr_types::PbrInput, input_color: vec4<f32>) -> vec4<f32> {
                return input_color;
            }
            fn calculate_diffuse_color(
                base_color: vec3<f32>,
                metallic: f32,
                specular_transmission: f32,
                diffuse_transmission: f32
            ) -> vec3<f32> {
                return base_color * (1.0 - metallic) * (1.0 - specular_transmission) * (1.0 - diffuse_transmission);
            }
            fn calculate_F0_dielectric(reflectance: vec3<f32>) -> vec3<f32> { return 0.16 * reflectance * reflectance; }",
        ];
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets").join(SHADER);
        let source = std::fs::read_to_string(&path).expect("cel.wgsl exists");
        // as every mesh draws it, and as a blend skirt does (vertex colours: the cut)
        // and as the art's meshes do (UVs: an object's flat flag), each with a bind group per material and bindless
        for extra in [&[][..], &["VERTEX_COLORS"][..], &["VERTEX_UVS_A"][..], &["VERTEX_UVS_A", "VERTEX_COLORS"][..]] {
            for extra in [extra.to_vec(), [extra, &["BINDLESS"][..]].concat()] {
                let module = compose(STUBS, &source, "shaders/cel.wgsl", &extra);
                assert!(module.entry_points.iter().any(|e| e.name == "fragment"));
            }
        }
    }

    /// Composes and validates a shader over stubs of Bevy's modules (naga, as Bevy builds it), with `defs` set.
    fn compose(stubs: &[&str], source: &str, path: &str, defs: &[&str]) -> naga::Module {
        use naga_oil::compose::{
            ComposableModuleDescriptor, Composer, NagaModuleDescriptor, ShaderDefValue, ShaderLanguage, ShaderType,
        };
        let mut all: std::collections::HashMap<String, ShaderDefValue> =
            [("MATERIAL_BIND_GROUP".to_string(), ShaderDefValue::UInt(3))].into_iter().collect();
        all.extend(defs.iter().map(|d| (d.to_string(), ShaderDefValue::Bool(true))));
        let mut composer = Composer::default();
        for (i, stub) in stubs.iter().enumerate() {
            composer
                .add_composable_module(ComposableModuleDescriptor {
                    source: stub,
                    file_path: &format!("stub_{i}.wgsl"),
                    language: ShaderLanguage::Wgsl,
                    shader_defs: all.clone(),
                    ..Default::default()
                })
                .unwrap_or_else(|e| panic!("stub {i}: {e:?}"));
        }
        let module = composer
            .make_naga_module(NagaModuleDescriptor {
                source,
                file_path: path,
                shader_type: ShaderType::Wgsl,
                shader_defs: all,
                ..Default::default()
            })
            .unwrap_or_else(|e| panic!("{path} with {defs:?}: {}", e.emit_to_string(&composer)));
        let mut v = naga::valid::Validator::new(naga::valid::ValidationFlags::all(), naga::valid::Capabilities::all());
        v.validate(&module).unwrap_or_else(|e| panic!("{path} with {defs:?}: {e:?}"));
        module
    }

    /// The blend skirts' prepass (cel_blend_prepass.wgsl) compiles in each shape it is used in: depth only (a shadow
    /// pass), with the normal prepass, and with motion vectors as well. Its cut is cel.wgsl's, word for word, and
    /// both hold the constants of the Rust mirror (`surface::lattice`).
    #[test]
    fn the_blend_prepass_compiles_and_cuts_as_the_main_pass_does() {
        const STUBS: &[&str] = &[
            "#define_import_path bevy_pbr::prepass_io
            struct VertexOutput {
                @builtin(position) position: vec4<f32>,
            #ifdef NORMAL_PREPASS_OR_DEFERRED_PREPASS
                @location(2) world_normal: vec3<f32>,
            #endif
                @location(4) world_position: vec4<f32>,
            #ifdef MOTION_VECTOR_PREPASS
                @location(5) previous_world_position: vec4<f32>,
            #endif
            #ifdef VERTEX_COLORS
                @location(8) color: vec4<f32>,
            #endif
                @location(7) @interpolate(flat) instance_index: u32,
            }
            #ifdef PREPASS_FRAGMENT
            struct FragmentOutput {
            #ifdef NORMAL_PREPASS
                @location(0) normal: vec4<f32>,
            #endif
            #ifdef MOTION_VECTOR_PREPASS
                @location(1) motion_vector: vec2<f32>,
            #endif
            }
            #endif",
            "#define_import_path bevy_pbr::pbr_types
            struct StandardMaterial { base_color: vec4<f32>, uv_transform: mat3x3<f32>, flags: u32, alpha_cutoff: f32, }
            struct StandardMaterialBindings { material: u32, }
            const STANDARD_MATERIAL_FLAGS_DOUBLE_SIDED_BIT: u32 = 16u;
            const STANDARD_MATERIAL_FLAGS_UNLIT_BIT: u32 = 32u;",
            "#define_import_path bevy_pbr::pbr_bindings
            #import bevy_pbr::pbr_types::{StandardMaterial, StandardMaterialBindings}
            #ifdef BINDLESS
            @group(#{MATERIAL_BIND_GROUP}) @binding(0) var<storage> material_indices: array<StandardMaterialBindings>;
            @group(#{MATERIAL_BIND_GROUP}) @binding(10) var<storage> material_array: array<StandardMaterial>;
            #else
            @group(#{MATERIAL_BIND_GROUP}) @binding(0) var<uniform> material: StandardMaterial;
            #endif",
            "#define_import_path bevy_render::bindless
            @group(#{MATERIAL_BIND_GROUP}) @binding(1) var bindless_samplers_filtering: binding_array<sampler>;
            @group(#{MATERIAL_BIND_GROUP}) @binding(5) var bindless_textures_2d: binding_array<texture_2d<f32>>;",
            "#define_import_path bevy_pbr::pbr_functions
            struct SampleBias { mip_bias: f32, }
            fn prepare_world_normal(world_normal: vec3<f32>, double_sided: bool, is_front: bool) -> vec3<f32> {
                return select(world_normal, -world_normal, double_sided && !is_front);
            }
            fn visibility_range_dither(frag_coord: vec4<f32>, dither: i32) {}",
            "#define_import_path bevy_pbr::pbr_prepass_functions
            #import bevy_pbr::prepass_io::VertexOutput
            fn prepass_alpha_discard(in: VertexOutput) {}
            fn calculate_motion_vector(world_position: vec4<f32>, previous_world_position: vec4<f32>) -> vec2<f32> {
                return (world_position - previous_world_position).xy;
            }",
            "#define_import_path bevy_pbr::mesh_bindings
            struct Mesh { material_and_lightmap_bind_group_slot: u32, }
            @group(2) @binding(0) var<storage> mesh: array<Mesh>;",
            "#define_import_path bevy_pbr::mesh_view_bindings
            struct View { mip_bias: f32, }
            @group(0) @binding(0) var<uniform> view: View;",
        ];
        let normals = ["VERTEX_COLORS", "PREPASS_FRAGMENT", "NORMAL_PREPASS", "NORMAL_PREPASS_OR_DEFERRED_PREPASS"];
        let moving: Vec<&str> = normals.iter().copied().chain(["MOTION_VECTOR_PREPASS"]).collect();
        for defs in [&["VERTEX_COLORS"][..], &["PREPASS_PIPELINE"][..], &normals[..], &moving[..]] {
            for defs in [defs.to_vec(), [defs, &["BINDLESS"][..]].concat()] {
                let module = compose(STUBS, BLEND_PREPASS_WGSL, BLEND_PREPASS_PATH, &defs);
                assert!(module.entry_points.iter().any(|e| e.name == "fragment"), "{defs:?}");
            }
        }
        // the cut is the same text in both shaders
        let block = |src: &str| {
            let src = src.replace("\r\n", "\n");
            let (a, b) = (src.find("// BLEND-EDGE-BEGIN").expect("begin"), src.find("// BLEND-EDGE-END").expect("end"));
            src[a..b].to_string()
        };
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets").join(SHADER);
        let cel = std::fs::read_to_string(&path).expect("cel.wgsl exists");
        assert_eq!(block(&cel), block(BLEND_PREPASS_WGSL), "cel.wgsl and cel_blend_prepass.wgsl cut differently");
        for must in ["0x8da6b343u", "0xd8163841u", "0xcb1ab31fu", "0x7feb352du", "0x846ca68bu", "vec3<f32>(19.7, 7.3, 31.1)", "vec3<f32>(5.3, 41.9, 11.7)", "0.5 + 0.47 * t * inverseSqrt(1.0 + t * t)", "w < 0.03"] {
            assert!(block(&cel).contains(must), "the cut's {must} (surface.rs mirrors it)");
        }
        let cut = "if (blend_drops(in.color.a, in.world_position.xyz)) {";
        assert!(cel.contains(cut) && BLEND_PREPASS_WGSL.contains(cut));
        assert!(cel.contains("@binding(101) var<uniform> surface: Surface") && BLEND_PREPASS_WGSL.contains("@binding(101) var<uniform> surface: Surface"));
    }

    /// The cel material can be bindless, and its slots are where the shaders look: the index table at 102 holds the two
    /// blocks' places (100, 101), clear of the standard material's, and the blocks lie in arrays at 103 and 104.
    #[test]
    fn the_cel_material_is_bindless() {
        assert!(CelMaterial::bindless_slot_count().is_some(), "both halves are bindless");
        let own = Cel::bindless_descriptor().expect("bindless");
        assert_eq!(own.index_tables.len(), 1);
        assert_eq!((own.index_tables[0].indices.start.0, own.index_tables[0].indices.end.0), (100, 102));
        assert_eq!(own.index_tables[0].binding_number.0, 102);
        let blocks: Vec<_> = own.buffers.iter().map(|b| (b.bindless_index.0, b.binding_number.0, b.size)).collect();
        assert_eq!(blocks, [(100, 103, Some(4 * 16)), (101, 104, Some(7 * 16))]);
        let base = StandardMaterial::bindless_descriptor().expect("bindless");
        assert!(base.index_tables.iter().all(|t| t.indices.end.0 <= 100), "the two index tables do not meet");
        let taken: Vec<u32> = base.buffers.iter().map(|b| b.binding_number.0).collect();
        assert!(taken.iter().all(|b| *b < 100), "{taken:?}");
    }

    /// Only a mesh with vertex colours gets the skirts' prepass, and only in its prepass and shadow pipelines.
    #[test]
    fn only_a_skirts_prepass_is_swapped() {
        let prepass = |fragment: bool| {
            let mut d = RenderPipelineDescriptor::default();
            d.vertex.shader_defs = vec!["PREPASS_PIPELINE".into(), "VERTEX_COLORS".into(), "DEPTH_PREPASS".into()];
            d.fragment = fragment.then(|| FragmentState { shader_defs: vec!["NORMAL_PREPASS".into()], ..default() });
            d
        };
        // a plain mesh: untouched
        let mut d = prepass(true);
        skirt_pipeline(&mut d, false);
        assert_eq!(d, prepass(true));
        let mut d = prepass(false);
        skirt_pipeline(&mut d, false);
        assert!(d.fragment.is_none(), "a plain mesh's shadow pass keeps no fragment stage");
        // the main pass of a skirt: untouched (cel.wgsl cuts)
        let mut main = RenderPipelineDescriptor::default();
        main.vertex.shader_defs = vec!["VERTEX_COLORS".into()];
        main.fragment = Some(FragmentState::default());
        let before = main.clone();
        skirt_pipeline(&mut main, true);
        assert_eq!(main, before);
        // a skirt's prepass: the fragment shader is swapped, its defs and targets kept
        let mut d = prepass(true);
        skirt_pipeline(&mut d, true);
        let f = d.fragment.unwrap();
        assert_eq!((f.shader, f.shader_defs), (BLEND_PREPASS, vec!["NORMAL_PREPASS".into()]));
        // a skirt's depth-only pass (shadows): it gets a fragment stage with the vertex stage's defs and no targets
        let mut d = prepass(false);
        skirt_pipeline(&mut d, true);
        let f = d.fragment.unwrap();
        assert_eq!(f.shader, BLEND_PREPASS);
        assert!(f.targets.is_empty() && f.shader_defs.contains(&"VERTEX_COLORS".into()));
        // the skirts' bias: over a ground of layer 1, under what is painted on the ground (layer 2 and up)
        assert!(SKIRT_BIAS as f32 > DEPTH_BIAS_STEP && (SKIRT_BIAS as f32) < 2.0 * DEPTH_BIAS_STEP);
        assert_eq!((Paint::Sand.layer(), Paint::Rock.layer(), Paint::LineWhite.layer()), (1, 1, 3));
    }

    #[test]
    fn nothing_is_black() {
        use Paint::*;
        let all = [
            Asphalt, AsphaltPatch, Apron, ShedFloor, SpawnA, SpawnB, LineWhite, LineYellow, Joint, Rail, Steel, SteelDark,
            CraneYellow, Hazard, CabWhite, Glass, GlassClear, GlassGlint, WindowFrame, DoorDark, Cladding, CladdingRib, Trim, Plinth, Roof, Skylight, RollerDoor,
            Door, RackBlue, RackOrange, Cardboard, Wrap, Wood, WoodDark, Deck, Concrete, QuayCap, Rubber,
            ForkliftBody, Render, SignTeal, SignCoral, Lamp, Water, Shoal, Fence, FencePost, HullBlue, HullRed,
            ShipWhite, Funnel, StsBlue, Grass, Sand, Rock, HouseCream, RoofTerracotta, RoofTeal, Leaf, Trunk, TailRed,
            LeafDark, LeafLight, Blossom, Bark, Inside, Foam, Olive, OliveDark, Shell, ShellTrim, LinkGlow, CoreGlow,
            Cash, Brass, Ice, Mahogany, GrowLight, HullSeam, HullSoot, HullScorch, Ash, ScarEarth, FurrowEarth, Topsoil,
            ForestFloor, MeadowDry, Scorch, Pine, PineLight, BurntTrunk, CraterGlass, GlassCrack, Pearl, RelayTeal,
            EmergencyRed, FireCore, Flame, Smoke, SmokeShade,
        ];
        for p in all.into_iter().chain((0..8).flat_map(|i| [Box(i), BoxFrame(i), BoxGroove(i)])) {
            let [r, g, b] = p.srgb();
            assert!(r.max(g).max(b) >= 40, "{p:?} is too close to black (the ink is the darkest thing)");
        }
    }

    /// Writes the built art for the browser preview (`harbour.bin` and `harbour.json` in the folder
    /// `HARBOUR_PREVIEW` names): positions and normals (f32, Bevy frame) and indices (u32), per paint.
    #[test]
    #[ignore = "HARBOUR_PREVIEW=<folder> cargo test -p val_etf export_harbour_preview -- --ignored"]
    fn export_harbour_preview() {
        let dir = std::path::PathBuf::from(std::env::var("HARBOUR_PREVIEW").expect("HARBOUR_PREVIEW=<folder>"));
        let art = build_art();
        // the quay cranes' moving parts, posed at HARBOUR_T seconds (default 40)
        let t: f32 = std::env::var("HARBOUR_T").ok().and_then(|v| v.parse().ok()).unwrap_or(40.0);
        let mut moving = ArtMesh::default();
        for rig in cranes::rigs() {
            let pose = rig.pose(t);
            for part in cranes::Part::ALL {
                let tf = cranes::place(&rig, &pose, part);
                let mut m = cranes::part_mesh(&rig, part);
                for p in m.parts.values_mut() {
                    for v in &mut p.positions {
                        *v = tf.transform_point(Vec3::from_array(*v)).to_array();
                    }
                }
                kit::merge(&mut moving, m);
            }
        }
        // the yard crane, at the same moment of its own loop
        let pose = vetf_sim::maps::harbour_yard::crane::pose(t);
        for part in cranes::yard_parts() {
            let tf = cranes::yard_place(part, &pose);
            let mut m = cranes::yard_part_mesh(part);
            for p in m.parts.values_mut() {
                for v in &mut p.positions {
                    *v = tf.transform_point(Vec3::from_array(*v)).to_array();
                }
            }
            kit::merge(&mut moving, m);
        }
        let mut bin: Vec<u8> = Vec::new();
        let mut parts = Vec::new();
        for (far, group) in [(false, art.site), (true, art.far), (true, moving)] {
            for (paint, p) in group.parts {
                let (vo, vn) = (bin.len(), p.positions.len());
                bin.extend(p.positions.iter().flatten().flat_map(|f| f.to_le_bytes()));
                let no = bin.len();
                bin.extend(p.normals.iter().flatten().flat_map(|f| f.to_le_bytes()));
                let io = bin.len();
                bin.extend(p.indices.iter().flat_map(|i| i.to_le_bytes()));
                let e = paint.emissive();
                parts.push(serde_json::json!({
                    "paint": format!("{paint:?}"), "rgb": paint.srgb(), "rough": paint.roughness(),
                    "emissive": e.red > 0.0, "far": far, "pos": vo, "nrm": no, "idx": io, "verts": vn,
                    "count": p.indices.len(),
                }));
            }
        }
        let u = HarbourArtData::embedded().cel.uniform();
        let v = |v: Vec4| v.to_array();
        let index = serde_json::json!({ "parts": parts, "cel": v(u.bands), "warm": v(u.warm), "cool": v(u.cool), "ground": v(u.ground) });
        std::fs::write(dir.join("harbour.bin"), bin).unwrap();
        std::fs::write(dir.join("harbour.json"), index.to_string()).unwrap();
    }

    /// No two paints fight for the same pixels anywhere: the site, the surroundings, and the moving parts at a few
    /// moments (each part against the site it moves over).
    #[test]
    fn no_faces_flicker() {
        let art = build_art();
        let mut bad = art.site.fighting_faces(100_000);
        bad.extend(art.far.fighting_faces(100_000));
        // grouped by the pair of paints, with a few places each
        let mut by: std::collections::BTreeMap<String, Vec<String>> = Default::default();
        for b in &bad {
            let (pair, at) = b.split_once(" at ").unwrap_or((b, ""));
            let at = if by.is_empty() { at } else { at.split(" (").next().unwrap_or(at) };
            let mut k: Vec<&str> = pair.split(" / ").collect();
            k.sort();
            by.entry(k.join(" / ")).or_default().push(at.to_string());
        }
        let report: Vec<String> =
            by.iter().map(|(k, v)| format!("{k}: {} e.g. {}", v.len(), v.iter().take(4).cloned().collect::<Vec<_>>().join(" "))).collect();
        assert!(bad.is_empty(), "{} fights:\n{}\nfirst: {:?}", bad.len(), report.join("\n"), &bad[..bad.len().min(3)]);
    }

    /// The pieces of the shadow glitches the playtest found (the yard crane's rails with their base plates and clips,
    /// the quay's yellow edge line by the coping and the bollards, the fence panels, posts and rails by the road) are
    /// in the faces the flicker check reads: a copy of each repainted in another paint of its layer, laid on it, is
    /// caught. And nothing fights where the site and the port round it meet either (each group alone misses that:
    /// they are separate meshes, but they share one depth buffer).
    #[test]
    fn the_rail_quay_line_and_fence_are_checked_and_do_not_flicker() {
        let art = build_art();
        // (the group, the paint, a paint of the same layer to repaint a copy with)
        let cases = [
            (&art.site, Paint::Rail, Paint::Hazard),
            (&art.site, Paint::SteelDark, Paint::Joint),
            (&art.site, Paint::Joint, Paint::Trim),
            (&art.site, Paint::LineYellow, Paint::LineWhite),
            (&art.site, Paint::QuayCap, Paint::Trim),
            (&art.far, Paint::Fence, Paint::Concrete),
            (&art.far, Paint::FencePost, Paint::Hazard),
        ];
        for (group, paint, twin) in cases {
            assert_eq!(paint.layer(), twin.layer(), "{paint:?} / {twin:?}");
            let part = group.parts.get(&paint).unwrap_or_else(|| panic!("{paint:?} is drawn"));
            assert!(!part.indices.is_empty(), "{paint:?}");
            let mut copy = ArtMesh::default();
            copy.parts.insert(twin, part.clone());
            let mut both = ArtMesh::default();
            both.parts.insert(paint, part.clone());
            both.append(&copy);
            assert!(!both.fighting_faces(1).is_empty(), "the check does not see {paint:?}'s faces");
        }
        let mut all = art.site.clone();
        all.append(&art.far);
        let bad = all.fighting_faces(20);
        assert!(bad.is_empty(), "the site against the port round it: {bad:#?}");
    }

    /// The painted ground lines are never drawn over what stands on them (playtest 2026-12: the road and terminal
    /// lines showed through the trucks driving over them). The paint layers' depth bias, at the top layer, moves a
    /// piece toward the eye by under 2 mm anywhere on the map and under 4 mm at 300 m; its lift is under a centimetre;
    /// and every piece of a layered paint lying on the ground is cut to [`mesh::TILE_M`], which that bound needs.
    #[test]
    fn the_paint_bias_stays_a_hairs_width() {
        let top = [Paint::LineYellow, Paint::LineWhite, Paint::Rail, Paint::QuayCap].map(Paint::layer);
        let steps = *top.iter().max().unwrap() as f32 * DEPTH_BIAS_STEP;
        // the eye is at least a metre over the ground (crouched), so no ground piece is nearer than that
        for at in [2.0, 5.0, 10.0, 30.0, 60.0, 100.0, 150.0, 300.0] {
            let nearest = (at - mesh::TILE_M).max(1.0);
            let b = paint_bias_m(steps, nearest, at);
            assert!(b < if at <= 150.0 { 0.002 } else { 0.004 }, "{at} m: {:.2} mm", b * 1e3);
        }
        assert!(mesh::mark_lift(Paint::LineWhite) < 0.01 && mesh::mark_lift(Paint::Asphalt) > 0.002);
        // the old bias on the 445 m road line seen from 12 m: 15 cm up into a truck 100 m out
        assert!(paint_bias_m(1500.0, 12.0, 100.0) > 0.1);

        let art = build_art();
        for (group, m) in [("site", &art.site), ("port", &art.far)] {
            for (&paint, part) in m.parts.iter().filter(|(p, _)| p.layer() > 0) {
                for t in part.indices.chunks(3) {
                    let p = [t[0], t[1], t[2]].map(|i| mesh::to_design(Vec3::from_array(part.positions[i as usize])));
                    // on the ground of the site and the port (not the hills south of the port: 20 m cells of
                    // terrain, Sand and Rock, far from anything that drives or walks)
                    if p.iter().any(|v| v.z.abs() > 0.1 || v.y < -60.5) {
                        continue;
                    }
                    let (lo, hi) = (p[0].min(p[1]).min(p[2]), p[0].max(p[1]).max(p[2]));
                    let long = (hi - lo).truncate().max_element();
                    assert!(long <= mesh::TILE_M + 1e-3, "{group}: a {long} m piece of {paint:?} at {lo}");
                }
            }
        }
        // a long mark and a long layered box are cut; a short one and a box of the ground's own layer are not
        let mut m = ArtMesh::default();
        m.mark(Paint::LineWhite, 0.0, 0.0, 445.0, 0.15, 0.0);
        assert_eq!(m.triangles(), 2 * 56);
        let mut m = ArtMesh::default();
        m.mark(Paint::LineWhite, 0.0, 0.0, 7.0, 0.15, 0.0);
        assert_eq!(m.triangles(), 2);
        let mut m = ArtMesh::default();
        m.cuboid(Paint::Asphalt, Vec3::ZERO, Vec3::new(100.0, 1.0, 1.0));
        assert_eq!(m.triangles(), 12);
        let mut m = ArtMesh::default();
        m.cuboid(Paint::Rail, Vec3::ZERO, Vec3::new(20.0, 0.05, 0.03));
        // 3 tiles along x on the four long faces, the two ends whole
        assert_eq!(m.triangles(), 2 * (4 * 3 + 2));
        let (lo, hi) = m.bounds().unwrap();
        assert_eq!((lo, hi), (Vec3::ZERO, Vec3::new(20.0, 0.05, 0.03)));
    }

    #[test]
    fn it_only_draws_harbour_yard() {
        assert!(is_harbour("harbour_yard"));
        assert!(!is_harbour("showhome_v3"));
    }
}
