//! Extraction raids in the game (`vetf_sim::raid`: the plan, the extract kinds, the switch log; DIRECTION_LOG 58-61).
//!
//! A live match with world loot on a map with a raid plan (LANTERN REEF, HULLFALL, HOLLOW SUN, SKYFOOT, RIMEWELL) is a
//! raid:
//!
//! - [`host`]: players drop in at the plan's spawns; F held at a switch presses it (into the replicated switch log,
//!   [`RaidState`]); the extracts count down whoever stands in an open one and take them out of the raid (dead, no
//!   wreck, no respawn until the next match: [`RaidOut`]); key items are laid on their loot spots and used up; each
//!   player's [`RaidSeat`] says what their HUD shows. The containers on movers ride them ([`carry_containers`]).
//! - Every client ([`show_raid`]) builds the same plan, reads the extracts' state from the raid clock, the switch log
//!   and the counters, and feeds the minimap's extract marks ([`RaidView`]) and the HUD's countdown slab
//!   ([`crate::hud_pieces::HudCountdown`]: the countdown, a full extract, a missing frame upgrade, a switch's hold bar,
//!   and the end of the raid). Its words: `raid.ron` `hud`.

pub(crate) mod host;

use crate::AppState;
use crate::config::CurrentLevel;
use crate::hud_pieces::{Countdown, HudCountdown};
use bevy::prelude::*;
use lightyear::prelude::*;
use std::collections::HashSet;
use vetf_net::raid::{RaidSeat, RaidState};
use vetf_net::*;
use vetf_sim::raid::data::RaidData;
use vetf_sim::raid::riders::{carried, mover_of, openable};
use vetf_sim::raid::{ExtractKind, RaidPlan, World, plan_for, to_bevy, to_design};
use vetf_sim::raid_clock::RaidClock;

pub struct RaidPlugin;

impl Plugin for RaidPlugin {
    fn build(&self, app: &mut App) {
        host::build(app);
        app.init_resource::<RaidOut>()
            .init_resource::<RaidView>()
            .init_resource::<ClientPlan>()
            .add_systems(Update, show_raid.run_if(in_state(AppState::InGame)))
            .add_systems(OnExit(AppState::InGame), forget);
    }
}

/// The players whose raid is over (they extracted): no wreck when their body leaves the world.
#[derive(Resource, Default, Debug)]
pub(crate) struct RaidOut(pub HashSet<u64>);

/// One extract as the minimap marks it.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct RaidMark {
    pub name: String,
    /// Bevy frame.
    pub at: Vec3,
    pub open: bool,
    /// What opens it ("RIDE", "TIMED", ...).
    pub kind: String,
    /// What else it asks ("NO BACKPACK", "2 LEFT", "NEEDS DEEP SEAL").
    pub condition: String,
}

/// The raid as this client sees it: the minimap reads it (`minimap::view`).
#[derive(Resource, Default, Debug, Clone, PartialEq)]
pub(crate) struct RaidView {
    pub active: bool,
    pub marks: Vec<RaidMark>,
}

/// The plan this client built (every client builds the same from the embedded data and the level).
#[derive(Resource, Default)]
struct ClientPlan {
    map: String,
    plan: Option<RaidPlan>,
}

/// The raid's time in seconds at `tick` (the raid clock's start tick and the tick rate).
pub(crate) fn raid_seconds(clock: &RaidClock, tick: u32, hz: f32) -> f32 {
    clock.at(tick, hz).seconds()
}

/// The fixed tick rate (Hz), as the scripted movers use it (`shared::pose_scripted_movers`).
fn tick_hz(time: &Time<Fixed>) -> f32 {
    (1.0 / time.timestep().as_secs_f32().max(1e-4)).round()
}

fn forget(mut out: ResMut<RaidOut>, mut view: ResMut<RaidView>, mut plan: ResMut<ClientPlan>) {
    out.0.clear();
    *view = RaidView::default();
    *plan = ClientPlan::default();
}

