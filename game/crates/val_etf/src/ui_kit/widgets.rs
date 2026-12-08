//! Reusable widgets of the hub mockups (the spec's "components" section). Each returns a bundle (with its
//! children) to spawn; interaction colours come from [`Looks`](super::Looks). Geometry is in 1080p px.
//!
//! Ink and cel (DIRECTION_LOG 54, `design/ui/ink_cel/UI_STYLE.md` 4-5): panels, buttons and cards are ink boxes
//! (`ink.rs`): flat fills, a 3 px ink line, a hard drop, 6 px corners. Their values come from `ui_theme.ron`.

use super::icons::*;
use super::ink::InkBox;
use super::look::*;
use super::text::*;
use super::theme::{Surface, theme};
use super::tokens::*;
use bevy::prelude::*;
use bevy::text::{EditableText, TextCursorStyle};
use bevy::ui::{BoxShadow, ColorStop, InterpolationColorSpace, LinearGradient, ShadowStyle};

pub(super) fn plugin(app: &mut App) {
    app.add_systems(Update, (pulse, kit_controls, kit_segments, sync_segments));
}

// ---------------------------------------------------------------------------------------------- panels

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PanelKind {
    /// `.panel`: PANEL fill.
    Base,
    /// `.panel.hi`: PANEL_HI fill.
    Hi,
    /// Main-menu flyout over the art: PANEL_HI and a 2 px TEAL top border (over-art colours).
    Flyout,
    /// Popover: opaque POPOVER_SURFACE (PANEL_HI's colour), 2 px TEAL top, a deep shadow.
    Popover,
    /// Loadout RESULT: PANEL with a 2 px TEXT_HI top border.
    Result,
    /// Death-recap killer card: PANEL_HI with a 3 px ENEMY left border.
    Killer,
    /// Context menu: MENU_SURFACE, shadow.
    Menu,
    /// Confirm modal: MODAL_SURFACE with a 3 px top border (ENEMY; WARN for restart).
    Modal,
}

impl PanelKind {
    pub const ALL: [PanelKind; 8] = [
        PanelKind::Base,
        PanelKind::Hi,
        PanelKind::Flyout,
        PanelKind::Popover,
        PanelKind::Result,
        PanelKind::Killer,
        PanelKind::Menu,
        PanelKind::Modal,
    ];
}

/// A panel kind's key in `ui_theme.ron`'s `panels`.
pub const fn panel_key(kind: PanelKind) -> &'static str {
    match kind {
        PanelKind::Base => "base",
        PanelKind::Hi => "hi",
        PanelKind::Flyout => "flyout",
        PanelKind::Popover => "popover",
        PanelKind::Result => "result",
        PanelKind::Killer => "killer",
        PanelKind::Menu => "menu",
        PanelKind::Modal => "modal",
    }
}

/// A panel around `node`: an ink box on its surface (paper in menus, ink under a HUD's [`SurfaceScope`]), with the
/// theme's line, drop and accent edge (the killer card's enemy edge, a modal's coral top). Its border and radius
/// are set here; the surface is settled when it spawns (`ink.rs`).
///
/// [`SurfaceScope`]: super::SurfaceScope
pub fn panel_of(kind: PanelKind, node: Node) -> impl Bundle {
    let b = InkBox::panel(panel_key(kind));
    let surface = match b.surface {
        super::theme::SurfaceSel::Ink => Surface::Ink,
        _ => Surface::Paper,
    };
    let (bg, border) = surface_colors(surface);
    (
        Node { border: UiRect::all(px(b.line)), border_radius: BorderRadius::all(px(b.radius)), ..node },
        BackgroundColor(bg),
        border,
        BoxShadow(vec![]),
        b,
    )
}

/// A surface's fill and line.
pub fn surface_colors(surface: Surface) -> (Color, BorderColor) {
    let t = theme();
    let s = t.surface(surface);
    (t.color(&s.fill), BorderColor::all(t.color(&s.line)))
}

/// A panel kind's fill and border colours (on paper, or ink for the kinds that are always ink).
pub fn panel_colors(kind: PanelKind) -> (Color, BorderColor) {
    let b = InkBox::panel(panel_key(kind));
    let surface = if b.surface == super::theme::SurfaceSel::Ink { Surface::Ink } else { Surface::Paper };
    let (bg, mut border) = surface_colors(surface);
    if let Some((edge, c, _)) = b.accent {
        match edge {
            super::theme::Edge::Top => border.top = c,
            super::theme::Edge::Left => border.left = c,
        }
    }
    (bg, border)
}

/// `.panel` around `node`.
pub fn panel(node: Node) -> impl Bundle {
    panel_of(PanelKind::Base, node)
}

