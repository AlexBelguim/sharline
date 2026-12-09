//! Bullet holes for the new maps and through holes (DESIGN_DELTAS 106): exit holes with their own look, see-through
//! holes, holes on doors that follow them, tough glass that stays, the authored materials and the new maps' paints.

use super::*;
use vetf_sim::movement::collision::BrushKind;

/// A 2 cm wooden board across -Z 3 m out (brush 0), a tough-glass pane 6 m out off to the side (x 1..3, brush 1), a white wall 10 m out
/// (brush 2).
fn world() -> CollisionWorld {
    let mut w = CollisionWorld::default();
    w.push(
        Brush::cuboid(Vec3::new(-2.0, 0.0, -3.02), Vec3::new(2.0, 3.0, -3.0), BrushKind::Solid).with_look(Look::Fence),
    );
    w.push(
        Brush::cuboid(Vec3::new(1.0, 0.0, -6.3), Vec3::new(3.0, 3.0, -6.0), BrushKind::Solid)
            .with_look(Look::Glass)
            .with_phys(Phys::GlassTough),
    );
    w.push(
        Brush::cuboid(Vec3::new(-9.0, 0.0, -10.5), Vec3::new(9.0, 3.0, -10.0), BrushKind::Solid).with_look(Look::Wall),
    );
    w
}

fn data() -> (ImpactData, AtlasData) {
    (ImpactData::embedded(), AtlasData::embedded())
}

/// The atlas has every new kind's cells, the disc and the leaf, and the data a look for every kind that takes marks.
#[test]
fn the_new_kinds_have_cells_and_looks() {
    let (data, atlas) = data();
    for kind in SurfaceKind::ALL {
        assert!(data.kinds.contains_key(&kind), "{kind:?} has a look");
        let marks = !data.debris_only.contains(&kind);
        assert_eq!(atlas.kinds.get(&kind).is_some_and(|c| c.len() == 4), marks, "{kind:?}: cells only if it marks");
    }
    let s = &atlas.sprites;
    assert!(![s.puff, s.chip, s.spark].contains(&s.leaf) && s.leaf != s.bore);
    assert!(atlas.paint.contains(&SurfaceKind::Exit), "an exit hole lifts the surface outward");
    assert_eq!(data.kinds[&SurfaceKind::Fabric].chips + data.kinds[&SurfaceKind::Fabric].puffs, 0, "cloth: no debris");
    assert!(data.kinds[&SurfaceKind::Hull].sparks > 0 && data.kinds[&SurfaceKind::Foliage].leaves > 0);
}

/// A shot through the board: its entry is wood, its exit the torn EXIT look (still wood for the debris), and both
/// show the light of what is behind each (the white wall beyond, the sky behind the shooter).
#[test]
fn an_exit_hole_has_its_own_look_and_both_ends_show_through() {
    let w = world();
    let (data, atlas) = data();
    let mut marks = Marks::default();
    let (a, b) = (Vec3::new(0.0, 1.5, -3.0), Vec3::new(0.0, 1.5, -3.02));
    let entry = Hole { point: a, normal: Vec3::Z, exit: false, through: Some(b) };
    let exit = Hole { point: b, normal: Vec3::NEG_Z, exit: true, through: Some(a) };
    let m = marks.add_hole(&w, &data, &atlas, false, None, entry, 10, None).unwrap().clone();
    assert_eq!(m.kind, SurfaceKind::Wood);
    let (light, r) = m.light.expect("a see-through hole");
    let wall = look_color(Look::Wall).0.to_linear();
    assert!((light.red - wall.red * data.see_through.light).abs() < 1e-3, "the wall behind shows: {light:?}");
    assert!(r > 0.0 && r < data.kinds[&SurfaceKind::Wood].size_m);
    let x = marks.add_hole(&w, &data, &atlas, false, None, exit, 10, None).unwrap().clone();
    assert_eq!(x.kind, SurfaceKind::Wood, "the debris is the board's");
    assert!(x.paint, "the exit look lifts the wood outward");
    let exit_cells = &atlas.kinds[&SurfaceKind::Exit];
    let (c0, cw) = atlas.cell(exit_cells[0]);
    let on_exit = exit_cells.iter().any(|&c| {
        let (c0, cw) = atlas.cell(c);
        x.verts.iter().all(|(_, uv)| uv.x >= c0.x - 1e-5 && uv.x <= c0.x + cw + 1e-5)
    });
    assert!(on_exit, "on an EXIT cell ({c0}, {cw})");
    let sky = Color::srgb_u8(data.see_through.sky.0, data.see_through.sky.1, data.see_through.sky.2).to_linear();
    assert!((x.light.unwrap().0.blue - sky.blue * data.see_through.light).abs() < 1e-3, "nothing behind: the sky");
    // a hole in a thick wall (50 cm) shows nothing through
    assert!(data.see_through.max_m < 0.5);
    let thick = Hole {
        point: Vec3::new(0.0, 1.5, -10.0),
        normal: Vec3::Z,
        exit: false,
        through: Some(Vec3::new(0.0, 1.5, -10.5)),
    };
    assert!(marks.add_hole(&w, &data, &atlas, false, None, thick, 10, None).unwrap().light.is_none());
    assert!(light_mesh(marks.list.iter(), atlas.cell(atlas.sprites.bore), &data).is_some());
}

