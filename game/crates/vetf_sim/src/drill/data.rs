//! `range_modes.ron`: the drills, behaviours, bands, difficulties, scoring, run rules, the grenade yard, the holo boards
//! and the HUD counter (see the file's comments and `design/systems/RANGE_MODES.md`).

use super::stations::StationKind;
use crate::throwable::ThrowKit;
use serde::Deserialize;

/// `range_modes.ron`.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct RangeModesFile {
    pub bands: Vec<Band>,
    pub custom: CustomBand,
    pub behaviours: Vec<BehaviourDef>,
    pub difficulties: Vec<Difficulty>,
    pub drills: Vec<DrillDef>,
    pub run: RunRules,
    pub yard: YardSpec,
    pub board: BoardSpec,
    pub hud: HudSpec,
    pub console: ConsoleSpec,
}

/// A distance band: a target's distance from the station's stand point, along its downrange direction (m).
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct Band {
    pub id: String,
    pub name: String,
    pub min_m: f32,
    pub max_m: f32,
}

/// CUSTOM: the MIN and MAX steppers' step and limits (m).
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
pub struct CustomBand {
    pub step_m: f32,
    pub min_m: f32,
    pub max_m: f32,
}

/// How a target bot moves.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct BehaviourDef {
    pub id: String,
    pub name: String,
    pub motion: MotionSpec,
}

/// A behaviour's numbers (before the difficulty's speed).
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub enum MotionSpec {
    Static,
    /// A-D strafing across the shooter's view: legs within `leg_m`, at up to `speed_mps`, a pause within `pause_s`
    /// between legs, never more than `max_offset_m` from its spot.
    Strafe {
        speed_mps: f32,
        leg_m: (f32, f32),
        pause_s: (f32, f32),
        max_offset_m: f32,
    },
    /// Behind a cover panel: hidden `hide_m` behind its edge, out `out_m` past it at `speed_mps`; holds and waits.
    Peek {
        out_m: f32,
        hide_m: f32,
        speed_mps: f32,
        hold_s: (f32, f32),
        hide_s: (f32, f32),
        cover_w_m: f32,
        cover_h_m: f32,
    },
    /// Rises out of the ground in `rise_s`, holds, sinks `sink_m` in `rise_s`, waits.
    Popup {
        rise_s: f32,
        hold_s: (f32, f32),
        hide_s: (f32, f32),
        sink_m: f32,
    },
    /// One of these behaviours, rolled per bot.
    Mixed(Vec<String>),
}

/// EASY / NORMAL / HARD.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct Difficulty {
    pub id: String,
    pub name: String,
    /// How long a target stays up before it escapes (a drill stretches it with `up_mult`).
    pub up_s: f32,
    /// Strafe, peek and tracking speeds.
    pub speed_mult: f32,
    /// The wait before the next spawn.
    pub gap_s: f32,
    /// Orb sizes.
    pub orb_mult: f32,
}

/// How a drill puts targets up.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Deserialize, serde::Serialize)]
pub enum DrillKind {
    /// Bots on the ground at a distance band, `at_once` at a time; a round of N (or endless).
    Targets,
    /// Gridshot: orbs on the wall's grid, `at_once` live; a hit one is replaced in another cell. Timed.
    Grid,
    /// One orb drifting across the wall; downed by its kill rule, then a new one. Timed.
    Track,
    /// One small orb at a time anywhere on the wall, each up briefly; a round of N.
    Flick,
}

impl DrillKind {
    /// Its targets are orbs on a side range's wall (not bots on the ground).
    pub fn on_wall(self) -> bool {
        self != DrillKind::Targets
    }
}

/// What downs a target.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Deserialize, serde::Serialize)]
pub enum KillRule {
    /// Any hit.
    AnyHit,
    /// A head hit downs it at once; body hits never do (they count as hits, and it stays up).
    Headshot,
    /// This many hits anywhere.
    Hits(u16),
    /// A player's damage and health through the setup's armor tier (0 = no shield tank, 1-4 the deathmatch tiers): it goes
    /// down when a player would die.
    Player,
}

