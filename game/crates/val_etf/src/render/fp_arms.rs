//! Our own hands in first person: the arms of the body our frame wears (a robot frame's `characters/<model>/
//! <model>_arms.glb`: its forearms and five-finger hands with their own maps), else Rain's (her skin, hands and bare
//! forearms and upper arms, fuller at the wrist for the close view, with a knit cuff on each wrist and their own maps,
//! from `characters/rain/rain_arms.glb`), on the viewmodel gun. Nothing else of the body shows: no torso or legs. A
//! new frame brings its own arms.
//!
//! The arms hang from two points by the camera (`first_person.shoulder_*`, view axes: +X right, +Y up, -Z ahead,
//! inside the viewmodel's lens squeeze like the gun) and reach the gun with the two-bone IK of [`super::rain_ik`]:
//! the right hand's socket on the gun's grip, the left hand's on the gun's `*_SOCKET_LeftHand` (a foregrip's first),
//! or cupping the right hand on a gun without one. So the hands follow every move of the viewmodel: the hip and ADS
//! poses, the sway and kick, the sprint pose, the mag check, a dry pull, the holster for a grenade or an item. During
//! a reload the left hand goes to the magazine, down out of view and back (`first_person.reload`). A shoulder that
//! is too far for its hand moves toward it (it is out of view). The arms show only when the gun does: through a
//! magnified optic, with the gun holstered away, dead or in the editor, they hide with it. On a one-handed frame
//! (SCRAP CLAW) the right hand holds the gun alone and the left arm is the crane claw: it rests low on the left
//! edge of the view, sweeps across it in a swipe, and its jaws open and shut ([`super::claw`]).

use super::claw::{ClawRig, RESTING, claw_clock, claw_motion, reach_turn};
use super::rain::{
    FALLBACK_MODEL, PlayerAnimData, SOCKET_HAND_L, SOCKET_HAND_R, body_files, frame_model, model_file, model_files,
    pick_model, rig_key,
};
use super::rain_ik::{ArmChain, ArmRoll, GunGrips, HandRig, arm_limb, grip_place, local_to, reach, support_frame};
use super::{Viewmodel, ViewmodelLens};
use crate::AppState;
use crate::config::{Data, assets_root};
use crate::weapon_models::face_ahead;
use bevy::light::NotShadowCaster;
use bevy::math::Affine3A;
use bevy::prelude::*;
use bevy::world_serialization::WorldInstanceReady;
use lightyear::prelude::*;
use serde::Deserialize;
use std::collections::HashMap;
use vetf_net::{PlayerItems, PlayerLoadout, PlayerWeapon};
use vetf_sim::weapon::WeaponAction;

pub struct FpArmsPlugin;

impl Plugin for FpArmsPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, load_fp_arms).add_systems(
            Update,
            (spawn_fp_arms, pose_fp_arms.after(super::update_camera)).run_if(in_state(AppState::InGame)),
        );
    }
}

/// `player_anim.ron` `first_person`.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct FpArmsData {
    /// Under `game/assets/`.
    pub model: String,
    /// The arms' size (her arms are short for a long gun held this close to the eye).
    pub scale: f32,
    /// Where her (unseen) rig stands, and where each upper arm hangs from (view axes, metres).
    pub body: (f32, f32, f32),
    pub shoulder_r: (f32, f32, f32),
    pub shoulder_l: (f32, f32, f32),
    /// Each elbow bends toward its shoulder plus this.
    pub pole_r: (f32, f32, f32),
    pub pole_l: (f32, f32, f32),
    /// An arm never stretches past this share of its length: its shoulder comes forward instead.
    pub reach: f32,
    /// The reload's left hand: down here (view axes), and this far below the magazine socket at the magazine.
    pub pouch: (f32, f32, f32),
    pub mag_drop_m: f32,
    /// Its path over the reload (0..1): the support grip, the magazine, the pouch.
    pub reload: Vec<(f32, LeftAt)>,
}

