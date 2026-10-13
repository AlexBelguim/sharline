//! The station consoles and the range's HUD.
//!
//! - **The console:** looking at a station's console within reach (`interact.ron` `reach_m`, within `aim_cone_deg`)
//!   shows `[F] LANE 3  FREE LANE` under the crosshair; **F** opens the station's menu (`Screen::Station`: the cursor
//!   is free, the game runs on, Esc closes it).
//! - **The menu:** DRILL, DISTANCE (the bands the station reaches, or CUSTOM with MIN and MAX), BEHAVIOUR, DIFFICULTY,
//!   ROUND or TIME, ARMOR (real-damage drills), the drill's gun (on by default), then START, STOP, RESET. The grenade
//!   yard's menu sets the dummies' armor and resets them. Mouse only. The buttons send [`StationRequest`]s; the host
//!   decides.
//! - **The HUD counter** (top centre) while a run of yours counts down, runs, and for a few seconds after it ends: the
//!   phase or clock, and the live numbers (bots left, kills, headshot share, accuracy, score). Never rounds.

use super::{RangeData, RangeView};
use crate::AppState;
use crate::client::{BindDevices, LocalControl};
use crate::config::Data;
use crate::screens::{Screen, ScreenRoot, Screens};
use crate::settings::{Action, Settings};
use crate::ui_kit::*;
use bevy::prelude::*;
use lightyear::prelude::*;
use vetf_net::*;
use vetf_sim::drill::run::StationAction;
use vetf_sim::drill::{
    BandPick, DrillKind, KillRule, Phase, RangeModesFile, Setup, StationDef, StationGeo, StationKind, StationState,
};

pub(super) fn plugin(app: &mut App) {
    app.init_resource::<ConsoleTarget>()
        .init_resource::<StationMenu>()
        .add_systems(OnEnter(AppState::InGame), spawn_hud)
        .add_systems(OnExit(AppState::InGame), |mut m: ResMut<StationMenu>| *m = StationMenu::default())
        .add_systems(
            Update,
            (find_console, open_menu, spawn_menu, menu_clicks, update_hud).chain().run_if(in_state(AppState::InGame)),
        );
}

/// The station whose console our player looks at, within reach.
#[derive(Resource, Default, Debug, Clone, Copy, PartialEq)]
pub struct ConsoleTarget(pub Option<u16>);

/// The open station menu: its station, the setup being picked, and whether it must be laid out again.
#[derive(Resource, Default)]
pub struct StationMenu {
    pub station: Option<u16>,
    pub setup: Option<Setup>,
    dirty: bool,
}

/// The console F reaches from `eye` looking along `dir`: within `reach` (m) and `cone_deg` of the view, the nearest.
pub fn console_in_reach(
    eye: Vec3,
    dir: Vec3,
    consoles: impl Iterator<Item = (u16, Vec3)>,
    reach: f32,
    cone_deg: f32,
) -> Option<u16> {
    let cos = cone_deg.to_radians().cos();
    consoles
        .filter_map(|(i, at)| {
            let to = at - eye;
            let d = to.length();
            (d <= reach && (d < 1e-3 || to.dot(dir) / d >= cos)).then_some((i, d))
        })
        .min_by(|a, b| a.1.total_cmp(&b.1))
        .map(|(i, _)| i)
}

fn find_console(
    data: Res<Data>,
    view: Res<RangeView>,
    control: Res<LocalControl>,
    me: Query<(&PlayerMove, Option<&Vitals>), With<Controlled>>,
    mut out: ResMut<ConsoleTarget>,
) {
    let want = me.iter().next().filter(|(_, v)| v.is_none_or(|v| !v.health.dead)).and_then(|(mv, _)| {
        let dir = vetf_sim::input::view_dir(control.yaw, control.pitch);
        let consoles = view.stations.iter().enumerate().map(|(i, (_, g))| (i as u16, g.console));
        console_in_reach(mv.0.eye_pos(), dir, consoles, data.interact.reach_m, data.interact.aim_cone_deg)
    });
    out.set_if_neq(ConsoleTarget(want));
}

