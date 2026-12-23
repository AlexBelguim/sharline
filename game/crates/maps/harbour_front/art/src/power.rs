//! The port's lamps in a mission that can cut its power (`vetf_map_harbour_front::power`): the evening's outdoor lamps
//! and sky (`assets/data/new_maps/harbour_front_evening.ron`), and every light and every glowing surface of the map
//! going out, district by district, from the switch outwards. The cranes and trucks stop in [`super::animate`].
//!
//! In any other match nothing here runs: no lamp is added and no mesh is touched.

use super::*;
use crate::harbour::sky::{HarbourSky, SkyData, SkyOf};
use bevy::mesh::{Indices, VertexAttributeValues};
use bevy::render::render_resource::PrimitiveTopology;
use serde::Deserialize;
use vetf_map_harbour_front::power::{self, QUAY, TOWN};
use vetf_sim::movers::MoverRuns;

const RON: &str = include_str!("../../../../../assets/data/new_maps/harbour_front_evening.ron");

type P3 = (f32, f32, f32);

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Evening {
    pub lighting: String,
    pub sky: SkyData,
    warm: P3,
    cold: P3,
    lamps: Vec<Lamp>,
    crane: CraneLamp,
}

#[derive(Debug, Clone, Copy, Deserialize)]
#[serde(deny_unknown_fields)]
struct Lamp {
    at: P3,
    to: P3,
    lumens: f32,
    range: f32,
    half_deg: f32,
    #[serde(default)]
    cold: bool,
}

#[derive(Debug, Clone, Copy, Deserialize)]
#[serde(deny_unknown_fields)]
struct CraneLamp {
    lumens: f32,
    range: f32,
    half_deg: f32,
}

impl Evening {
    pub fn embedded() -> Self {
        ron::from_str(RON).expect("game/assets/data/new_maps/harbour_front_evening.ron is valid")
    }

    /// From the data folder (tunable without a rebuild; read when a match starts), else the built-in copy.
    fn load() -> Self {
        let path = config::assets_root().join("data/new_maps/harbour_front_evening.ron");
        match std::fs::read_to_string(&path).map(|t| ron::from_str(&t)) {
            Ok(Ok(e)) => e,
            Ok(Err(e)) => {
                error!("{} is invalid ({e}); using the built-in copy", path.display());
                Self::embedded()
            }
            Err(_) => Self::embedded(),
        }
    }
}

/// A capture's stand-in for the mission's runs.
#[derive(Resource, Debug, Clone, Default, PartialEq)]
pub struct Shown(pub Option<MoverRuns>);

/// The runs to draw: a capture's, else the mission's.
pub(super) fn runs<'a>(shown: &'a Shown, clock: Option<&'a harbour::YardMovers>, none: &'a MoverRuns) -> &'a MoverRuns {
    shown.0.as_ref().or(clock.map(|c| &c.runs)).unwrap_or(none)
}

/// Whether this match has the switches in it.
pub(super) fn switchable(
    level: Option<Res<CurrentLevel>>,
    shown: Res<Shown>,
    clock: Option<Res<harbour::YardMovers>>,
) -> bool {
    level.is_some_and(|l| draws_own_art(&l.name))
        && power::switchable(runs(&shown, clock.as_deref(), &MoverRuns::default()))
}

/// On the map's root: the evening is set up.
#[derive(Component)]
pub(super) struct Lit;

/// Which supply a lamp hangs on and how far it is from that switch.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Supply {
    district: usize,
    far: f32,
}

impl Supply {
    /// At `p` (Bevy frame), on `district`'s supply or its place's.
    fn at(p: Vec3, district: Option<usize>) -> Self {
        let p = Vec3::new(p.x, -p.z, p.y);
        let district = district.unwrap_or_else(|| power::district_at(p));
        Self { district, far: p.distance(Vec3::from(power::data().districts[district].switch)) }
    }

    fn level(&self, out: &[Option<f32>; 3]) -> f32 {
        out[self.district].map_or(1.0, |s| power::lamp_level(s, self.far))
    }
}

/// A light and its full brightness.
#[derive(Component)]
pub(super) struct PowerLight(Supply, f32);

/// A glowing mesh, with its material lit and dark.
#[derive(Component)]
pub(super) struct PowerGlow<M: Material> {
    supply: Supply,
    lit: Handle<M>,
    dark: Handle<M>,
}

