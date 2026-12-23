use super::*;

fn stock(items: &[(&str, u32)]) -> Stock {
    items.iter().map(|(id, n)| (id.to_string(), *n)).collect()
}

fn rich() -> Stock {
    stock(&[("scrap", 999), ("machine_part", 99), ("control_core", 99), ("beam_coil", 99)])
}

#[test]
fn the_ships_file_is_sound() {
    let data = GameData::embedded();
    SiteFile::ship().validate(&data).unwrap();
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/data");
    assert_eq!(&SiteFile::load_dir(&dir, &data).unwrap(), SiteFile::ship());
}

/// Each level asks for the material its areas give, so a level cannot be reached from easier areas alone.
#[test]
fn each_level_asks_for_its_own_material() {
    let f = SiteFile::ship();
    for (level, id) in [(2, "machine_part"), (3, "control_core"), (4, "beam_coil")] {
        assert!(f.levels[level - 1].needs.contains_key(id), "level {level}");
        assert!(f.levels[..level - 1].iter().all(|l| !l.needs.contains_key(id)), "{id} before level {level}");
    }
}

#[test]
fn machines_stand_on_the_floor_clear_of_each_other_and_the_jar() {
    let f = SiteFile::ship();
    let (mut s, mut have) = (Site::default(), rich());
    // the floor is -4..4, the jar -1..1
    assert_eq!(s.build(f, &mut have, "furnace", (0, 0), false), Err(No::Room), "on the jar");
    assert_eq!(s.build(f, &mut have, "furnace", (3, 0), false), Err(No::Room), "over the edge");
    assert_eq!(s.build(f, &mut have, "furnace", (-5, 0), false), Err(No::Room), "off the floor");
    let a = s.build(f, &mut have, "furnace", (1, 0), false).unwrap();
    assert_eq!(s.build(f, &mut have, "coil", (2, 1), false), Err(No::Room), "on the furnace");
    let b = s.build(f, &mut have, "coil", (3, 1), false).unwrap();
    assert_ne!(a, b);
    assert_eq!(s.on_square(f, 2, 1).map(|m| m.id), Some(a));
    assert_eq!(s.on_square(f, 0, 0), None);
    // 2 x 3 upright does not fit under the ceiling where the turned one does
    assert!(!s.fits(f, "constructor", (-4, 2), false, None));
    assert!(s.fits(f, "constructor", (-4, 2), true, None));
    // not onto the coil, but onto squares it stands on itself
    assert_eq!(s.shift(f, a, (2, 0), false), Err(No::Room));
    s.shift(f, a, (1, -1), false).unwrap();
}

#[test]
fn building_pays_all_or_nothing() {
    let f = SiteFile::ship();
    let l = &f.machine("furnace").unwrap().levels[0];
    let price = l.needs["scrap"] + l.fuel["scrap"];
    let (mut s, mut have) = (Site::default(), stock(&[("scrap", price - 1)]));
    assert_eq!(s.build(f, &mut have, "furnace", (1, 1), false), Err(No::Short(stock(&[("scrap", 1)]))));
    assert_eq!((have["scrap"], s.machines.len()), (price - 1, 0));
    have.insert("scrap".into(), price);
    s.build(f, &mut have, "furnace", (1, 1), false).unwrap();
    assert_eq!(have["scrap"], 0);
}

#[test]
fn no_machine_is_above_the_jar() {
    let f = SiteFile::ship();
    let (mut s, mut have) = (Site::default(), rich());
    let id = s.build(f, &mut have, "furnace", (1, 1), false).unwrap();
    assert_eq!(s.upgrade(f, &mut have, id), Err(No::Level(2)));
    s.upgrade_main(f, &mut have).unwrap();
    assert_eq!(s.floor(f), 10);
    s.upgrade(f, &mut have, id).unwrap();
    assert_eq!(s.machine(id).unwrap().level, 2);
    while s.upgrade_main(f, &mut have).is_ok() {}
    assert_eq!(s.level as usize, f.levels.len());
    assert_eq!(s.upgrade_main(f, &mut have), Err(No::Top));
}

