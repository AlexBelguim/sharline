//! Lootable containers in the ink-and-cel kit (DIRECTION_LOG 46-49): flat paint per part, chunky bevelled shapes,
//! the small parts that make a box read (latches, hinges, handles, stencils) modelled, not painted. A general set for
//! every map, and three per map that belong to that map alone.
//!
//! **Every moving part opens and closes on its own** (DIRECTION_LOG 53): each lid, door leaf, drawer, hatch, pane and
//! cap is a [`PartSpec`] with its [`Motion`] (a hinge's pivot, axis and angle, a drawer's slide, or a soft change of
//! look that swaps as it starts to open) and the compartment ("space") it opens. A builder registers its parts on a
//! [`Rig`] and draws each piece through its part's pose ([`Pz`]):
//! - [`mesh`] poses the whole container in one mesh: shut, or the catalogue's open look ([`State`]: each part at its
//!   `show` openness), or any openness per part ([`mesh_posed`]);
//! - [`rig`] splits it for the game: the body (hollow, with what lies inside) and, per part, its moving mesh in the
//!   shut pose plus what shows only while it is shut or open. The game turns each part's mesh by its motion.
//!
//! The inside is lined in [`Paint::Inside`] (one paint for every box, so an opened box reads at a glance).
//!
//! Every container is built in its own footprint like a prop ([`super::props`]): `s` along its length with its front
//! (the side a player opens) at `s = len`, `t` across, `z` up from the ground, inside `size` in every pose. The shut
//! mesh's bounds are the collision box; an open part may reach further (a swung door, a lifted lid).
//!
//! The game draws them in `world_loot::cabinet` (design/systems/LOOT_SPAWNS.md).
//!
//! `cargo test -p val_etf --bin val_etf export_containers_preview -- --ignored` (with `HARBOUR_PREVIEW=<folder>`)
//! writes both states of every one for the browser preview's contact sheet.

use super::Paint;
use super::kit::Local;
use super::mesh::{ArtMesh, box_corners, hash01};
use bevy::math::{Quat, Vec3};
use std::collections::BTreeMap;
use std::ops::RangeInclusive;

/// The set a container belongs to: the general one, or one map's own.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Group {
    General,
    Port,
    Canyon,
    Tether,
    Wreck,
    Ice,
    Cruise,
    Deep,
}

impl Group {
    /// The maps a map's own set is for (empty: every map): the design's name and the code-built map's id.
    pub fn maps(self) -> &'static [&'static str] {
        match self {
            Group::General => &[],
            Group::Port => &["harbour_yard", "harbour_front"],
            Group::Canyon => &["canyon_reactor", "hollow_sun"],
            Group::Tether => &["tether_base", "plumb_line"],
            Group::Wreck => &["colony_wreck", "hullfall"],
            Group::Ice => &["ice_station", "rimewell"],
            Group::Cruise => &["cruise_liner", "opaline"],
            Group::Deep => &["deep_city", "lantern_reef"],
        }
    }
}

/// Closed (as found) or open (looted, or being looted).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum State {
    Closed,
    Open,
}

/// One container of the catalogue.
pub struct Container {
    pub id: &'static str,
    pub name: &'static str,
    pub group: Group,
    /// Its footprint's length (s), width (t) and height (z), metres: both states fit in it.
    pub size: (f32, f32, f32),
    build: fn(&mut Rig, &Local),
}

/// Builds `c` in `state` at the origin: its footprint from (0, 0, 0) to `size`, its front toward +x. Open is the
/// catalogue's open look (each part at its `show` openness).
pub fn mesh(c: &Container, state: State) -> ArtMesh {
    mesh_posed(c, &if state == State::Open { Pose::Showcase } else { Pose::Closed })
}

/// Builds `c` posed as `pose` in one mesh.
pub fn mesh_posed(c: &Container, pose: &Pose) -> ArtMesh {
    build(c, pose.clone()).meshes.remove(&Route::BODY).unwrap_or_default()
}

/// Builds `c` split for the game ([`Pose::Split`]): its body and each part's meshes, every part shut.
pub fn rig(c: &Container) -> Rig {
    build(c, Pose::Split)
}

fn build(c: &Container, pose: Pose) -> Rig {
    let (len, wid, h) = c.size;
    let l = Local::flat(Vec3::ZERO, Vec3::new(len, wid, h), Some(true));
    let mut m = Rig { pose, parts: Vec::new(), meshes: BTreeMap::new(), scratch: ArtMesh::default() };
    (c.build)(&mut m, &l);
    m
}

/// A container of the catalogue by id.
pub fn by_id(id: &str) -> Option<&'static Container> {
    CONTAINERS.iter().find(|c| c.id == id)
}

macro_rules! container {
    ($id:literal, $name:literal, $group:ident, ($len:expr, $wid:expr, $h:expr), $build:ident) => {
        Container { id: $id, name: $name, group: Group::$group, size: ($len, $wid, $h), build: $build }
    };
}

/// The catalogue.
pub const CONTAINERS: &[Container] = &[
    // the general set, for every map
    container!("supply_crate", "Supply crate", General, (1.0, 1.2, 1.55), supply_crate),
    container!("ammo_box", "Ammo box", General, (0.55, 0.8, 0.85), ammo_box),
    container!("med_case", "Medical case", General, (0.56, 0.66, 0.6), med_case),
    container!("weapon_case", "Weapon case", General, (0.62, 1.3, 0.6), weapon_case),
    container!("secure_safe", "Secure safe", General, (1.4, 0.8, 1.0), secure_safe),
    container!("gang_box", "Tool chest (gang box)", General, (0.9, 1.3, 1.45), gang_box),
    container!("duffel", "Duffel bag", General, (0.55, 1.0, 0.45), duffel),
    container!("frame_canister", "Frame-parts canister", General, (1.05, 1.2, 1.3), frame_canister),
    container!("drop_cache", "Orbital drop cache", General, (1.45, 1.3, 1.9), drop_cache),
    container!("filing_cabinet", "Filing cabinet", General, (1.15, 0.52, 1.36), filing_cabinet),
    container!("locker", "Locker", General, (0.98, 0.86, 1.92), locker),
    container!("cooler", "Cooler", General, (0.62, 0.95, 1.0), cooler),
    container!("ewaste_cage", "E-waste cage", General, (1.65, 1.25, 1.78), ewaste_cage),
    container!("backpack", "Dropped backpack", General, (0.8, 0.56, 0.38), backpack),
    // Harbour Yard and Harbour Front
    container!("reefer_locker", "Reefer parts locker", Port, (1.08, 1.0, 1.55), reefer_locker),
    container!("customs_crate", "Customs seizure crate", Port, (1.3, 1.45, 1.15), customs_crate),
    container!("stores_drum", "Ship's stores drum", Port, (1.0, 0.85, 1.05), stores_drum),
    // Canyon Reactor
    container!("fuel_cask", "Fuel-rod cask", Canyon, (2.5, 1.15, 1.22), fuel_cask),
    container!("survey_case", "Survey case", Canyon, (0.62, 0.95, 0.62), survey_case),
    container!("blasting_box", "Blasting magazine", Canyon, (0.85, 1.15, 1.35), blasting_box),
    // Tether Base
    container!("climber_pod", "Climber cargo pod", Tether, (1.65, 1.15, 1.65), climber_pod),
    container!("tether_kit", "Tether maintenance kit", Tether, (0.95, 1.35, 0.95), tether_kit),
    container!("cell_locker", "Climber cell locker", Tether, (0.85, 1.2, 1.45), cell_locker),
    // Colony Wreck
    container!("cargo_pod", "Cargo bay pod", Wreck, (1.4, 1.9, 1.45), cargo_pod),
    container!("capsule_locker", "Escape capsule locker", Wreck, (1.15, 1.2, 1.98), capsule_locker),
    container!("seed_vault", "Colony seed vault", Wreck, (1.1, 1.1, 0.8), seed_vault),
    // Ice Station
    container!("core_freezer", "Ice-core freezer", Ice, (0.8, 1.7, 1.02), core_freezer),
    container!("sled_crate", "Sled crate", Ice, (2.1, 0.85, 1.55), sled_crate),
    container!("expedition_box", "Expedition box", Ice, (0.85, 1.05, 1.75), expedition_box),
    // Cruise Liner
    container!("pursers_safe", "Purser's safe", Cruise, (1.4, 1.0, 1.2), pursers_safe),
    container!("luggage_trolley", "Luggage trolley", Cruise, (1.25, 0.75, 1.95), luggage_trolley),
    container!("cash_cart", "Casino cash cart", Cruise, (1.2, 0.95, 1.15), cash_cart),
    // Deep City
    container!("pressure_canister", "Pressure-sealed canister", Deep, (1.05, 0.8, 1.15), pressure_canister),
    container!("hydro_bin", "Hydroponics bin", Deep, (1.05, 1.3, 1.55), hydro_bin),
    container!("dive_locker", "Dive locker", Deep, (1.2, 0.7, 1.95), dive_locker),
];

// ---------------------------------------------------------------------------------------------- parts

/// How a container is posed while it is built.
#[derive(Debug, Clone, PartialEq)]
pub enum Pose {
    /// Every part shut.
    Closed,
    /// The catalogue's open look: each part at its `show` openness.
    Showcase,
    /// Each part's openness (0 shut .. 1 open) by its index; a missing one is shut.
    Parts(Vec<f32>),
    /// Split for the game ([`rig`]): every part shut in its own meshes, the body hollow with what lies inside.
    Split,
}

/// How a part moves from shut (0) to open (1): turned `deg` about `axis` (local, unit) through `pivot`, then moved by
/// `shift`, both in proportion. A `swap` part does not move: it changes look (a bag unzipped, a shutter rolled up),
/// its shut look showing only while it is fully shut and its open look as soon as it opens.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Motion {
    pub pivot: Vec3,
    pub axis: Vec3,
    pub deg: f32,
    pub shift: Vec3,
    pub swap: bool,
}

impl Motion {
    pub fn hinge(pivot: Vec3, axis: Vec3, deg: f32) -> Self {
        Motion { pivot, axis, deg, shift: Vec3::ZERO, swap: false }
    }

    pub fn slide(d: Vec3) -> Self {
        Motion { pivot: Vec3::ZERO, axis: Vec3::Z, deg: 0.0, shift: d, swap: false }
    }

    pub fn swap() -> Self {
        Motion { pivot: Vec3::ZERO, axis: Vec3::Z, deg: 0.0, shift: Vec3::ZERO, swap: true }
    }

    /// The turn and the move at openness `u` (a swap part never moves).
    pub fn at(&self, u: f32) -> (Quat, Vec3) {
        if self.swap {
            return (Quat::IDENTITY, Vec3::ZERO);
        }
        let u = u.clamp(0.0, 1.0);
        (Quat::from_axis_angle(self.axis, (self.deg * u).to_radians()), self.shift * u)
    }

    /// Where a local point of the part (posed shut) is at openness `u`.
    pub fn apply(&self, u: f32, v: Vec3) -> Vec3 {
        let (q, shift) = self.at(u);
        q * (v - self.pivot) + self.pivot + shift
    }
}

/// One moving part: its name in the prompt ("lid", "drawer 2", "right door"), the compartment it opens, its motion
/// and its openness in the catalogue's open look.
#[derive(Debug, Clone, PartialEq)]
pub struct PartSpec {
    pub name: &'static str,
    pub space: u8,
    pub motion: Motion,
    pub show: f32,
}

/// When a piece shows: always, only while its part is fully shut, or only while it is open at all.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Show {
    Always,
    Shut,
    Open,
}

/// Which mesh a piece goes to: the body, or a part's (`moves`: posed with the part; else fixed on the body), and when
/// it shows.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Route {
    pub part: Option<u8>,
    pub moves: bool,
    pub show: Show,
}

impl Route {
    pub const BODY: Route = Route { part: None, moves: false, show: Show::Always };
}

/// A container being built: its pose, its parts so far, and its meshes (posed: one, the body; split: one per route).
pub struct Rig {
    pose: Pose,
    pub parts: Vec<PartSpec>,
    pub meshes: BTreeMap<Route, ArtMesh>,
    scratch: ArtMesh,
}

impl Rig {
    /// Whether it is being split for the game.
    fn is_split(&self) -> bool {
        self.pose == Pose::Split
    }

    /// Whether the body is open at all: hollow, with what lies in it (split: always).
    fn any_open(&self) -> bool {
        match &self.pose {
            Pose::Closed => false,
            Pose::Showcase | Pose::Split => true,
            Pose::Parts(u) => u.iter().any(|u| *u > 0.0),
        }
    }

    /// Part `k`'s openness as posed (split: shut).
    fn openness(&self, k: u8) -> f32 {
        match &self.pose {
            Pose::Closed | Pose::Split => 0.0,
            Pose::Showcase => self.parts.get(k as usize).map_or(0.0, |p| p.show),
            Pose::Parts(u) => u.get(k as usize).copied().unwrap_or(0.0),
        }
    }

    /// Whether `pz`'s part shows its open-only pieces (its lining, what it holds): split, always (they are hidden
    /// inside while it is shut); posed, while it is open. For the body: while any part is open.
    fn open_pz(&self, pz: &Pz) -> bool {
        match pz.route.part {
            None => self.any_open(),
            Some(k) => self.pose == Pose::Split || self.openness(k) > 0.0,
        }
    }

    /// The mesh a piece drawn through `pz` goes to (posed: the body, or nowhere while it does not show).
    fn at(&mut self, pz: &Pz) -> &mut ArtMesh {
        if self.pose == Pose::Split {
            return self.meshes.entry(pz.route).or_default();
        }
        let shows = match (pz.route.part, pz.route.show) {
            (_, Show::Always) | (None, _) => true,
            (Some(k), Show::Shut) => self.openness(k) <= 0.0,
            (Some(k), Show::Open) => self.openness(k) > 0.0,
        };
        if shows { self.meshes.entry(Route::BODY).or_default() } else { &mut self.scratch }
    }

    /// Registers a part and gives its pose.
    fn part<'a>(&mut self, l: &'a Local, name: &'static str, space: u8, motion: Motion, show: f32) -> Pz<'a> {
        let k = self.parts.len() as u8;
        self.parts.push(PartSpec { name, space, motion, show });
        let (q, shift) = motion.at(self.openness(k));
        Pz { l, q, pivot: motion.pivot, shift, route: Route { part: Some(k), moves: true, show: Show::Always } }
    }

    /// A lid hinged along its back edge (at `s`, `z`, across t): open, its front lifts `deg`.
    fn lid<'a>(&mut self, l: &'a Local, name: &'static str, space: u8, s: f32, z: f32, deg: f32) -> Pz<'a> {
        self.part(l, name, space, Motion::hinge(Vec3::new(s, 0.0, z), Vec3::NEG_Y, deg), 1.0)
    }

    /// A door on the front hinged on its far (+t) edge at `s`, `t`: open, it swings out `deg`; the catalogue shows it
    /// `show` of the way open.
    #[allow(clippy::too_many_arguments)]
    fn door<'a>(&mut self, l: &'a Local, name: &'static str, space: u8, s: f32, t: f32, deg: f32, show: f32) -> Pz<'a> {
        self.part(l, name, space, Motion::hinge(Vec3::new(s, t, 0.0), Vec3::Z, deg), show)
    }

    /// A door on the front hinged on its near (-t) edge at `s`, `t`: open, it swings out `deg` the other way.
    #[allow(clippy::too_many_arguments)]
    fn near_door<'a>(
        &mut self,
        l: &'a Local,
        name: &'static str,
        space: u8,
        s: f32,
        t: f32,
        deg: f32,
        show: f32,
    ) -> Pz<'a> {
        self.part(l, name, space, Motion::hinge(Vec3::new(s, t, 0.0), Vec3::NEG_Z, deg), show)
    }

    /// A front flap hinged along its bottom edge (at `s`, `z`): open, it drops forward `deg`.
    fn flap<'a>(&mut self, l: &'a Local, name: &'static str, space: u8, s: f32, z: f32, deg: f32) -> Pz<'a> {
        self.part(l, name, space, Motion::hinge(Vec3::new(s, 0.0, z), Vec3::Y, deg), 1.0)
    }

    /// A lid hinged along its far (+t) edge (at `t`, `z`, along s): open, its near edge lifts `deg`.
    fn side_lid<'a>(&mut self, l: &'a Local, name: &'static str, space: u8, t: f32, z: f32, deg: f32) -> Pz<'a> {
        self.part(l, name, space, Motion::hinge(Vec3::new(0.0, t, z), Vec3::NEG_X, deg), 1.0)
    }

    /// A drawer: open, pulled out by `d`; the catalogue shows it `show` of the way out.
    fn slide<'a>(&mut self, l: &'a Local, name: &'static str, space: u8, d: (f32, f32, f32), show: f32) -> Pz<'a> {
        self.part(l, name, space, Motion::slide(Vec3::from(d)), show)
    }

    /// A part turned `deg` about `axis` through `pivot` and moved by `shift` (a lid lifted off and set down).
    #[allow(clippy::too_many_arguments)]
    fn lifted<'a>(
        &mut self,
        l: &'a Local,
        name: &'static str,
        space: u8,
        pivot: (f32, f32, f32),
        axis: Vec3,
        deg: f32,
        shift: (f32, f32, f32),
    ) -> Pz<'a> {
        let motion = Motion { pivot: Vec3::from(pivot), axis, deg, shift: Vec3::from(shift), swap: false };
        self.part(l, name, space, motion, 1.0)
    }

    /// A part that changes look instead of moving: draw its looks through [`Rig::shut`] and [`Rig::opened`].
    fn swap(&mut self, name: &'static str, space: u8) -> u8 {
        self.parts.push(PartSpec { name, space, motion: Motion::swap(), show: 1.0 });
        self.parts.len() as u8 - 1
    }

    /// Fixed on the body, shown only while part `k` is shut.
    fn shut<'a>(&self, l: &'a Local, k: u8) -> Pz<'a> {
        Pz { route: Route { part: Some(k), moves: false, show: Show::Shut }, ..Pz::fixed(l) }
    }

    /// Fixed on the body, shown only while part `k` is open.
    fn opened<'a>(&self, l: &'a Local, k: u8) -> Pz<'a> {
        Pz { route: Route { part: Some(k), moves: false, show: Show::Open }, ..Pz::fixed(l) }
    }
}

/// A box as `[s0, t0, z0, s1, t1, z1]` (local).
type Bx = [f32; 6];

/// A container's liner thickness.
const K: f32 = 0.008;

/// A piece's pose on a footprint: its local points turned about `pivot` by `q`, then moved by `shift`, and the mesh it
/// goes to. A lid, door or drawer is modelled where it sits shut and drawn through the pose that opens it.
#[derive(Clone, Copy)]
struct Pz<'a> {
    l: &'a Local,
    q: Quat,
    pivot: Vec3,
    shift: Vec3,
    route: Route,
}

impl<'a> Pz<'a> {
    fn fixed(l: &'a Local) -> Self {
        Pz { l, q: Quat::IDENTITY, pivot: Vec3::ZERO, shift: Vec3::ZERO, route: Route::BODY }
    }

    /// Turned `deg` about `axis` (local) through `pivot`, on the body (a fixed piece set at an angle).
    fn turned(l: &'a Local, pivot: (f32, f32, f32), axis: Vec3, deg: f32) -> Self {
        Pz { q: Quat::from_axis_angle(axis, deg.to_radians()), pivot: Vec3::from(pivot), ..Pz::fixed(l) }
    }

    /// The same pose, shown only while its part is shut (or open): a piece that moves with its part but changes.
    fn when(&self, show: Show) -> Self {
        Pz { route: Route { show, ..self.route }, ..*self }
    }

    fn v(&self, v: Vec3) -> Vec3 {
        let w = self.q * (v - self.pivot) + self.pivot + self.shift;
        self.l.p(w.x, w.y, w.z)
    }

    fn p(&self, s: f32, t: f32, z: f32) -> Vec3 {
        self.v(Vec3::new(s, t, z))
    }

    /// A box (empty boxes add nothing).
    fn c(&self, m: &mut Rig, paint: Paint, b: Bx) {
        let (a, b) = (Vec3::new(b[0], b[1], b[2]), Vec3::new(b[3], b[4], b[5]));
        let (a, b) = (a.min(b), a.max(b));
        if (b - a).min_element() < 1e-4 {
            return;
        }
        m.at(self).hexa(paint, box_corners(a, b).map(|c| self.v(c)));
    }

    fn bar(&self, m: &mut Rig, paint: Paint, a: (f32, f32, f32), b: (f32, f32, f32), w: f32) {
        m.at(self).bar(paint, self.v(Vec3::from(a)), self.v(Vec3::from(b)), w);
    }

    fn prism(&self, m: &mut Rig, paint: Paint, a: (f32, f32, f32), b: (f32, f32, f32), r: f32, sides: u32) {
        m.at(self).prism(paint, self.v(Vec3::from(a)), self.v(Vec3::from(b)), r, sides);
    }

    #[allow(clippy::too_many_arguments)]
    fn frustum(&self, m: &mut Rig, paint: Paint, a: (f32, f32, f32), b: (f32, f32, f32), r0: f32, r1: f32, sides: u32) {
        m.at(self).frustum(paint, self.v(Vec3::from(a)), self.v(Vec3::from(b)), r0, r1, sides);
    }
}

// ---------------------------------------------------------------------------------------------- shared pieces

/// Which face of a cavity is its mouth.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Mouth {
    Top,
    Front,
}

/// The [`Paint::Inside`] liner of the cavity `b`, open at `mouth`.
fn lining(m: &mut Rig, pz: &Pz, [s0, t0, z0, s1, t1, z1]: Bx, mouth: Mouth) {
    let p = Paint::Inside;
    pz.c(m, p, [s0, t0, z0, s1, t1, z0 + K]);
    let zt = if mouth == Mouth::Top { z1 } else { z1 - K };
    if mouth == Mouth::Front {
        pz.c(m, p, [s0, t0, z1 - K, s1, t1, z1]);
    }
    pz.c(m, p, [s0, t0, z0 + K, s1, t0 + K, zt]);
    pz.c(m, p, [s0, t1 - K, z0 + K, s1, t1, zt]);
    pz.c(m, p, [s0, t0 + K, z0 + K, s0 + K, t1 - K, zt]);
    if mouth == Mouth::Top {
        pz.c(m, p, [s1 - K, t0 + K, z0 + K, s1, t1 - K, zt]);
    }
}

/// An open-topped box with walls `w` thick: solid when closed (nothing shows inside), hollow and lined when open.
fn tub(m: &mut Rig, pz: &Pz, body: Paint, open: bool, [s0, t0, z0, s1, t1, z1]: Bx, w: f32) {
    if !open {
        pz.c(m, body, [s0, t0, z0, s1, t1, z1]);
        return;
    }
    pz.c(m, body, [s0, t0, z0, s1, t1, z0 + w]);
    pz.c(m, body, [s0, t0, z0 + w, s1, t0 + w, z1]);
    pz.c(m, body, [s0, t1 - w, z0 + w, s1, t1, z1]);
    pz.c(m, body, [s0, t0 + w, z0 + w, s0 + w, t1 - w, z1]);
    pz.c(m, body, [s1 - w, t0 + w, z0 + w, s1, t1 - w, z1]);
    lining(m, pz, [s0 + w, t0 + w, z0 + w, s1 - w, t1 - w, z1 - 0.012], Mouth::Top);
}

/// A carcass open at its front (`s1`), walls `w` thick: solid when closed, hollow and lined when open.
fn cabinet(m: &mut Rig, pz: &Pz, body: Paint, open: bool, [s0, t0, z0, s1, t1, z1]: Bx, w: f32) {
    if !open {
        pz.c(m, body, [s0, t0, z0, s1, t1, z1]);
        return;
    }
    pz.c(m, body, [s0, t0, z0, s0 + w, t1, z1]);
    pz.c(m, body, [s0 + w, t0, z0, s1, t1, z0 + w]);
    pz.c(m, body, [s0 + w, t0, z1 - w, s1, t1, z1]);
    pz.c(m, body, [s0 + w, t0, z0 + w, s1, t0 + w, z1 - w]);
    pz.c(m, body, [s0 + w, t1 - w, z0 + w, s1, t1, z1 - w]);
    lining(m, pz, [s0 + w, t0 + w, z0 + w, s1 - 0.012, t1 - w, z1 - w], Mouth::Front);
}

