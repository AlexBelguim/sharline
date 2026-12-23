//! The campaign's HUD in the ink-and-cel style (CAMPAIGN.md 2.3; mockup `design/ui/ink_cel/png/02_hud.png`), from the
//! replicated [`CampaignState`]:
//!
//! - **the objective tracker** ([`HudTracker`], `hud_pieces::tracker`): the mission's number and title, the stage's
//!   objectives with their state, status line and meter or clock; the optional ones under them;
//! - **world markers**: the live objectives on the compass, as pins in the world and as rings on the minimap
//!   ([`MinimapObjectives`]); never an enemy;
//! - **the beam pad's countdown** ([`HudCountdown`]);
//! - **radio subtitles**: the speaker's glyph (PELL a sky-blue disc, SPARE a crane-yellow square, CAIRN a green bar)
//!   blipping while the line types out, the name, the line; one at a time, in order;
//! - **banners** across the screen, **intel** cards, the **lead's bar** (its name and health, no number);
//! - **the down line** while your frame waits for its pod (or is beamed up), and **the debrief** at the end.
//!
//! No ammo, no shield tank, no enemy marker anywhere here.

use super::{data, mission_title};
use crate::AppState;
use crate::hud::HudSafeArea;
use crate::hud_pieces::{Countdown, HudCountdown, HudTracker, Step, StepState};
use crate::minimap::{MinimapObjectives, Objective};
use crate::settings::Action;
use crate::ui_kit::{self as kit, Face, UiFonts};
use bevy::prelude::*;
use lightyear::prelude::*;
use std::collections::VecDeque;
use vetf_net::campaign::FeedKind;
use vetf_net::*;
use vetf_sim::campaign::{
    MissionFile, MissionPhase, MissionState, ObjPhase, ObjStatus, ObjWire, Objective as MissionObjective,
    ObjectiveKind, Speaker, reaches,
};
use vetf_sim::level::Team;

pub(super) fn build(app: &mut App) {
    app.init_resource::<RadioView>().add_systems(
        Update,
        (fill_pieces, attach, read_feed, update)
            .chain()
            .before(crate::minimap::MinimapSystems)
            .run_if(in_state(AppState::InGame)),
    );
    app.add_systems(OnExit(AppState::InGame), |mut r: ResMut<RadioView>| *r = RadioView::default());
}

/// The mission this client sees, if any: its file and state (a campaign match past its lobby).
fn seen<'a>(m: &MatchState, s: Option<&'a CampaignState>) -> Option<(&'static MissionFile, &'a CampaignState)> {
    let s = s?;
    if !m.mode.is_campaign() || m.phase == MatchPhase::Lobby || s.run.mission.is_empty() {
        return None;
    }
    Some((data().mission(&s.run.mission)?, s))
}

/// A tracker line for a status.
pub fn status_line(status: ObjStatus) -> Option<&'static str> {
    Some(match status {
        ObjStatus::None => return None,
        ObjStatus::Holding => "HOLDING",
        ObjStatus::Contested => "CONTESTED",
        ObjStatus::Losing => "LOSING GROUND",
        ObjStatus::Warming => "WARMING UP",
        ObjStatus::NoOne => "NOBODY AT THE PAD · PAUSED",
        ObjStatus::Ready => "READY · STEP ON THE PAD",
        ObjStatus::Carried => "CARRIED",
        ObjStatus::Dropped => "DROPPED · PICK IT UP",
    })
}

/// "0:42".
pub fn clock(secs: f32) -> String {
    let s = secs.max(0.0).ceil() as u32;
    format!("{}:{:02}", s / 60, s % 60)
}

/// The tracker's steps: the stage's objectives that show (done, live, failed; optional ones as such), each with its
/// line and its meter, clock or count. `point` places an objective (its distance on the right).
pub fn steps(m: &MissionFile, s: &MissionState, point: &dyn Fn(usize) -> Option<Vec3>) -> Vec<Step> {
    s.stage_objectives(m)
        .filter(|(_, _, w)| w.phase != ObjPhase::Hidden)
        .map(|(i, o, w)| {
            let state = match w.phase {
                ObjPhase::Done => StepState::Done,
                _ if o.optional => StepState::Optional,
                ObjPhase::Failed => StepState::Todo,
                _ => StepState::Active,
            };
            let sub = match w.phase {
                ObjPhase::Failed => Some("FAILED".to_string()),
                ObjPhase::Blocked => Some("BLOCKED".to_string()),
                _ if w.phase.live() => status_line(w.status).map(str::to_string),
                _ => None,
            };
            Step { text: o.label.to_uppercase(), sub, state, count: count(o, &w, s), at: point(i) }
        })
        .collect()
}