/// A panel with another background: a light opaque one is kept (a paper-coloured box with an ink line); a dark or
/// see-through one (the old glass) becomes the panel's surface.
pub fn panel_bg(node: Node, bg: Color) -> impl Bundle {
    let mut b = InkBox::panel(panel_key(PanelKind::Base));
    let keep = bg.alpha() >= 0.99 && super::theme::srgb_luma(bg) > 0.5;
    b.fill = !keep;
    let (paper, border) = surface_colors(Surface::Paper);
    (
        Node { border: UiRect::all(px(b.line)), border_radius: BorderRadius::all(px(b.radius)), ..node },
        BackgroundColor(if keep { bg } else { paper }),
        border,
        BoxShadow(vec![]),
        b,
    )
}

// ---------------------------------------------------------------------------------------------- chrome

/// A 16:9 picture filling its parent like CSS `cover` at any aspect ratio (the menu's backdrops).
pub fn art_cover(images: &UiImages, art: Art) -> impl Bundle {
    (
        ImageNode::new(images.art(art)),
        Node {
            position_type: PositionType::Absolute,
            left: percent(50),
            top: percent(50),
            width: Val::Vw(100.0),
            min_width: Val::Vh(100.0 * 16.0 / 9.0),
            min_height: Val::Vh(100.0),
            aspect_ratio: Some(16.0 / 9.0),
            ..default()
        },
        UiTransform::from_translation(Val2::percent(-50.0, -50.0)),
        Pickable::IGNORE,
    )
}

/// A card (map, mode and frame cards): paper, an ink line and a drop; picked, it lifts onto its hero drop
/// ([`CARD`]). Give it [`Active`] (with its own value) to pick it.
pub fn card_node(node: Node) -> impl Bundle {
    (Button, Node { flex_direction: FlexDirection::Column, overflow: Overflow::clip(), ..node }, CARD)
}

/// The index chip ("01") at the top left of a card's picture (the map cards' keyboard order): paper on a small ink
/// block.
pub fn stencil(fonts: &UiFonts, n: usize) -> impl Bundle {
    let g = &theme().geometry;
    (
        Node {
            position_type: PositionType::Absolute,
            left: px(8),
            top: px(8),
            padding: UiRect::axes(px(6), px(1)),
            border_radius: BorderRadius::all(px(g.radius_small)),
            ..default()
        },
        BackgroundColor(INK_COLOR),
        Pickable::IGNORE,
        children![fonts.text(format!("{n:02}"), Face::Display, 700, 17.0, ON_INK, 0.06)],
    )
}

/// A small chip (a card's READY / NEW / COMING, a tag on a card): a 2 px ink line, 4 px corners.
pub fn ink_chip(fonts: &UiFonts, label: &str, fill: Color, ink: Color) -> impl Bundle {
    let g = &theme().geometry;
    (
        Node {
            padding: UiRect::axes(px(7), px(1)),
            border: UiRect::all(px(g.line_thin)),
            border_radius: BorderRadius::all(px(g.radius_small)),
            align_items: AlignItems::Center,
            ..default()
        },
        BackgroundColor(fill),
        BorderColor::all(INK_COLOR),
        Pickable::IGNORE,
        children![fonts.text(label.to_uppercase(), Face::Display, 700, 13.0, ink, 0.12)],
    )
}

/// A card's tab head: its title on a small tab sitting on the card's top edge (UI_STYLE 4). An ink tab with paper
/// text; `cta`: the screen's main card, a yellow tab with ink text.
pub fn tab_head(fonts: &UiFonts, title: &str, cta: bool) -> impl Bundle {
    let g = &theme().geometry;
    let (fill, ink) = if cta { (CRANE, INK_COLOR) } else { (INK_COLOR, ON_INK) };
    (
        Node {
            position_type: PositionType::Absolute,
            left: px(18),
            top: px(-g.tab_head_height / 2.0 - g.line),
            height: px(g.tab_head_height),
            padding: UiRect::horizontal(px(12)),
            border: UiRect::all(px(g.line_thin)),
            border_radius: BorderRadius::all(px(g.radius_small)),
            align_items: AlignItems::Center,
            ..default()
        },
        BackgroundColor(fill),
        BorderColor::all(INK_COLOR),
        Pickable::IGNORE,
        children![fonts.text(title.to_uppercase(), Face::Display, 700, 15.0, ink, 0.14)],
    )
}

/// Screen top bar (Loadout / Settings 84 tall, Lobby 96): an ink strip with the active tab's yellow rule under it,
/// padding 0 48.
pub fn top_bar(height: f32, gap: f32) -> impl Bundle {
    let t = theme();
    (
        Node {
            position_type: PositionType::Absolute,
            left: px(0),
            right: px(0),
            top: px(0),
            height: px(height),
            padding: UiRect::horizontal(px(48)),
            column_gap: px(gap),
            align_items: AlignItems::Center,
            border: UiRect::bottom(px(t.page.top_rule_width)),
            ..default()
        },
        BackgroundColor(t.color(&t.page.top_bar)),
        BorderColor::all(t.color(&t.page.top_rule)),
        super::ink::OnSurface(Surface::Ink),
    )
}