#[test]
fn taking_a_machine_down_gives_back_what_it_cost() {
    let f = SiteFile::ship();
    let (mut s, mut have) = (Site::default(), rich());
    s.upgrade_main(f, &mut have).unwrap();
    let before = have.clone();
    let id = s.build(f, &mut have, "furnace", (1, 1), false).unwrap();
    s.upgrade(f, &mut have, id).unwrap();
    s.take_down(f, &mut have, id).unwrap();
    let burned = f.machine("furnace").unwrap().levels[0].fuel["scrap"];
    assert_eq!(have["scrap"], before["scrap"] - burned, "all but the fuel");
    assert_eq!(have["machine_part"], before["machine_part"]);
    assert!(s.machines.is_empty());
    assert_eq!(s.take_down(f, &mut have, id), Err(No::Unknown));
}

/// What stands keeps its squares when the floor grows.
#[test]
fn a_bigger_floor_moves_nothing() {
    let f = SiteFile::ship();
    let (mut s, mut have) = (Site::default(), rich());
    s.build(f, &mut have, "coil", (-4, -4), false).unwrap();
    s.upgrade_main(f, &mut have).unwrap();
    assert!(s.on_square(f, -4, -4).is_some());
    assert!(s.fits(f, "coil", (-5, -5), false, None));
}

#[test]
fn power_goes_round_in_building_order() {
    let f = SiteFile::ship();
    let (mut s, mut have) = (Site::default(), rich());
    let first = s.build(f, &mut have, "constructor", (-4, -4), false).unwrap();
    assert_eq!(s.power(f), Power { made: 0, used: 0, wanted: 6, running: vec![] }, "nothing makes power yet");
    let fire = s.build(f, &mut have, "furnace", (1, 1), false).unwrap();
    let second = s.build(f, &mut have, "constructor", (-4, 0), false).unwrap();
    let p = s.power(f);
    assert_eq!((p.made, p.used, p.wanted), (10, 6, 12));
    assert_eq!(p.running, [fire, first]);
    s.switch(first, false).unwrap();
    assert_eq!(s.power(f).running, [fire, second]);
}

const H: u64 = 3600;

/// A furnace and a still, both level 1, with `scrap` left. The furnace's first load is in.
fn small(scrap: u32) -> (Site, Stock, u32, u32) {
    let f = SiteFile::ship();
    let (mut s, mut have) = (Site::default(), rich());
    let fire = s.build(f, &mut have, "furnace", (1, 1), false).unwrap();
    let still = s.build(f, &mut have, "vial_still", (-4, -4), false).unwrap();
    assert!(!s.pass(f, &mut have, 1000, 1), "the clock starts");
    (s, stock(&[("scrap", scrap)]), fire, still)
}

fn made(s: &Site, id: u32) -> u32 {
    s.machine(id).unwrap().ready.iter().map(|j| j.n).sum()
}

#[test]
fn a_queue_is_paid_at_once_and_worked_off_in_time() {
    let f = SiteFile::ship();
    let (mut s, mut have, _, still) = small(8);
    for _ in 0..2 {
        s.queue(f, &mut have, still, "vial_1", None).unwrap();
    }
    assert_eq!(have["scrap"], 4);
    assert_eq!(f.work_left(s.machine(still).unwrap()) as u64, 2 * H);
    assert!(!s.pass(f, &mut have, 1000 + H / 2, 1));
    assert_eq!((made(&s, still), s.machine(still).unwrap().done as u64), (0, H / 2));
    assert!(s.pass(f, &mut have, 1000 + H, 1));
    assert_eq!(made(&s, still), 1);
    // a raid: ten minutes are an hour's work
    assert!(s.pass(f, &mut have, 1000 + H + 600, f.raid_speed));
    assert_eq!((made(&s, still), s.busy()), (2, false));
    let jobs = s.collect(still);
    let got = f.grants(&GameData::embedded(), "vial_still", &jobs);
    assert_eq!(got, [Grant { item: ItemDef::Heal("vial_1".into()), count: 4 }]);
    assert!(s.collect(still).is_empty(), "once");
}

