use super::*;
use crate::data::AmmoChoice;

struct T {
    d: GameData,
    uids: UidGen,
}

impl T {
    fn new() -> Self {
        Self { d: GameData::embedded(), uids: UidGen(1000) }
    }

    fn rules(&self) -> Rules<'_> {
        Rules { data: &self.d, frame: self.d.frame("standard"), primary2: true, sidearm: true, loose: false }
    }

    fn inv(&self) -> RaidInv {
        RaidInv::new(&self.d.inventory, (1, 2))
    }

    fn item(&mut self, kind: ItemKind, count: u16) -> Item {
        Item { uid: self.uids.fresh(), kind, count }
    }

    fn gun(&mut self, weapon: &str) -> Item {
        let parts = default_parts(&self.d, weapon);
        self.item(ItemKind::Gun { weapon: weapon.into(), parts, mag: None }, 1)
    }

    fn mag(&mut self, part: &str, rounds: u16) -> Item {
        self.item(ItemKind::Mag(MagState { part: part.into(), ammo: AmmoChoice::STANDARD, rounds }), 1)
    }

    fn rounds(&mut self, n: u16) -> Item {
        self.item(ItemKind::Rounds { class: WeaponClass::AssaultRifle, ammo: AmmoChoice::STANDARD }, n)
    }

    fn stow(&mut self, inv: &mut RaidInv, item: Item) -> Result<(), Item> {
        let mut uids = self.uids;
        let r = inv.stow(item, &self.rules(), &mut uids);
        self.uids = uids;
        r
    }

    fn apply(&mut self, inv: &mut RaidInv, op: InvOp, open: Option<Open>) -> Result<Outcome, Refusal> {
        let mut uids = self.uids;
        let r = inv.apply(op, &self.rules(), &mut uids, open);
        self.uids = uids;
        r
    }
}

/// Picking things up (INVENTORY.md sections 3-4): a gun goes to the first empty port that takes it, magazines to the
/// pouches, healing stacks to the MED sockets (merging first), throwables to THROW, a rig and a backpack to their ports;
/// the rest to the grids.
#[test]
fn picked_up_items_find_their_ports_and_sockets() {
    let mut t = T::new();
    let mut inv = t.inv();
    assert_eq!((inv.pouches.len(), inv.med.len(), inv.throws.len()), (2, 2, 1), "the hip kit");
    let mako = t.gun("ar7_mako");
    let wren = t.gun("fp57_wren");
    let heron = t.gun("dm4_heron");
    let (m, w, h) = (mako.uid, wren.uid, heron.uid);
    for g in [wren, mako, heron] {
        t.stow(&mut inv, g).unwrap();
    }
    assert_eq!(inv.port(Port::Sidearm).map(|i| i.uid), Some(w), "the pistol in the SIDEARM");
    assert_eq!(inv.port(Port::Primary).map(|i| i.uid), Some(m));
    assert_eq!(inv.port(Port::Primary2).map(|i| i.uid), Some(h));
    let mag = t.mag("mag_30", 30);
    t.stow(&mut inv, mag).unwrap();
    assert!(matches!(inv.pouches[0].as_ref().map(|i| &i.kind), Some(ItemKind::Mag(_))));
    let g1 = t.item(ItemKind::Heal("gauze".into()), 3);
    let g2 = t.item(ItemKind::Heal("gauze".into()), 3);
    t.stow(&mut inv, g1).unwrap();
    t.stow(&mut inv, g2).unwrap();
    let gauze: Vec<u16> = inv.med.iter().flatten().map(|i| i.count).collect();
    assert_eq!(gauze, [4, 2], "merged up to the stack of 4, the rest in the next socket");
    let smoke = t.item(ItemKind::Throw(ThrowKind::Smoke), 1);
    t.stow(&mut inv, smoke).unwrap();
    assert!(inv.throws[0].is_some());
    // a rig grows the pouches and sockets; a backpack gives a grid
    let rig = t.item(ItemKind::Rig("rig_patrol".into()), 1);
    t.stow(&mut inv, rig).unwrap();
    assert_eq!((inv.pouches.len(), inv.med.len(), inv.throws.len()), (4, 4, 3));
    assert_eq!((inv.rig_grid.w, inv.rig_grid.h), (2, 2));
    let bag =
        t.d.inventory.grant_items(&Grant { item: ItemDef::Bag("bag_daypack".into()), count: 1 }, &t.d, &mut t.uids);
    t.stow(&mut inv, bag.into_iter().next().unwrap()).unwrap();
    assert_eq!(inv.bag_grid().map(|g| (g.w, g.h)), Some((5, 4)));
    // a part goes to a grid (the rig's pouch grid first)
    let grip = t.item(ItemKind::Part("grip_t2".into()), 1);
    let gu = grip.uid;
    t.stow(&mut inv, grip).unwrap();
    assert_eq!(inv.locate(gu, None).map(|p| matches!(p, Place::Cell { grid: GridRef::Rig, .. })), Some(true));
    assert!(inv.rev == 0, "stowing is the host's own step: apply bumps the revision");
}

