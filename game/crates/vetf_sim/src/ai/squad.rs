//! Squads (design/systems/AI_REWORK.md section 6): the bots of a team go about in fireteams of two or three. A squad
//! shares one patrol goal, what its members call out (an enemy seen is known to the others a moment later, as a place
//! to go and look, never as something to shoot through a wall), who pins and who goes round, and one voice at a time.
//!
//! The host keeps one [`Squads`] and calls, each tick: [`Squads::sync`] with the bots alive, [`Squads::tick`], then
//! for each bot [`Squads::view`] before its brain and [`Squads::report`] after. Engine-free and seeded.

use super::between;
use super::nav::WalkGrid;
use super::plan::CalloutKind;
use crate::level::Team;
use crate::rng::SplitMix;
use glam::Vec3;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// `bots.ron` `squads`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SquadSpec {
    /// Bots in a fireteam (teams; free-for-all bots walk alone).
    pub size: u32,
    /// A leg of the squad's patrol (m), and the longest it takes (s).
    pub leg_m: (f32, f32),
    pub leg_timeout_s: f32,
    /// The next leg starts this long after half the squad arrived (s).
    pub regroup_s: (f32, f32),
    /// The chance the next leg goes to where the team last knew of an enemy (within `hunt_memory_s`).
    pub hunt_chance: f32,
    pub hunt_memory_s: f32,
    /// A sighting reaches the squadmates this long after it is made (the callout), and counts for `contact_s`.
    pub share_delay_s: f32,
    pub contact_s: f32,
    /// A shared spot is off by up to this (m).
    pub share_error_m: f32,
    /// Roles (pin, flank, support) are dealt for this long (s).
    pub role_s: (f32, f32),
    /// One voice at a time: nobody in the squad speaks for this long after a line (s); the same kind of line no
    /// sooner than `repeat_s`. A grenade warning is never held back.
    pub voice_s: f32,
    pub repeat_s: f32,
    /// A line carries this far (m).
    pub shout_m: f32,
}

impl SquadSpec {
    pub fn validate(&self) -> Result<(), String> {
        let spans = [self.leg_m, self.regroup_s, self.role_s];
        let ok = (1..=8).contains(&self.size)
            && spans.iter().all(|(lo, hi)| lo.is_finite() && hi.is_finite() && *lo >= 0.0 && lo <= hi)
            && self.leg_m.0 > 0.0
            && [self.leg_timeout_s, self.hunt_memory_s, self.contact_s, self.voice_s, self.repeat_s, self.shout_m]
                .iter()
                .all(|x| x.is_finite() && *x > 0.0)
            && (0.0..=1.0).contains(&self.hunt_chance)
            && self.share_delay_s >= 0.0
            && self.share_error_m >= 0.0;
        if ok { Ok(()) } else { Err("squads: size 1-8, spans with min <= max, times and distances above 0".into()) }
    }
}

/// A squadmate's part in a fight.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Role {
    /// No fight, or alone.
    #[default]
    Free,
    /// Keeps the enemy busy from the front.
    Pin,
    /// Goes round.
    Flank,
    /// Stays with the pinner.
    Support,
}

/// A squadmate as the others know it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Mate {
    pub id: u64,
    pub pos: Vec3,
    /// The cover it holds or heads for.
    pub cover: Option<Vec3>,
    pub fighting: bool,
}

/// An enemy the squad knows of.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Shared {
    pub id: u64,
    pub at: Vec3,
    /// When it was seen (the squads' clock), and from when the squad knows.
    pub seen: f32,
    pub known_from: f32,
    pub by: u64,
}

/// What one bot gets from its squad this tick.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct SquadView {
    /// Where the squad is walking to.
    pub goal: Option<Vec3>,
    /// Its place in the squad (0: the first).
    pub slot: u8,
    pub role: Role,
    /// The others (not itself).
    pub mates: Vec<Mate>,
    /// Enemies the others called out, with how long ago each was seen (s) and how far off the spot may be (m).
    pub shared: Vec<(Shared, f32, f32)>,
}

/// What a bot tells its squad after its tick.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Report {
    pub pos: Vec3,
    pub fighting: bool,
    pub cover: Option<Vec3>,
    /// The enemy it sees: its id and chest.
    pub sees: Option<(u64, Vec3)>,
    /// It reached the end of its leg.
    pub arrived: bool,
    pub say: Option<CalloutKind>,
}

/// A line spoken: who, what, and which of the kind's lines (`bots.ron` `callouts`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Callout {
    pub from: u64,
    pub kind: CalloutKind,
    pub line: u8,
}

/// A bot alive this tick.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Member {
    pub id: u64,
    pub team: Option<Team>,
    pub pos: Vec3,
}

