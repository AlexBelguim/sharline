use super::*;
use crate::GameData;
use crate::level::Level;
use crate::movement::collision::CollisionWorld;

/// A door leaf 1 m wide (along +X from the hinge at the origin), 2 m tall and 4 cm thick, authored shut (0 deg), that
/// swings to -100 deg.
fn leaf(ajar: f32) -> DoorSpec {
    let (min, max) = (Vec3::new(0.0, 0.0, -0.02), Vec3::new(1.0, 2.0, 0.02));
    let b = Brush::cuboid(min, max, BrushKind::Solid);
    let vertices = (0..8)
        .map(|i| Vec3::new([min.x, max.x][i & 1], [min.y, max.y][(i >> 1) & 1], [min.z, max.z][i >> 2]))
        .collect();
    let spec = DoorSpec {
        key: "cabin/OPEN_DOOR_Test".into(),
        instance: "cabin".into(),
        node: "OPEN_DOOR_Test".into(),
        pivot: Vec3::ZERO,
        ajar_deg: 0.0,
        min_deg: -100.0,
        max_deg: 0.0,
        pieces: vec![DoorPiece { planes: b.planes, vertices, kind: BrushKind::Solid, look: Look::Prop, phys: None }],
    };
    // The same leaf authored at `ajar`: its pieces turned there.
    let posed = spec.posed(ajar);
    let q = Quat::from_rotation_y(ajar.to_radians());
    DoorSpec {
        ajar_deg: ajar,
        pieces: spec
            .pieces
            .iter()
            .zip(&posed)
            .map(|(p, b)| DoorPiece {
                planes: b.planes.iter().take(p.planes.len()).copied().collect(),
                vertices: p.vertices.iter().map(|v| q * *v).collect(),
                kind: p.kind,
                look: p.look,
                phys: p.phys,
            })
            .collect(),
        ..spec
    }
}

fn data() -> InteractFile {
    GameData::embedded().interact
}

#[test]
fn the_shipped_numbers_are_valid() {
    let d = data();
    assert!(d.validate().is_ok());
    assert!(d.reach_m > 1.5 && d.reach_m < 3.5, "F reaches about an arm and a step: {}", d.reach_m);
    let mut bad = d;
    bad.doors.speed_deg_s = 0.0;
    assert!(bad.validate().is_err());
}

/// The authored pose is the authored collision; shut, the leaf lies along +X from the hinge; open at -90 deg (about
/// +Y) its far edge has swung round to +Z (a right-handed turn: x -> -z for +90, so -90 takes +x to +z).
#[test]
fn a_door_turns_about_its_hinge() {
    let d = leaf(-30.0);
    let authored = &d.posed(-30.0)[0];
    let far = Quat::from_rotation_y((-30.0f32).to_radians()) * Vec3::new(1.0, 0.0, 0.0);
    assert!((authored.max.z - (far.z + 0.02 * 0.87)).abs() < 0.02, "authored: {:?}", authored.max);
    let shut = &d.posed(0.0)[0];
    assert!((shut.min - Vec3::new(0.0, 0.0, -0.02)).length() < 1e-3, "{:?}", shut.min);
    assert!((shut.max - Vec3::new(1.0, 2.0, 0.02)).length() < 1e-3, "{:?}", shut.max);
    let open = &d.posed(-90.0)[0];
    assert!(open.max.z > 0.95 && open.max.x < 0.03, "{:?} {:?}", open.min, open.max);
    // A turned piece gets axial bevels from its corners, like the level's brushes.
    let half = &d.posed(-45.0)[0];
    assert!(half.planes.len() > 6, "bevels: {}", half.planes.len());
    assert_eq!(d.open_deg(), -100.0);
    assert_eq!(d.clamp(-130.0), -100.0);
    assert_eq!(d.clamp(20.0), 0.0);
}

