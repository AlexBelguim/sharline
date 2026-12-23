//! The port's cranes, modelled in Blender (assets/maps/harbour_front/cranes.py): the block's two gantries, the west
//! yard's smaller one and the two quay cranes. Their shapes follow `port::gantry`, `harbour_yard::crane` and
//! `scenery::STS_*`, and they hang on the same moving entities as the kit's parts ([`Mover`], [`FrontYardPart`]), so they
//! stand and move exactly where the collision does. The kit's cranes are drawn until the models are loaded.
use super::*;
use bevy::gltf::{Gltf, GltfMesh};
use std::f32::consts::FRAC_PI_2;
use vetf_map_harbour_front::layout::{FrontArt, FrontRole, STS_X, tower_x};
use vetf_sim::maps::harbour_yard::{Role, dims};

const SCENE: &str = "maps/harbour_front/cranes.glb";

/// What a moving crane part becomes once the models are in: a model at a place under it, or nothing (another part's
/// model covers it: a gantry's frame is one piece on its first leg, the cab is part of the trolley).
#[derive(Component, Debug, Clone, Copy, PartialEq)]
pub(super) struct Swap(pub Option<(&'static str, Transform)>);

/// The quay cranes' frames, waiting for their model, and the kit's cranes standing in for them.
#[derive(Component)]
pub(super) struct Waiting {
    scene: Handle<Gltf>,
    stand_in: Entity,
}

/// The models the file has to hold.
const NAMES: [&str; 11] = [
    "YardFrame",
    "YardTrolley",
    "YardRopes",
    "Spreader",
    "WestFrame",
    "WestTrolley",
    "WestRopes",
    "WestSpreader",
    "QuayFrame",
    "QuayTrolley",
    "QuayRopes",
];

fn at(p: Vec3) -> Transform {
    Transform::from_translation(to_bevy(p))
}

/// The model for one of the port's movers, placed for the start of the loop (where a `Rigid` part's own transform is
/// nought). None: no crane part.
pub(super) fn swap(port: &Port, mover: Mover) -> Option<Swap> {
    let plain = |name| Some(Swap(Some((name, Transform::default()))));
    match mover {
        Mover::Ropes(c) => plain(if c < 2 { "YardRopes" } else { "QuayRopes" }),
        Mover::StsTrolley(_) => plain("QuayTrolley"),
        Mover::Rigid(i) => {
            let pose = port.pose(0.0);
            let from = i.checked_sub(port.slots * port::TRUCK_PIECES)?;
            let (role, shape, _) = &port::pieces(port, &pose)[i];
            let Shape::Aabb(a, b) = *shape else { return None };
            let on_block = from < 2 * port::GANTRY_PIECES;
            let model = match role {
                PortRole::Spreader => {
                    let foot = ((a + b) / 2.0).with_z(a.z);
                    // the block's boxes lie along y, the quay's along x
                    let yaw = if on_block { FRAC_PI_2 } else { 0.0 };
                    Some(("Spreader", at(foot).with_rotation(Quat::from_rotation_y(yaw))))
                }
                PortRole::GantryLeg if from % port::GANTRY_PIECES == 0 => {
                    let mid = (port::gantry::LEGS_X[0] + port::gantry::LEGS_X[1] + port::gantry::LEG) / 2.0;
                    Some(("YardFrame", at(Vec3::new(mid, pose.cranes[from / port::GANTRY_PIECES].drive, 0.0))))
                }
                PortRole::GantryTrolley => {
                    let c = pose.cranes[from / port::GANTRY_PIECES];
                    Some(("YardTrolley", at(Vec3::new(c.trolley, c.drive, port::gantry::BEAMS.0))))
                }
                _ => None,
            };
            Some(Swap(model))
        }
        _ => None,
    }
}

/// The model for a part of the west yard's crane; its meshes stand where the part is at `crane::pose(0)`.
fn yard_swap(part: usize) -> Option<Swap> {
    if part == cranes::YARD_ROPES {
        return Some(Swap(Some(("WestRopes", Transform::default()))));
    }
    let rest = crane::pose(0.0);
    let (role, lo, hi) = crane::pieces(&rest)[part];
    let model = match role {
        Role::CraneLeg if part == 0 => Some(("WestFrame", at(Vec3::new(rest.gantry_x, 0.0, 0.0)))),
        Role::CraneTrolley => Some(("WestTrolley", at(Vec3::new(rest.gantry_x, rest.trolley_y, dims::CRANE_TOP.0)))),
        Role::Spreader => Some(("WestSpreader", at(((lo + hi) / 2.0).with_z(lo.z)))),
        Role::Containers { .. } => return None,
        _ => None,
    };
    Some(Swap(model))
}

/// Notes what a part of the west yard's crane becomes: a crane model, or one of the port's containers.
pub(super) fn mark_yard(commands: &mut Commands, e: Entity, part: usize) {
    if let Some(s) = yard_swap(part) {
        commands.entity(e).insert(s);
    } else {
        let (_, lo, hi) = crane::pieces(&crane::pose(0.0))[part];
        // the kit's colours for `crane::LOOKS`: teal, orange, blue
        let colour = [2, 3, 1][(part + 3).saturating_sub(crane::PIECES).min(2)];
        let foot = ((lo + hi) / 2.0).with_z(lo.z);
        commands.entity(e).insert(boxes::Carried { colour, len: hi.x - lo.x, at: at(foot) });
    }
}

/// Takes the quay cranes' own stair towers (their flights and landings, just west of a leg) out of the layout and draws
/// them the kit's way: the crane's model has them.
pub(super) fn separate(art: &mut FrontArt) -> ArtMesh {
    let mut kit = ArtMesh::default();
    art.pieces.retain(|p| {
        let (a, b) = crate::harbour::mesh::design_box(p.min, p.max);
        let tower = matches!(p.role, FrontRole::Stair | FrontRole::Landing)
            && STS_X.iter().any(|&cx| {
                let x = tower_x(cx);
                a.x > x - 0.01 && b.x < x + 6.01 && a.y > 44.09 && b.y < 46.21
            });
        if tower {
            pieces::piece(&mut kit, p);
        }
        !tower
    });
    kit
}

#[allow(clippy::too_many_arguments)]
pub(super) fn spawn(
    commands: &mut Commands,
    server: &AssetServer,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<CelMaterial>,
    cel: CelUniform,
    root: Entity,
    towers: ArtMesh,
) {
    let stand_in =
        commands.spawn((Name::new("Kit quay cranes"), Transform::default(), Visibility::Inherited, ChildOf(root))).id();
    let mut kit = quay_cranes();
    kit.append(&towers);
    for (paint, mesh) in kit.into_meshes() {
        commands.spawn((
            Mesh3d(meshes.add(mesh)),
            MeshMaterial3d(materials.add(material(paint, cel))),
            ChildOf(stand_in),
        ));
    }
    commands.entity(root).insert(Waiting { scene: server.load(SCENE), stand_in });
}

/// Swaps the kit's cranes for the models once those and their textures are in.
pub(super) fn place(
    mut commands: Commands,
    server: Res<AssetServer>,
    gltfs: Res<Assets<Gltf>>,
    parts: Res<Assets<GltfMesh>>,
    waiting: Query<(Entity, &Waiting)>,
    swaps: Query<(Entity, &Swap, Option<&Children>)>,
) {
    for (root, w) in &waiting {
        if !server.is_loaded_with_dependencies(&w.scene) {
            continue;
        }
        let Some(gltf) = gltfs.get(&w.scene) else { continue };
        let find = |name: &str| gltf.named_meshes.get(name).and_then(|h| parts.get(h));
        commands.entity(root).remove::<Waiting>();
        if let Some(missing) = NAMES.iter().find(|n| find(n).is_none()) {
            warn!("{SCENE} has no {missing}: the kit's cranes stay");
            continue;
        }
        let dress = |commands: &mut Commands, parent: Entity, name: &'static str, tf: Transform| {
            for p in find(name).into_iter().flat_map(|m| &m.primitives) {
                commands.spawn((
                    Name::new(name),
                    Mesh3d(p.mesh.clone()),
                    MeshMaterial3d(boxes::standard(&server, p.material.as_ref())),
                    tf,
                    ChildOf(parent),
                ));
            }
        };
        for (e, swap, old) in &swaps {
            for &child in old.into_iter().flatten() {
                commands.entity(child).try_despawn();
            }
            if let Some((name, tf)) = swap.0 {
                dress(&mut commands, e, name, tf);
            }
        }
        for x in STS_X {
            dress(&mut commands, root, "QuayFrame", at(Vec3::new(x, 0.0, 0.0)));
        }
        commands.entity(w.stand_in).try_despawn();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    /// Every model's bounds in the map's frame (x, y, z up), read from the file.
    fn bounds() -> HashMap<String, (Vec3, Vec3)> {
        let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../../../assets/maps/harbour_front/cranes.glb");
        let glb = std::fs::read(path).unwrap();
        let len = u32::from_le_bytes(glb[12..16].try_into().unwrap()) as usize;
        let json: serde_json::Value = serde_json::from_slice(&glb[20..20 + len]).unwrap();
        let corner = |a: &serde_json::Value, k: &str| {
            let v: Vec<f32> = a[k].as_array().unwrap().iter().map(|n| n.as_f64().unwrap() as f32).collect();
            Vec3::new(v[0], -v[2], v[1])
        };
        json["meshes"]
            .as_array()
            .unwrap()
            .iter()
            .map(|m| {
                let i = m["primitives"][0]["attributes"]["POSITION"].as_u64().unwrap() as usize;
                let a = &json["accessors"][i];
                let (p, q) = (corner(a, "min"), corner(a, "max"));
                (m["name"].as_str().unwrap().to_string(), (p.min(q), p.max(q)))
            })
            .collect()
    }

    /// The box a model fills once its part has placed it (the parts only turn by a quarter).
    fn placed(b: (Vec3, Vec3), tf: Transform) -> (Vec3, Vec3) {
        let c = [b.0, b.1].map(|p| to_design(tf.transform_point(to_bevy(p))));
        (c[0].min(c[1]), c[0].max(c[1]))
    }

    fn to_design(p: Vec3) -> Vec3 {
        Vec3::new(p.x, -p.z, p.y)
    }

    /// The crane's model stands where the map's tower is: ten pieces each (five flights, five landings), from `TX` west of
    /// the crane's middle (cranes.py), and nothing else is taken.
    #[test]
    fn the_crane_model_takes_over_both_stair_towers() {
        let (_, mut art) = vetf_map_harbour_front::build_art();
        let n = art.pieces.len();
        assert!(separate(&mut art).triangles() > 0);
        assert_eq!(art.pieces.len(), n - 20);
        for cx in STS_X {
            assert!((tower_x(cx) - cx + 15.8).abs() < 1e-3);
        }
        assert_eq!(separate(&mut art).triangles(), 0);
    }

    #[test]
    fn the_file_holds_every_crane_model() {
        let b = bounds();
        for n in NAMES {
            assert!(b.contains_key(n), "{n} is not in cranes.glb");
        }
        for n in ["YardRopes", "WestRopes", "QuayRopes"] {
            assert!((b[n].0.z + 1.0).abs() < 0.01 && b[n].1.z.abs() < 0.01, "{n} is not one metre long: {:?}", b[n]);
        }
    }

    /// The models stand on the pieces they are drawn for: they fill them (no invisible wall), and only trim (hand rails,
    /// ladders, buffers) reaches past them.
    #[test]
    fn the_crane_models_fill_what_they_collide_as() {
        let b = bounds();
        let port = port::port();
        let rest = port::pieces(port, &port.pose(0.0));
        let base = port.slots * port::TRUCK_PIECES;
        let mut seen: HashMap<&str, usize> = HashMap::new();
        let mut check = |name: &'static str, tf: Transform, lo: Vec3, hi: Vec3, slack: Vec3| {
            *seen.entry(name).or_default() += 1;
            let (p, q) = placed(b[name], tf);
            let fill = Vec3::splat(0.12);
            assert!(p.cmple(lo + fill).all() && q.cmpge(hi - fill).all(), "{name} {p}..{q} leaves {lo}..{hi} bare");
            assert!(p.cmpge(lo - slack).all() && q.cmple(hi + slack).all(), "{name} {p}..{q} sticks out of {lo}..{hi}");
        };
        let hull = |v: &[(Vec3, Vec3)]| v.iter().fold((Vec3::MAX, Vec3::MIN), |h, p| (h.0.min(p.0), h.1.max(p.1)));
        for i in base..rest.len() {
            let Some(Swap(model)) = swap(port, Mover::Rigid(i)) else { continue };
            let Some((name, tf)) = model else { continue };
            let k = i - base;
            let run = |n: usize| -> Vec<(Vec3, Vec3)> {
                rest[i..i + n]
                    .iter()
                    .filter_map(|p| if let Shape::Aabb(a, b) = p.1 { Some((a, b)) } else { None })
                    .collect()
            };
            // a gantry's pieces: four legs, four bogies, four beams, then the trolley and its cab
            let (lo, hi) = match name {
                "YardFrame" => hull(&run(12)),
                "YardTrolley" => hull(&run(2)),
                _ => hull(&run(1)),
            };
            assert!(name == "Spreader" || k < 2 * port::GANTRY_PIECES);
            check(name, tf, lo, hi, Vec3::new(1.0, 1.0, 1.15));
        }
        let west = crane::pieces(&crane::pose(0.0));
        for i in 0..west.len() {
            let Some(Swap(Some((name, tf)))) = yard_swap(i) else { continue };
            let n = match name {
                "WestFrame" => 8,
                "WestTrolley" => 2,
                _ => 1,
            };
            let (lo, hi) = hull(&west[i..i + n].iter().map(|p| (p.1, p.2)).collect::<Vec<_>>());
            check(name, tf, lo, hi, Vec3::new(1.1, 1.0, 1.3));
        }
        assert_eq!(seen["YardFrame"], 2);
        assert_eq!(seen["YardTrolley"], 2);
        assert_eq!(seen["Spreader"], 4);
        assert_eq!((seen["WestFrame"], seen["WestTrolley"], seen["WestSpreader"]), (1, 1, 1));
    }
}
