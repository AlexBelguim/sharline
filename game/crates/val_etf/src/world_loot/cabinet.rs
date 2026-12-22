//! The containers the game builds from its kit (DIRECTION_LOG 53; design/systems/LOOT_SPAWNS.md): a loot box whose
//! prop names a CONTAINERS id (`harbour::containers`) is a **cabinet**. Each of its moving parts (a lid, a door leaf, a
//! drawer, a hatch) opens and shuts on its own: F on a shut part opens it and the compartment behind it, F on an open
//! part shuts it, whoever opened it. The host keeps which parts stand open ([`vetf_net::WorldContainer::parts_open`],
//! a bit per part); every client turns the parts toward it (`loot_boxes.ron` `cabinets`: `open_s`, `close_s`).
//!
//! - [`art`]: each container's split art (its body and its parts' meshes), its parts' aim boxes and its shut body's
//!   box, built once per id.
//! - [`nearest_part`]: which part F reaches (the host and the prompt ask the same).
//! - [`body_brush`]: the shut body's collision, a turned box ([`CabinetPlugin`] puts every cabinet's in the level's
//!   props on every client, the host's own too).
//! - The drawing: a node per part, turned by its motion; the pieces that show only while a part is shut (or open)
//!   shown and hidden with it.

use crate::AppState;
use crate::config::{CurrentLevel, Data};
use crate::harbour::containers::{self, Motion, PartSpec, Route, Show, State};
use crate::harbour::mesh::{ArtMesh, box_corners, to_bevy, to_design};
use crate::harbour::{CelMaterial, CelUniform, HarbourArtData, Paint, material};
use bevy::light::NotShadowCaster;
use bevy::prelude::*;
use std::collections::{BTreeMap, HashMap};
use std::sync::OnceLock;
use vetf_net::WorldContainer;
use vetf_sim::inventory::world::{ContainerLook, PartBox};
use vetf_sim::movement::collision::{Brush, BrushKind, Look, Phys, Plane};

pub struct CabinetPlugin;

impl Plugin for CabinetPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<CabinetDraw>()
            .add_systems(
                Update,
                (draw_cabinets, animate_cabinets, cabinet_collision).run_if(in_state(AppState::InGame)),
            )
            .add_systems(OnExit(AppState::InGame), clear_collision);
    }
}

/// A container's art and shape for the game, built once.
pub struct Art {
    pub id: &'static str,
    /// Its footprint: length (s), width (t), height (z).
    pub size: Vec3,
    pub parts: Vec<PartSpec>,
    /// Each part's aim box (footprint frame, the part shut), a little padded so a thin door is easy to reach.
    pub aims: Vec<(Vec3, Vec3)>,
    /// The shut body's box (footprint frame): its collision.
    pub body: (Vec3, Vec3),
    /// The split meshes ([`containers::rig`]).
    pub meshes: BTreeMap<Route, ArtMesh>,
}

/// How far an aim box reaches past its part.
const AIM_PAD_M: f32 = 0.03;

/// The footprint-frame bounds of a mesh (it holds Bevy points).
fn bounds(m: &ArtMesh) -> Option<(Vec3, Vec3)> {
    let mut it = m.parts.values().flat_map(|p| p.positions.iter()).map(|p| to_design(Vec3::from_array(*p)));
    let first = it.next()?;
    Some(it.fold((first, first), |(a, b), p| (a.min(p), b.max(p))))
}

fn union(a: Option<(Vec3, Vec3)>, b: Option<(Vec3, Vec3)>) -> Option<(Vec3, Vec3)> {
    match (a, b) {
        (Some(a), Some(b)) => Some((a.0.min(b.0), a.1.max(b.1))),
        (a, b) => a.or(b),
    }
}

fn build_art(c: &'static containers::Container) -> Art {
    let rig = containers::rig(c);
    let size = Vec3::new(c.size.0, c.size.1, c.size.2);
    let body = bounds(&containers::mesh(c, State::Closed)).unwrap_or((Vec3::ZERO, size));
    let aims = (0..rig.parts.len())
        .map(|k| {
            let of = |moves: bool| {
                rig.meshes
                    .iter()
                    .filter(|(r, _)| r.part == Some(k as u8) && r.moves == moves && r.show != Show::Open)
                    .fold(None, |acc, (_, m)| union(acc, bounds(m)))
            };
            // a moving part's own pieces; a part that changes look, its shut look; else the whole body
            let (a, b) = of(true).or_else(|| of(false)).unwrap_or(body);
            (a - Vec3::splat(AIM_PAD_M), b + Vec3::splat(AIM_PAD_M))
        })
        .collect();
    Art { id: c.id, size, parts: rig.parts, aims, body, meshes: rig.meshes }
}

