//! The shared AI layer (design/systems/ENEMIES.md part A, AI_TECH.md build step 1): senses, memory, the aim model,
//! fight legs and a small decision table. Engine-free and seeded like the rest of `vetf_sim`: every function here is a
//! pure function of its inputs and the agent's own seed, so the host can run it and tests can replay it.
//!
//! The bot players' wrapper is [`crate::bot`]; the machines (HOUND, SKITTER) call the same senses and memory. The public
//! API they need is small:
//!
//! - [`Body`]: a frame (or later a machine part) as the senses read it this tick: its head, chest and hips, its velocity,
//!   its gait, whether it fired. [`Body::of_pose`] builds one from a hitbox pose.
//! - [`Noise`]: a sound this tick (footsteps from [`move_noise`], gunshots from `weapons.ron` `noise_m`, landings).
//! - [`senses::Perception`]: one agent's senses and memory. [`senses::Perception::tick`] every tick with its
//!   [`senses::SenseCfg`], its eyes and the bodies and noises around; [`senses::Perception::on_hit`] when hurt;
//!   [`senses::Perception::blind`] for an EMP stun. Read [`memory::Memory`] through `perception.memory`: what it saw
//!   (and where), what it heard (with an error), and when.
//! - [`aim::Aim`]: the human aim model (reaction, flick, settle, tracking lag, recoil, flinch) for anything that turns a
//!   view or a turret toward a point.

pub mod aim;
pub mod legs;
pub mod memory;
pub mod mind;
pub mod nav;
pub mod plan;
pub mod senses;
pub mod squad;

#[cfg(test)]
mod arena;
#[cfg(test)]
mod arena_tests;
#[cfg(test)]
mod bench;
#[cfg(test)]
mod duel;
#[cfg(test)]
mod legs_tests;
#[cfg(test)]
mod nav_tests;
#[cfg(test)]
mod tests;

pub use aim::{Aim, AimSpec};
pub use legs::{Footwork, FootworkSpec, LegsOut, LegsSpec};
pub use memory::{Contact, Memory, MemorySpec};
pub use mind::{Act, Situation, decide};
pub use senses::{HearingSpec, Perception, SenseCfg, SightSpec, SkillSenses};

use crate::GameData;
use crate::data::NoiseSpec;
use crate::hitbox::{Pose, zone_boxes};
use crate::input::{Buttons, MAX_PITCH, view_dir};
use crate::movement::{MoveMode, MoveState, Stance};
use crate::rng::SplitMix;
use crate::zone::Zone;
use glam::Vec3;
use serde::{Deserialize, Serialize};
use std::f32::consts::{PI, TAU};

/// The host's BOT SKILL (lobby, `MatchSettings::bot_skill`): one block of `bots.ron` `skills` each.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, PartialOrd, Ord, Serialize, Deserialize)]
pub enum BotSkill {
    Recruit,
    #[default]
    Regular,
    Veteran,
    Elite,
}

impl BotSkill {
    pub const ALL: [BotSkill; 4] = [BotSkill::Recruit, BotSkill::Regular, BotSkill::Veteran, BotSkill::Elite];

    pub fn label(self) -> &'static str {
        match self {
            BotSkill::Recruit => "RECRUIT",
            BotSkill::Regular => "REGULAR",
            BotSkill::Veteran => "VETERAN",
            BotSkill::Elite => "ELITE",
        }
    }

    /// `--bot-skill` on the command line: the label, any case.
    pub fn parse(s: &str) -> Option<BotSkill> {
        Self::ALL.into_iter().find(|k| k.label().eq_ignore_ascii_case(s.trim()))
    }
}

/// How a body moves, as a watcher reads it (the detection meter fills faster for a sprinting body).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Gait {
    #[default]
    Still,
    /// Crouched and still: the hardest to spot.
    CrouchStill,
    /// Walking, jogging, crouch-walking, in the air.
    Moving,
    /// Sprinting, sliding, jetting, on a zipline.
    Sprint,
}

impl Gait {
    /// The gait of a moving body (`jog`: the jog speed, m/s).
    pub fn of(mv: &MoveState, jog: f32) -> Gait {
        match mv.mode {
            MoveMode::Slide | MoveMode::Jetpack | MoveMode::Zipline => return Gait::Sprint,
            MoveMode::Air | MoveMode::Mantle => return Gait::Moving,
            MoveMode::Ground => {}
        }
        if mv.horizontal_speed() < 0.08 * jog.max(0.1) {
            if mv.stance == Stance::Crouch { Gait::CrouchStill } else { Gait::Still }
        } else if mv.sprinting {
            Gait::Sprint
        } else {
            Gait::Moving
        }
    }
}

