//! Presence: when to ask each friend's game how they are ([`PollSchedule`]: often while they answer, backing off
//! while they do not), and what we tell friends about ourselves ([`activity`], [`join_offer`]).

use super::data::PresenceTuning;
use super::identity::PeerKey;
use super::wire::{Activity, JoinOffer, Room};
use crate::net::{JoinAccess, Role, Session};
use std::collections::HashMap;
use vetf_net::{MatchMode, MatchPhase, MatchState};

#[derive(Debug, Clone, Copy, PartialEq)]
struct Slot {
    next_at: f64,
    /// The wait after the last unanswered ask (0 while they answer).
    backoff_s: f32,
    in_flight: bool,
    online: bool,
}

/// When to ask whom: a friend who answers is asked every `online_poll_s`; one who does not, after
/// `offline_poll_min_s`, then `backoff` times longer each time up to `offline_poll_max_s`. Every wait gets a
/// little jitter so friends' games never ask each other in lockstep.
#[derive(Debug, Clone, Default)]
pub struct PollSchedule {
    slots: HashMap<PeerKey, Slot>,
}

impl PollSchedule {
    /// Follow the list of keys to ask about: new ones are due now, gone ones are dropped.
    pub fn sync(&mut self, keys: impl IntoIterator<Item = PeerKey>, now: f64) {
        let keys: Vec<PeerKey> = keys.into_iter().collect();
        self.slots.retain(|k, _| keys.contains(k));
        for k in keys {
            self.slots.entry(k).or_insert(Slot { next_at: now, backoff_s: 0.0, in_flight: false, online: false });
        }
    }

    /// The keys to ask now (each is in flight until [`PollSchedule::answered`]).
    pub fn due(&mut self, now: f64) -> Vec<PeerKey> {
        let mut due: Vec<PeerKey> =
            self.slots.iter().filter(|(_, s)| !s.in_flight && s.next_at <= now).map(|(k, _)| *k).collect();
        due.sort();
        for k in &due {
            if let Some(s) = self.slots.get_mut(k) {
                s.in_flight = true;
            }
        }
        due
    }

    /// Their game answered (`online`) or not. `roll` in 0..1 picks the jitter.
    pub fn answered(&mut self, key: PeerKey, online: bool, now: f64, t: &PresenceTuning, roll: f32) {
        let Some(s) = self.slots.get_mut(&key) else { return };
        s.in_flight = false;
        s.online = online;
        let wait = if online {
            s.backoff_s = 0.0;
            t.online_poll_s
        } else {
            s.backoff_s = if s.backoff_s <= 0.0 {
                t.offline_poll_min_s
            } else {
                (s.backoff_s * t.backoff).min(t.offline_poll_max_s)
            };
            s.backoff_s
        };
        let jitter = 1.0 + t.jitter * (roll.clamp(0.0, 1.0) * 2.0 - 1.0);
        s.next_at = now + (wait * jitter) as f64;
    }

    /// Ask `key` soon (they just talked to us while we thought them offline, or the Friends panel opened), but
    /// never sooner than `min_gap_s` after the last ask was scheduled.
    pub fn poke(&mut self, key: PeerKey, now: f64) {
        if let Some(s) = self.slots.get_mut(&key)
            && !s.in_flight
        {
            s.next_at = s.next_at.min(now);
        }
    }

    /// Everyone who has not been asked within `min_gap_s` is asked now (the Friends panel opened).
    pub fn poke_all(&mut self, now: f64, t: &PresenceTuning) {
        for s in self.slots.values_mut() {
            let last_ask = s.next_at - if s.online { t.online_poll_s } else { s.backoff_s } as f64;
            if !s.in_flight && now - last_ask >= t.panel_poll_s as f64 {
                s.next_at = s.next_at.min(now);
            }
        }
    }

    /// We think they are online (they answered last time).
    pub fn online(&self, key: PeerKey) -> bool {
        self.slots.get(&key).is_some_and(|s| s.online)
    }

    /// When `key` is next asked.
    #[cfg(test)]
    pub fn next_at(&self, key: PeerKey) -> Option<f64> {
        self.slots.get(&key).map(|s| s.next_at)
    }
}

/// A deterministic 0..1 roll for the jitter (no RNG needed): from the key and the time.
pub fn roll(key: PeerKey, now: f64) -> f32 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325 ^ now.to_bits();
    for b in key.0 {
        h = (h ^ b as u64).wrapping_mul(0x0000_0100_0000_01b3);
    }
    (h >> 40) as f32 / (1u64 << 24) as f32
}

