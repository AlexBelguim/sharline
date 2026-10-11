//! The launch shot's art (`assets/maps/ship/`): the ship's exterior (`ship_exterior.glb`, and its LOD1 for the far
//! cameras) with its sockets (`ship_exterior_sockets.json`: the timed cameras `CAM_launch_0..3`, the pod's path
//! `POD_DROP_0..3`, the engines), and the drop pod (`drop_pod.glb`, `drop_pod_sockets.json`: the first-person camera
//! `CAM_pod_inside`, the retro-thrusters). Loaded at start-up so the shot is ready when a match is; `pod.rs` plays it.
//!
//! Every socket's Bevy `Transform::forward()` is its `forward_bevy` and its +Y its `up_bevy` (the art's contract). A
//! pod path key gives the pod's nose (its local +Z: the pod's frame has the nose down -Y in Blender) and its top.

use bevy::prelude::*;
use serde::Deserialize;
use std::path::Path;

pub const EXTERIOR_GLB: &str = "maps/ship/ship_exterior.glb";
pub const EXTERIOR_LOD1_GLB: &str = "maps/ship/ship_exterior_lod1.glb";
pub const EXTERIOR_SOCKETS: &str = "maps/ship/ship_exterior_sockets.json";
pub const POD_GLB: &str = "maps/ship/drop_pod.glb";
pub const POD_SOCKETS: &str = "maps/ship/drop_pod_sockets.json";

pub(super) fn plugin(app: &mut App) {
    app.add_systems(Startup, load_launch_art);
}

#[derive(Debug, Clone, Deserialize)]
struct SocketsFile {
    schema: u32,
    sockets: Vec<Row>,
}

#[derive(Debug, Clone, Deserialize)]
struct Row {
    name: String,
    position_bevy: [f32; 3],
    forward_bevy: [f32; 3],
    #[serde(default)]
    up_bevy: Option<[f32; 3]>,
    #[serde(default)]
    t_s: Option<f32>,
    #[serde(default)]
    fov_v_deg: Option<f32>,
}

/// A timed key: where, which way (a rotation), and the camera's vertical field of view (degrees).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Key {
    pub t: f32,
    pub pos: Vec3,
    pub rot: Quat,
    pub fov_deg: f32,
}

/// A place in a frame: position, facing and up.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Mount {
    pub pos: Vec3,
    pub forward: Vec3,
    pub up: Vec3,
}

/// Everything the shot needs from the art.
#[derive(Resource, Debug, Clone)]
pub struct LaunchArt {
    pub exterior: Handle<WorldAsset>,
    pub exterior_lod1: Handle<WorldAsset>,
    pub pod: Handle<WorldAsset>,
    /// `CAM_launch_*` by time.
    pub cameras: Vec<Key>,
    /// `POD_DROP_*` by time: the pod's root.
    pub pod_path: Vec<Key>,
    /// The ship's engine exhausts (the thrust points along `forward`).
    pub engines: Vec<Mount>,
    /// In the pod's frame: the first-person camera, and the retro-thrusters' nozzles.
    pub pod_camera: Mount,
    pub pod_camera_fov_deg: f32,
    pub thrusters: Vec<Mount>,
}

/// A camera's rotation from its facing and up (its -Z looks along `forward`).
fn camera_rot(forward: Vec3, up: Vec3) -> Quat {
    Transform::default().looking_to(forward, up).rotation
}

/// The pod's rotation from its nose (its local +Z) and its top (local +Y).
pub fn pod_rot(nose: Vec3, top: Vec3) -> Quat {
    let z = nose.normalize_or(Vec3::Z);
    let x = top.cross(z).normalize_or(Vec3::X);
    let y = z.cross(x);
    Quat::from_mat3(&Mat3::from_cols(x, y, z))
}

fn mount(r: &Row) -> Mount {
    Mount {
        pos: Vec3::from_array(r.position_bevy),
        forward: Vec3::from_array(r.forward_bevy).normalize_or(Vec3::NEG_Z),
        up: r.up_bevy.map_or(Vec3::Y, Vec3::from_array).normalize_or(Vec3::Y),
    }
}

