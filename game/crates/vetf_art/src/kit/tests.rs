use super::draw::KitDraw;
use super::*;
use crate::harbour::mesh::to_design;
use crate::harbour::props::CATALOG;
use vetf_sim::build_mode::KitPiece;
use vetf_sim::kit::catalog::Collision;
use vetf_sim::kit::piece::place;
use vetf_sim::kit::{Catalog, Detail, Env, PlacedPiece, take_missing};

fn flat(_: f64, _: f64) -> Option<f64> {
    Some(0.0)
}

fn placed(pieces: &[KitPiece], c: &Catalog) -> Vec<PlacedPiece> {
    place(pieces, 1, c, &flat).0
}

/// Writes `yard.ron` afresh when `KIT_WRITE_YARD` is set; always: the file has every prop, at the prop's own size.
#[test]
fn yard_ron_covers_every_prop() {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/data/kit/yard.ron");
    if std::env::var_os("KIT_WRITE_YARD").is_some() {
        std::fs::write(&path, props::yard_ron()).unwrap();
    }
    let root = path.parent().unwrap().parent().unwrap().parent().unwrap();
    let c = Catalog::try_load(root).unwrap();
    for p in CATALOG {
        let s = c.get(p.id).unwrap_or_else(|| panic!("yard.ron has no {} (KIT_WRITE_YARD=1 writes it afresh)", p.id));
        let d = s.size.default;
        assert_eq!((d.0 as f32, d.1 as f32, d.2 as f32), p.size, "{}: the default size is the prop's own", p.id);
    }
}

/// The halves agree (MAP_KIT.md 1.1): every catalog id has art and every art a schema; every piece is inside its
/// budget; a build reads no setting its schema does not have; every colliding piece has a material.
#[test]
fn the_catalog_and_the_art_agree() {
    let c = Catalog::embedded();
    let kit = shared();
    for a in &kit {
        assert!(c.pieces.contains_key(a.id), "the art {} has no schema in assets/data/kit", a.id);
    }
    let env = Env::default();
    for s in c.pieces.values() {
        let art = find(&kit, &s.id).unwrap_or_else(|| panic!("the kit id {} has no art (vetf_art::kit)", s.id));
        let piece = &placed(&[KitPiece::new("p", s.id.clone(), [0.0; 3])], &c)[0];
        let _ = take_missing();
        let out = build_local(Some(art), &piece.ctx(&env, Detail::Full), &c.kit.request);
        assert_eq!(take_missing(), Vec::<String>::new(), "{} reads settings its schema does not have", s.id);
        let tris = out.mesh.triangles();
        assert!(
            tris > 0 && tris <= s.budget_tris as usize,
            "{}: {tris} triangles, its budget is {}",
            s.id,
            s.budget_tris
        );
        assert!(s.collision == Collision::None || !s.parts.is_empty(), "{} has no material", s.id);
    }
}

/// A prop piece at its default size is the prop's own mesh, moved so its pivot is the origin.
#[test]
fn a_prop_piece_is_the_props_mesh() {
    let c = Catalog::embedded();
    let kit = shared();
    let env = Env::default();
    for p in CATALOG {
        let piece = &placed(&[KitPiece::new("p", p.id, [0.0; 3])], &c)[0];
        let out = build_local(find(&kit, p.id), &piece.ctx(&env, Detail::Full), &c.kit.request);
        let own = crate::harbour::props::mesh(p);
        let shift = Vec3::new(p.size.0 / 2.0, p.size.1 / 2.0, 0.0);
        assert_eq!(out.mesh.parts.len(), own.parts.len(), "{}", p.id);
        for (paint, part) in &own.parts {
            let got = &out.mesh.parts[paint];
            assert_eq!(got.indices, part.indices, "{}", p.id);
            for (a, b) in got.positions.iter().zip(&part.positions) {
                let (a, b) = (to_design(Vec3::from_array(*a)) + shift, to_design(Vec3::from_array(*b)));
                assert!(a.distance(b) < 1e-4, "{}: {a} vs {b}", p.id);
            }
            for (a, b) in got.normals.iter().zip(&part.normals) {
                assert!(Vec3::from_array(*a).distance(Vec3::from_array(*b)) < 1e-4, "{}", p.id);
            }
        }
    }
}