/// The frame decides the gun ports (DESIGN_DELTAS 85): SCRAP CLAW holds no guns, so a gun goes to a grid; a main gun
/// never goes in the SIDEARM, nor PRIMARY 2 in a mode that does not carry it.
#[test]
fn the_frame_and_the_mode_decide_the_gun_ports() {
    let mut t = T::new();
    let mut inv = t.inv();
    let mako = t.gun("ar7_mako");
    let u = mako.uid;
    t.stow(&mut inv, mako).unwrap();
    let to = Place::Port(Port::Sidearm);
    assert_eq!(t.apply(&mut inv, InvOp::Move { uid: u, to }, None), Err(Refusal::WrongPlace));
    assert_eq!(inv.port(Port::Primary).map(|i| i.uid), Some(u), "left where it was");
    let wren = t.gun("fp57_wren");
    let w = wren.uid;
    let guns = [t.gun("ar7_mako"), t.gun("dm4_heron")];
    let mut c = t.inv();
    let claw = Rules { data: &t.d, frame: t.d.frame("scrap_claw"), primary2: true, sidearm: true, loose: false };
    c.stow(wren, &claw, &mut t.uids).unwrap();
    assert!(c.port(Port::Sidearm).is_none() && c.port(Port::Primary).is_none(), "SCRAP CLAW holds no guns");
    assert!(matches!(c.locate(w, None), Some(Place::Cell { .. })), "the pistol went to the bay");
    let mut d = t.inv();
    let tdm = Rules { data: &t.d, frame: t.d.frame("standard"), primary2: false, sidearm: true, loose: false };
    for gun in guns {
        d.stow(gun, &tdm, &mut t.uids).ok();
    }
    assert!(d.port(Port::Primary2).is_none(), "no PRIMARY 2 where the mode carries none");
}

/// A gun's magazine (section 4): a gun that comes in with one puts it in a free pouch, loaded; taking the gun out takes
/// the magazine with it; moving the magazine out of its pouch unloads the gun.
#[test]
fn a_guns_magazine_lives_in_a_pouch_while_the_gun_is_worn() {
    let mut t = T::new();
    let mut inv = t.inv();
    inv.bay = Grid::new(6, 3);
    let mut mako = t.gun("ar7_mako");
    if let ItemKind::Gun { mag, .. } = &mut mako.kind {
        *mag = Some(MagState { part: "mag_30".into(), ammo: AmmoChoice::STANDARD, rounds: 17 });
    }
    let u = mako.uid;
    let to_port = InvOp::Move { uid: u, to: Place::Port(Port::Primary) };
    assert_eq!(t.apply(&mut inv, to_port, None), Err(Refusal::Gone), "not ours yet");
    inv.bay.place(mako, 0, 0, false, &t.d.inventory, &t.d).unwrap_or_else(|_| panic!("the bay takes it"));
    let out = t.apply(&mut inv, to_port, None).unwrap();
    assert!(out.gear);
    assert_eq!(inv.loaded[0], Some(0), "its magazine in pouch 1, loaded");
    let Some(ItemKind::Mag(m)) = inv.pouches[0].as_ref().map(|i| &i.kind) else { panic!() };
    assert_eq!(m.rounds, 17);
    assert_eq!(inv.loaded_in(0), Some(Port::Primary));
    // out to the bay: the magazine goes with it
    let to = Place::Cell { grid: GridRef::Bay, x: 0, y: 0, rotated: false };
    t.apply(&mut inv, InvOp::Move { uid: u, to }, None).unwrap();
    assert!(inv.pouches[0].is_none() && inv.loaded[0].is_none(), "unloaded with the gun");
    assert!(matches!(&inv.item(u).unwrap().kind, ItemKind::Gun { mag: Some(m), .. } if m.rounds == 17));
    // back on: loaded again
    t.apply(&mut inv, to_port, None).unwrap();
    assert_eq!(inv.loaded[0], Some(0));
    let out = t.apply(&mut inv, InvOp::Drop { uid: u }, None).unwrap();
    let ItemKind::Gun { mag: Some(m), .. } = &out.dropped[0].kind else { panic!("{:?}", out.dropped) };
    assert_eq!(m.rounds, 17);
    assert!(inv.pouches[0].is_none() && inv.loaded[0].is_none());
}

/// The rig (section 4): it comes off only when what it gives is empty; a smaller one likewise.
#[test]
fn a_rig_comes_off_only_when_empty() {
    let mut t = T::new();
    let mut inv = t.inv();
    let rig = t.item(ItemKind::Rig("rig_assault".into()), 1);
    let r = rig.uid;
    t.stow(&mut inv, rig).unwrap();
    let mags: Vec<Item> = (0..5).map(|_| t.mag("mag_30", 30)).collect();
    for m in mags {
        t.stow(&mut inv, m).unwrap();
    }
    assert_eq!(inv.pouches.iter().flatten().count(), 5);
    assert_eq!(t.apply(&mut inv, InvOp::Drop { uid: r }, None), Err(Refusal::RigNotEmpty));
    // empty pouches 3-5 (drop them), then it comes off
    let extra: Vec<Uid> = inv.pouches[2..].iter().flatten().map(|i| i.uid).collect();
    for u in extra {
        t.apply(&mut inv, InvOp::Drop { uid: u }, None).unwrap();
    }
    t.apply(&mut inv, InvOp::Drop { uid: r }, None).unwrap();
    assert_eq!(inv.pouches.len(), 2, "back to the hip kit");
    assert_eq!(inv.pouches.iter().flatten().count(), 2);
}

