//! Breakable glass (DESIGN_DELTAS 106; DIRECTION_LOG 65): one hit shatters a pane, which is then gone for players,
//! sight, throwables and bullets; the bullet that broke it pays glass's cost and flies on.

use super::*;
use crate::data::{AmmoChoice, GameData};
use crate::movement::collision::{Brush, BrushKind, CollisionWorld, Look, NOW};

/// A floor, and a 2 cm pane across the -Z axis 3 m out (brush 1), 4 m wide and 3 m tall.
fn pane_world() -> CollisionWorld {
    let mut w = CollisionWorld::default();
    w.push(Brush::cuboid(Vec3::new(-20.0, -1.0, -20.0), Vec3::new(20.0, 0.0, 20.0), BrushKind::Solid));
    w.push(
        Brush::cuboid(Vec3::new(-2.0, 0.0, -3.02), Vec3::new(2.0, 3.0, -3.0), BrushKind::Solid).with_look(Look::Glass),
    );
    w
}

const EYE: Vec3 = Vec3::new(0.0, 1.6, 0.0);
const BEYOND: Vec3 = Vec3::new(0.0, 1.6, -8.0);

fn rifle(d: &GameData) -> Round {
    d.penetration.round("ar7_mako", AmmoChoice::STANDARD)
}

/// A pane breaks on the first hit, once (its first tick stays), and is then gone: sight, a bullet, a thrown grenade
/// and a player all pass where it stood.
#[test]
fn one_hit_breaks_a_pane_and_it_stops_blocking() {
    let d = GameData::embedded();
    let w = pane_world();
    let half = Vec3::new(0.32, 0.9, 0.32);
    let walk = |w: &CollisionWorld| w.trace_box(Vec3::new(0.0, 1.0, 0.0), Vec3::new(0.0, 1.0, -6.0), half);
    assert!(w.breakable(1) && !w.breakable(0), "the pane breaks, the floor does not");
    assert!(!w.line_of_sight(EYE, BEYOND), "an intact pane hides what is behind it");
    assert!(walk(&w).hit(), "and stops a player");
    let shot = d.penetration.trace(&w, EYE, Vec3::NEG_Z, 50.0, rifle(&d));
    let struck: Vec<u32> = shot.struck.iter().map(|s| s.0).collect();
    assert_eq!(struck, [1], "the bullet struck the pane: {shot:?}");
    assert!((shot.struck[0].1 - 3.0).abs() < 1e-3);
    assert!(w.break_pane(1, 50), "one hit breaks it");
    assert!(!w.break_pane(1, 70), "once");
    assert_eq!(w.broken_panes(), [(1, 50)], "its first tick stays");
    assert!(!w.break_pane(0, 50), "the floor is no pane");
    assert!(w.pane_broken(1));
    assert!(w.line_of_sight(EYE, BEYOND), "sight passes the open frame");
    assert!(w.raycast(EYE, Vec3::NEG_Z, 50.0).is_none(), "and a bullet");
    assert!(!w.trace_throwable(EYE, BEYOND, Vec3::splat(0.05)).hit(), "and a grenade");
    assert!(!walk(&w).hit(), "and a player");
    assert!(!w.solid_at(Vec3::new(0.0, 1.0, -3.01)));
    assert!(!w.any_aabb_contains(Vec3::new(0.0, 1.0, -3.01), |_| true));
    w.mend_panes();
    assert!(!w.pane_broken(1) && !w.line_of_sight(EYE, BEYOND), "a new match puts it back");
}

/// The bullet that breaks a pane flies on through it paying glass's normal cost (the host's re-trace as of the tick it
/// was fired sees the pane); a later one meets an open frame.
#[test]
fn the_breaking_bullet_flies_on_paying_glass() {
    let d = GameData::embedded();
    let w = pane_world();
    let glass = d.penetration.material(Phys::Glass);
    let before = d.penetration.trace(&w, EYE, Vec3::NEG_Z, 50.0, rifle(&d));
    assert!(before.stop.is_none() && before.through.len() == 1, "{before:?}");
    assert!((before.damage - glass.exit_mult).abs() < 1e-3, "glass keeps {}", glass.exit_mult);
    w.break_pane(1, 50);
    for as_of in [0, 49, 50] {
        let t = d.penetration.trace_as_of(&w, EYE, Vec3::NEG_Z, 50.0, rifle(&d), as_of);
        assert_eq!((t.through.len(), t.damage), (1, before.damage), "a shot fired on tick {as_of} paid for the glass");
    }
    for t in [
        d.penetration.trace_as_of(&w, EYE, Vec3::NEG_Z, 50.0, rifle(&d), 51),
        d.penetration.trace(&w, EYE, Vec3::NEG_Z, 50.0, rifle(&d)),
    ] {
        assert!(t.through.is_empty() && t.damage == 1.0 && t.struck.is_empty(), "later: nothing there {t:?}");
    }
    // The marks follow the open frame too: no hole in a pane that is not there.
    assert!(d.penetration.marks(&w, EYE, Vec3::NEG_Z, 8.0).is_empty());
    let _ = NOW;
}

