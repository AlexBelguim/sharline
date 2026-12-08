//! Interaction styling shared by every clickable element: idle, hover and "on" (selected / active)
//! looks, plus the disabled look (every colour at .35, no hover). State changes are instant, as in the
//! mockups.
//!
//! An element carries [`Looks`] and optionally [`Active`] / [`Disabled`]. Its background and border follow
//! the look; descendants marked [`Ink`] take the look's text colour, and descendants marked [`OnBar`] are
//! shown only while the element is on (the nav rows' active bar).
//!
//! Ink and cel (DIRECTION_LOG 54): the kit's presets carry a [`LookId`], and their colours come from the theme
//! (`ui_theme.ron`'s `looks`), with a pressed and a disabled state of their own. The const colours below are the
//! fallback for a theme without the look. A boxed look makes its element an ink box (`ink.rs`).

use super::tokens::*;
use bevy::prelude::*;
use bevy::ui::InteractionDisabled;

/// Colours of one state.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Look {
    pub bg: Color,
    pub border: Color,
    pub ink: Color,
}

impl Look {
    pub const fn new(bg: Color, border: Color, ink: Color) -> Self {
        Self { bg, border, ink }
    }
}

/// The three looks of an element.
#[derive(Component, Debug, Clone, Copy, PartialEq)]
pub struct Looks {
    pub idle: Look,
    pub hover: Look,
    pub on: Look,
    /// A kit preset: its colours come from the theme.
    pub id: Option<LookId>,
}

impl Looks {
    pub const fn new(idle: Look, hover: Look, on: Look) -> Self {
        Self { idle, hover, on, id: None }
    }

    /// Text-only element (nav rows, tabs): transparent box, ink changes.
    pub const fn ink(idle: Color, hover: Color, on: Color) -> Self {
        Self {
            idle: Look::new(Color::NONE, Color::NONE, idle),
            hover: Look::new(Color::NONE, Color::NONE, hover),
            on: Look::new(Color::NONE, Color::NONE, on),
            id: None,
        }
    }

    const fn preset(id: LookId, idle: Look, hover: Look, on: Look) -> Self {
        Self { idle, hover, on, id: Some(id) }
    }

    /// The look of a state: the theme's for a preset, else this element's own (`pressed` falls back to hover;
    /// `disabled` to the state's look at .35).
    pub fn state(&self, on: bool, hovered: bool, pressed: bool, disabled: bool) -> Look {
        let def = self.id.and_then(|id| super::theme::theme().looks.get(id.key()));
        if let Some(def) = def {
            let t = super::theme::theme();
            let look = |s: &super::theme::StateDef| Look::new(t.color(&s.bg), t.color(&s.border), t.color(&s.ink));
            if disabled {
                return def.disabled.as_ref().map_or_else(|| faded(look(if on { &def.on } else { &def.idle })), look);
            }
            return if on {
                look(&def.on)
            } else if pressed {
                look(def.pressed.as_ref().unwrap_or(&def.hover))
            } else if hovered {
                look(&def.hover)
            } else {
                look(&def.idle)
            };
        }
        let l = if on {
            self.on
        } else if hovered && !disabled {
            self.hover
        } else {
            self.idle
        };
        if disabled { faded(l) } else { l }
    }

    /// The idle look as it shows (the theme's for a preset).
    pub fn idle_look(&self) -> Look {
        self.state(false, false, false, false)
    }
}

fn faded(l: Look) -> Look {
    Look::new(fade(l.bg, DISABLED_ALPHA), fade(l.border, DISABLED_ALPHA), fade(l.ink, DISABLED_ALPHA))
}

/// The kit's looks, by their key in `ui_theme.ron`'s `looks`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum LookId {
    Btn,
    BtnPrimary,
    BtnDanger,
    BtnDangerSolid,
    BtnAlly,
    BtnGhost,
    BtnOnInk,
    Tile,
    Seg,
    Toggle,
    Chip,
    ListRow,
    Card,
    Nav,
    NavQuit,
    NavDanger,
}

impl LookId {
    pub const ALL: [LookId; 16] = [
        LookId::Btn,
        LookId::BtnPrimary,
        LookId::BtnDanger,
        LookId::BtnDangerSolid,
        LookId::BtnAlly,
        LookId::BtnGhost,
        LookId::BtnOnInk,
        LookId::Tile,
        LookId::Seg,
        LookId::Toggle,
        LookId::Chip,
        LookId::ListRow,
        LookId::Card,
        LookId::Nav,
        LookId::NavQuit,
        LookId::NavDanger,
    ];

