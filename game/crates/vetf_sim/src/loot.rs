//! Loot (DESIGN_DELTAS.md section 76): the tables the maps' loot spots name, what each can hold at each tier, and
//! the keys that open locked doors.
//!
//! - **Tiers** ([`Tier`]): L1 (low) to L4 (highest), as the maps' loot spots carry them. A spot rolls its table's
//!   entries at its own tier or lower, so one table (the plant's medical cabinets, say) serves an L2 and an L3 spot.
//! - **Tables** ([`LootTable`]): weighted entries, each an item from the game's own lists ([`LootItem`]: a healing item,
//!   a gun, a shield tank, a part, rounds, a throwable or a key) with the lowest tier it turns up at and a count range; plus
//!   `always`, what the container holds every raid (the storage office's key cabinet and floor safe hold the unit keys).
//!   How many things a container holds comes from its spot's tier (`rolls`).
//! - **Keys** ([`KeySpec`]): an item that opens one door's lock ([`crate::interact::DoorSpec::lock`]). A player holds up
//!   to 64 of them ([`crate::items::ItemState::keys`], a bit per key).
//!
//! Rolling is a pure function of a seed (the raid's and the spot's id), so it is the same on every machine. The keys
//! are laid in the world as pick-ups ([`LootFile::keys_in`]); everything else becomes inventory items in containers or
//! on the ground ([`crate::inventory::world::roll_spot`]), searched with the inventory's short scan, whose time comes
//! from [`crate::frame::search_time_s`] with the searcher's frame (SCRAP CLAW pries crates open faster). Numbers:
//! `game/assets/data/loot.ron`.

pub mod boxes;
pub mod items;
pub mod scanner;
pub mod spawns;

use crate::build_mode::LootSpot;
use crate::data::{AmmoChoice, AmmoKind, WeaponClass};
use crate::rng::SplitMix;
use crate::throwable::ThrowKind;
use serde::{Deserialize, Serialize};

/// Most keys the game knows (a player's keys are a bit each in a `u64`).
pub const MAX_KEYS: usize = 64;

/// A loot tier: L1 (low) to L4 (highest).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum Tier {
    L1,
    L2,
    L3,
    L4,
}

impl Tier {
    pub const ALL: [Tier; 4] = [Tier::L1, Tier::L2, Tier::L3, Tier::L4];

    /// `"L1"`..`"L4"`, as a loot spot names its tier.
    pub fn parse(s: &str) -> Option<Tier> {
        Tier::ALL.into_iter().find(|t| format!("{t:?}").eq_ignore_ascii_case(s.trim()))
    }

    /// A spot's tier: its own, or L1 if it names none (or one this game does not know).
    pub fn of_spot(spot: &LootSpot) -> Tier {
        spot.tier.as_deref().and_then(Tier::parse).unwrap_or(Tier::L1)
    }

    pub fn index(self) -> usize {
        self as usize
    }
}

/// One thing a container can hold, from the game's own lists.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum LootItem {
    /// A healing item (`items.ron`).
    Heal(String),
    /// A gun (`weapons.ron`; never one that is out of the game).
    Weapon(String),
    /// A shield tank of this grade (1-4).
    Tank(u8),
    /// A weapon part (`attachments.ron`).
    Part(String),
    /// Rounds for a weapon class: the class, the type and its tier, as a loadout picks them (`ammo.ron`).
    Ammo(WeaponClass, AmmoKind, u8),
    /// A throwable (`throwables.ron`).
    Throwable(ThrowKind),
    /// A key (`keys` in `loot.ron`).
    Key(String),
    /// A rig (`inventory.ron` `rigs`): more magazine pouches and MED and THROW sockets.
    Rig(String),
    /// A backpack (`inventory.ron` `bags`).
    Bag(String),
    /// A ship material (`inventory.ron` `materials`).
    Material(String),
}

/// A table entry: the item, the lowest spot tier it turns up at, its weight among the entries a spot can roll, and
/// how many come in one stack.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct LootEntry {
    pub item: LootItem,
    pub tier: Tier,
    pub weight: u16,
    /// (min, max) in one stack, both inclusive.
    #[serde(default = "one_each")]
    pub count: (u16, u16),
}