/// Only upright plain glass breaks: glass lying flat (a glass floor, a skylight) never does, nor anything else, nor a
/// player clip drawn as glass. A pane a grenade or bullet alone stops (`BulletOnly`) breaks like a solid one.
#[test]
fn only_upright_glass_breaks() {
    let glass = |min: Vec3, max: Vec3, kind: BrushKind| Brush::cuboid(min, max, kind).with_look(Look::Glass);
    let upright = glass(Vec3::new(0.0, 0.0, 0.0), Vec3::new(0.02, 2.0, 1.0), BrushKind::Solid);
    assert!(upright.breakable_pane());
    assert!(glass(Vec3::ZERO, Vec3::new(0.02, 2.0, 1.0), BrushKind::BulletOnly).breakable_pane());
    assert!(!glass(Vec3::ZERO, Vec3::new(2.0, 0.03, 2.0), BrushKind::Solid).breakable_pane(), "a glass floor");
    assert!(!glass(Vec3::ZERO, Vec3::new(0.02, 2.0, 1.0), BrushKind::PlayerClip).breakable_pane());
    assert!(!upright.clone().with_phys(Phys::Concrete).breakable_pane());
    assert!(
        Brush::cuboid(Vec3::ZERO, Vec3::new(0.02, 2.0, 1.0), BrushKind::Solid).with_phys(Phys::Glass).breakable_pane()
    );
    // a sloped roof light (30 degrees off flat): its thin side faces up
    let mut roof = glass(Vec3::ZERO, Vec3::new(2.0, 1.0, 2.0), BrushKind::Solid);
    let n = Vec3::new(0.0, 0.866, 0.5);
    roof.planes = vec![
        crate::movement::collision::Plane { normal: n, dist: 0.5 },
        crate::movement::collision::Plane { normal: -n, dist: -0.48 },
        crate::movement::collision::Plane { normal: Vec3::X, dist: 2.0 },
        crate::movement::collision::Plane { normal: Vec3::NEG_X, dist: 0.0 },
    ];
    assert!((roof.thin_side().1 - 0.02).abs() < 1e-5 && !roof.breakable_pane());
}

/// A clone of the world takes a copy of the broken panes: a map's cached level (and another test's) never sees a
/// match's broken glass, and the fingerprint names the brush.
#[test]
fn a_clone_keeps_its_own_panes() {
    let w = pane_world();
    let copy = w.clone();
    copy.break_pane(1, 5);
    assert!(copy.pane_broken(1) && !w.pane_broken(1));
    let again = copy.clone();
    assert!(again.pane_broken(1));
    assert_eq!(w.pane_print(1), copy.pane_print(1));
    assert_ne!(w.pane_print(1), w.pane_print(0));
    assert_eq!(w.pane_print(9), 0);
}

/// Bots see with the same sight traces: an enemy behind an intact pane is never picked up, and once the pane breaks
/// the bot sees and shoots them.
#[test]
fn a_bot_sees_through_a_broken_pane() {
    use crate::ai::{Body, Gait};
    use crate::bot::{BotBrain, BotSees, BotSkill, BotTuning, BotWorld};
    use crate::input::Buttons;
    use crate::weapon::{WeaponAction, WeaponLoadout, WeaponState};
    let d = GameData::embedded();
    let t = BotTuning::embedded();
    let w = pane_world();
    let feet = Vec3::new(0.0, 0.0, -10.0);
    let enemy = [Body {
        id: 7,
        head: feet + Vec3::Y * 1.65,
        chest: feet + Vec3::Y * 1.25,
        hips: feet + Vec3::Y * 0.9,
        vel: Vec3::ZERO,
        gait: Gait::Moving,
        firing: false,
        dark: false,
    }];
    let mut gun = WeaponState::new(&d, &WeaponLoadout::default_for(&d));
    gun.action = WeaponAction::Ready;
    let round = rifle(&d);
    let fires = |brain: &mut BotBrain, ticks: u32| {
        (0..ticks).any(|_| {
            let s = BotSees {
                eye: EYE,
                moving: false,
                enemies: &enemy,
                noises: &[],
                hit: None,
                blind: false,
                engage_m: 60.0,
                capacity: 30,
            };
            let mut sight = |a: Vec3, b: Vec3| w.line_of_sight(a, b);
            let pierce = |a: Vec3, b: Vec3| {
                let len = a.distance(b);
                len > 0.0 && d.penetration.trace(&w, a, (b - a) / len, len, round).alive_at(len)
            };
            let mut bw = BotWorld { sight: &mut sight, pierce: &pierce };
            brain.think(&t, BotSkill::Elite, &s, &mut bw, &gun, None, false, 1.0 / 60.0).buttons.held(Buttons::FIRE)
        })
    };
    let mut brain = BotBrain::new(0.0, 0.0, 1);
    assert!(!fires(&mut brain, 300), "behind an intact pane it never picks them up");
    w.break_pane(1, 1);
    assert!(fires(&mut brain, 600), "through the open frame it sees them and fires");
}

