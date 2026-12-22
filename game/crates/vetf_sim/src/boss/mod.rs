//! Bosses and their crews (design/systems/ENEMIES.md part C; THE STEVEDORE of Harbour Front first). Engine-free and
//! deterministic: only the host runs them, and clients draw what it replicates.
//!
//! - [`BossesFile`]: `game/assets/data/bosses.ron`, every number and place.
//! - [`hook`]: the hook he throws: the wind-up, the flight, the drag.
//! - [`swing`]: the yard crane's big hook swinging across the ground, and its shadow running ahead of it.

pub mod hook;
pub mod swing;

#[cfg(test)]
mod tests;

use crate::ai::BotSkill;
use crate::movement::collision::CollisionWorld;
use crate::rng::SplitMix;
use glam::Vec3;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

pub type P3 = (f32, f32, f32);

/// `bosses.ron`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BossesFile {
    pub crews: BTreeMap<String, CrewSpec>,
}

/// One body of a crew: the frame it wears (`frames.ron`, where its model is named) and what it carries.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MemberSpec {
    pub name: String,
    pub frame: String,
    pub weapon: String,
    pub health_mult: f32,
    /// The tier of its shield (0: none, to 4).
    pub shield: u8,
    pub skill: BotSkill,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SpotSpec {
    pub id: String,
    pub weight: f32,
    pub boss: P3,
    /// Where the boss goes in phase 2.
    pub second: P3,
    pub dockers: Vec<P3>,
    #[serde(default)]
    pub not_before_s: f32,
    /// He comes down on his wire from this far above his place (0: he stands there).
    #[serde(default)]
    pub from_above_m: f32,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DrumSpec {
    pub range_m: (f32, f32),
    pub speed_mps: f32,
    pub lift_deg: f32,
    pub every_s: f32,
}

/// His fist, for someone next to him: a wind-up, then everyone in front of him within `reach_m`.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct StrikeSpec {
    pub reach_m: f32,
    pub windup_s: f32,
    pub damage: f32,
    pub every_s: f32,
    pub knock_mps: f32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CrewSpec {
    pub map: String,
    pub chance: f32,
    pub boss: MemberSpec,
    pub dockers: Vec<MemberSpec>,
    pub spots: Vec<SpotSpec>,
    pub leash_m: f32,
    pub hold_m: f32,
    pub hunt_after: usize,
    pub hunt_m: f32,
    pub descend_mps: f32,
    pub corpse_s: f32,
    pub phase2_at: f32,
    pub strike: StrikeSpec,
    pub drum: DrumSpec,
    pub hook: hook::HookSpec,
    pub swing: Option<swing::SwingSpec>,
    pub tutorial_floor: f32,
}

impl BossesFile {
    pub fn parse(text: &str) -> Result<Self, String> {
        let f: Self = ron::from_str(text).map_err(|e| format!("bosses.ron: {e}"))?;
        f.validate()?;
        Ok(f)
    }

    pub fn embedded() -> Self {
        Self::parse(include_str!("../../../../assets/data/bosses.ron")).expect("bosses.ron is valid")
    }

    /// The file at `path`, else the built-in copy (with what was wrong with the file).
    pub fn load(path: &std::path::Path) -> (Self, Option<String>) {
        match std::fs::read_to_string(path).map(|t| Self::parse(&t)) {
            Ok(Ok(f)) => (f, None),
            Ok(Err(e)) => (Self::embedded(), Some(e)),
            Err(_) => (Self::embedded(), None),
        }
    }

    /// The crew of map `map`, if it has one.
    pub fn on_map(&self, map: &str) -> Option<(&str, &CrewSpec)> {
        self.crews.iter().find(|(_, c)| c.map == map).map(|(id, c)| (id.as_str(), c))
    }

    fn validate(&self) -> Result<(), String> {
        for (id, c) in &self.crews {
            let bad = |what: &str| Err(format!("bosses.ron {id}: {what}"));
            if !(0.0..=1.0).contains(&c.chance) || !(0.0..1.0).contains(&c.tutorial_floor) {
                return bad("chance and tutorial_floor are shares");
            }
            if !(c.phase2_at > 0.0 && c.phase2_at < 1.0) {
                return bad("phase2_at is a share of his health");
            }
            if c.spots.is_empty() || c.spots.iter().all(|s| s.weight <= 0.0) {
                return bad("no spot to stand on");
            }
            if let Some(s) = c.spots.iter().find(|s| s.dockers.len() < c.dockers.len()) {
                return bad(&format!("spot {} has too few places for the dockers", s.id));
            }
            if c.strike.windup_s < 0.4 {
                return bad("strike: a wind-up of at least 0.4 s");
            }
            if c.boss.health_mult <= 0.0 || c.dockers.iter().any(|d| d.health_mult <= 0.0) {
                return bad("health_mult above 0");
            }
            c.hook.validate().or_else(|e| bad(&e))?;
            if let Some(s) = &c.swing {
                s.validate().or_else(|e| bad(&e))?;
            }
        }
        Ok(())
    }
}

impl CrewSpec {
    /// Whether the crew turns up in the raid of `seed`, and on which spot (its index).
    pub fn roll(&self, seed: u64) -> Option<usize> {
        let mut r = SplitMix::from_parts(&[seed, 0x0B05_5E5]);
        if r.next_f32() >= self.chance {
            return None;
        }
        Some(self.pick_spot(r.next_f32()))
    }

    /// The spot `roll` (in [0, 1)) lands on, by weight.
    pub fn pick_spot(&self, roll: f32) -> usize {
        let total: f32 = self.spots.iter().map(|s| s.weight.max(0.0)).sum();
        let mut left = roll.clamp(0.0, 1.0) * total;
        for (i, s) in self.spots.iter().enumerate() {
            left -= s.weight.max(0.0);
            if left < 0.0 {
                return i;
            }
        }
        self.spots.iter().rposition(|s| s.weight > 0.0).unwrap_or(0)
    }
}

/// Whether a ball of `radius` gets from `a` to `b` past everything solid.
pub fn clear(world: &CollisionWorld, a: Vec3, b: Vec3, radius: f32) -> bool {
    let t = world.trace_box(a, b, Vec3::splat(radius));
    !t.start_solid && !t.hit()
}