/// Screen bottom bar (Settings 80, Lobby 88): the hint bar, paper with an ink rule on top.
pub fn bottom_bar(height: f32) -> impl Bundle {
    (
        Node {
            position_type: PositionType::Absolute,
            left: px(0),
            right: px(0),
            bottom: px(0),
            height: px(height),
            padding: UiRect::horizontal(px(48)),
            column_gap: px(12),
            align_items: AlignItems::Center,
            border: UiRect::top(px(theme().geometry.line)),
            ..default()
        },
        BorderColor::all(INK_COLOR),
        BackgroundColor(theme().color(&theme().page.bottom_bar)),
    )
}

/// The box round a row of [`TOGGLE`] segments (34 px tall): paper with a thin ink line and small rounded corners,
/// as wide as its segments. `margin` places it in its row.
pub fn toggle_box(margin: UiRect) -> impl Bundle {
    let g = &theme().geometry;
    (
        Node {
            height: px(34.0 + 2.0 * g.line_thin),
            border: UiRect::all(px(g.line_thin)),
            border_radius: BorderRadius::all(px(g.radius_small)),
            margin,
            align_self: AlignSelf::Start,
            overflow: Overflow::clip(),
            ..default()
        },
        BackgroundColor(PAPER),
        BorderColor::all(INK_COLOR),
    )
}

/// A flexible spacer (pushes what follows to the end of a row).
pub fn spacer() -> impl Bundle {
    Node { flex_grow: 1.0, ..default() }
}

/// A menu page's backdrop (Loadout, Lobby, Settings, Friends): the flat sky in four hard steps, as the harbour's sky
/// shader steps it (UI_STYLE 4). The old radial gradient's centre and stops are ignored.
pub fn page_background(_x: f32, _y: f32, _stops: [(u32, f32); 3]) -> impl Bundle {
    (
        Node { position_type: PositionType::Absolute, width: percent(100), height: percent(100), ..default() },
        BackgroundColor(SKY),
        BackgroundGradient::from(sky_bands()),
    )
}

/// The stepped sky: each band a flat colour from its start to the next band's (hard stops).
pub fn sky_bands() -> LinearGradient {
    let t = theme();
    let bands: Vec<(Color, f32)> = t.page.bands.iter().map(|(c, at)| (t.color(c), *at)).collect();
    LinearGradient::to_bottom(sky_stops(&bands)).in_color_space(InterpolationColorSpace::Srgba)
}

/// Hard stops for flat bands `(colour, start %)`: every band holds its colour from its start to the next start.
pub fn sky_stops(bands: &[(Color, f32)]) -> Vec<ColorStop> {
    let mut out = Vec::with_capacity(bands.len() * 2);
    for (i, (c, at)) in bands.iter().enumerate() {
        let end = bands.get(i + 1).map_or(100.0, |b| b.1);
        out.push(ColorStop::new(*c, percent(*at)));
        out.push(ColorStop::new(*c, percent(end)));
    }
    out
}

