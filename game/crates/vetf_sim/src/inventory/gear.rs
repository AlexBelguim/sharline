//! A raid inventory as the gear the simulation uses (DIRECTION_LOG 40; design/systems/INVENTORY.md sections 4 and 15).
//!
//! - **The life's loadout** ([`loadout_of`]): the guns in the gun ports (each on its parts, its magazines the pouch
//!   magazines that fit it), the shield tank from the TANK port, the healing kit from the MED sockets (heal-ring order),
//!   the throwables from the THROW sockets. The HUD, the weapon and the host keep reading `Loadout` as before.
//! - **Magazine pouches are the reload wheel's slots** ([`gun_view`]): a gun's magazine slot `k` is pouch `k`. A pouch
//!   holding a magazine that fits the gun (and is not loaded in another gun) is a slot with that magazine's ammo and
//!   rounds; any other pouch is an empty slot. The slot the gun's magazine is in is its loaded one; a gun with no
//!   magazine has an empty slot loaded (an extra empty slot when every pouch holds a magazine for it).
//! - **The rounds come back** ([`read_rounds`]): after the weapon fires and reloads, its rounds per slot and its loaded
//!   slot are written into the magazine items (the mag check reads them as an estimate: no exact count anywhere).
//! - **Loose rounds** (the battle royale, [`RaidInv::loose_rounds`]; DESIGN_DELTAS 98): a gun has two slots, its own
//!   magazine (slot 0, always loaded) and the loose rounds of its calibre the player carries (slot 1). A reload tops the
//!   magazine up from them; [`read_loose`] writes the magazine back into the gun and takes the rounds the reloads used.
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
    if inv.loose_rounds {
        return loose_view(inv, port, data);
    }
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

/// A worn gun with loose rounds ([`RaidInv::loose_rounds`]): slot 0 its own magazine (its default part's capacity, plus
/// its MAG EXTENDER's rounds: [`super::extender::own_capacity`]), slot
/// 1 the loose rounds of its calibre the player carries, of the magazine's ammo while there are any (else the first
/// the gun can load: an empty magazine takes up what there is). Slot 0 is always loaded. `uids[0]` is the gun's.
fn loose_view(inv: &RaidInv, port: Port, data: &GameData) -> Option<GunView> {
    let gun = inv.port(port)?;
    let ItemKind::Gun { weapon, parts, mag } = &gun.kind else { return None };
    let spec = data.weapon(weapon)?;
    let (in_mag, mag_ammo) = mag.as_ref().map_or((0, None), |m| (m.rounds, Some(m.ammo)));
    let loads = |a: AmmoChoice| data.ammo_for(spec, a).is_some();
    let reserve = super::loose::reserve_ammo(inv, spec.cls, mag_ammo, loads);
    let loose_ammo = reserve.or(mag_ammo).unwrap_or(AmmoChoice::STANDARD);
    let own_ammo = if in_mag > 0 { mag_ammo.unwrap_or(loose_ammo) } else { loose_ammo };
    // Rounds of another ammo than the magazine's wait until it is empty.
    let loose = if in_mag > 0 && Some(loose_ammo) != mag_ammo {
        0
    } else {
        super::loose::count_rounds(inv, spec.cls, loose_ammo).min(u16::MAX as u32) as u16
    };
    let mut attachments = parts.clone();
    attachments.push(spec.mag_default.clone());
    let mut loadout = WeaponLoadout::resolve(data, weapon, &[own_ammo, loose_ammo], &attachments)?;
    loadout.loose_rounds = true;
    // A MAG EXTENDER on the gun holds more (`inventory::extender`; the resolve never sees it: it fits no loadout).
    loadout.mag_capacity = loadout.mag_capacity.saturating_add(super::extender::extra_rounds(data, spec, parts));
    let cap = loadout.mag_capacity;
    Some(GunView {
        loadout,
        rounds: vec![in_mag.min(cap), loose],
        loaded: 0,
        pouch: vec![None, None],
        uids: vec![Some(gun.uid), None],
    })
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
    let [grade, a, b] = Port::SHIELDS.map(|p| match inv.port(p).map(|i| &i.kind) {
        Some(ItemKind::Tank(g)) => *g,
        _ => 0,
    });
    // A spare works in a raid only.
    l.spares = [a, b].map(|g| data.shield.tank(if l.raid { g } else { 0 }));
    l.tank = data.shield.tank(grade);
    l.weight = data.shield.weight(grade);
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
    // What others see on their back: the BACKPACK port's bag.
    l.pack = match inv.port(Port::Bag).map(|b| &b.kind) {
        Some(ItemKind::Bag { id, .. }) => id.clone(),
        _ => crate::player::NO_PACK.to_string(),
    };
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

/// [`read_rounds`] for a gun with loose rounds: its magazine's rounds (and ammo) back into the gun item, and the loose
/// rounds its reloads used since `view` taken from the inventory (only those: rounds picked up meanwhile stay). `view`
/// then holds what the weapon has, so the next call takes only what is used after this one. Nothing when the port no
/// longer holds the same gun. Returns whether anything changed.
///
/// The magazine takes what the weapon did since `view` (fired: fewer; reloaded: more) on top of what the gun holds now,
/// within its capacity now: a MAG EXTENDER swapped for a smaller one since (`inventory::extender`) has already sent the
/// rounds past the new capacity back to loose rounds, so the weapon's older count must not put them back in. Rounds a
/// reload would put in past the capacity stay in the stacks.
pub fn read_loose(inv: &mut RaidInv, port: Port, view: &mut GunView, rounds: &[u16], data: &GameData) -> bool {
    let (Some(&in_mag), Some(&loose)) = (rounds.first(), rounds.get(1)) else { return false };
    let same_gun = inv.port(port).map(|i| i.uid) == view.uids.first().copied().flatten();
    if !same_gun {
        return false;
    }
    let ammo = view.loadout.mags.first().map_or(AmmoChoice::STANDARD, |a| a.choice);
    let loose_ammo = view.loadout.mags.get(1).map_or(ammo, |a| a.choice);
    let cls = view.loadout.spec(data).cls;
    let mut changed = false;
    let mut used = view.rounds.get(1).copied().unwrap_or(0).saturating_sub(loose);
    if let Some(Item { kind: ItemKind::Gun { weapon, parts, mag }, .. }) = inv.ports[port.index()].as_mut() {
        let had = mag.as_ref().map_or(0, |m| m.rounds) as i32;
        let since = in_mag as i32 - view.rounds.first().copied().unwrap_or(0) as i32;
        let cap = super::extender::own_capacity(data, weapon, parts) as i32;
        let want = (had + since).max(0);
        let rounds_now = want.min(cap.max(had)) as u16;
        // Rounds a reload took past the capacity: left in the stacks.
        used = used.saturating_sub((want - rounds_now as i32).max(0) as u16);
        let part = mag.as_ref().map(|m| m.part.clone()).or_else(|| super::loose::own_mag_part(data, weapon));
        let now = part.map(|part| MagState { part, ammo, rounds: rounds_now });
        if *mag != now && (rounds_now > 0 || mag.as_ref().is_some_and(|m| m.rounds > 0)) {
            *mag = now;
            changed = true;
        }
    }
    if used > 0 {
        super::loose::take_rounds(inv, cls, loose_ammo, used as u32);
        changed = true;
    }
    view.rounds = rounds.to_vec();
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
