//! BATTLE ROYALE in the game (DIRECTION_LOG 40; `design/systems/BATTLE_ROYALE.md`; rules: `vetf_sim::royale`).
//!
//! - [`host`]: the match on the host: the landing pick, the pods, the frames stepping out with their frame and a
//!   pistol, the circle and its damage, the placements, the last robot standing, and back to the lobby; the lobby's
//!   BOTS.
//! - [`hud`]: the circle's line ("CIRCLE CLOSES IN 1:20"), the robots left, the warning outside the circle.
//!
//! Numbers: `game/assets/data/battle_royale.ron` ([`royale`]).

pub(crate) mod host;
pub(crate) mod hud;

use crate::AppState;
use bevy::prelude::*;
use std::sync::OnceLock;
use vetf_net::MatchMode;
use vetf_sim::GameData;
use vetf_sim::royale::RoyaleFile;

pub struct RoyalePlugin;

impl Plugin for RoyalePlugin {
    fn build(&self, app: &mut App) {
        host::build(app);
        hud::build(app);
        app.add_systems(OnEnter(AppState::InGame), report_data);
    }
}

/// `battle_royale.ron`: from the data folder (tuned without a rebuild), else the built-in copy. Read once.
pub fn royale() -> &'static RoyaleFile {
    static FILE: OnceLock<(RoyaleFile, Option<String>)> = OnceLock::new();
    &FILE.get_or_init(|| RoyaleFile::load(&crate::config::assets_root().join("data"))).0
}

/// Say once if the data folder's `battle_royale.ron` was refused (the built-in copy plays instead).
fn report_data(mut said: Local<bool>) {
    if *said {
        return;
    }
    *said = true;
    let (_, problem) = RoyaleFile::load(&crate::config::assets_root().join("data"));
    if let Some(p) = problem {
        error!("{p}; using the built-in battle_royale.ron");
    }
}

/// The match settings a lobby of `mode` opens with: the mode's `rules.ron` values, and in the battle royale its
/// BOTS from `battle_royale.ron`.
pub fn mode_settings(data: &GameData, mode: MatchMode) -> vetf_net::MatchSettings {
    let mut s = data.rules.deathmatch(mode).settings();
    if mode.is_royale() {
        s.bots = royale().lobby.default_bots;
    }
    s
}