/// Nesting and the link pocket (sections 3, 5): a backpack with something in it never goes in a grid; the link pocket
/// takes no guns.
#[test]
fn bags_do_not_nest_and_the_link_pocket_takes_small_things() {
    let mut t = T::new();
    let mut inv = t.inv();
    let bag =
        t.d.inventory.grant_items(&Grant { item: ItemDef::Bag("bag_satchel".into()), count: 1 }, &t.d, &mut t.uids);
    let b = bag[0].uid;
    t.stow(&mut inv, bag.into_iter().next().unwrap()).unwrap();
    let rounds = t.rounds(20);
    t.stow(&mut inv, rounds).unwrap();
    assert_eq!(inv.bag_grid().map(|g| g.items.len()), Some(1));
    let mut crate_grid = Grid::new(6, 6);
    let to = Place::Cell { grid: GridRef::Container, x: 0, y: 0, rotated: false };
    let open = Open { grid: &mut crate_grid, seen: &[] };
    assert_eq!(t.apply(&mut inv, InvOp::Move { uid: b, to }, Some(open)), Err(Refusal::Nested));
    assert!(inv.port(Port::Bag).is_some(), "still worn");
    let wren = t.gun("fp57_wren");
    let w = wren.uid;
    inv.bay.place(wren, 0, 0, false, &t.d.inventory, &t.d).unwrap_or_else(|_| panic!());
    let to = Place::Cell { grid: GridRef::Link, x: 0, y: 0, rotated: false };
    assert_eq!(t.apply(&mut inv, InvOp::Move { uid: w, to }, None), Err(Refusal::WrongPlace));
    let gauze = t.item(ItemKind::Heal("gauze".into()), 1);
    let gu = gauze.uid;
    inv.bay.place(gauze, 2, 0, false, &t.d.inventory, &t.d).unwrap_or_else(|_| panic!());
    t.apply(&mut inv, InvOp::Move { uid: gu, to }, None).unwrap();
    assert_eq!(inv.link.items.len(), 1);
    // strip (a wreck) leaves the link pocket
    let all = inv.strip(&t.d.inventory);
    assert!(all.iter().any(|i| i.uid == b) && all.iter().all(|i| i.uid != gu));
    assert_eq!(inv.link.items.len(), 1);
}

/// A container (section 9): only searched items can be taken; QUICK and TAKE ALL bring them in; a quick move from the
/// inventory goes into the container.
#[test]
fn containers_give_only_what_was_searched() {
    let mut t = T::new();
    let mut inv = t.inv();
    let mut grid = Grid::new(5, 4);
    let (g, m, r) = (t.item(ItemKind::Heal("gauze".into()), 2), t.mag("mag_30", 12), t.rounds(40));
    let (gu, mu, ru) = (g.uid, m.uid, r.uid);
    for i in [g, m, r] {
        grid.add(i, &t.d.inventory, &t.d).unwrap();
    }
    let none: Vec<Uid> = vec![];
    let r1 = t.apply(&mut inv, InvOp::Quick { uid: gu }, Some(Open { grid: &mut grid, seen: &none }));
    assert_eq!(r1, Err(Refusal::Unsearched));
    let seen = vec![gu, mu];
    t.apply(&mut inv, InvOp::Quick { uid: gu }, Some(Open { grid: &mut grid, seen: &seen })).unwrap();
    assert_eq!(inv.med[0].as_ref().map(|i| i.uid), Some(gu));
    let out = t.apply(&mut inv, InvOp::TakeAll, Some(Open { grid: &mut grid, seen: &seen })).unwrap();
    assert!(out.container && out.gear);
    assert_eq!(grid.items.len(), 1, "the unsearched rounds stay");
    assert_eq!(grid.items[0].item.uid, ru);
    // and back: a quick move from the inventory goes into the container
    t.apply(&mut inv, InvOp::Quick { uid: mu }, Some(Open { grid: &mut grid, seen: &seen })).unwrap();
    assert_eq!(grid.items.len(), 2);
    assert_eq!(t.apply(&mut inv, InvOp::Quick { uid: gu }, None), Err(Refusal::NothingOpen));
}

