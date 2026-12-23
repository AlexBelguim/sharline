//! HARBOUR FRONT's art (design/maps/harbour_front/LAYOUT.md), in Harbour Yard's ink-and-cel kit: the yard through its
//! own kit, the new sectors (street, depots, block, apron, ship) through [`pieces`], the port beyond through
//! [`scenery`] (a copy of Harbour Yard's surroundings with the play space taken out), and the working port's moving
//! parts (trucks, the block gantries, the quay cranes' spreaders and boxes) posed from the match tick like their
//! collision (`vetf_map_harbour_front::port`).
//!
//! The site is split into `CHUNK` m squares (one mesh per paint per square), so the view culls what it cannot see.

// The game's modules under the paths this map's art was written with (it was `val_etf::new_maps::harbour_front`; the kit
// and these types are `vetf_art`'s now, which the game re-exports where they were).
#[allow(unused_imports)]
use vetf_art::{capture, config, harbour, lighting, render};

mod berth;
mod boxes;
pub mod fittings;
mod furniture;
pub mod gantry;
mod lorries;
mod outdoors;
pub mod pieces;
pub mod power;
pub mod scenery;
mod ship;
mod steelwork;
mod surfaces;
#[cfg(test)]
mod tests;
mod transfer;
pub mod works;

use crate::config::CurrentLevel;
use crate::harbour::cranes;
use crate::harbour::kit::{self, Detail, Local};
use crate::harbour::mesh::{ArtMesh, to_bevy};
use crate::harbour::sky::SkyMaterial;
use crate::harbour::water::WaterMaterial;
use crate::harbour::{CelMaterial, CelUniform, HarbourArtData, Paint, material, traffic};
use bevy::light::NotShadowCaster;
use bevy::prelude::*;
use std::collections::{BTreeMap, HashMap};
use vetf_art::AppState;
use vetf_map_harbour_front::port::{self, BOX_H, BOX_L, BOX_W, Port, PortRole, Shape};
use vetf_sim::maps::harbour_yard::crane;

pub use vetf_map_harbour_front::MAP_ID;

/// The site's chunks' size (m).
pub const CHUNK: f32 = 64.0;

pub struct Art;

impl Plugin for Art {
    fn build(&self, app: &mut App) {
        // the cel, water and sky materials' plugins are Harbour Yard's (HarbourPlugin), as is the yard crane's
        // animation (it moves every `YardPart`)
        app.init_resource::<surfaces::ModelPictures>();
        power::plugin(app);
        app.add_systems(OnEnter(AppState::InGame), spawn).add_systems(
            Update,
            (
                animate,
                boxes::place,
                furniture::place,
                outdoors::place,
                steelwork::place,
                lorries::place,
                (surfaces::load, surfaces::finish, surfaces::dress).chain(),
                surfaces::level_models,
            )
                .run_if(in_state(AppState::InGame)),
        );
    }
}

/// The name of the entity all of the map's art hangs under.
const ROOT: &str = "Harbour Front art";

/// Whether this map draws its own art (then its collision brushes are not drawn as boxes).
pub fn draws_own_art(name: &str) -> bool {
    name == MAP_ID
}

// ---------------------------------------------------------------------------------------------- building

/// The finished static art: the site by chunk and the port beyond.
pub struct FrontMeshes {
    pub chunks: BTreeMap<(i32, i32), ArtMesh>,
    pub far: ArtMesh,
}

impl FrontMeshes {
    /// The whole site in one mesh (the tests and the preview).
    pub fn site(&self) -> ArtMesh {
        let mut all = ArtMesh::default();
        for c in self.chunks.values() {
            all.append(c);
        }
        all
    }
}

/// The chunk a design point lies in.
pub fn chunk_of(x: f32, y: f32) -> (i32, i32) {
    ((x / CHUNK).floor() as i32, (y / CHUNK).floor() as i32)
}

