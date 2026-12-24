//! The crash forest on the bigger ground (`assets/maps/hullfall/woods.py`): the trees of [`vetf_map_hullfall::land`], what
//! lies between them, and the forest's floor. Every tree always has its simple shape, drawn from [`NEAR`] on; the full ones
//! are set down round the camera only, and the floor's ferns, moss and grass closer still. The floor is for the eye: it is
//! low, and nobody collides with it.
use super::*;
use crate::forest::{Kind, kind_of};
use crate::harbour::mesh::{hash01, to_design};
use bevy::camera::visibility::VisibilityRange;
use bevy::gltf::{Gltf, GltfMaterial, GltfMesh};
use bevy::math::Vec2;
use std::sync::OnceLock;
use vetf_map_hullfall::land::{self as sim_land, GORGE, Ground, LitterKind, ROAD_HW, land};
use vetf_map_hullfall::layout::{polyline_dist, river_dist};
use vetf_map_hullfall::places::{Tree, patches};

const SCENE: &str = "maps/hullfall/woods.glb";
/// How far off a tree keeps its full shape, and the metres over which it changes.
const NEAR: f32 = 65.0;
const FADE: f32 = 8.0;
/// The floor's patches: their side, and how far off they are laid.
const PATCH: f32 = 1.5;
const COVER: f32 = 32.0;
/// New patches a frame.
const A_FRAME: usize = 200;

/// A model, where it stands (design frame), how it leans and turns, and its stretch.
#[derive(Clone)]
struct Stand {
    name: String,
    at: Vec3,
    turn: Quat,
    size: Vec3,
}

impl Stand {
    fn transform(&self) -> Transform {
        Transform::from_translation(to_bevy(self.at)).with_rotation(self.turn).with_scale(Vec3::new(
            self.size.x,
            self.size.z,
            self.size.y,
        ))
    }
}

/// Turned by `yaw` about the ground's up, then tipped so that its up is `up` (design).
fn tipped(up: Vec3, yaw: f32) -> Quat {
    Quat::from_rotation_arc(Vec3::Y, to_bevy(up.normalize())) * Quat::from_rotation_y(yaw)
}

fn on(p: Vec2) -> Vec3 {
    p.extend(sim_land::ground(p))
}

/// The ground's up over `r` metres round `p`.
fn slope(p: Vec2, r: f32) -> Vec3 {
    let h = |x: f32, y: f32| sim_land::ground(p + Vec2::new(x, y));
    Vec3::new(h(-r, 0.0) - h(r, 0.0), h(0.0, -r) - h(0.0, r), 2.0 * r).normalize()
}

