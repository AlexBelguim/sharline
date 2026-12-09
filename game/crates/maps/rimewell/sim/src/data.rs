//! RIMEWELL's numbers: `game/assets/data/new_maps/rimewell.ron`, embedded (every gameplay number lives in data).

use serde::Deserialize;

const RON: &str = include_str!("../../../../../assets/data/new_maps/rimewell.ron");

/// The whole file.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct Data {
    pub raid_s: u32,
    pub whiteout: WhiteoutData,
    pub power: PowerData,
    pub turret: TurretData,
    pub thin_ice: ThinIceData,
    pub features: Features,
    /// The story layout's terrain (design/maps/ice_station/STORY_LAYOUT.md 10, 14): what `ground` adds to the shelf.
    pub terrain: Terrain,
    /// The two lifts (STORY_LAYOUT 6.1), driven by `movers`.
    pub lifts: Vec<LiftData>,
    /// The snowcat train (MAP.md 7.2; STORY_LAYOUT 8.1): its haul loop and stops.
    pub train: TrainData,
    /// The story layout's own rules, which the tests hold (STORY_LAYOUT 3-4): places, nests, lanes, spacing.
    pub story: Story,
    /// The fill pass (cover on the routes, furniture in the halls), in the builder's blockout fields
    /// (design/systems/BUILDER_MODE.md), so moving it into the builder layer later is a copy.
    #[serde(default)]
    pub fill: Vec<FillPiece>,
    /// The art's own numbers (the snow's light, the halls' work lamps).
    pub art: ArtData,
}

/// RIMEWELL's art numbers: the cel light's tints on this map (cold: the snow must never read as sand) and the halls'
/// work lamps.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
pub struct ArtData {
    /// The cel material's tint in full sun and in shadow (factors near 1; harbour_art.ron's `cel` on other maps).
    pub cel_warm: (f32, f32, f32),
    pub cel_cool: (f32, f32, f32),
    pub hall_lamps: HallLamps,
}

/// The work lamps under the Cat Barn's and the drill house's roofs (point lights, no shadows).
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
pub struct HallLamps {
    /// Light on the floor right under a lamp, `at_m` below it.
    pub lux: f32,
    pub at_m: f32,
    pub range_m: f32,
    /// How far under the lamp the light hangs (so the floor takes it, not the ceiling).
    pub drop_m: f32,
    /// Linear RGB.
    pub color: (f32, f32, f32),
}

impl HallLamps {
    /// Bevy's point-light lumens for `lux` at `at_m` metres.
    pub fn lumens(&self) -> f32 {
        self.lux * self.at_m * self.at_m * 4.0 * std::f32::consts::PI
    }
}

/// One fill piece: a builder blockout piece (design/systems/BUILDER_MODE.md). RIMEWELL takes `box` and `wall` turned
/// in quarter turns (its collision is axis-aligned boxes); its paint picks what the kit draws ([`FillPiece::kind`]).
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct FillPiece {
    /// Stable, unique.
    pub id: String,
    pub shape: String,
    /// The ground-centre pivot (design frame): the middle of its bottom face; z is its bottom.
    /// (A list, `[x, y, z]`, as the builder writes it.)
    pub position: Vec<f32>,
    /// Local X width, Y depth, Z height.
    pub dimensions_m: Vec<f32>,
    #[serde(default)]
    pub yaw_deg: f32,
    #[serde(default = "grey")]
    pub paint: String,
    #[serde(default = "yes")]
    pub collides: bool,
}

fn grey() -> String {
    "grey".into()
}

fn yes() -> bool {
    true
}

/// What a fill piece is drawn as, from its builder paint.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum FillKind {
    /// `white`: a snow drift (a rounded mound).
    Drift,
    /// `grey`: a snow-capped rock.
    Boulder,
    /// `sheet`: a block of pressure-ridge ice.
    IceBlock,
    /// `wood`: crates on a pallet.
    Crates,
    /// `metal`: a pipe or steel rack.
    Rack,
    /// `dark`: a workbench.
    Workbench,
    /// Any other paint: furniture (lockers, shelves, desks, tables), containers, huts and drums by their size.
    Furniture,
    /// An id with `snowcat`: a parked snowcat.
    Snowcat,
    /// An id with `windfence`: a slatted wind fence on posts.
    WindFence,
    /// An id with `tyre_rack` or `track_rack`: a rack of tyres or of spare tracks.
    TyreRack,
    TrackRack,
    /// An id with `winch`: a cargo winch; `cargo_net`: crates under a net; `toolcart`: a tool cart; `engine`: a spare
    /// engine on its stand; `wing_panel`: a wing section on trestles.
    Winch,
    CargoNet,
    ToolCart,
    EngineStand,
    WingPanel,
}

