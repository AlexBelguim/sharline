//! The port's fittings as models: `assets/maps/harbour_front/fittings.py` models each kind once, in the box it collides
//! as, and this sets one down wherever the layout has that kind. The kit's fittings ([`super::fittings`]) stand in
//! until the models and their textures are in, and stay for a kind the file does not hold.
//!
//! A fitting's drawers and doors are entities of their own under it (`Desk_Drawer1`, `Lockers_Door3`), standing on
//! their slide or hinge, so that they can be moved later.
use super::*;
use crate::harbour::mesh::{hash01, to_design};
use bevy::camera::visibility::VisibilityRange;
use bevy::gltf::{Gltf, GltfMesh, GltfNode};
use std::f32::consts::FRAC_PI_2;
use vetf_map_harbour_front::layout::{Fit, FrontArt, FrontRole};

pub(super) const SCENE: &str = "maps/harbour_front/fittings.glb";

/// How far off a fitting is still drawn, and over how many metres it fades.
const SEEN: f32 = 85.0;
const FADE: f32 = 8.0;

/// A fitting to be set down.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Spot {
    pub fit: Fit,
    turn: u8,
    /// Its box, design frame.
    a: Vec3,
    b: Vec3,
}

impl Spot {
    fn mid(&self) -> Vec2 {
        Vec2::new(self.a.x + self.b.x, self.a.y + self.b.y) / 2.0
    }

    /// The middle of its footprint on its floor, its front turned.
    fn stand(&self) -> Transform {
        let mid = self.mid();
        Transform::from_translation(to_bevy(mid.extend(self.a.z)))
            .with_rotation(Quat::from_rotation_y(self.turn as f32 * FRAC_PI_2))
    }

    /// Which of `n` versions of its kind stands here.
    fn version(&self, n: usize) -> usize {
        ((hash01(self.mid().x, self.mid().y, 5) * n as f32) as usize).min(n - 1)
    }
}

/// Takes the fittings out of the static art.
pub(super) fn separate(art: &mut FrontArt) -> Vec<Spot> {
    let mut spots = Vec::new();
    art.pieces.retain(|p| {
        let FrontRole::Fit(fit, turn) = p.role else { return true };
        let (a, b) = (to_design(p.min), to_design(p.max));
        spots.push(Spot { fit, turn, a: a.min(b), b: a.max(b) });
        false
    });
    spots
}

/// The map's fittings, waiting for their models; a stand-in for each kind.
#[derive(Component)]
pub(super) struct Waiting {
    scene: Handle<Gltf>,
    spots: Vec<Spot>,
    stand_ins: HashMap<Fit, Entity>,
}

pub(super) fn spawn(
    commands: &mut Commands,
    server: &AssetServer,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<CelMaterial>,
    cel: CelUniform,
    root: Entity,
    spots: Vec<Spot>,
) {
    let mut kinds: HashMap<Fit, ArtMesh> = HashMap::new();
    for s in &spots {
        fittings::draw(kinds.entry(s.fit).or_default(), s.fit, s.turn, s.a, s.b);
    }
    let mut stand_ins = HashMap::new();
    for (fit, m) in kinds {
        let e = commands
            .spawn((Name::new(format!("Kit {fit:?}")), Transform::default(), Visibility::Inherited, ChildOf(root)))
            .id();
        for (paint, mesh) in m.into_meshes() {
            commands.spawn((Mesh3d(meshes.add(mesh)), MeshMaterial3d(materials.add(material(paint, cel))), ChildOf(e)));
        }
        stand_ins.insert(fit, e);
    }
    commands.entity(root).insert(Waiting { scene: server.load(SCENE), spots, stand_ins });
}