fn parse(text: &str) -> Result<Vec<Row>, String> {
    let f: SocketsFile = serde_json::from_str(text).map_err(|e| e.to_string())?;
    if f.schema != 1 {
        return Err(format!("schema {} (1 expected)", f.schema));
    }
    Ok(f.sockets)
}

/// The exterior's cameras, pod path and engines.
pub fn parse_exterior(text: &str) -> Result<(Vec<Key>, Vec<Key>, Vec<Mount>), String> {
    let rows = parse(text)?;
    let mut cameras = Vec::new();
    let mut path = Vec::new();
    let mut engines = Vec::new();
    for r in &rows {
        let m = mount(r);
        if r.name.starts_with("CAM_launch_") {
            let fov_deg = r.fov_v_deg.unwrap_or(50.0);
            cameras.push(Key { t: r.t_s.unwrap_or(0.0), pos: m.pos, rot: camera_rot(m.forward, m.up), fov_deg });
        } else if r.name.starts_with("POD_DROP_") {
            path.push(Key { t: r.t_s.unwrap_or(0.0), pos: m.pos, rot: pod_rot(m.forward, m.up), fov_deg: 0.0 });
        } else if r.name.starts_with("ENGINE_") {
            engines.push(m);
        }
    }
    cameras.sort_by(|a, b| a.t.total_cmp(&b.t));
    path.sort_by(|a, b| a.t.total_cmp(&b.t));
    if cameras.is_empty() || path.is_empty() {
        return Err("no CAM_launch_* or POD_DROP_* sockets".into());
    }
    Ok((cameras, path, engines))
}

/// The pod's camera (and its field of view) and thrusters.
pub fn parse_pod(text: &str) -> Result<(Mount, f32, Vec<Mount>), String> {
    let rows = parse(text)?;
    let cam = rows.iter().find(|r| r.name == "CAM_pod_inside").ok_or("no CAM_pod_inside")?;
    let thrusters = rows.iter().filter(|r| r.name.starts_with("THRUSTER_")).map(mount).collect();
    Ok((mount(cam), cam.fov_v_deg.unwrap_or(70.0), thrusters))
}

/// The keys at `t`: eased between the two around it, held before the first and after the last.
pub fn sample(keys: &[Key], t: f32) -> Key {
    let Some(first) = keys.first() else {
        return Key { t, pos: Vec3::ZERO, rot: Quat::IDENTITY, fov_deg: 50.0 };
    };
    if t <= first.t {
        return *first;
    }
    for w in keys.windows(2) {
        let (a, b) = (w[0], w[1]);
        if t <= b.t {
            let x = ((t - a.t) / (b.t - a.t).max(1e-4)).clamp(0.0, 1.0);
            let k = x * x * (3.0 - 2.0 * x);
            return Key {
                t,
                pos: a.pos.lerp(b.pos, k),
                rot: a.rot.slerp(b.rot, k),
                fov_deg: a.fov_deg + (b.fov_deg - a.fov_deg) * k,
            };
        }
    }
    *keys.last().unwrap_or(first)
}

/// The art's files are there (the glbs not unfetched LFS pointers).
pub fn launch_files(root: &Path) -> bool {
    let glb = |p: &str| crate::render::rain::model_file(&root.join(p)).is_ok();
    glb(EXTERIOR_GLB)
        && glb(EXTERIOR_LOD1_GLB)
        && glb(POD_GLB)
        && root.join(EXTERIOR_SOCKETS).is_file()
        && root.join(POD_SOCKETS).is_file()
}

