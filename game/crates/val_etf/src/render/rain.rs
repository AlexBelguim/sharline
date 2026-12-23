//! Everyone else's body: the robot their frame wears (`frames.ron` `model`), built in `assets/characters/robots/` as
//! rigid parts on one game skeleton. That skeleton, and the name of this file, come from Blender Studio's Rain (CC BY
//! 4.0), the first player model, who is no longer in the game; "she" and "her" below are whichever body is worn.
//! Quaternius's Universal Animation Library clips (CC0) move it. Each body's GLB (`characters/<model>/<model>.glb`)
//! carries its own clips, so each body plays its own graph ([`BodyModels`]); a frame whose model is missing or fails
//! to load wears the white robot ([`FALLBACK_MODEL`]), and a player whose frame changes gets the new body. Bots and
//! other players alike; our own body never shows.
//!
//! The clip comes from state that is already replicated: the movement (mode, stance, speed and direction against the
//! look's yaw, sprint, slide, air, jetpack, zipline, mantle), the look, the vitals (death, a hit) and the weapon (a
//! reload). Nothing new goes over the network. [`AnimState::step`] is the whole choice, a pure function of those, so
//! it is tested without a window:
//! - one shared cycle for every move loop, advanced by run speed / the loop's own speed, so a planted foot stays
//!   put whatever the loadout's speed, and blended loops keep their feet in step;
//! - the legs turn to the move direction (the forward or backward cycle, the upper body turned back to the aim), and
//!   standing still they stay planted while she turns until the twist is too much, then step around;
//! - the look's pitch bends the spine, neck and head, and the upper body is then turned so the gun in her hands points
//!   where she looks (`pose_rain`, after the animation and before transforms propagate);
//! - reload and a hit flinch are upper-body layers over whatever the legs do (a mask group for the hips and legs).
//!
//! No halo rides over the head (DIRECTION_LOG 42: the SCAN reads a shield instead). The held gun points along the look, its stock's
//! butt against her right shoulder (each gun and stock measured from its own nodes, [`super::rain_ik`]; a robot's
//! broad chest pushes it out to the shoulder plate by its frame's `gun_offset`, [`gun_offset`]); her right
//! hand grips it and her left hand holds its `*_SOCKET_LeftHand` (a foregrip's first) by two-bone IK, so the hands
//! fit every gun, stock and grip. A gun without a stock sits in her right hand. While the gun is lowered (sprint,
//! reload) it follows her hand instead, and during a reload her left hand plays the reload. A frame whose left arm is
//! a claw (SCRAP CLAW) keeps it off the gun: its crane claw hangs, swipes, opens and shuts, and rises as a guard
//! ([`super::claw`]); melee only, it shows no gun at all, its right arm swings free with the clip, and its speed
//! burst leans it forward. Her ponytail, hair strand
//! and scarf swing on springs ([`super::rain_springs`]). A dead body plays the death clip and stays `corpse_s`,
//! without its gun. Past `lod1_m` she draws her ~17k-triangle mesh. Numbers: `player_anim.ron`.

use super::friend_foe::{BodyLook, BodyMaterial};
use super::port::{FuelPort, RefillArms, RefillLimb, RefillReach, pose_refill};
use super::rain_ik::{
    ArmChain, ArmRoll, GunGrips, HandRig, HandsData, arm_limb, grip_place, local_to, reach, support_frame,
};
use super::rain_springs::{SpringData, Springs, swing_rain};
use super::{Body, HeldGun, PlayerVisual, ViewCamera};
use crate::AppState;
use crate::config::{Data, assets_root};
use crate::weapon_models::face_ahead;
use bevy::animation::AnimationTargetId;
use bevy::animation::graph::AnimationNodeIndex;
use bevy::app::AnimationSystems;
use bevy::gltf::{Gltf, GltfNode};
use bevy::math::Affine3A;
use bevy::prelude::*;
use bevy::transform::TransformSystems;
use bevy::world_serialization::WorldInstanceReady;
use lightyear::prelude::*;
use serde::Deserialize;
use std::collections::HashMap;
use std::f32::consts::{PI, TAU};
use std::sync::OnceLock;
use vetf_net::*;
use vetf_sim::movement::{MoveMode, Stance};
use vetf_sim::weapon::WeaponAction;
use vetf_sim::{GameData, Zone};

pub struct RainPlugin;

impl Plugin for RainPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(PlayerAnimData::load())
            .add_systems(Startup, load_rain)
            .add_plugins(super::fp_arms::FpArmsPlugin)
            .add_systems(Update, (build_rain_graph, super::rain_ik::measure_guns))
            .add_systems(
                Update,
                (swap_bodies, drive_rain)
                    .chain()
                    .after(super::update_player_visuals)
                    .run_if(in_state(AppState::InGame)),
            )
            .add_systems(
                PostUpdate,
                (pose_rain, swing_rain).chain().after(AnimationSystems).before(TransformSystems::Propagate),
            );
    }
}

// ---------------------------------------------------------------------------------------------- data

/// `game/assets/data/player_anim.ron`.
#[derive(Resource, Debug, Clone, PartialEq, Deserialize)]
pub struct PlayerAnimData {
    /// Under `game/assets/`.
    pub model: String,
    pub loops: LoopSpeeds,
    pub idle_mps: f32,
    pub moving_mps: f32,
    pub blend_s: f32,
    pub back_enter_deg: f32,
    pub back_leave_deg: f32,
    pub legs: LegsData,
    pub aim: AimData,
    pub jump_rate: f32,
    pub land_min_air_s: f32,
    pub land_moving_weight: f32,
    pub land_rate: f32,
    pub reload_weight: f32,
    pub hit_weight: f32,
    pub gun_follow_s: f32,
    pub corpse_s: f32,
    pub lod1_m: f32,
    pub lod_band_m: f32,
    pub hold: HoldData,
    pub springs: SpringData,
    pub first_person: super::fp_arms::FpArmsData,
    /// SCRAP CLAW's claw arm.
    pub claw: super::claw::ClawAnim,
    pub hands: HandsData,
    /// The palm launch: how a robot throws.
    pub palm_throw: super::throw_arm::PalmThrowData,
}

/// How a gun sits in her hands (third person).
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
pub struct HoldData {
    /// The butt goes on her right shoulder joint plus this, in the gun's axes (+X right, +Y up, +Z back).
    pub pocket: (f32, f32, f32),
    /// When her left hand cannot reach the support grip, the gun slides back toward her this far at most.
    pub max_slide_m: f32,
    /// Her arms reach this share of their length at most.
    pub reach: f32,
    /// A gun with no support-hand socket: the left hand cups the right here (the gun's frame: +Z ahead, +X its left).
    pub pistol_support: (f32, f32, f32),
}

/// Each move loop's own speed (m/s): the speed at which it plays at its authored rate with no foot sliding.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
pub struct LoopSpeeds {
    pub walk_mps: f32,
    pub jog_mps: f32,
    pub sprint_mps: f32,
    pub crouch_mps: f32,
}

#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
pub struct LegsData {
    pub max_warp_deg: f32,
    pub follow_per_s: f32,
    pub turn_start_deg: f32,
    pub turn_deg_per_s: f32,
    pub step_weight: f32,
    pub step_hz: f32,
    pub max_twist_deg: f32,
}

#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
pub struct AimData {
    pub pitch_spine: [f32; 3],
    pub pitch_neck: f32,
    pub pitch_head: f32,
    pub lock: f32,
    pub lock_spine: [f32; 3],
    pub max_pitch_deg: f32,
}

const EMBEDDED: &str = include_str!("../../../../assets/data/player_anim.ron");

impl PlayerAnimData {
    /// The copy compiled into the binary.
    pub fn embedded() -> &'static PlayerAnimData {
        static DATA: OnceLock<PlayerAnimData> = OnceLock::new();
        DATA.get_or_init(|| ron::from_str(EMBEDDED).expect("game/assets/data/player_anim.ron is valid"))
    }

    /// From the data folder (so it can be tuned without a rebuild), else the built-in copy.
    pub fn load() -> PlayerAnimData {
        let path = assets_root().join("data").join("player_anim.ron");
        match std::fs::read_to_string(&path).map(|text| ron::from_str::<PlayerAnimData>(&text)) {
            Ok(Ok(d)) => match d.claw.validate() {
                Ok(()) => d,
                Err(e) => {
                    error!("{}: {e}; using the built-in copy", path.display());
                    Self::embedded().clone()
                }
            },
            Ok(Err(e)) => {
                error!("{} is invalid ({e}); using the built-in copy", path.display());
                Self::embedded().clone()
            }
            Err(_) => Self::embedded().clone(),
        }
    }
}

// ---------------------------------------------------------------------------------------------- clips and bones

/// The clips in `rain.glb` (glTF animation names in [`Clip::name`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Clip {
    Idle,
    WalkF,
    WalkB,
    JogF,
    JogB,
    SprintF,
    CrouchIdle,
    CrouchF,
    CrouchB,
    JumpStart,
    Fall,
    Land,
    Slide,
    Death,
    Reload,
    Hit,
}

const N: usize = 16;

impl Clip {
    pub const ALL: [Clip; N] = [
        Clip::Idle,
        Clip::WalkF,
        Clip::WalkB,
        Clip::JogF,
        Clip::JogB,
        Clip::SprintF,
        Clip::CrouchIdle,
        Clip::CrouchF,
        Clip::CrouchB,
        Clip::JumpStart,
        Clip::Fall,
        Clip::Land,
        Clip::Slide,
        Clip::Death,
        Clip::Reload,
        Clip::Hit,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Clip::Idle => "Idle",
            Clip::WalkF => "Walk_F",
            Clip::WalkB => "Walk_B",
            Clip::JogF => "Jog_F",
            Clip::JogB => "Jog_B",
            Clip::SprintF => "Sprint_F",
            Clip::CrouchIdle => "Crouch_Idle",
            Clip::CrouchF => "Crouch_F",
            Clip::CrouchB => "Crouch_B",
            Clip::JumpStart => "Jump_Start",
            Clip::Fall => "Fall",
            Clip::Land => "Land",
            Clip::Slide => "Slide",
            Clip::Death => "Death",
            Clip::Reload => "Reload",
            Clip::Hit => "Hit",
        }
    }

    /// Layered over the legs' clip: only the spine, arms and head (the hips and legs are masked out).
    pub fn upper_body(self) -> bool {
        matches!(self, Clip::Reload | Clip::Hit)
    }

    /// The move loops, which share one cycle, with their own speed.
    fn loop_speed(self, l: &LoopSpeeds) -> Option<f32> {
        match self {
            Clip::WalkF | Clip::WalkB => Some(l.walk_mps),
            Clip::JogF | Clip::JogB => Some(l.jog_mps),
            Clip::SprintF => Some(l.sprint_mps),
            Clip::CrouchF | Clip::CrouchB => Some(l.crouch_mps),
            _ => None,
        }
    }

    fn i(self) -> usize {
        self as usize
    }
}

/// The node names in a body's GLB: the animation root, the chain down to the head, and the sockets. The rig, its
/// sockets and LODs carry the model's prefix (`RAIN_Rig`, `R6_SOCKET_HandR`, `C3_LOD0`) and are found by these
/// suffixes ([`rig_key`]); the bones (UE5 mannequin names) are the same in every body.
pub const RIG_ROOT: &str = "_Rig";
pub const SPINE: [&str; 6] = ["pelvis", "spine_01", "spine_02", "spine_03", "neck_01", "head"];
pub const HAND_R: [&str; 4] = ["clavicle_r", "upperarm_r", "lowerarm_r", "hand_r"];
pub const SOCKET_HAND_R: &str = "_SOCKET_HandR";
pub const HAND_L: [&str; 4] = ["clavicle_l", "upperarm_l", "lowerarm_l", "hand_l"];
/// The support hand's palm on a handguard (weapon axes like the grip's).
pub const SOCKET_HAND_L: &str = "_SOCKET_HandL";
pub const LODS: [&str; 2] = ["_LOD0", "_LOD1"];

/// The key a body's node is found by: the suffix of its rig, socket and LOD nodes (`R6_SOCKET_HandR` is
/// [`SOCKET_HAND_R`], SC2's claw hinges [`super::claw::SOCKET_JAWS`]), any other node's (a bone's) own name. (The
/// bodies' `_SOCKET_Halo` is no longer read: no halo is drawn over players, DIRECTION_LOG 42.)
pub fn rig_key(name: &str) -> &str {
    [RIG_ROOT, SOCKET_HAND_R, SOCKET_HAND_L, LODS[0], LODS[1]]
        .into_iter()
        .chain(super::claw::SOCKET_JAWS)
        .find(|k| name.len() > k.len() && name.ends_with(k))
        .unwrap_or(name)
}

/// The body every frame falls back to when its own model is missing or does not load: the white robot.
pub const FALLBACK_MODEL: &str = "a1";

/// A body model's files under `game/assets/`: `characters/<id>/<id>.glb` (the body, its clips and sockets) and its
/// first-person arms `characters/<id>/<id>_arms.glb`. Rain's come from `player_anim.ron` instead.
pub fn model_files(id: &str) -> (String, String) {
    (format!("characters/{id}/{id}.glb"), format!("characters/{id}/{id}_arms.glb"))
}

/// The model a frame wearing `id` is drawn with: its own if it can be (`usable`), else Rain, else none (capsules).
pub fn pick_model(id: &str, usable: impl Fn(&str) -> bool) -> Option<&str> {
    if usable(id) {
        Some(id)
    } else if usable(FALLBACK_MODEL) {
        Some(FALLBACK_MODEL)
    } else {
        None
    }
}
/// Bones the upper-body layers leave to the legs' clip.
pub const LOWER_BODY: [&str; 16] = [
    "root",
    "pelvis",
    "thigh_l",
    "thigh_twist_01_l",
    "calf_l",
    "calf_twist_01_l",
    "foot_l",
    "ball_l",
    "thigh_r",
    "thigh_twist_01_r",
    "calf_r",
    "calf_twist_01_r",
    "foot_r",
    "ball_r",
    "hair_ponytail_01",
    "hair_strand_01",
];
const LOWER_GROUP: u32 = 0;

/// The path of node names from the top of the scene down to `name`, given each node's parent.
pub fn node_path(parents: &HashMap<String, String>, name: &str) -> Vec<String> {
    let mut path = vec![name.to_string()];
    let mut at = name;
    while let Some(p) = parents.get(at) {
        path.push(p.clone());
        at = p;
        if path.len() > 64 {
            break;
        }
    }
    path.reverse();
    path
}

// ---------------------------------------------------------------------------------------------- the state machine

/// What the body is doing this frame, from replicated state.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AnimInput {
    pub dt: f32,
    pub yaw: f32,
    pub pitch: f32,
    pub mode: MoveMode,
    pub stance: Stance,
    pub sprinting: bool,
    pub vel: Vec3,
    pub dead: bool,
    /// Seconds left of a reload in progress.
    pub reload_left_s: Option<f32>,
    /// Health and shield left, summed: a drop is a hit.
    pub hp: f32,
    /// A mantle's progress, 0..1.
    pub mantle: Option<f32>,
}

/// One body's animation: each clip's weight and time this frame, and the procedural turns.
#[derive(Component, Debug, Clone, PartialEq, Default)]
pub struct AnimState {
    pub weights: [f32; N],
    pub times: [f32; N],
    clock: f32,
    /// The shared move cycle, 0..1.
    pub phase: f32,
    /// How far the legs are turned from the look's yaw (radians, + to her right... about +Y).
    pub legs_yaw: f32,
    last_yaw: Option<f32>,
    pub turning: bool,
    pub backward: bool,
    air_s: f32,
    jump_s: Option<f32>,
    land_s: Option<f32>,
    pub dead_s: Option<f32>,
    /// A reload in progress: (seconds in, seconds it takes).
    reload: Option<(f32, f32)>,
    hit_s: Option<f32>,
    last_hp: Option<f32>,
    /// 0..1: how far the held gun follows her hand instead of the look (sprinting, reloading).
    pub lowered: f32,
}

fn wrap(a: f32) -> f32 {
    (a + PI).rem_euclid(TAU) - PI
}

