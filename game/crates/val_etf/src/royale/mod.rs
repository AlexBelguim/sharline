//! BATTLE ROYALE in the game (DIRECTION_LOG 40; `design/systems/BATTLE_ROYALE.md`; rules: `vetf_sim::royale`).
//!
//! - [`host`]: the match on the host: the landing pick, the pods, the frames stepping out with their frame and a
//!   pistol, the circle and its damage, the placements, the last robot standing, and back to the lobby; the lobby's
//!   BOTS.
//! - [`hud`]: the circle's line ("CIRCLE CLOSES IN 1:20"), the robots left, the warning outside the circle.
//! - [`map`]: the circles on the minimap and the full map, and the landing pick on the full map.
//! - [`wall`]: the circle's wall in the world and the red edge on the screen outside it.
//! - [`pods`]: the drop pods falling, landing and opening.
//! - [`view`]: the pick's and the drop's cameras, spectating, the end board.
//! - [`loot`]: the loot spots laid out through the world loot API for the fight.
//! - [`bots`]: the bots' walkable grid, legs and finds.
//!
//! Numbers: `game/assets/data/battle_royale.ron` ([`royale`]).

pub(crate) mod bots;
pub(crate) mod host;
pub(crate) mod hud;
pub(crate) mod loot;
pub(crate) mod map;
pub(crate) mod pods;
pub(crate) mod view;
pub(crate) mod wall;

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
        bots::build(app);
        loot::build(app);
        hud::build(app);
        map::build(app);
        wall::build(app);
        pods::build(app);
        view::build(app);
        app.init_resource::<RoyaleCam>()
            .init_resource::<DropClock>()
            .add_systems(OnEnter(AppState::InGame), report_data)
            .add_systems(
                Update,
                tick_drop_clock.before(crate::render::UpdateCameraSet).run_if(in_state(AppState::InGame)),
            );
    }
}

/// A camera the battle royale puts in place of the player's eye (`render::update_camera` takes it): where it is and
/// its vertical field of view.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CamPose {
    pub transform: Transform,
    pub fov_deg: f32,
}

/// The battle royale's camera this frame (none: the player's own view).
#[derive(Resource, Debug, Default, Clone, Copy, PartialEq)]
pub struct RoyaleCam(pub Option<CamPose>);

/// Seconds since the pods launched, on this client's clock: kept in step with the host's drop countdown (it jumps only
/// when it drifts a good way), so the pods fall smoothly between snapshots. Past the drop: the whole drop.
#[derive(Resource, Debug, Default, Clone, Copy, PartialEq)]
pub struct DropClock {
    pub t: f32,
    start: Option<f32>,
}

impl DropClock {
    /// Follow the host's drop clock (`host_t` seconds since the launch) at local time `now`.
    pub fn follow(&mut self, now: f32, host_t: f32) {
        let start = self.start.get_or_insert(now - host_t);
        if ((now - *start) - host_t).abs() > 0.3 {
            *start = now - host_t;
        }
        self.t = (now - *start).max(0.0);
    }
}

fn tick_drop_clock(time: Res<Time>, states: Query<&vetf_net::RoyaleState>, mut clock: ResMut<DropClock>) {
    use vetf_net::RoyaleStage;
    let total = royale().drop.total_s();
    match states.iter().next().map(|s| (s.stage, s.stage_left_s)) {
        Some((RoyaleStage::Drop, left)) => clock.follow(time.elapsed_secs(), (total - left).max(0.0)),
        Some((RoyaleStage::Fight | RoyaleStage::Over, _)) => *clock = DropClock { t: total, start: None },
        _ => *clock = DropClock::default(),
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

#[cfg(test)]
mod tests {
    use super::*;

    /// The local drop clock runs smoothly on its own and only jumps when the host's says it drifted.
    #[test]
    fn the_drop_clock_follows_the_host() {
        let mut c = DropClock::default();
        c.follow(100.0, 2.0);
        assert!((c.t - 2.0).abs() < 1e-5);
        c.follow(100.5, 2.4);
        assert!((c.t - 2.5).abs() < 1e-5, "a snapshot a little behind: keep our own clock");
        c.follow(101.0, 4.0);
        assert!((c.t - 4.0).abs() < 1e-5, "far off: jump to the host's");
    }
}
