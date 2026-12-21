//! The Caretakers' machines (design/systems/ENEMIES.md part B, AI_TECH.md sections 2, 5 and 6): HOUND and SKITTER
//! first (DIRECTION_LOG 52). Engine-free and deterministic per seed, like the rest of the simulation; only the host
//! runs them, and clients draw what it replicates.
//!
//! - [`MachinesFile`]: `game/assets/data/machines.ron`, every number.
//! - [`body`]: parts, plating and damage, the hit boxes and the host's pose history (shot claims are checked against
//!   it like a player's).
//! - [`brain`]: the generic state machine (IDLE, SUSPICIOUS, ENGAGED, SEARCHING, STUNNED, DESTROYED) with each kind's
//!   attacks and broken-part sub-states; it returns [`brain::Order`]s for the host to carry out.
//! - [`senses`]: the minimal sight and hearing check behind a small trait ([`senses::Senses`]), until the bot
//!   upgrade's senses land.
//! - [`mover`]: the kinematic mover over the collision world (no physics; steps, slides, hops).
//! - [`drops`]: salvage for intact parts, scrap for broken ones.
//! - [`gait`]: the client's procedural legs (foot placement, two-bone IK), engine-free so it is tested here.

pub mod body;
pub mod brain;
pub mod drops;
pub mod gait;
pub mod mover;
pub mod senses;

#[cfg(test)]
mod tests;

use crate::zone::Zone;
use glam::Vec3;
use serde::{Deserialize, Serialize};

pub use body::{Hp, MachineHistory, MachinePose, PartHit};
pub use brain::{Act, Machine, Mind, Order};

// ---------------------------------------------------------------------------------------------- ids

/// The tag of [`machine_id`]s: a claim's victim with it is a machine (not a player, not a drill target).
pub const MACHINE_ID_TAG: u64 = 0x3AC0_0000_0000_0000;

/// The id a machine goes by on the wire and in shot claims.
pub fn machine_id(serial: u32) -> u64 {
    MACHINE_ID_TAG | serial as u64
}

/// Whether a claim's victim is a machine.
pub fn is_machine_id(id: u64) -> bool {
    id & 0xFFFF_0000_0000_0000 == MACHINE_ID_TAG
}

// ---------------------------------------------------------------------------------------------- kinds

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Kind {
    Hound,
    Skitter,
}

impl Kind {
    pub const ALL: [Kind; 2] = [Kind::Hound, Kind::Skitter];

    pub fn label(self) -> &'static str {
        match self {
            Kind::Hound => "HOUND",
            Kind::Skitter => "SKITTER",
        }
    }
}

// ---------------------------------------------------------------------------------------------- data

/// A box in a machine's own frame: `at` its centre and `half` its half extents, as (right, up, forward) metres.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct BoxSpec {
    pub at: (f32, f32, f32),
    pub half: (f32, f32, f32),
}

/// A point in a machine's frame (right, up, forward) as a local vector (x right, y up, -z forward).
pub fn local(p: (f32, f32, f32)) -> Vec3 {
    Vec3::new(p.0, p.1, -p.2)
}

