//! The port's containers, modelled in Blender (assets/maps/harbour_front/boxes.py): one 40 ft and one 20 ft box in the
//! kit's eight colours, each with a close model and a plain one for the distance. The kit still says where each box
//! stands ([`kit::BoxSpot`]) and its own boxes are drawn until the models are loaded.
use super::*;
use bevy::camera::visibility::VisibilityRange;
use bevy::gltf::{Gltf, GltfMaterial, GltfMesh};
use kit::BoxSpot;

const SCENE: &str = "maps/harbour_front/boxes.glb";
/// Where the plain model takes over (m), and how far the two fade over each other.
const SWAP: f32 = 48.0;
const FADE: f32 = 5.0;
/// The models' lengths and names.
const MODELS: [(f32, &str); 2] = [(12.19, "40"), (6.06, "20")];

/// A box on a truck or a crane: its colour, its length and where the model goes under the moving entity.
#[derive(Component, Debug, Clone, Copy)]
pub(super) struct Carried {
    pub colour: u8,
    pub len: f32,
    pub at: Transform,
}

/// The boxes waiting for their models, and the kit's boxes standing in for them.
#[derive(Component)]
pub(super) struct Waiting {
    scene: Handle<Gltf>,
    spots: Vec<BoxSpot>,
    stand_in: Entity,
}

/// The model for a box of this length and height. Odd sizes keep the kit's box.
fn model(len: f32, wid: f32, h: f32) -> Option<&'static str> {
    if (wid - BOX_W).abs() > 0.02 || (h - BOX_H).abs() > 0.02 {
        return None;
    }
    MODELS.iter().find(|(l, _)| (l - len).abs() < 0.06).map(|m| m.1)
}

/// Where a box's model goes: on the middle of its footprint, its doors where the kit has them.
fn stand(s: &BoxSpot) -> Transform {
    let l = &s.at;
    let mid = l.p(l.len / 2.0, l.wid / 2.0, 0.0);
    let d = l.s_dir();
    Transform::from_translation(to_bevy(mid)).with_rotation(Quat::from_rotation_y(d.y.atan2(d.x)))
}

/// A file material as the standard material bevy_pbr keeps beside it, labelled "<label>/std".
pub(super) fn standard(server: &AssetServer, m: Option<&Handle<GltfMaterial>>) -> Handle<StandardMaterial> {
    let Some(path) = m.and_then(|m| m.path()) else { return default() };
    let label = format!("{}/std", path.label().unwrap_or_default());
    server.load(path.clone().with_label(label))
}

pub(super) fn spawn(
    commands: &mut Commands,
    server: &AssetServer,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<CelMaterial>,
    cel: CelUniform,
    root: Entity,
    spots: Vec<BoxSpot>,
) {
    let (spots, odd): (Vec<_>, Vec<_>) = spots.into_iter().partition(|s| model(s.at.len, s.at.wid, s.h).is_some());
    info!("harbour front containers: {} modelled, {} of odd sizes from the kit", spots.len(), odd.len());
    let stand_in =
        commands.spawn((Name::new("Kit containers"), Transform::default(), Visibility::Inherited, ChildOf(root))).id();
    for (list, parent) in [(&spots, stand_in), (&odd, root)] {
        let mut m = ArtMesh::default();
        for s in list {
            m.object(|m| kit::container(m, &s.at, s.h, s.colour, s.detail));
        }
        for (paint, mesh) in m.into_meshes() {
            commands.spawn((
                Mesh3d(meshes.add(mesh)),
                MeshMaterial3d(materials.add(material(paint, cel))),
                ChildOf(parent),
            ));
        }
    }
    commands.entity(root).insert(Waiting { scene: server.load(SCENE), spots, stand_in });
}