/// An objective's count on the right: intel found, a clock, a meter.
fn count(o: &MissionObjective, w: &ObjWire, s: &MissionState) -> Option<String> {
    if !w.phase.live() {
        return None;
    }
    match &o.kind {
        ObjectiveKind::Intel { ids } => {
            Some(format!("{}/{}", ids.iter().filter(|i| s.intel.contains(i)).count(), ids.len()))
        }
        _ => match (w.left_s, w.meter) {
            (Some(left), _) => Some(clock(left as f32)),
            (None, m) if m > 0 => Some(format!("{} %", (w.meter() * 100.0).round() as u32)),
            _ => None,
        },
    }
}

/// The beam pad's countdown while it warms (or its window is open).
pub fn countdown(m: &MissionFile, s: &MissionState) -> Option<Countdown> {
    let defend = &data().objectives.defend;
    s.stage_objectives(m).find_map(|(_, o, w)| {
        let ObjectiveKind::DefendStation { .. } = o.kind else { return None };
        let left = w.left_s? as f32;
        if !w.phase.live() {
            return None;
        }
        let place = o.marker.clone().unwrap_or_else(|| "BEAM PAD".into());
        Some(match w.status {
            ObjStatus::Ready => Countdown {
                place,
                title: "BEAM WINDOW".into(),
                line: "STEP ON THE PAD".into(),
                secs_left: left,
                total_s: defend.window_s,
            },
            _ => Countdown {
                place,
                title: "BEAM IN".into(),
                line: if w.status == ObjStatus::NoOne { "NOBODY AT THE PAD" } else { "HOLD NEAR THE PAD" }.into(),
                secs_left: left,
                total_s: defend.warm_s,
            },
        })
    })
}

/// The line while your frame is out of play.
pub fn down_line(s: &MissionState, me: u64) -> String {
    if s.beamed(me) {
        return "BEAMED UP · WAITING FOR THE SQUAD".into();
    }
    let stage = data().mission(&s.mission).and_then(|m| m.stages.get(s.stage as usize));
    if stage.is_some_and(|st| st.last_stand) {
        return "FRAME LOST".into();
    }
    match data().campaign.difficulty(s.difficulty).respawn_s {
        Some(_) => "FRAME DOWN · A NEW POD IS ON ITS WAY".into(),
        None => "FRAME DOWN · NO NEW FRAME AT THIS DIFFICULTY".into(),
    }
}

/// The debrief: its title and lines.
pub fn debrief(m: &MissionFile, s: &MissionState, hz: f32, left_s: f32) -> (String, Vec<String>) {
    let title = if s.phase == MissionPhase::Won { "MISSION COMPLETE" } else { "MISSION FAILED" };
    let mut lines = vec![format!("{} · {}", mission_title(m), s.difficulty.label().to_uppercase())];
    for (i, (_, o)) in m.objectives().enumerate() {
        let w = s.objectives.get(i).copied().unwrap_or_default();
        let mark = match w.phase {
            ObjPhase::Done => "DONE",
            ObjPhase::Failed => "FAILED",
            _ if o.optional => "MISSED",
            _ => "—",
        };
        let opt = if o.optional { " (OPTIONAL)" } else { "" };
        lines.push(format!("{}{opt} · {mark}", o.label.to_uppercase()));
    }
    let intel: usize =
        m.intel.len() + m.objectives().filter(|(_, o)| matches!(o.kind, ObjectiveKind::Carry { .. })).count();
    lines.push(format!("INTEL · {} FOUND", s.intel.len().min(intel.max(s.intel.len()))));
    if let Some(end) = s.end_tick {
        lines.push(format!("TIME · {}", clock(end.saturating_sub(s.start_tick) as f32 / hz.max(1.0))));
    }
    lines.push(format!("FRAMES LOST · {}", s.deaths));
    lines.push(format!("BACK TO THE LOBBY IN {}", clock(left_s)));
    (title.to_string(), lines)
}

