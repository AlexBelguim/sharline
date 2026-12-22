//! A boss on the wire (`vetf_sim::boss`; design/systems/ENEMIES.md C2). He is a player the host simulates, like a bot,
//! so his body, health and place go out as theirs do; this is what he does besides: the hook he throws and the crane's
//! swing. Everyone works out where the hook is from it (the numbers are `bosses.ron`), so it changes only when a
//! throw changes phase.

use bevy::prelude::*;
use lightyear::prelude::*;
use serde::{Deserialize, Serialize};
use vetf_sim::boss::swing::SwingRun;

/// What a boss's hook is doing.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Default)]
pub enum HookShow {
    /// In his hand.
    #[default]
    Rest,
    /// The arm swings back: the tell.
    Windup,
    /// On its way from `from` along `dir`.
    Fly { from: Vec3, dir: Vec3 },
    /// In this player, dragging them.
    Drag { victim: u64 },
    /// Coming back along the wire, `dist` metres out when it started.
    Reel { from: Vec3, dir: Vec3, dist: f32 },
}

#[derive(Component, Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Default)]
pub struct BossShow {
    /// Which of `bosses.ron`'s crews he leads (its place in the file's order).
    pub crew: u8,
    pub hook: HookShow,
    /// He is hitting someone next to him (counts up, one per strike).
    pub strikes: u8,
    /// The crane swinging for him.
    pub swing: Option<SwingRun>,
    /// He is coming down on his wire.
    pub descending: bool,
}

/// Registers the boss's component (from `ProtocolPlugin`, the same on every build).
pub fn register(app: &mut App) {
    app.component::<BossShow>().replicate();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_boss_survives_the_wire_and_stays_small() {
        let run = SwingRun { crane: 2, beam: 3, along: 0.5, heading: 1.2, ground_y: 0.1, start_tick: 90_000 };
        for hook in [
            HookShow::Rest,
            HookShow::Windup,
            HookShow::Fly { from: Vec3::new(1.0, 2.0, 3.0), dir: Vec3::X },
            HookShow::Drag { victim: 0xB070_0000_0000_0001 },
            HookShow::Reel { from: Vec3::ONE, dir: Vec3::Z, dist: 12.0 },
        ] {
            let show = BossShow { crew: 0, hook, strikes: 3, swing: Some(run), descending: true };
            let bytes = postcard::to_allocvec(&show).unwrap();
            assert!(bytes.len() <= 56, "{} bytes", bytes.len());
            assert_eq!(postcard::from_bytes::<BossShow>(&bytes).unwrap(), show);
        }
    }
}
