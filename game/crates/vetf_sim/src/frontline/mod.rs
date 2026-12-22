//! FRONTLINE (DIRECTION_LOG 50; `design/systems/FRONTLINE.md`): a tug of war over a chain of posts. Only one post is
//! live at a time, and it opens neutral. The team that captures it pushes the front one post toward the other team's
//! end; the front moves both ways. Take the enemy's last post and the match is won; otherwise a 15-minute clock and an
//! overtime decide it.
//!
//! The engine-free rules, shared by the host and the clients and tested here:
//! - [`FrontlineFile`]: `game/assets/data/frontline.ron`, every number of the mode and each map's posts, spawns and
//!   active areas;
//! - [`FrontState`] and [`FrontState::tick`]: the live post, its meter, the lock, the clock, overtime and the end;
//! - [`FrontMap::spawns`] and [`FrontMap::in_area`]: where each team spawns for the live post, and the active area.
//!
//! Post and area numbers are in the design frame (x east, y north, z up); the functions take and give the
//! simulation's Bevy frame (`(x, z, -y)`), as the players' positions are.

#[cfg(test)]
mod tests;

use crate::level::Team;
use glam::{Vec2, Vec3};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::Path;

/// The meter's full scale: +100 is team A's, -100 team B's.
pub const METER_FULL: f32 = 100.0;

/// `frontline.ron`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FrontlineFile {
    /// The longest overtime after the match clock (the clock itself is `rules.ron` `frontline.time_limit_s`, which
    /// the host's TIME LIMIT changes).
    pub overtime_max_s: f32,
    pub capture: CaptureRules,
    pub rewards: Rewards,
    pub catch_up: CatchUp,
    pub active_area: AreaRules,
    pub maps: BTreeMap<String, FrontMap>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CaptureRules {
    /// One player takes the meter from 0 to full in this long (s).
    pub full_s: f32,
    /// Speed-ups for 1, 2 and 3+ players in the zone.
    pub rate_by_players: [f32; 3],
    /// The meter falls back toward 0 this long after the zone empties, this many points a second.
    pub decay_delay_s: f32,
    pub decay_per_s: f32,
    /// The zone's height above the post's floor (m).
    pub zone_height_m: f32,
    /// A new live post cannot be captured for this long (s).
    pub lock_s: f32,
}

impl CaptureRules {
    /// Meter points a second for `n` players of one team alone in the zone.
    pub fn rate(&self, n: usize) -> f32 {
        if n == 0 {
            return 0.0;
        }
        METER_FULL / self.full_s * self.rate_by_players[n.min(3) - 1]
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Rewards {
    pub capture_full_shield: bool,
    pub capture_refill_mags: u8,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct CatchUp {
    pub gear_points_per_post: u32,
    pub max_gear_points: u32,
}

/// The link weakening outside the active area.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct AreaRules {
    /// Seconds of warning before it hurts.
    pub warn_s: f32,
    pub damage_per_s: f32,
    /// The damage is dealt in pulses this far apart.
    pub tick_s: f32,
}

/// One post of the chain.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Post {
    pub id: String,
    /// The name the HUD shows ("THE GATE").
    pub name: String,
    /// Its middle on its floor (design frame).
    pub at: (f32, f32, f32),
    pub radius: f32,
}

impl Post {
    /// The middle of its floor, in the Bevy frame.
    pub fn centre(&self) -> Vec3 {
        let (x, y, z) = self.at;
        Vec3::new(x, z, -y)
    }

    /// Whether feet at `p` (Bevy frame) stand in its zone: within its radius, from just under its floor up to
    /// `height` above it.
    pub fn contains(&self, p: Vec3, height: f32) -> bool {
        let c = self.centre();
        let flat = Vec2::new(p.x - c.x, p.z - c.z).length();
        flat <= self.radius && p.y >= c.y - 0.5 && p.y <= c.y + height
    }
}

/// A spawn area: a design-frame rect and its floor's height.
pub type SpawnRect = (f32, f32, f32, f32, f32);
/// An active-area rect (design frame).
pub type AreaRect = (f32, f32, f32, f32);

/// Where each team spawns while one post is live, and the active area then.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Front {
    pub a: Vec<SpawnRect>,
    pub b: Vec<SpawnRect>,
    pub area: Vec<AreaRect>,
}

/// One map's chain: its posts from team A's end to team B's, the post that opens the match, and a [`Front`] per post.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FrontMap {
    pub start: usize,
    pub posts: Vec<Post>,
    pub fronts: Vec<Front>,
}

/// Spawn points per team for each front.
pub const SPAWNS_PER_TEAM: usize = 8;

