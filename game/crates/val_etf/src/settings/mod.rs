//! The Settings screen (drawings: `art/mocks/ui_premium_settings`): seven pages, each one list of rows, with a picture
//! of what the picked row does at the right. It opens over the menu or the match (`Screen::Settings(tab)`) on the last
//! page used. Every row writes [`Settings`] at once; the screen saves `settings.ron` in the user's config folder half a
//! second after the last change, and when it closes.
//!
//! `page.rs` says what stands on each page, `look.rs` draws it, `controls.rs` reads and writes the values and
//! `keybinds.rs` sets a key. This file runs it: the mouse, the keys and the saving.

mod bindings;
mod controls;
mod keybinds;
mod look;
mod model;
mod page;

// The game reads these (sensitivity, field of view, key map, crosshair).
#[allow(unused_imports)]
pub use bindings::*;
#[allow(unused_imports)]
pub use model::*;

use crate::AppState;
use crate::config::Cli;
use crate::menu::front::FrontArt;
use crate::screens::{EscPress, EscSystems, Screen, ScreenRoot, Screens, SettingsTab, screen_on_top};
use crate::ui_kit::*;
use crate::user_config::{self, PlayerProfile};
use crate::world_loot::screen::cursor;
use bevy::clipboard::Clipboard;
use bevy::input::mouse::AccumulatedMouseScroll;
use bevy::input_focus::{FocusCause, InputFocus};
use bevy::prelude::*;
use bevy::text::EditableText;
use bevy::window::PrimaryWindow;
use controls::{
    Ch, FieldKind, Num, UiState, commit_text, edit, get_num, get_toggle, range, set_choice, set_num, set_toggle,
};
use keybinds::{CapTarget, Listening};
use look::{Body, Field, Hit, LIST, ROW_H, TabWord};
use page::{Ctl, Item, items};

pub struct SettingsScreenPlugin;

impl Plugin for SettingsScreenPlugin {
    fn build(&self, app: &mut App) {
        let data = load_data();
        let mut settings: Settings = user_config::load_or_default(FILE);
        settings.complete(&data);
        // An older file moves to today's defaults where it still holds the old ones, once: save it at the new
        // version straight away.
        if settings.migrate(&data.defaults) {
            info!("settings: migrated {FILE} to version {SETTINGS_VERSION}");
            if let Err(e) = user_config::save(FILE, &settings) {
                warn!("cannot save migrated settings: {e}");
            }
        }
        let on_top = || screen_on_top(Screen::Settings(SettingsTab::Gameplay));
        app.insert_resource(data)
            .insert_resource(settings)
            .init_resource::<UiState>()
            .init_resource::<Listening>()
            .init_resource::<SaveTimer>()
            .add_systems(
                Update,
                (
                    demo_open,
                    read_display,
                    open,
                    // A listening key, then a value being typed, take Esc before the screen closes.
                    (keybinds::capture, esc).chain().in_set(EscSystems::Top).run_if(on_top()),
                    sheet_pick,
                    (typing, hotkeys, mouse, build).chain().run_if(on_top()),
                    save_soon,
                )
                    .chain(),
            )
            // Lines round boxes and Behind the HUD restyle every ink box at once (`ui_kit::InkStyle`).
            .add_systems(Update, sync_ink_style);
    }
}

/// The ink-and-cel UI settings into the kit.
fn sync_ink_style(settings: Res<Settings>, mut style: ResMut<InkStyle>) {
    let want = InkStyle {
        heavy: settings.hud.ui_outline == UiOutline::Heavy,
        see_through: settings.hud.hud_surfaces == HudSurfaces::SeeThrough,
    };
    if *style != want {
        *style = want;
    }
}

/// The tab a screen push names, or the last one used when it names the default (the main menu's Settings).
fn opening_tab(pushed: SettingsTab, last: Tab) -> Tab {
    if pushed == SettingsTab::default() { last } else { Tab::from_screen(pushed) }
}

fn top_tab(screens: &Screens) -> Option<SettingsTab> {
    match screens.top() {
        Some(Screen::Settings(t)) => Some(t),
        _ => None,
    }
}

/// The SCAN skill is switched on (`frames.ron` `scan.enabled`).
fn scan_on(game: Option<&crate::config::Data>) -> bool {
    game.is_none_or(|g| g.frames.scan.enabled)
}