impl FillPiece {
    pub fn kind(&self) -> FillKind {
        // the builder has no vehicles or fences: the id names them (a builder field, so it survives the move)
        for (word, kind) in [
            ("snowcat", FillKind::Snowcat),
            ("windfence", FillKind::WindFence),
            ("tyre_rack", FillKind::TyreRack),
            ("track_rack", FillKind::TrackRack),
            ("winch", FillKind::Winch),
            ("cargo_net", FillKind::CargoNet),
            ("toolcart", FillKind::ToolCart),
            ("engine", FillKind::EngineStand),
            ("wing_panel", FillKind::WingPanel),
        ] {
            if self.id.contains(word) {
                return kind;
            }
        }
        match self.paint.as_str() {
            "white" => FillKind::Drift,
            "grey" => FillKind::Boulder,
            "sheet" => FillKind::IceBlock,
            "wood" => FillKind::Crates,
            "metal" => FillKind::Rack,
            "dark" => FillKind::Workbench,
            _ => FillKind::Furniture,
        }
    }

    /// Whether it is meant to stand half sunk in the snow (an id with `buried`: a drifted-in container).
    pub fn buried(&self) -> bool {
        self.id.contains("buried")
    }

    /// Its footprint (x0, y0, x1, y1) after its quarter turn.
    pub fn footprint(&self) -> (f32, f32, f32, f32) {
        let (x, y) = (self.position[0], self.position[1]);
        let (mut sx, mut sy) = (self.dimensions_m[0], self.dimensions_m[1]);
        if (self.yaw_deg.rem_euclid(180.0) - 90.0).abs() < 1.0 {
            std::mem::swap(&mut sx, &mut sy);
        }
        (x - sx / 2.0, y - sy / 2.0, x + sx / 2.0, y + sy / 2.0)
    }
}

impl Data {
    /// The map's data, shared (no copy): what `ground::height` reads at every sample.
    pub fn shared() -> std::sync::Arc<Self> {
        vetf_sim::maps::data::load::<Self>("rimewell", RON)
    }

    /// The map's data through the maps' data store (`vetf_sim::maps::data`): the built-in copy, or the asset
    /// folder's file in a capture session, which reloads it when it changes.
    pub fn embedded() -> Self {
        (*vetf_sim::maps::data::load::<Self>("rimewell", RON)).clone()
    }
}

/// 7.1 The whiteout's cycle (MAP.md): whole seconds, each range drawn uniformly per cycle from the raid seed.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
pub struct WhiteoutData {
    pub first_clear_s: (u32, u32),
    pub clear_s: (u32, u32),
    pub warning_s: u32,
    pub build_up_s: u32,
    pub whiteout_s: (u32, u32),
    pub clearing_s: u32,
    pub clear_visibility_m: f32,
    pub storm_visibility_m: f32,
    pub storm_fog_start_m: f32,
    pub fog_color: (f32, f32, f32),
    pub glow_through_m: f32,
    pub muzzle_glow_m: f32,
    pub footstep_noise_mult: f32,
    pub extract_time_mult: f32,
    pub net_cull_margin_m: f32,
    pub shot_reveal_s: f32,
    pub drones_grounded: bool,
}

/// Where the breaker stands.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Deserialize, serde::Serialize)]
pub enum Breaker {
    Off,
    Full,
}

/// 7.4 Station power.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
pub struct PowerData {
    pub start: Breaker,
    pub hold_s: f32,
    pub cooldown_s: f32,
    pub spin_up_s: f32,
    pub x4_warm_up_s: f32,
    pub horn_radius_m: f32,
}

/// The station turrets' reach.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
pub struct TurretData {
    pub arc_deg: f32,
    pub range_m: f32,
}

/// 7.6 Thin ice over the leads.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
pub struct ThinIceData {
    pub panel_m: f32,
    pub break_radius_m: f32,
    pub new_ice_break_radius_m: f32,
    pub slush_depth_m: f32,
    pub slush_speed_mps: f32,
    pub refreeze_s: f32,
    pub new_ice_s: f32,
}