    pub const fn key(self) -> &'static str {
        match self {
            LookId::Btn => "btn",
            LookId::BtnPrimary => "btn_primary",
            LookId::BtnDanger => "btn_danger",
            LookId::BtnDangerSolid => "btn_danger_solid",
            LookId::BtnAlly => "btn_ally",
            LookId::BtnGhost => "btn_ghost",
            LookId::BtnOnInk => "btn_on_ink",
            LookId::Tile => "tile",
            LookId::Seg => "seg",
            LookId::Toggle => "toggle",
            LookId::Chip => "chip",
            LookId::ListRow => "list_row",
            LookId::Card => "card",
            LookId::Nav => "nav",
            LookId::NavQuit => "nav_quit",
            LookId::NavDanger => "nav_danger",
        }
    }
}

/// Selected / active / checked.
#[derive(Component, Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct Active(pub bool);

/// Not usable: drawn at .35, no hover, skipped by keyboard navigation.
#[derive(Component, Debug, Default, Clone, Copy)]
pub struct Disabled;

/// Text (or icon) that takes its element's ink colour.
#[derive(Component, Debug, Default, Clone, Copy)]
pub struct Ink;

/// Shown only while its element is on.
#[derive(Component, Debug, Default, Clone, Copy)]
pub struct OnBar;

/// A fill that follows its element's on state (a map card's caption turns yellow when the card is picked): `on`
/// while on, `off` otherwise.
#[derive(Component, Debug, Clone, Copy, PartialEq)]
pub struct OnFill {
    pub on: Color,
    pub off: Color,
}

pub const DISABLED_ALPHA: f32 = 0.35;

/// The looks' systems (the cut corners' shapes are added before them, `cut.rs`).
#[derive(SystemSet, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct LookSystems;

pub(super) fn plugin(app: &mut App) {
    app.add_systems(
        PostUpdate,
        (sync_disabled, apply_looks).chain().in_set(LookSystems).before(bevy::ui::UiSystems::Prepare),
    );
}

/// Keep bevy's InteractionDisabled marker in step with ours (no hover or press while disabled).
fn sync_disabled(
    mut commands: Commands,
    added: Query<Entity, (Added<Disabled>, Without<InteractionDisabled>)>,
    mut removed: RemovedComponents<Disabled>,
) {
    for e in &added {
        commands.entity(e).insert(InteractionDisabled);
    }
    for e in removed.read() {
        if let Ok(mut ec) = commands.get_entity(e) {
            ec.remove::<InteractionDisabled>();
        }
    }
}

#[allow(clippy::type_complexity)]
fn apply_looks(
    elements: Query<
        (Entity, &Looks, Option<&Interaction>, Option<&Active>, Has<Disabled>),
        Or<(Changed<Looks>, Changed<Interaction>, Changed<Active>, Added<Disabled>)>,
    >,
    mut removed: RemovedComponents<Disabled>,
    all: Query<(Entity, &Looks, Option<&Interaction>, Option<&Active>, Has<Disabled>)>,
    mut boxes: Query<(Option<&mut BackgroundColor>, Option<&mut BorderColor>), With<Looks>>,
    children: Query<&Children>,
    mut inks: Query<(&mut TextColor, Option<&LookOwner>), With<Ink>>,
    mut others: Query<&mut TextColor, Without<Ink>>,
    mut images: Query<(&mut ImageNode, Has<Ink>), Without<TextColor>>,
    mut bars: Query<&mut Visibility, With<OnBar>>,
    // (an `OnFill` sits inside an element, never on one: disjoint from `boxes`)
    mut fills: Query<(&OnFill, &mut BackgroundColor), Without<Looks>>,
    owners: Query<(), With<Looks>>,
) {
    let mut todo: Vec<_> = elements.iter().collect();
    for e in removed.read() {
        if let Ok(item) = all.get(e) {
            todo.push(item);
        }
    }
    for (entity, looks, interaction, on, disabled) in todo {
        let on = on.is_some_and(|o| o.0);
        let hovered = matches!(interaction, Some(Interaction::Hovered | Interaction::Pressed));
        let pressed = matches!(interaction, Some(Interaction::Pressed));
        let look = looks.state(on, hovered && !disabled, pressed && !disabled, disabled);
        if let Ok((bg, border)) = boxes.get_mut(entity) {
            if let Some(mut bg) = bg {
                bg.0 = look.bg;
            }
            if let Some(mut border) = border {
                *border = BorderColor::all(look.border);
            }
        }
        // Ink and bars in the subtree, stopping at nested elements that have their own looks.
        let mut stack: Vec<Entity> = children.get(entity).map(|c| c.iter().collect()).unwrap_or_default();
        while let Some(e) = stack.pop() {
            if owners.contains(e) {
                continue;
            }
            if let Ok((mut c, owner)) = inks.get_mut(e)
                && owner.is_none_or(|o| o.0 == entity)
            {
                c.0 = look.ink;
            }
            // Other text under a fill that may have changed: the kit checks again what it sits on (`ink.rs`).
            if let Ok(mut c) = others.get_mut(e) {
                c.set_changed();
            }
            if let Ok((f, mut bg)) = fills.get_mut(e) {
                bg.0 = if on { f.on } else { f.off };
            }
            // Icons take the ink.
            if let Ok((mut img, ink)) = images.get_mut(e)
                && ink
            {
                img.color = look.ink;
            }
            if let Ok(mut vis) = bars.get_mut(e) {
                *vis = if on { Visibility::Inherited } else { Visibility::Hidden };
            }
            if let Ok(c) = children.get(e) {
                stack.extend(c.iter());
            }
        }
    }
}