fn open(
    mut screens: ResMut<Screens>,
    roots: Query<&ScreenRoot>,
    mut settings: ResMut<Settings>,
    mut ui: ResMut<UiState>,
    mut listening: ResMut<Listening>,
    fonts: Res<UiFonts>,
    mut commands: Commands,
) {
    let Some(pushed) = top_tab(&screens) else { return };
    if roots.iter().any(|r| matches!(r.0, Screen::Settings(_))) {
        return;
    }
    // Nothing left over from one that was closed from outside (match end, a disconnect).
    *listening = Listening::default();
    let tab = opening_tab(pushed, settings.last_tab);
    to_tab(&mut screens, &mut settings, &mut ui, tab);
    let depth = screens.iter().position(|s| matches!(s, Screen::Settings(_))).unwrap_or(0) as i32;
    look::root(&mut commands, &fonts, Screen::Settings(tab.screen()), 100 + depth * 10);
}

fn to_tab(screens: &mut Screens, settings: &mut ResMut<Settings>, ui: &mut UiState, tab: Tab) {
    screens.replace_top(Screen::Settings(tab.screen()));
    edit(settings, |s| s.last_tab = tab);
    // (every page starts with a heading)
    (ui.sel, ui.scroll, ui.sure) = (1, 0.0, false);
    (ui.typing, ui.drag) = (None, None);
}

// ---------------------------------------------------------------------------------------------- input

/// Set a number or a choice, through a copy, so that nothing is saved when nothing changed.
fn change(settings: &mut ResMut<Settings>, f: impl FnOnce(&mut Settings)) {
    edit(settings, f);
}

/// The value being typed: Enter keeps it, and so does whatever ends the typing but Esc.
#[allow(clippy::too_many_arguments)]
fn typing(
    fields: Query<(Entity, &Field, &EditableText)>,
    mut focus: ResMut<InputFocus>,
    keys: Res<ButtonInput<KeyCode>>,
    buttons: Res<ButtonInput<MouseButton>>,
    mut settings: ResMut<Settings>,
    mut ui: ResMut<UiState>,
    data: Res<SettingsData>,
    mut profile: ResMut<PlayerProfile>,
    mut session: ResMut<crate::net::Session>,
    mut held: Local<Option<Entity>>,
) {
    if ui.typing.is_none() {
        if held.take().is_some_and(|e| focus.get() == Some(e)) {
            focus.clear();
        }
        return;
    }
    let Some((e, f, text)) = fields.iter().next() else { return };
    if *held != Some(e) {
        *held = Some(e);
        focus.set(e, FocusCause::Navigated);
        return;
    }
    let typed = text.value().to_string();
    if ui.typing.as_ref().is_some_and(|(_, t)| *t != typed) {
        ui.typing = Some((f.0, typed.clone()));
    }
    let enter = keys.just_pressed(KeyCode::Enter) || keys.just_pressed(KeyCode::NumpadEnter);
    let clicked_out = buttons.just_pressed(MouseButton::Left) && ui.over != Some(Hit::Type(f.0));
    if enter || clicked_out || focus.get() != Some(e) {
        ui.typing = None;
        *held = None;
        commit_text(f.0, &typed, &mut settings, &mut ui, &data, &mut profile, &mut session);
        if focus.get() == Some(e) {
            focus.clear();
        }
    }
}

/// One step to the left or the right on a row.
fn step(ctl: Ctl, by: i32, settings: &mut ResMut<Settings>, ui: &mut UiState, d: &SettingsData) {
    match ctl {
        Ctl::Pick(c, off) => pick(c, by, off, settings, ui, d),
        Ctl::Import => pick(Ch::ImportGame, by, &[], settings, ui, d),
        Ctl::Toggle(t) => change(settings, |s| set_toggle(s, t, !get_toggle(s, t))),
        Ctl::Slide(n) => slide(n, get_num(settings, ui, d, n) + range(d, n).step * by as f32, settings, ui, d),
        Ctl::Colour => {
            let now = settings.crosshair_rgb();
            let n = SWATCHES.len() as i32;
            let at = SWATCHES.iter().position(|s| s.1 == now).map_or(if by > 0 { -1 } else { n }, |i| i as i32);
            let next = SWATCHES[(at + by).rem_euclid(n) as usize].1;
            change(settings, |s| s.crosshair.color = hex_string(next));
        }
        Ctl::Type(_) | Ctl::Code | Ctl::Move | Ctl::Key(_) | Ctl::Fixed(_) => {}
    }
}

