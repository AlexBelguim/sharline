//! Match history (`history.ron` in the config folder, newest first, at most `social.ron` `max_records`). Every
//! player's game writes its own record when a team deathmatch or free-for-all ends, from the final scoreboard it
//! already has: mode, map, when, how long, the result, your kills, deaths and assists, and the other players (names
//! and profile keys, so they can be added as friends). Damage is not tracked by the match yet (`damage: None`).

use super::identity::PeerKey;
use bevy::prelude::*;
use serde::{Deserialize, Serialize};
use vetf_net::{MatchMode, MatchPhase, MatchState};
use vetf_sim::level::Team;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum MatchResult {
    Victory,
    Defeat,
    Draw,
    /// Free-for-all: your place (1 = the winner) among `of` players.
    Placed {
        place: u32,
        of: u32,
    },
}

impl MatchResult {
    pub fn label(&self) -> String {
        match self {
            MatchResult::Victory => "VICTORY".into(),
            MatchResult::Defeat => "DEFEAT".into(),
            MatchResult::Draw => "DRAW".into(),
            MatchResult::Placed { place: 1, .. } => "1ST · WINNER".into(),
            MatchResult::Placed { place, of } => format!("{} OF {of}", ordinal(*place)),
        }
    }

    pub fn good(&self) -> bool {
        matches!(self, MatchResult::Victory | MatchResult::Placed { place: 1, .. })
    }
}

fn ordinal(n: u32) -> String {
    let suffix = match (n % 10, n % 100) {
        (1, 11) | (2, 12) | (3, 13) => "TH",
        (1, _) => "ST",
        (2, _) => "ND",
        (3, _) => "RD",
        _ => "TH",
    };
    format!("{n}{suffix}")
}

/// One player on the final scoreboard.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PlayerLine {
    pub name: String,
    /// Their profile key (None for test bots, and for players of builds without one).
    #[serde(default)]
    pub key: Option<PeerKey>,
    #[serde(default)]
    pub team: Option<Team>,
    pub kills: u16,
    pub deaths: u16,
    pub assists: u16,
    /// Damage dealt, once the match tracks it.
    #[serde(default)]
    pub damage: Option<u32>,
    #[serde(default)]
    pub bot: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MatchRecord {
    /// When the match ended (Unix seconds).
    pub ended_at: u64,
    pub mode: MatchMode,
    pub map: String,
    #[serde(default)]
    pub lobby: String,
    /// How long the match ran (its clock: the time limit minus what was left).
    pub duration_s: u32,
    pub result: MatchResult,
    /// You hosted it.
    #[serde(default)]
    pub hosted: bool,
    /// Team deathmatch: your team's score, then theirs.
    #[serde(default)]
    pub score: Option<(u32, u32)>,
    pub me: PlayerLine,
    /// Everyone else, the scoreboard's order (the winner, then most kills).
    pub players: Vec<PlayerLine>,
}

impl MatchRecord {
    /// Players you were with, who can be added (they have a key; not bots).
    pub fn addable(&self) -> impl Iterator<Item = &PlayerLine> {
        self.players.iter().filter(|p| !p.bot && p.key.is_some())
    }
}

#[derive(Resource, Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct MatchHistory {
    pub records: Vec<MatchRecord>,
}

impl MatchHistory {
    pub const FILE: &'static str = "history.ron";

    /// Put `record` first and keep the newest `max`.
    pub fn record(&mut self, record: MatchRecord, max: usize) {
        self.records.insert(0, record);
        self.records.truncate(max);
    }

    pub fn load_from(dir: &std::path::Path, max: usize) -> MatchHistory {
        let mut h: MatchHistory = super::load_ron(dir, Self::FILE).unwrap_or_default();
        h.records.truncate(max);
        h
    }

    pub fn save_to(&self, dir: &std::path::Path) -> Result<(), String> {
        super::save_ron(dir, Self::FILE, self)
    }

