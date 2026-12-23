//! The campaign in the game (DIRECTION_LOG 58; `design/systems/CAMPAIGN.md`; rules: `vetf_sim::campaign`).
//!
//! - [`host`]: the mission on the host's tick. It builds the mission machine's inputs from the world (the squad's
//!   frames, F presses and holds, hits, the enemies) and acts on what it says: drop pods, enemy waves (seat bots on
//!   team B with a Guard or Attack goal), the crane's run, the carrier's slow, beaming out, checkpoints, the end. It
//!   keeps [`vetf_net::CampaignState`] on the match entity.
//! - [`pods`]: the drop pods and the drop camera, on every client from the replicated pod drops.
//! - [`hud`]: the objective tracker, the world markers, the radio subtitles with each speaker's glyph and blip, the
//!   banners, the beam pad's countdown, the lead's bar and the debrief.
//! - [`props`]: the mission's props drawn (the console and the beam pad, in the harbour's ink and cel) and the yard
//!   crane following the mission's run.
//! - [`save`]: `campaign.ron` in the config folder, written from the end of each mission.
//!
//! The data: `game/assets/data/campaign/` ([`data`]). The lobby's mission card and briefing are `lobby.rs`'s.

pub(crate) mod host;
pub(crate) mod hud;
pub(crate) mod pods;
pub(crate) mod props;
pub(crate) mod save;

use crate::AppState;
use bevy::prelude::*;
use std::sync::OnceLock;
use vetf_net::{MatchMode, MatchState};
use vetf_sim::campaign::{CampaignData, MissionFile};

pub struct CampaignPlugin;

impl Plugin for CampaignPlugin {
    fn build(&self, app: &mut App) {
        host::build(app);
        pods::build(app);
        hud::build(app);
        props::build(app);
        save::build(app);
        app.add_systems(OnEnter(AppState::InGame), report_data)
            .add_systems(Update, mission_lighting.run_if(in_state(AppState::InGame)));
    }
}

/// The campaign's files: from the data folder (tuned without a rebuild), else the built-in copy. Read once.
pub fn data() -> &'static CampaignData {
    static DATA: OnceLock<(CampaignData, Option<String>)> = OnceLock::new();
    &DATA.get_or_init(|| CampaignData::load(&crate::config::assets_root().join("data"))).0
}

/// Whether a campaign mission plays on `map`.
pub fn playable_on(map: &str) -> bool {
    let map = map.trim().to_ascii_lowercase();
    data().missions.values().any(|m| m.map == map)
}

/// The first mission (in campaign order) on `map`, as a lobby pick.
pub fn first_on(map: &str) -> Option<u8> {
    let map = map.trim().to_ascii_lowercase();
    data().in_order().iter().position(|(.., m)| m.map == map).map(|i| i as u8)
}

/// The mission the match plays: the campaign's pick, when it is on the match's map.
pub fn mission_of(m: &MatchState) -> Option<&'static MissionFile> {
    if m.mode != MatchMode::Campaign {
        return None;
    }
    data().picked(m.settings.campaign).filter(|mf| mf.map == m.map.trim().to_ascii_lowercase())
}

/// The mission's number and title: "1-1 · NIGHT SHIFT".
pub fn mission_title(m: &MissionFile) -> String {
    match data().campaign.number_of(&m.id) {
        Some((c, n)) => format!("{c}-{n} · {}", m.title),
        None => m.title.clone(),
    }
}

/// The mission's time of day (`lighting.ron`'s key, e.g. `harbour_dusk`) while it plays; the map's own otherwise.
fn mission_lighting(
    states: Query<&vetf_net::CampaignState>,
    key: Option<ResMut<crate::lighting::LightingKey>>,
    mut last: Local<Option<String>>,
) {
    let Some(mut key) = key else { return };
    let want = states.iter().next().and_then(|s| data().mission(&s.run.mission)).and_then(|m| m.lighting.clone());
    // only when the mission's own wish changes: a capture may have set another
    if *last != want {
        key.0 = want.clone();
        *last = want;
    }
}