/// Container `id`'s art (None: not a CONTAINERS id).
pub fn art(id: &str) -> Option<&'static Art> {
    static ARTS: OnceLock<HashMap<&'static str, Art>> = OnceLock::new();
    ARTS.get_or_init(|| containers::CONTAINERS.iter().map(|c| (c.id, build_art(c))).collect()).get(id)
}

/// The art of a replicated container that is a cabinet (a box the game draws whose prop is a CONTAINERS id).
pub fn cabinet_of(c: &WorldContainer) -> Option<&'static Art> {
    (c.look == ContainerLook::Crate).then_some(())?;
    art(c.prop.as_deref()?)
}

/// The compartment each of a cabinet's parts opens: `loot_boxes.ron` `cabinets` (the art's own when the data does not
/// list as many parts as it has).
pub fn part_spaces(data: &vetf_sim::GameData, art: &Art) -> Vec<u8> {
    let want = data.boxes.cabinets.part_spaces(art.id);
    if want.len() == art.parts.len() { want } else { art.parts.iter().map(|p| p.space).collect() }
}

/// A compartment's name on the loot screen: the box's, and its first part's when it has more than one
/// ("FILING CABINET · DRAWER 2").
pub fn space_name(art: &Art, spaces: &[u8], name: &str, space: u8) -> String {
    let many = spaces.iter().any(|s| *s != 0);
    match spaces.iter().position(|s| *s == space).and_then(|k| art.parts.get(k)) {
        Some(p) if many => format!("{name} · {}", p.name.to_uppercase()),
        _ => name.to_string(),
    }
}

/// Where a cabinet stands: its footprint frame (design metres, `s` along, `t` across, `z` up) in the world.
#[derive(Debug, Clone, Copy)]
pub struct Place {
    pub pos: Vec3,
    pub rot: Quat,
    /// The footprint's middle on the floor: what stands at `pos`.
    pub centre: Vec3,
}

impl Place {
    /// `pos` is the floor under the footprint's middle; `yaw` (radians) turns its front (+s) from east (+x).
    pub fn new(art: &Art, pos: Vec3, yaw: f32) -> Self {
        Place { pos, rot: Quat::from_rotation_y(yaw), centre: Vec3::new(art.size.x * 0.5, art.size.y * 0.5, 0.0) }
    }

    pub fn to_world(&self, p: Vec3) -> Vec3 {
        self.pos + self.rot * to_bevy(p - self.centre)
    }

    pub fn to_local(&self, w: Vec3) -> Vec3 {
        to_design(self.rot.inverse() * (w - self.pos)) + self.centre
    }

    pub fn dir_to_local(&self, d: Vec3) -> Vec3 {
        to_design(self.rot.inverse() * d)
    }
}

/// Where a ray from `o` along `d` first meets the box `a..b` (0 from inside it).
fn ray_box(o: Vec3, d: Vec3, (a, b): (Vec3, Vec3)) -> Option<f32> {
    let (mut t0, mut t1) = (0.0f32, f32::INFINITY);
    for i in 0..3 {
        if d[i].abs() < 1e-8 {
            if o[i] < a[i] || o[i] > b[i] {
                return None;
            }
            continue;
        }
        let (n, f) = ((a[i] - o[i]) / d[i], (b[i] - o[i]) / d[i]);
        t0 = t0.max(n.min(f));
        t1 = t1.min(n.max(f));
        if t0 > t1 {
            return None;
        }
    }
    Some(t0)
}