/// A drill.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct DrillDef {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub blurb: String,
    pub kind: DrillKind,
    /// The station kinds that offer it.
    pub on: Vec<StationKind>,
    /// Round sizes offered (0 = endless), the first the default. Empty for a timed drill.
    #[serde(default)]
    pub rounds: Vec<u16>,
    /// A timed drill's lengths (s), the first the default. Empty for a round.
    #[serde(default)]
    pub times_s: Vec<f32>,
    /// Targets up together.
    #[serde(default = "one")]
    pub at_once: u8,
    pub kill: KillRule,
    /// The default armor tier of a [`KillRule::Player`] target (0 = no shield tank).
    #[serde(default)]
    pub armor: u8,
    /// Bands offered (ids), the first the default.
    #[serde(default)]
    pub bands: Vec<String>,
    /// CUSTOM min-max offered too.
    #[serde(default)]
    pub custom_band: bool,
    /// Behaviours offered (ids), the first the default.
    #[serde(default)]
    pub behaviours: Vec<String>,
    /// A target up for the difficulty's `up_s` x `up_mult` escapes.
    #[serde(default)]
    pub escape: bool,
    #[serde(default = "one_f")]
    pub up_mult: f32,
    /// The drill's gun (a weapons.ron id), put on at START unless the player turns it off.
    #[serde(default)]
    pub gun: Option<String>,
    /// Orb radius (m) before the difficulty's `orb_mult`.
    #[serde(default)]
    pub orb_m: f32,
    /// Gridshot: columns x rows on the wall.
    #[serde(default)]
    pub grid: (u8, u8),
    /// Tracking: the orb's speed across the wall (m/s) before the difficulty's `speed_mult`.
    #[serde(default)]
    pub track_mps: f32,
    /// A random wait (s, from .. to) before each target instead of the difficulty's gap, the first one too (the
    /// reaction drill: no rhythm to anticipate).
    #[serde(default)]
    pub delay_s: Option<(f32, f32)>,
    /// Flicks: the share of the wall (around its centre) the orbs appear on (1: all of it).
    #[serde(default = "one_f")]
    pub wall_share: f32,
    pub score: ScoreRule,
}

fn one() -> u8 {
    1
}

fn one_f() -> f32 {
    1.0
}

/// Above 0 (and so not NaN).
fn above_zero(x: f32) -> bool {
    x > 0.0
}

impl DrillDef {
    /// Offered at a station of this kind.
    pub fn offered_on(&self, kind: StationKind) -> bool {
        self.on.contains(&kind)
    }

    /// A timed drill (gridshot, tracking), not a round of N.
    pub fn timed(&self) -> bool {
        !self.times_s.is_empty()
    }
}

/// A drill's points (see [`ScoreRule::total`]).
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
pub struct ScoreRule {
    pub kill: i32,
    pub head_kill: i32,
    pub hit: i32,
    pub escape: i32,
    /// A kill within this long of its target's spawn (s) earns these extra points.
    pub fast: Option<(f32, i32)>,
    /// The points are weighted by accuracy: x (0.5 + 0.5 x hits / shots).
    pub accuracy: bool,
}

/// A run's rules.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
pub struct RunRules {
    /// The countdown before a run (s).
    pub countdown_s: f32,
    /// How long a downed target stays (fading) before it goes (s).
    pub down_s: f32,
    /// The owner further than this from the station's stand point (m) ...
    pub abandon_m: f32,
    /// ... for this long (s) ends the run.
    pub abandon_s: f32,
    /// At most this many targets up at once on one station.
    pub max_targets: u8,
    /// A bot spawns at least this far in from its area's sides (m); a peeker needs its peek plus this on its side.
    pub spawn_margin_m: f32,
    /// A bot on a pad strafes no further than this either side of it (m).
    pub pad_room_m: f32,
    /// Magazines a downed target refills for its shooter (as a kill does in a match).
    pub kill_refill_mags: u8,
}

/// The grenade yard.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
pub struct YardSpec {
    /// Throwables are topped up to this inside the yard.
    pub kit: ThrowKit,
    /// The dummies' default armor tier.
    pub armor: u8,
    /// A downed dummy stands again after this long (s).
    pub reset_s: f32,
    /// Hits each dummy's readout shows.
    pub lines: u8,
    /// A dummy is in smoke (gas) when this high over its feet is (m).
    pub chest_m: f32,
    /// Readouts show within this of the camera (m) ...
    pub readout_m: f32,
    /// ... this high over a dummy's feet (m).
    pub readout_up_m: f32,
}

/// The holo boards' look.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
pub struct BoardSpec {
    /// Texture pixels per metre of board ...
    pub px_per_m: f32,
    /// ... at most this many pixels wide.
    pub max_px: u32,
    /// Boards draw within this of the camera (m).
    pub draw_m: f32,
    /// The text's teal (sRGB hex), and the dim lines'.
    pub ink: u32,
    pub dim: u32,
    /// The dark glass behind the text.
    pub glass_alpha: f32,
    /// A faint dark line every this many pixels, at this alpha.
    pub scanline_px: f32,
    pub scanline_alpha: f32,
    /// The flicker's depth, idle and while a run is live (0..1).
    pub flicker: f32,
    pub flicker_live: f32,
    /// The panel's emissive strength.
    pub glow: f32,
}