/// The mode's word on the wire: "tdm", "ffa", "range", "br", "frontline", "campaign".
pub fn mode_word(mode: MatchMode) -> &'static str {
    match mode {
        MatchMode::Tdm => "tdm",
        MatchMode::Ffa => "ffa",
        MatchMode::Range => "range",
        MatchMode::Br => "br",
        MatchMode::Frontline => "frontline",
        MatchMode::Campaign => "campaign",
    }
}

/// A mode word as friends read it.
pub fn mode_title(word: &str) -> &'static str {
    match word {
        "tdm" => "Team deathmatch",
        "ffa" => "Free-for-all",
        "range" => "Gun range",
        "br" => "Battle royale",
        "frontline" => "Frontline",
        "campaign" => "Campaign",
        _ => "A game",
    }
}

/// How a friend gets into the game we are in: the host's invite (friends only: through the gate) or LAN
/// address, or whatever we joined with as a client (the host's own WHO CAN JOIN still decides at its door).
pub fn join_offer(session: &Session, players: u32, max: u32) -> JoinOffer {
    match session.role {
        Role::Offline => JoinOffer::NotInGame,
        Role::Host if session.alone() => JoinOffer::NotInGame,
        _ if max > 0 && players >= max => JoinOffer::Full,
        Role::Host => {
            let invite = session.join_code.clone().filter(|c| crate::iroh_transport::parse_invite(c).is_some());
            match (session.access, invite) {
                (JoinAccess::FriendsOnly, Some(address)) => JoinOffer::FriendsOnly { address },
                (JoinAccess::JoinCode, Some(address)) => JoinOffer::Open { address },
                // The invite is on its way; or it failed, and friends on our network can still use the LAN address.
                (access, None) if access.internet() => match (&session.internet_error, session.lan_addr) {
                    (Some(_), Some(lan)) => JoinOffer::Open { address: lan.to_string() },
                    _ => JoinOffer::NotReady,
                },
                (_, _) => match session.lan_addr {
                    Some(lan) => JoinOffer::Open { address: lan.to_string() },
                    None => JoinOffer::NotReady,
                },
            }
        }
        Role::Client => match &session.join_code {
            Some(address) => JoinOffer::Open { address: address.clone() },
            None => JoinOffer::NotReady,
        },
    }
}

/// What friends see us doing: the menu, or a game's lobby or match (mode, map, players / seats).
pub fn activity(session: &Session, m: Option<&MatchState>, players: u32, offer: &JoinOffer) -> Activity {
    let Some(m) = m.filter(|_| session.role != Role::Offline) else { return Activity::Menu };
    let room = Room {
        mode: mode_word(m.mode).into(),
        map: m.map.clone(),
        players,
        max: m.max_players,
        joinable: matches!(offer, JoinOffer::Open { .. } | JoinOffer::FriendsOnly { .. } | JoinOffer::NotReady),
    };
    match m.phase {
        MatchPhase::Lobby => Activity::Lobby { room },
        _ => Activity::Match { room },
    }
}

