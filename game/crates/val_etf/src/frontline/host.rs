//! FRONTLINE on the host (DIRECTION_LOG 50). Every tick of a live match the host counts the living, unprotected frames
//! in the live post's zone and moves the meter ([`FrontState::tick`]); a capture moves the front, and with it both
//! teams' spawns ([`FrontSpawns`]) and the active area. Everyone of the capturing team in the zone gets a full shield
//! and a magazine back. Outside the active area the link weakens: after a warning, damage ([`link_damage`], like the
//! battle royale's circle; a death to it is [`DeathCause::LinkLost`]). The match ends when a team takes the other's
//! last post, or on the clock and its overtime (`server::run_match` reads [`FrontState::end`]).

use super::{chain, frontline};
use crate::config::Data;
use crate::server::{PlayerDied, is_hosting};
use crate::shared::SimSystems;
use bevy::prelude::*;
use std::collections::HashMap;
use vetf_net::*;
use vetf_sim::Zone;
use vetf_sim::shield::ShieldState;
use vetf_sim::frontline::{FrontEnd, FrontMap, FrontState};
use vetf_sim::level::{SpawnPoint, Team};

pub(super) fn build(app: &mut App) {
    app.init_resource::<FrontSpawns>().init_resource::<LinkClock>().add_systems(
        FixedUpdate,
        (
            link_damage.before(crate::server::handle_deaths),
            front_flow.after(crate::server::handle_deaths).before(crate::server::respawn_players),
        )
            .in_set(SimSystems::Resolve)
            .run_if(is_hosting),
    );
}

/// Where each team spawns for the live post, and its catch-up gear points (none outside FRONTLINE).
#[derive(Resource, Debug, Default, Clone, PartialEq)]
pub struct FrontSpawns {
    pub a: Vec<SpawnPoint>,
    pub b: Vec<SpawnPoint>,
    pub catch_up: [u32; 2],
}

impl FrontSpawns {
    fn of(map: &FrontMap, s: &FrontState) -> Self {
        let f = frontline();
        let points = |t: Team| {
            map.spawns(t, s.live()).into_iter().map(|(pos, yaw)| SpawnPoint { pos, yaw, team: Some(t) }).collect()
        };
        FrontSpawns {
            a: points(Team::A),
            b: points(Team::B),
            catch_up: [s.catch_up(Team::A, map, f), s.catch_up(Team::B, map, f)],
        }
    }

    /// The team's spawn for a respawn: among its points whose nearest living enemy is within 15 m of the farthest
    /// one's, `roll` (in [0, 1)) picks, so a team respawning together spreads over its points. `None` outside
    /// FRONTLINE (or without a team).
    pub fn pick(&self, team: Option<Team>, enemies: &[Vec3], roll: f32) -> Option<SpawnPoint> {
        let points = match team? {
            Team::A => &self.a,
            Team::B | Team::C => &self.b,
        };
        if points.is_empty() {
            return None;
        }
        let nearest = |s: &SpawnPoint| enemies.iter().map(|e| e.distance(s.pos)).fold(f32::INFINITY, f32::min);
        let best = points.iter().map(nearest).fold(f32::NEG_INFINITY, f32::max);
        let candidates: Vec<&SpawnPoint> =
            points.iter().filter(|s| enemies.is_empty() || nearest(s) >= best - 15.0).collect();
        let i = ((roll.clamp(0.0, 1.0) * candidates.len() as f32) as usize).min(candidates.len() - 1);
        Some(*candidates[i])
    }

    /// The catch-up gear points of `team`.
    pub fn bonus(&self, team: Option<Team>) -> u32 {
        match team {
            Some(Team::A) => self.catch_up[0],
            Some(Team::B | Team::C) => self.catch_up[1],
            None => 0,
        }
    }
}

/// The match's end phase for how the front ended.
pub fn end_phase(end: FrontEnd) -> MatchPhase {
    MatchPhase::Ended {
        winner: match end {
            FrontEnd::Won(t) => Some(t),
            FrontEnd::Draw => None,
        },
        player: None,
    }
}

type FlowPlayer<'a> = (&'a PlayerInfo, &'a PlayerMove, &'a mut Vitals, &'a PlayerLoadout, &'a mut PlayerWeapon);

