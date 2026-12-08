//! A code-built map's loot spawn points (design/systems/LOOT_SPAWNS.md): `game/assets/maps/<map id>/loot.ron`, a
//! build-mode placements document holding only `loot_spots` and `loot_groups`. The host reads it when it lays a match's
//! loot; the loot builder ([`super::builder`]) edits and saves it.

use bevy::prelude::*;
use std::path::PathBuf;
use vetf_sim::build_mode::Placements;

/// Where map `map`'s loot spawn points live.
pub fn path(map: &str) -> PathBuf {
    crate::config::assets_root().join("maps").join(map).join("loot.ron")
}

/// Map `map`'s loot spawn points (None: it has none, or the file does not load: said in the log): `loot.ron`'s, with
/// those of the map's placements layer added (`maps/<map>/placements.ron`, the builder's file:
/// design/systems/BUILDER_MODE.md).
pub fn load(map: &str) -> Option<Placements> {
    let path = path(map);
    let own = if path.exists() {
        match Placements::load(&path) {
            Ok(p) => Some(p),
            Err(e) => {
                error!("{} does not load ({e}): no loot spots", path.display());
                None
            }
        }
    } else {
        None
    };
    let layer = match vetf_sim::build_mode::layer::load_user(crate::config::assets_root(), map) {
        Ok(l) => l,
        Err(e) => {
            error!("{map}'s placements layer does not load ({e}): its loot spots are left out");
            None
        }
    };
    merge(own, layer)
}

/// `loot.ron`'s points with the layer's added (both in the map's design frame; a spot or group whose id `loot.ron`
/// already has stays `loot.ron`'s).
pub fn merge(own: Option<Placements>, layer: Option<Placements>) -> Option<Placements> {
    let layer = layer.filter(|l| !l.loot_spots.is_empty() || !l.loot_groups.is_empty());
    let Some(layer) = layer else { return own };
    let mut out = own.unwrap_or_else(|| Placements::empty(layer.map_id.clone()));
    for s in layer.loot_spots {
        if !out.loot_spots.iter().any(|o| o.id == s.id) {
            out.loot_spots.push(s);
        }
    }
    for g in layer.loot_groups {
        if !out.loot_groups.iter().any(|o| o.id == g.id) {
            out.loot_groups.push(g);
        }
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every map's shipped loot spawn points load and name only box types (or tables) the game has.
    #[test]
    fn the_shipped_spawn_files_load_and_name_real_boxes() {
        let d = vetf_sim::GameData::embedded();
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/maps");
        let Ok(dirs) = std::fs::read_dir(&root) else { return };
        for dir in dirs.flatten() {
            let file = dir.path().join("loot.ron");
            if !file.exists() {
                continue;
            }
            let p = Placements::load(&file).unwrap_or_else(|e| panic!("{}: {e}", file.display()));
            for s in &p.loot_spots {
                let names = s
                    .choices
                    .keys()
                    .map(String::as_str)
                    .chain((!s.loot_table.is_empty()).then_some(s.loot_table.as_str()));
                for n in names.filter(|n| *n != vetf_sim::loot::spawns::NONE) {
                    assert!(
                        d.boxes.boxes.contains_key(n) || d.loot.table(n).is_some(),
                        "{}: spot {} names {n}, no box type or table",
                        file.display(),
                        s.id
                    );
                }
            }
        }
    }

    /// Harbour Yard's points: every container any of its spots can roll stands clear of the map's walls, stacks and
    /// racks (its shut body, turned as the spot says), and every point is on the site.
    #[test]
    fn harbour_yard_containers_stand_clear() {
        use vetf_sim::build_mode::collision::design_to_bevy;
        let level = vetf_sim::maps::harbour_yard::harbour_yard();
        let p = Placements::load(&path_in_repo("harbour_yard")).expect("harbour_yard/loot.ron");
        assert!(p.loot_spots.len() >= 30, "{} spots", p.loot_spots.len());
        let solid = |w: Vec3| level.world.brushes.iter().any(|b| b.planes.iter().all(|pl| pl.normal.dot(w) < pl.dist));
        for s in &p.loot_spots {
            let [x, y, _] = s.position;
            assert!((0.0..=105.0).contains(&x) && (0.0..=70.0).contains(&y), "{} off the site", s.id);
            let at = design_to_bevy(s.position, p.origin);
            let at = Vec3::new(at[0] as f32, at[1] as f32, at[2] as f32);
            assert!(!solid(at + Vec3::Y * 0.05), "{}: its point is inside the map", s.id);
            let yaw = super::super::host::spot_yaw(s);
            for id in s.choices.keys().chain(std::iter::once(&s.loot_table)) {
                let Some(art) = super::super::cabinet::art(id) else { continue };
                let place = super::super::cabinet::Place::new(art, at, yaw);
                let (a, b) = art.body;
                let (a, b) = (a + Vec3::splat(0.04), b - Vec3::splat(0.04));
                for i in 0..5 {
                    for j in 0..5 {
                        for k in 0..5 {
                            let f = Vec3::new(i as f32, j as f32, k as f32) / 4.0;
                            let w = place.to_world(a + (b - a) * f);
                            assert!(!solid(w), "{}: a {id} there runs into the map at {w}", s.id);
                        }
                    }
                }
            }
        }
    }

    /// The builder's layer adds its loot spots to loot.ron's; with no layer, loot.ron is read as it was (Harbour Yard's
    /// points all there).
    #[test]
    fn layer_loot_spots_add_to_loot_ron() {
        let own = Placements::load(&path_in_repo("harbour_yard")).expect("harbour_yard/loot.ron");
        let n = own.loot_spots.len();
        // Whatever loot.ron holds now (its count changes as the map's loot is worked on): the layer adds to it.
        assert!(n > 0, "Harbour Yard's loot.ron loads with its points");
        assert!(own.loot_spots.iter().all(|s| s.id != "test_layer_loot_1"));
        assert_eq!(merge(Some(own.clone()), None), Some(own.clone()));
        assert_eq!(merge(Some(own.clone()), Some(Placements::empty("harbour_yard"))), Some(own.clone()));
        let layer = Placements::from_ron(
            r#"(schema: 1, map_id: "harbour_yard", loot_spots: [
                (id: "test_layer_loot_1", position: [30.0, 20.0, 0.0], loot_table: "ground"),
                (id: "OWN", position: [1.0, 1.0, 0.0], loot_table: "ground"),
            ])"#
            .replace("OWN", &own.loot_spots[0].id)
            .as_str(),
        )
        .unwrap();
        let merged = merge(Some(own.clone()), Some(layer.clone())).unwrap();
        assert_eq!(merged.loot_spots.len(), n + 1);
        assert_eq!(merged.loot_spots[0], own.loot_spots[0], "loot.ron's point wins on an id clash");
        assert_eq!(merged.loot_groups, own.loot_groups);
        assert_eq!(merge(None, Some(layer)).unwrap().loot_spots.len(), 2);
        assert_eq!(merge(None, None), None);
    }

    fn path_in_repo(map: &str) -> std::path::PathBuf {
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/maps").join(map).join("loot.ron")
    }
}