/// Stacks (section 7): a split makes a new stack where it is put; dropping a stack on one of the same merges; a refused
/// move leaves everything as it was.
#[test]
fn splits_merges_and_refusals_keep_everything() {
    let mut t = T::new();
    let mut inv = t.inv();
    inv.bay = Grid::new(4, 2);
    let r = t.rounds(50);
    let u = r.uid;
    inv.bay.place(r, 0, 0, false, &t.d.inventory, &t.d).unwrap_or_else(|_| panic!());
    let to = Place::Cell { grid: GridRef::Bay, x: 1, y: 0, rotated: false };
    t.apply(&mut inv, InvOp::Split { uid: u, count: 20, to }, None).unwrap();
    let counts: Vec<u16> = inv.bay.items.iter().map(|p| p.item.count).collect();
    assert_eq!(counts, [30, 20]);
    let new = inv.bay.items[1].item.uid;
    assert_ne!(new, u, "a new id for the new stack");
    // merge back onto the first stack
    let onto = Place::Cell { grid: GridRef::Bay, x: 0, y: 0, rotated: false };
    t.apply(&mut inv, InvOp::Move { uid: new, to: onto }, None).unwrap();
    assert_eq!(inv.bay.items.len(), 1);
    assert_eq!(inv.bay.items[0].item.count, 50);
    let before = inv.clone();
    let bad = Place::Cell { grid: GridRef::Bay, x: 9, y: 9, rotated: false };
    assert!(t.apply(&mut inv, InvOp::Move { uid: u, to: bad }, None).is_err());
    assert_eq!(inv, before, "a refusal changes nothing");
    assert_eq!(t.apply(&mut inv, InvOp::Split { uid: u, count: 50, to }, None), Err(Refusal::WrongPlace));
    assert_eq!(t.apply(&mut inv, InvOp::Drop { uid: 99_999 }, None), Err(Refusal::Gone));
}

/// Loading and unloading (section 7): loose rounds go into a magazine up to its capacity, one ammo type a magazine;
/// unloading makes loose rounds again.
#[test]
fn rounds_load_into_magazines_and_back() {
    let mut t = T::new();
    let mut inv = t.inv();
    inv.bay = Grid::new(6, 3);
    let mag = t.mag("mag_30", 10);
    let rounds = t.rounds(45);
    let (m, r) = (mag.uid, rounds.uid);
    t.stow(&mut inv, mag).unwrap();
    inv.bay.place(rounds, 0, 0, false, &t.d.inventory, &t.d).unwrap_or_else(|_| panic!());
    t.apply(&mut inv, InvOp::Load { rounds: r, mag: m }, None).unwrap();
    let ItemKind::Mag(s) = &inv.item(m).unwrap().kind else { panic!() };
    assert_eq!(s.rounds, 30, "full");
    assert_eq!(inv.item(r).map(|i| i.count), Some(25));
    let ap = t.item(
        ItemKind::Rounds {
            class: WeaponClass::AssaultRifle,
            ammo: AmmoChoice { kind: crate::data::AmmoKind::ArmorPiercing, tier: 1 },
        },
        10,
    );
    let a = ap.uid;
    inv.bay.place(ap, 0, 1, false, &t.d.inventory, &t.d).unwrap_or_else(|_| panic!());
    assert_eq!(t.apply(&mut inv, InvOp::Load { rounds: a, mag: m }, None), Err(Refusal::WrongRounds), "full");
    t.apply(&mut inv, InvOp::Unload { mag: m }, None).unwrap();
    let ItemKind::Mag(s) = &inv.item(m).unwrap().kind else { panic!() };
    assert_eq!(s.rounds, 0);
    let loose: u16 = inv
        .items()
        .iter()
        .filter(|(_, i)| matches!(i.kind, ItemKind::Rounds { ammo, .. } if ammo == AmmoChoice::STANDARD))
        .map(|(_, i)| i.count)
        .sum();
    assert_eq!(loose, 55, "25 + the 30 unloaded");
    // an empty magazine takes another ammo type
    t.apply(&mut inv, InvOp::Load { rounds: a, mag: m }, None).unwrap();
    let pistol = t.item(ItemKind::Rounds { class: WeaponClass::Pistol, ammo: AmmoChoice::STANDARD }, 10);
    let p = pistol.uid;
    inv.bay.place(pistol, 3, 2, false, &t.d.inventory, &t.d).unwrap_or_else(|_| panic!());
    assert_eq!(t.apply(&mut inv, InvOp::Load { rounds: p, mag: m }, None), Err(Refusal::WrongRounds), "pistol rounds");
}

