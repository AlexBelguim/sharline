//! FRONTLINE on the wire (DIRECTION_LOG 50; rules: `vetf_sim::frontline`).
//!
//! [`FrontlineState`], on the match entity while the mode is FRONTLINE: the live post, its meter, the lock, the clock,
//! overtime, who stands in the zone, the last capture and the end. The host decides it every tick; the HUD's front
//! bar, the zone line, the minimap's posts and the banners read it. Clients load the map's chain (its posts, spawns
//! and active areas) from their own `frontline.ron`, keyed by the level's name.

use bevy::prelude::*;
use serde::{Deserialize, Serialize};
use vetf_sim::frontline::FrontState;

/// The tug of war, on the match entity.
#[derive(Component, Serialize, Deserialize, Clone, Copy, Debug, PartialEq)]
pub struct FrontlineState(pub FrontState);

#[cfg(test)]
mod tests {
    use super::*;
    use vetf_sim::frontline::{Capture, FrontEnd, FrontlineFile, ZoneCount};
    use vetf_sim::level::Team;

    #[test]
    fn the_state_roundtrips() {
        let f = FrontlineFile::embedded();
        let mut s = FrontState::start(f.map("harbour_front").unwrap(), &f, 900.0);
        s.meter = -42.5;
        s.overtime = Some(12.0);
        s.zone = ZoneCount { a: 2, b: 1 };
        s.last_capture = Some(Capture { post: 3, team: Team::B });
        s.end = Some(FrontEnd::Won(Team::A));
        let st = FrontlineState(s);
        let bytes = postcard::to_allocvec(&st).unwrap();
        let back: FrontlineState = postcard::from_bytes(&bytes).unwrap();
        assert_eq!(back, st);
        assert!(bytes.len() < 48, "a few bytes: {}", bytes.len());
    }
}