/// The HUD counter.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
pub struct HudSpec {
    /// Its top, under the top of the screen (px at 1080p).
    pub top_px: f32,
    /// How long a finished run's results stay on it (s).
    pub done_hold_s: f32,
}

/// The station consoles' look and size (`range_modes.ron` `console`).
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
pub struct ConsoleSpec {
    /// The screen (m), and its slope from flat (degrees: 90 is upright).
    pub screen_w_m: f32,
    pub screen_h_m: f32,
    pub tilt_deg: f32,
    /// The dark frame round the screen, and the housing's depth behind it (m).
    pub bezel_m: f32,
    pub housing_d_m: f32,
    /// A floor (a bench) within this under the housing: it stands on it; further: on a column (m).
    pub on_bench_m: f32,
    /// The column's width, and its foot's width, depth and height (m).
    pub stand_w_m: f32,
    pub foot: (f32, f32, f32),
    /// The screen texture's pixels per metre, the screen's brightness, how far it redraws (m).
    pub px_per_m: f32,
    pub glow: f32,
    pub draw_m: f32,
    /// Colours (sRGB hex): cream panels, the dark frame, the teal accent, the screen's glass, ink, dim ink, a hovered
    /// item's fill.
    pub cream: u32,
    pub frame: u32,
    pub accent: u32,
    pub glass: u32,
    pub ink: u32,
    pub dim: u32,
    pub hover: u32,
}

const EMBEDDED: &str = include_str!("../../../../assets/data/range_modes.ron");

impl RangeModesFile {
    /// The copy compiled into the binary (checked by tests).
    pub fn embedded() -> Self {
        Self::parse(EMBEDDED).expect("game/assets/data/range_modes.ron is valid")
    }

    /// Parse and check `range_modes.ron`'s text.
    pub fn parse(text: &str) -> Result<Self, String> {
        let f: RangeModesFile = ron::from_str(text).map_err(|e| format!("range_modes.ron: {e}"))?;
        f.validate()?;
        Ok(f)
    }

    pub fn band(&self, id: &str) -> Option<&Band> {
        self.bands.iter().find(|b| b.id == id)
    }

    pub fn behaviour(&self, id: &str) -> Option<&BehaviourDef> {
        self.behaviours.iter().find(|b| b.id == id)
    }

    pub fn difficulty(&self, id: &str) -> Option<&Difficulty> {
        self.difficulties.iter().find(|d| d.id == id)
    }

    pub fn drill(&self, id: &str) -> Option<&DrillDef> {
        self.drills.iter().find(|d| d.id == id)
    }

    /// The drills a station of `kind` offers, in the file's order.
    pub fn drills_on(&self, kind: StationKind) -> impl Iterator<Item = &DrillDef> {
        self.drills.iter().filter(move |d| d.offered_on(kind))
    }

