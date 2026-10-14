//! Loot boxes (DIRECTION_LOG 40, the user's final design): what loot boxes and ground loot points hold, for the battle
//! royale and extraction alike. Numbers: `game/assets/data/loot_boxes.ron`.
//!
//! - **A box type** ([`BoxType`]: a supply crate, an ammo box, a duffel, a weapon case, a secure box, a ground spot)
//!   has a **bag of tickets**. The number of tickets is the most items the box can hold. Each ticket names an **odds
//!   profile** ([`Ticket`]): weights over item types, and how it raises or sets the rarity chances.
//! - **Rolling a box** (on the host, when the first player opens it): a count N from the box's `pulls` range (N at most
//!   its tickets), then N tickets drawn from a freshly shuffled bag **without replacement**: a box that draws its whole
//!   bag gets every ticket in it (both of its good rolls, say).
//! - **Each drawn ticket rolls one item in four steps** ([`BoxFile::roll_ticket`]):
//!   1. **the item type** ([`ItemType`]) by the ticket's type weights (an ammo box's tickets are all Ammo, a duffel's mix);
//!   2. **the rarity**, top down with a fresh roll at each step: Legendary, else Epic, else Rare, else Uncommon, else
//!      Common, at that item type's chances ([`Chances`]: the type's own in `types`, set or raised by the ticket);
//!   3. **the item** among that type's and rarity's pool entries (weighted: new entries never shift the type or rarity
//!      odds; an empty rarity falls to the next lower one with entries, then the next higher);
//!   4. **the amount** for stackables (rounds, meds) from the entry's `count` range.
//! - **Luck** (the opener's, 0 for now): each rarity check becomes `1 - (1 - p)^(1 + luck)`, more tries with diminishing
//!   returns; it never passes 1. It touches nothing else.
//! - **Effective odds** ([`BoxFile::odds`]): only the top step's chance is its true share; each step below is conditional
//!   on the ones above missing. [`BoxFile::odds_report`] prints every box's real odds per type and rarity, for tuning.
//! - **Seeds:** everything comes from the match seed and the box's id, so a match is reproducible.

use super::{LootItem, Rolled};
use crate::data::AttachmentCategory;
use crate::rng::SplitMix;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// How rare an item is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Rarity {
    Common,
    Uncommon,
    Rare,
    Epic,
    Legendary,
}

impl Rarity {
    pub const ALL: [Rarity; 5] = [Rarity::Common, Rarity::Uncommon, Rarity::Rare, Rarity::Epic, Rarity::Legendary];

    pub fn label(self) -> &'static str {
        match self {
            Rarity::Common => "COMMON",
            Rarity::Uncommon => "UNCOMMON",
            Rarity::Rare => "RARE",
            Rarity::Epic => "EPIC",
            Rarity::Legendary => "LEGENDARY",
        }
    }
}

/// What kind of item a ticket rolls first. Valuables and salvage parts join when those items exist.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub enum ItemType {
    Weapon,
    Ammo,
    Magazine,
    Meds,
    /// Halos.
    Armor,
    /// Rigs and backpacks.
    Gear,
    /// Weapon parts (not magazines).
    Attachment,
    Throwable,
}

impl ItemType {
    pub const ALL: [ItemType; 8] = [
        ItemType::Weapon,
        ItemType::Ammo,
        ItemType::Magazine,
        ItemType::Meds,
        ItemType::Armor,
        ItemType::Gear,
        ItemType::Attachment,
        ItemType::Throwable,
    ];

    /// The type of a loot item (None: a key, which no box holds).
    pub fn of(item: &LootItem, data: &crate::GameData) -> Option<ItemType> {
        Some(match item {
            LootItem::Weapon(_) => ItemType::Weapon,
            LootItem::Ammo(..) => ItemType::Ammo,
            LootItem::Part(id) => match data.attachment(id) {
                Some(a) if a.cat == AttachmentCategory::Mag => ItemType::Magazine,
                _ => ItemType::Attachment,
            },
            LootItem::Heal(_) => ItemType::Meds,
            LootItem::Armor(_) => ItemType::Armor,
            LootItem::Rig(_) | LootItem::Bag(_) => ItemType::Gear,
            LootItem::Throwable(_) => ItemType::Throwable,
            LootItem::Key(_) => return None,
        })
    }
}

