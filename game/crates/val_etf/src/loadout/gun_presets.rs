//! Gun presets (design/systems/INVENTORY.md section 12): one gun's build under a name, any number per gun, saved as
//! `gun_presets.ron` in the user's config folder. Client-side only, like the loadout presets: the host only ever sees
//! the loadout a player confirms.
//!
//! - A preset is a gun id and its parts, one per category, with a name of up to [`NAME_MAX`] characters (the
//!   loadout presets' characters: upper-case letters, digits, space and `-`). Names are unique per gun.
//! - GUN EDIT saves (over the preset the build came from), saves as (a new name), loads and deletes them. Loading
//!   in team deathmatch, free-for-all and the gun range puts the parts on at once ([`Draft::apply_gun_preset`]).
//! - A build "is" a preset when the gun matches and its parts are the same once both are normalised (the defaults
//!   filled in): the weapon ports and GUN EDIT name it.
//! - First run: each gun's remembered parts in `loadouts.ron` (`attachments`) become that gun's preset LAST, so
//!   nothing a player built before this file is lost ([`GunPresetsFile::seeded`]).

use super::model::normalize_parts;
use super::presets::LoadoutsFile;
use crate::user_config;
use serde::{Deserialize, Serialize};
use vetf_sim::GameData;

/// Longest preset name.
pub const NAME_MAX: usize = 12;
/// The preset a gun's remembered parts become on the first run.
pub const SEEDED_NAME: &str = "LAST";

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GunPreset {
    /// Upper case, at most [`NAME_MAX`] characters, unique per gun.
    pub name: String,
    pub weapon: String,
    /// One part per category (`attachments.ron` ids); categories left out take the gun's defaults.
    #[serde(default)]
    pub parts: Vec<String>,
}

/// `gun_presets.ron`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct GunPresetsFile {
    pub presets: Vec<GunPreset>,
}

impl GunPresetsFile {
    pub const FILE: &'static str = "gun_presets.ron";

    /// The saved presets; on the first run (no file yet) the guns' remembered parts from `loadouts.ron`.
    pub fn load(data: &GameData, loadouts: &LoadoutsFile) -> Self {
        let path = user_config::config_dir().join(Self::FILE);
        let mut f = match std::fs::read_to_string(&path) {
            Ok(text) => Self::parse(&text),
            Err(_) => Self::seeded(data, loadouts),
        };
        f.repair(data);
        f
    }

    /// Read the file's text; never fails (presets that do not read are dropped, the rest stay).
    pub fn parse(text: &str) -> Self {
        if let Ok(f) = ron::from_str::<Self>(text) {
            return f;
        }
        #[derive(Deserialize, Default)]
        #[serde(default)]
        struct Loose {
            presets: Vec<Box<ron::value::RawValue>>,
        }
        let loose: Loose = ron::from_str(text).unwrap_or_default();
        Self { presets: loose.presets.iter().filter_map(|raw| raw.into_rust::<GunPreset>().ok()).collect() }
    }

    /// Each gun's remembered parts (`loadouts.ron` `attachments`) as its preset LAST.
    pub fn seeded(data: &GameData, loadouts: &LoadoutsFile) -> Self {
        let presets = loadouts
            .attachments
            .iter()
            .filter(|(gun, _)| data.offered_weapon(gun).is_some())
            .map(|(gun, parts)| GunPreset {
                name: SEEDED_NAME.into(),
                weapon: gun.clone(),
                parts: normalize_parts(data, gun, Some(parts.as_slice())),
            })
            .collect();
        Self { presets }
    }

    pub fn save(&self) -> Result<(), String> {
        user_config::save(Self::FILE, self)
    }