/// F on a door: shut (or ajar) it swings open to its far limit at the data's speed, a tick at a time; F again shuts
/// it. Something in its way stops it where it is.
#[test]
fn the_door_state_machine_opens_shuts_and_waits_for_a_player() {
    let rules = data().doors;
    let d = leaf(-8.0);
    let mut s = DoorState::authored(&d);
    assert_eq!((s.angle_deg, s.target_deg), (-8.0, -8.0));
    assert!(!s.is_open(&d), "ajar counts as shut");
    s.toggle(&d);
    assert_eq!(s.target_deg, -100.0);
    assert!(s.is_open(&d), "opening counts as open at once");
    let dt = 1.0 / 60.0;
    let mut ticks = 0;
    while s.step(&d, &rules, dt, |_| false) {
        ticks += 1;
        assert!(ticks < 600);
    }
    assert_eq!(s.angle_deg, -100.0);
    let want = (92.0 / (rules.speed_deg_s * dt)).ceil() as i32;
    assert_eq!(ticks, want, "it turns {} deg a second", rules.speed_deg_s);
    s.toggle(&d);
    assert_eq!(s.target_deg, 0.0);
    // A player in the doorway: it waits.
    let body = Vec3::new(0.5, 0.9, 0.0);
    let half = Vec3::new(0.3, 0.9, 0.3);
    let mut moved = 0;
    for _ in 0..600 {
        if s.step(&d, &rules, dt, |b| box_cuts(b, body, half)) {
            moved += 1;
        }
    }
    assert!(s.angle_deg < -40.0, "stopped short of the player: {}", s.angle_deg);
    assert!(!box_cuts(&d.posed(s.angle_deg), body, half), "and never cut into them");
    assert!(moved > 0);
    // They step out: it shuts.
    while s.step(&d, &rules, dt, |_| false) {}
    assert_eq!(s.angle_deg, 0.0);
    assert!(!s.is_open(&d));
}

/// The door's collision is the level's: a closed door stops a player and a bullet, an open one lets them through, and
/// the level poses every door from its state.
#[test]
fn a_door_blocks_players_and_bullets_where_it_is() {
    let d = leaf(0.0);
    let level =
        Level { name: "doors".into(), world: CollisionWorld::default(), doors: vec![d.clone()], ..Default::default() };
    level.pose_doors(&[]);
    // Walk from the outside (-z) through the doorway (x 0.2..0.8) to the inside.
    let (from, to) = (Vec3::new(0.5, 0.9, -1.0), Vec3::new(0.5, 0.9, 1.0));
    let half = Vec3::new(0.2, 0.8, 0.2);
    assert!(level.world.trace_box(from, to, half).hit(), "shut: blocked");
    assert!(level.world.raycast(Vec3::new(0.5, 1.5, -1.0), Vec3::Z, 3.0).is_some(), "shut: a bullet stops");
    let open = DoorState { angle_deg: -100.0, target_deg: -100.0 };
    level.pose_doors(&[open]);
    assert!(!level.world.trace_box(from, to, half).hit(), "open: through");
    assert!(level.world.raycast(Vec3::new(0.5, 1.5, -1.0), Vec3::Z, 3.0).is_none(), "open: a bullet passes");
    assert_eq!(level.world.movers().len(), 1);
    // A clone of the level shares the doors (the host and its own client run one level).
    let twin = level.clone();
    level.pose_doors(&[DoorState::default()]);
    assert!(twin.world.trace_box(from, to, half).hit());
}

/// F's target: the door on the view ray, or the knife in the aim cone, whichever is nearer; nothing out of reach,
/// nothing behind; no knife for a player with no room.
#[test]
fn f_reaches_the_nearer_of_a_door_and_a_pickup() {
    let spec = data();
    let d = leaf(0.0);
    let doors = [(&d, DoorState::default())];
    let eye = Vec3::new(0.5, 1.6, -1.0);
    let knife = GroundItem { id: 7, kind: PickupKind::Knife, pos: Vec3::new(0.5, 0.0, -1.6), ..Default::default() };
    let at_door = Vec3::Z;
    assert_eq!(target(&spec, &doors, &[], eye, at_door, |_| true), Some(Target::Door(0)));
    assert_eq!(prompt(Target::Door(0), &doors), "Open door");
    let open = [(&d, DoorState { angle_deg: -100.0, target_deg: -100.0 })];
    assert_eq!(prompt(Target::Door(0), &open), "Close door");
    let down = (knife.pos - eye).normalize();
    assert_eq!(target(&spec, &doors, &[knife], eye, down, |_| true), Some(Target::Pickup(7, PickupKind::Knife)));
    assert_eq!(prompt(Target::Pickup(7, PickupKind::Knife), &doors), "Pick up knife");
    assert_eq!(target(&spec, &doors, &[knife], eye, down, |_| false), None, "no room");
    assert_eq!(target(&spec, &doors, &[knife], eye, -down, |_| true), None, "behind");
    let far = GroundItem { pos: eye + Vec3::new(0.0, -1.6, -3.0), ..knife };
    assert_eq!(target(&spec, &[], &[far], eye, (far.pos - eye).normalize(), |_| true), None, "out of reach");
    // Both in view: the nearer wins.
    let close = GroundItem { pos: Vec3::new(0.5, 1.0, -0.6), ..knife };
    let dir = (close.pos - eye).normalize();
    assert_eq!(target(&spec, &doors, &[close], eye, dir, |_| true), Some(Target::Pickup(7, PickupKind::Knife)));
}

