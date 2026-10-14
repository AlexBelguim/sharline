use super::*;
use glam::Vec2;
use std::path::PathBuf;
use std::sync::OnceLock;

fn assets() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../assets")
}

/// Loaded once for every test here (it reads ~12 MB of map data).
fn map() -> &'static ExtractionMap {
    static MAP: OnceLock<ExtractionMap> = OnceLock::new();
    MAP.get_or_init(|| load(&assets()).expect("the extraction map loads"))
}

/// Design (x, y, z) to Bevy.
fn b(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3::new(x, z, -y)
}

fn ground(x: f32, y: f32) -> f32 {
    map().terrain.height_at(b(x, y, 0.0)).expect("ground there")
}

#[test]
fn the_map_loads_with_terrain_greybox_trees_and_an_index() {
    let m = map();
    assert_eq!(m.level.name, MAP_ID);
    assert!(is_extraction(" Extraction ") && !is_extraction("showhome"));
    let w = &m.level.world;
    assert!(w.terrain.is_some() && w.indexed(), "terrain and the grid broad phase");
    let (files, trees) = m.brush_counts;
    assert!(files > 4000, "greybox, crossings, fences, clips and the Showhome v3 kit: {files}");
    // the real Showhome v3 sits in its slot, in the world frame
    let sh = m.showhome.as_ref().expect("Showhome v3 is in the map");
    assert_eq!(sh.origin, [0.0; 3]);
    assert!(sh.volumes.len() > 3000 && sh.placements.instances.len() > 100 && sh.kit_scenes.len() == 3);
    // (the map's own catalog props ride along with the kit's: the plant's, the container park's, the storage
    // site's, the fill's and the finish's stand elsewhere)
    let site_prop = |n: &str| ["plant_", "cp_", "storage_", "fill_", "dress_"].iter().any(|p| n.starts_with(p));
    let kit = sh.volumes.iter().filter(|v| !site_prop(&v.name));
    let (lo, hi) = kit.fold((Vec3::splat(f32::MAX), Vec3::splat(f32::MIN)), |(lo, hi), v| {
        let a = Vec3::from_array(v.aabb.min.map(|x| x as f32));
        let b = Vec3::from_array(v.aabb.max.map(|x| x as f32));
        (lo.min(a), hi.max(b))
    });
    // (estate V2: the south row's gardens and the green by the Old Road reach down to y 560)
    assert!(lo.x > 270.0 && hi.x < 520.0 && -hi.z > 555.0 && -lo.z < 930.0, "Showhome v3 at world {lo}..{hi}");
    // Its public street (y 673-681) opens onto the map at both ends, and neither the TDM entrance barriers and clips
    // (mode tdm) nor the standalone map's campus walls are in this map: a player walks off the street at both ends
    // and into the driveway.
    let half = Vec3::new(0.32, 0.9, 0.32);
    for (from, to) in
        [((300.0, 677.0), (275.0, 677.0)), ((440.0, 677.0), (465.0, 677.0)), ((370.0, 677.0), (370.0, 666.0))]
    {
        let t = w.trace_box(b(from.0, from.1, 0.95), b(to.0, to.1, 0.95), half);
        assert!(!t.hit(), "walled off between {from:?} and {to:?} at {} ({})", t.end, t.normal);
    }
    // Small clips belong to the kit and its props (glass panes, trampoline nets, thin furniture: bullets pass,
    // players do not) and stay. An invisible wall is what must not be here: no player clip in the slot taller than
    // a storey or longer than a garage.
    let clips_in_showhome = w
        .brushes
        .iter()
        .filter(|b| b.kind == BrushKind::PlayerClip)
        .filter(|b| b.max.x > 285.0 && b.min.x < 490.0 && -b.min.z > 595.0 && -b.max.z < 915.0)
        .filter(|b| b.max.y - b.min.y > 3.0 || (b.max.x - b.min.x).max(b.max.z - b.min.z) > 8.0)
        .count();
    assert_eq!(clips_in_showhome, 0, "no invisible walls in the Showhome slot");
    assert!(trees > 6000, "trunks and canopies: {trees}");
    assert!(m.plants.len() > 8000 && m.plants.iter().filter(|p| p.collide).count() > 3000);
    let (lo, hi) = m.terrain.height_range();
    assert!(lo > -8.0 && hi < 25.0 && hi - lo > 10.0, "not one flat level: {lo}..{hi}");
    assert!(m.level.kill_y < lo - 10.0);
    // the terrain covers the playable rect with a backdrop margin all round
    let (min, max) = m.terrain.bounds();
    assert!(min.x < -100.0 && max.x > 1400.0 && max.z > 80.0 && min.z < -1180.0, "{min} {max}");
}