fn one_each() -> (u16, u16) {
    (1, 1)
}

/// A loot table: what the containers whose spots name it hold.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct LootTable {
    pub id: String,
    #[serde(default)]
    pub entries: Vec<LootEntry>,
    /// In the container every raid, one each, before the rolls.
    #[serde(default)]
    pub always: Vec<LootItem>,
}

/// A key: its id (what a door's lock names), its name in the HUD, and the door it opens (the level's door key).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct KeySpec {
    pub id: String,
    pub label: String,
    pub door: String,
}

/// `loot.ron`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct LootFile {
    pub keys: Vec<KeySpec>,
    /// How many picks a container makes, by its spot's tier.
    pub rolls: Rolls,
    pub tables: Vec<LootTable>,
}

/// How many picks a container makes, (min, max) by its spot's tier.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Rolls {
    pub l1: (u8, u8),
    pub l2: (u8, u8),
    pub l3: (u8, u8),
    pub l4: (u8, u8),
}

impl Rolls {
    pub fn get(&self, tier: Tier) -> (u8, u8) {
        match tier {
            Tier::L1 => self.l1,
            Tier::L2 => self.l2,
            Tier::L3 => self.l3,
            Tier::L4 => self.l4,
        }
    }
}

/// One stack a roll gave.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Rolled {
    pub item: LootItem,
    pub count: u16,
}

/// FNV-1a over a string: a spot's id as a seed part.
fn hash(s: &str) -> u64 {
    s.bytes().fold(0xcbf2_9ce4_8422_2325_u64, |h, b| (h ^ b as u64).wrapping_mul(0x100_0000_01b3))
}

impl LootFile {
    pub fn table(&self, id: &str) -> Option<&LootTable> {
        self.tables.iter().find(|t| t.id == id)
    }

    /// A key's index (its bit in a player's keys).
    pub fn key_index(&self, id: &str) -> Option<u8> {
        self.keys.iter().position(|k| k.id == id).map(|i| i as u8)
    }

    pub fn key(&self, index: u8) -> Option<&KeySpec> {
        self.keys.get(index as usize)
    }

    /// What a container of `table` holds at a spot of `tier`: its `always` items, then `rolls[tier]` weighted picks
    /// among the entries at that tier or lower (none if there are none).
    pub fn roll(&self, table: &LootTable, tier: Tier, rng: &mut SplitMix) -> Vec<Rolled> {
        let mut out: Vec<Rolled> = table.always.iter().map(|item| Rolled { item: item.clone(), count: 1 }).collect();
        let pool: Vec<&LootEntry> = table.entries.iter().filter(|e| e.tier <= tier && e.weight > 0).collect();
        let total: u64 = pool.iter().map(|e| e.weight as u64).sum();
        if total == 0 {
            return out;
        }
        let (lo, hi) = self.rolls.get(tier);
        let n = lo as u64 + rng.next_u64() % (hi.saturating_sub(lo) as u64 + 1);
        for _ in 0..n {
            let mut pick = rng.next_u64() % total;
            let entry = pool
                .iter()
                .find(|e| {
                    let w = e.weight as u64;
                    if pick < w {
                        true
                    } else {
                        pick -= w;
                        false
                    }
                })
                .expect("a pick below the total weight lands on an entry");
            let (a, b) = entry.count;
            let count = a + (rng.next_u64() % (b.saturating_sub(a) as u64 + 1)) as u16;
            out.push(Rolled { item: entry.item.clone(), count });
        }
        out
    }

    /// The seed of a spot's roll in a raid: the raid's seed and the spot's id.
    pub fn spot_rng(seed: u64, spot_id: &str) -> SplitMix {
        SplitMix::from_parts(&[seed, hash(spot_id)])
    }