/// Tough glass (its authored material decides, over its glass look): its own star crack, and it stays when others
/// age out and when the cap pushes the oldest out.
#[test]
fn tough_glass_keeps_its_star_crack() {
    let w = world();
    let (data, atlas) = data();
    let mut marks = Marks::default();
    let crack = Hole::at(Vec3::new(2.0, 1.5, -6.0), Vec3::Z);
    let m = marks.add_hole(&w, &data, &atlas, false, None, crack, 3, None).unwrap();
    assert_eq!(m.kind, SurfaceKind::GlassTough);
    assert!(m.stay);
    for i in 0..4 {
        marks.add(&w, &data, &atlas, false, None, Vec3::new(i as f32 * 0.3, 1.0, -3.0), Vec3::Z, 3, None).unwrap();
    }
    assert!(marks.list.iter().any(|m| m.kind == SurfaceKind::GlassTough), "the cap takes the others first");
    marks.age(data.life_s + 1.0, data.life_s, data.fade_s);
    assert_eq!(marks.list.len(), 1, "the rest aged out");
    assert_eq!(marks.list[0].kind, SurfaceKind::GlassTough, "the crack stays");
}

/// A hole in a door (a mover) sits on it and turns with it when it opens; it goes when the door does.
#[test]
fn a_hole_in_a_door_follows_it() {
    let w = CollisionWorld::default();
    let door =
        Brush::cuboid(Vec3::new(0.0, 0.0, -2.05), Vec3::new(1.0, 2.0, -2.0), BrushKind::Solid).with_look(Look::Fence);
    w.set_movers(vec![door.clone()]);
    let (data, atlas) = data();
    let mut marks = Marks::default();
    let m = marks.add(&w, &data, &atlas, false, None, Vec3::new(0.8, 1.0, -2.0), Vec3::Z, 10, None).expect("a mark");
    assert_eq!(m.mover.map(|m| m.0), Some(0));
    let before = m.centre;
    // the door swings 90 degrees about its hinge at x = 0
    let turn = bevy::math::Affine3A::from_translation(Vec3::new(0.0, 0.0, -2.025))
        * bevy::math::Affine3A::from_rotation_y(std::f32::consts::FRAC_PI_2)
        * bevy::math::Affine3A::from_translation(Vec3::new(0.0, 0.0, 2.025));
    let planes = door
        .planes
        .iter()
        .map(|p| {
            let n = turn.transform_vector3(p.normal);
            let on = turn.transform_point3(p.normal * p.dist);
            vetf_sim::movement::collision::Plane { normal: n, dist: n.dot(on) }
        })
        .collect();
    let (lo, hi) = (turn.transform_point3(door.min), turn.transform_point3(door.max));
    let swung = Brush { planes, min: lo.min(hi), max: lo.max(hi), ..door.clone() };
    assert!(marks.follow(std::slice::from_ref(&swung)));
    let after = marks.list[0].centre;
    let want = turn.transform_point3(before);
    assert!(after.distance(want) < 1e-3, "{after} vs {want}");
    assert!(marks.list[0].frame.n.dot(turn.transform_vector3(Vec3::Z)) > 0.999);
    assert!(!marks.follow(std::slice::from_ref(&swung)), "still: nothing moves");
    marks.follow(&[]);
    assert!(marks.list.is_empty(), "the door is gone: so is its hole");
}

