//! HULLFALL's art tests: no two paints fight for the same pixels, every chunk holds to its triangle budget, the ground
//! drawn is the ground stood on, and the Bow's art goes where its collision is.

use super::*;
use crate::harbour::mesh::to_design;
use std::sync::OnceLock;
use vetf_map_hullfall::terrain::field;

fn art() -> &'static HullMeshes {
    static A: OnceLock<HullMeshes> = OnceLock::new();
    A.get_or_init(build_art)
}

#[test]
fn it_only_draws_hullfall() {
    assert!(draws_own_art("hullfall"));
    assert!(!draws_own_art("harbour_yard"));
}

/// The fights among `mesh`'s faces, checked tile by tile with each 16 m tile moved to the origin (a face's plane
/// offset is measured from the origin: a hand-sized face hundreds of metres out has a normal rough enough in f32 to put
/// its offset a few centimetres off, which matched faces 3 cm apart; moving by a multiple of 16 m is exact). A face is
/// checked in every tile its box touches. Each fight as "tile (design origin): fight". (As Hollow Sun's tests do.)
fn fights_by_tile(mesh: &ArtMesh, limit: usize) -> Vec<String> {
    use crate::harbour::mesh::Part;
    const TILE: f32 = 16.0;
    let mut tiles: std::collections::BTreeMap<(i32, i32, i32), ArtMesh> = Default::default();
    for (paint, part) in &mesh.parts {
        for t in part.indices.chunks(3) {
            let p = [0, 1, 2].map(|k| Vec3::from_array(part.positions[t[k] as usize]));
            let (lo, hi) = ((p[0].min(p[1]).min(p[2]) / TILE).floor(), (p[0].max(p[1]).max(p[2]) / TILE).floor());
            for x in lo.x as i32..=hi.x as i32 {
                for y in lo.y as i32..=hi.y as i32 {
                    for z in lo.z as i32..=hi.z as i32 {
                        let origin = Vec3::new(x as f32, y as f32, z as f32) * TILE;
                        let out: &mut Part = tiles.entry((x, y, z)).or_default().parts.entry(*paint).or_default();
                        let base = out.positions.len() as u32;
                        for k in 0..3 {
                            out.positions.push((p[k] - origin).to_array());
                            out.normals.push(part.normals[t[k] as usize]);
                        }
                        out.indices.extend([base, base + 1, base + 2]);
                    }
                }
            }
        }
    }
    let mut found = Vec::new();
    for ((x, y, z), tile) in &tiles {
        let origin = to_design(Vec3::new(*x as f32, *y as f32, *z as f32) * TILE);
        for f in tile.fighting_faces(limit) {
            found.push(format!("tile {origin}: {f}"));
        }
        if found.len() >= limit {
            break;
        }
    }
    found
}

/// The triangles of `mesh` within `band` metres of the map's edge (design 0..1000 x 0..800).
fn edge_band(mesh: &ArtMesh, band: f32) -> ArtMesh {
    let mut out = ArtMesh::default();
    for (paint, part) in &mesh.parts {
        for t in part.indices.chunks(3) {
            let near = t.iter().any(|&i| {
                let d = to_design(Vec3::from_array(part.positions[i as usize]));
                d.x < band || d.y < band || d.x > 1000.0 - band || d.y > 800.0 - band
            });
            if near {
                let o = out.parts.entry(*paint).or_default();
                let base = o.positions.len() as u32;
                for &i in t {
                    o.positions.push(part.positions[i as usize]);
                    o.normals.push(part.normals[i as usize]);
                }
                o.indices.extend([base, base + 1, base + 2]);
            }
        }
    }
    out
}

fn report(bad: &mut Vec<String>) {
    bad.sort();
    bad.dedup();
    // grouped by the pair of paints (and the chunk), one example of each
    let mut groups: std::collections::BTreeMap<String, (usize, String)> = std::collections::BTreeMap::new();
    for s in bad.iter() {
        let pair = s.split(" at ").next().unwrap_or(s);
        let key = pair.rsplit(": ").next().unwrap_or(pair).to_string();
        let e = groups.entry(key).or_insert((0, s.clone()));
        e.0 += 1;
    }
    assert!(
        bad.is_empty(),
        "{} fights in {} groups:\n{}",
        bad.len(),
        groups.len(),
        groups.iter().take(120).map(|(k, (n, e))| format!("{n} x {k}: {e}")).collect::<Vec<_>>().join("\n")
    );
}

