//! What a raid brings home (design/systems/SHIP_WORKSHOP.md, build order step 1): everything found on an extract, only
//! what is in the link pocket on a death.
//!
//! A raid still starts from the free loadout, so what the player was handed ([`Tally::issued`]) does not come home:
//!
//! - **Guns, rigs and backpacks** are found when they are not one of the issued ones. A found gun keeps its parts.
//! - **Everything else** (parts, magazines, rounds, heals, throwables, shield ports, keys) comes home as what the player has
//!   over what they were issued. What they use up comes off the issued things first ([`Tally::spend`]), so a gauze used
//!   does not cost them one they found.
//! - Magazines, the rounds in them and a backpack's contents come home as items of their own.

use super::raid::mag_class;
use super::*;

/// How much of each thing an inventory has.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Tally {
    /// Guns, rigs and backpacks, by id.
    gear: Vec<Uid>,
    /// Parts, heals, throwables, shield ports and keys.
    things: Vec<(ItemKind, u32)>,
    /// Magazines by part, whatever is in them.
    mags: Vec<(String, u32)>,
    /// Rounds, loose and in magazines.
    rounds: Vec<((WeaponClass, AmmoChoice), u32)>,
}

fn add<K: PartialEq>(v: &mut Vec<(K, u32)>, k: K, n: u32) {
    if n == 0 {
        return;
    }
    match v.iter_mut().find(|(x, _)| *x == k) {
        Some((_, c)) => *c += n,
        None => v.push((k, n)),
    }
}

fn of<K: PartialEq>(v: &[(K, u32)], k: &K) -> u32 {
    v.iter().find(|(x, _)| x == k).map_or(0, |(_, n)| *n)
}

/// `a` less `b`, never below 0.
fn less<K: PartialEq + Clone>(a: &[(K, u32)], b: &[(K, u32)]) -> Vec<(K, u32)> {
    a.iter().map(|(k, n)| (k.clone(), n.saturating_sub(of(b, k)))).filter(|(_, n)| *n > 0).collect()
}

impl Tally {
    /// What `inv` holds as it is handed out: all of it is issued.
    pub fn issued(inv: &RaidInv, data: &GameData) -> Self {
        Self::count(inv, data, |_| true)
    }

    /// What `inv` holds now. The parts on guns that are not in `issued` belong to those guns: not counted.
    pub fn held(inv: &RaidInv, data: &GameData, issued: &Tally) -> Self {
        Self::count(inv, data, |uid| issued.gear.contains(&uid))
    }

    fn count(inv: &RaidInv, data: &GameData, parts_of: impl Fn(Uid) -> bool) -> Self {
        let mut t = Self::default();
        for (_, i) in inv.items() {
            match &i.kind {
                ItemKind::Gun { parts, mag, .. } => {
                    t.gear.push(i.uid);
                    if parts_of(i.uid) {
                        parts.iter().for_each(|p| add(&mut t.things, ItemKind::Part(p.clone()), 1));
                    }
                    if let Some(m) = mag {
                        t.add_mag(m, data);
                    }
                }
                ItemKind::Rig(_) | ItemKind::Bag { .. } => t.gear.push(i.uid),
                ItemKind::Mag(m) => t.add_mag(m, data),
                ItemKind::Rounds { class, ammo } => add(&mut t.rounds, (*class, *ammo), i.count as u32),
                k => add(&mut t.things, k.clone(), i.count as u32),
            }
        }
        t
    }

    fn add_mag(&mut self, m: &MagState, data: &GameData) {
        add(&mut self.mags, m.part.clone(), 1);
        if let Some(class) = mag_class(data, &m.part) {
            add(&mut self.rounds, (class, m.ammo), m.rounds as u32);
        }
    }

    /// The player used something up (shots, heals, throwables): from `before` to `after`. It comes off the issued
    /// things first. (Only for use: a thing put down is still an issued one when it is picked up again.)
    pub fn spend(&mut self, before: &Tally, after: &Tally) {
        for (k, n) in less(&before.things, &after.things) {
            if let Some((_, c)) = self.things.iter_mut().find(|(x, _)| *x == k) {
                *c = c.saturating_sub(n);
            }
        }
        for (k, n) in less(&before.rounds, &after.rounds) {
            if let Some((_, c)) = self.rounds.iter_mut().find(|(x, _)| *x == k) {
                *c = c.saturating_sub(n);
            }
        }
    }
}