// ---------------------------------------------------------------------------------------------- buttons

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BtnKind {
    Normal,
    Primary,
    Danger,
    DangerSolid,
    Ally,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BtnSize {
    /// 52 tall, padding 0 34, 20 px text.
    L,
    /// 44 tall, padding 0 22, 18 px text.
    M,
    /// 36 tall, padding 0 12, 14 px text.
    S,
    /// 34 tall, padding 0 12, 13 px text.
    Xs,
    /// 36 tall, padding 0 16, 15 px text (settings APPLY, always primary).
    Apply,
}

impl BtnKind {
    pub fn looks(self) -> Looks {
        match self {
            BtnKind::Normal => BTN,
            BtnKind::Primary => BTN_PRIMARY,
            BtnKind::Danger => BTN_DANGER,
            BtnKind::DangerSolid => BTN_DANGER_SOLID,
            BtnKind::Ally => BTN_ALLY,
        }
    }
}

impl BtnSize {
    fn geometry(self) -> (f32, f32, TextRole) {
        match self {
            BtnSize::L => (52.0, 34.0, TextRole::BtnL),
            BtnSize::M => (44.0, 22.0, TextRole::Btn),
            BtnSize::S => (36.0, 12.0, TextRole::BtnS),
            BtnSize::Xs => (34.0, 12.0, TextRole::BtnXs),
            BtnSize::Apply => (36.0, 16.0, TextRole::Apply),
        }
    }
}

/// The node of a `.btn` (use with [`button`] or to build one with custom children).
pub fn button_node(size: BtnSize) -> Node {
    let (h, pad, _) = size.geometry();
    Node {
        height: px(h),
        padding: UiRect::horizontal(px(pad)),
        column_gap: px(10),
        align_items: AlignItems::Center,
        justify_content: JustifyContent::Center,
        border: UiRect::all(px(theme().geometry.line)),
        border_radius: BorderRadius::all(px(theme().geometry.radius)),
        ..default()
    }
}

/// A `.btn` with a label: an ink box painted by its look. Add a marker component to it to react to presses.
pub fn button(fonts: &UiFonts, label: &str, kind: BtnKind, size: BtnSize) -> impl Bundle {
    let (_, _, role) = size.geometry();
    let looks = kind.looks();
    (Button, button_node(size), looks, children![(fonts.role_color(role, label, looks.idle.ink), Ink)])
}

/// A `.btn` with a trailing ghost key cap, like `BACK [ESC]`.
pub fn button_with_key(fonts: &UiFonts, label: &str, key: &str, kind: BtnKind, size: BtnSize) -> impl Bundle {
    let (_, _, role) = size.geometry();
    let looks = kind.looks();
    (
        Button,
        button_node(size),
        looks,
        children![(fonts.role_color(role, label, looks.idle.ink), Ink), keycap(fonts, key, KeyStyle::Ghost, 20.0)],
    )
}

// ---------------------------------------------------------------------------------------------- key caps

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KeyStyle {
    /// A paper key: ink line, ink text, a drop under it so it looks pressable.
    Solid,
    /// Inside a button: no fill, an ink line, the button's ink.
    Ghost,
}

/// A key cap (hints only; never clickable). Heights: 22 default, 20 in buttons, 18 / 16 inline.
pub fn keycap(fonts: &UiFonts, key: &str, style: KeyStyle, height: f32) -> impl Bundle {
    let size = if height >= 20.0 {
        13.0
    } else if height >= 18.0 {
        12.0
    } else {
        11.0
    };
    let t = theme();
    let k = &t.keycap;
    let (bg, ink, drop) = match style {
        KeyStyle::Solid => (t.color(&k.fill), t.color(&k.ink), k.drop),
        KeyStyle::Ghost => (Color::NONE, t.color(&k.ink), 0.0),
    };
    let shadow = if drop > 0.0 {
        vec![ShadowStyle {
            color: t.color(&k.line),
            x_offset: px(0),
            y_offset: px(drop),
            spread_radius: px(0),
            blur_radius: px(0),
        }]
    } else {
        vec![]
    };
    (
        Node {
            min_width: px(height),
            height: px(height),
            padding: UiRect::horizontal(px(6)),
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            border: UiRect::all(px(t.geometry.line_thin)),
            border_radius: BorderRadius::all(px(t.geometry.radius_small)),
            ..default()
        },
        BackgroundColor(bg),
        BorderColor::all(t.color(&k.line)),
        BoxShadow(shadow),
        children![(fonts.text(key.to_uppercase(), Face::Display, 700, size, ink, 0.04), Ink)],
    )
}

/// One footer hint: key caps 7 px apart, then a HINT label 7 px after them.
pub fn hint(fonts: &UiFonts, keys: &[&str], label: &str) -> impl Bundle {
    let caps: Vec<_> = keys.iter().map(|k| keycap(fonts, k, KeyStyle::Solid, 22.0)).collect();
    (
        Node { column_gap: px(7), align_items: AlignItems::Center, ..default() },
        Children::spawn((SpawnIter(caps.into_iter()), Spawn(fonts.role(TextRole::Hint, label)))),
    )
}

/// A row of hints, 22 px apart.
pub fn hint_row(node: Node, fonts: &UiFonts, hints: &[(&[&str], &str)]) -> impl Bundle {
    let items: Vec<_> = hints.iter().map(|(keys, label)| hint(fonts, keys, label)).collect();
    (
        Node { column_gap: px(22), align_items: AlignItems::Center, ..node },
        Children::spawn(SpawnIter(items.into_iter())),
    )
}

// ---------------------------------------------------------------------------------------------- nav rows

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NavSize {
    /// 66 tall, 44 px (main menu).
    Xl,
    /// 56 tall, 32 px (main menu QUIT).
    Quit,
    /// 60 tall, 36 px (ESC menu).
    L,
    /// 46 tall, 24 px (ESC host / danger rows).
    M,
}

/// A nav row: label 22 px in, an optional right-hand micro label, and a 4 px active bar on the left while
/// it is [`Active`]. `bar` is TEAL on the main menu, TEXT_HI in the ESC menu, ENEMY on danger rows.
pub fn nav_row(fonts: &UiFonts, label: &str, right: &str, size: NavSize, looks: Looks, bar: Color) -> impl Bundle {
    let (h, role) = match size {
        NavSize::Xl => (66.0, TextRole::NavXl),
        NavSize::Quit => (56.0, TextRole::NavQuit),
        NavSize::L => (66.0 - 6.0, TextRole::NavL),
        NavSize::M => (46.0, TextRole::NavM),
    };
    (
        Button,
        Node {
            height: px(h),
            padding: UiRect::left(px(22)),
            justify_content: JustifyContent::SpaceBetween,
            align_items: AlignItems::Center,
            ..default()
        },
        looks,
        Active(false),
        children![
            (
                OnBar,
                Node {
                    position_type: PositionType::Absolute,
                    left: px(0),
                    top: px(14),
                    bottom: px(14),
                    width: px(4),
                    ..default()
                },
                BackgroundColor(bar),
                Visibility::Hidden,
            ),
            (fonts.role_color(role, label, looks.idle.ink), Ink),
            fonts.role_color(
                TextRole::NavSmall,
                right,
                if looks.idle.ink == ENEMY { fade(ENEMY, 0.7) } else { TEXT_LOW }
            ),
        ],
    )
}

/// A rotated square (nav diamonds 10, tier boxes 14, slider thumbs 16).
pub fn diamond(size: f32, fill: Color, border: Color) -> impl Bundle {
    (
        Node {
            width: px(size),
            height: px(size),
            border: UiRect::all(px(if border == Color::NONE { 0.0 } else { 1.0 })),
            ..default()
        },
        BackgroundColor(fill),
        BorderColor::all(border),
        UiTransform::from_rotation(Rot2::degrees(45.0)),
    )
}

// ---------------------------------------------------------------------------------------------- tabs, segments

/// An underline tab (join flyout): TAB text; on = TEXT_HI with a 2 px bar at the bottom.
pub fn underline_tab(fonts: &UiFonts, label: &str) -> impl Bundle {
    (
        Button,
        Node { padding: UiRect::axes(px(18), px(10)), ..default() },
        NAV,
        Active(false),
        children![
            (fonts.role(TextRole::Tab, label), Ink),
            (
                OnBar,
                Node {
                    position_type: PositionType::Absolute,
                    left: px(0),
                    right: px(0),
                    bottom: px(0),
                    height: px(4),
                    ..default()
                },
                // the active tab: crane yellow (UI_STYLE 5)
                BackgroundColor(CRANE),
                Visibility::Hidden,
            ),
        ],
    )
}

/// One segment of a segmented control. `fill`: lobby cells share the width evenly.
pub fn segment(fonts: &UiFonts, label: &str, looks: Looks, height: f32, fill: bool) -> impl Bundle {
    (
        Button,
        Node {
            height: px(height),
            padding: UiRect::horizontal(px(14)),
            flex_grow: if fill { 1.0 } else { 0.0 },
            margin: UiRect::left(px(if looks == TOGGLE { 0.0 } else { -theme().geometry.line_thin })),
            border: UiRect::all(px(if looks == TOGGLE { 0.0 } else { theme().geometry.line_thin })),
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            ..default()
        },
        BackgroundColor(looks.idle.bg),
        BorderColor::all(looks.idle.border),
        looks,
        Active(false),
        children![(fonts.role(if looks == TOGGLE { TextRole::Toggle } else { TextRole::Seg }, label), Ink)],
    )
}

/// The value of a segmented control: which option (by index) is on. Put it on the container; give each
/// segment a [`SegOption`].
#[derive(Component, Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct SegValue(pub usize);

#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct SegOption(pub usize);

// ---------------------------------------------------------------------------------------------- inputs

/// A text field: `.input` (main menu, 56 tall, CODE_XL) or `.inp` (settings, 36 tall). Ink and cel: a paper well
/// with an ink line and ink text wherever it sits (the old dark `fill` is ignored unless it is light).
pub fn text_input(fonts: &UiFonts, role: TextRole, height: f32, fill: Color, max_chars: usize) -> impl Bundle {
    let g = &theme().geometry;
    let fill = if fill.alpha() >= 0.99 && super::theme::srgb_luma(fill) > 0.5 { fill } else { PAPER_HI };
    (
        Node {
            height: px(height),
            padding: UiRect::horizontal(px(if height >= 44.0 { 16.0 } else { 10.0 })),
            align_items: AlignItems::Center,
            border: UiRect::all(px(g.line_thin)),
            border_radius: BorderRadius::all(px(g.radius_small)),
            ..default()
        },
        BackgroundColor(fill),
        BorderColor::all(INK_COLOR),
        EditableText { allow_newlines: false, max_characters: Some(max_chars), ..default() },
        fonts.role_font(role),
        TextColor(ON_PAPER),
        TextCursorStyle { color: INK_COLOR, ..default() },
    )
}

/// A stepper (152x40): − value +. Put [`StepperValue`] on it; the kit handles the buttons.
pub fn stepper(fonts: &UiFonts, value: i32, min: i32, max: i32, step: i32) -> impl Bundle {
    (
        Node {
            width: px(152),
            height: px(40),
            border: UiRect::all(px(theme().geometry.line_thin)),
            border_radius: BorderRadius::all(px(theme().geometry.radius_small)),
            ..default()
        },
        BackgroundColor(PAPER),
        BorderColor::all(INK_COLOR),
        StepperValue { value, min, max, step },
        children![
            (
                Button,
                StepperButton(-1),
                step_cell(40.0),
                children![(fonts.role_color(TextRole::Stepper, "−", TEXT_MID), Ink)],
                NAV
            ),
            (step_cell(72.0), children![(StepperText, fonts.role(TextRole::Stepper, value.to_string()))]),
            (
                Button,
                StepperButton(1),
                step_cell(40.0),
                children![(fonts.role_color(TextRole::Stepper, "+", TEXT_MID), Ink)],
                NAV
            ),
        ],
    )
}

fn step_cell(w: f32) -> Node {
    Node {
        width: px(w),
        height: percent(100),
        align_items: AlignItems::Center,
        justify_content: JustifyContent::Center,
        ..default()
    }
}

#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct StepperValue {
    pub value: i32,
    pub min: i32,
    pub max: i32,
    pub step: i32,
}

