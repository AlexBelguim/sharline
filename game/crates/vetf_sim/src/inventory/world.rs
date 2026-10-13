//! Loot in the world (design/systems/INVENTORY.md section 9): what the maps' loot spots hold as items, the containers
//! that hold them (a map's prop, a crate the game draws, a frame's wreck), the searching of a container, and items lying
//! loose on the ground. Engine-free: the host runs it, and its tests pin the rules.
//!
//! - **A loot spot** ([`LootSpot`], in a map's placements: id, position, `loot_table`, `tier`, `spawn_chance`,
//!   `max_count`, `container_id`, `mode`) rolls its table ([`roll_spot`]) from the raid's seed and its id, so every
//!   machine and every restart of the same raid agrees. With a `container_id` the items go in a container (its grid and
//!   name by the id: [`InventoryFile::container_spec`]); the map draws it when a prop of that id is placed, else the game
//!   draws a crate. Without one they lie loose on the ground around the spot (up to `max_count` stacks).
//! - **Items from rolls** ([`items_of`]): rounds and other stackables in full stacks, guns on their default parts with
//!   no magazine, magazines part-filled (`inventory.ron` `mag_fill`), rigs and backpacks empty. Keys are left out: the
//!   key pick-ups lay them (`crate::loot::LootFile::keys_in`).
//! - **Searching** ([`Container::step_search`]): the first time a player opens a container its items show one by one,
//!   in reading order, each after `search_s` plus `search_per_cell_s` a cell (scaled by the frame's pry speed:
//!   [`crate::frame::search_time_s`]). Searching is per player; taking is for everyone.

use super::*;
use crate::build_mode::LootSpot;
use crate::frame::FrameSpec;
use crate::loot::{LootFile, LootItem, Rolled, Tier};
use crate::rng::SplitMix;
use glam::Vec3;

/// How a container shows in the world.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
pub enum ContainerLook {
    /// A prop the map places (a loot spot's container): the map draws it.
    #[default]
    Prop,
    /// A loot box the game draws (a loot point with no prop of its own).
    Crate,
    /// A frame's wreck (what a dead player carried).
    Wreck,
}

/// A container as the host has it: where it is, what it holds and who has searched what.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Container {
    pub id: u32,
    /// "WEAPON CASE", "WRECK · KESSLER".
    pub name: String,
    pub tier: Option<Tier>,
    pub look: ContainerLook,
    /// Its point in the world (the level's frame; on the floor or the prop's top).
    pub pos: Vec3,
    pub yaw: f32,
    pub grid: Grid,
    /// What each player (by id) has searched.
    pub seen: Vec<(u64, Vec<Uid>)>,
}

/// A player's search in progress: the item being searched and how far (seconds).
#[derive(Debug, Clone, Copy, PartialEq, Default, Serialize, Deserialize)]
pub struct Search {
    pub item: Option<Uid>,
    pub t: f32,
    /// Its total time (s), for the screen's sweep.
    pub total: f32,
}

impl Container {
    pub fn new(id: u32, name: impl Into<String>, look: ContainerLook, pos: Vec3, yaw: f32, grid: Grid) -> Self {
        Self { id, name: name.into(), tier: None, look, pos, yaw, grid, seen: Vec::new() }
    }

    /// The items `player` has searched.
    pub fn seen(&self, player: u64) -> &[Uid] {
        self.seen.iter().find(|(p, _)| *p == player).map_or(&[], |(_, v)| v.as_slice())
    }

    /// Mark `uid` searched by `player` (an item a player puts in is searched by them).
    pub fn see(&mut self, player: u64, uid: Uid) {
        match self.seen.iter_mut().find(|(p, _)| *p == player) {
            Some((_, v)) => {
                if !v.contains(&uid) {
                    v.push(uid);
                }
            }
            None => self.seen.push((player, vec![uid])),
        }
    }

    /// The next item `player` has not searched, in reading order (top row first, then left first).
    pub fn next_unseen(&self, player: u64) -> Option<&Placed> {
        let seen = self.seen(player);
        self.grid.items.iter().filter(|p| !seen.contains(&p.item.uid)).min_by_key(|p| (p.y, p.x))
    }

    /// Everything in it searched by `player`.
    pub fn searched(&self, player: u64) -> bool {
        self.next_unseen(player).is_none()
    }

    /// Step `player`'s search by `dt`: the item being searched, the time it takes, and the one found this step (if
    /// any). `frame` scales the time (SCRAP CLAW pries faster).
    pub fn step_search(
        &mut self,
        player: u64,
        search: &mut Search,
        dt: f32,
        inv: &InventoryFile,
        data: &GameData,
        frame: &FrameSpec,
    ) -> Option<Uid> {
        let Some(next) = self.next_unseen(player) else {
            *search = Search::default();
            return None;
        };
        let uid = next.item.uid;
        if search.item != Some(uid) {
            *search = Search { item: Some(uid), t: 0.0, total: search_time(&next.item, inv, data, frame) };
        }
        search.t += dt;
        if search.t < search.total {
            return None;
        }
        self.see(player, uid);
        *search = Search::default();
        Some(uid)
    }

    /// Drop what no longer exists from the search records (items taken since).
    pub fn forget_gone(&mut self) {
        let live: Vec<Uid> = self.grid.items.iter().map(|p| p.item.uid).collect();
        for (_, v) in self.seen.iter_mut() {
            v.retain(|u| live.contains(u));
        }
    }
}

/// Seconds to search one item: `search_s` plus `search_per_cell_s` a cell, by the frame's pry speed.
pub fn search_time(item: &Item, inv: &InventoryFile, data: &GameData, frame: &FrameSpec) -> f32 {
    let (w, h) = item.size(inv, data);
    let base = inv.timing.search_s + inv.timing.search_per_cell_s * (w as f32 * h as f32);
    crate::frame::search_time_s(base, frame)
}

