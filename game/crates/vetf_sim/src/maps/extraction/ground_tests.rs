//! Landfall Valley's ground (DIRECTION_LOG 38): the roads, paths and the highway lie on their ground (no terrain
//! through them, no surface hanging over it); every deck meets its road and its banks at its own level; a sprinting
//! player crosses every bridge; no hedge or tree stands on a road or path, and nothing grows on a deck or in the
//! river; the finish's stalled traffic leaves ways across the highway (DIRECTION_LOG 40). The map is built by
//! `assets/maps/extraction/src/terrain.py` and `build_map_data.py`; `audit_terrain.py` runs the same checks over the
//! whole map and names every spot.
use super::*;
use crate::data::GameData;
use crate::input::{Buttons, InputFrame};
use crate::movement::{self, MoveModifiers, MoveState};
use glam::{Vec2, Vec3};
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::OnceLock;

fn assets() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../assets")
}

fn map() -> &'static ExtractionMap {
    static MAP: OnceLock<ExtractionMap> = OnceLock::new();
    MAP.get_or_init(|| load(&assets()).expect("the extraction map loads"))
}

/// Design (x, y, z) to Bevy.
fn b(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3::new(x, z, -y)
}

/// The road surfaces of the static kit (`kit/static.glb`): roads, tracks and paths, the highway, markings, kerbs and
/// pavements; the finish's path strips (DIRECTION_LOG 40: footpaths, field tracks, gravel lanes).
const ROAD_MATERIALS: [&str; 10] =
    ["Asphalt", "AsphaltDark", "Gravel", "Dirt", "Marking", "Kerb", "Paving", "LfPath", "LfLane", "LfGravel"];

/// The static kit's triangles (Bevy space: its nodes carry no transform) by material name (`M_X_<name>`), read
/// straight from the GLB's JSON and binary chunks.
fn kit_triangles() -> &'static HashMap<String, Vec<[Vec3; 3]>> {
    static TRIS: OnceLock<HashMap<String, Vec<[Vec3; 3]>>> = OnceLock::new();
    TRIS.get_or_init(|| {
        let bytes = std::fs::read(assets().join("maps/extraction/kit/static.glb")).expect("the static kit");
        let u32_at = |o: usize| u32::from_le_bytes(bytes[o..o + 4].try_into().unwrap()) as usize;
        assert_eq!(&bytes[0..4], b"glTF");
        let json_len = u32_at(12);
        let json: serde_json::Value = serde_json::from_slice(&bytes[20..20 + json_len]).expect("GLB JSON");
        let bin_start = 20 + json_len + 8;
        let bin = &bytes[bin_start..bin_start + u32_at(20 + json_len)];
        let accessor = |i: u64| -> (usize, usize, u64) {
            let a = &json["accessors"][i as usize];
            let view = &json["bufferViews"][a["bufferView"].as_u64().unwrap() as usize];
            let offset = view["byteOffset"].as_u64().unwrap_or(0) + a["byteOffset"].as_u64().unwrap_or(0);
            (offset as usize, a["count"].as_u64().unwrap() as usize, a["componentType"].as_u64().unwrap())
        };
        let f32_at = |o: usize| f32::from_le_bytes(bin[o..o + 4].try_into().unwrap());
        let mut out: HashMap<String, Vec<[Vec3; 3]>> = HashMap::new();
        for node in json["nodes"].as_array().unwrap() {
            let Some(mesh) = node["mesh"].as_u64() else { continue };
            for prim in json["meshes"][mesh as usize]["primitives"].as_array().unwrap() {
                let material = json["materials"][prim["material"].as_u64().unwrap() as usize]["name"]
                    .as_str()
                    .unwrap_or_default()
                    .trim_start_matches("M_X_")
                    .to_string();
                if !ROAD_MATERIALS.contains(&material.as_str()) {
                    continue;
                }
                let (po, pn, _) = accessor(prim["attributes"]["POSITION"].as_u64().unwrap());
                let pos: Vec<Vec3> = (0..pn)
                    .map(|k| Vec3::new(f32_at(po + k * 12), f32_at(po + k * 12 + 4), f32_at(po + k * 12 + 8)))
                    .collect();
                let (io, icount, kind) = accessor(prim["indices"].as_u64().unwrap());
                let index = |k: usize| match kind {
                    5123 => u16::from_le_bytes(bin[io + k * 2..io + k * 2 + 2].try_into().unwrap()) as usize,
                    _ => u32::from_le_bytes(bin[io + k * 4..io + k * 4 + 4].try_into().unwrap()) as usize,
                };
                let list = out.entry(material).or_default();
                for t in 0..icount / 3 {
                    list.push([pos[index(t * 3)], pos[index(t * 3 + 1)], pos[index(t * 3 + 2)]]);
                }
            }
        }
        out
    })
}

