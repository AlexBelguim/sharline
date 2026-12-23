//! Setting a key: the picked key of an action listens, and the next key, mouse button or wheel turn is it.

use super::bindings::{Action, Binding};
use super::controls::UiState;
use super::look::Hit;
use super::model::Settings;
use bevy::input::mouse::AccumulatedMouseScroll;
use bevy::prelude::*;

/// What a click on a key sets.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum CapTarget {
    /// The four walking keys, one after another (forward, left, back, right).
    Move(usize),
    Action(Action, usize),
}

/// The key waiting for an input.
#[derive(Resource, Debug, Default, Clone, PartialEq)]
pub struct Listening {
    pub target: Option<CapTarget>,
    /// For Move: which of the four keys is next, and the ones entered so far.
    pub step: usize,
    pub keys: [Option<Binding>; 4],
    /// The wheel turn of this frame was a key: the list does not scroll by it.
    pub wheel: bool,
}

pub const MOVE_STEPS: [&str; 4] = ["Forward", "Left", "Back", "Right"];

/// While a cap listens, the next key, mouse button or wheel turn binds it (runs before the UI sees the
/// input, and swallows it). Backspace clears, Esc cancels. Register it in `screens::EscSystems::Top`
/// (gated on the Settings screen being on top), so its Esc comes before the screen's BACK.
pub fn capture(
    mut listening: ResMut<Listening>,
    mut esc: ResMut<crate::screens::EscPress>,
    mut keys: ResMut<ButtonInput<KeyCode>>,
    mut mouse: ResMut<ButtonInput<MouseButton>>,
    scroll: Res<AccumulatedMouseScroll>,
    ui: Res<UiState>,
    mut settings: ResMut<Settings>,
) {
    let Some(target) = listening.target else { return };
    if esc.take() {
        *listening = Listening::default();
        return;
    }
    let mut got: Option<Option<Binding>> = None;
    if keys.just_pressed(KeyCode::Backspace) {
        keys.clear_just_pressed(KeyCode::Backspace);
        got = Some(None);
    }
    if got.is_none()
        && let Some(k) = { keys.get_just_pressed().copied().find(|k| Binding::is_bindable_key(*k)) }
    {
        keys.clear_just_pressed(k);
        got = Some(Some(Binding::Key(k)));
    }
    if got.is_none()
        && let Some(m) = { mouse.get_just_pressed().copied().next() }
    {
        // A click on another cap moves the listening there (the page handles it); anything else binds.
        let on_other_cap = matches!(ui.over, Some(Hit::Cap(t)) if t != target);
        if !(m == MouseButton::Left && on_other_cap) {
            mouse.clear_just_pressed(m);
            got = Some(Some(Binding::Mouse(m)));
        }
    }
    if got.is_none() && scroll.delta.y != 0.0 {
        listening.wheel = true;
        got = Some(Some(if scroll.delta.y > 0.0 { Binding::WheelUp } else { Binding::WheelDown }));
    }
    let Some(b) = got else { return };
    let mut next = (*settings).clone();
    match target {
        CapTarget::Action(a, slot) => {
            next.keybinds.set(a, slot, b);
            *listening = Listening { wheel: listening.wheel, ..default() };
        }
        CapTarget::Move(slot) => match b {
            None => {
                for a in Action::MOVE {
                    next.keybinds.set(a, slot, None);
                }
                *listening = Listening::default();
            }
            Some(b) => {
                let step = listening.step.min(3);
                listening.keys[step] = Some(b);
                listening.step += 1;
                if listening.step >= 4 {
                    for (a, k) in Action::MOVE.iter().zip(listening.keys) {
                        next.keybinds.set(*a, slot, k);
                    }
                    *listening = Listening { wheel: listening.wheel, ..default() };
                }
            }
        },
    }
    if next != *settings {
        *settings = next;
    }
}