fn pick(c: Ch, by: i32, off: &[usize], settings: &mut ResMut<Settings>, ui: &mut UiState, d: &SettingsData) {
    if let Some(i) = page::next(c, by, off, settings, ui, d) {
        change(settings, |s| set_choice(s, ui, d, c, i));
    }
}

fn slide(n: Num, v: f32, settings: &mut ResMut<Settings>, ui: &mut UiState, d: &SettingsData) {
    change(settings, |s| set_num(s, ui, d, n, v));
}

/// The next row up or down (headings are passed over), and the list along with it.
fn go(ui: &mut UiState, items: &[Item], by: i32) {
    let mut i = ui.sel as i32;
    loop {
        i += by;
        match usize::try_from(i).ok().and_then(|k| items.get(k)) {
            None => return,
            Some(Item::Row(_)) => break,
            Some(Item::Cap(_)) => {}
        }
    }
    ui.sel = i as usize;
    let (tops, long) = look::tops(items);
    // (with the heading over it)
    let top = tops[ui.sel.saturating_sub(1)];
    let end = tops[ui.sel] + ROW_H - LIST.height();
    ui.scroll = ui.scroll.max(end).min(top).clamp(0.0, (long - LIST.height()).max(0.0));
}

/// Up and Down pick a row, Left and Right change it (held: on and on), Enter types a value or sets a key, Q and E turn
/// the page.
#[allow(clippy::too_many_arguments)]
fn hotkeys(
    keys: Res<ButtonInput<KeyCode>>,
    time: Res<Time<Real>>,
    data: Res<SettingsData>,
    game: Option<Res<crate::config::Data>>,
    mut listening: ResMut<Listening>,
    mut ui: ResMut<UiState>,
    mut screens: ResMut<Screens>,
    mut settings: ResMut<Settings>,
    mut held: Local<f32>,
) {
    if ui.typing.is_some() || listening.target.is_some() {
        return;
    }
    let Some(tab) = top_tab(&screens).map(Tab::from_screen) else { return };
    for (key, by) in [(KeyCode::KeyQ, -1), (KeyCode::KeyE, 1)] {
        if keys.just_pressed(key) {
            to_tab(&mut screens, &mut settings, &mut ui, tab.step(by));
            return;
        }
    }
    let axis = |a: KeyCode, b: KeyCode, f: &dyn Fn(KeyCode) -> bool| i32::from(f(b)) - i32::from(f(a));
    let (just, down) = (|k| keys.just_pressed(k), |k| keys.pressed(k));
    let (up_down, sideways) = ((KeyCode::ArrowUp, KeyCode::ArrowDown), (KeyCode::ArrowLeft, KeyCode::ArrowRight));
    // Held, an arrow goes on after a moment.
    const WAIT_S: f32 = 0.35;
    const AGAIN_S: f32 = 0.05;
    let any = axis(up_down.0, up_down.1, &down) != 0 || axis(sideways.0, sideways.1, &down) != 0;
    *held = if any { *held + time.delta_secs() } else { 0.0 };
    let again = *held > WAIT_S;
    if again {
        *held -= AGAIN_S;
    }
    let turn = |(a, b)| {
        let now = axis(a, b, &just);
        if now == 0 && again { axis(a, b, &down) } else { now }
    };
    let items = items(tab, &data, scan_on(game.as_deref()));
    let by = turn(up_down);
    if by != 0 {
        go(&mut ui, &items, by);
        ui.sure = false;
    }
    let Some(Item::Row(row)) = items.get(ui.sel) else { return };
    let by = turn(sideways);
    if by != 0 && !row.later {
        step(row.ctl, by, &mut settings, &mut ui, &data);
    }
    if keys.just_pressed(KeyCode::Enter) {
        match row.ctl {
            Ctl::Key(a) => *listening = Listening { target: Some(CapTarget::Action(a, 0)), ..default() },
            Ctl::Move => *listening = Listening { target: Some(CapTarget::Move(0)), ..default() },
            _ if row.later => {}
            Ctl::Slide(n) => ui.typing = Some((FieldKind::Num(n), String::new())),
            Ctl::Type(k) => ui.typing = Some((k, String::new())),
            Ctl::Import => ui.typing = Some((FieldKind::Num(Num::ImportSens), String::new())),
            ctl => step(ctl, 1, &mut settings, &mut ui, &data),
        }
    }
}

