//! OPALINE's signature system: **the list** (the ship's tilt, reset every raid: CANON 55) and **the power switch**
//! (HOTEL / PUMPS / BEAM: CANON 56), engine-free and pure (MAP.md 7.1, 7.3).
//!
//! Everything the ship does is a function of the raid's clock and one small piece of host state, the
//! [`PowerLog`] (when the switch was thrown to what). From those two:
//! - the list: a curve over the raid with three lurches; while the power is on PUMPS the curve grows at half rate;
//! - the tide, and the sea's plane in the ship frame (`z = tide + (pivot_y - y) tan(list)`): the starboard pontoon
//!   goes awash, the tender moves to the port landings, the port lifeboats jam;
//! - the HOTEL clock, which only runs while the power is on HOTEL: the glass lifts, the theatre's show and the vault
//!   run on it, so they stop where they are when someone throws the switch;
//! - what each switch position powers (lights, pumps, turrets, the helipad's warm-up, the funnel uplink).
//!
//! The host owns a [`PowerSwitch`] (hold F at the switchboard in the ECR) and sends its log; every client derives the
//! rest. The collision side (lifts, the stage, sliding props, the sea) is [`super::movers`].

use super::data::{ModeEffects, OpalineData, PowerMode};
use std::sync::RwLock;

/// Smoothstep on 0..1 (clamped).
pub fn ease(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Seconds into the raid at `tick` (the raid starts at tick 0; see BUILD_NOTES for the hookup).
pub fn raid_secs(tick: u32, hz: f32) -> f32 {
    tick as f32 / hz.max(1.0)
}

// ------------------------------------------------------------------------------------------------ the power log

/// When the power switch was thrown, and to what (raid seconds, ascending). The ship's only host state: the list,
/// the HOTEL clock and every mover follow from it and the clock.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct PowerLog {
    pub start: PowerMode,
    pub changes: Vec<(f32, PowerMode)>,
}

impl Default for PowerLog {
    fn default() -> Self {
        Self { start: OpalineData::get().power.start, changes: vec![] }
    }
}

impl PowerLog {
    pub fn new(start: PowerMode) -> Self {
        Self { start, changes: vec![] }
    }

    /// Record a throw at `t` (ignored if it would go back in time or changes nothing).
    pub fn push(&mut self, t: f32, mode: PowerMode) {
        if self.changes.last().is_some_and(|&(at, _)| t < at) || self.mode_at(t) == mode {
            return;
        }
        self.changes.push((t, mode));
    }

    pub fn mode_at(&self, t: f32) -> PowerMode {
        self.changes.iter().take_while(|(at, _)| *at <= t).last().map_or(self.start, |&(_, m)| m)
    }

    /// The spans `[a, b)` up to `t` and the mode in each.
    pub fn spans(&self, t: f32) -> Vec<(f32, f32, PowerMode)> {
        let mut v = Vec::new();
        let (mut a, mut m) = (0.0f32, self.start);
        for &(at, mode) in &self.changes {
            if at >= t {
                break;
            }
            if at > a {
                v.push((a, at, m));
            }
            a = at.max(a);
            m = mode;
        }
        if t > a {
            v.push((a, t, m));
        }
        v
    }

    /// Seconds spent in `mode` up to `t`.
    pub fn secs_in(&self, mode: PowerMode, t: f32) -> f32 {
        self.spans(t).iter().filter(|s| s.2 == mode).map(|s| s.1 - s.0).sum()
    }

    /// The HOTEL clock at raid time `t`: it only runs while the power is on a mode whose `hotel_clock` is set.
    pub fn hotel_secs(&self, t: f32) -> f32 {
        let d = OpalineData::get();
        self.spans(t).iter().filter(|s| d.effects(s.2).hotel_clock).map(|s| s.1 - s.0).sum()
    }
}

/// The log every scripted mover reads (`scripted_at` has only the tick). The host sets it when the switch is
/// thrown and every client when the ship state arrives ([`set_power_log`]); until then it is the default: HOTEL all
/// raid.
static POWER: RwLock<Option<PowerLog>> = RwLock::new(None);

/// Replace the log the movers follow (host: on a throw; client: on the ship-state message; new raid: the default).
pub fn set_power_log(log: PowerLog) {
    if let Ok(mut p) = POWER.write() {
        *p = Some(log);
    }
}