/// Optional: pin an [`Ink`] to a specific element when nesting is ambiguous.
#[derive(Component, Debug, Clone, Copy)]
pub struct LookOwner(pub Entity);

// ---------------------------------------------------------------------------------------------- presets

// Ink and cel: the colours are the theme's (`ui_theme.ron` `looks`); these consts are its fallback and the colours
// a screen reads before the first frame (`BTN.idle.ink` for a label). Text-only looks are drawn for ink; on paper the
// kit re-inks them (`ink.rs`).

/// A paper button: an ink line, ink text, a drop.
pub const BTN: Looks = Looks::preset(
    LookId::Btn,
    Look::new(PAPER, INK_COLOR, INK_COLOR),
    Look::new(PAPER_HI, INK_COLOR, INK_COLOR),
    Look::new(PAPER_2, INK_COLOR, INK_COLOR),
);
/// The one call to action: crane yellow, ink text (UI_STYLE 1.6).
pub const BTN_PRIMARY: Looks = Looks::preset(
    LookId::BtnPrimary,
    Look::new(CRANE, INK_COLOR, INK_COLOR),
    Look::new(CRANE_HI, INK_COLOR, INK_COLOR),
    Look::new(CRANE_DEEP, INK_COLOR, INK_COLOR),
);
/// LEAVE, STOP HOSTING, DELETE: enemy-red text on paper; coral when hovered.
pub const BTN_DANGER: Looks = Looks::preset(
    LookId::BtnDanger,
    Look::new(PAPER, INK_COLOR, ENEMY_TEXT),
    Look::new(CORAL, INK_COLOR, INK_COLOR),
    Look::new(CORAL, INK_COLOR, INK_COLOR),
);
/// A coral button.
pub const BTN_DANGER_SOLID: Looks = Looks::preset(
    LookId::BtnDangerSolid,
    Look::new(CORAL, INK_COLOR, INK_COLOR),
    Look::new(CORAL_HI, INK_COLOR, INK_COLOR),
    Look::new(CORAL_HI, INK_COLOR, INK_COLOR),
);
/// READY.
pub const BTN_ALLY: Looks = Looks::preset(
    LookId::BtnAlly,
    Look::new(ALLY, INK_COLOR, INK_COLOR),
    Look::new(ALLY_HI, INK_COLOR, INK_COLOR),
    Look::new(ALLY, INK_COLOR, INK_COLOR),
);
/// RESET, CLOSE: no fill and no drop.
pub const BTN_GHOST: Looks = Looks::preset(
    LookId::BtnGhost,
    Look::new(Color::NONE, Color::NONE, ON_PAPER_MID),
    Look::new(Color::NONE, Color::NONE, ON_PAPER),
    Look::new(Color::NONE, Color::NONE, ON_PAPER),
);
/// A button on an ink slab.
pub const BTN_ON_INK: Looks = Looks::preset(
    LookId::BtnOnInk,
    Look::new(INK_3, INK_COLOR, ON_INK),
    Look::new(INK_4, INK_COLOR, ON_INK),
    Look::new(INK_4, INK_COLOR, ON_INK),
);
/// Selectable tiles (slot, mag, core and mode tiles): paper; picked, ink with yellow text.
pub const TILE: Looks = Looks::preset(
    LookId::Tile,
    Look::new(PAPER, INK_COLOR, INK_COLOR),
    Look::new(PAPER_HI, INK_COLOR, INK_COLOR),
    Look::new(INK_2, INK_COLOR, CRANE),
);
/// Segments (settings / lobby): paper cells; the picked one ink with yellow text.
pub const SEG: Looks = Looks::preset(
    LookId::Seg,
    Look::new(PAPER, INK_COLOR, ON_PAPER_MID),
    Look::new(PAPER_2, INK_COLOR, INK_COLOR),
    Look::new(INK_COLOR, INK_COLOR, CRANE),
);
/// The main-menu toggle's segments (no borders).
pub const TOGGLE: Looks = Looks::preset(
    LookId::Toggle,
    Look::new(Color::NONE, Color::NONE, ON_PAPER_MID),
    Look::new(PAPER_2, Color::NONE, INK_COLOR),
    Look::new(INK_COLOR, INK_COLOR, CRANE),
);
/// Preset chips (Loadout A/B/C).
pub const CHIP: Looks = Looks::preset(
    LookId::Chip,
    Look::new(PAPER, INK_COLOR, ON_PAPER_MID),
    Look::new(PAPER_2, INK_COLOR, INK_COLOR),
    Look::new(INK_COLOR, INK_COLOR, CRANE),
);
/// List rows: paper, hover a well, selected an ink line.
pub const LIST_ROW: Looks = Looks::preset(
    LookId::ListRow,
    Look::new(PAPER, PAPER_3, INK_COLOR),
    Look::new(PAPER_2, PAPER_3, INK_COLOR),
    Look::new(PAPER_2, INK_COLOR, INK_COLOR),
);
/// Cards (map, mode and frame cards): paper; a picked card lifts onto its hero drop.
pub const CARD: Looks = Looks::preset(
    LookId::Card,
    Look::new(PAPER, INK_COLOR, INK_COLOR),
    Look::new(PAPER_HI, INK_COLOR, INK_COLOR),
    Look::new(PAPER, INK_COLOR, INK_COLOR),
);
/// Nav rows and text tabs.
pub const NAV: Looks = Looks::preset(
    LookId::Nav,
    Look::new(Color::NONE, Color::NONE, ON_INK_MID),
    Look::new(Color::NONE, Color::NONE, ON_INK),
    Look::new(Color::NONE, Color::NONE, ON_INK),
);
/// The main menu's QUIT row.
pub const NAV_QUIT: Looks = Looks::preset(
    LookId::NavQuit,
    Look::new(Color::NONE, Color::NONE, ON_INK_MID),
    Look::new(Color::NONE, Color::NONE, ON_INK),
    Look::new(Color::NONE, Color::NONE, ON_INK),
);
/// The ESC menu's danger rows.
pub const NAV_DANGER: Looks = Looks::preset(
    LookId::NavDanger,
    Look::new(Color::NONE, Color::NONE, ENEMY_LIGHT),
    Look::new(Color::NONE, Color::NONE, ENEMY_LIGHT),
    Look::new(Color::NONE, Color::NONE, ENEMY_LIGHT),
);

