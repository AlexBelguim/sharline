//! Harbour Front's capture states: the evening of a mission that cuts the port's power
//! (`vetf_map_harbour_front::power`), with every lamp on or with districts already out for a minute.

use super::states::{MapState, MapStates, StateKey};
use crate::lighting::LightingKey;
use bevy::prelude::*;
use vetf_maps::harbour_front::{MAP_ID, power};
use vetf_sim::movers::MoverRuns;

pub fn states() -> MapStates {
    MapStates {
        map: MAP_ID,
        keys: &[StateKey {
            key: "power",
            values: &["on", "town", "quay", "dark"],
            about: "the evening with all lamps on, the town cut, the town and the quay cut, everything cut",
        }],
        apply,
    }
}

/// How many districts are out in a state, in the mission's order.
fn cut(state: &str) -> Option<usize> {
    ["on", "town", "quay", "dark"].iter().position(|s| *s == state)
}

fn runs(cut: usize, tick: u32, hz: f32) -> MoverRuns {
    let all = &power::data().districts;
    let mut runs = MoverRuns { cycles_off: all.iter().map(|d| d.mover.clone()).collect(), ..default() };
    for d in &all[..cut] {
        runs.start(&d.mover, power::OFF, tick.saturating_sub((60.0 * hz) as u32));
    }
    runs
}

fn apply(world: &mut World, state: &MapState) {
    use vetf_map_harbour_front_art::power::{Evening, Shown};
    let Some(cut) = state.get("power").and_then(cut) else { return };
    let shown = Shown(Some(runs(cut, state.tick, state.hz)));
    if world.get_resource::<Shown>() != Some(&shown) {
        world.insert_resource(shown);
    }
    let key = Some(Evening::embedded().lighting);
    if world.get_resource::<LightingKey>().is_some_and(|k| k.0 != key) {
        world.insert_resource(LightingKey(key));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_state_cuts_one_district_more() {
        for (n, s) in states().keys[0].values.iter().enumerate() {
            let r = runs(cut(s).unwrap(), 25_200, 120.0);
            let out = (0..3).filter(|d| power::out_for(&r, *d, 25_200, 0.0, 120.0) == Some(60.0)).count();
            assert_eq!(out, n);
            assert!(power::switchable(&r));
        }
    }
}
