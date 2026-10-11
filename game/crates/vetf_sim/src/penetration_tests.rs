//! Bullet penetration (DESIGN_DELTAS 69): materials, rounds, thickness, the surface cap, marks and the data.

use super::*;
use crate::data::{AmmoChoice, AmmoKind, GameData};
use crate::movement::collision::{Brush, BrushKind, CollisionWorld};

/// A wall across the X axis, `t` thick, its near face at x = `at`.
fn slab(at: f32, t: f32, phys: Phys) -> Brush {
    Brush::cuboid(Vec3::new(at, -5.0, -5.0), Vec3::new(at + t, 5.0, 5.0), BrushKind::Solid).with_phys(phys)
}

fn world(brushes: impl IntoIterator<Item = Brush>) -> CollisionWorld {
    let mut w = CollisionWorld::default();
    for b in brushes {
        w.push(b);
    }
    w
}

fn ammo(kind: AmmoKind, tier: u8) -> AmmoChoice {
    AmmoChoice { kind, tier }
}

/// A gun's round with an ammo choice.
fn round(d: &GameData, gun: &str, choice: AmmoChoice) -> Round {
    d.penetration.round(gun, choice)
}

fn shoot(d: &GameData, w: &CollisionWorld, dir: Vec3, r: Round) -> PenTrace {
    d.penetration.trace(w, Vec3::ZERO, dir, 50.0, r)
}

const STD: AmmoChoice = AmmoChoice::STANDARD;

/// Every material, at a thickness the map gives it, against a standard 5.56: the thin and soft ones let it through and
/// keep the damage the table says; the structural ones, metal and the ground stop it at their face, whatever the round.
#[test]
fn each_material_passes_or_stops_and_keeps_its_share_of_the_damage() {
    let d = GameData::embedded();
    let rifle = round(&d, "ar7_mako", STD);
    let passes = [
        (Phys::Glass, 0.015),
        (Phys::WoodThin, 0.02),
        (Phys::WoodThick, 0.08),
        (Phys::SheetMetal, 0.01),
        (Phys::Drywall, 0.12),
        (Phys::FoliageThin, 0.5),
        (Phys::FoliageDense, 0.25),
        (Phys::Fabric, 0.3),
        (Phys::Plastic, 0.05),
        (Phys::Water, 0.3),
    ];
    for (phys, t) in passes {
        let tr = shoot(&d, &world([slab(2.0, t, phys)]), Vec3::X, rifle);
        assert!(tr.stop.is_none() && tr.end == 50.0, "{phys:?} {t} m lets a 5.56 through: {tr:?}");
        assert_eq!(tr.through.len(), 1);
        let m = d.penetration.material(phys);
        let kept = 1.0 - ((1.0 - m.exit_mult) + m.loss_per_m * t);
        assert!((tr.damage - kept).abs() < 1e-4, "{phys:?}: {} vs {kept}", tr.damage);
        assert!(tr.damage < 1.0, "{phys:?} costs some damage");
        assert!((tr.through[0].exit - tr.through[0].enter - t).abs() < 1e-4, "{phys:?}: the thickness");
    }
    // The pinned feel: glass almost nothing, an interior wall a big loss.
    assert!((shoot(&d, &world([slab(2.0, 0.015, Phys::Glass)]), Vec3::X, rifle).damage - 0.95).abs() < 1e-4);
    assert!((shoot(&d, &world([slab(2.0, 0.12, Phys::Drywall)]), Vec3::X, rifle).damage - 0.6).abs() < 1e-4);
    let stoppers = [
        Phys::Concrete,
        Phys::Brick,
        Phys::Cladding,
        Phys::MetalHeavy,
        Phys::Soil,
        Phys::Grass,
        Phys::Gravel,
        Phys::Sand,
        Phys::Asphalt,
        Phys::Paving,
    ];
    let strongest = round(&d, "vk50_warden", ammo(AmmoKind::ArmorPiercing, 3));
    for phys in stoppers {
        for r in [rifle, strongest] {
            let tr = shoot(&d, &world([slab(2.0, 0.05, phys)]), Vec3::X, r);
            assert_eq!(tr.end, 2.0, "{phys:?} stops even a .338 AP III at its face");
            assert_eq!(tr.stop, Some((2.0, Vec3::NEG_X)));
            assert!(tr.through.is_empty());
        }
    }
    // Too much of a soft material: the bullet dies inside, where its power runs out (11 - 2 for the surface, at 35 a
    // metre of drywall).
    let tr = shoot(&d, &world([slab(2.0, 0.4, Phys::Drywall)]), Vec3::X, rifle);
    assert!((tr.end - (2.0 + 9.0 / 35.0)).abs() < 1e-4, "{tr:?}");
    assert_eq!(tr.stop, Some((2.0, Vec3::NEG_X)), "its hole is on the face it went in");
    // A car's cabin is one thick sheet-metal volume: it stops everything a sheet does not.
    let cabin = world([slab(2.0, 1.8, Phys::SheetMetal)]);
    assert_eq!(shoot(&d, &cabin, Vec3::X, strongest).stop.map(|s| s.0), Some(2.0));
}

