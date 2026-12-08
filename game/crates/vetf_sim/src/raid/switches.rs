//! Map switches: what a player holds F on (a breaker, a lever, a button), and the raid's **switch log**, the host's
//! record of every press. Everything a switch drives (an extract opening, a mover's timetable, the station's power) is
//! a pure function of the raid time and the log, so the host and every client agree once they have the log; a late
//! joiner gets it whole.
//!
//! - A map registers its switches ([`SwitchDef`]: where, how near, how long to hold, a toggle or a button, a
//!   cooldown, a needed key item; `raid.ron` or the map's adapter in `raid/maps.rs`).
//! - The host follows each player's hold ([`Holds`]): F held inside a switch's radius for its `hold_s` is a press.
//! - The host applies a press to the log ([`SwitchLog::press`]): refused while it cools down, once its presses are
//!   spent, before `not_before_s`, without the key item, outside its `after` window, or when the map's own rule
//!   ([`super::RaidPlan::accepts`]) says no. A press is stamped with the raid time; the log stays in time order.
//! - The log goes to the clients (`vetf_net::raid`); the maps' schedules read it ([`SwitchLog::is_on`],
//!   [`SwitchLog::presses`], [`SwitchLog::on_since`]).

use glam::Vec3;
use serde::{Deserialize, Serialize};

/// How a switch behaves.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SwitchKind {
    /// Each press flips it (a breaker: on, off, on).
    Toggle,
    /// Each press is an event (a lever pulled, a button pressed); it has no on or off.
    Button,
}

/// A switch a map registers: where a player holds F, and its rules.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SwitchDef {
    pub id: String,
    /// What it is ("DRAIN LEVER").
    pub name: String,
    /// The HUD's prompt ("Pull the drain lever").
    pub prompt: String,
    /// Design frame (x east, y north, z up): the floor where the player stands at it.
    pub at: (f32, f32, f32),
    /// How near a player's feet must be (m, along the ground; within 2.5 m of its height).
    pub radius_m: f32,
    /// How long F is held (s; 0: a tap).
    pub hold_s: f32,
    pub kind: SwitchKind,
    /// A toggle that starts the raid on.
    #[serde(default)]
    pub start_on: bool,
    /// After a press, how long until the next is taken (s).
    #[serde(default)]
    pub cooldown_s: f32,
    /// Presses a raid (0: any number).
    #[serde(default)]
    pub max_presses: u32,
    /// No press before this raid time (s).
    #[serde(default)]
    pub not_before_s: f32,
    /// A key item (loot.ron `keys` id) the presser must carry.
    #[serde(default)]
    pub needs_item: Option<String>,
    /// The press uses the item up.
    #[serde(default)]
    pub uses_item: bool,
    /// Taken only within `within_s` after another switch's last press (HULLFALL's junction after its breaker).
    #[serde(default)]
    pub after: Option<(String, f32)>,
}

/// How far above or below a switch's floor a player may stand and still reach it (m).
pub const REACH_UP_M: f32 = 2.5;

impl SwitchDef {
    /// A switch with no cooldown, item or limits.
    pub fn new(
        id: &str,
        name: &str,
        prompt: &str,
        at: (f32, f32, f32),
        radius_m: f32,
        hold_s: f32,
        kind: SwitchKind,
    ) -> Self {
        SwitchDef {
            id: id.into(),
            name: name.into(),
            prompt: prompt.into(),
            at,
            radius_m,
            hold_s,
            kind,
            start_on: false,
            cooldown_s: 0.0,
            max_presses: 0,
            not_before_s: 0.0,
            needs_item: None,
            uses_item: false,
            after: None,
        }
    }

    /// Its point (design frame).
    pub fn point(&self) -> Vec3 {
        Vec3::new(self.at.0, self.at.1, self.at.2)
    }

    /// Whether a player whose feet are at `feet` (design frame) can work it.
    pub fn reaches(&self, feet: Vec3) -> bool {
        let p = self.point();
        (feet.truncate() - p.truncate()).length() <= self.radius_m && (feet.z - p.z).abs() <= REACH_UP_M
    }

    /// Numbers that make sense.
    pub fn check(&self) -> Result<(), String> {
        let ok = !self.id.is_empty()
            && self.radius_m > 0.0
            && self.hold_s >= 0.0
            && self.cooldown_s >= 0.0
            && self.not_before_s >= 0.0
            && self.after.as_ref().is_none_or(|(s, w)| !s.is_empty() && *w > 0.0)
            && (!self.uses_item || self.needs_item.is_some());
        if ok {
            Ok(())
        } else {
            Err(format!("switch {:?}: radius > 0, holds and times >= 0, an item to use up", self.id))
        }
    }
}

/// One press, as the host took it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SwitchPress {
    /// Raid time (s).
    pub at_s: f32,
    pub switch: String,
    /// The player who pressed it.
    pub by: u64,
    /// A toggle's state after the press (a button's is `true`).
    pub on: bool,
}

/// Why the host refused a press.
#[derive(Debug, Clone, PartialEq)]
pub enum Refusal {
    /// It cools down for this long yet (s).
    Cooldown(f32),
    /// Its presses this raid are spent.
    Spent,
    /// Too early in the raid (s until it can be pressed).
    TooEarly(f32),
    /// The presser does not carry its key item.
    NeedsItem(String),
    /// Outside the window after the switch it follows.
    NotAfter(String),
    /// The map's own rule said no (the slack lever outside its window, a PURGE that would not move the clock).
    Rule,
    /// A press older than the log's last (the host's are in order).
    OutOfOrder,
}