/// F at a console: its station's menu opens on the setup it ran last (else its default).
#[allow(clippy::too_many_arguments)]
fn open_menu(
    mut devices: BindDevices,
    settings: Res<Settings>,
    target: Res<ConsoleTarget>,
    view: Res<RangeView>,
    rdata: Res<RangeData>,
    stations: Query<&RangeStation>,
    mut screens: ResMut<Screens>,
    mut menu: ResMut<StationMenu>,
) {
    if menu.station.is_some() && !screens.contains(Screen::Station) {
        *menu = StationMenu::default();
    }
    let input = devices.read();
    let (Some(ix), true) = (target.0, screens.is_empty()) else { return };
    if !settings.keybinds.just_pressed(Action::Interact, &input) {
        return;
    }
    let Some((def, geo)) = view.get(ix) else { return };
    let st = stations.iter().find(|s| s.0.index == ix).map(|s| &s.0);
    let setup = st.and_then(|s| s.setup.clone()).or_else(|| Setup::default_for(&rdata.modes, def, geo));
    *menu = StationMenu { station: Some(ix), setup, dirty: true };
    screens.push(Screen::Station);
}

/// What a menu button does.
#[derive(Component, Debug, Clone, PartialEq)]
enum MenuAct {
    Drill(String),
    Band(String),
    Custom,
    /// MIN (false) or MAX (true) a step down (-1) or up (+1).
    Step(bool, i32),
    Behaviour(String),
    Difficulty(String),
    Round(u16),
    /// A timed drill's length, in tenths of a second.
    Time(u32),
    Armor(u8),
    Gun,
    Start,
    Stop,
    Reset,
    YardArmor(u8),
    ResetDummies,
    Close,
}

/// A row of the menu: its label and its options (label, act, on, usable).
type Options = Vec<(String, MenuAct, bool, bool)>;

/// The menu's rows for a setup at a station (pure, so it can be tested): (label, options) in order.
fn menu_rows(
    modes: &RangeModesFile,
    def: &StationDef,
    geo: &StationGeo,
    setup: &Setup,
    data: &vetf_sim::GameData,
) -> Vec<(String, Options)> {
    let mut rows = Vec::new();
    let drills: Options = def
        .drill_ids(modes)
        .into_iter()
        .filter_map(|id| modes.drill(id))
        .map(|d| (d.name.clone(), MenuAct::Drill(d.id.clone()), d.id == setup.drill, true))
        .collect();
    rows.push(("DRILL".to_string(), drills));
    let Some(drill) = modes.drill(&setup.drill) else { return rows };
    if drill.kind == DrillKind::Targets {
        let mut bands: Options = drill
            .bands
            .iter()
            .filter_map(|b| modes.band(b))
            .map(|b| {
                let on = setup.band == BandPick::Band(b.id.clone());
                (b.name.clone(), MenuAct::Band(b.id.clone()), on, geo.band_fits(b.min_m, b.max_m).is_some())
            })
            .collect();
        if drill.custom_band {
            let on = matches!(setup.band, BandPick::Custom { .. });
            bands.push(("CUSTOM".into(), MenuAct::Custom, on, true));
        }
        rows.push(("DISTANCE".into(), bands));
        if let BandPick::Custom { min_m, max_m } = setup.band {
            rows.push((
                "MIN · MAX".into(),
                vec![
                    ("−".into(), MenuAct::Step(false, -1), false, true),
                    (format!("{min_m:.0} M"), MenuAct::Custom, true, true),
                    ("+".into(), MenuAct::Step(false, 1), false, true),
                    ("−".into(), MenuAct::Step(true, -1), false, true),
                    (format!("{max_m:.0} M"), MenuAct::Custom, true, true),
                    ("+".into(), MenuAct::Step(true, 1), false, true),
                ],
            ));
        }
        let behaviours: Options = drill
            .behaviours
            .iter()
            .filter_map(|b| modes.behaviour(b))
            .map(|b| (b.name.clone(), MenuAct::Behaviour(b.id.clone()), b.id == setup.behaviour, true))
            .collect();
        rows.push(("BEHAVIOUR".into(), behaviours));
    }
    let diffs: Options = modes
        .difficulties
        .iter()
        .map(|d| (d.name.clone(), MenuAct::Difficulty(d.id.clone()), d.id == setup.difficulty, true))
        .collect();
    rows.push(("DIFFICULTY".into(), diffs));
    if drill.timed() {
        let times: Options = drill
            .times_s
            .iter()
            .map(|t| {
                (format!("{t:.0} S"), MenuAct::Time((t * 10.0).round() as u32), (t - setup.time_s).abs() < 0.01, true)
            })
            .collect();
        rows.push(("TIME".into(), times));
    } else {
        let rounds: Options = drill
            .rounds
            .iter()
            .map(|r| {
                let label = if *r == 0 { "ENDLESS".to_string() } else { format!("{r}") };
                (label, MenuAct::Round(*r), *r == setup.round, true)
            })
            .collect();
        rows.push((if drill.kind == DrillKind::Flick { "ORBS" } else { "ROUND" }.into(), rounds));
    }
    if drill.kill == KillRule::Player {
        let armor: Options = (0..=4u8)
            .map(|t| (if t == 0 { "NONE".into() } else { format!("T{t}") }, MenuAct::Armor(t), t == setup.armor, true))
            .collect();
        rows.push(("ARMOR".into(), armor));
    }
    if let Some(gun) = &drill.gun {
        let name = data.weapon(gun).map_or(gun.to_uppercase(), |w| w.name.to_uppercase());
        rows.push(("GUN".into(), vec![(format!("USE THE {name}"), MenuAct::Gun, setup.use_gun, true)]));
    }
    rows
}