#[derive(Debug, Clone)]
struct Squad {
    /// Its number (never reused in a match).
    uid: u32,
    team: Option<Team>,
    members: Vec<u64>,
    mates: Vec<Mate>,
    arrived: Vec<u64>,
    goal: Option<Vec3>,
    goal_at: f32,
    next_at: Option<f32>,
    contacts: Vec<Shared>,
    roles: Vec<(u64, Role)>,
    roles_until: f32,
    voice_until: f32,
    said: BTreeMap<CalloutKind, f32>,
}

impl Squad {
    fn new(uid: u32, team: Option<Team>) -> Self {
        Self {
            uid,
            team,
            members: Vec::new(),
            mates: Vec::new(),
            arrived: Vec::new(),
            goal: None,
            goal_at: 0.0,
            next_at: None,
            contacts: Vec::new(),
            roles: Vec::new(),
            roles_until: 0.0,
            voice_until: 0.0,
            said: BTreeMap::new(),
        }
    }

    fn centre(&self) -> Option<Vec3> {
        (!self.mates.is_empty()).then(|| self.mates.iter().map(|m| m.pos).sum::<Vec3>() / self.mates.len() as f32)
    }
}

/// Every squad of a match.
#[derive(Debug, Clone)]
pub struct Squads {
    squads: Vec<Squad>,
    pub now: f32,
    made: u32,
    rng: SplitMix,
}

impl Squads {
    pub fn new(seed: u64) -> Self {
        Self { squads: Vec::new(), now: 0.0, made: 0, rng: SplitMix::from_parts(&[seed, 0x5351_5541_4453]) }
    }

    /// The number of the squad `id` is in now (a squad keeps its number while it has a member).
    pub fn squad_of(&self, id: u64) -> Option<u32> {
        self.squads.iter().find(|s| s.members.contains(&id)).map(|s| s.uid)
    }

    pub fn clear(&mut self) {
        self.squads.clear();
    }

    /// The squads there are (their members), for tests and debug views.
    pub fn rosters(&self) -> Vec<Vec<u64>> {
        self.squads.iter().map(|s| s.members.clone()).collect()
    }

    /// Keep the squads in step with who is alive: the gone leave, the new join the nearest squad of their team with
    /// room, else start one. Bots without a team walk alone.
    pub fn sync(&mut self, spec: &SquadSpec, alive: &[Member]) {
        for s in &mut self.squads {
            s.members.retain(|id| alive.iter().any(|m| m.id == *id && m.team == s.team));
            s.mates.retain(|m| s.members.contains(&m.id));
            s.arrived.retain(|id| s.members.contains(id));
        }
        self.squads.retain(|s| !s.members.is_empty());
        for m in alive {
            if self.squads.iter().any(|s| s.members.contains(&m.id)) {
                continue;
            }
            let mut near: Option<(f32, usize)> = None;
            for (i, s) in self.squads.iter().enumerate() {
                if s.team != m.team || m.team.is_none() || s.members.len() as u32 >= spec.size {
                    continue;
                }
                let d = s.centre().map_or(f32::MAX, |c| c.distance(m.pos));
                if near.is_none_or(|(b, _)| d < b) {
                    near = Some((d, i));
                }
            }
            let i = match near {
                Some((_, i)) => i,
                None => {
                    self.made += 1;
                    self.squads.push(Squad::new(self.made, m.team));
                    self.squads.len() - 1
                }
            };
            let s = &mut self.squads[i];
            s.members.push(m.id);
            s.mates.push(Mate { id: m.id, pos: m.pos, cover: None, fighting: false });
        }
    }

