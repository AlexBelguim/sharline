//! Breakable glass in a match (DESIGN_DELTAS 106): the host's list, a client following it (live and late), a new
//! match putting the panes back, the claim of the shot that broke a pane, the glass cut and the shards.

use super::*;
use vetf_sim::GameData;
use vetf_sim::data::AmmoChoice;
use vetf_sim::hitbox::{FiredShot, HitClaim, Pose, PoseHistory, Verdict, validate_claim};
use vetf_sim::movement::collision::{BrushKind, Look};

/// A floor and two panes 3 m and 6 m out along -Z (brushes 1 and 2).
fn level() -> CollisionWorld {
    let mut w = CollisionWorld::default();
    w.push(Brush::cuboid(Vec3::new(-20.0, -1.0, -20.0), Vec3::new(20.0, 0.0, 20.0), BrushKind::Solid));
    for z in [-3.0, -6.0] {
        w.push(
            Brush::cuboid(Vec3::new(-2.0, 0.0, z - 0.02), Vec3::new(2.0, 3.0, z), BrushKind::Solid)
                .with_look(Look::Glass),
        );
    }
    w
}

fn pane(w: &CollisionWorld, i: u32, tick: u32) -> BrokenPane {
    BrokenPane { pane: i, print: w.pane_print(i as usize), tick, at: Vec3::new(0.0, 1.6, -3.0), dir: Vec3::NEG_Z }
}

fn entities(n: usize) -> Vec<Entity> {
    let mut world = World::new();
    (0..n).map(|_| world.spawn_empty().id()).collect()
}

fn live() -> (String, Option<MatchPhase>) {
    ("showhome".into(), Some(MatchPhase::Live))
}

/// The host's list takes each break once, and a new match (the phase or the level changes: TDM and FFA have no rounds,
/// so this is the "round" reset) clears it and puts the panes back in the host's level. A shot on the very tick the
/// match changed keeps its pane broken in the new match.
#[test]
fn the_host_list_grows_and_a_new_match_mends_every_pane() {
    let w = level();
    let mut host = HostPanes::default();
    assert_eq!(host.step(&w, live(), &[], &[]), None, "nothing broken: unchanged");
    w.break_pane(1, 10);
    let one = host.step(&w, live(), &[], &[pane(&w, 1, 10)]).expect("a break");
    assert_eq!(one.len(), 1);
    assert_eq!(host.step(&w, live(), &one, &[pane(&w, 1, 10)]), None, "once");
    w.break_pane(2, 12);
    let two = host.step(&w, live(), &one, &[pane(&w, 2, 12)]).unwrap();
    assert_eq!(two.iter().map(|p| p.pane).collect::<Vec<_>>(), [1, 2]);
    // the match ends: every pane back
    let ended = ("showhome".into(), Some(MatchPhase::Ended { winner: None, player: None }));
    assert_eq!(host.step(&w, ended.clone(), &two, &[]), Some(vec![]));
    assert!(w.broken_panes().is_empty() && !w.line_of_sight(Vec3::new(0.0, 1.6, 0.0), Vec3::new(0.0, 1.6, -9.0)));
    // the next match starts on the tick a shot breaks a pane: it stays broken
    w.break_pane(1, 30);
    let next = host.step(&w, live(), &[], &[pane(&w, 1, 30)]).unwrap();
    assert_eq!(next.len(), 1);
    assert!(w.pane_broken(1) && !w.pane_broken(2));
}