/// The chances of each rarity step, top down (each tested only when the ones above missed; a miss at Uncommon is
/// Common).
#[derive(Debug, Clone, Copy, PartialEq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Chances {
    pub legendary: f32,
    pub epic: f32,
    pub rare: f32,
    pub uncommon: f32,
}

impl Chances {
    /// Top-down order.
    pub fn steps(&self) -> [(Rarity, f32); 4] {
        [
            (Rarity::Legendary, self.legendary),
            (Rarity::Epic, self.epic),
            (Rarity::Rare, self.rare),
            (Rarity::Uncommon, self.uncommon),
        ]
    }

    /// These chances raised by `by` (each capped at 1).
    pub fn raised(&self, by: &Chances) -> Chances {
        let c = |a: f32, b: f32| (a + b).clamp(0.0, 1.0);
        Chances {
            legendary: c(self.legendary, by.legendary),
            epic: c(self.epic, by.epic),
            rare: c(self.rare, by.rare),
            uncommon: c(self.uncommon, by.uncommon),
        }
    }

    /// The real share of each rarity (with `luck`): only the top step's chance is its own; each step below is
    /// conditional on the ones above missing. Sums to 1, Common last.
    pub fn effective(&self, luck: f32) -> [(Rarity, f64); 5] {
        let mut left = 1.0_f64;
        let mut out = [(Rarity::Common, 0.0); 5];
        for (i, (r, p)) in self.steps().into_iter().enumerate() {
            let p = lucky(p, luck) as f64;
            out[i] = (r, left * p);
            left *= 1.0 - p;
        }
        out[4] = (Rarity::Common, left);
        out
    }
}

/// A rarity check's chance with `luck`: `1 - (1 - p)^(1 + luck)`, in 0..=1 (luck 0: `p`).
pub fn lucky(p: f32, luck: f32) -> f32 {
    let p = p.clamp(0.0, 1.0);
    if luck <= 0.0 {
        return p;
    }
    (1.0 - (1.0 - p).powf(1.0 + luck)).clamp(0.0, 1.0)
}

/// A ticket's odds profile: its item type weights, and its rarity chances: `set` replaces a type's own chances for this
/// ticket, `raise` adds to the chances of every type it does not set (a "good" ticket).
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Ticket {
    pub types: BTreeMap<ItemType, u16>,
    pub raise: Chances,
    pub set: BTreeMap<ItemType, Chances>,
}

/// An item a pool can give: its weight among its type's and rarity's entries and how many come in one stack.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PoolEntry {
    pub item: LootItem,
    pub weight: u16,
    /// (min, max) in one stack, both inclusive (the amount for stackables).
    #[serde(default = "one_each")]
    pub count: (u16, u16),
}

fn one_each() -> (u16, u16) {
    (1, 1)
}

/// What a box type is in the world.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
pub enum BoxKind {
    /// A container: rolled when someone first opens it, searched, taken from.
    #[default]
    Container,
    /// Loose items on the floor around the point, rolled when the match starts.
    Ground,
}

/// A box type: a crate, an ammo box, a duffel, a weapon case, a secure box, a ground spot.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BoxType {
    /// Its name in the inventory screen's header ("SUPPLY CRATE").
    pub name: String,
    #[serde(default)]
    pub kind: BoxKind,
    /// The prop the game draws for it (`props/containers/<prop>/<prop>.glb`), unless the map places one.
    #[serde(default)]
    pub prop: String,
    /// Its grid (it grows rows if a roll needs more).
    #[serde(default = "default_grid")]
    pub grid: (u8, u8),
    /// How many tickets a box draws, (min, max) inclusive; max at most the tickets in its bag.
    pub pulls: (u8, u8),
    /// Its bag: (ticket profile, how many of it). The tickets' total is the most items the box holds.
    pub bag: Vec<(String, u8)>,
}