/// The site's chunks (each, and against the ground and the water), the Bow with its doors and its pad, and the far
/// hills: nothing fights.
#[test]
fn no_faces_flicker() {
    let a = art();
    let mut bad = Vec::new();
    let mut ground = ArtMesh::default();
    for c in &a.ground {
        ground.append(&c.mesh);
    }
    // (a blend skirt lies on its ground's own triangles by design: the shader's depth bias draws it over them)
    for part in ground.parts.values_mut() {
        *part = std::mem::take(part).split_skirts().0;
    }
    ground.append(&a.water);
    bad.extend(fights_by_tile(&ground, 1000));
    // the site's chunks with the ground and the water, all at once (every 16 m tile on its own sees each face that
    // touches it, whichever chunk it was filed in)
    let mut all = ground.clone();
    for m in a.site.values() {
        all.append(m);
    }
    bad.extend(fights_by_tile(&all, 1000));
    let mut bow = a.bow.clone();
    bow.append(&a.bow_doors);
    let mut lit = bow.clone();
    lit.append(&a.pad_live);
    bad.extend(fights_by_tile(&lit, 1000));
    bow.append(&a.pad_dead);
    bad.extend(fights_by_tile(&bow, 1000));
    // the far hills with the ground along the map's edge, where they meet (the far hills' faces are kilometres
    // across: checked whole, not by tile; the rest of the ground is checked by tile above, as checked whole its
    // faces hundreds of metres out are too coarse in f32 to tell from their neighbours)
    let mut far = a.far.clone();
    far.append(&edge_band(&ground, 40.0));
    bad.extend(far.fighting_faces(1000));
    report(&mut bad);
}

/// MAP.md 15: the terrain 0.3 M (8k a chunk), a chunk of the wreck, a village or the forest 120k, the Bow 60k, the
/// hills 10k; the whole map about 3 M.
#[test]
fn the_triangle_budget_holds() {
    let a = art();
    // (every chunk over its budget, not only the first)
    let mut over: Vec<String> = a
        .ground
        .iter()
        // (10 000 since the blend skirts, DIRECTION_LOG 74: every ground triangle on a border between two paints
        // is drawn a second time as the skirt; 8 000 before them)
        .filter(|c| c.mesh.triangles() > 10_000)
        .map(|c| format!("ground chunk {} {}: {}", c.i, c.j, c.mesh.triangles()))
        .collect();
    over.extend(
        a.site
            .iter()
            .filter(|(_, m)| m.triangles() > 120_000)
            .map(|((i, j), m)| format!("site chunk {i} {j}: {}", m.triangles())),
    );
    assert!(
        over.is_empty(),
        "{}",
        over.join(
            "
"
        )
    );
    let ground: usize = a.ground.iter().map(|c| c.mesh.triangles()).sum();
    // (330 000 with the skirts; 300 000 before them)
    assert!(ground <= 330_000, "the ground: {ground}");
    let bow = a.bow.triangles() + a.bow_doors.triangles() + a.pad_live.triangles();
    assert!(bow <= 60_000, "the Bow: {bow}");
    assert!(a.far.triangles() <= 10_000, "{}", a.far.triangles());
    let total = a.ground.iter().map(|c| c.mesh.triangles()).sum::<usize>()
        + a.site.values().map(|m| m.triangles()).sum::<usize>()
        + bow;
    assert!(total <= 3_000_000, "{total}");
}

/// Prints the triangle counts against the budget (`cargo test -p val_etf --bin val_etf hullfall_budget -- --ignored
/// --nocapture`).
#[test]
#[ignore = "prints the budget"]
fn print_hullfall_budget() {
    let a = art();
    let g: Vec<usize> = a.ground.iter().map(|c| c.mesh.triangles()).collect();
    let s: Vec<((i32, i32), usize)> = a.site.iter().map(|(k, m)| (*k, m.triangles())).collect();
    println!("ground: {} total, {} max a chunk", g.iter().sum::<usize>(), g.iter().max().unwrap_or(&0));
    for (c, n) in a.ground.iter().zip(&g) {
        if *n > 6000 {
            let by: Vec<String> = c.mesh.parts.iter().map(|(k, v)| format!("{k:?} {}", v.indices.len() / 3)).collect();
            println!("  ground chunk {} {}: {n}: {}", c.i, c.j, by.join(", "));
        }
    }
    println!("site: {} total, max {:?}", s.iter().map(|x| x.1).sum::<usize>(), s.iter().max_by_key(|x| x.1));
    println!("bow: {} + doors {} + pad {}", a.bow.triangles(), a.bow_doors.triangles(), a.pad_live.triangles());
    println!("far: {}", a.far.triangles());
}

