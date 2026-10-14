//! A raid inventory as the gear the simulation uses (DIRECTION_LOG 40; design/systems/INVENTORY.md sections 4 and 15).
//!
//! - **The life's loadout** ([`loadout_of`]): the guns in the gun ports (each on its parts, its magazines the pouch
//!   magazines that fit it), the halo from the socketed cores, the healing kit from the MED sockets (heal-ring order),
//!   the throwables from the THROW sockets. The HUD, the weapon and the host keep reading `Loadout` as before.
//! - **Magazine pouches are the reload wheel's slots** ([`gun_view`]): a gun's magazine slot `k` is pouch `k`. A pouch
//!   holding a magazine that fits the gun (and is not loaded in another gun) is a slot with that magazine's ammo and
//!   rounds; any other pouch is an empty slot. The slot the gun's magazine is in is its loaded one; a gun with no
//!   magazine has an empty slot loaded (an extra empty slot when every pouch holds a magazine for it).
//! - **The rounds come back** ([`read_rounds`]): after the weapon fires and reloads, its rounds per slot and its loaded
//!   slot are written into the magazine items (the mag check reads them as an estimate: no exact count anywhere).
//! - With no gun in the PRIMARY port, the first gun worn (PRIMARY 2, then the SIDEARM) is the loadout's PRIMARY: the
//!   simulation always has one. With no gun at all, the frame's PRIMARY with no rounds ([`GearMap::armed`] false).

use super::raid::{Port, RaidInv};
use super::*;
use crate::data::{AmmoChoice, WeaponSpec};
use crate::items::KitSlot;
use crate::player::Loadout;
use crate::throwable::ThrowKit;
use crate::weapon::{MAX_MAGS, WeaponLoadout, WeaponSlot};

/// A worn gun as the weapon sees it: its loadout (magazine slots = pouches), the rounds in each slot and the loaded
/// slot.
#[derive(Debug, Clone, PartialEq)]
pub struct GunView {
    pub loadout: WeaponLoadout,
    pub rounds: Vec<u16>,
    pub loaded: u8,
    /// Per slot: the pouch whose magazine it is (None: an empty slot).
    pub pouch: Vec<Option<u8>>,
    /// Per slot: that magazine item (the rounds go back only into the same magazine, wherever a move took it since).
    pub uids: Vec<Option<Uid>>,
}

/// Which weapon slot of the loadout each gun port is (a SIDEARM worn with no PRIMARY is the loadout's PRIMARY), and
/// where each heal-ring slot's stack is.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct GearMap {
    pub slot_of: [Option<WeaponSlot>; 3],
    /// Heal-ring slot `i` is MED socket `kit_socket[i]`.
    pub kit_socket: Vec<u8>,
    /// Any gun is worn.
    pub armed: bool,
}

impl GearMap {
    /// The gun port a weapon slot of the loadout is.
    pub fn port_of(&self, slot: WeaponSlot) -> Option<Port> {
        Port::GUNS.into_iter().zip(self.slot_of).find(|(_, s)| *s == Some(slot)).map(|(p, _)| p)
    }
}

/// The magazine part a gun's view takes its capacity from: the loaded magazine's, else the first fitting one's, else
/// the gun's default.
fn view_mag_part(inv: &RaidInv, data: &GameData, spec: &WeaponSpec, pouch: &[Option<u8>], loaded: u8) -> String {
    let mag_of = |k: u8| match inv.pouches.get(k as usize).and_then(Option::as_ref).map(|i| &i.kind) {
        Some(ItemKind::Mag(m)) => Some(m.part.clone()),
        _ => None,
    };
    pouch
        .get(loaded as usize)
        .copied()
        .flatten()
        .and_then(mag_of)
        .or_else(|| pouch.iter().flatten().find_map(|k| mag_of(*k)))
        .filter(|p| data.attachment(p).is_some())
        .unwrap_or_else(|| spec.mag_default.clone())
}