/// Where the left hand is at a key of the reload.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
pub enum LeftAt {
    Hand,
    Mag,
    Pouch,
}

fn v3(t: (f32, f32, f32)) -> Vec3 {
    Vec3::new(t.0, t.1, t.2)
}

/// The left hand's place at reload progress `u` (0..1) between `keys` (eased), given where each key's place is.
pub fn left_on_reload(keys: &[(f32, LeftAt)], u: f32, at: impl Fn(LeftAt) -> Affine3A) -> Affine3A {
    let Some(first) = keys.first() else { return at(LeftAt::Hand) };
    if u <= first.0 {
        return at(first.1);
    }
    for w in keys.windows(2) {
        let ((t0, a), (t1, b)) = (w[0], w[1]);
        if u <= t1 {
            let x = ((u - t0) / (t1 - t0).max(1e-4)).clamp(0.0, 1.0);
            let x = x * x * (3.0 - 2.0 * x);
            let (_, ra, pa) = at(a).to_scale_rotation_translation();
            let (_, rb, pb) = at(b).to_scale_rotation_translation();
            return Affine3A::from_rotation_translation(ra.slerp(rb, x), pa.lerp(pb, x));
        }
    }
    at(keys.last().map_or(LeftAt::Hand, |k| k.1))
}

/// `shoulder` moved toward `target` so the arm (`length` long) reaches it with `share` of its length at most.
pub fn shoulder_for(shoulder: Vec3, target: Vec3, length: f32, share: f32) -> Vec3 {
    let d = target - shoulder;
    let over = d.length() - length * share;
    if over > 0.0 { shoulder + d.normalize_or_zero() * over } else { shoulder }
}

// ---------------------------------------------------------------------------------------------- loading

/// Each body's first-person arms (each with its own material), by model id.
#[derive(Resource)]
pub struct FpArmsModel {
    scenes: HashMap<String, Handle<WorldAsset>>,
}

/// The first-person arms files: Rain's (`player_anim.ron` `first_person.model`) and each frame model's
/// (`characters/<model>/<model>_arms.glb`).
pub fn arms_files(data: &PlayerAnimData, frames: &vetf_sim::frame::FramesFile) -> Vec<(String, String)> {
    body_files(data, frames)
        .into_iter()
        .map(|(id, _)| {
            let arms = if id == FALLBACK_MODEL { data.first_person.model.clone() } else { model_files(&id).1 };
            (id, arms)
        })
        .collect()
}

fn load_fp_arms(mut commands: Commands, server: Res<AssetServer>, data: Res<PlayerAnimData>, game: Option<Res<Data>>) {
    let frames = game.map(|g| g.frames.clone()).unwrap_or_else(|| vetf_sim::GameData::embedded().frames.clone());
    let mut scenes = HashMap::new();
    for (id, path) in arms_files(&data, &frames) {
        match model_file(&assets_root().join(&path)) {
            Ok(()) => {
                scenes.insert(id, server.load(GltfAssetLabel::Scene(0).from_asset(path)));
            }
            Err(e) => warn!("{e}: `{id}` shows Rain's arms in first person"),
        }
    }
    commands.insert_resource(FpArmsModel { scenes });
}

// ---------------------------------------------------------------------------------------------- spawning

/// The arms' scene root, under the viewmodel's lens, with the model they are.
#[derive(Component)]
pub struct FpArms {
    pub model: String,
}

/// Her arms, found once their scene is in.
#[derive(Component, Debug, Clone)]
pub struct FpRig {
    right: ArmChain,
    left: ArmChain,
    /// Their fingers (right, left).
    hands: [HandRig; 2],
    /// From the arms' root down to each clavicle (the upper arms' parents).
    above_r: Vec<Entity>,
    above_l: Vec<Entity>,
    /// SCRAP CLAW's claw jaws, on arms with a claw for a left hand.
    claw: Option<ClawRig>,
}