fn smoothstep(e0: f32, e1: f32, x: f32) -> f32 {
    let t = ((x - e0) / (e1 - e0).max(1e-6)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

impl AnimState {
    pub fn weight(&self, c: Clip) -> f32 {
        self.weights[c.i()]
    }

    pub fn time(&self, c: Clip) -> f32 {
        self.times[c.i()]
    }

    /// The input's velocity in her own frame: (speed on the ground, its direction from the look's yaw, + right).
    fn ground_motion(i: &AnimInput) -> (f32, f32) {
        let local = Quat::from_rotation_y(-i.yaw) * i.vel;
        (Vec2::new(local.x, local.z).length(), local.x.atan2(-local.z))
    }

    /// Advances one frame: timers, the legs' turn, each clip's target weight (cross-faded) and time. `dur` is each
    /// clip's length in seconds.
    pub fn step(&mut self, i: &AnimInput, d: &PlayerAnimData, dur: &[f32; N]) {
        use Clip::*;
        let dt = i.dt.clamp(0.0, 0.25);
        self.clock += dt;
        let (speed, dir) = Self::ground_motion(i);
        let moving = speed > d.idle_mps;
        let grounded = i.mode == MoveMode::Ground;
        let airborne = matches!(i.mode, MoveMode::Air | MoveMode::Jetpack | MoveMode::Zipline);
        let sliding = i.mode == MoveMode::Slide || i.stance == Stance::Slide;

        // Death, hits, reloads.
        self.dead_s = if i.dead { Some(self.dead_s.map_or(0.0, |t| t + dt)) } else { None };
        let hurt = !i.dead && self.last_hp.is_some_and(|h| i.hp < h - 0.5);
        self.last_hp = Some(i.hp);
        self.hit_s = if hurt { Some(0.0) } else { self.hit_s.map(|t| t + dt).filter(|t| *t < dur[Hit.i()]) };
        self.reload = match (i.reload_left_s, self.reload) {
            (Some(_), Some((e, total))) => Some((e + dt, total)),
            (Some(left), None) => Some((0.0, left.max(0.2))),
            (None, _) => None,
        };

        // Take-off and landing.
        if airborne {
            if self.air_s == 0.0 && i.mode == MoveMode::Air && i.vel.y > 0.5 {
                self.jump_s = Some(0.0);
            } else if let Some(j) = self.jump_s.as_mut() {
                *j += dt;
            }
            self.air_s += dt;
            self.land_s = None;
        } else {
            if grounded && self.air_s >= d.land_min_air_s {
                self.land_s = Some(0.0);
            } else if let Some(l) = self.land_s.as_mut() {
                *l += dt;
            }
            if self.land_s.is_some_and(|l| l * d.land_rate >= dur[Land.i()]) {
                self.land_s = None;
            }
            self.air_s = 0.0;
            self.jump_s = None;
        }
        let jumping = self.jump_s.is_some_and(|j| j * d.jump_rate < dur[JumpStart.i()]) && i.vel.y > -1.0;

        // Forward or backward cycle, with some hysteresis around the side.
        if moving {
            let a = dir.abs().to_degrees();
            self.backward = if self.backward { a > d.back_leave_deg } else { a > d.back_enter_deg };
        }

        // The legs' turn from the look.
        let dyaw = self.last_yaw.map_or(0.0, |y| wrap(i.yaw - y));
        self.last_yaw = Some(i.yaw);
        let follow = 1.0 - (-dt * d.legs.follow_per_s).exp();
        let max_warp = d.legs.max_warp_deg.to_radians();
        if i.dead {
            self.turning = false;
        } else if grounded && moving {
            let target = if self.backward { wrap(dir - PI) } else { dir }.clamp(-max_warp, max_warp);
            self.legs_yaw += (target - self.legs_yaw) * follow;
            self.turning = false;
        } else if grounded && !sliding {
            // Planted: the feet keep their place as the look turns, until the twist is too much.
            self.legs_yaw = wrap(self.legs_yaw - dyaw);
            if self.legs_yaw.abs() > d.legs.turn_start_deg.to_radians() {
                self.turning = true;
            }
            if self.turning {
                let step = d.legs.turn_deg_per_s.to_radians() * dt;
                self.legs_yaw =
                    if self.legs_yaw.abs() <= step { 0.0 } else { self.legs_yaw - step * self.legs_yaw.signum() };
                self.turning = self.legs_yaw != 0.0;
            }
        } else {
            self.legs_yaw -= self.legs_yaw * follow;
            self.turning = false;
        }
        let max_twist = d.legs.max_twist_deg.to_radians();
        self.legs_yaw = self.legs_yaw.clamp(-max_twist, max_twist);

        // Target weights.
        let mut t = [0.0f32; N];
        let go = smoothstep(d.idle_mps, d.moving_mps, speed);
        if i.dead {
            t[Death.i()] = 1.0;
        } else if sliding {
            t[Slide.i()] = 1.0;
        } else if i.mode == MoveMode::Mantle || (airborne && jumping) {
            t[JumpStart.i()] = 1.0;
        } else if airborne {
            t[Fall.i()] = 1.0;
        } else {
            let crouch = i.stance == Stance::Crouch;
            let (idle, step) = if crouch { (CrouchIdle, CrouchF) } else { (Idle, WalkF) };
            t[idle.i()] = 1.0 - go;
            if crouch {
                t[if self.backward { CrouchB } else { CrouchF }.i()] = go;
            } else if i.sprinting && !self.backward {
                t[SprintF.i()] = go;
            } else {
                let l = &d.loops;
                let a = ((speed - l.walk_mps) / (l.jog_mps - l.walk_mps).max(1e-3)).clamp(0.0, 1.0);
                let (w, j) = if self.backward { (WalkB, JogB) } else { (WalkF, JogF) };
                t[w.i()] = go * (1.0 - a);
                t[j.i()] = go * a;
            }
            if !moving && self.turning {
                t[idle.i()] *= 1.0 - d.legs.step_weight;
                t[step.i()] += d.legs.step_weight;
            }
            if self.land_s.is_some() {
                let w = if moving { d.land_moving_weight } else { 1.0 };
                t.iter_mut().for_each(|x| *x *= 1.0 - w);
                t[Land.i()] += w;
            }
        }
        if !i.dead {
            if self.reload.is_some() {
                t[Reload.i()] = d.reload_weight;
            }
            if self.hit_s.is_some() {
                t[Hit.i()] = d.hit_weight;
            }
        }
        let k = if d.blend_s > 0.0 { 1.0 - (-dt / d.blend_s).exp() } else { 1.0 };
        for (w, target) in self.weights.iter_mut().zip(t) {
            *w += (target - *w) * k;
            if target == 0.0 && *w < 1e-3 {
                *w = 0.0;
            }
        }

        // The shared move cycle: run speed over the blended loops' stride.
        let (mut wsum, mut stride) = (0.0, 0.0);
        for c in Clip::ALL {
            if let Some(v) = c.loop_speed(&d.loops) {
                let w = self.weights[c.i()];
                wsum += w;
                stride += w * v * dur[c.i()];
            }
        }
        if wsum > 1e-3 {
            let stride = (stride / wsum).max(0.05);
            let rate = if moving {
                speed / stride
            } else if self.turning {
                d.legs.step_hz
            } else {
                0.0
            };
            self.phase = (self.phase + dt * rate).rem_euclid(1.0);
        }

        // Each clip's time.
        for c in Clip::ALL {
            let len = dur[c.i()].max(1e-3);
            self.times[c.i()] = match c {
                Idle | CrouchIdle | Fall => self.clock.rem_euclid(len),
                Slide => 0.0,
                JumpStart => match i.mantle {
                    Some(m) if i.mode == MoveMode::Mantle => m.clamp(0.0, 1.0) * len,
                    _ => (self.jump_s.unwrap_or(0.0) * d.jump_rate).min(len),
                },
                Land => (self.land_s.unwrap_or(len) * d.land_rate).min(len),
                Death => self.dead_s.unwrap_or(0.0).min(len),
                Reload => self.reload.map_or(0.0, |(e, total)| (e / total).clamp(0.0, 1.0) * len),
                Hit => self.hit_s.unwrap_or(len).min(len),
                _ => self.phase * len,
            };
        }

        // The gun lowers with the sprint and the reload.
        let lowered = if i.dead { 0.0 } else { (self.weight(SprintF) + self.reload.map_or(0.0, |_| 1.0)).min(1.0) };
        let k = if d.gun_follow_s > 0.0 { 1.0 - (-dt / d.gun_follow_s).exp() } else { 1.0 };
        self.lowered += (lowered - self.lowered) * k;
    }

    /// How much of her upper body the reload has (0..1): her left hand leaves the gun for it.
    pub fn reload_share(&self, d: &PlayerAnimData) -> f32 {
        (self.weight(Clip::Reload) / d.reload_weight.max(1e-3)).clamp(0.0, 1.0)
    }

    /// How far the upper body is turned so the gun points where she looks: not while it is lowered or she is down.
    pub fn lock(&self, d: &AimData) -> f32 {
        if self.dead_s.is_some() { 0.0 } else { d.lock * (1.0 - self.lowered).clamp(0.0, 1.0) }
    }
}

// ---------------------------------------------------------------------------------------------- the turns

/// The hips', spine's, neck's and head's extra turns (in her own frame: +Y up, -Z ahead, +X right): the hips to
/// the legs' yaw, the spine back to the look and the look's pitch shared down the chain. In [`SPINE`] order.
pub fn bone_turns(legs_yaw: f32, pitch: f32, d: &AimData) -> [Quat; 6] {
    let p = pitch.clamp(-d.max_pitch_deg.to_radians(), d.max_pitch_deg.to_radians());
    let spine =
        |k: usize| Quat::from_rotation_x(p * d.pitch_spine[k]) * Quat::from_rotation_y(-legs_yaw * d.lock_spine[k]);
    [
        Quat::from_rotation_y(legs_yaw),
        spine(0),
        spine(1),
        spine(2),
        Quat::from_rotation_x(p * d.pitch_neck),
        Quat::from_rotation_x(p * d.pitch_head),
    ]
}

/// A bone's new local rotation after turning it by `turn` in the frame its parent's rotation `parent` is in.
pub fn turn_local(parent: Quat, local: Quat, turn: Quat) -> Quat {
    (parent.inverse() * turn * parent * local).normalize()
}

/// A held gun's rotation (the [`HeldGun`] convention: muzzle -Z, up +Y) for a grip socket's rotation in the player's
/// frame. The socket carries the weapon axes as glTF has them, the muzzle along its +Z (Blender's -Y), like the guns'
/// own files, which are turned by [`face_ahead`] when they are spawned; so is the gun here.
pub fn gun_in_socket(socket: Quat) -> Quat {
    socket * face_ahead()
}

/// The turn that brings the gun's forward (`-Z` of `hand`, a gun rotation from [`gun_in_socket`]) onto the look at
/// `pitch`, `lock` of the way.
pub fn gun_lock(hand: Quat, pitch: f32, lock: f32) -> Quat {
    let ahead = hand * Vec3::NEG_Z;
    let look = Vec3::new(0.0, pitch.sin(), -pitch.cos());
    Quat::IDENTITY.slerp(Quat::from_rotation_arc(ahead.normalize(), look), lock.clamp(0.0, 1.0))
}

/// Where the third-person gun sits for a player's body, added to the shoulder pocket and to the right hand's place
/// while the gun is lowered (the gun's axes: +X right, +Y up, +Z back): the frame's `gun_offset` (`frames.ron`) when
/// the body is the frame's own model, the offset of a frame made for that body when another stands in, zero for a
/// body no frame wears or without game data.
pub fn gun_offset(game: Option<&GameData>, loadout: Option<&PlayerLoadout>, worn: &RainBody) -> Vec3 {
    let Some(game) = game else { return Vec3::ZERO };
    let frame = game.frame(loadout.map_or("", |l| l.0.frame.as_str()));
    let fits = |f: &&vetf_sim::frame::FrameSpec| f.model == worn.model;
    Some(frame).filter(fits).or_else(|| game.frames.frames.iter().find(fits)).map_or(Vec3::ZERO, |f| v3(f.gun_offset))
}

/// Where a gun's grip goes so its stock's `butt` (in the gun's frame; `root` is that frame's place under the held
/// gun) rests at her shoulder pocket: the shoulder joint plus `pocket` in the gun's axes, the gun turned `rot`.
pub fn seat(shoulder: Vec3, rot: Quat, root: Affine3A, butt: Vec3, pocket: Vec3) -> Vec3 {
    shoulder + rot * pocket - rot * root.transform_point3(butt)
}

fn v3(t: (f32, f32, f32)) -> Vec3 {
    Vec3::new(t.0, t.1, t.2)
}

/// The product of a chain of local transforms (parent first).
fn chain<'a>(transforms: &Query<&mut Transform>, entities: impl IntoIterator<Item = &'a Entity>) -> Affine3A {
    entities
        .into_iter()
        .filter_map(|e| transforms.get(*e).ok())
        .fold(Affine3A::IDENTITY, |acc, t| acc * t.compute_affine())
}

// ---------------------------------------------------------------------------------------------- loading

/// One body's GLB (Rain or a robot frame's), its scene, and its animation graph once it has loaded.
pub struct RainModel {
    /// Under `game/assets/`.
    path: String,
    gltf: Handle<Gltf>,
    scene: Handle<WorldAsset>,
    graph: Option<RainGraph>,
    failed: bool,
}

/// Every body a frame wears (`frames.ron` `model`), each with its own clips and graph, and Rain (`player_anim.ron`
/// `model`), whom a frame falls back to while its own model is missing or failed to load.
#[derive(Resource, Default)]
pub struct BodyModels {
    models: HashMap<String, RainModel>,
}

impl BodyModels {
    /// Files still loading (`app_tests` lets them finish before it drops an app).
    #[cfg(test)]
    pub(crate) fn loading(&self, server: &AssetServer) -> usize {
        let busy = |m: &&RainModel| server.load_state(&m.gltf).is_loading() || server.load_state(&m.scene).is_loading();
        self.models.values().filter(busy).count()
    }

    /// The body a frame wearing `id` is drawn with ([`pick_model`]): its id and model.
    pub fn get(&self, id: &str) -> Option<(&str, &RainModel)> {
        let usable = |k: &str| self.models.get(k).is_some_and(RainModel::usable);
        let id = pick_model(id, usable)?;
        self.models.get_key_value(id).map(|(k, m)| (k.as_str(), m))
    }
}

#[derive(Clone)]
struct RainGraph {
    handle: Handle<AnimationGraph>,
    nodes: [AnimationNodeIndex; N],
    durations: [f32; N],
}

impl RainModel {
    /// The model can be drawn (not failed to load).
    pub fn usable(&self) -> bool {
        !self.failed
    }

    pub fn scene(&self) -> Handle<WorldAsset> {
        self.scene.clone()
    }

    /// One of her clips as a node of her animation graph (with the graph), once her GLB is in: for bodies that play
    /// one clip at a time outside a match (the ship's visitors), not the match's blend.
    pub fn clip(&self, c: Clip) -> Option<(Handle<AnimationGraph>, AnimationNodeIndex)> {
        let g = self.graph.as_ref()?;
        Some((g.handle.clone(), g.nodes[c.i()]))
    }
}

/// An unfetched Git LFS file is a short text pointer, not a GLB.
pub(crate) fn is_lfs_pointer(bytes: &[u8]) -> bool {
    bytes.starts_with(b"version https://git-lfs")
}

/// A model file can be loaded: it is there and not an unfetched Git LFS pointer (only its start is read).
pub(crate) fn model_file(path: &std::path::Path) -> Result<(), String> {
    use std::io::Read;
    let mut head = Vec::with_capacity(64);
    std::fs::File::open(path)
        .and_then(|f| f.take(64).read_to_end(&mut head))
        .map_err(|e| format!("{}: {e}", path.display()))?;
    if is_lfs_pointer(&head) {
        return Err(format!("{} is a Git LFS pointer (run `git lfs pull`)", path.display()));
    }
    Ok(())
}

/// The bodies to load: Rain (`player_anim.ron` `model`) and every model `frames.ron` names, each once, with its file.
pub fn body_files(data: &PlayerAnimData, frames: &vetf_sim::frame::FramesFile) -> Vec<(String, String)> {
    let mut out = vec![(FALLBACK_MODEL.to_string(), data.model.clone())];
    for f in &frames.frames {
        if !out.iter().any(|(id, _)| *id == f.model) {
            out.push((f.model.clone(), model_files(&f.model).0));
        }
    }
    out
}

/// Loads every body a frame wears (and Rain). A missing file or an unfetched Git LFS pointer is left out: frames
/// wearing it wear Rain ([`BodyModels::get`]).
fn load_rain(mut commands: Commands, server: Res<AssetServer>, data: Res<PlayerAnimData>, game: Option<Res<Data>>) {
    let frames = game.map(|g| g.frames.clone()).unwrap_or_else(|| GameData::embedded().frames.clone());
    let mut models = HashMap::new();
    for (id, path) in body_files(&data, &frames) {
        match model_file(&assets_root().join(&path)) {
            Ok(()) => {
                let model = RainModel {
                    gltf: server.load(path.clone()),
                    scene: server.load(GltfAssetLabel::Scene(0).from_asset(path.clone())),
                    path,
                    graph: None,
                    failed: false,
                };
                models.insert(id, model);
            }
            Err(e) if id == FALLBACK_MODEL => warn!("{e}; frames without their own body stay capsules"),
            Err(e) => warn!("{e}; frames wearing `{id}` wear the white robot"),
        }
    }
    commands.insert_resource(BodyModels { models });
}

/// Once a body's GLB is in: one blend of every clip (the upper-body layers masked off the hips and legs).
fn build_rain_graph(
    models: Option<ResMut<BodyModels>>,
    server: Res<AssetServer>,
    gltfs: Res<Assets<Gltf>>,
    nodes: Res<Assets<GltfNode>>,
    clips: Res<Assets<AnimationClip>>,
    mut graphs: ResMut<Assets<AnimationGraph>>,
) {
    let Some(mut models) = models else { return };
    for (id, model) in models.models.iter_mut() {
        if model.graph.is_some() || model.failed {
            continue;
        }
        if server.load_state(&model.gltf).is_failed() {
            warn!("{} did not load: frames wearing `{id}` wear Rain", model.path);
            model.failed = true;
            continue;
        }
        let Some(gltf) = gltfs.get(&model.gltf) else { continue };
        let mut parents = HashMap::new();
        let mut complete = true;
        for h in &gltf.nodes {
            let Some(node) = nodes.get(h) else {
                complete = false;
                break;
            };
            for c in &node.children {
                if let Some(child) = nodes.get(c) {
                    parents.insert(child.name.clone(), node.name.clone());
                }
            }
        }
        if !complete {
            continue;
        }
        let mut graph = AnimationGraph::new();
        let root = graph.root;
        let mut indices = [root; N];
        let mut durations = [1.0; N];
        let mut ready = true;
        for c in Clip::ALL {
            let Some(clip) = gltf.named_animations.get(c.name()) else {
                warn!("{} has no clip {}: frames wearing `{id}` wear Rain", model.path, c.name());
                model.failed = true;
                ready = false;
                break;
            };
            let Some(asset) = clips.get(clip) else {
                ready = false;
                break;
            };
            durations[c.i()] = asset.duration();
            let mask = if c.upper_body() { 1 << LOWER_GROUP } else { 0 };
            indices[c.i()] = graph.add_clip_with_mask(clip.clone(), mask, 1.0, root);
        }
        if !ready {
            continue;
        }
        for bone in LOWER_BODY {
            let path = node_path(&parents, bone);
            graph.add_target_to_mask_group(AnimationTargetId::from_iter(path.iter()), LOWER_GROUP);
        }
        model.graph = Some(RainGraph { handle: graphs.add(graph), nodes: indices, durations });
        info!("the `{id}` body's animation graph is ready ({} clips)", N);
    }
}

// ---------------------------------------------------------------------------------------------- spawning

/// A body's scene under a player (the scene's root: turned to face -Z like the guns), with the model it is.
#[derive(Component)]
pub struct RainBody {
    pub model: String,
}

/// Her rig, found once her scene is in the world.
#[derive(Component, Debug, Clone)]
pub struct RainRig {
    /// The node with the AnimationPlayer.
    player: Entity,
    /// Her scene root, RAIN_Rig and root: the chain above the hips.
    base: [Entity; 3],
    /// [`SPINE`].
    spine: [Entity; 6],
    /// [`HAND_R`] then the grip socket (below spine_03).
    hand: [Entity; 5],
    /// [`HAND_L`] then the support socket.
    hand_l: [Entity; 5],
    /// Her fingers (right, left), posed round what each hand holds.
    fingers: Option<[HandRig; 2]>,
    /// How her arms roll (right, left).
    rolls: [Option<ArmRoll>; 2],
    /// SCRAP CLAW's claw jaws (the bodies with a claw for a left arm).
    claw: Option<super::claw::ClawRig>,
    /// The feet (right, left): a melee-only frame's free right arm swings opposite the right foot.
    feet: Option<[Entity; 2]>,
    lods: [Entity; 2],
    far: bool,
    graph: bool,
}

impl RainRig {
    /// The right hand's socket (what the palm launch holds hangs there).
    pub fn right_socket(&self) -> Entity {
        self.hand[4]
    }

    /// She is drawn with her distant mesh.
    pub fn far(&self) -> bool {
        self.far
    }
}

/// Spawns the body a frame wearing `id` is drawn with ([`BodyModels::get`]: its own, else Rain) under a player:
/// [`rain_ready`] finds its rig and dresses it in the player's own material. False: no body can be drawn.
pub fn spawn_rain(parent: &mut ChildSpawnerCommands, models: &BodyModels, id: &str) -> bool {
    let Some((id, model)) = models.get(id) else { return false };
    parent
        .spawn((
            RainBody { model: id.to_string() },
            AnimState::default(),
            WorldAssetRoot(model.scene()),
            Transform::from_rotation(face_ahead()),
            Visibility::default(),
        ))
        .observe(rain_ready);
    true
}

impl RainRig {
    /// The right hand's bone.
    pub fn right_hand(&self) -> Entity {
        self.hand[3]
    }
}

/// The body model a player's frame wears (`frames.ron` `model`; an unknown or empty frame is the default frame's).
pub fn frame_model<'a>(game: &'a GameData, loadout: Option<&PlayerLoadout>) -> &'a str {
    game.frame(loadout.map_or("", |l| l.0.frame.as_str())).model.as_str()
}

