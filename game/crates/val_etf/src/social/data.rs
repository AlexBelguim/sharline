//! Tuning for friends, presence and match history: `game/assets/data/social.ron` (poll intervals and their
//! backoff, list limits, invite and toast times, the history size).

use bevy::prelude::*;
use serde::Deserialize;
use std::sync::OnceLock;

#[derive(Resource, Debug, Clone, PartialEq, Deserialize)]
pub struct SocialData {
    pub presence: PresenceTuning,
    pub friends: FriendLimits,
    pub invites: InviteTuning,
    pub toasts: ToastTuning,
    pub join: JoinTuning,
    pub history: HistoryTuning,
    #[serde(default)]
    pub account: AccountTuning,
}

/// Newest sign-in wins (ACCOUNTS.md 4.3): how often the running game reads and rewrites the beacon.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
pub struct AccountTuning {
    pub beacon_poll_s: f32,
    pub beacon_republish_s: f32,
    pub beacon_timeout_s: f32,
}

impl Default for AccountTuning {
    fn default() -> Self {
        AccountTuning { beacon_poll_s: 60.0, beacon_republish_s: 1800.0, beacon_timeout_s: 8.0 }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
pub struct PresenceTuning {
    pub online_poll_s: f32,
    pub offline_poll_min_s: f32,
    pub offline_poll_max_s: f32,
    pub backoff: f32,
    pub jitter: f32,
    pub panel_poll_s: f32,
    pub request_timeout_s: f32,
}

#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
pub struct FriendLimits {
    pub max_friends: usize,
    pub max_incoming: usize,
    pub max_outgoing: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
pub struct InviteTuning {
    pub ttl_s: f32,
    pub cooldown_s: f32,
}

#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
pub struct ToastTuning {
    pub show_s: f32,
    pub max_shown: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
pub struct JoinTuning {
    pub retry_s: f32,
    pub tries: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
pub struct HistoryTuning {
    pub max_records: usize,
    pub page_size: usize,
}

const EMBEDDED: &str = include_str!("../../../../assets/data/social.ron");

impl SocialData {
    /// The copy compiled into the binary.
    pub fn embedded() -> &'static SocialData {
        static DATA: OnceLock<SocialData> = OnceLock::new();
        DATA.get_or_init(|| ron::from_str(EMBEDDED).expect("game/assets/data/social.ron is valid"))
    }

    /// From the data folder (so it can be tuned without a rebuild), else the built-in copy.
    pub fn load() -> SocialData {
        let path = crate::config::assets_root().join("data").join("social.ron");
        match std::fs::read_to_string(&path).map(|text| ron::from_str(&text)) {
            Ok(Ok(d)) => d,
            Ok(Err(e)) => {
                error!("{} is invalid ({e}); using the built-in copy", path.display());
                Self::embedded().clone()
            }
            Err(_) => Self::embedded().clone(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_social_numbers_are_sane() {
        let d = SocialData::embedded();
        let p = d.presence;
        assert!(p.online_poll_s >= 5.0, "never hammer a friend's game");
        assert!(p.offline_poll_min_s <= p.offline_poll_max_s && p.backoff > 1.0);
        assert!((0.0..0.5).contains(&p.jitter));
        assert!(p.request_timeout_s < p.online_poll_s, "an answer comes (or times out) before the next ask");
        assert_eq!(d.history.max_records, 200, "the last 200 matches (user, 2026-10-11)");
        assert!(d.history.page_size > 0 && d.toasts.max_shown > 0 && d.join.tries > 0);
        assert!(d.friends.max_friends >= 10 && d.friends.max_incoming > 0);
        let a = d.account;
        assert!(a.beacon_poll_s >= 30.0, "the n0 relay is shared: at most a read a minute or so");
        assert!(a.beacon_republish_s >= 10.0 * a.beacon_poll_s);
        assert!(a.beacon_timeout_s < a.beacon_poll_s);
    }
}
