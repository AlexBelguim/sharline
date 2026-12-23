//! HARBOUR FRONT's art: it builds, stays in budget, nothing flickers, the movers are where their collision is, and the
//! preview export.

use super::*;
use crate::harbour::mesh::to_design;
use vetf_map_harbour_front::port::{Shape, pieces};

#[test]
fn front_uses_its_own_daylight_and_painted_sky() {
    let lights = lighting::Lighting::embedded();
    let profile = &lights.maps[MAP_ID];
    for &style in lighting::LightingStyle::ALL {
        let day = profile.style(style);
        assert!(day.sun.shadows && day.sky.image.is_none());
    }
    assert!(profile.vibrant.ambient.brightness > lights.default.vibrant.ambient.brightness);
}

#[test]
fn chunking_keeps_prop_and_blend_attributes() {
    let mut m = ArtMesh::default();
    let corners = [Vec3::ZERO, Vec3::X, Vec3::Y];
    m.poly_w(Paint::Apron, &corners, Vec3::Z, &[0.2, 0.4, 0.8]);
    m.parts.get_mut(&Paint::Apron).unwrap().flat = vec![true, false, true];
    let chunks = split(m);
    let p = &chunks[&(0, 0)].parts[&Paint::Apron];
    for (i, &v) in p.positions.iter().enumerate() {
        let k = corners.iter().position(|&c| to_bevy(c).to_array() == v).unwrap();
        assert_eq!(p.is_flat(i), k != 1);
        assert_eq!(p.weight(i), [0.2, 0.4, 0.8][k]);
    }
}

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
        ("the Town Steps", 53.0, -70.0),
        ("the staff district", 116.0, -30.0),
        ("the Backreach", 184.0, 20.0),
        ("Berth 0", 275.0, 50.0),
    ] {
        assert!(near(x, y), "nothing drawn at {what}");
    }
}