impl FrontMap {
    /// The index of team `t`'s last post (its end of the chain).
    pub fn last_post(&self, t: Team) -> usize {
        match t {
            Team::A => 0,
            Team::B | Team::C => self.posts.len() - 1,
        }
    }

    /// Team `t`'s spawn points while post `live` is live (Bevy frame), each facing the live post (simulation yaw).
    /// [`SPAWNS_PER_TEAM`] of them, shared out over the team's rects: a row along each rect's long side.
    pub fn spawns(&self, t: Team, live: usize) -> Vec<(Vec3, f32)> {
        let Some(front) = self.fronts.get(live) else { return vec![] };
        let rects = match t {
            Team::A => &front.a,
            Team::B | Team::C => &front.b,
        };
        if rects.is_empty() {
            return vec![];
        }
        let target = self.posts[live].at;
        let per = SPAWNS_PER_TEAM.div_ceil(rects.len());
        let mut out = Vec::with_capacity(SPAWNS_PER_TEAM);
        for &(x0, y0, x1, y1, z) in rects {
            for k in 0..per {
                if out.len() == SPAWNS_PER_TEAM {
                    break;
                }
                let f = (k as f32 + 0.5) / per as f32;
                let (x, y) = if x1 - x0 >= y1 - y0 {
                    (x0 + (x1 - x0) * f, (y0 + y1) / 2.0)
                } else {
                    ((x0 + x1) / 2.0, y0 + (y1 - y0) * f)
                };
                let yaw = (target.1 - y).atan2(target.0 - x) - std::f32::consts::FRAC_PI_2;
                out.push((Vec3::new(x, z, -y), yaw));
            }
        }
        out
    }

    /// Whether `p` (Bevy frame) is inside the active area while post `live` is live.
    pub fn in_area(&self, p: Vec3, live: usize) -> bool {
        let (x, y) = (p.x, -p.z);
        self.fronts
            .get(live)
            .is_some_and(|f| f.area.iter().any(|&(x0, y0, x1, y1)| x >= x0 && x <= x1 && y >= y0 && y <= y1))
    }
}

/// How a FRONTLINE match ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum FrontEnd {
    Won(Team),
    Draw,
}

/// Who stood in the live zone on the last tick, for the HUD.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct ZoneCount {
    pub a: u8,
    pub b: u8,
}

/// A capture, for the banners and the kill feed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Capture {
    pub post: u8,
    pub team: Team,
}

/// The tug of war's state: what the host decides each tick and sends to everyone.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct FrontState {
    /// The live post's index (0 is team A's end).
    pub live: u8,
    /// -100 (team B) to +100 (team A).
    pub meter: f32,
    /// Seconds until the live post can be captured.
    pub lock_s: f32,
    /// Seconds left on the match clock.
    pub clock_s: f32,
    /// Overtime runs, with this long left.
    pub overtime: Option<f32>,
    /// Seconds since the zone last held a player.
    pub empty_s: f32,
    pub zone: ZoneCount,
    /// How many captures so far, and the last one (a client sees a new capture when the count moves).
    pub captures: u16,
    pub last_capture: Option<Capture>,
    pub end: Option<FrontEnd>,
}

impl FrontState {
    /// A match about to start: the map's start post live, neutral and locked, `clock_s` on the clock.
    pub fn start(map: &FrontMap, f: &FrontlineFile, clock_s: f32) -> Self {
        FrontState {
            live: map.start as u8,
            meter: 0.0,
            lock_s: f.capture.lock_s,
            clock_s,
            overtime: None,
            empty_s: 0.0,
            zone: ZoneCount::default(),
            captures: 0,
            last_capture: None,
            end: None,
        }
    }

    pub fn live(&self) -> usize {
        self.live as usize
    }

    /// Who owns post `i`: those behind the front belong to the side they are on, the live post to nobody.
    pub fn owner(&self, i: usize) -> Option<Team> {
        match i.cmp(&self.live()) {
            std::cmp::Ordering::Less => Some(Team::A),
            std::cmp::Ordering::Greater => Some(Team::B),
            std::cmp::Ordering::Equal => None,
        }
    }

    /// Which way the meter leans (`None` at exactly 0).
    pub fn leaning(&self) -> Option<Team> {
        if self.meter > 0.0 {
            Some(Team::A)
        } else if self.meter < 0.0 {
            Some(Team::B)
        } else {
            None
        }
    }

    /// The team that has pushed the front onto the other side of the middle (`None` with the front at the middle).
    pub fn leader(&self, map: &FrontMap) -> Option<Team> {
        match self.live().cmp(&map.start) {
            std::cmp::Ordering::Greater => Some(Team::A),
            std::cmp::Ordering::Less => Some(Team::B),
            std::cmp::Ordering::Equal => None,
        }
    }