/// The arms of the body our frame wears (else Rain's) on each viewmodel lens; new arms when the frame changes.
fn spawn_fp_arms(
    mut commands: Commands,
    model: Option<Res<FpArmsModel>>,
    game: Res<Data>,
    me: Query<&PlayerLoadout, With<Controlled>>,
    lenses: Query<Entity, With<ViewmodelLens>>,
    arms: Query<(Entity, &ChildOf, &FpArms)>,
) {
    let Some(model) = model else { return };
    let wanted = frame_model(&game, me.iter().next());
    let Some(id) = pick_model(wanted, |k| model.scenes.contains_key(k)) else { return };
    for lens in &lenses {
        let mut worn = false;
        for (e, child_of, a) in &arms {
            if child_of.parent() != lens {
                continue;
            }
            if a.model == id {
                worn = true;
            } else {
                commands.entity(e).despawn();
            }
        }
        if worn {
            continue;
        }
        commands
            .spawn((
                FpArms { model: id.to_string() },
                WorldAssetRoot(model.scenes[id].clone()),
                Transform::default(),
                Visibility::Hidden,
                ChildOf(lens),
            ))
            .observe(fp_arms_ready);
    }
}

#[allow(clippy::too_many_arguments)]
fn fp_arms_ready(
    ready: On<WorldInstanceReady>,
    mut commands: Commands,
    tree: Query<&Children>,
    names: Query<&Name>,
    parents: Query<&ChildOf>,
    transforms: Query<&Transform>,
    meshes: Query<(), With<MeshMaterial3d<StandardMaterial>>>,
    data: Res<PlayerAnimData>,
) {
    let root = ready.entity;
    let mut found: HashMap<&str, Entity> = HashMap::new();
    for e in tree.iter_descendants(root) {
        if let Ok(n) = names.get(e) {
            found.insert(rig_key(n.as_str()), e);
        }
        if meshes.contains(e) {
            commands.entity(e).insert(NotShadowCaster);
        }
    }
    let chain = |s: &str| -> Option<ArmChain> {
        let mut arm = ArmChain {
            upper: *found.get(format!("upperarm_{s}").as_str())?,
            lower: *found.get(format!("lowerarm_{s}").as_str())?,
            hand: *found.get(format!("hand_{s}").as_str())?,
            socket: *found.get(if s == "r" { SOCKET_HAND_R } else { SOCKET_HAND_L })?,
            roll: None,
        };
        // She faces +Z in her rig's frame.
        let twist = found.get(format!("lowerarm_twist_01_{s}").as_str()).copied();
        arm.roll = ArmRoll::new(
            &arm,
            twist,
            Vec3::Z,
            data.hands.forearm_twist,
            |e| Some(local_to(e, root, &parents, &transforms)),
            |e| transforms.get(e).ok().map(|t| t.rotation),
        );
        Some(arm)
    };
    let above = |arm: &ArmChain| -> Vec<Entity> {
        let mut v: Vec<Entity> = parents.iter_ancestors(arm.upper).take_while(|a| *a != root).collect();
        v.push(root);
        v.reverse();
        v
    };
    let hand = |side: &str, socket: Entity| {
        HandRig::new(side, socket, |n| found.get(n).copied(), |e| Some(local_to(e, root, &parents, &transforms)))
            .map(|h| h.with_rest(|e| transforms.get(e).ok().map(|t| t.rotation)))
    };
    let (Some(right), Some(left)) = (chain("r"), chain("l")) else {
        warn!("the first-person arms lack their arm bones or hand sockets");
        return;
    };
    let (Some(hand_r), Some(hand_l)) = (hand("r", right.socket), hand("l", left.socket)) else {
        warn!("the first-person arms lack their finger bones");
        return;
    };
    let claw = ClawRig::new(
        |n| found.get(n).copied(),
        |e| parents.get(e).ok().map(ChildOf::parent),
        |e| transforms.get(e).ok().copied(),
    );
    commands.entity(root).insert(FpRig {
        above_r: above(&right),
        above_l: above(&left),
        right,
        left,
        hands: [hand_r, hand_l],
        claw,
    });
}