fn load_launch_art(mut commands: Commands, server: Res<AssetServer>) {
    let root = crate::config::assets_root();
    if !launch_files(root) {
        warn!("launch: the exterior or the drop pod is missing; the launch is the pod's fall only");
        return;
    }
    let read = |p: &str| std::fs::read_to_string(root.join(p)).map_err(|e| e.to_string());
    let exterior = read(EXTERIOR_SOCKETS).and_then(|t| parse_exterior(&t));
    let pod = read(POD_SOCKETS).and_then(|t| parse_pod(&t));
    let ((cameras, pod_path, engines), (pod_camera, pod_camera_fov_deg, thrusters)) = match (exterior, pod) {
        (Ok(e), Ok(p)) => (e, p),
        (Err(e), _) | (_, Err(e)) => {
            error!("launch: the exterior or pod sockets are invalid ({e}); the launch is the pod's fall only");
            return;
        }
    };
    let scene = |p: &str| server.load(GltfAssetLabel::Scene(0).from_asset(p.to_string()));
    commands.insert_resource(LaunchArt {
        exterior: scene(EXTERIOR_GLB),
        exterior_lod1: scene(EXTERIOR_LOD1_GLB),
        pod: scene(POD_GLB),
        cameras,
        pod_path,
        engines,
        pod_camera,
        pod_camera_fov_deg,
        thrusters,
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    fn art() -> (Vec<Key>, Vec<Key>, Vec<Mount>, Mount, Vec<Mount>) {
        let root = crate::config::assets_root();
        let (c, p, e) = parse_exterior(&std::fs::read_to_string(root.join(EXTERIOR_SOCKETS)).unwrap()).unwrap();
        let (cam, _, thrusters) = parse_pod(&std::fs::read_to_string(root.join(POD_SOCKETS)).unwrap()).unwrap();
        (c, p, e, cam, thrusters)
    }

    /// The art's shot: four timed cameras and pod keys, two engines, four thrusters, the pod's own camera.
    #[test]
    fn the_launch_art_parses() {
        let (cams, path, engines, cam, thrusters) = art();
        assert_eq!((cams.len(), path.len(), engines.len(), thrusters.len()), (4, 4, 2, 4));
        assert!(cams.windows(2).all(|w| w[0].t < w[1].t) && path.windows(2).all(|w| w[0].t < w[1].t));
        // The pod starts docked under the belly, nose toward the ship's nose, and falls.
        let docked = path[0];
        assert!((docked.rot * Vec3::Z).abs_diff_eq(Vec3::Z, 1e-3) && (docked.rot * Vec3::Y).abs_diff_eq(Vec3::Y, 1e-3));
        assert!(path.last().unwrap().pos.y < docked.pos.y - 10.0);
        assert!((path.last().unwrap().rot * Vec3::Z).y < -0.9, "nose down at the end");
        // Inside the pod the camera looks out of the nose window (+Z in the pod's frame).
        assert!(cam.forward.z > 0.9, "{:?}", cam.forward);
        // A camera key's rotation looks along the socket's forward.
        let c0 = cams[0];
        let f = c0.rot * Vec3::NEG_Z;
        assert!(f.y > 0.2 && f.x > 0.8, "{f}");
    }

    #[test]
    fn keys_ease_between_and_hold_outside() {
        let a = Key { t: 0.0, pos: Vec3::ZERO, rot: Quat::IDENTITY, fov_deg: 40.0 };
        let b = Key { t: 2.0, pos: Vec3::new(10.0, 0.0, 0.0), rot: Quat::from_rotation_y(1.0), fov_deg: 60.0 };
        let keys = [a, b];
        assert_eq!(sample(&keys, -1.0).pos, a.pos);
        assert_eq!(sample(&keys, 5.0).pos, b.pos);
        let mid = sample(&keys, 1.0);
        assert!((mid.pos.x - 5.0).abs() < 1e-4 && (mid.fov_deg - 50.0).abs() < 1e-4);
        assert!(sample(&keys, 0.2).pos.x < 0.2 * 5.0, "eases out of the first key");
    }

    #[test]
    fn the_pod_turns_nose_and_top_onto_its_axes() {
        let r = pod_rot(Vec3::NEG_Y, Vec3::Z);
        assert!((r * Vec3::Z).abs_diff_eq(Vec3::NEG_Y, 1e-5) && (r * Vec3::Y).abs_diff_eq(Vec3::Z, 1e-5));
        assert!((r * Vec3::X).abs_diff_eq(Vec3::X, 1e-5), "right-handed");
    }
}