    /// The gear points of catch-up team `t` gets: per post the front stands behind the middle on its side.
    pub fn catch_up(&self, t: Team, map: &FrontMap, f: &FrontlineFile) -> u32 {
        let behind = match t {
            Team::A => map.start.saturating_sub(self.live()),
            Team::B | Team::C => self.live().saturating_sub(map.start),
        } as u32;
        (behind * f.catch_up.gear_points_per_post).min(f.catch_up.max_gear_points)
    }

    /// One tick of `dt` seconds. `players` are the living frames that count (spawn protection over): their team
    /// and feet (Bevy frame). Returns the capture this tick made, if any.
    pub fn tick(
        &mut self,
        map: &FrontMap,
        f: &FrontlineFile,
        dt: f32,
        players: impl IntoIterator<Item = (Team, Vec3)>,
    ) -> Option<Capture> {
        if self.end.is_some() {
            return None;
        }
        let post = &map.posts[self.live()];
        let mut zone = ZoneCount::default();
        for (t, p) in players {
            if post.contains(p, f.capture.zone_height_m) {
                match t {
                    Team::A => zone.a = zone.a.saturating_add(1),
                    Team::B | Team::C => zone.b = zone.b.saturating_add(1),
                }
            }
        }
        self.zone = zone;
        let mut captured = None;
        if self.lock_s > 0.0 {
            self.lock_s = (self.lock_s - dt).max(0.0);
            self.empty_s = 0.0;
        } else {
            match (zone.a, zone.b) {
                // contested: the meter freezes whatever the numbers
                (a, b) if a > 0 && b > 0 => self.empty_s = 0.0,
                (0, 0) => {
                    self.empty_s += dt;
                    if self.empty_s > f.capture.decay_delay_s {
                        let d = f.capture.decay_per_s * dt;
                        self.meter =
                            if self.meter > 0.0 { (self.meter - d).max(0.0) } else { (self.meter + d).min(0.0) };
                    }
                }
                (a, b) => {
                    self.empty_s = 0.0;
                    let (team, n) = if a > 0 { (Team::A, a) } else { (Team::B, b) };
                    let step = f.capture.rate(n as usize) * dt;
                    self.meter = match team {
                        Team::A => (self.meter + step).min(METER_FULL),
                        Team::B | Team::C => (self.meter - step).max(-METER_FULL),
                    };
                    if self.meter.abs() >= METER_FULL {
                        captured = Some(self.capture(map, f, team));
                    }
                }
            }
        }
        if self.end.is_none() {
            self.run_clock(map, f, dt, captured);
        }
        captured
    }

    fn capture(&mut self, map: &FrontMap, f: &FrontlineFile, team: Team) -> Capture {
        let c = Capture { post: self.live, team };
        self.captures = self.captures.wrapping_add(1);
        self.last_capture = Some(c);
        self.meter = 0.0;
        self.empty_s = 0.0;
        if self.live() == map.last_post(team.other()) {
            self.end = Some(FrontEnd::Won(team));
            return c;
        }
        self.live = match team {
            Team::A => self.live + 1,
            Team::B | Team::C => self.live - 1,
        };
        self.lock_s = f.capture.lock_s;
        c
    }

    /// The clock, overtime and the end on time.
    fn run_clock(&mut self, map: &FrontMap, f: &FrontlineFile, dt: f32, captured: Option<Capture>) {
        if let Some(left) = self.overtime {
            // in overtime the next capture wins
            if let Some(c) = captured {
                self.end = Some(FrontEnd::Won(c.team));
                return;
            }
            let left = left - dt;
            self.overtime = Some(left.max(0.0));
            if left <= 0.0 {
                self.end = Some(match self.leaning() {
                    Some(t) => FrontEnd::Won(t),
                    None => FrontEnd::Draw,
                });
                return;
            }
        } else {
            self.clock_s = (self.clock_s - dt).max(0.0);
            if self.clock_s > 0.0 {
                return;
            }
        }
        // time is up: a team ahead wins unless the other is pushing the meter its way
        if let Some(lead) = self.leader(map) {
            if self.leaning() != Some(lead.other()) {
                self.end = Some(FrontEnd::Won(lead));
                return;
            }
        }
        if self.overtime.is_none() {
            self.overtime = Some(f.overtime_max_s);
        }
    }

