//! What stands in the port's open air and its long halls, as models: the floodlight masts, the street lamps, the gate
//! canopy's columns, the pallet racks and the trees (`assets/maps/harbour_front/outdoors.py`). Each stands exactly where
//! the kit drew it, so its collision is the layout's. A tree becomes its simple `-far` shape in the distance.
use super::*;
use crate::harbour::mesh::{design_box, hash01};
use bevy::camera::visibility::VisibilityRange;
use bevy::gltf::{Gltf, GltfMesh};
use std::f32::consts::{FRAC_PI_2, PI, TAU};
use vetf_map_harbour_front::layout::{FrontArt, FrontRole};
use vetf_sim::maps::harbour_yard::Role;

const SCENE: &str = "maps/harbour_front/outdoors.glb";

/// Which model, its foot (design frame), its scale and its heading.
pub(super) type Stand = (&'static str, Vec3, f32, f32);
/// The same with a scale for each of the model's own axes.
type Fitted = (&'static str, Vec3, Vec3, f32);

/// How far off a tree still has its full crown, and the metres over which it changes.
const TREE_NEAR: f32 = 75.0;
/// How far off the racks are still drawn: from one end of a depot to the other, and well out of its doors.
const RACK_SEEN: f32 = 130.0;
const FADE: f32 = 10.0;
/// A rack's model is this long; the layout's are one or two of them end to end.
const RACK: f32 = 10.0;
/// A bay of the wind screens.
const SCREEN: Vec3 = Vec3::new(2.5, 0.3, 2.4);

/// What a box of the layout becomes, or nothing: no model for it.
fn stands(what: &str, a: Vec3, b: Vec3, out: &mut Vec<Fitted>) -> bool {
    const ONE: Vec3 = Vec3::ONE;
    let mid = ((a + b) / 2.0).with_z(a.z);
    match what {
        "rack" => {
            let n = ((b.x - a.x) / RACK).round();
            if n < 1.0 || ((b.x - a.x) / n - RACK).abs() > 0.01 || (b.y - a.y - 1.0).abs() > 0.01 {
                return false;
            }
            for i in 0..n as usize {
                let x = a.x + RACK * i as f32;
                let name = if hash01(x, a.y, 17) < 0.5 { "Rack" } else { "Rack-2" };
                // every other one is turned about, so that a hall is not one load over and over
                if hash01(a.y, x, 18) < 0.5 {
                    out.push((name, Vec3::new(x, a.y, a.z), ONE, 0.0));
                } else {
                    out.push((name, Vec3::new(x + RACK, b.y, a.z), ONE, PI));
                }
            }
        }
        "column" => out.push(("Column", mid, ONE, 0.0)),
        "street_lamp" => out.push(("StreetLamp", Vec3::new(a.x + 0.25, mid.y, a.z), ONE, 0.0)),
        "tree_round" => out.push(("TreeBroad", mid, ONE * 1.22, 0.0)),
        "tree_blossom" => out.push(("TreeBlossom", mid, ONE * 1.05, 0.0)),
        "booth" => out.push(("Booth", a, (b - a) / Vec3::new(3.0, 1.2, 2.6), 0.0)),
        "canopy" => out.push(("Canopy", a, (b - a) / Vec3::new(15.0, 12.0, 0.3), 0.0)),
        "planter" => out.extend([("Planter", a, ONE, 0.0), ("PlanterGreen", a, ONE, 0.0)]),
        "bush_round" => out.push(("Bush", a, ONE, 0.0)),
        "hedge" => out.push(("Hedge", a, ONE, 0.0)),
        "screen" | "screen_wire" => {
            // bays of about 2.5 m; a screen along y is the same thing turned a quarter
            let size = b - a;
            let along_y = size.y > size.x;
            let (len, thick) = if along_y { (size.y, size.x) } else { (size.x, size.y) };
            let n = (len / SCREEN.x).round().max(1.0);
            let scale = Vec3::new(len / n, thick, size.z) / SCREEN;
            let name = if what == "screen" { "Screen" } else { "ScreenBlue" };
            for i in 0..n as usize {
                let s = len / n * i as f32;
                if along_y {
                    out.push((name, Vec3::new(b.x, a.y + s, a.z), scale, FRAC_PI_2));
                } else {
                    out.push((name, Vec3::new(a.x + s, a.y, a.z), scale, 0.0));
                }
            }
        }
        _ => return false,
    }
    true
}

/// Takes what has a model out of the static art.
pub(super) fn separate(art: &mut FrontArt) -> Vec<Fitted> {
    let mut out = Vec::new();
    art.pieces.retain(|p| {
        let (a, b) = design_box(p.min, p.max);
        let what = match p.role {
            FrontRole::Rack => "rack",
            FrontRole::CanopyColumn => "column",
            FrontRole::Booth => "booth",
            FrontRole::Canopy => "canopy",
            FrontRole::Pales { mesh } => {
                if mesh {
                    "screen_wire"
                } else {
                    "screen"
                }
            }
            FrontRole::Equipment(id) => id,
            _ => return true,
        };
        !stands(what, a, b, &mut out)
    });
    art.yard.pieces.retain(|p| {
        let (a, b) = design_box(p.min, p.max);
        p.role != Role::Rack || !stands("rack", a, b, &mut out)
    });
    out
}

/// The models waiting to be set down.
#[derive(Component)]
pub(super) struct Waiting(Handle<Gltf>, Vec<Fitted>);

/// Stands of one scale all ways.
fn even(all: Vec<Stand>) -> impl Iterator<Item = Fitted> {
    all.into_iter().map(|(n, at, s, h)| (n, at, Vec3::splat(s), h))
}

pub(super) fn spawn(
    commands: &mut Commands,
    server: &AssetServer,
    root: Entity,
    mut all: Vec<Fitted>,
    stands: Vec<Stand>,
) {
    all.extend(even(stands));
    commands.entity(root).insert(Waiting(server.load(SCENE), all));
}

pub(super) fn place(
    mut commands: Commands,
    server: Res<AssetServer>,
    gltfs: Res<Assets<Gltf>>,
    parts: Res<Assets<GltfMesh>>,
    waiting: Query<(Entity, &Waiting)>,
) {
    for (root, w) in &waiting {
        if !server.is_loaded_with_dependencies(&w.0) {
            continue;
        }
        let Some(gltf) = gltfs.get(&w.0) else { continue };
        commands.entity(root).remove::<Waiting>();
        for &(name, at, scale, heading) in &w.1 {
            let tf = Transform::from_translation(to_bevy(at))
                .with_rotation(Quat::from_rotation_y(heading.rem_euclid(TAU)))
                .with_scale(Vec3::new(scale.x, scale.z, scale.y));
            let mut draw = |name: &str, range: Option<VisibilityRange>| {
                let Some(mesh) = gltf.named_meshes.get(name).and_then(|h| parts.get(h)) else {
                    warn!("{SCENE} has no {name}");
                    return;
                };
                for p in &mesh.primitives {
                    let mut e = commands.spawn((
                        Name::new(name.to_string()),
                        Mesh3d(p.mesh.clone()),
                        MeshMaterial3d(boxes::standard(&server, p.material.as_ref())),
                        tf,
                        ChildOf(root),
                    ));
                    if let Some(r) = &range {
                        e.insert(r.clone());
                    }
                }
            };
            let to =
                |end: f32| VisibilityRange { start_margin: 0.0..0.0, end_margin: end..end + FADE, use_aabb: false };
            if name.starts_with("Tree") {
                let far = VisibilityRange {
                    start_margin: TREE_NEAR..TREE_NEAR + FADE,
                    end_margin: 5000.0..5000.0,
                    use_aabb: false,
                };
                draw(name, Some(to(TREE_NEAR)));
                draw(&format!("{name}-far"), Some(far));
            } else {
                draw(name, name.starts_with("Rack").then(|| to(RACK_SEEN)));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    /// Every model's bounds in the map's frame, read from the file.
    fn bounds() -> HashMap<String, (Vec3, Vec3)> {
        let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../../../assets/maps/harbour_front/outdoors.glb");
        let glb = std::fs::read(path).unwrap();
        let len = u32::from_le_bytes(glb[12..16].try_into().unwrap()) as usize;
        let json: serde_json::Value = serde_json::from_slice(&glb[20..20 + len]).unwrap();
        let mut out = HashMap::new();
        for m in json["meshes"].as_array().unwrap() {
            let (mut lo, mut hi) = (Vec3::MAX, Vec3::MIN);
            for p in m["primitives"].as_array().unwrap() {
                let a = &json["accessors"][p["attributes"]["POSITION"].as_u64().unwrap() as usize];
                let v = |k: &str| {
                    crate::harbour::mesh::to_design(Vec3::from_array(std::array::from_fn(|i| {
                        a[k][i].as_f64().unwrap() as f32
                    })))
                };
                let (p, q) = (v("min"), v("max"));
                (lo, hi) = (lo.min(p.min(q)), hi.max(p.max(q)));
            }
            out.insert(m["name"].as_str().unwrap().to_string(), (lo, hi));
        }
        out
    }

    #[test]
    fn every_stand_has_a_model_and_the_solid_ones_fill_their_boxes() {
        let (_, mut art) = vetf_map_harbour_front::build_art();
        let mut all = separate(&mut art);
        let racks = all.iter().filter(|s| s.0.starts_with("Rack")).count();
        assert_eq!((racks, all.iter().filter(|s| s.0 == "Column").count()), (12, 4));
        all.extend(even(meshes_and_boxes(&art, true).2));
        let b = bounds();
        assert_eq!(all.iter().filter(|s| s.0 == "Mast").count(), 6);
        assert!(all.iter().filter(|s| s.0.starts_with("Tree")).count() > 100);
        for s in &all {
            assert!(b.contains_key(s.0), "{s:?}");
            assert!(!s.0.starts_with("Tree") || b.contains_key(&format!("{}-far", s.0)), "{s:?}");
        }
        for (name, lo, hi) in [
            ("Rack", Vec3::ZERO, Vec3::new(10.0, 1.0, 3.4)),
            ("Rack-2", Vec3::ZERO, Vec3::new(10.0, 1.0, 3.4)),
            ("Booth", Vec3::ZERO, Vec3::new(3.0, 1.2, 2.6)),
            ("Screen", Vec3::ZERO, SCREEN),
            ("ScreenBlue", Vec3::ZERO, SCREEN),
            ("Column", Vec3::new(-0.3, -0.3, 0.0), Vec3::new(0.3, 0.3, 5.7)),
        ] {
            let (p, q) = b[name];
            assert!(p.abs_diff_eq(lo, 0.06) && q.abs_diff_eq(hi, 0.06), "{name}: {p}..{q}");
        }
    }
}