/// The shapes the layout asks for: Showhome flat at the v3 level, the river valley, the highway's embankment and
/// cutting, the dike.
#[test]
fn the_ground_follows_the_layout() {
    let m = map();
    // Showhome v3 core and extension sit at z = 0 (or on their own ground where the terrain has holes)
    for (x, y) in [(335.0, 625.0), (300.0, 700.0), (520.0, 600.0), (480.0, 905.0), (250.0, 590.0)] {
        if let Some(z) = m.terrain.height_at(b(x, y, 0.0)) {
            assert!(z.abs() < 0.002, "Showhome ground at ({x}, {y}) is {z}");
        }
    }
    assert!(m.terrain.height_at(b(395.0, 820.0, 0.0)).is_none(), "the v3 basement is a hole in the terrain");
    // the river: bank tops level, water 2.3 m below them, a bed deeper still
    let c2 = (663.0, 565.0);
    let bank = m.terrain_header.water.bank_top;
    assert!((ground(c2.0 - 27.0, c2.1) - bank).abs() < 0.3 && (ground(c2.0 + 27.0, c2.1) - bank).abs() < 0.3);
    assert!(ground(c2.0, c2.1) < m.terrain_header.water.upstream - 1.0, "the bed is under the water");
    // the highway: +6 m embankment south, -6 m cutting north
    let deck_s = ground(1153.0, 500.0);
    let field_s = ground(1080.0, 500.0);
    assert!(deck_s - field_s > 4.5, "embankment {deck_s} over {field_s}");
    let deck_n = ground(865.0, 1000.0);
    let field_n = ground(800.0, 1000.0);
    assert!(field_n - deck_n > 4.5, "cutting {deck_n} under {field_n}");
    // the dike along the south edge, about 5 m over its foot
    assert!(ground(400.0, -7.0) - ground(400.0, 10.0) > 4.0);
    // not one flat level: the fields roll and the woods rise
    let fields: Vec<f32> = (0..20).map(|k| ground(60.0 + k as f32 * 12.0, 540.0)).collect();
    let spread = fields.iter().cloned().fold(f32::MIN, f32::max) - fields.iter().cloned().fold(f32::MAX, f32::min);
    assert!(spread > 0.4, "the west fields roll: {spread}");
    let band = |y: f32| (0..40).map(|k| ground(40.0 + k as f32 * 5.0, y)).sum::<f32>() / 40.0;
    assert!(band(1090.0) > band(880.0) + 2.0, "the North Woods rise toward the north edge");
}

/// Players land on the ground, bullets hit hills and pass over the river, the river's clips keep players out of the
/// water while the bridges carry them across.
#[test]
fn players_bullets_and_the_river() {
    let m = map();
    let w = &m.level.world;
    let half = Vec3::new(0.32, 0.9, 0.32);
    // a player dropped on the west fields lands on the terrain
    let (x, y) = (120.0, 560.0);
    let t = w.trace_box(b(x, y, 30.0), b(x, y, -30.0), half);
    assert!(t.hit() && t.walkable && t.normal.y > 0.9);
    assert!((t.end.y - half.y - ground(x, y)).abs() < 0.2, "{} vs {}", t.end.y - half.y, ground(x, y));
    // a level shot into the rising North Woods ground hits the terrain (not a tree, at the forest's edge
    // height a trunk might also stop it; either way it stops well short of 1 km)
    let from = b(250.0, 940.0, ground(250.0, 940.0) + 1.0);
    assert!(w.raycast(from, Vec3::new(0.0, 0.0, -1.0), 1000.0).is_some());
    // a shot across the river at 1.5 m over the bank top passes over the water (clips stop players only)
    let bank = m.terrain_header.water.bank_top;
    let over = b(625.0, 640.0, bank + 1.5);
    let hit = w.raycast(over, Vec3::X, 80.0).map(|(d, _)| d);
    assert!(hit.is_none_or(|d| d > 45.0), "a bullet crosses the river: {hit:?}");
    // a player walking east off the west bank stops at the water's edge clip
    let p0 = b(612.0, 640.0, bank + half.y + 0.05);
    let t = w.trace_box(p0, p0 + Vec3::X * 60.0, half);
    assert!(t.hit() && t.end.x < 640.0 + 0.5, "walked into the river: {}", t.end);
    // but walks across the Road Bridge (C2) on its deck
    let deck = b(640.0, 565.0, bank + 0.05 + half.y + 0.1);
    let t = w.trace_box(deck, deck + Vec3::X * 46.0, half);
    assert!(!t.hit() || t.end.x > 683.0, "the bridge deck is clear across: blocked at {} ({})", t.end, t.normal);
}