/// Which of a body's three sight points a ray reached (bit flags).
pub const HEAD: u8 = 1;
pub const CHEST: u8 = 2;
pub const HIPS: u8 = 4;

/// A body the senses can look at this tick.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Body {
    pub id: u64,
    pub head: Vec3,
    pub chest: Vec3,
    pub hips: Vec3,
    pub vel: Vec3,
    pub gait: Gait,
    /// It fired this tick: a muzzle in view.
    pub firing: bool,
    /// It stands in a dark interior (detection slower).
    pub dark: bool,
}

impl Body {
    /// Head, chest and hips, in [`HEAD`], [`CHEST`], [`HIPS`] order.
    pub fn points(&self) -> [Vec3; 3] {
        [self.head, self.chest, self.hips]
    }

    /// A body from a hitbox pose: the head's centre, the torso's centre, and the bottom of the torso.
    pub fn of_pose(data: &GameData, id: u64, pose: &Pose, vel: Vec3, gait: Gait) -> Body {
        let mut head = pose.pos + Vec3::Y * 1.6;
        let mut chest = pose.pos + Vec3::Y * 1.2;
        let mut hips = pose.pos + Vec3::Y * 0.9;
        for b in zone_boxes(data, pose) {
            match b.zone {
                Zone::Head if !b.guard => head = b.center,
                Zone::Torso if !b.guard => {
                    chest = b.center;
                    hips = b.center - Vec3::Y * b.half.y * 0.85;
                }
                _ => {}
            }
        }
        Body { id, head, chest, hips, vel, gait, firing: false, dark: false }
    }
}

/// A sound this tick: who made it, where, and how far it carries (m).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Noise {
    pub from: u64,
    pub at: Vec3,
    pub radius_m: f32,
}

/// How far a moving body's own movement carries this tick (`movement.ron` `noise_radius_m`): walking and crouching
/// are silent (WALK held, or no faster than half-way between walk and jog), jogging, sprinting, sliding, jetting,
/// zipline rides and mantles are heard; a Heavy halo is louder (`heavy`). Landings and reloads are events the host
/// adds on their own.
pub fn move_noise(spec: &NoiseSpec, mv: &MoveState, walk: f32, jog: f32, heavy: bool) -> f32 {
    let base = match mv.mode {
        MoveMode::Zipline => spec.zipline,
        MoveMode::Jetpack => spec.jet_loop,
        MoveMode::Mantle => spec.mantle,
        MoveMode::Slide => spec.slide,
        MoveMode::Air => 0.0,
        MoveMode::Ground => {
            let speed = mv.horizontal_speed();
            if speed < 0.2 {
                0.0
            } else if mv.stance == Stance::Crouch {
                spec.crouch
            } else if mv.sprinting {
                spec.sprint
            } else if mv.prev_buttons.held(Buttons::WALK) || speed <= (walk + jog) * 0.5 {
                spec.walk
            } else {
                spec.jog
            }
        }
    };
    if heavy { base * spec.heavy_mult } else { base }
}

/// The view angles (yaw, pitch, radians) that look from `eye` at `at`: the inverse of [`view_dir`].
pub fn aim_angles(eye: Vec3, at: Vec3) -> (f32, f32) {
    let d = (at - eye).normalize_or_zero();
    if d == Vec3::ZERO {
        return (0.0, 0.0);
    }
    let yaw = (-d.x).atan2(-d.z).rem_euclid(TAU);
    let pitch = d.y.clamp(-1.0, 1.0).asin().clamp(-MAX_PITCH, MAX_PITCH);
    (yaw, pitch)
}

/// The movement input (x strafe right, y forward) that walks along `dir` (across) for a view turned to `yaw`.
pub fn view_move(yaw: f32, dir: Vec3) -> glam::Vec2 {
    let (forward, right) = crate::input::yaw_basis(yaw);
    glam::Vec2::new(dir.dot(right), dir.dot(forward)).clamp_length_max(1.0)
}

/// The angle (radians) between two views.
pub fn view_gap(a: (f32, f32), b: (f32, f32)) -> f32 {
    view_dir(a.0, a.1).angle_between(view_dir(b.0, b.1))
}

/// An angle wrapped into (-PI, PI].
pub fn wrap(a: f32) -> f32 {
    let w = (a + PI).rem_euclid(TAU) - PI;
    if w <= -PI { w + TAU } else { w }
}

/// A standard normal draw (Box-Muller).
pub fn gauss(rng: &mut SplitMix) -> f32 {
    let u = rng.next_f32().max(1e-7);
    let v = rng.next_f32();
    (-2.0 * u.ln()).sqrt() * (TAU * v).cos()
}

/// Uniform in [lo, hi].
pub fn between(rng: &mut SplitMix, (lo, hi): (f32, f32)) -> f32 {
    lo + (hi - lo) * rng.next_f32()
}
