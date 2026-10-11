//! The HUD's ultimate meter (frames): bottom centre, only for a frame with an ultimate. The Ultimate key's cap, the
//! charge as a bar and a percentage, ULTIMATE READY when full, and a short toast when it fires (the placeholder's:
//! NO ULTIMATE YET). Additive: nothing in `hud.rs` changes.

use crate::AppState;
use crate::config::Data;
use crate::screens::Screens;
use crate::settings::{Action, Settings};
use crate::ui_kit::{self as kit, Face, UiFonts};
use bevy::prelude::*;
use lightyear::prelude::Controlled;
use vetf_net::{PlayerAbility, PlayerLoadout, Vitals};
use vetf_sim::frame::{AbilityState, ChargeSpec};

pub struct UltHudPlugin;

impl Plugin for UltHudPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(OnEnter(AppState::InGame), spawn_meter)
            .add_systems(Update, update_meter.run_if(in_state(AppState::InGame)));
    }
}

/// How long the fired toast stays (s).
const TOAST_S: f32 = 1.6;
/// The bar's width (px at 1080p).
const BAR_W: f32 = 120.0;

#[derive(Component)]
struct MeterRoot;
#[derive(Component)]
struct MeterKey;
#[derive(Component)]
struct MeterFill;
#[derive(Component)]
struct MeterText;
#[derive(Component)]
struct MeterToast;

fn spawn_meter(mut commands: Commands, fonts: Res<UiFonts>) {
    commands.spawn((
        Name::new("ultimate meter"),
        MeterRoot,
        Node {
            position_type: PositionType::Absolute,
            width: percent(100),
            bottom: px(40),
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Center,
            row_gap: px(4),
            ..default()
        },
        Visibility::Hidden,
        Pickable::IGNORE,
        DespawnOnExit(AppState::InGame),
        children![
            (MeterToast, fonts.text("", Face::Display, 700, 16.0, kit::TEAL, 0.14), Visibility::Hidden),
            (
                Node { column_gap: px(8), align_items: AlignItems::Center, ..default() },
                children![
                    (
                        Node {
                            min_width: px(22),
                            height: px(22),
                            padding: UiRect::horizontal(px(5)),
                            border: UiRect::all(px(1)),
                            border_radius: BorderRadius::all(px(3)),
                            align_items: AlignItems::Center,
                            justify_content: JustifyContent::Center,
                            ..default()
                        },
                        BorderColor::all(kit::STROKE_HI),
                        children![(MeterKey, fonts.text("X", Face::Display, 700, 13.0, kit::TEXT_HI, 0.04))],
                    ),
                    (
                        Node { width: px(BAR_W), height: px(6), ..default() },
                        BackgroundColor(kit::UNLIT),
                        children![(
                            MeterFill,
                            Node { width: percent(0), height: percent(100), ..default() },
                            BackgroundColor(kit::TEXT_HI),
                        )],
                    ),
                    (MeterText, fonts.text("", Face::Display, 700, 14.0, kit::TEXT_MID, 0.14)),
                ],
            ),
        ],
    ));
}

/// The meter's words: ULTIMATE READY when full, RUNNING while it runs, else the charge in whole percent.
pub fn meter_text(s: &AbilityState, c: &ChargeSpec) -> String {
    if s.running() {
        "ULTIMATE RUNNING".into()
    } else if s.ready(c) {
        "ULTIMATE READY".into()
    } else {
        format!("ULTIMATE {}%", (s.frac(c) * 100.0).floor() as u32)
    }
}

#[allow(clippy::type_complexity, clippy::too_many_arguments)]
fn update_meter(
    time: Res<Time>,
    data: Res<Data>,
    settings: Res<Settings>,
    screens: Res<Screens>,
    me: Query<(&PlayerLoadout, &Vitals, Option<&PlayerAbility>), With<Controlled>>,
    mut root: Query<&mut Visibility, With<MeterRoot>>,
    mut fill: Query<(&mut Node, &mut BackgroundColor), With<MeterFill>>,
    mut texts: Query<(&mut Text, &mut TextColor, Has<MeterText>, Has<MeterKey>), Or<(With<MeterText>, With<MeterKey>)>>,
    mut toast: Query<
        (&mut Text, &mut Visibility),
        (With<MeterToast>, Without<MeterRoot>, Without<MeterText>, Without<MeterKey>),
    >,
    mut last_fired: Local<Option<u16>>,
    mut toast_left: Local<f32>,
) {
    let mine = me.iter().next();
    let ult = mine.and_then(|(lo, ..)| lo.0.frame(&data).ultimate);
    let state = mine.and_then(|(.., a)| a.map(|a| a.0)).unwrap_or_default();
    let alive = mine.is_some_and(|(_, v, _)| !v.health.dead);
    let on = ult.is_some() && alive && screens.is_empty();
    for mut v in &mut root {
        v.set_if_neq(if on { Visibility::Inherited } else { Visibility::Hidden });
    }
    // A new fire (its count went up; a new frame starts it over at 0, which is no fire): the toast says what it was.
    let fired_now = last_fired.is_some_and(|n| state.fired > n);
    *last_fired = Some(state.fired);
    *toast_left = if fired_now { TOAST_S } else { (*toast_left - time.delta_secs()).max(0.0) };
    let Some(ult) = ult else { return };
    let c = &ult.charge;
    let ready = state.ready(c);
    let accent = if ready || state.running() { kit::TEAL } else { kit::TEXT_HI };
    for (mut node, mut bg) in &mut fill {
        let w = percent(if state.running() { 100.0 } else { state.frac(c) * 100.0 });
        if node.width != w {
            node.width = w;
        }
        bg.set_if_neq(BackgroundColor(accent));
    }
    let key = settings.keybinds.slot(Action::Ultimate, 0).or(settings.keybinds.slot(Action::Ultimate, 1));
    let key = key.map_or("—".to_string(), |b| b.label());
    let words = meter_text(&state, c);
    for (mut text, mut color, is_text, is_key) in &mut texts {
        let (want, ink) = match (is_text, is_key) {
            (true, _) => (&words, if ready { kit::TEAL } else { kit::TEXT_MID }),
            _ => (&key, kit::TEXT_HI),
        };
        if text.0 != *want {
            text.0 = want.clone();
        }
        color.set_if_neq(TextColor(ink));
    }
    for (mut text, mut vis) in &mut toast {
        let label = ult.kind.label();
        if text.0 != label {
            text.0 = label.into();
        }
        vis.set_if_neq(if *toast_left > 0.0 { Visibility::Inherited } else { Visibility::Hidden });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The meter reads the charge in whole percent (floored: 99.9 % is not READY), READY when full, RUNNING while it
    /// runs.
    #[test]
    fn the_meter_reads_the_charge() {
        let c = ChargeSpec {
            full: 100.0,
            per_s: 0.5,
            per_damage: 0.2,
            per_kill: 15.0,
            duration_s: 3.0,
            keep_on_death: true,
        };
        let at = |charge| AbilityState { charge, ..default() };
        assert_eq!(meter_text(&at(0.0), &c), "ULTIMATE 0%");
        assert_eq!(meter_text(&at(62.0), &c), "ULTIMATE 62%");
        assert_eq!(meter_text(&at(99.9), &c), "ULTIMATE 99%");
        assert_eq!(meter_text(&at(100.0), &c), "ULTIMATE READY");
        let mut s = at(100.0);
        assert!(s.fire(&c));
        assert_eq!(meter_text(&s, &c), "ULTIMATE RUNNING");
    }
}