/// A setup after a menu pick: a new drill starts on its defaults; the rest change one pick.
fn picked(modes: &RangeModesFile, geo: &StationGeo, setup: &Setup, act: &MenuAct) -> Setup {
    let mut s = setup.clone();
    let c = &modes.custom;
    match act {
        MenuAct::Drill(id) => {
            if let Some(d) = modes.drill(id).filter(|_| *id != setup.drill) {
                let mut fresh = Setup::for_drill(modes, geo, d);
                fresh.difficulty = setup.difficulty.clone();
                return fresh;
            }
        }
        MenuAct::Band(b) => s.band = BandPick::Band(b.clone()),
        MenuAct::Custom => {
            if !matches!(s.band, BandPick::Custom { .. }) {
                let (lo, hi) = match &s.band {
                    BandPick::Band(b) => modes.band(b).map_or((c.min_m, c.max_m), |b| (b.min_m, b.max_m)),
                    BandPick::Custom { min_m, max_m } => (*min_m, *max_m),
                };
                let snap = |v: f32| ((v / c.step_m).round() * c.step_m).clamp(c.min_m, c.max_m);
                s.band = BandPick::Custom { min_m: snap(lo), max_m: snap(hi).max(snap(lo) + c.step_m) };
            }
        }
        MenuAct::Step(max_side, dir) => {
            if let BandPick::Custom { min_m, max_m } = &mut s.band {
                let d = *dir as f32 * c.step_m;
                if *max_side {
                    *max_m = (*max_m + d).clamp(*min_m + c.step_m, c.max_m);
                } else {
                    *min_m = (*min_m + d).clamp(c.min_m, *max_m - c.step_m);
                }
            }
        }
        MenuAct::Behaviour(b) => s.behaviour = b.clone(),
        MenuAct::Difficulty(d) => s.difficulty = d.clone(),
        MenuAct::Round(r) => s.round = *r,
        MenuAct::Time(t) => s.time_s = *t as f32 / 10.0,
        MenuAct::Armor(a) => s.armor = *a,
        MenuAct::Gun => s.use_gun = !s.use_gun,
        _ => {}
    }
    s
}

/// What the menu says about the station's state.
fn status_line(st: Option<&StationState>, me: Option<u64>) -> String {
    let Some(st) = st else { return String::new() };
    match (st.phase.live(), st.owner) {
        (true, Some(o)) if Some(o) == me => "YOUR RUN IS ON. STOP ENDS IT; RESET CLEARS THE BOARD.".into(),
        (true, Some(_)) => format!(
            "{} IS RUNNING A DRILL HERE. WATCH THE BOARD, OR PICK ANOTHER STATION.",
            st.owner_name.to_uppercase()
        ),
        _ => match st.phase {
            Phase::Done { .. } => format!("LAST RUN: {} · SCORE {}", st.owner_name.to_uppercase(), st.tally.score),
            _ => "FREE. PICK A DRILL AND START.".into(),
        },
    }
}

