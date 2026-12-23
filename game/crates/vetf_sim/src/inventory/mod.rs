//! The inventory (design/systems/INVENTORY.md, DIRECTION_LOG 29 and 30): items, their sizes in grid cells and their
//! stacks, and the grids that hold them (the stash, a backpack, the bay, the link pocket, a container). Engine-free,
//! so the host, the clients and the stash screen run the same rules, and they are tested here.
//!
//! - **Items** ([`Item`]): a gun with its parts and the magazine in it, a part, a magazine with its rounds (never shown
//!   as a count: the mag check's estimate), loose rounds of one weapon class, type and tier, a healing item, a
//!   throwable, a shield tank, a rig, a backpack with its own grid, a key. Each has a unique id ([`Uid`]).
//! - **Sizes and stacks** come from `inventory.ron` ([`InventoryFile`]): a gun grows with a suppressor (long) and a
//!   tall magazine (high); a part takes its category's size unless it has its own; rounds stack per weapon class.
//! - **Grids** ([`Grid`]): cells from the top left, items never overlap, a rotated item swaps its width and height.
//!   Placing, taking, merging stacks, splitting, the first free spot and TIDY (by category, then size) are here.
//! - **Grants** ([`Grant`], [`ItemDef`]): what the starter stash and the loot tables hand out, turned into items.

use crate::data::{AmmoChoice, AmmoKind, AttachmentCategory, GameData, WeaponClass};
use crate::throwable::ThrowKind;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashMap};

pub mod extender;
pub mod gear;
pub mod haul;
pub mod kit;
pub mod loose;
pub mod raid;
pub mod world;

pub use raid::{GridRef, InvOp, Outcome, Place, Port, RaidInv, Refusal};

/// A size or a position in cells: (width, height) / (x, y).
pub type Size = (u8, u8);

/// An item's id, unique within a stash or a raid.
pub type Uid = u64;

// ---------------------------------------------------------------------------------------------- data

/// `inventory.ron`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct InventoryFile {
    pub guns: BTreeMap<String, Size>,
    /// Parts that make a gun one cell longer (suppressors).
    pub grow_long: Vec<String>,
    /// Magazines that make a gun one cell higher (the extended ones, the drum).
    pub grow_tall: Vec<String>,
    pub part_sizes: PartSizes,
    pub part_size: BTreeMap<String, Size>,
    pub rounds_stack: BTreeMap<WeaponClass, u16>,
    pub heals: BTreeMap<String, Stackable>,
    pub throws: HashMap<ThrowKind, Stackable>,
    /// A shield tank's size (any grade).
    pub tank: Size,
    pub key: Size,
    /// What the ship builds with (design/systems/SHIP_WORKSHOP.md): scrap, machine parts, control cores, beam coils.
    pub materials: Vec<MaterialSpec>,
    pub rigs: Vec<RigSpec>,
    pub hip_kit: RigSlots,
    pub bags: Vec<BagSpec>,
    pub bay: Size,
    pub link_levels: Vec<LinkLevel>,
    pub stash: StashRules,
    /// A container whose id names none of `containers`.
    pub container: ContainerSpec,
    /// By a part of a loot spot's container id (`weapon_case`, `first_aid`, `crate`): the longest that matches wins.
    pub containers: BTreeMap<String, ContainerSpec>,
    /// A rolled magazine's fill, (min, max) as a fraction of its capacity.
    pub mag_fill: (f32, f32),
    /// A wreck's grid width (it grows rows to hold what the frame carried).
    pub wreck_cols: u8,
    /// What a fallen robot itself gives in a raid: tickets of `loot_boxes.ron`.
    pub wreck_salvage: Vec<String>,
    /// Loose loot on the ground is sent only to players within this distance (m) of it (anti-ESP).
    pub loot_relevance_m: f32,
    pub timing: Timing,
    pub starter: Vec<Grant>,
}

/// A part's size by its category.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct PartSizes {
    pub optic: Size,
    pub stock: Size,
    pub mag: Size,
    pub under: Size,
    pub side: Size,
    pub muzzle: Size,
}

