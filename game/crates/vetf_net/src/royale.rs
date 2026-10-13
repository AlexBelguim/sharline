//! The battle royale on the wire (DIRECTION_LOG 40; rules: `vetf_sim::royale`).
//!
//! - [`RoyaleState`], on the match entity while the mode is the battle royale: the stage (picking landing spots, the
//!   drop, the fight), its clock, the circle now and next, and how many robots still stand. The host updates it every
//!   tick; the HUD, the minimap, the full map, the circle's wall and the end board read it.
//! - [`RoyaleSeat`], on every player in it: where their pod lands (once the picks are resolved), their place once they
//!   fall (or win) and how long they lasted.
//! - [`LandingPick`], client to host: the spot a player clicked on the map while the pick runs.

use bevy::prelude::*;
use serde::{Deserialize, Serialize};
use vetf_sim::royale::CircleNow;

/// Where a battle royale match is.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum RoyaleStage {
    /// The lobby (or a match that has not started).
    #[default]
    Waiting,
    /// Everyone picks a landing spot on the map.
    Pick,
    /// The pods are falling (until the frames step out).
    Drop,
    /// The fight: the circle runs.
    Fight,
    /// The last robot stands (or none): the end board.
    Over,
}

/// The battle royale match, on the match entity.
#[derive(Component, Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
pub struct RoyaleState {
    pub stage: RoyaleStage,
    /// Seconds left in the pick or the drop (0 otherwise).
    pub stage_left_s: f32,
    /// Seconds since the frames stepped out of their pods (the circle's clock; frozen once over).
    pub fight_s: f32,
    /// The circle (the start circle until the fight: it covers the map).
    pub circle: CircleNow,
    /// Robots still standing, and how many dropped.
    pub alive: u16,
    pub entrants: u16,
    /// The winner once over (`None`: a draw, or not over).
    pub winner: Option<u64>,
}

impl RoyaleState {
    /// The HUD's line for the stage: "PICK YOUR LANDING 0:14", "DROPPING", the circle's ("CIRCLE CLOSES IN 1:20").
    pub fn headline(&self) -> String {
        match self.stage {
            RoyaleStage::Waiting => String::new(),
            RoyaleStage::Pick => format!("PICK YOUR LANDING {}", vetf_sim::royale::circle::clock(self.stage_left_s)),
            RoyaleStage::Drop => "DROPPING".into(),
            RoyaleStage::Fight | RoyaleStage::Over => self.circle.headline(),
        }
    }
}

/// One player in a battle royale.
#[derive(Component, Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Default)]
pub struct RoyaleSeat {
    /// In this match's drop (a player who joined during it watches).
    pub entrant: bool,
    /// Where their pod lands (set when the pick ends).
    pub landing: Option<Vec3>,
    /// Their place once they fall (1: the winner); 0 while they stand.
    pub placement: u16,
    /// Seconds they lasted from the landing (set when they fall or win).
    pub survived_s: f32,
}

/// Client -> host: my landing spot (the map plane: Bevy x, z), while the pick runs. The last one counts.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq)]
pub struct LandingPick {
    pub at: Vec2,
}

#[cfg(test)]
mod tests {
    use super::*;
    use vetf_sim::royale::{Circle, CircleStage};

    fn roundtrip<T: Serialize + for<'de> Deserialize<'de> + PartialEq + std::fmt::Debug>(v: &T) -> Vec<u8> {
        let bytes = postcard::to_allocvec(v).unwrap();
        let back: T = postcard::from_bytes(&bytes).unwrap();
        assert_eq!(&back, v);
        bytes
    }

    /// The battle royale's replicated state, its seats and the landing pick survive the wire, and stay small (the state
    /// goes out with every snapshot).
    #[test]
    fn the_royale_types_roundtrip() {
        let state = RoyaleState {
            stage: RoyaleStage::Fight,
            stage_left_s: 0.0,
            fight_s: 312.5,
            circle: CircleNow {
                phase: 3,
                stage: CircleStage::Shrink,
                left_s: 22.25,
                now: Circle::new(Vec2::new(640.0, -512.0), 241.0),
                next: Some(Circle::new(Vec2::new(600.0, -480.0), 200.0)),
                damage_per_s: 12.0,
            },
            alive: 7,
            entrants: 16,
            winner: None,
        };
        let bytes = roundtrip(&state);
        assert!(bytes.len() < 80, "the state is small: {} bytes", bytes.len());
        roundtrip(&RoyaleState { stage: RoyaleStage::Over, winner: Some(0xB070_0000_0000_0003), ..state.clone() });
        roundtrip(&RoyaleState::default());
        for stage in [RoyaleStage::Waiting, RoyaleStage::Pick, RoyaleStage::Drop] {
            roundtrip(&RoyaleState { stage, stage_left_s: 9.5, ..state.clone() });
        }
        roundtrip(&RoyaleSeat {
            entrant: true,
            landing: Some(Vec3::new(1.0, 2.0, -3.0)),
            placement: 0,
            survived_s: 0.0,
        });
        roundtrip(&RoyaleSeat { entrant: true, landing: None, placement: 4, survived_s: 401.0 });
        roundtrip(&RoyaleSeat::default());
        roundtrip(&LandingPick { at: Vec2::new(370.0, -648.0) });
    }

    /// The HUD's line follows the stage.
    #[test]
    fn the_headline_follows_the_stage() {
        let mut s = RoyaleState { stage: RoyaleStage::Pick, stage_left_s: 13.2, ..Default::default() };
        assert_eq!(s.headline(), "PICK YOUR LANDING 0:14");
        s.stage = RoyaleStage::Drop;
        assert_eq!(s.headline(), "DROPPING");
        s.stage = RoyaleStage::Fight;
        s.circle.left_s = 80.0;
        assert_eq!(s.headline(), "CIRCLE CLOSES IN 1:20");
        assert_eq!(RoyaleState::default().headline(), "");
    }
}