fn default_grid() -> (u8, u8) {
    (5, 4)
}

impl BoxType {
    /// The tickets in a full bag.
    pub fn bag_size(&self) -> usize {
        self.bag.iter().map(|(_, n)| *n as usize).sum()
    }

    /// A freshly shuffled bag: the ticket profiles' names, one per ticket.
    pub fn fresh_bag(&self, rng: &mut SplitMix) -> Vec<&str> {
        let mut v: Vec<&str> =
            self.bag.iter().flat_map(|(t, n)| std::iter::repeat_n(t.as_str(), *n as usize)).collect();
        for i in (1..v.len()).rev() {
            let j = below(rng, i as u64 + 1) as usize;
            v.swap(i, j);
        }
        v
    }
}

/// `loot_boxes.ron`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct BoxFile {
    /// Each item type's own rarity chances.
    pub types: BTreeMap<ItemType, Chances>,
    /// The items: by type, by rarity.
    pub pools: BTreeMap<ItemType, BTreeMap<Rarity, Vec<PoolEntry>>>,
    /// Ticket profiles by name.
    pub tickets: BTreeMap<String, Ticket>,
    pub boxes: BTreeMap<String, BoxType>,
}

/// One item type's line of a box's odds: its share of the pulls, and each rarity's share within it (Legendary first).
pub type TypeOdds = (ItemType, f64, [(Rarity, f64); 5]);

/// One drawn ticket's result.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Pull {
    /// The ticket profile it came from.
    pub ticket: String,
    pub kind: ItemType,
    pub rarity: Rarity,
    pub rolled: Rolled,
}

fn hash(s: &str) -> u64 {
    s.bytes().fold(0xcbf2_9ce4_8422_2325_u64, |h, b| (h ^ b as u64).wrapping_mul(0x100_0000_01b3))
}

fn below(rng: &mut SplitMix, n: u64) -> u64 {
    if n == 0 { 0 } else { rng.next_u64() % n }
}

/// A uniform number in 0..1 (53 bits).
fn unit(rng: &mut SplitMix) -> f64 {
    (rng.next_u64() >> 11) as f64 / (1u64 << 53) as f64
}

/// A weighted pick (none if the weights are all 0).
fn weighted<T: Copy>(weights: impl Iterator<Item = (T, u64)> + Clone, rng: &mut SplitMix) -> Option<T> {
    let total: u64 = weights.clone().map(|(_, w)| w).sum();
    if total == 0 {
        return None;
    }
    let mut pick = below(rng, total);
    for (t, w) in weights {
        if pick < w {
            return Some(t);
        }
        pick -= w;
    }
    None
}

impl BoxFile {
    /// The rarity chances ticket `t` rolls type `kind` at: the ticket's own for that type, else the type's raised by the
    /// ticket.
    pub fn chances(&self, t: &Ticket, kind: ItemType) -> Chances {
        match t.set.get(&kind) {
            Some(c) => *c,
            None => self.types.get(&kind).copied().unwrap_or_default().raised(&t.raise),
        }
    }

    /// The rarity: top down, a fresh roll at each step, at `chances` with `luck`.
    pub fn roll_rarity(chances: &Chances, luck: f32, rng: &mut SplitMix) -> Rarity {
        for (r, p) in chances.steps() {
            if unit(rng) < lucky(p, luck) as f64 {
                return r;
            }
        }
        Rarity::Common
    }