/// The tracker, the countdown and the markers, from the mission (or cleared without one).
#[allow(clippy::type_complexity)]
fn fill_pieces(
    matches: Query<(&MatchState, Option<&CampaignState>)>,
    players: Query<(&PlayerId, &PlayerMove)>,
    mut tracker: ResMut<HudTracker>,
    mut countdown_res: ResMut<HudCountdown>,
    mut objectives: ResMut<MinimapObjectives>,
    mut had: Local<bool>,
) {
    let Some((mf, s)) = matches.iter().next().and_then(|(m, s)| seen(m, s)) else {
        if *had {
            *had = false;
            *tracker = HudTracker::default();
            countdown_res.0 = None;
            objectives.0.clear();
        }
        return;
    };
    *had = true;
    let squad = |id: u64| players.iter().find(|(p, _)| p.0 == id).map(|(_, mv)| mv.0.pos);
    let point = |i: usize| s.run.objective_point(mf, i, &squad);
    let want = HudTracker { title: Some(mission_title(mf)), steps: steps(mf, &s.run, &point) };
    if *tracker != want {
        *tracker = want;
    }
    let c = if s.run.over() { None } else { countdown(mf, &s.run) };
    if countdown_res.0 != c {
        countdown_res.0 = c;
    }
    let marks: Vec<Objective> = if s.run.over() {
        Vec::new()
    } else {
        s.run
            .stage_objectives(mf)
            .filter(|(_, _, w)| w.phase.live())
            .filter_map(|(i, o, _)| {
                Some(Objective {
                    at: point(i)?,
                    label: o.marker.clone().unwrap_or_else(|| o.label.clone()).to_uppercase(),
                    color: if o.optional { kit::ON_INK_MID } else { kit::CRANE },
                })
            })
            .collect()
    };
    if objectives.0 != marks {
        objectives.0 = marks;
    }
}

// ---------------------------------------------------------------------------------------------- the screen pieces

#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
enum Part {
    Radio,
    Glyph,
    Speaker,
    Line,
    Banner,
    BannerText,
    Intel,
    IntelTitle,
    IntelText,
    Lead,
    LeadName,
    LeadFill,
    Down,
    DownText,
    Debrief,
    DebriefTitle,
    DebriefLines,
    Prompt,
    PromptText,
}

/// The radio line playing, the ones waiting, the banner and the intel card up now (this client's own clock).
#[derive(Resource, Default)]
pub struct RadioView {
    /// The mission (and its start) the feed belongs to, and the last item taken from it.
    run: Option<(String, u32)>,
    seen: u32,
    queue: VecDeque<(Speaker, String, f32)>,
    /// The line up: who, what, since when (s), for how long.
    playing: Option<(Speaker, String, f32, f32)>,
    banner: Option<(String, f32)>,
    intel: Option<(String, String, f32)>,
}

/// A speaker's glyph colour.
pub fn speaker_color(s: Speaker) -> Color {
    match s {
        Speaker::Pell => kit::SKY,
        Speaker::Spare => kit::CRANE,
        Speaker::Cairn => kit::ALLY,
    }
}

/// How much of a line shows `t` seconds in (a typewriter at 45 characters a second).
pub fn typed(line: &str, t: f32) -> String {
    let n = (t.max(0.0) * 45.0) as usize;
    line.chars().take(n).collect()
}