/// The calibres in order (.338 > .50 > 5.56 > 5.7 > 9 mm > pellets, a slug far over a pellet), what each gets through,
/// and AP: more power and less damage lost per surface.
#[test]
fn ap_and_heavier_calibres_go_further_and_lose_less() {
    let d = GameData::embedded();
    let power = |gun: &str, c: AmmoChoice| round(&d, gun, c).power;
    let order = ["vk50_warden", "hc50_mastiff", "ar7_mako", "fp57_wren", "hx9_hornet", "bk12_bison"];
    for w in order.windows(2) {
        assert!(power(w[0], STD) > power(w[1], STD), "{} > {}", w[0], w[1]);
    }
    assert_eq!(power("dm4_heron", STD), power("ar7_mako", STD), "the Heron fires the Mako's 5.56");
    assert!(power("bk12_bison", ammo(AmmoKind::Slug, 1)) > 2.0 * power("bk12_bison", STD), "a slug beats a pellet");
    assert_eq!(power("gl6_bullfrog", STD), 0.0, "40 mm grenades are no bullets");
    for gun in ["ar7_mako", "hx9_hornet", "vk50_warden"] {
        let mut last = round(&d, gun, STD);
        for tier in 1..=3 {
            let ap = round(&d, gun, ammo(AmmoKind::ArmorPiercing, tier));
            assert!(ap.power > last.power && ap.loss < last.loss, "{gun} AP {tier}");
            last = ap;
        }
    }
    let rip = round(&d, "hx9_hornet", ammo(AmmoKind::Rip, 1));
    assert!(rip.power < power("hx9_hornet", STD), "expanding rounds come apart in a wall");

    // One interior wall: the pellets stop, the 9 mm and the 5.56 pass it; AP II keeps more of the damage.
    let wall = world([slab(2.0, 0.12, Phys::Drywall)]);
    let through = |gun: &str, c: AmmoChoice| shoot(&d, &wall, Vec3::X, round(&d, gun, c));
    assert!(through("bk12_bison", STD).stop.is_some(), "pellets stop in drywall");
    assert!(through("bk12_bison", ammo(AmmoKind::Slug, 1)).stop.is_none(), "a slug goes through");
    assert!(through("hx9_hornet", STD).stop.is_none(), "the 9 mm passes one wall straight on");
    let std = through("ar7_mako", STD);
    let ap = through("ar7_mako", ammo(AmmoKind::ArmorPiercing, 2));
    assert!(std.stop.is_none() && ap.stop.is_none());
    assert!((ap.damage - (1.0 - 0.4 * 0.65)).abs() < 1e-4 && ap.damage > std.damage, "{} vs {}", ap.damage, std.damage);
    // Two interior walls: standard 5.56 dies in the second, AP II goes through both.
    let two = world([slab(2.0, 0.12, Phys::Drywall), slab(5.0, 0.12, Phys::Drywall)]);
    let std = shoot(&d, &two, Vec3::X, round(&d, "ar7_mako", STD));
    assert!(std.end > 5.0 && std.end < 5.12 && std.through.len() == 1, "{std:?}");
    let ap = shoot(&d, &two, Vec3::X, round(&d, "ar7_mako", ammo(AmmoKind::ArmorPiercing, 2)));
    assert!(ap.stop.is_none() && ap.through.len() == 2, "{ap:?}");
    assert!((ap.damage - 0.74 * 0.74).abs() < 1e-4);
    // A dense bush: the 5.56 gets through its edge (25 cm), not its middle (1 m); the .338 through more.
    let bush = |t: f32| world([slab(2.0, t, Phys::FoliageDense)]);
    assert!(shoot(&d, &bush(0.25), Vec3::X, round(&d, "ar7_mako", STD)).stop.is_none());
    assert!(shoot(&d, &bush(1.0), Vec3::X, round(&d, "ar7_mako", STD)).stop.is_some());
    assert!(shoot(&d, &bush(0.5), Vec3::X, round(&d, "vk50_warden", STD)).stop.is_none());
}