/// The TANK port (DIRECTION_LOG 83): a tank worn there changes the loadout, another swaps with it, nothing else fits,
/// and a death drops it with the rest.
#[test]
fn a_shield_tank_is_worn_in_its_port() {
    let mut t = T::new();
    let mut inv = t.inv();
    inv.bay = Grid::new(6, 2);
    let (two, four) = (t.item(ItemKind::Tank(2), 1), t.item(ItemKind::Tank(4), 1));
    let (a, b) = (two.uid, four.uid);
    inv.bay.place(two, 0, 0, false, &t.d.inventory, &t.d).unwrap_or_else(|_| panic!());
    inv.bay.place(four, 2, 0, false, &t.d.inventory, &t.d).unwrap_or_else(|_| panic!());
    let port = Place::Port(Port::Tank);
    assert!(t.apply(&mut inv, InvOp::Move { uid: a, to: port }, None).unwrap().gear, "a new tank changes the loadout");
    assert_eq!(inv.port(Port::Tank).map(|i| i.uid), Some(a));
    // The better one over it: they change places.
    t.apply(&mut inv, InvOp::Move { uid: b, to: port }, None).unwrap();
    assert_eq!(inv.port(Port::Tank).map(|i| i.uid), Some(b));
    assert!(inv.item(a).is_some(), "the old one is still carried");
    // Only a tank goes in, and a tank goes in no other port.
    let gauze = t.item(ItemKind::Heal("gauze".into()), 1);
    let g = gauze.uid;
    inv.bay.place(gauze, 5, 1, false, &t.d.inventory, &t.d).unwrap_or_else(|_| panic!());
    assert_eq!(t.apply(&mut inv, InvOp::Move { uid: g, to: port }, None), Err(Refusal::WrongPlace));
    let gun_port = Place::Port(Port::Primary);
    assert_eq!(t.apply(&mut inv, InvOp::Move { uid: a, to: gun_port }, None), Err(Refusal::WrongPlace));
    // A death drops the worn one and the loose one.
    let all = inv.strip(&t.d.inventory);
    let tanks = all.iter().filter(|i| matches!(i.kind, ItemKind::Tank(_))).count();
    assert_eq!((tanks, inv.port(Port::Tank)), (2, None));
}

/// A life's tank from its loadout, in its port; none for a loadout with no tank.
#[test]
fn a_loadouts_tank_becomes_an_item() {
    let t = T::new();
    let l = crate::player::Loadout::default_for(&t.d, crate::data::Mode::Range);
    let worn = |l: &crate::player::Loadout| {
        let r = RaidInv::from_loadout(l, &t.rules(), &mut UidGen::default(), (1, 2));
        r.port(Port::Tank).map(|i| i.kind.clone())
    };
    assert_eq!(worn(&l), Some(ItemKind::Tank(t.d.rules.default_loadout.tank)));
    assert_eq!(worn(&l.with_tank(&t.d, 0)), None);
}

