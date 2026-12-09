//! LANTERN REEF: the underwater city on the ocean moon (design/maps/deep_city/MAP.md; the name is DIRECTION_LOG 52's).
//!
//! A hub dome (the Commons, with the Glass Lift) and four glass spokes to the Greenhouse, the Archive, the Bubbles and
//! the Wet Dock; the Dry Dock, the Pipe Gallery and the Ventworks on the south arc; the Undercroft ring under it all;
//! and the seabed round it (kelp, reef, sand flats, the vent field, the wreck). Inside the domes it is dry and fast;
//! outside, frames walk the seabed slowly with floaty jumps and no jetpack ([`water`]).
//!
//! - [`layout`]: the plan's numbers; [`geom`]: convex plan shapes and the prisms (one brush, one piece of art each).
//! - The city ([`city`]) and the seabed ([`seabed`]) are built into a [`Kit`], which tags every brush with what it is
//!   ([`Role`], [`Dist`]) for the art (`val_etf::new_maps::lantern_reef`), so the art draws exactly the collision.
//! - [`movers`]: the scripted movers on the match tick (the Glass Lift, the Mule, the carousels, the Undercroft's
//!   doors and sea gates, the breach's seals and weak panels), through `maps::scripted_at`.
//! - [`breach`]: the signature system (M13): a seed-drawn breach floods a street and brings a wave of LAMPREYs.
//! - [`water`]: where the water is at a tick and what it does to a frame.
//! - [`raid`]: the extraction features as data (insertions, extracts, the boss, the machines, the container spots).

// The simulation's modules under the paths this map's code was written with (it was `vetf_sim::maps::new_maps::<map>`;
// `crate::data` is the map's own data module, so the game's numbers are `vetf_sim::data`).
#[allow(unused_imports)]
use vetf_sim::{ai, bot, build_mode, frontline, input, level, map_env, maps, movement, penetration, raid_clock, rng};

pub mod breach;
mod city;
pub mod data;
pub mod fill;
pub mod geom;
pub mod layout;
pub mod movers;
pub mod raid;
mod seabed;
pub mod water;

#[cfg(test)]
mod env_tests;
#[cfg(test)]
mod tests;

use crate::level::Level;
use crate::movement::collision::{Brush, BrushKind, CollisionWorld, Look};
use geom::{Poly, Prism};
use glam::Vec3;
use std::sync::OnceLock;

pub const MAP_ID: &str = "lantern_reef";
/// The map card's name (from the data, so a rename is one edit there).
pub fn display_name() -> &'static str {
    &data::ReefData::get().name
}

/// Which part of the city a piece belongs to (its palette).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Dist {
    Seabed,
    Commons,
    Greenhouse,
    Archive,
    Bubbles,
    Ventworks,
    WetDock,
    DryDock,
    Undercroft,
    /// The glass spokes, galleries and their nodes.
    Tubes,
    /// The fill pieces (`lantern_reef.ron` `pieces`), wherever they stand.
    Fill,
}

/// What a brush is, for the art kit, which models each in exactly its prism.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Role {
    /// The sand, the reef's slope and plateau.
    Sand,
    Reef,
    Rock,
    Coral,
    /// A dome's or building's base below its floor (its top is the floor).
    Plinth,
    /// Pressure glass: a dome's upright panels and its roof rings, a tube's walls and roof.
    Glass,
    GlassRoof,
    /// Floors on stilts (tubes, nodes) and their stilts.
    Deck,
    Stilt,
    /// Concrete: building walls and roofs, the Undercroft.
    Wall,
    Roof,
    Floor,
    /// Ramps and stairs (wet porch ramps too).
    Ramp,
    Stair,
    Railing,
    /// The Commons: the Arcade's shop walls and the promenade block, the pond's rim and floor, the island, bridges.
    ShopWall,
    Promenade,
    PondRim,
    PondFloor,
    Island,
    Bridge,
    Planter,
    TreeTrunk,
    /// The Glass Lift's cage posts and sleeve (static).
    LiftCage,
    LiftSleeve,
    /// The Greenhouse: grow beds, rack posts, the gantry.
    GrowBed,
    RackPost,
    Gantry,
    /// Interiors.
    Counter,
    Bench,
    Lockers,
    Drawers,
    Crates,
    CargoPod,
    Turbine,
    Catwalk,
    MembraneRack,
    Machinery,
    /// The Pelican (the Dry Dock's research sub) and its cradle.
    Pelican,
    Cradle,
    /// Outside: the Pipe Road's pipe and saddles, valve housings, anchor blocks, the wreck, the bells, capsules.
    Pipe,
    Saddle,
    Valve,
    AnchorBlock,
    WreckHull,
    Bell,
    Capsule,
    // the movers (`movers`)
    LiftCar,
    LiftRail,
    LiftGate,
    MuleHull,
    MuleSail,
    MuleHold,
    MuleHatch,
    Tray,
    StairDoor,
    SeaGate,
    SealDoor,
    WeakPanel,
    /// A fill piece (cover, furniture: [`fill`]); its paint is the piece's.
    Fill,
}

