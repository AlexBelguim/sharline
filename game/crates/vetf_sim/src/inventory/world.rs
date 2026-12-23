//! Loot in the world (design/systems/INVENTORY.md section 9): what the maps' loot spots hold as items, the containers
//! that hold them (a map's prop, a crate the game draws, a frame's wreck), the searching of a container, and items lying
//! loose on the ground. Engine-free: the host runs it, and its tests pin the rules.
//!
//! - **A loot spot** ([`LootSpot`], in a map's placements: id, position, `loot_table`, `tier`, `spawn_chance`,
//!   `max_count`, `container_id`, `mode`) becomes a container or loose items ([`plan_spot`]), from the match's seed and
//!   its id:
//!   - its `loot_table` names a **rarity box type** (`loot_boxes.ron`, [`crate::loot::boxes`]): a `Container` box is a
//!     container with that type's name, grid and prop; a `Ground` box rolls loose items now;
//!   - else a `loot.ron` **tier table**: with a `container_id` a container (grid and name by the id:
//!     [`InventoryFile::container_spec`]), without one loose items (up to `max_count` stacks).
//!   - **A container is rolled when the first player opens it** ([`Container::open_roll`]): until then it holds nothing
//!     anyone could read, and its contents only ever go to the players who have it open.
//!   - The map draws a container when a prop of its `container_id` is placed; else the game draws the box's prop.
//! - **Items from rolls** ([`items_of`]): rounds and other stackables in full stacks, guns on their default parts with
//!   no magazine, magazines part-filled (`inventory.ron` `mag_fill`), rigs and backpacks empty. Keys are left out: the
//!   key pick-ups lay them (`crate::loot::LootFile::keys_in`).
//! - **Containers with moving parts** (DIRECTION_LOG 53): a procedural container (a loot box whose prop is a
//!   CONTAINERS id) has parts that open and shut on their own ([`Container::parts`], [`Container::open_parts`]) and
//!   one or more compartments, each its own container ([`Container::spaces`], [`Container::part_of`]) with its own
//!   tickets ([`cabinet_sources`]), rolled when a player first opens it.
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

/// One part of a container that is the map's own furniture ([`crate::build_mode::Fixture`]): the box F aims at, in the
/// level's frame.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PartBox {
    pub name: String,
    pub lo: Vec3,
    pub hi: Vec3,
}

impl PartBox {
    pub fn middle(&self) -> Vec3 {
        (self.lo + self.hi) * 0.5
    }
}

/// What a container's contents come from, until someone opens it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum LootSource {
    /// A `loot.ron` tier table at a tier.
    Table { table: String, tier: Tier },
    /// A `loot_boxes.ron` rarity box type.
    Box { kind: String },
    /// Tickets already drawn (a compartment's share of its container's, or loose loot's own count).
    Tickets { tickets: Vec<String> },
    /// Any of these in a place (`loot_items.ron` `places`), which its rolls lean on.
    At { place: String, source: Box<LootSource> },
}

impl LootSource {
    /// This source in `place` (none: as it is).
    fn at(self, place: Option<&str>) -> LootSource {
        match place {
            Some(p) => LootSource::At { place: p.to_string(), source: Box::new(self) },
            None => self,
        }
    }
}

/// A container as the host has it: where it is, what it holds and who has searched what.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Container {
    pub id: u32,
    /// "WEAPON CASE", "WRECK · KESSLER".
    pub name: String,
    pub tier: Option<Tier>,
    pub look: ContainerLook,
    /// The prop the game draws for it (`props/containers/<prop>/<prop>.glb`; none: a wreck, or the map draws it).
    pub prop: Option<String>,
    /// Its point in the world (the level's frame; on the floor or the prop's top).
    pub pos: Vec3,
    pub yaw: f32,
    pub grid: Grid,
    /// What each player (by id) has searched.
    pub seen: Vec<(u64, Vec<Uid>)>,
    /// Not rolled yet: what it will hold, and its seed's key (the loot spot's id).
    pub pending: Option<(LootSource, String)>,
    /// A container with moving parts: the compartment each part opens (empty: an ordinary container, opened by F on
    /// it). The world draws it from its prop (a CONTAINERS id).
    #[serde(default)]
    pub parts: Vec<u8>,
    /// Which parts stand open (bit k: part k).
    #[serde(default)]
    pub open_parts: u32,
    /// Its compartments' container ids, its own first (it holds the first compartment's items itself).
    #[serde(default)]
    pub spaces: Vec<u32>,
    /// A compartment past the first: the container it belongs to (the world sees only that one).
    #[serde(default)]
    pub part_of: Option<u32>,
    /// The map's own furniture: a box per part (else empty). Its parts do not move: F opens the compartment.
    #[serde(default)]
    pub boxes: Vec<PartBox>,
    /// Which of its parts can be opened this match, bit k for part k (a container with no parts: bit 0). What cannot
    /// stands there shut, and only the host knows (the loot scanner, DIRECTION_LOG 89).
    #[serde(default = "every_part")]
    pub live: u32,
}