#[test]
fn spawn_and_extract_markers_match_the_layout() {
    let m = map();
    assert_eq!(m.placements.spawns.len(), 24, "8 zones x 3 points");
    assert_eq!(m.level.spawns.len(), 24, "every spawn marker is on the ground");
    for s in &m.level.spawns {
        let z = m.terrain.height_at(s.pos).unwrap();
        // on a slope the feet box rests on the uphill edge of its footprint, a little over the centre's ground
        assert!(s.pos.y - z > -0.01 && s.pos.y - z < 0.4, "spawn {} floats or sinks ({z})", s.pos);
        assert!(s.team.is_none(), "an FFA pool");
    }
    let ids: Vec<&str> = m.placements.extracts.iter().map(|e| e.id.as_str()).collect();
    assert_eq!(ids, ["X1", "X2", "X3", "X4", "X5", "X6"]);
    // (X2 waits at the Showhome street's west end since the estate's V2 layout, DIRECTION_LOG 26)
    let layout = [(8.0, 1005.0), (286.0, 677.0), (732.0, 22.0), (1290.0, 185.0), (825.5, 1078.8), (125.0, 10.0)];
    for (e, (x, y)) in m.placements.extracts.iter().zip(layout) {
        let d = ((e.position[0] - x).powi(2) + (e.position[1] - y).powi(2)).sqrt();
        // X3's layout point is in the river; its marker stands at the end of the sluice-house jetty instead
        let slack = if e.id == "X3" { 10.0 } else { 3.0 };
        assert!(d < slack, "{} is {d} m from the layout point", e.id);
        assert_eq!(e.radius_m, 10.0);
        assert_eq!(e.mode, "extraction");
    }
    assert_eq!(m.placements.extracts[1].parameters.opens_at_seconds, Some(1200.0), "X2 opens at 20:00");
    let bounds: Vec<&str> = m.placements.player_clips.iter().map(|c| c.id.as_str()).collect();
    assert!(bounds.iter().filter(|c| c.starts_with("bounds_")).count() == 4);
}

/// Host and clients build the same level from the same files.
#[test]
fn loading_is_deterministic() {
    let again = load(&assets()).unwrap();
    assert_eq!(again.level, map().level);
    assert_eq!(again.plants, map().plants);
}

/// Cover trees (old oaks and beeches, 1.2-1.8 m across) stand where fights happen, and their trunks stop bullets
/// and players at the bark: a shot at chest height hits the bark's face, a player walks up to it. Ordinary trees
/// have solid trunks too.
#[test]
fn cover_trees_stop_bullets_and_players_at_the_bark() {
    let m = map();
    let w = &m.level.world;
    let is_cover = |p: &&Plant| m.species.variants[p.variant as usize].cover;
    let cover: Vec<&Plant> = m.plants.iter().filter(|p| p.collide).filter(is_cover).collect();
    assert!(cover.len() >= 30, "cover trees across the map: {}", cover.len());
    let ordinary = m.plants.iter().filter(|p| p.collide && !m.species.variants[p.variant as usize].cover);
    let mut checked = 0;
    for p in cover.iter().copied().chain(ordinary.step_by(97)).take(60) {
        let v = &m.species.variants[p.variant as usize];
        if v.shrub {
            continue;
        }
        let at = 1.3;
        let Some(seg) = v.collision.trunk.iter().find(|s| s[0] <= at && s[1] >= at) else {
            panic!("{} has no trunk at chest height", v.id)
        };
        let r = seg[2] * p.scale;
        if v.cover {
            assert!(r >= 0.55, "{}: a cover trunk is 1.1 m or more across at chest height ({r})", v.id);
        }
        let (cx, cz) = plant_local_to_bevy(p, seg[3], seg[4]);
        let y = p.pos[2] + at * p.scale;
        // the trunk alone: a shot from 2 m off the bark, along the octagon's +X face normal, hits the bark
        let mut trunk = CollisionWorld::default();
        for b in trunk_brushes(v, p) {
            trunk.push(b);
        }
        let from = Vec3::new(cx + r + 2.0, y, cz);
        let (d, _) = trunk.raycast(from, Vec3::NEG_X, 6.0).expect("the trunk stops the shot");
        assert!((d - 2.0).abs() < 0.05, "{}: hit {d:.3} m out, the bark is 2.0 m out", v.id);
        // and in the map, nothing lets the shot through the trunk (a hedge or a shrub may stop it sooner)
        let (dw, _) = w.raycast(from, Vec3::NEG_X, 6.0).expect("the map stops the shot");
        assert!(dw <= d + 0.01, "{}: the map's trunk is missing", v.id);
        // a player walking up to it stops at the bark (at this height)
        let half = Vec3::new(0.3, 0.05, 0.3); // a thin slice of a player, so only this piece of trunk counts
        let t = trunk.trace_box(Vec3::new(cx + r + 2.5, y, cz), Vec3::new(cx, y, cz), half);
        assert!(t.hit(), "{}: the player is stopped", v.id);
        let stop = t.end.x - cx;
        assert!(
            (stop - (r + 0.3)).abs() < 0.05,
            "{}: stopped {stop:.3} m from the centre, bark + half = {:.3}",
            v.id,
            r + 0.3
        );
        checked += 1;
    }
    assert!(checked >= 40, "{checked}");
}