/// A player whose frame now wears another body (a new loadout, or its model failed to load and Rain stands in)
/// gets that body: the old one goes, the new one is dressed and rigged like the first ([`rain_ready`]).
fn swap_bodies(
    mut commands: Commands,
    game: Res<Data>,
    models: Option<Res<BodyModels>>,
    players: Query<(Entity, Option<&PlayerLoadout>, &Children), With<PlayerVisual>>,
    bodies: Query<&RainBody>,
) {
    let Some(models) = models else { return };
    for (player, loadout, children) in &players {
        let Some((body, worn)) = children.iter().find_map(|c| bodies.get(c).ok().map(|b| (c, b))) else { continue };
        let Some((want, _)) = models.get(frame_model(&game, loadout)) else { continue };
        if worn.model != want {
            commands.entity(body).despawn();
            commands.entity(player).with_children(|p| {
                spawn_rain(p, &models, want);
            });
        }
    }
}

/// Her scene is in: the rig's nodes, the graph on the player node, and her material swapped for the player's own
/// body material (the ally rim, `friend_foe`), built from the GLB's.
#[allow(clippy::too_many_arguments)]
fn rain_ready(
    ready: On<WorldInstanceReady>,
    mut commands: Commands,
    tree: Query<&Children>,
    names: Query<&Name>,
    parents: Query<&ChildOf>,
    transforms: Query<&Transform>,
    meshes: Query<&MeshMaterial3d<StandardMaterial>>,
    looks: Query<&BodyLook>,
    standard: Res<Assets<StandardMaterial>>,
    mut bodies: ResMut<Assets<BodyMaterial>>,
    models: Option<Res<BodyModels>>,
    worn: Query<&RainBody>,
    (data, game): (Res<PlayerAnimData>, Option<Res<Data>>),
) {
    let body = ready.entity;
    let model = worn.get(body).ok().and_then(|b| models.as_deref()?.get(&b.model).map(|(_, m)| m));
    let file = model.map_or("a body's GLB", |m| m.path.as_str());
    let mut found: HashMap<&str, Entity> = HashMap::new();
    let mut materials = Vec::new();
    for e in tree.iter_descendants(body) {
        if let Ok(name) = names.get(e) {
            found.insert(rig_key(name.as_str()), e);
        }
        if let Ok(m) = meshes.get(e) {
            materials.push((e, m.0.clone()));
        }
    }
    let get = |n: &str| found.get(n).copied();
    let all = |ns: &[&str]| ns.iter().map(|n| get(n)).collect::<Option<Vec<_>>>();
    let (Some(player), Some(root), Some(spine), Some(hand), Some(socket), Some(lods)) =
        (get(RIG_ROOT), get("root"), all(&SPINE), all(&HAND_R), get(SOCKET_HAND_R), all(&LODS))
    else {
        warn!("{file} lacks part of the rig (the bones, sockets or LODs the game uses)");
        return;
    };
    let (Some(hl), Some(socket_l)) = (all(&HAND_L), get(SOCKET_HAND_L)) else {
        warn!("{file} lacks the left arm or its socket");
        return;
    };
    let mut rig = RainRig {
        player,
        base: [body, player, root],
        spine: spine.try_into().expect("six spine bones"),
        hand: [hand[0], hand[1], hand[2], hand[3], socket],
        hand_l: [hl[0], hl[1], hl[2], hl[3], socket_l],
        lods: [lods[0], lods[1]],
        far: false,
        graph: false,
        fingers: None,
        rolls: [None, None],
        claw: None,
        feet: None,
    };
    let hand = |side: &str, socket: Entity| {
        HandRig::new(side, socket, get, |e| Some(local_to(e, body, &parents, &transforms)))
            .map(|h| h.with_rest(|e| transforms.get(e).ok().map(|t| t.rotation)))
    };
    rig.fingers = hand("r", socket).zip(hand("l", socket_l)).map(|(r, l)| [r, l]);
    rig.claw = super::claw::ClawRig::new(
        get,
        |e| parents.get(e).ok().map(ChildOf::parent),
        |e| transforms.get(e).ok().copied(),
    );
    rig.feet = get("foot_r").zip(get("foot_l")).map(|(r, l)| [r, l]);
    // Her arms' roll, from the rest pose (she faces +Z below her scene root).
    for (k, (side, arm, sock)) in [("r", &rig.hand, socket), ("l", &rig.hand_l, socket_l)].into_iter().enumerate() {
        let chain = ArmChain { upper: arm[1], lower: arm[2], hand: arm[3], socket: sock, roll: None };
        rig.rolls[k] = ArmRoll::new(
            &chain,
            get(&format!("lowerarm_twist_01_{side}")),
            Vec3::Z,
            data.hands.forearm_twist,
            |e| Some(local_to(e, body, &parents, &transforms)),
            |e| transforms.get(e).ok().map(|t| t.rotation),
        );
    }
    commands.entity(lods[1]).insert(Visibility::Hidden);
    if let Some(graph) = model.and_then(|m| m.graph.as_ref()) {
        commands.entity(player).insert(AnimationGraphHandle(graph.handle.clone()));
        rig.graph = true;
    }
    commands.entity(body).insert(rig);
    if let Some(game) = &game {
        commands.entity(body).insert(super::hit_bones::HitBones::new(game, get));
    }
    commands.entity(body).insert(Springs::new(&data.springs, body, get, &parents, &transforms));
    // The player's own body material, with her baked maps.
    let look = parents.get(body).ok().and_then(|p| looks.get(p.parent()).ok());
    if let Some(look) = look {
        if let Some(src) = materials.first().and_then(|(_, h)| standard.get(h))
            && let Some(mut m) = bodies.get_mut(&look.body)
        {
            m.base = src.clone();
        }
        for (e, _) in materials {
            commands.entity(e).remove::<MeshMaterial3d<StandardMaterial>>().insert(MeshMaterial3d(look.body.clone()));
        }
    }
}

// ---------------------------------------------------------------------------------------------- each frame

/// Health and shield left, summed.
fn hp_total(v: &Vitals) -> f32 {
    Zone::ALL.iter().map(|z| v.health.hp[*z]).sum::<f32>() + v.shield.total()
}

/// Steps each body's animation and plays it: weights and times onto her AnimationPlayer, her LOD, and a dead body
/// kept for `corpse_s` without its gun.
#[allow(clippy::type_complexity, clippy::too_many_arguments)]
fn drive_rain(
    mut commands: Commands,
    time: Res<Time>,
    data: Res<PlayerAnimData>,
    game: Res<Data>,
    models: Option<Res<BodyModels>>,
    camera: Query<&Transform, With<ViewCamera>>,
    players: Query<
        (&PlayerMove, &PlayerLook, &Vitals, Option<&PlayerWeapon>, &Children, Has<Controlled>),
        With<PlayerVisual>,
    >,
    mut bodies: Query<(&ChildOf, &mut AnimState, &mut RainRig, &RainBody)>,
    mut anim: Query<&mut AnimationPlayer>,
    mut vis: Query<&mut Visibility>,
    parts: Query<(), Or<(With<Body>, With<HeldGun>)>>,
) {
    let Some(models) = models else { return };
    let cam = camera.iter().next().map(|t| t.translation);
    let tick = game.tick_dt();
    for (child_of, mut state, mut rig, worn) in &mut bodies {
        // Each body plays its own model's graph (its clips target its own rig).
        let Some(graph) = models.get(&worn.model).and_then(|(_, m)| m.graph.as_ref()) else { continue };
        let Ok((mv, look, vitals, weapon, children, mine)) = players.get(child_of.parent()) else { continue };
        if !rig.graph {
            commands.entity(rig.player).insert(AnimationGraphHandle(graph.handle.clone()));
            rig.graph = true;
        }
        let m = &mv.0;
        let input = AnimInput {
            dt: time.delta_secs(),
            yaw: look.yaw,
            pitch: look.pitch,
            mode: m.mode,
            stance: m.stance,
            sprinting: m.sprinting,
            vel: m.vel,
            dead: vitals.health.dead,
            reload_left_s: weapon.and_then(|w| match w.0.action {
                WeaponAction::Reloading { left, .. } => Some(left as f32 * tick),
                _ => None,
            }),
            hp: hp_total(vitals),
            mantle: m.mantle.map(|mm| mm.t / mm.duration.max(1e-3)),
        };
        state.step(&input, &data, &graph.durations);
        if let Ok(mut player) = anim.get_mut(rig.player) {
            for c in Clip::ALL {
                let node = graph.nodes[c.i()];
                let w = state.weight(c);
                if w > 0.0 {
                    let a = player.play(node);
                    a.pause();
                    a.set_weight(w);
                    a.set_seek_time(state.time(c));
                } else if player.is_playing_animation(node) {
                    player.stop(node);
                }
            }
        }
        // The lighter mesh far away.
        if let Some(cam) = cam {
            let d = cam.distance(m.pos);
            let far = if rig.far { d > data.lod1_m - data.lod_band_m } else { d > data.lod1_m + data.lod_band_m };
            if far != rig.far {
                rig.far = far;
                for (k, e) in rig.lods.iter().enumerate() {
                    if let Ok(mut v) = vis.get_mut(*e) {
                        *v = if (k == 1) == far { Visibility::Inherited } else { Visibility::Hidden };
                    }
                }
            }
        }
        // A dead body stays a while, without its gun (`update_player_visuals` hides the dead).
        if vitals.health.dead && !mine {
            let shown = state.dead_s.is_some_and(|t| t < data.corpse_s);
            if let Ok(mut v) = vis.get_mut(child_of.parent()) {
                v.set_if_neq(if shown { Visibility::Inherited } else { Visibility::Hidden });
            }
        }
        for c in children.iter().filter(|c| parts.contains(*c)) {
            if let Ok(mut v) = vis.get_mut(c) {
                v.set_if_neq(if vitals.health.dead { Visibility::Hidden } else { Visibility::Inherited });
            }
        }
    }
}

