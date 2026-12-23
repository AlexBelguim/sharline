//! Every item's tier and value, and the roll that starts from the tier (DIRECTION_LOG 40, 96). Numbers:
//! `game/assets/data/loot_items.ron`.
//!
//! - **One tier and one value an item** ([`ItemRow`]): [`GameData::item_tier`] and [`GameData::item_worth`] are what the
//!   loot screen, the vendors and the recycler all read.
//! - **A slot rolls the tier first** ([`GameData::roll_slot`], extraction's tickets: those with `tiers`): top down, before
//!   anything looks at the item list, so a list that grows, shrinks or differs from map to map never changes the chance of
//!   a tier. Then the type, among those the ticket has at that tier; then the item; then the amount.
//! - **Places** ([`Place`]) make a roll better by their danger ([`Boost`]: a higher chance, more tries) and lean toward
//!   their own types. A ticket's `at_least` guarantees a tier. Nothing caps what a raid can hold.

use super::boxes::{Chances, ItemType, Pull, Rarity, below, lucky, weighted};
use super::{LootItem, Rolled};
use crate::GameData;
use crate::data::{AmmoKind, WeaponClass};
use crate::inventory::raid::{mag_capacity, mag_class};
use crate::inventory::world::loot_size;
use crate::inventory::{Item, ItemKind, MagState, Size};
use crate::rng::SplitMix;
use crate::weapon::MagEstimate;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// An item's line in `loot_items.ron`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ItemRow {
    pub item: LootItem,
    pub tier: Rarity,
    /// What one sells for (rounds: a full stack): marks up to Rare, the premium currency from Epic.
    pub value: u32,
    /// Its weight among the items of its tier and type (0: no box rolls it).
    #[serde(default)]
    pub weight: u16,
    /// (min, max) in one stack, both inclusive.
    #[serde(default = "one_each")]
    pub count: (u16, u16),
    /// The maps it turns up on (none: any).
    #[serde(default)]
    pub maps: Vec<String>,
}

fn one_each() -> (u16, u16) {
    (1, 1)
}

/// What a danger does to a roll: every tier's chance times `chance`, and `tries` rolls at each step.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Boost {
    pub chance: f32,
    pub tries: u32,
}

impl Default for Boost {
    fn default() -> Self {
        Boost { chance: 1.0, tries: 1 }
    }
}

impl Boost {
    /// `c` under this boost, for an opener with `luck` (more tries still).
    pub fn apply(&self, c: &Chances, luck: f32) -> Chances {
        let up = |p: f32| lucky(p * self.chance, self.tries.saturating_sub(1) as f32 + luck.max(0.0));
        Chances { legendary: up(c.legendary), epic: up(c.epic), rare: up(c.rare), uncommon: up(c.uncommon) }
    }
}

/// A place on a map: what it is good for and how dangerous it is.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Place {
    pub map: String,
    pub name: String,
    /// Where a map screen writes its name (design metres, x east, y north).
    pub at: (f32, f32),
    /// 1 (safe, mostly common) to 4.
    pub danger: u8,
    /// What a map screen says it is good for.
    pub loot: Vec<String>,
    /// How much likelier each item type is here (a type not listed: 1).
    #[serde(default)]
    pub favor: BTreeMap<ItemType, u16>,
}

/// `loot_items.ron`.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ItemTable {
    /// What danger 1 to 4 do to a roll.
    pub dangers: [Boost; 4],
    /// The places the maps' loot spots name (`place`), by id.
    pub places: BTreeMap<String, Place>,
    pub items: Vec<ItemRow>,
}

/// What something sells for: marks, and the premium currency.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct Worth {
    pub marks: u32,
    pub premium: u32,
}

impl std::ops::Add for Worth {
    type Output = Worth;
    fn add(self, o: Worth) -> Worth {
        Worth { marks: self.marks + o.marks, premium: self.premium + o.premium }
    }
}

impl std::iter::Sum for Worth {
    fn sum<I: Iterator<Item = Worth>>(iter: I) -> Worth {
        iter.fold(Worth::default(), |a, b| a + b)
    }
}

/// How much of a full stack or magazine its fill word stands for. A price follows the word, never the count, so it
/// cannot give the rounds away.
fn fill_share(e: MagEstimate) -> f32 {
    match e {
        MagEstimate::Empty => 0.0,
        MagEstimate::AlmostEmpty => 0.1,
        MagEstimate::LessThanHalf => 0.25,
        MagEstimate::AboutHalf => 0.5,
        MagEstimate::MoreThanHalf => 0.75,
        MagEstimate::NearlyFull => 0.9,
        MagEstimate::Full => 1.0,
    }
}