/// Builds the whole map's static art (pure: the tests run it).
pub fn build_art() -> FrontMeshes {
    let (_, art) = vetf_map_harbour_front::build_art();
    static_meshes(&art)
}

fn static_meshes(art: &vetf_map_harbour_front::layout::FrontArt) -> FrontMeshes {
    let (mut m, ..) = meshes_and_boxes(art, false);
    let mut stand_ins = quay_cranes();
    ship::fixed(&mut stand_ins);
    for (key, chunk) in split(stand_ins) {
        m.chunks.entry(key).or_default().append(&chunk);
    }
    m
}

/// The kit's quay cranes, which stand in for the modelled ones (steelwork.rs). They cast shadows on the apron and the
/// ship, unlike the distant port.
fn quay_cranes() -> ArtMesh {
    let mut m = ArtMesh::default();
    for x in vetf_map_harbour_front::layout::STS_X {
        scenery::sts_crane(&mut m, x);
    }
    m
}

/// The static art. With `apart`, the containers are left out of it and listed instead.
fn meshes_and_boxes(
    art: &vetf_map_harbour_front::layout::FrontArt,
    apart: bool,
) -> (FrontMeshes, Vec<kit::BoxSpot>, Vec<outdoors::Stand>) {
    gather(art, apart, apart)
}

/// The static art, without the containers and without the outdoor models' things if those are wanted `apart`.
fn gather(
    art: &vetf_map_harbour_front::layout::FrontArt,
    boxes: bool,
    stands: bool,
) -> (FrontMeshes, Vec<kit::BoxSpot>, Vec<outdoors::Stand>) {
    let blank = || ArtMesh { boxes: boxes.then(Vec::new), stands: stands.then(Vec::new), ..default() };
    let mut site = blank();
    pieces::build(art, &mut site);
    let mut far = blank();
    scenery::build(&mut far);
    let mut spots = site.boxes.take().unwrap_or_default();
    spots.extend(far.boxes.take().unwrap_or_default());
    let mut stands = site.stands.take().unwrap_or_default();
    stands.extend(far.stands.take().unwrap_or_default());
    (FrontMeshes { chunks: split(site), far }, spots, stands)
}

/// Cuts a mesh into chunks by each triangle's middle.
fn split(m: ArtMesh) -> BTreeMap<(i32, i32), ArtMesh> {
    let mut out: BTreeMap<(i32, i32), ArtMesh> = BTreeMap::new();
    for (paint, part) in m.parts {
        let mut maps: HashMap<(i32, i32), HashMap<u32, u32>> = HashMap::new();
        for tri in part.indices.chunks_exact(3) {
            let c = tri.iter().fold(Vec3::ZERO, |a, &i| a + Vec3::from_array(part.positions[i as usize])) / 3.0;
            // the vertices are in Bevy's frame: design y is -z
            let key = chunk_of(c.x, -c.z);
            let dst = out.entry(key).or_default().parts.entry(paint).or_default();
            let map = maps.entry(key).or_default();
            for &i in tri {
                let j = *map.entry(i).or_insert_with(|| dst.take_vertex(&part, i as usize));
                dst.indices.push(j);
            }
        }
    }
    out
}

// ---------------------------------------------------------------------------------------------- the moving parts

/// A part of the yard crane (`cranes::yard_parts`) here: it runs the crane's loop without trucks (`crane::classic`),
/// as its collision does, so Harbour Yard's own animation (`cranes::YardPart`) leaves it alone.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct FrontYardPart(pub usize);

/// One of the working port's moving parts.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mover {
    /// A truck slot's trailer.
    Trailer(usize),
    /// A truck slot's tractor in one cab colour (shown while that slot's truck has it).
    Tractor { slot: usize, colour: u8 },
    /// A box piece (`port::pieces` index) in one colour, shown while it holds a box of that colour.
    Box { piece: usize, colour: u8 },
    /// A crane piece that only moves (`port::pieces` index), its mesh built where it stands at the loop's start.
    Rigid(usize),
    /// A crane's hoist ropes ([`port::Crane::ALL`] index), scaled to length.
    Ropes(usize),
    /// A quay crane's trolley on its boom.
    StsTrolley(usize),
}