/// The cavity inside a [`cabinet`] built in `b` with walls `w`: the room shelves and contents may use.
fn cavity([s0, t0, z0, s1, t1, z1]: Bx, w: f32) -> Bx {
    [s0 + w + K, t0 + w + K, z0 + w + K, s1, t1 - w - K, z1 - w - K]
}

/// What hangs inside a part (a lid's liner, its foam): shown only while the part is open, so the split rig's shut
/// part does not reach into the body's rim or what lies inside.
fn hanging<'a>(pz: &Pz<'a>) -> Pz<'a> {
    if pz.route.part.is_some() { pz.when(Show::Open) } else { *pz }
}

/// A lid in `b`, its underside lined (inset `inset`) while its part is open.
fn lid(m: &mut Rig, pz: &Pz, paint: Paint, b: Bx, inset: f32) {
    pz.c(m, paint, b);
    if m.open_pz(pz) {
        hanging(pz).c(m, Paint::Inside, [b[0] + inset, b[1] + inset, b[2] - K, b[3] - inset, b[4] - inset, b[2]]);
    }
}

/// A front door in `b` (its back at `b[0]`), its back lined (inset `inset`) while its part is open.
fn leaf(m: &mut Rig, pz: &Pz, paint: Paint, b: Bx, inset: f32) {
    pz.c(m, paint, b);
    if m.open_pz(pz) {
        hanging(pz).c(m, Paint::Inside, [b[0] - K, b[1] + inset, b[2] + inset, b[0], b[4] - inset, b[5] - inset]);
    }
}

/// A latch on a front face at `s` across the seam at `z`: the lever on the body, the keeper on the lid.
fn latch(m: &mut Rig, body: &Pz, lid: &Pz, s: f32, t: f32, z: f32) {
    body.c(m, Paint::SteelDark, [s, t - 0.04, z - 0.09, s + 0.02, t + 0.04, z - 0.01]);
    body.bar(m, Paint::Steel, (s + 0.028, t - 0.03, z - 0.035), (s + 0.028, t + 0.03, z - 0.035), 0.018);
    lid.c(m, Paint::SteelDark, [s, t - 0.03, z + 0.01, s + 0.018, t + 0.03, z + 0.04]);
}

/// A handle: posts from `a` and `b` out by `out`, the grip between their ends.
fn handle(m: &mut Rig, pz: &Pz, paint: Paint, a: (f32, f32, f32), b: (f32, f32, f32), out: (f32, f32, f32), w: f32) {
    let (a, b, o) = (Vec3::from(a), Vec3::from(b), Vec3::from(out));
    let mesh = m.at(pz);
    mesh.bar(paint, pz.v(a), pz.v(a + o), w);
    mesh.bar(paint, pz.v(b), pz.v(b + o), w);
    let e = (b - a).normalize_or_zero() * w * 0.5;
    mesh.bar(paint, pz.v(a + o - e), pz.v(b + o + e), w);
}

/// The two unit axes across a tube along `dir` (local): angle 0 toward the first, 90° toward the second.
fn basis(dir: Vec3) -> (Vec3, Vec3) {
    if dir.z.abs() > 0.9 {
        (Vec3::X, Vec3::Y)
    } else if dir.y.abs() > 0.9 {
        (Vec3::X, Vec3::Z)
    } else {
        (Vec3::Y, Vec3::Z)
    }
}

/// The wall of a hollow `sides`-gon tube from `c0` to `c1` (local), its corners `r` out, `w` thick. Facet k runs from
/// the corner at `phase + k·360/sides` degrees to the next (0° toward s, or t for a tube along s; 90° toward t or up).
/// Only the facets `keep` passes; lined inside when `lined`.
#[allow(clippy::too_many_arguments)]
fn tube(
    m: &mut Rig,
    pz: &Pz,
    paint: Paint,
    c0: (f32, f32, f32),
    c1: (f32, f32, f32),
    r: f32,
    w: f32,
    sides: u32,
    phase: f32,
    keep: &dyn Fn(u32) -> bool,
    lined: bool,
) {
    let (c0, c1) = (Vec3::from(c0), Vec3::from(c1));
    let (a, b) = basis((c1 - c0).normalize());
    let step = 360.0 / sides as f32;
    let at = |c: Vec3, r: f32, k: u32| {
        let ang = (phase + k as f32 * step).to_radians();
        pz.v(c + (a * ang.cos() + b * ang.sin()) * r)
    };
    for k in (0..sides).filter(|k| keep(*k)) {
        let mut layers = vec![(paint, r, r - w)];
        if lined {
            layers.push((Paint::Inside, r - w, r - w - K));
        }
        for (paint, ro, ri) in layers {
            m.at(pz).hexa(
                paint,
                [
                    at(c0, ro, k),
                    at(c0, ro, k + 1),
                    at(c0, ri, k + 1),
                    at(c0, ri, k),
                    at(c1, ro, k),
                    at(c1, ro, k + 1),
                    at(c1, ri, k + 1),
                    at(c1, ri, k),
                ],
            );
        }
    }
}

/// A solid `sides`-gon slab from `c0` to `c1` (local) through the corners `corners` (all of them for a full disc,
/// `0..=sides / 2` for a half), angles as in [`tube`].
#[allow(clippy::too_many_arguments)]
fn disc(
    m: &mut Rig,
    pz: &Pz,
    paint: Paint,
    c0: (f32, f32, f32),
    c1: (f32, f32, f32),
    r: f32,
    sides: u32,
    phase: f32,
    corners: RangeInclusive<u32>,
) {
    let (c0, c1) = (Vec3::from(c0), Vec3::from(c1));
    let (a, b) = basis((c1 - c0).normalize());
    let step = 360.0 / sides as f32;
    let ring = |c: Vec3| -> Vec<Vec3> {
        corners
            .clone()
            .map(|k| {
                let ang = (phase + k as f32 * step).to_radians();
                pz.v(c + (a * ang.cos() + b * ang.sin()) * r)
            })
            .collect()
    };
    solid(m.at(pz), paint, &ring(c0), &ring(c1));
}

/// All the corners of a `sides`-gon, for [`disc`].
fn all(sides: u32) -> RangeInclusive<u32> {
    0..=sides - 1
}

/// A convex prism between two copies of one polygon (world points), each face facing away from its middle.
fn solid(m: &mut ArtMesh, paint: Paint, bottom: &[Vec3], top: &[Vec3]) {
    let n = bottom.len();
    let centre = bottom.iter().chain(top).copied().sum::<Vec3>() / (2 * n) as f32;
    let mut faces: Vec<Vec<Vec3>> = vec![bottom.to_vec(), top.to_vec()];
    for i in 0..n {
        let j = (i + 1) % n;
        faces.push(vec![bottom[i], bottom[j], top[j], top[i]]);
    }
    for f in faces {
        let mid = f.iter().copied().sum::<Vec3>() / f.len() as f32;
        let mut nrm = Vec3::ZERO;
        for i in 0..f.len() {
            nrm += f[i].cross(f[(i + 1) % f.len()]);
        }
        if nrm.dot(mid - centre) < 0.0 {
            nrm = -nrm;
        }
        m.poly(paint, &f, nrm);
    }
}

/// A ring of short bars round `c` in the plane of `a` and `b` (local unit axes), radii `ra` and `rb`, from `from` to
/// `to` degrees (straps, hoops, coiled hoses).
#[allow(clippy::too_many_arguments)]
fn hoop(
    m: &mut Rig,
    pz: &Pz,
    paint: Paint,
    c: (f32, f32, f32),
    a: Vec3,
    b: Vec3,
    ra: f32,
    rb: f32,
    w: f32,
    from: f32,
    to: f32,
    seg: u32,
) {
    let c = Vec3::from(c);
    let at = |deg: f32| pz.v(c + a * deg.to_radians().cos() * ra + b * deg.to_radians().sin() * rb);
    for i in 0..seg {
        let (d0, d1) = (from + (to - from) * i as f32 / seg as f32, from + (to - from) * (i + 1) as f32 / seg as f32);
        let (p, q) = (at(d0), at(d1));
        let d = (q - p) * 0.08;
        m.at(pz).bar(paint, p - d, q + d, w);
    }
}

/// A faceted, slightly lumpy ellipsoid (soft things: bags, tarps, straw, plants), as the props' blob but posed.
#[allow(clippy::too_many_arguments)]
fn blob(
    m: &mut Rig,
    pz: &Pz,
    paint: Paint,
    c: (f32, f32, f32),
    r: (f32, f32, f32),
    seg: usize,
    rings: usize,
    jitter: f32,
    salt: u32,
) {
    let (c, r) = (Vec3::from(c), Vec3::from(r));
    let v = |i: usize, j: usize| {
        let lat = -std::f32::consts::FRAC_PI_2 + std::f32::consts::PI * i as f32 / rings as f32;
        let lon = std::f32::consts::TAU * (j % seg) as f32 / seg as f32
            + if i % 2 == 0 { 0.0 } else { std::f32::consts::PI / seg as f32 };
        let k = if i == 0 || i == rings {
            1.0
        } else {
            1.0 + jitter * (hash01(i as f32, (j % seg) as f32, salt) * 2.0 - 1.0)
        };
        pz.v(c + Vec3::new(lat.cos() * lon.cos() * r.x, lat.cos() * lon.sin() * r.y, lat.sin() * r.z) * k)
    };
    let cw = pz.v(c);
    for i in 0..rings {
        for j in 0..seg {
            let (a, b, cc, d) = (v(i, j), v(i, j + 1), v(i + 1, j + 1), v(i + 1, j));
            for tri in [[a, b, cc], [a, cc, d]] {
                let n = (tri[1] - tri[0]).cross(tri[2] - tri[0]);
                if n.length_squared() < 1e-10 {
                    continue;
                }
                let mid = (tri[0] + tri[1] + tri[2]) / 3.0;
                let n = if n.dot(mid - cw) < 0.0 { -n } else { n };
                m.at(pz).poly(paint, &tri, n);
            }
        }
    }
}

/// A 1.2 × 1.0 m pallet with its corner at `s0`, `t0` on the ground.
fn pallet(m: &mut Rig, pz: &Pz, s0: f32, t0: f32) {
    let (len, wid) = (1.2, 1.0);
    for t in [0.0, wid / 2.0 - 0.07, wid - 0.14] {
        pz.c(m, Paint::Wood, [s0, t0 + t, 0.0, s0 + len, t0 + t + 0.14, 0.022]);
        for s in [0.0, len / 2.0 - 0.07, len - 0.14] {
            pz.c(m, Paint::WoodDark, [s0 + s, t0 + t + 0.01, 0.022, s0 + s + 0.14, t0 + t + 0.13, 0.12]);
        }
    }
    for k in 0..7 {
        let s = k as f32 * (len - 0.12) / 6.0;
        pz.c(m, Paint::Wood, [s0 + s, t0, 0.12, s0 + s + 0.12, t0 + wid, 0.144]);
    }
}

/// A caster: its fork and its wheel (rolling along s) under `s`, `t`, `h` tall.
fn caster(m: &mut Rig, pz: &Pz, s: f32, t: f32, h: f32) {
    let r = h * 0.4;
    pz.c(m, Paint::SteelDark, [s - 0.035, t - 0.03, r, s + 0.035, t + 0.03, h]);
    pz.prism(m, Paint::Rubber, (s, t - 0.022, r), (s, t + 0.022, r), r, 10);
}

/// Corner posts round the box `b`, `w` square and `d` proud of its sides.
fn corner_posts(m: &mut Rig, pz: &Pz, paint: Paint, b: Bx, w: f32, d: f32) {
    let [s0, t0, z0, s1, t1, z1] = b;
    for (s, t) in [(s0 - d, t0 - d), (s1 + d - w, t0 - d), (s0 - d, t1 + d - w), (s1 + d - w, t1 + d - w)] {
        pz.c(m, paint, [s, t, z0, s + w, t + w, z1]);
    }
}

// ---------------------------------------------------------------------------------------------- the general set

/// A moulded supply crate on skids: ribbed corner posts, a band round its middle, a lid with a raised panel, two
/// latches and a stencil plate on the front, grab handles at the ends. Open: the lid stands up behind, two cargo
/// straps lie in it.
fn supply_crate(m: &mut Rig, l: &Local) {
    let open = m.any_open();
    let f = Pz::fixed(l);
    let (s0, s1, t0, t1) = (0.22, 0.98, 0.03, 1.17);
    let (zb, zl) = (0.1, 0.7);
    let (body, trim) = (Paint::Box(2), Paint::BoxFrame(2));
    for t in [0.12, 0.98] {
        f.c(m, Paint::SteelDark, [s0 + 0.03, t, 0.0, s1 - 0.03, t + 0.1, zb]);
    }
    tub(m, &f, body, open, [s0, t0, zb, s1, t1, zl], 0.05);
    corner_posts(m, &f, trim, [s0, t0, zb + 0.01, s1, t1, zl - 0.01], 0.09, 0.012);
    f.c(m, trim, [s0 - 0.01, t0 - 0.01, 0.36, s1 + 0.01, t1 + 0.01, 0.42]);
    // the stencil: a plate with three bars
    f.c(m, Paint::Render, [s1, 0.42, 0.47, s1 + 0.006, 0.78, 0.63]);
    for k in 0..3 {
        let t = 0.47 + k as f32 * 0.1;
        f.c(m, Paint::SignCoral, [s1 + 0.006, t, 0.5, s1 + 0.012, t + 0.06, 0.6]);
    }
    for (t, o) in [(t0, -0.05), (t1, 0.05)] {
        handle(m, &f, Paint::SteelDark, (0.42, t, 0.56), (0.78, t, 0.56), (0.0, o, 0.0), 0.035);
    }
    let lp = m.lid(l, "lid", 0, s0, zl, 105.0);
    lid(m, &lp, trim, [s0 - 0.01, t0 - 0.01, zl, s1 + 0.01, t1 + 0.01, zl + 0.07], 0.06);
    lp.c(m, body, [s0 + 0.08, t0 + 0.08, zl + 0.07, s1 - 0.08, t1 - 0.08, zl + 0.1]);
    for t in [0.3, 0.9] {
        latch(m, &f, &lp, s1, t, zl);
    }
    if open {
        let z = zb + 0.05 + K + 0.016;
        for t in [0.35, 0.85] {
            f.bar(m, Paint::RackOrange, (s0 + 0.09, t, z), (s1 - 0.09, t, z), 0.03);
        }
        f.c(m, Paint::Cardboard, [s0 + 0.1, 0.12, zb + 0.05 + K, s0 + 0.4, 0.32, 0.36]);
    }
}

/// A steel ammo box: olive, pressed ribs, a yellow band, the clamp lever on its end, a carry handle on the lid,
/// handles at both ends. Open: the lid's rubber gasket and a divider.
fn ammo_box(m: &mut Rig, l: &Local) {
    let open = m.any_open();
    let f = Pz::fixed(l);
    let (s0, s1, t0, t1) = (0.12, 0.5, 0.05, 0.75);
    let (zb, zl) = (0.03, 0.36);
    for t in [t0 + 0.04, t1 - 0.1] {
        f.c(m, Paint::SteelDark, [s0 + 0.03, t, 0.0, s1 - 0.03, t + 0.06, zb]);
    }
    tub(m, &f, Paint::Olive, open, [s0, t0, zb, s1, t1, zl], 0.03);
    for z in [0.09, 0.27] {
        f.c(m, Paint::OliveDark, [s1, t0 + 0.04, z, s1 + 0.012, t1 - 0.04, z + 0.03]);
        f.c(m, Paint::OliveDark, [s0 + 0.04, t1, z, s1 - 0.04, t1 + 0.012, z + 0.03]);
    }
    f.c(m, Paint::LineYellow, [s1, t0 + 0.1, 0.15, s1 + 0.008, t1 - 0.1, 0.21]);
    // the clamp lever on the near end, the handle on the far end
    f.c(m, Paint::OliveDark, [0.24, t0 - 0.03, 0.17, 0.38, t0, zl - 0.02]);
    f.prism(m, Paint::SteelDark, (0.31, t0 - 0.045, 0.2), (0.31, t0 + 0.005, 0.2), 0.025, 8);
    handle(m, &f, Paint::SteelDark, (0.24, t1 + 0.012, 0.2), (0.38, t1 + 0.012, 0.2), (0.0, 0.045, 0.0), 0.025);
    let lp = m.lid(l, "lid", 0, s0, zl, 100.0);
    lid(m, &lp, Paint::Olive, [s0 - 0.008, t0 - 0.008, zl, s1 + 0.008, t1 + 0.008, zl + 0.06], 0.03);
    lp.c(m, Paint::OliveDark, [s0 + 0.05, t0 + 0.05, zl + 0.06, s1 - 0.05, t1 - 0.05, zl + 0.075]);
    lp.c(m, Paint::OliveDark, [0.25, t0 - 0.03, zl + 0.01, 0.37, t0 - 0.008, zl + 0.05]);
    handle(m, &lp, Paint::SteelDark, (0.31, 0.3, zl + 0.075), (0.31, 0.5, zl + 0.075), (0.0, 0.0, 0.035), 0.022);
    if open {
        // the gasket round the lid's underside, a divider in the box
        let (a, b) = (0.012, 0.03);
        for bx in [
            [s0 + a, t0 + a, zl - 0.012, s1 - a, t0 + b, zl],
            [s0 + a, t1 - b, zl - 0.012, s1 - a, t1 - a, zl],
            [s0 + a, t0 + b, zl - 0.012, s0 + b, t1 - b, zl],
            [s1 - b, t0 + b, zl - 0.012, s1 - a, t1 - b, zl],
        ] {
            lp.c(m, Paint::Rubber, bx);
        }
        f.c(m, Paint::OliveDark, [s0 + 0.03 + K, 0.39, zb + 0.03 + K, s1 - 0.03 - K, 0.41, zl - 0.06]);
    }
}

/// A white medical case: rubber corner bumpers, the teal cross on its lid and front, a side handle, two latches.
/// Open: dividers in the base, elastic straps on the lid.
fn med_case(m: &mut Rig, l: &Local) {
    let open = m.any_open();
    let f = Pz::fixed(l);
    let (s0, s1, t0, t1) = (0.17, 0.53, 0.03, 0.63);
    let (zm, zl) = (0.22, 0.32);
    tub(m, &f, Paint::Render, open, [s0, t0, 0.0, s1, t1, zm], 0.025);
    corner_posts(m, &f, Paint::Rubber, [s0, t0, 0.0, s1, t1, zm - 0.01], 0.06, 0.012);
    let lp = m.lid(l, "lid", 0, s0, zm, 110.0);
    lid(m, &lp, Paint::Render, [s0, t0, zm, s1, t1, zl], 0.025);
    corner_posts(m, &lp, Paint::Rubber, [s0, t0, zm + 0.01, s1, t1, zl], 0.06, 0.012);
    // the crosses
    let cross = |m: &mut Rig, pz: &Pz, on_top: bool| {
        if on_top {
            pz.c(m, Paint::SignTeal, [0.24, 0.22, zl, 0.46, 0.44, zl + 0.008]);
            pz.c(m, Paint::LineWhite, [0.32, 0.25, zl + 0.008, 0.38, 0.41, zl + 0.014]);
            pz.c(m, Paint::LineWhite, [0.27, 0.30, zl + 0.008, 0.43, 0.36, zl + 0.014]);
        } else {
            pz.c(m, Paint::SignTeal, [s1, 0.24, 0.04, s1 + 0.008, 0.42, 0.18]);
            pz.c(m, Paint::LineWhite, [s1 + 0.008, 0.31, 0.06, s1 + 0.014, 0.35, 0.16]);
            pz.c(m, Paint::LineWhite, [s1 + 0.008, 0.27, 0.09, s1 + 0.014, 0.39, 0.13]);
        }
    };
    cross(m, &lp, true);
    cross(m, &f, false);
    handle(m, &f, Paint::SteelDark, (0.27, t0, 0.14), (0.43, t0, 0.14), (0.0, -0.045, 0.0), 0.028);
    for t in [0.11, 0.55] {
        latch(m, &f, &lp, s1, t, zm);
    }
    if open {
        for t in [0.23, 0.43] {
            f.c(m, Paint::SignTeal, [s0 + 0.025 + K, t - 0.006, 0.025 + K, s1 - 0.025 - K, t + 0.006, 0.16]);
        }
        for s in [0.26, 0.43] {
            lp.c(m, Paint::SignTeal, [s - 0.015, t0 + 0.035, zm - K - 0.006, s + 0.015, t1 - 0.035, zm - K]);
        }
        f.c(m, Paint::Render, [s0 + 0.04, 0.06, 0.025 + K, 0.3, 0.21, 0.09]);
    }
}

/// A long hard weapon case lying flat: a ribbed lid, banded seams, four latches, a carry handle, wheels at one end.
/// Open: foam with a rifle's and two magazines' cut-outs, egg-crate foam in the lid.
fn weapon_case(m: &mut Rig, l: &Local) {
    let open = m.any_open();
    let f = Pz::fixed(l);
    let (s0, s1, t0, t1) = (0.16, 0.58, 0.03, 1.27);
    let (zb, zm, zl) = (0.03, 0.13, 0.21);
    let (body, trim) = (Paint::Box(7), Paint::BoxFrame(7));
    for (s, t) in [(s0 + 0.03, t0 + 0.05), (s1 - 0.09, t0 + 0.05)] {
        f.c(m, Paint::SteelDark, [s, t, 0.0, s + 0.06, t + 0.06, zb]);
    }
    for (a, b) in [(s0 + 0.005, s0 + 0.055), (s1 - 0.055, s1 - 0.005)] {
        f.prism(m, Paint::Rubber, (a, t1 - 0.06, 0.045), (b, t1 - 0.06, 0.045), 0.045, 10);
    }
    tub(m, &f, body, open, [s0, t0, zb, s1, t1, zm], 0.025);
    f.c(m, trim, [s0 - 0.01, t0 - 0.01, zm - 0.03, s1 + 0.01, t1 + 0.01, zm - 0.005]);
    let lp = m.lid(l, "lid", 0, s0, zm, 100.0);
    lid(m, &lp, body, [s0, t0, zm, s1, t1, zl], 0.025);
    lp.c(m, trim, [s0 - 0.01, t0 - 0.01, zm + 0.005, s1 + 0.01, t1 + 0.01, zm + 0.03]);
    for s in [0.25, 0.45] {
        lp.c(m, trim, [s, t0 + 0.08, zl, s + 0.04, t1 - 0.08, zl + 0.02]);
    }
    for t in [0.15, 0.4, 0.9, 1.15] {
        latch(m, &f, &lp, s1 + 0.01, t, zm);
    }
    handle(m, &f, Paint::SteelDark, (s1 + 0.01, 0.56, 0.06), (s1 + 0.01, 0.74, 0.06), (0.045, 0.0, 0.0), 0.026);
    if open {
        let ft = zm - 0.02;
        f.c(m, Paint::Foam, [s0 + 0.025 + K, t0 + 0.025 + K, zb + 0.025 + K, s1 - 0.025 - K, t1 - 0.025 - K, ft]);
        // the cut-outs: barrel, handguard, receiver, optic, magazine, grip, stock; two spare magazines
        for [a, b, c, d] in [
            [0.33, 0.12, 0.36, 0.55],
            [0.31, 0.55, 0.38, 0.85],
            [0.3, 0.85, 0.41, 1.02],
            [0.26, 0.87, 0.3, 0.98],
            [0.41, 0.88, 0.5, 0.95],
            [0.41, 1.0, 0.47, 1.04],
            [0.3, 1.04, 0.4, 1.22],
            [0.44, 0.2, 0.52, 0.27],
            [0.44, 0.31, 0.52, 0.38],
        ] {
            f.c(m, Paint::Inside, [a, b, ft, c, d, ft + 0.004]);
        }
        let lf = zm - K - 0.025;
        lp.c(m, Paint::Foam, [s0 + 0.03, t0 + 0.03, lf, s1 - 0.03, t1 - 0.03, zm - K]);
        for i in 0..3 {
            for j in 0..10 {
                let (s, t) = (s0 + 0.09 + i as f32 * 0.12, t0 + 0.1 + j as f32 * 0.115);
                lp.frustum(m, Paint::Foam, (s, t, lf), (s, t, lf - 0.025), 0.035, 0.008, 4);
            }
        }
    }
}

