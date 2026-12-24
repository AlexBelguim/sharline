//! The ship's power (`game/assets/data/new_maps/hullfall_power.ron`, design/maps/colony_wreck/POWER.md): a lever a section.
//! Everything here is a pure function of the raid time and the raid's switch log, which the host keeps and every client
//! gets, so all agree on which lamps burn and which locks are open.

use super::geom::Frame;
use super::land::{frame, ground};
use super::parts::{Find, Part};
use glam::Vec3;
use serde::Deserialize;
use std::sync::OnceLock;
use vetf_sim::raid::riders::Mover;
use vetf_sim::raid::switches::{SwitchDef, SwitchKind, SwitchLog};

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PowerData {
    pub hold_s: f32,
    pub radius_m: f32,
    pub cooldown_s: f32,
    pub run_s: f32,
    pub unlock_s: f32,
    pub spread_mps: f32,
    pub flicker_s: f32,
    pub horn: Horn,
    pub lamps: Lamps,
    pub fill: Vec<Fill>,
    pub sections: Vec<Section>,
}

/// Lamplight thrown back in a hall, while its section has power.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct Fill {
    pub part: Part,
    /// In the part's own frame.
    pub at: Vec3,
    pub reach_m: f32,
    /// Its strength (lm).
    pub lm: f32,
}

/// How much stronger the ship's own lamps burn than a work lamp of the same kind.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct Lamps {
    /// Along the galleries: the lamps whose reach (m) is within `gallery_m`.
    pub gain: f32,
    pub gallery_m: (f32, f32),
    /// High over a hall: a reach over `high_m`; their light carries `high_reach` times as far.
    pub high_m: f32,
    pub high_gain: f32,
    pub high_reach: f32,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Horn {
    pub sound: String,
    pub near: f32,
    pub far: f32,
    pub fades_over_m: f32,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Section {
    pub id: String,
    pub name: String,
    pub lever: Part,
    pub parts: Vec<Part>,
    pub locked: (u32, u32),
}

pub fn data() -> &'static PowerData {
    static D: OnceLock<PowerData> = OnceLock::new();
    D.get_or_init(|| {
        ron::from_str(include_str!("../../../../../assets/data/new_maps/hullfall_power.ron"))
            .unwrap_or_else(|e| panic!("hullfall_power.ron: {e}"))
    })
}

/// A section's power at one moment (raid seconds).
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Power {
    /// Since when it has been lit, or `None` while it is dark.
    pub lit: Option<f32>,
    /// When it last went dark after being lit.
    pub died: Option<f32>,
    /// When it first got power.
    pub first: Option<f32>,
}

impl Section {
    /// The lever's switch id.
    pub fn switch(&self) -> String {
        format!("power_{}", self.id)
    }

    /// Where the lever's handle is, and which way it looks (design frame).
    pub fn handle(&self) -> (Vec3, Vec3) {
        let f = frame(self.lever);
        let l = self.lever.data().loot.iter().find(|l| l.kind == LEVER);
        let l = l.unwrap_or_else(|| panic!("{} has no lever", self.lever.name()));
        (f.p(l.at), f.dir(out_of(l)))
    }

    pub fn power(&self, log: &SwitchLog, t: f32) -> Power {
        let run = data().run_s;
        let mut p = Power::default();
        let id = self.switch();
        for e in log.presses(&id, t) {
            match p.lit {
                Some(since) if e.at_s < since + run => {
                    p.lit = None;
                    p.died = Some(e.at_s);
                }
                _ => {
                    p.lit = Some(e.at_s);
                    p.first = p.first.or(Some(e.at_s));
                }
            }
        }
        if let Some(since) = p.lit.filter(|s| t >= s + run) {
            p.lit = None;
            p.died = Some(since + run);
        }
        p
    }

