//! Loot in the world and the players' inventories in a looting match (DIRECTION_LOG 40; design/systems/INVENTORY.md
//! sections 3-9 and 15; the rules are `vetf_sim::inventory`, the rolls `vetf_sim::loot::boxes`).
//!
//! # The API (for a mode that loots: the battle royale, extraction)
//!
//! - **Switch it on** with [`LootRules`] (a host resource): `enabled`, `spot_modes` (the loot spots' `mode`s in play;
//!   a spot of mode `all` always is) and `start` (each life from its loadout, or [`LootStart::Empty`]: nothing but the
//!   frame). `--loot` switches it on for any match (testing); `--loot-empty` also starts every life empty. Off, nothing
//!   here runs.
//! - **Loot points are data**, in a map's placements (`loot_spots`): `id`, `position` (design frame), `loot_table`,
//!   `tier` (`L1`..`L4`), `spawn_chance` (0..1), `max_count` (loose stacks at most), `container_id` and `mode`.
//!   - **`loot_table` names a box type** of `loot_boxes.ron` (`crate`, `duffel`, `ammo_box`, `medical_box`,
//!     `weapon_case`, `secure_box`, `ground`, or a mode's own): a Container box is a container of that type (its name,
//!     grid and prop; rolled when the first player opens it); a Ground box lies loose around the point.
//!   - Or a `loot.ron` **tier table** (the extraction map's spots): a container when the spot has a `container_id`
//!     (rolled when first opened), else loose items.
//!   - A container whose `container_id` names a prop instance the map places is drawn by the map; any other gets the box
//!     type's prop (a tier table's: a metal crate), drawn by the game on the floor under the point.
//!   - Every spot is laid out again (a fresh match seed) whenever the level or the match phase changes. The spots are
//!     the extraction map's (Landfall Valley's) placements, or a code-built map's `maps/<id>/loot.ron`; they are rolled
//!     first ([`vetf_sim::loot::spawns`]: groups, `choices`, `yaw_deg`, `count`, design/systems/LOOT_SPAWNS.md).
//!   - A box whose prop is a CONTAINERS id is a **cabinet** ([`cabinet`]): its moving parts open and shut on their own,
//!     and each compartment is its own container, rolled when first opened.
//!   - A spot with a `fixture` is furniture the map itself draws (a desk's drawers): F opens the drawer it looks at.
//! - **From code** (an airdrop, a reward): write a [`SpawnLoot`] message on the host.
//! - **Anti-ESP:** a container's contents exist only once someone opens it, and go only to the players who have it open
//!   (their [`vetf_net::PlayerInventory`]); loose loot is replicated only to players within `inventory.ron`
//!   `loot_relevance_m`. The host's own player runs the server and so has everything (a listen server's known limit).
//! - **Players**: each has a [`vetf_net::PlayerInventory`] (replicated to that player only), started from the life's
//!   loadout. F picks up a loose item (into the best free place) or opens a container (its items are searched one by
//!   one); the Inventory key opens the inventory screen ([`screen`]). Moves are [`vetf_net::InvRequest`]s the host runs
//!   with `RaidInv::apply`. A dead player's items stay in the world as their wreck (a container), but the link pocket's.
//!
//! # Modules
//! - [`host`]: the host's loot, containers, inventories, F, the requests, the relevance and the wrecks.
//! - [`draw`]: the loose items and the game's loot boxes drawn on every client, and the F prompt.
//! - [`cabinet`]: the containers built from the kit, their moving parts, their collision and which part F reaches.
//! - [`spawn_file`] and [`builder`]: a code-built map's spawn points (`maps/<id>/loot.ron`) and the LOOT BUILDER
//!   that places them (F8).
//! - [`scanner`]: the LOOT SCANNER (DIRECTION_LOG 89): the key, the host's answer, what the client then knows and what
//!   glows ([`crate::render::scan_glow`] draws it).
//! - [`screen`]: the inventory screen.
//! - [`bench`]: the gun parts page over it.

use bevy::prelude::*;
use vetf_sim::inventory::Item;
use vetf_sim::loot::Tier;