/// What stands for a tree: itself, or its stump with the rest of it where it fell.
fn stand(t: &Tree) -> Vec<Stand> {
    let at = t.at.truncate();
    let r = |salt: u32| hash01(at.x, at.y, salt);
    let (yaw, one) = (r(11) * std::f32::consts::TAU, Vec3::ONE);
    let grown = Vec3::new(0.95 + 0.15 * r(12), 0.95 + 0.15 * r(12), 0.86 + 0.26 * t.seed);
    // beside the scar they were shoved over, away from it
    let (s, side) = sim_land::st(at);
    let past = Ground::scar_at(at).map_or(99.0, |c| c.0);
    let way = (sim_land::q(s, side + side.signum()) - at).normalize_or_zero() + sim_land::along() * 0.6;
    let up = Vec3::Z + way.extend(0.0) * 0.2 * (1.0 - past / 45.0).clamp(0.0, 1.0);
    let model = |name: String, up: Vec3, size: Vec3| Stand { name, at: t.at, turn: tipped(up, yaw), size };
    if t.burnt {
        return vec![model(format!("Snag{}", (r(13) * 3.0) as u32 % 3), Vec3::Z + (up - Vec3::Z) * 0.5, one)];
    }
    if t.snap_m > 0.0 {
        let (k, high) = [(0, 1.5), (1, 2.4), (2, 3.5)]
            .into_iter()
            .min_by(|a, b| (a.1 - t.snap_m).abs().total_cmp(&(b.1 - t.snap_m).abs()))
            .unwrap();
        let mut out = vec![model(format!("Broken{k}"), Vec3::Z, Vec3::new(1.0, 1.0, t.snap_m / high))];
        let to = way.normalize_or(Vec2::X).rotate(Vec2::from_angle(0.9 * (r(44) - 0.5)));
        let from = at + to * 1.3;
        let long = if t.seed > 0.5 { 12.0 } else { 9.5 };
        // where its own length ends on the ground: nearer than that on the map where the ground slopes
        let reach = (0..6).fold(long, |d, _| d * long / on(from + to * d).distance(on(from)));
        let rise = (on(from + to * reach) - on(from)).normalize();
        let tip = on(from) + rise * long;
        // it lies along the ground unless that falls away too steeply under it
        if rise.z.abs() < 0.5 && (tip.z - sim_land::ground(tip.truncate())).abs() < 0.4 {
            let across = Vec3::new(-to.y, to.x, 0.0);
            let up = rise.cross(across).normalize();
            let (x, y) = (to_bevy(rise), to_bevy(up));
            let turn = Quat::from_mat3(&Mat3::from_cols(x, y, x.cross(y)));
            let name = format!("Fallen{}", u32::from(long < 11.0));
            out.push(Stand { name, at: on(from), turn, size: one });
        }
        return out;
    }
    let two = |n: f32| u32::from(n > 0.5);
    let name = match kind_of(t) {
        Kind::Spruce => format!("Spruce{}", (r(13) * 3.0) as u32 % 3),
        Kind::Pine => format!("Pine{}", two(r(13))),
        Kind::Broadleaf => format!("Beech{}", two(r(13))),
    };
    let mut out = vec![model(name, up, grown)];
    if r(20) < 0.16 {
        let p = at + Vec2::from_angle(r(21) * std::f32::consts::TAU) * (2.0 + 1.6 * r(22));
        let far = Ground::scar_at(p).is_none_or(|c| c.0 > 2.0);
        if far && !on_road(p, 1.0) {
            let k = 0.75 + 0.5 * r(23);
            out.push(Stand {
                name: format!("Sapling{}", two(r(24))),
                at: on(p),
                turn: tipped(Vec3::Z, yaw),
                size: Vec3::splat(k),
            });
        }
    }
    out
}

fn on_road(p: Vec2, past: f32) -> bool {
    land().roads.iter().any(|r| polyline_dist(r, p) < ROAD_HW + past)
}

/// Everything that stands or lies in the woods.
fn stands() -> &'static [Stand] {
    static S: OnceLock<Vec<Stand>> = OnceLock::new();
    S.get_or_init(|| {
        let mut out: Vec<Stand> = sim_land::trees().iter().flat_map(stand).collect();
        out.extend(sim_land::litter().iter().map(|l| {
            let name = match l.kind {
                LitterKind::Thrown => format!("Thrown{}", l.pick % 2),
                LitterKind::Rock => format!("Rock{}", l.pick % 2),
                LitterKind::Log => "Log0".into(),
            };
            Stand { name, at: l.at, turn: tipped(l.up, l.yaw), size: Vec3::ONE }
        }));
        out
    })
}

/// What grows at a point of the forest's floor: nothing on a road, on rock, in the gorge or under the ship.
fn sort(p: Vec2) -> Option<&'static str> {
    let up = slope(p, 1.0);
    if up.z < 0.74 || on_road(p, 0.4) || river_dist(&land().river, p).0 < GORGE.1 + 1.0 {
        return None;
    }
    let n = hash01(p.x, p.y, 71);
    if let Some((past, _)) = Ground::scar_at(p)
        && past < 1.5
    {
        static SHIP: OnceLock<vetf_sim::movement::collision::CollisionWorld> = OnceLock::new();
        let z = sim_land::ground(p);
        let under = SHIP.get_or_init(sim_land::ship).raycast(to_bevy(p.extend(z + 60.0)), Vec3::NEG_Y, 61.0).is_some();
        return (!under && n < 0.45).then_some(if n < 0.08 { "Ash" } else { "Dirt" });
    }
    if sim_land::burnt(p) > 0.35 + 0.3 * n {
        return (n < 0.75).then_some("Ash");
    }
    let thick = 0.6 * patches(p, 62.0, 3) + 0.4 * patches(p, 23.0, 5);
    let k = patches(p, 9.0, 8);
    Some(if thick < 0.36 {
        if k > 0.74 { "Bramble" } else { "Grass" }
    } else if k < 0.42 {
        "Moss"
    } else if k < 0.70 {
        "Fern"
    } else if k < 0.78 {
        "Bramble"
    } else {
        "Grass"
    })
}