fn attach(
    mut commands: Commands,
    fonts: Option<Res<UiFonts>>,
    area: Query<Entity, With<HudSafeArea>>,
    have: Query<(), With<Part>>,
) {
    if !have.is_empty() {
        return;
    }
    let (Some(fonts), Some(area)) = (fonts, area.iter().next()) else { return };
    let hidden = |n: Node| Node { display: Display::None, ..n };
    // The radio: bottom centre, over the weapon readout's height.
    let radio = commands
        .spawn((
            Part::Radio,
            kit::panel_bg(
                hidden(Node {
                    position_type: PositionType::Absolute,
                    bottom: px(170),
                    left: percent(50),
                    margin: UiRect::left(px(-360)),
                    width: px(720),
                    padding: UiRect::axes(px(16), px(10)),
                    column_gap: px(14),
                    align_items: AlignItems::FlexStart,
                    ..default()
                }),
                kit::PANEL,
            ),
            Pickable::IGNORE,
            ChildOf(area),
        ))
        .id();
    commands.spawn((
        Part::Glyph,
        Node { width: px(18), height: px(18), margin: UiRect::top(px(3)), flex_shrink: 0.0, ..default() },
        BackgroundColor(kit::SKY),
        BorderColor::all(kit::INK_COLOR),
        Pickable::IGNORE,
        ChildOf(radio),
    ));
    let words = commands
        .spawn((
            Node { flex_direction: FlexDirection::Column, row_gap: px(2), ..default() },
            Pickable::IGNORE,
            ChildOf(radio),
        ))
        .id();
    commands.spawn((Part::Speaker, fonts.text("", Face::Display, 700, 15.0, kit::SKY, 0.14), ChildOf(words)));
    commands.spawn((Part::Line, fonts.text("", Face::Body, 500, 19.0, kit::ON_INK, 0.0), ChildOf(words)));
    // The banner: a paper slab across the upper middle.
    let banner = commands
        .spawn((
            Part::Banner,
            kit::panel_bg(
                hidden(Node {
                    position_type: PositionType::Absolute,
                    top: percent(26),
                    left: percent(50),
                    margin: UiRect::left(px(-330)),
                    width: px(660),
                    padding: UiRect::axes(px(20), px(12)),
                    justify_content: JustifyContent::Center,
                    ..default()
                }),
                kit::PAPER,
            ),
            Pickable::IGNORE,
            ChildOf(area),
        ))
        .id();
    commands.spawn((Part::BannerText, fonts.text("", Face::Display, 800, 34.0, kit::INK_COLOR, 0.08), ChildOf(banner)));
    // The intel card: left middle.
    let intel = commands
        .spawn((
            Part::Intel,
            kit::panel_bg(
                hidden(Node {
                    position_type: PositionType::Absolute,
                    top: percent(38),
                    left: px(0),
                    width: px(380),
                    padding: UiRect::axes(px(16), px(12)),
                    flex_direction: FlexDirection::Column,
                    row_gap: px(6),
                    ..default()
                }),
                kit::PANEL,
            ),
            Pickable::IGNORE,
            ChildOf(area),
        ))
        .id();
    commands.spawn((Part::IntelTitle, fonts.text("", Face::Display, 700, 17.0, kit::CRANE, 0.12), ChildOf(intel)));
    commands.spawn((Part::IntelText, fonts.text("", Face::Body, 500, 16.0, kit::ON_INK, 0.0), ChildOf(intel)));
    // The lead's bar: top centre under the compass.
    let lead = commands
        .spawn((
            Part::Lead,
            hidden(Node {
                position_type: PositionType::Absolute,
                top: px(92),
                left: percent(50),
                margin: UiRect::left(px(-220)),
                width: px(440),
                flex_direction: FlexDirection::Column,
                row_gap: px(4),
                align_items: AlignItems::Center,
                ..default()
            }),
            Pickable::IGNORE,
            ChildOf(area),
        ))
        .id();
    commands.spawn((Part::LeadName, fonts.text("", Face::Display, 800, 18.0, kit::ON_INK, 0.16), ChildOf(lead)));
    let track = commands
        .spawn((
            Node { width: percent(100), height: px(12), border: UiRect::all(px(2)), ..default() },
            BackgroundColor(kit::INK_COLOR),
            BorderColor::all(kit::INK_COLOR),
            Pickable::IGNORE,
            ChildOf(lead),
        ))
        .id();
    commands.spawn((
        Part::LeadFill,
        Node { width: percent(100), height: percent(100), ..default() },
        BackgroundColor(kit::ENEMY),
        ChildOf(track),
    ));
    // The down line: under the crosshair.
    let down = commands
        .spawn((
            Part::Down,
            kit::panel_bg(
                hidden(Node {
                    position_type: PositionType::Absolute,
                    top: percent(58),
                    left: percent(50),
                    margin: UiRect::left(px(-260)),
                    width: px(520),
                    padding: UiRect::axes(px(16), px(8)),
                    justify_content: JustifyContent::Center,
                    ..default()
                }),
                kit::PANEL,
            ),
            Pickable::IGNORE,
            ChildOf(area),
        ))
        .id();
    commands.spawn((Part::DownText, fonts.text("", Face::Display, 700, 20.0, kit::ON_INK, 0.1), ChildOf(down)));
    // The debrief: a paper sheet in the middle.
    let debrief = commands
        .spawn((
            Part::Debrief,
            kit::panel_bg(
                hidden(Node {
                    position_type: PositionType::Absolute,
                    top: percent(16),
                    left: percent(50),
                    margin: UiRect::left(px(-340)),
                    width: px(680),
                    padding: UiRect::axes(px(28), px(22)),
                    flex_direction: FlexDirection::Column,
                    row_gap: px(10),
                    ..default()
                }),
                kit::PAPER,
            ),
            Pickable::IGNORE,
            ChildOf(area),
        ))
        .id();
    commands.spawn((
        Part::DebriefTitle,
        fonts.text("", Face::Display, 800, 44.0, kit::INK_COLOR, 0.06),
        ChildOf(debrief),
    ));
    commands.spawn((
        Part::DebriefLines,
        fonts.text("", Face::Display, 600, 20.0, kit::INK_COLOR, 0.08),
        ChildOf(debrief),
    ));
    // The F prompt: under the crosshair, while a live INTERACT objective's thing is near ([`prompt`]).
    let prompt = commands
        .spawn((
            Part::Prompt,
            kit::panel_bg(
                hidden(Node {
                    position_type: PositionType::Absolute,
                    top: percent(57),
                    left: percent(50),
                    margin: UiRect::left(px(-300)),
                    width: px(600),
                    padding: UiRect::axes(px(16), px(8)),
                    justify_content: JustifyContent::Center,
                    ..default()
                }),
                kit::PANEL,
            ),
            Pickable::IGNORE,
            ChildOf(area),
        ))
        .id();
    commands.spawn((Part::PromptText, fonts.text("", Face::Display, 700, 18.0, kit::ON_INK, 0.1), ChildOf(prompt)));
}