/// Up-facing triangles of the road surfaces (not the kerbs' and pavements' faces).
fn road_tops() -> impl Iterator<Item = (&'static str, [Vec3; 3])> {
    kit_triangles().iter().flat_map(|(m, tris)| tris.iter().map(move |t| (m.as_str(), *t))).filter(|(_, [a, b, c])| {
        let n = (*b - *a).cross(*c - *a);
        n.length() > 1e-5 && n.normalize().y > 0.9
    })
}

/// No terrain shows through a road, a track, a path or the highway (it was through the whole highway deck and at
/// every bridgehead, DIRECTION_LOG 38), and none hangs in the air: each road surface lies within a few centimetres
/// over what is under it (the terrain, a deck, the U1 slab).
#[test]
fn roads_paths_and_the_highway_lie_on_their_ground() {
    let m = map();
    let w = &m.level.world;
    let (mut checked, mut pokes, mut floats) = (0usize, Vec::new(), Vec::new());
    for (k, (material, [a, b, c])) in road_tops().enumerate() {
        let centre = (a + b + c) / 3.0;
        for p in [centre, (a + b) * 0.5, (b + c) * 0.5, (a + c) * 0.5] {
            // over a hole the Showhome v3 kit or a site's floor is the ground
            let Some(ground) = m.terrain.height_at(p) else { continue };
            checked += 1;
            if ground - p.y > 0.01 {
                pokes.push((material, Vec2::new(p.x, -p.z), ground - p.y));
            }
        }
        // every third triangle: what is under it (the surfaces are ribbons with no collision of their own)
        if k % 3 == 0 {
            let start = centre + Vec3::Y * 0.02;
            if let Some((d, _)) = w.raycast(start, Vec3::NEG_Y, 3.0) {
                let gap = d - 0.02;
                let limit = if matches!(material, "Kerb" | "Paving") { 0.25 } else { 0.1 };
                if gap > limit {
                    floats.push((material, Vec2::new(centre.x, -centre.z), gap));
                }
            }
        }
    }
    assert!(checked > 60_000, "the road surfaces are in the kit: {checked} points");
    assert!(
        pokes.is_empty(),
        "terrain over a road surface at {} points, e.g. {:?}",
        pokes.len(),
        &pokes[..pokes.len().min(8)]
    );
    assert!(floats.is_empty(), "road surfaces hanging over the ground: {:?}", &floats[..floats.len().min(8)]);
}

/// Every deck (the Road Bridge C2, the Dirt Bridge C1, the Weir C3, the overpass O1) meets its road and its banks at
/// its own level: its top where the terrain says, the ground just past each end level with it across its width, and
/// the river decks' ends (corner to corner) on the bank tops, not over the riprap. The collision top is where the
/// deck is drawn.
#[test]
fn the_decks_meet_their_roads_and_banks_level() {
    let m = map();
    let w = &m.level.world;
    let decks = &m.terrain_header.crossings;
    for id in ["C1", "C2", "C3", "O1"] {
        assert!(decks.contains_key(id), "{id} is in terrain.json");
    }
    let bank = m.terrain_header.water.bank_top;
    for (id, d) in decks {
        let (a, bb) = (Vec2::from(d.a), Vec2::from(d.b));
        let along = (bb - a).normalize();
        let across = along.perp();
        for (end, out, top) in [(a, -along, d.top[0]), (bb, along, d.top[1])] {
            // the deck's top 0.8 m in from its end, on its axis
            let on = end - out * 0.8;
            let hit = w.raycast(b(on.x, on.y, top + 1.5), Vec3::NEG_Y, 3.0).map(|(t, _)| top + 1.5 - t);
            assert!(hit.is_some_and(|h| (h - top).abs() < 0.03), "{id}: deck top at {on} is {hit:?}, not {top}");
            // the ground 0.8 m past its end, across its width
            for k in [-0.6f32, 0.0, 0.6] {
                let p = end + out * 0.8 + across * (k * d.half_w);
                let g = m.terrain.height_at(b(p.x, p.y, 0.0)).expect("ground past a deck end");
                assert!((g - top).abs() < 0.03, "{id}: the ground past its end at {p} is {g}, the deck {top}");
            }
            if id != "O1" {
                for k in [-1.0f32, 1.0] {
                    let p = end + across * (k * d.half_w);
                    let g = m.terrain.height_at(b(p.x, p.y, 0.0)).expect("ground under a deck corner");
                    // (the riprap falls from the bank top to the water; a deck end sits on the top, at its level)
                    assert!(g > bank.min(top) - 0.05, "{id}: its corner at {p} stands over the riprap ({g})");
                }
            }
        }
    }
}