    /// One tick: forget old contacts, deal roles, pick the next patrol leg.
    pub fn tick(&mut self, spec: &SquadSpec, nav: Option<&WalkGrid>, dt: f32) {
        self.now += dt;
        let now = self.now;
        // Where each team last knew of an enemy (a squad may go hunting there).
        let mut known: Vec<(Option<Team>, Vec3, f32)> = Vec::new();
        for s in &self.squads {
            if let Some(c) = s.contacts.iter().max_by(|a, b| a.seen.total_cmp(&b.seen))
                && s.team.is_some()
            {
                known.push((s.team, c.at, c.seen));
            }
        }
        for s in &mut self.squads {
            s.contacts.retain(|c| now - c.seen <= spec.hunt_memory_s);
            // Roles while there is a fresh contact and someone to share the work with.
            let fresh =
                s.contacts.iter().filter(|c| now - c.seen <= spec.contact_s).max_by(|a, b| a.seen.total_cmp(&b.seen));
            match fresh {
                Some(c) if s.mates.len() >= 2 => {
                    if now >= s.roles_until || s.roles.len() != s.mates.len() {
                        let mut by_dist: Vec<&Mate> = s.mates.iter().collect();
                        by_dist.sort_by(|a, b| a.pos.distance(c.at).total_cmp(&b.pos.distance(c.at)));
                        // The one who saw it (else the nearest) pins; the farthest goes round; the rest support.
                        let pin = by_dist.iter().find(|m| m.id == c.by).or(by_dist.first()).map(|m| m.id);
                        let flank = by_dist.iter().rev().find(|m| Some(m.id) != pin).map(|m| m.id);
                        s.roles = s
                            .mates
                            .iter()
                            .map(|m| {
                                let r = if Some(m.id) == pin {
                                    Role::Pin
                                } else if Some(m.id) == flank {
                                    Role::Flank
                                } else {
                                    Role::Support
                                };
                                (m.id, r)
                            })
                            .collect();
                        s.roles_until = now + between(&mut self.rng, spec.role_s);
                    }
                }
                _ => s.roles.clear(),
            }
            // The patrol: a new leg when there is none, half the squad arrived a while ago, or it took too long.
            let half = s.arrived.len() * 2 >= s.members.len().max(1);
            if s.goal.is_some() && half && s.next_at.is_none() {
                s.next_at = Some(now + between(&mut self.rng, spec.regroup_s));
            }
            let due = s.goal.is_none() || s.next_at.is_some_and(|t| now >= t) || now - s.goal_at > spec.leg_timeout_s;
            if !due {
                continue;
            }
            let Some(centre) = s.centre() else { continue };
            let hunt = known
                .iter()
                .filter(|(team, _, seen)| *team == s.team && now - seen <= spec.hunt_memory_s)
                .max_by(|a, b| a.2.total_cmp(&b.2))
                .map(|k| k.1)
                .filter(|_| self.rng.next_f32() < spec.hunt_chance);
            let goal = hunt
                .and_then(|at| {
                    nav.and_then(|n| n.cell_at(at - Vec3::Y * 1.2, 6)).map(|c| nav.expect("a grid").point(c))
                })
                .or_else(|| nav.and_then(|n| n.random_near(centre, spec.leg_m.0, spec.leg_m.1, &mut self.rng)));
            if goal.is_some() {
                s.goal = goal;
                s.goal_at = now;
                s.next_at = None;
                s.arrived.clear();
            }
        }
    }

    /// What `id` gets from its squad.
    pub fn view(&self, spec: &SquadSpec, id: u64) -> Option<SquadView> {
        let s = self.squads.iter().find(|s| s.members.contains(&id))?;
        let slot = s.members.iter().position(|m| *m == id).unwrap_or(0) as u8;
        Some(SquadView {
            goal: s.goal,
            slot,
            role: s.roles.iter().find(|(m, _)| *m == id).map_or(Role::Free, |(_, r)| *r),
            mates: s.mates.iter().filter(|m| m.id != id).copied().collect(),
            shared: s
                .contacts
                .iter()
                .filter(|c| c.by != id && self.now >= c.known_from && self.now - c.seen <= spec.contact_s)
                .map(|c| (*c, self.now - c.seen, spec.share_error_m))
                .collect(),
        })
    }

    /// `id`'s report after its tick. Returns the line it speaks, if the squad lets it.
    pub fn report(
        &mut self,
        spec: &SquadSpec,
        lines: &BTreeMap<CalloutKind, Vec<String>>,
        id: u64,
        r: &Report,
    ) -> Option<Callout> {
        let now = self.now;
        let s = self.squads.iter_mut().find(|s| s.members.contains(&id))?;
        if let Some(m) = s.mates.iter_mut().find(|m| m.id == id) {
            *m = Mate { id, pos: r.pos, cover: r.cover, fighting: r.fighting };
        }
        if r.arrived && !s.arrived.contains(&id) {
            s.arrived.push(id);
        }
        if let Some((foe, at)) = r.sees {
            match s.contacts.iter_mut().find(|c| c.id == foe) {
                // Known and fresh: the talk goes on. Stale: a new call, with its delay.
                Some(c) => {
                    if now - c.seen > spec.contact_s {
                        c.known_from = now + spec.share_delay_s;
                    }
                    (c.at, c.seen, c.by) = (at, now, id);
                }
                None => {
                    s.contacts.push(Shared { id: foe, at, seen: now, known_from: now + spec.share_delay_s, by: id })
                }
            }
        }
        let kind = r.say?;
        let n = lines.get(&kind).map_or(0, |l| l.len());
        if n == 0 {
            return None;
        }
        let urgent = kind == CalloutKind::Grenade;
        let repeat = s.said.get(&kind).is_some_and(|t| now - t < spec.repeat_s);
        if repeat || (!urgent && now < s.voice_until) {
            return None;
        }
        s.voice_until = now + spec.voice_s;
        s.said.insert(kind, now);
        Some(Callout { from: id, kind, line: (self.rng.next_u64() % n as u64) as u8 })
    }
}