/// The thickness is how far the bullet travels inside, entry to exit along the ray: a slanted shot through the same
/// board pays more, and may not get through where a straight one does.
#[test]
fn thickness_is_measured_along_the_ray() {
    let d = GameData::embedded();
    let rifle = round(&d, "ar7_mako", STD);
    let board = world([slab(2.0, 0.12, Phys::WoodThick)]);
    let straight = shoot(&d, &board, Vec3::X, rifle);
    assert!(straight.stop.is_none(), "12 cm of beam straight on: 3 + 6 = 9 of 11");
    assert!((straight.through[0].exit - straight.through[0].enter - 0.12).abs() < 1e-4);
    let slant = Vec3::new(1.0, 0.0, 1.0).normalize();
    let slanted = shoot(&d, &board, slant, rifle);
    assert!(slanted.stop.is_some(), "at 45 degrees it is 17 cm: 3 + 8.5 > 11");
    // Where it stops inside: 8 power left after the surface, at 50 a metre.
    let enter = 2.0 * std::f32::consts::SQRT_2;
    assert!((slanted.end - (enter + 8.0 / 50.0)).abs() < 1e-3, "{slanted:?}");
    // A bigger round measures the same 17 cm and gets through.
    let warden = shoot(&d, &board, slant, round(&d, "vk50_warden", STD));
    let crossing = warden.through[0];
    assert!((crossing.exit - crossing.enter - 0.12 * std::f32::consts::SQRT_2).abs() < 1e-3, "{crossing:?}");
}

/// Three surfaces at most: the fourth stops even a bullet that could pay for it, at its face.
#[test]
fn a_bullet_crosses_three_surfaces_at_most() {
    let d = GameData::embedded();
    assert_eq!(d.penetration.max_surfaces, 3);
    let panes = world((0..5).map(|i| slab(2.0 + 2.0 * i as f32, 0.015, Phys::Glass)));
    let tr = shoot(&d, &panes, Vec3::X, round(&d, "vk50_warden", ammo(AmmoKind::ArmorPiercing, 3)));
    assert_eq!(tr.through.len(), 3);
    assert_eq!(tr.end, 8.0);
    assert_eq!(tr.stop, Some((8.0, Vec3::NEG_X)));
    assert!((tr.damage - (1.0 - 0.05 * 0.5_f32).powi(3)).abs() < 1e-4);
    assert!(tr.alive_at(7.9) && !tr.alive_at(8.1));
}

/// Pieces that touch or overlap along the ray (a wall of several volumes, a pane in its frame) are one surface: one
/// surface cost, the hardest piece where they overlap, one count against the cap. A soft lining on a stopping wall
/// stops the bullet at the wall.
#[test]
fn touching_pieces_are_one_surface_and_the_hardest_counts() {
    let d = GameData::embedded();
    let rifle = round(&d, "ar7_mako", STD);
    let pieces = world([slab(2.0, 0.08, Phys::Drywall), slab(2.06, 0.08, Phys::Drywall)]);
    let tr = shoot(&d, &pieces, Vec3::X, rifle);
    assert_eq!(tr.through.len(), 1, "{tr:?}");
    assert!((tr.through[0].exit - 2.14).abs() < 1e-4);
    // A gap under `join_gap_m` joins too; a real gap does not.
    let close = world([slab(2.0, 0.015, Phys::Glass), slab(2.02, 0.015, Phys::Glass)]);
    assert_eq!(shoot(&d, &close, Vec3::X, rifle).through.len(), 1, "5 mm apart: one double pane");
    let apart = world([slab(2.0, 0.015, Phys::Glass), slab(2.035, 0.015, Phys::Glass)]);
    assert_eq!(shoot(&d, &apart, Vec3::X, rifle).through.len(), 2, "2 cm apart: two panes");
    let glued = world([slab(2.0, 0.015, Phys::Glass), slab(2.015, 0.02, Phys::WoodThin)]);
    let tr = shoot(&d, &glued, Vec3::X, rifle);
    assert_eq!(tr.through.len(), 1);
    assert_eq!(tr.through[0].phys, Phys::WoodThin, "the hardest piece names the surface");
    // Plasterboard on concrete: it stops at the concrete, the hole on the board's face.
    let lined = world([slab(2.0, 0.1, Phys::Drywall), slab(2.1, 0.3, Phys::Concrete)]);
    let tr = shoot(&d, &lined, Vec3::X, round(&d, "vk50_warden", ammo(AmmoKind::ArmorPiercing, 3)));
    assert!((tr.end - 2.1).abs() < 1e-4 && tr.stop == Some((2.0, Vec3::NEG_X)), "{tr:?}");
    // Where two materials overlap, the harder one is paid: 6 cm of glass inside a wood frame costs wood.
    let framed = world([slab(2.0, 0.06, Phys::WoodThin), slab(2.0, 0.06, Phys::Glass)]);
    let tr = shoot(&d, &framed, Vec3::X, round(&d, "bk12_bison", STD));
    assert!(tr.stop.is_some(), "pellets: 1.5 + 50 x 0.06 = 4.5 > 3.5");
}

