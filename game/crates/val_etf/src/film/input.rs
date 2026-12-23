//! Keys and buttons while a film plays: they are the film's alone. They are read here from the raw events, before anything
//! else in the frame, and taken away from everyone after that. It goes on after the film until every key held then is up,
//! so the ESC that skipped it does not also close something in the menu.

use bevy::input::keyboard::{Key, KeyboardFocusLost, KeyboardInput};
use bevy::input::mouse::MouseButtonInput;
use bevy::input::{ButtonState, InputSystems};
use bevy::input_focus::InputFocusSystems;
use bevy::platform::collections::HashMap;
use bevy::prelude::*;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum Button {
    Key(KeyCode),
    Mouse(MouseButton),
}

impl Button {
    /// Held, it skips the film.
    fn skips(self) -> bool {
        matches!(
            self,
            Button::Key(KeyCode::Space | KeyCode::Escape | KeyCode::Enter | KeyCode::NumpadEnter)
                | Button::Mouse(MouseButton::Left)
        )
    }
}

/// What is held down now, and whether it was pressed during the film: the ENTER that started it does not skip it.
#[derive(Resource, Debug, Default)]
pub(super) struct FilmInput {
    down: HashMap<Button, bool>,
    playing: bool,
    pressed: bool,
}

impl FilmInput {
    pub fn begin(&mut self) {
        self.playing = true;
        self.pressed = false;
        self.down.values_mut().for_each(|fresh| *fresh = false);
    }

    pub fn end(&mut self) {
        self.playing = false;
    }

    /// Whether anything was pressed since the last look.
    pub fn take_pressed(&mut self) -> bool {
        std::mem::take(&mut self.pressed)
    }

    pub fn skip_held(&self) -> bool {
        self.down.iter().any(|(b, fresh)| *fresh && b.skips())
    }

    fn set(&mut self, button: Button, state: ButtonState) {
        match state {
            // (A held key repeats: only its first event is a press.)
            ButtonState::Pressed if !self.down.contains_key(&button) => {
                self.down.insert(button, self.playing);
                self.pressed = self.playing;
            }
            ButtonState::Pressed => {}
            ButtonState::Released => {
                self.down.remove(&button);
            }
        }
    }
}

pub(super) fn plugin(app: &mut App) {
    app.init_resource::<FilmInput>()
        .add_systems(PreUpdate, read.after(InputSystems).before(InputFocusSystems::Dispatch));
}

fn read(
    mut film: ResMut<FilmInput>,
    mut lost: MessageReader<KeyboardFocusLost>,
    mut mouse: MessageReader<MouseButtonInput>,
    mut events: ResMut<Messages<KeyboardInput>>,
    mut seen: Local<Option<bevy::ecs::message::MessageCursor<KeyboardInput>>>,
    mut keys: ResMut<ButtonInput<KeyCode>>,
    mut logical: ResMut<ButtonInput<Key>>,
    mut buttons: ResMut<ButtonInput<MouseButton>>,
) {
    // Whether the menu may have this frame's events is decided before they are read: the release that lets go of the
    // last key is still the film's.
    let ours = film.playing || film.down.values().any(|fresh| *fresh);
    let seen = seen.get_or_insert_with(|| events.get_cursor());
    for e in seen.read(&events) {
        film.set(Button::Key(e.key_code), e.state);
    }
    for e in mouse.read() {
        film.set(Button::Mouse(e.button), e.state);
    }
    // Another window took the keyboard: the releases go there.
    if lost.read().next().is_some() {
        film.down.clear();
    }
    if ours {
        keys.reset_all();
        logical.reset_all();
        buttons.reset_all();
        events.clear();
    }
}
