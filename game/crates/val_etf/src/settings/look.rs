//! How a Settings page looks (the drawings `art/mocks/ui_premium_settings`): one list of rows at the left, and at the
//! right a picture of what the picked row does with a few words on it. `page.rs` says what the rows are, `mod.rs` runs
//! the page.

use super::bindings::{Action, Binding};
use super::controls::{Ch, FieldKind, Num, UiState, field_text, get_num, get_toggle, num_text, range};
use super::keybinds::{CapTarget, Listening, MOVE_STEPS};
use super::model::*;
use super::page::{Ctl, Item, Row, key_words, shown};
use crate::hud_pieces::style::{MID, PAPER, SIGNAL};
use crate::menu::front::Slant;
use crate::screens::{Screen, ScreenRoot};
use crate::ui_kit::*;
use crate::user_config::PlayerProfile;
use crate::world_loot::look::{PICKED, at, big, fill, width, words};
use bevy::prelude::*;
use bevy::text::{EditableText, EditableTextFilter, LineHeight, TextCursorStyle};
use bevy::ui::widget::NodeImageMode;
use bevy::ui::{ColorStop, LinearGradient};
use bevy::ui_widgets::SelectAllOnFocus;

const LEFT: f32 = 48.0;
/// The list.
pub const LIST: Rect = Rect { min: Vec2::new(LEFT, 204.0), max: Vec2::new(1128.0, 972.0) };
pub const ROW_H: f32 = 56.0;
const CAP_H: f32 = 48.0;
/// A row's value, inside the list.
const VALUE_X: f32 = 560.0;
const VALUE_R: f32 = 1062.0;
const TRACK_W: f32 = 380.0;
/// The second key of an action.
const KEY_2: f32 = 188.0;
const SIDE_X: f32 = 1200.0;
const PIC: Vec2 = Vec2::new(672.0, 378.0);

const BAD: Color = Color::srgb(1.0, 0.690, 0.541);
const DEEP: Color = Color::srgba(0.031, 0.055, 0.110, 0.72);
const INK: Color = Color::srgb(0.047, 0.078, 0.141);

/// What a click does.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Hit {
    Row(usize),
    /// One option on (or back).
    Step(usize, i32),
    /// Along a slider from x, this wide.
    Track(Num, f32, f32),
    Type(FieldKind),
    Swatch(usize),
    Copy,
    Paste,
    Cap(CapTarget),
    /// What stands behind the crosshair.
    Behind(usize),
    Reset,
    Done,
}

/// The page's own part, built again whenever something on it changes.
#[derive(Component)]
pub struct Body;

/// The value being typed.
#[derive(Component)]
pub struct Field(pub FieldKind);

pub struct View<'a> {
    pub fonts: &'a UiFonts,
    pub images: &'a UiImages,
    pub server: &'a AssetServer,
    pub slant: Option<Slant>,
    pub s: &'a Settings,
    pub ui: &'a UiState,
    pub data: &'a SettingsData,
    pub profile: &'a PlayerProfile,
    pub listening: &'a Listening,
    pub tab: Tab,
    pub items: &'a [Item],
}

/// Where each row begins in the list, and how long the list is.
pub fn tops(items: &[Item]) -> (Vec<f32>, f32) {
    let mut y = 0.0;
    let tops = items
        .iter()
        .map(|i| {
            let top = y;
            y += if matches!(i, Item::Cap(_)) { CAP_H } else { ROW_H };
            top
        })
        .collect();
    (tops, y)
}

