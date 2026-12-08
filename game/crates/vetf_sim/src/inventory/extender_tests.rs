use super::super::gear::{gun_view, read_loose};
use super::super::loose::{count_rounds, loosen};
use super::super::raid::{InvOp, Port, Refusal, Rules};
use super::super::world::{Container, ContainerLook, LootSource};
use super::*;
use crate::data::{AmmoChoice, WeaponClass};
use crate::weapon::loose_reload;

fn rules(d: &GameData) -> Rules<'_> {
    Rules { data: d, frame: d.frame("standard"), primary2: true, sidearm: true, loose: true }
}

fn rounds(uids: &mut UidGen, class: WeaponClass, n: u16) -> Item {
    Item { uid: uids.fresh(), kind: ItemKind::Rounds { class, ammo: AmmoChoice::STANDARD }, count: n }
}

fn part(uids: &mut UidGen, id: &str) -> Item {
    Item::new(uids.fresh(), ItemKind::Part(id.into()))
}

/// A gun of `weapon` with its own magazine holding `n` rounds (a looted one, full, then set).
fn gun(d: &GameData, uids: &mut UidGen, weapon: &str, n: u16) -> Item {
    let mut g =
        Item::new(uids.fresh(), ItemKind::Gun { weapon: weapon.into(), parts: default_parts(d, weapon), mag: None });
    loosen(&mut g, d, (1.0, 1.0), &mut crate::rng::SplitMix::new(1));
    if let ItemKind::Gun { mag: Some(m), .. } = &mut g.kind {
        m.rounds = n;
    }
    g
}

fn mag_rounds(item: Option<&Item>) -> u16 {
    match item.map(|i| &i.kind) {
        Some(ItemKind::Gun { mag: Some(m), .. }) => m.rounds,
        _ => 0,
    }
}

/// Every round of `class` the player has: in the gun in `port` and loose.
fn all_rounds(inv: &RaidInv, port: Port, class: WeaponClass) -> u32 {
    mag_rounds(inv.port(port)) as u32 + count_rounds(inv, class, AmmoChoice::STANDARD)
}

/// The capacity maths: a share of the default magazine, rounded to whole rounds (halves up), at least one; nothing for
/// no share or no magazine. The three tiers on the shipped guns.
#[test]
fn an_extender_adds_a_share_of_the_default_magazine() {
    assert_eq!(bonus_rounds(30, 0.25), 8, "7.5 rounds up");
    assert_eq!(bonus_rounds(30, 0.5), 15);
    assert_eq!(bonus_rounds(30, 0.75), 23, "22.5 rounds up");
    assert_eq!(bonus_rounds(5, 0.25), 1, "1.25 rounds down");
    assert_eq!(bonus_rounds(5, 0.5), 3, "2.5 rounds up");
    assert_eq!(bonus_rounds(2, 0.1), 1, "at least one round");
    assert_eq!((bonus_rounds(0, 0.5), bonus_rounds(30, 0.0), bonus_rounds(30, f32::NAN)), (0, 0, 0));
    let d = GameData::embedded();
    let tiers = ["mag_ext_1", "mag_ext_2", "mag_ext_3"];
    let shares: Vec<f32> = tiers.iter().map(|t| spec(&d, t).and_then(|a| a.extender).unwrap()).collect();
    assert_eq!(shares, [0.25, 0.5, 0.75], "Uncommon, Rare, Epic");
    for (weapon, want) in [
        ("ar7_mako", [30, 38, 45, 53]),
        ("fp57_wren", [20, 25, 30, 35]),
        ("vk50_warden", [5, 6, 8, 9]),
        ("bk12_bison", [6, 8, 9, 11]),
        ("hc50_mastiff", [7, 9, 11, 12]),
        ("dm4_heron", [10, 13, 15, 18]),
    ] {
        let mut got = vec![own_capacity(&d, weapon, &default_parts(&d, weapon))];
        for t in tiers {
            let mut parts = default_parts(&d, weapon);
            parts.push(t.into());
            got.push(own_capacity(&d, weapon, &parts));
        }
        assert_eq!(got, want, "{weapon}: none, Uncommon, Rare, Epic");
    }
    // Which guns: not the Lanternfish (heat), not the Bullfrog's cylinder; the claw holds no gun.
    assert!(takes(&d, "ar7_mako") && takes(&d, "fp57_wren") && takes(&d, "bk12_bison") && takes(&d, "wr8_walrus"));
    assert!(!takes(&d, "lf3_lanternfish") && !takes(&d, "gl6_bullfrog") && !takes(&d, "no_such_gun"));
    let mut beam = default_parts(&d, "lf3_lanternfish");
    beam.push("mag_ext_3".into());
    assert_eq!(own_capacity(&d, "lf3_lanternfish", &beam), own_capacity(&d, "lf3_lanternfish", &[]), "no gain");
    // An extender fits no loadout: no gun's resolve, magazine type or Loadout list sees it.
    for t in tiers {
        let a = spec(&d, t).unwrap();
        assert!(a.fits.is_empty() && a.capacity.is_none());
        let mut parts = default_parts(&d, "ar7_mako");
        parts.push(t.into());
        let l = crate::weapon::WeaponLoadout::resolve(&d, "ar7_mako", &[AmmoChoice::STANDARD], &parts).unwrap();
        assert!(!l.attachments.iter().any(|p| p == t) && l.mag_capacity == 30, "{t} is not a loadout part");
        assert!(!a.name.chars().any(|c| c.is_ascii_digit()) && !a.blurb.chars().any(|c| c.is_ascii_digit()));
    }
}