#[allow(clippy::too_many_arguments)]
fn spawn_menu(
    screens: Res<Screens>,
    roots: Query<(Entity, &ScreenRoot)>,
    fonts: Res<UiFonts>,
    data: Res<Data>,
    rdata: Res<RangeData>,
    view: Res<RangeView>,
    stations: Query<&RangeStation, Changed<RangeStation>>,
    all_stations: Query<&RangeStation>,
    me: Query<&PlayerId, With<Controlled>>,
    mut menu: ResMut<StationMenu>,
    mut commands: Commands,
) {
    if screens.top() != Some(Screen::Station) {
        return;
    }
    let Some(ix) = menu.station else { return };
    let existing = roots.iter().find(|(_, r)| r.0 == Screen::Station).map(|(e, _)| e);
    // Its station's state changed (someone started or stopped it): lay it out again.
    if stations.iter().any(|s| s.0.index == ix) {
        menu.dirty = true;
    }
    if existing.is_some() && !menu.dirty {
        return;
    }
    menu.dirty = false;
    if let Some(e) = existing {
        commands.entity(e).despawn();
    }
    let Some((def, geo)) = view.get(ix) else { return };
    let st = all_stations.iter().find(|s| s.0.index == ix).map(|s| &s.0);
    let my = me.iter().next().map(|p| p.0);
    let modes = &*rdata.modes;
    let fonts = &*fonts;
    commands
        .spawn((
            ScreenRoot(Screen::Station),
            DespawnOnExit(AppState::InGame),
            GlobalZIndex(90),
            Node {
                position_type: PositionType::Absolute,
                width: percent(100),
                height: percent(100),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                ..default()
            },
            BackgroundColor(scrim(0x000000, 0.35)),
            Button,
        ))
        .with_children(|r| {
            r.spawn(panel_of(
                PanelKind::Flyout,
                Node {
                    width: px(880),
                    flex_direction: FlexDirection::Column,
                    padding: UiRect::axes(px(30), px(24)),
                    row_gap: px(12),
                    ..default()
                },
            ))
            .with_children(|p| {
                p.spawn(Node {
                    justify_content: JustifyContent::SpaceBetween,
                    align_items: AlignItems::Baseline,
                    ..default()
                })
                .with_children(|h| {
                    h.spawn(fonts.role(TextRole::ModalTitle, def.name.clone()));
                    h.spawn(fonts.role_color(TextRole::Lbl, def.kind.label(), TEAL));
                });
                if def.kind == StationKind::GrenadeYard {
                    let armor = st.map_or(modes.yard.armor, |s| s.yard_armor);
                    let opts: Options = (0..=4u8)
                        .map(|t| {
                            (
                                if t == 0 { "NONE".into() } else { format!("T{t}") },
                                MenuAct::YardArmor(t),
                                t == armor,
                                true,
                            )
                        })
                        .collect();
                    option_row(p, fonts, "DUMMY ARMOR", &opts);
                    p.spawn(fonts.role(
                        TextRole::ModalBody,
                        "Throwables refill on their own inside the yard. Each dummy shows what the last hits did, and \
                         whether it stands in smoke, gas or fire.",
                    ));
                    buttons(p, fonts, &[("RESET DUMMIES", MenuAct::ResetDummies, BtnKind::Normal)]);
                    return;
                }
                let Some(setup) = menu.setup.clone() else { return };
                if let Some(d) = modes.drill(&setup.drill) {
                    p.spawn(fonts.role_color(TextRole::ModalBody, d.blurb.clone(), TEXT_MID));
                }
                for (label, opts) in menu_rows(modes, def, geo, &setup, &data) {
                    option_row(p, fonts, &label, &opts);
                }
                p.spawn((
                    fonts.role_color(TextRole::Lbl, status_line(st, my), TEAL_INK),
                    Node { margin: UiRect::top(px(6)), ..default() },
                ));
                let mine_or_free = st.is_none_or(|s| s.may_start(my.unwrap_or(u64::MAX)));
                let mut btns = vec![];
                if mine_or_free {
                    btns.push(("START", MenuAct::Start, BtnKind::Primary));
                }
                btns.push(("STOP", MenuAct::Stop, BtnKind::Normal));
                btns.push(("RESET", MenuAct::Reset, BtnKind::Normal));
                buttons(p, fonts, &btns);
            });
        });
}