/// Half extents in the local frame (forward is z, sign dropped).
pub fn local_half(h: (f32, f32, f32)) -> Vec3 {
    Vec3::new(h.0, h.1, h.2)
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct BodySpec {
    pub hp: f32,
    pub plating: u8,
    pub at: (f32, f32, f32),
    pub half: (f32, f32, f32),
}

/// What breaking a part does to the machine (ENEMIES B3, B4).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum PartEffect {
    /// The sensor head: it hears only.
    Blind,
    /// A leg: one gone, it limps (no lunge); two, it drags itself.
    Leg,
    /// The battery: it sparks for `overload.fuse_s`, then bursts.
    Overload,
    /// The gun pod: no more bursts.
    Gun,
    /// A SKITTER's legs: a hit flips it onto its back for `flip_s` (they never break).
    Flip,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PartSpec {
    pub id: String,
    pub name: String,
    pub hp: f32,
    /// Tier 0-4 (0: none).
    pub plating: u8,
    /// Weak-point multiplier on what reaches the part.
    pub mult: f32,
    /// The zone a shot claim names for it.
    pub zone: Zone,
    pub at: (f32, f32, f32),
    pub half: (f32, f32, f32),
    pub effect: PartEffect,
    /// What it drops intact (an item id and how many); broken, it is scrap.
    pub salvage: Option<(String, u8)>,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct SensesSpec {
    pub cone_deg: f32,
    pub range_m: f32,
    /// Multiplies how far a noise carries for this kind.
    pub hearing: f32,
    /// Seconds for the meter to fill on a frame seen at 20 m (closer is faster, further slower).
    pub detect_s_at_20m: f32,
    /// Eye height (m).
    pub eye_h: f32,
    /// Seconds without seeing its target before an engaged machine starts searching.
    pub lose_s: f32,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct MoveSpec {
    /// The collision box's half extents (axis-aligned, its bottom on the feet).
    pub half: (f32, f32, f32),
    pub walk_mps: f32,
    pub run_mps: f32,
    pub turn_deg_s: f32,
    pub step_up_m: f32,
    pub accel: f32,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct RangedSpec {
    pub windup_s: f32,
    pub rounds: u8,
    pub interval_s: f32,
    /// Seconds from one burst's start to the next's earliest start.
    pub every_s: f32,
    pub damage: f32,
    pub spread_deg: f32,
    /// The spread when it fires blind, at a noise.
    pub blind_spread_deg: f32,
    pub range_m: f32,
    /// The muzzle in the machine's frame.
    pub muzzle: (f32, f32, f32),
}

/// The close attack: a HOUND's lunge, a SKITTER's leap and latch.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct MeleeSpec {
    pub windup_s: f32,
    /// Starts the wind-up inside this distance.
    pub trigger_m: f32,
    /// How far the lunge or leap carries at most.
    pub reach_m: f32,
    pub time_s: f32,
    /// It lands on a frame whose middle is this close.
    pub hit_m: f32,
    pub damage: f32,
    pub zone: Zone,
    /// The `tag_slow` it leaves (seconds).
    pub slow_s: f32,
    pub recover_s: f32,
    pub every_s: f32,
    /// A SKITTER's discharge holds the halo's regen this long.
    pub regen_pause_s: f32,
    /// A leap's apex above the straight line (0: a lunge along the ground).
    pub leap_h: f32,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct OverloadSpec {
    pub fuse_s: f32,
    pub radius_m: f32,
    pub damage: f32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Knee {
    /// The knee bends forward (a HOUND's front legs).
    Forward,
    /// The hock bends backward (its hind legs).
    Back,
    /// Out to the side (a SKITTER's).
    Out,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct LegSpec {
    pub hip: (f32, f32, f32),
    /// Its place in the gait cycle (0..1).
    pub phase: f32,
    pub knee: Knee,
}

/// The client's procedural legs (AI_TECH 5).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AnimSpec {
    pub legs: Vec<LegSpec>,
    pub thigh_m: f32,
    pub shin_m: f32,
    pub stride_m: f32,
    /// Gait cycles per metre travelled.
    pub steps_per_m: f32,
    pub lift_m: f32,
    /// The share of a cycle a foot is planted.
    pub duty: f32,
    pub bob_m: f32,
    /// How far the body drops in a crouch (a lunge's wind-up).
    pub crouch_m: f32,
    /// The body's height over the feet, standing.
    pub body_h: f32,
    /// The body's and head's own movement on top of the gait (drawn only; left out, a machine holds still).
    #[serde(default)]
    pub motion: MotionSpec,
}

/// A machine's own movement on top of its gait, drawn on each client and never sent: it breathes and shifts its
/// weight standing, leans into a turn, nods with its steps, cocks its head when something is off, trembles before
/// an attack, stretches into a lunge, flinches when a part breaks, and its pod kicks with each round.
#[derive(Debug, Clone, Copy, PartialEq, Default, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct MotionSpec {
    /// Standing: the body rises and falls this far (m), this often (Hz).
    pub breathe_m: f32,
    pub breathe_hz: f32,
    /// Standing: it shifts its weight from side to side (a roll, radians), this often (Hz).
    pub sway_rad: f32,
    pub sway_hz: f32,
    /// Standing: a quick twitch of the body (m) every so many seconds (0: never). A SKITTER's.
    pub twitch_m: f32,
    pub twitch_every_s: f32,
    /// Turning: it leans into the turn, this much per radian a second, up to `turn_lean_rad`.
    pub turn_lean_s: f32,
    pub turn_lean_rad: f32,
    /// Moving: the head nods with the steps (radians).
    pub nod_rad: f32,
    /// Suspicious: the head cocks to one side (radians).
    pub tilt_rad: f32,
    /// Searching: the nose goes down to the ground (radians) and sniffs (a small nod, Hz).
    pub sniff_rad: f32,
    pub sniff_hz: f32,
    /// Stunned, or coiled for a lunge: the head hangs (radians).
    pub droop_rad: f32,
    /// An attack winding up, stunned, overloading: the body trembles (m, Hz).
    pub shake_m: f32,
    pub shake_hz: f32,
    /// A lunge's wind-up: the chest goes down, the hips up (radians).
    pub coil_rad: f32,
    /// The lunge or leap: the nose goes up as it launches (radians), settling over `lunge_s`.
    pub lunge_rad: f32,
    pub lunge_s: f32,
    /// A part breaking: the body jolts (a pitch in radians and a drop in m), over `flinch_s`.
    pub flinch_rad: f32,
    pub flinch_m: f32,
    pub flinch_s: f32,
    /// Each pod round kicks the pod back this far (m); it comes back over `pod_kick_s`.
    pub pod_kick_m: f32,
    pub pod_kick_s: f32,
    /// How long a SKITTER takes to roll onto its back when flipped, and back up (s).
    pub flip_s: f32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct KindSpec {
    pub name: String,
    pub body: BodySpec,
    pub parts: Vec<PartSpec>,
    pub senses: SensesSpec,
    pub moves: MoveSpec,
    pub sniff_s: f32,
    pub search_s: f32,
    /// How far from home a patrol wanders (0: it waits where it is, a SKITTER in its vent).
    pub patrol_m: f32,
    /// At the end of a patrol leg it stands and sweeps its head for this long (s, rolled).
    pub patrol_pause_s: (f32, f32),
    /// The distance band it circles its target in (0, 0: it rushes in).
    pub circle_m: (f32, f32),
    /// A dash's run and pause, seconds.
    pub dash_s: (f32, f32),
    pub ranged: Option<RangedSpec>,
    pub melee: MeleeSpec,
    pub overload: Option<OverloadSpec>,
    pub limp_mult: f32,
    pub drag_mult: f32,
    pub flip_s: f32,
    /// Scrap pieces always dropped (both inclusive), plus one per broken part.
    pub scrap: (u8, u8),
    /// Extra drops by chance (an item id and its chance).
    pub extra: Vec<(String, f32)>,
    pub anim: AnimSpec,
}

impl KindSpec {
    /// The index of the first part with `effect`.
    pub fn part_with(&self, effect: PartEffect) -> Option<usize> {
        self.parts.iter().position(|p| p.effect == effect)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct NetSpec {
    pub radius_m: f32,
    pub delay_s: f32,
}

/// How far players' noise carries (before a kind's `hearing`).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct NoiseSpec {
    pub shot_m: f32,
    pub suppressed_shot_m: f32,
    pub sprint_m: f32,
    pub run_m: f32,
    /// Faster than this (m/s) on the ground is running; slower is walking (silent).
    pub run_mps: f32,
    pub jet_m: f32,
    /// A frame this close is felt, seen or not.
    pub touch_m: f32,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct MeterSpec {
    pub decay_per_s: f32,
    pub noise_bump: f32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct GroupSpec {
    pub id: String,
    pub kind: Kind,
    pub count: (u8, u8),
    pub spacing_m: f32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ThirdSide {
    pub groups: Vec<String>,
    pub respawn_s: f32,
    pub min_player_m: f32,
    /// Seconds into a match before the first groups come.
    pub first_s: f32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TestSpawn {
    pub distance_m: f32,
    /// The groups F10 and F11 put down.
    pub hound: String,
    pub skitter: String,
}

/// Fair attacks (design/systems/AI_REWORK.md section 8): every attack follows a tell a player can see and hear, and
/// no tell is shorter than this.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct FairSpec {
    /// The shortest any tell may be (s): a HOUND's pod rising before a burst and its crouch before a lunge, a
    /// SKITTER's crouch before a leap and its blinking before the discharge, the battery's whine before it bursts.
    pub min_tell_s: f32,
}

/// Who a machine hunts when several frames trouble it (a three-way fight): each hit it takes from a frame adds to
/// its grudge against that frame, grudges fade, and it turns on another frame only when that one's threat is
/// clearly the larger.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct ThreatSpec {
    /// The grudge one hit adds, and how fast grudges fade (per s).
    pub hit: f32,
    pub decay_per_s: f32,
    /// It turns on an attacker whose grudge is this many times its target's (plus `hit`: one stray round is not
    /// enough).
    pub switch_margin: f32,
    /// It turns to a frame it sees that is closer than this share of the distance to its target.
    pub closer_frac: f32,
}

/// How a group works together.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct PackSpec {
    /// HOUNDs of one pack lunge one at a time: while one winds up or lunges, and for this long after (s), the
    /// others keep circling.
    pub lunge_gap_s: f32,
}

/// `game/assets/data/machines.ron`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MachinesFile {
    pub core_share: f32,
    pub attack_bots: bool,
    pub fair: FairSpec,
    pub threat: ThreatSpec,
    pub pack: PackSpec,
    pub net: NetSpec,
    pub wreck_s: f32,
    pub noise: NoiseSpec,
    pub meter: MeterSpec,
    pub hound: KindSpec,
    pub skitter: KindSpec,
    pub groups: Vec<GroupSpec>,
    pub third_side: ThirdSide,
    pub test_spawn: TestSpawn,
    pub history_s: f32,
}

const EMBEDDED: &str = include_str!("../../../../assets/data/machines.ron");

impl MachinesFile {
    pub fn embedded() -> Self {
        Self::parse(EMBEDDED).expect("game/assets/data/machines.ron is valid")
    }

    pub fn parse(text: &str) -> Result<Self, String> {
        let f: Self = ron::from_str(text).map_err(|e| format!("machines.ron: {e}"))?;
        f.validate()?;
        Ok(f)
    }

    /// From `path` when it is there and valid, else the built-in copy (and the error, to log).
    pub fn load(path: &std::path::Path) -> (Self, Option<String>) {
        match std::fs::read_to_string(path).map(|t| Self::parse(&t)) {
            Ok(Ok(f)) => (f, None),
            Ok(Err(e)) => (Self::embedded(), Some(e)),
            Err(_) => (Self::embedded(), None),
        }
    }

    pub fn kind(&self, k: Kind) -> &KindSpec {
        match k {
            Kind::Hound => &self.hound,
            Kind::Skitter => &self.skitter,
        }
    }

    pub fn group(&self, id: &str) -> Option<&GroupSpec> {
        self.groups.iter().find(|g| g.id == id)
    }

    /// Checks what the code relies on: at most 16 parts (the broken mask), legs for the gait, sane numbers, groups
    /// the third side names.
    /// Every tell of kind `k`, by name, in seconds (AI_REWORK 8: fair attacks).
    pub fn tells(&self, k: Kind) -> Vec<(&'static str, f32)> {
        let s = self.kind(k);
        let mut out = vec![("the crouch before a lunge or leap", s.melee.windup_s)];
        if let Some(r) = s.ranged {
            out.push(("the pod rising before a burst", r.windup_s));
        }
        if let Some(o) = s.overload {
            out.push(("the whine before the battery bursts", o.fuse_s));
        }
        if k == Kind::Skitter {
            out.push(("the blinking before a latched discharge", s.melee.recover_s));
        }
        out
    }

    pub fn validate(&self) -> Result<(), String> {
        let min = self.fair.min_tell_s;
        if !(min.is_finite() && min > 0.0) {
            return Err("fair.min_tell_s must be above 0".into());
        }
        let t = self.threat;
        if !(t.hit > 0.0 && t.decay_per_s >= 0.0 && t.switch_margin >= 1.0 && (0.0..=1.0).contains(&t.closer_frac)) {
            return Err("threat: hit above 0, decay 0 or more, switch_margin 1 or more, closer_frac a share".into());
        }
        if !(self.pack.lunge_gap_s >= 0.0) {
            return Err("pack.lunge_gap_s must be 0 or more".into());
        }
        for k in Kind::ALL {
            for (what, secs) in self.tells(k) {
                if !(secs >= min) {
                    return Err(format!(
                        "{}: {what} is {secs} s, shorter than fair.min_tell_s ({min} s)",
                        self.kind(k).name
                    ));
                }
            }
            let s = self.kind(k);
            if !(s.patrol_pause_s.0 >= 0.0 && s.patrol_pause_s.0 <= s.patrol_pause_s.1) {
                return Err(format!("{}: patrol_pause_s is (min, max), 0 or more", s.name));
            }
        }
        for k in Kind::ALL {
            let s = self.kind(k);
            let n = &s.name;
            if s.parts.len() > 16 {
                return Err(format!("{n}: at most 16 parts"));
            }
            if s.body.hp <= 0.0 || s.parts.iter().any(|p| p.hp <= 0.0 || p.mult <= 0.0) {
                return Err(format!("{n}: hp and mult must be above 0"));
            }
            if s.body.plating > 4 || s.parts.iter().any(|p| p.plating > 4) {
                return Err(format!("{n}: plating is a tier 0-4"));
            }
            if s.anim.legs.is_empty() || s.anim.thigh_m <= 0.0 || s.anim.shin_m <= 0.0 {
                return Err(format!("{n}: the gait needs legs"));
            }
            if !(0.05..0.95).contains(&s.anim.duty) {
                return Err(format!("{n}: duty is a share of the cycle"));
            }
            if s.senses.range_m <= 0.0 || s.senses.detect_s_at_20m <= 0.0 || s.moves.run_mps <= 0.0 {
                return Err(format!("{n}: senses and moves need positive numbers"));
            }
            let mut ids = std::collections::BTreeSet::new();
            if s.parts.iter().any(|p| !ids.insert(&p.id)) {
                return Err(format!("{n}: part ids must be unique"));
            }
        }
        for g in self.third_side.groups.iter().chain([&self.test_spawn.hound, &self.test_spawn.skitter]) {
            if self.group(g).is_none() {
                return Err(format!("third_side or test_spawn names the unknown group {g}"));
            }
        }
        if self.groups.iter().any(|g| g.count.0 == 0 || g.count.0 > g.count.1) {
            return Err("a group's count is (min, max), at least 1".into());
        }
        Ok(())
    }
}
