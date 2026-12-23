use super::*;

fn stash(items: &[(&str, u32)], data: &GameData) -> Stash {
    let mut s = Stash::default();
    s.work(data, |_, have| have.extend(items.iter().map(|(id, n)| (id.to_string(), *n))));
    s
}

#[test]
fn every_picture_is_there() {
    let file = SiteFile::ship();
    assert!(file.levels.len() <= TILES.len(), "a deck for each jar level");
    let mut want: Vec<String> = (1..=file.levels.len()).map(|i| format!("deck_{i}.jpg")).collect();
    want.extend(["jar.png".into(), "square.png".into()]);
    for m in &file.machines {
        assert!(LOOKS.iter().any(|l| l.0 == m.id), "{} has no look", m.id);
        want.extend([format!("{}.png", m.id), format!("{}_turned.png", m.id)]);
    }
    for f in want {
        assert!(crate::config::assets_root().join("ui/ship").join(&f).is_file(), "{f}");
    }
}

/// The deck and everything on it stay left of the words, at every jar level.
#[test]
fn every_floor_fits_beside_the_words() {
    for (l, tile) in SiteFile::ship().levels.iter().zip(TILES) {
        let half = l.floor as f32 * tile / 2.0;
        assert!(DECK_AT.x - half > 0.0 && DECK_AT.x + half < DECK_W, "{} squares", l.floor);
        assert!(DECK_AT.y + half / 2.0 < STAGE.y);
    }
}

#[test]
fn a_square_is_found_where_it_is_drawn() {
    let deck = Deck { floor: 8, tile: 140.0 };
    for x in -4..4i8 {
        for y in -4..4i8 {
            assert_eq!(deck.square(deck.at(x as f32 + 0.5, y as f32 + 0.5)), Some((x, y)));
        }
    }
    assert_eq!(deck.square(deck.at(4.1, 0.0)), None);
}

#[test]
fn the_pointer_finds_the_nearest_machine_by_its_body() {
    let data = GameData::embedded();
    let f = SiteFile::ship();
    let mut s = stash(&[("scrap", 99)], &data);
    let id = s.work(&data, |s, have| s.build(f, have, "furnace", (1, 1), false)).unwrap();
    let deck = Deck::of(f, s.ship());
    let mid = deck.at(2.0, 2.0);
    assert_eq!(hit(f, s.ship(), mid), Some(Pick::Machine(id)));
    assert_eq!(hit(f, s.ship(), mid - Vec2::Y * deck.tile), Some(Pick::Machine(id)), "its top, over the jar's squares");
    assert_eq!(hit(f, s.ship(), deck.at(0.0, 0.0) - Vec2::Y * 200.0), Some(Pick::Jar));
    assert_eq!(hit(f, s.ship(), deck.at(-3.5, 3.5)), None);
}

#[test]
fn what_is_nearer_is_drawn_later() {
    let data = GameData::embedded();
    let f = SiteFile::ship();
    let mut s = stash(&[("scrap", 99)], &data);
    let ids = s.work(&data, |s, have| {
        [("coil", (2, 2)), ("furnace", (-4, -4)), ("constructor", (1, -3))]
            .map(|(k, at)| s.build(f, have, k, at, false).unwrap())
    });
    let order: Vec<Pick> = things(f, s.ship()).iter().map(|t| t.pick).collect();
    let at = |p| order.iter().position(|o| *o == p).unwrap();
    assert_eq!(order.len(), 4);
    assert!(at(Pick::Machine(ids[1])) < at(Pick::Jar));
    assert!(at(Pick::Machine(ids[2])) < at(Pick::Machine(ids[0])));
    assert_eq!(at(Pick::Machine(ids[0])), 3);
}

/// From the first click to a furnace that stands: the shop, the square, the price paid.
#[test]
fn building_a_furnace_from_the_page() {
    let data = GameData::embedded();
    let f = SiteFile::ship();
    let mut s = stash(&[("scrap", 12)], &data);
    let mut v = View::default();
    let open = v.main(f, s.ship()).unwrap();
    assert!(!act(open, &mut v, &mut s, &data, f));
    let choose = v.sides(f)[0];
    act(choose, &mut v, &mut s, &data, f);
    assert_eq!(v.mode, Mode::Place(0));
    v.square = Some((0, 0));
    assert!(!act(Act::Put, &mut v, &mut s, &data, f), "on the jar");
    assert_eq!((v.note.as_str(), v.mode), ("It does not fit there", Mode::Place(0)));
    v.square = Some((2, 2));
    assert!(act(Act::Put, &mut v, &mut s, &data, f));
    assert_eq!(s.stock()["scrap"], 12 - first_price(&f.machines[0])["scrap"]);
    assert!(matches!((v.mode, v.picked), (Mode::Look, Some(Pick::Machine(_)))));
    // moved, switched off and taken down again
    act(Act::Move, &mut v, &mut s, &data, f);
    v.square = Some((-3, -3));
    assert!(act(Act::Put, &mut v, &mut s, &data, f));
    assert_eq!(s.ship().machines[0].at, (-3, -3));
    assert!(act(Act::Switch, &mut v, &mut s, &data, f));
    assert!(!s.ship().machines[0].on);
    assert!(act(Act::TakeDown, &mut v, &mut s, &data, f));
    assert_eq!((s.ship().machines.len(), v.picked), (0, None));
}

#[test]
fn the_page_says_what_is_missing() {
    let data = GameData::embedded();
    let f = SiteFile::ship();
    let mut s = stash(&[("scrap", 19), ("machine_part", 3)], &data);
    let mut v = View { picked: Some(Pick::Jar), ..default() };
    assert!(!act(Act::Upgrade, &mut v, &mut s, &data, f));
    assert_eq!(v.note, "You still need 1 machine part and 1 scrap");
    assert_eq!((s.stock()["scrap"], s.ship().level), (19, 1));
}

#[test]
fn the_fuel_counts_the_load_that_is_in() {
    let data = GameData::embedded();
    let f = SiteFile::ship();
    let mut s = stash(&[("scrap", 99)], &data);
    assert_eq!(raids_left(f, s.ship(), &s.stock()), None);
    s.work(&data, |s, have| s.build(f, have, "furnace", (1, 1), false)).unwrap();
    let burn = f.machines[0].levels[0].fuel["scrap"];
    let have = |n| Stock::from([("scrap".to_string(), n)]);
    assert_eq!(raids_left(f, s.ship(), &have(0)), Some(1));
    assert_eq!(raids_left(f, s.ship(), &have(burn * 2 + 1)), Some(3));
}
