//! The vent clock (MAP.md M1): every six minutes the reactor vents. A pure function of the raid's time (seconds from
//! its start) and of the PURGE presses, so the host and every client agree without sending anything but the presses.
//!
//! Around each vent (`s` = seconds after it, negative before): the warning and its horns (-60), red lamps (-15), the
//! steam (0-20) and the gallery blast doors (0-70), the galleries' flood (5-65), the surge down the Outfall Slot
//! (5-45) and its grille (0-48), the high river (10-100: the Ford and the Drain Adit shut), the dry window (10-100:
//! the intake tunnel and the Cask Vault open), the refill (110), the flotsam (95) and BLACK START's lock (0-65).
//!
//! What is physical (doors, gates, the grille) is posed by [`super::movers`]; what is water, steam and damage is
//! [`hazard_at`], a pure query the game hooks up (BUILD_NOTES "Requests").

use super::data::{HollowSunData, Vent, Window, within};
use super::terrain::{self, HOLES};
use glam::{Vec2, Vec3};

fn vent() -> &'static Vent {
    &HollowSunData::get().vent
}

/// When the vents come: the plain clock, moved by the PURGE presses (seconds from the raid's start) it accepts.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Schedule {
    pub purges: Vec<f32>,
}

impl Schedule {
    /// The vents' times up to `until`, in order. A PURGE brings the next vent to `lead_s` after the press when it
    /// comes before that vent's warning, at least `not_within_s` after the last vent, and is the cycle's first.
    pub fn vents(&self, until: f32) -> Vec<f32> {
        let v = vent();
        let mut purges = self.purges.clone();
        purges.sort_by(f32::total_cmp);
        let (mut out, mut next, mut last, mut used, mut pi) = (Vec::new(), v.first_at_s, None::<f32>, false, 0);
        loop {
            while pi < purges.len() && purges[pi] < next - v.warning_s {
                let p = purges[pi];
                pi += 1;
                let calm = last.is_none_or(|l| p >= l + v.purge.not_within_s);
                if !used && calm && p >= 0.0 {
                    next = next.min(p + v.purge.lead_s);
                    used = true;
                }
            }
            if next > until {
                return out;
            }
            out.push(next);
            last = Some(next);
            used = false;
            next += v.period_s;
        }
    }

    /// Whether a PURGE pressed at `t` would move the clock.
    pub fn accepts(&self, t: f32) -> bool {
        let horizon = t + 2.0 * vent().period_s;
        let mut with = self.clone();
        with.purges.push(t);
        with.vents(horizon) != self.vents(horizon)
    }

    /// Seconds from the current vent at `t`: the last vent, or the next one once its warning has started. `None`
    /// before the first warning.
    pub fn phase(&self, t: f32) -> Option<f32> {
        let w = vent().warning_s;
        self.vents(t + w).into_iter().rev().find(|&at| at - w <= t).map(|at| t - at)
    }

    /// Whether a horn sounds in (t0, t1].
    pub fn horn_between(&self, t0: f32, t1: f32) -> bool {
        let v = vent();
        self.vents(t1 + v.warning_s).iter().any(|&at| v.horns_s.iter().any(|h| t0 < at + h && at + h <= t1))
    }

    /// Whether the flotsam washes up in (t0, t1].
    pub fn flotsam_between(&self, t0: f32, t1: f32) -> bool {
        let at_s = vent().flotsam.at_s;
        self.vents(t1).iter().any(|&at| t0 < at + at_s && at + at_s <= t1)
    }
}

/// The lamp board on the dam face.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Lamp {
    Green,
    Amber,
    Red,
}

/// The phase as the HUD and the PA name it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Phase {
    Quiet,
    Warning,
    Venting,
    /// After the steam until the lamps go green: the flood, the high river, the dry window.
    Aftermath,
}

/// Everything the clock decides at one moment, from `s` ([`Schedule::phase`]).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct VentState {
    pub s: Option<f32>,
}

/// How shut a door on `closed` is at `s` (0 open, 1 shut), sliding for `slide` seconds from each end of the window.
pub fn shut(closed: Window, s: f32, slide: f32) -> f32 {
    if s < closed.0 {
        0.0
    } else if s < closed.0 + slide {
        (s - closed.0) / slide
    } else if s < closed.1 {
        1.0
    } else if s < closed.1 + slide {
        1.0 - (s - closed.1) / slide
    } else {
        0.0
    }
}