/// The design-frame middle of a box piece's bottom, its heading and whether it is there.
fn box_place(s: &Shape) -> Option<(Vec2, f32, f32)> {
    match *s {
        Shape::Aabb(a, b) => {
            let yaw = if b.x - a.x < b.y - a.y { std::f32::consts::FRAC_PI_2 } else { 0.0 };
            Some((Vec2::new(a.x + b.x, a.y + b.y) / 2.0, yaw, a.z))
        }
        Shape::Oriented { mid, yaw, z0, .. } => Some((mid, yaw, z0)),
        Shape::Parked => None,
    }
}

/// A 40 ft box about the middle of its bottom, along x.
pub fn box_mesh(colour: u8) -> ArtMesh {
    let mut m = ArtMesh::default();
    let l =
        Local::of(Vec3::new(-BOX_L / 2.0, -BOX_W / 2.0, 0.0), Vec3::new(BOX_L / 2.0, BOX_W / 2.0, BOX_H), Some(true));
    kit::container(&mut m, &l, BOX_H, colour, Detail::Near);
    m
}

/// A crane piece's art in its own box (design frame): the block gantries' parts are [`gantry`]'s; the quay cranes hang
/// the kit's spreader. `i` is the piece's index and `drive` the gantry's middle (y) where the box was taken.
pub fn rigid_mesh(role: PortRole, i: usize, a: Vec3, b: Vec3, drive: f32) -> ArtMesh {
    let mut m = ArtMesh::default();
    gantry::part(&mut m, role, i, a, b, drive);
    m
}

/// Hoist ropes one metre long downward from the origin (scaled to length), `half` apart each way.
fn ropes_mesh(half: Vec2) -> ArtMesh {
    let mut m = ArtMesh::default();
    for (x, y) in [(-half.x, -half.y), (half.x, -half.y), (-half.x, half.y), (half.x, half.y)] {
        m.cuboid(Paint::SteelDark, Vec3::new(x - 0.04, y - 0.04, -1.0), Vec3::new(x + 0.04, y + 0.04, 0.0));
    }
    m
}

/// A quay crane's trolley on its boom girders: frame, wheels, machinery house; origin the middle of the girders' top.
fn sts_trolley_mesh() -> ArtMesh {
    let mut m = ArtMesh::default();
    m.cuboid(Paint::StsBlue, Vec3::new(-4.6, -2.2, 0.15), Vec3::new(4.6, 2.2, 1.2));
    for x in [-4.0, 4.0] {
        for y in [-1.5, 1.5] {
            m.prism(Paint::Steel, Vec3::new(x - 0.35, y, 0.2), Vec3::new(x + 0.35, y, 0.2), 0.2, 8);
        }
    }
    m.cuboid(Paint::CabWhite, Vec3::new(-2.2, -1.7, 1.2), Vec3::new(2.2, 1.7, 2.5));
    m.cuboid(Paint::SteelDark, Vec3::new(-2.3, -1.8, 2.5), Vec3::new(2.3, 1.8, 2.65));
    // the driver's cab beside the east girder, on arms out from the frame
    for y in [-1.1, 0.9] {
        m.cuboid(Paint::StsBlue, Vec3::new(4.6, y, 0.3), Vec3::new(6.9, y + 0.2, 0.6));
        for x in [5.1, 6.7] {
            m.cuboid(Paint::Steel, Vec3::new(x, y, -1.0), Vec3::new(x + 0.2, y + 0.2, 0.3));
        }
    }
    m.cuboid(Paint::CabWhite, Vec3::new(4.9, -1.4, -3.4), Vec3::new(7.1, 1.4, -0.9));
    m.cuboid(Paint::Glass, Vec3::new(5.1, -1.46, -2.8), Vec3::new(6.9, 1.46, -1.6));
    // The operator needs a view down either side of the suspended load.
    for x in [4.87, 7.08] {
        m.cuboid(Paint::Glass, Vec3::new(x, -1.16, -2.84), Vec3::new(x + 0.05, 1.16, -1.58));
        for y in [-0.62, 0.60] {
            m.cuboid(Paint::SteelDark, Vec3::new(x - 0.012, y, -2.89), Vec3::new(x + 0.063, y + 0.045, -1.52));
        }
    }
    for y in [-1.17, 1.17] {
        m.cuboid(Paint::Lamp, Vec3::new(5.18, y - 0.09, -3.49), Vec3::new(6.82, y + 0.09, -3.39));
    }
    // the sheaves the ropes come off, between the girders
    for x in [-2.4, 2.4] {
        m.cuboid(Paint::SteelDark, Vec3::new(x - 0.3, -0.9, -0.25), Vec3::new(x + 0.3, 0.9, 0.16));
        for y in [-0.6, 0.6] {
            m.prism(Paint::CraneYellow, Vec3::new(x - 0.21, y, -0.22), Vec3::new(x + 0.21, y, -0.22), 0.24, 10);
            m.prism(Paint::Steel, Vec3::new(x - 0.26, y, -0.22), Vec3::new(x + 0.26, y, -0.22), 0.072, 8);
        }
    }
    m
}