/// Swapping on a gun item: a bigger one keeps every round; a smaller one, or taking it off, sends the rounds past the
/// new capacity back as loose rounds of the gun's calibre and ammo, in stacks no bigger than `rounds_stack`. Nothing is
/// lost or made. A gun that takes none and a part that is no extender change nothing.
#[test]
fn a_swap_returns_the_rounds_that_no_longer_fit() {
    let d = GameData::embedded();
    let mut uids = UidGen(1);
    let mut mako = gun(&d, &mut uids, "ar7_mako", 30);
    let s = swap(&d, &mut mako, Some("mag_ext_3")).unwrap();
    assert_eq!((s.old, s.spill.len(), mag_rounds(Some(&mako))), (None, 0, 30), "bigger: nothing moves");
    // Topped up to the Epic's 53, then swapped for the Uncommon (38): 15 come out.
    if let ItemKind::Gun { mag: Some(m), .. } = &mut mako.kind {
        m.rounds = 53;
    }
    let s = swap(&d, &mut mako, Some("mag_ext_1")).unwrap();
    assert_eq!(s.old.as_deref(), Some("mag_ext_3"));
    assert_eq!(mag_rounds(Some(&mako)), 38);
    let spilled: u16 = s.spill.iter().map(|i| i.count).sum();
    assert_eq!(spilled, 15, "53 = 38 in the gun + 15 loose");
    assert!(
        s.spill
            .iter()
            .all(|i| i.kind == ItemKind::Rounds { class: WeaponClass::AssaultRifle, ammo: AmmoChoice::STANDARD })
    );
    let ItemKind::Gun { parts, .. } = &mako.kind else { panic!() };
    assert_eq!(parts.iter().filter(|p| is_extender(&d, p)).count(), 1, "one per gun");
    // Taken off: back to the plain 30.
    let s = swap(&d, &mut mako, None).unwrap();
    assert_eq!((s.old.as_deref(), mag_rounds(Some(&mako))), (Some("mag_ext_1"), 30));
    assert_eq!(s.spill.iter().map(|i| i.count).sum::<u16>(), 8);
    // A big spill comes in stacks: a Skink (40) at the Epic's 70, taken off: 30 loose (one stack of 60 at most).
    let mut skink = gun(&d, &mut uids, "sk9_skink", 0);
    swap(&d, &mut skink, Some("mag_ext_3")).unwrap();
    if let ItemKind::Gun { mag: Some(m), .. } = &mut skink.kind {
        m.rounds = 70;
    }
    let s = swap(&d, &mut skink, None).unwrap();
    let stack = d.inventory.rounds_stack[&WeaponClass::Smg];
    assert!(s.spill.iter().all(|i| i.count <= stack) && s.spill.iter().map(|i| i.count).sum::<u16>() == 30);
    // Refused, unchanged.
    let mut beam = gun(&d, &mut uids, "lf3_lanternfish", 10);
    let before = beam.clone();
    assert!(swap(&d, &mut beam, Some("mag_ext_1")).is_none());
    assert_eq!(beam, before);
    assert!(swap(&d, &mut mako, Some("optic_holo")).is_none(), "no extender");
    assert!(swap(&d, &mut rounds(&mut uids, WeaponClass::Pistol, 5), Some("mag_ext_1")).is_none(), "no gun");
}