/// A pasted crosshair code (lines held to their ranges); `None` when the text is not a code.
fn pasted(s: &Settings, ui: &mut UiState, d: &SettingsData, text: &str) -> Option<Settings> {
    let mut next = s.clone();
    if !parse_crosshair_code(text, &mut next.crosshair) {
        return None;
    }
    for n in [Num::XhLength, Num::XhGap, Num::XhWidth] {
        let v = get_num(&next, ui, d, n);
        set_num(&mut next, ui, d, n, v);
    }
    Some(next)
}

#[allow(clippy::too_many_arguments)]
fn mouse(
    windows: Query<&Window, With<PrimaryWindow>>,
    scale: Res<UiScale>,
    buttons: Res<ButtonInput<MouseButton>>,
    wheel: Res<AccumulatedMouseScroll>,
    tabs: Query<(&Interaction, &TabWord), Changed<Interaction>>,
    data: Res<SettingsData>,
    game: Option<Res<crate::config::Data>>,
    clipboard: Option<ResMut<Clipboard>>,
    mut listening: ResMut<Listening>,
    mut ui: ResMut<UiState>,
    mut screens: ResMut<Screens>,
    mut settings: ResMut<Settings>,
    (mut timer, mut was): (ResMut<SaveTimer>, Local<Option<Vec2>>),
) {
    let turned = if std::mem::take(&mut listening.bypass_change_detection().wheel) { 0.0 } else { wheel.delta.y };
    let Some(tab) = top_tab(&screens).map(Tab::from_screen) else { return };
    if let Some((_, t)) = tabs.iter().find(|(i, _)| **i == Interaction::Pressed)
        && t.0 != tab
    {
        *listening = Listening::default();
        to_tab(&mut screens, &mut settings, &mut ui, t.0);
        return;
    }
    let Some(pos) = cursor(&windows, scale.0) else { return };
    let items = items(tab, &data, scan_on(game.as_deref()));
    if let Some((n, x, w)) = ui.drag {
        if buttons.pressed(MouseButton::Left) {
            slide(n, range(&data, n).at((pos.x - x) / w), &mut settings, &mut ui, &data);
            return;
        }
        ui.drag = None;
    }
    if turned != 0.0 && LIST.contains(pos) && listening.target.is_none() && ui.typing.is_none() {
        let long = look::tops(&items).1;
        let to = (ui.scroll - turned.signum() * ROW_H).clamp(0.0, (long - LIST.height()).max(0.0));
        if ui.scroll != to {
            ui.scroll = to;
            // (what the cursor is on is known once the list is drawn there)
            *was = None;
            return;
        }
    }
    let over = ui.hits.iter().rev().find(|(r, _)| r.contains(pos)).map(|h| h.1);
    if ui.over != over {
        ui.over = over;
    }
    // The row under the cursor is the picked one, once the mouse moves: the arrow keys have it otherwise.
    let moved = was.replace(pos) != Some(pos);
    let click = buttons.just_pressed(MouseButton::Left);
    let row = ui.hits.iter().find(|(r, h)| matches!(h, Hit::Row(_)) && r.contains(pos)).map(|h| h.1);
    if let Some(Hit::Row(i)) = row
        && (moved || click)
        && listening.target.is_none()
        && ui.typing.is_none()
        && ui.sel != i
    {
        ui.sel = i;
    }
    if !click {
        return;
    }
    let sure = std::mem::take(&mut ui.sure);
    let mut clipboard = clipboard;
    match over {
        None | Some(Hit::Row(_)) => {}
        Some(Hit::Step(i, by)) => {
            if let Some(Item::Row(r)) = items.get(i) {
                step(r.ctl, by, &mut settings, &mut ui, &data);
            }
        }
        Some(Hit::Track(n, x, w)) => {
            ui.drag = Some((n, x, w));
            slide(n, range(&data, n).at((pos.x - x) / w), &mut settings, &mut ui, &data);
        }
        Some(Hit::Type(k)) => {
            if ui.typing.is_none() {
                ui.typing = Some((k, String::new()));
            }
        }
        Some(Hit::Swatch(i)) => change(&mut settings, |s| s.crosshair.color = hex_string(SWATCHES[i].1)),
        Some(Hit::Copy) => {
            let done = clipboard.as_deref_mut().map(|c| c.set_text(settings.crosshair_code()));
            let said = if matches!(done, Some(Ok(()))) { "Copied" } else { "Cannot copy" };
            ui.note = Some((said.into(), 2.0));
        }
        Some(Hit::Paste) => {
            let text = clipboard.as_deref_mut().and_then(|c| c.fetch_text().poll_result()).and_then(Result::ok);
            let next = text.and_then(|t| pasted(&settings, &mut ui, &data, &t));
            ui.note = Some((if next.is_some() { "Pasted" } else { "That is not a crosshair code" }.into(), 2.0));
            if let Some(next) = next {
                change(&mut settings, |s| *s = next);
            }
        }
        Some(Hit::Cap(t)) => *listening = Listening { target: Some(t), ..default() },
        Some(Hit::Behind(i)) => ui.preview_bg = PreviewBg::from_index(i),
        Some(Hit::Reset) if !sure => ui.sure = true,
        Some(Hit::Reset) => change(&mut settings, |s| s.reset_tab(tab, &data.defaults)),
        Some(Hit::Done) => {
            save_now(&settings, &mut ui, &mut timer);
            screens.pop();
        }
    }
}