/// Swapping a part in one drag (the user: "the holo goes to the lootbox or inventory and the red dot is placed on the
/// gun"): the replaced part goes where the new one came from: the container's cells, the backpack's cells; if it does
/// not fit there, the first free place the player has; else the ground.
#[test]
fn a_fitted_part_sends_the_old_one_back_where_the_new_one_came_from() {
    let mut t = T::new();
    let part = |t: &mut T, id: &str| t.item(ItemKind::Part(id.into()), 1);
    let optic = |inv: &RaidInv| match &inv.port(Port::Primary).unwrap().kind {
        ItemKind::Gun { parts, .. } => parts.iter().find(|p| p.starts_with("optic")).cloned(),
        _ => None,
    };
    let worn = |t: &mut T| {
        let mut inv = t.inv();
        let gun = t.gun("ar7_mako");
        t.stow(&mut inv, gun).unwrap();
        inv
    };
    // 1. Back to the container, the same cells.
    let mut inv = worn(&mut t);
    let gun = inv.port(Port::Primary).unwrap().uid;
    assert_eq!(optic(&inv).as_deref(), Some("optic_holo"));
    let mut cont = Grid::new(4, 3);
    let red = part(&mut t, "optic_reddot");
    let r = red.uid;
    cont.place(red, 2, 1, false, &t.d.inventory, &t.d).unwrap_or_else(|_| panic!());
    let seen = vec![r];
    t.apply(&mut inv, InvOp::Fit { part: r, gun }, Some(Open { grid: &mut cont, seen: &seen })).unwrap();
    assert_eq!(optic(&inv).as_deref(), Some("optic_reddot"));
    let back = cont.at(2, 1, &t.d.inventory, &t.d).map(|p| p.item.kind.clone());
    assert_eq!(back, Some(ItemKind::Part("optic_holo".into())), "the holo in the red dot's cells");
    // 2. Back to the backpack.
    let mut inv = worn(&mut t);
    let gun = inv.port(Port::Primary).unwrap().uid;
    let bag =
        t.d.inventory.grant_items(&Grant { item: ItemDef::Bag("bag_satchel".into()), count: 1 }, &t.d, &mut t.uids);
    t.stow(&mut inv, bag.into_iter().next().unwrap()).unwrap();
    let red = part(&mut t, "optic_reddot");
    let r = red.uid;
    let to = Place::Cell { grid: GridRef::Bag, x: 3, y: 2, rotated: false };
    let mut uids = t.uids;
    let rules = t.rules();
    assert!(inv.put(red, to, &rules, &mut uids, None).is_ok());
    t.uids = uids;
    t.apply(&mut inv, InvOp::Fit { part: r, gun }, None).unwrap();
    let g = inv.bag_grid().unwrap();
    assert_eq!(
        g.at(3, 2, &t.d.inventory, &t.d).map(|p| p.item.kind.clone()),
        Some(ItemKind::Part("optic_holo".into()))
    );
    // 3. Too big for the cell it came from (a 2 x 1 3x scope out, a 1 x 1 holo in): the first free place, the bay.
    let mut inv = worn(&mut t);
    let gun = inv.port(Port::Primary).unwrap().uid;
    let three = part(&mut t, "optic_3x");
    let x3 = three.uid;
    inv.bay.place(three, 0, 0, false, &t.d.inventory, &t.d).unwrap_or_else(|_| panic!());
    t.apply(&mut inv, InvOp::Fit { part: x3, gun }, None).unwrap();
    assert_eq!(optic(&inv).as_deref(), Some("optic_3x"));
    let mut cont = Grid::new(1, 1);
    let holo_in = inv.bay.items.iter().find(|p| p.item.kind == ItemKind::Part("optic_holo".into())).map(|p| p.item.uid);
    assert!(holo_in.is_some(), "the holo went to the bay");
    let red = part(&mut t, "optic_reddot");
    let r = red.uid;
    cont.place(red, 0, 0, false, &t.d.inventory, &t.d).unwrap_or_else(|_| panic!());
    let seen = vec![r];
    t.apply(&mut inv, InvOp::Fit { part: r, gun }, Some(Open { grid: &mut cont, seen: &seen })).unwrap();
    assert_eq!(optic(&inv).as_deref(), Some("optic_reddot"));
    assert!(cont.items.is_empty(), "the 3x does not fit the red dot's 1 x 1 cell");
    assert!(inv.bay.items.iter().any(|p| p.item.kind == ItemKind::Part("optic_3x".into())), "so it is in the bay");
    // 4. Nowhere to go: the ground.
    let mut inv = worn(&mut t);
    let gun = inv.port(Port::Primary).unwrap().uid;
    inv.bay = Grid::new(0, 0);
    let three = part(&mut t, "optic_3x");
    let x3 = three.uid;
    let mut cont = Grid::new(2, 1);
    cont.place(three, 0, 0, false, &t.d.inventory, &t.d).unwrap_or_else(|_| panic!());
    let seen = vec![x3];
    t.apply(&mut inv, InvOp::Fit { part: x3, gun }, Some(Open { grid: &mut cont, seen: &seen })).unwrap();
    // the holo went back to the 3x's cells in the container (it fits there)
    assert_eq!(cont.items.len(), 1);
    let mut cont = Grid::new(1, 1);
    let red = part(&mut t, "optic_reddot");
    let r = red.uid;
    cont.place(red, 0, 0, false, &t.d.inventory, &t.d).unwrap_or_else(|_| panic!());
    let seen = vec![r];
    let out = t.apply(&mut inv, InvOp::Fit { part: r, gun }, Some(Open { grid: &mut cont, seen: &seen })).unwrap();
    assert_eq!(out.dropped.iter().map(|i| i.kind.clone()).collect::<Vec<_>>(), [ItemKind::Part("optic_3x".into())]);
    // a part that does not fit the gun is refused, and nothing moves
    let wren_dot = part(&mut t, "optic_pistol_dot");
    let w = wren_dot.uid;
    let mut cont = Grid::new(1, 1);
    cont.place(wren_dot, 0, 0, false, &t.d.inventory, &t.d).unwrap_or_else(|_| panic!());
    let seen = vec![w];
    let r = t.apply(&mut inv, InvOp::Fit { part: w, gun }, Some(Open { grid: &mut cont, seen: &seen }));
    assert_eq!(r, Err(Refusal::WrongPlace));
    assert_eq!(cont.items.len(), 1);
}

/// A magazine dropped on a worn gun becomes its loaded one; the old one goes where the new came from.
#[test]
fn a_magazine_dropped_on_a_worn_gun_is_loaded() {
    let mut t = T::new();
    let mut inv = t.inv();
    inv.bay = Grid::new(4, 2);
    let gun = t.gun("ar7_mako");
    let g = gun.uid;
    t.stow(&mut inv, gun).unwrap();
    let (m1, m2) = (t.mag("mag_30", 30), t.mag("mag_30", 5));
    let (a, b) = (m1.uid, m2.uid);
    t.stow(&mut inv, m1).unwrap();
    assert_eq!(inv.loaded[0], None, "a picked-up magazine is not loaded by itself");
    t.apply(&mut inv, InvOp::Fit { part: a, gun: g }, None).unwrap();
    assert_eq!(inv.loaded[0], Some(0), "loaded from its pouch");
    inv.bay.place(m2, 0, 0, true, &t.d.inventory, &t.d).unwrap_or_else(|_| panic!());
    t.apply(&mut inv, InvOp::Fit { part: b, gun: g }, None).unwrap();
    assert_eq!(inv.pouches[0].as_ref().map(|i| i.uid), Some(b), "the new one in the loaded pouch");
    assert_eq!(inv.bay.items.first().map(|p| p.item.uid), Some(a), "the old one where the new came from");
}

#[test]
fn the_inventory_round_trips_through_ron() {
    let mut t = T::new();
    let mut inv = t.inv();
    let g = t.gun("ar7_mako");
    let m = t.mag("mag_30", 9);
    for i in [g, m] {
        t.stow(&mut inv, i).unwrap();
    }
    let text = ron::to_string(&inv).unwrap();
    assert_eq!(ron::from_str::<RaidInv>(&text).unwrap(), inv);
}