    /// A player asked to be forgotten (ACCOUNTS.md 6.1): their name and ID go from every record; the scoreboard rows
    /// stay, as "FORGOTTEN".
    pub fn forget(&mut self, key: PeerKey) -> bool {
        let mut changed = false;
        for line in self.records.iter_mut().flat_map(|r| r.players.iter_mut()).filter(|l| l.key == Some(key)) {
            line.key = None;
            line.name = super::book::FORGOTTEN.into();
            changed = true;
        }
        changed
    }
}

/// A player as the final scoreboard has them.
#[derive(Debug, Clone, PartialEq)]
pub struct Seen {
    pub id: u64,
    pub me: bool,
    pub line: PlayerLine,
}

/// The record of `m` (which has just ended) as this player saw it; None for the gun range, a match that has not
/// ended, or without our own player.
pub fn build_record(m: &MatchState, seen: &[Seen], hosted: bool, ended_at: u64) -> Option<MatchRecord> {
    let MatchPhase::Ended { winner, player } = m.phase else { return None };
    if !m.mode.is_deathmatch() {
        return None;
    }
    let me = seen.iter().find(|s| s.me)?;
    let mut others: Vec<&Seen> = seen.iter().filter(|s| !s.me).collect();
    // The scoreboard's order: the free-for-all winner first, then most kills, fewest deaths, then the name.
    let rank = |a: &&Seen, b: &&Seen| {
        (Some(a.id) != player)
            .cmp(&(Some(b.id) != player))
            .then(b.line.kills.cmp(&a.line.kills))
            .then(a.line.deaths.cmp(&b.line.deaths))
            .then_with(|| a.line.name.cmp(&b.line.name))
    };
    others.sort_by(rank);
    let (result, score) = if m.has_teams() {
        let mine = me.line.team;
        let result = match winner {
            None => MatchResult::Draw,
            Some(w) if Some(w) == mine => MatchResult::Victory,
            Some(_) => MatchResult::Defeat,
        };
        let score = match mine {
            Some(Team::B) => (m.score_b, m.score_a),
            _ => (m.score_a, m.score_b),
        };
        (result, Some(score))
    } else {
        let mut all: Vec<&Seen> = seen.iter().collect();
        all.sort_by(rank);
        let place = all.iter().position(|s| s.me).map_or(all.len(), |i| i + 1) as u32;
        (MatchResult::Placed { place, of: all.len() as u32 }, None)
    };
    Some(MatchRecord {
        ended_at,
        mode: m.mode,
        map: m.map.clone(),
        lobby: m.lobby_name.clone(),
        duration_s: (m.settings.time_limit_s - m.time_left_s.max(0.0)).max(0.0).round() as u32,
        result,
        hosted,
        score,
        me: me.line.clone(),
        players: others.into_iter().map(|s| s.line.clone()).collect(),
    })
}

/// "2 h ago", "3 days ago", or the date for older matches (UTC).
pub fn when_text(ended_at: u64, now: u64) -> String {
    let ago = now.saturating_sub(ended_at);
    match ago {
        0..60 => "Just now".into(),
        60..3600 => format!("{} min ago", ago / 60),
        3600..86_400 => format!("{} h ago", ago / 3600),
        86_400..604_800 => match ago / 86_400 {
            1 => "Yesterday".into(),
            d => format!("{d} days ago"),
        },
        _ => date_text(ended_at),
    }
}

/// "2026-10-11 21:04 UTC".
pub fn date_text(unix: u64) -> String {
    let days = (unix / 86_400) as i64;
    let secs = unix % 86_400;
    // Howard Hinnant's civil-from-days.
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = yoe + era * 400 + i64::from(m <= 2);
    format!("{y:04}-{m:02}-{d:02} {:02}:{:02} UTC", secs / 3600, secs % 3600 / 60)
}

/// "12:34" (minutes and seconds).
pub fn duration_text(s: u32) -> String {
    format!("{}:{:02}", s / 60, s % 60)
}

#[cfg(test)]
mod tests {
    use super::*;
    use vetf_sim::GameData;