/// Esc drops what is being typed; otherwise it saves, and the screen closes (`screens::back_on_esc`). A listening key
/// took its Esc already (`keybinds::capture`).
fn esc(mut esc: ResMut<EscPress>, mut ui: ResMut<UiState>, settings: Res<Settings>, mut timer: ResMut<SaveTimer>) {
    if !esc.pending() {
        return;
    }
    if ui.typing.take().is_some() {
        esc.take();
    } else {
        save_now(&settings, &mut ui, &mut timer);
    }
}

// ---------------------------------------------------------------------------------------------- the page

/// Builds the page when it opens and again whenever something on it changes.
#[allow(clippy::too_many_arguments)]
fn build(
    mut commands: Commands,
    time: Res<Time<Real>>,
    screens: Res<Screens>,
    bodies: Query<(Entity, Ref<Body>)>,
    settings: Res<Settings>,
    data: Res<SettingsData>,
    profile: Res<PlayerProfile>,
    listening: Res<Listening>,
    game: Option<Res<crate::config::Data>>,
    (fonts, images, server, art): (Res<UiFonts>, Res<UiImages>, Res<AssetServer>, Option<Res<FrontArt>>),
    mut ui: ResMut<UiState>,
    mut built: Local<Option<String>>,
) {
    if let Some((_, t)) = ui.note.as_mut() {
        *t -= time.delta_secs();
        if *t <= 0.0 {
            ui.note = None;
        }
    }
    let Some(tab) = top_tab(&screens).map(Tab::from_screen) else { return };
    let Some((body, new)) = bodies.iter().next() else { return };
    // (what is typed so far is the field's own business)
    let now = format!(
        "{tab:?}{:?}{:?}{:?}{:?}{}",
        (ui.sel, ui.scroll, ui.sure, ui.preview_bg, ui.typing.as_ref().map(|t| t.0)),
        (listening.target, listening.step, listening.keys),
        (ui.note.as_ref().map(|n| &n.0), &ui.display, &profile.name),
        *settings,
        art.is_some(),
    );
    if !new.is_added() && built.as_ref() == Some(&now) {
        return;
    }
    *built = Some(now);
    let items = items(tab, &data, scan_on(game.as_deref()));
    let mut hits = Vec::new();
    let view = look::View {
        fonts: &fonts,
        images: &images,
        server: &server,
        slant: art.as_deref().map(FrontArt::orange),
        s: &settings,
        ui: &ui,
        data: &data,
        profile: &profile,
        listening: &listening,
        tab,
        items: &items,
    };
    commands.entity(body).despawn_related::<Children>().with_children(|p| hits = look::build(p, &view));
    ui.hits = hits;
}