/// A `Box` piece's art stays inside its box plus `kit.ron` `trim_m` (what you see is what stops you). Below the
/// box is the ground's business: a rock is sunk into it.
#[test]
fn box_pieces_stay_inside_their_boxes() {
    let c = Catalog::embedded();
    let kit = shared();
    let env = Env::default();
    let trim = c.kit.trim_m as f32;
    let mut out_of_box = Vec::new();
    for s in c.pieces.values().filter(|s| s.collision == Collision::Box) {
        for scale in [1.0, 0.6, 1.8] {
            let mut p = KitPiece::new("p", s.id.clone(), [0.0; 3]);
            let d = s.size.default;
            p.dimensions_m = Some([d.0 * scale, d.1 * scale, d.2 * scale]);
            let piece = &placed(&[p], &c)[0];
            let (lo, hi) =
                build_local(find(&kit, &s.id), &piece.ctx(&env, Detail::Full), &c.kit.request).mesh.bounds().unwrap();
            let half = Vec3::new(piece.size[0] / 2.0, piece.size[1] / 2.0, piece.size[2]);
            let t = trim * scale as f32;
            if lo.x < -half.x - t || lo.y < -half.y - t || hi.x > half.x + t || hi.y > half.y + t || hi.z > half.z + t {
                out_of_box.push(format!("{} x{scale}: {lo} .. {hi} in a box of {:?}", s.id, piece.size));
            }
        }
    }
    assert!(out_of_box.is_empty(), "{out_of_box:#?}");
}

/// No piece written for the kit has two paints in one plane (the trim rule), at its default size and at a larger
/// and a smaller one.
#[test]
fn the_kits_own_pieces_hold_no_fighting_faces() {
    let c = Catalog::embedded();
    let kit = shared();
    let env = Env { snow_m: 0.3, ..Env::default() };
    let mut fights = Vec::new();
    for a in kit.iter().filter(|a| matches!(a.build, KitBuild::Code(_))) {
        let s = &c.pieces[a.id];
        for scale in [1.0, 0.8, 1.3] {
            let mut p = KitPiece::new("p", s.id.clone(), [0.0; 3]);
            let d = s.size.default;
            p.dimensions_m = Some([d.0 * scale, d.1 * scale, d.2 * scale]);
            let piece = &placed(&[p], &c)[0];
            let out = build_local(Some(a), &piece.ctx(&env, Detail::Full), &c.kit.request);
            fights.extend(out.mesh.fighting_faces(4).into_iter().map(|f| format!("{} x{scale}: {f}", s.id)));
        }
    }
    assert!(fights.is_empty(), "{fights:#?}");
}

/// The same for every choice a piece's settings offer (a truck's kinds, a load), one choice changed at a time.
#[test]
fn every_choice_of_a_piece_holds_no_fighting_faces() {
    use vetf_sim::kit::Value;
    use vetf_sim::kit::catalog::Kind;
    let c = Catalog::embedded();
    let kit = shared();
    let env = Env::default();
    let mut fights = Vec::new();
    for a in kit.iter().filter(|a| matches!(a.build, KitBuild::Code(_))) {
        let s = &c.pieces[a.id];
        for set in &s.settings {
            let Kind::Choice { of, default } = &set.kind else { continue };
            for choice in of.iter().filter(|o| *o != default) {
                let mut p = KitPiece::new("p", s.id.clone(), [0.0; 3]);
                p.settings.0.insert(set.key.clone(), Value::Text(choice.clone()));
                let piece = &placed(&[p], &c)[0];
                let out = build_local(Some(a), &piece.ctx(&env, Detail::Full), &c.kit.request);
                let found = out.mesh.fighting_faces(4);
                fights.extend(found.into_iter().map(|f| format!("{} {}={choice}: {f}", s.id, set.key)));
            }
        }
    }
    assert!(fights.is_empty(), "{fights:#?}");
}

#[test]
fn a_missing_piece_draws_the_striped_request_box() {
    let c = Catalog::embedded();
    let mut p = KitPiece::new("p", "not_made_yet", [0.0; 3]);
    p.dimensions_m = Some([3.0, 1.0, 2.0]);
    let piece = &placed(&[p], &c)[0];
    let out = build_local(None, &piece.ctx(&Env::default(), Detail::Full), &c.kit.request);
    let (lo, hi) = out.mesh.bounds().unwrap();
    assert!(lo.distance(Vec3::new(-1.5, -0.5, 0.0)) < 1e-4 && hi.distance(Vec3::new(1.5, 0.5, 2.0)) < 1e-4);
    assert_eq!(out.mesh.parts.len(), 2, "two paints: the stripes");
    assert!(out.mesh.fighting_faces(4).is_empty());
}