/// A level that rises over `rise`, holds, and falls over `fall`: 0 outside, 1 held.
fn swell(rise: Window, fall: Window, s: f32) -> f32 {
    if s < rise.0 || s >= fall.1 {
        0.0
    } else if s < rise.1 {
        (s - rise.0) / (rise.1 - rise.0)
    } else if s < fall.0 {
        1.0
    } else {
        1.0 - (s - fall.0) / (fall.1 - fall.0)
    }
}

impl VentState {
    pub fn at(schedule: &Schedule, t: f32) -> Self {
        Self { s: schedule.phase(t) }
    }

    /// `s`, or far from any vent.
    fn s(&self) -> f32 {
        self.s.unwrap_or(-1.0e6)
    }

    pub fn phase(&self) -> Phase {
        let (v, s) = (vent(), self.s());
        if s < -v.warning_s {
            Phase::Quiet
        } else if s < 0.0 {
            Phase::Warning
        } else if s < v.steam.on.1 {
            Phase::Venting
        } else if s < v.lamps.green_at_s {
            Phase::Aftermath
        } else {
            Phase::Quiet
        }
    }

    pub fn lamp(&self) -> Lamp {
        let (v, s) = (vent(), self.s());
        if s < -v.warning_s || s >= v.lamps.green_at_s {
            Lamp::Green
        } else if s < v.lamps.red_at_s {
            Lamp::Amber
        } else {
            Lamp::Red
        }
    }

    pub fn steam(&self) -> bool {
        within(vent().steam.on, self.s())
    }

    /// The gallery blast doors (0 open, 1 shut).
    pub fn gallery_doors(&self) -> f32 {
        let v = vent();
        shut(v.gallery_doors_closed, self.s(), v.door_slide_s)
    }

    /// The water's surface in the Coolant Galleries (design z).
    pub fn gallery_water_z(&self) -> f32 {
        let f = &vent().gallery_flood;
        f.low_z + (f.high_z - f.low_z) * swell(f.rise, f.fall, self.s())
    }

    pub fn surge(&self) -> bool {
        within(vent().surge.on, self.s())
    }

    /// The Outfall Slot's grille at the Core Hall (0 open, 1 shut).
    pub fn outfall_grille(&self) -> f32 {
        let v = vent();
        shut(v.outfall_grille_closed, self.s(), v.door_slide_s)
    }

    /// How far the river stands over its normal level (metres).
    pub fn river_rise(&self) -> f32 {
        let r = &vent().river;
        r.rise_m * swell(r.rise, r.fall, self.s())
    }

    /// Whether the Ford can be waded.
    pub fn ford_open(&self) -> bool {
        self.river_rise() < vent().river.ford_shut_m
    }

    /// Whether extract X4 (the Drain Adit) is open.
    pub fn adit_open(&self) -> bool {
        !within(vent().adit_shut, self.s())
    }

    /// The intake tunnel's doors (0 open, 1 shut): open in the dry window only.
    pub fn intake_doors(&self) -> f32 {
        let v = vent();
        1.0 - open_in(v.dry_window, self.s(), v.door_slide_s)
    }

    /// The gates' lamps flash: the refill is coming.
    pub fn refill_warning(&self) -> bool {
        let (v, s) = (vent(), self.s());
        s >= v.refill_warn_s && s < v.refill_at_s
    }

    /// The Cask Vault's blast door (0 open, 1 shut) when nobody used the key.
    pub fn vault_door(&self) -> f32 {
        let v = vent();
        1.0 - open_in(v.vault_open, self.s(), v.door_slide_s)
    }

    pub fn black_start_locked(&self) -> bool {
        within(vent().black_start_locked, self.s())
    }
}

/// How open a door that is open in `w` is (sliding as [`shut`]).
fn open_in(w: Window, s: f32, slide: f32) -> f32 {
    shut(w, s, slide)
}

/// What the water and the steam do to a player at a design point (feet) at one moment: the game's hookup reads it
/// (BUILD_NOTES "Requests": wading, currents, damage, steam that blocks sight).
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Hazard {
    /// Water over the feet (metres): over the waist ([`super::data::Flood::wade_depth_m`]) means half speed, no
    /// sprint, slide or jet.
    pub water_depth: f32,
    /// A current (design metres a second).
    pub current: Vec2,
    /// Damage a second (shield first).
    pub hp_s: f32,
    /// Inside steam (sight blocked like smoke).
    pub steam: bool,
}

