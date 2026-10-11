//! The map registry (`game/assets/data/maps.ron`): every map HOST GAME can open, with what its map card shows (title,
//! thumbnail, modes, player count). Data only: the loaders stay in their own modules ([`super::by_name`],
//! [`super::showhome_v3`], [`super::extraction`], [`super::wervik`]).

use serde::Deserialize;
use std::path::Path;

/// A mode a map can be played in (the registry's view; the wire's `MatchMode` lives in `vetf_net`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum MapMode {
    Tdm,
    Ffa,
    Range,
}

/// One map card.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MapEntry {
    /// The map name on the wire and on the command line (any case).
    pub id: String,
    pub title: String,
    /// The card's picture, a path under `game/assets`.
    #[serde(default)]
    pub thumbnail: Option<String>,
    pub modes: Vec<MapMode>,
    /// The most players the map is laid out for; a mode's own cap (`rules.ron`) still applies.
    pub max_players: u32,
    #[serde(default)]
    pub blurb: String,
    /// A test or work-in-progress map.
    #[serde(default)]
    pub wip: bool,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MapRegistry {
    /// In menu order.
    pub maps: Vec<MapEntry>,
}

#[derive(Debug, thiserror::Error)]
pub enum RegistryError {
    #[error("maps.ron: {0}")]
    Parse(String),
    #[error("maps.ron: {0}")]
    Invalid(String),
    #[error("maps.ron: {0}")]
    Io(#[from] std::io::Error),
}

const EMBEDDED: &str = include_str!("../../../../assets/data/maps.ron");

impl MapRegistry {
    /// The registry compiled into the binary (always valid; checked by tests).
    pub fn embedded() -> Self {
        Self::parse(EMBEDDED).expect("embedded maps.ron is valid")
    }

    /// `maps.ron` from a data folder (for adding a map without a rebuild of the data).
    pub fn load(path: &Path) -> Result<Self, RegistryError> {
        Self::parse(&std::fs::read_to_string(path)?)
    }

    pub fn parse(text: &str) -> Result<Self, RegistryError> {
        let registry: Self = ron::from_str(text).map_err(|e| RegistryError::Parse(e.to_string()))?;
        registry.validate()?;
        Ok(registry)
    }

    pub fn validate(&self) -> Result<(), RegistryError> {
        let mut ids = std::collections::BTreeSet::new();
        for m in &self.maps {
            let id = m.id.trim().to_ascii_lowercase();
            if id.is_empty() || !ids.insert(id) {
                return Err(RegistryError::Invalid(format!("empty or duplicate map id {:?}", m.id)));
            }
            if m.title.trim().is_empty() || m.modes.is_empty() || m.max_players < 2 {
                return Err(RegistryError::Invalid(format!("map {} needs a title, a mode and 2+ players", m.id)));
            }
            if m.modes.contains(&MapMode::Range) && m.modes.len() > 1 {
                return Err(RegistryError::Invalid(format!("map {}: the range plays only itself", m.id)));
            }
            if m.thumbnail.as_deref().is_some_and(|t| t.is_empty() || t.starts_with('/') || t.contains("..")) {
                return Err(RegistryError::Invalid(format!("map {}: thumbnail must be a path under assets", m.id)));
            }
        }
        Ok(())
    }

    /// The entry for a map name (any case).
    pub fn get(&self, id: &str) -> Option<&MapEntry> {
        let id = id.trim();
        self.maps.iter().find(|m| m.id.eq_ignore_ascii_case(id))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn assets() -> std::path::PathBuf {
        std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../assets")
    }

    #[test]
    fn the_registry_has_wervik_with_a_thumbnail_tdm_and_ffa() {
        let r = MapRegistry::embedded();
        let w = r.get("WERVIK_TEST").expect("wervik_test is registered");
        assert_eq!(w.id, super::super::wervik::MAP_ID);
        assert_eq!(w.title, super::super::wervik::TITLE);
        assert_eq!(w.modes, vec![MapMode::Tdm, MapMode::Ffa]);
        assert!((8..=10).contains(&w.max_players));
        let thumb = w.thumbnail.as_deref().expect("a thumbnail");
        assert!(assets().join(thumb).is_file(), "{thumb} is deployed");
        assert!(w.wip);
    }

    #[test]
    fn every_registered_map_loads_by_its_id() {
        for m in &MapRegistry::embedded().maps {
            let id = m.id.as_str();
            let known = super::super::by_name(id).is_some()
                || super::super::showhome_v3::canonical_id(id).is_some()
                || super::super::extraction::is_extraction(id)
                || super::super::wervik::is_wervik(id);
            assert!(known, "{id} has a loader");
            if let Some(t) = &m.thumbnail {
                assert!(assets().join(t).is_file(), "{id}: {t}");
            }
        }
    }

    #[test]
    fn the_registry_rejects_duplicates_and_mixed_range() {
        let dup = r#"(maps: [(id: "a", title: "A", modes: [tdm], max_players: 4), (id: "A", title: "B", modes: [ffa], max_players: 4)])"#;
        assert!(MapRegistry::parse(dup).is_err());
        let mixed = r#"(maps: [(id: "r", title: "R", modes: [range, tdm], max_players: 4)])"#;
        assert!(MapRegistry::parse(mixed).is_err());
        let ok = r#"(maps: [(id: "r", title: "R", thumbnail: Some("maps/r.png"), modes: [ffa], max_players: 4)])"#;
        assert_eq!(MapRegistry::parse(ok).unwrap().get(" R ").unwrap().thumbnail.as_deref(), Some("maps/r.png"));
        assert!(MapRegistry::load(&assets().join("data/maps.ron")).is_ok());
    }
}