/// One drawn brush: what it is, where in the city, its look and its prism (design frame).
#[derive(Debug, Clone, PartialEq)]
pub struct Piece {
    pub role: Role,
    pub dist: Dist,
    pub look: Look,
    pub prism: Prism,
    /// A builder palette paint (`builder.ron`), for the fill pieces; `None`: painted by role and district.
    pub paint: Option<String>,
}

/// The art's view of the map: every drawn static brush as a piece, in the order of the level's drawn brushes.
#[derive(Debug, Clone, Default)]
pub struct ReefArt {
    pub pieces: Vec<Piece>,
}

/// The level being built and the art's record of it.
pub(crate) struct Kit {
    pub world: CollisionWorld,
    pub art: ReefArt,
    pub dist: Dist,
    pub cells: Vec<water::Cell>,
}

impl Kit {
    fn new() -> Self {
        Self { world: CollisionWorld::default(), art: ReefArt::default(), dist: Dist::Seabed, cells: Vec::new() }
    }

    /// A solid prism (drawn, stops players and bullets).
    pub fn prism(&mut self, role: Role, look: Look, p: Prism) {
        if !p.is_solid() {
            return;
        }
        self.world.push(p.brush(BrushKind::Solid, look));
        self.art.pieces.push(Piece { role, dist: self.dist, look, prism: p, paint: None });
    }

    /// A prism in a builder paint: drawn, and solid unless `collides` is false (a picture only).
    pub fn painted(&mut self, role: Role, look: Look, paint: &str, p: Prism, collides: bool) {
        if !p.is_solid() {
            return;
        }
        if collides {
            self.world.push(p.brush(BrushKind::Solid, look));
        }
        self.art.pieces.push(Piece { role, dist: self.dist, look, prism: p, paint: Some(paint.into()) });
    }

    /// A flat solid on a footprint from `z0` to `z1`.
    pub fn solid(&mut self, role: Role, look: Look, pts: Poly, z0: f32, z1: f32) {
        self.prism(role, look, Prism::flat(pts, z0, z1));
    }

    /// Pressure glass: drawn see-through, never breaks, stops all but rifles and up (`glass_tough`, DESIGN_DELTAS 106).
    pub fn glass(&mut self, role: Role, p: Prism) {
        if !p.is_solid() {
            return;
        }
        self.world.push(p.brush(BrushKind::Solid, Look::Glass).with_phys(crate::penetration::Phys::GlassTough));
        self.art.pieces.push(Piece { role, dist: self.dist, look: Look::Glass, prism: p, paint: None });
    }

    /// An invisible player clip (bounds, the ceiling).
    pub fn clip(&mut self, pts: Poly, z0: f32, z1: f32) {
        let p = Prism::flat(pts, z0, z1);
        if p.is_solid() {
            self.world.push(p.brush(BrushKind::PlayerClip, Look::Invisible));
        }
    }

    pub fn cell(&mut self, c: water::Cell) {
        self.cells.push(c);
    }
}

/// The built map, its art and its water cells (built once; the level is cloned from it).
struct Built {
    level: Level,
    art: ReefArt,
    cells: Vec<water::Cell>,
}

fn built() -> &'static Built {
    static BUILT: OnceLock<Built> = OnceLock::new();
    BUILT.get_or_init(|| {
        let mut k = Kit::new();
        seabed::build(&mut k);
        city::build(&mut k);
        fill::build(&mut k);
        let spawns = raid::team_spawns();
        let Kit { world, art, cells, .. } = k;
        let level = Level {
            name: MAP_ID.into(),
            world,
            ziplines: city::ziplines(),
            spawns,
            kill_y: layout::KILL_Z,
            doors: vec![],
        };
        Built { level, art, cells }
    })
}

