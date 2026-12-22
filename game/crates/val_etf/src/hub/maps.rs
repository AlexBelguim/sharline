//! The map registry: what PLAY offers on the ship console (`game/assets/data/maps.ron`, plus every `maps_*.ron`
//! next to it). Bodies of the star map, the game modes, and the maps on each body with the modes they support; the
//! console builds its destination list, map cards and mode picker from it, so new maps and modes need no UI code.

use bevy::prelude::*;
use serde::Deserialize;
use vetf_net::MatchMode;
use vetf_sim::GameData;
use vetf_sim::data::Variant;

const EMBEDDED: &str = include_str!("../../../../assets/data/maps.ron");

/// One file's lists (each optional, so an add-on file can bring only maps).
#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
pub struct MapsFile {
    #[serde(default)]
    pub bodies: Vec<BodySpec>,
    #[serde(default)]
    pub modes: Vec<ModeSpec>,
    #[serde(default)]
    pub maps: Vec<MapSpec>,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct BodySpec {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub blurb: String,
    /// The star map: ring (0 = centre) and angle (degrees, 0 = right, counter-clockwise).
    pub orbit: f32,
    pub angle_deg: f32,
    /// Relative to the planet.
    pub size: f32,
    pub color: u32,
    pub color2: u32,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct ModeSpec {
    pub id: String,
    pub name: String,
    pub short: String,
    pub mode: MatchMode,
    #[serde(default)]
    pub variant: Variant,
    /// CREATE LOBBY (true), or straight into the match (the range).
    pub lobby: bool,
    #[serde(default)]
    pub blurb: String,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct MapSpec {
    pub id: String,
    pub name: String,
    pub body: String,
    pub thumbnail: String,
    pub modes: Vec<String>,
    pub max_players: u32,
    #[serde(default)]
    pub tag: Option<String>,
    /// An asset path (under `game/assets`) that must exist before the map can be hosted.
    #[serde(default)]
    pub requires: Option<String>,
    #[serde(default)]
    pub blurb: String,
    /// Retired: no card in the console or the host menu, but the id still resolves (`map`, `available`) and
    /// `--host <id>` still loads it. Its files stay. Undo by removing the flag.
    #[serde(default)]
    pub retired: bool,
}

#[derive(Resource, Debug, Clone, PartialEq)]
pub struct MapRegistry {
    pub bodies: Vec<BodySpec>,
    pub modes: Vec<ModeSpec>,
    /// The maps with a card (retired ones are in `retired`).
    pub maps: Vec<MapSpec>,
    /// Per map: its `requires` is met (or it has none).
    available: Vec<bool>,
    /// Retired maps, with whether their `requires` is met.
    pub retired: Vec<(MapSpec, bool)>,
}

/// Append `items`, an item whose id is already there replacing it in place.
fn merge<T>(into: &mut Vec<T>, items: Vec<T>, id: impl Fn(&T) -> &str) {
    for item in items {
        match into.iter().position(|x| id(x).eq_ignore_ascii_case(id(&item))) {
            Some(i) => into[i] = item,
            None => into.push(item),
        }
    }
}

impl MapRegistry {
    /// The files in order (`maps.ron` first); `exists` says whether an asset path is there.
    pub fn from_files(files: impl IntoIterator<Item = MapsFile>, exists: impl Fn(&str) -> bool) -> Self {
        let (mut bodies, mut modes, mut maps) = (Vec::new(), Vec::new(), Vec::new());
        for f in files {
            merge(&mut bodies, f.bodies, |b: &BodySpec| &b.id);
            merge(&mut modes, f.modes, |m: &ModeSpec| &m.id);
            merge(&mut maps, f.maps, |m: &MapSpec| &m.id);
        }
        let (retired, maps): (Vec<MapSpec>, Vec<MapSpec>) = maps.into_iter().partition(|m: &MapSpec| m.retired);
        let met = |m: &MapSpec| m.requires.as_deref().is_none_or(&exists);
        let available = maps.iter().map(met).collect();
        let retired = retired.into_iter().map(|m| {
            let ok = met(&m);
            (m, ok)
        });
        let retired = retired.collect();
        Self { bodies, modes, maps, available, retired }
    }

    /// The registry the game's menus use: [`MapRegistry::load`], with only the maps shown for now (`showcase.ron`).
    pub fn load_shown() -> Self {
        let mut reg = Self::load();
        crate::showcase::Showcase::load().apply_maps(&mut reg);
        reg
    }

    /// Retire every map whose id is not in `ids`: no card, but `map` and `available` still answer for it.
    pub fn show_only(&mut self, ids: &[String]) {
        let cards = std::mem::take(&mut self.maps).into_iter().zip(std::mem::take(&mut self.available));
        for (mut map, ok) in cards {
            if ids.iter().any(|id| id.eq_ignore_ascii_case(&map.id)) {
                self.maps.push(map);
                self.available.push(ok);
            } else {
                map.retired = true;
                self.retired.push((map, ok));
            }
        }
    }

    #[cfg(test)]
    pub fn embedded() -> Self {
        let file: MapsFile = ron::from_str(EMBEDDED).expect("the built-in maps.ron is valid");
        Self::from_files([file], asset_exists)
    }

    /// `data/maps.ron` and every `data/maps_*.ron` (sorted). A file that does not parse is skipped (the built-in
    /// `maps.ron` stands in for a broken main file).
    pub fn load() -> Self {
        let dir = crate::config::assets_root().join("data");
        let main = std::fs::read_to_string(dir.join("maps.ron"))
            .ok()
            .and_then(|t| {
                ron::from_str::<MapsFile>(&t).map_err(|e| error!("data/maps.ron is invalid ({e}); built-in copy")).ok()
            })
            .unwrap_or_else(|| ron::from_str(EMBEDDED).expect("the built-in maps.ron is valid"));
        let mut extra: Vec<_> = std::fs::read_dir(&dir)
            .map(|d| {
                d.flatten()
                    .map(|e| e.path())
                    .filter(|p| {
                        let name = p.file_name().and_then(|n| n.to_str()).unwrap_or_default();
                        name.starts_with("maps_") && name.ends_with(".ron")
                    })
                    .collect()
            })
            .unwrap_or_default();
        extra.sort();
        let mut files = vec![main];
        for path in extra {
            match std::fs::read_to_string(&path).map(|t| ron::from_str::<MapsFile>(&t)) {
                Ok(Ok(f)) => {
                    info!("maps: {} adds {} maps", path.display(), f.maps.len());
                    files.push(f);
                }
                Ok(Err(e)) => error!("{} is invalid ({e}); skipped", path.display()),
                Err(e) => error!("{}: {e}", path.display()),
            }
        }
        let reg = Self::from_files(files, asset_exists);
        for p in reg.problems() {
            warn!("maps: {p}");
        }
        reg
    }

    pub fn body(&self, id: &str) -> Option<&BodySpec> {
        self.bodies.iter().find(|b| b.id.eq_ignore_ascii_case(id))
    }

    pub fn mode(&self, id: &str) -> Option<&ModeSpec> {
        self.modes.iter().find(|m| m.id.eq_ignore_ascii_case(id))
    }

    /// A map by id, retired ones included.
    pub fn map(&self, id: &str) -> Option<&MapSpec> {
        self.maps
            .iter()
            .find(|m| m.id.eq_ignore_ascii_case(id))
            .or_else(|| self.retired.iter().map(|(m, _)| m).find(|m| m.id.eq_ignore_ascii_case(id)))
    }

    /// The maps on a body, in file order.
    pub fn maps_on<'a>(&'a self, body: &str) -> impl Iterator<Item = &'a MapSpec> + 'a {
        let body = body.to_string();
        self.maps.iter().filter(move |m| m.body.eq_ignore_ascii_case(&body))
    }

    /// The mode picker: the modes `map` supports, in its order (unknown ids are left out).
    pub fn modes_for(&self, map: &MapSpec) -> Vec<&ModeSpec> {
        map.modes.iter().filter_map(|id| self.mode(id)).collect()
    }

    /// The map has a card (not retired) and can be hosted now: the menus' default when a saved map is gone.
    pub fn has_card(&self, map: &str) -> bool {
        self.maps.iter().position(|m| m.id.eq_ignore_ascii_case(map)).is_some_and(|i| self.available[i])
    }

    /// The map can be hosted now (its `requires` asset is there), retired maps included.
    pub fn available(&self, map: &str) -> bool {
        match self.maps.iter().position(|m| m.id.eq_ignore_ascii_case(map)) {
            Some(i) => self.available[i],
            None => self.retired.iter().any(|(m, ok)| *ok && m.id.eq_ignore_ascii_case(map)),
        }
    }

    /// The mode to show for `map` after a pick: `current` if the map supports it, else the map's first.
    pub fn pick_mode<'a>(&'a self, map: &'a MapSpec, current: &str) -> Option<&'a ModeSpec> {
        let modes = self.modes_for(map);
        modes.iter().find(|m| m.id.eq_ignore_ascii_case(current)).or(modes.first()).copied()
    }

    /// Players the map holds in `mode`: its own cap within the mode's (`rules.ron`), at least 2.
    pub fn max_players(&self, data: &GameData, map: &MapSpec, mode: MatchMode) -> u32 {
        map.max_players.min(crate::net::max_players_cap_for(data, mode)).max(2)
    }

    /// What is wrong with the registry: unknown bodies or modes, a map without a thumbnail or modes, a seat count
    /// below 2.
    pub fn problems(&self) -> Vec<String> {
        let mut out = Vec::new();
        for m in &self.maps {
            if self.body(&m.body).is_none() {
                out.push(format!("map {}: unknown body {}", m.id, m.body));
            }
            if m.thumbnail.trim().is_empty() {
                out.push(format!("map {}: no thumbnail", m.id));
            }
            if m.modes.is_empty() {
                out.push(format!("map {}: no modes", m.id));
            }
            for id in &m.modes {
                if self.mode(id).is_none() {
                    out.push(format!("map {}: unknown mode {id}", m.id));
                }
            }
            if m.max_players < 2 {
                out.push(format!("map {}: max_players below 2", m.id));
            }
        }
        for b in &self.bodies {
            if b.size.is_nan() || b.size <= 0.0 {
                out.push(format!("body {}: size must be positive", b.id));
            }
        }
        out
    }
}

/// An asset path (file or folder) under `game/assets`.
fn asset_exists(path: &str) -> bool {
    crate::config::assets_root().join(path).exists()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn file(text: &str) -> MapsFile {
        ron::from_str(text).unwrap_or_else(|e| panic!("{e}"))
    }

    #[test]
    fn maps_ron_parses_and_matches_the_built_in_copy() {
        let r = MapRegistry::embedded();
        assert_eq!(MapRegistry::load().maps.len(), r.maps.len());
        assert!(r.problems().is_empty(), "{:?}", r.problems());
    }

    /// Every map lies on a body, has a thumbnail that is there, and lists only modes the registry knows.
    #[test]
    fn every_map_has_a_body_a_thumbnail_and_valid_modes() {
        let r = MapRegistry::embedded();
        assert!(!r.maps.is_empty());
        for m in &r.maps {
            assert!(r.body(&m.body).is_some(), "{}: body {}", m.id, m.body);
            assert!(!r.modes_for(m).is_empty(), "{}: no known mode", m.id);
            assert_eq!(r.modes_for(m).len(), m.modes.len(), "{}: an unknown mode", m.id);
            let thumb = crate::config::assets_root().join(&m.thumbnail);
            assert!(thumb.is_file(), "{}: thumbnail {} is missing", m.id, thumb.display());
        }
    }

    /// The destinations the user asked for (DIRECTION_LOG 23, LAYOUT.md section 5).
    #[test]
    fn the_places_are_where_the_user_put_them() {
        let r = MapRegistry::embedded();
        let on = |body: &str| r.maps_on(body).map(|m| m.id.as_str()).collect::<Vec<_>>();
        // DIRECTION_LOG 38: one version per map; LANDFALL VALLEY and OLD HAVEN on the planet, MODEL ROW and both
        // Showhome v3 builds (the user compares their FPS) on the ocean moon
        // OLD HAVEN is retired for now (DIRECTION_LOG 56): no card, but its id still resolves
        assert_eq!(on("planet"), ["extraction", "hullfall"]);
        assert!(r.map("wervik_town").is_some_and(|m| m.retired), "Old Haven is retired, not gone");
        // MODEL ROW and the Showhome v3 copy retired too (DIRECTION_LOG 56)
        // with HARBOUR FRONT's five deathmatch sections after it
        assert_eq!(
            on("ocean_moon"),
            [
                "showhome_v3",
                "harbour_yard",
                "harbour_front",
                "harbour_front_yard",
                "harbour_front_customs",
                "harbour_front_ship",
                "harbour_front_cranes",
                "harbour_front_freight",
                "opaline",
                "lantern_reef"
            ]
        );
        for gone in ["showhome", "showhome_v3_opt"] {
            assert!(r.map(gone).is_some_and(|m| m.retired) && !r.has_card(gone), "{gone} is retired");
        }
        // the gun range is the fjord range on the ice moon (DIRECTION_LOG 36); The Yard left the range moon
        assert_eq!(on("ice_moon"), ["rimewell", "fjord_range"]);
        // the seven new maps, walkable in TDM and FFA (2026-12-10); the desert moon holds Skyfoot and Hollow Sun
        assert_eq!(on("desert_moon"), ["hollow_sun", "plumb_line"]);
        assert!(on("range_moon").is_empty());
        let v3 = r.map("showhome_v3").unwrap();
        let ids: Vec<_> = r.modes_for(v3).iter().map(|m| m.id.as_str()).collect();
        assert_eq!(ids, ["tdm", "ffa", "skyshot", "launchers"]);
        assert_eq!(r.mode("skyshot").map(|m| (m.mode, m.variant)), Some((MatchMode::Tdm, Variant::Skyshot)));
        let range = r.mode("range").unwrap();
        assert!(range.mode == MatchMode::Range && !range.lobby, "the range has no lobby");
        for body in ["planet", "ocean_moon", "ice_moon", "desert_moon", "range_moon"] {
            assert!(r.body(body).is_some(), "{body}");
        }
    }

    /// The mode picker shows only the map's modes, and a map pick keeps the mode when it can.
    #[test]
    fn the_mode_picker_filters() {
        let r = MapRegistry::embedded();
        let range = r.map("fjord_range").unwrap();
        let ids: Vec<_> = r.modes_for(range).iter().map(|m| m.id.as_str()).collect();
        assert_eq!(ids, ["range"], "no TDM on the range");
        assert_eq!(r.pick_mode(range, "ffa").map(|m| m.id.as_str()), Some("range"), "falls back to the map's first");
        let showhome = r.map("showhome").unwrap();
        assert_eq!(r.pick_mode(showhome, "ffa").map(|m| m.id.as_str()), Some("ffa"), "kept");
        assert_eq!(r.pick_mode(showhome, "range").map(|m| m.id.as_str()), Some("tdm"));
        let extraction = r.map("extraction").unwrap();
        assert!(r.modes_for(extraction).iter().all(|m| m.id != "skyshot"));
    }

    /// Add-on files add maps and replace entries by id, so two integrations never fight over one list.
    #[test]
    fn add_on_files_merge_by_id() {
        let main = file(
            r#"(bodies: [(id: "a", name: "A", orbit: 0.0, angle_deg: 0.0, size: 1.0, color: 0, color2: 0)],
                modes: [(id: "tdm", name: "TDM", short: "TDM", mode: Tdm, lobby: true)],
                maps: [(id: "one", name: "One", body: "a", thumbnail: "x.jpg", modes: ["tdm"], max_players: 10),
                       (id: "two", name: "Two", body: "a", thumbnail: "y.jpg", modes: ["tdm"], max_players: 10,
                        requires: Some("nowhere"))])"#,
        );
        let add = file(
            r#"(maps: [(id: "three", name: "Three", body: "a", thumbnail: "z.jpg", modes: ["tdm"], max_players: 8),
                       (id: "TWO", name: "Two again", body: "a", thumbnail: "y.jpg", modes: ["tdm"], max_players: 6)])"#,
        );
        let r = MapRegistry::from_files([main, add], |p| p != "nowhere");
        let ids: Vec<_> = r.maps.iter().map(|m| m.id.as_str()).collect();
        assert_eq!(ids, ["one", "TWO", "three"], "replaced in place, added at the end");
        assert_eq!(r.map("two").map(|m| m.max_players), Some(6));
        assert!(r.available("two"), "the replacement has no requires");
        assert!(r.problems().is_empty(), "{:?}", r.problems());
        let gated = file(
            r#"(maps: [(id: "four", name: "Four", body: "a", thumbnail: "w.jpg", modes: ["tdm", "nope"], max_players: 1,
                        requires: Some("nowhere"))])"#,
        );
        let r = MapRegistry::from_files([r_main(), gated], |p| p != "nowhere");
        assert!(!r.available("four"), "INCOMING until its asset is there");
        assert_eq!(r.problems().len(), 2, "an unknown mode, too few players: {:?}", r.problems());
    }

    fn r_main() -> MapsFile {
        file(
            r#"(bodies: [(id: "a", name: "A", orbit: 0.0, angle_deg: 0.0, size: 1.0, color: 0, color2: 0)],
                modes: [(id: "tdm", name: "TDM", short: "TDM", mode: Tdm, lobby: true)])"#,
        )
    }

    #[test]
    fn seats_follow_the_map_and_the_mode() {
        let d = GameData::embedded();
        let r = MapRegistry::embedded();
        let extraction = r.map("extraction").unwrap();
        assert_eq!(r.max_players(&d, extraction, MatchMode::Tdm), 10, "the mode's cap until raids exist");
        assert_eq!(r.max_players(&d, extraction, MatchMode::Ffa), 8);
    }
}