/// A floor safe: a thick green body on feet, a framed door with a dial, a three-spoke handle and two hinges. Open: the
/// door swings out showing its bolts, a shelf, a strongbox and cash inside.
fn secure_safe(m: &mut Rig, l: &Local) {
    let open = m.any_open();
    let f = Pz::fixed(l);
    let (s0, s1, t0, t1) = (0.05, 0.72, 0.05, 0.75);
    let (z0, z1) = (0.08, 0.95);
    let (body, trim) = (Paint::Box(5), Paint::BoxFrame(5));
    for (s, t) in [(s0 + 0.04, t0 + 0.04), (s1 - 0.14, t0 + 0.04), (s0 + 0.04, t1 - 0.14), (s1 - 0.14, t1 - 0.14)] {
        f.c(m, Paint::SteelDark, [s, t, 0.0, s + 0.1, t + 0.1, z0]);
    }
    let w = 0.1;
    cabinet(m, &f, body, open, [s0, t0, z0, s1, t1, z1], w);
    // the frame round the door
    for bx in [
        [s1, t0, z1 - 0.1, s1 + 0.04, t1, z1],
        [s1, t0, z0, s1 + 0.04, t1, z0 + 0.1],
        [s1, t0, z0 + 0.1, s1 + 0.04, t0 + 0.08, z1 - 0.1],
        [s1, t1 - 0.08, z0 + 0.1, s1 + 0.04, t1, z1 - 0.1],
    ] {
        f.c(m, trim, bx);
    }
    let (dt0, dt1, dz0, dz1) = (t0 + 0.08, t1 - 0.08, z0 + 0.1, z1 - 0.1);
    let ds = s1 + 0.07;
    let dp = m.door(l, "door", 0, ds, dt1, 92.0, 1.0);
    dp.c(m, body, [s1, dt0, dz0, ds, dt1, dz1]);
    dp.c(m, Paint::BoxGroove(5), [ds, dt0 + 0.06, dz0 + 0.06, ds + 0.012, dt1 - 0.06, dz1 - 0.06]);
    let dc = (dt0 + dt1) / 2.0 - 0.04;
    let e = ds + 0.012;
    dp.prism(m, Paint::Steel, (e, dc, 0.68), (e + 0.03, dc, 0.68), 0.075, 12);
    dp.prism(m, Paint::SteelDark, (e + 0.03, dc, 0.68), (e + 0.06, dc, 0.68), 0.028, 8);
    dp.prism(m, Paint::SteelDark, (e, dc, 0.42), (e + 0.04, dc, 0.42), 0.035, 8);
    for k in 0..3 {
        let a = (90.0 + k as f32 * 120.0f32).to_radians();
        let (t, z) = (dc + 0.13 * a.cos(), 0.42 + 0.13 * a.sin());
        dp.bar(m, Paint::Steel, (e + 0.03, dc, 0.42), (e + 0.03, t, z), 0.022);
        dp.prism(m, Paint::SteelDark, (e + 0.015, t, z), (e + 0.05, t, z), 0.022, 6);
    }
    for (a, b) in [(0.24, 0.36), (0.66, 0.78)] {
        dp.prism(m, Paint::SteelDark, (ds - 0.01, dt1 + 0.005, a), (ds - 0.01, dt1 + 0.005, b), 0.03, 8);
    }
    if open {
        // the door's back: the bolt-work cover and the bolts out of its free edge
        dp.c(m, Paint::SteelDark, [s1 - 0.014, dt0 + 0.05, dz0 + 0.06, s1, dt1 - 0.06, dz1 - 0.06]);
        for z in [0.3, 0.52, 0.74] {
            dp.prism(m, Paint::Steel, (s1 + 0.035, dt0 + 0.03, z), (s1 + 0.035, dt0 - 0.04, z), 0.022, 8);
        }
        let [cs0, ct0, cz0, cs1, ct1, _] = cavity([s0, t0, z0, s1, t1, z1], w);
        f.c(m, Paint::Steel, [cs0, ct0, 0.55, cs1 - 0.03, ct1, 0.57]);
        f.c(m, Paint::SteelDark, [cs0, 0.28, cz0, cs0 + 0.28, 0.52, cz0 + 0.12]);
        for k in 0..3 {
            let t = ct0 + 0.04 + k as f32 * 0.13;
            f.c(m, Paint::Cash, [cs0 + 0.08, t, 0.57, cs0 + 0.24, t + 0.1, 0.62]);
            f.c(m, Paint::Render, [cs0 + 0.15, t - 0.003, 0.568, cs0 + 0.17, t + 0.103, 0.623]);
        }
    }
}

/// A jobsite gang box on casters: an orange steel chest with stiffening channels, a lid with a front lip and ribs, a
/// hasp and padlock, side handles. Open: the lid on its gas strut, a tool tray at the back, a drill case below.
fn gang_box(m: &mut Rig, l: &Local) {
    let open = m.any_open();
    let f = Pz::fixed(l);
    let (s0, s1, t0, t1) = (0.18, 0.82, 0.05, 1.25);
    let (zc, zl) = (0.13, 0.72);
    let (body, trim) = (Paint::Box(3), Paint::BoxFrame(3));
    for (s, t) in [(s0 + 0.08, t0 + 0.1), (s1 - 0.08, t0 + 0.1), (s0 + 0.08, t1 - 0.1), (s1 - 0.08, t1 - 0.1)] {
        caster(m, &f, s, t, zc);
    }
    f.c(m, Paint::SteelDark, [s0, t0, zc, s1, t1, zc + 0.04]);
    let zb = zc + 0.04;
    tub(m, &f, body, open, [s0, t0, zb, s1, t1, zl], 0.04);
    for t in [0.35, 0.89] {
        f.c(m, trim, [s1, t, zb + 0.04, s1 + 0.02, t + 0.06, zl - 0.12]);
    }
    f.c(m, Paint::Render, [s1, 0.47, 0.3, s1 + 0.008, 0.83, 0.42]);
    f.c(m, Paint::Hazard, [s1 + 0.008, 0.5, 0.34, s1 + 0.012, 0.8, 0.38]);
    for (t, o) in [(t0, -0.06), (t1, 0.06)] {
        handle(m, &f, Paint::SteelDark, (0.35, t, 0.5), (0.65, t, 0.5), (0.0, o, 0.0), 0.035);
    }
    // the hasp, and the padlock while it is shut
    f.c(m, Paint::SteelDark, [s1, 0.62, zl - 0.2, s1 + 0.02, 0.68, zl - 0.08]);
    let lp = m.lid(l, "lid", 0, s0, zl, 100.0);
    let pl = m.shut(l, 0);
    pl.c(m, Paint::Steel, [s1 + 0.02, 0.6, zl - 0.3, s1 + 0.06, 0.7, zl - 0.2]);
    pl.bar(m, Paint::SteelDark, (s1 + 0.04, 0.625, zl - 0.2), (s1 + 0.04, 0.625, zl - 0.12), 0.015);
    pl.bar(m, Paint::SteelDark, (s1 + 0.04, 0.675, zl - 0.2), (s1 + 0.04, 0.675, zl - 0.12), 0.015);
    pl.bar(m, Paint::SteelDark, (s1 + 0.04, 0.62, zl - 0.12), (s1 + 0.04, 0.68, zl - 0.12), 0.015);
    lid(m, &lp, body, [s0 - 0.01, t0 - 0.01, zl, s1 + 0.01, t1 + 0.01, zl + 0.07], 0.05);
    lp.c(m, trim, [s1 + 0.01, t0 - 0.01, zl - 0.07, s1 + 0.035, t1 + 0.01, zl + 0.07]);
    lp.c(m, Paint::SteelDark, [s1 + 0.035, 0.62, zl - 0.06, s1 + 0.05, 0.68, zl + 0.02]);
    for s in [0.3, 0.48, 0.66] {
        lp.c(m, trim, [s, t0 + 0.06, zl + 0.07, s + 0.05, t1 - 0.06, zl + 0.085]);
    }
    if open {
        let fl = zb + 0.04 + K;
        // the gas strut (only in a posed mesh: in the game's split one it would not follow the lid)
        if !m.is_split() {
            let (a, b) = (f.p(0.42, t0 + 0.07, zl - 0.28), lp.p(0.52, t0 + 0.07, zl - 0.02));
            m.at(&f).bar(Paint::Steel, a, b, 0.025);
        }
        // the tray at the back with a wrench and a hammer in it
        tub(m, &f, Paint::RackBlue, true, [s0 + 0.05, t0 + 0.1, zl - 0.17, s0 + 0.3, t1 - 0.1, zl - 0.04], 0.015);
        let tz = zl - 0.17 + 0.015 + K;
        f.bar(m, Paint::Steel, (0.3, 0.25, tz + 0.012), (0.36, 0.6, tz + 0.012), 0.024);
        f.bar(m, Paint::Wood, (0.31, 0.7, tz + 0.015), (0.33, 1.0, tz + 0.015), 0.03);
        f.c(m, Paint::SteelDark, [0.27, 0.66, tz, 0.4, 0.71, tz + 0.05]);
        // the drill case on the floor
        f.c(m, Paint::Box(0), [0.5, 0.2, fl, 0.76, 0.6, 0.42]);
        f.c(m, Paint::SteelDark, [0.76, 0.33, 0.3, 0.775, 0.47, 0.34]);
    }
}

/// A duffel bag lying down: a soft blue body, two webbing straps round it with the carry handles over the top, a
/// zip along it, an end pocket, the shoulder strap trailing on the ground. Open: unzipped, the flaps folded back.
fn duffel(m: &mut Rig, l: &Local) {
    let zip = m.swap("zip", 0);
    // the end panel is the same in both looks: it is the body
    blob(m, &Pz::fixed(l), Paint::BoxFrame(1), (0.28, 0.07, 0.17), (0.12, 0.05, 0.11), 8, 4, 0.04, 32);
    for open in [false, true] {
        let f = if open { m.opened(l, zip) } else { m.shut(l, zip) };
        duffel_look(m, &f, open);
    }
}

fn duffel_look(m: &mut Rig, f: &Pz, open: bool) {
    let f = *f;
    let (body, strap) = (Paint::Box(1), Paint::Hazard);
    let (cs, ct) = (0.28, 0.5);
    let (rs, rt) = (0.22, 0.46);
    let (cz, rz) = if open { (0.165, 0.165) } else { (0.19, 0.19) };
    blob(m, &f, body, (cs, ct, cz), (rs, rt, rz), 12, 6, 0.05, 31);
    // the top of the bag at (s, t)
    let top = |s: f32, t: f32| cz + rz * (1.0 - ((s - cs) / rs).powi(2) - ((t - ct) / rt).powi(2)).max(0.0).sqrt();
    for t in [0.3, 0.7] {
        let k = (1.0 - ((t - ct) / rt).powi(2)).sqrt();
        hoop(m, &f, strap, (cs, t, cz), Vec3::X, Vec3::Z, rs * k + 0.012, rz * k + 0.012, 0.035, -10.0, 190.0, 10);
    }
    // the shoulder strap, from the D-rings at its ends, slack on the ground in front of it
    let mut pts = vec![(0.3, 0.08, cz + 0.02), (0.4, 0.05, 0.03)];
    for k in 0..=6 {
        let u = k as f32 / 6.0;
        pts.push((0.45 + 0.12 * (u * std::f32::consts::PI).sin(), 0.08 + 0.84 * u, 0.02));
    }
    pts.extend([(0.4, 0.95, 0.03), (0.3, 0.92, cz + 0.02)]);
    for w in pts.windows(2) {
        f.bar(m, strap, w[0], w[1], 0.035);
    }
    for t in [0.07, 0.93] {
        f.prism(m, Paint::Steel, (0.3, t - 0.015, cz + 0.02), (0.3, t + 0.015, cz + 0.02), 0.03, 6);
    }
    if !open {
        // the zip along the top, the handles joined over it
        let mut prev = None;
        for k in 0..=6 {
            let t = 0.14 + 0.72 * k as f32 / 6.0;
            let p = (0.21, t, top(0.21, t) + 0.006);
            if let Some(q) = prev {
                f.bar(m, Paint::SteelDark, q, p, 0.02);
            }
            prev = Some(p);
        }
        for t in [0.3, 0.7] {
            let z = top(cs, t) + 0.012;
            f.bar(m, strap, (cs, t, z), (cs, 0.5 + (t - 0.5) * 0.45, 0.44), 0.035);
        }
        f.prism(m, Paint::Rubber, (cs, 0.38, 0.44), (cs, 0.62, 0.44), 0.025, 8);
    } else {
        // the mouth, its zip edges, the flaps folded out, the handles flopped to the side
        let z = top(0.26, 0.5);
        blob(m, &f, Paint::Inside, (0.26, 0.5, z - 0.025), (0.1, 0.35, 0.045), 12, 4, 0.0, 33);
        blob(m, &f, Paint::Olive, (0.26, 0.38, z - 0.005), (0.07, 0.13, 0.04), 8, 4, 0.05, 36);
        blob(m, &f, Paint::Render, (0.25, 0.64, z - 0.01), (0.06, 0.09, 0.035), 8, 4, 0.05, 37);
        for s in [0.15, 0.37] {
            f.bar(m, Paint::SteelDark, (s, 0.17, top(s, 0.17) + 0.01), (s, 0.83, top(s, 0.83) + 0.01), 0.018);
        }
        for (k, s) in [0.07, 0.47].into_iter().enumerate() {
            blob(m, &f, body, (s, 0.5, top(s, 0.5) + 0.015), (0.07, 0.32, 0.025), 12, 4, 0.0, 34 + k as u32);
        }
        for t in [0.3, 0.7] {
            f.bar(m, strap, (0.42, t, top(0.42, t)), (0.5, 0.5 + (t - 0.5) * 0.45, 0.1), 0.035);
        }
    }
}

/// The frames' own parts canister: a lilac octagonal capsule on two saddles, violet trim bands, a violet light along
/// its seam and on its top. Open: the upper half swings back on its hinge, showing frame parts laid in foam.
fn frame_canister(m: &mut Rig, l: &Local) {
    let open = m.any_open();
    let f = Pz::fixed(l);
    let (cs, cz, r, w) = (0.64, 0.52, 0.34, 0.04);
    let (t0, t1) = (0.12, 1.08);
    for t in [0.25, 0.85] {
        f.c(m, Paint::ShellTrim, [cs - 0.3, t, 0.0, cs + 0.3, t + 0.1, 0.22]);
    }
    let up = m.lid(l, "lid", 0, cs - r, cz, 95.0);
    let lower = |k: u32| k >= 4;
    let upper = |k: u32| k < 4;
    for (pz, keep, corners) in
        [(&f, &lower as &dyn Fn(u32) -> bool, 4..=8), (&up, &upper as &dyn Fn(u32) -> bool, 0..=4)]
    {
        tube(m, pz, Paint::Shell, (cs, t0, cz), (cs, t1, cz), r, w, 8, 0.0, keep, open);
        for (a, b) in [(t0 - 0.04, t0), (t1, t1 + 0.04)] {
            disc(m, pz, Paint::Shell, (cs, a, cz), (cs, b, cz), r, 8, 0.0, corners.clone());
        }
        if open {
            for (a, b) in [(t0, t0 + K), (t1 - K, t1)] {
                disc(m, pz, Paint::Inside, (cs, a, cz), (cs, b, cz), r - w - K, 8, 0.0, corners.clone());
            }
        }
        for t in [0.3, 0.84] {
            tube(m, pz, Paint::ShellTrim, (cs, t, cz), (cs, t + 0.06, cz), r + 0.02, 0.018, 8, 0.0, keep, false);
        }
    }
    // the light along the seam, a chevron on top, the end handles
    f.bar(m, Paint::LinkGlow, (cs + r + 0.005, 0.2, cz), (cs + r + 0.005, 1.0, cz), 0.03);
    let ap = r * (22.5f32).to_radians().cos() + 0.012;
    let a = 67.5f32.to_radians();
    let (ps, pz_) = (cs + ap * a.cos(), cz + ap * a.sin());
    up.bar(m, Paint::LinkGlow, (ps, 0.42, pz_), (ps, 0.78, pz_), 0.035);
    for (t, o) in [(t0 - 0.04, -0.05), (t1 + 0.04, 0.05)] {
        handle(m, &f, Paint::ShellTrim, (cs - 0.12, t, 0.4), (cs + 0.12, t, 0.4), (0.0, o, 0.0), 0.03);
    }
    if open {
        // the parts in their foam: a forearm, its hand, a joint, a link cell
        f.c(m, Paint::Foam, [cs - 0.18, t0 + 0.04, 0.3, cs + 0.14, t1 - 0.04, 0.44]);
        f.prism(m, Paint::Shell, (cs - 0.07, 0.22, 0.49), (cs - 0.07, 0.62, 0.49), 0.05, 8);
        f.c(m, Paint::ShellTrim, [cs - 0.13, 0.62, 0.44, cs - 0.01, 0.74, 0.52]);
        blob(m, &f, Paint::Shell, (cs - 0.07, 0.86, 0.5), (0.06, 0.06, 0.06), 8, 4, 0.0, 41);
        f.prism(m, Paint::LinkGlow, (cs + 0.08, 0.7, 0.485), (cs + 0.08, 0.95, 0.485), 0.045, 8);
        f.prism(m, Paint::ShellTrim, (cs + 0.08, 0.66, 0.485), (cs + 0.08, 0.7, 0.485), 0.05, 8);
    }
}

/// The orbital drop cache the ship fires down: an upright lilac octagonal pod on three legs, a scorched heat shield,
/// a nose cone, violet light strips and a side hatch. Open: the hatch swings out on a rack with a link cell.
fn drop_cache(m: &mut Rig, l: &Local) {
    let open = m.any_open();
    let f = Pz::fixed(l);
    let (cs, ct, r, w) = (0.62, 0.65, 0.42, 0.05);
    let (z0, z1) = (0.25, 1.35);
    let ph = -22.5;
    f.frustum(m, Paint::SteelDark, (cs, ct, 0.1), (cs, ct, z0), 0.3, r, 8);
    for deg in [90.0f32, 210.0, 330.0] {
        let (c, s) = (deg.to_radians().cos(), deg.to_radians().sin());
        let foot = (cs + 0.56 * c, ct + 0.56 * s);
        f.bar(m, Paint::ShellTrim, (cs + 0.36 * c, ct + 0.36 * s, 0.6), (foot.0, foot.1, 0.05), 0.06);
        f.prism(m, Paint::SteelDark, (foot.0, foot.1, 0.0), (foot.0, foot.1, 0.05), 0.08, 8);
    }
    // the body's wall; the front facet only above and below the hatch
    let (hz0, hz1) = (0.38, 1.22);
    tube(m, &f, Paint::Shell, (cs, ct, z0), (cs, ct, z1), r, w, 8, ph, &|k| k != 0, open);
    for (a, b) in [(z0, hz0), (hz1, z1)] {
        tube(m, &f, Paint::Shell, (cs, ct, a), (cs, ct, b), r, w, 8, ph, &|k| k == 0, open);
    }
    let ri = r - w - K;
    disc(m, &f, Paint::Shell, (cs, ct, z0), (cs, ct, z0 + 0.05), ri, 8, ph, all(8));
    disc(m, &f, Paint::Shell, (cs, ct, z1 - 0.05), (cs, ct, z1), ri, 8, ph, all(8));
    for z in [z0, z1 - 0.07] {
        tube(m, &f, Paint::ShellTrim, (cs, ct, z), (cs, ct, z + 0.07), r + 0.025, 0.022, 8, ph, &|_| true, false);
    }
    // the top: a cap, the nose, the tip, an antenna
    disc(m, &f, Paint::ShellTrim, (cs, ct, z1), (cs, ct, z1 + 0.05), r + 0.02, 8, ph, all(8));
    f.frustum(m, Paint::Shell, (cs, ct, z1 + 0.05), (cs, ct, 1.75), 0.4, 0.16, 8);
    f.prism(m, Paint::ShellTrim, (cs, ct, 1.75), (cs, ct, 1.82), 0.1, 8);
    f.bar(m, Paint::SteelDark, (cs, ct, 1.82), (cs, ct, 1.89), 0.02);
    // light strips on the facets beside the hatch
    let ap = r * 22.5f32.to_radians().cos() + 0.012;
    for deg in [45.0f32, -45.0, 180.0] {
        let (c, s) = (deg.to_radians().cos(), deg.to_radians().sin());
        f.bar(m, Paint::LinkGlow, (cs + ap * c, ct + ap * s, 0.5), (cs + ap * c, ct + ap * s, 1.1), 0.04);
    }
    // the hatch in the front facet, hinged on its far side
    let fs = cs + r * 22.5f32.to_radians().cos();
    let (ht0, ht1) = (ct - 0.15, ct + 0.15);
    let dp = m.door(l, "hatch", 0, fs, ht1, 100.0, 1.0);
    dp.c(m, Paint::Shell, [fs - w, ht0, hz0, fs, ht1, hz1]);
    dp.c(m, Paint::LinkGlow, [fs, ht0 + 0.08, 0.95, fs + 0.008, ht1 - 0.08, 1.15]);
    handle(m, &dp, Paint::ShellTrim, (fs, ht0 + 0.05, 0.62), (fs, ht0 + 0.05, 0.82), (0.04, 0.0, 0.0), 0.025);
    if open {
        dp.c(m, Paint::Inside, [fs - w - K, ht0 + 0.02, hz0 + 0.02, fs - w, ht1 - 0.02, hz1 - 0.02]);
        disc(m, &f, Paint::Inside, (cs, ct, z0 + 0.05), (cs, ct, z0 + 0.05 + K), ri, 8, ph, all(8));
        let fl = z0 + 0.05 + K;
        f.prism(m, Paint::SteelDark, (cs - 0.08, ct, fl), (cs - 0.08, ct, z1 - 0.05), 0.04, 8);
        f.c(m, Paint::Steel, [cs - 0.2, ct - 0.2, 0.7, cs + 0.22, ct + 0.2, 0.72]);
        f.prism(m, Paint::LinkGlow, (cs + 0.08, ct, 0.72), (cs + 0.08, ct, 0.95), 0.07, 8);
        f.prism(m, Paint::ShellTrim, (cs + 0.08, ct, 0.95), (cs + 0.08, ct, 0.98), 0.075, 8);
        f.c(m, Paint::ShellTrim, [cs - 0.1, ct - 0.18, fl, cs + 0.2, ct + 0.12, 0.48]);
    }
}

/// A four-drawer filing cabinet: cream steel on a plinth, each drawer with a handle and a label holder. Open: the top
/// drawer pulled right out with hanging files in it, the next one ajar.
fn filing_cabinet(m: &mut Rig, l: &Local) {
    let open = m.any_open();
    let f = Pz::fixed(l);
    let (s0, s1, t0, t1) = (0.02, 0.64, 0.03, 0.49);
    let (body, trim) = (Paint::Box(4), Paint::BoxFrame(4));
    f.c(m, Paint::SteelDark, [s0 + 0.02, t0 + 0.02, 0.0, s1 - 0.02, t1 - 0.02, 0.06]);
    cabinet(m, &f, body, open, [s0, t0, 0.06, s1, t1, 1.34], 0.025);
    f.c(m, trim, [s0 - 0.005, t0 - 0.005, 1.34, s1 + 0.005, t1 + 0.005, 1.36]);
    f.prism(m, Paint::Steel, (s1, 0.44, 1.31), (s1 + 0.02, 0.44, 1.31), 0.014, 8);
    let files = [Paint::Cardboard, Paint::Render, Paint::Cardboard, Paint::SignTeal, Paint::Cardboard, Paint::Render];
    // four drawers, each its own space, counted from the top; the catalogue's open look has the top one out and the
    // next one ajar
    let drawers = [
        ("drawer 1", 1.02, 1.29, 1.0),
        ("drawer 2", 0.72, 1.0, 0.36),
        ("drawer 3", 0.4, 0.7, 0.0),
        ("drawer 4", 0.08, 0.38, 0.0),
    ];
    for (k, (name, za, zb, show)) in drawers.into_iter().enumerate() {
        let dp = m.slide(l, name, k as u8, (0.42, 0.0, 0.0), show);
        dp.c(m, body, [s1, t0 + 0.01, za, s1 + 0.025, t1 - 0.01, zb]);
        let e = s1 + 0.025;
        dp.c(m, Paint::SteelDark, [e, 0.18, zb - 0.1, e + 0.02, 0.34, zb - 0.075]);
        dp.c(m, Paint::Steel, [e, 0.2, zb - 0.06, e + 0.005, 0.32, zb - 0.03]);
        dp.c(m, Paint::Render, [e + 0.005, 0.21, zb - 0.055, e + 0.008, 0.31, zb - 0.035]);
        if m.open_pz(&dp) {
            tub(m, &dp, body, true, [s1 - 0.55, t0 + 0.035, za + 0.02, s1, t1 - 0.035, zb - 0.06], 0.015);
            for (j, paint) in files.iter().enumerate() {
                let s = s1 - 0.5 + j as f32 * 0.075;
                dp.c(m, *paint, [s, t0 + 0.06, za + 0.06, s + 0.012, t1 - 0.06, zb - 0.04]);
                let tt = t0 + 0.08 + (j % 3) as f32 * 0.1;
                dp.c(m, Paint::SignCoral, [s, tt, zb - 0.04, s + 0.012, tt + 0.07, zb - 0.015]);
            }
        }
    }
}

