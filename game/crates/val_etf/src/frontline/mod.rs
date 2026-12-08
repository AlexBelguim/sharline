//! FRONTLINE in the game (DIRECTION_LOG 50; `design/systems/FRONTLINE.md`; rules: `vetf_sim::frontline`).
//!
//! - [`host`]: the tug of war on the host: the live post's meter and captures ([`vetf_sim::frontline::FrontState`]
//!   on the match entity as [`vetf_net::FrontlineState`]), the spawns that move with the front, the capture rewards,
//!   the match's end, and the link weakening outside the active area.
//! - [`hud`]: the front bar under the header, the line in the zone, the LINK WEAK warning, the capture banners, and
//!   the posts on the minimap.
//!
//! Numbers and each map's chain: `game/assets/data/frontline.ron` ([`frontline`]).

pub(crate) mod host;
pub(crate) mod hud;

use crate::AppState;
use bevy::prelude::*;
use std::sync::OnceLock;
use std::sync::atomic::{AtomicU32, Ordering};
use vetf_sim::frontline::{FrontMap, FrontlineFile};

pub struct FrontlinePlugin;

impl Plugin for FrontlinePlugin {
    fn build(&self, app: &mut App) {
        host::build(app);
        hud::build(app);
        app.add_systems(OnEnter(AppState::InGame), report_data);
    }
}

/// `frontline.ron`: from the data folder (tuned without a rebuild), else the built-in copy. Read once.
pub fn frontline() -> &'static FrontlineFile {
    static FILE: OnceLock<(FrontlineFile, Option<String>)> = OnceLock::new();
    &FILE.get_or_init(|| FrontlineFile::load(&crate::config::assets_root().join("data"))).0
}

/// The chain of posts on `map`, if FRONTLINE can be played there.
pub fn chain(map: &str) -> Option<&'static FrontMap> {
    frontline().map(&map.trim().to_ascii_lowercase())
}

/// Whether FRONTLINE can be hosted on `map`: it has a chain of posts in `frontline.ron`.
pub fn playable_on(map: &str) -> bool {
    chain(map).is_some()
}

/// Say once if the data folder's `frontline.ron` was refused (the built-in copy plays instead).
fn report_data(mut said: Local<bool>) {
    if *said {
        return;
    }
    *said = true;
    let (_, problem) = FrontlineFile::load(&crate::config::assets_root().join("data"));
    if let Some(p) = problem {
        error!("{p}; using the built-in frontline.ron");
    }
}

/// The catch-up gear points the local player's team has now (the Loadout screen adds them to the match's budget;
/// the host adds the same to its check). Kept by [`hud`] from the match's front.
static LOCAL_CATCH_UP: AtomicU32 = AtomicU32::new(0);

pub fn local_catch_up() -> u32 {
    LOCAL_CATCH_UP.load(Ordering::Relaxed)
}

pub(crate) fn set_local_catch_up(points: u32) {
    LOCAL_CATCH_UP.store(points, Ordering::Relaxed);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn harbour_front_has_a_chain_and_harbour_yard_none() {
        assert!(playable_on("harbour_front"));
        assert!(playable_on(" Harbour_Front "));
        assert!(!playable_on("harbour_yard"));
        assert_eq!(chain("harbour_front").unwrap().posts.len(), 5);
    }
}