#[derive(Component, Debug, Clone, Copy)]
pub struct StepperButton(pub i32);

#[derive(Component, Debug, Clone, Copy)]
pub struct StepperText;

/// A switch (46x24 pill): on ALLY, off PAPER_3, an ink line; a round paper knob with an ink line.
pub fn switch(on: bool) -> impl Bundle {
    let (track, knob, line) = switch_colors(on);
    let g = &theme().geometry;
    (
        Button,
        Switch(on),
        Node {
            width: px(46),
            height: px(24),
            border: UiRect::all(px(g.line_thin)),
            border_radius: BorderRadius::MAX,
            ..default()
        },
        BackgroundColor(track),
        BorderColor::all(line),
        children![(
            SwitchKnob,
            Node {
                position_type: PositionType::Absolute,
                left: px(switch_knob_left(on)),
                top: px(1),
                width: px(18),
                height: px(18),
                border: UiRect::all(px(g.line_thin)),
                border_radius: BorderRadius::MAX,
                ..default()
            },
            BackgroundColor(knob),
            BorderColor::all(line),
        )],
    )
}

/// A switch's track, knob and line colours.
pub fn switch_colors(on: bool) -> (Color, Color, Color) {
    let t = theme();
    let s = &t.switch;
    (t.color(if on { &s.on } else { &s.off }), t.color(&s.knob), t.color(&s.line))
}