/// A mesh already looked at.
#[derive(Component)]
pub(super) struct Looked;

/// A material that can stop glowing.
pub(super) trait Glows: Material + Clone {
    fn base(&self) -> &StandardMaterial;
    fn base_mut(&mut self) -> &mut StandardMaterial;

    fn glows(&self) -> bool {
        let e = self.base().emissive;
        e.red.max(e.green).max(e.blue) > 0.0
    }

    fn dark(&self) -> Self {
        let mut m = self.clone();
        m.base_mut().emissive = LinearRgba::BLACK;
        // a lamp's lens is painted near white: unlit it is a grey glass
        let c = m.base().base_color.to_linear();
        let k = 0.35;
        m.base_mut().base_color = Color::linear_rgba(c.red * k, c.green * k, c.blue * k, c.alpha);
        m
    }
}

impl Glows for StandardMaterial {
    fn base(&self) -> &StandardMaterial {
        self
    }
    fn base_mut(&mut self) -> &mut StandardMaterial {
        self
    }
}

impl Glows for CelMaterial {
    fn base(&self) -> &StandardMaterial {
        &self.base
    }
    fn base_mut(&mut self) -> &mut StandardMaterial {
        &mut self.base
    }
}

fn spot(color: P3, lumens: f32, range: f32, half_deg: f32) -> SpotLight {
    SpotLight {
        color: Color::linear_rgb(color.0, color.1, color.2),
        intensity: lumens,
        range,
        inner_angle: (half_deg * 0.55).to_radians(),
        outer_angle: half_deg.to_radians(),
        shadow_maps_enabled: false,
        ..default()
    }
}

/// Hangs the evening's lamps and sky, once.
pub(super) fn set_up(
    mut commands: Commands,
    roots: Query<(Entity, &Name), (Without<Lit>, Without<ChildOf>)>,
    cranes: Query<(Entity, &Mover)>,
    yard: Query<(Entity, &FrontYardPart)>,
    mut skies: Query<(Entity, &mut HarbourSky)>,
) {
    let Some((root, _)) = roots.iter().find(|(_, n)| n.as_str() == super::ROOT) else { return };
    commands.entity(root).insert(Lit);
    let e = Evening::load();
    for l in &e.lamps {
        let (at, to) = (to_bevy(Vec3::from(l.at)), to_bevy(Vec3::from(l.to)));
        let dir = (to - at).normalize_or(Vec3::NEG_Y);
        commands.spawn((
            Name::new("Evening lamp"),
            spot(if l.cold { e.cold } else { e.warm }, l.lumens, l.range, l.half_deg),
            Transform::from_translation(at).looking_to(dir, if dir.y.abs() > 0.99 { Vec3::Z } else { Vec3::Y }),
            ChildOf(root),
        ));
    }
    // the ropes hang from the trolley and are only ever stretched downwards
    let trolleys = cranes.iter().filter(|(_, m)| matches!(m, Mover::Ropes(_))).map(|(e, _)| e);
    let yard = yard.iter().filter(|(_, p)| p.0 == cranes::YARD_ROPES).map(|(e, _)| e);
    for trolley in trolleys.chain(yard) {
        commands.spawn((
            Name::new("Crane lamp"),
            spot(e.cold, e.crane.lumens, e.crane.range, e.crane.half_deg),
            Transform::default().looking_to(Vec3::NEG_Y, Vec3::Z),
            ChildOf(trolley),
        ));
    }
    for (sky, mut data) in &mut skies {
        data.0 = e.sky;
        commands.entity(sky).insert(SkyOf(e.lighting.clone()));
    }
}

/// What a thing of the map belongs to: nothing (not the map's), or the map, with the supply of the machine it rides.
fn owner(
    e: Entity,
    parents: &Query<&ChildOf>,
    roots: &Query<(), With<Lit>>,
    movers: &Query<(Has<Mover>, Has<FrontYardPart>)>,
) -> Option<Option<usize>> {
    let mut rides = None;
    for up in std::iter::once(e).chain(parents.iter_ancestors(e)) {
        match movers.get(up) {
            Ok((true, _)) => rides = Some(QUAY),
            Ok((_, true)) => rides = Some(TOWN),
            _ => {}
        }
        if roots.contains(up) {
            return Some(rides);
        }
    }
    None
}