/// Swaps the kit's boxes for the models once those and their textures are in.
pub(super) fn place(
    mut commands: Commands,
    server: Res<AssetServer>,
    gltfs: Res<Assets<Gltf>>,
    parts: Res<Assets<GltfMesh>>,
    waiting: Query<(Entity, &Waiting)>,
    carried: Query<(Entity, &Carried, Option<&Children>)>,
) {
    for (root, w) in &waiting {
        if !server.is_loaded_with_dependencies(&w.scene) {
            continue;
        }
        let Some(gltf) = gltfs.get(&w.scene) else { continue };
        let find = |kind: &str, tag: &str, colour: u8| {
            let name = format!("{kind}{tag}_{}", colour % 8);
            let found = gltf.named_meshes.get(name.as_str()).and_then(|h| parts.get(h));
            if found.is_none() {
                warn!("{SCENE} has no {name}");
            }
            found
        };
        commands.entity(root).remove::<Waiting>();
        // every model has to be there, or the kit's boxes stay
        if (0..8).any(|c| MODELS.iter().any(|m| find("Near", m.1, c).is_none() || find("Far", m.1, c).is_none())) {
            continue;
        }
        let dress = |commands: &mut Commands, parent: Entity, at: Transform, tag: &str, colour: u8, detail: Detail| {
            for kind in ["Near", "Far"] {
                if kind == "Near" && detail == Detail::Far {
                    continue;
                }
                let Some(mesh) = find(kind, tag, colour) else { continue };
                for p in &mesh.primitives {
                    let mut e = commands.spawn((
                        Mesh3d(p.mesh.clone()),
                        MeshMaterial3d(standard(&server, p.material.as_ref())),
                        at,
                        ChildOf(parent),
                    ));
                    if detail != Detail::Far {
                        e.insert(if kind == "Near" {
                            VisibilityRange { start_margin: 0.0..0.0, end_margin: SWAP..SWAP + FADE, use_aabb: false }
                        } else {
                            VisibilityRange {
                                start_margin: SWAP..SWAP + FADE,
                                end_margin: 1.0e5..1.0e5,
                                use_aabb: false,
                            }
                        });
                    }
                }
            }
        };
        for s in &w.spots {
            if let Some(tag) = model(s.at.len, s.at.wid, s.h) {
                dress(&mut commands, root, stand(s), tag, s.colour, s.detail);
            }
        }
        for (e, c, old) in &carried {
            if model(c.len, BOX_W, BOX_H).is_some() {
                for &child in old.into_iter().flatten() {
                    commands.entity(child).try_despawn();
                }
            }
            if let Some(tag) = model(c.len, BOX_W, BOX_H) {
                dress(&mut commands, e, c.at, tag, c.colour, Detail::Near);
            }
        }
        commands.entity(w.stand_in).try_despawn();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_kit_box_gets_a_model_in_its_own_footprint() {
        let (_, layout) = vetf_map_harbour_front::build_art();
        let (art, spots) = meshes_and_boxes(&layout, true);
        assert!(spots.len() > 200, "{}", spots.len());
        // leaving the boxes out takes exactly their own triangles away: none is drawn twice, none is lost
        let count = |a: &FrontMeshes| a.chunks.values().chain([&a.far]).map(ArtMesh::triangles).sum::<usize>();
        let mut boxes = ArtMesh::default();
        spots.iter().for_each(|s| kit::container(&mut boxes, &s.at, s.h, s.colour, s.detail));
        assert_eq!(count(&meshes_and_boxes(&layout, false).0), count(&art) + boxes.triangles());
        for s in &spots {
            let Some(_) = model(s.at.len, s.at.wid, s.h) else { continue };
            let tf = stand(s);
            // the model's corners land on the footprint's, its doors at the kit's door end
            let (l, w) = (s.at.len / 2.0, s.at.wid / 2.0);
            let door = tf.transform_point(Vec3::new(l, 0.0, 0.0));
            assert!(door.abs_diff_eq(to_bevy(s.at.p(s.at.len, w, 0.0)), 0.01), "{s:?}");
            let side = tf.transform_point(Vec3::new(0.0, 0.0, w));
            let want = [s.at.p(l, 0.0, 0.0), s.at.p(l, s.at.wid, 0.0)].map(to_bevy);
            assert!(want.iter().any(|p| side.abs_diff_eq(*p, 0.01)), "{s:?}");
        }
        let modelled = spots.iter().filter(|s| model(s.at.len, s.at.wid, s.h).is_some()).count();
        assert!(modelled * 20 > spots.len() * 19, "{modelled} of {}", spots.len());
    }

    #[test]
    fn the_box_models_are_all_in_the_file() {
        let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../../../assets/maps/harbour_front/boxes.glb");
        let glb = std::fs::read(path).unwrap();
        let len = u32::from_le_bytes(glb[12..16].try_into().unwrap()) as usize;
        let json: serde_json::Value = serde_json::from_slice(&glb[20..20 + len]).unwrap();
        let names: Vec<&str> = json["meshes"].as_array().unwrap().iter().filter_map(|m| m["name"].as_str()).collect();
        for (_, tag) in MODELS {
            for c in 0..8 {
                for kind in ["Near", "Far"] {
                    let name = format!("{kind}{tag}_{c}");
                    assert!(names.contains(&name.as_str()), "{name} is not in boxes.glb");
                }
            }
        }
    }
}