/// A life's inventory from its loadout: the guns in their ports, each gun's first magazine loaded in a pouch, the kit in
/// the MED sockets, the throwables in THROW, the shield tank in its port; what the hip kit cannot take goes to the bay.
#[test]
fn a_life_starts_with_its_loadout_as_items() {
    let t = T::new();
    let l = crate::player::Loadout::default_for(&t.d, crate::data::Mode::Range);
    let rules = t.rules();
    let mut uids = UidGen::default();
    let r = RaidInv::from_loadout(&l, &rules, &mut uids, (1, 2));
    let weapon = |p: Port| match r.port(p).map(|i| &i.kind) {
        Some(ItemKind::Gun { weapon, mag: None, .. }) => Some(weapon.as_str()),
        _ => None,
    };
    assert_eq!(weapon(Port::Primary), Some("ar7_mako"));
    assert_eq!(weapon(Port::Sidearm), Some("fp57_wren"));
    assert_eq!(r.loaded, [Some(0), None, Some(1)], "each gun's first magazine, loaded");
    assert!(r.med.iter().all(Option::is_some), "the kit fills the hip kit's MED sockets");
    assert_eq!(r.port(Port::Tank).map(|i| &i.kind), Some(&ItemKind::Tank(l.tank.grade)), "the default tank");
    assert!(r.bay.used_cells(&t.d.inventory, &t.d) > 0, "spare magazines in the bay");
    let mut uids2 = UidGen::default();
    assert_eq!(RaidInv::from_loadout(&l, &rules, &mut uids2, (1, 2)), r, "the same every time");
}

/// The quick access upgrades: swapping one for another keeps what lies in its storage where the new one reaches it, and
/// is refused where it does not.
#[test]
fn a_quick_access_swap_keeps_what_still_fits() {
    let mut t = T::new();
    let mut inv = t.inv();
    let field = t.item(ItemKind::Rig("rig_patrol".into()), 1);
    t.stow(&mut inv, field).unwrap();
    let gauze = t.item(ItemKind::Heal("gauze".into()), 1);
    let g = gauze.uid;
    inv.rig_grid.place(gauze, 1, 1, false, &t.d.inventory, &t.d).unwrap_or_else(|_| panic!());
    let wear = |t: &mut T, inv: &mut RaidInv, id: &str| {
        let next = t.item(ItemKind::Rig(id.into()), 1);
        let uid = next.uid;
        let mut ground = Grid::new(4, 4);
        ground.place(next, 0, 0, false, &t.d.inventory, &t.d).unwrap_or_else(|_| panic!());
        let to = Place::Port(Port::Rig);
        t.apply(inv, InvOp::Move { uid, to }, Some(Open { grid: &mut ground, seen: &[uid] })).map(|_| ())
    };
    assert!(wear(&mut t, &mut inv, "rig_assault").is_err(), "no storage for the gauze");
    assert_eq!((inv.rig_grid.w, inv.rig_grid.h), (2, 2), "left as it was");
    wear(&mut t, &mut inv, "rig_courier").unwrap();
    assert_eq!((inv.rig_grid.w, inv.rig_grid.h), (4, 2));
    assert_eq!(inv.rig_grid.find(g).map(|p| (p.x, p.y)), Some((1, 1)));
}

/// Every quick access upgrade beats the frame's own pockets, fits the inventory screen (inventory.ron `rigs`), and none
/// is better than another at everything.
#[test]
fn quick_access_upgrades_are_choices_that_fit_the_screen() {
    let d = GameData::embedded();
    let (hip, rigs) = (d.inventory.hip_kit, &d.inventory.rigs);
    let of = |r: &RigSpec| {
        let (w, h) = r.pouch.unwrap_or((0, 0));
        [r.mags, r.med, r.throw, w * h]
    };
    for r in rigs {
        let (w, h) = r.pouch.unwrap_or((0, 0));
        assert!(r.mags >= hip.mags && r.med >= hip.med && r.throw >= hip.throw, "{}", r.id);
        assert!(r.med + r.throw <= 8 && r.mags + w <= 6 && h <= 2, "{} fits the screen", r.id);
    }
    // the starter one is the only one the others may beat outright
    for a in rigs.iter().filter(|r| r.id != "rig_sling") {
        for b in rigs.iter().filter(|r| r.id != a.id) {
            assert!(of(a).iter().zip(of(b)).any(|(x, y)| *x > y), "{} is never better than {}", a.id, b.id);
        }
    }
}