/// The tug of war (see the module doc). In the lobby the front waits at its start, the clock full; when the match
/// goes live (or the host restarts it) it starts afresh.
pub(crate) fn front_flow(
    data: Res<Data>,
    mut spawns: ResMut<FrontSpawns>,
    mut matches: Query<(Entity, &mut MatchState, Option<&mut FrontlineState>)>,
    mut players: Query<FlowPlayer>,
    mut commands: Commands,
    mut last_phase: Local<Option<MatchPhase>>,
) {
    let Some((match_entity, mut m, state)) = matches.iter_mut().next() else { return };
    let map = chain(&m.map).filter(|_| m.mode.is_frontline());
    let Some(map) = map else {
        if state.is_some() {
            commands.entity(match_entity).remove::<FrontlineState>();
        }
        if *spawns != FrontSpawns::default() {
            *spawns = FrontSpawns::default();
        }
        *last_phase = None;
        return;
    };
    let f = frontline();
    let fresh = || FrontState::start(map, f, m.settings.time_limit_s);
    let Some(mut state) = state else {
        let s = fresh();
        *spawns = FrontSpawns::of(map, &s);
        commands.entity(match_entity).insert(FrontlineState(s));
        return;
    };
    let went_live = m.phase == MatchPhase::Live && *last_phase != Some(MatchPhase::Live);
    // RESTART MATCH (the ESC menu) puts the clock back up in a live match.
    let restarted = m.phase == MatchPhase::Live && m.time_left_s > state.0.clock_s + 0.5;
    *last_phase = Some(m.phase);
    match m.phase {
        MatchPhase::Lobby => {
            let s = fresh();
            if state.0 != s {
                state.0 = s;
            }
        }
        MatchPhase::Live => {
            if went_live || restarted || state.0.end.is_some() {
                state.0 = fresh();
            }
            let counted: Vec<(Team, Vec3)> = players
                .iter()
                .filter(|(_, _, v, ..)| !v.health.dead && v.protected_s <= 0.0)
                .filter_map(|(i, mv, ..)| i.team.map(|t| (t, mv.0.pos)))
                .collect();
            let mut s = state.0;
            if let Some(c) = s.tick(map, f, data.tick_dt(), counted) {
                info!("FRONTLINE: team {:?} took {}", c.team, map.posts[c.post as usize].name);
                reward(f, &map.posts[c.post as usize], c.team, &mut players);
            }
            if state.0 != s {
                state.0 = s;
            }
            // The header's clock (0 in overtime).
            let left = if s.overtime.is_some() { 0.0 } else { s.clock_s };
            if (m.time_left_s - left).abs() > 1e-3 {
                m.time_left_s = left;
            }
        }
        MatchPhase::Ended { .. } => {}
    }
    // The posts each team holds stand in for the team scores (the ESC card, the scoreboard).
    let held = |t: Team| (0..map.posts.len()).filter(|&i| state.0.owner(i) == Some(t)).count() as u32;
    let scores = (held(Team::A), held(Team::B));
    if (m.score_a, m.score_b) != scores {
        (m.score_a, m.score_b) = scores;
    }
    let want = FrontSpawns::of(map, &state.0);
    if *spawns != want {
        *spawns = want;
    }
}

/// A capture's reward to every living frame of the capturing team standing in the zone: a full shield on every part
/// and magazines refilled (`frontline.ron` `rewards`).
fn reward(
    f: &vetf_sim::frontline::FrontlineFile,
    post: &vetf_sim::frontline::Post,
    team: Team,
    players: &mut Query<FlowPlayer>,
) {
    for (info, mv, mut v, lo, mut w) in players.iter_mut() {
        if v.health.dead || info.team != Some(team) || !post.contains(mv.0.pos, f.capture.zone_height_m) {
            continue;
        }
        if f.rewards.capture_full_shield {
            v.shield = ShieldState::full(&lo.0.tank);
        }
        if f.rewards.capture_refill_mags > 0 {
            let cap = lo.0.held(&w.0).mag_capacity;
            w.0.refill_mags(f.rewards.capture_refill_mags, cap);
        }
    }
}

/// Seconds each frame has stood outside the active area, and the time since the last damage pulse.
#[derive(Resource, Debug, Default)]
pub(crate) struct LinkClock {
    pub outside: HashMap<Entity, f32>,
    pub pulse_s: f32,
}