/// A client follows the host's list: a pane that breaks while it watches is taken out of its level and shatters; a
/// late joiner's first look takes every pane out quietly; a pane leaving the list (a new match) comes back; and a pane
/// whose fingerprint does not match the client's level (another build) is left alone.
#[test]
fn clients_follow_the_list_and_a_late_joiner_gets_every_pane() {
    let host = level();
    let e = entities(2);
    let list = vec![pane(&host, 1, 10), pane(&host, 2, 12)];
    // in the match from the start
    let mine = level();
    let mut me = ClientPanes::default();
    assert!(me.sync(&mine, "showhome", e[0], &[]).is_empty());
    let fresh = me.sync(&mine, "showhome", e[0], &list[..1]);
    assert_eq!(fresh.len(), 1, "it broke in front of us: it shatters");
    assert!(mine.pane_broken(1) && !mine.pane_broken(2));
    assert_eq!(me.sync(&mine, "showhome", e[0], &list).len(), 1);
    assert!(me.sync(&mine, "showhome", e[0], &list).is_empty(), "nothing new");
    // a late joiner: both gone at once, nothing shatters
    let late = level();
    let mut them = ClientPanes::default();
    assert!(them.sync(&late, "showhome", e[0], &list).is_empty(), "no shards for panes broken before we came");
    assert_eq!(late.broken_panes().len(), 2);
    assert!(late.line_of_sight(Vec3::new(0.0, 1.6, 0.0), Vec3::new(0.0, 1.6, -9.0)), "both frames open");
    // a new match: the list empties, the panes come back
    assert!(them.sync(&late, "showhome", e[0], &[]).is_empty());
    assert!(late.broken_panes().is_empty());
    // a new list entity (another match) starts quietly
    assert!(me.sync(&mine, "showhome", e[1], &list).is_empty());
    assert_eq!(mine.broken_panes().len(), 2);
    // a level that differs from the host's: the pane's print does not match
    let other = level();
    let mut x = ClientPanes::default();
    let wrong = BrokenPane { print: 12345, ..list[0] };
    x.sync(&other, "showhome", e[0], &[wrong]);
    assert!(!other.pane_broken(1));
}

/// The shot that broke a pane: the host breaks it on the tick the shot was fired, and its claim on a body behind the
/// pane lands with glass's share (it paid for the pane); a later shot through the open frame keeps all its damage.
#[test]
fn the_claim_of_the_breaking_shot_pays_for_the_glass() {
    let d = GameData::embedded();
    let w = level();
    let origin = Vec3::new(0.0, 1.6, 0.0);
    let at = Vec3::new(0.0, 0.0, -4.5);
    let pose = Pose::new(at, 0.0, vetf_sim::movement::Stance::Stand);
    let dir = (Vec3::new(0.0, 1.1, -4.5) - origin).normalize();
    let (_, t) = vetf_sim::hitbox::raycast(&d, &pose, origin, dir, 80.0).unwrap();
    let round = d.penetration.round("ar7_mako", AmmoChoice::STANDARD);
    let mut history = PoseHistory::default();
    history.push(300, pose, 120);
    history.push(301, pose, 120);
    let claim = HitClaim { origin, dir, view_tick: 300.0, zone: vetf_sim::Zone::Torso, point: origin + dir * t };
    // the host's flight of the shot fired on tick 300: it struck pane 1 before the body (and not pane 2, behind them)
    let flight = d.penetration.trace_as_of(&w, origin, dir, 80.0, round, 300);
    let reached: Vec<u32> = flight.struck.iter().filter(|s| s.1 <= t).map(|s| s.0).collect();
    assert_eq!(reached, [1]);
    assert!(w.break_pane(1, 300));
    let glass = d.penetration.material(vetf_sim::penetration::Phys::Glass).exit_mult;
    let first = FiredShot::bullet(1, 300, origin, dir, 0.0, 0).with_round(round);
    match validate_claim(&d, &w, &first, &claim, &history, 300, 80.0) {
        Verdict::Hit { wall_mult, walls: 1, .. } => assert!((wall_mult - glass).abs() < 1e-4, "{wall_mult}"),
        v => panic!("{v:?}"),
    }
    let later = FiredShot::bullet(2, 301, origin, dir, 0.0, 0).with_round(round);
    let claim = HitClaim { view_tick: 301.0, ..claim };
    match validate_claim(&d, &w, &later, &claim, &history, 301, 80.0) {
        Verdict::Hit { wall_mult, walls: 0, .. } => assert_eq!(wall_mult, 1.0),
        v => panic!("{v:?}"),
    }
}