fn every_part() -> u32 {
    u32::MAX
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
        Self {
            id,
            name: name.into(),
            tier: None,
            look,
            prop: None,
            pos,
            yaw,
            grid,
            seen: Vec::new(),
            pending: None,
            parts: Vec::new(),
            open_parts: 0,
            spaces: Vec::new(),
            part_of: None,
            boxes: Vec::new(),
            live: every_part(),
        }
    }

    /// Whether part `k` stands open.
    pub fn part_open(&self, k: usize) -> bool {
        k < 32 && self.open_parts & (1 << k) != 0
    }

    /// Whether part `k` can be opened this match ([`Container::live`]).
    pub fn part_live(&self, k: usize) -> bool {
        k < 32 && self.live & (1 << k) != 0
    }

    /// Let only the parts whose compartment `has` something be opened this match (`has` by compartment).
    pub fn keep_live(&mut self, has: &[bool]) {
        let on = |s: u8| has.get(s as usize).copied().unwrap_or(false);
        self.live = if self.parts.is_empty() {
            on(0) as u32
        } else {
            self.parts.iter().take(32).enumerate().filter(|(_, s)| on(**s)).fold(0, |m, (k, _)| m | 1 << k)
        };
    }

    /// Open or shut part `k` (any player may do either). The compartment it opens, by index.
    pub fn set_part(&mut self, k: usize, open: bool) -> Option<u8> {
        let space = *self.parts.get(k)?;
        if open {
            self.open_parts |= 1 << k;
        } else {
            self.open_parts &= !(1 << k);
        }
        Some(space)
    }

    /// Whether compartment `space` is open: some part of it stands open (a container with no parts: always).
    pub fn space_open(&self, space: u8) -> bool {
        self.parts.is_empty() || self.parts.iter().enumerate().any(|(k, s)| *s == space && self.part_open(k))
    }

    /// Roll it now if nobody has opened it yet (the first opener does, with their `luck`): its items from its source,
    /// packed into its grid, from the match's `seed` and its key. Nothing for a container already rolled. Items a mode
    /// put in before the roll (the battle royale's MAG EXTENDERS: [`Container::stock`]) stay, first, with fresh ids.
    pub fn open_roll(&mut self, data: &GameData, seed: u64, luck: f32, uids: &mut UidGen) {
        let Some((source, key)) = self.pending.take() else { return };
        let mut items: Vec<Item> =
            std::mem::take(&mut self.grid.items).into_iter().map(|p| Item { uid: uids.fresh(), ..p.item }).collect();
        items.extend(roll_source(data, &source, seed, &key, luck, uids));
        let size = (self.grid.w.max(1), self.grid.h.max(1));
        self.grid = pack(size, items, data);
    }

    /// Put `item` in a container nobody has opened yet, to come out with its roll (it gets its id then). False (and
    /// nothing done) once it has been rolled.
    pub fn stock(&mut self, item: Item) -> bool {
        if self.pending.is_none() {
            return false;
        }
        self.grid.items.push(Placed { x: 0, y: 0, rotated: false, item });
        true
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

/// What to grant for a loot item (None: a key, or a part the game does not have).
fn def_of(item: &LootItem, data: &GameData) -> Option<ItemDef> {
    Some(match item {
        LootItem::Heal(id) => ItemDef::Heal(id.clone()),
        LootItem::Weapon(id) => ItemDef::Gun(id.clone()),
        LootItem::Tank(g) => ItemDef::Tank(*g),
        LootItem::Part(id) => match data.attachment(id)?.cat {
            AttachmentCategory::Mag => ItemDef::Mag(id.clone()),
            _ => ItemDef::Part(id.clone()),
        },
        LootItem::Ammo(class, kind, tier) => ItemDef::Rounds(*class, *kind, *tier),
        LootItem::Throwable(k) => ItemDef::Throw(*k),
        LootItem::Rig(id) => ItemDef::Rig(id.clone()),
        LootItem::Bag(id) => ItemDef::Bag(id.clone()),
        LootItem::Material(id) => ItemDef::Material(id.clone()),
        LootItem::Key(_) => return None,
    })
}

/// The squares a loot item takes as a roll lays it (a gun on its default parts).
pub fn loot_size(data: &GameData, item: &LootItem) -> Option<Size> {
    let grant = Grant { item: def_of(item, data)?, count: 1 };
    let items = data.inventory.grant_items(&grant, data, &mut UidGen::default());
    items.first().map(|i| i.size(&data.inventory, data))
}

/// The items a roll gives: rounds and other stackables in full stacks, guns on their default parts with no magazine,
/// magazines part-filled, rigs and backpacks empty. Keys are left out (the key pick-ups lay them).
pub fn items_of(rolled: &[Rolled], data: &GameData, uids: &mut UidGen, rng: &mut SplitMix) -> Vec<Item> {
    let inv = &data.inventory;
    let mut out = Vec::new();
    for r in rolled {
        let Some(def) = def_of(&r.item, data) else { continue };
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

/// The items `source` gives a container (or a ground spot) keyed `key` in the match seeded `seed`, for an opener with
/// `luck` (box rarities only).
pub fn roll_source(
    data: &GameData,
    source: &LootSource,
    seed: u64,
    key: &str,
    luck: f32,
    uids: &mut UidGen,
) -> Vec<Item> {
    roll_source_in(data, source, None, seed, key, luck, uids)
}

/// [`roll_source`] where only items of at most `fits` squares have room ([`LootSpot::fits`]; boxes only).
fn roll_source_in(
    data: &GameData,
    source: &LootSource,
    fits: Option<Size>,
    seed: u64,
    key: &str,
    luck: f32,
    uids: &mut UidGen,
) -> Vec<Item> {
    let mut rng = LootFile::spot_rng(seed, key);
    let (place, source) = match source {
        LootSource::At { place, source } => (data.loot_place(place), source.as_ref()),
        s => (None, s),
    };
    let rolled: Vec<Rolled> = match source {
        LootSource::At { .. } => Vec::new(), // a place inside a place: never made
        LootSource::Table { table, tier } => match data.loot.table(table) {
            Some(t) => data.loot.roll(t, *tier, &mut rng),
            None => Vec::new(),
        },
        LootSource::Box { kind } => {
            let mut rng = crate::loot::boxes::box_rng(seed, key);
            let slots = data.boxes.draw(kind, seed, key);
            slots
                .into_iter()
                .filter_map(|t| data.roll_slot_in(t, place, fits, luck, &mut rng))
                .map(|p| p.rolled)
                .collect()
        }
        LootSource::Tickets { tickets } => {
            tickets.iter().filter_map(|t| data.roll_slot_in(t, place, fits, luck, &mut rng)).map(|p| p.rolled).collect()
        }
    };
    items_of(&rolled, data, uids, &mut rng)
}

/// What each compartment of a container with `spaces` compartments holds until it is opened (None: nothing): a box
/// deals its tickets among them ([`crate::loot::boxes::BoxFile::deal`]), each empty at `empty_chance`; any other
/// source goes whole to the first.
pub fn cabinet_sources(
    data: &GameData,
    source: &LootSource,
    seed: u64,
    key: &str,
    spaces: usize,
    empty_chance: f32,
) -> Vec<Option<LootSource>> {
    let spaces = spaces.max(1);
    match source {
        LootSource::At { place, source } => cabinet_sources(data, source, seed, key, spaces, empty_chance)
            .into_iter()
            .map(|s| s.map(|s| s.at(Some(place))))
            .collect(),
        LootSource::Box { kind } => data
            .boxes
            .deal(kind, seed, key, spaces, empty_chance)
            .into_iter()
            .map(|tickets| (!tickets.is_empty()).then_some(LootSource::Tickets { tickets }))
            .collect(),
        _ => (0..spaces).map(|i| (i == 0).then(|| source.clone())).collect(),
    }
}

/// A compartment's key for its roll: the container's, and its index past the first.
pub fn space_key(key: &str, space: usize) -> String {
    if space == 0 { key.to_string() } else { format!("{key}#{space}") }
}

/// What a loot spot becomes this match: nothing (its `spawn_chance` failed, or it names no table or box), a container
/// to roll when first opened, or loose items rolled now.
#[derive(Debug, Clone, PartialEq)]
pub enum SpotPlan {
    Nothing,
    Container { name: String, grid: Size, tier: Option<Tier>, prop: Option<String>, source: LootSource },
    Ground { items: Vec<Item> },
}

/// Plan loot spot `spot` for the match seeded `seed` (see the module's notes). Ground loot is rolled now (no opener: no
/// luck), capped at the spot's `max_count` stacks.
pub fn plan_spot(data: &GameData, spot: &LootSpot, seed: u64, uids: &mut UidGen) -> SpotPlan {
    let mut chance = LootFile::spot_rng(seed ^ 0xC4A2CE, &spot.id);
    if spot.spawn_chance < 1.0 && (chance.next_f32() as f64) >= spot.spawn_chance {
        return SpotPlan::Nothing;
    }
    let ground = |items: Vec<Item>| {
        let mut items = items;
        items.truncate(spot.max_count.max(1) as usize);
        SpotPlan::Ground { items }
    };
    if let Some(bt) = data.boxes.boxes.get(&spot.loot_table) {
        let place = spot.place.as_deref();
        let source = LootSource::Box { kind: spot.loot_table.clone() }.at(place);
        return match bt.kind {
            // Loose loot with its own count: that many tickets, every item kept.
            crate::loot::boxes::BoxKind::Ground if spot.count.is_some() => {
                let tickets = data.boxes.draw_count(&spot.loot_table, seed, &spot.id, spot.count);
                let source = LootSource::Tickets { tickets: tickets.into_iter().map(String::from).collect() }.at(place);
                SpotPlan::Ground { items: roll_source_in(data, &source, spot.fits, seed, &spot.id, 0.0, uids) }
            }
            crate::loot::boxes::BoxKind::Ground => {
                ground(roll_source_in(data, &source, spot.fits, seed, &spot.id, 0.0, uids))
            }
            crate::loot::boxes::BoxKind::Container => SpotPlan::Container {
                name: bt.name.clone(),
                grid: bt.grid,
                tier: spot.tier.as_deref().and_then(Tier::parse),
                prop: (!bt.prop.is_empty()).then(|| bt.prop.clone()),
                source,
            },
        };
    }
    if data.loot.table(&spot.loot_table).is_none() {
        return SpotPlan::Nothing;
    }
    let tier = Tier::of_spot(spot);
    let source = LootSource::Table { table: spot.loot_table.clone(), tier };
    match &spot.container_id {
        Some(cid) => {
            let spec = data.inventory.container_spec(cid);
            // Drawn as a metal crate when the map places no prop of that id.
            SpotPlan::Container {
                name: spec.name.clone(),
                grid: spec.grid,
                tier: Some(tier),
                prop: Some("metal_crate".to_string()),
                source,
            }
        }
        None => ground(roll_source(data, &source, seed, &spot.id, 0.0, uids)),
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

/// What F reaches among the world's loot.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LootTarget {
    /// A loose item, by its id.
    Item(u32),
    /// A container, by its id.
    Container(u32),
}

/// A loose item is aimed at this far above its point; a container at this (its middle).
pub const ITEM_AIM_UP_M: f32 = 0.15;
pub const CONTAINER_AIM_UP_M: f32 = 0.35;
/// A container is big: F reaches it this much further, and within this times the aim cone.
pub const CONTAINER_REACH_EXTRA_M: f32 = 0.4;
pub const CONTAINER_CONE_MULT: f32 = 1.6;

/// What F reaches from `eye` along `dir` (unit) among loose items and containers (their points): the nearest in reach
/// and in the aim cone (wider for a container), with its distance.
pub fn loot_target(
    spec: &crate::interact::InteractFile,
    items: &[(u32, Vec3)],
    containers: &[(u32, Vec3)],
    eye: Vec3,
    dir: Vec3,
) -> Option<(LootTarget, f32)> {
    let within = |p: Vec3, reach: f32, cone_deg: f32| -> Option<f32> {
        let to = p - eye;
        let d = to.length();
        if d > reach {
            return None;
        }
        let cos = if d < 1e-4 { 1.0 } else { to.dot(dir) / d };
        (cos >= cone_deg.min(89.0).to_radians().cos()).then_some(d)
    };
    let item = items
        .iter()
        .filter_map(|(id, p)| within(*p + Vec3::Y * ITEM_AIM_UP_M, spec.reach_m, spec.aim_cone_deg).map(|d| (*id, d)))
        .min_by(|a, b| a.1.total_cmp(&b.1))
        .map(|(id, d)| (LootTarget::Item(id), d));
    let cont = containers
        .iter()
        .filter_map(|(id, p)| {
            let reach = spec.reach_m + CONTAINER_REACH_EXTRA_M;
            within(*p + Vec3::Y * CONTAINER_AIM_UP_M, reach, spec.aim_cone_deg * CONTAINER_CONE_MULT).map(|d| (*id, d))
        })
        .min_by(|a, b| a.1.total_cmp(&b.1))
        .map(|(id, d)| (LootTarget::Container(id), d));
    match (item, cont) {
        (Some(a), Some(b)) => Some(if a.1 <= b.1 { a } else { b }),
        (a, b) => a.or(b),
    }
}

/// A loot spot is in play in a match whose loot modes include its `mode` (`all` is in every one).
pub fn spot_in_play(spot: &LootSpot, modes: &[&str]) -> bool {
    spot.mode == "all" || modes.iter().any(|m| spot.mode.eq_ignore_ascii_case(m))
}

#[cfg(test)]
#[path = "world_tests.rs"]
mod tests;
