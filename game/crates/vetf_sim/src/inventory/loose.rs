//! Loose rounds, no magazines (the battle royale; DESIGN_DELTAS 98; the user: "just having the bullets should be fine
//! with no packing magazines just having to reload after the amount of bullets shot in a magazine").
//!
//! - **A gun holds its own magazine**: its default one (`weapons.ron` `mag_default`), so its capacity is the gun's. It
//!   lives in the gun item ([`ItemKind::Gun`] `mag`), whatever the gun's place.
//! - **Rounds lie loose** in the grids, stacked per calibre, ammo type and tier ([`ItemKind::Rounds`]). A reload takes
//!   them from there ([`take_rounds`]): the weapon tops its magazine up from the rounds the inventory holds of the
//!   gun's calibre and the magazine's ammo ([`reserve_ammo`], [`count_rounds`]).
//! - **Loot** in such a mode never holds a magazine: a rolled magazine becomes loose rounds of its calibre, and a looted
//!   gun comes with some rounds in its magazine ([`loosen`]).
//!
//! The weapon's side is `weapon::loose_reload`; how a worn gun is seen by the weapon is `inventory::gear`.

use super::raid::{GridRef, RaidInv, mag_class};
use super::*;
use crate::rng::SplitMix;

/// Where the loose rounds a reload takes come from, in order: the pouches (empty in a loose-rounds inventory), the rig's
/// grid, the backpack, the bay, the link pocket last (what is kept on death).
const ORDER: [GridRef; 4] = [GridRef::Rig, GridRef::Bag, GridRef::Bay, GridRef::Link];

fn grid_of(inv: &RaidInv, r: GridRef) -> Option<&Grid> {
    inv.grids().into_iter().find(|(g, _)| *g == r).map(|(_, g)| g)
}

fn grid_of_mut(inv: &mut RaidInv, r: GridRef) -> Option<&mut Grid> {
    match r {
        GridRef::Rig => Some(&mut inv.rig_grid),
        GridRef::Bay => Some(&mut inv.bay),
        GridRef::Link => Some(&mut inv.link),
        GridRef::Bag => match inv.ports[super::raid::Port::Bag.index()].as_mut().map(|b| &mut b.kind) {
            Some(ItemKind::Bag { grid, .. }) => Some(grid),
            _ => None,
        },
        GridRef::Container => None,
    }
}

fn is_rounds(item: &Item, class: WeaponClass, ammo: AmmoChoice) -> bool {
    matches!(&item.kind, ItemKind::Rounds { class: c, ammo: a } if *c == class && *a == ammo)
}

/// The loose rounds of `class` and `ammo` the player carries (the pouches and every grid).
pub fn count_rounds(inv: &RaidInv, class: WeaponClass, ammo: AmmoChoice) -> u32 {
    let pouches = inv.pouches.iter().flatten();
    let grids = ORDER.iter().filter_map(|r| grid_of(inv, *r)).flat_map(|g| g.items.iter().map(|p| &p.item));
    pouches.chain(grids).filter(|i| is_rounds(i, class, ammo)).map(|i| i.count as u32).sum()
}

/// The ammo a gun of `class` reloads with: `prefer` (the ammo in its magazine) while the player carries any of it,
/// else the first loose rounds of its calibre the gun can load (`loads`), in [`ORDER`]. None: no rounds for it.
pub fn reserve_ammo(
    inv: &RaidInv,
    class: WeaponClass,
    prefer: Option<AmmoChoice>,
    loads: impl Fn(AmmoChoice) -> bool,
) -> Option<AmmoChoice> {
    if let Some(p) = prefer.filter(|p| count_rounds(inv, class, *p) > 0) {
        return Some(p);
    }
    let pouches = inv.pouches.iter().flatten();
    let grids = ORDER.iter().filter_map(|r| grid_of(inv, *r)).flat_map(|g| g.items.iter().map(|p| &p.item));
    pouches.chain(grids).find_map(|i| match &i.kind {
        ItemKind::Rounds { class: c, ammo } if *c == class && i.count > 0 && loads(*ammo) => Some(*ammo),
        _ => None,
    })
}

