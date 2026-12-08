//! HARBOUR FRONT's art: it builds, stays in budget, nothing flickers, the movers are where their collision is, and the
//! preview export.

use super::*;
use crate::harbour::mesh::to_design;
use vetf_sim::maps::new_maps::harbour_front::port::{Shape, pieces};

#[test]
fn it_draws_its_own_art_and_only_its_own() {
    assert!(draws_own_art("harbour_front"));
    assert!(!draws_own_art("harbour_yard"));
}

/// The static art builds, in a budget a mid-range card draws comfortably (Harbour Yard's site is the yardstick).
#[test]
fn the_art_builds_within_budget() {
    let art = build_art();
    let site = art.site().triangles();
    let far = art.far.triangles();
    assert!(site > 50_000, "the site has art: {site}");
    assert!(site < 2_500_000, "site: {site} triangles");
    assert!(far < 1_500_000, "beyond: {far} triangles");
    assert!(art.chunks.len() >= 6, "{} chunks", art.chunks.len());
    // the new sectors are drawn: something in each
    let all = art.site();
    let near = |x: f32, y: f32| {
        all.parts.values().any(|p| {
            p.positions.iter().any(|v| {
                let d = to_design(Vec3::from_array(*v));
                (d.x - x).abs() < 4.0 && (d.y - y).abs() < 4.0
            })
        })
    };
    for (what, x, y) in [
        ("the street", 30.0, -8.0),
        ("a depot", 25.0, -30.0),
        ("the block", 125.0, 20.0),
        ("the apron", 180.0, 52.0),
        ("the ship", 190.0, 80.0),
    ] {
        assert!(near(x, y), "nothing drawn at {what}");
    }
}

/// No two paints fight for the same pixels in the site.
#[test]
fn no_faces_flicker() {
    let art = build_art();
    let bad = art.site().fighting_faces(40);
    assert!(bad.is_empty(), "{} fights: {bad:#?}", bad.len());
}

/// Every truck and crane mover shows where its collision is: a box shows in its box's place, a crane part moves as
/// its piece does, a truck slot shows exactly one tractor while it has a truck.
#[test]
fn the_movers_follow_their_collision() {
    let port = port::port();
    let list = movers(port);
    let ms: Vec<Mover> = list.iter().map(|(m, _)| *m).collect();
    for k in 0..48 {
        let t = port.period * k as f32 / 48.0;
        let places = place(port, t, &ms);
        let pose = port.pose(t);
        let now = pieces(port, &pose);
        for slot in 0..port.slots {
            let shown = ms
                .iter()
                .zip(&places)
                .filter(|(m, p)| matches!(m, Mover::Tractor { slot: s, .. } if *s == slot) && p.1)
                .count();
            assert_eq!(shown, usize::from(pose.trucks[slot].is_some()), "slot {slot} at {t}");
        }
        for (i, (_, shape, _)) in now.iter().enumerate() {
            let boxes: Vec<_> = ms
                .iter()
                .zip(&places)
                .filter(|(m, p)| matches!(m, Mover::Box { piece, .. } if *piece == i) && p.1)
                .collect();
            match shape {
                Shape::Parked => assert!(boxes.is_empty(), "piece {i} is parked but shows a box at {t}"),
                _ => {
                    if ms.iter().any(|m| matches!(m, Mover::Box { piece, .. } if *piece == i)) {
                        assert_eq!(boxes.len(), 1, "piece {i} at {t}");
                        let at = boxes[0].1.0.translation;
                        let mid = shape.mid().unwrap();
                        let want = to_bevy(Vec3::new(mid.x, mid.y, 0.0));
                        assert!(
                            (at.x - want.x).abs() < 1e-3 && (at.z - want.z).abs() < 1e-3,
                            "piece {i}: {at} vs {want}"
                        );
                    }
                }
            }
        }
    }
}

/// Writes the built art for the browser preview (`harbour.bin` and `harbour.json` in the folder `HARBOUR_PREVIEW`
/// names), the moving parts posed at `HARBOUR_T` seconds of the port's loop (default 40).
#[test]
#[ignore = "HARBOUR_PREVIEW=<folder> cargo test -p val_etf export_harbour_front_preview -- --ignored"]
fn export_harbour_front_preview() {
    let dir = std::path::PathBuf::from(std::env::var("HARBOUR_PREVIEW").expect("HARBOUR_PREVIEW=<folder>"));
    let art = build_art();
    let t: f32 = std::env::var("HARBOUR_T").ok().and_then(|v| v.parse().ok()).unwrap_or(40.0);
    let port = port::port();
    let mut moving = ArtMesh::default();
    let list = movers(port);
    let ms: Vec<Mover> = list.iter().map(|(m, _)| *m).collect();
    for ((_, mut m), (tf, shown)) in list.into_iter().zip(place(port, t, &ms)) {
        if !shown {
            continue;
        }
        for p in m.parts.values_mut() {
            for v in &mut p.positions {
                *v = tf.transform_point(Vec3::from_array(*v)).to_array();
            }
            for n in &mut p.normals {
                *n = (tf.rotation * Vec3::from_array(*n)).normalize_or_zero().to_array();
            }
        }
        kit::merge(&mut moving, m);
    }
    let classic = vetf_sim::maps::harbour_yard::crane::classic();
    let pose = classic.pose(classic.secs((t * 60.0) as u32, 0.0, 60.0));
    for part in cranes::yard_parts() {
        let tf = cranes::yard_place(part, &pose);
        let mut m = cranes::yard_part_mesh(part);
        for p in m.parts.values_mut() {
            for v in &mut p.positions {
                *v = tf.transform_point(Vec3::from_array(*v)).to_array();
            }
        }
        kit::merge(&mut moving, m);
    }
    let mut bin: Vec<u8> = Vec::new();
    let mut parts = Vec::new();
    for (far, group) in [(false, art.site()), (true, art.far), (false, moving)] {
        for (paint, p) in group.parts {
            let (vo, vn) = (bin.len(), p.positions.len());
            bin.extend(p.positions.iter().flatten().flat_map(|f| f.to_le_bytes()));
            let no = bin.len();
            bin.extend(p.normals.iter().flatten().flat_map(|f| f.to_le_bytes()));
            let io = bin.len();
            bin.extend(p.indices.iter().flat_map(|i| i.to_le_bytes()));
            let e = paint.emissive();
            parts.push(serde_json::json!({
                "paint": format!("{paint:?}"), "rgb": paint.srgb(), "rough": paint.roughness(),
                "emissive": e.red > 0.0, "far": far, "pos": vo, "nrm": no, "idx": io, "verts": vn,
                "count": p.indices.len(),
            }));
        }
    }
    let u = HarbourArtData::embedded().cel.uniform();
    let v = |v: Vec4| v.to_array();
    let index = serde_json::json!({ "parts": parts, "cel": v(u.bands), "warm": v(u.warm), "cool": v(u.cool), "ground": v(u.ground) });
    std::fs::write(dir.join("harbour.bin"), bin).unwrap();
    std::fs::write(dir.join("harbour.json"), index.to_string()).unwrap();
}