/// The playable level.
pub fn build() -> Option<Level> {
    let b = built();
    // a fresh world (a clone would share the built one's movers), its movers posed at the start
    let mut world = CollisionWorld::default();
    world.brushes = b.level.world.brushes.clone();
    world.build_index();
    let level = Level { world, ..b.level.clone() };
    let (brushes, _) = movers::brushes_at(0, 60.0);
    level.world.set_scripted(brushes, vec![]);
    Some(level)
}

/// The level and what its art draws.
pub fn build_art() -> (Level, ReefArt) {
    (build().expect("lantern reef builds"), built().art.clone())
}

/// How finely a bullet's ray is sampled for water (metres): the precision of where it enters and leaves, not a rule.
const BULLET_WATER_STEP_M: f32 = 0.5;

/// The map's environment hooks ([`crate::map_env`]; BUILD_NOTES requests 2 and 3, DIRECTION_LOG 60): the water at a
/// player's feet in movement (wading, the seabed rules), deep water wearing the seal (`water.deep`'s `deep_seal_s`,
/// `deep_seal_recover_s`, `deep_shorts_hp_per_s`), and bullets in water (`water.bullet_loss_per_m`, `bullet_stop_m`).
pub fn env_hooks() -> crate::map_env::EnvHooks {
    let w = &data::ReefData::get().water;
    crate::map_env::EnvHooks {
        at: Some(environment_at),
        seal: Some(crate::map_env::SealSpec {
            seal_s: w.deep.deep_seal_s,
            recover_s: w.deep.deep_seal_recover_s,
            hp_per_s: w.deep.deep_shorts_hp_per_s,
        }),
        water_along: Some(water_along),
    }
}

/// The water's effect ([`water::effect_at`]) at feet `feet` (Bevy frame) as the controller and the seal take it.
pub fn environment_at(feet: Vec3, raid: &crate::raid_clock::RaidTime) -> crate::map_env::MapEnv {
    let e = water::effect_at(water::design(feet), raid.seconds(), breach::schedule().as_ref());
    crate::map_env::MapEnv {
        movement: crate::map_env::MoveEffect {
            speed_mult: e.speed_mult,
            gravity_mult: e.gravity_mult,
            terminal_mps: e.terminal_mps,
            no_jetpack: e.no_jetpack,
            no_slide: e.no_slide,
            no_sprint: false,
            fall_damage: e.fall_damage,
            push: Vec3::ZERO,
        },
        exposed: e.depth == water::Depth::Under,
        ..crate::map_env::MapEnv::NONE
    }
}

/// The water along a bullet's ray (Bevy frame): where it is under a water line ([`water::surface_at`]).
pub fn water_along(
    origin: Vec3,
    dir: Vec3,
    len: f32,
    raid: &crate::raid_clock::RaidTime,
) -> Option<crate::map_env::WaterRay> {
    let w = &data::ReefData::get().water;
    let (t, schedule, cells) = (raid.seconds(), breach::schedule(), cells());
    let wet = |p: Vec3| {
        let d = water::design(p);
        d.z < water::surface_at(cells, d, t, schedule.as_ref())
    };
    let spans = crate::map_env::sample_water(origin, dir, len, BULLET_WATER_STEP_M, w.bullet_stop_m, wet);
    (!spans.is_empty()).then(|| crate::map_env::WaterRay {
        spans,
        rules: crate::map_env::BulletWater { loss_per_m: w.bullet_loss_per_m, stop_m: w.bullet_stop_m },
    })
}

/// The water cells (dry rooms and their water lines): see [`water`].
pub fn cells() -> &'static [water::Cell] {
    &built().cells
}

/// The map's scripted movers at `raid` (ticks since the raid started, the rate and the raid's seed:
/// `crate::raid_clock`), with how far each moved since the tick before. The seed is not used yet (the flood's phase
/// could shift with it: BUILD_NOTES request 6).
pub fn scripted_at(raid: &crate::raid_clock::RaidTime) -> Option<(Vec<Brush>, Vec<Vec3>)> {
    Some(movers::brushes_at(raid.tick, raid.hz))
}

/// The map's raid: its plan, gate and riders, as the registry hands them to `vetf_sim::raid`.
pub mod raid_plan;

/// The map as the simulation's map registry knows it (`vetf_sim::maps::registry`).
pub static DEF: crate::maps::registry::MapDef = crate::maps::registry::MapDef {
    id: MAP_ID,
    build,
    scripted_at,
    env_hooks,
    raid_plan: Some(raid_plan::plan),
    ..crate::maps::registry::MapDef::NONE
};

/// Registers the map with the simulation (again is a no-op).
pub fn register() {
    crate::maps::registry::register(&DEF);
}