fn option_row(p: &mut ChildSpawnerCommands, fonts: &UiFonts, label: &str, opts: &Options) {
    p.spawn(Node { align_items: AlignItems::Center, column_gap: px(14), ..default() }).with_children(|row| {
        row.spawn((fonts.role(TextRole::Lbl, label.to_string()), Node { width: px(130), ..default() }));
        row.spawn(Node { flex_wrap: FlexWrap::Wrap, row_gap: px(6), ..default() }).with_children(|o| {
            for (text, act, on, usable) in opts {
                let mut seg = o.spawn((segment(fonts, text, SEG, 34.0, false), act.clone()));
                seg.insert(Active(*on));
                if !usable {
                    seg.insert(Disabled);
                }
            }
        });
    });
}

fn buttons(p: &mut ChildSpawnerCommands, fonts: &UiFonts, btns: &[(&str, MenuAct, BtnKind)]) {
    p.spawn(Node {
        column_gap: px(12),
        justify_content: JustifyContent::FlexEnd,
        margin: UiRect::top(px(10)),
        ..default()
    })
    .with_children(|b| {
        for (label, act, kind) in btns {
            b.spawn((button(fonts, label, *kind, BtnSize::M), act.clone()));
        }
        b.spawn((button_with_key(fonts, "CLOSE", "ESC", BtnKind::Normal, BtnSize::M), MenuAct::Close));
    });
}

#[allow(clippy::too_many_arguments)]
fn menu_clicks(
    rdata: Res<RangeData>,
    view: Res<RangeView>,
    clicks: Query<(&Interaction, &MenuAct, Has<Disabled>), Changed<Interaction>>,
    mut menu: ResMut<StationMenu>,
    mut screens: ResMut<Screens>,
    mut senders: Query<&mut MessageSender<StationRequest>, With<Client>>,
) {
    let Some(ix) = menu.station else { return };
    let Some((_, geo)) = view.get(ix) else { return };
    for (i, act, disabled) in &clicks {
        if *i != Interaction::Pressed || disabled {
            continue;
        }
        let send = |action: StationAction, senders: &mut Query<&mut MessageSender<StationRequest>, With<Client>>| {
            for mut s in senders.iter_mut() {
                s.send::<ReliableChannel>(StationRequest { station: ix, action: action.clone() });
            }
        };
        match act {
            MenuAct::Close => screens.close(Screen::Station),
            MenuAct::Start => {
                if let Some(setup) = menu.setup.clone() {
                    send(StationAction::Start(setup), &mut senders);
                }
                screens.close(Screen::Station);
            }
            MenuAct::Stop => {
                send(StationAction::Stop, &mut senders);
                screens.close(Screen::Station);
            }
            MenuAct::Reset => {
                send(StationAction::Reset, &mut senders);
                menu.dirty = true;
            }
            MenuAct::YardArmor(t) => {
                send(StationAction::YardArmor(*t), &mut senders);
                menu.dirty = true;
            }
            MenuAct::ResetDummies => send(StationAction::ResetDummies, &mut senders),
            pick => {
                if let Some(s) = menu.setup.as_ref() {
                    let next = picked(&rdata.modes, geo, s, pick);
                    if Some(&next) != menu.setup.as_ref() {
                        menu.setup = Some(next);
                        menu.dirty = true;
                    }
                }
            }
        }
    }
}

// ---------------------------------------------------------------------------------------------- the HUD

#[derive(Component)]
struct RangeHud;
#[derive(Component)]
struct HudBig;
#[derive(Component)]
struct HudLine;
#[derive(Component)]
struct ConsolePrompt;