/// Whether a frame `outside_s` seconds out of the active area is hurt yet (after the warning).
pub fn link_hurts(outside_s: f32, warn_s: f32) -> bool {
    outside_s > warn_s
}

/// The link weakening (see the module doc): straight to the torso's health, in pulses, after `warn_s` outside.
#[allow(clippy::type_complexity)]
pub(crate) fn link_damage(
    data: Res<Data>,
    mut clock: ResMut<LinkClock>,
    matches: Query<(&MatchState, &FrontlineState)>,
    mut players: Query<(Entity, &PlayerInfo, &PlayerMove, &mut Vitals)>,
    mut deaths: MessageWriter<PlayerDied>,
) {
    let live = matches
        .iter()
        .next()
        .filter(|(m, s)| m.mode.is_frontline() && m.phase == MatchPhase::Live && s.0.end.is_none());
    let Some((m, state, map)) = live.and_then(|(m, s)| chain(&m.map).map(|c| (m, s, c))) else {
        clock.outside.clear();
        clock.pulse_s = 0.0;
        return;
    };
    let rules = frontline().active_area;
    let dt = data.tick_dt();
    clock.pulse_s += dt;
    let pulse = if clock.pulse_s >= rules.tick_s { std::mem::take(&mut clock.pulse_s) } else { 0.0 };
    let mut seen = Vec::new();
    for (e, info, mv, mut v) in &mut players {
        if v.health.dead || info.team.is_none() || map.in_area(mv.0.pos, state.0.live()) {
            continue;
        }
        seen.push(e);
        let out = clock.outside.entry(e).or_insert(0.0);
        *out += dt;
        if pulse <= 0.0 || !link_hurts(*out, rules.warn_s) {
            continue;
        }
        let Vitals { health, wounds, .. } = &mut *v;
        let hurt = health.apply(Zone::Torso, rules.damage_per_s * pulse, &data.weapons.spill_to_torso);
        wounds.sync(health, &m.rules);
        if hurt.died {
            deaths.write(PlayerDied { victim: e, killer: None, zone: Some(Zone::Torso), cause: DeathCause::LinkLost });
        }
    }
    clock.outside.retain(|e, _| seen.contains(e));
}

#[cfg(test)]
mod tests {
    use super::*;

    fn spawns() -> FrontSpawns {
        let map = chain("harbour_front").unwrap();
        FrontSpawns::of(map, &FrontState::start(map, frontline(), 900.0))
    }

    #[test]
    fn each_team_spawns_on_its_side_of_the_start_post() {
        let s = spawns();
        assert_eq!((s.a.len(), s.b.len()), (8, 8));
        assert!(s.a.iter().all(|p| p.pos.x < 52.5 && p.team == Some(Team::A)));
        assert!(s.b.iter().all(|p| p.pos.x > 52.5 && p.team == Some(Team::B)));
        assert_eq!(s.catch_up, [0, 0]);
        assert_eq!(s.pick(None, &[], 0.3), None, "no team, no front spawn");
        assert_eq!(FrontSpawns::default().pick(Some(Team::A), &[], 0.3), None);
    }

    #[test]
    fn a_respawn_keeps_away_from_enemies_and_spreads() {
        let s = spawns();
        // an enemy at the north end of A's row: the pick comes from the south end
        let north = s.a.iter().map(|p| p.pos).min_by(|a, b| a.z.total_cmp(&b.z)).unwrap();
        let picked = s.pick(Some(Team::A), &[north], 0.0).unwrap();
        assert!(picked.pos.distance(north) > 10.0, "{:?}", picked.pos);
        // with nobody about, the roll spreads a team over its points
        let mut spots: Vec<Vec3> = (0..8).map(|i| s.pick(Some(Team::B), &[], i as f32 / 8.0).unwrap().pos).collect();
        spots.dedup();
        assert_eq!(spots.len(), 8);
    }

    #[test]
    fn the_end_names_the_winner() {
        assert_eq!(end_phase(FrontEnd::Won(Team::B)), MatchPhase::Ended { winner: Some(Team::B), player: None });
        assert_eq!(end_phase(FrontEnd::Draw), MatchPhase::Ended { winner: None, player: None });
    }

    #[test]
    fn the_link_hurts_only_after_the_warning() {
        let w = frontline().active_area.warn_s;
        assert!(!link_hurts(w - 0.1, w));
        assert!(link_hurts(w + 0.1, w));
    }
}