/// In a loose-rounds inventory an extender fits onto a gun like a part (the Fit move): the old one goes back where the
/// new one came from, the rounds past a smaller capacity go back to the loose stacks, and the gun's own magazine and the
/// stacks always hold the same rounds as before. Refused outside a loose-rounds inventory and on a gun that takes none.
#[test]
fn fitting_and_swapping_in_the_inventory_keeps_every_round() {
    let d = GameData::embedded();
    let r = rules(&d);
    let mut uids = UidGen(1);
    let mut inv = RaidInv { loose_rounds: true, ..RaidInv::new(&d.inventory, (1, 2)) };
    let mako = gun(&d, &mut uids, "ar7_mako", 30);
    let gun_uid = mako.uid;
    inv.stow(mako, &r, &mut uids).unwrap();
    assert!(inv.port(Port::Primary).is_some_and(|g| g.uid == gun_uid));
    inv.stow(rounds(&mut uids, WeaponClass::AssaultRifle, 40), &r, &mut uids).unwrap();
    let epic = part(&mut uids, "mag_ext_3");
    let (epic_uid, small) = (epic.uid, part(&mut uids, "mag_ext_1"));
    let small_uid = small.uid;
    inv.bay.add(epic, &d.inventory, &d).unwrap();
    inv.bay.add(small, &d.inventory, &d).unwrap();
    let total = all_rounds(&inv, Port::Primary, WeaponClass::AssaultRifle);
    assert_eq!(total, 70);
    // The Epic on: the gun's capacity is 53; nothing moves yet.
    let out = inv.apply(InvOp::Fit { part: epic_uid, gun: gun_uid }, &r, &mut uids, None).unwrap();
    assert!(out.gear && out.dropped.is_empty());
    assert!(inv.item(epic_uid).is_none(), "the part item is on the gun now");
    let v = gun_view(&inv, Port::Primary, &d).unwrap();
    assert_eq!((v.loadout.mag_capacity, v.rounds.clone()), (53, vec![30, 40]));
    // A reload fills it to the new capacity from the loose rounds.
    let mut v = v;
    let mut w = v.rounds.clone();
    assert_eq!(loose_reload(&mut w, 0, 1, v.loadout.mag_capacity), 23);
    assert!(read_loose(&mut inv, Port::Primary, &mut v, &w, &d));
    assert_eq!(mag_rounds(inv.port(Port::Primary)), 53);
    assert_eq!(count_rounds(&inv, WeaponClass::AssaultRifle, AmmoChoice::STANDARD), 17);
    assert_eq!(all_rounds(&inv, Port::Primary, WeaponClass::AssaultRifle), total);
    // The Uncommon for the Epic: the Epic back in the Uncommon's cells, 15 rounds back to the stacks.
    let out = inv.apply(InvOp::Fit { part: small_uid, gun: gun_uid }, &r, &mut uids, None).unwrap();
    assert!(out.dropped.is_empty());
    let back: Vec<&Item> = inv
        .bay
        .items
        .iter()
        .map(|p| &p.item)
        .filter(|i| matches!(&i.kind, ItemKind::Part(p) if p == "mag_ext_3"))
        .collect();
    assert_eq!(back.len(), 1, "the Epic is back in the bay");
    assert_eq!(mag_rounds(inv.port(Port::Primary)), 38);
    assert_eq!(count_rounds(&inv, WeaponClass::AssaultRifle, AmmoChoice::STANDARD), 32);
    assert_eq!(all_rounds(&inv, Port::Primary, WeaponClass::AssaultRifle), total, "none lost, none made");
    assert_eq!(gun_view(&inv, Port::Primary, &d).unwrap().loadout.mag_capacity, 38);
    // No room for the rounds: they go to the ground (still not lost).
    let mut full = RaidInv { loose_rounds: true, ..RaidInv::new(&d.inventory, (1, 2)) };
    let mut g = gun(&d, &mut uids, "fp57_wren", 0);
    swap(&d, &mut g, Some("mag_ext_3")).unwrap();
    if let ItemKind::Gun { mag: Some(m), .. } = &mut g.kind {
        m.rounds = 35;
    }
    let g_uid = g.uid;
    full.stow(g, &r, &mut uids).unwrap();
    let port = Port::GUNS.into_iter().find(|p| full.port(*p).is_some_and(|i| i.uid == g_uid)).unwrap();
    let small = part(&mut uids, "mag_ext_1");
    let small_uid = small.uid;
    full.bay.add(small, &d.inventory, &d).unwrap();
    while full.stow(part(&mut uids, "optic_holo"), &r, &mut uids).is_ok() {}
    let out = full.apply(InvOp::Fit { part: small_uid, gun: g_uid }, &r, &mut uids, None).unwrap();
    let on_ground: u16 =
        out.dropped.iter().filter(|i| matches!(i.kind, ItemKind::Rounds { .. })).map(|i| i.count).sum();
    let kept = count_rounds(&full, WeaponClass::Pistol, AmmoChoice::STANDARD) as u16;
    assert_eq!((mag_rounds(full.port(port)), on_ground + kept), (25, 10), "25 in the gun, 10 out");
    // Refused: a gun that takes none, and any gun where there are magazines.
    let mut beam_inv = RaidInv { loose_rounds: true, ..RaidInv::new(&d.inventory, (1, 2)) };
    let beam = gun(&d, &mut uids, "lf3_lanternfish", 10);
    let beam_uid = beam.uid;
    beam_inv.stow(beam, &r, &mut uids).unwrap();
    let ext = part(&mut uids, "mag_ext_2");
    let ext_uid = ext.uid;
    beam_inv.bay.add(ext, &d.inventory, &d).unwrap();
    let fit = InvOp::Fit { part: ext_uid, gun: beam_uid };
    assert_eq!(beam_inv.apply(fit, &r, &mut uids, None), Err(Refusal::WrongPlace));
    let mut mags = RaidInv::new(&d.inventory, (1, 2));
    let r2 = Rules { loose: false, ..r };
    let m4 = Item::new(
        uids.fresh(),
        ItemKind::Gun { weapon: "ar7_mako".into(), parts: default_parts(&d, "ar7_mako"), mag: None },
    );
    let m4_uid = m4.uid;
    mags.stow(m4, &r2, &mut uids).unwrap();
    let ext = part(&mut uids, "mag_ext_2");
    let ext_uid = ext.uid;
    mags.bay.add(ext, &d.inventory, &d).unwrap();
    let fit = InvOp::Fit { part: ext_uid, gun: m4_uid };
    assert_eq!(mags.apply(fit, &r2, &mut uids, None), Err(Refusal::WrongPlace), "magazines: it does nothing");
}