/// After the animation, before transforms propagate: the hips and spine turned (legs to the move direction, the
/// look's pitch), the upper body turned so the gun points along the look, then the held gun in her hand.
#[allow(clippy::type_complexity, clippy::too_many_arguments)]
fn pose_rain(
    data: Res<PlayerAnimData>,
    game: Option<Res<Data>>,
    players: Query<
        (
            &PlayerLook,
            Option<&PlayerLoadout>,
            Option<&PlayerItems>,
            Option<&crate::boss::view::BossArm>,
            Option<&super::throw_arm::ThrowArm>,
            &Children,
        ),
        With<PlayerVisual>,
    >,
    bodies: Query<(Entity, &ChildOf, &RainRig, &AnimState, &RainBody)>,
    guns: Query<(), With<HeldGun>>,
    tree: Query<&Children>,
    grips: Query<&GunGrips>,
    parents: Query<&ChildOf>,
    refill: (Option<Res<super::port::PortLook>>, Query<(&FuelPort, Entity)>, Query<&RefillArms>),
    mut transforms: Query<&mut Transform>,
) {
    let aim = &data.aim;
    let (port_look, ports, refills) = refill;
    for (root, child_of, rig, state, worn) in &bodies {
        let Ok((look, loadout, items, boss_arm, thrown, children)) = players.get(child_of.parent()) else { continue };
        // A frame whose left arm is a claw (SCRAP CLAW): its left arm is its own, never on the gun; melee only, it
        // holds no gun at all (its right arm swings free with the clip).
        let spec = game.as_deref().map(|d| d.frame(loadout.map_or("", |l| l.0.frame.as_str())));
        let one_handed = spec.is_some_and(|f| f.claw_arm());
        let melee = spec.is_some_and(|f| f.melee_only());
        let tick_hz = game.as_deref().map_or(60, |d| (1.0 / d.tick_dt()).round() as u32);
        let claw_state = items.map(|i| i.0.claw).unwrap_or_default();
        if state.dead_s.is_some() {
            continue; // the death clip as it is; her gun is hidden (`drive_rain`)
        }
        let pitch = look.pitch.clamp(-aim.max_pitch_deg.to_radians(), aim.max_pitch_deg.to_radians());
        // 1. The legs' yaw and the look's pitch, down the chain; SCRAP CLAW's speed burst leans the spine forward (as
        // looking further down would), the neck and head keep the look.
        let mut turns = bone_turns(state.legs_yaw, pitch, aim);
        let lean = if spec.is_some_and(|f| f.claw_abilities().is_some()) {
            super::claw::burst_lean(&data.claw, &claw_state, tick_hz)
        } else {
            0.0
        };
        if lean > 0.0 {
            let leaned = bone_turns(state.legs_yaw, pitch - lean, aim);
            turns[1..4].copy_from_slice(&leaned[1..4]);
        }
        let mut parent = chain(&transforms, &rig.base).to_scale_rotation_translation().1;
        for (k, e) in rig.spine.iter().enumerate() {
            let Ok(mut t) = transforms.get_mut(*e) else { break };
            t.rotation = turn_local(parent, t.rotation, turns[k]);
            parent *= t.rotation;
        }
        // 2. The gun in her hands onto the look, shared over the spine (no gun, no lock: melee only).
        let lock = if melee { 0.0 } else { state.lock(aim) };
        let upper = |transforms: &Query<&mut Transform>| {
            chain(transforms, rig.base.iter().chain(&rig.spine[..4]).chain(&rig.hand))
        };
        if lock > 0.0 {
            let hand = gun_in_socket(upper(&transforms).to_scale_rotation_translation().1);
            let fix = gun_lock(hand, pitch, lock);
            let mut parent =
                chain(&transforms, rig.base.iter().chain(&rig.spine[..1])).to_scale_rotation_translation().1;
            for (k, e) in rig.spine[1..4].iter().enumerate() {
                let Ok(mut t) = transforms.get_mut(*e) else { break };
                t.rotation = turn_local(parent, t.rotation, Quat::IDENTITY.slerp(fix, aim.lock_spine[k]));
                parent *= t.rotation;
            }
        }
        // 3. The gun and her hands on it.
        let (_, socket, hand_pos) = upper(&transforms).to_scale_rotation_translation();
        let hand_rot = gun_in_socket(socket);
        let Some(gun) = children.iter().find(|c| guns.contains(*c)) else { continue };
        let Ok(gun_t) = transforms.get(gun).copied() else { continue };
        // `update_player_visuals` turned it to the look, with the mag check's and dry fire's turns after.
        let along = Quat::from_rotation_x(look.pitch);
        let turns = along.inverse() * gun_t.rotation;
        let rot = along.slerp(hand_rot, state.lowered) * turns;
        // Its root (the gun's frame under the held gun) with where it wants hands, once measured.
        let measured = tree.get(gun).ok().into_iter().flatten().find_map(|r| {
            let g = grips.get(*r).ok()?;
            Some((*r, transforms.get(*r).ok()?.compute_affine(), g))
        });
        let hands = &data.hands;
        // Each hand's grip kind: its socket's place from the gun's socket, and its fingers.
        let kinds = measured.map(|(_, _, g)| (hands.grip(&g.right_kind, true), hands.grip(&g.support_kind, false)));
        // The support socket (where it is now: it can ride a pump) and the left hand's socket on it.
        let support = measured.map(|(e, _, g)| {
            support_frame(g, e, &transforms, &parents)
                .unwrap_or_else(|| Affine3A::from_translation(v3(data.hold.pistol_support)))
                * kinds.map_or(Affine3A::IDENTITY, |k| grip_place(k.1))
        });
        let hold = &data.hold;
        // The upper arms' parents (the clavicles) in her frame.
        let base_r = chain(&transforms, rig.base.iter().chain(&rig.spine[..4]).chain(&rig.hand[..1]));
        let base_l = chain(&transforms, rig.base.iter().chain(&rig.spine[..4]).chain(&rig.hand_l[..1]));
        let right = ArmChain {
            upper: rig.hand[1],
            lower: rig.hand[2],
            hand: rig.hand[3],
            socket: rig.hand[4],
            roll: rig.rolls[0],
        };
        let left = ArmChain {
            upper: rig.hand_l[1],
            lower: rig.hand_l[2],
            hand: rig.hand_l[3],
            socket: rig.hand_l[4],
            roll: rig.rolls[1],
        };
        let (limb_r, limb_l) =
            (arm_limb(&transforms, base_r, &right, None), arm_limb(&transforms, base_l, &left, None));
        // The claw arm: hanging, or through a swipe, or raised as the guard; its jaws open and shut.
        if one_handed && let Some(l) = limb_l {
            let swipe = spec.and_then(|f| f.claw()).map(|c| c.swipe);
            let (since, after) = match (swipe, items) {
                (Some(sw), Some(it)) => super::claw::claw_clock(&it.0.claw, &sw, tick_hz),
                _ => (None, None),
            };
            let motion = super::claw::claw_motion(&data.claw, &swipe.unwrap_or(super::claw::RESTING), since, after);
            let swing_at = l.shoulder + motion.place(|k| data.claw.third_person(k));
            let arm_l = rig.base.iter().chain(&rig.spine[..4]).chain(&rig.hand_l[..4]);
            let hand_bone = chain(&transforms, arm_l).to_scale_rotation_translation().1;
            let (_, hand_rot, hand_at) = chain(&transforms, rig.base.iter().chain(&rig.spine[..4]).chain(&rig.hand_l))
                .to_scale_rotation_translation();
            let swing_turn = super::claw::reach_turn(hand_rot, hand_at - l.shoulder, swing_at - l.shoulder);
            // The guard: up in front, the claw (along the hand bone) pointing along `guard_dir`.
            let up = spec.map_or(0.0, |f| super::claw::guard_blend(&claw_state, f, tick_hz));
            let (guard_at, guard_dir) = data.claw.guard_place(false);
            let guard_turn = super::claw::reach_turn(hand_rot, hand_bone * Vec3::Y, guard_dir);
            let at = swing_at.lerp(l.shoulder + guard_at, up);
            let target = Affine3A::from_rotation_translation(swing_turn.slerp(guard_turn, up), at);
            let pole = l.elbow + v3(data.claw.pole).lerp(v3(data.claw.guard_pole), up);
            reach(&mut transforms, base_l, &left, target, pole, 1.0, None);
            if let Some(claw) = &rig.claw {
                claw.pose(&mut transforms, motion.jaw_deg + (data.claw.guard_deg - motion.jaw_deg) * up);
            }
        }
        // The palm launch: the right arm is the throw's, its fingers open; a gun stays tucked in the left hand.
        let launch = |transforms: &mut Query<&mut Transform>| {
            let (Some(t), Some(r)) = (thrown, limb_r) else { return };
            super::throw_arm::reach_throw(transforms, base_r, &right, &r, pitch, t, &data.palm_throw);
            if let (Some(fingers), Some(p)) = (&rig.fingers, data.hands.pose(&data.palm_throw.fingers)) {
                fingers[0].apply(transforms, p, t.w);
            }
        };
        // Melee only: no gun to seat and no hand on one. Rain's clips hold a rifle (her right hand hardly moves), so the
        // free right arm hangs and swings opposite the right foot (fore and aft in the stride), fingers relaxed.
        if melee {
            if let (Some(r), Some(feet)) = (limb_r, rig.feet) {
                let foot = |e: Entity| {
                    let mut path: Vec<Entity> = vec![e];
                    let mut at = e;
                    // Up to the body's scene root (its turn included: the player's axes, as the hands' chains).
                    while let Ok(p) = parents.get(at) {
                        at = p.parent();
                        path.push(at);
                        if at == rig.base[0] {
                            break;
                        }
                    }
                    path.reverse();
                    chain(&transforms, path.iter()).translation.z
                };
                let stride = foot(feet[0]) - foot(feet[1]);
                let size = spec.map_or(1.0, |f| f.scale);
                let hangs = super::claw::free_arm(&data.claw, stride) * size;
                // A boss's arm goes where his hook does (`boss::view`).
                let at = r.shoulder + boss_arm.map_or(hangs, |a| hangs.lerp(a.at * size, a.k));
                let hand_rot = chain(&transforms, rig.base.iter().chain(&rig.spine[..4]).chain(&rig.hand))
                    .to_scale_rotation_translation()
                    .1;
                let hand_bone = chain(&transforms, rig.base.iter().chain(&rig.spine[..4]).chain(&rig.hand[..4]))
                    .to_scale_rotation_translation()
                    .1;
                let turn = super::claw::reach_turn(hand_rot, hand_bone * Vec3::Y, at - r.shoulder);
                let target = Affine3A::from_rotation_translation(turn, at);
                reach(&mut transforms, base_r, &right, target, r.elbow + v3(data.claw.free_pole), 1.0, None);
                if let (Some(fingers), Some(p)) = (&rig.fingers, data.hands.pose(&data.hands.reload_pose)) {
                    fingers[0].apply(&mut transforms, p, 1.0);
                }
                // No claw on the left either (a boss): that arm hangs and swings the other way.
                if let Some(l) = limb_l.filter(|_| !one_handed) {
                    let hangs = super::claw::free_arm(&data.claw, -stride) * size * Vec3::new(-1.0, 1.0, 1.0);
                    let (rot, bone) = (
                        chain(&transforms, rig.base.iter().chain(&rig.spine[..4]).chain(&rig.hand_l)),
                        chain(&transforms, rig.base.iter().chain(&rig.spine[..4]).chain(&rig.hand_l[..4])),
                    );
                    let (rot, bone) = (rot.to_scale_rotation_translation().1, bone.to_scale_rotation_translation().1);
                    let turn = super::claw::reach_turn(rot, bone * Vec3::Y, hangs);
                    let target = Affine3A::from_rotation_translation(turn, l.shoulder + hangs);
                    let pole = l.elbow + v3(data.claw.free_pole) * Vec3::new(-1.0, 1.0, 1.0);
                    reach(&mut transforms, base_l, &left, target, pole, 1.0, None);
                }
            }
            // His hook is out on its wire: not in his hand as well.
            if let Some(a) = boss_arm
                && let Ok(mut t) = transforms.get_mut(rig.hand[3])
            {
                t.scale = Vec3::splat(if a.empty { 1e-3 } else { 1.0 });
            }
            launch(&mut transforms);
            continue;
        }
        let mut pos = hand_pos;
        let offset = gun_offset(game.as_deref().map(|d| d.0.as_ref()), loadout, worn);
        // Whether the right hand follows a lowered gun moved off it (a robot's offset).
        let mut follows = false;
        // A stock: its butt at her right shoulder (out on a robot's shoulder plate), slid back if her left hand cannot
        // reach the support grip.
        if let (Some((_, root, g)), Some(r)) = (measured, limb_r)
            && let Some(butt) = g.butt
        {
            let mut at = seat(r.shoulder, rot, root, butt, v3(hold.pocket) + offset);
            if let (Some(l), Some(limb), false) = (support, limb_l, one_handed) {
                let grip = (Affine3A::from_rotation_translation(rot, at) * root * l).translation;
                let over = Vec3::from(grip).distance(limb.shoulder) - limb.reach() * hold.reach;
                if over > 0.0 {
                    at += rot * Vec3::Z * over.min(hold.max_slide_m);
                }
            }
            // Lowered (sprint, reload) it follows her right hand, moved by the same offset so a robot's stock stays
            // out of its chest; the hand then follows the gun.
            pos = at.lerp(hand_pos + rot * offset, state.lowered);
            follows = offset != Vec3::ZERO;
        }
        // A refuel: the gun hangs on its sling meanwhile.
        let refill = refills.get(root).ok().filter(|r| r.amount() > 0.0 && !one_handed);
        let refill = refill.zip(port_look.as_deref()).zip(ports.iter().find(|(p, _)| p.body == root));
        let mut rot = rot;
        if let (Some(((refill, look), _)), Some(r)) = (refill, limb_r) {
            let (at, turn) = look.sling.place(r.shoulder);
            pos = pos.lerp(at, refill.amount());
            rot = rot.slerp(turn, refill.amount());
        }
        if let Ok(mut t) = transforms.get_mut(gun) {
            t.translation = pos;
            t.rotation = rot;
        }
        let (Some((_, root, _)), Some((grip_r, grip_l)), Some(support), Some(r), Some(l)) =
            (measured, kinds, support, limb_r, limb_l)
        else {
            continue;
        };
        let frame = Affine3A::from_rotation_translation(rot, pos) * root;
        // The right hand on the grip (the gun's origin), the left on its support socket; elbows down.
        let w_r = if follows { 1.0 } else { 1.0 - state.lowered };
        // The left hand on the support, unless it is busy reloading, or a claw.
        let w_l = if one_handed { 0.0 } else { 1.0 - state.reload_share(&data) };
        let pole_r = r.elbow + Vec3::new(0.1, -0.3, 0.0);
        reach(&mut transforms, base_r, &right, frame * grip_place(grip_r), pole_r, w_r, None);
        if !one_handed {
            reach(&mut transforms, base_l, &left, frame * support, l.elbow + Vec3::new(-0.1, -0.3, 0.0), w_l, None);
        }
        // Her fingers round the grip and the support.
        if let Some(fingers) = &rig.fingers {
            for (hand, (pose, w)) in fingers.iter().zip([(&grip_r.pose, w_r), (&grip_l.pose, w_l)]) {
                if let Some(p) = hands.pose(pose) {
                    hand.apply(&mut transforms, p, w);
                }
            }
        }
        if let Some(((refill, look), (port, at))) = refill {
            // Its places from the shoulders, in her frame.
            let from = |p: (f32, f32, f32), s: Vec3| (s + v3(p)).into();
            let k = &look.third_person;
            let show = RefillReach {
                hand: from(k.hand, l.shoulder),
                look_at: from(k.look_at, l.shoulder),
                from: from(k.from, r.shoulder),
                ..*k
            };
            let fingers = |k: usize| rig.fingers.as_ref().map(|f| &f[k]);
            let limbs = (
                RefillLimb { parent: base_l, arm: &left, hang: None, shoulder: l.shoulder, fingers: fingers(1) },
                RefillLimb { parent: base_r, arm: &right, hang: None, shoulder: r.shoulder, fingers: fingers(0) },
            );
            let poses = (hands.pose(&hands.reload_pose), hands.pose(&look.hold.grip.pose));
            pose_refill(&mut transforms, look, &show, refill, (at, port.vial.map(|v| v.1)), limbs, poses);
        }
        launch(&mut transforms);
    }
}

#[cfg(test)]
mod tests {
    use super::super::rain_ik::{butt_of, kind_of};
    use super::*;
    use crate::weapon_models::{GunKey, ModelData};

