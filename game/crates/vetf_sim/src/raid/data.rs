//! `game/assets/data/raid.ron`: what the maps' own data leaves out of their extracts' rules, the switches a player
//! holds F on, the key items a raid lays out, and the HUD's words. Embedded, so the host and every client build the same
//! plan; [`RaidData::parse`] reads another copy (tests, tools).

use super::ExtractKind;
use super::switches::SwitchDef;
use serde::Deserialize;
use std::collections::BTreeMap;
use std::sync::OnceLock;

const EMBEDDED: &str = include_str!("../../../../assets/data/raid.ron");

/// The whole file.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RaidData {
    /// An extract's volume when the map gives only a radius: this far below and above its point (m).
    pub below_m: f32,
    pub above_m: f32,
    /// The stand time of an extract whose map gives none (s).
    pub stand_s: f32,
    pub hud: HudWords,
    /// What a raid's lobby opens with.
    pub setup: RaidSetup,
    /// Per map id.
    #[serde(default)]
    pub maps: BTreeMap<String, MapEntry>,
}

/// A raid's lobby, before the host changes anything.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RaidSetup {
    pub time_limit_s: f32,
    /// Bots in the lobby, shared out over the two sides.
    pub bots: u8,
    /// Groups of the Caretakers' machines on the map.
    pub machines: u8,
    /// Once every player is out (or dead), the raid ends after this long.
    pub all_out_s: f32,
}

impl RaidSetup {
    /// Makes `s` a raid's settings.
    pub fn apply(&self, s: &mut crate::data::MatchSettings) {
        s.raid = true;
        s.time_limit_s = self.time_limit_s;
        s.machines = self.machines;
    }
}

/// The HUD's words for the raid.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct HudWords {
    /// The countdown slab while a player stands in an extract: "EXTRACTING IN 0:07".
    pub title: String,
    pub line: String,
    /// The same on a ride (the climber, the lift, the Mule): "LEAVING IN 0:20".
    pub ride_title: String,
    pub ride_line: String,
    /// In a full extract (its capacity counting down already).
    pub full: String,
    /// Once a player's raid is over.
    pub out: String,
    pub out_line: String,
    /// The same when it brought something home, after how many: "7 ITEMS IN YOUR STASH".
    pub out_haul: String,
    /// A switch's hold bar: "HOLD F: <prompt>".
    pub hold: String,
    /// In an extract that needs a frame upgrade the player lacks: "NEEDS DEEP SEAL" (FRAME_UPGRADES.md section 6).
    pub needs: String,
}

/// One map's entry.
#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct MapEntry {
    /// Switches the map's own data does not have (added to the plan).
    pub switches: Vec<SwitchDef>,
    /// Overrides of the map's extracts, by id.
    pub extracts: BTreeMap<String, ExtractOverride>,
    /// The HUD prompt of a switch the map's data builds, by switch id.
    pub prompts: BTreeMap<String, String>,
    /// The hold time of a switch the map's data builds without one, by switch id.
    pub holds: BTreeMap<String, f32>,
    /// Key items laid each raid.
    pub keys: Vec<KeyDrop>,
}

/// What raid.ron changes in a map's extract (everything left out stays the map's).
#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct ExtractOverride {
    pub kind: Option<ExtractKind>,
    pub uses: Option<u32>,
    pub capacity: Option<u32>,
    pub stand_s: Option<f32>,
    pub no_backpack: Option<bool>,
    pub recharge_s: Option<f32>,
    /// A frame upgrade a player needs to leave through it (`Some("")`: none). No map uses one yet.
    pub requires_upgrade: Option<String>,
}

/// A key item (loot.ron `keys`) laid on one of `spots` (loot.ron spot ids of the map), picked by the raid's seed, in
/// `chance` of raids.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct KeyDrop {
    pub key: String,
    pub spots: Vec<String>,
    #[serde(default = "one")]
    pub chance: f32,
}

fn one() -> f32 {
    1.0
}

impl RaidData {
    /// The built-in copy, parsed once.
    pub fn get() -> &'static RaidData {
        static DATA: OnceLock<RaidData> = OnceLock::new();
        DATA.get_or_init(|| Self::parse(EMBEDDED).expect("game/assets/data/raid.ron is valid"))
    }

    /// Parse and check a copy of the file.
    pub fn parse(text: &str) -> Result<RaidData, String> {
        let d: RaidData = ron::Options::default()
            .with_default_extension(ron::extensions::Extensions::IMPLICIT_SOME)
            .from_str(text)
            .map_err(|e| e.to_string())?;
        if !(d.below_m >= 0.0 && d.above_m > 0.0 && d.stand_s >= 0.0) {
            return Err("raid.ron: below_m >= 0, above_m > 0 and stand_s >= 0".into());
        }
        for (map, m) in &d.maps {
            for s in &m.switches {
                s.check().map_err(|e| format!("raid.ron {map}: {e}"))?;
            }
            for k in &m.keys {
                if k.spots.is_empty() || !(0.0..=1.0).contains(&k.chance) {
                    return Err(format!("raid.ron {map}: key {} needs spots and a chance in 0..1", k.key));
                }
            }
            if m.holds.values().any(|h| !(h.is_finite() && *h >= 0.0)) {
                return Err(format!("raid.ron {map}: holds must be >= 0"));
            }
        }
        Ok(d)
    }

    /// A map's entry (an empty one if it has none).
    pub fn map(&self, id: &str) -> &MapEntry {
        static EMPTY: OnceLock<MapEntry> = OnceLock::new();
        self.maps.get(id).unwrap_or_else(|| EMPTY.get_or_init(MapEntry::default))
    }
}
