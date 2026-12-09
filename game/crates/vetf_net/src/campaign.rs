//! The campaign on the wire (DIRECTION_LOG 58; `design/systems/CAMPAIGN.md` 7.4; rules: `vetf_sim::campaign`).
//!
//! [`CampaignState`], on the match entity while the mode is the campaign: the mission's [`MissionState`] (stage,
//! objectives, the crane's run, intel, who beamed), the feed of radio lines, banners and intel finds (the last few,
//! numbered, so a client shows each once and a late joiner only the newest), the drop pods falling now, and the lead
//! frame's bar. The host changes it when something does; clients read it for the HUD, the pods, the crane and the
//! debrief, and write their own save from it at the end.

use bevy::prelude::*;
use serde::{Deserialize, Serialize};
use vetf_sim::campaign::MissionState;

/// One thing the squad is told.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub enum FeedKind {
    /// A `radio.ron` line.
    Radio(String),
    /// A banner across the screen.
    Banner(String),
    /// An `intel.ron` item found (by whom, if one frame).
    Intel(String, Option<u64>),
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct FeedItem {
    /// Counts up from 1 over the whole mission.
    pub seq: u32,
    /// The raid tick it came on.
    pub tick: u32,
    pub kind: FeedKind,
}

/// A pod on its way down: whose, where it lands (the level's frame), and the raid tick it launched on.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq)]
pub struct PodDrop {
    pub player: u64,
    pub at: [f32; 3],
    pub yaw: f32,
    pub start_tick: u32,
}

/// The lead frame fighting now (a boss bar): its name and health share (0-255).
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct LeadBar {
    pub name: String,
    pub health: u8,
}

/// The campaign, on the match entity.
#[derive(Component, Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
pub struct CampaignState {
    pub run: MissionState,
    /// The last [`CampaignState::FEED_KEPT`] items.
    pub feed: Vec<FeedItem>,
    pub drops: Vec<PodDrop>,
    pub lead: Option<LeadBar>,
}

impl CampaignState {
    pub const FEED_KEPT: usize = 8;

    /// Add an item to the feed (the oldest goes past [`Self::FEED_KEPT`]).
    pub fn tell(&mut self, tick: u32, kind: FeedKind) {
        let seq = self.feed.last().map_or(1, |f| f.seq + 1);
        self.feed.push(FeedItem { seq, tick, kind });
        if self.feed.len() > Self::FEED_KEPT {
            self.feed.remove(0);
        }
    }

    /// The items after `seen` (a client's last shown number).
    pub fn since(&self, seen: u32) -> impl Iterator<Item = &FeedItem> {
        self.feed.iter().filter(move |f| f.seq > seen)
    }

    /// The pod player `id` is falling in, if any.
    pub fn drop_of(&self, id: u64) -> Option<&PodDrop> {
        self.drops.iter().find(|d| d.player == id)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use vetf_sim::campaign::{CampaignData, Difficulty, MissionRun};

    #[test]
    fn the_state_roundtrips_and_stays_small() {
        let d = CampaignData::embedded();
        let m = d.mission("c1_night_shift").unwrap();
        let mut run = MissionRun::new(m, Difficulty::Hard, 1234).state;
        run.movers.start("yard_crane", "middle_shift", 2000);
        run.movers.pause("yard_crane", 2400);
        run.intel.push("c1_crane_log".into());
        run.beamed.push(7);
        let mut s = CampaignState { run, ..Default::default() };
        for k in 0..12 {
            s.tell(100 + k, FeedKind::Radio("pell_c1_drop".into()));
        }
        s.tell(200, FeedKind::Intel("c1_crane_log".into(), Some(3)));
        s.drops.push(PodDrop { player: 3, at: [1.0, 2.0, 3.0], yaw: 0.5, start_tick: 99 });
        s.lead = Some(LeadBar { name: "FOREMAN".into(), health: 200 });
        let bytes = postcard::to_allocvec(&s).unwrap();
        let back: CampaignState = postcard::from_bytes(&bytes).unwrap();
        assert_eq!(back, s);
        assert!(bytes.len() < 700, "{} bytes", bytes.len());
        assert_eq!(s.feed.len(), CampaignState::FEED_KEPT);
        assert_eq!(s.feed.last().unwrap().seq, 13);
        assert_eq!(s.since(11).count(), 2);
        assert!(s.drop_of(3).is_some() && s.drop_of(4).is_none());
    }
}