    /// The line under the crosshair for a player of `team` standing in the live zone.
    pub fn zone_line(&self, team: Team) -> String {
        if self.lock_s > 0.0 {
            return format!("LOCKED {}", self.lock_s.ceil() as u32);
        }
        let (ours, theirs) = match team {
            Team::A => (self.zone.a, self.zone.b),
            Team::B | Team::C => (self.zone.b, self.zone.a),
        };
        match (ours > 0, theirs > 0) {
            (true, true) => "CONTESTED".into(),
            // draining the enemy's progress counts as capturing too
            (true, false) => "CAPTURING".into(),
            (false, true) => "LOSING".into(),
            // nobody counts yet (spawn protection)
            (false, false) => String::new(),
        }
    }
}

/// `m:ss`.
pub fn clock(s: f32) -> String {
    let s = s.max(0.0).ceil() as u32;
    format!("{}:{:02}", s / 60, s % 60)
}

const EMBEDDED: &str = include_str!("../../../../assets/data/frontline.ron");

impl FrontlineFile {
    /// The copy compiled into the binary (checked by tests).
    pub fn embedded() -> Self {
        Self::parse(EMBEDDED).expect("game/assets/data/frontline.ron is valid")
    }

    /// Parse and check `frontline.ron`'s text.
    pub fn parse(text: &str) -> Result<Self, String> {
        let f: FrontlineFile = ron::from_str(text).map_err(|e| format!("frontline.ron: {e}"))?;
        f.validate()?;
        Ok(f)
    }

    /// `frontline.ron` from a data folder (tuned without a rebuild), else the built-in copy (and why).
    pub fn load(data_dir: &Path) -> (Self, Option<String>) {
        match std::fs::read_to_string(data_dir.join("frontline.ron")).map(|t| Self::parse(&t)) {
            Ok(Ok(f)) => (f, None),
            Ok(Err(e)) => (Self::embedded(), Some(e)),
            Err(_) => (Self::embedded(), None),
        }
    }

    /// A map's chain, if the mode can be played on it.
    pub fn map(&self, id: &str) -> Option<&FrontMap> {
        self.maps.get(id)
    }

    pub fn validate(&self) -> Result<(), String> {
        let bad = |m: String| Err(format!("frontline.ron: {m}"));
        let pos = |x: f32| x.is_finite() && x > 0.0;
        let c = &self.capture;
        if !(pos(self.overtime_max_s) && pos(c.full_s) && pos(c.zone_height_m)) {
            return bad("overtime_max_s, capture full_s and zone_height_m above 0".into());
        }
        if !(c.lock_s >= 0.0 && c.decay_delay_s >= 0.0 && c.decay_per_s >= 0.0) {
            return bad("capture lock_s, decay_delay_s and decay_per_s 0 or more".into());
        }
        let r = c.rate_by_players;
        if !(pos(r[0]) && r[1] >= r[0] && r[2] >= r[1]) {
            return bad("capture rate_by_players above 0 and never falling with more players".into());
        }
        let a = &self.active_area;
        if !(a.warn_s >= 0.0 && a.damage_per_s >= 0.0 && pos(a.tick_s)) {
            return bad("active_area warn_s and damage_per_s 0 or more, tick_s above 0".into());
        }
        for (id, m) in &self.maps {
            let n = m.posts.len();
            if n < 3 || n % 2 == 0 || m.start != n / 2 {
                return bad(format!("{id}: an odd number of posts, 3 or more, starting at the middle one"));
            }
            if m.fronts.len() != n {
                return bad(format!("{id}: one front per post"));
            }
            for (i, (p, fr)) in m.posts.iter().zip(&m.fronts).enumerate() {
                if !pos(p.radius) || p.name.trim().is_empty() {
                    return bad(format!("{id} post {i}: a name and a radius above 0"));
                }
                if fr.a.is_empty() || fr.b.is_empty() || fr.area.is_empty() {
                    return bad(format!("{id} front {i}: spawns for both teams and an active area"));
                }
                let in_area =
                    |x: f32, y: f32| fr.area.iter().any(|&(x0, y0, x1, y1)| x >= x0 && x <= x1 && y >= y0 && y <= y1);
                let (px, py, _) = p.at;
                if !in_area(px, py) {
                    return bad(format!("{id} front {i}: the live post outside its own active area"));
                }
                for &(x0, y0, x1, y1, _) in fr.a.iter().chain(&fr.b) {
                    if !(x1 >= x0 && y1 >= y0)
                        || !(in_area(x0, y0) && in_area(x1, y1) && in_area(x0, y1) && in_area(x1, y0))
                    {
                        return bad(format!("{id} front {i}: a spawn rect outside the active area"));
                    }
                }
                for &(x0, y0, x1, y1) in &fr.area {
                    if !(x1 > x0 && y1 > y0) {
                        return bad(format!("{id} front {i}: an empty active-area rect"));
                    }
                }
            }
        }
        Ok(())
    }
}