/// Puts each of the map's lights on its supply, the dressing's data lights too.
#[allow(clippy::type_complexity)]
pub(super) fn wire_lights(
    mut commands: Commands,
    lights: Query<
        (Entity, Ref<GlobalTransform>, Option<&Name>, Option<&SpotLight>, Option<&PointLight>),
        (Without<PowerLight>, Or<(With<SpotLight>, With<PointLight>)>),
    >,
    parents: Query<&ChildOf>,
    roots: Query<(), With<Lit>>,
    movers: Query<(Has<Mover>, Has<FrontYardPart>)>,
) {
    for (e, at, name, spot, point) in &lights {
        let data = name.is_some_and(|n| n.starts_with("Data light"));
        let Some(rides) = owner(e, &parents, &roots, &movers).or(data.then_some(None)) else { continue };
        // where it hangs is worked out at the end of its first frame
        if at.is_added() {
            continue;
        }
        let full = spot.map(|s| s.intensity).or(point.map(|p| p.intensity)).unwrap_or_default();
        commands.entity(e).insert(PowerLight(Supply::at(at.translation(), rides), full));
    }
}

/// The longest a glowing mesh may be before it is cut up, and the cells it is cut into (m).
const WHOLE: f32 = 20.0;
const CELL: f32 = 12.0;

/// Finds the map's glowing meshes and gives each a dark twin of its material; one that spans the map (a chunk's lamps,
/// the rooms' lamps) is cut into cells first, so that it can go out bit by bit.
#[allow(clippy::type_complexity)]
pub(super) fn wire_glow<M: Glows>(
    mut commands: Commands,
    drawn: Query<
        (Entity, &MeshMaterial3d<M>, &Mesh3d, Ref<GlobalTransform>, &Transform, Option<&ChildOf>, Option<&Name>),
        Without<Looked>,
    >,
    parents: Query<&ChildOf>,
    roots: Query<(), With<Lit>>,
    movers: Query<(Has<Mover>, Has<FrontYardPart>)>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<M>>,
    mut twins: bevy::prelude::Local<HashMap<AssetId<M>, Handle<M>>>,
) {
    for (e, lit, mesh, at, tf, parent, name) in &drawn {
        let Some(rides) = owner(e, &parents, &roots, &movers) else { continue };
        let Some(m) = materials.get(&lit.0) else { continue };
        if !m.glows() {
            commands.entity(e).insert(Looked);
            continue;
        }
        let dark = m.dark();
        let Some(shape) = meshes.get(&mesh.0) else { continue };
        if at.is_added() {
            continue;
        }
        let dark = twins.entry(lit.0.id()).or_insert_with(|| materials.add(dark)).clone();
        let glow = |supply| PowerGlow { supply, lit: lit.0.clone(), dark: dark.clone() };
        let world = at.affine();
        let cells = cells(shape, |p| world.transform_point3(p));
        commands.entity(e).insert(Looked);
        let Some(cells) = cells else {
            let middle = middle(shape).unwrap_or_default();
            commands.entity(e).insert(glow(Supply::at(world.transform_point3(middle), rides)));
            continue;
        };
        for (piece, middle) in cells {
            let mut piece = commands.spawn((
                Name::new(format!("{} (cell)", name.map_or("glow", |n| n.as_str()))),
                Mesh3d(meshes.add(piece)),
                MeshMaterial3d(lit.0.clone()),
                *tf,
                NotShadowCaster,
                Looked,
                glow(Supply::at(middle, rides)),
            ));
            if let Some(p) = parent {
                piece.insert(ChildOf(p.parent()));
            }
        }
        commands.entity(e).insert(Visibility::Hidden);
    }
}

fn positions(m: &Mesh) -> Option<&Vec<[f32; 3]>> {
    match m.attribute(Mesh::ATTRIBUTE_POSITION)? {
        VertexAttributeValues::Float32x3(p) => Some(p),
        _ => None,
    }
}

fn middle(m: &Mesh) -> Option<Vec3> {
    let p = positions(m)?;
    let (lo, hi) = bounds(p.iter().map(|p| Vec3::from(*p)))?;
    Some((lo + hi) / 2.0)
}

