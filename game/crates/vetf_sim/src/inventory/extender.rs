//! MAG EXTENDERS: the battle royale's magazine-size upgrade (DIRECTION_LOG 53; design/systems/BR_MAG_UPGRADE.md).
//!
//! - **A part on a gun.** An extender is an `attachments.ron` part with `extender` (a share of a magazine) and no `fits`:
//!   no loadout offers it, and `WeaponLoadout::resolve` never sees it. In a loose-rounds inventory (the battle royale,
//!   [`RaidInv::loose_rounds`]) it is fitted onto a gun like any part ([`super::InvOp::Fit`]), one per gun, and stays in
//!   the gun's `parts` wherever the gun goes.
//! - **Capacity** ([`own_capacity`]): the gun's own magazine holds its default magazine's capacity plus the extender's
//!   share of it, rounded to whole rounds and at least one ([`bonus_rounds`]). The weapon reads it through
//!   `inventory::gear` (its `mag_capacity`), so a reload fills to it and the mag check estimates against it.
//! - **Swapping or taking one off** ([`swap`]): the rounds past the new capacity come out of the gun as loose rounds of
//!   its calibre and the magazine's ammo; nothing is lost or made.
//! - **Which guns** ([`takes`]): every gun but those with heat (the Lanternfish) and `attachments.ron`
//!   `extender_never`.
//! - **No exact counts**: nothing here is ever shown as a number (DIRECTION_LOG 18).

use super::*;
use crate::data::{AttachmentSpec, WeaponSpec};

/// Rounds an extender of `share` adds to a magazine of `base` rounds: the share of it, rounded to whole rounds, at least
/// one (none for no share or no magazine).
pub fn bonus_rounds(base: u16, share: f32) -> u16 {
    if base == 0 || !(share.is_finite() && share > 0.0) {
        return 0;
    }
    let n = (base as f32 * share).round().max(1.0) as u32;
    n.min((u16::MAX - base) as u32) as u16
}

/// Part `id` as an extender (None: no part, or not an extender).
pub fn spec<'a>(data: &'a GameData, id: &str) -> Option<&'a AttachmentSpec> {
    data.attachment(id).filter(|a| a.extender.is_some())
}

/// Part `id` is an extender.
pub fn is_extender(data: &GameData, id: &str) -> bool {
    spec(data, id).is_some()
}

/// The extender among a gun's parts (the first; a gun holds one).
pub fn fitted<'a>(data: &'a GameData, parts: &[String]) -> Option<&'a AttachmentSpec> {
    parts.iter().find_map(|p| spec(data, p))
}

/// Gun `weapon` takes an extender: it has no heat and `attachments.ron` `extender_never` does not list it.
pub fn takes(data: &GameData, weapon: &str) -> bool {
    data.weapon(weapon).is_some_and(|w| w.heat.is_none() && !data.attachments.extender_never.contains(&w.id))
}

/// The capacity of a gun's default magazine (its own magazine with loose rounds).
pub fn base_capacity(data: &GameData, w: &WeaponSpec) -> u16 {
    data.attachment(&w.mag_default).and_then(|a| a.capacity).unwrap_or(0)
}

/// The rounds the extender among `parts` adds to gun `w` (0: none, or a gun that takes none).
pub fn extra_rounds(data: &GameData, w: &WeaponSpec, parts: &[String]) -> u16 {
    if !takes(data, &w.id) {
        return 0;
    }
    fitted(data, parts).and_then(|a| a.extender).map_or(0, |s| bonus_rounds(base_capacity(data, w), s))
}

/// What gun `weapon`'s own magazine holds with these parts: its default magazine's capacity plus its extender's rounds.
pub fn own_capacity(data: &GameData, weapon: &str, parts: &[String]) -> u16 {
    data.weapon(weapon).map_or(0, |w| base_capacity(data, w) + extra_rounds(data, w, parts))
}

/// What a [`swap`] did: the extender the gun had (its part id), and the rounds that no longer fit (loose rounds, uid 0:
/// the caller gives them ids), in stacks no bigger than `inventory.ron` `rounds_stack`.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Swap {
    pub old: Option<String>,
    pub spill: Vec<Item>,
}

/// Put extender `new` on gun item `gun` (None: take its extender off). The gun's magazine keeps what fits its new
/// capacity; the rest comes back as loose rounds of its calibre and ammo ([`Swap::spill`]). None (and nothing changed):
/// `gun` is no gun, `new` is no extender, or the gun takes none.
pub fn swap(data: &GameData, gun: &mut Item, new: Option<&str>) -> Option<Swap> {
    let ItemKind::Gun { weapon, parts, mag } = &mut gun.kind else { return None };
    let w = data.weapon(weapon)?;
    if new.is_some_and(|id| !is_extender(data, id)) || (new.is_some() && !takes(data, weapon)) {
        return None;
    }
    let mut out = Swap::default();
    if let Some(i) = parts.iter().position(|p| is_extender(data, p)) {
        out.old = Some(parts.remove(i));
    }
    if let Some(id) = new {
        parts.push(id.to_string());
    }
    let cap = base_capacity(data, w) + extra_rounds(data, w, parts);
    if let Some(m) = mag.as_mut()
        && m.rounds > cap
    {
        let mut left = m.rounds - cap;
        m.rounds = cap;
        let stack = data.inventory.rounds_stack.get(&w.cls).copied().unwrap_or(left).max(1);
        while left > 0 {
            let n = left.min(stack);
            out.spill.push(Item { uid: 0, kind: ItemKind::Rounds { class: w.cls, ammo: m.ammo }, count: n });
            left -= n;
        }
    }
    Some(out)
}

#[cfg(test)]
#[path = "extender_tests.rs"]
mod tests;