#[test]
fn the_ground_covers_the_map_and_matches_the_collision() {
    let a = art();
    let (mut lo, mut hi) = (Vec3::splat(f32::INFINITY), Vec3::splat(f32::NEG_INFINITY));
    for c in &a.ground {
        let (p, q) = c.mesh.bounds().unwrap();
        lo = lo.min(p);
        hi = hi.max(q);
    }
    assert!(lo.x <= 0.0 && lo.y <= 0.0 && hi.x >= 999.0 && hi.y >= 799.0, "{lo} {hi}");
    let hf = field();
    for c in a.ground.iter().step_by(3) {
        for p in c.mesh.parts.values() {
            for v in p.positions.iter().step_by(7) {
                let d = to_design(Vec3::from_array(*v));
                let g = hf.height_at(Vec3::new(d.x.clamp(0.01, 999.99), 0.0, -d.y.clamp(0.01, 799.99))).unwrap();
                assert!((d.z - g).abs() < 0.06, "the ground drawn at {d} is {} off", d.z - g);
            }
            // and between its corners: each triangle's middle within the merge's tolerance
            for t in p.indices.chunks(3).step_by(5) {
                let m = t.iter().map(|&i| to_design(Vec3::from_array(p.positions[i as usize]))).sum::<Vec3>() / 3.0;
                let g = hf.height_at(Vec3::new(m.x, 0.0, -m.y)).unwrap();
                assert!(
                    (m.z - g).abs() < 2.0 * ground::FOREST_TOL + 0.02,
                    "the ground drawn at {m} is {} off",
                    m.z - g
                );
            }
        }
    }
}

/// The ground's tiles (merged blocks and 100 m chunks) meet at shared vertices: no triangle edge runs past a grid
/// vertex another triangle uses (a T-junction, which opens a crack to the sky between neighbouring tiles).
#[test]
fn neighbouring_ground_tiles_share_their_edges() {
    use std::collections::HashSet;
    let a = art();
    let key = |v: Vec3| ((v.x * 100.0).round() as i64, (v.y * 100.0).round() as i64);
    let mut verts: HashSet<(i64, i64)> = HashSet::new();
    let mut edges: Vec<(Vec3, Vec3)> = Vec::new();
    for c in &a.ground {
        for p in c.mesh.parts.values() {
            let pos: Vec<Vec3> = p.positions.iter().map(|v| to_design(Vec3::from_array(*v))).collect();
            verts.extend(pos.iter().map(|v| key(*v)));
            for t in p.indices.chunks(3) {
                for k in 0..3 {
                    edges.push((pos[t[k] as usize], pos[t[(k + 1) % 3] as usize]));
                }
            }
        }
    }
    let mut bad = Vec::new();
    for (p, q) in edges {
        // only edges along a grid line can pass a grid vertex
        let (dx, dy) = ((q.x - p.x).abs(), (q.y - p.y).abs());
        let n = if dx < 1e-3 {
            dy.round() as i32
        } else if dy < 1e-3 {
            dx.round() as i32
        } else {
            0
        };
        for k in 1..n {
            let m = p + (q - p) * (k as f32 / n as f32);
            if (m.x - m.x.round()).abs() < 1e-3 && (m.y - m.y.round()).abs() < 1e-3 && verts.contains(&key(m)) {
                bad.push(format!("an edge {p}..{q} passes the vertex at ({:.0}, {:.0})", m.x, m.y));
            }
        }
    }
    bad.sort();
    bad.dedup();
    assert!(
        bad.is_empty(),
        "{} T-junctions, e.g.:\n{}",
        bad.len(),
        bad.iter().take(8).cloned().collect::<Vec<_>>().join("\n")
    );
}

/// The Bow's art follows its collision: the transform from the posed brushes puts each hull-local point where the
/// posed frame does, at every stage, and its doors and pad read the stage.
#[test]
fn the_bow_art_goes_where_the_collision_is() {
    for stage in 0..=3 {
        let pose = bow::stage_pose(stage);
        let f = bow::frame(pose);
        let brushes: Vec<_> = bow::posed(pose, stage).iter().map(|p| p.brush()).collect();
        let g = bow::frame_of(&brushes).expect("the Bow's frame from its brushes");
        let t = frame_transform(&g);
        for l in [Vec3::ZERO, Vec3::new(90.0, 16.0, 20.0), Vec3::new(63.0, 0.0, 7.7), Vec3::new(10.0, -16.0, 1.5)] {
            let drawn = t.transform_point(to_bevy(l));
            let want = to_bevy(f.p(l));
            assert!(
                drawn.distance(want) < 0.01,
                "stage {stage}: local {l} drawn at {drawn}, the collision has it at {want}"
            );
        }
        assert_eq!(bow::stage_of(&g), stage);
        assert_eq!(bow::doors_jammed(&brushes), !bow::jammed_shut(stage).is_empty());
    }
}