/// One long absence comes to the same as many short looks.
#[test]
fn time_away_is_the_same_in_one_go() {
    let f = SiteFile::ship();
    let (mut s, mut have, ..) = small(40);
    let press = s.build(f, &mut rich(), "ammo_press", (-4, 1), false).unwrap();
    for i in 0..5 {
        s.queue(f, &mut have, 2, "vial_1", None).unwrap();
        let class = if i < 2 { WeaponClass::Smg } else { WeaponClass::Dmr };
        s.queue(f, &mut have, press, "standard", Some(class)).unwrap();
    }
    let (mut t, mut left) = (s.clone(), have.clone());
    s.pass(f, &mut have, 1000 + 4 * H, 1);
    for i in 1..=4 * 60 {
        t.pass(f, &mut left, 1000 + i * 60, 1);
    }
    assert_eq!((&s, &have), (&t, &left));
    assert_eq!((made(&s, 2), made(&s, press)), (4, 4));
    assert_eq!(have["scrap"], 40 - 20 - 2, "two loads used up, and the third is in");
}

#[test]
fn fuel_burns_only_while_something_is_made() {
    let f = SiteFile::ship();
    let (mut s, mut have, fire, still) = small(6);
    s.pass(f, &mut have, 1000 + 1000 * H, 1);
    assert_eq!((have["scrap"], s.machine(fire).unwrap().burnt), (6, 0), "nothing to make");
    // three hours of work on the load that is in, which lasts two
    let now = 1000 + 1000 * H;
    for _ in 0..3 {
        s.queue(f, &mut have, still, "vial_1", None).unwrap();
    }
    assert_eq!(have["scrap"], 0);
    s.pass(f, &mut have, now + 100 * H, 1);
    assert_eq!((made(&s, still), s.machine(fire).unwrap().lit), (2, false));
    assert_eq!((s.power(f).made, s.busy()), (0, true), "it waits");
    assert!(matches!(s.refuel(f, &mut have, fire), Err(No::Short(_))));
    // scrap came home: it goes on by itself, from there
    have.insert("scrap".into(), 1);
    s.pass(f, &mut have, now + 100 * H + 60, 1);
    assert_eq!((have["scrap"], made(&s, still), s.machine(still).unwrap().done), (0, 2, 60));
}

#[test]
fn no_power_or_switched_off_loses_no_progress() {
    let f = SiteFile::ship();
    let (mut s, mut have, _, still) = small(9);
    s.queue(f, &mut have, still, "vial_1", None).unwrap();
    s.pass(f, &mut have, 1000 + 600, 1);
    s.switch(still, false).unwrap();
    s.pass(f, &mut have, 1000 + 9 * H, 1);
    assert_eq!(s.machine(still).unwrap().done, 600);
    s.switch(still, true).unwrap();
    // a clock set back does no harm, and starts from there
    s.pass(f, &mut have, 50, 1);
    s.pass(f, &mut have, 50 + 600, 1);
    assert_eq!(s.machine(still).unwrap().done, 1200);
}

#[test]
fn a_queue_holds_twelve_hours() {
    let f = SiteFile::ship();
    let (mut s, mut have, _, still) = small(99);
    for _ in 0..f.queue_h {
        s.queue(f, &mut have, still, "vial_1", None).unwrap();
    }
    let before = have.clone();
    assert_eq!(s.queue(f, &mut have, still, "vial_1", None), Err(No::Full));
    assert_eq!(s.queue(f, &mut have, still, "vial_2", None), Err(No::Machine(2)));
    assert_eq!(s.queue(f, &mut have, still, "standard", None), Err(No::Unknown));
    assert_eq!(have, before);
    s.cancel(f, &mut have, still).unwrap();
    assert_eq!(have["scrap"], before["scrap"] + 2);
    // rounds are for a gun that takes them
    let press = s.build(f, &mut have, "ammo_press", (-4, 1), false).unwrap();
    assert_eq!(s.queue(f, &mut have, press, "standard", None), Err(No::Unknown));
    assert_eq!(s.queue(f, &mut have, press, "standard", Some(WeaponClass::Launcher)), Err(No::Unknown));
    s.queue(f, &mut have, press, "standard", Some(WeaponClass::Smg)).unwrap();
    let data = GameData::embedded();
    let got = f.grants(&data, "ammo_press", &s.machine(press).unwrap().jobs);
    assert_eq!(got[0].count, data.inventory.rounds_stack[&WeaponClass::Smg] as u32, "a full stack");
}