/// Where each mover goes at master time `t`: its transform and whether it shows.
pub fn place(port: &Port, t: f32, movers: &[Mover]) -> Vec<(Transform, bool)> {
    let pose = port.pose(t);
    let now = port::pieces(port, &pose);
    let rest = port::pieces(port, &port.pose(0.0));
    let hidden = (Transform::default(), false);
    movers
        .iter()
        .map(|m| match *m {
            Mover::Trailer(slot) => match &pose.trucks[slot] {
                Some((_, tp, _)) => (traffic::placed(tp.trailer.0, tp.trailer.1, 0.0), true),
                None => hidden,
            },
            Mover::Tractor { slot, colour } => match &pose.trucks[slot] {
                Some((i, tp, _)) if port.placed[*i].colour == colour => {
                    (traffic::placed(tp.tractor.0, tp.tractor.1, 0.0), true)
                }
                _ => hidden,
            },
            Mover::Box { piece, colour } => {
                let held = box_colour(port, &pose, piece);
                match (held, box_place(&now[piece].1)) {
                    (Some(c), Some((p, yaw, z))) if c == colour => (traffic::placed(p, yaw, z), true),
                    _ => hidden,
                }
            }
            Mover::Rigid(piece) => match (now[piece].1.mid(), rest[piece].1.mid()) {
                (Some(n), Some(r)) => (Transform::from_translation(to_bevy(n - r)), true),
                _ => hidden,
            },
            Mover::Ropes(c) => {
                let cp = pose.cranes[c];
                let top_of_spreader = cp.hoist + port::gantry::SPREADER_H;
                let (at, top) = match c {
                    0 | 1 => (Vec2::new(cp.trolley, cp.drive), port::gantry::BEAMS.0),
                    // from the sheaves under the trolley, between the boom's girders
                    _ => (Vec2::new(port.data.sts_sites[c - 2].cx, cp.trolley), scenery::STS_BOOM.1),
                };
                let len = (top - top_of_spreader).max(0.05);
                let tf = Transform::from_translation(to_bevy(Vec3::new(at.x, at.y, top)))
                    .with_scale(Vec3::new(1.0, len, 1.0));
                (tf, true)
            }
            Mover::StsTrolley(s) => {
                let cp = pose.cranes[2 + s];
                let cx = port.data.sts_sites[s].cx;
                (Transform::from_translation(to_bevy(Vec3::new(cx, cp.trolley, scenery::STS_BOOM.1))), true)
            }
        })
        .collect()
}