/// A two-door steel locker on a plinth: louvred doors with handles and number plates, a sloped hood. Open: the right
/// door swings out on a shelf, a hook rail with a jacket on it, and boots.
fn locker(m: &mut Rig, l: &Local) {
    let open = m.any_open();
    let f = Pz::fixed(l);
    let (s0, s1, t0, t1) = (0.02, 0.5, 0.03, 0.83);
    let (z0, z1) = (0.08, 1.84);
    let (body, trim, groove) = (Paint::Box(1), Paint::BoxFrame(1), Paint::BoxGroove(1));
    f.c(m, Paint::SteelDark, [s0, t0, 0.0, s1, t1, z0]);
    let w = 0.025;
    cabinet(m, &f, body, open, [s0, t0, z0, s1, t1, z1], w);
    let (a, b) = (f.p(s0, t0, z1), f.p(s1 + 0.03, t1, 1.92));
    m.at(&f).wedge(trim, a, b, Vec3::NEG_X);
    let e = s1 + 0.025;
    // two doors on two spaces (the divider runs between them): the left hinged on its near side, the right on its far
    for (k, (a, b)) in [(t0 + 0.01, 0.425), (0.435, t1 - 0.01)].into_iter().enumerate() {
        let dp = if k == 0 {
            m.near_door(l, "left door", 0, e, a, 100.0, 0.0)
        } else {
            m.door(l, "right door", 1, e, b, 100.0, 1.0)
        };
        leaf(m, &dp, body, [s1, a, 0.1, e, b, 1.82], 0.03);
        for z in [0.2, 0.26, 0.32, 1.58, 1.64, 1.7] {
            dp.c(m, groove, [e, a + 0.08, z, e + 0.007, b - 0.08, z + 0.025]);
        }
        let ht = if k == 0 { b - 0.06 } else { a + 0.03 };
        dp.c(m, Paint::SteelDark, [e, ht, 0.9, e + 0.02, ht + 0.03, 1.08]);
        let mid = (a + b) / 2.0;
        dp.c(m, Paint::Render, [e, mid - 0.04, 1.4, e + 0.005, mid + 0.04, 1.46]);
    }
    if open {
        let [cs0, _, cz0, _, ct1, _] = cavity([s0, t0, z0, s1, t1, z1], w);
        f.c(m, body, [cs0, 0.425, cz0, s1, 0.435, z1 - w - K]);
        f.c(m, body, [cs0, 0.435, 1.5, s1 - 0.02, ct1, 1.52]);
        f.bar(m, Paint::Steel, (0.25, 0.45, 1.42), (0.25, 0.78, 1.42), 0.02);
        f.bar(m, Paint::Steel, (0.25, 0.63, 1.42), (0.25, 0.63, 1.36), 0.015);
        blob(m, &f, Paint::Olive, (0.25, 0.63, 1.04), (0.11, 0.14, 0.32), 10, 6, 0.06, 51);
        for (k, t) in [0.53, 0.7].into_iter().enumerate() {
            blob(m, &f, Paint::Rubber, (0.32, t, cz0 + 0.05), (0.1, 0.045, 0.05), 8, 4, 0.05, 52 + k as u32);
        }
    }
}

/// A chest cooler: a white body on teal feet and band, a teal lid with a moulded top and cup holders, rubber
/// T-latches, end handles, a drain plug. Open: ice and drink cans inside.
fn cooler(m: &mut Rig, l: &Local) {
    let open = m.any_open();
    let f = Pz::fixed(l);
    let (s0, s1, t0, t1) = (0.13, 0.6, 0.04, 0.91);
    let zl = 0.48;
    let (accent, trim) = (Paint::Box(2), Paint::BoxFrame(2));
    for (s, t) in [(s0, t0), (s1 - 0.08, t0), (s0, t1 - 0.08), (s1 - 0.08, t1 - 0.08)] {
        f.c(m, accent, [s + 0.01, t + 0.01, 0.0, s + 0.07, t + 0.07, 0.045]);
    }
    tub(m, &f, Paint::Render, open, [s0, t0, 0.04, s1, t1, zl], 0.04);
    f.c(m, accent, [s0 - 0.008, t0 - 0.008, 0.045, s1 + 0.008, t1 + 0.008, 0.1]);
    f.c(m, Paint::SignCoral, [s1, 0.3, 0.2, s1 + 0.006, 0.65, 0.26]);
    f.prism(m, Paint::SteelDark, (s1, 0.85, 0.15), (s1 + 0.03, 0.85, 0.15), 0.02, 8);
    for (t, o) in [(t0, -0.05), (t1, 0.05)] {
        handle(m, &f, Paint::SteelDark, (0.27, t, 0.38), (0.46, t, 0.38), (0.0, o, 0.0), 0.03);
    }
    let lp = m.lid(l, "lid", 0, s0, zl, 100.0);
    lid(m, &lp, accent, [s0 - 0.01, t0 - 0.01, zl, s1 + 0.01, t1 + 0.01, zl + 0.07], 0.05);
    lp.c(m, accent, [s0 + 0.06, t0 + 0.06, zl + 0.07, s1 - 0.06, t1 - 0.06, zl + 0.095]);
    for t in [0.16, 0.79] {
        lp.prism(m, trim, (0.4, t, zl + 0.07), (0.4, t, zl + 0.075), 0.045, 10);
    }
    for t in [0.2, 0.75] {
        f.c(m, Paint::Rubber, [s1, t - 0.03, 0.36, s1 + 0.02, t + 0.03, zl - 0.01]);
        lp.c(m, Paint::Rubber, [s1 + 0.01, t - 0.045, zl + 0.01, s1 + 0.03, t + 0.045, zl + 0.05]);
    }
    if open {
        let fl = 0.04 + 0.04 + K;
        for k in 0..7 {
            let (s, t) = (s0 + 0.08 + hash01(k as f32, 1.0, 61) * 0.28, t0 + 0.08 + k as f32 * 0.1);
            f.c(m, Paint::Ice, [s, t, fl, s + 0.08, t + 0.07, fl + 0.05 + hash01(k as f32, 2.0, 61) * 0.04]);
        }
        for (k, paint) in [Paint::Box(0), Paint::Box(6), Paint::SignTeal].into_iter().enumerate() {
            let (s, t) = (0.42, 0.25 + k as f32 * 0.16);
            f.prism(m, paint, (s, t, fl), (s, t, fl + 0.12), 0.033, 8);
            f.prism(m, Paint::Steel, (s, t, fl + 0.12), (s, t, fl + 0.13), 0.028, 8);
        }
    }
}

/// A roll cage of electronic waste: a steel frame on casters, mesh on three sides, a drop-down front flap; inside, a
/// stack of flat screens, a computer tower with a printer on it, boards and a coiled cable. Open: the flap is down.
fn ewaste_cage(m: &mut Rig, l: &Local) {
    let f = Pz::fixed(l);
    let (s0, s1, t0, t1) = (0.04, 0.86, 0.03, 1.22);
    let (zd, zt) = (0.16, 1.74);
    for (s, t) in [(0.12, 0.12), (0.78, 0.12), (0.12, 1.13), (0.78, 1.13)] {
        caster(m, &f, s, t, 0.1);
    }
    f.c(m, Paint::SteelDark, [s0, t0, 0.1, s1, t1, zd]);
    f.c(m, Paint::Steel, [s0 + 0.02, t0 + 0.02, zd, s1 - 0.02, t1 - 0.02, zd + 0.01]);
    for (s, t) in [(s0, t0), (s1 - 0.04, t0), (s0, t1 - 0.04), (s1 - 0.04, t1 - 0.04)] {
        f.c(m, Paint::SteelDark, [s, t, zd, s + 0.04, t + 0.04, zt]);
    }
    let (a, b, c, d) = (s0 + 0.02, s1 - 0.02, t0 + 0.02, t1 - 0.02);
    for z in [zt - 0.02, 0.95] {
        for (p, q) in [((a, c), (a, d)), ((a, c), (b, c)), ((a, d), (b, d))] {
            f.bar(m, Paint::SteelDark, (p.0, p.1, z), (q.0, q.1, z), 0.035);
        }
    }
    f.bar(m, Paint::SteelDark, (b, c, zt - 0.02), (b, d, zt - 0.02), 0.035);
    // the mesh: back, ends, the front above the flap
    for k in 1..12 {
        let t = t0 + (t1 - t0) * k as f32 / 12.0;
        f.bar(m, Paint::Steel, (a, t, zd), (a, t, zt - 0.02), 0.014);
        f.bar(m, Paint::Steel, (b, t, 0.95), (b, t, zt - 0.02), 0.014);
    }
    for k in 1..8 {
        let s = s0 + (s1 - s0) * k as f32 / 8.0;
        for t in [c, d] {
            f.bar(m, Paint::Steel, (s, t, zd), (s, t, zt - 0.02), 0.014);
        }
    }
    for z in [0.55, 1.35] {
        f.bar(m, Paint::Steel, (a, c, z), (a, d, z), 0.012);
        for t in [c, d] {
            f.bar(m, Paint::Steel, (a, t, z), (b, t, z), 0.012);
        }
    }
    // the flap
    let fp = m.flap(l, "flap", 0, s1, zd, 92.0);
    let (fz0, fz1, fs) = (zd + 0.02, 0.92, s1 - 0.02);
    for (p, q) in [
        ((c + 0.04, fz0), (d - 0.04, fz0)),
        ((c + 0.04, fz1), (d - 0.04, fz1)),
        ((c + 0.04, fz0), (c + 0.04, fz1)),
        ((d - 0.04, fz0), (d - 0.04, fz1)),
    ] {
        fp.bar(m, Paint::SteelDark, (fs, p.0, p.1), (fs, q.0, q.1), 0.03);
    }
    for k in 1..11 {
        let t = c + 0.04 + (d - c - 0.08) * k as f32 / 11.0;
        fp.bar(m, Paint::Steel, (fs, t, fz0), (fs, t, fz1), 0.014);
    }
    fp.bar(m, Paint::Steel, (fs, c + 0.04, 0.55), (fs, d - 0.04, 0.55), 0.012);
    fp.c(m, Paint::LineYellow, [fs + 0.012, 0.5, 0.78, fs + 0.018, 0.75, 0.88]);
    // the waste
    let z = zd + 0.01;
    for (k, (s, t, h)) in [(0.12, 0.1, 0.0), (0.14, 0.12, 0.08)].into_iter().enumerate() {
        let zz = z + h;
        let _ = k;
        f.c(m, Paint::SteelDark, [s, t, zz, s + 0.06, t + 0.55, zz + 0.38]);
        f.c(m, Paint::Glass, [s + 0.06, t + 0.03, zz + 0.03, s + 0.065, t + 0.52, zz + 0.35]);
    }
    f.c(m, Paint::Render, [0.35, 0.8, z, 0.75, 1.0, z + 0.45]);
    f.c(m, Paint::SteelDark, [0.75, 0.83, z + 0.25, 0.755, 0.97, z + 0.4]);
    f.c(m, Paint::CabWhite, [0.38, 0.78, z + 0.45, 0.72, 1.12, z + 0.6]);
    f.c(m, Paint::SteelDark, [0.72, 0.85, z + 0.52, 0.725, 1.05, z + 0.55]);
    for k in 0..4 {
        let zz = z + k as f32 * 0.025;
        let dt = hash01(k as f32, 0.0, 71) * 0.05;
        f.c(m, Paint::LeafDark, [0.35, 0.2 + dt, zz, 0.7, 0.55 + dt, zz + 0.02]);
    }
    hoop(m, &f, Paint::Rubber, (0.52, 0.38, z + 0.13), Vec3::X, Vec3::Y, 0.14, 0.14, 0.03, 0.0, 360.0, 12);
    hoop(m, &f, Paint::Rubber, (0.53, 0.39, z + 0.16), Vec3::X, Vec3::Y, 0.12, 0.12, 0.03, 0.0, 360.0, 12);
    f.c(m, Paint::SteelDark, [0.25, 0.65, z, 0.33, 0.95, z + 0.05]);
}

/// A backpack lying on its back: the main bag, a front pocket, the lid on top, compression straps over it, a bottle
/// pocket, the shoulder straps showing beside it. Open: the lid thrown back over the pocket, the drawstring mouth open.
fn backpack(m: &mut Rig, l: &Local) {
    let f = Pz::fixed(l);
    let top = m.swap("lid", 0);
    let (body, dark, strap) = (Paint::Box(0), Paint::BoxFrame(0), Paint::Hazard);
    let (cs, ct, cz) = (0.36, 0.28, 0.14);
    let (rs, rt, rz) = (0.3, 0.21, 0.14);
    blob(m, &f, body, (cs, ct, cz), (rs, rt, rz), 10, 6, 0.04, 81);
    blob(m, &f, dark, (0.3, ct, 0.25), (0.17, 0.15, 0.07), 8, 4, 0.04, 82);
    blob(m, &f, dark, (0.25, 0.07, 0.12), (0.1, 0.045, 0.08), 8, 4, 0.04, 83);
    for s in [0.18, 0.5] {
        let k = (1.0 - ((s - cs) / rs).powi(2)).sqrt();
        hoop(m, &f, strap, (s, ct, cz), Vec3::Y, Vec3::Z, rt * k + 0.012, rz * k + 0.012, 0.025, 10.0, 170.0, 8);
        f.c(m, Paint::SteelDark, [s - 0.02, ct - rt * k - 0.03, cz + 0.02, s + 0.02, ct - rt * k - 0.005, cz + 0.06]);
    }
    // the shoulder straps, out from under it on both sides in loose loops
    for side in [-1.0f32, 1.0] {
        let t = |d: f32| ct + side * d;
        let pts = [
            (0.55, t(0.13), 0.1),
            (0.5, t(0.24), 0.025),
            (0.4, t(0.29), 0.025),
            (0.26, t(0.28), 0.025),
            (0.19, t(0.22), 0.025),
            (0.15, t(0.13), 0.1),
        ];
        for w in pts.windows(2) {
            f.bar(m, strap, w[0], w[1], 0.045);
        }
    }
    f.bar(m, strap, (0.68, ct - 0.05, 0.16), (0.72, ct, 0.2), 0.025);
    // the lid buckled down while it is shut; thrown back over the pocket, the drawstring mouth open
    let sh = m.shut(l, top);
    blob(m, &sh, dark, (0.6, ct, 0.2), (0.13, 0.2, 0.08), 9, 4, 0.04, 84);
    sh.bar(m, strap, (0.6, ct - 0.08, 0.27), (0.42, ct - 0.08, 0.29), 0.025);
    sh.bar(m, strap, (0.6, ct + 0.08, 0.27), (0.42, ct + 0.08, 0.29), 0.025);
    let op = m.opened(l, top);
    tube(m, &op, dark, (0.6, ct, 0.16), (0.68, ct, 0.16), 0.14, 0.025, 10, 0.0, &|_| true, false);
    disc(m, &op, Paint::Inside, (0.6, ct, 0.16), (0.61, ct, 0.16), 0.11, 10, 0.0, all(10));
    blob(m, &op, dark, (0.3, ct, 0.33), (0.13, 0.19, 0.045), 9, 4, 0.04, 85);
    op.bar(m, strap, (0.42, ct - 0.08, 0.33), (0.62, ct - 0.1, 0.27), 0.025);
}

// ---------------------------------------------------------------------------------------------- the port's

/// A reefer mechanic's parts locker: a white two-door cabinet with a teal band, a gauge manifold and its coloured hoses
/// on the left door, refrigerant bottles on the roof, a hose coiled on its side. Open: the right door swings out on
/// shelves of compressor parts, filters and a coil of copper pipe.
fn reefer_locker(m: &mut Rig, l: &Local) {
    let open = m.any_open();
    let f = Pz::fixed(l);
    let (s0, s1, t0, t1) = (0.03, 0.56, 0.04, 0.96);
    let (z0, z1) = (0.08, 1.25);
    for t in [t0 + 0.04, t1 - 0.12] {
        f.c(m, Paint::SteelDark, [s0, t, 0.0, s1, t + 0.08, z0]);
    }
    let w = 0.025;
    cabinet(m, &f, Paint::Render, open, [s0, t0, z0, s1, t1, z1], w);
    f.c(m, Paint::SignTeal, [s0 - 0.006, t0 - 0.006, 1.1, s1, t1 + 0.006, 1.16]);
    // the roof: a plate, a cradle, two bottles
    f.c(m, Paint::Steel, [s0 - 0.01, t0 - 0.01, z1, s1 + 0.03, t1 + 0.01, z1 + 0.03]);
    for t in [0.2, 0.75] {
        f.c(m, Paint::SteelDark, [s0 + 0.03, t, z1 + 0.03, s1 - 0.03, t + 0.05, z1 + 0.08]);
    }
    for (s, a, b, paint) in [(0.17, 0.1, 0.82, Paint::SignTeal), (0.42, 0.16, 0.88, Paint::SignCoral)] {
        let z = z1 + 0.03 + 0.11;
        f.prism(m, paint, (s, a, z), (s, b, z), 0.11, 10);
        f.frustum(m, paint, (s, b, z), (s, b + 0.05, z), 0.11, 0.05, 10);
        f.prism(m, Paint::SteelDark, (s, b + 0.05, z), (s, b + 0.09, z), 0.03, 6);
    }
    // the hose coiled on the near side
    f.bar(m, Paint::SteelDark, (0.3, t0, 0.95), (0.3, t0 - 0.07, 0.95), 0.025);
    for (k, r) in [0.17f32, 0.15].into_iter().enumerate() {
        let t = t0 - 0.04 - k as f32 * 0.025;
        hoop(m, &f, Paint::Rubber, (0.3, t, 0.77), Vec3::X, Vec3::Z, r, r, 0.03, 0.0, 360.0, 12);
    }
    // the doors
    let e = s1 + 0.025;
    let fixed = m.near_door(l, "left door", 0, e, t0 + 0.01, 95.0, 0.0);
    let dp = m.door(l, "right door", 0, e, t1 - 0.01, 95.0, 1.0);
    leaf(m, &fixed, Paint::Render, [s1, t0 + 0.01, 0.1, e, 0.495, 1.23], 0.03);
    leaf(m, &dp, Paint::Render, [s1, 0.505, 0.1, e, t1 - 0.01, 1.23], 0.03);
    for z in [0.2, 0.27, 0.34] {
        dp.c(m, Paint::Steel, [e, 0.6, z, e + 0.006, 0.88, z + 0.025]);
    }
    dp.c(m, Paint::SteelDark, [e, 0.52, 0.6, e + 0.02, 0.55, 0.8]);
    fixed.c(m, Paint::SteelDark, [e, 0.45, 0.6, e + 0.02, 0.48, 0.8]);
    dp.c(m, Paint::SignTeal, [e, 0.62, 0.85, e + 0.006, 0.84, 1.05]);
    for deg in [0.0f32, 60.0, 120.0] {
        let (c, s) = (deg.to_radians().cos() * 0.075, deg.to_radians().sin() * 0.075);
        dp.bar(m, Paint::LineWhite, (e + 0.01, 0.73 - c, 0.95 - s), (e + 0.01, 0.73 + c, 0.95 + s), 0.018);
    }
    // the manifold on the left door: two gauges, a bar, three hoses hanging
    for (t, rim) in [(0.17, Paint::SignTeal), (0.37, Paint::SignCoral)] {
        fixed.prism(m, rim, (e, t, 0.95), (e + 0.02, t, 0.95), 0.07, 12);
        fixed.prism(m, Paint::Render, (e + 0.02, t, 0.95), (e + 0.026, t, 0.95), 0.058, 12);
        fixed.bar(m, Paint::Hazard, (e + 0.03, t, 0.95), (e + 0.03, t + 0.03, 0.99), 0.008);
    }
    fixed.prism(m, Paint::Steel, (e + 0.03, 0.12, 0.82), (e + 0.03, 0.42, 0.82), 0.025, 8);
    for (t, paint) in [(0.18, Paint::Box(1)), (0.27, Paint::Box(6)), (0.36, Paint::SignCoral)] {
        fixed.bar(m, paint, (e + 0.04, t, 0.8), (e + 0.05, t, 0.35), 0.025);
    }
    if open {
        let [cs0, ct0, cz0, _, ct1, _] = cavity([s0, t0, z0, s1, t1, z1], w);
        for z in [0.5, 0.88] {
            f.c(m, Paint::Render, [cs0, ct0, z, s1 - 0.02, ct1, z + 0.02]);
        }
        f.prism(m, Paint::Steel, (0.28, 0.72, cz0), (0.28, 0.72, 0.36), 0.12, 10);
        f.prism(m, Paint::SteelDark, (0.28, 0.72, 0.36), (0.28, 0.72, 0.4), 0.06, 8);
        f.c(m, Paint::Cardboard, [0.1, 0.52, cz0, 0.4, 0.6, 0.3]);
        for k in 0..2 {
            let t = 0.56 + k as f32 * 0.18;
            f.c(m, Paint::Cardboard, [0.12, t, 0.52, 0.42, t + 0.15, 0.72]);
        }
        f.prism(m, Paint::SignTeal, (0.3, 0.9, 0.52), (0.3, 0.9, 0.75), 0.04, 8);
        hoop(m, &f, Paint::Brass, (0.3, 0.72, 0.92), Vec3::X, Vec3::Y, 0.15, 0.15, 0.025, 0.0, 360.0, 12);
        hoop(m, &f, Paint::Brass, (0.3, 0.72, 0.945), Vec3::X, Vec3::Y, 0.13, 0.13, 0.025, 0.0, 360.0, 12);
    }
}