/// A slider's well, fill and line colours.
pub fn slider_colors() -> (Color, Color, Color) {
    let t = theme();
    let s = &t.slider;
    (t.color(&s.track), t.color(&s.fill), t.color(&s.line))
}

/// Where the knob sits inside the 46 px track (its 2 px line inside).
pub fn switch_knob_left(on: bool) -> f32 {
    if on { 23.0 } else { 1.0 }
}

#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct Switch(pub bool);

#[derive(Component, Debug, Clone, Copy)]
pub struct SwitchKnob;

// ---------------------------------------------------------------------------------------------- chips, pips

/// A tag on a card (`SELECTED`: BG0 on TEAL; `IN GUN`: BG0 on TEXT_HI).
pub fn tag(fonts: &UiFonts, label: &str, bg: Color, xs: bool) -> impl Bundle {
    (
        Node {
            padding: if xs { UiRect::axes(px(5), px(1)) } else { UiRect::axes(px(7), px(2)) },
            border_radius: BorderRadius::all(px(theme().geometry.radius_small)),
            ..default()
        },
        BackgroundColor(bg),
        children![fonts.role(if xs { TextRole::TagXs } else { TextRole::Tag }, label)],
    )
}

/// A magazine chip: slot number and short ammo label in the ammo colour. Never a round count.
pub fn mag_chip(
    fonts: &UiFonts,
    slot: usize,
    label: &str,
    kind: vetf_sim::data::AmmoKind,
    in_gun: bool,
) -> impl Bundle {
    (
        Node {
            height: px(22),
            padding: UiRect::horizontal(px(6)),
            column_gap: px(4),
            align_items: AlignItems::Center,
            border: UiRect::all(px(1)),
            border_radius: BorderRadius::all(px(2)),
            ..default()
        },
        BackgroundColor(if in_gun { translucent(TEXT_HI, 0.10) } else { W04 }),
        BorderColor::all(if in_gun { TEXT_HI } else { STROKE_MID }),
        children![
            fonts.text(slot.to_string(), Face::Display, 600, 11.0, TEXT_LOW, 0.0),
            fonts.text(label.to_uppercase(), Face::Display, 700, 13.0, ammo_color(kind), 0.06),
        ],
    )
}

/// A gear-cost chip: "n PTS", or "n PTS · OVER" in BAD.
pub fn cost_text(cost: u32, over: bool) -> String {
    if over { format!("{cost} PTS · OVER") } else { format!("{cost} PTS") }
}

/// Tier pips: `n` pips in the tier colour (images; Bevy has no skew).
pub fn tier_pips(images: &UiImages, tier: u8) -> impl Bundle {
    let c = tier_color(tier);
    let pips: Vec<_> = (0..tier.max(1))
        .map(|_| {
            (ImageNode::new(images.shape(Shape::Pip)).with_color(c), Node { width: px(9), height: px(10), ..default() })
        })
        .collect();
    (
        Node { column_gap: px(3), align_items: AlignItems::Center, ..default() },
        Children::spawn(SpawnIter(pips.into_iter())),
    )
}