/// Puts a page up for its picture (`ui_sheet.rs`): row `sel` picked, and its key listening.
pub(crate) fn sheet(world: &mut World, tab: SettingsTab, sel: usize, listen: bool) {
    let mut screens = world.resource_mut::<Screens>();
    screens.clear();
    screens.push(Screen::Settings(tab));
    let of = Tab::from_screen(tab);
    world.resource_mut::<Settings>().last_tab = of;
    let scan = scan_on(world.get_resource::<crate::config::Data>());
    let row = items(of, world.resource::<SettingsData>(), scan).into_iter().nth(sel);
    let target = match row {
        Some(Item::Row(page::Row { ctl: Ctl::Key(a), .. })) if listen => Some(CapTarget::Action(a, 0)),
        _ => None,
    };
    // (after it has opened, which picks the first row)
    world.spawn(SheetPick(sel, target));
}

/// See [`sheet`].
#[derive(Component)]
struct SheetPick(usize, Option<CapTarget>);

fn sheet_pick(
    mut commands: Commands,
    picks: Query<(Entity, &SheetPick)>,
    bodies: Query<(), With<Body>>,
    mut ui: ResMut<UiState>,
    mut listening: ResMut<Listening>,
) {
    for (e, p) in &picks {
        if !bodies.is_empty() {
            (ui.sel, listening.target) = (p.0, p.1);
            commands.entity(e).despawn();
        }
    }
}

// ---------------------------------------------------------------------------------------------- saving

/// Seconds until the next save (none pending).
#[derive(Resource, Default)]
struct SaveTimer(Option<f32>);

const SAVE_DELAY_S: f32 = 0.5;

fn save_now(settings: &Settings, ui: &mut UiState, timer: &mut SaveTimer) {
    timer.0 = None;
    match user_config::save(FILE, settings) {
        Ok(()) => {}
        Err(e) => {
            warn!("cannot save settings: {e}");
            ui.note = Some((format!("Not saved: {e}"), 8.0));
        }
    }
}

/// Save half a second after the last change (real time: a game played alone is paused under the settings).
fn save_soon(settings: Res<Settings>, mut ui: ResMut<UiState>, mut timer: ResMut<SaveTimer>, time: Res<Time<Real>>) {
    if settings.is_changed() && !settings.is_added() {
        timer.0 = Some(SAVE_DELAY_S);
    }
    if let Some(t) = timer.0.as_mut() {
        *t -= time.delta_secs();
        if *t <= 0.0 {
            save_now(&settings, &mut ui, &mut timer);
        }
    }
}

// ---------------------------------------------------------------------------------------------- display, demo

/// The monitor's modes and refresh rate, for VIDEO's resolution and frame-limit lists.
fn read_display(
    monitors: Query<(&bevy::window::Monitor, Has<bevy::window::PrimaryMonitor>)>,
    mut ui: ResMut<UiState>,
    mut done: Local<bool>,
) {
    if *done {
        return;
    }
    let Some((m, _)) = monitors.iter().find(|(_, p)| *p).or_else(|| monitors.iter().next()) else { return };
    *done = true;
    let mut modes: Vec<Resolution> = m
        .video_modes
        .iter()
        .map(|v| Resolution {
            width: v.physical_size.x,
            height: v.physical_size.y,
            refresh_mhz: v.refresh_rate_millihertz,
        })
        .collect();
    modes.sort_by_key(|r| std::cmp::Reverse((r.width, r.height, r.refresh_mhz)));
    modes.dedup();
    ui.display = controls::DisplayInfo {
        modes,
        native: Some(Resolution {
            width: m.physical_width,
            height: m.physical_height,
            refresh_mhz: m.refresh_rate_millihertz.unwrap_or(0),
        }),
        refresh_hz: m.refresh_rate_millihertz.map(|mhz| (mhz + 500) / 1000),
    };
}