/// A wooden crate on a pallet that customs has seized: dark battens, a brace, the yellow seizure tape over it, a red
/// SEIZED plate and a seal tag. Open: the lid pried off and leaning on its side, straw and packages inside.
fn customs_crate(m: &mut Rig, l: &Local) {
    let open = m.any_open();
    let f = Pz::fixed(l);
    pallet(m, &f, 0.05, 0.4);
    let (s0, s1, t0, t1) = (0.08, 1.22, 0.43, 1.37);
    let (z0, z1) = (0.144, 1.0);
    let d = 0.015;
    let dark = Paint::WoodDark;
    tub(m, &f, Paint::Wood, open, [s0, t0, z0, s1, t1, z1], 0.03);
    for (a, b) in [(z0 + 0.01, z0 + 0.08), (z1 - 0.08, z1 - 0.005)] {
        f.c(m, dark, [s0 - d, t0 - d, a, s1 + d, t1 + d, b]);
    }
    corner_posts(m, &f, dark, [s0, t0, z0 + 0.08, s1, t1, z1 - 0.08], 0.085, d);
    f.bar(m, dark, (s0 + 0.12, t0 - d * 0.7, z0 + 0.12), (s1 - 0.12, t0 - d * 0.7, z1 - 0.12), 0.06);
    for k in 1..4 {
        let z = z0 + (z1 - z0) * k as f32 / 4.0;
        f.c(m, dark, [s0 + 0.08, t0 - 0.004, z - 0.008, s1 - 0.08, t0, z + 0.008]);
    }
    // the SEIZED plate on the front and the tape down it, the seal tag
    f.c(m, Paint::SignCoral, [s1, 0.6, 0.45, s1 + 0.006, 1.2, 0.72]);
    for k in 0..4 {
        let t = 0.66 + k as f32 * 0.13;
        f.c(m, Paint::LineWhite, [s1 + 0.006, t, 0.54, s1 + 0.01, t + 0.08, 0.63]);
    }
    f.bar(m, Paint::SteelDark, (s1 + 0.02, 1.25, 0.9), (s1 + 0.03, 1.27, 0.78), 0.008);
    f.c(m, Paint::SignCoral, [s1 + 0.02, 1.23, 0.68, s1 + 0.03, 1.31, 0.78]);
    // the lid: on top, or leaning on the near side
    let lp = m.lifted(l, "lid", 0, (0.0, t0, z1), Vec3::X, 71.0, (0.0, 0.12 - t0, -z1));
    lid(m, &lp, Paint::Wood, [s0, t0, z1, s1, t1, z1 + 0.06], 0.04);
    // the tape down the front: whole while the lid is on, torn short once it is off
    for (pz, lo) in [(m.shut(l, 0), 0.25), (m.opened(l, 0), 0.55)] {
        pz.c(m, Paint::LineYellow, [s1 + d + 0.002, 0.85, lo, s1 + d + 0.01, 0.95, z1]);
    }
    for s in [0.12, 0.6, 1.08] {
        lp.c(m, dark, [s, t0 + 0.02, z1 + 0.06, s + 0.1, t1 - 0.02, z1 + 0.085]);
    }
    lp.c(m, Paint::LineYellow, [s0 - 0.005, 0.85, z1 + 0.085, s1 + 0.005, 0.95, z1 + 0.09]);
    if open {
        let fl = z0 + 0.03 + K;
        for (k, (s, t, r)) in [(0.35, 0.75, 0.25), (0.85, 1.05, 0.28), (0.95, 0.65, 0.2)].into_iter().enumerate() {
            blob(m, &f, Paint::Sand, (s, t, 0.5), (r, r * 0.9, 0.16), 8, 4, 0.2, 91 + k as u32);
        }
        f.c(m, Paint::Wrap, [0.45, 0.8, fl, 0.8, 1.15, 0.72]);
        f.c(m, Paint::Box(7), [0.15, 1.0, fl, 0.44, 1.28, 0.6]);
    }
}

/// A ship's stores drum on a dolly: blue, two rolling hoops, the bolted clamp ring on its lid, a stencil plate.
/// Open: the lid and its ring off and leaning on the front, the drum's rim and lining showing, a coil of rope inside.
fn stores_drum(m: &mut Rig, l: &Local) {
    let open = m.any_open();
    let f = Pz::fixed(l);
    let (cs, ct) = (0.42, 0.42);
    let (body, trim) = (Paint::Box(1), Paint::BoxFrame(1));
    let (z0, z1, r) = (0.1, 0.98, 0.3);
    f.prism(m, Paint::SteelDark, (cs, ct, 0.06), (cs, ct, z0), 0.3, 12);
    for deg in [30.0f32, 150.0, 270.0] {
        let (c, s) = (deg.to_radians().cos() * 0.22, deg.to_radians().sin() * 0.22);
        caster(m, &f, cs + c, ct + s, 0.06);
    }
    if open {
        tube(m, &f, body, (cs, ct, z0), (cs, ct, z1 - 0.03), r, 0.015, 16, 0.0, &|_| true, true);
        disc(m, &f, body, (cs, ct, z0), (cs, ct, z0 + 0.02), r - 0.015 - K, 16, 0.0, all(16));
        disc(m, &f, Paint::Inside, (cs, ct, z0 + 0.02), (cs, ct, z0 + 0.02 + K), r - 0.015 - K, 16, 0.0, all(16));
        hoop(m, &f, Paint::Sand, (cs, ct, z0 + 0.05), Vec3::X, Vec3::Y, 0.18, 0.18, 0.035, 0.0, 360.0, 12);
        hoop(m, &f, Paint::Sand, (cs, ct, z0 + 0.08), Vec3::X, Vec3::Y, 0.15, 0.15, 0.035, 0.0, 360.0, 12);
    } else {
        disc(m, &f, body, (cs, ct, z0), (cs, ct, z1 - 0.03), r, 16, 0.0, all(16));
    }
    tube(m, &f, trim, (cs, ct, z1 - 0.03), (cs, ct, z1), r + 0.005, 0.02, 16, 0.0, &|_| true, false);
    for z in [0.38, 0.68] {
        tube(m, &f, trim, (cs, ct, z), (cs, ct, z + 0.03), r + 0.012, 0.02, 16, 0.0, &|_| true, false);
    }
    f.c(m, Paint::Render, [cs + r - 0.02, ct - 0.1, 0.47, cs + r + 0.005, ct + 0.1, 0.6]);
    f.c(m, Paint::Hazard, [cs + r + 0.005, ct - 0.07, 0.5, cs + r + 0.009, ct + 0.07, 0.53]);
    let lp = m.lifted(l, "lid", 0, (cs, ct, z1), Vec3::Y, 75.0, (0.41, 0.0, -0.64));
    disc(m, &lp, body, (cs, ct, z1 - 0.01), (cs, ct, z1 + 0.02), r - 0.005, 16, 0.0, all(16));
    tube(m, &lp, Paint::Steel, (cs, ct, z1 - 0.025), (cs, ct, z1 + 0.035), r + 0.02, 0.035, 16, 0.0, &|_| true, false);
    lp.c(m, Paint::SteelDark, [cs - 0.04, ct - r - 0.06, z1 - 0.02, cs + 0.04, ct - r - 0.015, z1 + 0.03]);
    lp.prism(m, Paint::SteelDark, (cs + 0.12, ct + 0.1, z1 + 0.02), (cs + 0.12, ct + 0.1, z1 + 0.04), 0.035, 6);
    if open {
        disc(m, &lp, Paint::Inside, (cs, ct, z1 - 0.01 - K), (cs, ct, z1 - 0.01), r - 0.05, 16, 0.0, all(16));
    }
}

// ---------------------------------------------------------------------------------------------- the canyon's

/// A spent-fuel transport cask on its cradle: a steel cylinder ringed with cooling fins, trunnions, a yellow warning
/// band, the bolted lid on its end. Open: the lid swung aside on its hinge, the rods glowing blue in their basket.
fn fuel_cask(m: &mut Rig, l: &Local) {
    let open = m.any_open();
    let f = Pz::fixed(l);
    let (ct, cz, r) = (0.575, 0.62, 0.48);
    let (s0, s1) = (0.15, 1.4);
    for t in [0.15, 0.9] {
        f.c(m, Paint::SteelDark, [0.1, t, 0.0, 1.5, t + 0.1, 0.08]);
    }
    for s in [0.3, 1.0] {
        f.c(m, Paint::SteelDark, [s, 0.12, 0.08, s + 0.2, 1.03, 0.3]);
    }
    disc(m, &f, Paint::Steel, (s0 - 0.05, ct, cz), (s0, ct, cz), r, 16, 0.0, all(16));
    if open {
        tube(m, &f, Paint::Steel, (s0, ct, cz), (s1, ct, cz), r, 0.08, 16, 0.0, &|_| true, true);
        let ri = r - 0.08 - K;
        disc(m, &f, Paint::Inside, (s0, ct, cz), (s0 + K, ct, cz), ri, 16, 0.0, all(16));
        disc(m, &f, Paint::SteelDark, (1.18, ct, cz), (1.2, ct, cz), ri, 16, 0.0, all(16));
        let mut rods = vec![(0.0f32, 0.0f32)];
        for k in 0..6 {
            let a = (k as f32 * 60.0).to_radians();
            rods.push((a.cos() * 0.17, a.sin() * 0.17));
        }
        for (dt, dz) in rods {
            f.prism(m, Paint::CoreGlow, (1.2, ct + dt, cz + dz), (1.37, ct + dt, cz + dz), 0.065, 6);
        }
    } else {
        disc(m, &f, Paint::Steel, (s0, ct, cz), (s1, ct, cz), r, 16, 0.0, all(16));
    }
    for k in 0..7 {
        let s = 0.3 + k as f32 * 0.14;
        f.prism(m, Paint::SteelDark, (s, ct, cz), (s + 0.025, ct, cz), r + 0.04, 16);
    }
    tube(m, &f, Paint::LineYellow, (1.24, ct, cz), (1.33, ct, cz), r + 0.01, 0.02, 16, 0.0, &|_| true, false);
    for k in 0..8 {
        let a = (k as f32 * 45.0 + 22.5).to_radians();
        let (dt, dz) = (a.cos() * (r + 0.012), a.sin() * (r + 0.012));
        f.c(m, Paint::Hazard, [1.27, ct + dt - 0.03, cz + dz - 0.03, 1.3, ct + dt + 0.03, cz + dz + 0.03]);
    }
    for s in [0.42, 1.12] {
        for (a, b) in [(ct - r - 0.08, ct - r + 0.05), (ct + r - 0.05, ct + r + 0.08)] {
            f.prism(m, Paint::SteelDark, (s, a, cz), (s, b, cz), 0.07, 8);
        }
    }
    tube(m, &f, Paint::SteelDark, (s1, ct, cz), (s1 + 0.06, ct, cz), r + 0.05, 0.13, 16, 0.0, &|_| true, false);
    f.prism(m, Paint::SteelDark, (s1 + 0.04, ct + r + 0.01, cz - 0.2), (s1 + 0.04, ct + r + 0.01, cz + 0.2), 0.04, 8);
    // the lid
    let e = s1 + 0.16;
    let dp = m.door(l, "lid", 0, e, ct + r - 0.01, 100.0, 1.0);
    disc(m, &dp, Paint::Steel, (s1 + 0.06, ct, cz), (e, ct, cz), r - 0.01, 16, 0.0, all(16));
    for k in 0..8 {
        let a = (k as f32 * 45.0).to_radians();
        let (dt, dz) = (a.cos() * 0.4, a.sin() * 0.4);
        dp.prism(m, Paint::SteelDark, (e, ct + dt, cz + dz), (e + 0.04, ct + dt, cz + dz), 0.028, 6);
    }
    dp.prism(m, Paint::SteelDark, (e, ct, cz), (e + 0.05, ct, cz), 0.14, 10);
    hoop(m, &dp, Paint::SteelDark, (e + 0.09, ct, cz), Vec3::Y, Vec3::Z, 0.06, 0.06, 0.025, 0.0, 360.0, 8);
    if open {
        disc(m, &dp, Paint::Inside, (s1 + 0.06 - K, ct, cz), (s1 + 0.06, ct, cz), 0.36, 16, 0.0, all(16));
    }
}

/// A geologist's survey case: an orange hard case with a reflective strip, a carry handle, two latches, the tripod
/// lying beside it, a sample bag and a red rock. Open: the instrument nested in foam beside three core tubes.
fn survey_case(m: &mut Rig, l: &Local) {
    let open = m.any_open();
    let f = Pz::fixed(l);
    let (s0, s1, t0, t1) = (0.18, 0.55, 0.08, 0.72);
    let (zm, zl) = (0.2, 0.3);
    for (s, t) in [(s0 + 0.03, t0 + 0.04), (s1 - 0.09, t0 + 0.04), (s0 + 0.03, t1 - 0.1), (s1 - 0.09, t1 - 0.1)] {
        f.c(m, Paint::SteelDark, [s, t, 0.0, s + 0.06, t + 0.06, 0.02]);
    }
    tub(m, &f, Paint::RackOrange, open, [s0, t0, 0.02, s1, t1, zm], 0.025);
    f.c(m, Paint::LineWhite, [s1, t0 + 0.05, 0.07, s1 + 0.006, t1 - 0.05, 0.1]);
    f.prism(m, Paint::SteelDark, (s1, 0.4, 0.14), (s1 + 0.02, 0.4, 0.14), 0.025, 8);
    let lp = m.lid(l, "lid", 0, s0, zm, 105.0);
    lid(m, &lp, Paint::RackOrange, [s0, t0, zm, s1, t1, zl], 0.025);
    for s in [0.24, 0.47] {
        lp.c(m, Paint::SteelDark, [s, t0 + 0.04, zl, s + 0.03, t1 - 0.04, zl + 0.015]);
    }
    handle(m, &lp, Paint::SteelDark, (0.365, 0.3, zl), (0.365, 0.5, zl), (0.0, 0.0, 0.045), 0.024);
    for t in [0.15, 0.65] {
        latch(m, &f, &lp, s1, t, zm);
    }
    // the tripod, the sample bag, a rock
    f.c(m, Paint::SteelDark, [0.03, 0.02, 0.0, 0.16, 0.13, 0.12]);
    for (k, (a, b)) in
        [((0.06, 0.05), (0.07, 0.9)), ((0.1, 0.08), (0.09, 0.92)), ((0.13, 0.05), (0.12, 0.9))].into_iter().enumerate()
    {
        let z = 0.03 + (k % 2) as f32 * 0.04;
        f.bar(m, Paint::Wood, (a.0, a.1, z), (b.0, b.1, z - 0.005), 0.035);
        f.prism(m, Paint::Steel, (b.0, b.1, z - 0.005), (b.0, b.1 + 0.05, z - 0.01), 0.012, 6);
    }
    blob(m, &f, Paint::Sand, (0.5, 0.84, 0.075), (0.08, 0.07, 0.075), 8, 4, 0.1, 101);
    f.c(m, Paint::Hazard, [0.47, 0.82, 0.135, 0.53, 0.86, 0.155]);
    blob(m, &f, Paint::RoofTerracotta, (0.33, 0.85, 0.05), (0.07, 0.06, 0.055), 7, 4, 0.2, 102);
    if open {
        let ft = zm - 0.03;
        f.c(m, Paint::Foam, [s0 + 0.025 + K, t0 + 0.025 + K, 0.045 + K, s1 - 0.025 - K, t1 - 0.025 - K, ft]);
        f.c(m, Paint::CraneYellow, [0.24, 0.13, ft - 0.05, 0.44, 0.33, 0.33]);
        f.prism(m, Paint::SteelDark, (0.3, 0.23, 0.27), (0.48, 0.23, 0.27), 0.04, 8);
        f.prism(m, Paint::Glass, (0.48, 0.23, 0.27), (0.49, 0.23, 0.27), 0.03, 8);
        handle(m, &f, Paint::SteelDark, (0.28, 0.17, 0.33), (0.28, 0.29, 0.33), (0.0, 0.0, 0.04), 0.02);
        for s in [0.26, 0.34, 0.42] {
            f.prism(m, Paint::Steel, (s, 0.4, ft + 0.032), (s, 0.68, ft + 0.032), 0.032, 8);
            f.prism(m, Paint::RoofTerracotta, (s, 0.68, ft + 0.032), (s, 0.69, ft + 0.032), 0.026, 8);
        }
        hanging(&lp).c(m, Paint::Foam, [s0 + 0.03, t0 + 0.03, zm - K - 0.02, s1 - 0.03, t1 - 0.03, zm - K]);
    }
}

/// A blasting magazine (a day box): a red steel chest on skids, reinforcing posts, an orange hazard diamond on its
/// front, a hasp and padlock, lifting lugs, hinge knuckles at the back. Open: a timber floor, boxes of charges, a reel
/// of firing cable.
fn blasting_box(m: &mut Rig, l: &Local) {
    let open = m.any_open();
    let f = Pz::fixed(l);
    let (s0, s1, t0, t1) = (0.18, 0.8, 0.05, 1.1);
    let (zb, zl) = (0.1, 0.68);
    let (body, trim) = (Paint::Box(0), Paint::BoxFrame(0));
    for s in [s0 + 0.04, s1 - 0.14] {
        f.c(m, Paint::SteelDark, [s, t0, 0.0, s + 0.1, t1, zb]);
    }
    tub(m, &f, body, open, [s0, t0, zb, s1, t1, zl], 0.05);
    corner_posts(m, &f, trim, [s0, t0, zb + 0.01, s1, t1, zl - 0.01], 0.08, 0.012);
    let dz = 0.38;
    let dt = (t0 + t1) / 2.0;
    let dia = Pz::turned(l, (s1, dt, dz), Vec3::X, 45.0);
    dia.c(m, Paint::RackOrange, [s1, dt - 0.13, dz - 0.13, s1 + 0.008, dt + 0.13, dz + 0.13]);
    dia.c(m, Paint::Hazard, [s1 + 0.008, dt - 0.035, dz - 0.035, s1 + 0.012, dt + 0.035, dz + 0.035]);
    f.c(m, Paint::LineWhite, [s0 + 0.1, t0 - 0.006, 0.5, s1 - 0.1, t0, 0.56]);
    for t in [t0 - 0.06, t1] {
        f.prism(m, Paint::SteelDark, (0.49, t, 0.6), (0.49, t + 0.06, 0.6), 0.04, 8);
    }
    for t in [0.2, 0.95] {
        f.prism(m, Paint::SteelDark, (s0 - 0.02, t - 0.08, zl), (s0 - 0.02, t + 0.08, zl), 0.025, 8);
    }
    f.c(m, Paint::SteelDark, [s1 + 0.012, dt - 0.03, zl - 0.18, s1 + 0.03, dt + 0.03, zl - 0.06]);
    let lp = m.lid(l, "lid", 0, s0, zl, 100.0);
    let pl = m.shut(l, 0);
    pl.c(m, Paint::Steel, [s1 + 0.02, dt - 0.05, zl - 0.28, s1 + 0.06, dt + 0.05, zl - 0.18]);
    pl.bar(m, Paint::SteelDark, (s1 + 0.04, dt - 0.03, zl - 0.18), (s1 + 0.04, dt - 0.03, zl - 0.1), 0.014);
    pl.bar(m, Paint::SteelDark, (s1 + 0.04, dt + 0.03, zl - 0.18), (s1 + 0.04, dt + 0.03, zl - 0.1), 0.014);
    pl.bar(m, Paint::SteelDark, (s1 + 0.04, dt - 0.035, zl - 0.1), (s1 + 0.04, dt + 0.035, zl - 0.1), 0.014);
    lid(m, &lp, body, [s0 - 0.012, t0 - 0.012, zl, s1 + 0.012, t1 + 0.012, zl + 0.08], 0.06);
    lp.c(m, trim, [s1 + 0.012, t0 - 0.012, zl - 0.05, s1 + 0.03, t1 + 0.012, zl + 0.08]);
    lp.c(m, Paint::SteelDark, [s1 + 0.03, dt - 0.03, zl - 0.05, s1 + 0.045, dt + 0.03, zl + 0.02]);
    if open {
        let fl = zb + 0.05 + K;
        for k in 0..4 {
            let s = s0 + 0.08 + k as f32 * 0.12;
            f.c(m, Paint::Wood, [s, t0 + 0.06, fl, s + 0.1, t1 - 0.06, fl + 0.02]);
        }
        for (k, t) in [0.15, 0.42].into_iter().enumerate() {
            let z = fl + 0.02 + k as f32 * 0.0;
            f.c(m, Paint::Cardboard, [0.3, t, z, 0.6, t + 0.24, z + 0.18]);
            f.c(m, Paint::RackOrange, [0.29, t + 0.09, z, 0.61, t + 0.13, z + 0.185]);
        }
        f.prism(m, Paint::SteelDark, (0.4, 0.78, 0.29), (0.4, 0.8, 0.29), 0.15, 12);
        f.prism(m, Paint::SignCoral, (0.4, 0.8, 0.29), (0.4, 0.94, 0.29), 0.12, 12);
        f.prism(m, Paint::SteelDark, (0.4, 0.94, 0.29), (0.4, 0.96, 0.29), 0.15, 12);
    }
}

// ---------------------------------------------------------------------------------------------- the tether's

/// A cargo pod that rides the tether's climbers: a white body on skids with rounded steel corners, two rail clamps
/// on its back, a lifting ring, yellow double doors with hazard feet and a status light. Open: both doors out, totes
/// on shelves and a cargo net inside.
fn climber_pod(m: &mut Rig, l: &Local) {
    let open = m.any_open();
    let f = Pz::fixed(l);
    let (s0, s1, t0, t1) = (0.22, 1.08, 0.05, 1.1);
    let (z0, z1) = (0.1, 1.5);
    for t in [0.12, 0.93] {
        f.c(m, Paint::SteelDark, [s0, t, 0.0, s1, t + 0.1, z0]);
    }
    let w = 0.04;
    cabinet(m, &f, Paint::Render, open, [s0, t0, z0, s1, t1, z1], w);
    for (s, t) in [(s0, t0), (s1, t0), (s0, t1), (s1, t1)] {
        f.prism(m, Paint::Steel, (s, t, z0 + 0.01), (s, t, z1 + 0.02), 0.05, 8);
    }
    f.c(m, Paint::Box(6), [s0 + 0.05, t0 - 0.006, 0.3, s1 - 0.08, t0, 0.4]);
    f.c(m, Paint::SignTeal, [s0 + 0.05, t0 - 0.006, 1.2, s0 + 0.35, t0, 1.32]);
    // the rail clamps on the back, the lifting ring on top
    for z in [0.35, 1.15] {
        f.c(m, Paint::SteelDark, [s0 - 0.14, 0.4, z, s0, 0.75, z + 0.12]);
        f.c(m, Paint::SteelDark, [s0 - 0.2, 0.42, z - 0.05, s0 - 0.14, 0.73, z + 0.17]);
    }
    f.c(m, Paint::Steel, [0.5, 0.42, z1, 0.8, 0.73, z1 + 0.03]);
    hoop(m, &f, Paint::SteelDark, (0.65, 0.575, z1 + 0.1), Vec3::Y, Vec3::Z, 0.07, 0.07, 0.025, 0.0, 360.0, 10);
    // the doors
    let e = s1 + 0.03;
    let mid = (t0 + t1) / 2.0;
    for (k, (a, b)) in [(t0 + 0.06, mid - 0.005), (mid + 0.005, t1 - 0.06)].into_iter().enumerate() {
        let dp = if k == 0 {
            m.near_door(l, "left door", 0, e, a, 95.0, 1.0)
        } else {
            m.door(l, "right door", 0, e, b, 95.0, 1.0)
        };
        leaf(m, &dp, Paint::Box(6), [s1, a, z0 + 0.03, e, b, z1 - 0.03], 0.04);
        for j in 0..4 {
            let t = a + 0.04 + j as f32 * (b - a - 0.08) / 4.0;
            dp.c(m, Paint::Hazard, [e, t, z0 + 0.06, e + 0.006, t + (b - a - 0.08) / 8.0, z0 + 0.2]);
        }
        let ht = if k == 0 { b - 0.06 } else { a + 0.03 };
        dp.c(m, Paint::SteelDark, [e, ht, 0.7, e + 0.025, ht + 0.03, 0.95]);
        dp.c(m, Paint::Glass, [e, a + 0.12, 1.15, e + 0.006, b - 0.12, 1.32]);
    }
    f.c(m, Paint::SignTeal, [e, mid - 0.004, 1.38, e + 0.012, mid + 0.004, z1 - 0.03]);
    if open {
        let [cs0, ct0, cz0, _, ct1, _] = cavity([s0, t0, z0, s1, t1, z1], w);
        f.c(m, Paint::Render, [cs0, ct0, 0.78, s1 - 0.03, ct1, 0.8]);
        for (k, t) in [0.12, 0.45, 0.75].into_iter().enumerate() {
            let paint = if k == 1 { Paint::Box(6) } else { Paint::Box(2) };
            f.c(m, paint, [cs0 + 0.05, t, 0.8, cs0 + 0.55, t + 0.25, 1.05]);
            f.c(m, paint, [cs0 + 0.05, t, cz0, cs0 + 0.6, t + 0.25, cz0 + 0.3]);
        }
        for (a, b) in [((0.4, ct0, 1.4), (0.95, ct1, 0.85)), ((0.4, ct1, 1.4), (0.95, ct0, 0.85))] {
            f.bar(m, Paint::RackOrange, a, b, 0.025);
        }
    }
}