/// The HUD counter's two lines for a run of ours: the phase or clock, and its numbers. `None`: nothing to show.
pub fn hud_lines(st: &StationState, modes: &RangeModesFile) -> Option<(String, String)> {
    let setup = st.setup.as_ref()?;
    let drill = modes.drill(&setup.drill)?;
    let t = &st.tally;
    let pct = |x: Option<f32>| x.map_or("--".to_string(), |x| format!("{:.0}%", x * 100.0));
    let mut parts = Vec::new();
    if let Some(left) = t.left() {
        parts.push(format!("{} {left}", if drill.kind == DrillKind::Targets { "BOTS LEFT" } else { "LEFT" }));
    }
    let downs = if t.total > 0 { format!("{}/{}", t.kills, t.total) } else { t.kills.to_string() };
    match drill.kind {
        DrillKind::Targets => {
            parts.push(format!("KILLS {downs}"));
            parts.push(format!("HS {}", pct(t.head_share())));
        }
        DrillKind::Flick => parts.push(format!("HITS {downs}")),
        DrillKind::Grid | DrillKind::Track => parts.push(format!("HITS {}", t.hits)),
    }
    parts.push(format!("ACC {}", pct(t.accuracy())));
    parts.push(format!("SCORE {}", t.score));
    let big = match st.phase {
        Phase::Countdown => format!("{}", st.clock_s.ceil().max(1.0) as u32),
        Phase::Running => super::board::clock(st.clock_s),
        Phase::Done { stopped } => {
            let best = st.best.map_or(String::new(), |b| format!(" · BEST {b}"));
            return Some((if stopped { "STOPPED".into() } else { "DONE".into() }, format!("SCORE {}{best}", t.score)));
        }
        Phase::Idle => return None,
    };
    Some((format!("{}  {big}", drill.name), parts.join("  ·  ")))
}

