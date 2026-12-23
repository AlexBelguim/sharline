//! The campaign (`design/systems/CAMPAIGN.md`; DIRECTION_LOG 58): a co-op PvE story of missions played from data.
//!
//! - [`file`]: the RON shapes: `campaign.ron` (chapters, difficulty, co-op numbers, LOANER kits, enemy roles),
//!   `objectives.ron` (every objective type's defaults), `radio.ron`, `intel.ron`, and one `missions/<id>.ron` per
//!   mission (its map, drop, props, movers, stages of objectives with triggers and actions, waves, intel, rewards).
//! - [`run`]: the mission machine on the host's tick ([`run::MissionRun`]): REACH, INTERACT, HOLD, CARRY, DEFEND
//!   STATION, SURVIVE and INTEL objectives, the triggers and actions, the spawn queue, checkpoints; the replicated
//!   [`run::MissionState`].
//! - [`props`]: the mission props' collision boxes (the console, the beam pad).
//! - [`check`]: the data check (CAMPAIGN.md 7.2), run by `cargo test`.
//! - [`save`]: the player's progress, `campaign.ron` in the config folder (CAMPAIGN.md 7.5).
//!
//! Triggered movers (the yard crane called to a stop) are [`crate::movers`].
//!
//! Everything is engine-free; the game layer (`val_etf::campaign`) builds the inputs from the world and acts on the
//! events.

pub mod check;
pub mod file;
pub mod props;
pub mod run;
pub mod save;

#[cfg(test)]
mod tests;

pub use file::*;
pub use run::*;

use std::collections::BTreeMap;
use std::path::Path;

const CAMPAIGN: &str = include_str!("../../../../assets/data/campaign/campaign.ron");
const OBJECTIVES: &str = include_str!("../../../../assets/data/campaign/objectives.ron");
const RADIO: &str = include_str!("../../../../assets/data/campaign/radio.ron");
const INTEL: &str = include_str!("../../../../assets/data/campaign/intel.ron");
/// The built-in missions (`missions/<id>.ron`).
const MISSIONS: [(&str, &str); 5] = [
    ("c1_night_shift", include_str!("../../../../assets/data/campaign/missions/c1_night_shift.ron")),
    ("q1_nobody_home", include_str!("../../../../assets/data/campaign/missions/q1_nobody_home.ron")),
    ("q2_still_running", include_str!("../../../../assets/data/campaign/missions/q2_still_running.ron")),
    ("q3_dead_weight", include_str!("../../../../assets/data/campaign/missions/q3_dead_weight.ron")),
    ("t1_blackout", include_str!("../../../../assets/data/campaign/missions/t1_blackout.ron")),
];

/// What the host picked in the lobby: a mission (its place in campaign order, [`CampaignData::in_order`]) and its
/// difficulty. Rides on the match settings.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)]
pub struct CampaignPick {
    pub mission: u8,
    pub difficulty: Difficulty,
}

impl CampaignData {
    /// The mission a pick names (the first one if the number is past the end).
    pub fn picked(&self, pick: CampaignPick) -> Option<&MissionFile> {
        let all = self.in_order();
        all.get(pick.mission as usize).or(all.first()).map(|(.., m)| *m)
    }

    /// A mission's place in campaign order.
    pub fn index_of(&self, mission: &str) -> Option<u8> {
        self.in_order().iter().position(|(.., m)| m.id == mission).map(|i| i as u8)
    }
}

/// Every campaign file.
#[derive(Debug, Clone, PartialEq)]
pub struct CampaignData {
    pub campaign: CampaignFile,
    pub objectives: ObjectiveDefaults,
    pub radio: RadioFile,
    pub intel: IntelFile,
    pub missions: BTreeMap<String, MissionFile>,
}

fn parse<T: serde::de::DeserializeOwned>(name: &str, text: &str) -> Result<T, String> {
    ron::from_str(text).map_err(|e| format!("campaign/{name}: {e}"))
}

impl CampaignData {
    /// The copy compiled into the binary (checked by tests).
    pub fn embedded() -> Self {
        let missions = MISSIONS.iter().map(|(id, text)| (format!("missions/{id}.ron"), text.to_string())).collect();
        Self::parse(CAMPAIGN, OBJECTIVES, RADIO, INTEL, missions).expect("game/assets/data/campaign is valid")
    }

    /// Parse the files' texts (`missions`: file name and text).
    pub fn parse(
        campaign: &str,
        objectives: &str,
        radio: &str,
        intel: &str,
        missions: Vec<(String, String)>,
    ) -> Result<Self, String> {
        let mut out = Self {
            campaign: parse("campaign.ron", campaign)?,
            objectives: parse("objectives.ron", objectives)?,
            radio: parse("radio.ron", radio)?,
            intel: parse("intel.ron", intel)?,
            missions: BTreeMap::new(),
        };
        for (name, text) in missions {
            let m: MissionFile = parse(&name, &text)?;
            out.missions.insert(m.id.clone(), m);
        }
        check::shapes(&out)?;
        Ok(out)
    }

    /// The campaign files from a data folder (`<data>/campaign/`: tuned without a rebuild), else the built-in copy (and
    /// why).
    pub fn load(data_dir: &Path) -> (Self, Option<String>) {
        let dir = data_dir.join("campaign");
        let read = |f: &str| std::fs::read_to_string(dir.join(f));
        let (Ok(c), Ok(o), Ok(r), Ok(i)) =
            (read("campaign.ron"), read("objectives.ron"), read("radio.ron"), read("intel.ron"))
        else {
            return (Self::embedded(), None);
        };
        let mut missions = Vec::new();
        if let Ok(entries) = std::fs::read_dir(dir.join("missions")) {
            let mut paths: Vec<_> =
                entries.flatten().map(|e| e.path()).filter(|p| p.extension().is_some_and(|x| x == "ron")).collect();
            paths.sort();
            for p in paths {
                if let Ok(text) = std::fs::read_to_string(&p) {
                    let name = format!("missions/{}", p.file_name().map(|n| n.to_string_lossy()).unwrap_or_default());
                    missions.push((name, text));
                }
            }
        }
        match Self::parse(&c, &o, &r, &i, missions) {
            Ok(d) => (d, None),
            Err(e) => (Self::embedded(), Some(e)),
        }
    }

    pub fn mission(&self, id: &str) -> Option<&MissionFile> {
        self.missions.get(id)
    }

    /// Every mission in campaign order (chapter by chapter), with its number ("1-1").
    pub fn in_order(&self) -> Vec<(u8, u8, &MissionFile)> {
        self.campaign
            .chapters
            .iter()
            .flat_map(|c| {
                c.missions
                    .iter()
                    .enumerate()
                    .filter_map(move |(i, id)| self.missions.get(id).map(|m| (c.number, i as u8 + 1, m)))
            })
            .collect()
    }

    /// The mission's LOANER kit.
    pub fn kit(&self, m: &MissionFile) -> Option<&LoanerKit> {
        self.campaign.loaner_kits.get(&m.kit)
    }

    pub fn line(&self, id: &str) -> Option<&RadioLine> {
        self.radio.lines.get(id)
    }
}