/// The tether's maintenance kit: a yellow case on wheels with a pull handle and two lids that open apart from the
/// middle. Open: a spool of tether ribbon, a clamp tool and a power cell in foam.
fn tether_kit(m: &mut Rig, l: &Local) {
    let open = m.any_open();
    let f = Pz::fixed(l);
    let (s0, s1, t0, t1) = (0.1, 0.85, 0.05, 1.3);
    let (zb, zl) = (0.08, 0.5);
    let sm = (s0 + s1) / 2.0;
    for (a, b) in [(s0 + 0.01, s0 + 0.07), (s1 - 0.07, s1 - 0.01)] {
        f.prism(m, Paint::Rubber, (a, t1 - 0.08, 0.075), (b, t1 - 0.08, 0.075), 0.075, 10);
    }
    for s in [s0 + 0.05, s1 - 0.12] {
        f.c(m, Paint::SteelDark, [s, t0 + 0.04, 0.0, s + 0.07, t0 + 0.12, zb]);
    }
    tub(m, &f, Paint::Box(6), open, [s0, t0, zb, s1, t1, zl], 0.035);
    corner_posts(m, &f, Paint::SteelDark, [s0, t0, zb, s1, t1, zl - 0.02], 0.06, 0.01);
    f.c(m, Paint::Render, [s1, 0.4, 0.2, s1 + 0.006, 0.95, 0.36]);
    f.c(m, Paint::Hazard, [s1 + 0.006, 0.45, 0.25, s1 + 0.01, 0.9, 0.31]);
    // the pull handle at the near end
    for s in [0.33, 0.62] {
        f.bar(m, Paint::Steel, (s, t0 - 0.03, 0.15), (s, t0 - 0.03, 0.62), 0.025);
    }
    f.prism(m, Paint::Rubber, (0.31, t0 - 0.03, 0.62), (0.64, t0 - 0.03, 0.62), 0.025, 8);
    // the lids, hinged at the middle
    let front = m.lid(l, "front lid", 0, sm + 0.005, zl + 0.06, 92.0);
    let back = m.part(l, "back lid", 0, Motion::hinge(Vec3::new(sm - 0.005, 0.0, zl + 0.06), Vec3::Y, 92.0), 1.0);
    for (pz, a, b) in [(&front, sm + 0.005, s1 + 0.008), (&back, s0 - 0.008, sm - 0.005)] {
        lid(m, pz, Paint::Render, [a, t0 - 0.008, zl, b, t1 + 0.008, zl + 0.06], 0.04);
        for t in [0.3, 0.68, 1.05] {
            pz.c(m, Paint::SteelDark, [a + 0.04, t, zl + 0.06, b - 0.04, t + 0.04, zl + 0.075]);
        }
    }
    for t in [0.25, 1.1] {
        latch(m, &f, &front, s1, t, zl);
    }
    if open {
        let fl = zb + 0.035 + K;
        f.c(m, Paint::Foam, [s0 + 0.035 + K, t0 + 0.035 + K, fl, s1 - 0.035 - K, t1 - 0.035 - K, fl + 0.06]);
        let (sc, zc) = (0.3, fl + 0.06 + 0.16);
        for (a, b) in [(0.2, 0.23), (0.6, 0.63)] {
            f.prism(m, Paint::SteelDark, (sc, a, zc), (sc, b, zc), 0.16, 14);
        }
        f.prism(m, Paint::Steel, (sc, 0.23, zc), (sc, 0.6, zc), 0.13, 14);
        f.c(m, Paint::Steel, [sc + 0.12, 0.27, fl + 0.06, 0.78, 0.56, fl + 0.065]);
        f.c(m, Paint::SteelDark, [0.5, 0.76, fl + 0.06, 0.7, 0.96, fl + 0.18]);
        for t in [0.8, 0.92] {
            f.bar(m, Paint::RackOrange, (0.6, t, fl + 0.12), (0.78, t, fl + 0.1), 0.03);
        }
        f.c(m, Paint::Box(2), [0.25, 1.0, fl + 0.06, 0.55, 1.18, fl + 0.2]);
    }
}

/// A charging locker for climber power cells: a white cabinet with a yellow roller-shutter housing, guides and a
/// shutter of grey slats, a conduit up its side. Open: the shutter rolled up on rows of cells with their lit LEDs.
fn cell_locker(m: &mut Rig, l: &Local) {
    let open = m.any_open();
    let f = Pz::fixed(l);
    let (s0, s1, t0, t1) = (0.04, 0.7, 0.04, 1.16);
    let (z0, z1) = (0.06, 1.22);
    f.c(m, Paint::SteelDark, [s0, t0, 0.0, s1, t1, z0]);
    let w = 0.03;
    cabinet(m, &f, Paint::Render, open, [s0, t0, z0, s1, t1, z1], w);
    f.c(m, Paint::Box(6), [s0 - 0.006, t0 - 0.006, 0.9, s1 - 0.01, t1 + 0.006, 0.98]);
    f.c(m, Paint::Box(6), [s1 - 0.06, t0, z1, s1 + 0.1, t1, 1.4]);
    f.c(m, Paint::BoxFrame(6), [s1 - 0.07, t0 - 0.01, 1.4, s1 + 0.11, t1 + 0.01, 1.43]);
    for k in 0..6 {
        let t = t0 + 0.1 + k as f32 * 0.16;
        f.c(m, Paint::Hazard, [s1 + 0.1, t, 1.26, s1 + 0.105, t + 0.08, 1.36]);
    }
    for (a, b) in [(t0, t0 + 0.06), (t1 - 0.06, t1)] {
        f.c(m, Paint::Steel, [s1, a, z0, s1 + 0.05, b, z1]);
    }
    f.bar(m, Paint::SteelDark, (0.3, t0 - 0.03, 0.0), (0.3, t0 - 0.03, 1.3), 0.04);
    f.c(m, Paint::LineYellow, [0.4, t0 - 0.006, 0.55, 0.6, t0, 0.75]);
    // the shutter
    // the shutter: down, or rolled up into its housing (a change of look, not a move)
    let (a, b) = (t0 + 0.06, t1 - 0.06);
    let sh = m.swap("shutter", 0);
    for (pz, lo) in [(m.shut(l, sh), z0 + 0.04), (m.opened(l, sh), 1.12)] {
        let mut z = z1 - 0.075;
        while z >= lo {
            pz.c(m, Paint::RollerDoor, [s1 + 0.01, a, z, s1 + 0.035, b, z + 0.07]);
            z -= 0.075;
        }
        let zb = z + 0.075;
        pz.c(m, Paint::SteelDark, [s1 + 0.008, a, zb - 0.04, s1 + 0.04, b, zb]);
        let (h0, h1) = ((s1 + 0.04, 0.5, zb - 0.02), (s1 + 0.04, 0.7, zb - 0.02));
        handle(m, &pz, Paint::SteelDark, h0, h1, (0.04, 0.0, 0.0), 0.02);
    }
    if open {
        let [cs0, ct0, cz0, _, ct1, _] = cavity([s0, t0, z0, s1, t1, z1], w);
        for zs in [0.42, 0.78] {
            f.c(m, Paint::Render, [cs0, ct0, zs, s1 - 0.02, ct1, zs + 0.02]);
        }
        for (row, zr) in [cz0, 0.44, 0.8].into_iter().enumerate() {
            for k in 0..5 {
                if (row * 5 + k) % 7 == 3 {
                    continue;
                }
                let t = ct0 + 0.04 + k as f32 * 0.205;
                f.c(m, Paint::Box(6), [cs0 + 0.05, t, zr, cs0 + 0.45, t + 0.15, zr + 0.27]);
                f.c(m, Paint::SignTeal, [cs0 + 0.06, t + 0.01, zr + 0.27, cs0 + 0.44, t + 0.14, zr + 0.29]);
                f.c(m, Paint::Lamp, [cs0 + 0.45, t + 0.05, zr + 0.2, cs0 + 0.46, t + 0.1, zr + 0.24]);
            }
        }
    }
}

// ---------------------------------------------------------------------------------------------- the wreck's

/// A cargo pod from the wrecked colony ship's hold: a cream hexagonal hull lying on skids, a red stripe, mag-lock
/// bands, a broken antenna. Open: its upper front panel lifted like a wing, crates and straps inside.
fn cargo_pod(m: &mut Rig, l: &Local) {
    let open = m.any_open();
    let f = Pz::fixed(l);
    let (cs, cz, r, w) = (0.62, 0.55, 0.55, 0.05);
    let (t0, t1) = (0.15, 1.75);
    let (h0, h1) = (0.45, 1.45);
    let hull = Paint::Box(4);
    for t in [0.3, 1.45] {
        f.c(m, Paint::SteelDark, [cs - 0.22, t, 0.0, cs + 0.22, t + 0.15, 0.085]);
    }
    tube(m, &f, hull, (cs, t0, cz), (cs, t1, cz), r, w, 6, 0.0, &|k| k != 0, open);
    for (a, b) in [(t0, h0), (h1, t1)] {
        tube(m, &f, hull, (cs, a, cz), (cs, b, cz), r, w, 6, 0.0, &|k| k == 0, open);
    }
    for (a, b) in [(t0 - 0.05, t0), (t1, t1 + 0.05)] {
        disc(m, &f, hull, (cs, a, cz), (cs, b, cz), r, 6, 0.0, all(6));
    }
    if open {
        for (a, b) in [(t0, t0 + K), (t1 - K, t1)] {
            disc(m, &f, Paint::Inside, (cs, a, cz), (cs, b, cz), r - w - K, 6, 0.0, all(6));
        }
    }
    for t in [0.28, 1.54] {
        tube(m, &f, Paint::SteelDark, (cs, t, cz), (cs, t + 0.08, cz), r + 0.025, 0.04, 6, 0.0, &|_| true, false);
    }
    tube(m, &f, Paint::HullRed, (cs, t0, cz), (cs, t1, cz), r + 0.012, 0.012, 6, 0.0, &|k| k == 5, false);
    for t in [t0 - 0.05, t1 + 0.05] {
        let o = if t < 1.0 { -0.03 } else { 0.03 };
        f.c(m, Paint::SteelDark, [cs - 0.1, t.min(t + o), cz - 0.1, cs + 0.1, t.max(t + o), cz + 0.1]);
    }
    f.bar(m, Paint::SteelDark, (cs - 0.1, 1.6, cz + r * 0.866), (cs - 0.2, 1.5, cz + r * 0.866 + 0.25), 0.03);
    // the hatch: the upper front facet between the bands, hinged along its top corner
    let hinge = (cs + r * 0.5, cz + r * 0.866);
    let hp = m.lid(l, "hatch", 0, hinge.0, hinge.1, 100.0);
    tube(m, &hp, hull, (cs, h0, cz), (cs, h1, cz), r, w, 6, 0.0, &|k| k == 0, open);
    let ap = r * 0.866 + 0.008;
    let a = 30f32.to_radians();
    let (ps, pz_) = (cs + ap * a.cos(), cz + ap * a.sin());
    for t in [0.6, 1.3] {
        hp.c(m, Paint::SteelDark, [ps - 0.03, t - 0.05, pz_ - 0.03, ps + 0.01, t + 0.05, pz_ + 0.03]);
    }
    hp.c(m, Paint::LineYellow, [ps - 0.02, 0.85, pz_ - 0.02, ps + 0.012, 1.05, pz_ + 0.02]);
    if open {
        let fl = cz - r * 0.866 + w + K;
        f.c(m, Paint::Box(1), [cs - 0.2, 0.55, fl, cs + 0.22, 0.95, 0.5]);
        f.c(m, Paint::Box(0), [cs - 0.2, 1.02, fl, cs + 0.18, 1.35, 0.4]);
        f.c(m, Paint::Cardboard, [cs - 0.15, 0.25, fl, cs + 0.15, 0.5, 0.3]);
        for t in [0.75, 1.18] {
            f.bar(m, Paint::RackOrange, (cs - 0.25, t, 0.52), (cs + 0.25, t, 0.52), 0.03);
        }
    }
}

/// A survival locker from an escape capsule: orange, a curved front door with a window strip down its nose, a
/// T-handle, a dark band and a reflective band, a beacon on top. Open: the curved door swings out; a flight suit,
/// flares, a survival pack and water inside.
fn capsule_locker(m: &mut Rig, l: &Local) {
    let open = m.any_open();
    let f = Pz::fixed(l);
    let (s0, sm, t0, t1) = (0.05, 0.42, 0.05, 0.8);
    let (z0, z1) = (0.1, 1.78);
    let tc = (t0 + t1) / 2.0;
    let r = (t1 - t0) / 2.0;
    let body = Paint::RackOrange;
    f.c(m, Paint::SteelDark, [s0 - 0.02, t0 - 0.02, 0.0, sm + r + 0.02, t1 + 0.02, z0]);
    let w = 0.03;
    cabinet(m, &f, body, open, [s0, t0, z0, sm, t1, z1], w);
    f.c(m, Paint::Render, [s0 - 0.02, t0 - 0.02, z1, sm + 0.02, t1 + 0.02, z1 + 0.07]);
    f.prism(m, Paint::SignCoral, (0.25, tc, z1 + 0.07), (0.25, tc, z1 + 0.17), 0.06, 8);
    f.c(m, Paint::Render, [0.1, t0 - 0.006, 1.2, 0.36, t0, 1.32]);
    f.c(m, Paint::Hazard, [0.13, t0 - 0.01, 1.24, 0.33, t0 - 0.006, 1.28]);
    // the curved door: a half-octagon shell, its caps, hinged on its far corner
    let dp = m.door(l, "door", 0, sm, t1, 95.0, 1.0);
    let (dz0, dz1) = (z0 + 0.02, z1 - 0.02);
    tube(m, &dp, body, (sm, tc, dz0), (sm, tc, dz1), r, 0.03, 8, -90.0, &|k| k < 4, open);
    for (a, b) in [(z0, dz0), (dz1, z1)] {
        disc(m, &dp, body, (sm, tc, a), (sm, tc, b), r, 8, -90.0, 0..=4);
    }
    tube(m, &dp, Paint::Hazard, (sm, tc, 0.22), (sm, tc, 0.3), r + 0.01, 0.012, 8, -90.0, &|k| k < 4, false);
    tube(m, &dp, Paint::LineWhite, (sm, tc, 1.62), (sm, tc, 1.67), r + 0.01, 0.012, 8, -90.0, &|k| k < 4, false);
    dp.bar(m, Paint::Glass, (sm + r, tc, 1.3), (sm + r, tc, 1.55), 0.07);
    let ap = r * 22.5f32.to_radians().cos();
    let a = (-22.5f32).to_radians();
    let (hs, ht) = (sm + ap * a.cos(), tc + ap * a.sin());
    let o = (a.cos() * 0.06, a.sin() * 0.06, 0.0);
    handle(m, &dp, Paint::SteelDark, (hs, ht, 0.92), (hs, ht, 1.12), o, 0.03);
    if open {
        let [cs0, ct0, cz0, _, _, _] = cavity([s0, t0, z0, sm, t1, z1], w);
        f.bar(m, Paint::Steel, (0.25, tc, 1.62), (0.25, tc, 1.55), 0.02);
        blob(m, &f, Paint::Render, (0.25, tc, 1.15), (0.12, 0.17, 0.38), 10, 6, 0.06, 111);
        for k in 0..3 {
            let t = ct0 + 0.05 + k as f32 * 0.06;
            f.prism(m, Paint::SignCoral, (cs0 + 0.04, t, 0.6), (cs0 + 0.04, t, 0.85), 0.025, 8);
        }
        f.c(m, Paint::Box(0), [cs0 + 0.02, 0.4, cz0, 0.4, 0.74, 0.35]);
        for k in 0..2 {
            let t = 0.15 + k as f32 * 0.11;
            f.c(m, Paint::Ice, [0.2, t, cz0, 0.34, t + 0.09, cz0 + 0.18]);
        }
    }
}

/// The colony's seed vault: a low white drum on a dark ring base, green bands, a status panel, the rim and two
/// half lids with handles, moss at its foot. Open: the front lid turned over onto the back one, vials in a rack below.
fn seed_vault(m: &mut Rig, l: &Local) {
    let open = m.any_open();
    let f = Pz::fixed(l);
    let (cs, ct, r, w) = (0.55, 0.55, 0.48, 0.05);
    let (z0, z1) = (0.08, 0.6);
    f.prism(m, Paint::SteelDark, (cs, ct, 0.0), (cs, ct, z0), 0.44, 12);
    if open {
        tube(m, &f, Paint::Render, (cs, ct, z0), (cs, ct, z1), r, w, 12, 15.0, &|_| true, true);
        let ri = r - w - K;
        disc(m, &f, Paint::Render, (cs, ct, z0), (cs, ct, z0 + 0.04), ri, 12, 15.0, all(12));
        disc(m, &f, Paint::Inside, (cs, ct, z0 + 0.04), (cs, ct, z0 + 0.04 + K), ri, 12, 15.0, all(12));
        disc(m, &f, Paint::SteelDark, (cs, ct, 0.42), (cs, ct, 0.44), ri, 12, -90.0, 0..=6);
        for k in 0..9 {
            let a = (-80.0 + k as f32 * 20.0f32).to_radians();
            let rr = if k % 2 == 0 { 0.32 } else { 0.2 };
            let (s, t) = (cs + 0.02 + a.cos() * rr, ct + a.sin() * rr);
            f.prism(m, Paint::Ice, (s, t, 0.44), (s, t, 0.55), 0.025, 6);
            f.prism(m, Paint::LeafLight, (s, t, 0.55), (s, t, 0.575), 0.028, 6);
        }
    } else {
        disc(m, &f, Paint::Render, (cs, ct, z0), (cs, ct, z1), r, 12, 15.0, all(12));
    }
    for (a, b) in [(0.12, 0.18), (0.48, 0.52)] {
        tube(m, &f, Paint::Box(5), (cs, ct, a), (cs, ct, b), r + 0.015, 0.013, 12, 15.0, &|_| true, false);
    }
    tube(m, &f, Paint::SteelDark, (cs, ct, z1), (cs, ct, z1 + 0.03), r + 0.01, 0.06, 12, 15.0, &|_| true, false);
    let ap = r * 15f32.to_radians().cos();
    f.c(m, Paint::SteelDark, [cs + ap, ct - 0.1, 0.26, cs + ap + 0.012, ct + 0.1, 0.42]);
    f.c(m, Paint::Glass, [cs + ap + 0.012, ct - 0.07, 0.32, cs + ap + 0.016, ct + 0.07, 0.4]);
    f.c(m, Paint::SignTeal, [cs + ap + 0.012, ct - 0.07, 0.28, cs + ap + 0.016, ct - 0.04, 0.3]);
    f.c(m, Paint::LeafDark, [cs + ap + 0.012, ct + 0.02, 0.28, cs + ap + 0.016, ct + 0.07, 0.3]);
    blob(m, &f, Paint::LeafDark, (0.45, 0.1, 0.05), (0.18, 0.08, 0.05), 8, 4, 0.2, 121);
    // the two half lids, each with a handle
    let rl = r - 0.06;
    // the front lid turns over onto the back one, whose handle it then covers
    let fl = m.lifted(l, "lid", 0, (cs, ct, z1), Vec3::Z, 180.0, (0.0, 0.0, 0.05));
    let back = m.shut(l, 0);
    disc(m, &f, Paint::Steel, (cs, ct, z1), (cs, ct, z1 + 0.04), rl, 12, 90.0, 0..=6);
    disc(m, &fl, Paint::Steel, (cs, ct, z1), (cs, ct, z1 + 0.04), rl, 12, -90.0, 0..=6);
    for (pz, hs) in [(&fl, cs + 0.2), (&back, cs - 0.2)] {
        handle(m, pz, Paint::SteelDark, (hs, ct - 0.1, z1 + 0.04), (hs, ct + 0.1, z1 + 0.04), (0.0, 0.0, 0.035), 0.022);
    }
    if open {
        disc(m, &fl, Paint::Inside, (cs, ct, z1 - K), (cs, ct, z1), rl - 0.03, 12, -90.0, 0..=6);
    }
}

// ---------------------------------------------------------------------------------------------- the ice station's

/// A chest freezer for ice cores: white with a teal band, a vent on its end, a control panel, frost on its rim and
/// two frosted sliding panes. Open: one pane slid over the other, the cores in their rack below.
fn core_freezer(m: &mut Rig, l: &Local) {
    let open = m.any_open();
    let f = Pz::fixed(l);
    let (s0, s1, t0, t1) = (0.05, 0.75, 0.05, 1.65);
    let (z0, z1) = (0.06, 0.88);
    f.c(m, Paint::SteelDark, [s0 + 0.03, t0 + 0.03, 0.0, s1 - 0.03, t1 - 0.03, z0]);
    tub(m, &f, Paint::Render, open, [s0, t0, z0, s1, t1, z1], 0.06);
    f.c(m, Paint::SignTeal, [s0 - 0.006, t0 - 0.006, 0.7, s1 + 0.006, t1 + 0.006, 0.76]);
    for k in 0..6 {
        let s = 0.2 + k as f32 * 0.07;
        f.c(m, Paint::SteelDark, [s, t0 - 0.01, 0.12, s + 0.03, t0, 0.4]);
    }
    f.c(m, Paint::SteelDark, [s1, 1.3, 0.5, s1 + 0.01, 1.58, 0.66]);
    f.c(m, Paint::Glass, [s1 + 0.01, 1.33, 0.58, s1 + 0.014, 1.45, 0.63]);
    f.c(m, Paint::Lamp, [s1 + 0.01, 1.5, 0.59, s1 + 0.014, 1.54, 0.62]);
    // the rim and the panes in its tracks
    let rw = 0.06;
    for b in [
        [s0, t0, z1, s1, t0 + rw, z1 + 0.08],
        [s0, t1 - rw, z1, s1, t1, z1 + 0.08],
        [s0, t0 + rw, z1, s0 + rw, t1 - rw, z1 + 0.08],
        [s1 - rw, t0 + rw, z1, s1, t1 - rw, z1 + 0.08],
    ] {
        f.c(m, Paint::Render, b);
    }
    for (k, (s, t)) in [(s0 + 0.03, t0 + 0.05), (s1 - 0.05, t1 - 0.08), (s0 + 0.04, t1 - 0.06)].into_iter().enumerate()
    {
        blob(m, &f, Paint::Ice, (s, t, z1 + 0.08), (0.06, 0.09, 0.02), 8, 3, 0.15, 131 + k as u32);
    }
    let (ps0, ps1) = (s0 + rw, s1 - rw);
    let ap = m.slide(l, "pane", 0, (0.0, 0.7, 0.0), 1.0);
    ap.c(m, Paint::Ice, [ps0, t0 + rw, 0.9, ps1, 0.88, 0.915]);
    ap.c(m, Paint::SteelDark, [ps0 + 0.05, 0.84, 0.915, ps1 - 0.05, 0.87, 0.93]);
    f.c(m, Paint::Ice, [ps0, 0.82, 0.925, ps1, t1 - rw, 0.94]);
    f.c(m, Paint::SteelDark, [ps0 + 0.05, 0.83, 0.94, ps1 - 0.05, 0.86, 0.955]);
    if open {
        let fl = z0 + 0.06 + K;
        for t in [0.2, 0.6] {
            f.c(m, Paint::SteelDark, [s0 + 0.1, t, fl, s1 - 0.1, t + 0.03, 0.62]);
        }
        for k in 0..5 {
            let s = 0.17 + k as f32 * 0.12;
            f.prism(m, Paint::Ice, (s, 0.13, 0.665), (s, 0.78, 0.665), 0.045, 8);
            f.prism(m, Paint::SignTeal, (s, 0.11, 0.665), (s, 0.13, 0.665), 0.048, 8);
        }
        f.c(m, Paint::Render, [0.15, 0.95, fl, 0.6, 1.3, 0.45]);
    }
}