/// Pick-ups: walking over one takes it, F takes the one aimed at, a player without room takes nothing, and of two
/// players after the same knife on one tick the first gets it and the second finds it gone.
#[test]
fn pickups_are_first_come_first_served() {
    let spec = data();
    let knife = GroundItem { id: 1, kind: PickupKind::Knife, pos: Vec3::new(2.0, 0.0, 0.0), ..Default::default() };
    let seeker = |player, feet: Vec3, pressed, knife_room| Seeker {
        player,
        feet,
        eye: feet + Vec3::Y * 1.6,
        dir: (knife.pos - (feet + Vec3::Y * 1.6)).normalize_or(Vec3::NEG_Z),
        pressed,
        knife_room,
    };
    // Walking over it.
    let mut items = vec![knife];
    let taken = take_pickups(&spec, &mut items, &[seeker(5, Vec3::new(2.2, 0.0, 0.1), false, true)]);
    assert_eq!(taken, vec![Taken { player: 5, item: knife }]);
    assert!(items.is_empty());
    // Too far to walk over, but F on it.
    let mut items = vec![knife];
    let near = Vec3::new(1.0, 0.0, 0.0);
    assert!(take_pickups(&spec, &mut items, &[seeker(5, near, false, true)]).is_empty(), "no F, not over it");
    assert_eq!(take_pickups(&spec, &mut items, &[seeker(5, near, true, true)]).len(), 1);
    // No room: it stays.
    let mut items = vec![knife];
    assert!(take_pickups(&spec, &mut items, &[seeker(5, knife.pos, true, false)]).is_empty());
    assert_eq!(items.len(), 1);
    // Two claimants on one tick: first come, first served.
    for (a, b) in [(5, 9), (9, 5)] {
        let mut items = vec![knife];
        let both = [seeker(a, Vec3::new(1.95, 0.0, 0.0), true, true), seeker(b, Vec3::new(2.05, 0.0, 0.0), true, true)];
        let taken = take_pickups(&spec, &mut items, &both);
        assert_eq!(taken.len(), 1, "one knife, one taker");
        assert_eq!(taken[0].player, a, "the first claim wins");
        assert!(items.is_empty());
    }
    // One each per tick: two knives under one player, one goes.
    let mut items = vec![knife, GroundItem { id: 2, ..knife }];
    assert_eq!(take_pickups(&spec, &mut items, &[seeker(5, knife.pos, false, true)]).len(), 1);
    assert_eq!(items.len(), 1);
}

/// A knife nobody takes is gone after `life_s`; past `max_items` the oldest goes.
#[test]
fn pickups_age_out() {
    let mut spec = data();
    spec.pickup.life_s = 1.0;
    spec.pickup.max_items = 2;
    let k = |id| GroundItem { id, ..Default::default() };
    let mut items = vec![k(1), k(2), k(3)];
    let gone = age_pickups(&spec, &mut items, 0.1);
    assert_eq!(gone.iter().map(|g| g.id).collect::<Vec<_>>(), vec![1], "the oldest past the cap");
    let gone = age_pickups(&spec, &mut items, 1.0);
    assert_eq!(gone.len(), 2);
    assert!(items.is_empty());
}
