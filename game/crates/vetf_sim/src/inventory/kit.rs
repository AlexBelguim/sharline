//! A player's own gear in a raid (design/systems/INVENTORY.md section 10): the robot packed out of the stash. The host
//! checks it when the raid starts ([`checked`]), and hands back what comes home ([`home`]).

use super::raid::{Rules, mag_capacity};
use super::*;

/// Whether `inv` is a kit of the player's own: something is on it. (What is in the link pocket alone is none: they go in
/// with the free kit, and it stays in the stash.)
pub fn packed(inv: &RaidInv) -> bool {
    inv.items().iter().any(|(p, _)| !matches!(p, Place::Cell { grid: GridRef::Link, .. }))
}

/// Whether `item` is something this game has, as it could be: a stack no bigger than a stack, a gun with parts that go
/// on it, a magazine no fuller than full.
pub fn real(item: &Item, data: &GameData) -> bool {
    let inv = &data.inventory;
    let ammo = |c: WeaponClass, a: AmmoChoice| data.ammo.resolve(c, a).is_some();
    let mag = |m: &MagState| {
        data.attachment(&m.part).is_some_and(|a| a.cat == AttachmentCategory::Mag)
            && m.rounds <= mag_capacity(data, &m.part)
            && raid::mag_class(data, &m.part).is_some_and(|c| ammo(c, m.ammo))
    };
    let known = match &item.kind {
        ItemKind::Gun { weapon, parts, mag: m } => {
            let cat = |p: &String| data.attachment(p).filter(|a| a.fits.contains(weapon)).map(|a| a.cat);
            data.offered_weapon(weapon).is_some()
                && parts.iter().enumerate().all(|(i, p)| {
                    cat(p)
                        .is_some_and(|c| c != AttachmentCategory::Mag && !parts[..i].iter().any(|o| cat(o) == Some(c)))
                })
                && m.as_ref().is_none_or(|m| mag(m) && fits_gun(&m.part, weapon, data))
        }
        ItemKind::Part(p) => data.attachment(p).is_some_and(|a| a.cat != AttachmentCategory::Mag),
        ItemKind::Mag(m) => mag(m),
        ItemKind::Rounds { class, ammo: a } => ammo(*class, *a),
        ItemKind::Heal(h) => data.items.index(h).is_some(),
        ItemKind::Throw(_) => true,
        ItemKind::Tank(g) => (1..=crate::shield::GRADES).contains(g),
        ItemKind::Rig(r) => inv.rig(r).is_some(),
        ItemKind::Bag { id, grid } => inv.bag(id).is_some_and(|b| b.grid == (grid.w, grid.h)),
        ItemKind::Key(k) => data.loot.keys.iter().any(|x| x.id == *k),
        ItemKind::Material(m) => inv.material(m).is_some(),
    };
    known && (1..=item.stack_max(inv).max(1)).contains(&item.count)
}

fn fits_gun(part: &str, weapon: &str, data: &GameData) -> bool {
    data.attachment(part).is_some_and(|a| a.fits.iter().any(|w| w == weapon))
}

/// `kit` as a raid takes it: every item real, in a place that holds it, by the same rules as a move, with ids of the
/// host's own. None: it is not one the rules allow, whole.
pub fn checked(kit: &RaidInv, rules: &Rules, uids: &mut UidGen) -> Option<RaidInv> {
    let (inv, data) = (rules.inv(), rules.data);
    if kit.loose_rounds || rules.loose || !inv.link_levels.iter().any(|l| l.pocket == (kit.link.w, kit.link.h)) {
        return None;
    }
    let mut out = RaidInv::new(inv, (kit.link.w, kit.link.h));
    // What gives room first: the upgrade, then the backpack (its contents after it).
    let mut items = kit.items();
    items.sort_by_key(|(p, _)| match p {
        Place::Port(Port::Rig) => 0,
        Place::Port(_) => 1,
        _ => 2,
    });
    for (place, item) in items {
        if !real(item, data) {
            return None;
        }
        let mut item = Item { uid: uids.fresh(), ..item.clone() };
        match (&place, &mut item.kind) {
            (Place::Port(Port::Bag), ItemKind::Bag { grid, .. }) => grid.items.clear(),
            // a gun in hand has its magazine in a pocket
            (Place::Port(_), ItemKind::Gun { mag: Some(_), .. }) => return None,
            _ => {}
        }
        if !out.lay(item, place, rules, uids) {
            return None;
        }
    }
    for (g, port) in Port::GUNS.into_iter().enumerate() {
        let Some(k) = kit.loaded[g] else { continue };
        let Some(ItemKind::Gun { weapon, .. }) = out.port(port).map(|i| &i.kind) else { return None };
        let Some(Some(Item { kind: ItemKind::Mag(m), .. })) = out.pouches.get(k as usize) else { return None };
        if !fits_gun(&m.part, weapon, data) || out.loaded.contains(&Some(k)) {
            return None;
        }
        out.loaded[g] = Some(k);
    }
    Some(out)
}

/// The robot as it comes home: everything on it when they got `out`, else only what is in the link pocket.
pub fn home(inv: &RaidInv, out: bool, data: &GameData) -> RaidInv {
    if out {
        return inv.clone();
    }
    let size = (inv.link.w, inv.link.h);
    RaidInv { link: inv.link.clone(), ..RaidInv::new(&data.inventory, size) }
}