    /// The keys a raid's containers hold: for every spot (in order) whose table exists, each key its roll gives, as
    /// (key index, spot index). The host lays them out at their spots.
    pub fn keys_in(&self, spots: &[LootSpot], seed: u64) -> Vec<(u8, usize)> {
        let mut out = Vec::new();
        for (i, spot) in spots.iter().enumerate() {
            let Some(table) = self.table(&spot.loot_table) else { continue };
            if !table
                .always
                .iter()
                .chain(table.entries.iter().map(|e| &e.item))
                .any(|it| matches!(it, LootItem::Key(_)))
            {
                continue;
            }
            let mut rng = Self::spot_rng(seed, &spot.id);
            for r in self.roll(table, Tier::of_spot(spot), &mut rng) {
                if let LootItem::Key(id) = &r.item
                    && let Some(k) = self.key_index(id)
                {
                    out.push((k, i));
                }
            }
        }
        out
    }

    /// Where a thing from a container at `at` (the loot spot, in the level's frame) lies: on top of whatever is
    /// under the point a metre above it (the container's lid or shelf, the floor), so it shows and F reaches it.
    pub fn rest_point(world: &crate::movement::collision::CollisionWorld, at: glam::Vec3) -> glam::Vec3 {
        let from = at + glam::Vec3::Y;
        match world.raycast(from, glam::Vec3::NEG_Y, 2.0) {
            Some((t, _)) => from - glam::Vec3::Y * (t - 0.01),
            None => at,
        }
    }

    /// Whether `item` is a real item of the game: the id exists in its list (a gun in the game, a shield with a core,
    /// rounds a loadout can load).
    pub fn problem_with(&self, item: &LootItem, data: &crate::GameData) -> Option<String> {
        let ok = match item {
            LootItem::Heal(id) => data.items.index(id).is_some(),
            LootItem::Weapon(id) => data.weapon(id).is_some_and(|w| !w.hidden),
            LootItem::Tank(g) => (1..=crate::shield::GRADES).contains(g),
            LootItem::Part(id) => data.attachment(id).is_some(),
            LootItem::Ammo(class, kind, tier) => {
                data.ammo.resolve(*class, AmmoChoice { kind: *kind, tier: *tier }).is_some_and(|a| a.player_loadout)
            }
            LootItem::Throwable(_) => true,
            LootItem::Key(id) => self.key_index(id).is_some(),
            LootItem::Rig(id) => data.inventory.rig(id).is_some(),
            LootItem::Bag(id) => data.inventory.bag(id).is_some(),
            LootItem::Material(id) => data.inventory.material(id).is_some(),
        };
        (!ok).then(|| format!("{item:?} is no item of the game"))
    }

    /// Cross-checks against the rest of the game's data.
    pub fn validate(&self, data: &crate::GameData) -> Result<(), String> {
        if self.keys.len() > MAX_KEYS {
            return Err(format!("loot.ron: at most {MAX_KEYS} keys"));
        }
        for (i, k) in self.keys.iter().enumerate() {
            if self.keys[..i].iter().any(|o| o.id == k.id || o.door == k.door) {
                return Err(format!("loot.ron: key {} repeats an id or a door", k.id));
            }
            if k.label.trim().is_empty() || k.door.trim().is_empty() {
                return Err(format!("loot.ron: key {} needs a label and a door", k.id));
            }
        }
        for tier in Tier::ALL {
            let (lo, hi) = self.rolls.get(tier);
            if lo > hi || hi == 0 {
                return Err(format!("loot.ron: rolls for {tier:?} must be (min, max) with max at least 1"));
            }
        }
        for (i, t) in self.tables.iter().enumerate() {
            if self.tables[..i].iter().any(|o| o.id == t.id) {
                return Err(format!("loot.ron: table {} is defined twice", t.id));
            }
            if t.entries.is_empty() && t.always.is_empty() {
                return Err(format!("loot.ron: table {} holds nothing", t.id));
            }
            for e in &t.entries {
                if e.weight == 0 || e.count.0 == 0 || e.count.0 > e.count.1 {
                    return Err(format!(
                        "loot.ron: {}: {:?} needs a weight and a count of (min >= 1, max)",
                        t.id, e.item
                    ));
                }
            }
            for item in t.always.iter().chain(t.entries.iter().map(|e| &e.item)) {
                if let Some(p) = self.problem_with(item, data) {
                    return Err(format!("loot.ron: {}: {p}", t.id));
                }
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests;
