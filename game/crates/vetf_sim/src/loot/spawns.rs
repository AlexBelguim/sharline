//! A map's loot spawn points, rolled once per match (DIRECTION_LOG 53; design/systems/LOOT_SPAWNS.md): which spots
//! are there and what stands on each. Engine-free and from the match seed and the ids alone, so a seed always lays the
//! same map.
//!
//! 1. **Groups** ([`LootGroup`]): each picks a count from `min..=max` (capped at its members in play), then that many of
//!    its spots, weighted by their `spawn_chance`, without repeats. A picked spot is there; the others are not.
//! 2. **Any other spot** is there at its `spawn_chance`, rolled as the loot spots always were.
//! 3. **What stands there**: one of its `choices` by weight (`"none"`: nothing; a group's picked spot never rolls
//!    `"none"`), or its `loot_table` without choices.
//!
//! The result is each spot that is there with its box type (or table) in `loot_table` and its chance spent, ready for
//! [`crate::inventory::world::plan_spot`].
//!
//! With the **loot scanner** ([`roll_standing`], DIRECTION_LOG 89) every container stands every match and the same rolls
//! say only whether it is in play. What it is comes from a roll of its own, so its looks give nothing away.

use crate::build_mode::{LootGroup, LootSpot};
use crate::inventory::world::spot_in_play;
use crate::loot::LootFile;
use crate::rng::SplitMix;

/// The choice that leaves a spot empty.
pub const NONE: &str = "none";

/// A uniform number in 0..1 (53 bits).
fn unit(rng: &mut SplitMix) -> f64 {
    (rng.next_u64() >> 11) as f64 / (1u64 << 53) as f64
}

/// A pick among `(item, weight)` by weight (none when every weight is 0 or less).
fn weighted<T: Clone>(items: &[(T, f64)], rng: &mut SplitMix) -> Option<T> {
    let total: f64 = items.iter().map(|(_, w)| w.max(0.0)).sum();
    if total <= 0.0 {
        return None;
    }
    let mut pick = unit(rng) * total;
    for (t, w) in items {
        let w = w.max(0.0);
        if pick < w {
            return Some(t.clone());
        }
        pick -= w;
    }
    items.iter().rev().find(|(_, w)| *w > 0.0).map(|(t, _)| t.clone())
}

/// Which of `group`'s members (indices into them, `weights` their `spawn_chance`) are there this match.
pub fn pick_group(group: &LootGroup, weights: &[f64], seed: u64) -> Vec<usize> {
    let mut rng = LootFile::spot_rng(seed ^ 0x6A0C_0057, &group.id);
    let span = group.max.saturating_sub(group.min) as u64 + 1;
    let n = (group.min as u64 + rng.next_u64() % span) as usize;
    let mut left: Vec<(usize, f64)> = weights.iter().copied().enumerate().collect();
    let mut out = Vec::new();
    while out.len() < n {
        let Some(i) = weighted(&left, &mut rng) else { break };
        out.push(i);
        left.retain(|(k, _)| *k != i);
    }
    out.sort_unstable();
    out
}

/// What stands on `spot` this match: a choice by weight (`picked`: a group chose it, so never `"none"`), or its
/// `loot_table`. None: nothing.
pub fn pick_choice(spot: &LootSpot, picked: bool, seed: u64) -> Option<String> {
    if spot.choices.is_empty() {
        return (!spot.loot_table.is_empty()).then(|| spot.loot_table.clone());
    }
    let mut rng = LootFile::spot_rng(seed ^ 0xC401_CE00, &spot.id);
    let options: Vec<(String, f64)> =
        spot.choices.iter().filter(|(k, _)| !(picked && k.as_str() == NONE)).map(|(k, w)| (k.clone(), *w)).collect();
    weighted(&options, &mut rng).filter(|k| k != NONE)
}

/// The spots in play (`modes`) that are there this match, each with what stands on it in `loot_table`, its choices
/// spent and its `spawn_chance` 1 (see the module's notes).
pub fn roll_spots(spots: &[LootSpot], groups: &[LootGroup], modes: &[&str], seed: u64) -> Vec<LootSpot> {
    there(spots, groups, modes, seed)
        .into_iter()
        .filter_map(|(s, picked)| Some(standing(s, pick_choice(s, picked, seed)?)))
        .collect()
}

/// `spot` as laid: `what` stands on it, its choices and its chance spent.
fn standing(spot: &LootSpot, what: String) -> LootSpot {
    LootSpot { loot_table: what, spawn_chance: 1.0, choices: Default::default(), ..spot.clone() }
}

/// The spots for a match with the loot scanner: every container spot stands, with whether it is in play this match (the
/// same odds as [`roll_spots`]); loose loot is there only when it is in play. `is_container` says it of a spot as laid
/// (its pick in `loot_table`).
pub fn roll_standing(
    spots: &[LootSpot],
    groups: &[LootGroup],
    modes: &[&str],
    seed: u64,
    is_container: impl Fn(&LootSpot) -> bool,
) -> Vec<(LootSpot, bool)> {
    let live: Vec<&str> = there(spots, groups, modes, seed)
        .into_iter()
        .filter(|(s, picked)| pick_choice(s, *picked, seed).is_some())
        .map(|(s, _)| s.id.as_str())
        .collect();
    spots
        .iter()
        .filter(|s| spot_in_play(s, modes))
        .filter_map(|s| {
            let laid = standing(s, pick_choice(s, true, seed ^ 0x5CA7_7E12_0D0D)?);
            let in_play = live.contains(&s.id.as_str());
            (in_play || is_container(&laid)).then_some((laid, in_play))
        })
        .collect()
}

/// The spots that are there this match, in the file's order, and whether a group picked each.
fn there<'a>(spots: &'a [LootSpot], groups: &[LootGroup], modes: &[&str], seed: u64) -> Vec<(&'a LootSpot, bool)> {
    let in_play: Vec<&LootSpot> = spots.iter().filter(|s| spot_in_play(s, modes)).collect();
    let grouped = |s: &LootSpot| s.group.as_ref().is_some_and(|g| groups.iter().any(|x| &x.id == g));
    let mut there: Vec<(&LootSpot, bool)> = Vec::new();
    for g in groups {
        let members: Vec<&LootSpot> = in_play.iter().copied().filter(|s| s.group.as_ref() == Some(&g.id)).collect();
        let weights: Vec<f64> = members.iter().map(|s| s.spawn_chance).collect();
        there.extend(pick_group(g, &weights, seed).into_iter().map(|i| (members[i], true)));
    }
    for s in in_play.iter().copied().filter(|s| !grouped(s)) {
        // the same roll as an old spot's (crate::inventory::world::plan_spot)
        let mut chance = LootFile::spot_rng(seed ^ 0xC4A2CE, &s.id);
        if s.spawn_chance >= 1.0 || (chance.next_f32() as f64) < s.spawn_chance {
            there.push((s, false));
        }
    }
    // in the file's order, so the laying is stable
    there.sort_by_key(|(s, _)| spots.iter().position(|x| std::ptr::eq(x, *s)));
    there
}

#[cfg(test)]
#[path = "spawns_tests.rs"]
mod tests;