/// Every preset, for the checks.
pub const PRESETS: [Looks; 16] = [
    BTN,
    BTN_PRIMARY,
    BTN_DANGER,
    BTN_DANGER_SOLID,
    BTN_ALLY,
    BTN_GHOST,
    BTN_ON_INK,
    TILE,
    SEG,
    TOGGLE,
    CHIP,
    LIST_ROW,
    CARD,
    NAV,
    NAV_QUIT,
    NAV_DANGER,
];

#[cfg(test)]
mod tests {
    use super::*;

    /// The presets' fallback colours are the theme's, so a label coloured from `BTN.idle.ink` before the first
    /// frame matches what the look paints.
    #[test]
    fn presets_match_the_theme() {
        for p in PRESETS {
            let id = p.id.expect("a preset has an id");
            assert_eq!(p.idle_look(), p.idle, "{id:?} idle");
            assert_eq!(p.state(false, true, false, false), p.hover, "{id:?} hover");
            assert_eq!(p.state(true, false, false, false), p.on, "{id:?} on");
        }
        let ids: Vec<_> = PRESETS.iter().filter_map(|p| p.id).collect();
        assert_eq!(ids, LookId::ALL, "one preset per look");
    }

    /// Pressed and disabled come from the theme; a screen's own look fades when disabled.
    #[test]
    fn states_resolve_pressed_and_disabled() {
        let pressed = BTN_PRIMARY.state(false, true, true, false);
        assert_eq!(pressed.bg, CRANE_DEEP);
        let off = BTN_PRIMARY.state(false, false, false, true);
        assert_eq!(off.bg, PAPER_2, "a disabled primary is not yellow");
        let own = Looks::ink(TEXT_MID, TEXT_HI, TEXT_HI);
        assert!(own.state(false, false, false, true).ink.alpha() < 0.5);
        assert_eq!(own.state(false, true, false, true).ink, own.state(false, false, false, true).ink, "no hover");
    }
}