/// The arc chip: four pips (head, torso, arms, legs), each in its own arc's tier colour. Unlit arcs get
/// UNLIT with a faint outline. Use it for every per-arc halo summary.
pub fn arc_chip(images: &UiImages, tiers: vetf_sim::ZoneTable<u8>) -> impl Bundle {
    let pips: Vec<_> = vetf_sim::Zone::ALL
        .iter()
        .map(|z| {
            let t = tiers[*z];
            (
                ImageNode::new(images.shape(Shape::Pip)).with_color(if t == 0 { W13 } else { tier_color(t) }),
                Node { width: px(9), height: px(10), ..default() },
            )
        })
        .collect();
    (
        Node { column_gap: px(0), align_items: AlignItems::Center, ..default() },
        Children::spawn(SpawnIter(pips.into_iter())),
    )
}

/// Ammo-tier pips: up to three 5x10 pips in the ammo colour, the rest W12. Standard shows none.
pub fn ammo_pips(images: &UiImages, kind: vetf_sim::data::AmmoKind, tier: u8, max: u8) -> impl Bundle {
    let shown = if kind == vetf_sim::data::AmmoKind::Standard { 0 } else { max.min(3) };
    let pips: Vec<_> = (0..shown)
        .map(|i| {
            (
                ImageNode::new(images.shape(Shape::PipAmmo)).with_color(if i < tier { ammo_color(kind) } else { W12 }),
                Node { width: px(8), height: px(10), ..default() },
            )
        })
        .collect();
    (
        Node { column_gap: px(3), align_items: AlignItems::Center, ..default() },
        Children::spawn(SpawnIter(pips.into_iter())),
    )
}

/// Weight squares: three 7x7 squares; 0-3 lit = None / Light / Medium / Heavy.
pub fn weight_squares(lit: u8) -> impl Bundle {
    let sq: Vec<_> = (0..3)
        .map(|i| {
            (Node { width: px(7), height: px(7), ..default() }, BackgroundColor(if i < lit { TEXT_HI } else { W20 }))
        })
        .collect();
    (
        Node { column_gap: px(2), align_items: AlignItems::Center, ..default() },
        Children::spawn(SpawnIter(sq.into_iter())),
    )
}

/// How many weight squares a class lights.
pub fn weight_lit(w: vetf_sim::data::WeightClass) -> u8 {
    use vetf_sim::data::WeightClass::*;
    match w {
        None => 0,
        Light => 1,
        Medium => 2,
        Heavy => 3,
    }
}

/// A plain bar (track W10) with a fill fraction.
pub fn bar(height: f32, frac: f32, fill: Color) -> impl Bundle {
    (
        Node { height: px(height), flex_grow: 1.0, ..default() },
        BackgroundColor(W10),
        children![(
            BarFill,
            Node { width: percent(frac.clamp(0.0, 1.0) * 100.0), height: percent(100), ..default() },
            BackgroundColor(fill)
        )],
    )
}

#[derive(Component, Debug, Clone, Copy)]
pub struct BarFill;

/// An icon image tinted `color` at `size` px.
pub fn icon(images: &UiImages, i: Icon, size: f32, color: Color) -> impl Bundle {
    (ImageNode::new(images.icon(i)).with_color(color), Node { width: px(size), height: px(size), ..default() })
}

/// A pulsing element (opacity 1 → .35 → 1 over `period` s): status dots, listening key caps.
#[derive(Component, Debug, Clone, Copy)]
pub struct Pulse {
    pub period: f32,
    pub base: Color,
}

fn pulse(time: Res<Time>, mut q: Query<(&Pulse, &mut BackgroundColor)>) {
    let t = time.elapsed_secs();
    for (p, mut bg) in &mut q {
        let phase = (t / p.period.max(0.01)).fract();
        let k = 0.35 + 0.65 * (0.5 + 0.5 * (phase * std::f32::consts::TAU).cos());
        bg.0 = fade(p.base, k);
    }
}

// ---------------------------------------------------------------------------------------------- behaviour

/// Steppers and switches update themselves; screens read [`StepperValue`] / [`Switch`].
pub fn kit_controls(
    presses: Query<(&Interaction, &ChildOf, &StepperButton), Changed<Interaction>>,
    mut steppers: Query<(&mut StepperValue, &Children)>,
    mut texts: Query<&mut Text, With<StepperText>>,
    children: Query<&Children>,
    mut switches: Query<
        (&Interaction, &mut Switch, &mut BackgroundColor, &Children),
        (Changed<Interaction>, Without<Disabled>),
    >,
    mut knobs: Query<(&mut Node, &mut BackgroundColor), (With<SwitchKnob>, Without<Switch>)>,
) {
    for (i, parent, b) in &presses {
        if *i != Interaction::Pressed {
            continue;
        }
        let Ok((mut v, kids)) = steppers.get_mut(parent.parent()) else { continue };
        v.value = (v.value + b.0 * v.step).clamp(v.min, v.max);
        for c in kids.iter() {
            for t in children.get(c).map(|c| c.iter().collect::<Vec<_>>()).unwrap_or_default() {
                if let Ok(mut text) = texts.get_mut(t) {
                    text.0 = v.value.to_string();
                }
            }
        }
    }
    for (i, mut s, mut bg, kids) in &mut switches {
        if *i != Interaction::Pressed {
            continue;
        }
        s.0 = !s.0;
        let (track, knob, _) = switch_colors(s.0);
        bg.0 = track;
        for k in kids.iter() {
            if let Ok((mut node, mut kbg)) = knobs.get_mut(k) {
                node.left = px(switch_knob_left(s.0));
                kbg.0 = knob;
            }
        }
    }
}

