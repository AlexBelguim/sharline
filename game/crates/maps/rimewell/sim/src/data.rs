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
