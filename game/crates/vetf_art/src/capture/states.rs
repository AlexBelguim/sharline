//! Map states for capture: what a map can be shown in besides its tick (RIMEWELL's whiteout, HOLLOW SUN's vent
//! phase, OPALINE's list angle...). Each map's own module registers the named states it knows how to apply, with one
//! call in its plugin:
//!
//! ```ignore
//! app.add_capture_states(MapStates {
//!     map: MAP_ID,
//!     keys: &[StateKey { key: "whiteout", values: &["off", "on"], about: "the storm's white-out" }],
//!     apply: |world, state| {
//!         let on = state.get("whiteout") == Some("on");
//!         // set a resource your systems read, move or hide entities...
//!     },
//! });
//! ```
//!
//! A job naming a state the map has not registered (or a value not in `values`) is refused before anything renders.
//! `apply` runs every frame of a capture, in `PostUpdate` before transforms propagate (after the map's own `Update`
//! systems), so it can override what they did; it should be cheap and write only what differs. It runs with the
//! job's tick too ([`MapState::tick`], [`MapState::secs`]), so a map whose moving parts follow the clock rather than
//! the simulation's tick puts them where that tick has them. Every map gets the tick itself: capture holds the
//! simulation clock (lightyear's `LocalTimeline`) at the job's tick, so parts that follow it need nothing here.

use bevy::prelude::*;
use std::collections::BTreeMap;

/// A state a map knows: its key, the values it takes (empty: any value) and what it shows.
#[derive(Debug, Clone, Copy)]
pub struct StateKey {
    pub key: &'static str,
    pub values: &'static [&'static str],
    pub about: &'static str,
}

/// What a capture is showing on the current map.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct MapState {
    pub map: String,
    /// The simulation tick, at `hz` ticks a second.
    pub tick: u32,
    pub hz: f32,
    pub states: BTreeMap<String, String>,
}

impl MapState {
    /// The tick as seconds (for parts that follow a clock).
    pub fn secs(&self) -> f32 {
        self.tick as f32 / self.hz.max(1.0)
    }

    /// A state's value, if the job set it.
    pub fn get(&self, key: &str) -> Option<&str> {
        self.states.get(key).map(String::as_str)
    }
}

/// As a [`MapStates::map`]: these states are every map's (the ground's and surfaces' look, `harbour::surface`).
pub const EVERY_MAP: &str = "*";

/// One map's states and how they are applied.
#[derive(Debug, Clone, Copy)]
pub struct MapStates {
    /// The map id (`vetf_sim::maps::by_name`), or [`EVERY_MAP`].
    pub map: &'static str,
    pub keys: &'static [StateKey],
    pub apply: fn(&mut World, &MapState),
}

/// Every registered map's states.
#[derive(Resource, Debug, Clone, Default)]
pub struct CaptureStates(pub Vec<MapStates>);

impl CaptureStates {
    pub fn add(&mut self, states: MapStates) {
        self.0.push(states);
    }

    /// Everything registered for a map (a map may register from more than one module).
    pub fn for_map<'a>(&'a self, map: &'a str) -> impl Iterator<Item = &'a MapStates> + 'a {
        self.0.iter().filter(move |s| s.map == EVERY_MAP || s.map.eq_ignore_ascii_case(map))
    }

    /// The keys a map knows.
    pub fn keys(&self, map: &str) -> Vec<StateKey> {
        self.for_map(map).flat_map(|s| s.keys.iter().copied()).collect()
    }

    /// Whether every state in `states` is one the map knows, with a value it takes.
    pub fn check(&self, map: &str, states: &BTreeMap<String, String>) -> Result<(), String> {
        let keys = self.keys(map);
        for (k, v) in states {
            let Some(key) = keys.iter().find(|s| s.key == k) else {
                let known: Vec<&str> = keys.iter().map(|s| s.key).collect();
                let known = if known.is_empty() { "none".to_string() } else { known.join(", ") };
                return Err(format!("{map} has no state \"{k}\" (its states: {known})"));
            };
            if !key.values.is_empty() && !key.values.contains(&v.as_str()) {
                return Err(format!(
                    "{map} state {k} ({}) has no value \"{v}\" (one of: {})",
                    key.about,
                    key.values.join(", ")
                ));
            }
        }
        Ok(())
    }

    /// Run every registered `apply` for the state's map.
    pub fn apply(&self, world: &mut World, state: &MapState) {
        let fns: Vec<_> = self.for_map(&state.map).map(|s| s.apply).collect();
        for f in fns {
            f(world, state);
        }
    }
}

/// Registering a map's states (see the module docs).
pub trait CaptureStatesAppExt {
    fn add_capture_states(&mut self, states: MapStates) -> &mut Self;
}

impl CaptureStatesAppExt for App {
    fn add_capture_states(&mut self, states: MapStates) -> &mut Self {
        self.world_mut().get_resource_or_init::<CaptureStates>().add(states);
        self
    }
}
