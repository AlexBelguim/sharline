//! Bosses and their crews in the game (`vetf_sim::boss`, `bosses.ron`; design/systems/ENEMIES.md C2): THE STEVEDORE and
//! his three dockers on Harbour Front.
//!
//! - [`spawn`]: puts them in a match. A raid rolls for them by itself; a quest calls [`spawn::boss`] and
//!   [`spawn::docker`] and gets the entities back.
//! - [`host`]: the boss's mind and what he does: the hook and its drag, the crane's swing, his fist, his drums.
//! - [`cranes`]: where the beams a wire can hang from are, at any tick.
//! - [`view`]: the hook, its wire, the crane's hook and its shadow on every client.
//!
//! They are players the host simulates, like bots, on a side of their own (`Team::C`), so the shooting, the health, the
//! bodies and the kill feed are everyone's. Their looks are frames (`frames.ron`: swap `model` there).

pub mod cranes;
pub mod host;
pub mod spawn;
pub mod view;

#[cfg(test)]
mod tests;

use bevy::prelude::*;
use std::sync::Arc;
use vetf_sim::boss::BossesFile;

pub struct BossPlugin;

impl Plugin for BossPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(load());
        spawn::plugin(app);
        host::plugin(app);
        view::plugin(app);
    }
}

/// `bosses.ron`, read once at start-up (from the data folder, else the built-in copy).
#[derive(Resource, Clone, Deref)]
pub struct Bosses(pub Arc<BossesFile>);

fn load() -> Bosses {
    let path = crate::config::assets_root().join("data").join("bosses.ron");
    let (f, err) = BossesFile::load(&path);
    if let Some(e) = err {
        error!("{e}; using the built-in copy");
    }
    Bosses(Arc::new(f))
}