impl ItemTable {
    pub fn row(&self, item: &LootItem) -> Option<&ItemRow> {
        self.items.iter().find(|r| &r.item == item)
    }

    /// The boost of a place (none, or one it does not know: danger 2's).
    pub fn boost(&self, place: Option<&Place>) -> Boost {
        let d = place.map_or(2, |p| p.danger).clamp(1, 4);
        self.dangers[d as usize - 1]
    }

    fn one(&self, item: &LootItem) -> Worth {
        self.row(item).map_or(Worth::default(), |r| r.worth(r.value))
    }

    /// Cross-checks: every item of the game (but keys) has one line, and every place and danger makes sense.
    pub fn validate(&self, data: &GameData) -> Result<(), String> {
        for (i, r) in self.items.iter().enumerate() {
            if let Some(p) = data.loot.problem_with(&r.item, data) {
                return Err(format!("loot_items.ron: {p}"));
            }
            if self.items[..i].iter().any(|o| o.item == r.item) {
                return Err(format!("loot_items.ron: {:?} has two lines (one tier an item)", r.item));
            }
            if r.value == 0 || r.count.0 == 0 || r.count.0 > r.count.1 {
                return Err(format!("loot_items.ron: {:?} needs a value and a count (min >= 1, max)", r.item));
            }
        }
        if let Some(b) = self.dangers.iter().find(|b| b.tries == 0 || !b.chance.is_finite() || b.chance <= 0.0) {
            return Err(format!("loot_items.ron dangers: {b:?} needs a chance above 0 and at least 1 try"));
        }
        for (id, p) in &self.places {
            if !(1..=4).contains(&p.danger) || p.name.trim().is_empty() || p.loot.is_empty() {
                return Err(format!("loot_items.ron place {id}: a name, its loot, and a danger of 1 to 4"));
            }
        }
        Ok(())
    }
}

impl ItemRow {
    /// `n` of its own currency.
    fn worth(&self, n: u32) -> Worth {
        if self.tier >= Rarity::Epic { Worth { marks: 0, premium: n } } else { Worth { marks: n, premium: 0 } }
    }
}

/// The loot item an inventory item is (its parts, rounds and contents aside).
pub fn loot_item(item: &Item) -> LootItem {
    match &item.kind {
        ItemKind::Gun { weapon, .. } => LootItem::Weapon(weapon.clone()),
        ItemKind::Part(id) => LootItem::Part(id.clone()),
        ItemKind::Mag(m) => LootItem::Part(m.part.clone()),
        ItemKind::Rounds { class, ammo } => LootItem::Ammo(*class, ammo.kind, ammo.tier),
        ItemKind::Heal(id) => LootItem::Heal(id.clone()),
        ItemKind::Throw(k) => LootItem::Throwable(*k),
        ItemKind::Tank(g) => LootItem::Tank(*g),
        ItemKind::Rig(id) => LootItem::Rig(id.clone()),
        ItemKind::Bag { id, .. } => LootItem::Bag(id.clone()),
        ItemKind::Key(id) => LootItem::Key(id.clone()),
        ItemKind::Material(id) => LootItem::Material(id.clone()),
    }
}

impl GameData {
    /// The item's tier (none: a key, which has none). Never show it for an item the player has not searched.
    pub fn item_tier(&self, item: &Item) -> Option<Rarity> {
        self.loot_items.row(&loot_item(item)).map(|r| r.tier)
    }

    /// What the item sells for: a stack counts whole, a gun with its parts and its magazine, a backpack with what is in
    /// it, and rounds and magazines by their fill word. Never show it for an item the player has not searched.
    pub fn item_worth(&self, item: &Item) -> Worth {
        let t = &self.loot_items;
        let own = t.one(&loot_item(item));
        match &item.kind {
            ItemKind::Rounds { class, ammo } => {
                let full = item.stack_max(&self.inventory).max(1);
                self.rounds_worth(*class, ammo.kind, ammo.tier, item.count, full, full)
            }
            ItemKind::Mag(m) => own + self.mag_rounds_worth(m),
            ItemKind::Gun { parts, mag, .. } => {
                let parts: Worth = parts.iter().map(|p| t.one(&LootItem::Part(p.clone()))).sum();
                let mag = mag
                    .as_ref()
                    .map_or(Worth::default(), |m| t.one(&LootItem::Part(m.part.clone())) + self.mag_rounds_worth(m));
                own + parts + mag
            }
            ItemKind::Bag { grid, .. } => own + grid.items.iter().map(|p| self.item_worth(&p.item)).sum::<Worth>(),
            _ => {
                let n = item.count.max(1) as u32;
                Worth { marks: own.marks * n, premium: own.premium * n }
            }
        }
    }

