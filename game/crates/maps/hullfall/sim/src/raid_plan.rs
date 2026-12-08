//! HULLFALL's raid: its adapter from the map's data (spawns, extracts) to a [`RaidPlan`], its gate (the extract kinds
//! only the map can answer), and the containers that ride the Bow. `vetf_sim::raid` finds them through the map registry
//! ([`super::DEF`]).
//!
//! The drop zones' pods; E1/E5 always, E2 a FUEL CELL, E3 the Listener after SW1b, E4 the crew pad until the third
//! settle. No switches wired here: SW1a / SW1b's panels are raid.ron's, the vault doors the map's.

use super::bow;
use glam::Vec3;
use vetf_sim::level::{Level, Team};
use vetf_sim::raid::maps::zoned;
use vetf_sim::raid::riders::Mover;
use vetf_sim::raid::switches::SwitchLog;
use vetf_sim::raid::{ExtractDef, ExtractKind, Gate, RaidPlan, World};

/// HULLFALL's Listener opens after this switch (SW1b, the junction; the map's agent places SW1a and SW1b).
pub const HULLFALL_SW1: &str = "hf_sw1b";

/// The plan before raid.ron.
pub fn plan(_: &Level) -> RaidPlan {
    hullfall_plan()
}

fn hullfall_plan() -> RaidPlan {
    use super::data::{ExtractKind as K, HullfallData, Side};
    let d = HullfallData::get();
    let mut p = RaidPlan::new(super::MAP_ID);
    let zones: Vec<String> = d.insertions.iter().map(|z| z.id.clone()).collect();
    p.spawns = zoned(super::raid::spawns(), &zones, 3);
    let side = |s: Option<Side>| match s {
        Some(Side::West) => Some(Team::A),
        Some(Side::East) => Some(Team::B),
        None => None,
    };
    for e in &d.extracts {
        let at = super::raid::extract_at(&e.id).unwrap_or(Vec3::new(e.at.0, e.at.1, 0.0));
        let mut x = ExtractDef::new(&e.id, &e.name, at, e.radius_m);
        x.stand_s = e.countdown_s;
        x.for_side = side(e.for_side);
        x.kind = match &e.kind {
            K::Always => ExtractKind::Always,
            K::Item { item, warm_up_s, open_s } => {
                ExtractKind::Item { item: item.clone(), warm_up_s: *warm_up_s, open_s: *open_s, each: false }
            }
            K::Event { spin_up_s, open_s, uses } => {
                x.uses = *uses;
                ExtractKind::Switch { switch: HULLFALL_SW1.into(), delay_s: *spin_up_s, open_s: Some(*open_s) }
            }
            K::CrewPad { no_backpack } => {
                x.no_backpack = *no_backpack;
                ExtractKind::DeadAfter
            }
        };
        p.extracts.push(x);
    }
    p.gate = hullfall_gate;
    p
}

/// E4 (DeadAfter): the Bow's crew pad works until the settle's `pad_off_stage` (`bow::pad_works`), not while the Bow
/// moves; its volume rides the pad.
fn hullfall_gate(x: &ExtractDef, t: f32, _: &World) -> Gate {
    match x.kind {
        ExtractKind::DeadAfter => {
            let s = bow::settle_at(t);
            Gate { open: bow::pad_works(s.stage) && !s.moving, at: Some(bow::pad_at(s.pose)), fires_in: None }
        }
        _ => Gate::SHUT,
    }
}

// ---------------------------------------------------------------------------------------------- riders

/// The id prefix of HULLFALL's spots aboard the Bow (`hf_bow_*` in loot.ron, given in the Bow's starting pose): they
/// ride the Bow as it settles (`bow::carried_from_start`, here at any moment of a settle, not only its ends).
pub const BOW_PREFIX: &str = "hf_bow_";

/// HULLFALL's Bow (its settles pitch and slide it).
pub const BOW: Mover = Mover { name: "HullfallBow", carried: bow_carried, openable: bow_openable };

/// What spot `spot_id` rides, if anything.
pub fn mover_of(spot_id: &str) -> Option<Mover> {
    spot_id.starts_with(BOW_PREFIX).then_some(BOW)
}

fn bow_carried(start: Vec3, t: f32, _: &SwitchLog) -> Vec3 {
    bow::frame(bow::settle_at(t).pose).p(bow::frame(bow::stage_pose(0)).local(start))
}

/// The Bow's containers open at any time.
fn bow_openable(_: f32, _: &SwitchLog) -> bool {
    true
}