    /// An entry of `kind`'s pool at `rarity`: its own entries, else the next lower rarity with any, else the next
    /// higher. The rarity it came from with it.
    pub fn pick(&self, kind: ItemType, rarity: Rarity, rng: &mut SplitMix) -> Option<(Rarity, &PoolEntry)> {
        let pool = self.pools.get(&kind)?;
        let order =
            Rarity::ALL.iter().rev().filter(|r| **r <= rarity).chain(Rarity::ALL.iter().filter(|r| **r > rarity));
        for r in order {
            let entries = pool.get(r).map_or(&[][..], Vec::as_slice);
            if let Some(i) = weighted(entries.iter().enumerate().map(|(i, e)| (i, e.weight as u64)), rng) {
                return Some((*r, &entries[i]));
            }
        }
        None
    }

    /// One ticket's item: its type, its rarity at that type's chances, the item, and its amount.
    pub fn roll_ticket(&self, name: &str, luck: f32, rng: &mut SplitMix) -> Option<Pull> {
        let t = self.tickets.get(name)?;
        let kind = weighted(t.types.iter().map(|(k, w)| (*k, *w as u64)), rng)?;
        let rarity = Self::roll_rarity(&self.chances(t, kind), luck, rng);
        let (rarity, e) = self.pick(kind, rarity, rng)?;
        let (a, b) = e.count;
        let count = a + below(rng, b.saturating_sub(a) as u64 + 1) as u16;
        Some(Pull {
            ticket: name.to_string(),
            kind,
            rarity,
            rolled: Rolled { item: e.item.clone(), count: count.max(1) },
        })
    }

    /// The tickets a box of `kind` draws (its id `box_id`, the match's `seed`): a count from its range, from a freshly
    /// shuffled bag without replacement.
    pub fn draw(&self, kind: &str, seed: u64, box_id: &str) -> Vec<&str> {
        let Some(bt) = self.boxes.get(kind) else { return Vec::new() };
        let mut rng = SplitMix::from_parts(&[seed, hash(box_id), 0xBA6]);
        let (lo, hi) = bt.pulls;
        let n = lo as u64 + below(&mut rng, hi.saturating_sub(lo) as u64 + 1);
        let mut bag = bt.fresh_bag(&mut rng);
        bag.truncate(n as usize);
        bag
    }

    /// Roll a box of `kind` (its id `box_id`, the match's `seed`, the opener's `luck`): its tickets, each rolled to an
    /// item.
    pub fn roll(&self, kind: &str, seed: u64, box_id: &str, luck: f32) -> Vec<Pull> {
        let mut rng = SplitMix::from_parts(&[seed, hash(box_id), 0x17E5]);
        self.draw(kind, seed, box_id).into_iter().filter_map(|t| self.roll_ticket(t, luck, &mut rng)).collect()
    }

    /// The real odds of one pull of a box of `kind` with `luck`: per item type, its share and the shares of each
    /// rarity within it (a drawn ticket is any of the bag's tickets alike).
    pub fn odds(&self, kind: &str, luck: f32) -> Vec<TypeOdds> {
        let Some(bt) = self.boxes.get(kind) else { return Vec::new() };
        let total = bt.bag_size().max(1) as f64;
        let mut out: Vec<TypeOdds> = Vec::new();
        for (name, n) in &bt.bag {
            let Some(t) = self.tickets.get(name) else { continue };
            let wsum: f64 = t.types.values().map(|w| *w as f64).sum();
            for (k, w) in &t.types {
                if *w == 0 || wsum == 0.0 {
                    continue;
                }
                let share = *n as f64 / total * (*w as f64 / wsum);
                let eff = self.chances(t, *k).effective(luck);
                match out.iter_mut().find(|(x, ..)| x == k) {
                    Some((_, s, r)) => {
                        // Weighted mix of the rarity shares of every ticket that can roll this type.
                        for (i, (_, p)) in eff.iter().enumerate() {
                            r[i].1 = (r[i].1 * *s + p * share) / (*s + share);
                        }
                        *s += share;
                    }
                    None => out.push((*k, share, eff)),
                }
            }
        }
        out.sort_by_key(|(k, ..)| *k);
        out
    }