/// Which of a cabinet's parts F reaches from `eye` along `dir` (unit) within `reach`, its parts posed as `open` says
/// (bit k: part k open): the part whose aim box the ray meets first; a ray that meets the body but no part, the part
/// nearest where it meets. With the distance.
pub fn part_target(
    art: &Art,
    pos: Vec3,
    yaw: f32,
    open: u32,
    eye: Vec3,
    dir: Vec3,
    reach: f32,
) -> Option<(usize, f32)> {
    let place = Place::new(art, pos, yaw);
    let (o, d) = (place.to_local(eye), place.dir_to_local(dir));
    let mut best: Option<(usize, f32)> = None;
    for (k, (p, aim)) in art.parts.iter().zip(&art.aims).enumerate() {
        let u = if k < 32 && open & (1 << k) != 0 { 1.0 } else { 0.0 };
        let (q, shift) = p.motion.at(u);
        let qi = q.inverse();
        let ok = qi * (o - p.motion.pivot - shift) + p.motion.pivot;
        if let Some(t) = ray_box(ok, qi * d, *aim)
            && t <= reach
            && best.is_none_or(|b| t < b.1)
        {
            best = Some((k, t));
        }
    }
    if best.is_some() {
        return best;
    }
    let t = ray_box(o, d, art.body).filter(|t| *t <= reach)?;
    let hit = o + d * t;
    let off = |(a, b): &(Vec3, Vec3)| (hit.clamp(*a, *b) - hit).length();
    art.aims.iter().enumerate().min_by(|x, y| off(x.1).total_cmp(&off(y.1))).map(|(k, _)| (k, t))
}

/// A cabinet as F sees it: its id, prop, point, yaw and open parts.
pub type CabinetPoint<'a> = (u32, &'a str, Vec3, f32, u32);

/// The part F reaches among `cabinets`: (cabinet id, part, distance), the nearest.
pub fn nearest_part<'a>(
    cabinets: impl IntoIterator<Item = CabinetPoint<'a>>,
    eye: Vec3,
    dir: Vec3,
    reach: f32,
) -> Option<(u32, usize, f32)> {
    cabinets
        .into_iter()
        .filter(|(_, _, pos, _, _)| pos.distance_squared(eye) < (reach + 3.0).powi(2))
        .filter_map(|(id, prop, pos, yaw, open)| {
            let (k, d) = part_target(art(prop)?, pos, yaw, open, eye, dir, reach)?;
            Some((id, k, d))
        })
        .min_by(|a, b| a.2.total_cmp(&b.2))
}

/// The map's own furniture as F sees it: its id, the way its front faces (yaw) and a box per part.
pub type FixturePoint<'a> = (u32, f32, &'a [PartBox]);

/// The way a container turned `yaw` faces (its front is +s: east, before it is turned).
pub fn front(yaw: f32) -> Vec3 {
    Quat::from_rotation_y(yaw) * Vec3::X
}

/// The part F reaches among `fixtures`, from their front only: (container id, part, distance), the nearest.
pub fn nearest_box<'a>(
    fixtures: impl IntoIterator<Item = FixturePoint<'a>>,
    eye: Vec3,
    dir: Vec3,
    reach: f32,
) -> Option<(u32, usize, f32)> {
    fixtures
        .into_iter()
        .filter(|(_, yaw, _)| front(*yaw).dot(dir) < 0.0)
        .flat_map(|(id, _, boxes)| boxes.iter().enumerate().map(move |(k, b)| (id, k, b)))
        .filter_map(|(id, k, b)| {
            let pad = Vec3::splat(AIM_PAD_M);
            let d = ray_box(eye, dir, (b.lo - pad, b.hi + pad)).filter(|d| *d <= reach)?;
            Some((id, k, d))
        })
        .min_by(|a, b| a.2.total_cmp(&b.2))
}

/// The part F reaches among cabinets and fixtures together, the nearest.
pub fn aimed_part<'a>(
    cabinets: impl IntoIterator<Item = CabinetPoint<'a>>,
    fixtures: impl IntoIterator<Item = FixturePoint<'a>>,
    eye: Vec3,
    dir: Vec3,
    reach: f32,
) -> Option<(u32, usize, f32)> {
    let (a, b) = (nearest_part(cabinets, eye, dir, reach), nearest_box(fixtures, eye, dir, reach));
    match (a, b) {
        (Some(a), Some(b)) => Some(if b.2 < a.2 { b } else { a }),
        (a, b) => a.or(b),
    }
}

/// A box in the world, turned: its middle, the way its sides run (unit) and half its size along each.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Turned {
    pub mid: Vec3,
    pub axes: [Vec3; 3],
    pub half: Vec3,
}