#[test]
fn taking_a_machine_down_gives_its_queue_back() {
    let f = SiteFile::ship();
    let (mut s, mut have, _, still) = small(20);
    for _ in 0..3 {
        s.queue(f, &mut have, still, "vial_1", None).unwrap();
    }
    s.take_down(f, &mut have, still).unwrap();
    assert_eq!(have["scrap"], 20 + f.machine("vial_still").unwrap().levels[0].needs["scrap"]);
}

/// The first evening: a new player's ship is worth something after one good raid.
#[test]
fn a_first_still_is_cheap() {
    let f = SiteFile::ship();
    let mut have = stock(&[("scrap", 15)]);
    let mut s = Site::default();
    s.build(f, &mut have, "furnace", (1, 1), false).unwrap();
    let still = s.build(f, &mut have, "vial_still", (-4, -4), false).unwrap();
    s.queue(f, &mut have, still, "vial_1", None).unwrap();
}

/// A saved site comes back as it was, and a machine this build does not know stays without stopping the rest.
#[test]
fn a_site_is_saved_and_read_back() {
    let f = SiteFile::ship();
    let (mut s, mut have) = (Site::default(), rich());
    s.build(f, &mut have, "furnace", (1, 1), true).unwrap();
    s.machines.push(Machine {
        id: 9,
        kind: "moon_press".into(),
        level: 1,
        at: (-4, -4),
        turned: false,
        on: true,
        lit: true,
        burnt: 0,
        jobs: vec![Job { recipe: "moon".into(), class: None, n: 2 }],
        done: 5,
        ready: vec![],
    });
    let back: Site = ron::from_str(&ron::to_string(&s).unwrap()).unwrap();
    assert_eq!(back, s);
    assert_eq!(back.power(f).made, 10);
    assert!(back.working(f).is_empty());
    // one saved before machines made anything
    let old = r#"(level:1,machines:[(id:1,kind:"furnace",level:1,at:(1,1),on:true,lit:true)],last:1)"#;
    let old: Site = ron::from_str(old).unwrap();
    assert_eq!((old.power(f).made, old.time), (10, 0));
}

/// What the ship still needs: the price of everything that can be done next, less what is in the stash.
#[test]
fn it_wants_what_the_next_steps_cost() {
    let f = SiteFile::ship();
    let mut s = Site::default();
    // nothing stands yet: the jar's next level, and one of every machine it opens
    let steps = s.steps(f);
    assert_eq!(steps[0], Step { kind: None, level: 2, needs: f.levels[1].needs.clone() });
    assert_eq!(steps.len(), 1 + f.machines.iter().filter(|m| m.opens == 1).count());
    let all = steps.iter().map(|s| s.needs["scrap"]).sum::<u32>();
    let wants = s.wants(f, &stock(&[("scrap", 5)]));
    assert_eq!(wants, stock(&[("scrap", all - 5), ("machine_part", f.levels[1].needs["machine_part"])]));
    // a coil that stands is not asked for again, and cannot go up before the jar does
    s.build(f, &mut rich(), "coil", (2, 2), false).unwrap();
    assert!(s.steps(f).iter().all(|s| s.kind.as_deref() != Some("coil")));
    s.upgrade_main(f, &mut rich()).unwrap();
    let coil = s.steps(f).into_iter().find(|s| s.kind.as_deref() == Some("coil")).unwrap();
    assert_eq!((coil.level, &coil.needs), (2, &f.machine("coil").unwrap().levels[1].needs));
    assert!(s.wants(f, &rich()).is_empty(), "enough of everything");
}