/// The water treatment plant (plant.py, sites/treatment_plant/PLAN.md): its no-entry tanks, the weir's cover with
/// a clear lane past every piece, the fence a jetpack hops but nobody walks through, the control roof on its
/// stairs, the digester eggs nobody can stand on, nothing walkable high enough to be a nest, and its loot.
#[test]
fn the_treatment_plant_plays_as_planned() {
    let m = map();
    let w = &m.level.world;
    let root = assets().join("../../assets/maps/extraction");
    let plan: serde_json::Value =
        serde_json::from_slice(&std::fs::read(root.join("sites/treatment_plant/plan.json")).expect("plan.json"))
            .expect("plan.json parses");
    let layout: serde_json::Value =
        serde_json::from_slice(&std::fs::read(root.join("data/layout_build.json")).expect("layout"))
            .expect("layout parses");
    let yard = ground(780.0, 300.0);
    let pt = |v: &serde_json::Value| (v[0].as_f64().unwrap() as f32, v[1].as_f64().unwrap() as f32);
    let player = Vec3::new(0.32, 0.9, 0.32);
    let down = |x: f32, y: f32, from: f32| {
        let t = w.trace_box(b(x, y, from), b(x, y, yard - 6.0), Vec3::new(0.2, 0.05, 0.2));
        (t.hit(), t.end.y)
    };

    // tanks: from a clarifier rim nobody steps or jets into the water (the clip ring), the bridge stays open
    let p1 = plan["structures"].as_array().unwrap().iter().find(|s| s["id"] == "P1").unwrap();
    let (cx, cy) = pt(&p1["at"]);
    let r = p1["at"][2].as_f64().unwrap() as f32;
    let rim = yard + 1.5;
    let (hit, z) = down(cx, cy - r + 0.3, rim + 3.0);
    assert!(hit && (z - (rim + 0.05)).abs() < 0.2, "the rim is walkable at +1.5: {z} vs {rim}");
    for lift in [0.0, 3.0, 5.6] {
        let a = b(cx, cy - r + 0.15, rim + 1.0 + lift);
        let t = w.trace_box(a, b(cx, cy - r + 6.0, rim + 1.0 + lift), player);
        assert!(t.hit() && t.fraction < 0.3, "no way off the rim into the tank, {lift} m up");
    }
    let t = w.trace_box(b(cx - r + 1.0, cy, rim + 1.0), b(cx - 3.0, cy, rim + 1.0), Vec3::new(0.25, 0.9, 0.25));
    assert!(!t.hit(), "the bridge to the drive housing is open");

    // the weir: every cover piece stops a shot along the deck on its side, and a player gets past it on the other
    let c3 = &layout["crossings"]["C3"];
    let (ax, ay) = pt(&c3["a"]);
    let (bx, by) = pt(&c3["b"]);
    let d = Vec2::new(bx - ax, by - ay).normalize();
    let up = Vec2::new(-d.y, d.x) * if d.x > 0.0 { 1.0 } else { -1.0 };
    let off = plan["weir"]["catwalk_offset"].as_f64().unwrap() as f32;
    let half_w = plan["weir"]["deck_w"].as_f64().unwrap() as f32 / 2.0;
    let at = |s: f32, lateral: f32| Vec2::new(ax, ay) + d * s + up * (off + lateral);
    let deck_mid = at(30.0, 0.0);
    let (hit, deck_top) = down(deck_mid.x, deck_mid.y, yard + 8.0);
    assert!(hit, "the weir deck is there");
    let deck_top = deck_top - 0.05;
    let cover = plan["weir"]["cover"].as_array().unwrap();
    assert_eq!(cover.len(), 7);
    let mut last = 0.0f32;
    for c in cover {
        let s = c["s"].as_f64().unwrap() as f32;
        let side = c["side"].as_f64().unwrap() as f32;
        let ly = c["size"][1].as_f64().unwrap() as f32;
        assert!(s - last <= 7.6, "cover at most 7.5 m apart");
        last = s;
        // the shot, at knee height along the piece's side, stops at the piece
        let lane = side * (half_w - 0.12 - ly / 2.0);
        let from = at(s - 4.0, lane);
        let to = at(s + 4.0, lane);
        let o = Vec3::new(from.x, deck_top + 0.6, -from.y);
        let dir = (Vec3::new(to.x, deck_top + 0.6, -to.y) - o).normalize();
        let (dist, _) = w.raycast(o, dir, 8.0).unwrap_or_else(|| panic!("cover at {s} m stops a shot"));
        assert!(dist < 4.0, "the shot stops at the piece at {s} m ({dist})");
        // the free lane on the other side
        let free = -side * (ly + 0.02) / 2.0;
        let a2 = at(s - 3.0, free);
        let b2 = at(s + 3.0, free);
        let t = w.trace_box(
            Vec3::new(a2.x, deck_top + 1.0, -a2.y),
            Vec3::new(b2.x, deck_top + 1.0, -b2.y),
            Vec3::new(0.3, 0.9, 0.3),
        );
        assert!(!t.hit(), "a player gets past the cover at {s} m on the other side");
    }

    // the fence: a player is stopped at 1 m, a jetpacker clears it at 4 m; the north gate is open
    let probe = |x: f32, y0: f32, y1: f32, lift: f32| {
        let g0 = ground(x, y0);
        w.trace_box(b(x, y0, g0 + lift), b(x, y1, g0 + lift), Vec3::new(0.3, 0.3, 0.3)).hit()
    };
    assert!(probe(802.0, 404.0, 388.0, 1.0), "the north fence stops a player");
    assert!(!probe(802.0, 404.0, 388.0, 4.0), "a jetpacker hops it: no ceiling over the fence");
    assert!(!probe(857.0, 406.0, 391.0, 1.0), "the north gate K7 is open");

    // the control building: its roof is reachable by stairs and walkable; the stair tower's top landing too
    let (hit, z) = down(845.0, 366.0, yard + 30.0);
    assert!(hit && (z - (yard + 10.7)).abs() < 0.25, "the control roof at +10.65: {}", z - yard);
    let (hit, z) = down(824.0, 355.0, yard + 30.0);
    assert!(hit && (z - (yard + 13.7)).abs() < 0.25, "the stair tower's top landing at +13.65: {}", z - yard);

    // the pump house: a gable roof (eaves +7.3, ridge +10.3) that a player walks on, reached from the mezzanine
    // by the stair up through the roof hatch
    let (hit, z) = down(669.0, 345.0, yard + 30.0);
    assert!(hit && (z - (yard + 10.35)).abs() < 0.3, "the pump house ridge at +10.3: {}", z - yard);
    let (hit, z) = down(657.3, 353.7, yard + 30.0);
    assert!(hit && (z - (yard + 8.19)).abs() < 0.3, "the roof hatch landing at +8.14: {}", z - yard);

    // the digester eggs: nobody stands on them (non-walkable shells), the gallery at +12 is walkable
    let egg_top = b(877.0, 325.0, yard + 19.8);
    let inside: Vec<_> =
        w.brushes.iter().filter(|br| br.planes.iter().all(|pl| pl.normal.dot(egg_top) <= pl.dist + 0.01)).collect();
    assert!(!inside.is_empty(), "the egg's shell is there");
    assert!(inside.iter().all(|br| br.kind != BrushKind::Solid), "nobody stands on an egg");
    let (hit, z) = down(877.0 + 7.2, 325.0, yard + 30.0);
    assert!(hit && (z - (yard + 12.05)).abs() < 0.3, "the gallery ring at +12: {}", z - yard);

    // no walkable surface in the plant higher than the tower landing (no jetpack nest)
    let lo = b(640.0, 397.0, yard + 14.0);
    let hi = b(902.0, 181.0, yard + 40.0);
    let nest = w.brushes.iter().find(|br| {
        br.kind == BrushKind::Solid
            && br.max.y > yard + 14.0
            && br.max.x > lo.x
            && br.min.x < hi.x
            && br.max.z > lo.z
            && br.min.z < hi.z
            && br.planes.iter().any(|pl| pl.normal.y > 0.7)
    });
    assert!(nest.is_none(), "a walkable top above +14 m in the plant: {:?}", nest.map(|b| (b.min, b.max)));

    // loot: the plant's spots and containers ride with the Showhome v3 props
    let sh = m.showhome.as_ref().unwrap();
    let spots = sh.placements.loot_spots.iter().filter(|l| l.id.starts_with("plant_loot")).count();
    let props = sh.placements.instances.iter().filter(|i| i.id.starts_with("plant_") && i.lootable).count();
    assert!(spots >= 20 && props >= 10, "{spots} loot spots, {props} containers");
}

