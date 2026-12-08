//! The Caretakers' machines in the game (DIRECTION_LOG 52: HOUND and SKITTER first; design/systems/ENEMIES.md part B,
//! AI_TECH.md). The rules are `vetf_sim::machines`; the wire is `vetf_net::machines`; the numbers are
//! `game/assets/data/machines.ron`.
//!
//! - [`host`]: the host runs every machine each fixed tick: its senses (players' sight and noise), its mind, its
//!   mover, its orders (pod rounds traced against the level and the players, lunges and discharges, the battery's
//!   burst), the Caretaker net, EMPs, grenades and fire on machines, the shot claims at machines (checked like a
//!   player's, then plating and weak points), wrecks and their salvage.
//! - [`spawn`]: groups from data: the third side in TDM / FFA (the lobby's MACHINES setting) and the gun range's test
//!   spawn (the host: F10 a HOUND pack, F11 a SKITTER swarm, Ctrl+F10 clears them).
//! - [`model`]: the machines' parts, built in code in the ink-and-cel kit (bone shells, safety orange, graphite).
//! - [`view`]: every client draws them: the parts posed from the replicated state, procedural legs, the sensor light,
//!   every attack's tell, parts breaking off, tracers and bursts, and a wreck's salvage readout.
//! - [`shots`]: the client's side of shooting one (a claim like a player's, with the machine's id as the victim).

pub mod host;
pub mod model;
pub mod shots;
pub mod spawn;
pub mod view;

use bevy::prelude::*;
use std::sync::Arc;
use vetf_sim::machines::MachinesFile;

pub struct MachinesPlugin;

impl Plugin for MachinesPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(load());
        host::plugin(app);
        spawn::plugin(app);
        view::plugin(app);
    }
}

/// `machines.ron`, read once at start-up (from the data folder, else the built-in copy).
#[derive(Resource, Clone, Deref)]
pub struct MachinesData(pub Arc<MachinesFile>);

fn load() -> MachinesData {
    let path = crate::config::assets_root().join("data").join("machines.ron");
    let (f, err) = MachinesFile::load(&path);
    if let Some(e) = err {
        error!("{e}; using the built-in copy");
    }
    MachinesData(Arc::new(f))
}