/// The log the movers follow now.
pub fn power_log() -> PowerLog {
    POWER.read().ok().and_then(|p| p.clone()).unwrap_or_default()
}

// ------------------------------------------------------------------------------------------------ the switch

/// The switchboard in the ECR (host-side): hold F for `throw_s` at a position to throw it there. Taking damage
/// lets go. After a throw the board is locked for `cooldown_s`.
#[derive(Debug, Clone, PartialEq)]
pub struct PowerSwitch {
    pub log: PowerLog,
    hold: Option<(PowerMode, f32)>,
    last_throw: Option<f32>,
}

impl Default for PowerSwitch {
    fn default() -> Self {
        Self { log: PowerLog::default(), hold: None, last_throw: None }
    }
}

impl PowerSwitch {
    pub fn mode(&self, t: f32) -> PowerMode {
        self.log.mode_at(t)
    }

    /// Whether the board takes a new throw at `t` (not cooling down).
    pub fn ready(&self, t: f32) -> bool {
        self.last_throw.is_none_or(|at| t - at >= OpalineData::get().power.cooldown_s)
    }

    /// The position being held and how far the throw has got (0..1).
    pub fn progress(&self, t: f32) -> Option<(PowerMode, f32)> {
        let throw = OpalineData::get().power.throw_s;
        self.hold.map(|(m, since)| (m, ((t - since) / throw).clamp(0.0, 1.0)))
    }

    /// One host step at raid time `t`: `holding` is the position a frame holds F at (None: nobody), `hurt` whether
    /// that frame took damage this step. Returns the new mode when the switch is thrown.
    pub fn step(&mut self, t: f32, holding: Option<PowerMode>, hurt: bool) -> Option<PowerMode> {
        let target = holding.filter(|&m| m != self.mode(t) && self.ready(t) && !hurt);
        match (target, self.hold) {
            (None, _) => self.hold = None,
            (Some(m), Some((h, _))) if h == m => {}
            (Some(m), _) => self.hold = Some((m, t)),
        }
        let (m, since) = self.hold?;
        if t - since + 1e-4 < OpalineData::get().power.throw_s {
            return None;
        }
        self.hold = None;
        self.last_throw = Some(t);
        self.log.push(t, m);
        Some(m)
    }

    /// What the power feeds at `t`.
    pub fn effects(&self, t: f32) -> ModeEffects {
        OpalineData::get().effects(self.mode(t))
    }
}

// ------------------------------------------------------------------------------------------------ the list

fn curve(s: f32) -> f32 {
    let l = &OpalineData::get().list;
    l.base_add_deg * (s.clamp(0.0, l.raid_s) / l.raid_s).powf(l.curve_pow)
}

/// The list (degrees to starboard) at raid time `t` with the power history `log`.
pub fn list_deg(t: f32, log: &PowerLog) -> f32 {
    let d = OpalineData::get();
    let l = &d.list;
    let base: f32 = log
        .spans(t)
        .iter()
        .map(|&(a, b, m)| {
            let k = if d.effects(m).pumps { l.pumps_rate_mult } else { 1.0 };
            k * (curve(b) - curve(a))
        })
        .sum();
    l.start_deg + base + lurch_deg(t)
}

/// The degrees the lurches passed by `t` have added (each eased in over its `over_s`).
pub fn lurch_deg(t: f32) -> f32 {
    OpalineData::get().list.lurches.iter().map(|z| z.add_deg * ease((t - z.at_s) / z.over_s.max(1e-3))).sum()
}

/// How many lurches have finished by `t`, and the share of the one under way (0 when none is).
pub fn lurches_passed(t: f32) -> (usize, f32) {
    let ls = &OpalineData::get().list.lurches;
    let done = ls.iter().filter(|z| t >= z.at_s + z.over_s).count();
    let now = ls.get(done).map_or(0.0, |z| ease((t - z.at_s) / z.over_s.max(1e-3)));
    (done, now)
}

/// A lurch's shove (m/s toward starboard, design -y) at `t`: the movement hookup adds it to frames on the ship.
pub fn lurch_push(t: f32) -> f32 {
    let ls = &OpalineData::get().list.lurches;
    ls.iter().filter(|z| t >= z.at_s && t < z.at_s + z.push_s).map(|z| z.push_mps).sum()
}