    /// Every box type's real odds per pull, by type and rarity, as a table (for tuning; `cargo test -p vetf_sim
    /// loot_box_odds -- --nocapture` prints it).
    pub fn odds_report(&self, luck: f32) -> String {
        let mut s = format!(
            "Loot box odds per pull (luck {luck}): type share, then COMMON / UNCOMMON / RARE / EPIC / LEGENDARY\n"
        );
        for (id, bt) in &self.boxes {
            s += &format!("{id} ({}, {} tickets, pulls {}-{}):\n", bt.name, bt.bag_size(), bt.pulls.0, bt.pulls.1);
            for (k, share, r) in self.odds(id, luck) {
                let pct = |i: usize| r.iter().find(|(x, _)| *x == Rarity::ALL[i]).map_or(0.0, |(_, p)| p * 100.0);
                s += &format!(
                    "  {:<10} {:>5.1} %  |  {:>5.1} {:>5.1} {:>5.1} {:>5.1} {:>5.2}\n",
                    format!("{k:?}"),
                    share * 100.0,
                    pct(0),
                    pct(1),
                    pct(2),
                    pct(3),
                    pct(4)
                );
            }
        }
        s
    }

    /// Cross-checks: every box's tickets exist and its pulls fit its bag; every ticket's types have pools; every chance
    /// in 0..=1; every pool entry a real item of the game, of its pool's type.
    pub fn validate(&self, data: &crate::GameData) -> Result<(), String> {
        let ok = |c: &Chances| c.steps().iter().all(|(_, p)| (0.0..=1.0).contains(p));
        for (k, c) in &self.types {
            if !ok(c) {
                return Err(format!("loot_boxes.ron types {k:?}: chances in 0..1"));
            }
        }
        for (name, t) in &self.tickets {
            if t.types.values().all(|w| *w == 0) {
                return Err(format!("loot_boxes.ron ticket {name}: weights for at least one item type"));
            }
            for (k, w) in &t.types {
                if *w > 0 && self.pools.get(k).is_none_or(|p| p.values().all(Vec::is_empty)) {
                    return Err(format!("loot_boxes.ron ticket {name}: no {k:?} items in pools"));
                }
            }
            if !ok(&t.raise) || !t.set.values().all(ok) {
                return Err(format!("loot_boxes.ron ticket {name}: chances in 0..1"));
            }
        }
        for (id, b) in &self.boxes {
            if b.bag_size() == 0 || b.pulls.0 > b.pulls.1 || b.pulls.1 == 0 || b.pulls.1 as usize > b.bag_size() {
                return Err(format!(
                    "loot_boxes.ron {id}: pulls (min, max) with max at least 1 and at most its tickets"
                ));
            }
            if let Some((t, _)) = b.bag.iter().find(|(t, _)| !self.tickets.contains_key(t)) {
                return Err(format!("loot_boxes.ron {id}: no ticket profile {t}"));
            }
            if b.grid.0 == 0 || b.grid.1 == 0 {
                return Err(format!("loot_boxes.ron {id}: a grid of at least 1 x 1"));
            }
            if data.loot.table(id).is_some() {
                return Err(format!("loot_boxes.ron {id}: also a loot.ron table id (a spot names one or the other)"));
            }
        }
        for (k, pool) in &self.pools {
            for e in pool.values().flatten() {
                if e.weight == 0 || e.count.0 == 0 || e.count.0 > e.count.1 {
                    return Err(format!(
                        "loot_boxes.ron pool {k:?}: {:?} needs a weight and a count (min >= 1, max)",
                        e.item
                    ));
                }
                if let Some(p) = data.loot.problem_with(&e.item, data) {
                    return Err(format!("loot_boxes.ron pool {k:?}: {p}"));
                }
                if ItemType::of(&e.item, data) != Some(*k) {
                    return Err(format!("loot_boxes.ron pool {k:?}: {:?} is not of that type", e.item));
                }
            }
        }
        Ok(())
    }
}

#[cfg(test)]
#[path = "boxes_tests.rs"]
mod tests;