/// The spare shields: a thin port goes in one, a denser one does not; loot fills the main place first; the battle royale
/// has none; and they work in a raid only.
#[test]
fn spare_shields_take_thin_ports_in_a_raid() {
    let d = GameData::embedded();
    let rules = Rules { data: &d, frame: d.frame("standard"), primary2: true, sidearm: true, loose: false };
    let mut uids = UidGen::default();
    let mut inv = RaidInv::new(&d.inventory, (1, 2));
    for g in [4, 2, 1, 4] {
        inv.stow(Item::new(uids.fresh(), ItemKind::Tank(g)), &rules, &mut uids).unwrap();
    }
    let worn = |inv: &RaidInv| {
        Port::SHIELDS.map(|p| match inv.port(p).map(|i| &i.kind) {
            Some(ItemKind::Tank(g)) => *g,
            _ => 0,
        })
    };
    assert_eq!(worn(&inv), [4, 2, 1], "the second dense one is in a pocket");
    let mut base = crate::player::Loadout::default_for(&d, crate::data::Mode::Tdm);
    let spares =
        |base: &crate::player::Loadout| crate::inventory::gear::loadout_of(&inv, base, &d).0.tanks().map(|t| t.grade);
    assert_eq!(spares(&base), [4, 0, 0], "deathmatch: the one shield");
    base.raid = true;
    assert_eq!(spares(&base), [4, 2, 1]);
    let mut only_dense = RaidInv::new(&d.inventory, (1, 2));
    for _ in 0..2 {
        only_dense.stow(Item::new(uids.fresh(), ItemKind::Tank(3)), &rules, &mut uids).unwrap();
    }
    assert_eq!(worn(&only_dense), [3, 0, 0]);
    let loose = Rules { loose: true, ..rules };
    let mut royale = RaidInv::new(&d.inventory, (1, 2));
    for _ in 0..2 {
        royale.stow(Item::new(uids.fresh(), ItemKind::Tank(1)), &loose, &mut uids).unwrap();
    }
    assert_eq!(worn(&royale), [1, 0, 0]);
}

/// A robot's things saved before there were spare shields (six gear ports) still read.
#[test]
fn things_saved_with_six_ports_still_read() {
    let d = GameData::embedded();
    let mut uids = UidGen::default();
    let mut inv = RaidInv::new(&d.inventory, (1, 2));
    inv.ports[Port::Tank.index()] = Some(Item::new(uids.fresh(), ItemKind::Tank(3)));
    let text = ron::to_string(&inv).unwrap();
    let old = text.replacen(",None,None),pouches", "),pouches", 1);
    assert_ne!(old, text, "the last two ports are left out: {text}");
    assert_eq!(ron::from_str::<RaidInv>(&old).unwrap(), inv);
    assert_eq!(ron::from_str::<RaidInv>(&text).unwrap(), inv);
}

/// A part comes off a gun into the container (`away`) or the player's own space; the stock and the magazine stay on, and
/// so does a part there is no room for.
#[test]
fn a_part_comes_off_where_the_slot_may_stay_empty() {
    use AttachmentCategory::{Mag, Side, Stock, Under};
    let mut t = T::new();
    let mut inv = t.inv();
    let gun = t.gun("ar7_mako");
    let uid = gun.uid;
    t.stow(&mut inv, gun).unwrap();
    let on = |inv: &RaidInv, id: &str| match &inv.port(Port::Primary).unwrap().kind {
        ItemKind::Gun { parts, .. } => parts.iter().any(|p| p == id),
        _ => false,
    };
    let mut cont = Grid::new(4, 3);
    for (id, away) in [("grip_t2", true), ("laser", false)] {
        let part = t.item(ItemKind::Part(id.into()), 1);
        let p = part.uid;
        inv.bay.place(part, 0, 0, false, &t.d.inventory, &t.d).unwrap_or_else(|_| panic!());
        t.apply(&mut inv, InvOp::Fit { part: p, gun: uid }, None).unwrap();
        assert!(on(&inv, id) && inv.bay.items.is_empty());
        let cat = if away { Under } else { Side };
        let seen = Vec::new();
        let op = InvOp::TakeOff { gun: uid, cat, away };
        let out = t.apply(&mut inv, op, Some(Open { grid: &mut cont, seen: &seen })).unwrap();
        assert!(!on(&inv, id) && out.gear && out.container == away);
        let into = if away { &cont } else { &inv.bay };
        assert_eq!(into.items.iter().map(|i| i.item.kind.clone()).collect::<Vec<_>>(), [ItemKind::Part(id.into())]);
        assert_eq!(t.apply(&mut inv, op, None), Err(Refusal::Gone), "it is off already");
    }
    for cat in [Stock, Mag] {
        assert_eq!(t.apply(&mut inv, InvOp::TakeOff { gun: uid, cat, away: false }, None), Err(Refusal::WrongPlace));
    }
    // No room anywhere: it stays on.
    let laser = inv.bay.items[0].item.uid;
    t.apply(&mut inv, InvOp::Fit { part: laser, gun: uid }, None).unwrap();
    for k in ["gauze", "field_dressing"].into_iter().cycle().take(40) {
        let filler = t.item(ItemKind::Heal(k.into()), 1);
        for g in [&mut inv.bay, &mut inv.rig_grid] {
            if let Some((x, y, r)) = g.first_fit((1, 1), &t.d.inventory, &t.d) {
                let _ = g.place(filler.clone(), x, y, r, &t.d.inventory, &t.d);
                break;
            }
        }
    }
    let before = inv.clone();
    assert_eq!(t.apply(&mut inv, InvOp::TakeOff { gun: uid, cat: Side, away: false }, None), Err(Refusal::NoRoom));
    assert!(on(&inv, "laser") && inv == before);
}