/// Each part of a container as it stands in the world with every part shut: a cabinet's from its art, a fixture's own
/// boxes, any other container's a box round where it stands.
pub fn part_boxes(prop: Option<&str>, boxes: &[PartBox], pos: Vec3, yaw: f32) -> Vec<Turned> {
    if !boxes.is_empty() {
        let axes = [Vec3::X, Vec3::Y, Vec3::Z];
        return boxes.iter().map(|b| Turned { mid: b.middle(), axes, half: (b.hi - b.lo) * 0.5 }).collect();
    }
    let rot = Quat::from_rotation_y(yaw);
    let axes = [rot * Vec3::X, Vec3::Y, rot * Vec3::Z];
    match prop.and_then(art) {
        Some(a) => {
            let place = Place::new(a, pos, yaw);
            let turned = |(lo, hi): &(Vec3, Vec3)| {
                // (the footprint's s, t, z run along Bevy's x, -z and y)
                let half = (*hi - *lo) * 0.5 - Vec3::splat(AIM_PAD_M);
                let half = to_bevy(half).abs().max(Vec3::splat(0.004));
                Turned { mid: place.to_world((*lo + *hi) * 0.5), axes, half }
            };
            a.aims.iter().map(turned).collect()
        }
        None => vec![Turned { mid: pos + Vec3::Y * 0.3, axes, half: Vec3::new(0.45, 0.3, 0.35) }],
    }
}

/// The F prompt on part `k` of a cabinet named `name`: "Open drawer 2", "Close left door", or the box's name when it
/// has one part ("Open SUPPLY CRATE"); "(empty)" once every compartment is.
pub fn prompt(art: &Art, name: &str, k: usize, open: bool, empty: bool) -> String {
    let verb = if open { "Close" } else { "Open" };
    let what = match art.parts.get(k) {
        Some(p) if art.parts.len() > 1 => p.name.to_string(),
        _ => name.to_string(),
    };
    if empty && !open { format!("{verb} {what} (empty)") } else { format!("{verb} {what}") }
}

/// The shut body's collision: its box turned to the cabinet's yaw (six faces, and the axial bevels a turned brush
/// carries, as a posed door's).
pub fn body_brush(art: &Art, pos: Vec3, yaw: f32) -> Brush {
    let place = Place::new(art, pos, yaw);
    let (a, b) = art.body;
    let corners = box_corners(a, b).map(|c| place.to_world(c));
    let min = corners.iter().copied().fold(Vec3::splat(f32::INFINITY), Vec3::min);
    let max = corners.iter().copied().fold(Vec3::splat(f32::NEG_INFINITY), Vec3::max);
    let mid = (a + b) * 0.5;
    let half = (b - a) * 0.5;
    let mut planes: Vec<Plane> = [Vec3::X, Vec3::NEG_X, Vec3::Y, Vec3::NEG_Y, Vec3::Z, Vec3::NEG_Z]
        .into_iter()
        .map(|n| {
            let normal = (place.rot * to_bevy(n)).normalize();
            let face = place.to_world(mid + n * half);
            Plane { normal, dist: normal.dot(face) }
        })
        .collect();
    if planes.iter().any(|p| p.normal.abs().max_element() < 0.999) {
        for (normal, dist) in [
            (Vec3::X, max.x),
            (Vec3::NEG_X, -min.x),
            (Vec3::Y, max.y),
            (Vec3::NEG_Y, -min.y),
            (Vec3::Z, max.z),
            (Vec3::NEG_Z, -min.z),
        ] {
            if !planes.iter().any(|p| p.normal.abs_diff_eq(normal, 1e-4)) {
                planes.push(Plane { normal, dist });
            }
        }
    }
    Brush { planes, min, max, kind: BrushKind::Solid, look: Look::default(), ramp: None, phys: Some(Phys::SheetMetal) }
}

/// A part's node at openness `u` (0 shut .. 1 open), in the footprint's frame (Bevy axes).
pub fn part_transform(m: &Motion, u: f32) -> Transform {
    if m.swap {
        return Transform::default();
    }
    let u = u.clamp(0.0, 1.0);
    let q = Quat::from_axis_angle(to_bevy(m.axis).normalize_or(Vec3::Y), (m.deg * u).to_radians());
    let pivot = to_bevy(m.pivot);
    Transform { translation: pivot - q * pivot + to_bevy(m.shift * u), rotation: q, ..default() }
}