/// An item lying loose in the world, as the host has it (replicated to everyone as it is).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct LooseItem {
    pub id: u32,
    pub item: Item,
    /// Its point on the floor.
    pub pos: Vec3,
    /// Its heading as it lies (radians about +Y).
    pub yaw: f32,
}

// ---------------------------------------------------------------------------------------------- items from rolls

/// The items a roll gives: rounds and other stackables in full stacks, guns on their default parts with no magazine,
/// magazines part-filled, rigs and backpacks empty. Keys are left out (the key pick-ups lay them).
pub fn items_of(rolled: &[Rolled], data: &GameData, uids: &mut UidGen, rng: &mut SplitMix) -> Vec<Item> {
    let inv = &data.inventory;
    let mut out = Vec::new();
    for r in rolled {
        let def = match &r.item {
            LootItem::Heal(id) => ItemDef::Heal(id.clone()),
            LootItem::Weapon(id) => ItemDef::Gun(id.clone()),
            LootItem::Armor(id) => ItemDef::Halo(id.clone()),
            LootItem::Part(id) => match data.attachment(id) {
                Some(a) if a.cat == AttachmentCategory::Mag => ItemDef::Mag(id.clone()),
                Some(_) => ItemDef::Part(id.clone()),
                None => continue,
            },
            LootItem::Ammo(class, kind, tier) => ItemDef::Rounds(*class, *kind, *tier),
            LootItem::Throwable(k) => ItemDef::Throw(*k),
            LootItem::Rig(id) => ItemDef::Rig(id.clone()),
            LootItem::Bag(id) => ItemDef::Bag(id.clone()),
            LootItem::Key(_) => continue,
        };
        for mut item in inv.grant_items(&Grant { item: def, count: r.count.max(1) as u32 }, data, uids) {
            // A rolled magazine is part-filled (never known exactly: the mag check's estimate).
            if let ItemKind::Mag(m) = &mut item.kind {
                let cap = m.rounds as f32;
                let (lo, hi) = inv.mag_fill;
                let frac = lo + (hi - lo) * rng.next_f32();
                m.rounds = (cap * frac).round().clamp(0.0, cap) as u16;
            }
            out.push(item);
        }
    }
    out
}

/// What a loot spot holds this raid: nothing (its `spawn_chance` failed, or its table is unknown), a container's items
/// (with its grid and name), or loose items.
#[derive(Debug, Clone, PartialEq)]
pub enum SpotLoot {
    Nothing,
    Container { name: String, grid: Grid, tier: Tier },
    Ground { items: Vec<Item>, tier: Tier },
}

/// Roll loot spot `spot` for the raid seeded `seed`: its table at its tier, as items. A container's items are packed
/// into its grid (which grows rows if a roll is too big for it, so nothing is lost); loose items are capped at the
/// spot's `max_count` stacks.
pub fn roll_spot(data: &GameData, spot: &LootSpot, seed: u64, uids: &mut UidGen) -> SpotLoot {
    let loot: &LootFile = &data.loot;
    let Some(table) = loot.table(&spot.loot_table) else { return SpotLoot::Nothing };
    let mut rng = LootFile::spot_rng(seed, &spot.id);
    if spot.spawn_chance < 1.0 && (rng.next_f32() as f64) >= spot.spawn_chance {
        return SpotLoot::Nothing;
    }
    let tier = Tier::of_spot(spot);
    let rolled = loot.roll(table, tier, &mut rng);
    let mut items = items_of(&rolled, data, uids, &mut rng);
    match &spot.container_id {
        Some(cid) => {
            let spec = data.inventory.container_spec(cid);
            SpotLoot::Container { name: spec.name.clone(), grid: pack(spec.grid, items, data), tier }
        }
        None => {
            items.truncate(spot.max_count.max(1) as usize);
            SpotLoot::Ground { items, tier }
        }
    }
}

/// Pack `items` into a new grid of `size`, in order, growing it a row at a time if they do not all fit (up to 24 rows).
pub fn pack(size: Size, items: Vec<Item>, data: &GameData) -> Grid {
    let inv = &data.inventory;
    let widest = items.iter().map(|i| i.size(inv, data).0.min(i.size(inv, data).1)).max().unwrap_or(1);
    let mut grid = Grid::new(size.0.max(widest), size.1.max(1));
    for item in items {
        let mut item = item;
        loop {
            match grid.add(item, inv, data) {
                Ok(()) => break,
                Err(back) if grid.h < 24 => {
                    grid.h += 1;
                    item = back;
                }
                Err(_) => break,
            }
        }
    }
    grid
}

/// Points around `at` to lay `n` loose items (a small ring, so they do not lie on top of one another).
pub fn spread(at: Vec3, n: usize, radius: f32) -> Vec<Vec3> {
    (0..n)
        .map(|i| {
            if i == 0 {
                return at;
            }
            let a = i as f32 * 2.399_963; // the golden angle
            let r = radius * (i as f32 / n.max(1) as f32).sqrt().max(0.4);
            at + Vec3::new(a.cos() * r, 0.0, a.sin() * r)
        })
        .collect()
}

/// A loot spot is in play in a match whose loot modes include its `mode` (`all` is in every one).
pub fn spot_in_play(spot: &LootSpot, modes: &[&str]) -> bool {
    spot.mode == "all" || modes.iter().any(|m| spot.mode.eq_ignore_ascii_case(m))
}

#[cfg(test)]
#[path = "world_tests.rs"]
mod tests;