#[test]
fn the_container_park_plays_as_planned() {
    let m = map();
    let w = &m.level.world;
    let pad = ground(857.0, 634.0);
    let down = |x: f32, y: f32, from: f32| {
        let t = w.trace_box(b(x, y, from), b(x, y, pad - 4.0), Vec3::new(0.2, 0.05, 0.2));
        (t.hit(), t.end.y)
    };
    let player = Vec3::new(0.32, 0.9, 0.32);

    // the ring deck at +2.5, on its fill and on the slab over the bays; the up-ramp rises to it
    for (x, y) in [(857.0, 658.0), (857.0, 650.0), (821.0, 634.0), (893.0, 634.0), (870.0, 611.0)] {
        let (hit, z) = down(x, y, pad + 10.0);
        assert!(hit && (z - (pad + 2.55)).abs() < 0.2, "the deck at ({x}, {y}): {}", z - pad);
    }
    let (hit, z) = down(821.5, 599.5, pad + 10.0);
    assert!(hit && (z - (pad + 1.3)).abs() < 0.35, "the up-ramp half way: {}", z - pad);

    // under the deck: the underpass is open into the courtyard; a standing player fits in the bays (2.15 m)
    let t = w.trace_box(b(857.0, 598.0, pad + 1.0), b(857.0, 628.0, pad + 1.0), player);
    assert!(!t.hit(), "the underpass is open");
    let t = w.trace_box(b(845.0, 650.0, pad + 0.95), b(845.0, 650.0, pad + 3.0), player);
    assert!(t.hit() && (t.end.y - (pad + 1.25)).abs() < 0.1, "the bays' ceiling at 2.15: {}", t.end.y - pad);

    // the skips are hollow: inside one a player is below its rim
    let (hit, z) = down(829.73, 663.47, pad + 5.0);
    assert!(hit && z < pad + 2.0, "inside skip N2, below its rim: {}", z - pad);

    // the courtyard stair rises to a landing on the east deck
    let (hit, z) = down(883.8, 643.8, pad + 6.0);
    assert!(hit && (z - (pad + 2.55)).abs() < 0.2, "the courtyard stair's landing: {}", z - pad);
    let (hit, z) = down(883.6, 641.0, pad + 6.0);
    assert!(hit && z > pad + 0.8 && z < pad + 2.4, "the stair rises: {}", z - pad);

    // the e-waste shed's roof is a walkable perch; nobody stands on the compactor
    let (hit, z) = down(857.0, 635.0, pad + 10.0);
    assert!(hit && z > pad + 4.0 && z < pad + 4.6, "the e-waste shed roof: {}", z - pad);
    let top = b(901.6, 610.4, pad + 2.9);
    let inside: Vec<_> =
        w.brushes.iter().filter(|br| br.planes.iter().all(|pl| pl.normal.dot(top) <= pl.dist + 0.01)).collect();
    assert!(!inside.is_empty(), "the compactor's hopper is there");
    assert!(inside.iter().all(|br| br.kind != BrushKind::Solid), "nobody stands on the compactor");

    // the fence stops a walker, its clip ends at 2.0 m (a mantle clears it) and bullets pass it
    let g0 = ground(886.0, 690.0);
    let small = Vec3::new(0.3, 0.3, 0.3);
    assert!(w.trace_box(b(886.0, 688.0, g0 + 1.0), b(886.0, 672.0, g0 + 1.0), small).hit(), "the fence stops a player");
    let above = w.trace_box(b(886.0, 688.0, g0 + 2.4), b(886.0, 676.0, g0 + 2.4), Vec3::new(0.3, 0.1, 0.3));
    assert!(!above.hit(), "the fence's clip ends at 2.0 m");
    assert!(w.raycast(b(886.0, 690.0, g0 + 1.0), Vec3::Z, 12.0).is_none(), "bullets pass the mesh fence");

    // the entries: the main gate, the north breach and the east gate's open leaf
    let gk = ground(857.0, 580.0);
    let wide = Vec3::new(0.3, 0.6, 0.3);
    assert!(!w.trace_box(b(857.0, 580.0, gk + 1.0), b(857.0, 590.0, gk + 1.0), wide).hit(), "the gate K9 is open");
    let gb = ground(842.0, 686.0);
    assert!(!w.trace_box(b(842.0, 686.0, gb + 1.0), b(842.0, 674.0, gb + 1.0), wide).hit(), "the north breach B1");
    let ge = ground(926.0, 643.6);
    assert!(!w.trace_box(b(926.0, 643.6, ge + 1.0), b(914.0, 643.6, ge + 1.0), wide).hit(), "the east gate GE's gap");

    // loot: the park's spots and containers ride with the Showhome v3 props; two L3 in the e-waste shed
    let sh = m.showhome.as_ref().unwrap();
    let spots: Vec<_> = sh.placements.loot_spots.iter().filter(|l| l.id.starts_with("cp_loot")).collect();
    let l3 = spots.iter().filter(|l| l.tier.as_deref() == Some("L3")).count();
    let containers = sh.placements.instances.iter().filter(|i| i.id.starts_with("cp_") && i.lootable).count();
    assert!(
        spots.len() >= 15 && l3 == 2 && containers >= 15,
        "{} spots ({l3} L3), {containers} containers",
        spots.len()
    );
}

