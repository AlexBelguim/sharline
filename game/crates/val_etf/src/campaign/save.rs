//! The campaign's save (CAMPAIGN.md 4.5): `campaign.ron` in the config folder, each player's own. Every squad member's
//! game records the mission when it ends (won or not: intel found counts either way), from the replicated state. The
//! lobby's mission card reads it (what is done, the best time, intel found).

use crate::AppState;
use bevy::prelude::*;
use lightyear::prelude::*;
use vetf_net::*;
use vetf_sim::campaign::MissionPhase;
use vetf_sim::campaign::save::{CampaignSave, MissionResult};
use vetf_sim::level::Team;

/// The save's file name in the config folder.
pub const FILE: &str = "campaign.ron";

pub(super) fn build(app: &mut App) {
    app.insert_resource(CampaignProgress(load())).add_systems(Update, record_end.run_if(in_state(AppState::InGame)));
}

/// This player's campaign save.
#[derive(Resource, Debug, Clone, PartialEq)]
pub struct CampaignProgress(pub CampaignSave);

/// The save from the config folder (none, or one that does not parse: a fresh one, said in the log).
pub fn load() -> CampaignSave {
    let path = crate::user_config::config_dir().join(FILE);
    match std::fs::read_to_string(&path) {
        Ok(text) => CampaignSave::parse(&text).unwrap_or_else(|e| {
            warn!("{e}; starting a fresh campaign save");
            CampaignSave::default()
        }),
        Err(_) => CampaignSave::default(),
    }
}

/// The result of the mission `state` played, once it is over.
pub fn result_of(state: &CampaignState, hz: f32) -> Option<MissionResult> {
    let s = &state.run;
    if s.phase == MissionPhase::Running {
        return None;
    }
    let end = s.end_tick?;
    Some(MissionResult {
        mission: s.mission.clone(),
        won: s.phase == MissionPhase::Won,
        difficulty: s.difficulty,
        time_s: end.saturating_sub(s.start_tick) as f32 / hz.max(1.0),
        intel: s.intel.clone(),
    })
}

/// Record the mission once it ends (once per mission run), if this player was in the squad.
fn record_end(
    cli: Res<crate::config::Cli>,
    fixed: Res<Time<Fixed>>,
    states: Query<&CampaignState>,
    me: Query<&PlayerInfo, With<Controlled>>,
    mut progress: ResMut<CampaignProgress>,
    mut done: Local<Option<(String, u32)>>,
) {
    let Some(state) = states.iter().next() else { return };
    let hz = (1.0 / fixed.timestep().as_secs_f32().max(1e-4)).round();
    let Some(r) = result_of(state, hz) else { return };
    let key = (state.run.mission.clone(), state.run.start_tick);
    if done.as_ref() == Some(&key) {
        return;
    }
    *done = Some(key);
    if !me.iter().next().is_some_and(|i| i.team == Some(Team::A)) {
        return;
    }
    let changed = progress.0.record(super::data(), &r);
    info!("campaign: {} {} in {:.0} s", r.mission, if r.won { "won" } else { "failed" }, r.time_s);
    // Scripted runs (screenshots, tests on the desktop) leave the player's save alone.
    if changed && !cli.automated() {
        let dir = crate::user_config::config_dir();
        let write = std::fs::create_dir_all(&dir).and_then(|_| std::fs::write(dir.join(FILE), progress.0.to_text()));
        if let Err(e) = write {
            warn!("campaign save: {e}");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use vetf_sim::campaign::{Difficulty, MissionState};

    #[test]
    fn a_finished_run_is_a_result_and_a_running_one_is_not() {
        let mut s = CampaignState {
            run: MissionState {
                mission: "c1_night_shift".into(),
                difficulty: Difficulty::Hard,
                start_tick: 60,
                ..default()
            },
            ..default()
        };
        assert_eq!(result_of(&s, 60.0), None);
        s.run.phase = MissionPhase::Won;
        s.run.end_tick = Some(60 + 600 * 60);
        s.run.intel = vec!["c1_crane_log".into()];
        let r = result_of(&s, 60.0).unwrap();
        assert!(r.won && r.difficulty == Difficulty::Hard && (r.time_s - 600.0).abs() < 1e-3);
        let mut save = CampaignSave::default();
        assert!(save.record(super::super::data(), &r));
        assert!(save.done("c1_night_shift"));
        assert_eq!(CampaignSave::parse(&save.to_text()).unwrap(), save);
    }
}