/// Segmented controls: a press turns its option on and the others off, and sets the container's
/// [`SegValue`].
pub fn kit_segments(
    presses: Query<(Entity, &Interaction, &SegOption, &ChildOf), (Changed<Interaction>, Without<Disabled>)>,
    mut groups: Query<(&mut SegValue, &Children)>,
    mut options: Query<(&SegOption, &mut Active)>,
) {
    for (_, i, opt, parent) in &presses {
        if *i != Interaction::Pressed {
            continue;
        }
        let Ok((mut v, kids)) = groups.get_mut(parent.parent()) else { continue };
        v.0 = opt.0;
        for k in kids.iter() {
            if let Ok((o, mut on)) = options.get_mut(k) {
                let want = o.0 == v.0;
                if on.0 != want {
                    on.0 = want;
                }
            }
        }
    }
}

/// Make every segment of a group match its [`SegValue`] (call after spawning or changing it in code).
pub fn sync_segments(
    groups: Query<(&SegValue, &Children), Changed<SegValue>>,
    mut options: Query<(&SegOption, &mut Active)>,
) {
    for (v, kids) in &groups {
        for k in kids.iter() {
            if let Ok((o, mut on)) = options.get_mut(k) {
                let want = o.0 == v.0;
                if on.0 != want {
                    on.0 = want;
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Popovers, context menus and modals sit over other UI (user, item B): their fill and every border are
    /// opaque, so nothing under them shows through.
    #[test]
    fn panels_over_other_ui_are_opaque() {
        for kind in [PanelKind::Popover, PanelKind::Menu, PanelKind::Modal] {
            let (bg, b) = panel_colors(kind);
            assert_eq!(bg.alpha(), 1.0, "{kind:?} fill");
            for c in [b.top, b.right, b.bottom, b.left] {
                assert_eq!(c.alpha(), 1.0, "{kind:?} border");
            }
        }
        let mut w = World::new();
        let e = w.spawn(panel_of(PanelKind::Popover, Node::default())).id();
        assert_eq!(w.get::<BackgroundColor>(e).map(|c| c.0), Some(PAPER), "the spawned popover is paper");
        assert_eq!(w.get::<BorderColor>(e).map(|c| c.top), Some(INK_COLOR));
    }

    /// A panel is an ink box: the theme's line and 6 px corners, and an accent edge where the theme gives one.
    #[test]
    fn panels_are_ink_boxes() {
        let g = &theme().geometry;
        let mut w = World::new();
        let e = w.spawn(panel(Node::default())).id();
        let node = w.get::<Node>(e).unwrap();
        assert_eq!(node.border, UiRect::all(px(g.line)));
        assert_eq!(node.border_radius, BorderRadius::all(px(g.radius)));
        let b = w.get::<InkBox>(e).unwrap();
        assert!(b.fill && b.lip && b.drop > 0.0);
        let (_, killer) = panel_colors(PanelKind::Killer);
        assert_eq!(killer.left, ENEMY, "the killer card's enemy edge");
        let (bg, _) = panel_colors(PanelKind::Killer);
        assert_eq!(bg, INK_2, "the killer card is an ink slab");
    }

    /// The sky steps hold each colour flat up to the next band (hard stops).
    #[test]
    fn sky_bands_are_hard_steps() {
        let a = Color::srgb(1.0, 0.0, 0.0);
        let b = Color::srgb(0.0, 1.0, 0.0);
        let stops = sky_stops(&[(a, 0.0), (b, 40.0)]);
        assert_eq!(stops.len(), 4);
        assert_eq!((stops[0].color, stops[0].point), (a, percent(0)));
        assert_eq!((stops[1].color, stops[1].point), (a, percent(40)), "a holds to b's start");
        assert_eq!((stops[2].color, stops[2].point), (b, percent(40)), "then b at once");
        assert_eq!((stops[3].color, stops[3].point), (b, percent(100)));
        assert_eq!(theme().page.bands.len(), 4, "four steps, SKY to SKY_4");
    }

    #[test]
    fn switch_knob_stays_inside_the_track() {
        for on in [false, true] {
            let left = switch_knob_left(on);
            // 46 wide, a 2 px line each side: 42 inside; the knob is 18 wide (2 px of its line inside the track's).
            assert!(left >= 0.0 && left + 18.0 <= 46.0 - 2.0 * theme().geometry.line_thin, "{on}");
        }
        assert_eq!(switch_colors(true).0, ALLY);
        assert_eq!(switch_colors(false).0, PAPER_3);
    }
}