/// A crate lashed to a polar sled: wooden runners turned up at the front, a slatted deck, an orange crate under a
/// blue tarp, ropes over it. Open: the tarp bunched at the front, the lid up on its far hinge, fuel cans and rations.
fn sled_crate(m: &mut Rig, l: &Local) {
    let open = m.any_open();
    let f = Pz::fixed(l);
    let (body, trim) = (Paint::Box(3), Paint::BoxFrame(3));
    for t in [0.1, 0.75] {
        f.bar(m, Paint::Wood, (0.05, t, 0.03), (1.8, t, 0.03), 0.05);
        f.bar(m, Paint::Wood, (1.78, t, 0.03), (2.03, t, 0.3), 0.05);
        for s in [0.2, 0.7, 1.2, 1.7] {
            f.bar(m, Paint::Wood, (s, t, 0.05), (s, t, 0.2), 0.04);
        }
    }
    f.bar(m, Paint::Wood, (2.03, 0.07, 0.3), (2.03, 0.78, 0.3), 0.045);
    for t in [0.1, 0.75] {
        f.bar(m, Paint::Sand, (2.03, t, 0.29), (2.09, 0.425, 0.2), 0.02);
    }
    for k in 0..12 {
        let s = 0.12 + k as f32 * 0.145;
        f.c(m, Paint::Wood, [s, 0.06, 0.2, s + 0.1, 0.79, 0.23]);
    }
    let (s0, s1, t0, t1, z0, z1) = (0.3, 1.6, 0.1, 0.75, 0.23, 0.8);
    tub(m, &f, body, open, [s0, t0, z0, s1, t1, z1], 0.025);
    corner_posts(m, &f, trim, [s0, t0, z0, s1, t1, z1 - 0.01], 0.06, 0.012);
    f.c(m, trim, [s0 - 0.01, t0 - 0.01, 0.45, s1 + 0.01, t1 + 0.01, 0.5]);
    f.c(m, Paint::Render, [0.6, t0 - 0.006, 0.55, 1.3, t0, 0.72]);
    f.c(m, Paint::Box(1), [0.65, t0 - 0.01, 0.6, 1.25, t0 - 0.006, 0.66]);
    let lp = m.side_lid(l, "lid", 0, t1, z1, 100.0);
    lid(m, &lp, body, [s0, t0, z1, s1, t1, z1 + 0.05], 0.04);
    for s in [0.4, 0.9, 1.4] {
        lp.c(m, trim, [s, t0 + 0.02, z1 + 0.05, s + 0.08, t1 - 0.02, z1 + 0.07]);
    }
    // the tarp and its ropes over the lid while it is shut; bunched at the front, the ropes hanging, once it is open
    let sh = m.shut(l, 0);
    blob(m, &sh, Paint::Box(1), (0.95, 0.425, z1 + 0.06), (0.7, 0.37, 0.07), 12, 4, 0.08, 141);
    for s in [0.6, 1.3] {
        sh.bar(m, Paint::Sand, (s, t0 - 0.02, 0.4), (s, t0 - 0.02, z1 + 0.1), 0.02);
        sh.bar(m, Paint::Sand, (s, t0 - 0.02, z1 + 0.1), (s, t1 + 0.02, z1 + 0.1), 0.02);
        sh.bar(m, Paint::Sand, (s, t1 + 0.02, z1 + 0.1), (s, t1 + 0.02, 0.4), 0.02);
    }
    let op = m.opened(l, 0);
    blob(m, &op, Paint::Box(1), (1.73, 0.425, 0.33), (0.11, 0.34, 0.1), 10, 4, 0.12, 142);
    for s in [0.6, 1.3] {
        op.bar(m, Paint::Sand, (s, t0 - 0.02, z1), (s + 0.1, t0 - 0.03, 0.26), 0.02);
    }
    if open {
        let fl = z0 + 0.025 + K;
        for t in [0.15, 0.32] {
            f.c(m, Paint::Box(0), [0.4, t, fl, 0.62, t + 0.14, 0.62]);
            f.c(m, Paint::SteelDark, [0.47, t + 0.03, 0.62, 0.55, t + 0.11, 0.66]);
        }
        f.c(m, Paint::Cardboard, [0.8, 0.15, fl, 1.2, 0.45, 0.5]);
        f.c(m, Paint::Cardboard, [0.85, 0.48, fl, 1.25, 0.7, 0.42]);
        hoop(m, &f, Paint::Sand, (1.4, 0.42, fl + 0.02), Vec3::X, Vec3::Y, 0.13, 0.13, 0.035, 0.0, 360.0, 12);
    }
}

/// An aluminium expedition box at a field depot: ribbed sides, dark corner caps, folding handles, an expedition
/// sticker, frost on its lid, half sunk in a drift, a bamboo flag marking it. Open: a thermos, a logbook and sample
/// bags inside.
fn expedition_box(m: &mut Rig, l: &Local) {
    let open = m.any_open();
    let f = Pz::fixed(l);
    let (s0, s1, t0, t1) = (0.2, 0.75, 0.12, 0.92);
    let (z0, zl) = (0.08, 0.55);
    blob(m, &f, Paint::Ice, (0.3, 0.5, 0.055), (0.32, 0.46, 0.06), 10, 4, 0.1, 151);
    for t in [0.18, 0.8] {
        f.c(m, Paint::Wood, [s0 - 0.04, t, 0.0, s1 + 0.04, t + 0.08, z0]);
    }
    tub(m, &f, Paint::Steel, open, [s0, t0, z0, s1, t1, zl], 0.02);
    for z in [0.18, 0.4] {
        f.c(m, Paint::Steel, [s0 - 0.01, t0 - 0.01, z, s1 + 0.01, t1 + 0.01, z + 0.025]);
    }
    corner_posts(m, &f, Paint::SteelDark, [s0, t0, z0, s1, t1, z0 + 0.06], 0.06, 0.012);
    f.c(m, Paint::SignCoral, [s1, 0.4, 0.24, s1 + 0.006, 0.66, 0.37]);
    f.c(m, Paint::LineWhite, [s1 + 0.006, 0.43, 0.28, s1 + 0.01, 0.63, 0.32]);
    for (t, o) in [(t0, -0.04), (t1, 0.04)] {
        handle(m, &f, Paint::SteelDark, (0.38, t, 0.47), (0.58, t, 0.47), (0.0, o, 0.0), 0.025);
    }
    let lp = m.lid(l, "lid", 0, s0, zl, 105.0);
    lid(m, &lp, Paint::Steel, [s0 - 0.01, t0 - 0.01, zl, s1 + 0.01, t1 + 0.01, zl + 0.07], 0.04);
    corner_posts(m, &lp, Paint::SteelDark, [s0, t0, zl + 0.01, s1, t1, zl + 0.07], 0.06, 0.012);
    lp.c(m, Paint::Ice, [s0 + 0.05, t0 + 0.1, zl + 0.07, s1 - 0.1, t0 + 0.45, zl + 0.08]);
    for t in [0.3, 0.74] {
        latch(m, &f, &lp, s1 + 0.01, t, zl);
    }
    // the flag on its pole
    f.bar(m, Paint::Wood, (0.1, 0.97, 0.0), (0.13, 0.98, 1.7), 0.03);
    f.c(m, Paint::RackOrange, [0.14, 0.97, 1.38, 0.46, 0.982, 1.62]);
    if open {
        let fl = z0 + 0.02 + K;
        f.prism(m, Paint::Steel, (0.35, 0.3, fl), (0.35, 0.3, 0.42), 0.05, 10);
        f.prism(m, Paint::SignCoral, (0.35, 0.3, 0.42), (0.35, 0.3, 0.47), 0.052, 10);
        f.c(m, Paint::SignTeal, [0.45, 0.2, fl, 0.68, 0.45, fl + 0.04]);
        for (k, t) in [0.55, 0.75].into_iter().enumerate() {
            blob(m, &f, Paint::Wrap, (0.45, t, fl + 0.07), (0.15, 0.08, 0.07), 8, 4, 0.12, 152 + k as u32);
        }
    }
}

// ---------------------------------------------------------------------------------------------- the cruise liner's

/// The purser's safe, built into a mahogany cabinet: a brass bezel round a steel door with a brass dial and handle,
/// a keypad, a brass plaque. Open: the door swings out on deposit drawers, stacked cash and a jewellery tray.
fn pursers_safe(m: &mut Rig, l: &Local) {
    let open = m.any_open();
    let f = Pz::fixed(l);
    let (s0, s1, t0, t1) = (0.05, 0.65, 0.05, 0.95);
    let (z0, z1) = (0.08, 1.05);
    f.c(m, Paint::WoodDark, [s0 - 0.01, t0 - 0.01, 0.0, s1 + 0.01, t1 + 0.01, z0]);
    let w = 0.12;
    cabinet(m, &f, Paint::Mahogany, open, [s0, t0, z0, s1, t1, z1], w);
    f.c(m, Paint::Mahogany, [s0 - 0.03, t0 - 0.03, z1, s1 + 0.04, t1 + 0.03, z1 + 0.05]);
    f.c(m, Paint::Brass, [s1 + 0.04, t0 - 0.03, z1 + 0.01, s1 + 0.05, t1 + 0.03, z1 + 0.04]);
    let (dt0, dt1, dz0, dz1) = (0.17, 0.83, 0.2, 0.93);
    for b in [
        [s1, t0, z0, s1 + 0.03, dt0 - 0.02, z1],
        [s1, dt1 + 0.02, z0, s1 + 0.03, t1, z1],
        [s1, dt0 - 0.02, z0, s1 + 0.03, dt1 + 0.02, dz0 - 0.02],
        [s1, dt0 - 0.02, dz1 + 0.02, s1 + 0.03, dt1 + 0.02, z1],
    ] {
        f.c(m, Paint::Mahogany, b);
    }
    for b in [
        [s1, dt0 - 0.02, dz0 - 0.02, s1 + 0.04, dt0, dz1 + 0.02],
        [s1, dt1, dz0 - 0.02, s1 + 0.04, dt1 + 0.02, dz1 + 0.02],
        [s1, dt0, dz0 - 0.02, s1 + 0.04, dt1, dz0],
        [s1, dt0, dz1, s1 + 0.04, dt1, dz1 + 0.02],
    ] {
        f.c(m, Paint::Brass, b);
    }
    f.c(m, Paint::Brass, [s1 + 0.03, 0.38, 0.96, s1 + 0.036, 0.62, 1.02]);
    let e = s1 + 0.08;
    let dp = m.door(l, "door", 0, e, dt1, 95.0, 1.0);
    dp.c(m, Paint::Steel, [s1, dt0, dz0, e, dt1, dz1]);
    dp.prism(m, Paint::Brass, (e, 0.62, 0.68), (e + 0.03, 0.62, 0.68), 0.08, 12);
    dp.prism(m, Paint::SteelDark, (e + 0.03, 0.62, 0.68), (e + 0.055, 0.62, 0.68), 0.025, 8);
    dp.prism(m, Paint::Brass, (e, 0.62, 0.42), (e + 0.04, 0.62, 0.42), 0.035, 8);
    for k in 0..3 {
        let a = (90.0 + k as f32 * 120.0f32).to_radians();
        dp.bar(m, Paint::Brass, (e + 0.03, 0.62, 0.42), (e + 0.03, 0.62 + 0.11 * a.cos(), 0.42 + 0.11 * a.sin()), 0.02);
    }
    dp.c(m, Paint::SteelDark, [e, 0.25, 0.6, e + 0.012, 0.42, 0.82]);
    for i in 0..3 {
        for j in 0..4 {
            let (t, z) = (0.27 + i as f32 * 0.05, 0.63 + j as f32 * 0.045);
            dp.c(m, Paint::Render, [e + 0.012, t, z, e + 0.018, t + 0.035, z + 0.03]);
        }
    }
    if open {
        dp.c(m, Paint::SteelDark, [s1 - 0.012, dt0 + 0.05, dz0 + 0.05, s1, dt1 - 0.05, dz1 - 0.05]);
        let [cs0, ct0, cz0, _, ct1, _] = cavity([s0, t0, z0, s1, t1, z1], w);
        f.c(m, Paint::Steel, [cs0, ct0, 0.56, s1 - 0.03, ct1, 0.58]);
        for i in 0..3 {
            for j in 0..2 {
                let (t, z) = (ct0 + 0.02 + i as f32 * 0.21, 0.62 + j as f32 * 0.14);
                f.c(m, Paint::Steel, [cs0, t, z, cs0 + 0.03, t + 0.19, z + 0.12]);
                f.c(m, Paint::Brass, [cs0 + 0.03, t + 0.08, z + 0.05, cs0 + 0.04, t + 0.11, z + 0.07]);
            }
        }
        for i in 0..3 {
            for j in 0..3 {
                let (s, t, z) = (cs0 + 0.05 + i as f32 * 0.11, ct0 + 0.03 + j as f32 * 0.0, cz0 + j as f32 * 0.05);
                f.c(m, Paint::Cash, [s, t, z, s + 0.1, t + 0.22, z + 0.045]);
                f.c(m, Paint::Render, [s - 0.003, t + 0.09, z - 0.003, s + 0.103, t + 0.12, z + 0.048]);
            }
        }
        f.c(m, Paint::SignCoral, [cs0 + 0.05, 0.5, cz0, cs0 + 0.3, 0.72, cz0 + 0.03]);
        for k in 0..4 {
            let (s, t) = (cs0 + 0.09 + (k % 2) as f32 * 0.12, 0.55 + (k / 2) as f32 * 0.1);
            hoop(m, &f, Paint::Brass, (s, t, cz0 + 0.04), Vec3::X, Vec3::Y, 0.025, 0.025, 0.01, 0.0, 360.0, 6);
        }
    }
}

/// A hotel luggage trolley: a coral carpet deck in a brass rail on casters, brass uprights and a hanging rod, a hard
/// case lying on it, another standing, a hat box, a garment bag on the rod. Open: the lying case open on its clothes.
fn luggage_trolley(m: &mut Rig, l: &Local) {
    let open = m.any_open();
    let f = Pz::fixed(l);
    for (s, t) in [(0.12, 0.1), (1.13, 0.1), (0.12, 0.65), (1.13, 0.65)] {
        caster(m, &f, s, t, 0.12);
    }
    f.c(m, Paint::SteelDark, [0.06, 0.06, 0.12, 1.19, 0.69, 0.2]);
    f.c(m, Paint::SignCoral, [0.04, 0.04, 0.2, 1.21, 0.71, 0.24]);
    let (a, b, c, d) = (0.04, 1.21, 0.04, 0.71);
    for (p, q) in [((a, c), (b, c)), ((a, d), (b, d)), ((a, c), (a, d)), ((b, c), (b, d))] {
        f.bar(m, Paint::Brass, (p.0, p.1, 0.24), (q.0, q.1, 0.24), 0.03);
    }
    for s in [0.07, 1.18] {
        for t in [0.07, 0.68] {
            f.prism(m, Paint::Brass, (s, t, 0.24), (s, t, 1.85), 0.022, 8);
            f.prism(m, Paint::Brass, (s, t, 1.85), (s, t, 1.9), 0.035, 8);
        }
        f.prism(m, Paint::Brass, (s, 0.07, 1.85), (s, 0.68, 1.85), 0.02, 8);
    }
    f.prism(m, Paint::Brass, (0.07, 0.375, 1.85), (1.18, 0.375, 1.85), 0.02, 8);
    // the hard case lying on the deck
    let (s0, s1, t0, t1) = (0.15, 0.85, 0.1, 0.63);
    tub(m, &f, Paint::Box(1), open, [s0, t0, 0.24, s1, t1, 0.37], 0.02);
    f.c(m, Paint::SteelDark, [s0 - 0.005, t0 - 0.005, 0.36, s1 + 0.005, t1 + 0.005, 0.368]);
    handle(m, &f, Paint::SteelDark, (s1, 0.3, 0.32), (s1, 0.44, 0.32), (0.035, 0.0, 0.0), 0.02);
    let lp = m.side_lid(l, "lid", 0, t1, 0.37, 100.0);
    lid(m, &lp, Paint::Box(1), [s0, t0, 0.37, s1, t1, 0.48], 0.03);
    for s in [0.3, 0.48, 0.66] {
        lp.c(m, Paint::BoxFrame(1), [s, t0 + 0.04, 0.48, s + 0.04, t1 - 0.04, 0.495]);
    }
    if open {
        let fl = 0.24 + 0.02 + K;
        for (k, paint) in [Paint::Render, Paint::SignTeal, Paint::Box(6)].into_iter().enumerate() {
            let s = s0 + 0.05 + k as f32 * 0.21;
            f.c(m, paint, [s, t0 + 0.05, fl, s + 0.18, t1 - 0.08, fl + 0.07 + k as f32 * 0.015]);
        }
        blob(m, &f, Paint::SignCoral, (0.7, 0.52, fl + 0.05), (0.08, 0.05, 0.05), 8, 4, 0.1, 161);
        for s in [0.3, 0.7] {
            lp.c(m, Paint::Hazard, [s - 0.02, t0 + 0.04, 0.37 - K - 0.006, s + 0.02, t1 - 0.04, 0.37 - K]);
        }
    }
    // the case standing at the end, the hat box on it, the garment bag on the rod
    f.c(m, Paint::Box(6), [0.92, 0.15, 0.24, 1.14, 0.6, 0.85]);
    for t in [0.25, 0.375, 0.5] {
        f.c(m, Paint::BoxFrame(6), [1.14, t - 0.015, 0.3, 1.155, t + 0.015, 0.8]);
    }
    handle(m, &f, Paint::SteelDark, (1.03, 0.3, 0.85), (1.03, 0.45, 0.85), (0.0, 0.0, 0.04), 0.02);
    f.prism(m, Paint::Box(4), (1.0, 0.45, 0.85), (1.0, 0.45, 0.98), 0.1, 12);
    f.prism(m, Paint::SignCoral, (1.0, 0.45, 0.98), (1.0, 0.45, 1.0), 0.105, 12);
    // the garment bag on its hanger: the hook over the rod, the wire shoulders, the bag, its zip
    f.bar(m, Paint::Steel, (0.5, 0.375, 1.85), (0.5, 0.375, 1.74), 0.015);
    for (a, b) in [
        ((0.5, 0.375, 1.74), (0.25, 0.375, 1.6)),
        ((0.5, 0.375, 1.74), (0.75, 0.375, 1.6)),
        ((0.25, 0.375, 1.6), (0.75, 0.375, 1.6)),
    ] {
        f.bar(m, Paint::Steel, a, b, 0.014);
    }
    blob(m, &f, Paint::HullBlue, (0.5, 0.375, 1.26), (0.26, 0.07, 0.4), 10, 6, 0.03, 162);
    f.bar(m, Paint::SteelDark, (0.52, 0.296, 1.45), (0.52, 0.296, 1.06), 0.012);
}

/// A casino cash cart: a steel body on casters with a rubber bumper, three locking drawers with brass pulls, a felt top
/// in a brass rail with a chip tray, a push handle. Open: two drawers pulled out on cash and chip racks.
fn cash_cart(m: &mut Rig, l: &Local) {
    let open = m.any_open();
    let f = Pz::fixed(l);
    let (s0, s1, t0, t1) = (0.05, 0.7, 0.05, 0.9);
    let (z0, z1) = (0.14, 0.95);
    for (s, t) in [(0.12, 0.12), (0.63, 0.12), (0.12, 0.83), (0.63, 0.83)] {
        caster(m, &f, s, t, z0);
    }
    let w = 0.03;
    cabinet(m, &f, Paint::Steel, open, [s0, t0, z0, s1, t1, z1], w);
    f.c(m, Paint::Rubber, [s0 - 0.015, t0 - 0.015, z0, s1 + 0.015, t1 + 0.015, z0 + 0.04]);
    f.c(m, Paint::LeafDark, [s0 + 0.04, t0 + 0.04, z1, s1 - 0.04, t1 - 0.04, z1 + 0.02]);
    f.c(m, Paint::Steel, [s0, t0, z1, s0 + 0.04, t1, z1 + 0.02]);
    f.c(m, Paint::Steel, [s1 - 0.04, t0, z1, s1, t1, z1 + 0.02]);
    f.c(m, Paint::Steel, [s0 + 0.04, t0, z1, s1 - 0.04, t0 + 0.04, z1 + 0.02]);
    f.c(m, Paint::Steel, [s0 + 0.04, t1 - 0.04, z1, s1 - 0.04, t1, z1 + 0.02]);
    let (a, b, c, d) = (s0 + 0.02, s1 - 0.02, t0 + 0.02, t1 - 0.02);
    for (p, q) in [((a, c), (b, c)), ((a, d), (b, d)), ((a, c), (a, d)), ((b, c), (b, d))] {
        f.bar(m, Paint::Brass, (p.0, p.1, z1 + 0.06), (q.0, q.1, z1 + 0.06), 0.02);
    }
    for (s, t) in [(a, c), (a, d), (b, c), (b, d)] {
        f.bar(m, Paint::Brass, (s, t, z1 + 0.02), (s, t, z1 + 0.06), 0.02);
    }
    let chips = [Paint::SignCoral, Paint::Box(1), Paint::Render, Paint::Box(5), Paint::Box(6)];
    f.c(m, Paint::SteelDark, [0.2, 0.2, z1 + 0.02, 0.5, 0.7, z1 + 0.04]);
    for (k, paint) in chips.iter().enumerate() {
        let s = 0.23 + k as f32 * 0.055;
        f.prism(m, *paint, (s, 0.22, z1 + 0.065), (s, 0.68, z1 + 0.065), 0.024, 8);
    }
    for t in [0.15, 0.8] {
        f.bar(m, Paint::Steel, (s0 + 0.02, t, 0.9), (0.01, t, 1.1), 0.03);
    }
    f.prism(m, Paint::Rubber, (0.01, 0.13, 1.1), (0.01, 0.82, 1.1), 0.025, 8);
    // the drawers
    let e = s1 + 0.025;
    // three drawers, each its own space, counted from the top; the catalogue's open look has the top one out (cash)
    // and the middle one part out (chips)
    let drawers = [("drawer 1", 0.69, 0.92, 1.0), ("drawer 2", 0.44, 0.67, 0.6), ("drawer 3", 0.2, 0.42, 0.0)];
    for (k, (name, za, zb, show)) in drawers.into_iter().enumerate() {
        let dp = m.slide(l, name, k as u8, (0.42, 0.0, 0.0), show);
        dp.c(m, Paint::Steel, [s1, t0 + 0.01, za, e, t1 - 0.01, zb]);
        dp.c(m, Paint::BoxFrame(7), [e, t0 + 0.04, za + 0.03, e + 0.004, t1 - 0.04, zb - 0.03]);
        handle(
            m,
            &dp,
            Paint::Brass,
            (e + 0.004, 0.3, zb - 0.07),
            (e + 0.004, 0.55, zb - 0.07),
            (0.03, 0.0, 0.0),
            0.018,
        );
        dp.prism(m, Paint::SteelDark, (e + 0.004, 0.75, zb - 0.07), (e + 0.02, 0.75, zb - 0.07), 0.02, 8);
        if m.open_pz(&dp) {
            tub(m, &dp, Paint::Steel, true, [s1 - 0.55, t0 + 0.04, za + 0.02, s1, t1 - 0.04, zb - 0.04], 0.015);
            let fl = za + 0.02 + 0.015 + K;
            if k == 0 {
                for i in 0..4 {
                    for j in 0..3 {
                        let (s, t) = (s1 - 0.5 + i as f32 * 0.12, t0 + 0.08 + j as f32 * 0.25);
                        dp.c(m, Paint::Cash, [s, t, fl, s + 0.1, t + 0.2, fl + 0.06]);
                        dp.c(m, Paint::Render, [s - 0.003, t + 0.08, fl + 0.002, s + 0.103, t + 0.11, fl + 0.063]);
                    }
                }
            } else {
                for (i, paint) in chips.iter().enumerate() {
                    let s = s1 - 0.5 + i as f32 * 0.09;
                    dp.prism(m, *paint, (s, t0 + 0.1, fl + 0.024), (s, t1 - 0.1, fl + 0.024), 0.024, 8);
                }
            }
        }
    }
}

// ---------------------------------------------------------------------------------------------- the deep city's