pub fn root(commands: &mut Commands, fonts: &UiFonts, screen: Screen, z: i32) {
    let (a, b) = (Color::srgb(0.082, 0.141, 0.278), INK);
    let shade = LinearGradient::to_bottom(vec![
        ColorStop::new(a.with_alpha(0.985), percent(0)),
        ColorStop::new(b.with_alpha(0.99), percent(100)),
    ]);
    commands
        .spawn((
            ScreenRoot(screen),
            GlobalZIndex(z),
            Node {
                position_type: PositionType::Absolute,
                width: percent(100),
                height: percent(100),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                ..default()
            },
            BackgroundGradient::from(shade),
        ))
        .with_children(|r| {
            r.spawn((
                Node { width: px(REF_WIDTH), height: px(REF_HEIGHT), flex_shrink: 0.0, ..default() },
                Pickable::IGNORE,
            ))
            .with_children(|f| {
                f.spawn(big(fonts, LEFT, 40.0, "Settings", 64.0));
                f.spawn(ending(fonts, 1832.0, 52.0, "Back", 19.0, PAPER));
                f.spawn(ending(fonts, 1872.0, 52.0, "Esc", 19.0, MID));
                f.spawn((abs(Some(LEFT), None, Some(1042.0), None), Pickable::IGNORE)).with_children(|c| {
                    let keys = [("Up / Down", "choose"), ("Left / Right", "change"), ("Q / E", "other page")];
                    for (key, what) in keys {
                        c.spawn((fonts.text(key, Face::Body, 600, 17.0, PAPER, 0.0), TextLayout::no_wrap()));
                        c.spawn((
                            fonts.text(what, Face::Body, 500, 17.0, MID, 0.0),
                            TextLayout::no_wrap(),
                            Node { margin: UiRect { left: px(7), right: px(28), ..default() }, ..default() },
                        ));
                    }
                });
                f.spawn((Body, at(0.0, 0.0, REF_WIDTH, REF_HEIGHT), Pickable::IGNORE));
            });
        });
}

/// Text that ends at `x`.
fn ending(fonts: &UiFonts, x: f32, y: f32, s: impl Into<String>, size: f32, color: Color) -> impl Bundle {
    (
        Node { justify_content: JustifyContent::End, ..at(x - 700.0, y, 700.0, size * 1.5) },
        Pickable::IGNORE,
        children![(fonts.text(s, Face::Body, 600, size, color, 0.0), TextLayout::no_wrap(), Pickable::IGNORE)],
    )
}

fn centred(fonts: &UiFonts, x: f32, y: f32, w: f32, s: impl Into<String>, size: f32, color: Color) -> impl Bundle {
    (
        Node { justify_content: JustifyContent::Center, ..at(x, y, w, size * 1.5) },
        Pickable::IGNORE,
        children![(fonts.text(s, Face::Body, 600, size, color, 0.0), TextLayout::no_wrap(), Pickable::IGNORE)],
    )
}

/// About how wide Barlow at `size` writes `s`.
fn wide(s: &str, size: f32) -> f32 {
    s.chars().map(|c| if "iIl. 1".contains(c) { 0.3 } else { 0.56 }).sum::<f32>() * size
}

