//! What an agent knows about the others (ENEMIES A3 MEMORY): one [`Contact`] per enemy it has seen, heard or been hit
//! by. A contact is never the enemy's true position: it is where the agent last saw it (and how it moved then), or
//! where it heard it (with an error). Fire through walls aims at the last seen point plus the last seen velocity,
//! never at the truth (fixes ENEMIES A2.7).

use glam::Vec3;
use serde::{Deserialize, Serialize};

/// `bots.ron` `memory`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MemorySpec {
    /// A contact neither seen nor heard for this long, its meter empty, is forgotten (s).
    pub keep_s: f32,
    /// A known contact seen again within this long needs no new reaction (a blink keeps the target) (s).
    pub reacquire_s: f32,
}

/// One enemy as the agent knows it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Contact {
    pub id: u64,
    /// The detection meter, 0 to 1 (ENEMIES A4).
    pub meter: f32,
    /// The meter filled: the agent reacts to it. Stays true while the meter drains above `lose_at`.
    pub known: bool,
    /// In sight at the last look.
    pub visible: bool,
    /// Which of its points the last look reached ([`super::HEAD`], [`super::CHEST`], [`super::HIPS`]).
    pub mask: u8,
    /// Where its head, chest and hips were when last seen.
    pub points: [Vec3; 3],
    /// Its last known spot: the chest where it was last seen, or where it was heard since.
    pub pos: Vec3,
    /// Its velocity when last seen.
    pub vel: Vec3,
    /// When it was last seen and last heard (the agent's clock, s; `NEG_INFINITY`: never).
    pub seen_at: f32,
    pub heard_at: f32,
    /// How far `pos` may be off (m): 0 when seen.
    pub err_m: f32,
}

impl Contact {
    fn new(id: u64) -> Self {
        Self {
            id,
            meter: 0.0,
            known: false,
            visible: false,
            mask: 0,
            points: [Vec3::ZERO; 3],
            pos: Vec3::ZERO,
            vel: Vec3::ZERO,
            seen_at: f32::NEG_INFINITY,
            heard_at: f32::NEG_INFINITY,
            err_m: 0.0,
        }
    }

    /// Seconds since it was last seen or heard.
    pub fn since(&self, now: f32) -> f32 {
        now - self.seen_at.max(self.heard_at)
    }

    /// Seconds since it was last seen.
    pub fn since_seen(&self, now: f32) -> f32 {
        now - self.seen_at
    }

    /// Where it would be now had it kept moving as it was when last seen (fire through cover aims here).
    pub fn predicted(&self, now: f32) -> Vec3 {
        let t = self.since_seen(now).clamp(0.0, 2.0);
        self.points[1] + self.vel * t
    }
}

/// Every contact of one agent.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Memory {
    contacts: Vec<Contact>,
}

impl Memory {
    pub fn get(&self, id: u64) -> Option<&Contact> {
        self.contacts.iter().find(|c| c.id == id)
    }

    pub fn iter(&self) -> impl Iterator<Item = &Contact> {
        self.contacts.iter()
    }

    pub fn iter_mut(&mut self) -> impl Iterator<Item = &mut Contact> {
        self.contacts.iter_mut()
    }

    /// The contact for `id`, made if new.
    pub fn entry(&mut self, id: u64) -> &mut Contact {
        if let Some(i) = self.contacts.iter().position(|c| c.id == id) {
            return &mut self.contacts[i];
        }
        self.contacts.push(Contact::new(id));
        self.contacts.last_mut().expect("just pushed")
    }

    /// It sees `id` now: its points (those in `mask` reached), its velocity.
    pub fn saw(&mut self, id: u64, points: [Vec3; 3], mask: u8, vel: Vec3, now: f32) {
        let c = self.entry(id);
        c.visible = true;
        c.mask = mask;
        c.points = points;
        c.pos = points[1];
        c.vel = vel;
        c.seen_at = now;
        c.err_m = 0.0;
    }

    /// It heard `id` at `at` (already off by up to `err_m`). A sighting newer than the sound wins.
    pub fn heard(&mut self, id: u64, at: Vec3, err_m: f32, now: f32) {
        let c = self.entry(id);
        c.heard_at = now;
        if !c.visible {
            c.pos = at;
            c.err_m = err_m;
        }
    }

    /// Drop contacts it has neither seen nor heard for `keep_s` with an empty meter.
    pub fn forget(&mut self, spec: &MemorySpec, now: f32) {
        self.contacts.retain(|c| c.visible || c.meter > 0.0 || c.since(now) < spec.keep_s);
    }

    /// Forget everything (a new life).
    pub fn clear(&mut self) {
        self.contacts.clear();
    }

    /// The enemy to fight: of the known contacts in sight within `max_m` of `eye`, the one it is on (`current`), else
    /// the nearest.
    pub fn target(&self, current: Option<u64>, eye: Vec3, max_m: f32) -> Option<&Contact> {
        let ok = |c: &&Contact| c.known && c.visible && c.pos.distance(eye) <= max_m;
        self.contacts.iter().filter(ok).find(|c| Some(c.id) == current).or_else(|| {
            self.contacts.iter().filter(ok).min_by(|a, b| a.pos.distance(eye).total_cmp(&b.pos.distance(eye)))
        })
    }

    /// A contact worth looking at that it cannot see: one half-spotted in sight (its meter at least `suspect`), else the
    /// one it heard or saw most recently within `keep_s`.
    pub fn lead(&self, now: f32, keep_s: f32, suspect: f32) -> Option<&Contact> {
        self.contacts
            .iter()
            .filter(|c| c.visible && !c.known && c.meter >= suspect)
            .max_by(|a, b| a.meter.total_cmp(&b.meter))
            .or_else(|| {
                self.contacts
                    .iter()
                    .filter(|c| !c.visible && c.since(now) < keep_s)
                    .min_by(|a, b| a.since(now).total_cmp(&b.since(now)))
            })
    }
}
