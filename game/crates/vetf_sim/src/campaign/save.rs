//! The player's campaign progress (`design/systems/CAMPAIGN.md` 7.5): `campaign.ron` in the config folder, next to
//! `stash.ron`, versioned, with `campaign.prev.ron` kept before each save. No saves inside a mission: checkpoints live
//! only in the host's memory. Each client writes its own save from the host's result.

use super::{CampaignData, Difficulty};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

pub const SAVE_VERSION: u32 = 1;

/// One mission's record.
#[derive(Debug, Clone, Copy, PartialEq, Default, Serialize, Deserialize)]
pub struct MissionRecord {
    pub done: bool,
    pub first_clear_paid: bool,
    /// The fastest win (s).
    #[serde(default)]
    pub best_s: Option<f32>,
    #[serde(default)]
    pub best_difficulty: Option<Difficulty>,
}

/// The save.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CampaignSave {
    pub version: u32,
    #[serde(default)]
    pub missions: BTreeMap<String, MissionRecord>,
    #[serde(default)]
    pub intel: Vec<String>,
    #[serde(default)]
    pub flags: Vec<String>,
    /// First-clear rewards earned before the stash exists: paid when it lands (CAMPAIGN.md 7.5).
    #[serde(default)]
    pub owed: Vec<(String, u16)>,
    /// Link levels from chapter ends (INVENTORY.md 8 adds it).
    #[serde(default)]
    pub link_bonus: u8,
}

impl Default for CampaignSave {
    fn default() -> Self {
        Self {
            version: SAVE_VERSION,
            missions: BTreeMap::new(),
            intel: Vec::new(),
            flags: Vec::new(),
            owed: Vec::new(),
            link_bonus: 0,
        }
    }
}

/// What the host sends each player when a mission ends: enough for their own save.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MissionResult {
    pub mission: String,
    pub won: bool,
    pub difficulty: Difficulty,
    pub time_s: f32,
    pub intel: Vec<String>,
}

impl CampaignSave {
    /// Parse a save (an older version loads: every field it lacks takes its default).
    pub fn parse(text: &str) -> Result<Self, String> {
        let mut s: CampaignSave = ron::from_str(text).map_err(|e| format!("campaign.ron (save): {e}"))?;
        if s.version > SAVE_VERSION {
            return Err(format!("campaign.ron (save): version {} is newer than this game's {SAVE_VERSION}", s.version));
        }
        s.version = SAVE_VERSION;
        Ok(s)
    }

    pub fn to_text(&self) -> String {
        ron::ser::to_string_pretty(self, ron::ser::PrettyConfig::default()).unwrap_or_default()
    }

    pub fn done(&self, mission: &str) -> bool {
        self.missions.get(mission).is_some_and(|r| r.done)
    }

    /// Whether the host may start `mission`: the first mission always; another once the one before it (in campaign
    /// order) is done (CAMPAIGN.md 7.5).
    pub fn unlocked(&self, data: &CampaignData, mission: &str) -> bool {
        let order: Vec<&str> = data.in_order().into_iter().map(|(.., m)| m.id.as_str()).collect();
        match order.iter().position(|m| *m == mission) {
            Some(0) => true,
            Some(i) => self.done(order[i - 1]),
            None => false,
        }
    }

    /// Record a mission's end on this save; the first clear's rewards are owed once. Returns whether it was a first
    /// clear.
    pub fn record(&mut self, data: &CampaignData, r: &MissionResult) -> bool {
        for id in &r.intel {
            if !self.intel.contains(id) {
                self.intel.push(id.clone());
            }
        }
        if !r.won {
            return false;
        }
        let rec = self.missions.entry(r.mission.clone()).or_default();
        rec.done = true;
        if rec.best_s.is_none_or(|b| r.time_s < b) {
            rec.best_s = Some(r.time_s);
        }
        if rec.best_difficulty.is_none_or(|d| r.difficulty > d) {
            rec.best_difficulty = Some(r.difficulty);
        }
        if rec.first_clear_paid {
            return false;
        }
        rec.first_clear_paid = true;
        if let Some(m) = data.mission(&r.mission) {
            self.owed.extend(m.rewards.first_clear.iter().cloned());
        }
        true
    }
}