impl PartSizes {
    pub fn get(&self, cat: AttachmentCategory) -> Size {
        match cat {
            AttachmentCategory::Optic => self.optic,
            AttachmentCategory::Stock => self.stock,
            AttachmentCategory::Mag => self.mag,
            AttachmentCategory::Under => self.under,
            AttachmentCategory::Side => self.side,
            AttachmentCategory::Muzzle => self.muzzle,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Stackable {
    pub size: Size,
    pub stack: u16,
}

/// A ship material: found in raids, spent in the ship's workshop.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MaterialSpec {
    pub id: String,
    pub name: String,
    pub size: Size,
    pub stack: u16,
}

/// A rig: its item size, its magazine pouches (the reload wheel), MED sockets (the heal ring), THROW sockets (the
/// throwable wheel) and pouch grid.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RigSpec {
    pub id: String,
    pub name: String,
    pub size: Size,
    pub mags: u8,
    pub med: u8,
    pub throw: u8,
    #[serde(default)]
    pub pouch: Option<Size>,
}

/// The frame's own hip kit (no rig): its pouches and sockets.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct RigSlots {
    pub mags: u8,
    pub med: u8,
    pub throw: u8,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BagSpec {
    pub id: String,
    pub name: String,
    /// The bag as an item.
    pub size: Size,
    /// What it holds.
    pub grid: Size,
}

/// A kind of container: its grid and its name in the screen's header.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ContainerSpec {
    pub grid: Size,
    pub name: String,
}

/// A link level: from this many successful extracts, the link pocket's size.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct LinkLevel {
    pub extracts: u32,
    pub pocket: Size,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct StashRules {
    pub cols: u8,
    pub rows: u8,
    pub max_rows: u8,
    pub rows_per_level: u8,
    pub extracts_per_level: u32,
    /// The INCOMING strip for loot that did not fit after an extract.
    pub incoming: Size,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Timing {
    /// A container's search: per item, this plus `search_per_cell_s` per cell of it.
    pub search_s: f32,
    pub search_per_cell_s: f32,
    /// Loading and unloading a magazine in a raid, per round.
    pub load_round_s: f32,
    pub unload_round_s: f32,
    /// Fitting a part to a gun in a raid.
    pub fit_part_s: f32,
    /// Walking speed with the inventory open in a raid.
    pub open_move_mult: f32,
    /// How long the host keeps a disconnected player's frame.
    pub disconnect_grace_s: f32,
}

/// What a grant hands out: `count` of `item` (stackables: the amount in all, split into stacks).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Grant {
    pub item: ItemDef,
    pub count: u32,
}

/// An item as data names it (no state yet).
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ItemDef {
    /// A gun (`weapons.ron`) on its default parts, with no magazine in it.
    Gun(String),
    /// A part (`attachments.ron`, not a magazine).
    Part(String),
    /// A magazine (`attachments.ron`, category mag), full of standard rounds.
    Mag(String),
    /// Loose rounds: the weapon class, the ammo type and its tier.
    Rounds(WeaponClass, AmmoKind, u8),
    Heal(String),
    Throw(ThrowKind),
    /// A shield tank of this grade ([`crate::shield`]), worn in the TANK port.
    Tank(u8),
    Rig(String),
    Bag(String),
    /// A key (`loot.ron` keys).
    Key(String),
    /// A ship material (`materials`).
    Material(String),
}

// ---------------------------------------------------------------------------------------------- items

/// A magazine's state: its part, the ammo in it and how many rounds (the screens show the mag check's estimate,
/// never this number).
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct MagState {
    pub part: String,
    pub ammo: AmmoChoice,
    pub rounds: u16,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum ItemKind {
    /// A gun, its parts (every category but the magazine) and the magazine in it.
    Gun {
        weapon: String,
        parts: Vec<String>,
        mag: Option<MagState>,
    },
    Part(String),
    Mag(MagState),
    Rounds {
        class: WeaponClass,
        ammo: AmmoChoice,
    },
    Heal(String),
    Throw(ThrowKind),
    /// A shield tank of this grade (1-4).
    Tank(u8),
    Rig(String),
    /// A backpack and what is in it.
    Bag {
        id: String,
        grid: Grid,
    },
    Key(String),
    /// A stack of a ship material.
    Material(String),
}

/// Filter and TIDY order.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Category {
    Guns,
    Parts,
    Mags,
    Rounds,
    Meds,
    Throw,
    Gear,
    Keys,
    Materials,
}