/// The extraction fill (art/briefs/extraction_fill/PLAN.md, DIRECTION_LOG 26). Round 1: the bridge checkpoint keeps
/// the container deck's scoped lane to the Road Bridge open; Line Farm's burnt barn has a perch on its half roof and
/// its silage clamp makes three lanes; Dike Farm's farmhouse is enterable downstairs and closed upstairs; the new
/// ditches are cut and the new hedge-banks stand. Round 2: the embankment camp's watchtower is its one perch and its
/// longhouse cuts through the field hedge; the market garden's polytunnels hide but do not stop bullets; Line Junction
/// is fenced bar its gate and the dike's sandbags stand; the logging camp has its clearing; the bus stops have their
/// shelters. The new places carry L1-L2 loot only.
#[test]
fn the_fill_plays_as_planned() {
    let m = map();
    let w = &m.level.world;
    let player = Vec3::new(0.32, 0.9, 0.32);
    let small = Vec3::new(0.2, 0.2, 0.2);
    let down = |x: f32, y: f32, from: f32, to: f32| {
        let t = w.trace_box(b(x, y, from), b(x, y, to), Vec3::new(0.2, 0.05, 0.2));
        (t.hit(), t.end.y)
    };

    // zone 1: the scoped lane from the container deck to the bridge's east end stays open past the checkpoint and
    // the orchard; the checkpoint hut stands by the road
    let from = b(814.5, 657.0, ground(857.0, 634.0) + 2.5 + 1.6);
    let to = b(676.0, 569.6, ground(692.0, 566.0) + 1.6); // an eye on the bridge deck (at the bank tops)
    let lane = to - from;
    let hit = w.raycast(from, lane.normalize(), lane.length() - 0.5);
    assert!(hit.is_none(), "the scoped lane to the bridge: blocked at {:?} of {} m", hit, lane.length());
    let gh = ground(700.6, 575.2);
    assert!(w.trace_box(b(700.6, 571.0, gh + 1.0), b(700.6, 580.0, gh + 1.0), small).hit(), "the checkpoint hut");

    // zone 2, Line Farm: the barn's north half is roofed, a perch 5-7.2 m above the yard; its south half is open
    let yard = ground(1036.0, 426.0);
    let (hit, z) = down(1015.0, 420.5, yard + 15.0, yard - 2.0);
    assert!(hit && z - yard > 5.0 && z - yard < 7.4, "the barn's half roof: {}", z - yard);
    let (hit, z) = down(1027.0, 409.0, yard + 15.0, yard - 2.0);
    assert!(hit && z - yard < 0.6, "open to the sky over its south half: {}", z - yard);
    // the clamp's walls stand between the bays (2.4 m: a mantle clears them), its middle lane runs end to end
    assert!(w.trace_box(b(1046.5, 417.0, yard + 1.0), b(1056.0, 417.0, yard + 1.0), player).hit(), "a clamp wall");
    let (hit, z) = down(1051.0, 417.0, yard + 6.0, yard - 1.0);
    assert!(hit && (z - (yard + 2.4)).abs() < 0.25, "the clamp wall's top: {}", z - yard);
    assert!(!w.trace_box(b(1057.5, 400.0, yard + 1.0), b(1057.5, 434.0, yard + 1.0), player).hit(), "the middle lane");

    // zone 3, Dike Farm: in at the farmhouse's front door, under the ground floor's ceiling; the upstairs is closed
    let farm = ground(380.0, 90.0);
    assert!(!w.trace_box(b(362.75, 66.0, farm + 1.05), b(362.75, 74.5, farm + 1.05), player).hit(), "the front door");
    let t = w.trace_box(b(366.0, 75.0, farm + 1.1), b(366.0, 75.0, farm + 5.0), player);
    assert!(t.hit() && (t.end.y - (farm + 2.1)).abs() < 0.15, "the ceiling at 3 m: {}", t.end.y - farm);
    assert!(w.trace_box(b(355.5, 68.8, farm + 4.1), b(355.5, 72.0, farm + 4.1), small).hit(), "a boarded window");
    assert!(!w.trace_box(b(380.0, 94.0, farm + 1.0), b(392.0, 94.0, farm + 1.0), player).hit(), "into the barn");

    // the mid-field cover pass: the new ditches are cut about a metre, the new hedge-banks stand (bar their gaps)
    for (x, y, nx, ny) in [(765.0, 92.0, 1.0, 0.0), (1024.0, 337.0, 0.63, 0.78), (1210.0, 744.0, 0.0, 1.0)] {
        let side = 0.5 * (ground(x + nx * 5.0, y + ny * 5.0) + ground(x - nx * 5.0, y - ny * 5.0));
        assert!(ground(x, y) < side - 0.6, "a ditch at ({x}, {y}): {} below its banks", side - ground(x, y));
    }
    let banks =
        [((836.0, 798.0), (858.0, 772.0)), ((926.0, 172.0), (950.0, 150.0)), ((1030.0, 460.0), (1056.0, 496.0))];
    for (a, c) in banks {
        let (a, c) = (Vec2::new(a.0, a.1), Vec2::new(c.0, c.1));
        let d = (c - a).normalize();
        let n = Vec2::new(-d.y, d.x);
        let blocked = (1..10)
            .filter(|k| {
                let p = a + (c - a) * (*k as f32 / 10.0);
                let (p0, p1) = (p - n * 3.0, p + n * 3.0);
                let z = ground(p.x, p.y) + 1.0;
                w.trace_box(b(p0.x, p0.y, z), b(p1.x, p1.y, z), small).hit()
            })
            .count();
        assert!(blocked >= 6, "the hedge-bank from {a} to {c}: {blocked} of 9 crossings blocked");
    }

    // the Showhome estate's V2 layout: X2's mixer truck waits beside the public street's west end, its extract on it
    let gt = ground(283.0, 684.6);
    assert!(w.trace_box(b(283.0, 690.0, gt + 1.0), b(283.0, 679.0, gt + 1.0), small).hit(), "X2's mixer truck");
    let x2 = &m.placements.extracts[1];
    assert!((x2.position[0] - 286.0).abs() < 1.0 && (x2.position[1] - 677.0).abs() < 1.0, "X2 at the truck");

    // zone 4, the embankment camp: the scrap watchtower's platform (3.5 m) is its perch; the longhouse stands in a
    // cut through the field hedge, a lane past it to the caravan; the hedge still stands north of the camp
    let camp = ground(985.0, 645.0);
    let (hit, z) = down(985.5, 662.5, camp + 10.0, camp - 2.0);
    assert!(hit && (z - camp - 3.5).abs() < 0.3, "the watchtower's platform: {}", z - camp);
    let t = w.trace_box(b(962.0, 636.5, camp + 1.0), b(986.0, 636.5, camp + 1.0), player);
    assert!(!t.hit(), "the camp's way through the hedge: stopped at {}", t.end.x);
    let gh = ground(984.0, 670.0);
    assert!(w.trace_box(b(978.0, 672.0, gh + 1.0), b(990.0, 668.0, gh + 1.0), small).hit(), "the hedge north of it");

    // zone 5, the market garden: a polytunnel's torn film stops a player but not a bullet; in at its door
    let gy = ground(187.0, 628.0);
    assert!(w.trace_box(b(187.0, 628.0, gy + 1.0), b(187.0, 622.0, gy + 1.0), player).hit(), "the tunnel's film");
    assert!(w.raycast(b(187.0, 628.0, gy + 1.0), Vec3::Z, 6.0).is_none(), "bullets pass the film");
    assert!(!w.trace_box(b(165.0, 628.0, gy + 1.0), b(173.0, 628.0, gy + 1.0), player).hit(), "in at the door");

    // zone 6, Line Junction: the palisade closes the compound bar its gate; the dike's sandbag line stands (broken)
    let lj = ground(909.0, 111.0);
    assert!(w.trace_box(b(909.0, 134.0, lj + 1.0), b(909.0, 120.0, lj + 1.0), player).hit(), "the palisade");
    assert!(!w.trace_box(b(908.0, 88.0, lj + 1.0), b(908.0, 100.0, lj + 1.0), player).hit(), "the gate");
    let bags = (0..10)
        .filter(|k| {
            let x = 802.0 + *k as f32 * 4.0;
            let y = 40.97 + (x - 800.0) * 0.0385 - 4.0; // 4 m off the dike path's centre line
            let z = ground(x, y) + 0.4;
            w.trace_box(b(x, y + 3.0, z), b(x, y - 3.0, z), small).hit()
        })
        .count();
    assert!(bags >= 6, "the sandbag line: {bags} of 10 crossings blocked");

    // zone 7, the logging camp: no tree stands in its yard
    let in_yard = |p: &&Plant| (740.5..768.0).contains(&p.pos[0]) && (941.0..960.5).contains(&p.pos[1]);
    let trees: Vec<_> = m.plants.iter().filter(|p| p.collide).filter(in_yard).map(|p| p.pos).collect();
    assert!(trees.is_empty(), "trees in the logging camp's yard: {trees:?}");

    // zone 8: the bus stops' shelters, the chapel's on the south lay-by, the estate link's on the north one
    let wide = Vec3::new(1.5, 0.2, 0.2); // 3 m along the shelter, inside its front posts
    for (x, y, dy) in [(233.0, 497.3, -1.0), (474.0, 555.6, 1.0)] {
        let g = ground(x, y);
        let back = w.trace_box(b(x, y - dy * 3.0, g + 1.2), b(x, y + dy * 3.0, g + 1.2), wide);
        assert!(back.hit(), "the shelter at ({x}, {y}) has its back wall");
        let open = w.trace_box(b(x, y - dy * 3.0, g + 1.2), b(x, y, g + 1.2), wide);
        assert!(!open.hit(), "the shelter at ({x}, {y}) is open to the road");
    }

    // loot: L1-L2 only, every spot in a container the placements carry; the camp's tarped stash is the one L2 stash
    let sh = m.showhome.as_ref().unwrap();
    let spots: Vec<_> = sh.placements.loot_spots.iter().filter(|l| l.id.starts_with("fill_loot")).collect();
    assert!(spots.len() >= 33, "{} fill loot spots", spots.len());
    let stash = spots.iter().filter(|l| l.loot_table == "fill_stash").map(|l| l.tier.as_deref()).collect::<Vec<_>>();
    assert_eq!(stash, [Some("L2"), Some("L1")], "the camp's stashes");
    assert!(spots.iter().all(|l| matches!(l.tier.as_deref(), Some("L1") | Some("L2"))), "L1-L2 only");
    for l in &spots {
        let c = l.container_id.as_deref().expect("a container");
        assert!(sh.placements.instances.iter().any(|i| i.id == c && i.lootable), "{} has its container {c}", l.id);
    }
}