/// A line on the plan with a width and a height or depth (a swale, a bank, a berm).
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct Fold {
    pub id: String,
    pub line: Vec<(f32, f32)>,
    pub width_m: f32,
    /// How high it stands (a bank) or how deep it lies (a swale).
    pub height_m: f32,
}

/// A way through the ice cliff cut along a line (the Cut, the Gully): its floor is `z_top` for the first `flat_m`,
/// then falls evenly to the sea ice at the line's end. South of the cliff it is a trench in the shelf; north of it a
/// ramp on the sea ice with a ploughed bank `bank_m` high and `bank_w_m` wide on each side.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct CliffWay {
    pub id: String,
    pub line: Vec<(f32, f32)>,
    pub width_m: f32,
    pub z_top: f32,
    pub flat_m: f32,
    /// How wide the trench's walls slope back (m).
    pub wall_m: f32,
    pub bank_m: f32,
    pub bank_w_m: f32,
}

/// The East Slump: where the cornice fell. The rim steps back `notch_m` between `x0` and `x1`, and the fallen blocks
/// lie below in `steps` (each a height and how far north it runs), a jet apart.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct Slump {
    pub x0: f32,
    pub x1: f32,
    pub notch_m: f32,
    pub steps: Vec<(f32, f32)>,
}

/// The rim's snow lip (a wind cornice): `height_m` at the cliff's edge, fading out `width_m` south of it; none at
/// the `gaps` (x spans: the ways down and the lifts).
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct RimLip {
    pub height_m: f32,
    pub full_m: f32,
    pub width_m: f32,
    pub gaps: Vec<(f32, f32)>,
    pub gap_ease_m: f32,
}

/// A road or track: `in_use` ones are packed and ploughed (the train still runs them), the others have drifted over.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct Road {
    pub id: String,
    pub name: String,
    pub in_use: bool,
    pub width_m: f32,
    pub line: Vec<(f32, f32)>,
}

/// A rock bump (the knoll's shoulders) or a flat ledge: centre, radius, top height.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
pub struct Knob {
    pub at: (f32, f32),
    pub r: f32,
    pub z: f32,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct Terrain {
    pub rim_lip: RimLip,
    /// The Pier Lift's bay: a notch in the rim down to the sea ice (x0, y0, x1, y1; open to the north).
    pub lift_bay: (f32, f32, f32, f32),
    pub ways: Vec<CliffWay>,
    pub slump: Slump,
    pub swales: Vec<Fold>,
    /// Drift banks, cargo berms, spoil berms: raised snow.
    pub banks: Vec<Fold>,
    pub shoulders: Vec<Knob>,
    pub ledges: Vec<Knob>,
    pub roads: Vec<Road>,
    /// Glare ice: ellipses (centre x, y, radii).
    pub blue_ice: Vec<(f32, f32, f32, f32)>,
    /// The blowout fan: brine-glazed ice from the well to the rim (an outline).
    pub fan: Vec<(f32, f32)>,
    /// Flat pads the story layout adds: (x0, y0, x1, y1), height, blend margin.
    pub pads: Vec<((f32, f32, f32, f32), f32, f32)>,
}

/// Where a lift's car waits when the raid starts.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Deserialize)]
pub enum LiftStart {
    Bottom,
    Top,
}

/// How a lift's car is boarded.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
pub enum LiftDoor {
    Ends,
    West,
}

/// One lift (STORY_LAYOUT 6.1): it runs only on FULL power, a cycle counted from the moment the power reaches FULL.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct LiftData {
    /// The id its kit car carries as `mover`.
    pub id: String,
    pub name: String,
    /// The car's deck: its middle (x, y) and its size along x and y.
    pub at: (f32, f32),
    pub size_m: (f32, f32),
    pub deck_m: f32,
    pub bottom_z: f32,
    pub top_z: f32,
    pub speed_mps: f32,
    pub open_s: f32,
    pub horn_lead_s: f32,
    pub horn_radius_m: f32,
    pub starts: LiftStart,
    /// Rails and gates stand this high over the deck; the cage's roof this high (0: an open deck).
    pub rail_m: f32,
    pub roof_m: f32,
    /// Where it is boarded: a freight deck's two ends (it lies along y), or a cage's west side.
    pub door: LiftDoor,
    /// The car's load, carried with it: boxes (x0, y0, x1, y1, height) relative to the deck's middle.
    #[serde(default)]
    pub load: Vec<(f32, f32, f32, f32, f32)>,
}