/// The status line under a friend's name: "In lobby · Team deathmatch · Showhome · 3/10".
pub fn activity_line(a: &Activity) -> String {
    let place = |r: &Room| {
        format!("{} · {} · {}/{}", mode_title(&r.mode), crate::showhome_v3::map_title(&r.map), r.players, r.max)
    };
    match a {
        Activity::Menu => "Online · in the menu".into(),
        Activity::Lobby { room } => format!("In lobby · {}", place(room)),
        Activity::Match { room } if room.mode == "range" => {
            format!("In the gun range · {}/{}", room.players, room.max)
        }
        Activity::Match { room } => format!("In a match · {}", place(room)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::social::data::SocialData;

    fn k(n: u8) -> PeerKey {
        PeerKey([n; 32])
    }

    /// Friends who answer are asked every `online_poll_s`; silent ones back off to `offline_poll_max_s`.
    #[test]
    fn polling_backs_off_from_silent_friends() {
        let t = SocialData::embedded().presence;
        let mut s = PollSchedule::default();
        s.sync([k(1), k(2)], 0.0);
        assert_eq!(s.due(0.0), vec![k(1), k(2)], "new friends are asked at once");
        assert!(s.due(0.0).is_empty(), "not again while the ask is in flight");
        s.answered(k(1), true, 0.0, &t, 0.5);
        assert_eq!(s.next_at(k(1)), Some(t.online_poll_s as f64), "no jitter at the middle roll");
        let mut now = 0.0;
        let mut waits = vec![];
        s.answered(k(2), false, now, &t, 0.5);
        for _ in 0..10 {
            let next = s.next_at(k(2)).unwrap();
            waits.push(next - now);
            now = next;
            assert!(s.due(now).contains(&k(2)), "asked again when its wait is over");
            s.answered(k(2), false, now, &t, 0.5);
        }
        assert_eq!(waits[0], t.offline_poll_min_s as f64);
        assert_eq!(waits[1], (t.offline_poll_min_s * t.backoff) as f64);
        assert!(waits.windows(2).all(|w| w[1] >= w[0]), "never faster while they stay silent: {waits:?}");
        assert_eq!(*waits.last().unwrap(), t.offline_poll_max_s as f64, "capped");
        // Back online: the normal pace again.
        s.answered(k(2), true, now, &t, 0.5);
        assert_eq!(s.next_at(k(2)), Some(now + t.online_poll_s as f64));
        // Jitter stays within its share.
        s.answered(k(2), true, now, &t, 0.0);
        assert_eq!(s.next_at(k(2)), Some(now + (t.online_poll_s * (1.0 - t.jitter)) as f64));
        s.answered(k(2), true, now, &t, 1.0);
        assert_eq!(s.next_at(k(2)), Some(now + (t.online_poll_s * (1.0 + t.jitter)) as f64));
    }

    #[test]
    fn pokes_and_list_changes() {
        let t = SocialData::embedded().presence;
        let mut s = PollSchedule::default();
        s.sync([k(1)], 0.0);
        s.due(0.0);
        s.answered(k(1), false, 0.0, &t, 0.5);
        s.poke(k(1), 3.0);
        assert_eq!(s.due(3.0), vec![k(1)], "they talked to us: asked now");
        s.answered(k(1), true, 3.0, &t, 0.5);
        s.poke_all(4.0, &t);
        assert!(s.due(4.0).is_empty(), "asked a second ago: the panel does not ask again");
        s.poke_all(3.0 + t.panel_poll_s as f64, &t);
        assert_eq!(s.due(3.0 + t.panel_poll_s as f64), vec![k(1)]);
        s.sync([k(2)], 20.0);
        assert_eq!(s.due(20.0), vec![k(2)], "removed friends are never asked again");
        assert!((0.0..=1.0).contains(&roll(k(3), 12.5)));
        assert_ne!(roll(k(3), 12.5), roll(k(4), 12.5));
    }

    fn session(role: Role, access: JoinAccess, code: Option<&str>) -> Session {
        let mut s = Session::default();
        s.role = role;
        s.access = access;
        s.join_code = code.map(str::to_string);
        s.lan_addr = Some("192.168.1.9:47820".parse().unwrap());
        s
    }

    #[test]
    fn friends_are_offered_the_way_the_host_allows() {
        let invite = crate::iroh_transport::invite(iroh::SecretKey::from_bytes(&[4; 32]).public());
        assert_eq!(join_offer(&Session::default(), 0, 0), JoinOffer::NotInGame);
        let host = session(Role::Host, JoinAccess::JoinCode, Some(&invite));
        assert_eq!(join_offer(&host, 3, 10), JoinOffer::Open { address: invite.clone() });
        assert_eq!(join_offer(&host, 10, 10), JoinOffer::Full);
        let friends = session(Role::Host, JoinAccess::FriendsOnly, Some(&invite));
        assert_eq!(join_offer(&friends, 3, 10), JoinOffer::FriendsOnly { address: invite.clone() });
        assert_eq!(join_offer(&session(Role::Host, JoinAccess::FriendsOnly, None), 3, 10), JoinOffer::NotReady);
        let mut down = session(Role::Host, JoinAccess::JoinCode, None);
        down.internet_error = Some("no internet".into());
        assert_eq!(join_offer(&down, 1, 10), JoinOffer::Open { address: "192.168.1.9:47820".into() });
        let lan = session(Role::Host, JoinAccess::LanOnly, Some("192.168.1.9:47820"));
        assert_eq!(join_offer(&lan, 1, 10), JoinOffer::Open { address: "192.168.1.9:47820".into() });
        let client = session(Role::Client, JoinAccess::JoinCode, Some(&invite));
        assert_eq!(join_offer(&client, 1, 10), JoinOffer::Open { address: invite }, "what we joined with");
    }

    #[test]
    fn status_lines_read_like_the_menus() {
        let room = Room { mode: "tdm".into(), map: "showhome".into(), players: 3, max: 10, joinable: true };
        assert_eq!(activity_line(&Activity::Menu), "Online · in the menu");
        let lobby = activity_line(&Activity::Lobby { room: room.clone() });
        assert!(lobby.starts_with("In lobby · Team deathmatch · ") && lobby.ends_with(" · 3/10"), "{lobby}");
        let range = Room { mode: "range".into(), ..room };
        assert_eq!(activity_line(&Activity::Match { room: range }), "In the gun range · 3/10");
        assert_eq!(mode_word(MatchMode::Ffa), "ffa");
    }
}