    /// Drop presets of guns this build does not offer, clean the names (an empty one gets a number), make names
    /// unique per gun and normalise the parts.
    pub fn repair(&mut self, data: &GameData) {
        self.presets.retain(|p| data.offered_weapon(&p.weapon).is_some());
        let mut seen: Vec<(String, String)> = Vec::new();
        let mut out = Vec::new();
        for (i, mut p) in std::mem::take(&mut self.presets).into_iter().enumerate() {
            p.name = clean_name(&p.name);
            if p.name.is_empty() {
                p.name = format!("BUILD {}", i + 1);
            }
            if seen.iter().any(|(w, n)| *w == p.weapon && *n == p.name) {
                continue;
            }
            seen.push((p.weapon.clone(), p.name.clone()));
            p.parts = normalize_parts(data, &p.weapon, Some(p.parts.as_slice()));
            out.push(p);
        }
        self.presets = out;
    }

    /// Indices of `weapon`'s presets, in file order.
    pub fn for_gun<'a>(&'a self, weapon: &'a str) -> impl Iterator<Item = (usize, &'a GunPreset)> + 'a {
        self.presets.iter().enumerate().filter(move |(_, p)| p.weapon == weapon)
    }

    /// The preset `parts` on `weapon` is (the first whose normalised parts are the same set).
    pub fn matching(&self, data: &GameData, weapon: &str, parts: &[String]) -> Option<usize> {
        let want = sorted(normalize_parts(data, weapon, Some(parts)));
        self.for_gun(weapon).find(|(_, p)| sorted(p.parts.clone()) == want).map(|(i, _)| i)
    }

    /// Save `parts` on `weapon` as `name`: over that gun's preset of the same name, else a new one. Returns its index,
    /// or None for a name that cleans to nothing.
    pub fn save_as(&mut self, data: &GameData, weapon: &str, parts: &[String], name: &str) -> Option<usize> {
        let name = clean_name(name);
        if name.is_empty() || data.offered_weapon(weapon).is_none() {
            return None;
        }
        let parts = normalize_parts(data, weapon, Some(parts));
        if let Some(i) = self.presets.iter().position(|p| p.weapon == weapon && p.name == name) {
            self.presets[i].parts = parts;
            return Some(i);
        }
        self.presets.push(GunPreset { name, weapon: weapon.into(), parts });
        Some(self.presets.len() - 1)
    }

    /// Overwrite preset `i` with `parts` (its gun stays). False for a preset that does not exist.
    pub fn overwrite(&mut self, data: &GameData, i: usize, parts: &[String]) -> bool {
        let Some(p) = self.presets.get_mut(i) else { return false };
        p.parts = normalize_parts(data, &p.weapon, Some(parts));
        true
    }

    pub fn delete(&mut self, i: usize) -> bool {
        if i < self.presets.len() {
            self.presets.remove(i);
            true
        } else {
            false
        }
    }

    /// A free name for a new preset of `weapon`: `BUILD 2`, `BUILD 3`, ...
    pub fn next_name(&self, weapon: &str) -> String {
        (1..)
            .map(|n| format!("BUILD {n}"))
            .find(|n| !self.for_gun(weapon).any(|(_, p)| p.name == *n))
            .unwrap_or_else(|| "BUILD".into())
    }
}

fn sorted(mut v: Vec<String>) -> Vec<String> {
    v.sort();
    v
}