/// Take `n` loose rounds of `class` and `ammo` from the player (a reload): the smallest stacks first in each place, the
/// places in [`ORDER`] (the pouches first). Returns how many were taken (fewer when they ran out).
pub fn take_rounds(inv: &mut RaidInv, class: WeaponClass, ammo: AmmoChoice, n: u32) -> u32 {
    let mut left = n;
    for s in inv.pouches.iter_mut() {
        if left == 0 {
            break;
        }
        if let Some(item) = s.as_mut().filter(|i| is_rounds(i, class, ammo)) {
            let t = left.min(item.count as u32);
            item.count -= t as u16;
            left -= t;
            if item.count == 0 {
                *s = None;
            }
        }
    }
    for r in ORDER {
        if left == 0 {
            break;
        }
        let Some(g) = grid_of_mut(inv, r) else { continue };
        let mut stacks: Vec<(u16, Uid)> =
            g.items.iter().filter(|p| is_rounds(&p.item, class, ammo)).map(|p| (p.item.count, p.item.uid)).collect();
        stacks.sort();
        for (_, uid) in stacks {
            if left == 0 {
                break;
            }
            let Some(p) = g.find_mut(uid) else { continue };
            let t = left.min(p.item.count as u32);
            p.item.count -= t as u16;
            left -= t;
            if p.item.count == 0 {
                g.take(uid);
            }
        }
    }
    let taken = n - left;
    if taken > 0 {
        inv.rev = inv.rev.wrapping_add(1);
    }
    taken
}

/// A gun's own magazine with loose rounds: its default magazine part.
pub fn own_mag_part(data: &GameData, weapon: &str) -> Option<String> {
    data.weapon(weapon).map(|w| w.mag_default.clone())
}

/// Make an item of a loot roll fit a mode without magazines: a magazine becomes loose rounds of its calibre (its rounds,
/// at least one), a gun with no magazine gets its own magazine with `fill` (min, max: shares of its capacity, rolled
/// with `rng`) of standard rounds in it. Anything else, and a gun that already holds a magazine, stays as it is (so it
/// never changes an item twice).
pub fn loosen(item: &mut Item, data: &GameData, fill: (f32, f32), rng: &mut SplitMix) {
    match &mut item.kind {
        ItemKind::Mag(m) => {
            let Some(class) = mag_class(data, &m.part) else { return };
            let count = m.rounds.max(1);
            item.kind = ItemKind::Rounds { class, ammo: m.ammo };
            item.count = count.min(data.inventory.rounds_stack.get(&class).copied().unwrap_or(count).max(1));
        }
        ItemKind::Gun { weapon, mag, .. } if mag.is_none() => {
            let Some(part) = own_mag_part(data, weapon) else { return };
            let mut m = full_mag(data, &part, AmmoChoice::STANDARD);
            let (lo, hi) = (fill.0.clamp(0.0, 1.0), fill.1.clamp(0.0, 1.0));
            let frac = lo + (hi.max(lo) - lo) * rng.next_f32();
            m.rounds = (m.rounds as f32 * frac).round().clamp(0.0, m.rounds as f32) as u16;
            *mag = Some(m);
        }
        _ => {}
    }
}

/// [`loosen`] every item of a roll (or a grid), each with its own roll keyed by the match `seed` and its id.
pub fn loosen_all<'a>(items: impl IntoIterator<Item = &'a mut Item>, data: &GameData, fill: (f32, f32), seed: u64) {
    for item in items {
        let mut rng = SplitMix::from_parts(&[seed, item.uid, 0x004c_4f4f_5345]);
        loosen(item, data, fill, &mut rng);
    }
}

#[cfg(test)]
#[path = "loose_tests.rs"]
mod tests;