/// Openness `u` one step of `dt` toward `open`: it takes `open_s` to open and `close_s` to shut.
pub fn step_part(u: f32, open: bool, dt: f32, open_s: f32, close_s: f32) -> f32 {
    if open { (u + dt / open_s.max(1e-3)).min(1.0) } else { (u - dt / close_s.max(1e-3)).max(0.0) }
}

/// Eased openness (slow out of shut and into open).
fn ease(u: f32) -> f32 {
    u * u * (3.0 - 2.0 * u)
}

// ---------------------------------------------------------------------------------------------- drawing

/// The cabinets' meshes and materials, made once per container and paint.
#[derive(Resource, Default)]
struct CabinetDraw {
    cel: Option<CelUniform>,
    mats: HashMap<Paint, Handle<CelMaterial>>,
    meshes: HashMap<(&'static str, Route), Vec<(Paint, Handle<Mesh>)>>,
}

/// A cabinet's drawn look: what it draws, its parts' nodes and openness, and the pieces shown only while a part is shut
/// (or open).
#[derive(Component)]
struct CabinetLook {
    of: Entity,
    art: &'static Art,
    u: Vec<f32>,
    nodes: Vec<Entity>,
    shows: Vec<(Entity, usize, Show)>,
    posed: bool,
}

fn draw_cabinets(
    mut commands: Commands,
    added: Query<(Entity, &WorldContainer), Added<WorldContainer>>,
    live: Query<(), With<WorldContainer>>,
    looks: Query<(Entity, &CabinetLook)>,
    mut draw: ResMut<CabinetDraw>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<CelMaterial>>,
) {
    for (e, c) in &added {
        let Some(art) = cabinet_of(c) else { continue };
        let cel = *draw.cel.get_or_insert_with(|| HarbourArtData::load().cel.uniform());
        let place = Place::new(art, c.pos, c.yaw);
        let root = commands
            .spawn((
                Name::new(format!("Loot box {}", c.name)),
                Transform::from_translation(c.pos).with_rotation(place.rot),
                Visibility::Inherited,
                DespawnOnExit(AppState::InGame),
            ))
            .id();
        let frame = commands
            .spawn((Transform::from_translation(-to_bevy(place.centre)), Visibility::Inherited, ChildOf(root)))
            .id();
        let nodes: Vec<Entity> = art
            .parts
            .iter()
            .map(|p| {
                commands.spawn((Name::new(p.name), Transform::default(), Visibility::Inherited, ChildOf(frame))).id()
            })
            .collect();
        let mut shows = Vec::new();
        for (route, mesh) in &art.meshes {
            let k = route.part.map(usize::from);
            let parent = match k {
                Some(k) if route.moves && k < nodes.len() => nodes[k],
                _ => frame,
            };
            let node = commands.spawn((Transform::default(), Visibility::Inherited, ChildOf(parent))).id();
            if let Some(k) = k
                && route.show != Show::Always
            {
                shows.push((node, k, route.show));
            }
            let draw = &mut *draw;
            let pieces = draw
                .meshes
                .entry((art.id, *route))
                .or_insert_with(|| mesh.clone().into_meshes().into_iter().map(|(p, m)| (p, meshes.add(m))).collect());
            for (paint, h) in pieces.iter() {
                let m = draw.mats.entry(*paint).or_insert_with(|| materials.add(material(*paint, cel))).clone();
                let mut piece =
                    commands.spawn((Mesh3d(h.clone()), MeshMaterial3d(m), Transform::default(), ChildOf(node)));
                if paint.emissive() != LinearRgba::BLACK {
                    piece.insert(NotShadowCaster);
                }
            }
        }
        // a part found open (joined late) is open at once
        let u = (0..art.parts.len()).map(|k| if k < 32 && c.parts_open & (1 << k) != 0 { 1.0 } else { 0.0 }).collect();
        commands.entity(root).insert(CabinetLook { of: e, art, u, nodes, shows, posed: false });
    }
    for (look, l) in &looks {
        if !live.contains(l.of) {
            commands.entity(look).despawn();
        }
    }
}

/// Every cabinet's parts turn toward their host's open state; the pieces that show only while a part is shut (or
/// open) follow it.
fn animate_cabinets(
    time: Res<Time>,
    data: Res<Data>,
    conts: Query<&WorldContainer>,
    mut looks: Query<&mut CabinetLook>,
    mut nodes: Query<(&mut Transform, &mut Visibility)>,
) {
    let cab = &data.boxes.cabinets;
    let dt = time.delta_secs();
    for mut l in &mut looks {
        let Ok(c) = conts.get(l.of) else { continue };
        let l = &mut *l;
        let mut moved = !l.posed;
        for k in 0..l.u.len() {
            let want = k < 32 && c.parts_open & (1 << k) != 0;
            let u = step_part(l.u[k], want, dt, cab.open_s, cab.close_s);
            if u != l.u[k] || !l.posed {
                l.u[k] = u;
                moved = true;
                if let Ok((mut tf, _)) = nodes.get_mut(l.nodes[k]) {
                    *tf = part_transform(&l.art.parts[k].motion, ease(u));
                }
            }
        }
        l.posed = true;
        if !moved {
            continue;
        }
        for (node, k, show) in &l.shows {
            let u = l.u.get(*k).copied().unwrap_or(0.0);
            let on = match show {
                Show::Always => true,
                Show::Shut => u <= 0.0,
                Show::Open => u > 0.0,
            };
            if let Ok((_, mut v)) = nodes.get_mut(*node) {
                let want = if on { Visibility::Inherited } else { Visibility::Hidden };
                if *v != want {
                    *v = want;
                }
            }
        }
    }
}

/// The cabinets' shut bodies in the level's collision whenever a container comes or goes (every client: the host's
/// own players and every client's prediction move against them alike).
fn cabinet_collision(
    level: Option<Res<CurrentLevel>>,
    added: Query<(), Added<WorldContainer>>,
    mut removed: RemovedComponents<WorldContainer>,
    all: Query<&WorldContainer>,
) {
    let gone = removed.read().count() > 0;
    let Some(level) = level else { return };
    if added.is_empty() && !gone {
        return;
    }
    let brushes = all.iter().filter_map(|c| cabinet_of(c).map(|a| body_brush(a, c.pos, c.yaw))).collect();
    level.world.set_props(brushes);
}

fn clear_collision(level: Option<Res<CurrentLevel>>) {
    if let Some(level) = level {
        level.world.set_props(Vec::new());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// `loot_boxes.ron`: every container is a box type of its own id whose prop is that id, its parts' compartments as
    /// the art has them, and the moving parts' timings sane.
    #[test]
    fn every_container_is_a_box_with_its_parts() {
        let d = vetf_sim::GameData::embedded();
        let cab = &d.boxes.cabinets;
        assert!(cab.open_s > 0.0 && cab.close_s > 0.0 && (0.0..1.0).contains(&cab.part_empty_chance));
        for c in containers::CONTAINERS {
            let bt = d.boxes.boxes.get(c.id).unwrap_or_else(|| panic!("{}: no box type", c.id));
            assert_eq!(bt.prop, c.id, "{}", c.id);
            assert_eq!(bt.kind, vetf_sim::loot::boxes::BoxKind::Container, "{}", c.id);
            let a = art(c.id).unwrap();
            let theirs: Vec<u8> = a.parts.iter().map(|p| p.space).collect();
            assert_eq!(cab.part_spaces(c.id), theirs, "{}: loot_boxes.ron cabinets.parts", c.id);
            assert_eq!(part_spaces(&d, a), theirs);
        }
        for id in cab.parts.keys() {
            assert!(art(id).is_some(), "cabinets.parts names {id}, not a container");
        }
        // the older box types draw a container too
        for kind in ["crate", "duffel", "medical_box", "secure_box", "br_supply", "br_medical", "br_cache"] {
            assert!(art(&d.boxes.boxes[kind].prop).is_some(), "{kind}");
        }
    }

    /// A part's node turns and moves its pieces exactly as the art poses them.
    #[test]
    fn a_part_node_poses_as_the_art_does() {
        for c in containers::CONTAINERS {
            let a = art(c.id).unwrap();
            for p in &a.parts {
                for u in [0.0, 0.3, 1.0] {
                    let tf = part_transform(&p.motion, u);
                    for v in [Vec3::ZERO, Vec3::new(0.3, 0.2, 0.5), a.size] {
                        let want = if p.motion.swap { v } else { p.motion.apply(u, v) };
                        let got = tf.transform_point(to_bevy(v));
                        assert!(
                            got.abs_diff_eq(to_bevy(want), 1e-4),
                            "{} {}: {got} vs {}",
                            c.id,
                            p.name,
                            to_bevy(want)
                        );
                    }
                }
            }
        }
    }

    /// F reaches the part it looks at: each drawer of a filing cabinet from in front of it, turned any way; a drawer
    /// pulled out is still reached where it is now; looking past the cabinet reaches nothing.
    #[test]
    fn f_reaches_the_part_it_looks_at() {
        let a = art("filing_cabinet").unwrap();
        assert_eq!(a.parts.len(), 4);
        for yaw_deg in [0.0f32, 90.0, 200.0] {
            let yaw = yaw_deg.to_radians();
            let pos = Vec3::new(5.0, 1.0, -3.0);
            let place = Place::new(a, pos, yaw);
            for k in 0..4 {
                let (lo, hi) = a.aims[k];
                let mid = (lo + hi) * 0.5;
                let target = place.to_world(mid);
                // stand 1 m in front of the drawer (front = +s), at its height
                let eye = place.to_world(Vec3::new(a.size.x + 1.0, mid.y, mid.z));
                let dir = (target - eye).normalize();
                let (got, d) = part_target(a, pos, yaw, 0, eye, dir, 2.5).expect("reached");
                assert_eq!(got, k, "yaw {yaw_deg}: drawer {}", k + 1);
                let want = a.size.x + 1.0 - hi.x;
                assert!((d - want).abs() < 0.02, "{d} vs {want}: the ray meets the drawer's front");
                // pulled out, it is nearer
                let (got, d2) = part_target(a, pos, yaw, 1 << k, eye, dir, 2.5).unwrap();
                assert_eq!(got, k);
                assert!(d2 < d - 0.2, "{d2} vs {d}");
                // looking away, nothing
                assert!(part_target(a, pos, yaw, 0, eye, -dir, 2.5).is_none());
                // too far
                assert!(part_target(a, pos, yaw, 0, eye, dir, 0.5).is_none());
            }
        }
        // the nearest of two cabinets wins
        let near = (1, "filing_cabinet", Vec3::new(0.0, 0.0, 0.0), 0.0, 0);
        let far = (2, "filing_cabinet", Vec3::new(-0.6, 0.0, 0.0), 0.0, 0);
        let eye = Vec3::new(2.0, 1.0, 0.0);
        let hit = nearest_part([far, near], eye, Vec3::NEG_X, 3.0).unwrap();
        assert_eq!(hit.0, 1);
    }

    /// The body's collision is its shut box, turned: a point inside is solid, a point just past a face is not, and
    /// the brush's bounds hold every corner.
    #[test]
    fn the_body_brush_is_the_turned_box() {
        let a = art("locker").unwrap();
        let pos = Vec3::new(3.0, 0.5, 2.0);
        for yaw_deg in [0.0f32, 37.0, 90.0] {
            let b = body_brush(a, pos, yaw_deg.to_radians());
            let place = Place::new(a, pos, yaw_deg.to_radians());
            let inside = |w: Vec3| b.planes.iter().all(|p| p.normal.dot(w) <= p.dist + 1e-4);
            let mid = (a.body.0 + a.body.1) * 0.5;
            assert!(inside(place.to_world(mid)));
            assert!(!inside(place.to_world(Vec3::new(a.body.1.x + 0.05, mid.y, mid.z))));
            assert!(!inside(place.to_world(Vec3::new(mid.x, a.body.0.y - 0.05, mid.z))));
            for c in box_corners(a.body.0, a.body.1) {
                let w = place.to_world(c);
                assert!(w.cmpge(b.min - 1e-4).all() && w.cmple(b.max + 1e-4).all());
            }
            // standing on the floor: its bottom at the point's height
            assert!((b.min.y - pos.y).abs() < 0.02, "{}", b.min.y);
        }
    }

    /// The prompt names the part, or the box when it has one; "(empty)" on a shut one once it is empty.
    #[test]
    fn the_prompt_names_the_part() {
        let f = art("filing_cabinet").unwrap();
        assert_eq!(prompt(f, "FILING CABINET", 1, false, false), "Open drawer 2");
        assert_eq!(prompt(f, "FILING CABINET", 1, true, true), "Close drawer 2");
        let s = art("supply_crate").unwrap();
        assert_eq!(prompt(s, "SUPPLY CRATE", 0, false, true), "Open SUPPLY CRATE (empty)");
        let spaces = [0, 1, 2, 3];
        assert_eq!(space_name(f, &spaces, "FILING CABINET", 2), "FILING CABINET · DRAWER 3");
        assert_eq!(space_name(s, &[0], "SUPPLY CRATE", 0), "SUPPLY CRATE");
    }

    /// The map's own furniture: F reaches the drawer it looks at, from the front only, and the nearer of a drawer and a
    /// cabinet wins.
    #[test]
    fn f_reaches_a_fixtures_drawer_from_its_front() {
        let drawer = |y: f32| PartBox {
            name: "drawer".into(),
            lo: Vec3::new(0.0, y, -0.3),
            hi: Vec3::new(0.1, y + 0.2, 0.3),
        };
        let desk = [drawer(0.2), drawer(0.5)];
        let fixtures = || [(9, 0.0, &desk[..])];
        let eye = Vec3::new(1.5, 0.6, 0.0);
        let at = |k: usize| (desk[k].middle() - eye).normalize();
        for k in 0..2 {
            let hit = nearest_box(fixtures(), eye, at(k), 3.0).expect("reached");
            assert_eq!((hit.0, hit.1), (9, k));
        }
        assert!(nearest_box(fixtures(), eye, at(0), 1.0).is_none(), "too far");
        let behind = Vec3::new(-1.5, 0.6, 0.0);
        assert!(nearest_box(fixtures(), behind, Vec3::X, 3.0).is_none(), "not through its back");
        assert!(front(90f32.to_radians()).abs_diff_eq(Vec3::NEG_Z, 1e-6), "90 degrees faces north");
        // a cabinet standing in front of it is reached first
        let cab = (4, "filing_cabinet", Vec3::new(0.8, 0.0, 0.0), 0.0, 0);
        assert_eq!(aimed_part([cab], fixtures(), Vec3::new(2.5, 0.6, 0.0), Vec3::NEG_X, 4.0).unwrap().0, 4);
        assert_eq!(aimed_part([], fixtures(), eye, at(1), 4.0).unwrap().0, 9);
    }

    /// The boxes a scan lights are the parts': what F aims at, without the padding, turned as the cabinet stands.
    #[test]
    fn the_part_boxes_are_the_parts() {
        let a = art("filing_cabinet").unwrap();
        for yaw_deg in [0.0f32, 90.0, 33.0] {
            let (pos, yaw) = (Vec3::new(4.0, 1.0, -2.0), yaw_deg.to_radians());
            let place = Place::new(a, pos, yaw);
            let got = part_boxes(Some("filing_cabinet"), &[], pos, yaw);
            assert_eq!(got.len(), 4);
            for (b, (lo, hi)) in got.iter().zip(&a.aims) {
                let corners = box_corners(*lo + Vec3::splat(AIM_PAD_M), *hi - Vec3::splat(AIM_PAD_M));
                for c in corners.map(|c| place.to_world(c) - b.mid) {
                    let along = Vec3::from_array(b.axes.map(|x| x.dot(c))).abs();
                    assert!((along - b.half).abs().max_element() < 0.01, "{along} vs {}", b.half);
                }
            }
        }
        assert_eq!(part_boxes(None, &[], Vec3::ZERO, 0.0).len(), 1, "a container with no parts is one");
    }

    /// A part opens in `open_s` and shuts in `close_s`.
    #[test]
    fn parts_take_their_time() {
        let mut u = 0.0;
        for _ in 0..9 {
            u = step_part(u, true, 0.05, 0.45, 0.35);
        }
        assert!((u - 1.0).abs() < 1e-5);
        for _ in 0..6 {
            u = step_part(u, false, 0.05, 0.45, 0.35);
        }
        assert!(u > 0.1 && u < 0.2, "{u}");
        u = step_part(u, false, 0.1, 0.45, 0.35);
        assert_eq!(u, 0.0);
    }
}