/// The snowcat train: a tractor and sledges on the haul loop.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct TrainData {
    pub speed_mps: f32,
    /// The loop (closed: the last point joins the first).
    pub haul_loop: Vec<(f32, f32)>,
    /// Stops: (x, y) on the loop and the seconds it waits there.
    pub stops: Vec<((f32, f32), f32)>,
    /// Its cars from the front: (length, width, height), and the gap between two.
    pub cars: Vec<(f32, f32, f32)>,
    pub gap_m: f32,
    /// Its collision samples its path this often (m): a car is a row of boxes.
    pub box_m: f32,
    /// Where the train's kit pieces are placed in the dressing: its nose (x, y) and its heading (design degrees).
    pub siding: (f32, f32),
    pub siding_yaw_deg: f32,
}

/// A sniper nest (STORY_LAYOUT 4): where the eye is, the way its cone faces (design degrees) and its half angle and
/// reach.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct Nest {
    pub id: String,
    pub name: String,
    pub eye: (f32, f32, f32),
    pub facing_deg: f32,
    pub half_deg: f32,
    pub range_m: f32,
}

/// A place on the plan: a big one (a rect) or a small one (a point).
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct Place {
    pub id: String,
    pub name: String,
    pub at: (f32, f32),
    /// A big place's half size (x, y); a small place has none.
    #[serde(default)]
    pub half: Option<(f32, f32)>,
    /// What kind of small place it is (no kind more than `max_per_kind` times).
    #[serde(default)]
    pub kind: String,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct Story {
    /// The one wind (the compass bearing it blows from), as the dressing's `env`.
    pub wind_from_deg: f32,
    pub nests: Vec<Nest>,
    /// A nest's cone may hold this many big places at most.
    pub nest_max_places: usize,
    pub places: Vec<Place>,
    /// The declared long lanes: (a, b).
    pub lanes: Vec<((f32, f32), (f32, f32))>,
    /// No point of a road or hand line is further than this from a place, outside the lanes (`lane_clear_m` wide).
    pub route_place_within_m: f32,
    pub lane_clear_m: f32,
    /// Two small places keep this far apart, but for the `close_pairs` (same road stop).
    pub small_apart_m: f32,
    pub close_pairs: Vec<(String, String)>,
    pub max_per_kind: usize,
    /// Nowhere on the shelf or sea ice is further than this from a place, outside the open zones' middles.
    pub nowhere_further_m: f32,
}

/// The two spawn halves (MAP.md section 9).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Deserialize)]
pub enum Side {
    Sea,
    Land,
}

/// What opens an extract (MAP.md section 8).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Deserialize)]
pub enum ExtractKind {
    Always,
    /// Open for a while after each core pull.
    AfterCorePull,
    /// Open on FULL station power, after its warm-up.
    StationPower,
    /// Needs a relay fuse, used up.
    RelayFuse,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct Insertion {
    pub id: String,
    pub name: String,
    pub side: Side,
    /// x0, y0, x1, y1.
    pub rect: (f32, f32, f32, f32),
    pub z: f32,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct Extract {
    pub id: String,
    pub name: String,
    pub at: (f32, f32, f32),
    pub radius_m: f32,
    pub kind: ExtractKind,
    /// The side it is always open for (`None`: everyone, on its condition).
    pub for_side: Option<Side>,
    /// Only for a frame with this upgrade (FRAME_UPGRADES 7.4: X6 needs ICE SPIKES).
    #[serde(default)]
    pub requires_upgrade: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct BossSpawn {
    pub at: (f32, f32, f32),
    pub weight: f32,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct Boss {
    pub name: String,
    pub chance: f32,
    pub spawns: Vec<BossSpawn>,
    pub patrol: Vec<(f32, f32, f32)>,
    /// It never leaves this plan rect (x0, y0, x1, y1).
    pub leash: (f32, f32, f32, f32),
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct MachineGroup {
    pub kind: String,
    pub name: String,
    pub count: u32,
    pub groups: u32,
    pub zone: (f32, f32, f32, f32),
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct TurretSpot {
    pub id: String,
    pub at: (f32, f32, f32),
    pub yaw_deg: f32,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct Features {
    pub insertion: Vec<Insertion>,
    pub extracts: Vec<Extract>,
    pub boss: Boss,
    pub machines: Vec<MachineGroup>,
    pub turrets: Vec<TurretSpot>,
}