    fn line(name: &str, team: Option<Team>, kills: u16, deaths: u16, key: Option<u8>) -> PlayerLine {
        PlayerLine {
            name: name.into(),
            key: key.map(|k| PeerKey([k; 32])),
            team,
            kills,
            deaths,
            assists: 1,
            damage: None,
            bot: key.is_none(),
        }
    }

    fn seen(id: u64, me: bool, line: PlayerLine) -> Seen {
        Seen { id, me, line }
    }

    fn ended(mode: MatchMode, winner: Option<Team>, player: Option<u64>) -> MatchState {
        let d = GameData::embedded();
        let rules = d.rules.deathmatch(mode);
        MatchState {
            mode,
            map: "showhome".into(),
            score_a: 50,
            score_b: 41,
            score_limit: 50,
            time_left_s: rules.time_limit_s - 431.4,
            phase: MatchPhase::Ended { winner, player },
            lobby_name: "ASH'S GAME".into(),
            max_players: 10,
            rules: d.rules.rulesets.get(mode),
            mag_check: Default::default(),
            tick_hz: 120,
            snapshot_hz: 60,
            settings: rules.settings(),
        }
    }

    #[test]
    fn a_team_match_is_recorded_from_the_final_scoreboard() {
        let m = ended(MatchMode::Tdm, Some(Team::B), None);
        let players = [
            seen(0, false, line("ASH", Some(Team::A), 12, 9, Some(1))),
            seen(5, true, line("WREN", Some(Team::B), 15, 7, Some(2))),
            seen(6, false, line("BOT 1", Some(Team::B), 3, 11, None)),
            seen(7, false, line("LARK", Some(Team::A), 20, 4, Some(3))),
        ];
        let r = build_record(&m, &players, false, 1_000).unwrap();
        assert_eq!(r.result, MatchResult::Victory, "team B won and we are on B");
        assert_eq!(r.score, Some((41, 50)), "our score first");
        assert_eq!((r.me.name.as_str(), r.me.kills, r.me.deaths, r.me.assists), ("WREN", 15, 7, 1));
        assert_eq!(r.duration_s, 431, "the clock's time, not the time we were there");
        assert_eq!(r.players.iter().map(|p| p.name.as_str()).collect::<Vec<_>>(), ["LARK", "ASH", "BOT 1"]);
        assert_eq!(
            r.addable().map(|p| p.key.unwrap()).collect::<Vec<_>>(),
            vec![PeerKey([3; 32]), PeerKey([1; 32])],
            "no bots"
        );
        assert_eq!(r.me.damage, None, "not tracked yet");
        let lost = build_record(&ended(MatchMode::Tdm, Some(Team::A), None), &players, true, 1).unwrap();
        assert_eq!((lost.result, lost.hosted), (MatchResult::Defeat, true));
        assert_eq!(
            build_record(&ended(MatchMode::Tdm, None, None), &players, false, 1).unwrap().result,
            MatchResult::Draw
        );
    }

    #[test]
    fn a_free_for_all_records_the_place() {
        let players = [
            seen(1, false, line("ASH", None, 12, 9, Some(1))),
            seen(2, true, line("WREN", None, 15, 7, Some(2))),
            seen(3, false, line("LARK", None, 15, 3, Some(3))),
        ];
        let r = build_record(&ended(MatchMode::Ffa, None, Some(3)), &players, false, 1).unwrap();
        assert_eq!(r.result, MatchResult::Placed { place: 2, of: 3 });
        assert_eq!(r.result.label(), "2ND OF 3");
        assert_eq!(r.score, None);
        // The winner the host named comes first even on a tie (its kill came first).
        let r = build_record(&ended(MatchMode::Ffa, None, Some(2)), &players, false, 1).unwrap();
        assert_eq!(r.result, MatchResult::Placed { place: 1, of: 3 });
        assert!(r.result.good() && r.result.label().contains("WINNER"));
    }