/// A player sprinting along each road bridge (C1, C2, O1), from its road 4 m short of one end onto the road past
/// the other end, and back, gets across at sprint: no step, gap or lip stops or drops them, and they never fall off
/// the deck. (Past C2's east end the bridge checkpoint's chicane stands in the road on purpose.)
#[test]
fn a_runner_sprints_across_every_bridge() {
    let m = map();
    let data = GameData::embedded();
    let mods = MoveModifiers::unarmored(&data);
    let dt = 1.0 / 60.0;
    for id in ["C1", "C2", "O1"] {
        let d = &m.terrain_header.crossings[id];
        let (a, bb) = (Vec2::from(d.a), Vec2::from(d.b));
        let len = (bb - a).length();
        for (from, to) in [(a, bb), (bb, a)] {
            let dir = (to - from).normalize();
            let start = from - dir * 4.0;
            let ground = m.terrain.height_at(b(start.x, start.y, 0.0)).unwrap();
            let mut st = MoveState::spawn(b(start.x, start.y, ground + 0.05), data.movement.jetpack.fuel_s);
            // yaw 0 looks down Bevy -Z (design north); design (dx, dy) is yaw atan2(-dx, dy)
            let yaw = (-dir.x).atan2(dir.y);
            let input = InputFrame { movement: Vec2::Y, yaw, buttons: Buttons(Buttons::SPRINT), ..Default::default() };
            let (mut lowest, mut far) = (f32::MAX, 0.0f32);
            for _ in 0..(20.0 / dt) as usize {
                movement::step(&data, &m.level, &mut st, &input, &mods, dt);
                let p = Vec2::new(st.pos.x, -st.pos.z);
                let s = (p - from).dot(dir);
                far = far.max(s);
                if (0.0..=len).contains(&s) {
                    lowest = lowest.min(st.pos.y);
                }
                if s > len + 4.0 {
                    break;
                }
            }
            assert!(far > len + 3.0, "{id}: a sprint from {from} reached only {far:.1} m of {len:.1}");
            let deck = d.top[0].min(d.top[1]);
            assert!(lowest > deck - 0.2, "{id}: the runner dropped to {lowest} on a deck at {deck}");
        }
    }
}

