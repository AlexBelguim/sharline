//! Engine-free gameplay simulation for val etf.
//!
//! Everything here is plain Rust (no Bevy) so it can be unit-tested quickly and run identically on the
//! host and on predicting clients. Numbers come from `game/assets/data/*.ron` via [`data::GameData`].

pub mod ai;
pub mod bot;
pub mod boss;
pub mod build_mode;
pub mod campaign;
pub mod claw;
pub mod combat;
pub mod data;
pub mod drill;
pub mod emp;
pub mod frame;
pub mod frontline;
pub mod gas;
pub mod gear;
pub mod grenade;
pub mod hitbox;
pub mod input;
pub mod interact;
pub mod inventory;
pub mod item_visuals;
pub mod items;
pub mod kit;
pub mod level;
pub mod loot;
pub mod machines;
pub mod map_env;
pub mod maps;
pub mod minimap;
pub mod movement;
pub mod movers;
pub mod penetration;
pub mod player;
pub mod raid;
pub mod raid_clock;
pub mod recoil;
pub mod rng;
pub mod royale;
pub mod scan;
pub mod shield;
pub mod site;
pub mod spawn_pick;
pub mod streak;
pub mod throwable;
pub mod weapon;
pub mod zone;

// The crate under its own name, so code written for a map crate (`vetf_sim::...`) builds here too.
extern crate self as vetf_sim;

pub use data::GameData;
pub use zone::{Zone, ZoneSet, ZoneTable};