#[test]
fn a_placed_piece_is_baked_where_its_data_puts_it() {
    let c = Catalog::embedded();
    let kit = shared();
    let mut p = KitPiece::new("b", "jersey_barrier", [100.0, 200.0, 5.0]);
    p.yaw_deg = 90.0;
    let mut draw = KitDraw::default();
    let diff = draw.update(&placed(&[p], &c), &kit, &c, &Env::default());
    assert_eq!(diff.rebuilt, vec![(1, 3)], "the chunk of its pivot (64 m chunks)");
    let (lo, hi) = draw.chunks[&(1, 3)].mesh.bounds().unwrap();
    // 3.0 x 0.62 x 0.9, turned a quarter: its length runs north-south now
    assert!((hi.y - lo.y - 3.0).abs() < 0.05 && (hi.x - lo.x - 0.62).abs() < 0.05, "{lo} .. {hi}");
    assert!((lo.z - 5.0).abs() < 0.01 && (5.7..=6.15).contains(&hi.z), "{lo} .. {hi}");
    assert!(((lo.x + hi.x) / 2.0 - 100.0).abs() < 0.01 && ((lo.y + hi.y) / 2.0 - 200.0).abs() < 0.01);
    // every normal is still a unit normal, and faces still face out (the top face looks up)
    for part in draw.chunks[&(1, 3)].mesh.parts.values() {
        assert!(part.normals.iter().all(|n| (Vec3::from_array(*n).length() - 1.0).abs() < 1e-3));
    }
}

#[test]
fn equal_pieces_build_once_and_a_one_piece_edit_rebuilds_one_chunk() {
    let c = Catalog::embedded();
    let kit = shared();
    let env = Env::default();
    // a hundred barriers over four chunks, and a few crates
    let mut pieces: Vec<KitPiece> = (0..100)
        .map(|i| {
            let mut p =
                KitPiece::new(format!("b{i}"), "jersey_barrier", [(i % 10) as f64 * 12.0, (i / 10) as f64 * 12.0, 0.0]);
            p.yaw_deg = i as f64 * 7.0;
            p
        })
        .collect();
    pieces.push(KitPiece::new("c0", "crates", [200.0, 10.0, 0.0]));
    let mut draw = KitDraw::default();
    let diff = draw.update(&placed(&pieces, &c), &kit, &c, &env);
    assert_eq!(draw.cache.builds, 2, "a hundred barriers build once (and the crates once)");
    assert_eq!(diff.rebuilt.len(), 5);
    let one = crate::harbour::props::mesh(CATALOG.iter().find(|p| p.id == "jersey_barrier").unwrap()).triangles();
    assert!(draw.triangles() >= 100 * one);
    // nothing changed: nothing rebuilt
    assert!(draw.update(&placed(&pieces, &c), &kit, &c, &env).is_empty());
    // one piece moves inside its chunk: that chunk alone
    pieces[0].position[0] += 1.0;
    let diff = draw.update(&placed(&pieces, &c), &kit, &c, &env);
    assert_eq!((diff.rebuilt.as_slice(), diff.removed.len()), ([(0, 0)].as_slice(), 0));
    assert_eq!(draw.cache.builds, 2, "moving builds no mesh");
    // a new size is a new mesh; a piece that leaves its chunk rebuilds both; the last piece of a chunk removes it
    pieces[0].dimensions_m = Some([4.0, 0.62, 0.9]);
    draw.update(&placed(&pieces, &c), &kit, &c, &env);
    assert_eq!(draw.cache.builds, 3);
    pieces[100].position = [5.0, 5.0, 0.0];
    let diff = draw.update(&placed(&pieces, &c), &kit, &c, &env);
    assert_eq!((diff.rebuilt.as_slice(), diff.removed.as_slice()), ([(0, 0)].as_slice(), [(3, 0)].as_slice()));
    // the map's weather is part of what a mesh depends on
    let snowy = Env { snow_m: 0.3, ..Env::default() };
    assert_eq!(draw.update(&placed(&pieces, &c), &kit, &c, &snowy).rebuilt.len(), 4);
}