/// Preset names: upper-case letters, digits, space and `-`, at most [`NAME_MAX`].
pub fn clean_name(s: &str) -> String {
    s.trim_start()
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || *c == ' ' || *c == '-')
        .map(|c| c.to_ascii_uppercase())
        .take(NAME_MAX)
        .collect::<String>()
        .trim_end()
        .to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cqb() -> Vec<String> {
        ["optic_holo", "stock_tube_t2", "mag_30", "grip_t2", "laser", "comp_556_t2"].map(String::from).to_vec()
    }

    #[test]
    fn the_first_run_seeds_each_guns_last_parts() {
        let d = GameData::embedded();
        let mut l = LoadoutsFile::default();
        l.attachments.insert("ar7_mako".into(), vec!["optic_3x".into(), "grip_t1".into()]);
        l.attachments.insert("sk9_skink".into(), vec!["optic_reddot".into()]);
        let f = GunPresetsFile::seeded(&d, &l);
        assert_eq!(f.presets.len(), 1, "the hidden Skink is left out");
        let p = &f.presets[0];
        assert_eq!((p.name.as_str(), p.weapon.as_str()), (SEEDED_NAME, "ar7_mako"));
        // normalised: the 3x and the grip, plus the Mako's default stock and magazine
        assert!(p.parts.contains(&"optic_3x".to_string()) && p.parts.contains(&"grip_t1".to_string()));
        assert!(p.parts.contains(&"mag_30".to_string()) && p.parts.contains(&"mako_stock_standard".to_string()));
    }

    #[test]
    fn save_as_overwrites_by_name_and_matching_ignores_order_and_defaults() {
        let d = GameData::embedded();
        let mut f = GunPresetsFile::default();
        let i = f.save_as(&d, "ar7_mako", &cqb(), "cqb").unwrap();
        assert_eq!(f.presets[i].name, "CQB");
        let mut shuffled = cqb();
        shuffled.reverse();
        assert_eq!(f.matching(&d, "ar7_mako", &shuffled), Some(i), "order does not matter");
        assert_eq!(f.matching(&d, "vk50_warden", &cqb()), None, "another gun");
        // the same name again: over it, not a second preset
        let mut long = cqb();
        long.retain(|p| p != "grip_t2");
        assert_eq!(f.save_as(&d, "ar7_mako", &long, "CQB"), Some(i));
        assert_eq!(f.presets.len(), 1);
        assert_eq!(f.matching(&d, "ar7_mako", &cqb()), None, "the grip is gone from it");
        // a build that leaves the defaults out matches a preset that spells them out
        let j = f.save_as(&d, "ar7_mako", &d.rules.default_loadout.attachments, "plain").unwrap();
        assert_eq!(f.matching(&d, "ar7_mako", &["optic_holo".to_string()]), Some(j));
        assert_eq!(f.save_as(&d, "ar7_mako", &cqb(), "!!"), None, "a name that cleans to nothing");
        assert_eq!(f.save_as(&d, "sk9_skink", &[], "x"), None, "a gun that is out of the game");
        assert_eq!(clean_name("  long range build x"), "LONG RANGE B");
        assert_eq!(f.next_name("ar7_mako"), "BUILD 1");
    }

    #[test]
    fn repair_drops_bad_presets_and_the_file_round_trips() {
        let d = GameData::embedded();
        let mut f = GunPresetsFile {
            presets: vec![
                GunPreset { name: "cqb".into(), weapon: "ar7_mako".into(), parts: cqb() },
                GunPreset { name: "CQB".into(), weapon: "ar7_mako".into(), parts: vec![] },
                GunPreset { name: "".into(), weapon: "fp57_wren".into(), parts: vec!["laser".into()] },
                GunPreset { name: "GONE".into(), weapon: "not_a_gun".into(), parts: vec![] },
            ],
        };
        f.repair(&d);
        assert_eq!(f.presets.len(), 2, "the duplicate name and the unknown gun go");
        assert_eq!(f.presets[1].name, "BUILD 3", "an empty name gets one");
        assert!(f.presets[1].parts.contains(&"laser".to_string()));
        let text = ron::ser::to_string_pretty(&f, ron::ser::PrettyConfig::default()).unwrap();
        assert_eq!(GunPresetsFile::parse(&text), f);
        // one preset that does not read: the others stay
        let broken = text.replacen("weapon: \"fp57_wren\"", "weapon: 7", 1);
        assert_eq!(GunPresetsFile::parse(&broken).presets.len(), 1);
        assert!(GunPresetsFile::parse("junk {").presets.is_empty());
        assert!(f.delete(0) && !f.delete(5));
        assert!(f.overwrite(&d, 0, &["optic_pistol_dot".into()]) && !f.overwrite(&d, 3, &[]));
    }
}