/// The minimap's marks and the HUD's slab from the replicated raid.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn show_raid(
    level: Option<Res<CurrentLevel>>,
    timeline: Option<Res<LocalTimeline>>,
    time: Res<Time<Fixed>>,
    raids: Query<(&RaidState, Option<&MatchClock>)>,
    me: Query<Option<&RaidSeat>, With<Controlled>>,
    haul: Res<crate::stash::LastHaul>,
    mut cache: ResMut<ClientPlan>,
    mut view: ResMut<RaidView>,
    mut countdown: ResMut<HudCountdown>,
    mut ours: Local<bool>,
) {
    let raid = raids.iter().next().filter(|(s, _)| s.active);
    let (Some(level), Some(timeline), Some((state, clock))) = (level, timeline, raid) else {
        if *view != RaidView::default() {
            *view = RaidView::default();
        }
        if std::mem::take(&mut *ours) {
            countdown.0 = None;
        }
        return;
    };
    if cache.map != state.map || cache.plan.as_ref().is_some_and(|p| p.map != level.name) {
        cache.map = state.map.clone();
        cache.plan = (state.map == level.name).then(|| plan_for(&level.name, &level)).flatten();
    }
    let Some(plan) = cache.plan.as_ref() else { return };
    let clock = clock.map(|c| c.0).unwrap_or_default();
    let t = raid_seconds(&clock, timeline.tick().0, tick_hz(&time));
    let world = World { switches: &state.log, seed: clock.seed };
    let run = state.run();
    let status = run.statuses(plan, t, &world);
    let words = &RaidData::get().hud;
    let marks: Vec<RaidMark> = plan
        .extracts
        .iter()
        .zip(&status)
        .map(|(x, s)| RaidMark {
            name: x.name.clone(),
            at: to_bevy(s.at),
            open: s.open,
            kind: x.kind.label().to_string(),
            condition: mark_condition(x, s.uses_left, words),
        })
        .collect();
    let next = RaidView { active: true, marks };
    if *view != next {
        *view = next;
    }
    let seat = me.iter().next().flatten();
    let mut slab = seat.and_then(|seat| seat_slab(plan, seat, &status, words));
    if let (Some(slab), Some(n)) = (&mut slab, haul.0.filter(|n| *n > 0))
        && seat.is_some_and(|s| s.out.is_some())
    {
        slab.line = format!("{n} {}", words.out_haul);
    }
    if slab.is_some() || *ours {
        *ours = slab.is_some();
        if countdown.0 != slab {
            countdown.0 = slab;
        }
    }
}

/// What the minimap's list says an extract asks beyond its kind.
fn mark_condition(
    x: &vetf_sim::raid::ExtractDef,
    uses_left: Option<u32>,
    words: &vetf_sim::raid::data::HudWords,
) -> String {
    let mut out: Vec<String> = Vec::new();
    if x.no_backpack {
        out.push("NO BACKPACK".into());
    }
    if let ExtractKind::Item { item, .. } = &x.kind {
        out.push(format!("BRING {}", item.replace('_', " ").to_uppercase()));
    }
    if let Some(n) = uses_left {
        out.push(format!("{n} LEFT"));
    }
    if x.capacity > 0 {
        out.push(format!("{} AT ONCE", x.capacity));
    }
    if let Some(u) = &x.requires_upgrade {
        out.push(format!("{} {}", words.needs, u.replace('_', " ").to_uppercase()));
    }
    out.join(" · ")
}