/// The steam stacks: six on the dam face, two in the Turbine Hall's yard (x, y, z of the jet's foot) and the jets'
/// core radius.
pub const STEAM_STACKS: [(f32, f32, f32); 8] = [
    (510.0, 724.0, 40.0),
    (526.0, 724.0, 40.0),
    (542.0, 724.0, 40.0),
    (558.0, 724.0, 40.0),
    (574.0, 724.0, 40.0),
    (590.0, 724.0, 40.0),
    (514.0, 664.0, 2.0),
    (590.0, 664.0, 2.0),
];
pub const STEAM_CORE_M: f32 = 3.0;
pub const STEAM_CLOUD_M: f32 = 22.0;

/// The hazards at design point `p` (feet) at `t`.
pub fn hazard_at(schedule: &Schedule, t: f32, p: Vec3) -> Hazard {
    let v = vent();
    let st = VentState::at(schedule, t);
    let mut h = Hazard::default();
    let pp = Vec2::new(p.x, p.y);
    // the galleries
    let g = terrain::PADS.iter().find(|p| p.name == "galleries").expect("the galleries' pad");
    if pp.x >= g.r[0] && pp.x <= g.r[2] && pp.y >= g.r[1] && pp.y <= g.r[3] {
        let depth = st.gallery_water_z() - p.z;
        if depth > 0.0 {
            h.water_depth = depth;
            if depth > 1.7 {
                h.hp_s += v.gallery_flood.head_hp_s;
            }
        }
    }
    // the surge down the Outfall Slot
    if st.surge() {
        let slot = terrain::cuts().iter().find(|c| c.name == "outfall_slot").expect("the outfall slot");
        let pts: Vec<Vec2> = slot.pts.iter().map(|q| q.0).collect();
        let (d, i, _) = super::geo::polyline_nearest(pp, &pts);
        if d <= slot.pts[i].2 + 0.5 {
            h.water_depth = h.water_depth.max(v.surge.depth_m);
            h.current += (pts[i + 1] - pts[i]).normalize_or_zero() * v.surge.current_mps;
            h.hp_s += v.surge.hp_s;
        }
    }
    // the river from the Turbine Hall's tailrace south (only its rise is the clock's; the river itself is the art's)
    let gp = super::geo::gorge_pos(pp);
    if pp.y < terrain::TAILRACE_Y && gp.d.abs() < terrain::RIVER_HALF {
        let surface = terrain::water_z(gp.u) + st.river_rise();
        if p.z < surface {
            h.water_depth = h.water_depth.max(surface - p.z);
            if !st.ford_open() {
                let (_, dir) = super::geo::gorge_point(gp.u, 0.0);
                h.current += dir * v.river.ford_current_mps;
            }
        }
    }
    // the intake tunnel's refill: from refill_at_s until the tunnel's next dry window
    let tunnel = HOLES.iter().find(|h| h.name == "intake_tunnel").expect("the intake tunnel");
    let s = st.s.unwrap_or(-1.0e6);
    if tunnel.contains(pp.x, pp.y) && p.z < tunnel.floor(pp.x, pp.y) + tunnel.height && !within(v.dry_window, s) && s >= v.refill_at_s - 5.0 && s < v.refill_at_s + 15.0 {
        h.water_depth = tunnel.height;
        h.current += Vec2::X * 3.0;
        h.hp_s += v.refill_hp_s;
    }
    // the steam
    if st.steam() {
        for (x, y, z) in STEAM_STACKS {
            let d = Vec3::new(p.x - x, p.y - y, 0.0).length();
            if p.z > z - 2.0 && p.z < z + 30.0 && d < STEAM_CLOUD_M {
                h.steam = true;
                if d < STEAM_CORE_M {
                    h.hp_s += v.steam.core_hp_s;
                }
            }
        }
    }
    h
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn vents_come_every_period_and_purge_moves_them() {
        let v = vent();
        let plain = Schedule::default();
        let vs = plain.vents(2100.0);
        assert_eq!(vs[0], v.first_at_s);
        assert!(vs.windows(2).all(|w| (w[1] - w[0] - v.period_s).abs() < 1e-3));
        assert_eq!(vs.len(), 6, "{vs:?}");
        // a PURGE at 400 (vent 240, next at 600) brings the next vent to 460, and the clock runs on from there
        let p = Schedule { purges: vec![400.0] };
        assert!(plain.accepts(400.0));
        assert_eq!(&p.vents(1000.0), &[240.0, 460.0, 820.0]);
        // not within 120 s of a vent, not in a warning, once a cycle
        assert!(!plain.accepts(300.0));
        assert!(!plain.accepts(560.0));
        assert!(!p.accepts(401.0));
        // before the first vent it is allowed
        assert!(plain.accepts(20.0));
        assert_eq!(Schedule { purges: vec![20.0] }.vents(100.0), vec![80.0]);
    }

    #[test]
    fn the_phase_follows_the_clock() {
        let sc = Schedule::default();
        assert_eq!(sc.phase(100.0), None);
        assert_eq!(VentState::at(&sc, 100.0).phase(), Phase::Quiet);
        assert_eq!(sc.phase(200.0), Some(-40.0));
        let at = |t| VentState::at(&sc, t);
        assert_eq!(at(200.0).phase(), Phase::Warning);
        assert_eq!(at(200.0).lamp(), Lamp::Amber);
        assert_eq!(at(230.0).lamp(), Lamp::Red);
        assert_eq!(at(245.0).phase(), Phase::Venting);
        assert!(at(245.0).steam());
        assert_eq!(at(300.0).phase(), Phase::Aftermath);
        assert_eq!(at(360.0).lamp(), Lamp::Green);
        assert_eq!(sc.phase(539.0), Some(299.0));
        assert_eq!(sc.phase(541.0), Some(-59.0));
        assert!(sc.horn_between(179.0, 181.0) && !sc.horn_between(181.0, 209.0) && sc.horn_between(229.0, 231.0));
        assert!(sc.flotsam_between(334.0, 336.0) && !sc.flotsam_between(336.0, 600.0));
    }

    #[test]
    fn doors_and_water_follow_their_windows() {
        let sc = Schedule::default();
        let at = |s: f32| VentState::at(&sc, 240.0 + s);
        // the gallery doors shut at the vent and open after 70 s
        assert_eq!(at(-1.0).gallery_doors(), 0.0);
        assert_eq!(at(5.0).gallery_doors(), 1.0);
        assert_eq!(at(69.0).gallery_doors(), 1.0);
        assert_eq!(at(75.0).gallery_doors(), 0.0);
        // the galleries flood only while their doors are shut, and drain before they open
        let f = &vent().gallery_flood;
        for k in 0..400 {
            let s = -60.0 + k as f32 * 0.5;
            if at(s).gallery_water_z() > f.low_z + 0.01 {
                assert_eq!(at(s).gallery_doors(), 1.0, "water at s {s} with the doors open");
            }
        }
        assert!((at(30.0).gallery_water_z() - f.high_z).abs() < 1e-4);
        // the Ford shuts while the river is high, about 80 s a vent; the adit with it
        let shut_s = (0..3600).filter(|k| !at(*k as f32 * 0.1 - 60.0).ford_open()).count() as f32 * 0.1;
        assert!((60.0..100.0).contains(&shut_s), "the Ford is shut {shut_s} s a vent");
        assert!(at(5.0).adit_open() && !at(50.0).adit_open() && at(130.0).adit_open());
        // the dry window opens the intake tunnel and the vault; both shut again before the refill
        assert_eq!(at(0.0).intake_doors(), 1.0);
        assert_eq!(at(50.0).intake_doors(), 0.0);
        assert_eq!(at(50.0).vault_door(), 0.0);
        let v = vent();
        assert!(v.dry_window.1 + v.door_slide_s <= v.refill_at_s);
        assert_eq!(at(v.refill_at_s).intake_doors(), 1.0);
        // the surge runs while the grille is shut
        assert!(v.surge.on.0 >= v.outfall_grille_closed.0 + v.door_slide_s && v.surge.on.1 <= v.outfall_grille_closed.1);
        assert!(at(10.0).black_start_locked() && !at(70.0).black_start_locked());
    }

    #[test]
    fn hazards_are_where_the_clock_puts_them() {
        let sc = Schedule::default();
        // in the galleries' floor at 30 s after the vent: over the head
        let h = hazard_at(&sc, 270.0, Vec3::new(550.0, 686.0, -6.0));
        assert!(h.water_depth > 6.0 && h.hp_s > 0.0, "{h:?}");
        assert_eq!(hazard_at(&sc, 100.0, Vec3::new(550.0, 686.0, -6.0)).water_depth, 0.0);
        // steam at a stack's foot during the vent only
        let (x, y, z) = STEAM_STACKS[0];
        assert!(hazard_at(&sc, 245.0, Vec3::new(x, y, z)).steam);
        assert!(!hazard_at(&sc, 300.0, Vec3::new(x, y, z)).steam);
    }
}