type Drawn = Vec<(Handle<Mesh>, Handle<StandardMaterial>)>;

/// The woods' root, and what has been set down round the camera.
#[derive(Component)]
pub struct Woods {
    scene: Handle<Gltf>,
    /// How high it hangs.
    up: f32,
    models: HashMap<String, Drawn>,
    far: bool,
    /// The stands by 32 m squares.
    cells: HashMap<(i32, i32), Vec<usize>>,
    near: HashMap<(i32, i32), Vec<Entity>>,
    floor: HashMap<(i32, i32), Option<Entity>>,
}

const CELL: f32 = 32.0;

pub fn spawn(world: &mut World, root: Entity, up: f32) {
    let scene = world.resource::<AssetServer>().load(SCENE);
    let mut cells: HashMap<(i32, i32), Vec<usize>> = HashMap::new();
    for (i, s) in stands().iter().enumerate() {
        cells.entry(((s.at.x / CELL).floor() as i32, (s.at.y / CELL).floor() as i32)).or_default().push(i);
    }
    let w = Woods { scene, up, models: HashMap::new(), far: false, cells, near: HashMap::new(), floor: HashMap::new() };
    world.spawn((Name::new("The crash forest"), w, Transform::default(), Visibility::Inherited, ChildOf(root)));
}

/// The [`StandardMaterial`] of a model's material.
pub(super) fn standard(server: &AssetServer, m: Option<&Handle<GltfMaterial>>) -> Handle<StandardMaterial> {
    let Some(path) = m.and_then(|m| m.path()) else { return default() };
    let label = format!("{}/std", path.label().unwrap_or_default());
    server.load(path.clone().with_label(label))
}

fn drawn(server: &AssetServer, gltf: &Gltf, parts: &Assets<GltfMesh>, name: &str) -> Drawn {
    let Some(mesh) = gltf.named_meshes.get(name).and_then(|h| parts.get(h)) else {
        warn!("{SCENE} has no {name}");
        return vec![];
    };
    mesh.primitives.iter().map(|p| (p.mesh.clone(), standard(server, p.material.as_ref()))).collect()
}

