//! SCRAP CLAW's energy meter on the HUD (DIRECTION_LOG 34): bottom centre (SCRAP CLAW has no ultimate, whose meter
//! sits there), only for a frame with the claw's energy. The ability key's cap (the speed burst), the pool as a bar,
//! and what the energy is doing (ENERGY, BURST, GUARD); the bar dims while there is too little to start either. No
//! number: a bar is enough. Additive: nothing in `hud.rs` changes.

use crate::AppState;
use crate::config::Data;
use crate::screens::Screens;
use crate::settings::{Action, Settings};
use crate::ui_kit::{self as kit, Face, UiFonts};
use bevy::prelude::*;
use lightyear::prelude::Controlled;
use vetf_net::{PlayerItems, PlayerLoadout, Vitals};
use vetf_sim::claw::{ClawAbilities, ClawState};

pub struct ClawHudPlugin;

impl Plugin for ClawHudPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(OnEnter(AppState::InGame), spawn_meter)
            .add_systems(Update, update_meter.run_if(in_state(AppState::InGame)));
    }
}

/// The bar's width (px at 1080p).
const BAR_W: f32 = 160.0;

#[derive(Component)]
struct EnergyRoot;
#[derive(Component)]
struct EnergyKey;
#[derive(Component)]
struct EnergyFill;
#[derive(Component)]
struct EnergyText;

fn spawn_meter(mut commands: Commands, fonts: Res<UiFonts>) {
    commands.spawn((
        Name::new("claw energy meter"),
        EnergyRoot,
        Node {
            position_type: PositionType::Absolute,
            width: percent(100),
            bottom: px(40),
            justify_content: JustifyContent::Center,
            ..default()
        },
        Visibility::Hidden,
        Pickable::IGNORE,
        DespawnOnExit(AppState::InGame),
        children![(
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
                    children![(EnergyKey, fonts.text("E", Face::Display, 700, 13.0, kit::TEXT_HI, 0.04))],
                ),
                (
                    Node { width: px(BAR_W), height: px(6), ..default() },
                    BackgroundColor(kit::UNLIT),
                    children![(
                        EnergyFill,
                        Node { width: percent(100), height: percent(100), ..default() },
                        BackgroundColor(kit::TEAL),
                    )],
                ),
                (EnergyText, fonts.text("ENERGY", Face::Display, 700, 14.0, kit::TEXT_MID, 0.14)),
            ],
        )],
    ));
}

/// What the meter says: GUARD while the guard is up, BURST while the burst runs, else ENERGY.
pub fn energy_text(s: &ClawState) -> &'static str {
    if s.guard.is_some() {
        "GUARD"
    } else if s.burst.is_some() {
        "BURST"
    } else {
        "ENERGY"
    }
}

/// The pool is too low to start the burst or raise the guard (the bar dims).
pub fn too_low(s: &ClawState, a: &ClawAbilities) -> bool {
    let e = s.energy(&a.energy);
    e < a.burst.min_start && e < a.guard.min_start
}

#[allow(clippy::type_complexity)]
fn update_meter(
    data: Res<Data>,
    settings: Res<Settings>,
    screens: Res<Screens>,
    me: Query<(&PlayerLoadout, &Vitals, Option<&PlayerItems>), With<Controlled>>,
    mut root: Query<&mut Visibility, With<EnergyRoot>>,
    mut fill: Query<(&mut Node, &mut BackgroundColor), With<EnergyFill>>,
    mut texts: Query<(&mut Text, &mut TextColor, Has<EnergyText>), Or<(With<EnergyText>, With<EnergyKey>)>>,
) {
    let mine = me.iter().next();
    let abilities = mine.and_then(|(lo, ..)| lo.0.frame(&data).claw_abilities().copied());
    let alive = mine.is_some_and(|(_, v, _)| !v.health.dead);
    let on = abilities.is_some() && alive && screens.is_empty();
    for mut v in &mut root {
        v.set_if_neq(if on { Visibility::Inherited } else { Visibility::Hidden });
    }
    let Some(a) = abilities else { return };
    let state = mine.and_then(|(.., it)| it.map(|i| i.0.claw)).unwrap_or_default();
    let low = too_low(&state, &a);
    let accent = if low { kit::TEXT_LOW } else { kit::TEAL };
    for (mut node, mut bg) in &mut fill {
        let w = percent(state.energy_frac(&a.energy) * 100.0);
        if node.width != w {
            node.width = w;
        }
        bg.set_if_neq(BackgroundColor(accent));
    }
    let key = settings.keybinds.slot(Action::Signature, 0).or(settings.keybinds.slot(Action::Signature, 1));
    let key = key.map_or("—".to_string(), |b| b.label());
    let words = energy_text(&state).to_string();
    for (mut text, mut color, is_text) in &mut texts {
        let (want, ink) = if is_text {
            (&words, if state.burst.is_some() || state.guard.is_some() { kit::TEAL } else { kit::TEXT_MID })
        } else {
            (&key, kit::TEXT_HI)
        };
        if text.0 != *want {
            text.0 = want.clone();
        }
        color.set_if_neq(TextColor(ink));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The words follow what the energy pays for; the bar dims below both abilities' start.
    #[test]
    fn the_meter_says_what_the_energy_does() {
        let game = vetf_sim::GameData::embedded();
        let a = *game.frame("scrap_claw").claw_abilities().unwrap();
        let rest = ClawState::default();
        assert_eq!(energy_text(&rest), "ENERGY");
        assert_eq!(energy_text(&ClawState { burst: Some(3), ..rest }), "BURST");
        assert_eq!(energy_text(&ClawState { guard: Some(3), burst: Some(1), ..rest }), "GUARD");
        assert!(!too_low(&rest, &a));
        assert!(too_low(&ClawState { spent: a.energy.max - 1.0, ..rest }, &a));
        assert_eq!(rest.energy_frac(&a.energy), 1.0);
    }
}