/// The preview's views: (name, eye, target, bird), design frame. Player views stand 1.7 m over a floor.
fn views() -> Vec<serde_json::Value> {
    use vetf_map_hullfall::hulls::AFT_S;
    use vetf_map_hullfall::layout::*;
    use vetf_map_hullfall::places;
    use vetf_map_hullfall::terrain::ground;
    let eye = 1.7;
    let on = |p: Vec2| p.extend(ground(p.x, p.y) + eye);
    let bow0 = bow::frame(bow::stage_pose(0));
    let lf = places::lookout_frame();
    let c = crater();
    let fb = bridges()[0];
    let pw = PINEWATCH;
    let list: Vec<(&str, Vec3, Vec3, bool)> = vec![
        ("Bird: HULLFALL from straight above", Vec3::new(500.0, 395.0, 1100.0), Vec3::new(500.0, 400.0, 0.0), true),
        (
            "Bird: the scar and the wreck from the south-east",
            Vec3::new(1000.0, -120.0, 380.0),
            Vec3::new(520.0, 420.0, 0.0),
            true,
        ),
        (
            "Player: the Ember Field, looking down the scar to the holds",
            q3(140.0, 4.0, scar_floor(140.0) + eye),
            q3(330.0, 0.0, 6.0),
            false,
        ),
        (
            "Player: in Hold Aft on the tank top, looking to the Spine Gap",
            AFT_S.frame().p(Vec3::new(6.0, 2.0, eye)),
            AFT_S.frame().p(Vec3::new(80.0, 0.0, 5.0)),
            false,
        ),
        (
            "Player: the Bow over the gorge, from the Furrow",
            q3(515.0, 14.0, scar_floor(515.0) + eye),
            bow0.p(Vec3::new(50.0, 0.0, 10.0)),
            false,
        ),
        (
            "Player: in the Bow on the crew deck, looking to the bridge",
            bow0.p(Vec3::new(28.0, -8.0, bow::CREW_DECK + eye)),
            bow0.p(Vec3::new(80.0, -6.0, bow::CREW_DECK + 2.5)),
            false,
        ),
        (
            "Player: the Listener's crater from its rim",
            on(c + Vec2::new(-8.0, 38.0)),
            c.extend(CRATER_FLOOR_Z + 4.0),
            false,
        ),
        (
            "Player: the Fire Lookout, looking down on the Recovery Camp",
            lf.p(Vec3::new(4.0, 0.0, places::LOOKOUT_TOP - lf.o.z + eye)),
            CAMP.extend(ground(CAMP.x, CAMP.y)),
            false,
        ),
        ("Player: Pinewatch's street", on(pw + Vec2::new(-2.0, 5.0)), on(pw + Vec2::new(10.0, -16.0)), false),
        (
            "Player: the gorge from the Gorge Footbridge",
            fb.mid.extend(places::DECK + eye),
            (fb.mid + Vec2::new(0.0, -120.0)).extend(-8.0),
            false,
        ),
    ];
    list.into_iter().map(|(n, e, t, b)| serde_json::json!([n, e.to_array(), t.to_array(), b])).collect()
}

/// Writes the built art for the browser preview (`hullfall.bin` and `hullfall.json` in the folder `HULLFALL_PREVIEW`
/// names), the way Harbour Yard's `export_harbour_preview` does. The Bow is written at its starting pose.
#[test]
#[ignore = "HULLFALL_PREVIEW=<folder> cargo test -p val_etf export_hullfall_preview -- --ignored"]
fn export_hullfall_preview() {
    let dir = std::path::PathBuf::from(std::env::var("HULLFALL_PREVIEW").expect("HULLFALL_PREVIEW=<folder>"));
    let a = art();
    let mut near = ArtMesh::default();
    for c in &a.ground {
        near.append(&c.mesh);
    }
    for m in a.site.values() {
        near.append(m);
    }
    near.append(&a.water);
    // the Bow posed at the start
    let t = frame_transform(&bow::frame(bow::stage_pose(0)));
    let mut b = a.bow.clone();
    b.append(&a.pad_live);
    for p in b.parts.values_mut() {
        for v in p.positions.iter_mut() {
            *v = t.transform_point(Vec3::from_array(*v)).to_array();
        }
        for n in p.normals.iter_mut() {
            *n = (t.rotation * Vec3::from_array(*n)).to_array();
        }
    }
    near.append(&b);
    let mut bin: Vec<u8> = Vec::new();
    let mut parts = Vec::new();
    for (far, group) in [(false, &near), (true, &a.far)] {
        for (paint, p) in &group.parts {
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
    let index = serde_json::json!({ "parts": parts, "cel": v(u.bands), "warm": v(u.warm), "cool": v(u.cool), "ground": v(u.ground), "views": views() });
    std::fs::write(dir.join("hullfall.bin"), bin).unwrap();
    std::fs::write(dir.join("hullfall.json"), index.to_string()).unwrap();
}