/// Sets down the woods round the camera and takes up what it has left behind.
pub(super) fn grow(
    mut commands: Commands,
    server: Res<AssetServer>,
    (gltfs, meshes): (Res<Assets<Gltf>>, Res<Assets<GltfMesh>>),
    mut woods: Query<(Entity, &mut Woods)>,
    cameras: Query<(&GlobalTransform, &Camera), With<Camera3d>>,
) {
    let Ok((root, mut w)) = woods.single_mut() else { return };
    let w = &mut *w;
    if !server.is_loaded_with_dependencies(&w.scene) {
        return;
    }
    let Some(gltf) = gltfs.get(&w.scene) else { return };
    let mut set = |commands: &mut Commands, name: &str, tf: Transform, range: VisibilityRange, shadow: bool| {
        let model = w.models.entry(name.to_string()).or_insert_with(|| drawn(&server, gltf, &meshes, name));
        let mut out = Vec::new();
        for (mesh, mat) in model.iter() {
            let mut e =
                commands.spawn((Mesh3d(mesh.clone()), MeshMaterial3d(mat.clone()), range.clone(), tf, ChildOf(root)));
            if !shadow {
                e.insert(NotShadowCaster);
            }
            out.push(e.id());
        }
        out
    };
    if !w.far {
        w.far = true;
        for s in stands() {
            let range =
                VisibilityRange { start_margin: NEAR..NEAR + FADE, end_margin: 5000.0..5000.0, use_aabb: false };
            set(&mut commands, &format!("{}-far", s.name), s.transform(), range, true);
        }
    }
    let Some(eye) = cameras.iter().find(|c| c.1.is_active).map(|c| to_design(c.0.translation() - Vec3::Y * w.up))
    else {
        return;
    };
    let eye2 = eye.truncate();
    let off = |c: &(i32, i32), side: f32| (Vec2::new(c.0 as f32 + 0.5, c.1 as f32 + 0.5) * side - eye2).length();
    // the full trees
    let reach = NEAR + FADE + 0.75 * CELL;
    w.near.retain(|c, es| {
        let keep = off(c, CELL) < reach + 12.0;
        if !keep {
            es.iter().for_each(|e| commands.entity(*e).try_despawn());
        }
        keep
    });
    for (c, of) in &w.cells {
        if off(c, CELL) < reach && !w.near.contains_key(c) {
            let mut es = Vec::new();
            for s in of.iter().map(|&i| &stands()[i]) {
                let range = VisibilityRange { start_margin: 0.0..0.0, end_margin: NEAR..NEAR + FADE, use_aabb: false };
                es.extend(set(&mut commands, &s.name, s.transform(), range, true));
            }
            w.near.insert(*c, es);
        }
    }
    // the floor
    w.floor.retain(|c, e| {
        let keep = off(c, PATCH) < COVER + 3.0 * PATCH;
        if !keep && let Some(e) = e {
            commands.entity(*e).try_despawn();
        }
        keep
    });
    if eye.z - sim_land::ground(eye2) > COVER {
        return;
    }
    let n = (COVER / PATCH).ceil() as i32;
    let (cx, cy) = ((eye.x / PATCH).floor() as i32, (eye.y / PATCH).floor() as i32);
    let mut new: Vec<(i32, i32)> = (-n..=n)
        .flat_map(|i| (-n..=n).map(move |j| (cx + i, cy + j)))
        .filter(|c| off(c, PATCH) < COVER && !w.floor.contains_key(c))
        .collect();
    new.sort_by(|a, b| off(a, PATCH).total_cmp(&off(b, PATCH)));
    for c in new.into_iter().take(A_FRAME) {
        let p = Vec2::new(c.0 as f32 + 0.5, c.1 as f32 + 0.5) * PATCH;
        let r = |k: u32| hash01(p.x, p.y, k);
        let e = sort(p).and_then(|kind| {
            let turn = tipped(slope(p, 0.7), (r(2) * 4.0).floor() * std::f32::consts::FRAC_PI_2);
            let tf = Transform::from_translation(to_bevy(on(p))).with_rotation(turn).with_scale(Vec3::new(
                1.0,
                0.8 + 0.4 * r(3),
                1.0,
            ));
            let range = VisibilityRange { start_margin: 0.0..0.0, end_margin: COVER - 6.0..COVER, use_aabb: false };
            set(&mut commands, &format!("{kind}{}", (r(1) * 3.0) as usize % 3), tf, range, false).first().copied()
        });
        w.floor.insert(c, e);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn everything_in_the_woods_has_its_model() {
        let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../../../assets/maps/hullfall/woods.glb");
        let glb = std::fs::read(path).unwrap();
        let len = u32::from_le_bytes(glb[12..16].try_into().unwrap()) as usize;
        let json: serde_json::Value = serde_json::from_slice(&glb[20..20 + len]).unwrap();
        let mesh = |n: &str| json["meshes"].as_array().unwrap().iter().find(|m| m["name"] == n).cloned();
        for s in stands() {
            let far = mesh(&format!("{}-far", s.name)).unwrap_or_else(|| panic!("{}", s.name));
            assert!(mesh(&s.name).is_some() && far["primitives"].as_array().unwrap().len() == 1, "{}", s.name);
        }
        for kind in ["Moss", "Fern", "Grass", "Bramble", "Ash", "Dirt"] {
            for i in 0..3 {
                let m = mesh(&format!("{kind}{i}")).unwrap_or_else(|| panic!("{kind}{i}"));
                assert_eq!(m["primitives"].as_array().unwrap().len(), 1, "a patch is one surface: {kind}{i}");
            }
        }
    }

    /// A fallen tree lies along the ground: neither end in the air nor in the earth.
    #[test]
    fn fallen_trees_lie_on_the_ground() {
        let mut n = 0;
        for s in stands().iter().filter(|s| s.name.starts_with("Fallen")) {
            let long = if s.name == "Fallen0" { 12.0 } else { 9.5 };
            let end = to_design(s.transform().transform_point(Vec3::X * long));
            assert!((end.z - sim_land::ground(end.truncate())).abs() < 0.6, "{} at {}", s.name, s.at);
            n += 1;
        }
        assert!(n >= 80, "{n}");
    }
}