/// Swaps the kit's fittings for the models once those are in.
pub(super) fn place(
    mut commands: Commands,
    server: Res<AssetServer>,
    gltfs: Res<Assets<Gltf>>,
    nodes: Res<Assets<GltfNode>>,
    parts: Res<Assets<GltfMesh>>,
    waiting: Query<(Entity, &Waiting)>,
) {
    for (root, w) in &waiting {
        if !server.is_loaded_with_dependencies(&w.scene) {
            continue;
        }
        let Some(gltf) = gltfs.get(&w.scene) else { continue };
        commands.entity(root).remove::<Waiting>();
        let node = |name: &str| gltf.named_nodes.get(name).and_then(|h| nodes.get(h));
        let mut versions: HashMap<Fit, Vec<&GltfNode>> = HashMap::new();
        for &fit in w.stand_ins.keys() {
            let more = (2..).map_while(|v| node(&format!("{fit:?}-{v}")));
            let all: Vec<_> = node(&format!("{fit:?}")).into_iter().chain(more).collect();
            if !all.is_empty() {
                versions.insert(fit, all);
            }
        }
        let range = VisibilityRange { start_margin: 0.0..0.0, end_margin: SEEN..SEEN + FADE, use_aabb: false };
        let draw = |commands: &mut Commands, parent: Entity, n: &GltfNode| {
            let Some(mesh) = n.mesh.as_ref().and_then(|h| parts.get(h)) else { return };
            for p in &mesh.primitives {
                commands.spawn((
                    Mesh3d(p.mesh.clone()),
                    MeshMaterial3d(boxes::standard(&server, p.material.as_ref())),
                    range.clone(),
                    ChildOf(parent),
                ));
            }
        };
        for s in &w.spots {
            let Some(all) = versions.get(&s.fit) else { continue };
            let n = all[s.version(all.len())];
            let e = commands.spawn((Name::new(n.name.clone()), s.stand(), Visibility::Inherited, ChildOf(root))).id();
            draw(&mut commands, e, n);
            for part in n.children.iter().filter_map(|h| nodes.get(h)) {
                let moving = commands
                    .spawn((Name::new(part.name.clone()), part.transform, Visibility::Inherited, ChildOf(e)))
                    .id();
                draw(&mut commands, moving, part);
            }
        }
        for (fit, &e) in &w.stand_ins {
            if versions.contains_key(fit) {
                commands.entity(e).try_despawn();
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn json() -> serde_json::Value {
        let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../../../assets/maps/harbour_front/fittings.glb");
        let glb = std::fs::read(path).unwrap();
        let len = u32::from_le_bytes(glb[12..16].try_into().unwrap()) as usize;
        serde_json::from_slice(&glb[20..20 + len]).unwrap()
    }

    #[test]
    fn the_models_stand_where_the_kit_stood() {
        let (_, mut art) = vetf_map_harbour_front::build_art();
        let before = art.pieces.len();
        let spots = separate(&mut art);
        assert_eq!(before, art.pieces.len() + spots.len());
        assert!(spots.len() > 150, "{}", spots.len());
        for s in &spots {
            let (l, w, h) = s.fit.size();
            let tf = s.stand();
            // its box, turned with it, is the box it collides as
            let (p, q) = (
                to_design(tf.transform_point(Vec3::new(-l / 2.0, 0.0, w / 2.0))),
                to_design(tf.transform_point(Vec3::new(l / 2.0, h, -w / 2.0))),
            );
            assert!(p.min(q).abs_diff_eq(s.a, 0.01) && p.max(q).abs_diff_eq(s.b, 0.01), "{s:?}: {p}..{q}");
        }
    }

    /// Every kind is in the file, no wider than its box: a player never walks into something they can't see, or
    /// through something they can.
    #[test]
    fn every_fitting_has_a_model_that_fills_its_box() {
        let doc = json();
        let (nodes, meshes) = (doc["nodes"].as_array().unwrap(), doc["meshes"].as_array().unwrap());
        let mut bad = Vec::new();
        for f in Fit::ALL {
            let name = format!("{f:?}");
            let Some(_) = nodes.iter().find(|n| n["name"] == name.as_str()) else {
                bad.push(format!("{name} is not in fittings.glb"));
                continue;
            };
            let (l, w, h) = f.size();
            for n in nodes.iter().filter(|n| {
                n["name"].as_str().is_some_and(|s| {
                    s == name || s.strip_prefix(&name).is_some_and(|r| r.starts_with('-') && !r.contains('_'))
                })
            }) {
                let (mut lo, mut hi) = (Vec3::MAX, Vec3::MIN);
                let mut take = |n: &serde_json::Value, at: Vec3| {
                    for p in meshes[n["mesh"].as_u64().unwrap() as usize]["primitives"].as_array().unwrap() {
                        let a = &doc["accessors"][p["attributes"]["POSITION"].as_u64().unwrap() as usize];
                        let v = |k: &str| Vec3::from_array(std::array::from_fn(|i| a[k][i].as_f64().unwrap() as f32));
                        (lo, hi) = (lo.min(v("min") + at), hi.max(v("max") + at));
                    }
                };
                take(n, Vec3::ZERO);
                for c in n["children"].as_array().into_iter().flatten() {
                    let c = &nodes[c.as_u64().unwrap() as usize];
                    let t = &c["translation"];
                    take(c, Vec3::from_array(std::array::from_fn(|i| t[i].as_f64().unwrap_or(0.0) as f32)));
                }
                // to the sides by a handle or an open door, over it by what stands on it; and it fills its box
                let out = (-lo.x - l / 2.0).max(hi.x - l / 2.0).max(-lo.z - w / 2.0).max(hi.z - w / 2.0);
                let slack = if f.solid() { 0.27 } else { 0.18 };
                if out > slack || lo.y < -0.02 {
                    bad.push(format!("{}: {lo}..{hi} stands {out:.2} m out of its box", n["name"]));
                }
                let empty = (l / 2.0 + lo.x).max(l / 2.0 - hi.x).max(w / 2.0 + lo.z).max(w / 2.0 - hi.z).max(h - hi.y);
                if f.solid() && empty > 0.15 {
                    bad.push(format!("{}: {lo}..{hi} leaves {empty:.2} m of its box empty", n["name"]));
                }
            }
        }
        assert!(bad.is_empty(), "{}", bad.join("\n"));
    }
}