/// The colour of the box piece `piece` holds, if any.
fn box_colour(port: &Port, pose: &port::PortPose, piece: usize) -> Option<u8> {
    let truck_pieces = port.slots * port::TRUCK_PIECES;
    if piece < truck_pieces {
        return pose.trucks[piece / port::TRUCK_PIECES].as_ref().and_then(|t| t.2);
    }
    // the crane's pieces: hung box then spot box at the end of each crane's run
    let (crane, k) = if piece < truck_pieces + 2 * port::GANTRY_PIECES {
        let i = piece - truck_pieces;
        (i / port::GANTRY_PIECES, port::GANTRY_PIECES - 1 - i % port::GANTRY_PIECES)
    } else {
        let i = piece - truck_pieces - 2 * port::GANTRY_PIECES;
        (2 + i / port::STS_PIECES, port::STS_PIECES - 1 - i % port::STS_PIECES)
    };
    let c = pose.cranes[crane];
    match k {
        0 => c.spot,
        1 => c.carry,
        _ => None,
    }
}

/// Every mover, with its mesh.
pub fn movers(port: &Port) -> Vec<(Mover, ArtMesh)> {
    let mut v = Vec::new();
    let colours = 0..8u8;
    for slot in 0..port.slots {
        v.push((Mover::Trailer(slot), traffic::trailer_mesh(None)));
        let used: Vec<u8> = port.placed.iter().filter(|p| p.slot == slot).map(|p| p.colour).collect();
        for colour in colours.clone().filter(|c| used.contains(c)) {
            v.push((Mover::Tractor { slot, colour }, traffic::tractor_mesh(colour)));
        }
    }
    let pose = port.pose(0.0);
    let rest = port::pieces(port, &pose);
    for (i, (role, shape, _)) in rest.iter().enumerate() {
        match role {
            PortRole::TruckBox | PortRole::HungBox | PortRole::SpotBox => {
                for colour in colours.clone() {
                    v.push((Mover::Box { piece: i, colour }, box_mesh(colour)));
                }
            }
            PortRole::Trailer | PortRole::Cab => {}
            _ => {
                if let Shape::Aabb(a, b) = *shape {
                    let g = (i - port.slots * port::TRUCK_PIECES) / port::GANTRY_PIECES;
                    v.push((Mover::Rigid(i), rigid_mesh(*role, i, a, b, pose.cranes[g.min(1)].drive)));
                }
            }
        }
    }
    for c in 0..4 {
        let half = if c < 2 { Vec2::new(0.6, 2.4) } else { Vec2::new(2.4, 0.6) };
        v.push((Mover::Ropes(c), ropes_mesh(half)));
    }
    for s in 0..2 {
        v.push((Mover::StsTrolley(s), sts_trolley_mesh()));
    }
    v
}

// ---------------------------------------------------------------------------------------------- spawning

/// The rooms' linings, ceilings, lamps and signs (`assets/maps/harbour_front/rooms.py`).
const ROOMS: &str = "maps/harbour_front/rooms.glb";