    fn data() -> &'static PlayerAnimData {
        PlayerAnimData::embedded()
    }

    /// Clip lengths like the export's (seconds).
    fn durations() -> [f32; N] {
        let mut d = [1.0; N];
        for (c, s) in [
            (Clip::Idle, 2.5),
            (Clip::WalkF, 1.333),
            (Clip::WalkB, 1.333),
            (Clip::JogF, 0.933),
            (Clip::JogB, 0.933),
            (Clip::SprintF, 0.667),
            (Clip::CrouchIdle, 2.933),
            (Clip::CrouchF, 2.0),
            (Clip::CrouchB, 2.0),
            (Clip::JumpStart, 1.233),
            (Clip::Fall, 2.5),
            (Clip::Land, 1.267),
            (Clip::Slide, 0.033),
            (Clip::Death, 2.4),
            (Clip::Reload, 1.8),
            (Clip::Hit, 0.333),
        ] {
            d[c.i()] = s;
        }
        d
    }

    fn input() -> AnimInput {
        AnimInput {
            dt: 1.0 / 60.0,
            yaw: 0.0,
            pitch: 0.0,
            mode: MoveMode::Ground,
            stance: Stance::Stand,
            sprinting: false,
            vel: Vec3::ZERO,
            dead: false,
            reload_left_s: None,
            hp: 400.0,
            mantle: None,
        }
    }

    /// Runs `secs` of frames with the same input.
    fn run(s: &mut AnimState, i: &AnimInput, secs: f32) {
        for _ in 0..(secs * 60.0).round() as usize {
            s.step(i, data(), &durations());
        }
    }

    /// Velocity `speed` m/s toward `deg` degrees from where she looks (0 ahead, 90 her right) at yaw `yaw`.
    fn moving(yaw: f32, deg: f32, speed: f32) -> Vec3 {
        let local = Vec3::new(deg.to_radians().sin(), 0.0, -deg.to_radians().cos()) * speed;
        Quat::from_rotation_y(yaw) * local
    }

    /// The clip with the most weight.
    fn top(s: &AnimState) -> Clip {
        *Clip::ALL.iter().max_by(|a, b| s.weight(**a).total_cmp(&s.weight(**b))).unwrap()
    }

    #[test]
    fn the_data_file_parses_with_sane_numbers() {
        let d = data();
        assert_eq!(*d, ron::from_str::<PlayerAnimData>(EMBEDDED).unwrap());
        let l = d.loops;
        assert!(0.0 < l.crouch_mps && l.walk_mps < l.jog_mps && l.jog_mps < l.sprint_mps, "{l:?}");
        assert!(d.idle_mps < d.moving_mps && d.back_leave_deg < 90.0 && d.back_enter_deg > 90.0);
        let a = d.aim;
        let pitch: f32 = a.pitch_spine.iter().sum::<f32>() + a.pitch_neck + a.pitch_head;
        assert!((pitch - 1.0).abs() < 0.05, "the pitch shares sum to about 1: {pitch}");
        assert!((a.lock_spine.iter().sum::<f32>() - 1.0).abs() < 1e-4, "the lock's shares sum to 1");
        assert!((0.0..=1.0).contains(&a.lock) && d.corpse_s > 0.0 && d.lod1_m > d.lod_band_m);
        assert_eq!(d.model, "characters/a1/a1.glb");
    }

    /// Still: idle. Walking pace: mostly the walk; jog pace: mostly the jog; sprinting: the sprint; crouched: the crouch
    /// loops; the backward cycles when backing up.
    #[test]
    fn the_clip_follows_the_movement() {
        let mut s = AnimState::default();
        run(&mut s, &input(), 0.5);
        assert_eq!(top(&s), Clip::Idle);
        let speed = |v: f32, deg: f32| AnimInput { vel: moving(0.0, deg, v), ..input() };
        run(&mut s, &speed(1.2, 0.0), 0.6);
        assert_eq!(top(&s), Clip::WalkF);
        run(&mut s, &speed(4.8, 0.0), 0.6);
        assert_eq!(top(&s), Clip::JogF, "{:?}", s.weights);
        run(&mut s, &AnimInput { sprinting: true, ..speed(7.0, 0.0) }, 0.6);
        assert_eq!(top(&s), Clip::SprintF);
        run(&mut s, &speed(4.08, 180.0), 0.6);
        assert_eq!(top(&s), Clip::JogB, "backing up: {:?}", s.weights);
        assert!(s.backward);
        let crouched = |v: f32, deg: f32| AnimInput { stance: Stance::Crouch, ..speed(v, deg) };
        run(&mut s, &crouched(0.0, 0.0), 0.6);
        assert_eq!(top(&s), Clip::CrouchIdle);
        run(&mut s, &crouched(2.4, 0.0), 0.6);
        assert_eq!(top(&s), Clip::CrouchF);
        // Weights stay a blend: never negative, the base layer sums to 1 once settled.
        let base: f32 = Clip::ALL.iter().filter(|c| !c.upper_body()).map(|c| s.weight(*c)).sum();
        assert!((base - 1.0).abs() < 0.02, "{base}");
        assert!(s.weights.iter().all(|w| *w >= 0.0));
    }

    /// The air, a slide, a mantle, the landing and death each have their clip.
    #[test]
    fn jumps_slides_landings_and_death() {
        let mut s = AnimState::default();
        run(&mut s, &input(), 0.3);
        let jump = AnimInput { mode: MoveMode::Air, vel: Vec3::new(0.0, 6.0, 0.0), ..input() };
        run(&mut s, &jump, 0.3);
        assert_eq!(top(&s), Clip::JumpStart);
        assert!(s.time(Clip::JumpStart) > 0.0, "the take-off plays from the jump");
        run(&mut s, &AnimInput { vel: Vec3::new(0.0, -8.0, 0.0), ..jump }, 0.5);
        assert_eq!(top(&s), Clip::Fall, "falling");
        run(&mut s, &input(), 0.15);
        assert_eq!(top(&s), Clip::Land, "landing after a real fall");
        run(&mut s, &input(), 2.0);
        assert_eq!(top(&s), Clip::Idle, "and back to standing");
        run(&mut s, &AnimInput { mode: MoveMode::Jetpack, ..input() }, 0.4);
        assert_eq!(top(&s), Clip::Fall, "the jetpack hangs in the fall pose");
        run(
            &mut s,
            &AnimInput { mode: MoveMode::Slide, stance: Stance::Slide, vel: Vec3::NEG_Z * 9.0, ..input() },
            0.4,
        );
        assert_eq!(top(&s), Clip::Slide);
        run(&mut s, &AnimInput { dead: true, ..input() }, 0.5);
        assert_eq!(top(&s), Clip::Death);
        assert!((s.time(Clip::Death) - 0.5).abs() < 0.05, "the death clip plays from the death");
        assert!(s.dead_s.is_some());
        run(&mut s, &input(), 0.1);
        assert!(s.dead_s.is_none(), "a respawn ends it");
    }

    /// A reload and a hit are upper-body layers: they come in over the legs' clip (which keeps its weight) and go
    /// when they are done.
    #[test]
    fn reloads_and_hits_layer_over_the_legs() {
        let d = data();
        let mut s = AnimState::default();
        let jog = AnimInput { vel: moving(0.0, 0.0, 4.8), ..input() };
        run(&mut s, &jog, 0.5);
        run(&mut s, &AnimInput { reload_left_s: Some(2.0), ..jog }, 0.5);
        assert!(s.weight(Clip::Reload) > d.reload_weight * 0.9, "{:?}", s.weights);
        assert!(s.weight(Clip::JogF) > 0.5, "the legs keep jogging");
        let t = s.time(Clip::Reload);
        assert!((t - 0.5 / 2.0 * 1.8).abs() < 0.05, "the clip runs over the reload's own time: {t}");
        assert!(s.lowered > 0.9, "the gun follows the hands while reloading");
        run(&mut s, &jog, 0.6);
        assert!(s.weight(Clip::Reload) < 0.1, "faded out: {}", s.weight(Clip::Reload));
        assert!(s.lowered < 0.1);
        run(&mut s, &AnimInput { hp: 350.0, ..jog }, 0.1);
        assert!(s.weight(Clip::Hit) > 0.5, "a drop in health or shield flinches");
        run(&mut s, &AnimInput { hp: 350.0, ..jog }, 0.6);
        assert!(s.weight(Clip::Hit) < 0.1, "for the flinch's length: {}", s.weight(Clip::Hit));
        assert!(Clip::Reload.upper_body() && Clip::Hit.upper_body() && !Clip::JogF.upper_body());
    }

    /// No foot skating: a loop's cycle advances by run speed over its own stride, so the planted foot moves back at
    /// exactly the run speed, at any speed the loadout gives.
    #[test]
    fn the_cycle_keeps_pace_with_the_run() {
        let d = data();
        let dur = durations();
        for (v, sprint, clip) in [(4.8, false, Clip::JogF), (4.08, false, Clip::JogF), (7.0, true, Clip::SprintF)] {
            let mut s = AnimState::default();
            let i = AnimInput { vel: moving(0.0, 0.0, v), sprinting: sprint, ..input() };
            run(&mut s, &i, 2.0);
            let before = s.phase;
            s.step(&i, d, &dur);
            let advanced = (s.phase - before).rem_euclid(1.0);
            // At the settled blend, cycles per second x stride per cycle = speed.
            let stride: f32 = {
                let (mut w, mut st) = (0.0, 0.0);
                for c in Clip::ALL {
                    if let Some(sp) = c.loop_speed(&d.loops) {
                        w += s.weight(c);
                        st += s.weight(c) * sp * dur[c.i()];
                    }
                }
                st / w
            };
            let ground = advanced * 60.0 * stride;
            assert!((ground - v).abs() < 0.05, "{clip:?} at {v}: the foot moves {ground} m/s");
            assert!(s.weight(clip) > 0.5);
        }
    }

    /// Strafing turns the legs to the move direction (the upper body is turned back by the spine turns); moving
    /// back-left uses the backward cycle with the legs turned the other way.
    #[test]
    fn strafing_turns_the_legs() {
        let mut s = AnimState::default();
        run(&mut s, &AnimInput { vel: moving(0.3, 90.0, 4.8), yaw: 0.3, ..input() }, 1.0);
        assert!((s.legs_yaw - 90f32.to_radians()).abs() < 0.05, "right strafe: {}", s.legs_yaw.to_degrees());
        assert!(!s.backward);
        run(&mut s, &AnimInput { vel: moving(0.3, -135.0, 4.0), yaw: 0.3, ..input() }, 1.0);
        assert!(s.backward);
        assert!((s.legs_yaw - 45f32.to_radians()).abs() < 0.05, "back-left: {}", s.legs_yaw.to_degrees());
        // The spine's yaw shares undo the legs' turn: the chest faces the look.
        let turns = bone_turns(s.legs_yaw, 0.0, &data().aim);
        let chest = turns[0] * turns[1] * turns[2] * turns[3];
        assert!((chest * Vec3::NEG_Z).abs_diff_eq(Vec3::NEG_Z, 1e-4), "{}", chest * Vec3::NEG_Z);
    }

    /// Standing still, small turns of the look leave the feet planted (the legs keep their world yaw); past the
    /// threshold they step around to the look and the walk cycle plays in place meanwhile.
    #[test]
    fn turning_in_place_keeps_the_feet_planted() {
        let d = data();
        let mut s = AnimState::default();
        run(&mut s, &input(), 0.2);
        let start = d.legs.turn_start_deg.to_radians();
        let mut yaw = 0.0;
        for _ in 0..20 {
            yaw += start * 0.9 / 20.0;
            s.step(&AnimInput { yaw, ..input() }, d, &durations());
            // the legs' world yaw = look yaw + legs_yaw stays where it was
            assert!((yaw + s.legs_yaw).abs() < 1e-4, "feet turned: {}", (yaw + s.legs_yaw).to_degrees());
        }
        assert!(!s.turning);
        yaw += start * 0.3;
        s.step(&AnimInput { yaw, ..input() }, d, &durations());
        assert!(s.turning, "past the threshold she steps around");
        run(&mut s, &AnimInput { yaw, ..input() }, 0.1);
        assert!(s.weight(Clip::WalkF) > 0.2, "stepping in place");
        run(&mut s, &AnimInput { yaw, ..input() }, 1.0);
        assert!(!s.turning && s.legs_yaw.abs() < 1e-4, "caught up with the look");
        assert!(s.weight(Clip::WalkF) < 0.01);
    }

    /// The aim offset: the look's pitch shared down the spine, neck and head adds up to the pitch (the head looks
    /// where she looks), and each bone's turn is made in her frame whatever its parent's rotation.
    #[test]
    fn the_look_bends_the_spine() {
        let a = data().aim;
        for pitch in [-1.0f32, -0.4, 0.0, 0.5, 1.2] {
            let turns = bone_turns(0.0, pitch, &a);
            let head = turns.iter().fold(Quat::IDENTITY, |acc, t| acc * *t);
            let want = pitch.clamp(-a.max_pitch_deg.to_radians(), a.max_pitch_deg.to_radians());
            let got = (head * Vec3::NEG_Z).y.asin();
            assert!((got - want).abs() < 0.06, "pitch {pitch}: head at {got}");
        }
        // turn_local: turning a bone by T in her frame turns its model rotation by exactly T.
        let parent = Quat::from_euler(EulerRot::YXZ, 0.7, -0.3, 0.2);
        let local = Quat::from_euler(EulerRot::YXZ, -0.2, 0.4, 0.1);
        let turn = Quat::from_rotation_x(0.3) * Quat::from_rotation_y(-0.5);
        let after = parent * turn_local(parent, local, turn);
        assert!(after.abs_diff_eq(turn * parent * local, 1e-5));
    }

    /// The gun lock turns the hands' gun onto the look exactly at full lock, and not at all at none.
    #[test]
    fn the_lock_points_the_gun_along_the_look() {
        let hand = Quat::from_euler(EulerRot::YXZ, 0.3, -0.5, 0.2);
        for pitch in [-0.8f32, 0.0, 0.6] {
            let fix = gun_lock(hand, pitch, 1.0);
            let ahead = fix * hand * Vec3::NEG_Z;
            assert!(ahead.abs_diff_eq(Vec3::new(0.0, pitch.sin(), -pitch.cos()), 1e-4), "{pitch}: {ahead}");
            assert!(gun_lock(hand, pitch, 0.0).abs_diff_eq(Quat::IDENTITY, 1e-6));
        }
        let mut s = AnimState::default();
        assert!((s.lock(&data().aim) - data().aim.lock).abs() < 1e-6);
        s.lowered = 1.0;
        assert_eq!(s.lock(&data().aim), 0.0, "a lowered gun follows her hands");
    }

    /// A rig like hers in the world (glTF axes: +Y up, she faces +Z, under a scene root turned to face -Z): the
    /// hips, spine, and right arm with its grip socket pointing `hand_down` below level.
    fn rig_world(world: &mut World, pitch: f32, hand_down: f32) -> (Entity, Entity, Entity, RainRig) {
        let mut at = |parent: Option<Entity>, t: Transform| {
            let mut e = world.spawn(t);
            if let Some(p) = parent {
                e.insert(ChildOf(p));
            }
            e.id()
        };
        let player = at(None, Transform::default());
        let body = at(Some(player), Transform::default());
        let gun = at(Some(player), Transform::from_rotation(Quat::from_rotation_x(pitch)));
        let scene = at(Some(player), Transform::from_rotation(face_ahead()));
        let rig = at(Some(scene), Transform::default());
        let root = at(Some(rig), Transform::default());
        let mut parent = root;
        let mut spine = [root; 6];
        for (k, y) in [0.9, 0.12, 0.14, 0.14, 0.12, 0.1].into_iter().enumerate() {
            parent = at(Some(parent), Transform::from_xyz(0.0, y, 0.0));
            spine[k] = parent;
        }
        let mut hand = [root; 5];
        let mut p = spine[3];
        for (k, t) in [
            Transform::from_xyz(-0.03, 0.05, 0.02),
            Transform::from_xyz(-0.12, 0.0, 0.0),
            Transform::from_xyz(0.0, -0.22, 0.05),
            Transform::from_xyz(0.05, 0.0, 0.2),
            // the grip socket in glTF's weapon axes: the muzzle along +Z (her front), `hand_down` below level
            Transform::from_xyz(0.0, 0.0, 0.05).with_rotation(Quat::from_rotation_x(hand_down)),
        ]
        .into_iter()
        .enumerate()
        {
            p = at(Some(p), t);
            hand[k] = p;
        }
        let mut hand_l = [root; 5];
        let mut p = spine[3];
        for (k, t) in [
            Transform::from_xyz(0.03, 0.05, 0.02),
            Transform::from_xyz(0.12, 0.0, 0.0),
            Transform::from_xyz(0.0, -0.22, 0.05),
            Transform::from_xyz(-0.05, 0.0, 0.2),
            Transform::from_xyz(0.0, 0.0, 0.05),
        ]
        .into_iter()
        .enumerate()
        {
            p = at(Some(p), t);
            hand_l[k] = p;
        }
        let lods = [at(Some(rig), Transform::default()), at(Some(rig), Transform::default())];
        let r = RainRig {
            player: rig,
            base: [scene, rig, root],
            spine,
            hand,
            hand_l,
            lods,
            far: false,
            graph: true,
            fingers: None,
            rolls: [None, None],
            claw: None,
            feet: None,
        };
        world.entity_mut(player).insert((PlayerVisual, PlayerLook { yaw: 0.0, pitch }));
        world.entity_mut(body).insert(Body);
        world.entity_mut(gun).insert(HeldGun { look: None, hand: Vec3::ZERO, inspect: 0.0 });
        world.entity_mut(scene).insert((RainBody { model: FALLBACK_MODEL.into() }, AnimState::default(), r.clone()));
        (body, gun, scene, r)
    }

    /// The product of local transforms along a list of entities.
    fn model(world: &World, chain: &[Entity]) -> Affine3A {
        chain.iter().fold(Affine3A::IDENTITY, |acc, e| acc * world.get::<Transform>(*e).unwrap().compute_affine())
    }

    /// After the animation: the held gun sits in her grip socket pointing along the look, and the gun lock turns her
    /// upper body so the gun in her hands points (most of the way) where she looks. Nothing rides over her head (no
    /// halo above players, DIRECTION_LOG 42): the body holder is left where it is.
    #[test]
    fn the_gun_rides_her_grip_socket() {
        use bevy::ecs::system::RunSystemOnce;
        let pitch = 0.3f32;
        let mut world = World::new();
        world.insert_resource(data().clone());
        let (body, gun, _, rig) = rig_world(&mut world, pitch, 0.5);
        let ahead = |w: &World| {
            let hand = model(w, &[&rig.base[..], &rig.spine[..4], &rig.hand[..]].concat());
            gun_in_socket(hand.to_scale_rotation_translation().1) * Vec3::NEG_Z
        };
        let look = Vec3::new(0.0, pitch.sin(), -pitch.cos());
        let before = ahead(&world).angle_between(look);
        world.run_system_once(pose_rain).unwrap();
        let after = ahead(&world).angle_between(look);
        let lock = data().aim.lock;
        assert!(before > 0.4 && after < before * (1.0 - lock) + 0.02, "the lock: {before} -> {after}");
        let hand = model(&world, &[&rig.base[..], &rig.spine[..4], &rig.hand[..]].concat());
        let g = world.get::<Transform>(gun).unwrap();
        assert!(g.translation.abs_diff_eq(Vec3::from(hand.translation), 1e-5), "the grip in her hand");
        assert!((g.rotation * Vec3::NEG_Z).abs_diff_eq(look, 1e-5), "the gun along the look");
        assert_eq!(*world.get::<Transform>(body).unwrap(), Transform::default(), "no halo is placed over her head");
    }

    /// With a measured gun (a stock and a support grip), the butt rests at her shoulder pocket (slid straight back
    /// along the bore when her left arm is short), her right hand's socket is on the grip and her left hand's on the
    /// support grip, whatever the gun's length.
    #[test]
    fn her_hands_hold_a_measured_gun() {
        use bevy::ecs::system::RunSystemOnce;
        let pitch = 0.2f32;
        for support in [0.12f32, 0.2] {
            let mut world = World::new();
            world.insert_resource(data().clone());
            let (_, gun, _, rig) = rig_world(&mut world, pitch, 0.0);
            let butt = Vec3::new(0.0, 0.01, -0.28);
            let grips = GunGrips {
                left: Some(Transform::from_xyz(0.0, -0.02, support)),
                butt: Some(butt),
                mag: Some(Vec3::new(0.0, 0.0, 0.15)),
                right_kind: "rifle".into(),
                support_kind: "handguard".into(),
                ..default()
            };
            let root = world.spawn((grips, Transform::from_rotation(face_ahead()), ChildOf(gun))).id();
            world.run_system_once(pose_rain).unwrap();
            // her shoulder joint where the spine turns left it (the arm's IK turns about it)
            let shoulder =
                Vec3::from(model(&world, &[&rig.base[..], &rig.spine[..4], &rig.hand[..2]].concat()).translation);
            let held = model(&world, &[gun, root]);
            let rot = world.get::<Transform>(gun).unwrap().rotation;
            let pocket = shoulder + rot * v3(data().hold.pocket);
            let back = held.transform_point3(butt) - pocket;
            let slide = back.dot(rot * Vec3::Z);
            assert!((back - rot * Vec3::Z * slide).length() < 1e-4, "{support}: the butt on the bore line: {back}");
            assert!((-1e-4..=data().hold.max_slide_m + 1e-4).contains(&slide), "{support}: slid {slide}");
            let hand_r = model(&world, &[&rig.base[..], &rig.spine[..4], &rig.hand[..]].concat());
            let grip_r = (held * grip_place(data().hands.grip("rifle", true))).translation;
            assert!(Vec3::from(hand_r.translation).distance(grip_r.into()) < 2e-3, "{support}: right on the grip");
            let hand_l = model(&world, &[&rig.base[..], &rig.spine[..4], &rig.hand_l[..]].concat());
            let place = grip_place(data().hands.grip("handguard", false));
            let want =
                Vec3::from((held * Affine3A::from_translation(Vec3::new(0.0, -0.02, support)) * place).translation);
            assert!(Vec3::from(hand_l.translation).distance(want) < 2e-3, "{support}: left on the support");
        }
    }

    /// A robot frame's `gun_offset` moves the gun off the plain seat: shouldered, the butt sits at the pocket plus the
    /// offset; lowered (sprint, reload) the gun leaves the hand's place by the offset and the right hand follows it
    /// onto the grip. A frame whose body fell back to the white robot gets the white robot's offset.
    #[test]
    fn a_robot_frame_moves_the_gun_by_its_offset() {
        use bevy::ecs::system::RunSystemOnce;
        let game = GameData::embedded();
        let rearview = game.frame("rearview");
        let offset = v3(rearview.gun_offset);
        assert!(offset.x > 0.05 && offset.y < 0.0, "out to the right and down: {offset}");
        let white = v3(game.frame("android").gun_offset);
        let loadout = |frame: &str| {
            PlayerLoadout(vetf_sim::player::Loadout::default_for(&game, vetf_net::MatchMode::Tdm).with_frame(frame))
        };
        let worn = |model: &str| RainBody { model: model.into() };
        assert_eq!(gun_offset(Some(&game), Some(&loadout("rearview")), &worn(&rearview.model)), offset);
        assert_eq!(
            gun_offset(Some(&game), Some(&loadout("rearview")), &worn(FALLBACK_MODEL)),
            white,
            "on the white robot"
        );
        assert_eq!(
            gun_offset(Some(&game), Some(&loadout("rearview")), &worn("nobody")),
            Vec3::ZERO,
            "a body of no frame"
        );
        assert_eq!(gun_offset(None, Some(&loadout("rearview")), &worn(&rearview.model)), Vec3::ZERO, "no data");
        // (the gun's place and turn, the right hand's socket, where the grip wants it) for a frame, lowered or not
        let held = |frame: &str, body: &str, lowered: f32| {
            let mut world = World::new();
            world.insert_resource(data().clone());
            world.insert_resource(Data(std::sync::Arc::new(game.clone())));
            let (_, gun, scene, rig) = rig_world(&mut world, 0.1, 0.0);
            let grips = GunGrips {
                left: Some(Transform::from_xyz(0.0, -0.02, 0.12)),
                butt: Some(Vec3::new(0.0, 0.01, -0.28)),
                right_kind: "rifle".into(),
                support_kind: "handguard".into(),
                ..default()
            };
            let root = world.spawn((grips, Transform::from_rotation(face_ahead()), ChildOf(gun))).id();
            let player = world.get::<ChildOf>(scene).unwrap().parent();
            world.entity_mut(player).insert(loadout(frame));
            world.entity_mut(scene).insert(worn(body)).get_mut::<AnimState>().unwrap().lowered = lowered;
            world.run_system_once(pose_rain).unwrap();
            let g = *world.get::<Transform>(gun).unwrap();
            let hand = model(&world, &[&rig.base[..], &rig.spine[..4], &rig.hand[..]].concat()).translation;
            let grip = (model(&world, &[gun, root]) * grip_place(data().hands.grip("rifle", true))).translation;
            (g, Vec3::from(hand), Vec3::from(grip))
        };
        for lowered in [0.0, 1.0] {
            let (plain, ..) = held("standard", "nobody", lowered);
            let (robot, hand, grip) = held("rearview", &rearview.model, lowered);
            assert!(robot.rotation.abs_diff_eq(plain.rotation, 1e-5), "lowered {lowered}: the same turn");
            // By the offset (shouldered, plus a different slide back along the bore: the left hand's reach changed).
            let rest = robot.translation - plain.translation - robot.rotation * offset;
            let slid = rest.dot(robot.rotation * Vec3::Z);
            assert!(rest.abs_diff_eq(robot.rotation * Vec3::Z * slid, 1e-4), "lowered {lowered}: off by {rest}");
            assert!(if lowered > 0.0 { slid.abs() < 1e-4 } else { slid.abs() <= data().hold.max_slide_m }, "{slid}");
            assert!(
                hand.distance(grip) < 2e-3,
                "lowered {lowered}: the right hand on the grip ({})",
                hand.distance(grip)
            );
            let (fallback, ..) = held("rearview", FALLBACK_MODEL, lowered);
            let (android, ..) = held("android", FALLBACK_MODEL, lowered);
            assert!(fallback.translation.abs_diff_eq(android.translation, 1e-5), "lowered {lowered}: it stands in");
        }
    }

    /// The seat puts the butt at the pocket.
    #[test]
    fn the_seat_puts_the_butt_at_the_pocket() {
        let (shoulder, rot) = (Vec3::new(0.15, 1.3, 0.0), Quat::from_euler(EulerRot::YXZ, 0.3, 0.2, 0.05));
        let root = Affine3A::from_quat(face_ahead());
        let (butt, pocket) = (Vec3::new(0.0, 0.02, -0.27), Vec3::new(-0.04, -0.03, -0.02));
        let at = seat(shoulder, rot, root, butt, pocket);
        let placed = Affine3A::from_rotation_translation(rot, at) * root;
        assert!(placed.transform_point3(butt).abs_diff_eq(shoulder + rot * pocket, 1e-5));
    }

    /// Every body file the game loads ([`body_files`]: Rain and each frame's model).
    fn bodies() -> Vec<(String, String)> {
        body_files(data(), &GameData::embedded().frames)
    }

    /// A GLB's JSON and binary chunks (None for an unfetched Git LFS pointer, or a file that is not there).
    fn glb_at(rel: &str) -> Option<(serde_json::Value, Vec<u8>)> {
        let path = assets_root().join(rel);
        let Ok(bytes) = std::fs::read(&path) else {
            eprintln!("{} is not there; skipped", path.display());
            return None;
        };
        if is_lfs_pointer(&bytes) {
            eprintln!("{} is a Git LFS pointer; skipped", path.display());
            return None;
        }
        assert_eq!(&bytes[0..4], b"glTF", "{rel}");
        let len = u32::from_le_bytes(bytes[12..16].try_into().unwrap()) as usize;
        let json = serde_json::from_slice(&bytes[20..20 + len]).unwrap();
        let bin = bytes[20 + len + 8..].to_vec();
        Some((json, bin))
    }

    /// The first value of a float accessor.
    fn first(json: &serde_json::Value, bin: &[u8], accessor: usize, n: usize) -> Vec<f32> {
        let a = &json["accessors"][accessor];
        let view = &json["bufferViews"][a["bufferView"].as_u64().unwrap() as usize];
        assert_eq!(a["componentType"], 5126, "float data");
        let at = view["byteOffset"].as_u64().unwrap_or(0) as usize + a["byteOffset"].as_u64().unwrap_or(0) as usize;
        (0..n).map(|i| f32::from_le_bytes(bin[at + 4 * i..at + 4 * i + 4].try_into().unwrap())).collect()
    }

    /// Each node's rest transform (from the GLB's nodes).
    fn rest_nodes(json: &serde_json::Value) -> Vec<Transform> {
        json["nodes"]
            .as_array()
            .unwrap()
            .iter()
            .map(|n| {
                let v = |k: &str, d: &[f32]| -> Vec<f32> {
                    n[k].as_array().map_or(d.to_vec(), |a| a.iter().map(|x| x.as_f64().unwrap() as f32).collect())
                };
                let (t, r, s) =
                    (v("translation", &[0.0; 3]), v("rotation", &[0.0, 0.0, 0.0, 1.0]), v("scale", &[1.0; 3]));
                Transform {
                    translation: Vec3::new(t[0], t[1], t[2]),
                    rotation: Quat::from_xyzw(r[0], r[1], r[2], r[3]),
                    scale: Vec3::new(s[0], s[1], s[2]),
                }
            })
            .collect()
    }

    /// The index of the node found by `key` ([`rig_key`]: a socket's or the rig's suffix, a bone's name).
    fn node_index(json: &serde_json::Value, key: &str) -> usize {
        let nodes = json["nodes"].as_array().unwrap();
        nodes
            .iter()
            .position(|x| x["name"].as_str().is_some_and(|n| rig_key(n) == key))
            .unwrap_or_else(|| panic!("node {key}"))
    }

    /// The node's parent index, from the children lists.
    fn parent_of(json: &serde_json::Value, i: usize) -> Option<usize> {
        json["nodes"]
            .as_array()
            .unwrap()
            .iter()
            .position(|n| n["children"].as_array().is_some_and(|c| c.iter().any(|x| x.as_u64() == Some(i as u64))))
    }

    /// Each node's transform in the first frame of the GLB's Idle clip (the hold every clip lays over its arms).
    fn idle_nodes(json: &serde_json::Value, bin: &[u8]) -> Vec<Transform> {
        let mut trs = rest_nodes(json);
        let idle = json["animations"].as_array().unwrap().iter().find(|a| a["name"] == "Idle").unwrap();
        for c in idle["channels"].as_array().unwrap() {
            let node = c["target"]["node"].as_u64().unwrap() as usize;
            let out = idle["samplers"][c["sampler"].as_u64().unwrap() as usize]["output"].as_u64().unwrap() as usize;
            match c["target"]["path"].as_str().unwrap() {
                "translation" => trs[node].translation = Vec3::from_slice(&first(json, bin, out, 3)),
                "rotation" => trs[node].rotation = Quat::from_slice(&first(json, bin, out, 4)).normalize(),
                "scale" => trs[node].scale = Vec3::from_slice(&first(json, bin, out, 3)),
                _ => {}
            }
        }
        trs
    }

    /// The whole pipeline, for every body: in the exported Idle clip's first frame, the gun in the right-hand socket
    /// (turned like the scene) points ahead, and its grip is in front of the chest on the body's right, so the axis
    /// convention, the hold and the export agree (the robots' shoulders are wider than Rain's: their grip sits further
    /// out; the boss's and the big docker's deep chests leave the grip closer in, and the game seats the gun with their `gun_offset`).
    #[test]
    fn the_exported_idle_holds_the_gun_ahead() {
        for (id, file) in bodies() {
            let Some((json, bin)) = glb_at(&file) else { continue };
            let trs = idle_nodes(&json, &bin);
            let path = [RIG_ROOT, "root", "pelvis", "spine_01", "spine_02", "spine_03"]
                .into_iter()
                .chain(HAND_R)
                .chain([SOCKET_HAND_R]);
            let socket =
                path.fold(Affine3A::from_quat(face_ahead()), |acc, n| acc * trs[node_index(&json, n)].compute_affine());
            let (_, rot, grip) = socket.to_scale_rotation_translation();
            let ahead = gun_in_socket(rot) * Vec3::NEG_Z;
            assert!(ahead.angle_between(Vec3::NEG_Z) < 12f32.to_radians(), "{id}: the gun points {ahead}");
            assert!(
                grip.z < -0.03 && (1.0..1.4).contains(&grip.y) && (-0.05..0.4).contains(&grip.x),
                "{id}: grip at {grip}"
            );
        }
    }

    /// The mask group's targets are the GLB's node paths: from the scene's top down to each bone.
    #[test]
    fn node_paths_run_from_the_top() {
        let parents: HashMap<String, String> = [("root", "RAIN_Rig"), ("pelvis", "root"), ("thigh_l", "pelvis")]
            .into_iter()
            .map(|(c, p)| (c.to_string(), p.to_string()))
            .collect();
        assert_eq!(node_path(&parents, "thigh_l"), ["RAIN_Rig", "root", "pelvis", "thigh_l"]);
        assert_eq!(node_path(&parents, "RAIN_Rig"), ["RAIN_Rig"]);
        assert!(is_lfs_pointer(b"version https://git-lfs.github.com/spec/v1\noid sha256:00"));
        assert!(!is_lfs_pointer(b"glTF\x02\x00\x00\x00"));
    }

    /// A body's rig, sockets and LODs are found by their suffix whatever the model's prefix; bones keep their names.
    #[test]
    fn rig_nodes_are_found_by_their_suffix() {
        for (name, key) in [
            ("RAIN_Rig", RIG_ROOT),
            ("R6_Rig", RIG_ROOT),
            ("RAIN_SOCKET_HandR", SOCKET_HAND_R),
            ("R6_SOCKET_HandL", SOCKET_HAND_L),
            ("C3_LOD0", LODS[0]),
            ("R6_LOD1", LODS[1]),
            ("hand_r", "hand_r"),
            ("upperarm_twist_01_l", "upperarm_twist_01_l"),
            ("R6_SOCKET_RearCam", "R6_SOCKET_RearCam"),
        ] {
            assert_eq!(rig_key(name), key, "{name}");
        }
        assert_eq!(rig_key(RIG_ROOT), RIG_ROOT, "a bare suffix is a name of its own");
    }

    /// A frame wears its own model when it can be drawn, else the white robot, else nothing (capsules); the files follow the
    /// model's id, and every model loads once, the white robot first.
    #[test]
    fn a_frame_wears_its_model_or_falls_back_to_the_white_robot() {
        let all = |_: &str| true;
        assert_eq!(pick_model("r6", all), Some("r6"));
        let only_white = |k: &str| k == FALLBACK_MODEL;
        assert_eq!(pick_model("r6", only_white), Some(FALLBACK_MODEL), "a missing robot: the white one");
        assert_eq!(pick_model("", only_white), Some(FALLBACK_MODEL));
        assert_eq!(pick_model("r6", |_| false), None, "not even that: capsules");
        assert_eq!(model_files("c3"), ("characters/c3/c3.glb".to_string(), "characters/c3/c3_arms.glb".to_string()));
        assert_eq!(model_files(FALLBACK_MODEL).0, data().model, "the fallback's file follows the same rule");
        let files = bodies();
        assert_eq!(files[0], (FALLBACK_MODEL.to_string(), data().model.clone()), "the fallback first");
        let frames = &GameData::embedded().frames;
        for f in &frames.frames {
            assert_eq!(files.iter().filter(|(id, _)| *id == f.model).count(), 1, "{}: its model once", f.id);
        }
        let model_of = |id: &str| frames.get(id).unwrap().model.as_str();
        assert_eq!((model_of("rearview"), model_of("workframe")), ("r6", "c3"));
        assert_eq!(frame_model(&GameData::embedded(), None), model_of(&frames.default), "no loadout: the default's");
    }

    /// An accessor's values (`n` per element), as f32: floats, or unsigned bytes, shorts and ints (joint and vertex
    /// indices).
    fn accessor(json: &serde_json::Value, bin: &[u8], index: usize, n: usize) -> Vec<Vec<f32>> {
        let a = &json["accessors"][index];
        let view = &json["bufferViews"][a["bufferView"].as_u64().unwrap() as usize];
        let kind = a["componentType"].as_u64().unwrap();
        let size = match kind {
            5126 | 5125 => 4,
            5123 => 2,
            5121 => 1,
            k => panic!("component type {k}"),
        };
        let stride = view["byteStride"].as_u64().map_or(size * n, |s| s as usize);
        let at = view["byteOffset"].as_u64().unwrap_or(0) as usize + a["byteOffset"].as_u64().unwrap_or(0) as usize;
        (0..a["count"].as_u64().unwrap() as usize)
            .map(|i| {
                (0..n)
                    .map(|k| {
                        let o = at + i * stride + k * size;
                        match kind {
                            5126 => f32::from_le_bytes(bin[o..o + 4].try_into().unwrap()),
                            5125 => u32::from_le_bytes(bin[o..o + 4].try_into().unwrap()) as f32,
                            5123 => u16::from_le_bytes(bin[o..o + 2].try_into().unwrap()) as f32,
                            _ => bin[o] as f32,
                        }
                    })
                    .collect()
            })
            .collect()
    }

    /// Each node's place from its GLB scene's root (glTF axes) and how many nodes are above it.
    fn places(json: &serde_json::Value) -> Vec<(Affine3A, usize)> {
        let trs = rest_nodes(json);
        let nodes = json["nodes"].as_array().unwrap();
        let mut out = vec![(Affine3A::IDENTITY, 0); nodes.len()];
        let index = |v: &serde_json::Value| v.as_u64().unwrap() as usize;
        let mut stack: Vec<(usize, Affine3A, usize)> = json["scenes"][0]["nodes"]
            .as_array()
            .unwrap()
            .iter()
            .map(|i| (index(i), trs[index(i)].compute_affine(), 0))
            .collect();
        while let Some((i, m, d)) = stack.pop() {
            out[i] = (m, d);
            for c in nodes[i]["children"].as_array().into_iter().flatten() {
                stack.push((index(c), m * trs[index(c)].compute_affine(), d + 1));
            }
        }
        out
    }

    /// The corners of a node's mesh bounds (its primitives' POSITION min and max), in its own frame.
    fn mesh_corners(json: &serde_json::Value, node: usize) -> Vec<Vec3> {
        let Some(mesh) = json["nodes"][node]["mesh"].as_u64() else { return Vec::new() };
        let mut out = Vec::new();
        for prim in json["meshes"][mesh as usize]["primitives"].as_array().unwrap() {
            let a = &json["accessors"][prim["attributes"]["POSITION"].as_u64().unwrap() as usize];
            let v = |k: &str| {
                Vec3::from_slice(
                    &a[k].as_array().unwrap().iter().map(|x| x.as_f64().unwrap() as f32).collect::<Vec<_>>(),
                )
            };
            let (lo, hi) = (v("min"), v("max"));
            out.extend((0..8).map(|k| Vec3::select(BVec3::new(k & 1 == 1, k & 2 == 2, k & 4 == 4), hi, lo)));
        }
        out
    }

    /// A gun as the game assembles it (its base, each part's scene under its socket) and measures it
    /// (`rain_ik::measure_guns`): its grips, and the corners of its stock's meshes, in the gun root's
    /// frame. None when a file is not there (or is an unfetched Git LFS pointer).
    fn assembled_gun(key: &GunKey) -> Option<(GunGrips, Vec<Vec3>)> {
        let models = ModelData::embedded();
        let hands = &data().hands;
        let row = &models.guns[key.gun];
        let (base, _) = glb_at(&row.base)?;
        // (name, place in the root's frame, depth, mesh corners there, on the stock, a butt pad)
        let mut nodes: Vec<(String, Affine3A, usize, Vec<Vec3>, bool, bool)> = Vec::new();
        let name = |j: &serde_json::Value, i: usize| j["nodes"][i]["name"].as_str().unwrap_or("").to_string();
        for (i, (m, d)) in places(&base).into_iter().enumerate() {
            let corners = mesh_corners(&base, i).into_iter().map(|c| m.transform_point3(c)).collect();
            nodes.push((name(&base, i), m, d, corners, false, false));
        }
        for &p in &key.parts {
            let part = &models.parts[p];
            let socket = format!("{}_SOCKET_{}", row.prefix, part.socket);
            let Some((_, at, depth, ..)) = nodes.iter().find(|n| n.0 == socket).cloned() else { continue };
            let (json, _) = glb_at(&part.file)?;
            for (i, (m, d)) in places(&json).into_iter().enumerate() {
                let m = at * m;
                let mut pad = false;
                let mut up = Some(i);
                while let Some(k) = up {
                    pad |= name(&json, k).contains("ButtPad");
                    up = parent_of(&json, k);
                }
                let corners = mesh_corners(&json, i).into_iter().map(|c| m.transform_point3(c)).collect();
                nodes.push((name(&json, i), m, depth + 1 + d, corners, part.socket == "Stock", pad));
            }
        }
        let stock: Vec<Vec3> = nodes.iter().filter(|n| n.4).flat_map(|n| n.3.iter().copied()).collect();
        let pads: Vec<Vec3> = nodes.iter().filter(|n| n.4 && n.5).flat_map(|n| n.3.iter().copied()).collect();
        let left = nodes.iter().filter(|n| n.0.ends_with("_SOCKET_LeftHand")).max_by_key(|n| n.2);
        let prefix = nodes.iter().find_map(|n| n.0.strip_suffix("_Root").map(str::to_string)).unwrap_or_default();
        let grips = GunGrips {
            left: left.map(|n| {
                let (_, r, t) = n.1.to_scale_rotation_translation();
                Transform::from_translation(t).with_rotation(r)
            }),
            left_node: None,
            butt: butt_of(if pads.is_empty() { &stock } else { &pads }),
            mag: nodes.iter().find(|n| n.0.ends_with("_SOCKET_Mag")).map(|n| Vec3::from(n.1.translation)),
            right_kind: kind_of(&hands.right, &hands.default_right, &prefix).to_string(),
            support_kind: kind_of(&hands.support, &hands.default_support, left.map_or("", |n| n.0.as_str()))
                .to_string(),
        };
        Some((grips, stock))
    }

    /// A body (`model`, from its GLB) in a world, in the first frame of its Idle clip, under a player of `frame` who
    /// looks level and holds a gun measured as `grips`: (the GLB's nodes as entities, the gun's root).
    fn body_world(
        world: &mut World,
        (json, bin): (&serde_json::Value, &[u8]),
        game: &GameData,
        (model, frame): (&str, &str),
        grips: GunGrips,
    ) -> (Vec<Entity>, Entity) {
        let loadout = vetf_sim::player::Loadout::default_for(game, vetf_net::MatchMode::Tdm).with_frame(frame);
        let player = world
            .spawn((Transform::default(), PlayerVisual, PlayerLook { yaw: 0.0, pitch: 0.0 }, PlayerLoadout(loadout)))
            .id();
        let gun = world
            .spawn((Transform::default(), HeldGun { look: None, hand: Vec3::ZERO, inspect: 0.0 }, ChildOf(player)))
            .id();
        let root = world.spawn((Transform::from_rotation(face_ahead()), grips, ChildOf(gun))).id();
        let scene = world.spawn((Transform::from_rotation(face_ahead()), ChildOf(player))).id();
        let trs = idle_nodes(json, bin);
        let nodes: Vec<Entity> = trs.iter().map(|t| world.spawn(*t).id()).collect();
        for (i, n) in json["nodes"].as_array().unwrap().iter().enumerate() {
            for c in n["children"].as_array().into_iter().flatten() {
                world.entity_mut(nodes[c.as_u64().unwrap() as usize]).insert(ChildOf(nodes[i]));
            }
        }
        for i in json["scenes"][0]["nodes"].as_array().unwrap() {
            world.entity_mut(nodes[i.as_u64().unwrap() as usize]).insert(ChildOf(scene));
        }
        let at = |key: &str| nodes[node_index(json, key)];
        let rig = RainRig {
            player: at(RIG_ROOT),
            base: [scene, at(RIG_ROOT), at("root")],
            spine: SPINE.map(&at),
            hand: [at(HAND_R[0]), at(HAND_R[1]), at(HAND_R[2]), at(HAND_R[3]), at(SOCKET_HAND_R)],
            hand_l: [at(HAND_L[0]), at(HAND_L[1]), at(HAND_L[2]), at(HAND_L[3]), at(SOCKET_HAND_L)],
            fingers: None,
            rolls: [None, None],
            claw: None,
            feet: Some([at("foot_r"), at("foot_l")]),
            lods: LODS.map(&at),
            far: false,
            graph: true,
        };
        world.entity_mut(scene).insert((RainBody { model: model.into() }, AnimState::default(), rig));
        (nodes, root)
    }

    /// A node's place in the world (its transforms up to the top).
    fn placed(world: &World, e: Entity) -> Affine3A {
        let (mut m, mut at) = (Affine3A::IDENTITY, Some(e));
        while let Some(x) = at {
            m = world.get::<Transform>(x).unwrap().compute_affine() * m;
            at = world.get::<ChildOf>(x).map(ChildOf::parent);
        }
        m
    }

    /// The closed shells of a posed body's chest, waist and shoulders (LOD0's triangles on spine_02, spine_03 and the
    /// clavicles, skinned by the world's node places), one triangle list each: each rigid part is a closed shell of
    /// its own (its vertices welded by position).
    fn torso_shells(world: &World, json: &serde_json::Value, bin: &[u8], nodes: &[Entity]) -> Vec<Vec<[Vec3; 3]>> {
        let joints: Vec<usize> =
            json["skins"][0]["joints"].as_array().unwrap().iter().map(|j| j.as_u64().unwrap() as usize).collect();
        let ibm = accessor(json, bin, json["skins"][0]["inverseBindMatrices"].as_u64().unwrap() as usize, 16);
        let skin: Vec<Affine3A> = joints
            .iter()
            .zip(&ibm)
            .map(|(&j, m)| placed(world, nodes[j]) * Affine3A::from_mat4(Mat4::from_cols_slice(m)))
            .collect();
        let torso: Vec<f32> = joints
            .iter()
            .enumerate()
            .filter(|(_, j)| {
                ["spine_02", "spine_03", "clavicle_r", "clavicle_l"]
                    .contains(&json["nodes"][**j]["name"].as_str().unwrap())
            })
            .map(|(k, _)| k as f32)
            .collect();
        let mesh = json["meshes"].as_array().unwrap().iter().find(|m| rig_key(m["name"].as_str().unwrap()) == LODS[0]);
        let prim = &mesh.expect("LOD0")["primitives"][0];
        let at = |k: &str| prim["attributes"][k].as_u64().unwrap() as usize;
        let pos = accessor(json, bin, at("POSITION"), 3);
        let jnt = accessor(json, bin, at("JOINTS_0"), 4);
        let wgt = accessor(json, bin, at("WEIGHTS_0"), 4);
        let posed: Vec<Vec3> = (0..pos.len())
            .map(|i| {
                let p = Vec3::from_slice(&pos[i]);
                (0..4).map(|k| skin[jnt[i][k] as usize].transform_point3(p) * wgt[i][k]).sum()
            })
            .collect();
        let tris: Vec<[usize; 3]> = accessor(json, bin, prim["indices"].as_u64().unwrap() as usize, 1)
            .chunks(3)
            .map(|t| [t[0][0] as usize, t[1][0] as usize, t[2][0] as usize])
            .filter(|t| torso.contains(&jnt[t[0]][0]))
            .collect();
        // Welded by position, then joined through their triangles.
        let mut weld: HashMap<[i32; 3], usize> = HashMap::new();
        let key = |p: Vec3| (p * 1e4).round().as_ivec3().to_array();
        let mut parent: Vec<usize> = (0..posed.len()).collect();
        fn find(parent: &mut [usize], mut a: usize) -> usize {
            while parent[a] != a {
                parent[a] = parent[parent[a]];
                a = parent[a];
            }
            a
        }
        for t in &tris {
            for &v in t {
                let w = *weld.entry(key(posed[v])).or_insert(v);
                let (a, b) = (find(&mut parent, v), find(&mut parent, w));
                parent[a] = b;
            }
            for &v in &t[1..] {
                let (a, b) = (find(&mut parent, t[0]), find(&mut parent, v));
                parent[a] = b;
            }
        }
        let mut shells: HashMap<usize, Vec<[Vec3; 3]>> = HashMap::new();
        for t in &tris {
            shells.entry(find(&mut parent, t[0])).or_default().push(t.map(|v| posed[v]));
        }
        shells.into_values().collect()
    }

    /// Whether `p` is inside a closed shell: a ray from it crosses the shell an odd number of times.
    fn inside_shell(shell: &[[Vec3; 3]], p: Vec3) -> bool {
        let d = Vec3::new(0.31, 0.79, 0.53).normalize();
        let crossings = shell
            .iter()
            .filter(|[a, b, c]| {
                let (e1, e2) = (*b - *a, *c - *a);
                let h = d.cross(e2);
                let det = e1.dot(h);
                if det.abs() < 1e-12 {
                    return false;
                }
                let s = p - *a;
                let u = s.dot(h) / det;
                let q = s.cross(e1);
                let v = d.dot(q) / det;
                u >= 0.0 && v >= 0.0 && u + v <= 1.0 && e2.dot(q) / det > 1e-7
            })
            .count();
        crossings % 2 == 1
    }

    /// The user's review of WORKFRAME (C3, "the stock is inside the frame"): in the aim pose (the Idle clip's first
    /// frame, looking level, after `pose_rain` seats the gun with the frame's `gun_offset` and puts the hands on it),
    /// no point of any stock's bounds (5 mm in from its faces) is inside a shell of the robot's chest, waist or
    /// shoulders, for every gun with a stock (the Mako with its UGL too); the right hand holds the grip and the left
    /// reaches the support. With no offset, the Mako's stock
    /// sinks into the chest: the check sees what the review saw.
    /// Every gun with a stock as the game shows it with no attachments chosen (its default magazine and stock), and
    /// the Mako with its UGL: (name, grips, the stock's mesh corners). Empty when the gun models are not all there.
    fn stocked_guns(game: &GameData) -> Vec<(String, GunGrips, Vec<Vec3>)> {
        let models = ModelData::embedded();
        let mut keys: Vec<(String, GunKey)> = models
            .guns
            .iter()
            .filter_map(|g| Some((g.prefix.clone(), models.key_for(game, &g.weapon, &[])?)))
            .collect();
        keys.push(("MAKO+UGL".into(), models.key_for(game, "ar7_mako", &["ugl_launcher".into()]).unwrap()));
        let guns: Vec<(String, GunGrips, Vec<Vec3>)> = keys
            .iter()
            .filter_map(|(name, key)| assembled_gun(key).map(|(g, s)| (name.clone(), g, s)))
            .filter(|(_, g, _)| g.butt.is_some())
            .collect();
        if guns.len() < 5 {
            eprintln!("the gun models are not all there ({}); skipped", guns.len());
            return Vec::new();
        }
        guns
    }

    /// A player of `frame` wearing `model` (its GLB) holds a gun in the aim pose (`pose_rain` on the Idle clip's first
    /// frame, looking level): how many points of the stock's bounds (a 3 x 3 x 9 grid, 5 mm in from its faces) are
    /// inside a torso shell, and how far the right and left hands' sockets are from their grips (m).
    fn seated(
        game: &GameData,
        (json, bin): (&serde_json::Value, &[u8]),
        (model, frame): (&str, &str),
        grips: &GunGrips,
        stock: &[Vec3],
    ) -> (usize, f32, f32) {
        use bevy::ecs::system::RunSystemOnce;
        let mut world = World::new();
        world.insert_resource(data().clone());
        world.insert_resource(Data(std::sync::Arc::new(game.clone())));
        let (nodes, root) = body_world(&mut world, (json, bin), game, (model, frame), grips.clone());
        world.run_system_once(pose_rain).unwrap();
        let shells: Vec<(Vec3, Vec3, Vec<[Vec3; 3]>)> = torso_shells(&world, json, bin, &nodes)
            .into_iter()
            .map(|s| {
                let (lo, hi) = s.iter().flatten().fold((Vec3::MAX, Vec3::MIN), |(l, h), p| (l.min(*p), h.max(*p)));
                (lo, hi, s)
            })
            .collect();
        let held = placed(&world, root);
        let (lo, hi) = stock.iter().fold((Vec3::MAX, Vec3::MIN), |(lo, hi), c| (lo.min(*c), hi.max(*c)));
        let (lo, hi) = (lo + 0.005, hi - 0.005);
        let inside = grid(3, 3, 9)
            .filter(|&(i, j, k)| {
                let p =
                    held.transform_point3(lo + (hi - lo) * Vec3::new(i as f32 / 2.0, j as f32 / 2.0, k as f32 / 8.0));
                let within = |(lo, hi, _): &&(Vec3, Vec3, _)| p.cmpge(*lo).all() && p.cmple(*hi).all();
                shells.iter().filter(within).any(|(_, _, s)| inside_shell(s, p))
            })
            .count();
        let hands = &data().hands;
        let at = |key: &str| Vec3::from(placed(&world, nodes[node_index(json, key)]).translation);
        let grip_r = (held * grip_place(hands.grip(&grips.right_kind, true))).translation;
        let left = grips.left.unwrap().compute_affine();
        let grip_l = (held * left * grip_place(hands.grip(&grips.support_kind, false))).translation;
        (inside, at(SOCKET_HAND_R).distance(grip_r.into()), at(SOCKET_HAND_L).distance(grip_l.into()))
    }

    /// The user's review of WORKFRAME (C3, "the stock is inside the frame"): in the aim pose (the Idle clip's first
    /// frame, looking level, after `pose_rain` seats the gun with the frame's `gun_offset` and puts the hands on it),
    /// no point of any stock's bounds (5 mm in from its faces) is inside a shell of the robot's chest, waist or
    /// shoulders, for every gun with a stock (the Mako with its UGL too); the right hand holds the grip and the left
    /// reaches the support. With no offset, the Mako's stock
    /// sinks into the chest: the check sees what the review saw.
    #[test]
    fn robot_frames_hold_their_stocks_outside_the_chest() {
        let game = GameData::embedded();
        let guns = stocked_guns(&game);
        if guns.is_empty() {
            return;
        }
        let mut checked = 0;
        // A frame that holds no stocked gun (melee only or one-handed: SCRAP CLAW) is left out: its loadout refuses them.
        for f in game.frames.frames.iter().filter(|f| !f.one_handed() && !f.melee_only()) {
            let Some((json, bin)) = glb_at(&model_files(&f.model).0) else { continue };
            let mut bad = Vec::new();
            // (one of a boss's crew carries his own gun, `bosses.ron`, and as a bot's body any of `bots.ron`'s)
            let bots = vetf_sim::bot::BotTuning::embedded();
            let as_bot = bots.bodies.contains(&f.id);
            let crews = vetf_sim::boss::BossesFile::embedded();
            let own = crews.crews.values().flat_map(|c| &c.dockers).find(|d| d.frame == f.id).map(|d| d.weapon.clone());
            let models = ModelData::embedded();
            let carries = |name: &str| {
                own.as_ref().is_none_or(|w| {
                    let takes = |gun: &str| gun == w || (as_bot && bots.guns.iter().any(|b| b.weapon == gun));
                    models.guns.iter().any(|g| g.prefix == name && takes(&g.weapon))
                })
            };
            for (name, grips, stock) in guns.iter().filter(|g| carries(&g.0)) {
                let (inside, miss_r, miss_l) = seated(&game, (&json, &bin), (&f.model, &f.id), grips, stock);
                eprintln!("{} {name}: stock points inside {inside}, misses right {miss_r:.3} left {miss_l:.3}", f.id);
                if inside > 0 || miss_r >= 0.01 || miss_l >= 0.04 {
                    bad.push(format!(
                        "{name}: {inside} stock points inside, the hands miss by {miss_r:.3}/{miss_l:.3} m"
                    ));
                }
            }
            assert!(bad.is_empty(), "{} ({}): {bad:#?}", f.id, f.model);
            if own.is_some() {
                checked += 1;
                continue;
            }
            let mut bare = game.clone();
            bare.frames.frames.iter_mut().for_each(|f| f.gun_offset = (0.0, 0.0, 0.0));
            let (name, grips, stock) = &guns[0];
            let (inside, ..) = seated(&bare, (&json, &bin), (&f.model, &f.id), grips, stock);
            assert!(inside > 0, "{}: with no offset {name}'s stock should sink into the chest", f.model);
            checked += 1;
        }
        eprintln!("{checked} robot frames checked");
    }

    /// A posed body's LOD0 points on the given bones (skinned by the world's node places).
    fn posed_points(
        world: &World,
        json: &serde_json::Value,
        bin: &[u8],
        nodes: &[Entity],
        bones: &[&str],
    ) -> Vec<Vec3> {
        let joints: Vec<usize> =
            json["skins"][0]["joints"].as_array().unwrap().iter().map(|j| j.as_u64().unwrap() as usize).collect();
        let ibm = accessor(json, bin, json["skins"][0]["inverseBindMatrices"].as_u64().unwrap() as usize, 16);
        let mesh = json["meshes"].as_array().unwrap().iter().find(|m| rig_key(m["name"].as_str().unwrap()) == LODS[0]);
        let prim = &mesh.expect("LOD0")["primitives"][0];
        let at = |k: &str| prim["attributes"][k].as_u64().unwrap() as usize;
        let pos = accessor(json, bin, at("POSITION"), 3);
        let jnt = accessor(json, bin, at("JOINTS_0"), 4);
        pos.iter()
            .zip(&jnt)
            .filter_map(|(p, j)| {
                let k = j[0] as usize;
                let name = json["nodes"][joints[k]]["name"].as_str().unwrap();
                bones.contains(&name).then(|| {
                    let m = placed(world, nodes[joints[k]]) * Affine3A::from_mat4(Mat4::from_cols_slice(&ibm[k]));
                    m.transform_point3(Vec3::from_slice(p))
                })
            })
            .collect()
    }

    /// Each node's transform `share` (0..1) of the way through a clip.
    fn clip_nodes(json: &serde_json::Value, bin: &[u8], clip: &str, share: f32) -> Vec<Transform> {
        let mut trs = rest_nodes(json);
        let clip = json["animations"].as_array().unwrap().iter().find(|a| a["name"] == clip).unwrap();
        for c in clip["channels"].as_array().unwrap() {
            let node = c["target"]["node"].as_u64().unwrap() as usize;
            let out = clip["samplers"][c["sampler"].as_u64().unwrap() as usize]["output"].as_u64().unwrap() as usize;
            let path = c["target"]["path"].as_str().unwrap();
            let keys = accessor(json, bin, out, if path == "rotation" { 4 } else { 3 });
            let v = &keys[((keys.len() - 1) as f32 * share) as usize];
            match path {
                "translation" => trs[node].translation = Vec3::from_slice(v),
                "rotation" => trs[node].rotation = Quat::from_slice(v).normalize(),
                "scale" => trs[node].scale = Vec3::from_slice(v),
                _ => {}
            }
        }
        trs
    }

    /// The hitboxes match the models themselves, in every pose (hitboxes.ron `bones`, `render/hit_bones.rs`): with a
    /// rifle in its hands as the game poses it (`pose_rain`), standing, running, crouched and sliding, looking level,
    /// up and down, nearly every point of a player robot, a docker or the boss is inside its bone boxes (1.5 cm of slack), and the host,
    /// which knows only the stance, takes a claim on any face of any of them.
    #[test]
    fn the_bone_boxes_hold_the_robots_in_every_pose() {
        use bevy::ecs::system::RunSystemOnce;
        use vetf_sim::hitbox::{Pose, claim_boxes};
        let game = GameData::embedded();
        let guns = stocked_guns(&game);
        let Some((_, grips, _)) = guns.first() else { return };
        let slack = game.combat.shot_validation.hitbox_inflate_m;
        let mut bad = Vec::new();
        let crew = ["docker_lasher", "docker_tallyman", "docker_winchman", "stevedore"];
        for id in ["android", "rearview", "workframe"].into_iter().chain(crew) {
            let f = game.frame(id);
            let Some((json, bin)) = glb_at(&model_files(&f.model).0) else { continue };
            let body = game.body_of(id);
            let boxes = game.hitboxes.bones(body);
            let joints: Vec<String> = json["skins"][0]["joints"]
                .as_array()
                .unwrap()
                .iter()
                .map(|j| json["nodes"][j.as_u64().unwrap() as usize]["name"].as_str().unwrap().to_string())
                .collect();
            let joints: Vec<&str> = joints.iter().map(String::as_str).collect();
            let mut poses = Vec::new();
            for (clip, share, stance) in [
                ("Idle", 0.0, Stance::Stand),
                ("Jog_F", 0.25, Stance::Stand),
                ("Jog_B", 0.75, Stance::Stand),
                ("Crouch_Idle", 0.0, Stance::Crouch),
                ("Crouch_F", 0.5, Stance::Crouch),
                ("Slide", 0.0, Stance::Slide),
            ] {
                poses.push((clip, share, stance, None));
            }
            // The boss's hook arm goes to places of its own.
            if f.melee_only() {
                poses.extend(crate::boss::view::ARM_PLACES.map(|at| ("Idle", 0.0, Stance::Stand, Some(at))));
            }
            for (clip, share, stance, arm) in poses {
                for pitch in [-1.0_f32, 0.0, 1.0] {
                    let mut world = World::new();
                    world.insert_resource(data().clone());
                    world.insert_resource(Data(std::sync::Arc::new(game.clone())));
                    let (nodes, _) = body_world(&mut world, (&json, &bin), &game, (&f.model, id), grips.clone());
                    for (e, t) in nodes.iter().zip(clip_nodes(&json, &bin, clip, share)) {
                        *world.get_mut::<Transform>(*e).unwrap() = t;
                    }
                    world.query::<&mut PlayerLook>().iter_mut(&mut world).for_each(|mut l| l.pitch = pitch);
                    as_drawn(&mut world, f.scale, arm);
                    world.run_system_once(pose_rain).unwrap();
                    let at: Vec<Affine3A> =
                        boxes.iter().map(|b| placed(&world, nodes[node_index(&json, &b.bone)])).collect();
                    let points = posed_points(&world, &json, &bin, &nodes, &joints);
                    let into: Vec<Affine3A> = at.iter().map(Affine3A::inverse).collect();
                    let held = points
                        .iter()
                        .filter(|p| {
                            into.iter().zip(boxes).any(|(m, b)| {
                                let l = m.transform_point3(**p) - Vec3::from(b.center);
                                l.abs().cmple(Vec3::from(b.half) + 0.015).all()
                            })
                        })
                        .count() as f32
                        / points.len() as f32;
                    let pose = Pose::new(Vec3::ZERO, 0.0, stance).with_body(body);
                    let host: Vec<_> = claim_boxes(&game, &pose).collect();
                    let mut refused = Vec::new();
                    for (m, b) in at.iter().zip(boxes) {
                        for side in [Vec3::X, Vec3::NEG_X, Vec3::Y, Vec3::NEG_Y, Vec3::Z, Vec3::NEG_Z] {
                            let p = m.transform_point3(Vec3::from(b.center) + Vec3::from(b.half) * side);
                            if !host.iter().any(|h| h.zone == b.zone && h.contains(p, slack)) {
                                refused.push(format!("{} at {p:.2}", b.bone));
                            }
                        }
                    }
                    println!("{id} {clip} arm {arm:?} pitch {pitch}: {:.1}% held, refused {refused:?}", held * 100.0);
                    if held < 0.95 || !refused.is_empty() {
                        bad.push(format!(
                            "{id} {clip} {arm:?} {pitch}: {:.1}% held, refused {refused:?}",
                            held * 100.0
                        ));
                    }
                }
            }
        }
        assert!(bad.is_empty(), "{bad:#?}");
    }

    /// A posed test body as the game draws it: at its frame's `scale` (`boss::view::scale_bodies`), and a boss's hook
    /// arm on its way to `arm`.
    fn as_drawn(world: &mut World, scale: f32, arm: Option<Vec3>) {
        let mut bodies = world.query_filtered::<&mut Transform, With<RainBody>>();
        bodies.iter_mut(world).for_each(|mut t| t.scale = Vec3::splat(scale));
        if let Some(at) = arm {
            let player = world.query_filtered::<Entity, With<PlayerVisual>>().single(world).unwrap();
            world.entity_mut(player).insert(crate::boss::view::BossArm { at, k: 1.0, empty: false });
        }
    }

    /// One upright box around the points of each zone (arms and legs per side), less a sliver at each end.
    fn upright_boxes(poses: &[(f32, [Vec<Vec3>; 6])]) -> Vec<(Vec3, Vec3)> {
        (0..6)
            .map(|z| {
                let (mut lo, mut hi) = (Vec3::MAX, Vec3::MIN);
                for (tall, zones) in poses {
                    for a in 0..3 {
                        let mut v: Vec<f32> = zones[z].iter().map(|p| p[a]).collect();
                        v.sort_by(f32::total_cmp);
                        let (cut, k) = (v.len() / 200, if a == 1 { *tall } else { 1.0 });
                        lo[a] = lo[a].min(v[cut] / k);
                        hi[a] = hi[a].max(v[v.len() - 1 - cut] / k);
                    }
                }
                ((lo + hi) / 2.0, (hi - lo) / 2.0)
            })
            .collect()
    }

    /// Prints the upright boxes of hitboxes.ron (`boxes`, `crouch`, `slide`, `reach`) for the frames in `VETF_FIT`
    /// (default: the player robots), from the bodies as the game draws them: the clip, then the spine onto the look
    /// and the arms onto the gun (`pose_rain`). The clips alone do not show that: crouched, the game turns the chest
    /// and the head back up from where the clip leans them. The boxes on the bones come from
    /// tools/hitboxes/fit_hitboxes.py. `cargo test -p val_etf print_the_stance_boxes -- --ignored --nocapture`
    #[test]
    #[ignore = "a tool: prints hitboxes to paste into hitboxes.ron"]
    fn print_the_stance_boxes() {
        use bevy::ecs::system::RunSystemOnce;
        let game = GameData::embedded();
        let guns = stocked_guns(&game);
        let grips = &guns.first().expect("the gun models").1;
        let ids = std::env::var("VETF_FIT").unwrap_or("android,rearview,workframe".into());
        let up = data().aim.max_pitch_deg.to_radians();
        let capsule = &game.movement.capsule;
        let (low, slid) = (capsule.height_crouch / capsule.height_stand, capsule.height_slide / capsule.height_stand);
        for id in ids.split(',') {
            let f = game.frame(id);
            let (json, bin) = glb_at(&model_files(&f.model).0).expect("the frame's model");
            // Each bone with its zone and side: the nearest named bone above it.
            let zone = |mut i: usize| loop {
                let n = json["nodes"][i]["name"].as_str().unwrap_or("");
                let side = usize::from(n.ends_with("_r"));
                match n {
                    "head" | "neck_01" => return 0,
                    "pelvis" | "spine_01" | "spine_02" | "spine_03" | "clavicle_l" | "clavicle_r" | "root" => return 1,
                    _ if ["upperarm_", "lowerarm_", "hand_"].iter().any(|b| n.starts_with(b)) => return 2 + side,
                    _ if ["thigh_", "calf_", "foot_", "ball_"].iter().any(|b| n.starts_with(b)) => return 4 + side,
                    _ => i = parent_of(&json, i).expect("a bone of the shared skeleton"),
                }
            };
            let mut bones: [Vec<&str>; 6] = default();
            for j in json["skins"][0]["joints"].as_array().unwrap() {
                let i = j.as_u64().unwrap() as usize;
                bones[zone(i)].push(json["nodes"][i]["name"].as_str().unwrap());
            }
            let posed =
                |clip: &str, share: f32, pitch: f32, legs_yaw: f32, lowered: f32, tall: f32, arm: Option<Vec3>| {
                    let mut world = World::new();
                    world.insert_resource(data().clone());
                    world.insert_resource(Data(std::sync::Arc::new(game.clone())));
                    let (nodes, _) = body_world(&mut world, (&json, &bin), &game, (&f.model, id), grips.clone());
                    for (e, t) in nodes.iter().zip(clip_nodes(&json, &bin, clip, share)) {
                        *world.get_mut::<Transform>(*e).unwrap() = t;
                    }
                    world.query::<&mut PlayerLook>().iter_mut(&mut world).for_each(|mut l| l.pitch = pitch);
                    world.query::<&mut AnimState>().iter_mut(&mut world).for_each(|mut s| {
                        s.legs_yaw = legs_yaw;
                        s.lowered = lowered;
                    });
                    as_drawn(&mut world, f.scale, arm);
                    world.run_system_once(pose_rain).unwrap();
                    // Only what the boxes on the bones hold: an antenna does not make the chest a head taller.
                    let own = game.hitboxes.bones(game.body_of(id));
                    let into: Vec<Affine3A> =
                        own.iter().map(|b| placed(&world, nodes[node_index(&json, &b.bone)]).inverse()).collect();
                    let held = |p: &Vec3| {
                        into.iter().zip(own).any(|(m, b)| {
                            (m.transform_point3(*p) - Vec3::from(b.center))
                                .abs()
                                .cmple(Vec3::from(b.half) + 0.002)
                                .all()
                        })
                    };
                    let of_zone = |b: &Vec<&str>| {
                        let points = posed_points(&world, &json, &bin, &nodes, b).into_iter().filter(held);
                        // For a body of no `scale`: the profile's own is put on the boxes when they are used.
                        points.map(|p| p / f.scale).collect::<Vec<_>>()
                    };
                    (tall, bones.each_ref().map(of_zone))
                };
            let pose = |clip: &str, share: f32, pitch: f32, legs_yaw: f32, lowered: f32, tall: f32| {
                posed(clip, share, pitch, legs_yaw, lowered, tall, None)
            };
            let still = |clip: &str| [0.0, 0.3, 0.6].map(|s| pose(clip, s, 0.0, 0.0, 0.0, 1.0));
            let mut any = Vec::new();
            for (clip, tall) in [("Idle", 1.0), ("Crouch_Idle", low), ("Slide", slid)] {
                any.extend([-up, -up / 2.0, up / 2.0, up].map(|p| pose(clip, 0.0, p, 0.0, 0.0, tall)));
            }
            for (clip, tall) in [("Jog_F", 1.0), ("Jog_B", 1.0), ("Crouch_F", low)] {
                for share in [0.0, 0.25, 0.5, 0.75] {
                    any.extend([-up, 0.0, up].map(|p| pose(clip, share, p, 0.0, 0.0, tall)));
                    any.extend([-1.57, 1.57].map(|yaw| pose(clip, share, 0.0, yaw, 0.0, tall)));
                }
            }
            any.extend([0.0, 0.25, 0.5, 0.75].map(|s| pose("Sprint_F", s, 0.0, 0.0, 1.0, 1.0)));
            if f.melee_only() {
                for at in crate::boss::view::ARM_PLACES {
                    any.extend([-up, 0.0, up].map(|p| posed("Idle", 0.0, p, 0.0, 0.0, 1.0, Some(at))));
                }
            }
            println!("FIT {id}");
            for (name, poses) in [
                ("boxes", still("Idle").to_vec()),
                ("crouch", still("Crouch_Idle").to_vec()),
                ("slide", still("Slide").to_vec()),
                ("reach", any),
            ] {
                println!("            {name}: [");
                for ((c, h), z) in upright_boxes(&poses).iter().zip(["head", "torso", "arms", "arms", "legs", "legs"]) {
                    println!(
                        "                (zone: {z}, center: ({:.3}, {:.3}, {:.3}), half: ({:.3}, {:.3}, {:.3})),",
                        c.x, c.y, c.z, h.x, h.y, h.z
                    );
                }
                println!("            ],");
            }
        }
        println!("FIT end");
    }

    /// SCRAP CLAW's hitboxes match its shape (DIRECTION_LOG 30; hitboxes.ron `claw`): with the claw hanging as the
    /// game poses it (`pose_rain`, a one-handed frame, the Idle clip's first frame), every point of the crane forearm,
    /// the wrist and the claw is inside the profile's left-arm boxes, and the standard boxes miss much of the claw.
    #[test]
    fn the_claw_profile_holds_the_claw() {
        use bevy::ecs::system::RunSystemOnce;
        use vetf_sim::hitbox::{Pose, zone_boxes};
        let game = GameData::embedded();
        let Some(f) = game.frames.get("scrap_claw") else { return };
        let Some((json, bin)) = glb_at(&model_files(&f.model).0) else { return };
        let mut world = World::new();
        world.insert_resource(data().clone());
        world.insert_resource(Data(std::sync::Arc::new(game.clone())));
        // A pistol in the right hand (no stock): the left arm is the claw.
        let grips = GunGrips { left: Some(Transform::from_xyz(0.0, -0.07, 0.03)), ..default() };
        let (nodes, _) = body_world(&mut world, (&json, &bin), &game, (&f.model, &f.id), grips);
        world.run_system_once(pose_rain).unwrap();
        let bones = ["lowerarm_l", "lowerarm_twist_01_l", "hand_l", "middle_metacarpal_l", "thumb_01_l"];
        let claw = posed_points(&world, &json, &bin, &nodes, &bones);
        assert!(claw.len() > 500, "{} claw points", claw.len());
        // The bounds, to tune the boxes by (hitboxes.ron `claw`).
        for (part, bs) in [
            ("upper arm", &["upperarm_l", "upperarm_twist_01_l"][..]),
            ("forearm", &["lowerarm_l", "lowerarm_twist_01_l"][..]),
            ("claw", &["hand_l", "middle_metacarpal_l", "thumb_01_l"][..]),
        ] {
            let ps = posed_points(&world, &json, &bin, &nodes, bs);
            let (lo, hi) = ps.iter().fold((Vec3::MAX, Vec3::MIN), |(l, h), p| (l.min(*p), h.max(*p)));
            eprintln!("{part}: {} points, {lo:.3} .. {hi:.3}", ps.len());
        }
        let low = claw.iter().map(|p| p.y).fold(f32::MAX, f32::min);
        assert!((0.4..0.7).contains(&low), "the claw hangs to {low} m");
        let arms = |body: u8| {
            zone_boxes(&game, &Pose::new(Vec3::ZERO, 0.0, Stance::Stand).with_body(body))
                .filter(|b| b.zone == Zone::Arms)
                .collect::<Vec<_>>()
        };
        let profile = arms(game.body_of(&f.id));
        let out: Vec<&Vec3> = claw.iter().filter(|p| !profile.iter().any(|b| b.contains(**p, 0.02))).collect();
        assert!(
            out.is_empty(),
            "{} of {} claw points outside the claw's arm boxes, e.g. {:?}",
            out.len(),
            claw.len(),
            out.iter().take(4).collect::<Vec<_>>()
        );
        let standard = arms(0);
        let missed = claw.iter().filter(|p| !standard.iter().any(|b| b.contains(**p, 0.02))).count();
        assert!(missed > claw.len() / 4, "the standard arm boxes miss the claw ({missed} of {})", claw.len());
        // the claw stays an arm: its boxes are on the left (-x), clear of the legs' middle
        assert!(profile.iter().filter(|b| b.center.x < -0.1).count() >= 2);
    }

    /// SCRAP CLAW's world with its claw state set (`claw`), posed by `pose_rain` (the Idle clip's first frame, looking
    /// level): the world, the GLB's nodes, and the player.
    fn claw_world(
        game: &GameData,
        (json, bin): (&serde_json::Value, &[u8]),
        claw: vetf_sim::claw::ClawState,
    ) -> (World, Vec<Entity>) {
        use bevy::ecs::system::RunSystemOnce;
        let f = game.frame("scrap_claw");
        let mut world = World::new();
        world.insert_resource(data().clone());
        world.insert_resource(Data(std::sync::Arc::new(game.clone())));
        let grips = GunGrips { left: Some(Transform::from_xyz(0.0, -0.07, 0.03)), ..default() };
        let (nodes, root) = body_world(&mut world, (json, bin), game, (&f.model, &f.id), grips);
        let gun = world.get::<ChildOf>(root).unwrap().parent();
        let player = world.get::<ChildOf>(gun).unwrap().parent();
        let loadout = world.get::<PlayerLoadout>(player).unwrap().0.clone();
        let items = vetf_sim::items::ItemState { claw, ..vetf_sim::items::ItemState::for_loadout(&loadout) };
        world.entity_mut(player).insert(PlayerItems(items));
        world.run_system_once(pose_rain).unwrap();
        (world, nodes)
    }

    /// SCRAP CLAW's guard (DIRECTION_LOG 34; hitboxes.ron `claw_guard`): with the guard up as the game poses it, every
    /// vertex of the crane forearm and the claw is inside the guard profile's arm boxes, nearly all of the claw is in
    /// its guard box, and the guard box stands in front of the chest.
    #[test]
    fn the_guard_profile_holds_the_raised_claw() {
        use vetf_sim::hitbox::{Pose, zone_boxes};
        let game = GameData::embedded();
        let Some(f) = game.frames.get("scrap_claw") else { return };
        let Some((json, bin)) = glb_at(&model_files(&f.model).0) else { return };
        let up = vetf_sim::claw::ClawState { guard: Some(120), ..Default::default() };
        let (world, nodes) = claw_world(&game, (&json, &bin), up);
        let forearm = posed_points(&world, &json, &bin, &nodes, &["lowerarm_l", "lowerarm_twist_01_l"]);
        let claw = posed_points(&world, &json, &bin, &nodes, &["hand_l", "middle_metacarpal_l", "thumb_01_l"]);
        let upper = posed_points(&world, &json, &bin, &nodes, &["upperarm_l", "upperarm_twist_01_l"]);
        for (part, ps) in [("upper arm", &upper), ("forearm", &forearm), ("claw", &claw)] {
            let (lo, hi) = ps.iter().fold((Vec3::MAX, Vec3::MIN), |(l, h), p| (l.min(*p), h.max(*p)));
            eprintln!("guard up, {part}: {} points, {lo:.3} .. {hi:.3}", ps.len());
        }
        let body = game.body_now(&f.id, &up);
        assert_ne!(body, game.body_of(&f.id), "the guard's own profile");
        let boxes: Vec<_> = zone_boxes(&game, &Pose::new(Vec3::ZERO, 0.0, Stance::Stand).with_body(body))
            .filter(|b| b.zone == Zone::Arms)
            .collect();
        let all: Vec<&Vec3> = forearm.iter().chain(&claw).collect();
        let out: Vec<&&Vec3> = all.iter().filter(|p| !boxes.iter().any(|b| b.contains(***p, 0.02))).collect();
        assert!(
            out.is_empty(),
            "{} of {} points outside the guard profile's arm boxes, e.g. {:?}",
            out.len(),
            all.len(),
            out.iter().take(4).collect::<Vec<_>>()
        );
        let guard = boxes.iter().find(|b| b.guard).expect("a guard box");
        let inside = claw.iter().filter(|p| guard.contains(**p, 0.02)).count();
        assert!(inside * 10 >= claw.len() * 9, "the claw is the guard: {inside} of {}", claw.len());
        assert!(guard.center.z < -0.25 && guard.center.y > 1.0, "in front of the chest: {}", guard.center);
    }

    /// SCRAP CLAW holds no gun (DIRECTION_LOG 34): its right hand hangs free beside the hip (where `claw.free_r` puts
    /// it from the shoulder), not up at a gun's grip.
    #[test]
    fn the_free_right_hand_hangs_on_a_melee_frame() {
        let game = GameData::embedded();
        let Some(f) = game.frames.get("scrap_claw") else { return };
        let Some((json, bin)) = glb_at(&model_files(&f.model).0) else { return };
        let (world, nodes) = claw_world(&game, (&json, &bin), vetf_sim::claw::ClawState::default());
        let hand = Vec3::from(placed(&world, nodes[node_index(&json, "hand_r")]).translation);
        let chest = Vec3::from(placed(&world, nodes[node_index(&json, "spine_03")]).translation);
        assert!(hand.y < chest.y - 0.3, "the right hand hangs: {hand} (chest {chest})");
        assert!(hand.x > 0.1, "on the right side: {hand}");
    }

    /// SCRAP CLAW's speed burst leans its body forward (DIRECTION_LOG 34): with the burst running the head is well
    /// ahead of where it is standing straight (the body faces -z here), and a little lower.
    #[test]
    fn the_speed_burst_leans_the_body_forward() {
        let game = GameData::embedded();
        let Some(f) = game.frames.get("scrap_claw") else { return };
        let Some((json, bin)) = glb_at(&model_files(&f.model).0) else { return };
        let head = |claw| {
            let (world, nodes) = claw_world(&game, (&json, &bin), claw);
            Vec3::from(placed(&world, nodes[node_index(&json, "head")]).translation)
        };
        let straight = head(vetf_sim::claw::ClawState::default());
        let leaning = head(vetf_sim::claw::ClawState { burst: Some(60), ..Default::default() });
        assert!(leaning.z < straight.z - 0.08, "forward: {straight} -> {leaning}");
        assert!(leaning.y < straight.y, "and lower");
    }

    /// Every (i, j, k) below (ni, nj, nk).
    fn grid(ni: usize, nj: usize, nk: usize) -> impl Iterator<Item = (usize, usize, usize)> {
        (0..ni).flat_map(move |i| (0..nj).flat_map(move |j| (0..nk).map(move |k| (i, j, k))))
    }

    /// Every body a frame wears (and Rain) is there, or the frame falls back to Rain; each that is there has every
    /// clip, Rain's whole skeleton (the bone names the animation, IK, hand poses and springs use), the rig, both
    /// LODs on one skin and the hand sockets (skipped where the file is an unfetched Git LFS pointer). The shield socket
    /// over the head top is no longer needed: no halo is drawn over players (DIRECTION_LOG 42).
    #[test]
    fn every_body_has_the_clips_bones_and_sockets() {
        let rain = glb_at(&data().model).map(|(j, _)| j);
        let joints = |json: &serde_json::Value| -> Vec<String> {
            let nodes = json["nodes"].as_array().unwrap();
            let mut v: Vec<String> = json["skins"][0]["joints"]
                .as_array()
                .unwrap()
                .iter()
                .map(|j| nodes[j.as_u64().unwrap() as usize]["name"].as_str().unwrap().to_string())
                .collect();
            v.sort();
            v
        };
        for (id, file) in bodies() {
            if !assets_root().join(&file).exists() {
                assert_ne!(id, FALLBACK_MODEL, "the fallback must be there");
                assert_eq!(pick_model(&id, |k| k == FALLBACK_MODEL), Some(FALLBACK_MODEL));
                continue;
            }
            let Some((json, _)) = glb_at(&file) else { continue };
            let names = |key: &str| -> Vec<String> {
                json[key].as_array().unwrap().iter().filter_map(|n| n["name"].as_str().map(str::to_string)).collect()
            };
            let anims = names("animations");
            for c in Clip::ALL {
                assert!(anims.iter().any(|a| a == c.name()), "{id}: clip {} in {anims:?}", c.name());
            }
            let nodes: Vec<String> = names("nodes").iter().map(|n| rig_key(n).to_string()).collect();
            let ue5 = [
                "root",
                "spine_01",
                "neck_01",
                "clavicle_l",
                "upperarm_r",
                "lowerarm_l",
                "lowerarm_twist_01_r",
                "hand_r",
                "thigh_l",
                "calf_r",
                "foot_l",
                "ball_r",
                "index_metacarpal_l",
                "index_01_l",
                "pinky_03_r",
                "thumb_03_r",
            ];
            let springs = data().springs.chains.iter().flat_map(|c| c.bones.iter().map(String::as_str));
            for n in
                SPINE.iter().chain(&HAND_R).chain(&HAND_L).chain(&LOWER_BODY).chain(&LODS).chain(&ue5).copied().chain([
                    RIG_ROOT,
                    SOCKET_HAND_R,
                    SOCKET_HAND_L,
                ])
            {
                assert!(nodes.iter().any(|x| x == n), "{id}: node {n}");
            }
            for n in springs {
                assert!(nodes.iter().any(|x| x == n), "{id}: spring bone {n}");
            }
            assert_eq!(json["skins"].as_array().unwrap().len(), 1, "{id}: one skeleton for both LODs");
            if let Some(rain) = &rain {
                assert_eq!(joints(&json), joints(rain), "{id}: the same skeleton, bone for bone");
            }
        }
    }
}