/// How near a live INTERACT objective's thing a frame is told to come closer (m), past the host's reach.
const PROMPT_NEAR_M: f32 = 8.0;

/// The F prompt for this client (DIRECTION_LOG 77's playtest: nothing said what to press, for how long, or how near):
/// the nearest live INTERACT objective of the stage. Within the host's own reach and view cone ([`reaches`], so the
/// prompt shows exactly when a press takes): "HOLD F · HACK CRANE CONSOLE (6 S)", or PRESS for an instant one; while
/// this frame holds it, the meter; nearer than [`PROMPT_NEAR_M`] but out of reach: come closer and look at it.
pub fn prompt(m: &MissionFile, s: &MissionState, me: u64, eye: Vec3, dir: Vec3, key: &str) -> Option<String> {
    let rules = &data().objectives.interact;
    let mut best: Option<(f32, String)> = None;
    for (_, o, w) in s.stage_objectives(m) {
        let ObjectiveKind::Interact { target, hold_s, prompt, .. } = &o.kind else { continue };
        if !matches!(w.phase, ObjPhase::Active | ObjPhase::InProgress) {
            continue;
        }
        let Some(at) = m.use_point(target) else { continue };
        let what = prompt.to_uppercase();
        let d = at.distance(eye);
        let hold = hold_s.unwrap_or(rules.hold_s);
        let line = if w.phase == ObjPhase::InProgress && w.holder == Some(me) && hold > 0.0 {
            format!("KEEP HOLDING {key} · {what} · {} %", (w.meter() * 100.0).round() as u32)
        } else if reaches(rules.reach_m, rules.aim_cone_deg, eye, dir, at) {
            if hold > 0.0 {
                format!("HOLD {key} · {what} ({} S)", hold.round() as u32)
            } else {
                format!("PRESS {key} · {what}")
            }
        } else if d <= PROMPT_NEAR_M {
            format!("GET CLOSER AND LOOK AT IT · {what}")
        } else {
            continue;
        };
        if best.as_ref().is_none_or(|(bd, _)| d < *bd) {
            best = Some((d, line));
        }
    }
    best.map(|(_, l)| l)
}

/// How to do the stage's first live objective that has a hint, with the player's own keys.
pub fn hint(m: &MissionFile, s: &MissionState, key: &dyn Fn(Action) -> String) -> Option<String> {
    s.stage_objectives(m)
        .find(|(_, o, w)| matches!(w.phase, ObjPhase::Active | ObjPhase::InProgress) && o.hint.is_some())
        .and_then(|(_, o, _)| Some(with_keys(o.hint.as_ref()?, key).to_uppercase()))
}

/// `text` with each `{Jump}` and the like (an [`Action`]'s name) as that action's key.
fn with_keys(text: &str, key: &dyn Fn(Action) -> String) -> String {
    Action::ALL.iter().fold(text.to_string(), |t, a| {
        let name = format!("{{{a:?}}}");
        if t.contains(&name) { t.replace(&name, &key(*a)) } else { t }
    })
}