    /// Whether its electric locks have opened (they stay open in the dark).
    pub fn unlocked(&self, log: &SwitchLog, t: f32) -> bool {
        self.power(log, t).first.is_some_and(|s| t >= s + data().unlock_s)
    }
}

impl Power {
    /// How bright a lamp `far` metres from the lever burns at `t` (0 to 1): it stutters, then holds; when the power
    /// goes it dies in the same order. `lamp`: any number of its own.
    pub fn lamp(&self, t: f32, far: f32, lamp: u32) -> f32 {
        let d = data();
        let own = (lamp.wrapping_mul(2_654_435_761) >> 16) as f32 / 65_536.0;
        let late = far / d.spread_mps + own * 0.5;
        match (self.lit, self.died) {
            (Some(on), _) => {
                let s = (t - on - late) / d.flicker_s;
                match s {
                    s if s < 0.0 => 0.0,
                    s if s >= 1.0 => 1.0,
                    // three catches, each longer than the one before
                    s => {
                        if [(0.0, 0.10), (0.25, 0.45), (0.60, 0.95)].iter().any(|&(a, b)| (a..b).contains(&s)) {
                            0.35 + 0.5 * s
                        } else {
                            0.04
                        }
                    }
                }
            }
            (None, Some(off)) if t < off + late => 1.0,
            _ => 0.0,
        }
    }
}

/// The kind of [`Find`] a lever is, and what the kinds behind an electric lock begin with.
const LEVER: &str = "lever";
const LOCKED: &str = "pw_";

impl Find {
    /// A power lever: worked, not searched.
    pub fn is_lever(&self) -> bool {
        self.kind == LEVER
    }

    /// What it is behind its electric lock, if it has one.
    pub fn behind_lock(&self) -> Option<&str> {
        self.kind.strip_prefix(LOCKED)
    }
}

fn out_of(f: &Find) -> Vec3 {
    let a = f.yaw_deg.to_radians();
    Vec3::new(a.cos(), a.sin(), 0.0)
}

/// The levers, as the raid's switches.
pub fn switches() -> Vec<SwitchDef> {
    let d = data();
    d.sections
        .iter()
        .map(|s| {
            let (at, front) = s.handle();
            // the floor before it: the deck a handle's height under it, or the ground if that is higher
            let p = at + front.with_z(0.0).normalize_or(Vec3::X) * 0.6;
            let z = (at.z - HANDLE_Z).max(ground(p.truncate()));
            let mut w = SwitchDef::new(
                &s.switch(),
                &s.name,
                "Throw the lever",
                (p.x, p.y, z),
                d.radius_m,
                d.hold_s,
                SwitchKind::Button,
            );
            w.cooldown_s = d.cooldown_s;
            w
        })
        .collect()
}

/// How high the handle is on its board (m).
const HANDLE_Z: f32 = 1.08;

/// The section that lights `part`.
pub fn section_of(part: Part) -> Option<(usize, &'static Section)> {
    data().sections.iter().enumerate().find(|(_, s)| s.parts.contains(&part))
}

/// What a locked place's spot id holds between its area and its number.
pub fn mark(section: &Section) -> String {
    format!("_pw_{}_", section.id)
}

fn stays(p: Vec3, _: f32, _: &SwitchLog) -> Vec3 {
    p
}

fn open<const I: usize>(t: f32, log: &SwitchLog) -> bool {
    data().sections.get(I).is_none_or(|s| s.unlocked(log, t))
}

/// The electric lock on a loot spot: the host refuses to open it until its section has had power.
pub fn lock_of(spot: &str) -> Option<Mover> {
    const OPEN: [fn(f32, &SwitchLog) -> bool; 8] =
        [open::<0>, open::<1>, open::<2>, open::<3>, open::<4>, open::<5>, open::<6>, open::<7>];
    let i = data().sections.iter().position(|s| spot.contains(&mark(s)))?;
    Some(Mover { name: "power", carried: stays, openable: OPEN[i] })
}