/// Every fitting is drawn where it collides: it fills its box and stands out of it only by what hangs over it.
#[test]
fn the_fittings_fill_their_boxes() {
    use vetf_map_harbour_front::layout::Fit;
    let mut bad = Vec::new();
    for f in Fit::ALL {
        let (l, w, h) = f.size();
        for k in [0.1, 0.5, 0.9] {
            let m = fittings::mesh(f, k);
            let (a, b) = m.bounds().expect("drawn");
            let half = Vec3::new(l / 2.0, w / 2.0, 0.0);
            let (lo, hi) = (-half, Vec3::new(l / 2.0, w / 2.0, h));
            // what stands on a desk or hangs over a stove is above its box: a shot passes it, a player never meets it
            let over = match f {
                Fit::Range => 1.7,
                Fit::Workbench => 0.95,
                Fit::ChartTable => 0.55,
                Fit::Desk | Fit::XRay | Fit::SortHead | Fit::PackTable => 0.5,
                Fit::Cabinets | Fit::Sink | Fit::Washer | Fit::Counter | Fit::Conveyor => 0.32,
                Fit::MessTable => 0.11,
                _ => 0.06,
            };
            let out = (lo - a).max(b - hi);
            if out.x > 0.06 || out.y > 0.06 || out.z > over || a.z < -0.01 {
                bad.push(format!("{f:?} {a}..{b} stands out of {lo}..{hi}"));
            }
            let empty = (a - lo).max(hi - b);
            if f.solid() && empty.max_element() > 0.13 {
                bad.push(format!("{f:?} {a}..{b} leaves {lo}..{hi} part empty"));
            }
        }
    }
    assert!(bad.is_empty(), "{bad:#?}");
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

/// Every crane part is drawn where it collides, all round the loop: its art fills its piece's box and stands out of it
/// only by its trim.
#[test]
fn the_crane_parts_are_drawn_where_they_collide() {
    let port = port::port();
    let list: Vec<(Mover, ArtMesh)> = movers(port).into_iter().filter(|(m, _)| matches!(m, Mover::Rigid(_))).collect();
    let ms: Vec<Mover> = list.iter().map(|(m, _)| *m).collect();
    assert_eq!(list.len(), 2 * (port::GANTRY_PIECES - 2) + 2);
    for k in 0..40 {
        let t = port.period * k as f32 / 40.0;
        let now = pieces(port, &port.pose(t));
        for ((mover, mesh), (tf, shown)) in list.iter().zip(place(port, t, &ms)) {
            let Mover::Rigid(i) = *mover else { unreachable!() };
            let (role, Shape::Aabb(lo, hi), _) = now[i] else { panic!("piece {i} is no box") };
            assert!(shown);
            let (a, b) = mesh.bounds().expect("drawn");
            let off = to_design(tf.translation);
            let (a, b) = (a + off, b + off);
            // the knee braces and ladder on a leg, the hand rail on a girder, the trolley's end trucks on the girders,
            // the spreader's headblock and guide arms
            let slack = match role {
                PortRole::GantryLeg => 3.8,
                PortRole::GantryBeam => 1.15,
                PortRole::GantryTrolley => 0.45,
                PortRole::Spreader => 0.45,
                // the beacon under it
                PortRole::GantryCab => 0.25,
                _ => 0.12,
            };
            assert!(
                a.cmpge(lo - Vec3::splat(slack)).all() && b.cmple(hi + Vec3::splat(slack)).all(),
                "{role:?} {i} at {t}: drawn {a}..{b}, collides {lo}..{hi}"
            );
            // and nothing of the box is left undrawn (a bogie's frame stands in its leg's foot)
            assert!(
                a.cmple(lo + Vec3::new(0.12, 0.12, 0.95)).all() && b.cmpge(hi - Vec3::splat(0.12)).all(),
                "{role:?} {i} at {t}: drawn {a}..{b} leaves {lo}..{hi} part empty"
            );
        }
    }
}

/// The gantries hold together: each part's box meets the one that carries it, all round the loop.
#[test]
fn the_gantries_hold_together() {
    let port = port::port();
    let boxes = |t: f32, g: usize| -> Vec<(PortRole, Vec3, Vec3)> {
        let from = port.slots * port::TRUCK_PIECES + g * port::GANTRY_PIECES;
        pieces(port, &port.pose(t))[from..from + port::GANTRY_PIECES]
            .iter()
            .filter_map(|(r, s, _)| if let Shape::Aabb(a, b) = *s { Some((*r, a, b)) } else { None })
            .collect()
    };
    let meet = |a: &(PortRole, Vec3, Vec3), b: &(PortRole, Vec3, Vec3)| {
        a.1.cmple(b.2 + Vec3::splat(1e-3)).all() && b.1.cmple(a.2 + Vec3::splat(1e-3)).all()
    };
    for k in 0..60 {
        let t = port.period * k as f32 / 60.0;
        for g in 0..2 {
            let v = boxes(t, g);
            let held = |role, by| {
                for p in v.iter().filter(|p| p.0 == role) {
                    assert!(
                        v.iter().any(|q| q.0 == by && meet(p, q)),
                        "gantry {g} at {t}: a {role:?} hangs in the air"
                    );
                }
            };
            held(PortRole::GantryBeam, PortRole::GantryLeg);
            held(PortRole::GantryLeg, PortRole::GantryBogie);
            held(PortRole::GantryTrolley, PortRole::GantryBeam);
            held(PortRole::GantryCab, PortRole::GantryTrolley);
            held(PortRole::HungBox, PortRole::Spreader);
        }
    }
    // the ropes run from the trolley down to the spreader, whatever the hoist does
    let ms: Vec<Mover> = (0..4).map(Mover::Ropes).chain((0..2).map(Mover::StsTrolley)).collect();
    for k in 0..60 {
        let t = port.period * k as f32 / 60.0;
        let pose = port.pose(t);
        for (c, (tf, _)) in place(port, t, &ms).into_iter().enumerate().take(4) {
            let top = to_design(tf.translation).z;
            let under = if c < 2 { port::gantry::BEAMS.0 } else { scenery::STS_BOOM.1 };
            assert!((top - under).abs() < 0.3, "crane {c}'s ropes start at {top}, its trolley is at {under}");
            let foot = top - tf.scale.y;
            assert!((foot - pose.cranes[c].hoist - port::gantry::SPREADER_H).abs() < 0.01, "crane {c}: {foot}");
        }
    }
}

/// The art runs on the match's clock like the collision, however long the lobby stood open before it.
#[test]
fn the_movers_are_drawn_on_the_match_clock() {
    let clock = harbour::YardMovers { start_tick: 5_000, ..Default::default() };
    assert_eq!(drawn_tick(Some(&clock), 12_345), 7_345);
    assert_eq!(drawn_tick(None, 12_345), 12_345);
    let port = port::port();
    let hz = 60.0;
    let (brushes, _) = port::brushes_at(drawn_tick(Some(&clock), 12_345), hz);
    let now = pieces(port, &port.pose(port.secs(drawn_tick(Some(&clock), 12_345), 0.0, hz)));
    let ms: Vec<Mover> = movers(port).iter().map(|(m, _)| *m).collect();
    let places = place(port, port.secs(drawn_tick(Some(&clock), 12_345), 0.0, hz), &ms);
    for (m, (tf, shown)) in ms.iter().zip(places) {
        let Mover::Box { piece, .. } = *m else { continue };
        if !shown {
            continue;
        }
        assert!(now[piece].1.mid().is_some());
        let mid = (brushes[piece].min + brushes[piece].max) / 2.0;
        assert!((tf.translation.x - mid.x).abs() < 1e-2 && (tf.translation.z - mid.z).abs() < 1e-2);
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

/// Writes what `assets/maps/harbour_front/audit.py` compares and `rooms.py` builds on, in the design frame: every brush
/// that collides, the art's pieces, and the triangles the kit draws (what the models take over left out).
#[test]
#[ignore = "HARBOUR_LAYOUT=<folder> cargo test -p vetf_map_harbour_front_art export_the_layout -- --ignored"]
fn export_the_layout() {
    let dir = std::path::PathBuf::from(std::env::var("HARBOUR_LAYOUT").expect("HARBOUR_LAYOUT=<folder>"));
    let (level, mut layout) = vetf_map_harbour_front::build_art();
    let rect = |a: Vec3, b: Vec3| {
        let (p, q) = (to_design(a), to_design(b));
        (p.min(q).to_array(), p.max(q).to_array())
    };
    let brushes: Vec<_> = level
        .world
        .brushes
        .iter()
        .map(|b| {
            let (lo, hi) = rect(b.min, b.max);
            let planes: Vec<_> = b.planes.iter().map(|p| (to_design(p.normal).to_array(), p.dist)).collect();
            serde_json::json!({ "min": lo, "max": hi, "kind": format!("{:?}", b.kind), "look": format!("{:?}", b.look), "planes": planes })
        })
        .collect();
    let pieces: Vec<_> = layout
        .pieces
        .iter()
        .map(|p| {
            let (lo, hi) = rect(p.min, p.max);
            serde_json::json!({ "role": format!("{:?}", p.role), "look": format!("{:?}", p.look), "min": lo, "max": hi, "ramp": p.ramp.is_some() })
        })
        .collect();
    let yard: Vec<_> = layout
        .yard
        .pieces
        .iter()
        .map(|p| {
            let (lo, hi) = rect(p.min, p.max);
            serde_json::json!({ "role": format!("{:?}", p.role), "look": format!("{:?}", p.look), "min": lo, "max": hi, "ramp": p.ramp.is_some() })
        })
        .collect();
    let openings: Vec<_> = layout
        .openings
        .iter()
        .chain(&layout.yard.openings)
        .map(|o| {
            let (lo, hi) = rect(o.min, o.max);
            serde_json::json!({ "kind": format!("{:?}", o.kind), "min": lo, "max": hi })
        })
        .collect();
    let lamps: Vec<_> = works::room_lamps()
        .into_iter()
        .map(|(p, g)| (p.to_array(), format!("{g:?}")))
        .chain(pieces::depot_lamps().map(|p| (p.to_array(), "Depot".into())))
        .collect();
    let rails: Vec<_> = layout.rails.iter().map(|&(a, b)| rect(a, b)).collect();
    drop(berth::separate(&mut layout.yard));
    drop(transfer::separate(&mut layout));
    drop(ship::separate(&mut layout));
    drop(lorries::separate(&mut layout));
    drop(steelwork::separate(&mut layout));
    let (art, ..) = meshes_and_boxes(&layout, false);
    let mut bin: Vec<u8> = Vec::new();
    let mut parts = Vec::new();
    for (far, group) in [(false, art.site()), (true, art.far)] {
        for (paint, p) in group.parts {
            let from = bin.len() / 36;
            for &i in &p.indices {
                let v = to_design(Vec3::from_array(p.positions[i as usize]));
                bin.extend(v.to_array().iter().flat_map(|f| f.to_le_bytes()));
            }
            parts.push(serde_json::json!({ "paint": format!("{paint:?}"), "far": far, "from": from, "count": p.indices.len() / 3 }));
        }
    }
    let out = serde_json::json!({ "brushes": brushes, "pieces": pieces, "yard": yard, "openings": openings, "rails": rails, "lamps": lamps, "drawn": parts });
    std::fs::write(dir.join("harbour_layout.json"), out.to_string()).unwrap();
    std::fs::write(dir.join("harbour_drawn.bin"), bin).unwrap();
}