/// The new maps' paints: their names out of the meshes' names, and the table's kinds (the specific before the
/// general, whole names, unknown paints keep the look).
#[test]
fn new_map_paints_map_to_kinds() {
    let data = ImpactData::embedded();
    assert_eq!(paint_name("Box(3)"), "Box");
    assert_eq!(paint_name("HullRust (props)"), "HullRust");
    assert_eq!(
        paint_name("Own(PaintDef { name: \"lantern_reef.coral_bed\", srgb: (1, 2, 3) })"),
        "lantern_reef.coral_bed"
    );
    let k = |p: &str| data.paint_kind(p);
    assert_eq!(k("HullRust"), Some(Some(SurfaceKind::Hull)));
    assert_eq!(k("Box"), Some(Some(SurfaceKind::Hull)));
    assert_eq!(k("BoxFrame"), Some(Some(SurfaceKind::Hull)));
    assert_eq!(k("CoralPink"), Some(Some(SurfaceKind::Coral)));
    assert_eq!(k("StrataRed"), Some(Some(SurfaceKind::Rock)));
    assert_eq!(k("Kelp"), Some(Some(SurfaceKind::Foliage)));
    assert_eq!(k("GlassClear"), Some(Some(SurfaceKind::Glass)));
    assert_eq!(k("SeaIce"), Some(Some(SurfaceKind::Ice)));
    assert_eq!(k("Wrap"), Some(Some(SurfaceKind::Plastic)));
    assert_eq!(k("lantern_reef.tarp_green"), Some(Some(SurfaceKind::Fabric)));
    assert_eq!(k("Water"), Some(None), "water takes no mark");
    assert_eq!(k("HouseCream"), None, "unknown: the brush's look decides");
    assert_eq!(data.phys.get(&Phys::GlassTough), Some(&Some(SurfaceKind::GlassTough)));
}

/// Foliage throws leaves and takes no mark.
#[test]
fn foliage_puffs_leaves_and_takes_no_mark() {
    let mut w = CollisionWorld::default();
    w.push(
        Brush::cuboid(Vec3::new(-1.0, 0.0, -1.0), Vec3::new(1.0, 2.0, 1.0), BrushKind::Solid)
            .with_look(Look::Hedge)
            .with_phys(Phys::FoliageDense),
    );
    let (data, atlas) = data();
    let mut marks = Marks::default();
    assert!(marks.add(&w, &data, &atlas, false, None, Vec3::new(0.0, 1.0, 1.0), Vec3::Z, 10, None).is_none());
    assert_eq!(marks.take_bare(), Some((SurfaceKind::Foliage, Vec3::Z)));
    let mut debris = Debris::default();
    debris.throw(&data, SurfaceKind::Foliage, Vec3::new(0.0, 1.0, 1.0), Vec3::Z);
    let leaves = debris.list.iter().filter(|p| p.kind == PieceKind::Leaf).count();
    assert_eq!(leaves as u32, data.kinds[&SurfaceKind::Foliage].leaves);
    let y0: f32 = debris.list.iter().map(|p| p.pos.y).sum();
    for _ in 0..30 {
        debris.step(1.0 / 30.0, &data.debris);
    }
    let fell: f32 = debris.list.iter().filter(|p| p.kind == PieceKind::Leaf).map(|p| p.pos.y).sum();
    assert!(fell < y0, "leaves sink");
}