fn bounds(points: impl Iterator<Item = Vec3>) -> Option<(Vec3, Vec3)> {
    points.fold(None, |b, p| Some(b.map_or((p, p), |(lo, hi): (Vec3, Vec3)| (lo.min(p), hi.max(p)))))
}

/// The mesh cut by where its triangles are (`world`: its own frame to the level's), each piece with its middle in the
/// level. `None`: small enough to go out as one, or not a plain list of triangles.
fn cells(m: &Mesh, world: impl Fn(Vec3) -> Vec3) -> Option<Vec<(Mesh, Vec3)>> {
    let at: Vec<Vec3> = positions(m)?.iter().map(|p| world(Vec3::from(*p))).collect();
    let (lo, hi) = bounds(at.iter().copied())?;
    if (hi - lo).max_element() <= WHOLE || m.primitive_topology() != PrimitiveTopology::TriangleList {
        return None;
    }
    let all: Vec<u32> = match m.indices() {
        Some(i) => i.iter().map(|i| i as u32).collect(),
        None => (0..at.len() as u32).collect(),
    };
    let mut groups: BTreeMap<(usize, i32, i32, i32), Vec<u32>> = BTreeMap::new();
    for tri in all.chunks_exact(3) {
        let c = tri.iter().map(|&i| at[i as usize]).sum::<Vec3>() / 3.0;
        let cell = (c / CELL).floor().as_ivec3();
        let district = power::district_at(Vec3::new(c.x, -c.z, c.y));
        groups.entry((district, cell.x, cell.y, cell.z)).or_default().extend(tri);
    }
    Some(groups.into_values().filter_map(|tris| piece(m, &tris).zip(centre(&at, &tris))).collect())
}

fn centre(at: &[Vec3], tris: &[u32]) -> Option<Vec3> {
    bounds(tris.iter().map(|&i| at[i as usize])).map(|(lo, hi)| (lo + hi) / 2.0)
}

/// The mesh of these triangles only, with what the materials read of its vertices.
fn piece(m: &Mesh, tris: &[u32]) -> Option<Mesh> {
    let mut seen: HashMap<u32, u32> = HashMap::new();
    let mut keep: Vec<usize> = Vec::new();
    let indices = tris
        .iter()
        .map(|&i| {
            *seen.entry(i).or_insert_with(|| {
                keep.push(i as usize);
                keep.len() as u32 - 1
            })
        })
        .collect();
    let mut out =
        Mesh::new(PrimitiveTopology::TriangleList, m.asset_usage).with_inserted_indices(Indices::U32(indices));
    for a in [
        Mesh::ATTRIBUTE_POSITION,
        Mesh::ATTRIBUTE_NORMAL,
        Mesh::ATTRIBUTE_UV_0,
        Mesh::ATTRIBUTE_TANGENT,
        Mesh::ATTRIBUTE_COLOR,
    ] {
        let v = match m.attribute(a) {
            Some(VertexAttributeValues::Float32x2(v)) => {
                VertexAttributeValues::Float32x2(keep.iter().map(|&i| v[i]).collect())
            }
            Some(VertexAttributeValues::Float32x3(v)) => {
                VertexAttributeValues::Float32x3(keep.iter().map(|&i| v[i]).collect())
            }
            Some(VertexAttributeValues::Float32x4(v)) => {
                VertexAttributeValues::Float32x4(keep.iter().map(|&i| v[i]).collect())
            }
            _ => continue,
        };
        out.insert_attribute(a, v);
    }
    Some(out)
}

/// Seconds each district has been out at the drawn moment.
fn outages(runs: &MoverRuns, tick: u32, frac: f32, hz: f32) -> [Option<f32>; 3] {
    [0, 1, 2].map(|d| power::out_for(runs, d, tick, frac, hz))
}

