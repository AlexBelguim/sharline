//! LANTERN REEF's raid: its adapter from the map's data (spawns, extracts) to a [`RaidPlan`] and its gate (the extract
//! kinds only the map can answer). `vetf_sim::raid::plan_for` finds it through the map registry ([`super::DEF`]).
//!
//! The insertion zones' team spawns; X1 rides the Glass Lift's car, X2 the Mule's hold while docked, X3 the drain
//! lever (raid.ron), X4 capsules (no backpack), X5/X6 bells.

use glam::Vec3;
use vetf_sim::level::{Level, Team};
use vetf_sim::raid::maps::{v3, zoned};
use vetf_sim::raid::{ExtractDef, ExtractKind, Gate, RaidPlan, World};

fn reef_side(s: &str) -> Option<Team> {
    match s {
        "north" => Some(Team::A),
        "south" => Some(Team::B),
        _ => None,
    }
}

/// The plan before raid.ron.
pub fn plan(_: &Level) -> RaidPlan {
    lantern_reef_plan()
}

fn lantern_reef_plan() -> RaidPlan {
    use super::data::{ExtractKind as K, ReefData};
    let d = ReefData::get();
    let mut p = RaidPlan::new(super::MAP_ID);
    let zones: Vec<String> = d.raid.insertions.iter().map(|z| z.id.clone()).collect();
    p.spawns = zoned(super::raid::team_spawns(), &zones, super::raid::PER_ZONE);
    for e in &d.raid.extracts {
        let mut x = ExtractDef::new(&e.id, &e.name, v3(e.at), e.radius);
        x.stand_s = e.secs;
        x.capacity = e.capacity;
        x.for_side = reef_side(&e.for_side);
        x.kind = match e.kind {
            K::Ride => ExtractKind::Ride,
            K::Timed => ExtractKind::Timed { windows: vec![] },
            // the lever's numbers are raid.ron's (MAP.md M10); without them, open while it was ever pulled
            K::Drain => ExtractKind::Switch { switch: "lr_drain".into(), delay_s: 0.0, open_s: None },
            K::NoPack => ExtractKind::NoBackpack,
            K::Always => ExtractKind::Always,
        };
        p.extracts.push(x);
    }
    p.gate = lantern_reef_gate;
    p
}

/// X1 (Ride): the Glass Lift's car. Its volume rides the car's floor; it carries from the doors shutting at the island
/// to the top (the ride is the countdown). X2 (Timed): the Mule's hold, open while docked until the hatch shuts.
fn lantern_reef_gate(x: &ExtractDef, t: f32, _: &World) -> Gate {
    use super::data::ReefData;
    let d = ReefData::get();
    match x.kind {
        ExtractKind::Ride => {
            let l = d.lift;
            let (z, _) = super::movers::lift_at(t);
            let at = Some(Vec3::new(x.at.x, x.at.y, z));
            if t < l.opens_at_s {
                return Gate { at, ..Gate::SHUT };
            }
            let u = (t - l.opens_at_s) % l.period();
            let riding = u >= l.board_s && u < l.board_s + l.up_s;
            Gate { open: riding, at, fires_in: riding.then(|| l.board_s + l.up_s - u) }
        }
        ExtractKind::Timed { .. } => {
            let m = &d.mule;
            for &dock in &m.docks_at_s {
                let (from, to) = (dock + m.surface_s, dock + m.surface_s + m.docked_s - m.hatch_shuts_before_s);
                if t >= from && t < to {
                    return Gate { open: true, at: None, fires_in: Some(to - t) };
                }
            }
            Gate::SHUT
        }
        _ => Gate::SHUT,
    }
}