// ---------------------------------------------------------------------------------------------- each frame

/// After the viewmodel has moved: the arms shown with the gun, both hands onto it.
#[allow(clippy::type_complexity, clippy::too_many_arguments)]
fn pose_fp_arms(
    data: Res<PlayerAnimData>,
    game: Res<Data>,
    me: Query<(Option<&PlayerWeapon>, Option<&PlayerLoadout>, Option<&PlayerItems>), With<Controlled>>,
    viewmodel: Query<(&Transform, &Visibility, Option<&Children>), (With<Viewmodel>, Without<FpArms>)>,
    grips: Query<&GunGrips>,
    parents: Query<&ChildOf>,
    mut arms: Query<(&FpRig, &mut Visibility, &mut Transform), (With<FpArms>, Without<Viewmodel>)>,
    mut transforms: Query<&mut Transform, (Without<FpArms>, Without<Viewmodel>)>,
    mut reload: Local<Option<f32>>,
) {
    let f = &data.first_person;
    let Some((vm, vm_vis, children)) = viewmodel.iter().next() else { return };
    let gun = children.into_iter().flatten().find_map(|c| grips.get(*c).ok().map(|g| (*c, g)));
    // A reload's length, taken when it starts.
    let (weapon, loadout, items) = me.iter().next().unwrap_or((None, None, None));
    // A frame with one hand for guns (SCRAP CLAW): the left arm is the claw, off the gun.
    let spec = game.frame(loadout.map_or("", |l| l.0.frame.as_str()));
    let one_handed = spec.one_handed();
    let swipe = spec.claw().map(|c| c.swipe).unwrap_or(RESTING);
    let tick_hz = (1.0 / game.tick_dt()).round() as u32;
    let (since, after) = items.map_or((None, None), |it| claw_clock(&it.0.claw, &swipe, tick_hz));
    let motion = claw_motion(&data.claw, &swipe, since, after);
    let left_s = weapon.and_then(|w| match w.0.action {
        WeaponAction::Reloading { left, .. } => Some(left as f32 * game.tick_dt()),
        _ => None,
    });
    let total = match left_s {
        Some(l) => *reload.get_or_insert(l.max(0.2)),
        None => {
            *reload = None;
            0.0
        }
    };
    for (rig, mut vis, mut root_t) in &mut arms {
        let Some((gun_root, grip)) = gun.filter(|_| *vm_vis != Visibility::Hidden) else {
            vis.set_if_neq(Visibility::Hidden);
            continue;
        };
        vis.set_if_neq(Visibility::Inherited);
        *root_t = Transform { translation: v3(f.body), rotation: face_ahead(), scale: Vec3::splat(f.scale) };
        let root_affine = root_t.compute_affine();
        let g = vm.compute_affine() * transforms.get(gun_root).map_or(Affine3A::IDENTITY, |t| t.compute_affine());
        // Each hand's grip kind: its socket's place from the gun's socket, and its fingers.
        let hands = &data.hands;
        let (grip_r, grip_l) = (hands.grip(&grip.right_kind, true), hands.grip(&grip.support_kind, false));
        let right_target = g * grip_place(grip_r);
        let support = support_frame(grip, gun_root, &transforms, &parents)
            .unwrap_or_else(|| Affine3A::from_translation(v3(data.hold.pistol_support)))
            * grip_place(grip_l);
        let left_target = match left_s {
            _ if one_handed => {
                // The claw: where its swipe (or its rest, low on the left) puts it, lined up with the arm.
                let at = motion.place(|k| data.claw.first_person(k));
                let (_, turn, was) = (g * support).to_scale_rotation_translation();
                let s = v3(f.shoulder_l);
                Affine3A::from_rotation_translation(reach_turn(turn, was - s, at - s), at)
            }
            Some(l) => left_on_reload(&f.reload, 1.0 - l / total.max(1e-3), |at| match at {
                LeftAt::Hand => g * support,
                LeftAt::Mag => {
                    let mag = grip.mag.unwrap_or(Vec3::ZERO) - Vec3::Y * f.mag_drop_m;
                    g * Affine3A::from_translation(mag) * Affine3A::from_quat(support.to_scale_rotation_translation().1)
                }
                LeftAt::Pouch => {
                    Affine3A::from_rotation_translation((g * support).to_scale_rotation_translation().1, v3(f.pouch))
                }
            }),
            None => g * support,
        };
        for (arm, above, target, shoulder, pole) in [
            (&rig.right, &rig.above_r, right_target, v3(f.shoulder_r), v3(f.pole_r)),
            (&rig.left, &rig.above_l, left_target, v3(f.shoulder_l), v3(f.pole_l)),
        ] {
            let parent = above[1..]
                .iter()
                .filter_map(|e| transforms.get(*e).ok())
                .fold(root_affine, |acc, t| acc * t.compute_affine());
            let Some(limb) = arm_limb(&transforms, parent, arm, Some(shoulder)) else { continue };
            let s = shoulder_for(shoulder, target.translation.into(), limb.reach(), f.reach);
            reach(&mut transforms, parent, arm, target, s + pole, 1.0, Some(s));
        }
        // The fingers round what each hand holds (the left hand's reload pose while it is off the gun); a claw's
        // jaws open and shut instead.
        let left_pose = if left_s.is_some() { hands.reload_pose.as_str() } else { grip_l.pose.as_str() };
        for (k, (hand, pose)) in rig.hands.iter().zip([grip_r.pose.as_str(), left_pose]).enumerate() {
            if let Some(p) = hands.pose(pose)
                && (k == 0 || !one_handed)
            {
                hand.apply(&mut transforms, p, 1.0);
            }
        }
        if let (true, Some(claw)) = (one_handed, &rig.claw) {
            claw.pose(&mut transforms, motion.jaw_deg);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The reload's left hand follows its keys: on the support grip at the start and the end, at the magazine and in
    /// the pouch at theirs, eased in between.
    #[test]
    fn the_reload_hand_follows_its_keys() {
        let keys = &PlayerAnimData::embedded().first_person.reload;
        let place = |at: LeftAt| {
            Affine3A::from_translation(match at {
                LeftAt::Hand => Vec3::ZERO,
                LeftAt::Mag => Vec3::X,
                LeftAt::Pouch => Vec3::Y,
            })
        };
        let p = |u: f32| Vec3::from(left_on_reload(keys, u, place).translation);
        assert!(
            p(0.0).abs_diff_eq(Vec3::ZERO, 1e-6) && p(1.0).abs_diff_eq(Vec3::ZERO, 1e-6),
            "starts and ends on the grip"
        );
        for (t, at) in keys {
            assert!(p(*t).abs_diff_eq(Vec3::from(place(*at).translation), 1e-5), "{t}: {at:?}");
        }
        assert!(keys.iter().any(|k| k.1 == LeftAt::Pouch) && keys.iter().any(|k| k.1 == LeftAt::Mag));
        assert!(keys.windows(2).all(|w| w[0].0 < w[1].0), "keys in order");
    }

    /// A shoulder too far from its hand's target comes toward it until the arm reaches with its share of length.
    #[test]
    fn a_shoulder_comes_forward_when_the_hand_is_too_far() {
        let s = Vec3::new(-0.1, -0.35, 0.0);
        let near = Vec3::new(-0.05, -0.2, -0.2);
        assert_eq!(shoulder_for(s, near, 0.5, 0.95), s);
        let far = Vec3::new(0.1, -0.2, -0.8);
        let moved = shoulder_for(s, far, 0.5, 0.95);
        assert!(((far - moved).length() - 0.475).abs() < 1e-5, "{moved}");
        assert!((moved - s).normalize().abs_diff_eq((far - s).normalize(), 1e-5));
    }

    /// Every body's arms file (Rain's, and each frame model's) is there or the frame shows Rain's arms; each that is
    /// there is skinned and dressed on its own: one material with base colour and ORM maps (occlusion from the ORM's
    /// red; Rain's also a normal map, with tangents), UVs, the arm and finger bones and both hand sockets.
    #[test]
    fn the_arms_have_their_own_maps() {
        let anim = PlayerAnimData::embedded();
        for (id, rel) in arms_files(anim, &vetf_sim::GameData::embedded().frames) {
            let path = assets_root().join(&rel);
            let Ok(bytes) = std::fs::read(&path) else {
                assert_ne!(id, FALLBACK_MODEL, "Rain's arms are the fallback: they must be there");
                assert_eq!(pick_model(&id, |k| k == FALLBACK_MODEL), Some(FALLBACK_MODEL), "{id}: Rain's arms");
                continue;
            };
            if super::super::rain::is_lfs_pointer(&bytes) {
                eprintln!("{} is a Git LFS pointer; skipped", path.display());
                continue;
            }
            let rain = id == FALLBACK_MODEL;
            let len = u32::from_le_bytes(bytes[12..16].try_into().unwrap()) as usize;
            let json: serde_json::Value = serde_json::from_slice(&bytes[20..20 + len]).unwrap();
            let mats = json["materials"].as_array().expect("materials");
            assert_eq!(mats.len(), 1, "{id}: one material");
            let m = &mats[0];
            let pbr = &m["pbrMetallicRoughness"];
            for (what, tex) in [
                ("base colour", &pbr["baseColorTexture"]),
                ("ORM", &pbr["metallicRoughnessTexture"]),
                ("occlusion", &m["occlusionTexture"]),
            ] {
                assert!(tex["index"].is_u64(), "{id}: {what} map");
            }
            assert!(!rain || m["normalTexture"]["index"].is_u64(), "Rain's normal map");
            assert_eq!(
                pbr["metallicRoughnessTexture"]["index"], m["occlusionTexture"]["index"],
                "{id}: occlusion in the ORM's red"
            );
            let images = json["images"].as_array().expect("images").len();
            assert!(images >= 2, "{id}: {images} images");
            for prim in json["meshes"].as_array().unwrap().iter().flat_map(|m| m["primitives"].as_array().unwrap()) {
                let attrs = &prim["attributes"];
                for a in ["POSITION", "NORMAL", "TEXCOORD_0", "JOINTS_0", "WEIGHTS_0"] {
                    assert!(attrs[a].is_u64(), "{id}: {a}");
                }
                assert!(!rain || attrs["TANGENT"].is_u64(), "Rain's tangents");
            }
            let names: Vec<&str> =
                json["nodes"].as_array().unwrap().iter().filter_map(|n| n["name"].as_str().map(rig_key)).collect();
            for n in
                ["lowerarm_twist_01_r", "lowerarm_twist_01_l", SOCKET_HAND_R, SOCKET_HAND_L, "thumb_03_l", "pinky_03_r"]
            {
                assert!(names.contains(&n), "{id}: {n}");
            }
        }
    }

    #[test]
    fn the_first_person_data_is_sane() {
        let d = PlayerAnimData::embedded();
        let f = &d.first_person;
        assert_eq!(f.model, "characters/rain/rain_arms.glb");
        assert!((0.8..1.5).contains(&f.scale) && (0.8..=1.0).contains(&f.reach) && f.mag_drop_m >= 0.0);
        // the shoulders hang below the view, off screen, on their own sides
        assert!(f.shoulder_r.1 < -0.15 && f.shoulder_l.1 < -0.15 && f.shoulder_r.0 > f.shoulder_l.0);
        assert!(f.pouch.1 < -0.3, "the pouch is out of view");
    }
}