/// Every gun on the robot without a magazine takes the first one in the pouches that fits it (packing between raids:
/// nobody means to walk in with an empty gun).
pub fn load_up(kit: &mut RaidInv, rules: &Rules, uids: &mut UidGen) {
    for (g, port) in Port::GUNS.into_iter().enumerate() {
        let Some(ItemKind::Gun { weapon, mag: None, .. }) = kit.port(port).map(|i| i.kind.clone()) else { continue };
        let gun = kit.port(port).map_or(0, |i| i.uid);
        if kit.loaded[g].is_some() {
            continue;
        }
        let fits =
            |i: &&Item| matches!(&i.kind, ItemKind::Mag(m) if m.rounds > 0 && fits_gun(&m.part, &weapon, rules.data));
        let free = (0..kit.pouches.len()).filter(|k| kit.loaded_in(*k as u8).is_none());
        let mag = free.filter_map(|k| kit.pouches[k].as_ref()).find(fits).map(|i| i.uid);
        if let Some(part) = mag {
            let _ = kit.apply(InvOp::Fit { part, gun }, rules, uids, None);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rules(d: &GameData) -> Rules<'_> {
        Rules { data: d, frame: d.frame("android"), primary2: true, sidearm: true, loose: false }
    }

    /// The free loadout as a kit, with an upgrade, a backpack and a few things in every kind of place.
    fn kit(d: &GameData) -> RaidInv {
        let (r, mut u) = (rules(d), UidGen::default());
        let l = crate::player::Loadout::default_for(d, crate::data::Mode::Range);
        let mut inv = RaidInv::from_loadout(&l, &r, &mut u, (1, 2));
        if inv.port(Port::Bag).is_none() {
            let b = d.inventory.bag("bag_daypack").unwrap();
            let kind = ItemKind::Bag { id: b.id.clone(), grid: Grid::new(b.grid.0, b.grid.1) };
            inv.stow(Item::new(u.fresh(), kind), &r, &mut u).unwrap();
        }
        let gauze = |u: &mut UidGen, count| Item { uid: u.fresh(), kind: ItemKind::Heal("gauze".into()), count };
        let (a, b) = (gauze(&mut u, 2), gauze(&mut u, 1));
        assert!(inv.lay(a, Place::Cell { grid: GridRef::Bag, x: 1, y: 1, rotated: false }, &r, &mut u));
        assert!(inv.lay(b, Place::Cell { grid: GridRef::Link, x: 0, y: 1, rotated: false }, &r, &mut u));
        inv
    }

    fn kinds(inv: &RaidInv) -> Vec<(Place, ItemKind, u16)> {
        let kind = |i: &Item| match &i.kind {
            // (what is in it is listed on its own; in here it has its ids)
            ItemKind::Bag { id, grid } => ItemKind::Bag { id: id.clone(), grid: Grid::new(grid.w, grid.h) },
            k => k.clone(),
        };
        inv.items().into_iter().map(|(p, i)| (p, kind(i), i.count)).collect()
    }

    #[test]
    fn an_honest_kit_goes_in_as_it_was_packed() {
        let d = GameData::embedded();
        let k = kit(&d);
        let mut u = UidGen(1000);
        let got = checked(&k, &rules(&d), &mut u).expect("it is allowed");
        assert_eq!(kinds(&got), kinds(&k));
        assert_eq!(got.loaded, k.loaded);
        assert!(got.items().iter().all(|(_, i)| i.uid > 1000), "ids of the host's own");
        assert!(packed(&k));
    }

    #[test]
    fn a_kit_that_cannot_be_is_refused() {
        let d = GameData::embedded();
        let r = rules(&d);
        let bad = |f: &dyn Fn(&mut RaidInv)| {
            let mut k = kit(&d);
            f(&mut k);
            assert_eq!(checked(&k, &r, &mut UidGen(1000)), None);
        };
        // a stack too tall, a grid too big, two things in one place, an overfull magazine, a thing nobody made
        bad(&|k| k.link.items[0].item.count = 900);
        bad(&|k| k.link = Grid { w: 9, h: 9, ..k.link.clone() });
        bad(&|k| {
            let twin = Placed { item: Item::new(77, ItemKind::Tank(1)), ..k.bag_grid().unwrap().items[0].clone() };
            if let Some(Item { kind: ItemKind::Bag { grid, .. }, .. }) = &mut k.ports[Port::Bag.index()] {
                grid.items.push(twin);
            }
        });
        bad(&|k| {
            if let Some(Item { kind: ItemKind::Mag(m), .. }) = &mut k.pouches[0] {
                m.rounds = 999;
            }
        });
        bad(&|k| k.link.items[0].item.kind = ItemKind::Material("moonstone".into()));
        // more pockets than the upgrade has, and a gun loaded from an empty one
        bad(&|k| k.med.push(Some(Item::new(5, ItemKind::Heal("gauze".into())))));
        bad(&|k| k.med.extend(vec![Some(Item::new(5, ItemKind::Heal("gauze".into()))); 9]));
        bad(&|k| k.loaded = [Some(9), None, None]);
    }

    #[test]
    fn a_death_leaves_only_the_safe_pocket() {
        let d = GameData::embedded();
        let k = kit(&d);
        assert_eq!(home(&k, true, &d), k);
        let dead = home(&k, false, &d);
        assert_eq!(dead.items().len(), 1);
        assert_eq!(dead.link, k.link);
        assert!(!packed(&dead), "nothing on it but the pocket");
    }
}
