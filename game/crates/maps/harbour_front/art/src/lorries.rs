//! The port's lorries, modelled in Blender (assets/maps/harbour_front/trucks.py): a cab-over tractor whose shell takes
//! the truck's colour, and a container trailer, which also stands parked in the depot. They hang on the same moving
//! entities as the kit's ([`Mover`]), so they drive exactly where their collision does; the kit's are drawn until the
//! models are loaded.
use super::*;
use crate::harbour::BOX_COLOURS;
use crate::harbour::mesh::design_box;
use bevy::gltf::{Gltf, GltfMesh};
use vetf_map_harbour_front::layout::{FrontArt, FrontRole};

const SCENE: &str = "maps/harbour_front/trucks.glb";
/// The models the file has to hold: the cab's shell, the rest of the tractor, the trailer.
const NAMES: [&str; 3] = ["CabPaint", "Tractor", "Trailer"];

/// What a truck's part becomes once the models are in.
#[derive(Component, Debug, Clone, Copy, PartialEq)]
pub(super) enum Lorry {
    Tractor(u8),
    Trailer,
}

#[derive(Component)]
pub(super) struct Waiting(Handle<Gltf>);

/// The lorry's part one of the port's movers is, if it is one.
pub(super) fn part(mover: Mover) -> Option<Lorry> {
    match mover {
        Mover::Trailer(_) => Some(Lorry::Trailer),
        Mover::Tractor { colour, .. } => Some(Lorry::Tractor(colour)),
        _ => None,
    }
}

/// Takes the parked trailers out of the map's art: where each stands.
pub(super) fn separate(art: &mut FrontArt) -> Vec<Vec2> {
    let (parked, rest): (Vec<_>, Vec<_>) =
        std::mem::take(&mut art.pieces).into_iter().partition(|p| matches!(p.role, FrontRole::ParkedTrailer));
    art.pieces = rest;
    parked
        .iter()
        .map(|p| {
            let (a, b) = design_box(p.min, p.max);
            (a + b).truncate() / 2.0
        })
        .collect()
}

pub(super) fn spawn(
    commands: &mut Commands,
    server: &AssetServer,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<CelMaterial>,
    cel: CelUniform,
    root: Entity,
    parked: Vec<Vec2>,
) {
    for at in parked {
        let parent = commands
            .spawn((
                Name::new("Parked trailer"),
                Lorry::Trailer,
                traffic::placed(at, 0.0, 0.0),
                Visibility::default(),
                ChildOf(root),
            ))
            .id();
        for (paint, mesh) in traffic::trailer_mesh(None).into_meshes() {
            commands.spawn((
                Mesh3d(meshes.add(mesh)),
                MeshMaterial3d(materials.add(material(paint, cel))),
                ChildOf(parent),
            ));
        }
    }
    commands.entity(root).insert(Waiting(server.load(SCENE)));
}

/// Swaps the kit's lorries for the models once those and their textures are in.
pub(super) fn place(
    mut commands: Commands,
    server: Res<AssetServer>,
    gltfs: Res<Assets<Gltf>>,
    parts: Res<Assets<GltfMesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    waiting: Query<(Entity, &Waiting)>,
    lorries: Query<(Entity, &Lorry, Option<&Children>)>,
) {
    for (root, w) in &waiting {
        if !server.is_loaded_with_dependencies(&w.0) {
            continue;
        }
        let Some(gltf) = gltfs.get(&w.0) else { continue };
        let find = |name: &str| {
            let p = gltf.named_meshes.get(name).and_then(|h| parts.get(h))?.primitives.first()?;
            Some((p.mesh.clone(), boxes::standard(&server, p.material.as_ref())))
        };
        let found = NAMES.map(find);
        let [Some(shell), Some(tractor), Some(trailer)] = found else {
            commands.entity(root).remove::<Waiting>();
            warn!("{SCENE} lacks one of {NAMES:?}: the kit's lorries stay");
            continue;
        };
        let Some(white) = materials.get(&shell.1).cloned() else { continue };
        commands.entity(root).remove::<Waiting>();
        let painted: Vec<Handle<StandardMaterial>> = BOX_COLOURS
            .iter()
            .map(|&[r, g, b]| materials.add(StandardMaterial { base_color: Color::srgb_u8(r, g, b), ..white.clone() }))
            .collect();
        for (e, lorry, old) in &lorries {
            for &child in old.into_iter().flatten() {
                commands.entity(child).try_despawn();
            }
            let looks = match *lorry {
                Lorry::Trailer => vec![trailer.clone()],
                Lorry::Tractor(c) => {
                    vec![(shell.0.clone(), painted[c as usize % painted.len()].clone()), tractor.clone()]
                }
            };
            for (mesh, look) in looks {
                commands.spawn((Mesh3d(mesh), MeshMaterial3d(look), Transform::default(), ChildOf(e)));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use vetf_sim::maps::truck_route::truck;

    /// A model's bounds in its own frame (x forward, y, z up), read from the file.
    fn bounds(name: &str) -> (Vec3, Vec3) {
        let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../../../assets/maps/harbour_front/trucks.glb");
        let glb = std::fs::read(path).unwrap();
        let len = u32::from_le_bytes(glb[12..16].try_into().unwrap()) as usize;
        let json: serde_json::Value = serde_json::from_slice(&glb[20..20 + len]).unwrap();
        let mesh = json["meshes"].as_array().unwrap().iter().find(|m| m["name"] == name).expect(name);
        let a = &json["accessors"][mesh["primitives"][0]["attributes"]["POSITION"].as_u64().unwrap() as usize];
        let corner = |k: &str| {
            let v: Vec<f32> = a[k].as_array().unwrap().iter().map(|n| n.as_f64().unwrap() as f32).collect();
            Vec3::new(v[0], -v[2], v[1])
        };
        let (p, q) = (corner("min"), corner("max"));
        (p.min(q), p.max(q))
    }

    /// The models fill the boxes players bump into, stand on their wheels, and only mirrors, the underrun bar and the
    /// empty trailer's locks reach past.
    #[test]
    fn the_lorries_fill_what_they_collide_as() {
        let (lo, hi) = bounds("Trailer");
        assert!(lo.z.abs() < 0.01 && (hi.z - truck::DECK).abs() < 0.12, "{lo} {hi}");
        assert!((lo.x + truck::TRAILER_HALF).abs() < 0.15 && (hi.x - truck::TRAILER_HALF).abs() < 0.05, "{lo} {hi}");
        assert!((hi.y - truck::HALF_W).abs() < 0.05 && (lo.y + truck::HALF_W).abs() < 0.05, "{lo} {hi}");
        let (shell, rest) = (bounds("CabPaint"), bounds("Tractor"));
        let (lo, hi) = (shell.0.min(rest.0), shell.1.max(rest.1));
        assert!(lo.z.abs() < 0.01 && (hi.z - truck::CAB_H).abs() < 0.1, "{lo} {hi}");
        assert!((hi.x - truck::CAB.1).abs() < 0.05 && hi.y < truck::HALF_W + 0.3, "{lo} {hi}");
    }

    #[test]
    fn every_truck_and_parked_trailer_gets_a_model() {
        let port = port::port();
        let n = movers(port).iter().filter(|(m, _)| part(*m).is_some()).count();
        assert!(n >= 2 * port.slots, "{n}");
        let (_, mut layout) = vetf_map_harbour_front::build_art();
        assert!(!separate(&mut layout).is_empty());
        assert!(separate(&mut layout).is_empty());
    }
}