fn spawn_hud(mut commands: Commands, fonts: Res<UiFonts>, rdata: Res<RangeData>) {
    let top = rdata.modes.hud.top_px;
    commands.spawn((
        RangeHud,
        Node {
            position_type: PositionType::Absolute,
            width: percent(100),
            top: px(top),
            justify_content: JustifyContent::Center,
            ..default()
        },
        Visibility::Hidden,
        Pickable::IGNORE,
        DespawnOnExit(AppState::InGame),
        children![(
            Node {
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                padding: UiRect::axes(px(18), px(8)),
                row_gap: px(2),
                border: UiRect::all(px(1)),
                border_radius: BorderRadius::all(px(2)),
                ..default()
            },
            BackgroundColor(PANEL.with_alpha(0.55)),
            BorderColor::all(TEAL_DEEP),
            children![
                (HudBig, fonts.text("", Face::Display, 700, 26.0, TEAL_HI, 0.06)),
                (HudLine, fonts.text("", Face::Display, 600, 16.0, TEXT_HI, 0.08)),
            ],
        )],
    ));
    commands.spawn((
        ConsolePrompt,
        Node {
            position_type: PositionType::Absolute,
            width: percent(100),
            top: percent(58),
            justify_content: JustifyContent::Center,
            ..default()
        },
        Visibility::Hidden,
        Pickable::IGNORE,
        DespawnOnExit(AppState::InGame),
        children![(Text::new(""), fonts.font(Face::Display, 700, 18.0), TextColor(TEAL_INK))],
    ));
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn update_hud(
    time: Res<Time>,
    rdata: Res<RangeData>,
    view: Res<RangeView>,
    settings: Res<Settings>,
    screens: Res<Screens>,
    target: Res<ConsoleTarget>,
    me: Query<&PlayerId, With<Controlled>>,
    stations: Query<&RangeStation>,
    mut done_since: Local<Option<(u16, u32, f32)>>,
    mut hud: Query<&mut Visibility, (With<RangeHud>, Without<ConsolePrompt>)>,
    mut prompt: Query<(&mut Visibility, &Children), (With<ConsolePrompt>, Without<RangeHud>)>,
    mut big: Query<&mut Text, (With<HudBig>, Without<HudLine>)>,
    mut line: Query<&mut Text, (With<HudLine>, Without<HudBig>)>,
    mut texts: Query<&mut Text, (Without<HudBig>, Without<HudLine>)>,
) {
    let open = screens.is_empty();
    let my = me.iter().next().map(|p| p.0);
    let now = time.elapsed_secs();
    // Our run: live, or just done (shown for a while).
    let mine = stations
        .iter()
        .map(|s| &s.0)
        .filter(|s| my.is_some() && s.owner == my)
        .max_by_key(|s| (s.phase.live(), s.runs));
    let shown = mine.and_then(|st| {
        if let Phase::Done { .. } = st.phase {
            let since = match *done_since {
                Some((i, run, t)) if i == st.index && run == st.runs => t,
                _ => {
                    *done_since = Some((st.index, st.runs, now));
                    now
                }
            };
            if now - since > rdata.modes.hud.done_hold_s {
                return None;
            }
        }
        hud_lines(st, &rdata.modes)
    });
    for mut v in &mut hud {
        v.set_if_neq(if open && shown.is_some() { Visibility::Inherited } else { Visibility::Hidden });
    }
    if let Some((b, l)) = shown {
        for mut t in &mut big {
            if t.0 != b {
                t.0 = b.clone();
            }
        }
        for mut t in &mut line {
            if t.0 != l {
                t.0 = l.clone();
            }
        }
    }
    // The console prompt.
    let words = target.0.filter(|_| open).and_then(|ix| {
        let (def, _) = view.get(ix)?;
        let key =
            settings.keybinds.get(Action::Interact).iter().flatten().next().map_or("F".to_string(), |b| b.label());
        let st = stations.iter().find(|s| s.0.index == ix).map(|s| &s.0);
        let what = st.and_then(|s| s.setup.as_ref()).and_then(|s| rdata.modes.drill(&s.drill)).map(|d| d.name.clone());
        let what = if def.kind == StationKind::GrenadeYard { Some("DUMMIES".to_string()) } else { what };
        Some(format!("[{key}]  {}{}", def.name, what.map_or(String::new(), |w| format!("  ·  {w}"))))
    });
    for (mut v, children) in &mut prompt {
        v.set_if_neq(if words.is_some() { Visibility::Inherited } else { Visibility::Hidden });
        if let Some(w) = &words {
            for c in children.iter() {
                if let Ok(mut t) = texts.get_mut(c)
                    && &t.0 != w
                {
                    t.0 = w.clone();
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use vetf_sim::drill::{StationsFile, Tally};

    fn station(id: &str) -> StationDef {
        StationsFile::embedded().for_map("range").iter().find(|s| s.id == id).unwrap().clone()
    }

    #[test]
    fn the_console_in_reach_and_in_view_is_the_one() {
        let eye = Vec3::new(0.0, 1.6, 0.0);
        let consoles =
            [(0u16, Vec3::new(0.0, 1.1, -1.5)), (1, Vec3::new(1.5, 1.1, -1.4)), (2, Vec3::new(0.0, 1.1, -4.0))];
        let ahead = Vec3::new(0.0, -0.3, -1.0).normalize();
        assert_eq!(console_in_reach(eye, ahead, consoles.into_iter(), 2.2, 25.0), Some(0));
        let right = Vec3::new(1.0, -0.3, -1.0).normalize();
        assert_eq!(console_in_reach(eye, right, consoles.into_iter(), 2.2, 25.0), Some(1));
        let away = Vec3::new(0.0, 0.0, 1.0);
        assert_eq!(console_in_reach(eye, away, consoles.into_iter(), 2.2, 25.0), None, "behind you");
        // The Yard's lane consoles are in reach from the bay (the shooter's mark).
        let lane = station("lane_3").geo();
        let eye = lane.stand + Vec3::Y * 1.6;
        let dir = (lane.console - eye).normalize();
        assert_eq!(console_in_reach(eye, dir, [(2u16, lane.console)].into_iter(), 2.2, 25.0), Some(2));
    }

    #[test]
    fn the_menu_offers_what_the_station_and_drill_take() {
        let (modes, data) = (RangeModesFile::embedded(), vetf_sim::GameData::embedded());
        let def = station("lane_2");
        let geo = def.geo();
        let setup = Setup::default_for(&modes, &def, &geo).unwrap();
        let rows = menu_rows(&modes, &def, &geo, &setup, &data);
        let labels: Vec<&str> = rows.iter().map(|(l, _)| l.as_str()).collect();
        assert_eq!(labels, ["DRILL", "DISTANCE", "BEHAVIOUR", "DIFFICULTY", "ROUND", "ARMOR"]);
        assert!(
            rows[0].1.iter().all(|(_, a, ..)| !matches!(a, MenuAct::Drill(d) if d == "gridshot")),
            "no aim drill on a lane"
        );
        // The AR mode offers its gun; the custom band brings MIN and MAX.
        let ar = picked(&modes, &geo, &setup, &MenuAct::Drill("ar".into()));
        assert_eq!(ar.drill, "ar");
        assert!(ar.use_gun);
        let custom = picked(&modes, &geo, &ar, &MenuAct::Custom);
        let rows = menu_rows(&modes, &def, &geo, &custom, &data);
        assert!(rows.iter().any(|(l, _)| l == "MIN · MAX"));
        let gun = rows.iter().find(|(l, _)| l == "GUN").unwrap();
        assert!(gun.1[0].0.contains("MAKO"), "{}", gun.1[0].0);
        // MIN never passes MAX.
        let mut s = custom.clone();
        for _ in 0..200 {
            s = picked(&modes, &geo, &s, &MenuAct::Step(false, 1));
        }
        let BandPick::Custom { min_m, max_m } = s.band else { panic!() };
        assert!(min_m < max_m && max_m - min_m >= modes.custom.step_m - 1e-3);
        assert!(s.resolve(&modes, &def, &geo).is_ok(), "a picked setup is one the host takes");
        // A side range: the aim drills, no distance or behaviour.
        let booth = station("gridshot_a");
        let bg = booth.geo();
        let bs = Setup::default_for(&modes, &booth, &bg).unwrap();
        let labels: Vec<String> = menu_rows(&modes, &booth, &bg, &bs, &data).into_iter().map(|(l, _)| l).collect();
        assert_eq!(labels, ["DRILL", "DIFFICULTY", "TIME"]);
        // Bands the station's field does not reach are shown but not usable.
        let lane = menu_rows(&modes, &def, &geo, &setup, &data);
        let bands = &lane.iter().find(|(l, _)| l == "DISTANCE").unwrap().1;
        assert!(bands.iter().all(|(.., usable)| *usable), "a lane reaches 8-300 m");
    }

    #[test]
    fn the_hud_counts_the_round_without_ammo() {
        let modes = RangeModesFile::embedded();
        let def = station("field");
        let geo = def.geo();
        let mut st = StationState::new(8, "field");
        st.setup = Setup::default_for(&modes, &def, &geo);
        st.phase = Phase::Running;
        st.clock_s = 12.0;
        st.tally = Tally {
            total: 30,
            kills: 9,
            escaped: 2,
            hits: 12,
            head_hits: 9,
            shots: 24,
            score: 700,
            ..Tally::default()
        };
        let (big, line) = hud_lines(&st, &modes).unwrap();
        assert_eq!(big, "RANGE ROUND  0:12.0");
        assert_eq!(line, "BOTS LEFT 19  ·  KILLS 9/30  ·  HS 75%  ·  ACC 50%  ·  SCORE 700");
        for w in ["AMMO", "ROUNDS", "MAG"] {
            assert!(!line.contains(w) && !big.contains(w));
        }
        st.phase = Phase::Countdown;
        st.clock_s = 0.3;
        assert_eq!(hud_lines(&st, &modes).unwrap().0, "RANGE ROUND  1");
        st.phase = Phase::Done { stopped: false };
        st.best = Some(900);
        assert_eq!(hud_lines(&st, &modes).unwrap(), ("DONE".into(), "SCORE 700 · BEST 900".into()));
        st.phase = Phase::Idle;
        assert!(hud_lines(&st, &modes).is_none());
        assert!(status_line(Some(&st), Some(1)).starts_with("FREE"));
    }
}
