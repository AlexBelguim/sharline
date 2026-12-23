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

/// Fuel burns per raid and only in what runs; out of fuel stops the machines and loses nothing.
#[test]
fn fuel_burns_per_raid() {
    let f = SiteFile::ship();
    let burn = f.machine("furnace").unwrap().levels[0].fuel["scrap"];
    let (mut s, mut have) = (Site::default(), rich());
    let fire = s.build(f, &mut have, "furnace", (1, 1), false).unwrap();
    let made = s.build(f, &mut have, "constructor", (-4, -4), false).unwrap();
    have = stock(&[("scrap", burn)]);
    assert!(s.raid_over(f, &mut have).is_empty());
    assert_eq!(have["scrap"], 0);
    // switched off, it keeps the load it has
    s.switch(fire, false).unwrap();
    assert!(s.raid_over(f, &mut have).is_empty());
    s.switch(fire, true).unwrap();
    assert_eq!(s.power(f).running, [fire, made]);
    assert_eq!(s.raid_over(f, &mut have), [fire]);
    assert_eq!((s.power(f).made, s.machines.len()), (0, 2));
    assert!(matches!(s.refuel(f, &mut have, fire), Err(No::Short(_))));
    have = stock(&[("scrap", burn)]);
    s.refuel(f, &mut have, fire).unwrap();
    assert_eq!(s.power(f).running, [fire, made]);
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
    });
    let back: Site = ron::from_str(&ron::to_string(&s).unwrap()).unwrap();
    assert_eq!(back, s);
    assert_eq!(back.power(f).made, 10);
}
