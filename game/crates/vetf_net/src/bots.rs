//! Bots on the wire (design/systems/AI_REWORK.md section 6): what a bot says. A bot is an ordinary player to every
//! client (its components are the players'); the one thing of its own is its voice. The host sends a [`BotCallout`]
//! to the players in earshot when a bot speaks (DIRECTION_LOG 52: readable enemies); the client looks the line up in
//! its own `bots.ron` (`callouts`) and plays it at the speaker.
//!
//! Registered by [`register`] from `ProtocolPlugin` (one line there).

use bevy::prelude::*;
use lightyear::prelude::*;
use serde::{Deserialize, Serialize};
use vetf_sim::ai::plan::CalloutKind;
use vetf_sim::ai::squad::Callout;

/// Host -> a player in earshot: bot `from` (a player id) says line `line` of kind `kind` ([`CalloutKind::index`]).
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
pub struct BotCallout {
    pub from: u64,
    pub kind: u8,
    pub line: u8,
}

impl BotCallout {
    pub fn of(c: Callout) -> Self {
        Self { from: c.from, kind: c.kind.index(), line: c.line }
    }

    /// The kind, if this build knows it.
    pub fn kind(&self) -> Option<CalloutKind> {
        CalloutKind::from_index(self.kind)
    }
}

/// Registers the bots' message (call from `ProtocolPlugin`, the same on every build).
pub fn register(app: &mut App) {
    app.register_message::<BotCallout>().add_direction(NetworkDirection::ServerToClient);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_callout_survives_the_wire_and_stays_small() {
        for kind in CalloutKind::ALL {
            let c = BotCallout::of(Callout { from: 0xB070_0000_0000_0003, kind, line: 2 });
            let bytes = postcard::to_allocvec(&c).unwrap();
            let back: BotCallout = postcard::from_bytes(&bytes).unwrap();
            assert_eq!(back, c);
            assert_eq!(back.kind(), Some(kind));
            // A varint id (up to 10 bytes) and two small numbers.
            assert!(bytes.len() <= 12, "{} bytes", bytes.len());
        }
        // A kind from a newer build is dropped, not misread.
        assert_eq!(BotCallout { from: 1, kind: 200, line: 0 }.kind(), None);
        // Every line a bot can say has a number that fits.
        let t = vetf_sim::bot::BotTuning::embedded();
        for kind in CalloutKind::ALL {
            assert!(t.line(kind, 0).is_some(), "{kind:?}");
        }
    }
}
