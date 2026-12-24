//! The small spots round the wreck ([`vetf_map_hullfall::spots`]) as `assets/maps/hullfall/spots.py` drew them: one file,
//! a mesh for each, and the middle places (`places.py`) the same way. They keep their full shape out to [`FAR`], past which
//! the forest hides them anyway; the middle places have halls and cranes over the trees, and stay to [`FAR_BIG`].
use super::*;
use bevy::camera::visibility::VisibilityRange;
use bevy::gltf::{Gltf, GltfMesh};
use vetf_map_hullfall::spots::placed;

const SCENES: [&str; 2] = ["maps/hullfall/spots.glb", "maps/hullfall/places.glb"];
/// How far off a spot is drawn, and the metres over which it goes.
const FAR: f32 = 320.0;
const FAR_BIG: f32 = 800.0;
const FADE: f32 = 20.0;

/// The root of one file's spots, until their models are loaded and set down.
#[derive(Component)]
pub struct Waiting {
    scene: Handle<Gltf>,
    big: bool,
}

pub fn spawn(world: &mut World, root: Entity) {
    for (big, scene) in [false, true].into_iter().zip(SCENES) {
        let scene = world.resource::<AssetServer>().load(scene);
        world.spawn((
            Name::new(if big { "The middle places" } else { "The small spots" }),
            Waiting { scene, big },
            Transform::default(),
            Visibility::Inherited,
            ChildOf(root),
        ));
    }
}

pub(super) fn set_down(
    mut commands: Commands,
    server: Res<AssetServer>,
    (gltfs, meshes): (Res<Assets<Gltf>>, Res<Assets<GltfMesh>>),
    roots: Query<(Entity, &Waiting)>,
) {
    for (root, w) in &roots {
        if !server.is_loaded_with_dependencies(&w.scene) {
            continue;
        }
        let Some(gltf) = gltfs.get(&w.scene) else { continue };
        commands.entity(root).remove::<Waiting>();
        for (s, f) in placed().iter().filter(|(s, _)| s.big == w.big) {
            let name = format!("Spot_{}", s.id);
            let far = if s.big { FAR_BIG } else { FAR };
            let at = commands
                .spawn((Name::new(s.name.as_str()), frame_transform(f), Visibility::Inherited, ChildOf(root)))
                .id();
            let Some(mesh) = gltf.named_meshes.get(name.as_str()).and_then(|h| meshes.get(h)) else {
                warn!("no model for {name}");
                continue;
            };
            for p in &mesh.primitives {
                commands.spawn((
                    Mesh3d(p.mesh.clone()),
                    MeshMaterial3d(woods::standard(&server, p.material.as_ref())),
                    VisibilityRange { start_margin: 0.0..0.0, end_margin: far..far + FADE, use_aabb: false },
                    Transform::default(),
                    ChildOf(at),
                ));
            }
            parts::lamps(&mut commands, at, &s.part.lamps, None);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_spot_has_its_model() {
        let names = |file: &str| -> Vec<String> {
            let glb = std::fs::read(format!("{}/../../../../assets/{file}", env!("CARGO_MANIFEST_DIR"))).unwrap();
            let len = u32::from_le_bytes(glb[12..16].try_into().unwrap()) as usize;
            let json: serde_json::Value = serde_json::from_slice(&glb[20..20 + len]).unwrap();
            json["meshes"].as_array().unwrap().iter().map(|m| m["name"].as_str().unwrap().to_owned()).collect()
        };
        let files = SCENES.map(names);
        for (s, _) in placed() {
            let name = format!("Spot_{}", s.id);
            assert!(files[s.big as usize].contains(&name), "{name}");
        }
    }
}