/// Say once if the data folder's campaign files were refused (the built-in copy plays instead).
fn report_data(mut said: Local<bool>) {
    if *said {
        return;
    }
    *said = true;
    let (_, problem) = CampaignData::load(&crate::config::assets_root().join("data"));
    if let Some(p) = problem {
        error!("{p}; using the built-in campaign files");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every mission's points on its own map, the maps in crates of their own too, and its boxes drawn as what they name.
    #[test]
    fn every_mission_stands_on_its_map() {
        vetf_maps::register();
        for m in data().missions.values() {
            let level = vetf_sim::maps::by_name(&m.map).unwrap_or_else(|| panic!("{}: no map {}", m.id, m.map));
            let bad = vetf_sim::campaign::check::on_level(m, &level);
            assert!(bad.is_empty(), "{bad:#?}");
            // its movers and their scripts, which only a registered map can tell
            let bad = vetf_sim::campaign::check::mission(data(), &m.id, m);
            assert!(bad.is_empty(), "{bad:#?}");
            for b in m.loot.iter().flat_map(|l| &l.boxes) {
                assert!(crate::world_loot::cabinet::art(&b.kind).is_some(), "{}: no box {}", m.id, b.kind);
            }
        }
    }

    /// A boss comes down on his wire whenever in the raid the player gets there: nothing the cranes carry is ever in his
    /// way.
    #[test]
    fn a_boss_has_a_clear_way_down() {
        use vetf_sim::campaign::file::{CrewRole, bevy};
        vetf_maps::register();
        for m in data().missions.values() {
            for s in m.waves.values().flat_map(|w| &w.spawns) {
                let Some(CrewRole::Boss { from_above_m, .. }) = &data().campaign.roles[&s.role].crew else { continue };
                let level = vetf_sim::maps::by_name(&m.map).unwrap();
                let half = Vec3::new(0.7, 1.1, 0.7);
                for p in s.at.iter().flat_map(|l| &m.spawn_points[l]) {
                    let foot = bevy(*p) + Vec3::Y * (half.y + 0.05);
                    for sec in (0..1200).step_by(2) {
                        level.pose_raid(vetf_sim::raid_clock::RaidClock::default().at(sec * 60, 60.0));
                        let t = level.world.trace_box(foot + Vec3::Y * *from_above_m, foot, half);
                        assert!(!t.start_solid && !t.hit(), "{}: {p:?} is blocked {sec} s in", m.id);
                    }
                }
            }
        }
    }

    /// The blackout test cuts each of the port's districts once, by its own switch, and its evening is in lighting.ron.
    #[test]
    fn the_blackout_test_cuts_the_whole_port() {
        use vetf_maps::harbour_front::power;
        use vetf_sim::campaign::file::{Action, ObjEvent, ObjectiveKind, Trigger, bevy};
        let m = data().mission("t1_blackout").unwrap();
        let cuts: Vec<(&str, &str)> = m
            .stages
            .iter()
            .flat_map(|s| &s.on)
            .filter_map(|(t, acts)| match t {
                Trigger::OnObjective(o, ObjEvent::Done) => Some((o, acts)),
                _ => None,
            })
            .flat_map(|(o, acts)| {
                acts.iter().filter_map(move |a| match a {
                    Action::StartMover(mover, script) if script == power::OFF => Some((o.as_str(), mover.as_str())),
                    _ => None,
                })
            })
            .collect();
        for d in &power::data().districts {
            assert!(m.movers.contains_key(&d.mover), "{} waits for its switch", d.mover);
            let own: Vec<_> = cuts.iter().filter(|(_, mover)| *mover == d.mover).collect();
            assert_eq!(own.len(), 1, "{}", d.mover);
            let (_, _, o) = m.objectives().enumerate().map(|(i, (s, o))| (i, s, o)).find(|(.., o)| o.id == own[0].0).unwrap();
            let ObjectiveKind::Interact { target, .. } = &o.kind else { panic!("{} is no switch", o.id) };
            let far = bevy(m.point(target).unwrap()).distance(bevy(d.switch));
            assert!(far < 2.0, "{}: the dark starts {far} m from the switch", d.mover);
        }
        let evening = vetf_map_harbour_front_art::power::Evening::embedded();
        assert_eq!(m.lighting.as_ref(), Some(&evening.lighting));
        assert!(crate::lighting::Lighting::embedded().maps.contains_key(&evening.lighting));
    }

    #[test]
    fn night_shift_plays_on_harbour_yard() {
        assert!(playable_on("harbour_yard"));
        assert!(playable_on(" Harbour_Yard "));
        assert!(!playable_on("showhome"));
        assert_eq!(first_on("harbour_yard"), Some(0));
        let m = data().mission("c1_night_shift").unwrap();
        assert_eq!(mission_title(m), "1-1 · NIGHT SHIFT");
        // the copy beside the game is the built-in one
        assert_eq!(CampaignData::load(&crate::config::assets_root().join("data")).1, None);
    }
}