impl Category {
    pub const ALL: [Category; 9] = [
        Category::Guns,
        Category::Parts,
        Category::Mags,
        Category::Rounds,
        Category::Meds,
        Category::Throw,
        Category::Gear,
        Category::Keys,
        Category::Materials,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Category::Guns => "GUNS",
            Category::Parts => "PARTS",
            Category::Mags => "MAGS",
            Category::Rounds => "ROUNDS",
            Category::Meds => "MEDS",
            Category::Throw => "THROW",
            Category::Gear => "GEAR",
            Category::Keys => "KEYS",
            Category::Materials => "MATERIALS",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Item {
    pub uid: Uid,
    pub kind: ItemKind,
    /// How many in this stack (1 for what does not stack).
    #[serde(default = "one")]
    pub count: u16,
}

fn one() -> u16 {
    1
}

impl Item {
    pub fn new(uid: Uid, kind: ItemKind) -> Self {
        Self { uid, kind, count: 1 }
    }

    pub fn category(&self) -> Category {
        match &self.kind {
            ItemKind::Gun { .. } => Category::Guns,
            ItemKind::Part(_) => Category::Parts,
            ItemKind::Mag(_) => Category::Mags,
            ItemKind::Rounds { .. } => Category::Rounds,
            ItemKind::Heal(_) => Category::Meds,
            ItemKind::Throw(_) => Category::Throw,
            ItemKind::Tank(_) | ItemKind::Rig(_) | ItemKind::Bag { .. } => Category::Gear,
            ItemKind::Key(_) => Category::Keys,
            ItemKind::Material(_) => Category::Materials,
        }
    }

    /// The item's size in cells (not rotated).
    pub fn size(&self, inv: &InventoryFile, data: &GameData) -> Size {
        match &self.kind {
            ItemKind::Gun { weapon, parts, mag } => {
                let (mut w, mut h) = inv.guns.get(weapon).copied().unwrap_or((4, 2));
                if parts.iter().any(|p| inv.grow_long.contains(p)) {
                    w += 1;
                }
                if mag.as_ref().is_some_and(|m| inv.grow_tall.contains(&m.part)) {
                    h += 1;
                }
                (w, h)
            }
            ItemKind::Part(id) => inv.part_size(id, data),
            ItemKind::Mag(m) => inv.part_size(&m.part, data),
            ItemKind::Rounds { .. } | ItemKind::Key(_) => inv.key,
            ItemKind::Heal(id) => inv.heals.get(id).map_or((1, 1), |s| s.size),
            ItemKind::Throw(k) => inv.throws.get(k).map_or((1, 1), |s| s.size),
            ItemKind::Tank(_) => inv.tank,
            ItemKind::Material(id) => inv.material(id).map_or((1, 1), |m| m.size),
            ItemKind::Rig(id) => inv.rig(id).map_or((2, 2), |r| r.size),
            ItemKind::Bag { id, .. } => inv.bag(id).map_or((2, 2), |b| b.size),
        }
    }

    /// Most in one stack (1: it does not stack).
    pub fn stack_max(&self, inv: &InventoryFile) -> u16 {
        match &self.kind {
            ItemKind::Rounds { class, .. } => inv.rounds_stack.get(class).copied().unwrap_or(30),
            ItemKind::Heal(id) => inv.heals.get(id).map_or(1, |s| s.stack),
            ItemKind::Throw(k) => inv.throws.get(k).map_or(1, |s| s.stack),
            ItemKind::Material(id) => inv.material(id).map_or(1, |m| m.stack),
            _ => 1,
        }
        .max(1)
    }

    /// The two can be one stack: the same stackable item (rounds of the same class, type and tier).
    pub fn stacks_with(&self, other: &Item, inv: &InventoryFile) -> bool {
        self.stack_max(inv) > 1 && self.kind == other.kind
    }

    /// A backpack with something in it, or a rig (its pouches are on the frame, so a rig never nests): such an item
    /// goes only in the stash or a port, never inside another container.
    pub fn is_full_container(&self) -> bool {
        matches!(&self.kind, ItemKind::Bag { grid, .. } if !grid.items.is_empty())
    }

    /// The link pocket takes small things only: never a gun, a rig or a backpack.
    pub fn fits_link(&self) -> bool {
        !matches!(self.kind, ItemKind::Gun { .. } | ItemKind::Rig(_) | ItemKind::Bag { .. })
    }
}

/// The parts a gun comes with: each category's `default_for` part (the magazine left out: it is an item of its own).
pub fn default_parts(data: &GameData, weapon: &str) -> Vec<String> {
    data.attachments
        .attachments
        .iter()
        .filter(|a| a.cat != AttachmentCategory::Mag && a.default_for.iter().any(|w| w == weapon))
        .map(|a| a.id.clone())
        .collect()
}

/// A full magazine of `part` (its capacity of standard rounds).
pub fn full_mag(data: &GameData, part: &str, ammo: AmmoChoice) -> MagState {
    let rounds = data.attachment(part).and_then(|a| a.capacity).unwrap_or(0);
    MagState { part: part.to_string(), ammo, rounds }
}

/// Hands out ids.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct UidGen(pub Uid);

impl UidGen {
    pub fn fresh(&mut self) -> Uid {
        self.0 += 1;
        self.0
    }
}

impl InventoryFile {
    pub fn part_size(&self, id: &str, data: &GameData) -> Size {
        self.part_size
            .get(id)
            .copied()
            .or_else(|| data.attachment(id).map(|a| self.part_sizes.get(a.cat)))
            .unwrap_or((1, 1))
    }

    pub fn rig(&self, id: &str) -> Option<&RigSpec> {
        self.rigs.iter().find(|r| r.id == id)
    }

    pub fn material(&self, id: &str) -> Option<&MaterialSpec> {
        self.materials.iter().find(|m| m.id == id)
    }

    pub fn bag(&self, id: &str) -> Option<&BagSpec> {
        self.bags.iter().find(|b| b.id == id)
    }

    /// The link level (0-based) after `extracts` successful extracts.
    pub fn link_level(&self, extracts: u32) -> usize {
        self.link_levels.iter().rposition(|l| extracts >= l.extracts).unwrap_or(0)
    }

    /// The link pocket's size after `extracts` successful extracts (`bonus` levels more: a free run's scrap robot).
    pub fn link_pocket(&self, extracts: u32, bonus: usize) -> Size {
        let i = (self.link_level(extracts) + bonus).min(self.link_levels.len().saturating_sub(1));
        self.link_levels.get(i).map_or((1, 2), |l| l.pocket)
    }

    /// The stash's rows after `extracts` successful extracts.
    pub fn stash_rows(&self, extracts: u32) -> u8 {
        let s = &self.stash;
        let levels = extracts / s.extracts_per_level.max(1);
        (s.rows as u32 + levels * s.rows_per_level as u32).min(s.max_rows as u32) as u8
    }

    /// A loot spot's container by its id: the longest `containers` key the id contains, else `container`.
    pub fn container_spec(&self, container_id: &str) -> &ContainerSpec {
        let id = container_id.to_ascii_lowercase();
        self.containers
            .iter()
            .filter(|(k, _)| id.contains(k.as_str()))
            .max_by_key(|(k, _)| k.len())
            .map_or(&self.container, |(_, s)| s)
    }

    /// The grid of a loot spot's container.
    pub fn container_grid(&self, container_id: &str) -> Size {
        self.container_spec(container_id).grid
    }

    /// Turn a grant into items: stackables in full stacks (the rest in a last one), the others one by one.
    pub fn grant_items(&self, g: &Grant, data: &GameData, uids: &mut UidGen) -> Vec<Item> {
        let kind = match &g.item {
            ItemDef::Gun(w) => ItemKind::Gun { weapon: w.clone(), parts: default_parts(data, w), mag: None },
            ItemDef::Part(p) => ItemKind::Part(p.clone()),
            ItemDef::Mag(p) => ItemKind::Mag(full_mag(data, p, AmmoChoice::STANDARD)),
            ItemDef::Rounds(class, kind, tier) => {
                ItemKind::Rounds { class: *class, ammo: AmmoChoice { kind: *kind, tier: *tier } }
            }
            ItemDef::Heal(h) => ItemKind::Heal(h.clone()),
            ItemDef::Throw(k) => ItemKind::Throw(*k),
            ItemDef::Tank(g) => ItemKind::Tank(*g),
            ItemDef::Rig(r) => ItemKind::Rig(r.clone()),
            ItemDef::Bag(b) => {
                let grid = self.bag(b).map_or((4, 3), |s| s.grid);
                ItemKind::Bag { id: b.clone(), grid: Grid::new(grid.0, grid.1) }
            }
            ItemDef::Key(k) => ItemKind::Key(k.clone()),
            ItemDef::Material(m) => ItemKind::Material(m.clone()),
        };
        let probe = Item::new(0, kind);
        let max = probe.stack_max(self) as u32;
        let mut out = Vec::new();
        let mut left = g.count;
        while left > 0 {
            let n = if max > 1 { left.min(max) } else { 1 };
            out.push(Item { uid: uids.fresh(), kind: probe.kind.clone(), count: n as u16 });
            left -= n;
        }
        out
    }

    /// Whether a grant names a real item, at least one of it.
    pub fn grant_ok(&self, g: &Grant, data: &GameData) -> bool {
        let ok = match &g.item {
            ItemDef::Gun(w) => data.weapon(w).is_some(),
            ItemDef::Part(p) => data.attachment(p).is_some_and(|a| a.cat != AttachmentCategory::Mag),
            ItemDef::Mag(p) => data.attachment(p).is_some_and(|a| a.cat == AttachmentCategory::Mag),
            ItemDef::Rounds(..) | ItemDef::Throw(_) => true,
            ItemDef::Heal(h) => data.items.index(h).is_some(),
            ItemDef::Tank(g) => (1..=crate::shield::GRADES).contains(g),
            ItemDef::Rig(r) => self.rig(r).is_some(),
            ItemDef::Bag(b) => self.bag(b).is_some(),
            ItemDef::Key(k) => data.loot.keys.iter().any(|x| x.id == *k),
            ItemDef::Material(m) => self.material(m).is_some(),
        };
        ok && g.count > 0
    }

    /// The starter stash's items.
    pub fn starter_items(&self, data: &GameData, uids: &mut UidGen) -> Vec<Item> {
        self.starter.iter().flat_map(|g| self.grant_items(g, data, uids)).collect()
    }

    /// Cross-reference checks: every gun players can pick has a size, every healing item and throwable a size and
    /// a stack, the rigs, bags and link levels make sense, and the starter stash names real things.
    pub fn validate(&self, data: &GameData) -> Result<(), String> {
        for w in &data.weapons.weapons {
            if !self.guns.contains_key(&w.id) {
                return Err(format!("inventory: no size for the gun {}", w.id));
            }
        }
        for i in &data.items.items {
            if !self.heals.contains_key(&i.id) {
                return Err(format!("inventory: no size for the healing item {}", i.id));
            }
        }
        for k in ThrowKind::ALL {
            if !self.throws.contains_key(&k) {
                return Err(format!("inventory: no size for the throwable {k:?}"));
            }
        }
        for id in self.grow_long.iter().chain(&self.grow_tall).chain(self.part_size.keys()) {
            if data.attachment(id).is_none() {
                return Err(format!("inventory: {id} is no part"));
            }
        }
        let sizes = self.guns.values().chain(self.part_size.values()).chain([&self.tank, &self.key, &self.bay]);
        if sizes.clone().any(|(w, h)| *w == 0 || *h == 0) {
            return Err("inventory: a size of 0 cells".into());
        }
        for (i, m) in self.materials.iter().enumerate() {
            if m.size.0 == 0 || m.size.1 == 0 || m.stack == 0 || m.name.trim().is_empty() {
                return Err(format!("inventory: the material {} needs a name, a size and a stack", m.id));
            }
            if self.materials[..i].iter().any(|o| o.id == m.id) {
                return Err(format!("inventory: two materials are called {}", m.id));
            }
        }
        if let Some(t) = self.wreck_salvage.iter().find(|t| !data.boxes.tickets.contains_key(*t)) {
            return Err(format!("inventory: wreck_salvage: loot_boxes.ron has no ticket {t}"));
        }
        if self.link_levels.is_empty()
            || self.link_levels[0].extracts != 0
            || self.link_levels.windows(2).any(|p| p[1].extracts <= p[0].extracts)
        {
            return Err("inventory: link levels must start at 0 extracts and rise".into());
        }
        if self.stash.rows > self.stash.max_rows || self.stash.cols == 0 {
            return Err("inventory: the stash's rows must not start above max_rows".into());
        }
        let mut uids = UidGen::default();
        for g in &self.starter {
            if !self.grant_ok(g, data) {
                return Err(format!("inventory: the starter's {:?} is not a real item", g.item));
            }
            for item in self.grant_items(g, data, &mut uids) {
                let (w, h) = item.size(self, data);
                if w > self.stash.cols && h > self.stash.cols {
                    return Err(format!("inventory: {:?} is wider than the stash", g.item));
                }
            }
        }
        Ok(())
    }
}

// ---------------------------------------------------------------------------------------------- grids

/// An item in a grid at (x, y), maybe rotated (width and height swapped).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Placed {
    pub x: u8,
    pub y: u8,
    #[serde(default)]
    pub rotated: bool,
    pub item: Item,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Grid {
    pub w: u8,
    pub h: u8,
    #[serde(default)]
    pub items: Vec<Placed>,
}

/// A size turned: (h, w).
pub fn turned(s: Size, rotated: bool) -> Size {
    if rotated { (s.1, s.0) } else { s }
}

impl Grid {
    pub fn new(w: u8, h: u8) -> Self {
        Self { w, h, items: Vec::new() }
    }

    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }

    /// The cells (x, y, w, h) an item covers.
    pub fn footprint(p: &Placed, inv: &InventoryFile, data: &GameData) -> (u8, u8, u8, u8) {
        let (w, h) = turned(p.item.size(inv, data), p.rotated);
        (p.x, p.y, w, h)
    }

    /// A `size` item fits at (x, y): inside the grid and over no other item (`ignore`: one being moved).
    pub fn fits(&self, x: u8, y: u8, size: Size, ignore: Option<Uid>, inv: &InventoryFile, data: &GameData) -> bool {
        let (w, h) = size;
        if w == 0 || h == 0 || x as u16 + w as u16 > self.w as u16 || y as u16 + h as u16 > self.h as u16 {
            return false;
        }
        self.items.iter().filter(|p| Some(p.item.uid) != ignore).all(|p| {
            let (px, py, pw, ph) = Self::footprint(p, inv, data);
            x >= px + pw || px >= x + w || y >= py + ph || py >= y + h
        })
    }

    pub fn find(&self, uid: Uid) -> Option<&Placed> {
        self.items.iter().find(|p| p.item.uid == uid)
    }

    pub fn find_mut(&mut self, uid: Uid) -> Option<&mut Placed> {
        self.items.iter_mut().find(|p| p.item.uid == uid)
    }

    /// The item covering cell (x, y).
    pub fn at(&self, x: u8, y: u8, inv: &InventoryFile, data: &GameData) -> Option<&Placed> {
        self.items.iter().find(|p| {
            let (px, py, pw, ph) = Self::footprint(p, inv, data);
            x >= px && x < px + pw && y >= py && y < py + ph
        })
    }

    /// Put `item` at (x, y) (rotated or not). Gives it back when it does not fit there.
    pub fn place(
        &mut self,
        item: Item,
        x: u8,
        y: u8,
        rotated: bool,
        inv: &InventoryFile,
        data: &GameData,
    ) -> Result<(), Item> {
        let size = turned(item.size(inv, data), rotated);
        if !self.fits(x, y, size, Some(item.uid), inv, data) || self.find(item.uid).is_some() {
            return Err(item);
        }
        self.items.push(Placed { x, y, rotated, item });
        Ok(())
    }

    pub fn take(&mut self, uid: Uid) -> Option<Placed> {
        let i = self.items.iter().position(|p| p.item.uid == uid)?;
        Some(self.items.remove(i))
    }

    /// The first free spot for `size`, row by row from the top left, upright first, then turned.
    pub fn first_fit(&self, size: Size, inv: &InventoryFile, data: &GameData) -> Option<(u8, u8, bool)> {
        for rotated in [false, true] {
            let s = turned(size, rotated);
            if rotated && s == size {
                break;
            }
            for y in 0..self.h {
                for x in 0..self.w {
                    if self.fits(x, y, s, None, inv, data) {
                        return Some((x, y, rotated));
                    }
                }
            }
        }
        None
    }

    /// Merge `item` into the stack `target` (as much as fits under its maximum). Returns what is left (None: all
    /// of it went in).
    pub fn merge(&mut self, target: Uid, mut item: Item, inv: &InventoryFile) -> Option<Item> {
        let Some(t) = self.find_mut(target) else { return Some(item) };
        if t.item.uid == item.uid || !t.item.stacks_with(&item, inv) {
            return Some(item);
        }
        let room = t.item.stack_max(inv).saturating_sub(t.item.count);
        let moved = room.min(item.count);
        t.item.count += moved;
        item.count -= moved;
        (item.count > 0).then_some(item)
    }

    /// Add `item` anywhere: into stacks it can join first, then the first free spot. Gives back what did not fit.
    pub fn add(&mut self, item: Item, inv: &InventoryFile, data: &GameData) -> Result<(), Item> {
        let mut item = item;
        let targets: Vec<Uid> =
            self.items.iter().filter(|p| p.item.stacks_with(&item, inv)).map(|p| p.item.uid).collect();
        for t in targets {
            match self.merge(t, item, inv) {
                None => return Ok(()),
                Some(left) => item = left,
            }
        }
        match self.first_fit(item.size(inv, data), inv, data) {
            Some((x, y, r)) => self.place(item, x, y, r, inv, data),
            None => Err(item),
        }
    }

    /// Split `n` off the stack `uid` as a new item `new_uid` (not placed). None if the stack has `n` or fewer.
    pub fn split(&mut self, uid: Uid, n: u16, new_uid: Uid) -> Option<Item> {
        let p = self.find_mut(uid)?;
        if n == 0 || n >= p.item.count {
            return None;
        }
        p.item.count -= n;
        Some(Item { uid: new_uid, kind: p.item.kind.clone(), count: n })
    }

    /// The cells the items cover.
    pub fn used_cells(&self, inv: &InventoryFile, data: &GameData) -> u32 {
        self.items
            .iter()
            .map(|p| {
                let (w, h) = p.item.size(inv, data);
                w as u32 * h as u32
            })
            .sum()
    }

    /// TIDY: merge what can stack, then pack everything again from the top left by category, then the bigger
    /// first (guns are never turned). All or nothing: if the packed order would not hold everything (a grid packed
    /// tighter by hand), the grid stays as it was and this returns false. TIDY never loses anything.
    pub fn tidy(&mut self, inv: &InventoryFile, data: &GameData) -> bool {
        let mut merged: Vec<Item> = Vec::new();
        for p in &self.items {
            let mut item = p.item.clone();
            for m in merged.iter_mut() {
                if item.count == 0 {
                    break;
                }
                if m.stacks_with(&item, inv) {
                    let moved = m.stack_max(inv).saturating_sub(m.count).min(item.count);
                    m.count += moved;
                    item.count -= moved;
                }
            }
            if item.count > 0 {
                merged.push(item);
            }
        }
        merged.sort_by_key(|i| {
            let (w, h) = i.size(inv, data);
            (i.category(), std::cmp::Reverse(w as u16 * h as u16), std::cmp::Reverse(w))
        });
        let mut packed = Grid::new(self.w, self.h);
        for item in merged {
            let size = item.size(inv, data);
            let spot = if item.category() == Category::Guns {
                (0..packed.h)
                    .flat_map(|y| (0..packed.w).map(move |x| (x, y)))
                    .find(|(x, y)| packed.fits(*x, *y, size, None, inv, data))
                    .map(|(x, y)| (x, y, false))
                    .or_else(|| packed.first_fit(size, inv, data))
            } else {
                packed.first_fit(size, inv, data)
            };
            let Some((x, y, rotated)) = spot else { return false };
            packed.items.push(Placed { x, y, rotated, item });
        }
        self.items = packed.items;
        true
    }
}

#[cfg(test)]
mod tests;
