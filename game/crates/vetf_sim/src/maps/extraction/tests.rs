use super::*;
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
    let (lo, hi) = sh.volumes.iter().fold((Vec3::splat(f32::MAX), Vec3::splat(f32::MIN)), |(lo, hi), v| {
        let a = Vec3::from_array(v.aabb.min.map(|x| x as f32));
        let b = Vec3::from_array(v.aabb.max.map(|x| x as f32));
        (lo.min(a), hi.max(b))
    });
    assert!(lo.x > 270.0 && hi.x < 520.0 && -hi.z > 590.0 && -lo.z < 930.0, "Showhome v3 at world {lo}..{hi}");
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
    let layout = [(8.0, 1005.0), (264.0, 628.0), (732.0, 22.0), (1290.0, 185.0), (825.5, 1078.8), (125.0, 10.0)];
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