    #[test]
    fn only_finished_deathmatches_are_recorded() {
        let players = [seen(1, true, line("WREN", None, 1, 1, Some(2)))];
        let mut live = ended(MatchMode::Tdm, None, None);
        live.phase = MatchPhase::Live;
        assert_eq!(build_record(&live, &players, false, 1), None, "not over");
        let mut range = ended(MatchMode::Range, None, None);
        range.mode = MatchMode::Range;
        assert_eq!(build_record(&range, &players, false, 1), None, "the gun range has no matches");
        let others = [seen(1, false, line("ASH", None, 1, 1, Some(1)))];
        assert_eq!(build_record(&ended(MatchMode::Tdm, None, None), &others, false, 1), None, "without our player");
    }

    /// History keeps the newest 200, saves and loads.
    #[test]
    fn history_keeps_the_newest_and_round_trips() {
        let max = crate::social::data::SocialData::embedded().history.max_records;
        assert_eq!(max, 200);
        let players = [
            seen(1, true, line("WREN", Some(Team::A), 1, 1, Some(2))),
            seen(2, false, line("ASH", Some(Team::B), 2, 2, Some(1))),
        ];
        let base = build_record(&ended(MatchMode::Tdm, Some(Team::A), None), &players, false, 0).unwrap();
        let mut h = MatchHistory::default();
        for i in 0..(max as u64 + 25) {
            h.record(MatchRecord { ended_at: i, ..base.clone() }, max);
        }
        assert_eq!(h.records.len(), max, "the oldest go first");
        assert_eq!(h.records[0].ended_at, max as u64 + 24, "newest first");
        assert_eq!(h.records.last().unwrap().ended_at, 25);
        let dir = std::env::temp_dir().join(format!("vetf_history_{}", std::process::id()));
        h.save_to(&dir).unwrap();
        assert_eq!(MatchHistory::load_from(&dir, max), h);
        assert_eq!(MatchHistory::load_from(&dir, 10).records.len(), 10, "a smaller limit trims on load");
        std::fs::write(dir.join(MatchHistory::FILE), "not ron").unwrap();
        assert_eq!(MatchHistory::load_from(&dir, max), MatchHistory::default(), "a broken file: an empty history");
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// A player who asked to be forgotten leaves no name or ID in the history; the row (and the score) stays.
    #[test]
    fn a_forgotten_player_is_scrubbed_from_every_record() {
        let m = ended(MatchMode::Tdm, Some(Team::B), None);
        let players = [
            seen(0, false, line("ASH", Some(Team::A), 12, 9, Some(1))),
            seen(5, true, line("WREN", Some(Team::B), 15, 7, Some(2))),
            seen(7, false, line("LARK", Some(Team::A), 20, 4, Some(3))),
        ];
        let mut h = MatchHistory::default();
        h.record(build_record(&m, &players, false, 1).unwrap(), 10);
        h.record(build_record(&m, &players, false, 2).unwrap(), 10);
        assert!(h.forget(PeerKey([1; 32])));
        for r in &h.records {
            assert!(r.players.iter().all(|p| p.key != Some(PeerKey([1; 32])) && p.name != "ASH"));
            assert_eq!(r.players.iter().filter(|p| p.name == "FORGOTTEN").count(), 1);
            assert!(r.players.iter().any(|p| p.name == "LARK"), "others stay");
        }
        assert!(!h.forget(PeerKey([1; 32])), "nothing left the second time");
        assert!(!h.forget(PeerKey([9; 32])));
    }

    #[test]
    fn dates_and_durations_read_well() {
        assert_eq!(date_text(0), "1970-01-01 00:00 UTC");
        assert_eq!(date_text(1_791_752_640), "2026-10-11 21:04 UTC");
        assert_eq!(when_text(100, 130), "Just now");
        assert_eq!(when_text(0, 7_200), "2 h ago");
        assert_eq!(when_text(0, 90_000), "Yesterday");
        assert_eq!(when_text(0, 3 * 86_400), "3 days ago");
        assert_eq!(when_text(0, 30 * 86_400), "1970-01-01 00:00 UTC");
        assert_eq!(duration_text(431), "7:11");
        assert_eq!(ordinal(11), "11TH");
        assert_eq!(ordinal(22), "22ND");
    }
}