pub fn build(p: &mut ChildSpawnerCommands, v: &View) -> Vec<(Rect, Hit)> {
    let fonts = v.fonts;
    let mut hits: Vec<(Rect, Hit)> = Vec::new();
    let boxed = |x: f32, y: f32, w: f32, h: f32| Rect::new(x, y, x + w, y + h);

    // ---- the pages
    p.spawn((Node { column_gap: px(36), ..abs(Some(LEFT), None, Some(136.0), None) }, Pickable::IGNORE)).with_children(
        |t| {
            for tab in Tab::ALL {
                let on = tab == v.tab;
                t.spawn((
                    Node { border: UiRect::bottom(px(3)), padding: UiRect::bottom(px(3)), ..default() },
                    BorderColor { bottom: if on { SIGNAL } else { Color::NONE }, ..BorderColor::all(Color::NONE) },
                    children![(
                        fonts.text(tab.label(), Face::Body, 600, 23.0, if on { PAPER } else { MID }, 0.0),
                        TextLayout::no_wrap()
                    )],
                    TabWord(tab),
                    Button,
                ));
            }
        },
    );

    // ---- the rows
    let (tops, long) = tops(v.items);
    let shown_h = LIST.height();
    p.spawn((
        Node { overflow: Overflow::clip(), ..at(LIST.min.x, LIST.min.y, LIST.width(), shown_h) },
        Pickable::IGNORE,
    ))
    .with_children(|l| {
        for (i, (item, top)) in v.items.iter().zip(&tops).enumerate() {
            let y = top - v.ui.scroll;
            if y > shown_h || y < -ROW_H {
                continue;
            }
            match item {
                Item::Cap(t) => {
                    l.spawn(words(fonts, 0.0, y + 14.0, *t, 18.0, MID));
                }
                Item::Row(r) => {
                    let on = i == v.ui.sel;
                    let mut own = Vec::new();
                    l.spawn((
                        Node {
                            border: if on { UiRect::all(px(2)) } else { UiRect::top(px(1)) },
                            ..at(0.0, y, LIST.width(), ROW_H)
                        },
                        BackgroundColor(if on { PICKED } else { Color::NONE }),
                        BorderColor::all(if on { PAPER } else { PAPER.with_alpha(0.13) }),
                        Pickable::IGNORE,
                    ))
                    .with_children(|c| {
                        // (what is inside a border starts after it)
                        let o = if on { Vec2::splat(2.0) } else { Vec2::new(0.0, 1.0) };
                        c.spawn((at(-o.x, -o.y, LIST.width(), ROW_H), Pickable::IGNORE))
                            .with_children(|c| row(c, v, i, r, on, &mut own));
                    });
                    let whole = boxed(0.0, 0.0, LIST.width(), ROW_H);
                    let own = std::iter::once((whole, Hit::Row(i))).chain(own);
                    hits.extend(own.filter_map(|(r, h)| {
                        let r = Rect::from_corners(r.min + LIST.min + Vec2::Y * y, r.max + LIST.min + Vec2::Y * y);
                        let r = r.intersect(LIST);
                        (!r.is_empty()).then_some((r, h))
                    }));
                }
            }
        }
    });
    if long > shown_h {
        let (x, bar) = (LIST.max.x + 16.0, shown_h * shown_h / long);
        p.spawn(fill(x, LIST.min.y, 5.0, shown_h, PAPER.with_alpha(0.12)));
        let y = LIST.min.y + (shown_h - bar) * v.ui.scroll / (long - shown_h);
        p.spawn(fill(x, y, 5.0, bar, MID));
    }

    side(p, v, &mut hits);

    // ---- the bottom
    let (reset, ink) = if v.ui.sure { ("Click again to reset", BAD) } else { ("Reset this page", MID) };
    p.spawn(ending(fonts, 1690.0, 998.0, reset, 20.0, ink));
    hits.push((boxed(1690.0 - 200.0, 986.0, 210.0, 54.0), Hit::Reset));
    let mut done = p.spawn((
        Node {
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            ..at(1751.0, 986.0, 121.0, 52.0)
        },
        Pickable::IGNORE,
        children![(
            fonts.text("Done", Face::Display, 700, 27.0, Color::srgb(0.098, 0.039, 0.008), 0.0),
            TextLayout::no_wrap()
        )],
    ));
    match &v.slant {
        Some(m) => done.insert(m.clone()),
        None => done.insert(BackgroundColor(SIGNAL)),
    };
    hits.push((boxed(1751.0, 986.0, 121.0, 52.0), Hit::Done));
    hits.push((boxed(1770.0, 40.0, 112.0, 50.0), Hit::Done));
    if let Some((note, _)) = &v.ui.note {
        p.spawn(words(fonts, SIDE_X, 1000.0, note.clone(), 19.0, SIGNAL));
    }
    hits
}

/// A page's name at the top: `mod.rs` reads where it came to stand.
#[derive(Component)]
pub struct TabWord(pub Tab);