/// A trace that ends early (at a body inside a bush) counts only the part before it: the host re-traces a claim to its
/// point, so a body in the edge of a hedge can be hit where its middle would stop the bullet.
#[test]
fn a_shorter_trace_counts_what_lies_before_its_end() {
    let d = GameData::embedded();
    let rifle = round(&d, "ar7_mako", STD);
    let hedge = world([slab(2.0, 1.5, Phys::FoliageDense)]);
    let full = shoot(&d, &hedge, Vec3::X, rifle);
    assert!(full.stop.is_some());
    let edge = d.penetration.trace(&hedge, Vec3::ZERO, Vec3::X, 2.2, rifle);
    assert!(edge.stop.is_none() && edge.alive_at(2.2) && edge.through.len() == 1, "{edge:?}");
    assert!(full.alive_at(2.2), "the full trace agrees: it died further in");
    let deep = d.penetration.trace(&hedge, Vec3::ZERO, Vec3::X, 3.0, rifle);
    assert!(!deep.alive_at(3.0) && !full.alive_at(3.0));
}

/// A brush without an authored material is what its look says: the ground and walls of the maps built in code stop
/// bullets as before, their glass and hedges do not. A shot from inside a volume ignores that volume.
#[test]
fn brushes_without_a_material_use_their_look() {
    let d = GameData::embedded();
    let rifle = round(&d, "ar7_mako", STD);
    let wall = Brush::cuboid(Vec3::new(2.0, -5.0, -5.0), Vec3::new(2.015, 5.0, 5.0), BrushKind::Solid);
    assert_eq!(wall.material(), Phys::Soil);
    assert!(shoot(&d, &world([wall.clone()]), Vec3::X, rifle).stop.is_some());
    let pane = wall.with_look(Look::Glass);
    assert_eq!(pane.material(), Phys::Glass);
    assert!(shoot(&d, &world([pane]), Vec3::X, rifle).stop.is_none());
    for look in [Look::Wall, Look::Floor, Look::Roof, Look::Concrete, Look::Prop, Look::Vehicle, Look::Metal] {
        assert!(d.penetration.material(Phys::for_look(look)).stops, "{look:?} stops bullets as it always did");
    }
    let inside = world([slab(-1.0, 3.0, Phys::Concrete)]);
    assert!(shoot(&d, &inside, Vec3::X, rifle).stop.is_none(), "the eye inside a volume: it does not count");
    // A player clip never stops a bullet.
    let clip = world([Brush::cuboid(Vec3::new(2.0, -5.0, -5.0), Vec3::new(3.0, 5.0, 5.0), BrushKind::PlayerClip)]);
    assert!(shoot(&d, &clip, Vec3::X, rifle).stop.is_none());
}

