//! A station's console screen (DIRECTION_LOG 37: "concosle can be more like this"): the few options its in-world
//! screen shows, their values, and what stepping one with − / + does. Everything else is in the full menu.
//!
//! - Targets drills: DRILL, DISTANCE, BEHAVIOUR, DIFFICULTY.
//! - Timed orb drills: DRILL, TIME, DIFFICULTY; rounds of orbs: DRILL, ORBS, DIFFICULTY.
//! - The grenade yard: DUMMY ARMOR.
//!
//! Stepping wraps round; a distance band the station does not reach is skipped; a new drill starts on its defaults
//! (keeping the difficulty). Every stepped setup is one the host takes ([`super::Setup::resolve`]).

use super::data::{DrillKind, RangeModesFile};
use super::run::{BandPick, Setup};
use super::stations::{StationDef, StationGeo, StationKind};

/// An option row of a console's screen.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ConsoleRow {
    Drill,
    Distance,
    Behaviour,
    Difficulty,
    /// A round's size (a Targets drill's in the full menu; orbs here).
    Round,
    Time,
    YardArmor,
}

impl ConsoleRow {
    pub fn label(self, modes: &RangeModesFile, setup: Option<&Setup>) -> &'static str {
        match self {
            ConsoleRow::Drill => "DRILL",
            ConsoleRow::Distance => "DISTANCE",
            ConsoleRow::Behaviour => "BEHAVIOUR",
            ConsoleRow::Difficulty => "DIFFICULTY",
            ConsoleRow::Round => {
                let orbs = setup.and_then(|s| modes.drill(&s.drill)).is_some_and(|d| d.kind != DrillKind::Targets);
                if orbs { "ORBS" } else { "ROUND" }
            }
            ConsoleRow::Time => "TIME",
            ConsoleRow::YardArmor => "DUMMY ARMOR",
        }
    }
}

/// The rows a station's console shows for its setup.
pub fn console_rows(modes: &RangeModesFile, def: &StationDef, setup: Option<&Setup>) -> Vec<ConsoleRow> {
    if def.kind == StationKind::GrenadeYard {
        return vec![ConsoleRow::YardArmor];
    }
    let Some(drill) = setup.and_then(|s| modes.drill(&s.drill)) else { return vec![ConsoleRow::Drill] };
    match drill.kind {
        DrillKind::Targets => {
            vec![ConsoleRow::Drill, ConsoleRow::Distance, ConsoleRow::Behaviour, ConsoleRow::Difficulty]
        }
        _ if drill.timed() => vec![ConsoleRow::Drill, ConsoleRow::Time, ConsoleRow::Difficulty],
        _ => vec![ConsoleRow::Drill, ConsoleRow::Round, ConsoleRow::Difficulty],
    }
}

/// An armor tier's word (0: none).
pub fn armor_word(t: u8) -> String {
    if t == 0 { "NONE".into() } else { format!("T{t}") }
}

/// A row's value as the screen shows it.
pub fn row_value(modes: &RangeModesFile, row: ConsoleRow, setup: Option<&Setup>, yard_armor: u8) -> String {
    if row == ConsoleRow::YardArmor {
        return armor_word(yard_armor);
    }
    let Some(s) = setup else { return "--".into() };
    match row {
        ConsoleRow::Drill => modes.drill(&s.drill).map_or("--".into(), |d| d.name.clone()),
        ConsoleRow::Distance => match &s.band {
            BandPick::Band(b) => modes.band(b).map_or(b.to_uppercase(), |b| b.name.clone()),
            BandPick::Custom { min_m, max_m } => format!("{min_m:.0}-{max_m:.0} M"),
        },
        ConsoleRow::Behaviour => modes.behaviour(&s.behaviour).map_or("--".into(), |b| b.name.clone()),
        ConsoleRow::Difficulty => modes.difficulty(&s.difficulty).map_or("--".into(), |d| d.name.clone()),
        ConsoleRow::Round => {
            if s.round == 0 {
                "ENDLESS".into()
            } else {
                s.round.to_string()
            }
        }
        ConsoleRow::Time => format!("{:.0} S", s.time_s),
        ConsoleRow::YardArmor => armor_word(yard_armor),
    }
}

/// The next (`dir` > 0) or previous item of `items` after the one `is_current` picks, wrapping round; the first when
/// none is current.
fn cycle<T: Clone>(items: &[T], dir: i32, is_current: impl Fn(&T) -> bool) -> Option<T> {
    if items.is_empty() {
        return None;
    }
    let n = items.len() as i32;
    let i = items.iter().position(is_current).map_or(if dir >= 0 { -1 } else { 0 }, |i| i as i32);
    Some(items[((i + dir.signum()).rem_euclid(n)) as usize].clone())
}

/// A setup with one console row stepped (`dir`: -1 or +1).
pub fn step(
    modes: &RangeModesFile,
    def: &StationDef,
    geo: &StationGeo,
    setup: &Setup,
    row: ConsoleRow,
    dir: i32,
) -> Setup {
    let mut s = setup.clone();
    let Some(drill) = modes.drill(&setup.drill) else { return s };
    match row {
        ConsoleRow::Drill => {
            // The drills this station can run (a Targets drill needs a band its field reaches), the current one too.
            let ids: Vec<&str> = def
                .drill_ids(modes)
                .into_iter()
                .filter(|id| {
                    *id == setup.drill
                        || modes.drill(id).is_some_and(|d| {
                            let mut fresh = Setup::for_drill(modes, geo, d);
                            fresh.difficulty = setup.difficulty.clone();
                            fresh.resolve(modes, def, geo).is_ok()
                        })
                })
                .collect();
            if let Some(next) = cycle(&ids, dir, |id| *id == setup.drill).and_then(|id| modes.drill(id))
                && next.id != setup.drill
            {
                let mut fresh = Setup::for_drill(modes, geo, next);
                fresh.difficulty = setup.difficulty.clone();
                return fresh;
            }
        }
        ConsoleRow::Distance => {
            let fits: Vec<&String> = drill
                .bands
                .iter()
                .filter(|b| modes.band(b).is_some_and(|b| geo.band_fits(b.min_m, b.max_m).is_some()))
                .collect();
            if let Some(b) = cycle(&fits, dir, |b| setup.band == BandPick::Band((*b).clone())) {
                s.band = BandPick::Band(b.clone());
            }
        }
        ConsoleRow::Behaviour => {
            if let Some(b) = cycle(&drill.behaviours, dir, |b| *b == setup.behaviour) {
                s.behaviour = b;
            }
        }
        ConsoleRow::Difficulty => {
            let ids: Vec<&String> = modes.difficulties.iter().map(|d| &d.id).collect();
            if let Some(d) = cycle(&ids, dir, |d| **d == setup.difficulty) {
                s.difficulty = d.clone();
            }
        }
        ConsoleRow::Round => {
            if let Some(r) = cycle(&drill.rounds, dir, |r| *r == setup.round) {
                s.round = r;
            }
        }
        ConsoleRow::Time => {
            if let Some(t) = cycle(&drill.times_s, dir, |t| (t - setup.time_s).abs() < 0.01) {
                s.time_s = t;
            }
        }
        ConsoleRow::YardArmor => {}
    }
    s
}

/// The yard's armor stepped (0-4, wrapping).
pub fn step_armor(armor: u8, dir: i32) -> u8 {
    ((armor as i32 + dir.signum()).rem_euclid(5)) as u8
}