/// The raid's switch log: every press the host took, in time order.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct SwitchLog {
    pub events: Vec<SwitchPress>,
}

impl SwitchLog {
    /// A switch's presses up to `t` (inclusive), in order.
    pub fn presses<'a>(&'a self, id: &'a str, t: f32) -> impl Iterator<Item = &'a SwitchPress> + 'a {
        self.events.iter().filter(move |e| e.switch == id && e.at_s <= t)
    }

    /// Its last press up to `t`.
    pub fn last(&self, id: &str, t: f32) -> Option<&SwitchPress> {
        self.events.iter().filter(|e| e.switch == id && e.at_s <= t).last()
    }

    /// Whether a toggle is on at `t` (`start_on` until its first press). A button is "on" from its first press.
    pub fn is_on(&self, id: &str, start_on: bool, t: f32) -> bool {
        self.last(id, t).map_or(start_on, |e| e.on)
    }

    /// Since when a toggle has been on at `t` (its last press that turned it on; `Some(0)` if it started on and was
    /// never pressed), or `None` while it is off.
    pub fn on_since(&self, id: &str, start_on: bool, t: f32) -> Option<f32> {
        match self.last(id, t) {
            Some(e) if e.on => Some(e.at_s),
            Some(_) => None,
            None => start_on.then_some(0.0),
        }
    }

    /// Whether the host would take a press of `def` at `t` by a player who `has_item` (its key item, if it needs one),
    /// given the map's own rule `rule`.
    pub fn may_press(&self, def: &SwitchDef, t: f32, has_item: bool, rule: bool) -> Result<(), Refusal> {
        if self.events.last().is_some_and(|e| e.at_s > t) {
            return Err(Refusal::OutOfOrder);
        }
        if t < def.not_before_s {
            return Err(Refusal::TooEarly(def.not_before_s - t));
        }
        let count = self.presses(&def.id, t).count() as u32;
        if def.max_presses > 0 && count >= def.max_presses {
            return Err(Refusal::Spent);
        }
        if let Some(last) = self.last(&def.id, t) {
            let left = last.at_s + def.cooldown_s - t;
            if left > 0.0 {
                return Err(Refusal::Cooldown(left));
            }
        }
        if let Some(item) = &def.needs_item
            && !has_item
        {
            return Err(Refusal::NeedsItem(item.clone()));
        }
        if let Some((other, within)) = &def.after
            && !self.last(other, t).is_some_and(|e| t - e.at_s <= *within)
        {
            return Err(Refusal::NotAfter(other.clone()));
        }
        if !rule {
            return Err(Refusal::Rule);
        }
        Ok(())
    }

    /// The host takes a press of `def` at `t` by player `by` (see [`Self::may_press`]); returns it as logged.
    pub fn press(
        &mut self,
        def: &SwitchDef,
        t: f32,
        by: u64,
        has_item: bool,
        rule: bool,
    ) -> Result<SwitchPress, Refusal> {
        self.may_press(def, t, has_item, rule)?;
        let on = match def.kind {
            SwitchKind::Toggle => !self.is_on(&def.id, def.start_on, t),
            SwitchKind::Button => true,
        };
        let p = SwitchPress { at_s: t, switch: def.id.clone(), by, on };
        self.events.push(p.clone());
        Ok(p)
    }
}

/// One player's hold on a switch.
#[derive(Debug, Clone, PartialEq)]
pub struct Hold {
    pub player: u64,
    pub switch: String,
    pub held_s: f32,
    pub hold_s: f32,
}

/// The host's follow of every player holding F at a switch.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Holds {
    pub holding: Vec<Hold>,
}

/// A player as the holds see them: id, feet (design frame), F held, alive.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Holder {
    pub id: u64,
    pub feet: Vec3,
    pub interact: bool,
    pub alive: bool,
}

impl Holds {
    /// One tick of `dt`: each living player holding F within a switch's reach holds it (the nearest if several); a
    /// release or a step away lets go. Returns the (player, switch id) holds that completed this tick (the host then
    /// tries [`SwitchLog::press`]). A completed hold starts over only once F is let go.
    pub fn step(&mut self, defs: &[SwitchDef], players: &[Holder], dt: f32) -> Vec<(u64, String)> {
        let mut done = Vec::new();
        let mut next = Vec::new();
        for p in players.iter().filter(|p| p.alive && p.interact) {
            let near = defs
                .iter()
                .filter(|d| d.reaches(p.feet))
                .min_by(|a, b| a.point().distance(p.feet).total_cmp(&b.point().distance(p.feet)));
            let Some(def) = near else { continue };
            let held = self.holding.iter().find(|h| h.player == p.id && h.switch == def.id).map_or(0.0, |h| h.held_s);
            // a finished hold waits at its end until F is let go
            if held >= def.hold_s && self.holding.iter().any(|h| h.player == p.id && h.switch == def.id) {
                next.push(Hold { player: p.id, switch: def.id.clone(), held_s: held, hold_s: def.hold_s });
                continue;
            }
            let held = held + dt;
            if held >= def.hold_s {
                done.push((p.id, def.id.clone()));
            }
            next.push(Hold { player: p.id, switch: def.id.clone(), held_s: held.min(def.hold_s), hold_s: def.hold_s });
        }
        self.holding = next;
        done
    }

    /// A player's hold in progress: the switch and how far (0..1).
    pub fn progress(&self, player: u64) -> Option<(&str, f32)> {
        self.holding
            .iter()
            .find(|h| h.player == player)
            .map(|h| (h.switch.as_str(), if h.hold_s <= 0.0 { 1.0 } else { (h.held_s / h.hold_s).clamp(0.0, 1.0) }))
    }
}