/// The holes a shot leaves, from its two ends alone: in and out of each surface it passed, and where it stopped.
#[test]
fn marks_are_the_entry_and_exit_holes_and_the_last_stop() {
    let d = GameData::embedded();
    let w = world([slab(2.0, 0.015, Phys::Glass), slab(5.0, 0.12, Phys::Drywall), slab(8.0, 0.3, Phys::Concrete)]);
    let marks = d.penetration.marks(&w, Vec3::ZERO, Vec3::X, 8.0);
    let at: Vec<(f32, bool)> = marks.iter().map(|m| (m.point.x, m.exit)).collect();
    let want = [(2.0, false), (2.015, true), (5.0, false), (5.12, true), (8.0, false)];
    assert_eq!(at.len(), want.len(), "{at:?}");
    for ((x, exit), (wx, wexit)) in at.iter().zip(want) {
        assert!((x - wx).abs() < 1e-4 && *exit == wexit, "{at:?}");
    }
    assert_eq!(marks[1].normal, Vec3::X, "an exit hole faces away from the shooter");
    assert_eq!(marks[4].normal, Vec3::NEG_X);
    // A body at 6 m: the holes before it and none behind.
    assert_eq!(d.penetration.marks(&w, Vec3::ZERO, Vec3::X, 6.0).len(), 4);
    // Into the sky: every surface passed, no last hole.
    assert_eq!(d.penetration.marks(&world([slab(2.0, 0.015, Phys::Glass)]), Vec3::ZERO, Vec3::X, 50.0).len(), 2);
}

/// The broad phase of a big map and the doors (movers) give the same traces as the plain scan.
#[test]
fn indexed_worlds_and_doors_trace_the_same() {
    let d = GameData::embedded();
    let rifle = round(&d, "vk50_warden", STD);
    let mut plain = CollisionWorld::default();
    for i in 0..60 {
        let x = 3.0 + i as f32 * 7.0;
        let phys = [Phys::Glass, Phys::WoodThin, Phys::FoliageThin, Phys::Fabric][i % 4];
        plain.push(slab(x, 0.02 + 0.01 * (i % 3) as f32, phys).with_look(Look::Prop));
        plain.push(Brush::cuboid(Vec3::new(x, -1.0, 20.0), Vec3::new(x + 1.0, 3.0, 21.0), BrushKind::Solid));
    }
    let mut indexed = plain.clone();
    indexed.build_index();
    assert!(indexed.indexed());
    for dir in [Vec3::X, Vec3::new(1.0, 0.0, 0.05).normalize(), Vec3::new(1.0, 0.01, -0.02).normalize()] {
        let a = d.penetration.trace(&plain, Vec3::ZERO, dir, 400.0, rifle);
        let b = d.penetration.trace(&indexed, Vec3::ZERO, dir, 400.0, rifle);
        assert_eq!(a, b, "{dir}");
        assert_eq!(a.through.len(), 3);
    }
    let door = world([]);
    door.set_movers(vec![slab(2.0, 0.04, Phys::WoodThin)]);
    let tr = shoot(&d, &door, Vec3::X, round(&d, "ar7_mako", STD));
    assert_eq!(tr.through.len(), 1, "a wooden door is a surface like any other");
}

/// The table loads with the game data and is checked: every material, every gun's calibre, each ammo tier.
#[test]
fn the_table_loads_and_is_checked() {
    let d = GameData::embedded();
    let p = &d.penetration;
    assert_eq!(p.problem(&d.weapons, &d.ammo), None);
    for phys in Phys::ALL {
        assert!(p.materials.contains_key(&phys), "{}", phys.id());
        assert_eq!(Phys::from_id(phys.id()), Some(phys));
    }
    assert_eq!(Phys::from_id("dirt"), None);
    let mut missing = p.clone();
    missing.materials.remove(&Phys::Drywall);
    assert!(missing.problem(&d.weapons, &d.ammo).is_some_and(|m| m.contains("drywall")));
    let mut no_caliber = p.clone();
    no_caliber.guns.remove("ar7_mako");
    assert!(no_caliber.problem(&d.weapons, &d.ammo).is_some_and(|m| m.contains("ar7_mako")));
    let mut short = p.clone();
    short.ammo.get_mut(&AmmoKind::ArmorPiercing).unwrap().pop();
    assert!(short.problem(&d.weapons, &d.ammo).is_some());
    // The loader reads the file from a directory as well (tuning without a rebuild), and the fingerprint covers it.
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/data");
    let loaded = GameData::load_dir(&dir).unwrap();
    assert_eq!(loaded.penetration, d.penetration);
    let tuned = GameData::from_sources(|name| {
        let text = std::fs::read_to_string(dir.join(name)).unwrap();
        Ok(if name == "penetration.ron" { text.replace("max_surfaces: 3", "max_surfaces: 2") } else { text })
    })
    .unwrap();
    assert_eq!(tuned.penetration.max_surfaces, 2);
    assert_ne!(tuned.fingerprint, d.fingerprint, "host and clients must agree on these numbers too");
}
