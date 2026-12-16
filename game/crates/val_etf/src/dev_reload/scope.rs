//! What a changed file touches (`design/systems/MAP_KIT.md` 3.4), so a change costs only what it has to:
//!
//! - a map's dressing (`maps/<map>/dressing.ron`, `maps/<map>/dressing/*.ron`) and the kit's catalog (`data/kit/`):
//!   the layer is put on the level again where it stands and only the chunks whose pieces changed are rebuilt. No
//!   level respawn, no loading wait;
//! - a map's own data (`data/new_maps/<map>.ron`): that map's data is read again (`vetf_sim::maps::data`) and the
//!   level is rebuilt, for that map only;
//! - a map's capture shots or comment pins (`data/capture/<map>.ron`, `data/maps/<map>/`): nothing is rebuilt; a
//!   capture server takes that map's jobs again;
//! - anything else (lighting, the cel numbers, shaders): as it was opted in, for every map.

/// What a changed file (relative to the asset folder, `/` separators) touches.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Scope {
    /// A map's dressing: the layer is swapped in place.
    Dressing(String),
    /// The kit's catalog: every placed piece is resolved again; the layer is swapped in place.
    Kit,
    /// A map's own data file: its level is rebuilt.
    MapData(String),
    /// A map's shots or pins: nothing is rebuilt, its pictures are taken again.
    MapShots(String),
    /// A map's builder layer (`placements*.ron`): its level is rebuilt.
    MapLayer(String),
    /// Everything else: every map.
    All,
}

impl Scope {
    /// The one map the change is about (none: every map).
    pub fn map(&self) -> Option<&str> {
        match self {
            Scope::Dressing(m) | Scope::MapData(m) | Scope::MapShots(m) | Scope::MapLayer(m) => Some(m),
            Scope::Kit | Scope::All => None,
        }
    }

    /// Whether a job for `map` shows this change.
    pub fn touches(&self, map: &str) -> bool {
        self.map().is_none_or(|m| m.eq_ignore_ascii_case(map))
    }
}

pub fn of(path: &str) -> Scope {
    let p = path.trim().replace('\\', "/").to_ascii_lowercase();
    let stem = |f: &str| f.strip_suffix(".ron").map(str::to_string);
    if let Some(rest) = p.strip_prefix("maps/")
        && let Some((map, file)) = rest.split_once('/')
    {
        return if file == "dressing.ron" || file.starts_with("dressing/") || file.starts_with("prefabs/") {
            Scope::Dressing(map.to_string())
        } else if file == "viewer_cameras.ron" || file == "lighting.ron" {
            Scope::MapShots(map.to_string())
        } else if file == "map.ron" {
            Scope::MapData(map.to_string())
        } else {
            Scope::MapLayer(map.to_string())
        };
    }
    // the shared prefab library: like the kit, any map may use a prefab
    if p.starts_with("data/kit/") || p.starts_with("prefabs/") {
        return Scope::Kit;
    }
    if let Some(map) = p.strip_prefix("data/new_maps/").and_then(stem) {
        return Scope::MapData(map);
    }
    if let Some(map) = p.strip_prefix("data/capture/").and_then(stem)
        && map != "settings"
    {
        return Scope::MapShots(map);
    }
    if let Some((map, _)) = p.strip_prefix("data/maps/").and_then(|r| r.split_once('/')) {
        return Scope::MapShots(map.to_string());
    }
    Scope::All
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_changed_file_has_the_smallest_scope_that_shows_it() {
        assert_eq!(of("maps/rimewell/dressing.ron"), Scope::Dressing("rimewell".into()));
        assert_eq!(of("maps\\Rimewell\\dressing\\north.ron"), Scope::Dressing("rimewell".into()));
        assert_eq!(of("maps/rimewell/placements.proposal.ron"), Scope::MapLayer("rimewell".into()));
        assert_eq!(of("data/kit/yard.ron"), Scope::Kit);
        assert_eq!(of("prefabs/rooms/office_small.ron"), Scope::Kit);
        assert_eq!(of("maps/dev_yard/prefabs/kiosk.ron"), Scope::Dressing("dev_yard".into()));
        assert_eq!(of("maps/dev_yard/viewer_cameras.ron"), Scope::MapShots("dev_yard".into()));
        assert_eq!(of("maps/dev_yard/map.ron"), Scope::MapData("dev_yard".into()));
        assert_eq!(of("maps/dev_yard/lighting.ron"), Scope::MapShots("dev_yard".into()));
        assert_eq!(of("data/new_maps/hullfall.ron"), Scope::MapData("hullfall".into()));
        assert_eq!(of("data/capture/hullfall.ron"), Scope::MapShots("hullfall".into()));
        assert_eq!(of("data/capture/settings.ron"), Scope::All);
        assert_eq!(of("data/maps/hullfall/comments.ron"), Scope::MapShots("hullfall".into()));
        assert_eq!(of("data/lighting.ron"), Scope::All);
        // one map's change leaves the other maps' jobs alone; the kit and the lighting are everyone's
        assert!(of("maps/rimewell/dressing.ron").touches("RIMEWELL"));
        assert!(!of("maps/rimewell/dressing.ron").touches("hullfall"));
        assert!(!of("data/new_maps/rimewell.ron").touches("hullfall"));
        assert!(of("data/kit/yard.ron").touches("hullfall") && of("data/lighting.ron").touches("hullfall"));
    }
}