/// What comes home from a raid with `inv`, handed `issued` at its start: what was found, all of it when the player got
/// `out`, else only what is in the link pocket. Stacks are full ones and a rest; the ids are the haul's own.
pub fn bring_home(inv: &RaidInv, issued: &Tally, out: bool, data: &GameData) -> Vec<Item> {
    let held = Tally::held(inv, data, issued);
    let (things, mags) = (less(&held.things, &issued.things), less(&held.mags, &issued.mags));
    let mut rounds = less(&held.rounds, &issued.rounds);
    let mut found: Vec<(ItemKind, u32)> = Vec::new();
    // What is in reach of home: all of it, or the link pocket.
    let mut stacks: Vec<(ItemKind, u32)> = Vec::new();
    let mut in_reach: Vec<(bool, MagState)> = Vec::new();
    for (place, i) in inv.items() {
        let new = !issued.gear.contains(&i.uid);
        if !out && !matches!(place, Place::Cell { grid: GridRef::Link, .. }) {
            continue;
        }
        match &i.kind {
            ItemKind::Gun { weapon, parts, mag } => {
                if new {
                    found.push((ItemKind::Gun { weapon: weapon.clone(), parts: parts.clone(), mag: None }, 1));
                } else {
                    parts.iter().for_each(|p| add(&mut stacks, ItemKind::Part(p.clone()), 1));
                }
                in_reach.extend(mag.iter().map(|m| (new, m.clone())));
            }
            ItemKind::Rig(_) if new => found.push((i.kind.clone(), 1)),
            ItemKind::Bag { id, grid } if new => {
                found.push((ItemKind::Bag { id: id.clone(), grid: Grid::new(grid.w, grid.h) }, 1));
            }
            ItemKind::Rig(_) | ItemKind::Bag { .. } => {}
            ItemKind::Mag(m) => in_reach.push((false, m.clone())),
            k => add(&mut stacks, k.clone(), i.count as u32),
        }
    }
    // The magazines, the fullest first, with found rounds in them.
    in_reach.sort_by_key(|(new, m)| std::cmp::Reverse((*new, m.rounds)));
    for (part, n) in mags {
        for (_, m) in in_reach.iter().filter(|(_, m)| m.part == part).take(n as usize) {
            let key = mag_class(data, &m.part).map(|c| (c, m.ammo));
            let left = rounds.iter_mut().find(|(k, _)| Some(*k) == key).map(|(_, n)| n);
            let fill = left.map_or(0, |left| {
                let fill = (*left).min(m.rounds as u32);
                *left -= fill;
                fill as u16
            });
            found.push((ItemKind::Mag(MagState { rounds: fill, ..m.clone() }), 1));
        }
    }
    for (kind, n) in stacks {
        let most = match &kind {
            ItemKind::Rounds { class, ammo } => of(&rounds, &(*class, *ammo)),
            k => of(&things, k),
        };
        found.push((kind, n.min(most)));
    }
    let mut uids = UidGen::default();
    let mut items = Vec::new();
    for (kind, mut left) in found {
        let max = Item::new(0, kind.clone()).stack_max(&data.inventory) as u32;
        while left > 0 {
            let n = left.min(max);
            items.push(Item { uid: uids.fresh(), kind: kind.clone(), count: n as u16 });
            left -= n;
        }
    }
    items
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::inventory::raid::Rules;

    struct T {
        d: GameData,
        uids: UidGen,
    }

    impl T {
        fn new() -> Self {
            Self { d: GameData::embedded(), uids: UidGen::default() }
        }

        fn rules(d: &GameData) -> Rules<'_> {
            Rules { data: d, frame: d.frame("standard"), primary2: true, sidearm: true, loose: false }
        }

        /// The free kit a raid starts with, on a big backpack so there is room for loot.
        fn start(&mut self) -> (RaidInv, Tally) {
            let l = crate::player::Loadout::default_for(&self.d, crate::data::Mode::Range);
            let mut inv = RaidInv::from_loadout(&l, &Self::rules(&self.d), &mut self.uids, (2, 2));
            if inv.port(Port::Bag).is_none() {
                let b = self.d.inventory.bags.iter().max_by_key(|b| b.grid.0 as u32 * b.grid.1 as u32).unwrap();
                let kind = ItemKind::Bag { id: b.id.clone(), grid: Grid::new(b.grid.0, b.grid.1) };
                inv.ports[Port::Bag.index()] = Some(Item::new(self.uids.fresh(), kind));
            }
            let t = Tally::issued(&inv, &self.d);
            (inv, t)
        }

        fn find(&mut self, inv: &mut RaidInv, kind: ItemKind, count: u16) -> Uid {
            let uid = self.uids.fresh();
            inv.stow(Item { uid, kind, count }, &Self::rules(&self.d), &mut self.uids).expect("room");
            uid
        }

        fn pocket(&mut self, inv: &mut RaidInv, kind: ItemKind, count: u16) {
            let uid = self.uids.fresh();
            let x = inv.link.items.len() as u8;
            inv.link.items.push(Placed { x, y: 0, rotated: false, item: Item { uid, kind, count } });
        }
    }

    fn total(items: &[Item], k: &ItemKind) -> u32 {
        items.iter().filter(|i| i.kind == *k).map(|i| i.count as u32).sum()
    }

    fn gauze() -> ItemKind {
        ItemKind::Heal("gauze".into())
    }

    #[test]
    fn the_free_kit_stays_behind() {
        let mut t = T::new();
        let (inv, issued) = t.start();
        assert!(!inv.items().is_empty());
        assert_eq!(bring_home(&inv, &issued, true, &t.d), []);
        assert_eq!(bring_home(&inv, &issued, false, &t.d), []);
    }

    #[test]
    fn an_extract_brings_home_what_was_found_and_a_death_only_the_pocket() {
        let mut t = T::new();
        let (mut inv, issued) = t.start();
        t.find(&mut inv, gauze(), 2);
        t.find(&mut inv, ItemKind::Heal("vial_4".into()), 1);
        t.pocket(&mut inv, ItemKind::Key("k".into()), 1);
        let out = bring_home(&inv, &issued, true, &t.d);
        assert_eq!((total(&out, &gauze()), total(&out, &ItemKind::Heal("vial_4".into()))), (2, 1));
        assert_eq!(total(&out, &ItemKind::Key("k".into())), 1);
        let dead = bring_home(&inv, &issued, false, &t.d);
        assert_eq!(dead.len(), 1);
        assert_eq!(dead[0].kind, ItemKind::Key("k".into()));
    }

    /// A better shield found and worn comes home; the issued one, put away in the backpack, does not.
    #[test]
    fn a_found_shield_that_is_worn_comes_home() {
        let mut t = T::new();
        let (mut inv, issued) = t.start();
        let old = inv.ports[Port::Tank.index()].take().expect("the default loadout has a shield");
        assert_ne!(old.kind, ItemKind::Tank(4));
        t.find(&mut inv, old.kind.clone(), 1);
        inv.ports[Port::Tank.index()] = Some(Item::new(t.uids.fresh(), ItemKind::Tank(4)));
        let out = bring_home(&inv, &issued, true, &t.d);
        assert_eq!((total(&out, &ItemKind::Tank(4)), out.len()), (1, 1), "{out:?}");
    }

    #[test]
    fn issued_things_in_the_pocket_are_not_found_ones() {
        let mut t = T::new();
        let (mut inv, _) = t.start();
        t.pocket(&mut inv, gauze(), 2);
        let issued = Tally::issued(&inv, &t.d);
        assert_eq!(bring_home(&inv, &issued, false, &t.d), []);
        // One more found anywhere: one of those in the pocket is theirs.
        t.find(&mut inv, gauze(), 1);
        assert_eq!(total(&bring_home(&inv, &issued, false, &t.d), &gauze()), 1);
    }

    #[test]
    fn a_found_gun_comes_home_with_its_parts_and_its_magazine_apart() {
        let mut t = T::new();
        let (mut inv, issued) = t.start();
        let weapon = t.d.weapons.weapons[0].id.clone();
        let parts = default_parts(&t.d, &weapon);
        let part = t.d.attachments.attachments.iter().find(|a| {
            a.cat == AttachmentCategory::Mag && a.capacity.is_some_and(|c| c > 5) && a.fits.contains(&weapon)
        });
        let part = part.expect("a magazine for it").id.clone();
        let mag = MagState { part: part.clone(), ammo: AmmoChoice::STANDARD, rounds: 5 };
        let gun = ItemKind::Gun { weapon: weapon.clone(), parts: parts.clone(), mag: Some(mag.clone()) };
        let Some(ItemKind::Bag { grid, .. }) = inv.ports[Port::Bag.index()].as_mut().map(|b| &mut b.kind) else {
            panic!("a backpack")
        };
        grid.items.push(Placed { x: 0, y: 0, rotated: false, item: Item::new(9_999, gun) });
        let out = bring_home(&inv, &issued, true, &t.d);
        assert_eq!(total(&out, &ItemKind::Gun { weapon, parts, mag: None }), 1);
        let mags: Vec<_> = out.iter().filter(|i| matches!(&i.kind, ItemKind::Mag(m) if m.part == part)).collect();
        assert_eq!(mags.len(), 1);
        assert_eq!(out.len(), 2, "and nothing else: {out:?}");
    }

    #[test]
    fn using_things_up_takes_the_issued_ones_first() {
        let mut t = T::new();
        let (mut inv, _) = t.start();
        t.find(&mut inv, gauze(), 2);
        let mut issued = Tally::issued(&inv, &t.d);
        t.find(&mut inv, gauze(), 2);
        let had = Tally::held(&inv, &t.d, &issued);
        let mut now = had.clone();
        now.things.iter_mut().find(|(k, _)| *k == gauze()).unwrap().1 -= 2;
        issued.spend(&had, &now);
        // (the inventory still holds them here: only the issued count went down)
        assert_eq!(total(&bring_home(&inv, &issued, true, &t.d), &gauze()), 4);
    }

    #[test]
    fn stacks_come_home_no_bigger_than_a_stack() {
        let mut t = T::new();
        let (mut inv, issued) = t.start();
        let kind = ItemKind::Rounds { class: WeaponClass::BoltSniper, ammo: AmmoChoice::STANDARD };
        let max = Item::new(0, kind.clone()).stack_max(&t.d.inventory);
        t.find(&mut inv, kind.clone(), max);
        t.find(&mut inv, kind.clone(), max);
        let out = bring_home(&inv, &issued, true, &t.d);
        assert_eq!(total(&out, &kind), 2 * max as u32);
        assert!(out.iter().all(|i| i.count <= i.stack_max(&t.d.inventory)));
    }
}