fn spawn(
    mut commands: Commands,
    level: Res<CurrentLevel>,
    server: Res<AssetServer>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<CelMaterial>>,
    (mut water_materials, mut sky_materials): (ResMut<Assets<WaterMaterial>>, ResMut<Assets<SkyMaterial>>),
) {
    if !draws_own_art(&level.name) {
        return;
    }
    let data = HarbourArtData::load();
    let cel = data.cel.uniform();
    let (_, mut layout) = vetf_map_harbour_front::build_art();
    let berth_kit = berth::separate(&mut layout.yard);
    let sampling_room = transfer::separate(&mut layout);
    let ship_kit = ship::separate(&mut layout);
    let parked = lorries::separate(&mut layout);
    let towers = steelwork::separate(&mut layout);
    let furniture = furniture::separate(&mut layout);
    let outside = outdoors::separate(&mut layout);
    let has_sampling_room = sampling_room.is_some();
    let (art, spots, stands) = meshes_and_boxes(&layout, true);
    info!(
        "harbour front art: {} triangles in {} chunks, {} beyond",
        art.chunks.values().map(ArtMesh::triangles).sum::<usize>(),
        art.chunks.len(),
        art.far.triangles()
    );
    let root = commands
        .spawn((
            Name::new(ROOT),
            Transform::default(),
            Visibility::default(),
            DespawnOnExit(AppState::InGame),
        ))
        .id();
    if let Some(kit) = berth_kit {
        berth::spawn(&mut commands, &server, &mut meshes, &mut materials, cel, root, kit, berth::SCENE);
        berth::reflections(&mut commands, &server, root);
    }
    if let Some(kit) = sampling_room {
        berth::spawn(&mut commands, &server, &mut meshes, &mut materials, cel, root, kit, transfer::SCENE);
    }
    berth::spawn(&mut commands, &server, &mut meshes, &mut materials, cel, root, ship_kit, ship::SCENE);
    let mut mats: HashMap<Paint, Handle<CelMaterial>> = HashMap::new();
    let mut water = crate::harbour::water::material(&data.water, cel);
    // The sea is one large blended mesh. Its centre can sort in front of the
    // spindle at the quay. Draw water before local translucent glass.
    water.base.depth_bias = -512.0;
    let sea = water_materials.add(water);
    let mut groups: Vec<(String, ArtMesh, bool)> =
        art.chunks.into_iter().map(|((x, y), m)| (format!("chunk {x},{y}"), m, true)).collect();
    groups.push(("beyond".into(), art.far, false));
    for (name, mut group, shadows) in groups {
        surfaces::spawn(&mut commands, &mut meshes, &mut materials, &mut mats, cel, root, &name, &mut group, shadows);
        for (paint, mesh) in group.into_meshes() {
            let mesh = meshes.add(mesh);
            if paint == Paint::Water {
                commands.spawn((
                    Name::new(format!("{name}: sea")),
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
                Name::new(format!("{name}: {paint:?}")),
                Mesh3d(mesh),
                MeshMaterial3d(m),
                Transform::default(),
                ChildOf(root),
            ));
            if !shadows
                || matches!(paint, Paint::Skylight | Paint::GlassClear | Paint::GlassGlint)
                || paint.emissive() != LinearRgba::BLACK
            {
                e.insert(NotShadowCaster);
            }
        }
    }
    let lamps = data.shed_lamps;
    for p in pieces::ship_lamps() {
        commands.spawn((
            Name::new("Ship work light"),
            SpotLight {
                color: if (12.0..18.0).contains(&p.z) {
                    Color::linear_rgb(1.0, 0.81, 0.60)
                } else {
                    Color::linear_rgb(0.82, 0.94, 1.0)
                },
                intensity: lamps.lumens() * 1.5,
                range: if p.z < 12.0 { 7.5 } else { 6.0 },
                inner_angle: 36.0_f32.to_radians(),
                outer_angle: 72.0_f32.to_radians(),
                shadow_maps_enabled: false,
                ..default()
            },
            Transform::from_translation(to_bevy(p)).looking_to(Vec3::NEG_Y, Vec3::Z),
            ChildOf(root),
        ));
    }
    for (p, glow) in works::room_lamps() {
        if has_sampling_room && transfer::has_data_light(p) {
            continue;
        }
        let (color, share) = match glow {
            works::Glow::Warm => (Color::linear_rgb(1.0, 0.86, 0.66), 2.1),
            works::Glow::Cold => (Color::linear_rgb(0.78, 0.92, 1.0), 1.8),
            works::Glow::Red => (Color::linear_rgb(1.0, 0.25, 0.16), 0.7),
        };
        commands.spawn((
            Name::new("Room light"),
            SpotLight {
                color,
                intensity: lamps.lumens() * share,
                range: if p.z > 12.7 { 4.1 } else { 8.5 },
                inner_angle: 44.0_f32.to_radians(),
                outer_angle: 78.0_f32.to_radians(),
                shadow_maps_enabled: false,
                ..default()
            },
            Transform::from_translation(to_bevy(p)).looking_to(Vec3::NEG_Y, Vec3::Z),
            ChildOf(root),
        ));
    }
    let (r, g, b) = lamps.color;
    for at in kit::shed_lamp_spots().into_iter().chain(pieces::depot_lamps()) {
        commands.spawn((
            Name::new("Harbour work light"),
            SpotLight {
                color: Color::linear_rgb(r, g, b),
                intensity: lamps.lumens() * 3.2,
                range: lamps.range_m,
                inner_angle: 36.0_f32.to_radians(),
                outer_angle: 68.0_f32.to_radians(),
                shadow_maps_enabled: false,
                ..default()
            },
            Transform::from_translation(to_bevy(at)).looking_to(Vec3::NEG_Y, Vec3::Z),
            ChildOf(root),
        ));
    }
    boxes::spawn(&mut commands, &server, &mut meshes, &mut materials, cel, root, spots);
    commands.spawn((
        Name::new(ROOMS),
        WorldAssetRoot(server.load(GltfAssetLabel::Scene(0).from_asset(ROOMS))),
        Transform::default(),
        Visibility::Inherited,
        ChildOf(root),
    ));
    furniture::spawn(&mut commands, &server, &mut meshes, &mut materials, cel, root, furniture);
    outdoors::spawn(&mut commands, &server, root, outside, stands);
    steelwork::spawn(&mut commands, &server, &mut meshes, &mut materials, cel, root, towers);
    lorries::spawn(&mut commands, &server, &mut meshes, &mut materials, cel, root, parked);
    crate::harbour::sky::spawn(&mut commands, &mut meshes, &mut sky_materials, &data.sky, root);
    spawn_movers(&mut commands, &mut meshes, &mut materials, &mut mats, cel, root);
}

/// The yard crane's parts (Harbour Yard's plugin moves them) and the working port's, one entity per mover with a
/// mesh per paint under it (meshes shared between movers that look the same).
fn spawn_movers(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<CelMaterial>,
    mats: &mut HashMap<Paint, Handle<CelMaterial>>,
    cel: CelUniform,
    root: Entity,
) {
    let mut mesh_of = |commands: &mut Commands,
                       art: ArtMesh,
                       parent: Entity,
                       cache: Option<String>,
                       made: &mut HashMap<String, Vec<(Paint, Handle<Mesh>)>>| {
        let list = match cache.as_ref().and_then(|k| made.get(k)) {
            Some(l) => l.clone(),
            None => {
                let l: Vec<(Paint, Handle<Mesh>)> =
                    art.into_meshes().into_iter().map(|(p, m)| (p, meshes.add(m))).collect();
                if let Some(k) = cache {
                    made.insert(k, l.clone());
                }
                l
            }
        };
        for (paint, mesh) in list {
            let m = mats.entry(paint).or_insert_with(|| materials.add(material(paint, cel))).clone();
            let mut e = commands.spawn((Mesh3d(mesh), MeshMaterial3d(m), ChildOf(parent)));
            if paint.emissive() != LinearRgba::BLACK || matches!(paint, Paint::Glass | Paint::GlassClear) {
                e.insert(NotShadowCaster);
            }
        }
    };
    let mut made: HashMap<String, Vec<(Paint, Handle<Mesh>)>> = HashMap::new();
    let rest = crane::classic().pose(0.0);
    for part in cranes::yard_parts() {
        let parent = commands
            .spawn((
                Name::new(format!("Yard crane part {part}")),
                FrontYardPart(part),
                cranes::yard_place(part, &rest),
                Visibility::default(),
                ChildOf(root),
            ))
            .id();
        steelwork::mark_yard(commands, parent, part);
        mesh_of(commands, cranes::yard_part_mesh(part), parent, None, &mut made);
    }
    let port = port::port();
    let list = movers(port);
    let ms: Vec<Mover> = list.iter().map(|(m, _)| *m).collect();
    let places = place(port, 0.0, &ms);
    for ((mover, art), (tf, shown)) in list.into_iter().zip(places) {
        let vis = if shown { Visibility::Inherited } else { Visibility::Hidden };
        let parent = commands.spawn((Name::new(format!("{mover:?}")), mover, tf, vis, ChildOf(root))).id();
        if let Mover::Box { colour, .. } = mover {
            commands.entity(parent).insert(boxes::Carried { colour, len: BOX_L, at: Transform::default() });
        }
        if let Some(lorry) = lorries::part(mover) {
            commands.entity(parent).insert(lorry);
        }
        if let Some(swap) = steelwork::swap(port, mover) {
            commands.entity(parent).insert(swap);
        }
        let key = match mover {
            Mover::Trailer(_) => Some("trailer".to_string()),
            Mover::Tractor { colour, .. } => Some(format!("tractor {colour}")),
            Mover::Box { colour, .. } => Some(format!("box {colour}")),
            Mover::Ropes(c) => Some(format!("ropes {}", c / 2)),
            Mover::StsTrolley(_) => Some("sts trolley".to_string()),
            Mover::Rigid(_) => None,
        };
        mesh_of(commands, art, parent, key, &mut made);
    }
}

/// The tick the movers are drawn at: the match's raid tick, as their collision (`shared::pose_scripted_movers` poses it
/// from the match clock, not from the network's tick, which is ahead by however long the lobby stood open).
pub fn drawn_tick(clock: Option<&harbour::YardMovers>, tick: u32) -> u32 {
    clock.map_or(tick, |c| c.raid_tick(tick))
}

/// Moves the working port to where the match's tick has it (and its collision): the current tick plus the time since
/// it, at the simulation's rate.
pub fn animate(
    level: Option<Res<CurrentLevel>>,
    timeline: Option<Res<lightyear::prelude::LocalTimeline>>,
    fixed: Res<Time<Fixed>>,
    clock: Option<Res<harbour::YardMovers>>,
    shown: Res<power::Shown>,
    mut q: Query<(&Mover, &mut Transform, &mut Visibility)>,
    mut yard: Query<(&FrontYardPart, &mut Transform), Without<Mover>>,
) {
    let (Some(level), Some(timeline)) = (level, timeline) else { return };
    if !draws_own_art(&level.name) {
        return;
    }
    let hz = (1.0 / fixed.timestep().as_secs_f32().max(1e-4)).round();
    let (tick, frac) = (drawn_tick(clock.as_deref(), timeline.tick().0), fixed.overstep_fraction());
    let classic = crane::classic();
    let none = vetf_sim::movers::MoverRuns::default();
    let runs = power::runs(&shown, clock.as_deref(), &none);
    let pose = classic.pose(vetf_map_harbour_front::power::yard_secs(runs, tick, frac, hz));
    for (p, mut tf) in &mut yard {
        let want = cranes::yard_place(p.0, &pose);
        if *tf != want {
            *tf = want;
        }
    }
    let port = port::port();
    let t = vetf_map_harbour_front::power::port_secs(runs, tick, frac, hz);
    let ms: Vec<Mover> = q.iter().map(|(m, _, _)| *m).collect();
    let places = place(port, t, &ms);
    for ((_, mut tf, mut vis), (want, shown)) in q.iter_mut().zip(places) {
        if *tf != want {
            *tf = want;
        }
        let v = if shown { Visibility::Inherited } else { Visibility::Hidden };
        if *vis != v {
            *vis = v;
        }
    }
}