/// New feed items into the radio queue, the banner and the intel card.
fn read_feed(
    time: Res<Time>,
    timeline: Res<LocalTimeline>,
    fixed: Res<Time<Fixed>>,
    matches: Query<(&MatchState, Option<&MatchClock>, Option<&CampaignState>)>,
    mut view: ResMut<RadioView>,
) {
    let now_s = time.elapsed_secs();
    let Some((m, clock, s)) = matches.iter().next() else { return };
    let Some((_, s)) = seen(m, s) else {
        if view.run.is_some() {
            *view = RadioView::default();
        }
        return;
    };
    let key = (s.run.mission.clone(), s.run.start_tick);
    if view.run.as_ref() != Some(&key) {
        *view = RadioView { run: Some(key), ..default() };
    }
    let hz = (1.0 / fixed.timestep().as_secs_f32().max(1e-4)).round();
    let raid = clock.map_or(0, |c| c.0.raid_tick(timeline.tick().0));
    let d = data();
    let fresh: Vec<_> = s.since(view.seen).cloned().collect();
    for f in fresh {
        view.seen = view.seen.max(f.seq);
        // A client that joins late skips what is long gone.
        if raid.saturating_sub(f.tick) as f32 / hz > 12.0 {
            continue;
        }
        match f.kind {
            FeedKind::Radio(id) => match d.line(&id) {
                Some(l) => view.queue.push_back((l.speaker, l.text.clone(), l.show_s())),
                None => warn!("radio line {id} is not in radio.ron"),
            },
            FeedKind::Banner(t) => view.banner = Some((t.to_uppercase(), now_s + 3.5)),
            FeedKind::Intel(id, _) => {
                if let Some(item) = d.intel.items.get(&id) {
                    view.intel =
                        Some((format!("INTEL · {}", item.title.to_uppercase()), item.text.clone(), now_s + 8.0));
                }
            }
        }
    }
    if view.playing.as_ref().is_some_and(|p| now_s >= p.2 + p.3) {
        view.playing = None;
    }
    if view.playing.is_none()
        && let Some((sp, text, show)) = view.queue.pop_front()
    {
        view.playing = Some((sp, text, now_s, show));
    }
    if view.banner.as_ref().is_some_and(|b| now_s >= b.1) {
        view.banner = None;
    }
    if view.intel.as_ref().is_some_and(|b| now_s >= b.2) {
        view.intel = None;
    }
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn update(
    time: Res<Time>,
    timeline: Res<LocalTimeline>,
    fixed: Res<Time<Fixed>>,
    view: Res<RadioView>,
    matches: Query<(&MatchState, Option<&MatchClock>, Option<&CampaignState>)>,
    me: Query<(&PlayerId, &PlayerInfo, &Vitals, &PlayerMove, &PlayerLook), With<Controlled>>,
    settings: Res<crate::settings::Settings>,
    mut nodes: Query<(&Part, &mut Node, Option<&mut BackgroundColor>), Without<Text>>,
    mut texts: Query<(&Part, &mut Text, &mut TextColor)>,
) {
    let now_s = time.elapsed_secs();
    let mission = matches.iter().next().and_then(|(m, c, s)| seen(m, s).map(|x| (x, c)));
    let hz = (1.0 / fixed.timestep().as_secs_f32().max(1e-4)).round();
    let raid = mission.and_then(|(_, c)| c).map_or(0, |c| c.0.raid_tick(timeline.tick().0));
    let state = mission.map(|((mf, s), _)| (mf, s));
    let over = state.is_some_and(|(_, s)| s.run.over());
    let me = me.iter().next();
    let down = state.zip(me).filter(|(_, (_, i, v, ..))| v.health.dead && i.team == Some(Team::A) && !over).map(
        |((_, s), (id, ..))| {
            // Not while it falls in its pod (the pod's camera says enough).
            let falling = s.drop_of(id.0).is_some_and(|d| {
                let fall = data().campaign.drop.fall_s;
                raid.saturating_sub(d.start_tick) as f32 / hz < fall + 0.5
            });
            (!falling).then(|| down_line(&s.run, id.0))
        },
    );
    let down = down.flatten();
    let debrief = state.filter(|_| over).map(|(mf, s)| {
        let end = s.run.end_tick.unwrap_or(raid);
        let left = (end as f32 + data().campaign.debrief_s * hz - raid as f32) / hz;
        debrief(mf, &s.run, hz, left)
    });
    let key_of = |a: Action| settings.keybinds.get(a).iter().flatten().next().map_or("?".to_string(), |b| b.label());
    let key = key_of(Action::Interact);
    let asked = state.zip(me).filter(|(_, (_, _, v, ..))| !v.health.dead && !over).and_then(
        |((mf, s), (id, _, _, mv, look))| {
            prompt(mf, &s.run, id.0, mv.0.eye_pos(), vetf_sim::input::view_dir(look.yaw, look.pitch), &key)
                .or_else(|| hint(mf, &s.run, &key_of))
        },
    );
    let playing = view.playing.as_ref().filter(|_| state.is_some());
    let lead = state.and_then(|(_, s)| s.lead.as_ref()).filter(|_| !over);
    let show = |p: Part| match p {
        Part::Radio => playing.is_some() && debrief.is_none(),
        Part::Banner => view.banner.is_some() && debrief.is_none(),
        Part::Intel => view.intel.is_some() && debrief.is_none(),
        Part::Lead => lead.is_some(),
        Part::Down => down.is_some(),
        Part::Debrief => debrief.is_some(),
        Part::Prompt => asked.is_some() && debrief.is_none(),
        _ => true,
    };
    for (p, mut n, bg) in &mut nodes {
        let want = if show(*p) { Display::Flex } else { Display::None };
        if n.display != want {
            n.display = want;
        }
        match p {
            Part::Glyph => {
                if let Some((sp, text, since, _)) = playing {
                    // The blip: the glyph throbs while the line types out, then holds.
                    let t = now_s - since;
                    let typing = typed(text, t).chars().count() < text.chars().count();
                    let k = if typing { 0.75 + 0.25 * (t * 18.0).sin().abs() } else { 1.0 };
                    let c = speaker_color(*sp).with_alpha(k);
                    if let Some(mut bg) = bg {
                        bg.0 = c;
                    }
                    let (w, h, r) = match sp {
                        Speaker::Pell => (18.0, 18.0, 9.0),
                        Speaker::Spare => (18.0, 18.0, 2.0),
                        Speaker::Cairn => (24.0, 10.0, 2.0),
                    };
                    n.width = px(w);
                    n.height = px(h);
                    n.border_radius = BorderRadius::all(px(r));
                }
            }
            Part::LeadFill => {
                if let Some(l) = lead {
                    n.width = percent(l.health as f32 / 255.0 * 100.0);
                }
            }
            _ => {}
        }
    }
    for (p, mut t, mut col) in &mut texts {
        let (want, color) = match p {
            Part::Speaker => match playing {
                Some((sp, ..)) => (sp.name().to_string(), Some(speaker_color(*sp))),
                None => continue,
            },
            Part::Line => match playing {
                Some((_, text, since, _)) => (typed(text, now_s - since), None),
                None => continue,
            },
            Part::BannerText => match &view.banner {
                Some((b, _)) => (b.clone(), None),
                None => continue,
            },
            Part::IntelTitle => match &view.intel {
                Some((title, ..)) => (title.clone(), None),
                None => continue,
            },
            Part::IntelText => match &view.intel {
                Some((_, text, _)) => (text.clone(), None),
                None => continue,
            },
            Part::LeadName => match lead {
                Some(l) => (l.name.to_uppercase(), None),
                None => continue,
            },
            Part::DownText => match &down {
                Some(d) => (d.clone(), None),
                None => continue,
            },
            Part::DebriefTitle => match &debrief {
                Some((title, _)) => (title.clone(), None),
                None => continue,
            },
            Part::DebriefLines => match &debrief {
                Some((_, lines)) => (lines.join("\n"), None),
                None => continue,
            },
            Part::PromptText => match &asked {
                Some(a) => (a.clone(), None),
                None => continue,
            },
            _ => continue,
        };
        if t.0 != want {
            t.0 = want;
        }
        if let Some(c) = color
            && col.0 != c
        {
            col.0 = c;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use vetf_sim::campaign::{CampaignData, Difficulty, MissionRun};

    #[test]
    fn the_tracker_lists_the_first_stage_and_the_debrief_reads_the_run() {
        let d = CampaignData::embedded();
        let m = d.mission("c1_night_shift").unwrap();
        let mut run = MissionRun::new(m, Difficulty::Standard, 0);
        let squad = [vetf_sim::campaign::SquadFrame {
            id: 1,
            feet: Vec3::ZERO,
            eye: Vec3::Y,
            dir: Vec3::X,
            alive: true,
            hurt: false,
            pressed: false,
            held: false,
            deeds: Default::default(),
        }];
        let inputs = vetf_sim::campaign::MissionInputs {
            tick: 1,
            hz: 60.0,
            squad: &squad,
            enemies: &[],
            open_boxes: &[],
            pocketed: &[],
            spawn_room: 6,
        };
        run.tick(&d, &inputs);
        let st = steps(m, &run.state, &|_| None);
        assert!(!st.is_empty(), "the first stage shows");
        assert!(st.iter().any(|s| s.state == StepState::Active));
        assert!(st.iter().all(|s| s.text == s.text.to_uppercase()));
        let (title, lines) = debrief(m, &run.state, 60.0, 12.0);
        assert_eq!(title, "MISSION FAILED", "not won");
        assert!(lines[0].starts_with("1-1 · NIGHT SHIFT"));
        assert!(lines.last().unwrap().ends_with("0:12"));
        // never a number of rounds anywhere
        assert!(lines.iter().all(|l| !l.contains("ROUNDS")));
    }

    /// The F prompt shows exactly where a press takes (the host's reach and cone), says hold and how long, and tells a
    /// frame a few metres off to come closer; nothing far away or before the objective is live.
    #[test]
    fn the_console_prompts_hold_f_within_reach() {
        let d = CampaignData::embedded();
        let m = d.mission("c1_night_shift").unwrap();
        let mut run = MissionRun::new(m, Difficulty::Standard, 0);
        let console = m.use_point("crane_console").unwrap();
        // in the gatehouse, in front of the console (it faces south: +z in the level), eye at its screen's height
        let eye = console + Vec3::new(0.0, 0.25, 1.0);
        let dir = (console - eye).normalize();
        let me = 1;
        let ask = |run: &MissionRun, eye: Vec3, dir: Vec3| prompt(m, &run.state, me, eye, dir, "F");
        assert_eq!(ask(&run, eye, dir), None, "nothing before the stage runs");
        let squad = |eye: Vec3, dir: Vec3| vetf_sim::campaign::SquadFrame {
            id: me,
            feet: eye - Vec3::Y * 1.6,
            eye,
            dir,
            alive: true,
            hurt: false,
            pressed: false,
            held: false,
            deeds: Default::default(),
        };
        for t in 1..4 {
            let f = [squad(eye, dir)];
            let inputs = vetf_sim::campaign::MissionInputs {
                tick: t,
                hz: 60.0,
                squad: &f,
                enemies: &[],
                open_boxes: &[],
                pocketed: &[],
                spawn_room: 6,
            };
            run.tick(&d, &inputs);
        }
        assert_eq!(ask(&run, eye, dir).as_deref(), Some("HOLD F · HACK CRANE CONSOLE (6 S)"));
        // looking away at arm's length: come closer and look at it
        assert_eq!(ask(&run, eye, -dir).as_deref(), Some("GET CLOSER AND LOOK AT IT · HACK CRANE CONSOLE"));
        // five metres off
        let off = console + Vec3::new(0.0, 0.25, 5.0);
        assert!(ask(&run, off, (console - off).normalize()).unwrap().starts_with("GET CLOSER"));
        // across the yard: nothing
        assert_eq!(ask(&run, console + Vec3::new(30.0, 0.0, 30.0), dir), None);
    }

    /// Every key a mission's hints name is a real keybind, and the hint shown is the live objective's.
    #[test]
    fn hints_show_the_players_own_keys() {
        let d = CampaignData::embedded();
        for m in d.missions.values() {
            for h in m.objectives().filter_map(|(_, o)| o.hint.as_ref()) {
                let t = with_keys(h, &|_| "K".into());
                assert!(!t.contains('{') && !t.contains('}'), "{}: {t}", m.id);
            }
        }
        let m = d.mission("q1_nobody_home").unwrap();
        let mut run = MissionRun::new(m, Difficulty::Standard, 0);
        assert_eq!(hint(m, &run.state, &|_| "K".into()), None, "nothing before the stage runs");
        let inputs = vetf_sim::campaign::MissionInputs {
            tick: 1,
            hz: 60.0,
            squad: &[],
            enemies: &[],
            open_boxes: &[],
            pocketed: &[],
            spawn_room: 6,
        };
        run.tick(&d, &inputs);
        let h = hint(m, &run.state, &|a| format!("<{a:?}>")).unwrap();
        assert!(h.starts_with("<MOVEFORWARD>") && h.ends_with("<JUMP> TO JUMP"), "{h}");
    }

    #[test]
    fn lines_type_out_and_clocks_read_minutes() {
        assert_eq!(typed("SPARE HERE", 0.0), "");
        assert_eq!(typed("SPARE HERE", 10.0), "SPARE HERE");
        assert_eq!(clock(61.2), "1:02");
        assert_eq!(status_line(ObjStatus::Ready), Some("READY · STEP ON THE PAD"));
        assert_eq!(status_line(ObjStatus::None), None);
    }
}