/// One row, from its own top left corner; `hits` are too.
fn row(c: &mut ChildSpawnerCommands, v: &View, i: usize, r: &Row, on: bool, hits: &mut Vec<(Rect, Hit)>) {
    let fonts = v.fonts;
    let key = matches!(r.ctl, Ctl::Key(_));
    let faint = r.later && !key;
    let (ink, soft) = if faint { (MID.with_alpha(0.55), MID.with_alpha(0.4)) } else { (PAPER, MID) };
    let body = |s: String, x: f32, y: f32, color: Color| {
        (
            fonts.text(s, Face::Body, 600, 21.0, color, 0.0),
            TextLayout::no_wrap(),
            abs(Some(x), None, Some(y), None),
            Pickable::IGNORE,
        )
    };
    c.spawn(body(r.name.clone(), 18.0, 13.0, ink));
    let area = |x: f32, w: f32| Rect::new(x, 0.0, x + w, ROW_H);
    // An arrow at each end, and what is picked between them.
    let pick = |c: &mut ChildSpawnerCommands, right: f32, what: String, hits: &mut Vec<(Rect, Hit)>| {
        for (x, turn) in [(VALUE_X, 90.0), (right - 14.0, -90.0)] {
            c.spawn((
                icon(v.images, Icon::Chev, 14.0, if on && !faint { PAPER } else { soft }),
                UiTransform::from_rotation(Rot2::degrees(turn)),
            ))
            .insert(at(x, 21.0, 14.0, 14.0));
        }
        c.spawn(centred(fonts, VALUE_X + 20.0, 13.0, right - VALUE_X - 40.0, what, 21.0, ink));
        if !faint {
            let mid = (VALUE_X + right) / 2.0;
            hits.push((area(VALUE_X - 16.0, mid - VALUE_X + 16.0), Hit::Step(i, -1)));
            hits.push((area(mid, right + 16.0 - mid), Hit::Step(i, 1)));
        }
    };
    let number = |c: &mut ChildSpawnerCommands, k: FieldKind, w: f32, hits: &mut Vec<(Rect, Hit)>| {
        if v.ui.typing.as_ref().is_some_and(|(t, _)| *t == k) {
            typed(c, v, k, w);
        } else {
            c.spawn(ending(fonts, VALUE_R, 13.0, said(k, v), 21.0, ink));
        }
        if !faint {
            hits.push((area(VALUE_R - w, w + 18.0), Hit::Type(k)));
        }
    };
    match r.ctl {
        Ctl::Pick(ch, _) => pick(c, VALUE_R, shown(ch, v.s, v.ui, v.data), hits),
        Ctl::Toggle(t) => pick(c, VALUE_R, if get_toggle(v.s, t) { "On" } else { "Off" }.into(), hits),
        Ctl::Slide(n) => {
            let q = range(v.data, n).frac(get_num(v.s, v.ui, v.data, n)) * TRACK_W;
            c.spawn(fill(VALUE_X, 26.0, TRACK_W, 5.0, PAPER.with_alpha(if faint { 0.1 } else { 0.2 })));
            c.spawn(fill(VALUE_X, 26.0, q, 5.0, ink));
            c.spawn(fill(VALUE_X + q - 3.0, 18.0, 7.0, 21.0, ink));
            if !faint {
                let x = LIST.min.x + VALUE_X;
                hits.push((area(VALUE_X - 14.0, TRACK_W + 28.0), Hit::Track(n, x, TRACK_W)));
            }
            number(c, FieldKind::Num(n), 104.0, hits);
        }
        Ctl::Type(k) => number(c, k, 300.0, hits),
        Ctl::Import => {
            pick(c, VALUE_X + TRACK_W, shown(Ch::ImportGame, v.s, v.ui, v.data), hits);
            number(c, FieldKind::Num(Num::ImportSens), 104.0, hits);
        }
        Ctl::Colour => {
            let now = v.s.crosshair_rgb();
            for (k, (_, rgb)) in SWATCHES.iter().enumerate() {
                let x = VALUE_X + k as f32 * 50.0;
                if *rgb == now {
                    c.spawn((
                        Node { border: UiRect::all(px(2)), ..at(x - 5.0, 7.0, 42.0, 42.0) },
                        BorderColor::all(PAPER),
                        Pickable::IGNORE,
                    ));
                }
                c.spawn(fill(x, 12.0, 32.0, 32.0, rgb_color(*rgb)));
                hits.push((area(x - 9.0, 50.0), Hit::Swatch(k)));
            }
            number(c, FieldKind::CrosshairHex, 130.0, hits);
        }
        Ctl::Code => {
            c.spawn(body(v.s.crosshair_code(), VALUE_X, 13.0, ink));
            c.spawn(ending(fonts, VALUE_R - 70.0, 13.0, "Copy", 21.0, PAPER));
            c.spawn(ending(fonts, VALUE_R, 13.0, "Paste", 21.0, PAPER));
            hits.push((area(VALUE_R - 126.0, 62.0), Hit::Copy));
            hits.push((area(VALUE_R - 62.0, 74.0), Hit::Paste));
        }
        Ctl::Move => {
            for slot in 0..2 {
                let x = VALUE_X + slot as f32 * 270.0;
                let target = CapTarget::Move(slot);
                let listen = v.listening.target == Some(target);
                let keys = Action::MOVE.map(|a| v.s.keybinds.slot(a, slot));
                let mut w = 0.0;
                if keys.iter().all(Option::is_none) && !listen {
                    w = cap(c, fonts, x, None, false, false);
                } else {
                    for (k, (a, b)) in Action::MOVE.into_iter().zip(keys).enumerate() {
                        let b = if listen && k < v.listening.step { v.listening.keys[k] } else { b };
                        let next = listen && k == v.listening.step;
                        w += cap(c, fonts, x + w, b, clashes(v.s, a, slot), next) + 8.0;
                    }
                }
                hits.push((area(x - 8.0, w + 16.0), Hit::Cap(target)));
            }
        }
        Ctl::Key(a) => {
            for slot in 0..2 {
                let x = VALUE_X + slot as f32 * KEY_2;
                let target = CapTarget::Action(a, slot);
                let listen = v.listening.target == Some(target);
                let w = cap(c, fonts, x, v.s.keybinds.slot(a, slot), clashes(v.s, a, slot), listen);
                hits.push((area(x - 8.0, w + 16.0), Hit::Cap(target)));
            }
        }
        Ctl::Fixed(k) => {
            c.spawn(body(k.into(), VALUE_X, 13.0, MID));
        }
    }
}