/// A pressure-sealed canister: a yellow drum on a dark base, steel bands, a porthole and a gauge, a valve wheel, a
/// flanged domed cap with a hand wheel. Open: the cap unscrewed and set down in front, the O-ring and lining showing.
fn pressure_canister(m: &mut Rig, l: &Local) {
    let open = m.any_open();
    let f = Pz::fixed(l);
    let (cs, ct, r) = (0.4, 0.4, 0.3);
    let (z0, z1) = (0.08, 0.85);
    let body = Paint::Box(6);
    f.prism(m, Paint::SteelDark, (cs, ct, 0.0), (cs, ct, z0), 0.28, 12);
    if open {
        tube(m, &f, body, (cs, ct, z0), (cs, ct, z1), r, 0.03, 12, 15.0, &|_| true, true);
        let ri = r - 0.03 - K;
        disc(m, &f, body, (cs, ct, z0), (cs, ct, z0 + 0.03), ri, 12, 15.0, all(12));
        disc(m, &f, Paint::Inside, (cs, ct, z0 + 0.03), (cs, ct, z0 + 0.03 + K), ri, 12, 15.0, all(12));
        for k in 0..3 {
            let t = ct - 0.1 + k as f32 * 0.1;
            f.prism(m, Paint::SignTeal, (cs - 0.05, t, z0 + 0.04), (cs - 0.05, t, 0.5), 0.035, 8);
        }
        blob(m, &f, Paint::Wrap, (cs + 0.1, ct, 0.2), (0.12, 0.15, 0.1), 8, 4, 0.12, 171);
    } else {
        disc(m, &f, body, (cs, ct, z0), (cs, ct, z1), r, 12, 15.0, all(12));
    }
    for (a, b) in [(0.12, 0.18), (0.45, 0.5)] {
        tube(m, &f, Paint::SteelDark, (cs, ct, a), (cs, ct, b), r + 0.015, 0.03, 12, 15.0, &|_| true, false);
    }
    tube(m, &f, Paint::SteelDark, (cs, ct, z1 - 0.03), (cs, ct, z1 + 0.03), r + 0.03, 0.07, 12, 15.0, &|_| true, false);
    tube(m, &f, Paint::Rubber, (cs, ct, z1 + 0.0), (cs, ct, z1 + 0.025), r - 0.03, 0.02, 12, 15.0, &|_| true, false);
    let ap = r * 15f32.to_radians().cos();
    f.prism(m, Paint::SteelDark, (cs + ap - 0.01, ct, 0.64), (cs + ap + 0.025, ct, 0.64), 0.08, 10);
    f.prism(m, Paint::Glass, (cs + ap + 0.025, ct, 0.64), (cs + ap + 0.03, ct, 0.64), 0.06, 10);
    f.prism(m, Paint::SteelDark, (cs, ct - ap + 0.01, 0.3), (cs, ct - ap - 0.03, 0.3), 0.05, 10);
    f.prism(m, Paint::Render, (cs, ct - ap - 0.03, 0.3), (cs, ct - ap - 0.035, 0.3), 0.04, 10);
    f.prism(m, Paint::SteelDark, (cs - 0.1, ct - ap + 0.01, 0.72), (cs - 0.1, ct - ap - 0.06, 0.72), 0.025, 6);
    hoop(m, &f, Paint::SignCoral, (cs - 0.1, ct - ap - 0.06, 0.72), Vec3::X, Vec3::Z, 0.05, 0.05, 0.015, 0.0, 360.0, 8);
    // the cap
    let cp = m.lifted(l, "cap", 0, (cs, ct, z1 + 0.03), Vec3::Y, 95.0, (0.36, 0.05, -0.52));
    let zc = z1 + 0.03;
    disc(m, &cp, Paint::SteelDark, (cs, ct, zc), (cs, ct, zc + 0.04), r + 0.03, 12, 15.0, all(12));
    cp.frustum(m, body, (cs, ct, zc + 0.04), (cs, ct, zc + 0.14), 0.29, 0.16, 12);
    cp.prism(m, Paint::SteelDark, (cs, ct, zc + 0.14), (cs, ct, zc + 0.18), 0.06, 8);
    hoop(m, &cp, Paint::Steel, (cs, ct, zc + 0.19), Vec3::X, Vec3::Y, 0.15, 0.15, 0.022, 0.0, 360.0, 12);
    for k in 0..3 {
        let a = (k as f32 * 120.0f32).to_radians();
        cp.bar(m, Paint::Steel, (cs, ct, zc + 0.18), (cs + a.cos() * 0.15, ct + a.sin() * 0.15, zc + 0.19), 0.018);
    }
    if open {
        disc(m, &cp, Paint::Inside, (cs, ct, zc - K), (cs, ct, zc), r - 0.04, 12, 15.0, all(12));
    }
}

/// A hydroponics rack: a steel frame, two trays of plants under pink grow lights, a pipe up from the teal
/// reservoir bin at its foot. Open: the bin pulled out on nutrient bottles and a sealed bag.
fn hydro_bin(m: &mut Rig, l: &Local) {
    let f = Pz::fixed(l);
    let (s0, s1, t0, t1) = (0.05, 0.64, 0.05, 1.24);
    for (s, t) in [(s0, t0), (s1 - 0.04, t0), (s0, t1 - 0.04), (s1 - 0.04, t1 - 0.04)] {
        f.c(m, Paint::Steel, [s, t, 0.0, s + 0.04, t + 0.04, 1.5]);
    }
    for s in [s0 + 0.02, s1 - 0.02] {
        f.bar(m, Paint::Steel, (s, t0, 1.49), (s, t1, 1.49), 0.03);
    }
    for (k, (zt, zl)) in [(0.55, 0.95), (1.0, 1.44)].into_iter().enumerate() {
        f.c(m, Paint::Render, [s0 + 0.04, t0, zt, s1 - 0.04, t1, zt + 0.1]);
        f.c(m, Paint::Trunk, [s0 + 0.07, t0 + 0.03, zt + 0.1, s1 - 0.07, t1 - 0.03, zt + 0.105]);
        for j in 0..5 {
            let t = t0 + 0.14 + j as f32 * 0.23;
            for (i, s) in [0.2, 0.47].into_iter().enumerate() {
                let paint = if (i + j + k) % 2 == 0 { Paint::Leaf } else { Paint::LeafLight };
                let r = 0.08 + hash01(j as f32, i as f32, 180 + k as u32) * 0.03;
                blob(
                    m,
                    &f,
                    paint,
                    (s, t, zt + 0.105 + r * 0.8),
                    (r, r, r * 0.9),
                    7,
                    4,
                    0.15,
                    181 + (k * 10 + j * 2 + i) as u32,
                );
            }
        }
        f.c(m, Paint::SteelDark, [0.2, t0 + 0.1, zl + 0.03, 0.45, t1 - 0.1, zl + 0.05]);
        f.c(m, Paint::GrowLight, [0.22, t0 + 0.12, zl, 0.43, t1 - 0.12, zl + 0.03]);
    }
    f.prism(m, Paint::Render, (0.1, t1 - 0.08, 0.45), (0.1, t1 - 0.08, 1.05), 0.02, 8);
    f.c(m, Paint::SteelDark, [0.08, t1 - 0.16, 0.45, 0.2, t1 - 0.04, 0.52]);
    // the reservoir bin
    let bp = m.slide(l, "bin", 0, (0.4, 0.0, 0.0), 1.0);
    let open = m.open_pz(&bp);
    let (bs0, bs1) = (0.08, 0.62);
    tub(m, &bp, Paint::Box(2), open, [bs0, 0.1, 0.03, bs1, 1.15, 0.45], 0.03);
    // the rim round the open top once it is out; its cover while it is in
    let rim = bp.when(Show::Open);
    for r in [[bs0 - 0.01, 0.09, 0.45, bs0 + 0.03, 1.16, 0.47], [bs1 - 0.03, 0.09, 0.45, bs1 + 0.01, 1.16, 0.47]] {
        rim.c(m, Paint::BoxFrame(2), r);
    }
    for r in [[bs0 + 0.03, 0.09, 0.45, bs1 - 0.03, 0.13, 0.47], [bs0 + 0.03, 1.12, 0.45, bs1 - 0.03, 1.16, 0.47]] {
        rim.c(m, Paint::BoxFrame(2), r);
    }
    bp.when(Show::Shut).c(m, Paint::BoxFrame(2), [bs0 - 0.01, 0.09, 0.4, bs1 + 0.01, 1.16, 0.45]);
    handle(m, &bp, Paint::SteelDark, (bs1 + 0.01, 0.5, 0.33), (bs1 + 0.01, 0.75, 0.33), (0.04, 0.0, 0.0), 0.025);
    bp.c(m, Paint::Render, [bs1, 0.2, 0.15, bs1 + 0.006, 0.4, 0.25]);
    if open {
        let fl = 0.03 + 0.03 + K;
        for k in 0..4 {
            let (s, t) = (0.2 + (k % 2) as f32 * 0.12, 0.25 + (k / 2) as f32 * 0.14);
            bp.prism(m, Paint::Render, (s, t, fl), (s, t, 0.3), 0.045, 8);
            bp.prism(m, Paint::GrowLight, (s, t, 0.3), (s, t, 0.34), 0.025, 8);
        }
        blob(m, &bp, Paint::Wrap, (0.35, 0.8, fl + 0.08), (0.18, 0.2, 0.08), 8, 4, 0.12, 199);
    }
}

/// A dive locker: teal with a white band, a yellow door with a porthole, vent slots and a lever, a mask hung on its
/// side. Open: the door swings out on a tank, a wetsuit on its hook, fins and a mask on the shelf.
fn dive_locker(m: &mut Rig, l: &Local) {
    let open = m.any_open();
    let f = Pz::fixed(l);
    let (s0, s1, t0, t1) = (0.03, 0.55, 0.05, 0.65);
    let (z0, z1) = (0.06, 1.85);
    f.c(m, Paint::SteelDark, [s0, t0, 0.0, s1, t1, z0]);
    let w = 0.025;
    cabinet(m, &f, Paint::SignTeal, open, [s0, t0, z0, s1, t1, z1], w);
    f.c(m, Paint::Render, [s0 - 0.006, t0 - 0.006, 1.55, s1 - 0.01, t1 + 0.006, 1.62]);
    f.bar(m, Paint::SteelDark, (0.3, t0, 1.35), (0.3, t0 - 0.06, 1.35), 0.02);
    blob(m, &f, Paint::SignCoral, (0.3, t0 - 0.05, 1.22), (0.08, 0.03, 0.06), 8, 4, 0.05, 201);
    f.bar(m, Paint::Rubber, (0.24, t0 - 0.03, 1.25), (0.36, t0 - 0.03, 1.25), 0.015);
    let e = s1 + 0.03;
    let dp = m.door(l, "door", 0, e, t1 - 0.01, 95.0, 1.0);
    leaf(m, &dp, Paint::Box(6), [s1, t0 + 0.01, z0 + 0.02, e, t1 - 0.01, z1 - 0.02], 0.04);
    let tc = (t0 + t1) / 2.0;
    dp.prism(m, Paint::SteelDark, (e, tc, 1.45), (e + 0.025, tc, 1.45), 0.13, 12);
    dp.prism(m, Paint::Glass, (e + 0.025, tc, 1.45), (e + 0.03, tc, 1.45), 0.1, 12);
    for z in [0.2, 0.26, 0.32] {
        dp.c(m, Paint::BoxFrame(6), [e, t0 + 0.12, z, e + 0.006, t1 - 0.12, z + 0.025]);
    }
    dp.c(m, Paint::SteelDark, [e, t0 + 0.04, 0.85, e + 0.025, t0 + 0.07, 1.05]);
    if open {
        let [cs0, ct0, cz0, _, ct1, _] = cavity([s0, t0, z0, s1, t1, z1], w);
        f.c(m, Paint::SignTeal, [cs0, ct0, 1.48, s1 - 0.02, ct1, 1.5]);
        f.c(m, Paint::SignCoral, [0.15, 0.2, 1.5, 0.3, 0.38, 1.56]);
        f.c(m, Paint::Glass, [0.3, 0.22, 1.51, 0.305, 0.36, 1.55]);
        f.prism(m, Paint::CraneYellow, (0.3, 0.47, cz0), (0.3, 0.47, 0.75), 0.09, 10);
        f.frustum(m, Paint::CraneYellow, (0.3, 0.47, 0.75), (0.3, 0.47, 0.82), 0.09, 0.04, 10);
        f.prism(m, Paint::SteelDark, (0.3, 0.47, 0.82), (0.3, 0.47, 0.88), 0.03, 6);
        f.bar(m, Paint::Rubber, (0.3, 0.47, 0.86), (0.38, 0.3, 0.6), 0.02);
        f.bar(m, Paint::Steel, (0.22, 0.25, 1.48), (0.22, 0.25, 1.42), 0.015);
        blob(m, &f, Paint::Rubber, (0.22, 0.24, 1.0), (0.09, 0.12, 0.4), 10, 6, 0.06, 202);
        for t in [0.12, 0.3] {
            f.c(m, Paint::SignCoral, [cs0, t, cz0, cs0 + 0.015, t + 0.15, 0.55]);
        }
        for k in 0..4 {
            let s = cs0 + 0.06 + k as f32 * 0.1;
            f.c(m, Paint::SteelDark, [s, ct0 + 0.05, cz0, s + 0.05, ct1 - 0.05, cz0 + 0.01]);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const STATES: [State; 2] = [State::Closed, State::Open];

    #[test]
    fn every_container_is_built_inside_its_footprint() {
        let mut ids = std::collections::BTreeSet::new();
        let mut bad = Vec::new();
        for c in CONTAINERS {
            assert!(ids.insert(c.id), "{} twice", c.id);
            let (len, wid, h) = c.size;
            // trim (handles, latches, hinges) may stand a little proud of the footprint
            let slack = 0.12;
            let mut union: Option<(Vec3, Vec3)> = None;
            let mut tris = [0; 2];
            for (k, state) in STATES.into_iter().enumerate() {
                let m = mesh(c, state);
                let (lo, hi) = m.bounds().unwrap_or_else(|| panic!("{} {state:?} is empty", c.id));
                if !(lo.x > -slack
                    && lo.y > -slack
                    && lo.z > -0.01
                    && hi.x < len + slack
                    && hi.y < wid + slack
                    && hi.z < h + slack)
                {
                    bad.push(format!("{} {state:?}: {lo:.3} .. {hi:.3} leaves its footprint {:?}", c.id, c.size));
                }
                tris[k] = m.triangles();
                if !(60..=2500).contains(&tris[k]) {
                    bad.push(format!("{} {state:?}: {} triangles", c.id, tris[k]));
                }
                if state == State::Open && !m.parts.contains_key(&Paint::Inside) && c.id != "ewaste_cage" {
                    bad.push(format!("{}: nothing inside shows when it is open", c.id));
                }
                union = Some(match union {
                    None => (lo, hi),
                    Some((a, b)) => (a.min(lo), b.max(hi)),
                });
            }
            // and fills it (a footprint that is far too big misplaces the container's collision)
            let (lo, hi) = union.unwrap();
            if !(hi.x - lo.x > len * 0.8 && hi.y - lo.y > wid * 0.7 && hi.z > h * 0.85) {
                bad.push(format!("{}: {lo:.3} .. {hi:.3} does not fill {:?}", c.id, c.size));
            }
            if tris[0] == tris[1] && c.id != "ewaste_cage" {
                bad.push(format!("{}: open looks the same as closed", c.id));
            }
        }
        assert!(bad.is_empty(), "{}", bad.join("\n"));
    }

    #[test]
    fn no_container_has_faces_that_flicker() {
        let mut all = Vec::new();
        for c in CONTAINERS {
            for state in STATES {
                let bad = mesh(c, state).fighting_faces(20);
                if !bad.is_empty() {
                    all.push(format!("{} {state:?}: {} fights, e.g. {:?}", c.id, bad.len(), &bad[..bad.len().min(3)]));
                }
            }
        }
        assert!(all.is_empty(), "{}", all.join("\n"));
    }

    /// The poses a part test checks: each part alone fully open, all of them fully open, all of them half open.
    fn part_poses(c: &Container) -> Vec<(String, Pose)> {
        let n = rig(c).parts.len();
        let mut poses =
            vec![("all open".to_string(), Pose::Parts(vec![1.0; n])), ("half".to_string(), Pose::Parts(vec![0.5; n]))];
        for k in 0..n {
            let mut u = vec![0.0; n];
            u[k] = 1.0;
            poses.push((format!("part {k} open"), Pose::Parts(u)));
        }
        poses
    }

    /// The split rig as found: the body, each part shut and what shows while it is shut (not its open-only look).
    fn split_shut(c: &Container) -> ArtMesh {
        let mut all = ArtMesh::default();
        for (route, m) in &rig(c).meshes {
            if route.show != Show::Open {
                all.append(m);
            }
        }
        all
    }

    #[test]
    fn every_part_has_a_pivot_and_a_space() {
        let mut bad = Vec::new();
        for c in CONTAINERS {
            let r = rig(c);
            if r.parts.is_empty() || r.parts.len() > 32 {
                bad.push(format!("{}: {} parts", c.id, r.parts.len()));
                continue;
            }
            let mut names = std::collections::BTreeSet::new();
            for (k, p) in r.parts.iter().enumerate() {
                let mo = p.motion;
                if !names.insert(p.name) {
                    bad.push(format!("{}: two parts named {}", c.id, p.name));
                }
                if !(mo.pivot.is_finite() && mo.axis.is_finite() && mo.shift.is_finite() && mo.deg.is_finite()) {
                    bad.push(format!("{} {}: a motion that is not finite", c.id, p.name));
                }
                if (mo.axis.length() - 1.0).abs() > 1e-4 || !(0.0..=1.0).contains(&p.show) {
                    bad.push(format!("{} {}: axis {:?}, show {}", c.id, p.name, mo.axis, p.show));
                }
                let k = k as u8;
                let has = |moves: bool, show: Show| {
                    r.meshes.get(&Route { part: Some(k), moves, show }).is_some_and(|m| m.triangles() > 0)
                };
                if mo.swap {
                    if !(has(false, Show::Shut) && has(false, Show::Open)) {
                        bad.push(format!("{} {}: a swap part needs a shut and an open look", c.id, p.name));
                    }
                } else {
                    if mo.deg.abs() < 5.0 && mo.shift.length() < 0.05 {
                        bad.push(format!("{} {}: hardly moves", c.id, p.name));
                    }
                    if !has(true, Show::Always) {
                        bad.push(format!("{} {}: nothing moves with it", c.id, p.name));
                    }
                    // the pivot lies on or near the container
                    let (len, wid, h) = c.size;
                    let near =
                        mo.pivot.cmpge(Vec3::splat(-0.2)).all() && mo.pivot.cmple(Vec3::new(len, wid, h) + 0.2).all();
                    if !near {
                        bad.push(format!("{} {}: pivot {:?} off the container", c.id, p.name, mo.pivot));
                    }
                }
            }
            // spaces counted from 0, each opened by some part
            let max = r.parts.iter().map(|p| p.space).max().unwrap();
            for s in 0..=max {
                if !r.parts.iter().any(|p| p.space == s) {
                    bad.push(format!("{}: space {s} has no part", c.id));
                }
            }
            if !r.meshes.get(&Route::BODY).is_some_and(|m| m.triangles() > 0) {
                bad.push(format!("{}: no body", c.id));
            }
        }
        assert!(bad.is_empty(), "{}", bad.join("\n"));
    }

    #[test]
    fn parts_open_and_shut_inside_the_footprint() {
        let mut bad = Vec::new();
        for c in CONTAINERS {
            let (len, wid, h) = c.size;
            // an open door may swing a little further out than the catalogue's look
            let slack = 0.2;
            let mut poses = part_poses(c);
            poses.push(("split, shut".to_string(), Pose::Closed));
            for (name, pose) in poses {
                let m = if pose == Pose::Closed { split_shut(c) } else { mesh_posed(c, &pose) };
                let Some((lo, hi)) = m.bounds() else {
                    bad.push(format!("{} {name}: empty", c.id));
                    continue;
                };
                if !(lo.x > -slack
                    && lo.y > -slack
                    && lo.z > -0.01
                    && hi.x < len + slack
                    && hi.y < wid + slack
                    && hi.z < h + slack)
                {
                    bad.push(format!("{} {name}: {lo:.3} .. {hi:.3} leaves its footprint {:?}", c.id, c.size));
                }
            }
        }
        assert!(bad.is_empty(), "{}", bad.join("\n"));
    }

    #[test]
    fn no_part_pose_has_faces_that_flicker() {
        let mut all = Vec::new();
        for c in CONTAINERS {
            let mut meshes: Vec<(String, ArtMesh)> =
                part_poses(c).into_iter().map(|(name, pose)| (name, mesh_posed(c, &pose))).collect();
            meshes.push(("split, shut".to_string(), split_shut(c)));
            for (name, m) in meshes {
                let bad = m.fighting_faces(20);
                if !bad.is_empty() {
                    all.push(format!("{} {name}: {} fights, e.g. {:?}", c.id, bad.len(), &bad[..bad.len().min(3)]));
                }
            }
        }
        assert!(all.is_empty(), "{}", all.join("\n"));
    }

    #[test]
    fn the_shut_split_rig_is_the_closed_mesh_in_its_outline() {
        // the game's collision is the shut outline: the split rig (hollow body and shut parts) fills the same box
        for c in CONTAINERS {
            let (a, b) = mesh(c, State::Closed).bounds().unwrap();
            let (p, q) = split_shut(c).bounds().unwrap();
            assert!(
                a.distance(p) < 0.15 && b.distance(q) < 0.15,
                "{}: closed {a:.2}..{b:.2}, split {p:.2}..{q:.2}",
                c.id
            );
        }
    }

    #[test]
    fn the_sets_are_complete() {
        let count = |g: Group| CONTAINERS.iter().filter(|c| c.group == g).count();
        assert!((12..=14).contains(&count(Group::General)));
        for g in [Group::Port, Group::Canyon, Group::Tether, Group::Wreck, Group::Ice, Group::Cruise, Group::Deep] {
            assert_eq!(count(g), 3, "{g:?}");
            assert!(!g.maps().is_empty());
        }
        // each code-built map is named with its set (the loot roll picks the map's own containers by it)
        for (g, id) in [
            (Group::Canyon, "hollow_sun"),
            (Group::Tether, "plumb_line"),
            (Group::Wreck, "hullfall"),
            (Group::Ice, "rimewell"),
            (Group::Cruise, "opaline"),
            (Group::Deep, "lantern_reef"),
        ] {
            assert!(g.maps().contains(&id), "{g:?}: {id}");
        }
    }

    /// SKYFOOT's floor tests stand its containers on the floor with the sizes it keeps (the sim cannot see this
    /// catalogue): they are this catalogue's.
    #[test]
    fn skyfoot_container_sizes_match_the_catalogue() {
        for (id, size) in vetf_sim::maps::new_maps::plumb_line::features::CONTAINER_SIZES {
            let c = by_id(id).unwrap_or_else(|| panic!("{id} is in the catalogue"));
            assert_eq!(c.size, size, "{id}");
        }
    }

    /// Writes both states of every container for the browser preview's contact sheet (`containers.bin` and
    /// `containers.json` in the folder `HARBOUR_PREVIEW` names), closed then open for each.
    #[test]
    #[ignore = "HARBOUR_PREVIEW=<folder> cargo test -p val_etf --bin val_etf export_containers_preview -- --ignored"]
    fn export_containers_preview() {
        let dir = std::path::PathBuf::from(std::env::var("HARBOUR_PREVIEW").expect("HARBOUR_PREVIEW=<folder>"));
        let mut bin: Vec<u8> = Vec::new();
        let mut props = Vec::new();
        for c in CONTAINERS {
            for state in STATES {
                let m = mesh(c, state);
                let tris = m.triangles();
                let mut parts = Vec::new();
                for (paint, part) in m.parts {
                    let (vo, vn) = (bin.len(), part.positions.len());
                    bin.extend(part.positions.iter().flatten().flat_map(|f| f.to_le_bytes()));
                    let no = bin.len();
                    bin.extend(part.normals.iter().flatten().flat_map(|f| f.to_le_bytes()));
                    let io = bin.len();
                    bin.extend(part.indices.iter().flat_map(|i| i.to_le_bytes()));
                    parts.push(serde_json::json!({
                        "paint": format!("{paint:?}"), "rgb": paint.srgb(), "emissive": paint.emissive().red > 0.0,
                        "pos": vo, "nrm": no, "idx": io, "verts": vn, "count": part.indices.len(),
                    }));
                }
                let st = if state == State::Open { "open" } else { "closed" };
                props.push(serde_json::json!({
                    "id": format!("{}_{st}", c.id), "name": c.name, "state": st, "group": format!("{:?}", c.group),
                    "size": [c.size.0, c.size.1, c.size.2], "tris": tris, "parts": parts,
                }));
            }
        }
        let u = super::super::HarbourArtData::embedded().cel.uniform();
        let v = |v: bevy::math::Vec4| v.to_array();
        let index = serde_json::json!({ "props": props, "cel": v(u.bands), "warm": v(u.warm), "cool": v(u.cool), "ground": v(u.ground) });
        std::fs::write(dir.join("containers.bin"), bin).unwrap();
        std::fs::write(dir.join("containers.json"), index.to_string()).unwrap();
    }
}