/// Two quads of a glass mesh, one in a broken pane and one in an intact pane's frame: the cut keeps the second only,
/// and a mesh with nothing in a broken pane keeps everything.
#[test]
fn the_cut_drops_the_glass_inside_broken_panes_only() {
    let w = level();
    let quad = |z: f32| {
        let p = |x: f32, y: f32| [x, y, z];
        [p(-1.0, 0.5), p(1.0, 0.5), p(1.0, 2.5), p(-1.0, 2.5)]
    };
    // the art's glass 5 cm off the collision's middle, in the frame's depth
    let positions: Vec<[f32; 3]> = quad(-2.96).into_iter().chain(quad(-6.05)).collect();
    let mesh = Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::default())
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
        .with_inserted_indices(Indices::U32(vec![0, 1, 2, 0, 2, 3, 4, 5, 6, 4, 6, 7]));
    let mesh = mesh.with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, (0..8).map(|i| [i as f32, 0.0]).collect::<Vec<_>>());
    let broken = [PaneVolume::of(&w.brushes[1])];
    let id = bevy::math::Affine3A::IDENTITY;
    let left = |m: &Mesh| -> (Vec<u32>, f32) {
        let p = m.attribute(Mesh::ATTRIBUTE_POSITION).unwrap().as_float3().unwrap();
        let idx: Vec<u32> = m.indices().unwrap().iter().map(|k| k as u32).collect();
        let area = idx
            .as_chunks::<3>()
            .0
            .iter()
            .map(|t| {
                let [a, b, c] = t.map(|k| Vec3::from(p[k as usize]));
                (b - a).cross(c - a).length() * 0.5
            })
            .sum();
        (idx, area)
    };
    match cut_mesh(&mesh, &id, &broken) {
        Some(Cut::Part(m)) => assert_eq!(left(&m).0, vec![4, 5, 6, 4, 6, 7], "the quad in the pane goes"),
        c => panic!("{c:?}"),
    }
    let moved = bevy::math::Affine3A::from_translation(Vec3::new(10.0, 0.0, 0.0));
    assert!(matches!(cut_mesh(&mesh, &moved, &broken), Some(Cut::Whole)), "elsewhere: untouched");
    let only = Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::default())
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, quad(-2.96).to_vec())
        .with_inserted_indices(Indices::U32(vec![0, 1, 2, 0, 2, 3]));
    assert!(matches!(cut_mesh(&only, &id, &broken), Some(Cut::Gone)));
    // glass that runs on past the pane's edge (a wall of glass drawn as one quad) loses just the pane's part (1 m wide
    // and its 3 cm edge slack each side, the quad's 2 m of height), split along the pane's edges
    let narrow =
        PaneVolume::of(&Brush::cuboid(Vec3::new(-0.5, 0.0, -3.02), Vec3::new(0.5, 3.0, -3.0), BrushKind::Solid));
    let Some(Cut::Part(m)) = cut_mesh(&mesh, &id, &[narrow]) else { panic!("cut") };
    let (_, area) = left(&m);
    assert!((area - (8.0 - 1.06 * 2.0)).abs() < 1e-3, "{area}");
    let p = m.attribute(Mesh::ATTRIBUTE_POSITION).unwrap().as_float3().unwrap();
    assert_eq!(m.attribute(Mesh::ATTRIBUTE_UV_0).unwrap().len(), p.len(), "every new corner has its attributes");
    assert!(p.iter().any(|q| (q[0] + 0.53).abs() < 1e-4), "a new corner on the pane's edge");
    assert!(glass_named(Some("GlassClear")) && glass_named(Some("M_SH_GlassDark")) && !glass_named(Some("Steel")));
    assert!(!glass_named(None));
}

/// A shattered pane throws as many shards as its area calls for, flung along the shot; they fall, lie where they
/// land on the floor, and are gone after their life.
#[test]
fn shards_fly_along_the_shot_land_and_go() {
    let look = crate::impacts::ImpactData::embedded().shatter;
    let w = level();
    let mut shards = Shards::default();
    shards.shatter(&look, &w.brushes[1], Vec3::new(0.0, 1.6, -3.0), Vec3::NEG_Z);
    let n = shards.list.len();
    let want = (4.0 * 3.0 * look.per_m2).round() as usize;
    assert_eq!(n, want.clamp(look.count.0 as usize, look.count.1 as usize), "12 m2 of pane");
    assert!(shards.list.iter().all(|s| s.pos.z > -3.05 && s.pos.z < -2.97 && s.pos.x.abs() <= 2.0), "on the pane");
    let mean: Vec3 = shards.list.iter().map(|s| s.vel).sum::<Vec3>() / n as f32;
    assert!(mean.z < -0.3, "along the shot: {mean}");
    for _ in 0..60 {
        shards.fly(&w, 9.8, 1.0 / 60.0);
    }
    assert!(shards.list.iter().all(|s| s.pos.y > -0.01), "none falls through the floor");
    for _ in 0..240 {
        shards.fly(&w, 9.8, 1.0 / 60.0);
    }
    assert!(shards.list.is_empty(), "gone after their life");
    let one: Vec<&Shard> = Vec::new();
    assert!(shards_mesh(&one, 0.5).is_none());
}