pub(crate) mod bench;
mod bench_look;
pub mod builder;
pub mod cabinet;
pub mod draw;
pub mod host;
pub(crate) mod look;
pub mod scanner;
pub mod screen;
pub(crate) mod sheet;
pub mod spawn_file;
#[cfg(test)]
mod tests;

pub struct WorldLootPlugin;

impl Plugin for WorldLootPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins((
            host::HostLootPlugin,
            draw::DrawLootPlugin,
            cabinet::CabinetPlugin,
            builder::LootBuilderPlugin,
            scanner::ScannerPlugin,
            screen::InventoryScreenPlugin,
            bench::BenchPlugin,
        ));
    }
}

/// What a player's inventory starts from, each life.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum LootStart {
    /// The life's loadout (the INVENTORY screen's picks): its guns, magazines, shield tank and kit. A loadout put on
    /// mid-life (CONFIRM on the INVENTORY screen) starts the inventory again from it.
    #[default]
    Loadout,
    /// Nothing but the frame (and the link pocket): every gun, magazine, core and heal is looted. A loadout put on
    /// mid-life changes nothing (the inventory stays the gear).
    Empty,
}

/// Looting in this match (host): on or off, which loot spots are in play and what a life starts with.
#[derive(Resource, Debug, Clone, PartialEq)]
pub struct LootRules {
    pub enabled: bool,
    /// The loot spots' `mode`s in play (`all` always is): the extraction map's are `extraction`; a battle royale's own
    /// points can be `br`.
    pub spot_modes: Vec<String>,
    /// A dead player's items stay in the world as their wreck.
    pub wrecks: bool,
    /// What each life's inventory starts from (a battle royale: [`LootStart::Empty`]).
    pub start: LootStart,
    /// No magazines, loose rounds (the battle royale: `battle_royale.ron` `ammo`; DESIGN_DELTAS 98): every inventory is a
    /// loose-rounds one, and loot laid or rolled in the match has no magazines (a looted gun comes part-filled). None:
    /// magazines, as in extraction.
    pub loose: Option<LooseRounds>,
    /// The loot scanner (DIRECTION_LOG 89; raids from the menu): furniture always stands, what can be opened this match
    /// is known to the host alone, and a key press shows it ([`scanner`]).
    pub scanner: bool,
}

impl LootRules {
    /// As the command line has it (`--loot`, `--loot-empty`).
    pub fn from_cli(cli: &crate::config::Cli) -> Self {
        let start = if cli.loot_empty { LootStart::Empty } else { LootStart::Loadout };
        Self { enabled: cli.loot, start, ..Default::default() }
    }
}

/// A match without magazines (DESIGN_DELTAS 98).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LooseRounds {
    /// A looted gun's own magazine: (min, max) shares of its capacity, rolled per gun.
    pub gun_fill: (f32, f32),
}

impl Default for LootRules {
    fn default() -> Self {
        Self {
            enabled: false,
            spot_modes: vec!["extraction".into()],
            wrecks: true,
            start: LootStart::Loadout,
            loose: None,
            scanner: false,
        }
    }
}

/// What a [`SpawnLoot`] lays.
// The API for the modes that loot (the battle royale's airdrops and rewards): no game code writes one yet.
#[allow(dead_code)]
#[derive(Debug, Clone, PartialEq)]
pub enum SpawnWhat {
    /// A `loot_boxes.ron` box type: a Container box is a container rolled when first opened; a Ground box, loose items.
    Box(String),
    /// A `loot.ron` tier table at a tier: in a container of kind `container` (an `inventory.ron` `containers` key such
    /// as `crate`, rolled when first opened), else loose items.
    Table { table: String, tier: Tier, container: Option<String> },
    /// These items (their ids are replaced): in a container of kind `container`, else loose.
    Items { items: Vec<Item>, container: Option<String> },
}

/// Host: lay loot in the world now (only while [`LootRules::enabled`]).
#[derive(Message, Debug, Clone, PartialEq)]
pub struct SpawnLoot {
    /// Where (the level's frame): the point is dropped onto the floor under it.
    pub at: Vec3,
    pub yaw: f32,
    pub what: SpawnWhat,
    /// Its id, the key of its roll with the match seed (empty: a fresh one).
    pub id: String,
}