/// What the list does to a frame (for the movement hookup): the run-speed factor for running along `dir_y` (the
/// design-frame y of the move direction, -1 = straight to starboard, the low side), and the air drift toward
/// starboard (m/s2).
pub fn drift(list: f32, dir_y: f32) -> (f32, f32) {
    let k = OpalineData::get().list.drift;
    (1.0 - dir_y.clamp(-1.0, 1.0) * k.speed_frac_per_deg * list, k.air_accel_per_deg * list)
}

/// The tide's rise above the raid's start at `t`.
pub fn tide(t: f32) -> f32 {
    let d = OpalineData::get();
    d.tide.rise_m * (t / d.list.raid_s).clamp(0.0, 1.0)
}

/// The sea's height at `y` (ship frame) at `t`: a plane, level with the world, tilted against the level ship.
pub fn sea_z(t: f32, y: f32, log: &PowerLog) -> f32 {
    sea_z_at(tide(t), list_deg(t, log), y)
}

/// The sea's height at `y` for a tide and a list.
pub fn sea_z_at(tide: f32, list_deg: f32, y: f32) -> f32 {
    tide + (OpalineData::get().tide.pivot_y - y) * list_deg.to_radians().tan()
}

/// Whether the high side's (port) lifeboats are jammed against the hull.
pub fn port_boats_jammed(list: f32) -> bool {
    list >= OpalineData::get().lifeboats.high_side_jam_deg
}

/// Which side the tender lands on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Side {
    Starboard,
    Port,
}

/// Where the tender is in its timetable.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Tender {
    /// Away; it next arrives at `next_s`.
    Away { next_s: f32 },
    /// At the landing on `side`, casting off at `leaves_s`.
    Docked { side: Side, leaves_s: f32 },
    /// Under way out of the bounds; frames aboard extract at `out_s`.
    Leaving { side: Side, out_s: f32 },
}

/// The tender at `t`: a pure timetable. It lands starboard while the pontoon is dry when it arrives, else at the
/// port landings.
pub fn tender(t: f32, log: &PowerLog) -> Tender {
    let d = OpalineData::get();
    let td = d.tender;
    if t < td.first_arrive_s {
        return Tender::Away { next_s: td.first_arrive_s };
    }
    let k = ((t - td.first_arrive_s) / td.period_s).floor();
    let arrive = td.first_arrive_s + k * td.period_s;
    let side = if sea_z(arrive, td.pontoon_y, log) < td.starboard_awash_z { Side::Starboard } else { Side::Port };
    let u = t - arrive;
    if u < td.dwell_s {
        Tender::Docked { side, leaves_s: arrive + td.dwell_s }
    } else if u < td.dwell_s + td.run_out_s {
        Tender::Leaving { side, out_s: arrive + td.dwell_s + td.run_out_s }
    } else {
        Tender::Away { next_s: arrive + td.period_s }
    }
}

/// Whether the casino vault is open on the HOTEL clock `hotel_s`, and whether its bell rings.
pub fn vault(hotel_s: f32) -> (bool, bool) {
    let v = &OpalineData::get().vault;
    let open = v.opens_at_s.iter().any(|&a| hotel_s >= a && hotel_s < a + v.open_s);
    let bell = v.opens_at_s.iter().any(|&a| hotel_s >= a - v.bell_s && hotel_s < a);
    (open, bell)
}

/// The whole ship at one moment, derived (what the ship-state message would carry, minus the log itself).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ShipNow {
    pub t: f32,
    pub list_deg: f32,
    pub tide: f32,
    pub hotel_s: f32,
    pub mode: PowerMode,
    pub effects: ModeEffects,
    pub port_boats_jammed: bool,
    pub tender: Tender,
    pub vault_open: bool,
}

pub fn now(t: f32, log: &PowerLog) -> ShipNow {
    let list = list_deg(t, log);
    let hotel_s = log.hotel_secs(t);
    let mode = log.mode_at(t);
    ShipNow {
        t,
        list_deg: list,
        tide: tide(t),
        hotel_s,
        mode,
        effects: OpalineData::get().effects(mode),
        port_boats_jammed: port_boats_jammed(list),
        tender: tender(t, log),
        vault_open: vault(hotel_s).0,
    }
}