/// The gun in port `port` as the weapon sees it (None: no gun there).
pub fn gun_view(inv: &RaidInv, port: Port, data: &GameData) -> Option<GunView> {
    let Some(ItemKind::Gun { weapon, parts, .. }) = inv.port(port).map(|i| &i.kind) else { return None };
    let spec = data.weapon(weapon)?;
    let g = Port::GUNS.iter().position(|p| *p == port)?;
    let n = inv.pouches.len().min(MAX_MAGS);
    let mut ammo = Vec::with_capacity(n + 1);
    let mut rounds = Vec::with_capacity(n + 1);
    let mut pouch = Vec::with_capacity(n + 1);
    let mut uids = Vec::with_capacity(n + 1);
    for k in 0..n {
        let real = match inv.pouches[k].as_ref().map(|i| &i.kind) {
            Some(ItemKind::Mag(m))
                if data.attachment(&m.part).is_some_and(|a| a.fits.contains(weapon))
                    && inv.loaded_in(k as u8).is_none_or(|p| p == port) =>
            {
                Some((data.ammo_for(spec, m.ammo).map_or(AmmoChoice::STANDARD, |_| m.ammo), m.rounds))
            }
            _ => None,
        };
        match real {
            Some((a, r)) => {
                ammo.push(a);
                rounds.push(r);
                pouch.push(Some(k as u8));
                uids.push(inv.pouches[k].as_ref().map(|i| i.uid));
            }
            None => {
                ammo.push(AmmoChoice::STANDARD);
                rounds.push(0);
                pouch.push(None);
                uids.push(None);
            }
        }
    }
    let loaded = match inv.loaded[g].filter(|k| pouch.get(*k as usize).is_some_and(Option::is_some)) {
        Some(k) => k,
        None => match pouch.iter().position(Option::is_none) {
            Some(k) => k as u8,
            None => {
                // Every pouch holds one of its magazines and none is in it: an extra empty slot is the gun's.
                ammo.push(AmmoChoice::STANDARD);
                rounds.push(0);
                pouch.push(None);
                uids.push(None);
                (pouch.len() - 1) as u8
            }
        },
    };
    let mut attachments = parts.clone();
    attachments.push(view_mag_part(inv, data, spec, &pouch, loaded));
    let ammo: Vec<AmmoChoice> = ammo.into_iter().take(MAX_MAGS).collect();
    let loadout = WeaponLoadout::resolve(data, weapon, &ammo, &attachments)?;
    rounds.truncate(loadout.mags.len());
    pouch.truncate(loadout.mags.len());
    uids.truncate(loadout.mags.len());
    let loaded = loaded.min(loadout.mags.len().saturating_sub(1) as u8);
    Some(GunView { loadout, rounds, loaded, pouch, uids })
}

/// The life's loadout the inventory makes, from `base` (the frame and what the inventory does not hold: the knives).
pub fn loadout_of(inv: &RaidInv, base: &Loadout, data: &GameData) -> (Loadout, GearMap) {
    let mut map = GearMap::default();
    let views: Vec<(Port, GunView)> =
        Port::GUNS.into_iter().filter_map(|p| gun_view(inv, p, data).map(|v| (p, v))).collect();
    let mut l = base.clone();
    let primary = views.iter().find(|(p, _)| *p == Port::Primary).or_else(|| views.first());
    match primary {
        Some((p, v)) => {
            l.weapon = v.loadout.clone();
            map.slot_of[Port::GUNS.iter().position(|x| x == p).unwrap_or(0)] = Some(WeaponSlot::Primary);
            map.armed = true;
        }
        None => {
            // No gun: the frame's PRIMARY with one empty magazine (it never fires).
            l.weapon = WeaponLoadout::resolve(data, &l.weapon.spec(data).id, &[AmmoChoice::STANDARD], &[])
                .unwrap_or_else(|| l.weapon.clone());
        }
    }
    let promoted = primary.map(|(p, _)| *p);
    l.primary2 = None;
    l.sidearm = None;
    for (p, v) in &views {
        if Some(*p) == promoted {
            continue;
        }
        let slot = match p {
            Port::Primary2 => WeaponSlot::Primary2,
            Port::Sidearm => WeaponSlot::Sidearm,
            _ => continue,
        };
        match slot {
            WeaponSlot::Primary2 => l.primary2 = Some(v.loadout.clone()),
            _ => l.sidearm = Some(v.loadout.clone()),
        }
        map.slot_of[Port::GUNS.iter().position(|x| x == p).unwrap_or(0)] = Some(slot);
    }
    // The halo: the socketed cores.
    let armor = data.armor.resolve(&inv.cores);
    l.halo = crate::combat::HaloSpec::from_armor(&armor);
    l.weight = armor.weight_class;
    l.armor_id = armor.id.clone();
    // The heal ring: the MED sockets in order.
    l.kit.clear();
    for (k, s) in inv.med.iter().enumerate() {
        if let Some(Item { kind: ItemKind::Heal(id), count, .. }) = s
            && let Some(i) = data.items.index(id)
        {
            l.kit.push(KitSlot { item: i as u8, count: (*count).min(255) as u8 });
            map.kit_socket.push(k as u8);
        }
    }
    // The throwable wheel: the THROW sockets (the knives stay the KNIFE's).
    l.throws = throws_of(inv, base.throws.knife);
    (l, map)
}