/// What a value reads as.
fn said(k: FieldKind, v: &View) -> String {
    let text = field_text(k, v.s, v.ui, v.data, v.profile);
    match k {
        FieldKind::Num(Num::Cm) => format!("{text} cm"),
        FieldKind::CrosshairHex if SWATCHES.iter().any(|s| s.1 == v.s.crosshair_rgb()) => "Your own".into(),
        _ => text,
    }
}

/// The value as it is typed.
fn typed(c: &mut ChildSpawnerCommands, v: &View, k: FieldKind, w: f32) {
    let filter = match k {
        FieldKind::PlayerName => EditableTextFilter::new(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-'),
        FieldKind::CrosshairHex => EditableTextFilter::new(|c| c.is_ascii_hexdigit() || c == '#'),
        FieldKind::Num(_) => EditableTextFilter::new(|c| c.is_ascii_digit() || matches!(c, '.' | '-' | ',')),
    };
    let max = match k {
        FieldKind::PlayerName => 16,
        FieldKind::CrosshairHex => 7,
        FieldKind::Num(_) => 9,
    };
    c.spawn((
        Node {
            border: UiRect::all(px(1)),
            padding: UiRect::axes(px(10), px(4)),
            ..at(VALUE_R - w, 9.0, w + 8.0, 38.0)
        },
        BackgroundColor(INK),
        BorderColor::all(PAPER),
        Pickable::IGNORE,
    ))
    .with_children(|b| {
        let mut text = EditableText::new(field_text(k, v.s, v.ui, v.data, v.profile));
        text.max_characters = Some(max);
        b.spawn((
            Field(k),
            Node { width: percent(100), height: percent(100), ..default() },
            text,
            filter,
            v.fonts.font(Face::Body, 600, 20.0),
            TextColor(PAPER),
            TextCursorStyle { color: SIGNAL, selection_color: PICKED, ..default() },
            SelectAllOnFocus,
        ));
    });
}

/// Whether this key does something else too.
fn clashes(s: &Settings, a: Action, slot: usize) -> bool {
    s.keybinds.conflicts().iter().any(|(k, _)| *k == (a, slot))
}

/// A key in its box from `x`, and how wide it came out.
fn cap(c: &mut ChildSpawnerCommands, f: &UiFonts, x: f32, b: Option<Binding>, clash: bool, listen: bool) -> f32 {
    let (text, ink, line) = match b {
        _ if listen => ("Press".to_string(), INK, PAPER),
        Some(b) => (key_words(b), if clash { BAD } else { PAPER }, if clash { BAD } else { PAPER.with_alpha(0.5) }),
        None => ("Not set".into(), MID, PAPER.with_alpha(0.2)),
    };
    let w = (wide(&text, 18.0) + 26.0).max(44.0);
    c.spawn((
        Node { border: UiRect::all(px(1)), ..at(x, 10.0, w, 36.0) },
        BackgroundColor(if listen { PAPER } else { DEEP }),
        BorderColor::all(line),
        Pickable::IGNORE,
    ))
    .with_children(|b| {
        b.spawn(centred(f, -1.0, 4.0, w, text, 18.0, ink));
    });
    w
}

// ---------------------------------------------------------------------------------------------- the right side

fn side(p: &mut ChildSpawnerCommands, v: &View, hits: &mut Vec<(Rect, Hit)>) {
    let fonts = v.fonts;
    let Some(Item::Row(r)) = v.items.get(v.ui.sel) else { return };
    p.spawn((
        Node { overflow: Overflow::clip(), ..at(SIDE_X, LIST.min.y, PIC.x, PIC.y) },
        BackgroundColor(DEEP),
        Pickable::IGNORE,
    ))
    .with_children(|c| match v.tab {
        Tab::Crosshair => crosshair(c, v),
        Tab::Keybinds => key_picture(c, v, r),
        Tab::MouseAim => turn(c, v),
        Tab::Audio => loudness(c, v, r),
        Tab::Hud => {
            photo(c, v, "ui/menu/settings_harbour.jpg");
            hud_picture(c, v);
        }
        Tab::Gameplay | Tab::Video => photo(c, v, "ui/menu/settings_harbour.jpg"),
    });
    let mut y = LIST.min.y + PIC.y + 26.0;
    if v.tab == Tab::Crosshair {
        let mut x = SIDE_X;
        let names = ["Harbour", "White wall", "Sky"];
        for (i, name) in names.into_iter().enumerate() {
            let on = v.ui.preview_bg.index() == i;
            let w = wide(name, 18.0);
            p.spawn((
                Node {
                    border: UiRect::bottom(px(2)),
                    padding: UiRect::bottom(px(1)),
                    ..abs(Some(x), None, Some(y - 12.0), None)
                },
                BorderColor { bottom: if on { PAPER } else { Color::NONE }, ..BorderColor::all(Color::NONE) },
                Pickable::IGNORE,
                children![(
                    fonts.text(name, Face::Body, 600, 18.0, if on { PAPER } else { MID }, 0.0),
                    TextLayout::no_wrap()
                )],
            ));
            hits.push((Rect::new(x - 8.0, y - 20.0, x + w + 14.0, y + 24.0), Hit::Behind(i)));
            x += w + 30.0;
        }
        y += 42.0;
    }
    p.spawn(big(fonts, SIDE_X, y, r.name.clone(), (600.0 / width(&r.name, 1.0)).min(40.0)));
    // ---- the words, one under the other
    let mut say = vec![(r.say.clone(), MID)];
    if r.later {
        say.push(("Not in the game yet.".into(), PAPER));
    }
    let m = &v.s.mouse;
    match r.ctl {
        Ctl::Slide(Num::Cm) | Ctl::Import => {
            let yaw = &v.data.import_yaw;
            let of = |y: f32| fmt_num(sens_for(m.cm_per_360, m.dpi, y), 3);
            let (val, cs, ow) = (of(yaw.valorant), of(yaw.cs2), of(yaw.overwatch2));
            let apex = if yaw.apex == yaw.cs2 { "CS2 and Apex" } else { "CS2" };
            say.push((format!("The same speed elsewhere: Valorant {val}, {apex} {cs}, Overwatch 2 {ow}."), PAPER));
        }
        Ctl::Slide(Num::FovH) => {
            let up = fmt_num(vertical_fov(m.fov_h), 0);
            say.push((format!("That is {up}° from top to bottom. Valorant uses 103° across."), PAPER));
        }
        Ctl::Key(a) => {
            for ((x, slot), other) in v.s.keybinds.conflicts() {
                if x == a
                    && let Some(b) = v.s.keybinds.slot(a, slot)
                {
                    say.push((format!("{} is also {}.", key_words(b), other.short()), BAD));
                }
            }
        }
        _ => {}
    }
    p.spawn((
        Node { flex_direction: FlexDirection::Column, row_gap: px(8), ..at(SIDE_X, y + 54.0, 610.0, 300.0) },
        Pickable::IGNORE,
    ))
    .with_children(|c| {
        for (s, ink) in say {
            c.spawn((
                fonts.text_line(
                    s,
                    Face::Body,
                    if ink == MID { 500 } else { 600 },
                    20.0,
                    ink,
                    0.0,
                    LineHeight::Px(29.0),
                ),
                Pickable::IGNORE,
            ));
        }
    });
}

fn photo(c: &mut ChildSpawnerCommands, v: &View, path: &'static str) {
    c.spawn((
        ImageNode::new(v.server.load(path)).with_mode(NodeImageMode::Stretch),
        at(0.0, 0.0, PIC.x, PIC.y),
        Pickable::IGNORE,
    ));
}

/// The crosshair at its real size on what the player picked, and close up in the corner.
fn crosshair(c: &mut ChildSpawnerCommands, v: &View) {
    let xh = &v.s.crosshair;
    match v.ui.preview_bg {
        PreviewBg::Street => photo(c, v, "ui/menu/settings_aim.jpg"),
        PreviewBg::WhiteWall => {
            c.spawn(fill(0.0, 0.0, PIC.x, PIC.y, Color::srgb(0.93, 0.92, 0.88)));
        }
        PreviewBg::Sky => {
            c.spawn(fill(0.0, 0.0, PIC.x, PIC.y, Color::srgb(0.66, 0.81, 0.95)));
        }
    }
    const NEAR: f32 = 168.0;
    c.spawn(fill(PIC.x - NEAR, PIC.y - NEAR, NEAR, NEAR, PICKED));
    let far = (xh.gap + xh.length).max(xh.width / 2.0) + 1.0;
    let scale = (NEAR / 2.0 - 8.0) / far;
    let color = rgb_color(v.s.crosshair_rgb());
    for (mid, k) in [(PIC / 2.0, 1.0), (PIC - NEAR / 2.0, scale.min(7.0))] {
        for (x, y, w, h) in crosshair_rects(xh, 0.0) {
            let mut e = c.spawn(fill(mid.x + x * k, mid.y + y * k, w * k, h * k, color));
            if xh.outline {
                e.insert(Outline::new(px((k * 0.5).max(1.0)), px(0), INK));
            }
        }
    }
}

/// The key, large.
fn key_picture(c: &mut ChildSpawnerCommands, v: &View, r: &Row) {
    let listening = v.listening.target;
    let (key, line, sub) = match (r.ctl, listening) {
        (Ctl::Move, Some(_)) => {
            (MOVE_STEPS[v.listening.step.min(3)].into(), "Press the key for it", "Backspace takes the keys off")
        }
        (Ctl::Key(a), Some(CapTarget::Action(x, slot))) if a == x => {
            let now = v.s.keybinds.slot(a, slot).map_or("?".into(), key_words);
            (now, "Press a key or mouse button", "Backspace takes the key off")
        }
        (Ctl::Key(a), _) => {
            let now = v.s.keybinds.get(a).into_iter().flatten().next().map_or("Not set".into(), key_words);
            (now, "Click a key to change it", "Each can have two")
        }
        (Ctl::Move, None) => {
            let keys = Action::MOVE.map(|a| v.s.keybinds.slot(a, 0).map_or("?".into(), key_words));
            (keys.join(" "), "Click the keys to change them", "One after another")
        }
        (Ctl::Fixed(k), _) => (k.to_string(), "Always this key", ""),
        _ => return,
    };
    let size = 58.0;
    let w = (width(&key, size) + 48.0).max(100.0);
    c.spawn((
        Node {
            border: UiRect::all(px(3)),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            ..at((PIC.x - w) / 2.0, 92.0, w, 100.0)
        },
        BorderColor::all(PAPER),
        Pickable::IGNORE,
        children![(v.fonts.text(key, Face::Display, 700, size, PAPER, 0.0), TextLayout::no_wrap(), Pickable::IGNORE)],
    ));
    c.spawn(centred(v.fonts, 0.0, 226.0, PIC.x, line, 21.0, PAPER));
    c.spawn(centred(v.fonts, 0.0, 262.0, PIC.x, sub, 20.0, MID));
}

/// How far the mouse goes for one full turn: a desk's width across the picture.
fn turn(c: &mut ChildSpawnerCommands, v: &View) {
    let cm = v.s.mouse.cm_per_360;
    let (_, most) = range(v.data, Num::Cm).track();
    let w = (cm / most).clamp(0.04, 1.0) * 552.0;
    let (x, y) = (60.0, 190.0);
    c.spawn(fill(32.0, 96.0, 608.0, 150.0, Color::srgb(0.114, 0.165, 0.302)));
    c.spawn(fill(x, y, w, 3.0, PAPER));
    for (q, h) in [(0.0, 24.0), (0.25, 12.0), (0.5, 20.0), (0.75, 12.0), (1.0, 24.0)] {
        let ink = if q == 0.0 || q == 1.0 { PAPER } else { MID };
        c.spawn(fill(x + w * q - 1.0, y - h / 2.0 + 1.0, 3.0, h, ink));
    }
    // the mouse, at the end of its way
    c.spawn((
        Node { border_radius: BorderRadius::all(px(28)), ..at(x + w - 28.0, 112.0, 56.0, 92.0) },
        BackgroundColor(PAPER),
        Pickable::IGNORE,
    ))
    .with_children(|m| {
        m.spawn(fill(26.5, 0.0, 3.0, 34.0, INK));
    });
    let text = format!("{} cm", num_text(Num::Cm, cm));
    let after = width(&text, 44.0) + 16.0;
    c.spawn(big(v.fonts, x, 262.0, text, 44.0));
    c.spawn(words(v.fonts, x + after, 276.0, "turns you all the way round", 20.0, MID));
}

/// The seven volumes side by side, the picked one bright.
fn loudness(c: &mut ChildSpawnerCommands, v: &View, r: &Row) {
    let all = get_num(v.s, v.ui, v.data, Num::Vol(0)) / 100.0;
    for i in 0..7u8 {
        let own = get_num(v.s, v.ui, v.data, Num::Vol(i)) / 100.0;
        let (x, h) = (70.0 + f32::from(i) * 78.0, 250.0);
        let (on, base) = (r.ctl == Ctl::Slide(Num::Vol(i)), 316.0);
        // (what comes out: each under the one for everything)
        let out = if i == 0 { own } else { own * all };
        c.spawn(fill(x, base - h, 64.0, h, PAPER.with_alpha(0.08)));
        c.spawn(fill(x, base - h * own, 64.0, h * own, PAPER.with_alpha(0.16)));
        c.spawn(fill(x, base - h * out, 64.0, h * out, if on { PAPER } else { MID.with_alpha(0.6) }));
    }
}

/// The room at the edges, and the two teams' colours.
fn hud_picture(c: &mut ChildSpawnerCommands, v: &View) {
    let k = PIC.x / REF_WIDTH;
    let edge = 12.0 + v.s.hud.safe_area * k;
    c.spawn((
        Node { border: UiRect::all(px(2)), ..at(edge, edge, PIC.x - 2.0 * edge, PIC.y - 2.0 * edge) },
        BorderColor::all(PAPER.with_alpha(0.8)),
        Pickable::IGNORE,
    ));
    let (ally, enemy) = v.s.team_colors();
    let size = 20.0 * v.s.hud.scale / 100.0;
    for (i, (name, color)) in [("Your team", ally), ("Enemies", enemy)].into_iter().enumerate() {
        let (x, w, h) = (edge + 16.0 + i as f32 * 176.0, 160.0, size * 1.9);
        let y = PIC.y - edge - 16.0 - h;
        c.spawn(fill(x, y, w, h, INK));
        c.spawn(fill(x, y, 8.0, h, color));
        c.spawn(words(v.fonts, x + 20.0, y + size * 0.2, name, size, color));
    }
}

#[cfg(test)]
mod tests {
    use super::super::page::items;
    use super::*;

    /// The rows follow each other without a gap, and only the long pages scroll.
    #[test]
    fn the_rows_stack_up() {
        for t in Tab::ALL {
            let i = items(t, embedded(), true);
            let (tops, long) = tops(&i);
            assert_eq!(tops.len(), i.len());
            assert!(tops[0] == 0.0 && tops.windows(2).all(|w| w[1] > w[0]) && long >= tops[tops.len() - 1] + CAP_H);
            assert!(matches!(i[0], Item::Cap(_)), "{t:?} starts with a heading");
        }
        assert!(super::tops(&items(Tab::Crosshair, embedded(), true)).1 <= LIST.height());
    }
}