    pub fn validate(&self) -> Result<(), String> {
        let err = |m: String| Err(format!("range_modes.ron: {m}"));
        let ok_range = |(a, b): (f32, f32)| a.is_finite() && b.is_finite() && a >= 0.0 && b >= a;
        let c = &self.custom;
        if !(c.step_m > 0.0 && c.min_m > 0.0 && c.max_m > c.min_m) {
            return err("custom: step_m and min_m above 0, max_m above min_m".into());
        }
        if self.bands.is_empty() || self.difficulties.is_empty() || self.drills.is_empty() {
            return err("bands, difficulties and drills must not be empty".into());
        }
        for b in &self.bands {
            if !(b.min_m > 0.0 && b.max_m > b.min_m && b.max_m.is_finite()) {
                return err(format!("band {}: 0 < min_m < max_m", b.id));
            }
        }
        for b in &self.behaviours {
            let good = match &b.motion {
                MotionSpec::Static => true,
                MotionSpec::Strafe { speed_mps, leg_m, pause_s, max_offset_m } => {
                    *speed_mps > 0.0 && ok_range(*leg_m) && leg_m.0 > 0.0 && ok_range(*pause_s) && *max_offset_m > 0.0
                }
                MotionSpec::Peek { out_m, hide_m, speed_mps, hold_s, hide_s, cover_w_m, cover_h_m } => {
                    *out_m > 0.0
                        && *hide_m > 0.0
                        && *speed_mps > 0.0
                        && ok_range(*hold_s)
                        && ok_range(*hide_s)
                        && *cover_w_m > 0.0
                        && *cover_h_m > 0.0
                }
                MotionSpec::Popup { rise_s, hold_s, hide_s, sink_m } => {
                    *rise_s > 0.0 && ok_range(*hold_s) && ok_range(*hide_s) && *sink_m > 0.0
                }
                MotionSpec::Mixed(ids) => {
                    !ids.is_empty()
                        && ids
                            .iter()
                            .all(|id| self.behaviour(id).is_some_and(|x| !matches!(x.motion, MotionSpec::Mixed(_))))
                }
            };
            if !good {
                return err(format!("behaviour {}: bad numbers, or a MIXED of unknown or mixed behaviours", b.id));
            }
        }
        for d in &self.difficulties {
            if !(d.up_s > 0.0 && d.speed_mult > 0.0 && d.gap_s >= 0.0 && d.orb_mult > 0.0) {
                return err(format!("difficulty {}: up_s, speed_mult and orb_mult above 0, gap_s 0 or more", d.id));
            }
        }
        for d in &self.drills {
            let e = |m: &str| err(format!("drill {}: {m}", d.id));
            if d.on.is_empty() {
                return e("offered nowhere (on: [])");
            }
            if d.rounds.is_empty() == d.times_s.is_empty() {
                return e("needs rounds (a round of N) or times_s (a timed drill), not both");
            }
            if d.times_s.iter().any(|t| !above_zero(*t)) {
                return e("times_s above 0");
            }
            if d.at_once == 0 || d.at_once > self.run.max_targets {
                return e("at_once from 1 to run.max_targets");
            }
            if d.armor > 4 || !above_zero(d.up_mult) {
                return e("armor 0-4, up_mult above 0");
            }
            if d.delay_s.is_some_and(|(a, b)| !(a >= 0.0 && b >= a)) || !(d.wall_share > 0.0 && d.wall_share <= 1.0) {
                return e("delay_s from 0 up, wall_share above 0 to 1");
            }
            if let KillRule::Hits(0) = d.kill {
                return e("Hits(0)");
            }
            match d.kind {
                DrillKind::Targets => {
                    if d.bands.is_empty() && !d.custom_band {
                        return e("a Targets drill offers bands or the custom one");
                    }
                    if d.behaviours.is_empty() {
                        return e("a Targets drill offers behaviours");
                    }
                    if d.on.contains(&StationKind::SideRange) || d.on.contains(&StationKind::GrenadeYard) {
                        return e("a Targets drill runs on lanes and arenas");
                    }
                }
                DrillKind::Grid | DrillKind::Track | DrillKind::Flick => {
                    if !above_zero(d.orb_m) {
                        return e("orbs need orb_m above 0");
                    }
                    if d.on.iter().any(|k| *k != StationKind::SideRange) {
                        return e("orb drills run on side ranges");
                    }
                }
            }
            if d.kind == DrillKind::Grid && (d.grid.0 as usize * d.grid.1 as usize) <= d.at_once as usize {
                return e("the grid needs more cells than orbs live");
            }
            if d.kind == DrillKind::Track && !above_zero(d.track_mps) {
                return e("tracking needs track_mps above 0");
            }
            if d.bands.iter().any(|b| self.band(b).is_none())
                || d.behaviours.iter().any(|b| self.behaviour(b).is_none())
            {
                return e("names an unknown band or behaviour");
            }
            if self.drills.iter().filter(|x| x.id == d.id).count() > 1 {
                return e("listed twice");
            }
        }
        let r = &self.run;
        if !(r.countdown_s >= 0.0
            && r.down_s >= 0.0
            && r.abandon_m > 0.0
            && r.abandon_s >= 0.0
            && r.max_targets > 0
            && r.spawn_margin_m >= 0.0
            && r.pad_room_m >= 0.0)
        {
            return err(
                "run: countdown_s, down_s, abandon_s, spawn_margin_m 0 or more; abandon_m, max_targets above 0".into(),
            );
        }
        if !(self.hud.done_hold_s >= 0.0 && self.yard.readout_up_m >= 0.0) {
            return err("hud.done_hold_s and yard.readout_up_m 0 or more".into());
        }
        let c = &self.console;
        let sizes = [c.screen_w_m, c.screen_h_m, c.bezel_m, c.housing_d_m, c.stand_w_m, c.px_per_m, c.draw_m];
        if sizes.iter().any(|v| !above_zero(*v)) || !(c.tilt_deg > 10.0 && c.tilt_deg <= 90.0) || c.on_bench_m < 0.0 {
            return err("console: sizes above 0, tilt_deg 10-90, on_bench_m 0 or more".into());
        }
        let y = &self.yard;
        if y.armor > 4 || !(y.reset_s >= 0.0 && y.chest_m > 0.0 && y.readout_m > 0.0) {
            return err("yard: armor 0-4; reset_s 0 or more; chest_m, readout_m above 0".into());
        }
        let b = &self.board;
        if !(b.px_per_m > 0.0 && b.max_px >= 64 && b.draw_m > 0.0 && (0.0..=1.0).contains(&b.glass_alpha)) {
            return err("board: px_per_m, draw_m above 0; max_px 64 or more; glass_alpha 0-1".into());
        }
        Ok(())
    }
}