/// How far `at` (in the part's own frame) is from its section's lever (m).
pub fn from_lever(section: &Section, f: &Frame, at: Vec3) -> f32 {
    f.p(at).distance(section.handle().0)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn thrown(s: &Section, at: &[f32]) -> SwitchLog {
        let def = switches().into_iter().find(|d| d.id == s.switch()).unwrap();
        let mut log = SwitchLog::default();
        at.iter().for_each(|&t| {
            log.press(&def, t, 1, false, true).unwrap();
        });
        log
    }

    #[test]
    fn every_section_has_a_lever_and_something_it_opens() {
        let d = data();
        assert!(d.sections.len() <= 8, "lock_of has room for eight");
        for w in switches() {
            w.check().unwrap();
        }
        for s in &d.sections {
            assert!(s.parts.contains(&s.lever));
            let n: usize =
                s.parts.iter().map(|p| p.data().loot.iter().filter(|l| l.behind_lock().is_some()).count()).sum();
            assert!(n as u32 >= s.locked.1 && s.locked.0 <= s.locked.1, "{}: {n} locked places", s.id);
        }
    }

    #[test]
    fn a_throw_lights_it_a_second_one_or_time_darkens_it_and_what_opened_stays_open() {
        let d = data();
        let s = &d.sections[0];
        let log = thrown(s, &[100.0]);
        assert_eq!(s.power(&log, 99.0), Power::default());
        assert_eq!(s.power(&log, 101.0).lit, Some(100.0));
        assert!(!s.unlocked(&log, 100.0 + d.unlock_s - 0.1) && s.unlocked(&log, 100.0 + d.unlock_s));
        let end = 100.0 + d.run_s;
        assert_eq!((s.power(&log, end).lit, s.power(&log, end).died), (None, Some(end)));
        assert!(s.unlocked(&log, end + 50.0));
        // pushed back, thrown again, and once more after it ran out by itself
        let log = thrown(s, &[100.0, 120.0, 140.0, 141.0 + d.run_s]);
        assert_eq!(s.power(&log, 130.0).lit, None);
        assert_eq!(s.power(&log, 150.0).lit, Some(140.0));
        assert_eq!(s.power(&log, 142.0 + d.run_s).lit, Some(141.0 + d.run_s));
        // nobody else's section
        assert!(d.sections[1..].iter().all(|o| o.power(&log, 150.0) == Power::default()));
    }

    #[test]
    fn the_light_runs_away_from_the_lever() {
        let p = Power { lit: Some(10.0), died: None, first: Some(10.0) };
        assert_eq!(p.lamp(10.0, 40.0, 3), 0.0);
        assert!(p.lamp(12.0, 5.0, 3) == 1.0 && p.lamp(12.0, 60.0, 3) == 0.0);
        assert_eq!(p.lamp(30.0, 60.0, 3), 1.0);
        let p = Power { lit: None, died: Some(50.0), first: Some(10.0) };
        assert!(p.lamp(50.5, 60.0, 3) == 1.0 && p.lamp(60.0, 60.0, 3) == 0.0);
    }

    #[test]
    fn a_lock_opens_with_its_own_section() {
        let d = data();
        for (i, s) in d.sections.iter().enumerate() {
            let m = lock_of(&format!("hl_hub{}3", mark(s))).unwrap();
            let log = thrown(s, &[20.0]);
            assert!(!(m.openable)(19.0, &log) && (m.openable)(20.0 + d.unlock_s, &log));
            let other = thrown(&d.sections[(i + 1) % d.sections.len()], &[20.0]);
            assert!(!(m.openable)(200.0, &other), "{}", s.id);
        }
        assert!(lock_of("hl_hub_12").is_none());
    }

    #[test]
    fn the_horn_is_heard_everywhere() {
        let h = &data().horn;
        assert!(h.near >= h.far && h.far > 0.1 && h.fades_over_m > 0.0);
    }
}