    fn mag_rounds_worth(&self, m: &MagState) -> Worth {
        let Some(class) = mag_class(self, &m.part) else { return Worth::default() };
        let stack = self.inventory.rounds_stack.get(&class).copied().unwrap_or(30).max(1);
        self.rounds_worth(class, m.ammo.kind, m.ammo.tier, m.rounds, mag_capacity(self, &m.part), stack)
    }

    /// `rounds` in something that holds `capacity`, where a full stack of `stack` has the value of its line.
    fn rounds_worth(
        &self,
        class: WeaponClass,
        kind: AmmoKind,
        tier: u8,
        rounds: u16,
        capacity: u16,
        stack: u16,
    ) -> Worth {
        let Some(r) = self.loot_items.row(&LootItem::Ammo(class, kind, tier)) else { return Worth::default() };
        let share = fill_share(MagEstimate::from_rounds(rounds, capacity)) * capacity as f32 / stack as f32;
        r.worth((r.value as f32 * share).round() as u32)
    }

    /// The place a loot spot names.
    pub fn loot_place(&self, id: &str) -> Option<&Place> {
        self.loot_items.places.get(id)
    }

    /// One slot of a box: ticket `name` at `place` for an opener with `luck`. A ticket with `tiers` rolls the tier first
    /// (see the module's notes); any other rolls as the battle royale's do ([`super::boxes::BoxFile::roll_ticket`]).
    pub fn roll_slot(&self, name: &str, place: Option<&Place>, luck: f32, rng: &mut SplitMix) -> Option<Pull> {
        self.roll_slot_in(name, place, None, luck, rng)
    }

    /// [`GameData::roll_slot`] where only an item of at most `fits` squares has room (either way round; none: any).
    pub fn roll_slot_in(
        &self,
        name: &str,
        place: Option<&Place>,
        fits: Option<Size>,
        luck: f32,
        rng: &mut SplitMix,
    ) -> Option<Pull> {
        let room = |item: &LootItem| {
            fits.is_none_or(|(a, b)| {
                loot_size(self, item).is_some_and(|(w, h)| (w <= a && h <= b) || (h <= a && w <= b))
            })
        };
        let t = self.boxes.tickets.get(name)?;
        let Some(tiers) = &t.tiers else {
            return self.boxes.roll_ticket(name, luck, rng).filter(|p| room(&p.rolled.item));
        };
        let boost = self.loot_items.boost(place).apply(tiers, luck);
        let tier = super::boxes::BoxFile::roll_rarity(&boost, 0.0, rng).max(t.at_least.unwrap_or(Rarity::Common));
        // A tier with nothing for this ticket falls to the next lower one, then the next higher.
        let order = Rarity::ALL.iter().rev().filter(|r| **r <= tier).chain(Rarity::ALL.iter().filter(|r| **r > tier));
        for r in order {
            let rows: Vec<(&ItemRow, ItemType)> = self
                .loot_items
                .items
                .iter()
                .filter(|i| i.tier == *r && i.weight > 0)
                .filter(|i| i.maps.is_empty() || place.is_some_and(|p| i.maps.contains(&p.map)))
                .filter(|i| room(&i.item))
                .filter_map(|i| Some((i, ItemType::of(&i.item, self)?)))
                .collect();
            let types = t.types.iter().filter(|(k, _)| rows.iter().any(|(_, x)| x == *k)).map(|(k, w)| {
                let favor = place.and_then(|p| p.favor.get(k)).copied().unwrap_or(1);
                (*k, *w as u64 * favor as u64)
            });
            let Some(kind) = weighted(types, rng) else { continue };
            let of_kind = rows.iter().filter(|(_, k)| *k == kind).map(|(i, _)| (*i, i.weight as u64));
            let Some(row) = weighted(of_kind, rng) else { continue };
            let (a, b) = row.count;
            let count = a + below(rng, b.saturating_sub(a) as u64 + 1) as u16;
            return Some(Pull {
                ticket: name.to_string(),
                kind,
                rarity: *r,
                rolled: Rolled { item: row.item.clone(), count },
            });
        }
        None
    }
}

#[cfg(test)]
#[path = "items_tests.rs"]
mod tests;