/// Every glass system runs in an app (a query conflict, B0001, fails here and not in the game): the host's list, the
/// clients' sync, the glass cut and the shards, on a level with a broken pane and a glass mesh to cut.
#[test]
fn the_glass_systems_run_in_an_app() {
    use bevy::ecs::system::RunSystemOnce;
    let mut app = App::new();
    app.add_plugins(MinimalPlugins)
        .init_resource::<Assets<Mesh>>()
        .init_resource::<Assets<StandardMaterial>>()
        .init_resource::<HostPanes>()
        .init_resource::<ClientPanes>()
        .init_resource::<PaneCuts>()
        .init_resource::<Shards>()
        .add_message::<PaneBroke>()
        .add_message::<GlassShattered>()
        .insert_resource(crate::impacts::ImpactData::embedded());
    let w = level();
    let list = vec![pane(&w, 1, 10)];
    let level = vetf_sim::level::Level { name: "glass test".into(), world: w, ..vetf_sim::level::Level::default() };
    app.insert_resource(CurrentLevel(std::sync::Arc::new(level)));
    app.world_mut().spawn(BrokenPanes(list));
    let mesh = app.world_mut().resource_mut::<Assets<Mesh>>().add(Cuboid::new(4.0, 3.0, 0.02));
    app.world_mut().spawn((
        Name::new("GlassClear"),
        Mesh3d(mesh),
        Transform::from_xyz(0.0, 1.5, -3.01),
        GlobalTransform::from_xyz(0.0, 1.5, -3.01),
        Aabb::from_min_max(Vec3::new(-2.0, -1.5, -0.01), Vec3::new(2.0, 1.5, 0.01)),
        Visibility::Inherited,
    ));
    app.world_mut().run_system_once(spawn_shard_layer).unwrap();
    // the host's system: its parameters only (running it would spawn a replicated entity without the network)
    let mut host = IntoSystem::into_system(host_panes);
    host.initialize(app.world_mut());
    app.world_mut().run_system_once(sync_panes).unwrap();
    app.world_mut().run_system_once(cut_glass).unwrap();
    app.world_mut().run_system_once(fly_shards).unwrap();
    app.update();
    let world = app.world_mut();
    assert!(world.resource::<CurrentLevel>().world.pane_broken(1), "the client took the pane out");
    let hidden = world
        .query::<(&Name, &Visibility)>()
        .iter(world)
        .any(|(n, v)| n.as_str() == "GlassClear" && *v == Visibility::Hidden);
    assert!(hidden, "its glass is hidden");
}

/// The Range's dividers (window panes, DESIGN_DELTAS 106): one pane broken on the host is the only one in the list, a
/// late joiner breaks exactly that pane (with its print, so the same brush), and a new match mends it.
#[test]
fn the_range_breaks_one_pane_at_a_time_for_everyone() {
    let host_level = vetf_sim::maps::range::range();
    let w = &host_level.world;
    let panes: Vec<usize> = (0..w.brushes.len()).filter(|&i| w.breakable(i)).collect();
    assert!(panes.len() >= 48, "the four dividers are window panes: {}", panes.len());
    let one = panes[panes.len() / 2];
    let key = || ("range".to_string(), Some(MatchPhase::Live));
    let mut host = HostPanes::default();
    let list = host.step(w, key(), &[], &[pane(w, one as u32, 9)]).expect("a break");
    assert_eq!(list.len(), 1);
    assert_eq!(w.broken_panes(), vec![(one as u32, 9)], "exactly that pane");
    let late = vetf_sim::maps::range::range().world;
    let mut them = ClientPanes::default();
    them.sync(&late, "range", entities(1)[0], &list);
    let theirs: Vec<u32> = late.broken_panes().into_iter().map(|p| p.0).collect();
    assert_eq!(theirs, [one as u32], "the late joiner sees the same one pane");
    let next = host.step(w, ("range".to_string(), Some(MatchPhase::Lobby)), &list, &[]);
    assert_eq!(next, Some(vec![]));
    assert!(w.broken_panes().is_empty(), "a new round mends every pane");
}