/// A 30 cm pressure pane like Lantern Reef's (`glass_tough`) across the -Z axis 3 m out (brush 1).
fn tough_world() -> CollisionWorld {
    let mut w = CollisionWorld::default();
    w.push(Brush::cuboid(Vec3::new(-20.0, -1.0, -20.0), Vec3::new(20.0, 0.0, 20.0), BrushKind::Solid));
    w.push(
        Brush::cuboid(Vec3::new(-4.0, 0.0, -3.3), Vec3::new(4.0, 4.0, -3.0), BrushKind::Solid)
            .with_look(Look::Glass)
            .with_phys(Phys::GlassTough),
    );
    w
}

/// Tough glass never breaks, however it is hit: it is no pane (`breakable`), so the host never breaks it and it keeps
/// blocking players, sight and the bullets it stops.
#[test]
fn tough_glass_never_breaks() {
    let d = GameData::embedded();
    let w = tough_world();
    assert!(!w.breakable(1), "pressure glass is no pane");
    assert!(!w.break_pane(1, 10), "and does not break");
    assert!(w.broken_panes().is_empty());
    let shot = d.penetration.trace(&w, EYE, Vec3::NEG_Z, 50.0, rifle(&d));
    assert_eq!(shot.struck.iter().map(|s| s.0).collect::<Vec<_>>(), [1], "it is struck like any brush");
    assert!(!w.break_pane(1, 11));
    assert!(!w.line_of_sight(EYE, BEYOND) && w.raycast(EYE, Vec3::NEG_Z, 50.0).is_some());
}

/// Calibres against 30 cm of tough glass (penetration.ron `glass_tough`): the pistols' and SMGs' 9 mm and 5.7 stop
/// in it, the rifles' 5.56 barely passes straight on (about a third of its damage) and stops at a slant, the .50 and
/// .338 pass, AP takes the 5.7 through.
#[test]
fn calibres_against_tough_glass() {
    let d = GameData::embedded();
    let w = tough_world();
    let through = |gun: &str, ammo: AmmoChoice, dir: Vec3| {
        let r = d.penetration.round(gun, ammo);
        let t = d.penetration.trace(&w, EYE, dir.normalize(), 50.0, r);
        (!t.through.is_empty()).then_some(t.damage)
    };
    let standard = AmmoChoice::STANDARD;
    for gun in ["sk9_skink", "hx9_hornet", "fp57_wren", "bk12_bison"] {
        assert_eq!(through(gun, standard, Vec3::NEG_Z), None, "{gun} stops in it");
    }
    let rifle = through("ar7_mako", standard, Vec3::NEG_Z).expect("the 5.56 passes straight on");
    assert!((0.25..0.45).contains(&rifle), "with about a third of its damage: {rifle}");
    assert!(through("ar7_mako", standard, Vec3::new(1.0, 0.0, -1.0)).is_none(), "at 45 degrees it stops");
    assert!(through("hc50_mastiff", standard, Vec3::NEG_Z).is_some(), ".50");
    assert!(through("vk50_warden", standard, Vec3::NEG_Z).is_some(), ".338");
    let ap = AmmoChoice { kind: crate::data::AmmoKind::ArmorPiercing, tier: 1 };
    assert!(through("fp57_wren", ap, Vec3::NEG_Z).is_some(), "AP takes the 5.7 through");
}