/// The shared flicker check measures two faces against each other, not against the world's origin: a kilometre
/// out, small faces 5 cm apart are not a fight, and faces in one plane still are.
#[test]
fn the_flicker_check_is_right_far_from_the_origin() {
    let fights = |gap: f32, at: Vec3| {
        let mut m = ArtMesh::default();
        let l = Local::flat(at, Vec3::ONE, Some(true));
        // a small block, and a small plate of another paint let into its top: tops `gap` apart
        l.cuboid(&mut m, REQUEST_LIGHT, 0.0, 0.0, 0.0, 0.09, 0.07, 0.31);
        l.cuboid(&mut m, REQUEST_DARK, 0.013, 0.011, 0.2, 0.077, 0.059, 0.31 + gap);
        m.fighting_faces(8).len()
    };
    for at in [Vec3::ZERO, Vec3::new(1437.3, 1180.7, 61.9), Vec3::new(-2210.1, 905.3, 412.6)] {
        assert_eq!(fights(0.05, at), 0, "5 cm apart at {at}");
        assert_eq!(fights(0.004, at), 0, "4 mm apart at {at}");
        assert!(fights(0.0, at) > 0, "one plane at {at}");
    }
}

/// KR-010: a piece whose `wind` is `map` streams down the map's wind however it is turned; one that is not keeps
/// to its own +s.
#[test]
fn a_windsock_that_follows_the_map_streams_down_its_wind() {
    use vetf_sim::kit::Value;
    let c = Catalog::embedded();
    let kit = shared();
    // the wind comes from the west, so it blows east; the piece is turned a quarter left, so east is its -t
    let env = Env { wind_from_deg: 270.0, ..Env::default() };
    let build = |follow: bool, yaw: f64| {
        let mut p = KitPiece::new("p", "windsock".to_string(), [0.0; 3]);
        p.yaw_deg = yaw;
        if follow {
            p.settings.0.insert("wind".to_string(), Value::Text("map".to_string()));
        }
        let piece = placed(&[p], &c).remove(0);
        let key = piece.mesh_key(true);
        (
            build_local(find(&kit, "windsock"), &piece.ctx(&env, Detail::Full), &c.kit.request).mesh.bounds().unwrap(),
            key,
        )
    };
    let ((lo, hi), turned) = build(true, 90.0);
    assert!(lo.y < -1.5 && hi.y < 0.5 && hi.x < 0.5, "the sock streams along -t: {lo} .. {hi}");
    let ((lo, hi), own) = build(false, 90.0);
    assert!(hi.x > 1.5 && lo.y > -0.5, "its own +s: {lo} .. {hi}");
    assert_ne!(build(true, 0.0).1, turned, "two socks turned differently are two meshes");
    assert_eq!(build(false, 0.0).1, own, "pieces that do not follow the wind share a mesh whatever their turn");
}

/// DIRECTION_LOG 75: things stay flat, surfaces take their paints' patterns. Every piece but the kit's surfaces is
/// built as an object, vertex for vertex, and the flag is still there when the piece is baked into a map's mesh
/// beside a surface's.
#[test]
fn objects_are_built_flat_and_surfaces_are_not() {
    let c = Catalog::embedded();
    let kit = shared();
    for id in SURFACES.iter().filter(|id| **id != "building_shell") {
        assert!(c.pieces.contains_key(*id), "{id} is in SURFACES and not in the catalog");
    }
    let env = Env::default();
    let build = |id: &str| {
        let piece = &placed(&[KitPiece::new("p", id, [0.0; 3])], &c)[0];
        build_local(find(&kit, id), &piece.ctx(&env, Detail::Full), &c.kit.request).mesh
    };
    let flags = |m: &ArtMesh| -> (usize, usize) {
        let all = m.parts.values().map(|p| p.positions.len()).sum();
        (m.parts.values().map(|p| (0..p.positions.len()).filter(|i| p.is_flat(*i)).count()).sum(), all)
    };
    for a in kit.iter() {
        let (flat, all) = flags(&build(a.id));
        assert_eq!(flat, if is_object(a.id) { all } else { 0 }, "{}", a.id);
    }
    // a van (wood, steel), a fence and a dune in one mesh: the van's vertices are the flat ones, whatever the order
    let (van, fence, dune) = (build("service_van"), build("fence_chain_link"), build("dune"));
    let (van_n, fence_n, dune_n) = (flags(&van).1, flags(&fence).1, flags(&dune).1);
    for order in [[&fence, &van, &dune], [&van, &dune, &fence], [&dune, &fence, &van]] {
        let mut m = ArtMesh::default();
        for (i, piece) in order.into_iter().enumerate() {
            bake(piece, Mat4::from_translation(Vec3::new(20.0 * i as f32, 0.0, 0.0)), &mut m);
        }
        assert_eq!(flags(&m), (van_n, van_n + fence_n + dune_n));
        for p in m.parts.values() {
            assert!(p.flat.is_empty() || p.flat.len() == p.positions.len());
        }
    }
}
