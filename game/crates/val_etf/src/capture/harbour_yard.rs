//! Harbour Yard's capture states: the example of a map's registration (`capture::states`).
//!
//! The tick: the yard crane follows the simulation's tick and the quay cranes and road trucks follow the clock, so
//! at the job's tick all of them are put where that tick has them (the clock read as `tick / hz` seconds), exact to
//! the tick (the game draws the crane between ticks).
//!
//! `road_trucks`: `on` (the default) or `off` (the trucks on the public road south of the fence are hidden, for a
//! clean look at the fence).

use super::states::{MapState, MapStates, StateKey};
use crate::harbour::cranes::{CranePart, CraneRigs, YardPart, place, yard_place};
use crate::harbour::traffic::{RoadTruck, placed, road_truck_at};
use bevy::prelude::*;
use vetf_sim::maps::harbour_yard::{MAP_ID, crane};

pub fn states() -> MapStates {
    MapStates {
        map: MAP_ID,
        keys: &[StateKey {
            key: "road_trucks",
            values: &["on", "off"],
            about: "the trucks on the public road south of the fence (off: hidden)",
        }],
        apply,
    }
}

fn apply(world: &mut World, state: &MapState) {
    let pose = crane::pose(crane::secs(state.tick, 0.0, state.hz));
    let mut yard = world.query::<(&YardPart, &mut Transform)>();
    for (part, mut tf) in yard.iter_mut(world) {
        let want = yard_place(part.0, &pose);
        if *tf != want {
            *tf = want;
        }
    }
    let t = state.secs();
    if let Some(rigs) = world.get_resource::<CraneRigs>().cloned() {
        let poses: Vec<_> = rigs.0.iter().map(|r| r.pose(t)).collect();
        let mut parts = world.query::<(&CranePart, &mut Transform)>();
        for (p, mut tf) in parts.iter_mut(world) {
            let (Some(rig), Some(pose)) = (rigs.0.get(p.rig), poses.get(p.rig)) else { continue };
            let want = place(rig, pose, p.part);
            if *tf != want {
                *tf = want;
            }
        }
    }
    let shown = if state.get("road_trucks") == Some("off") { Visibility::Hidden } else { Visibility::Inherited };
    let mut trucks = world.query::<(&RoadTruck, &mut Transform, &mut Visibility)>();
    for (truck, mut tf, mut vis) in trucks.iter_mut(world) {
        let (p, yaw) = road_truck_at(truck.0, t);
        let want = placed(p, yaw, 0.0);
        if *tf != want {
            *tf = want;
        }
        vis.set_if_neq(shown);
    }
}