/// The host reads the weapon back after a swap made the gun's capacity smaller: what the weapon did since (here: three
/// shots) counts on top of what the gun holds now, so the rounds the swap sent back are not put in again.
#[test]
fn the_weapon_read_back_after_a_swap_adds_up() {
    let d = GameData::embedded();
    let r = rules(&d);
    let mut uids = UidGen(1);
    let mut inv = RaidInv { loose_rounds: true, ..RaidInv::new(&d.inventory, (1, 2)) };
    let mut g = gun(&d, &mut uids, "ar7_mako", 0);
    swap(&d, &mut g, Some("mag_ext_2")).unwrap();
    if let ItemKind::Gun { mag: Some(m), .. } = &mut g.kind {
        m.rounds = 45;
    }
    let g_uid = g.uid;
    inv.stow(g, &r, &mut uids).unwrap();
    inv.stow(rounds(&mut uids, WeaponClass::AssaultRifle, 20), &r, &mut uids).unwrap();
    let mut v = gun_view(&inv, Port::Primary, &d).unwrap();
    assert_eq!(v.rounds, vec![45, 20]);
    // Three shots the inventory has not read yet; then the Uncommon (38) is swapped in on the inventory's 45.
    let w = vec![42, 20];
    let small = part(&mut uids, "mag_ext_1");
    let small_uid = small.uid;
    inv.bay.add(small, &d.inventory, &d).unwrap();
    inv.apply(InvOp::Fit { part: small_uid, gun: g_uid }, &r, &mut uids, None).unwrap();
    assert_eq!(
        (mag_rounds(inv.port(Port::Primary)), count_rounds(&inv, WeaponClass::AssaultRifle, AmmoChoice::STANDARD)),
        (38, 27)
    );
    // The read: 38 - 3 in the gun, the 7 sent back stay loose: 35 + 27 = the weapon's 42 + 20.
    assert!(read_loose(&mut inv, Port::Primary, &mut v, &w, &d));
    assert_eq!(mag_rounds(inv.port(Port::Primary)), 35);
    assert_eq!(all_rounds(&inv, Port::Primary, WeaponClass::AssaultRifle), 62);
    // A reload the same moment past the new capacity: what does not fit stays in the stacks.
    let mut v = gun_view(&inv, Port::Primary, &d).unwrap();
    assert_eq!(v.rounds, vec![35, 27]);
    let w = vec![45, 17];
    assert!(read_loose(&mut inv, Port::Primary, &mut v, &w, &d));
    assert_eq!(mag_rounds(inv.port(Port::Primary)), 38);
    assert_eq!(all_rounds(&inv, Port::Primary, WeaponClass::AssaultRifle), 62, "none made");
}