/// No hedge or tree trunk stands on a road or a path (hedgerows used to run across the Old Road at the U1 portal,
/// the storage road, the lanes and the paths), nothing grows on a deck, in the river or on its riprap.
#[test]
fn nothing_stands_on_a_road_a_deck_or_in_the_river() {
    let m = map();
    // the hedgerows' and hay's brushes (solid foliage of the kit files) and the tree trunks (the brushes after the
    // files', solid wood) on a coarse grid
    let (files, trees) = m.brush_counts;
    let brushes = &m.level.world.brushes;
    let blockers: Vec<&Brush> = brushes[..files]
        .iter()
        .filter(|b| b.kind == BrushKind::Solid && b.phys == Some(Phys::FoliageDense))
        .chain(brushes[files..files + trees].iter().filter(|b| b.phys == Some(Phys::WoodThick)))
        .collect();
    let cell = |p: Vec3| ((p.x / 8.0).floor() as i32, (p.z / 8.0).floor() as i32);
    let mut grid: HashMap<(i32, i32), Vec<usize>> = HashMap::new();
    for (k, br) in blockers.iter().enumerate() {
        let (lo, hi) = (cell(br.min), cell(br.max));
        for i in lo.0..=hi.0 {
            for j in lo.1..=hi.1 {
                grid.entry((i, j)).or_default().push(k);
            }
        }
    }
    let inside = |br: &Brush, p: Vec3| br.planes.iter().all(|q| q.normal.dot(p) <= q.dist + 1e-3);
    let mut on_road = Vec::new();
    for (material, [a, b, c]) in road_tops() {
        if !matches!(material, "Asphalt" | "Gravel" | "Dirt" | "AsphaltDark" | "LfPath" | "LfLane" | "LfGravel") {
            continue;
        }
        let p = (a + b + c) / 3.0 + Vec3::Y * 1.0;
        if let Some(hit) = grid.get(&cell(p)).and_then(|ks| ks.iter().find(|&&k| inside(blockers[k], p))) {
            on_road.push((Vec2::new(p.x, -p.z), blockers[*hit].phys));
        }
    }
    assert!(
        on_road.is_empty(),
        "a hedge or trunk on a road at {} points, e.g. {:?}",
        on_road.len(),
        &on_road[..on_road.len().min(8)]
    );
    // plants: none on a deck (and a metre round it), in the river bed or on its riprap
    let header = &m.terrain_header;
    let (qx, qy) = (header.nx - 1, header.ny - 1);
    let class_at = |x: f32, y: f32| {
        let i = ((x - header.origin[0]) / header.cell_m).floor().clamp(0.0, (qx - 1) as f32) as usize;
        let j = ((y - header.origin[1]) / header.cell_m).floor().clamp(0.0, (qy - 1) as f32) as usize;
        header.class(m.cover[j * qx + i]).map(|c| c.name.as_str())
    };
    for p in &m.plants {
        let at = Vec2::new(p.pos[0], p.pos[1]);
        for (id, d) in &header.crossings {
            let (a, bb) = (Vec2::from(d.a), Vec2::from(d.b));
            let along = (bb - a).normalize();
            let s = (at - a).dot(along);
            let o = (at - a).dot(along.perp()).abs();
            assert!(
                !(s > -1.0 && s < (bb - a).length() + 1.0 && o < d.half_w + 1.0),
                "a {:?} plant on the deck {id} at {at}",
                p.variant
            );
        }
        let inside_map = at.x > 0.0 && at.x < 1300.0 && at.y > 0.0 && at.y < 1100.0;
        if inside_map {
            let class = class_at(at.x, at.y);
            assert!(!matches!(class, Some("riverbed" | "riprap")), "a plant in the river at {at} ({class:?})");
        }
    }
}

/// The finish (DIRECTION_LOG 40): the highway's stalled traffic is cover, not a wall. Along the whole deck, each
/// carriageway has a way across between the median barriers and the edge rail at least every 60 m (the queue's
/// walk-through gaps), traced with a standing player's box clear of kerb-high debris. The deck's centre line is the
/// row of catalog median barriers (`dress_hw_median_*`, 4 m apart; the overpass pier breaks it).
#[test]
fn the_stalled_traffic_leaves_ways_across_the_highway() {
    let m = map();
    let w = &m.level.world;
    let mut median: Vec<(usize, Vec2)> = m
        .placements
        .instances
        .iter()
        .filter_map(|i| {
            let k = i.id.strip_prefix("dress_hw_median_")?.parse().ok()?;
            Some((k, Vec2::new(i.position[0] as f32, i.position[1] as f32)))
        })
        .collect();
    median.sort_by_key(|(k, _)| *k);
    assert!(median.len() > 150, "the median's barriers are placed: {}", median.len());
    let half = Vec3::new(0.3, 0.8, 0.3);
    let (mut since, mut worst) = ([0.0f32; 2], [(0.0f32, Vec2::ZERO); 2]);
    for pair in median.windows(2) {
        let (a, bb) = (pair[0].1, pair[1].1);
        let seg = bb - a;
        if seg.length() > 6.0 {
            since = [0.0; 2]; // the overpass pier: the line starts again past it
            continue;
        }
        let across = seg.normalize().perp();
        for k in 0..4 {
            let p = a + seg * (k as f32 / 4.0);
            let z = m.terrain.height_at(b(p.x, p.y, 0.0)).expect("the deck") + 1.25;
            for (s, side) in [1.0f32, -1.0].into_iter().enumerate() {
                let (from, to) = (p + across * side * 1.4, p + across * side * 16.0);
                if w.trace_box(b(from.x, from.y, z), b(to.x, to.y, z), half).hit() {
                    since[s] += seg.length() / 4.0;
                    if since[s] > worst[s].0 {
                        worst[s] = (since[s], p);
                    }
                } else {
                    since[s] = 0.0;
                }
            }
        }
    }
    // (the queue does block the trace in places: the vehicles' collision is in the world)
    assert!(worst.iter().any(|(len, _)| *len > 8.0), "no vehicle in the way anywhere: {worst:?}");
    for (s, (len, at)) in worst.into_iter().enumerate() {
        assert!(len < 60.0, "carriageway {s}: no way across for {len:.0} m, up to {at}");
    }
}