/// Each lamp as its district's power has it at the drawn moment.
#[allow(clippy::too_many_arguments)]
pub(super) fn burn(
    shown: Res<Shown>,
    clock: Option<Res<harbour::YardMovers>>,
    timeline: Option<Res<lightyear::prelude::LocalTimeline>>,
    fixed: Res<Time<Fixed>>,
    mut lights: Query<(&PowerLight, Option<&mut SpotLight>, Option<&mut PointLight>)>,
    mut cel: Query<(&PowerGlow<CelMaterial>, &mut MeshMaterial3d<CelMaterial>)>,
    mut standard: Query<(&PowerGlow<StandardMaterial>, &mut MeshMaterial3d<StandardMaterial>)>,
) {
    let Some(timeline) = timeline else { return };
    let hz = (1.0 / fixed.timestep().as_secs_f32().max(1e-4)).round();
    let tick = drawn_tick(clock.as_deref(), timeline.tick().0);
    let none = MoverRuns::default();
    let out = outages(runs(&shown, clock.as_deref(), &none), tick, fixed.overstep_fraction(), hz);
    for (l, spot, point) in &mut lights {
        let want = l.1 * l.0.level(&out);
        if let Some(mut s) = spot.filter(|s| s.intensity != want) {
            s.intensity = want;
        }
        if let Some(mut p) = point.filter(|p| p.intensity != want) {
            p.intensity = want;
        }
    }
    for (g, mut m) in &mut cel {
        wear(g, &mut m, &out);
    }
    for (g, mut m) in &mut standard {
        wear(g, &mut m, &out);
    }
}

fn wear<M: Material>(g: &PowerGlow<M>, m: &mut Mut<MeshMaterial3d<M>>, out: &[Option<f32>; 3]) {
    let want = if g.supply.level(out) > 0.5 { &g.lit } else { &g.dark };
    if m.0 != *want {
        m.0 = want.clone();
    }
}

pub(super) fn plugin(app: &mut App) {
    app.init_resource::<Shown>().add_systems(
        Update,
        (set_up, (wire_lights, wire_glow::<CelMaterial>, wire_glow::<StandardMaterial>), burn)
            .chain()
            .after(super::animate)
            .run_if(in_state(AppState::InGame).and_then(switchable)),
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cut(district: usize) -> [Option<f32>; 3] {
        let mut out = [None; 3];
        out[district] = Some(60.0);
        out
    }

    /// Every lamp of the evening shines down on something, and each district has some to lose.
    #[test]
    fn the_evening_lights_every_district() {
        let e = Evening::embedded();
        let mut lamps = [0; 3];
        for l in &e.lamps {
            assert!(l.at.2 > l.to.2 && l.range > l.at.2 - l.to.2, "{l:?}");
            let s = Supply::at(to_bevy(Vec3::from(l.at)), None);
            lamps[s.district] += 1;
            assert_eq!(s.level(&[None; 3]), 1.0);
            assert_eq!(s.level(&cut(s.district)), 0.0, "{l:?} stays on");
            assert_eq!(s.level(&cut((s.district + 1) % 3)), 1.0, "{l:?} hangs on another switch");
        }
        assert!(lamps.iter().all(|n| *n >= 3), "{lamps:?}");
    }

    /// A long mesh is cut into pieces that hold every triangle once and stay in one district each.
    #[test]
    fn a_long_row_of_lamps_goes_out_bit_by_bit() {
        let mut m = ArtMesh::default();
        for x in 0..30 {
            let at = Vec3::new(x as f32 * 8.0, 30.0, 5.0);
            m.cuboid(Paint::Lamp, at, at + Vec3::splat(0.4));
        }
        let (_, mesh) = m.into_meshes().remove(0);
        let count = |m: &Mesh| m.indices().unwrap().len();
        let cut = cells(&mesh, |p| p).expect("240 m is cut");
        assert!(cut.len() > 10);
        assert_eq!(cut.iter().map(|(m, _)| count(m)).sum::<usize>(), count(&mesh));
        for (piece, at) in &cut {
            let one: Vec<usize> =
                positions(piece).unwrap().iter().map(|p| power::district_at(Vec3::new(p[0], -p[2], p[1]))).collect();
            assert!(one.iter().all(|d| *d == one[0]), "a piece at {at} is on two supplies");
        }
        let mut small = ArtMesh::default();
        small.cuboid(Paint::Lamp, Vec3::ZERO, Vec3::ONE);
        assert!(cells(&small.into_meshes().remove(0).1, |p| p).is_none());
    }

    #[test]
    fn a_dark_lamp_does_not_glow() {
        let cel = HarbourArtData::embedded().cel.uniform();
        let lamp = material(Paint::Lamp, cel);
        assert!(lamp.glows() && !lamp.dark().glows());
        assert!(!material(Paint::Concrete, cel).glows());
    }
}