/// A container the battle royale stocks before anyone opens it: the extender comes out with its roll, with a fresh id,
/// and the roll is the same as without it. A rolled container takes nothing more.
#[test]
fn a_stocked_container_rolls_with_its_extender() {
    let d = GameData::embedded();
    let make = || {
        let mut c = Container::new(1, "WEAPON CASE", ContainerLook::Crate, glam::Vec3::ZERO, 0.0, Grid::new(6, 3));
        c.pending = Some((LootSource::Box { kind: "br_weapon".into() }, "spot_7".into()));
        c
    };
    let mut plain = make();
    plain.open_roll(&d, 99, 0.0, &mut UidGen(100));
    let mut stocked = make();
    assert!(stocked.stock(Item::new(0, ItemKind::Part("mag_ext_2".into()))));
    stocked.open_roll(&d, 99, 0.0, &mut UidGen(100));
    let kinds = |c: &Container| c.grid.items.iter().map(|p| p.item.kind.clone()).collect::<Vec<_>>();
    let mut with = kinds(&stocked);
    let at = with.iter().position(|k| *k == ItemKind::Part("mag_ext_2".into())).expect("it is in the roll");
    with.remove(at);
    let mut without = kinds(&plain);
    with.sort_by_key(|k| format!("{k:?}"));
    without.sort_by_key(|k| format!("{k:?}"));
    assert_eq!(with, without, "the roll is the same");
    let uids: std::collections::HashSet<Uid> = stocked.grid.items.iter().map(|p| p.item.uid).collect();
    assert!(uids.len() == stocked.grid.items.len() && !uids.contains(&0), "fresh, unique ids");
    assert!(!stocked.stock(Item::new(0, ItemKind::Part("mag_ext_1".into()))), "rolled: nothing more");
}