/// The Range's glass dividers on line `x` (world), as (brush, centre) in order along the divider: the breakable panes,
/// and the posts between them.
fn divider(w: &CollisionWorld, x: f32) -> (Vec<(usize, Vec3)>, Vec<(usize, Vec3)>) {
    let on = |b: &Brush| ((b.min.x + b.max.x) * 0.5 - x).abs() < 0.01 && b.max.x - b.min.x < 0.2;
    let mut panes: Vec<(usize, Vec3)> = Vec::new();
    let mut posts = Vec::new();
    for (i, b) in w.brushes.iter().enumerate().filter(|(_, b)| on(b)) {
        let c = (b.min + b.max) * 0.5;
        match b.look {
            Look::Glass => panes.push((i, c)),
            Look::Metal => posts.push((i, c)),
            _ => {}
        }
    }
    panes.sort_by(|a, b| a.1.z.total_cmp(&b.1.z));
    posts.sort_by(|a, b| a.1.z.total_cmp(&b.1.z));
    (panes, posts)
}

/// The Range's and the Fjord Range's 30-odd metre glass dividers are window-sized panes in a steel frame
/// (`range_glass.ron`): every pane breaks on its own, no wider than the data says; the frame does not break; the
/// divider keeps its footprint.
#[test]
fn the_range_dividers_are_window_panes() {
    let specs = crate::maps::glass_wall::GlassWalls::embedded();
    for (name, level, len) in
        [("range", crate::maps::range::range(), 30.0), ("fjord_range", crate::maps::fjord_range::fjord_range(), 34.0)]
    {
        let spec = specs.for_map(name);
        for x in [-66.0, -54.0, -42.0, -30.0] {
            let (panes, posts) = divider(&level.world, x);
            let want = ((len + spec.post_m) / (spec.pane_m + spec.post_m)).ceil() as usize * spec.rows as usize;
            assert_eq!(panes.len(), want, "{name} x {x}");
            assert!(panes.len() >= 12, "{name}: window-sized");
            assert_eq!(posts.len(), panes.len() / spec.rows as usize - 1, "{name}: a post between each two");
            let (mut lo, mut hi) = (Vec3::INFINITY, Vec3::NEG_INFINITY);
            for &(i, _) in panes.iter().chain(&posts) {
                let b = &level.world.brushes[i];
                (lo, hi) = (lo.min(b.min), hi.max(b.max));
            }
            for &(i, _) in &panes {
                let b = &level.world.brushes[i];
                assert!(level.world.breakable(i), "{name}: pane {i} breaks");
                assert!(b.max.z - b.min.z <= spec.pane_m + 1e-3, "{name}: no wider than pane_m");
            }
            for &(i, _) in &posts {
                assert!(!level.world.breakable(i) && level.world.brushes[i].blocks_bullets(), "{name}: steel frame");
            }
            let span = hi - lo;
            assert!(
                (span.z - len).abs() < 1e-3 && (span.x - 0.1).abs() < 1e-3 && (span.y - 3.0).abs() < 1e-3,
                "{span}"
            );
        }
    }
}

/// On the Range, a rifle shot through the middle of a pane strikes that pane alone: it breaks, its neighbours stay and
/// still stop a player and sight; a shot into a post breaks nothing; a new match mends them all.
#[test]
fn one_shot_breaks_one_range_pane() {
    let d = GameData::embedded();
    let level = crate::maps::range::range();
    let w = &level.world;
    let (panes, posts) = divider(w, -66.0);
    let k = panes.len() / 2;
    let (target, c) = panes[k];
    let from = c - Vec3::X * 2.5;
    let shot = d.penetration.trace(w, from, Vec3::X, 30.0, rifle(&d));
    let struck: Vec<usize> = shot.struck.iter().map(|s| s.0 as usize).filter(|&i| w.breakable(i)).collect();
    assert_eq!(struck, [target], "one pane struck: {shot:?}");
    for i in struck {
        w.break_pane(i, 5);
    }
    let broken: Vec<u32> = w.broken_panes().into_iter().map(|p| p.0).collect();
    assert_eq!(broken, [target as u32], "exactly one pane broke");
    for (n, nc) in [panes[k - 1], panes[k + 1]] {
        assert!(!w.pane_broken(n), "its neighbour {n} stays");
        assert!(!w.line_of_sight(nc - Vec3::X * 2.0, nc + Vec3::X * 2.0), "and still blocks");
    }
    assert!(w.line_of_sight(c - Vec3::X * 2.0, c + Vec3::X * 2.0), "the broken one is open");
    // a shot square into a post: steel, nothing breaks
    let (_, pc) = posts[0];
    let into_post = d.penetration.trace(w, pc - Vec3::X * 2.5, Vec3::X, 30.0, rifle(&d));
    assert!(into_post.struck.iter().all(|s| !w.breakable(s.0 as usize)), "{into_post:?}");
    w.mend_panes();
    assert!(w.broken_panes().is_empty(), "a new match mends them all");
}
