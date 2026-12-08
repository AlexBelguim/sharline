//! Where the battle royale's MAG EXTENDERS lie (DIRECTION_LOG 53; design/systems/BR_MAG_UPGRADE.md;
//! `battle_royale.ron` `extenders`). The item itself is `inventory::extender`.
//!
//! Each loot spot laid in a match holds one with its box type's `chance`; which one is a weighted `pick`. Rolled from the
//! match's seed and the spot's id, so a match lays the same ones on the host whatever the order. The host puts one in a
//! container's contents (they come out with its roll) or beside a ground spot's loot (`val_etf` `royale/loot.rs`).

use crate::rng::SplitMix;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// `battle_royale.ron` `extenders`. Omitted: none.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct ExtenderDrops {
    /// The chance (0-1) a laid spot of this box type (`loot_boxes.ron`) holds one; a box type not listed holds none.
    #[serde(default)]
    pub chance: BTreeMap<String, f32>,
    /// Which one: (`attachments.ron` extender id, weight).
    #[serde(default)]
    pub pick: Vec<(String, u32)>,
}

/// FNV-1a of a spot's id (its key in the rolls).
fn key_hash(key: &str) -> u64 {
    key.bytes().fold(0xcbf2_9ce4_8422_2325, |h, b| (h ^ b as u64).wrapping_mul(0x0000_0100_0000_01b3))
}

impl ExtenderDrops {
    /// The extender spot `id` (of box type `kind`) holds this match (`seed`), if any.
    pub fn roll(&self, seed: u64, id: &str, kind: &str) -> Option<&str> {
        let chance = self.chance.get(kind).copied().unwrap_or(0.0);
        let total: u64 = self.pick.iter().map(|(_, w)| *w as u64).sum();
        if chance <= 0.0 || total == 0 {
            return None;
        }
        let mut rng = SplitMix::from_parts(&[seed, key_hash(id), 0x4d41_4745_5854]);
        if rng.next_f32() >= chance {
            return None;
        }
        let mut at = rng.next_u64() % total;
        for (part, w) in &self.pick {
            if at < *w as u64 {
                return Some(part.as_str());
            }
            at -= *w as u64;
        }
        None
    }

    /// The numbers are sane: chances within 0-1, weights that add up to something when any chance is set.
    pub fn validate(&self) -> Result<(), String> {
        if self.chance.values().any(|c| !(c.is_finite() && (0.0..=1.0).contains(c))) {
            return Err("extenders: every chance within 0-1".into());
        }
        let total: u64 = self.pick.iter().map(|(_, w)| *w as u64).sum();
        if self.chance.values().any(|c| *c > 0.0) && total == 0 {
            return Err("extenders: a chance needs a pick with some weight".into());
        }
        Ok(())
    }

    /// Every pick is a MAG EXTENDER of the game's data.
    pub fn validate_with(&self, data: &crate::GameData) -> Result<(), String> {
        match self.pick.iter().find(|(id, _)| !crate::inventory::extender::is_extender(data, id)) {
            Some((id, _)) => Err(format!("battle_royale.ron: extenders.pick names {id}, no MAG EXTENDER")),
            None => Ok(()),
        }
    }
}

#[cfg(test)]
#[path = "extenders_tests.rs"]
mod tests;