/// `--demo-ui settings-gameplay | settings-mouse | settings-crosshair | settings-keybinds | settings-video | settings-audio |
/// settings-hud`: open Settings on that tab from the main menu, for screenshots.
fn demo_open(
    cli: Res<Cli>,
    state: Res<State<AppState>>,
    mut screens: ResMut<Screens>,
    mut settings: ResMut<Settings>,
    mut done: Local<bool>,
) {
    let Some(demo) = cli.demo_ui.as_deref().and_then(|d| d.strip_prefix("settings-")) else { return };
    if *done || *state.get() != AppState::MainMenu || !screens.is_empty() {
        return;
    }
    let tab = match demo {
        "gameplay" => Tab::Gameplay,
        "mouse" => Tab::MouseAim,
        "crosshair" => Tab::Crosshair,
        "keybinds" => Tab::Keybinds,
        "video" => Tab::Video,
        "audio" => Tab::Audio,
        "hud" => Tab::Hud,
        _ => return,
    };
    *done = true;
    // GAMEPLAY is also the "last tab" push (see `opening_tab`), so the last tab is set first.
    settings.last_tab = tab;
    screens.push(Screen::Settings(tab.screen()));
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::ecs::system::RunSystemOnce;

    #[test]
    fn settings_open_on_the_tab_asked_for_or_the_last_one() {
        assert_eq!(opening_tab(SettingsTab::Keybinds, Tab::Video), Tab::Keybinds, "KEY REFERENCE opens the keys");
        assert_eq!(opening_tab(SettingsTab::default(), Tab::Video), Tab::Video, "the main menu opens the last tab");
        assert_eq!(Tab::Gameplay.step(-1), Tab::Hud, "Q wraps");
        assert_eq!(Tab::Hud.step(1), Tab::Gameplay, "E wraps");
    }

    #[test]
    fn pasted_codes_set_the_crosshair_within_its_ranges() {
        let d = embedded();
        let s = d.defaults.clone();
        let mut ui = UiState::default();
        let next = pasted(&s, &mut ui, d, " XH1-G-O0-I40.9.3-D ").expect("a code");
        let xh = &next.crosshair;
        assert_eq!(xh.color, "#52E5A5");
        assert!(!xh.outline && xh.dot);
        assert_eq!((xh.length, xh.width, xh.gap), (d.ranges.xh_length.max, d.ranges.xh_width.max, 3.0));
        assert_eq!(xh.hit_markers, s.crosshair.hit_markers, "a code leaves hit markers alone");
        assert!(pasted(&s, &mut ui, d, "hello").is_none());
        // the default copies and pastes back to itself
        assert_eq!(pasted(&s, &mut ui, d, &s.crosshair_code()).as_ref(), Some(&s));
    }

    /// Down goes from row to row past the headings, and the list follows on a long page.
    #[test]
    fn the_arrows_walk_every_row() {
        let d = embedded();
        for t in Tab::ALL {
            let all = items(t, d, true);
            let mut ui = UiState { sel: 1, ..default() };
            let mut seen = 1;
            loop {
                let was = ui.sel;
                go(&mut ui, &all, 1);
                if ui.sel == was {
                    break;
                }
                seen += 1;
                let y = look::tops(&all).0[ui.sel] - ui.scroll;
                assert!(y >= 0.0 && y + ROW_H <= LIST.height(), "{t:?} row {} is on the page", ui.sel);
            }
            assert_eq!(seen, all.iter().filter(|i| matches!(i, Item::Row(_))).count());
            for _ in 0..seen {
                go(&mut ui, &all, -1);
            }
            assert_eq!((ui.sel, ui.scroll), (1, 0.0), "{t:?} is back at its top");
        }
    }

    /// Left and Right change every row that can be changed, and nothing but its own page's settings.
    #[test]
    fn a_step_changes_the_page_it_is_on() {
        let d = embedded();
        for t in Tab::ALL {
            for i in items(t, d, true) {
                let Item::Row(r) = i else { continue };
                let steps = !r.later
                    && match r.ctl {
                        // (one way so far, and the lists of a screen nobody told us of)
                        Ctl::Pick(_, off) => off.is_empty(),
                        Ctl::Toggle(_) | Ctl::Slide(_) | Ctl::Colour => true,
                        _ => false,
                    };
                if !steps || r.ctl == Ctl::Pick(Ch::Resolution, &[]) {
                    continue;
                }
                let mut w = World::new();
                w.insert_resource(d.defaults.clone());
                let ctl = r.ctl;
                w.run_system_once(move |mut s: ResMut<Settings>| {
                    let mut ui = UiState::default();
                    step(ctl, 1, &mut s, &mut ui, embedded());
                    if *s == embedded().defaults {
                        step(ctl, -1, &mut s, &mut ui, embedded());
                    }
                })
                .unwrap();
                let mut s = w.resource::<Settings>().clone();
                assert!(s != d.defaults, "{t:?} {} changes", r.name);
                s.reset_tab(t, &d.defaults);
                assert!(s == d.defaults, "{t:?} {}: the page's reset takes it back", r.name);
            }
        }
    }
}