/// The throwables the THROW sockets hold, plus `knives`.
pub fn throws_of(inv: &RaidInv, knives: u8) -> ThrowKit {
    let mut t = ThrowKit { knife: knives, ..Default::default() };
    for s in inv.throws.iter().flatten() {
        if let ItemKind::Throw(k) = s.kind {
            let n = s.count.min(255) as u8;
            match k {
                crate::throwable::ThrowKind::Smoke => t.smoke = t.smoke.saturating_add(n),
                crate::throwable::ThrowKind::Molotov => t.molotov = t.molotov.saturating_add(n),
                crate::throwable::ThrowKind::Grenade => t.grenade = t.grenade.saturating_add(n),
                crate::throwable::ThrowKind::Knife => t.knife = t.knife.saturating_add(n),
                crate::throwable::ThrowKind::Emp => t.emp = t.emp.saturating_add(n),
                crate::throwable::ThrowKind::Gas => t.gas = t.gas.saturating_add(n),
            }
        }
    }
    t
}

/// Write a gun's rounds per slot and its loaded slot back into the magazine items (`view`: the gun's view the weapon
/// ran with). Only into the same magazines: one a move took out of its pouch since keeps what it had. Returns whether
/// anything changed.
pub fn read_rounds(inv: &mut RaidInv, port: Port, view: &GunView, rounds: &[u16], loaded: u8) -> bool {
    let Some(g) = Port::GUNS.iter().position(|p| *p == port) else { return false };
    let same = |inv: &RaidInv, slot: usize, k: u8| {
        let now = inv.pouches.get(k as usize).and_then(Option::as_ref).map(|i| i.uid);
        now.is_some() && now == view.uids.get(slot).copied().flatten()
    };
    let mut changed = false;
    for (slot, pouch) in view.pouch.iter().enumerate() {
        let (Some(k), Some(r)) = (pouch, rounds.get(slot)) else { continue };
        if !same(inv, slot, *k) {
            continue;
        }
        if let Some(Item { kind: ItemKind::Mag(m), .. }) = inv.pouches.get_mut(*k as usize).and_then(Option::as_mut)
            && m.rounds != *r
        {
            m.rounds = *r;
            changed = true;
        }
    }
    let now = view.pouch.get(loaded as usize).copied().flatten();
    let moved = now.is_some_and(|k| !same(inv, loaded as usize, k));
    if inv.loaded[g] != now && !moved {
        inv.loaded[g] = now;
        changed = true;
    }
    if changed {
        inv.rev = inv.rev.wrapping_add(1);
    }
    changed
}

/// Take `n` of the healing item in heal-ring slot `slot` (used): from its MED socket's stack (`map`).
pub fn use_heal(inv: &mut RaidInv, map: &GearMap, slot: u8, n: u16) -> bool {
    let Some(k) = map.kit_socket.get(slot as usize) else { return false };
    let Some(s) = inv.med.get_mut(*k as usize) else { return false };
    let Some(item) = s.as_mut() else { return false };
    item.count = item.count.saturating_sub(n);
    if item.count == 0 {
        *s = None;
    }
    inv.rev = inv.rev.wrapping_add(1);
    true
}

/// Take `n` throwables of `kind` (thrown) from the THROW sockets.
pub fn use_throw(inv: &mut RaidInv, kind: crate::throwable::ThrowKind, n: u16) -> bool {
    let mut left = n;
    for s in inv.throws.iter_mut() {
        if left == 0 {
            break;
        }
        if let Some(item) = s.as_mut()
            && item.kind == ItemKind::Throw(kind)
        {
            let take = left.min(item.count);
            item.count -= take;
            left -= take;
            if item.count == 0 {
                *s = None;
            }
        }
    }
    if left < n {
        inv.rev = inv.rev.wrapping_add(1);
    }
    left < n
}

#[cfg(test)]
#[path = "gear_tests.rs"]
mod tests;
