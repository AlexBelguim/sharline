//! Station power (MAP.md 7.4; DIRECTION_LOG 52): the breaker in the Power Plant's switch room, OFF or FULL.
//!
//! A pure state. The host records each throw of the breaker as `(tick, to)` ([`PowerLog`]) and sends it once (the
//! `MapSwitch` message MAP.md proposes: a request for the coordinator); everything the power drives is then a pure
//! function of the log and the tick ([`PowerLog::state_at`]), so every client agrees:
//!
//! - **FULL** after a spin-up (the generators roar): the lights come on, the radar console works, the hangar's big
//!   door can open, X4 warms up and then opens, and **the station turrets wake and shoot everyone**: every frame and
//!   robot in their arc that is not station property ([`turret_engages`]).
//! - **OFF** at once: X4 closes (anyone counting down there is cut off), the turrets and the radar stop.

use super::data::{Breaker, PowerData, TurretData, TurretSpot};

/// One throw of the breaker.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Throw {
    pub tick: u32,
    pub to: Breaker,
}

/// What the station's grid is doing.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Grid {
    Off,
    /// The breaker is on FULL and the generators are spinning up.
    SpinningUp,
    Full,
}

/// X4, the radar dome's beam ring.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum X4 {
    Closed,
    WarmingUp { left_s: f32 },
    Open,
}

/// Everything station power drives at one tick.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PowerState {
    pub breaker: Breaker,
    pub grid: Grid,
    /// Seconds since the breaker was last thrown (since the raid began if never).
    pub since_s: f32,
    /// Seconds until the breaker can be thrown again (0: it can).
    pub cooldown_left_s: f32,
    pub x4: X4,
    /// The station turrets are awake (they shoot everyone).
    pub turrets_awake: bool,
    pub radar: bool,
    pub lights: bool,
    pub hangar_door: bool,
}

/// The breaker's history in a raid.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PowerLog {
    pub throws: Vec<Throw>,
}

fn secs(ticks: u32, hz: f32) -> f32 {
    ticks as f32 / hz.max(1.0)
}

impl PowerLog {
    /// Where the breaker stands at `tick`, from the raid's start position.
    pub fn breaker_at(&self, tick: u32, d: &PowerData) -> Breaker {
        self.last_before(tick).map_or(d.start, |t| t.to)
    }

    fn last_before(&self, tick: u32) -> Option<Throw> {
        self.throws.iter().rev().find(|t| t.tick <= tick).copied()
    }

    /// A player finished holding the breaker at `tick`: it flips if its cooldown has run out. Returns where it
    /// stands now, or the seconds of cooldown left. Throws must come in tick order (the host's).
    pub fn try_throw(&mut self, tick: u32, hz: f32, d: &PowerData) -> Result<Breaker, f32> {
        let s = self.state_at(tick, hz, d);
        if s.cooldown_left_s > 0.0 {
            return Err(s.cooldown_left_s);
        }
        if self.throws.last().is_some_and(|t| t.tick > tick) {
            return Err(0.0);
        }
        let to = match s.breaker {
            Breaker::Off => Breaker::Full,
            Breaker::Full => Breaker::Off,
        };
        self.throws.push(Throw { tick, to });
        Ok(to)
    }

    /// Everything station power drives at `tick`.
    pub fn state_at(&self, tick: u32, hz: f32, d: &PowerData) -> PowerState {
        let last = self.last_before(tick);
        let breaker = last.map_or(d.start, |t| t.to);
        let since_s = secs(tick - last.map_or(0, |t| t.tick), hz);
        let cooldown_left_s = if last.is_some() { (d.cooldown_s - since_s).max(0.0) } else { 0.0 };
        // a raid that starts on FULL starts spun up
        let spun = last.is_none() || since_s >= d.spin_up_s;
        let grid = match breaker {
            Breaker::Off => Grid::Off,
            Breaker::Full if spun => Grid::Full,
            Breaker::Full => Grid::SpinningUp,
        };
        let on_for = if last.is_none() { f32::INFINITY } else { since_s - d.spin_up_s };
        let x4 = match grid {
            Grid::Off | Grid::SpinningUp => X4::Closed,
            Grid::Full if on_for >= d.x4_warm_up_s => X4::Open,
            Grid::Full => X4::WarmingUp { left_s: d.x4_warm_up_s - on_for },
        };
        let full = grid == Grid::Full;
        PowerState {
            breaker,
            grid,
            since_s,
            cooldown_left_s,
            x4,
            turrets_awake: full,
            radar: full,
            lights: full,
            hangar_door: full,
        }
    }
}

/// What a turret might shoot at.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Target {
    /// A player's or a bot's frame.
    Frame,
    /// A machine that is not the station's (hounds, drones, KELVIN's guards are station property: see below).
    Robot,
    /// The station's own machines (KELVIN and the turrets): never shot.
    StationProperty,
}

/// Whether the turret at `spot` fires at a target at `at` (design frame) now: awake (FULL power), in range, inside
/// its arc, in sight (`los`, the caller's trace), and not station property. Everyone else is fair game, the player
/// who threw the breaker too (DIRECTION_LOG 52).
pub fn turret_engages(
    spot: &TurretSpot,
    t: &TurretData,
    power: &PowerState,
    at: (f32, f32, f32),
    target: Target,
    los: bool,
) -> bool {
    if !power.turrets_awake || !los || target == Target::StationProperty {
        return false;
    }
    let (dx, dy, dz) = (at.0 - spot.at.0, at.1 - spot.at.1, at.2 - spot.at.2);
    let dist = (dx * dx + dy * dy + dz * dz).sqrt();
    if dist > t.range_m {
        return false;
    }
    if dx.abs() < 1e-3 && dy.abs() < 1e-3 {
        return true;
    }
    let bearing = dy.atan2(dx).to_degrees();
    let off = (bearing - spot.yaw_deg + 540.0).rem_euclid(360.0) - 180.0;
    off.abs() <= t.arc_deg * 0.5
}