/// The HUD's countdown slab for a player's seat: out, counting down, waiting at a full extract, a missing upgrade, or
/// holding a switch.
pub(crate) fn seat_slab(
    plan: &RaidPlan,
    seat: &RaidSeat,
    status: &[vetf_sim::raid::ExtractStatus],
    words: &vetf_sim::raid::data::HudWords,
) -> Option<Countdown> {
    let name = |i: u16| plan.extracts.get(i as usize).map(|x| x.name.to_uppercase()).unwrap_or_default();
    if let Some(i) = seat.out {
        return Some(Countdown {
            place: name(i),
            title: words.out.clone(),
            line: words.out_line.clone(),
            secs_left: 0.0,
            total_s: 0.0,
        });
    }
    if let Some(c) = seat.countdown {
        let x = plan.extracts.get(c.extract as usize)?;
        let fires_in = status.get(c.extract as usize).and_then(|s| s.fires_in);
        return Some(match fires_in {
            Some(left) => Countdown {
                place: name(c.extract),
                title: words.ride_title.clone(),
                line: words.ride_line.clone(),
                secs_left: left.max(0.0),
                total_s: (left + c.stood_s).max(1e-3),
            },
            None => Countdown {
                place: name(c.extract),
                title: words.title.clone(),
                line: words.line.clone(),
                secs_left: (x.stand_s - c.stood_s).max(0.0),
                total_s: x.stand_s,
            },
        });
    }
    if let Some(i) = seat.waiting {
        return Some(Countdown {
            place: name(i),
            title: words.full.clone(),
            line: String::new(),
            secs_left: 0.0,
            total_s: 0.0,
        });
    }
    if let Some(u) = &seat.needs {
        return Some(Countdown {
            place: String::new(),
            title: words.needs.clone(),
            line: u.replace('_', " ").to_uppercase(),
            secs_left: 0.0,
            total_s: 0.0,
        });
    }
    if let Some((id, f)) = &seat.hold {
        let def = plan.switch(id)?;
        return Some(Countdown {
            place: def.name.to_uppercase(),
            title: words.hold.clone(),
            line: def.prompt.to_uppercase(),
            secs_left: (1.0 - f).max(0.0) * def.hold_s,
            total_s: def.hold_s,
        });
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use vetf_net::raid::SeatCountdown;
    use vetf_sim::raid::switches::{SwitchDef, SwitchKind};
    use vetf_sim::raid::{ExtractDef, ExtractStatus};

    fn plan() -> RaidPlan {
        let mut p = RaidPlan::new("test");
        let mut x = ExtractDef::new("X1", "North Beam", Vec3::ZERO, 3.0);
        x.stand_s = 8.0;
        p.extracts.push(x);
        let mut ride = ExtractDef::new("X2", "Climber", Vec3::ZERO, 3.0);
        ride.kind = ExtractKind::Ride;
        p.extracts.push(ride);
        p.switches.push(SwitchDef::new(
            "I1",
            "Lamp power",
            "Throw the lamp power",
            (0.0, 0.0, 0.0),
            2.0,
            2.0,
            SwitchKind::Toggle,
        ));
        p
    }

    fn status(fires_in: Option<f32>) -> Vec<ExtractStatus> {
        let s = |f| ExtractStatus { open: true, at: Vec3::ZERO, fires_in: f, uses_left: None };
        vec![s(None), s(fires_in)]
    }

    /// The slab says what the seat says: the stand countdown, a ride's own clock, the end of the raid, a full extract,
    /// a missing frame upgrade and a switch's hold, in that order of weight; nothing for an empty seat.
    #[test]
    fn the_slab_follows_the_seat() {
        let (p, w) = (plan(), &RaidData::get().hud);
        let at = |seat: RaidSeat, fires: Option<f32>| seat_slab(&p, &seat, &status(fires), w);
        let c =
            at(RaidSeat { countdown: Some(SeatCountdown { extract: 0, stood_s: 3.0 }), ..default() }, None).unwrap();
        assert_eq!((c.title.as_str(), c.place.as_str()), (w.title.as_str(), "NORTH BEAM"));
        assert!((c.secs_left - 5.0).abs() < 1e-4 && c.total_s == 8.0);
        let c = at(RaidSeat { countdown: Some(SeatCountdown { extract: 1, stood_s: 4.0 }), ..default() }, Some(6.0))
            .unwrap();
        assert_eq!(c.title, w.ride_title);
        assert!((c.secs_left - 6.0).abs() < 1e-4 && (c.total_s - 10.0).abs() < 1e-4);
        let c = at(
            RaidSeat { out: Some(0), countdown: Some(SeatCountdown { extract: 0, stood_s: 1.0 }), ..default() },
            None,
        );
        assert_eq!(c.unwrap().title, w.out);
        assert_eq!(at(RaidSeat { waiting: Some(0), ..default() }, None).unwrap().title, w.full);
        let c = at(RaidSeat { needs: Some("deep_seal".into()), ..default() }, None).unwrap();
        assert_eq!((c.title.as_str(), c.line.as_str()), (w.needs.as_str(), "DEEP SEAL"));
        let c = at(RaidSeat { hold: Some(("I1".into(), 0.25)), ..default() }, None).unwrap();
        assert_eq!((c.title.as_str(), c.line.as_str()), (w.hold.as_str(), "THROW THE LAMP POWER"));
        assert!((c.secs_left - 1.5).abs() < 1e-4);
        assert_eq!(at(RaidSeat::default(), None), None);
    }

    /// The minimap's list says what an extract asks.
    #[test]
    fn marks_say_what_an_extract_asks() {
        let w = &RaidData::get().hud;
        let mut x = ExtractDef::new("X4", "Capsules", Vec3::ZERO, 3.0);
        x.no_backpack = true;
        x.capacity = 2;
        x.requires_upgrade = Some("deep_seal".into());
        let s = mark_condition(&x, Some(1), w);
        assert!(
            s.contains("NO BACKPACK") && s.contains("1 LEFT") && s.contains("2 AT ONCE") && s.contains("DEEP SEAL"),
            "{s}"
        );
        assert_eq!(mark_condition(&ExtractDef::new("X1", "Beam", Vec3::ZERO, 3.0), None, w), "");
    }
}

/// The host moves the containers that ride a mover (SKYFOOT's climber pods, HULLFALL's Bow) and locks the ones that
/// may not be opened now.
#[allow(clippy::too_many_arguments)]
pub(crate) fn carry_containers(
    level: Option<Res<CurrentLevel>>,
    timeline: Option<Res<LocalTimeline>>,
    time: Res<Time<Fixed>>,
    raids: Query<(Option<&RaidState>, Option<&MatchClock>), With<MatchState>>,
    mut loot: ResMut<crate::world_loot::host::HostLoot>,
    mut shown: Query<&mut WorldContainer>,
    mut riders: Local<(u64, Vec<(u32, vetf_sim::raid::riders::Mover, Vec3)>)>,
) {
    let (Some(level), Some(timeline)) = (level, timeline) else { return };
    if riders.0 != loot.generation() {
        // a new layout: the containers on movers, where they started (design frame)
        riders.0 = loot.generation();
        riders.1 = loot
            .spot_of
            .iter()
            .filter_map(|(cid, spot)| {
                let m = mover_of(&level.name, spot)?;
                let c = loot.containers.iter().find(|c| c.id == *cid)?;
                Some((*cid, m, to_design(c.pos)))
            })
            .collect();
        riders.1.sort_by_key(|r| r.0);
    }
    if riders.1.is_empty() {
        return;
    }
    let (state, clock) = raids.iter().next().unwrap_or((None, None));
    let empty = vetf_sim::raid::switches::SwitchLog::default();
    let log = state.map_or(&empty, |s| &s.log);
    let clock = clock.map(|c| c.0).unwrap_or_default();
    let t = raid_seconds(&clock, timeline.tick().0, tick_hz(&time));
    for &(cid, mover, start) in &riders.1 {
        loot.move_container(cid, to_bevy(carried(mover, start, t, log)), &mut shown);
        if openable(mover, t, log) {
            loot.locked.remove(&cid);
        } else {
            loot.locked.insert(cid);
        }
    }
}
