//! Builder chrome only. Buttons send EditorAction; the controller owns documents and world changes.
use crate::build_editor::{BuilderTab, DIGITS, EditorAction, EditorActive, EditorState, Field, PlaceTool};
use crate::build_gizmo::GizmoMode;
use crate::build_hotbar::{self as hotbar, SLOTS};
use crate::ui_kit::{self as kit, BtnKind, BtnSize, Face, UiFonts};
use bevy::prelude::*;
use vetf_sim::build_mode::{EditableItem, ProposalChange, ProposalKind};

/// Browser tiles per page (6 columns x 4 rows).
pub(crate) const PAGE_SIZE: usize = 24;
const TILE_COLUMNS: usize = 6;

/// Controller ray-picks should ignore the pointer while any of these panels is hovered/pressed.
#[derive(Component)]
pub(crate) struct EditorPanel;
#[derive(Component)]
pub(crate) struct EditorUiRoot;

#[derive(SystemSet, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) enum EditorUiSystems {
    Input,
    Refresh,
}

#[derive(Component)]
struct EditorButton(UiAction);
enum UiAction {
    Save,
    Reload,
    Undo,
    Redo,
    Play,
    Delete,
    Duplicate,
    Drop,
    Lock,
    Loot,
    Move(usize, f64),
    Rotate(f64),
    Scale(bool),
    Resize(usize, f64),
    Snap,
    Grid,
    Angle,
    SearchFocus(bool),
    ClearSearch,
    Page(i32),
    /// The hotbar's slot `n` (0-based).
    Slot(usize),
    /// A browser tile: into the active slot (a click), or into slot n (1-9 while hovering it).
    Tile(PlaceTool),
    Tab(String),
    Browser,
    /// Type a value for the selection (the inspector).
    Type(Field),
    Gizmo(GizmoMode),
    Local,
    Copy,
    Paste,
    Note,
    GotoNote(usize),
    GotoPin(String),
    DeletePin(String),
    /// The builder's tabs, and the PROPOSALS panel's buttons.
    BuilderTab(BuilderTab),
    Accept(Option<String>),
    Reject(Option<String>),
    ReloadProposal,
    Goto(String),
    /// A blockout piece: its paint, its collision, its steps or sides.
    Paint(i32),
    Collides,
    Count(i32),
}

pub fn plugin(app: &mut App) {
    // (not while the loot builder borrows the editor's mode: `world_loot::builder`)
    let props = crate::world_loot::builder::props_editor;
    app.add_systems(Update, (dispatch, tile_digits).in_set(EditorUiSystems::Input).run_if(props))
        .add_systems(Update, refresh.in_set(EditorUiSystems::Refresh).after(EditorUiSystems::Input).run_if(props));
}

fn action(choice: &UiAction, state: Option<&EditorState>) -> EditorAction {
    match choice {
        UiAction::Save => EditorAction::Save,
        UiAction::Reload => EditorAction::Reload,
        UiAction::Undo => EditorAction::Undo,
        UiAction::Redo => EditorAction::Redo,
        UiAction::Play => EditorAction::Play,
        UiAction::Delete => EditorAction::Delete,
        UiAction::Duplicate => EditorAction::Duplicate,
        UiAction::Drop => EditorAction::Drop,
        UiAction::Lock => EditorAction::ToggleLock,
        UiAction::Loot => EditorAction::ToggleLoot,
        UiAction::Move(axis, delta) => {
            let mut v = [0.; 3];
            v[*axis] = *delta;
            EditorAction::Move(v)
        }
        UiAction::Rotate(delta) => EditorAction::Rotate(*delta),
        UiAction::Scale(up) => {
            let prop = state
                .and_then(|s| s.selected.as_ref().and_then(|id| s.document()?.item(id)))
                .is_some_and(|i| matches!(i, EditableItem::Prop(_)));
            EditorAction::Scale(if prop {
                if *up { 0.05 } else { -0.05 }
            } else if *up {
                1.05
            } else {
                0.95
            })
        }
        UiAction::Resize(axis, delta) => EditorAction::Resize(*axis, *delta),
        UiAction::Snap => EditorAction::ToggleSnap,
        UiAction::Grid => EditorAction::NextGrid,
        UiAction::Angle => EditorAction::NextAngle,
        UiAction::SearchFocus(on) => EditorAction::SearchFocus(*on),
        UiAction::ClearSearch => EditorAction::Search(String::new()),
        UiAction::Page(delta) => EditorAction::Page(*delta),
        UiAction::Slot(i) => EditorAction::SelectSlot(*i),
        UiAction::Tile(t) => EditorAction::AssignSlot(state.map_or(0, |s| s.hotbar.active), t.clone()),
        UiAction::Tab(t) => EditorAction::BrowserTab(t.clone()),
        UiAction::Browser => EditorAction::ToggleBrowser,
        UiAction::Type(f) => EditorAction::BeginType(*f),
        UiAction::Gizmo(g) => EditorAction::Gizmo(*g),
        UiAction::Local => EditorAction::ToggleLocal,
        UiAction::Copy => EditorAction::Copy,
        UiAction::Paste => EditorAction::Paste,
        UiAction::Note => EditorAction::OpenNote,
        UiAction::GotoNote(i) => EditorAction::GotoNote(*i),
        UiAction::GotoPin(id) => EditorAction::GotoPin(id.clone()),
        UiAction::DeletePin(id) => EditorAction::DeletePin(id.clone()),
        UiAction::BuilderTab(t) => EditorAction::SwitchTab(*t),
        UiAction::Accept(id) => EditorAction::AcceptProposal(id.clone()),
        UiAction::Reject(id) => EditorAction::RejectProposal(id.clone()),
        UiAction::ReloadProposal => EditorAction::ReloadProposal,
        UiAction::Goto(id) => EditorAction::GotoItem(id.clone()),
        UiAction::Paint(step) => EditorAction::Paint(*step),
        UiAction::Collides => EditorAction::ToggleCollides,
        UiAction::Count(step) => EditorAction::Count(*step),
    }
}

/// A value the inspector shows: click it to type a new one (the text so far while typing).
fn value_label(state: &EditorState, field: Field, shown: String) -> String {
    match &state.typing {
        Some((f, text)) if *f == field => format!("{text}|"),
        _ => shown,
    }
}

#[allow(clippy::type_complexity)]
fn dispatch(
    active: Option<Res<EditorActive>>,
    state: Option<Res<EditorState>>,
    mouse: Option<Res<ButtonInput<MouseButton>>>,
    buttons: Query<(&Interaction, &EditorButton), (Changed<Interaction>, Without<kit::Disabled>)>,
    mut messages: MessageWriter<EditorAction>,
) {
    if !active.is_some_and(|a| a.0) || mouse.is_some_and(|m| !m.just_pressed(MouseButton::Left)) {
        return;
    }
    for (interaction, button) in &buttons {
        if *interaction == Interaction::Pressed {
            messages.write(action(&button.0, state.as_deref()));
            // A clicked tile goes into the active slot and the browser closes, ready to place.
            if matches!(button.0, UiAction::Tile(_)) {
                messages.write(EditorAction::ToggleBrowser);
            }
        }
    }
}

/// With the browser open, 1-9 put the hovered tile into that slot (the browser stays open).
fn tile_digits(
    active: Option<Res<EditorActive>>,
    keys: Res<ButtonInput<KeyCode>>,
    tiles: Query<(&Interaction, &EditorButton)>,
    mut messages: MessageWriter<EditorAction>,
) {
    if !active.is_some_and(|a| a.0) {
        return;
    }
    let Some(slot) = DIGITS.iter().position(|k| keys.just_pressed(*k)) else { return };
    for (i, b) in &tiles {
        if let (Interaction::Hovered | Interaction::Pressed, UiAction::Tile(t)) = (i, &b.0) {
            messages.write(EditorAction::AssignSlot(slot, t.clone()));
        }
    }
}

fn text(commands: &mut Commands, fonts: &UiFonts, parent: Entity, value: impl Into<String>, size: f32, color: Color) {
    commands.spawn((
        fonts.text(value, Face::Body, 500, size, color, 0.0),
        EditorPanel,
        Interaction::None,
        ChildOf(parent),
    ));
}
fn row(commands: &mut Commands, parent: Entity) -> Entity {
    commands
        .spawn((
            Node { width: percent(100), column_gap: px(6), align_items: AlignItems::Center, ..default() },
            ChildOf(parent),
        ))
        .id()
}
fn button(
    commands: &mut Commands,
    fonts: &UiFonts,
    parent: Entity,
    label: &str,
    choice: UiAction,
    kind: BtnKind,
    enabled: bool,
) {
    let entity = commands
        .spawn((kit::button(fonts, label, kind, BtnSize::Xs), EditorButton(choice), EditorPanel, ChildOf(parent)))
        .id();
    if !enabled {
        commands.entity(entity).insert(kit::Disabled);
    }
}
fn panel(commands: &mut Commands, parent: Entity, mut node: Node) -> Entity {
    if node.padding == UiRect::default() {
        node.padding = UiRect::all(px(14));
    }
    if node.row_gap == px(0) {
        node.row_gap = px(8);
    }
    commands.spawn((kit::panel_bg(node, kit::PANEL_SOLID), EditorPanel, Interaction::None, ChildOf(parent))).id()
}

/// A picture tile (thumbnail or name) that sends `choice`.
fn tile(
    commands: &mut Commands,
    fonts: &UiFonts,
    server: &AssetServer,
    parent: Entity,
    label: &str,
    thumb: Option<&str>,
    choice: UiAction,
    on: bool,
    size: f32,
    number: Option<usize>,
) {
    let e = commands
        .spawn((
            Button,
            Interaction::None,
            EditorButton(choice),
            EditorPanel,
            Node {
                width: px(size),
                height: px(size),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::End,
                border: UiRect::all(px(if on { 2 } else { 1 })),
                padding: UiRect::all(px(3)),
                ..default()
            },
            BackgroundColor(if on { Color::srgba(0.0, 0.85, 0.8, 0.18) } else { Color::srgba(1.0, 1.0, 1.0, 0.04) }),
            BorderColor::all(if on { kit::TEAL } else { kit::STROKE_HI }),
            ChildOf(parent),
        ))
        .id();
    if let Some(path) = thumb.filter(|p| crate::config::assets_root().join(p).exists()) {
        commands.spawn((
            ImageNode::new(server.load(path.to_string())),
            Node { width: px(size - 14.), height: px(size - 30.), ..default() },
            ChildOf(e),
        ));
    }
    let short: String = label.chars().take(if size > 90. { 18 } else { 10 }).collect();
    commands.spawn((
        fonts.text(short.to_uppercase(), Face::Body, 600, if size > 90. { 12. } else { 11. }, kit::TEXT_HI, 0.0),
        Pickable::IGNORE,
        ChildOf(e),
    ));
    if let Some(n) = number {
        commands.spawn((
            fonts.text(n.to_string(), Face::Body, 700, 12., kit::TEXT_MID, 0.0),
            Node { position_type: PositionType::Absolute, left: px(4), top: px(2), ..default() },
            ChildOf(e),
        ));
    }
}

/// The prop browser over the paused view (TAB): category tabs, search, a page of tiles.
fn browser(commands: &mut Commands, fonts: &UiFonts, server: &AssetServer, root: Entity, state: &EditorState) {
    let b = panel(
        commands,
        root,
        Node {
            position_type: PositionType::Absolute,
            width: px(900),
            left: percent(50),
            margin: UiRect::left(px(-450)),
            top: px(86),
            bottom: px(150),
            flex_direction: FlexDirection::Column,
            ..default()
        },
    );
    let head = row(commands, b);
    text(commands, fonts, head, "BROWSE", 21., kit::TEAL);
    let short_search: String = state.search.chars().take(24).collect();
    let label = if state.search.is_empty() {
        "Search…".to_owned()
    } else {
        format!("{}{}", short_search, if state.search_focus { " |" } else { "" })
    };
    button(
        commands,
        fonts,
        head,
        &label,
        UiAction::SearchFocus(true),
        if state.search_focus { BtnKind::Primary } else { BtnKind::Normal },
        true,
    );
    button(commands, fonts, head, "CLEAR", UiAction::ClearSearch, BtnKind::Normal, !state.search.is_empty());
    button(commands, fonts, head, "CLOSE · TAB", UiAction::Browser, BtnKind::Normal, true);
    let tabs = commands
        .spawn((
            Node { width: percent(100), flex_wrap: FlexWrap::Wrap, column_gap: px(4), row_gap: px(4), ..default() },
            ChildOf(b),
        ))
        .id();
    for t in hotbar::tabs(state.catalog.as_ref()) {
        let kind = if t == state.hotbar.tab { BtnKind::Primary } else { BtnKind::Normal };
        button(commands, fonts, tabs, &t.to_uppercase(), UiAction::Tab(t.clone()), kind, true);
    }
    let all = hotbar::tiles(state.catalog.as_ref(), &state.decals, &state.hotbar.tab, &state.search);
    let pages = all.len().div_ceil(PAGE_SIZE).max(1);
    let page = state.page.min(pages - 1);
    let paging = row(commands, b);
    text(commands, fonts, paging, format!("{} ITEMS · PAGE {} OF {}", all.len(), page + 1, pages), 13., kit::TEXT_MID);
    button(commands, fonts, paging, "PREV", UiAction::Page(-1), BtnKind::Normal, page > 0);
    button(commands, fonts, paging, "NEXT", UiAction::Page(1), BtnKind::Normal, page + 1 < pages);
    let grid = commands
        .spawn((
            Node {
                display: Display::Grid,
                grid_template_columns: vec![GridTrack::px(140.); TILE_COLUMNS],
                column_gap: px(6),
                row_gap: px(6),
                ..default()
            },
            ChildOf(b),
        ))
        .id();
    let placing = state.hotbar.current().map(|s| &s.tool);
    for t in all.iter().skip(page * PAGE_SIZE).take(PAGE_SIZE) {
        let on = placing == Some(&t.tool);
        tile(
            commands,
            fonts,
            server,
            grid,
            &t.label,
            t.thumb.as_deref(),
            UiAction::Tile(t.tool.clone()),
            on,
            140.,
            None,
        );
    }
    text(
        commands,
        fonts,
        b,
        "Click: into the active slot and place · hover + 1-9: into that slot · TAB / Esc closes",
        13.,
        kit::TEXT_LOW,
    );
}

/// The note being typed (F9), in the middle of the screen.
fn note_box(commands: &mut Commands, fonts: &UiFonts, root: Entity, text_so_far: &str) {
    let b = panel(
        commands,
        root,
        Node {
            position_type: PositionType::Absolute,
            width: px(640),
            left: percent(50),
            margin: UiRect::left(px(-320)),
            top: percent(38),
            flex_direction: FlexDirection::Column,
            ..default()
        },
    );
    text(commands, fonts, b, "NOTE TO CLAUDE", 21., kit::TEAL);
    text(commands, fonts, b, format!("{text_so_far}|"), 17., kit::TEXT_HI);
    text(
        commands,
        fonts,
        b,
        "Enter sends it with two screenshots, where you are and what you point at · Esc cancels",
        13.,
        kit::TEXT_LOW,
    );
}

/// The notes sent from this map, newest first, with Claude's replies; click one to fly back to it.
fn notes_panel(commands: &mut Commands, fonts: &UiFonts, root: Entity, state: &EditorState) {
    if state.notes.is_empty() {
        return;
    }
    let p = panel(
        commands,
        root,
        Node { width: px(330), flex_direction: FlexDirection::Column, ..kit::abs(Some(12.), None, Some(132.), None) },
    );
    text(commands, fonts, p, "NOTES TO CLAUDE", 17., kit::TEAL);
    for (i, n) in state.notes.iter().enumerate() {
        let state_label = match n.state.as_str() {
            "done" => "DONE",
            "question" => "QUESTION",
            "working" => "WORKING",
            _ => "SENT",
        };
        let short: String = n.text.chars().take(34).collect();
        button(commands, fonts, p, &format!("{state_label} · {short}"), UiAction::GotoNote(i), BtnKind::Normal, true);
        if !n.reply.is_empty() {
            let reply: String = n.reply.chars().take(180).collect();
            text(commands, fonts, p, reply, 12., if n.state == "question" { kit::CORAL } else { kit::TEXT_MID });
        }
    }
}

/// The map's comment pins (`build_pins`): open or done, the note, the agent's reply; a click flies to the pin, X
/// deletes it.
fn pins_panel(commands: &mut Commands, fonts: &UiFonts, root: Entity, state: &EditorState) {
    if state.pins.is_empty() {
        return;
    }
    let p = panel(
        commands,
        root,
        Node { width: px(330), flex_direction: FlexDirection::Column, ..kit::abs(Some(12.), None, None, Some(132.)) },
    );
    let open = state.pins.iter().filter(|p| p.status == vetf_sim::kit::pins::PinStatus::Open).count();
    text(commands, fonts, p, format!("PINS · {open} OPEN OF {}", state.pins.len()), 17., kit::TEAL);
    // the open ones first, newest first; the last eight
    let mut pins: Vec<_> = state.pins.iter().collect();
    pins.sort_by_key(|p| (p.status != vetf_sim::kit::pins::PinStatus::Open, std::cmp::Reverse(p.time)));
    for pin in pins.into_iter().take(8) {
        let done = pin.status == vetf_sim::kit::pins::PinStatus::Done;
        let short: String = pin.note.chars().take(30).collect();
        let line = row(commands, p);
        let label = format!("{} · {short}", if done { "DONE" } else { "OPEN" });
        button(commands, fonts, line, &label, UiAction::GotoPin(pin.id.clone()), BtnKind::Normal, true);
        button(commands, fonts, line, "X", UiAction::DeletePin(pin.id.clone()), BtnKind::Normal, true);
        if let Some(reply) = pin.reply.as_ref().filter(|r| !r.is_empty()) {
            let reply: String = reply.chars().take(180).collect();
            text(commands, fonts, p, reply, 12., kit::TEXT_MID);
        }
    }
}

/// The hotbar: nine slots along the bottom; the active one is lit.
fn hotbar_bar(commands: &mut Commands, fonts: &UiFonts, server: &AssetServer, root: Entity, state: &EditorState) {
    let bar = commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                left: px(0),
                right: px(0),
                bottom: px(60),
                justify_content: JustifyContent::Center,
                column_gap: px(6),
                ..default()
            },
            ChildOf(root),
        ))
        .id();
    for i in 0..SLOTS {
        let slot = state.hotbar.slots.get(i).and_then(Option::as_ref);
        let label = slot.map_or(String::new(), |s| s.label());
        let thumb = slot.and_then(|s| match &s.tool {
            PlaceTool::Prop(id) => Some(format!("props/_thumbs/{id}.png")),
            _ => None,
        });
        let on = i == state.hotbar.active && state.placement.is_some();
        tile(commands, fonts, server, bar, &label, thumb.as_deref(), UiAction::Slot(i), on, 72., Some(i + 1));
    }
}

fn inspector(commands: &mut Commands, fonts: &UiFonts, parent: Entity, state: &EditorState) {
    text(commands, fonts, parent, "SELECTED OBJECT", 21., kit::TEAL);
    let selected = state.selected.as_deref().and_then(|id| state.document()?.item(id));
    let Some(item) = selected else {
        text(commands, fonts, parent, "Choose SELECT, then click an object in the world.", 15., kit::TEXT_MID);
        return;
    };
    let locked = item.locked();
    let pos = item.position();
    text(commands, fonts, parent, item.id(), 16., kit::TEXT_HI);
    if !state.extra.is_empty() {
        text(
            commands,
            fonts,
            parent,
            format!("+ {} more selected (Ctrl+click) · the handles move them all", state.extra.len()),
            13.,
            kit::TEAL,
        );
    }
    let line = row(commands, parent);
    button(commands, fonts, line, "COPY · CTRL+C", UiAction::Copy, BtnKind::Normal, true);
    button(commands, fonts, line, "PASTE · CTRL+V", UiAction::Paste, BtnKind::Normal, true);
    let (details, yaw, scale, dimensions, can_scale, can_loot) = match &item {
        EditableItem::Kit(p) => {
            (format!("KIT PIECE / {}
MODE {}", p.kit, p.mode), Some(p.yaw_deg), None, p.dimensions_m, true, false)
        }
        EditableItem::Prop(p) => (
            format!("PROP / {}\nMODE {}  /  LOOT {}", p.prop_id, p.mode, if p.lootable { "ON" } else { "OFF" }),
            Some(p.yaw_deg),
            Some(p.scale),
            None,
            true,
            true,
        ),
        EditableItem::Foliage(p) => (
            format!("FOLIAGE / {}\n{} / density {:.2}\nMODE {}", p.kind.as_str(), p.tint, p.density, p.mode),
            Some(p.yaw_deg),
            None,
            Some(p.dimensions_m),
            true,
            false,
        ),
        EditableItem::Clip(p) => (
            format!("PLAYER CLIP / {}\nPHYS {} / MODE {}", p.kind, p.phys, p.mode),
            None,
            None,
            Some(std::array::from_fn(|i| p.max[i] - p.min[i])),
            true,
            false,
        ),
        EditableItem::Spawn(p) => (
            format!("SPAWN / {}\nMODE {}", p.team.as_deref().unwrap_or("FFA"), p.mode),
            Some(p.yaw_deg),
            None,
            None,
            false,
            false,
        ),
        EditableItem::Extract(p) => (
            format!("EXTRACT / {}\n{} / radius {:.2} m\nMODE {}", p.name, p.shape, p.radius_m, p.mode),
            Some(p.yaw_deg),
            None,
            p.size_m,
            true,
            false,
        ),
        EditableItem::Decal(p) => (
            format!(
                "DECAL / {}\nSIZE {:.2} x {:.2} m / OPACITY {:.0}%\nMODE {}",
                p.decal_id,
                p.size_m[0],
                p.size_m[1],
                p.opacity * 100.,
                p.mode
            ),
            Some(p.yaw_deg),
            None,
            Some([p.size_m[0], p.size_m[1], p.opacity]),
            true,
            false,
        ),
        EditableItem::Loot(p) => (
            format!(
                "LOOT / {}\nCHANCE {:.0}% / MAX {}\nMODE {}",
                p.loot_table,
                p.spawn_chance * 100.,
                p.max_count,
                p.mode
            ),
            None,
            None,
            None,
            false,
            false,
        ),
        EditableItem::Blockout(p) => (
            format!(
                "BLOCKOUT / {}\nPAINT {} / {}{}\nMODE {}",
                p.shape.as_str().to_uppercase(),
                p.paint,
                if p.collides { "SOLID" } else { "PICTURE ONLY" },
                match (p.steps, p.sides) {
                    (Some(n), _) => format!(" / {n} STEPS"),
                    (_, Some(n)) => format!(" / {n} SIDES"),
                    _ => String::new(),
                },
                p.mode
            ),
            Some(p.yaw_deg),
            None,
            Some(p.dimensions_m),
            true,
            false,
        ),
    };
    text(commands, fonts, parent, details, 14., kit::TEXT_MID);
    if let EditableItem::Blockout(b) = &item {
        let line = row(commands, parent);
        button(commands, fonts, line, "PAINT ◀", UiAction::Paint(-1), BtnKind::Normal, !locked);
        button(commands, fonts, line, "PAINT ▶ · P", UiAction::Paint(1), BtnKind::Normal, !locked);
        let solid = if b.collides { "SOLID ON" } else { "SOLID OFF" };
        button(commands, fonts, line, solid, UiAction::Collides, BtnKind::Normal, !locked);
        if b.steps.is_some() || b.shape == vetf_sim::build_mode::BlockoutShape::Cylinder {
            let line = row(commands, parent);
            let what = if b.steps.is_some() { "STEPS" } else { "SIDES" };
            text(commands, fonts, line, what, 15., kit::TEXT);
            button(commands, fonts, line, "−", UiAction::Count(-1), BtnKind::Normal, !locked);
            button(commands, fonts, line, "+", UiAction::Count(1), BtnKind::Normal, !locked);
        }
    }
    text(
        commands,
        fonts,
        parent,
        format!("{}  /  design metres", if locked { "LOCKED" } else { "EDITABLE" }),
        13.,
        if locked { kit::CORAL } else { kit::TEXT_LOW },
    );
    text(commands, fonts, parent, "POSITION", 14., kit::TEXT_HI);
    let step = state.options.position_snap_m;
    for axis in 0..3 {
        let line = row(commands, parent);
        let field = [Field::X, Field::Y, Field::Z][axis];
        let label = value_label(state, field, format!("{}  {:.2}", ["X", "Y", "Z"][axis], pos[axis]));
        button(commands, fonts, line, &label, UiAction::Type(field), BtnKind::Normal, !locked);
        button(commands, fonts, line, "−", UiAction::Move(axis, -step), BtnKind::Normal, !locked);
        button(commands, fonts, line, "+", UiAction::Move(axis, step), BtnKind::Normal, !locked);
    }
    if let Some(yaw) = yaw {
        let line = row(commands, parent);
        let label = value_label(state, Field::Yaw, format!("YAW {:.1}°", yaw));
        button(commands, fonts, line, &label, UiAction::Type(Field::Yaw), BtnKind::Normal, !locked);
        button(commands, fonts, line, "−", UiAction::Rotate(-state.options.yaw_snap_deg), BtnKind::Normal, !locked);
        button(commands, fonts, line, "+", UiAction::Rotate(state.options.yaw_snap_deg), BtnKind::Normal, !locked);
    }
    if can_scale {
        let line = row(commands, parent);
        match scale {
            Some(v) => {
                let label = value_label(state, Field::Scale, format!("SCALE {v:.2}"));
                button(commands, fonts, line, &label, UiAction::Type(Field::Scale), BtnKind::Normal, !locked);
            }
            None => text(commands, fonts, line, "SCALE", 15., kit::TEXT),
        }
        button(commands, fonts, line, "−", UiAction::Scale(false), BtnKind::Normal, !locked);
        button(commands, fonts, line, "+", UiAction::Scale(true), BtnKind::Normal, !locked);
    }
    if let Some(size) = dimensions {
        text(commands, fonts, parent, "DIMENSIONS / METRES", 14., kit::TEXT_HI);
        for axis in 0..3 {
            let line = row(commands, parent);
            text(commands, fonts, line, format!("{}  {:.2}", ["X", "Y", "Z"][axis], size[axis]), 15., kit::TEXT);
            button(commands, fonts, line, "−", UiAction::Resize(axis, -step), BtnKind::Normal, !locked);
            button(commands, fonts, line, "+", UiAction::Resize(axis, step), BtnKind::Normal, !locked);
        }
    }
    let line = row(commands, parent);
    button(commands, fonts, line, "DROP TO GROUND · END", UiAction::Drop, BtnKind::Normal, !locked);
    button(commands, fonts, line, if locked { "UNLOCK" } else { "LOCK" }, UiAction::Lock, BtnKind::Normal, true);
    let line = row(commands, parent);
    button(commands, fonts, line, "DUPLICATE", UiAction::Duplicate, BtnKind::Normal, !locked);
    button(commands, fonts, line, "DELETE", UiAction::Delete, BtnKind::Danger, !locked);
    if can_loot {
        button(commands, fonts, parent, "TOGGLE LOOTABLE", UiAction::Loot, BtnKind::Normal, !locked);
    }
}

/// The PROPOSALS panel (DIRECTION_LOG 55): an agent's proposal against the layer, change by change (added green,
/// changed yellow, removed red, like their ghosts in the scene), each with ACCEPT / REJECT (`buttons`: off over a
/// capture picture), and ACCEPT ALL / REJECT ALL.
pub(crate) fn proposals_panel(
    commands: &mut Commands,
    fonts: &UiFonts,
    parent: Entity,
    file: &str,
    changes: &[ProposalChange],
    buttons: bool,
) {
    const ROWS: usize = 12;
    text(commands, fonts, parent, "PROPOSALS", 21., kit::TEAL);
    text(commands, fonts, parent, file, 12., kit::TEXT_LOW);
    let pending: Vec<&ProposalChange> = changes.iter().filter(|c| c.resolution.is_none()).collect();
    let count = |k: ProposalKind| pending.iter().filter(|c| c.kind == k).count();
    text(
        commands,
        fonts,
        parent,
        format!(
            "{} PENDING · {} ADDED · {} CHANGED · {} REMOVED",
            pending.len(),
            count(ProposalKind::Added),
            count(ProposalKind::Changed),
            count(ProposalKind::Removed)
        ),
        14.,
        kit::TEXT_HI,
    );
    if buttons {
        let line = row(commands, parent);
        let any = !pending.is_empty();
        button(commands, fonts, line, "ACCEPT ALL", UiAction::Accept(None), BtnKind::Primary, any);
        button(commands, fonts, line, "REJECT ALL", UiAction::Reject(None), BtnKind::Danger, any);
        button(commands, fonts, line, "RELOAD", UiAction::ReloadProposal, BtnKind::Normal, true);
    }
    let colour = |k: &ProposalKind| match k {
        ProposalKind::Added => Color::srgb(0.35, 0.9, 0.45),
        ProposalKind::Changed => Color::srgb(1.0, 0.85, 0.25),
        ProposalKind::Removed => Color::srgb(1.0, 0.4, 0.35),
    };
    for c in pending.iter().take(ROWS) {
        let item = c.proposed.as_ref().or(c.current.as_ref());
        let what = item.map_or(String::new(), describe);
        let kind = match c.kind {
            ProposalKind::Added => "ADDED",
            ProposalKind::Changed => "CHANGED",
            ProposalKind::Removed => "REMOVED",
        };
        text(commands, fonts, parent, format!("{kind} · {} · {what}", c.id), 13., colour(&c.kind));
        if buttons {
            let line = row(commands, parent);
            button(commands, fonts, line, "ACCEPT", UiAction::Accept(Some(c.id.clone())), BtnKind::Normal, true);
            button(commands, fonts, line, "REJECT", UiAction::Reject(Some(c.id.clone())), BtnKind::Normal, true);
            button(commands, fonts, line, "GO TO", UiAction::Goto(c.id.clone()), BtnKind::Normal, true);
        }
    }
    if pending.len() > ROWS {
        let more = format!("+ {} more (ACCEPT ALL / REJECT ALL)", pending.len() - ROWS);
        text(commands, fonts, parent, more, 13., kit::TEXT_MID);
    }
    let rejected = changes.len() - pending.len();
    if rejected > 0 {
        text(commands, fonts, parent, format!("{rejected} rejected earlier (kept out)"), 12., kit::TEXT_LOW);
    }
    if buttons && !pending.is_empty() {
        text(commands, fonts, parent, "Accepted changes go into the layer; Ctrl+S saves it", 12., kit::TEXT_LOW);
    }
}

/// One line about an item for the PROPOSALS panel.
fn describe(item: &EditableItem) -> String {
    let p = item.position();
    let at = format!("at {:.1}, {:.1}, {:.1}", p[0], p[1], p[2]);
    match item {
        EditableItem::Blockout(b) => format!(
            "{} {:.1}x{:.1}x{:.1} m {} {at}",
            b.shape.as_str(),
            b.dimensions_m[0],
            b.dimensions_m[1],
            b.dimensions_m[2],
            b.paint
        ),
        EditableItem::Prop(r) => format!("prop {} {at}", r.prop_id),
        EditableItem::Foliage(f) => format!("{} {at}", f.kind.as_str()),
        EditableItem::Clip(_) => format!("player clip {at}"),
        EditableItem::Spawn(m) => format!("spawn {} {at}", m.team.as_deref().unwrap_or("FFA")),
        EditableItem::Extract(e) => format!("extract {} {at}", e.name),
        EditableItem::Loot(l) => format!("loot {} {at}", l.loot_table),
        EditableItem::Decal(d) => format!("decal {} {at}", d.decal_id),
        EditableItem::Kit(k) => format!("kit piece {} {at}", k.kit),
    }
}

fn refresh(
    mut commands: Commands,
    active: Option<Res<EditorActive>>,
    state: Option<Res<EditorState>>,
    fonts: Option<Res<UiFonts>>,
    server: Res<AssetServer>,
    mut roots: Query<(Entity, &mut Node), With<EditorUiRoot>>,
    mut revision: Local<Option<u64>>,
) {
    let hidden = state.as_ref().is_some_and(|s| s.hide_ui);
    let enabled = active.is_some_and(|a| a.0) && !hidden;
    if !enabled {
        for (_, mut node) in &mut roots {
            node.display = Display::None;
        }
        return;
    }
    for (_, mut node) in &mut roots {
        node.display = Display::Flex;
    }
    let (Some(state), Some(fonts)) = (state, fonts) else { return };
    if *revision == Some(state.ui_revision) && !roots.is_empty() {
        return;
    }
    for (entity, _) in &roots {
        commands.entity(entity).despawn();
    }
    *revision = Some(state.ui_revision);
    let root = commands
        .spawn((
            EditorUiRoot,
            Node { width: percent(100), height: percent(100), position_type: PositionType::Absolute, ..default() },
            GlobalZIndex(50),
            DespawnOnExit(crate::AppState::InGame),
        ))
        .id();
    let toolbar = panel(
        &mut commands,
        root,
        Node {
            height: px(62),
            padding: UiRect::horizontal(px(14)),
            flex_direction: FlexDirection::Row,
            align_items: AlignItems::Center,
            column_gap: px(8),
            ..kit::abs(Some(12.), Some(12.), Some(12.), None)
        },
    );
    let map = state.document().map_or("LOADING", |d| d.map_id.as_str());
    text(
        &mut commands,
        &fonts,
        toolbar,
        format!("BUILDER / {map} {}", if state.dirty { "• UNSAVED" } else { "• SAVED" }),
        19.,
        kit::TEAL,
    );
    let have = state.document().is_some();
    for (label, choice, kind) in [
        ("SAVE", UiAction::Save, BtnKind::Primary),
        ("RELOAD", UiAction::Reload, BtnKind::Normal),
        ("UNDO", UiAction::Undo, BtnKind::Normal),
        ("REDO", UiAction::Redo, BtnKind::Normal),
        ("PLAY / F8", UiAction::Play, BtnKind::Normal),
        ("BROWSE / TAB", UiAction::Browser, BtnKind::Normal),
        ("NOTE TO CLAUDE / F9", UiAction::Note, BtnKind::Normal),
    ] {
        let enabled = have || matches!(choice, UiAction::Play);
        button(&mut commands, &fonts, toolbar, label, choice, kind, enabled);
    }
    // The builder's tabs (F6): BUILD, LOOT (the loot builder), PROPOSALS.
    let tabs = panel(
        &mut commands,
        root,
        Node {
            height: px(44),
            padding: UiRect::horizontal(px(10)),
            flex_direction: FlexDirection::Row,
            align_items: AlignItems::Center,
            column_gap: px(6),
            ..kit::abs(Some(12.), None, Some(80.), None)
        },
    );
    for t in BuilderTab::ALL {
        let kind = if state.tab == t { BtnKind::Primary } else { BtnKind::Normal };
        let label = if t == BuilderTab::Proposals {
            let n = state.proposal_changes().iter().filter(|c| c.resolution.is_none()).count();
            format!("{} {n}", t.label())
        } else {
            t.label().to_string()
        };
        button(&mut commands, &fonts, tabs, &label, UiAction::BuilderTab(t), kind, true);
    }
    text(&mut commands, &fonts, tabs, "F6", 13., kit::TEXT_LOW);
    hotbar_bar(&mut commands, &fonts, &server, root, &state);
    notes_panel(&mut commands, &fonts, root, &state);
    pins_panel(&mut commands, &fonts, root, &state);
    if let Some(text) = &state.note {
        note_box(&mut commands, &fonts, root, text);
    }
    if state.hotbar.browser_open {
        browser(&mut commands, &fonts, &server, root, &state);
    }
    let right = panel(
        &mut commands,
        root,
        Node {
            width: px(354),
            flex_direction: FlexDirection::Column,
            ..kit::abs(None, Some(12.), Some(86.), Some(64.))
        },
    );
    if state.tab == BuilderTab::Proposals {
        proposals_panel(&mut commands, &fonts, right, &state.proposal_file(), &state.proposal_changes(), true);
    } else {
        inspector(&mut commands, &fonts, right, &state);
    }
    let footer = panel(
        &mut commands,
        root,
        Node {
            height: px(40),
            flex_direction: FlexDirection::Row,
            align_items: AlignItems::Center,
            column_gap: px(10),
            padding: UiRect::horizontal(px(12)),
            ..kit::abs(Some(12.), Some(12.), None, Some(12.))
        },
    );
    button(
        &mut commands,
        &fonts,
        footer,
        if state.snap { "SNAP ON" } else { "SNAP OFF" },
        UiAction::Snap,
        BtnKind::Normal,
        true,
    );
    button(
        &mut commands,
        &fonts,
        footer,
        &format!("GRID {:.2} m", state.options.position_snap_m),
        UiAction::Grid,
        BtnKind::Normal,
        true,
    );
    button(
        &mut commands,
        &fonts,
        footer,
        &format!("ANGLE {:.0}°", state.options.yaw_snap_deg),
        UiAction::Angle,
        BtnKind::Normal,
        true,
    );
    for g in [GizmoMode::Move, GizmoMode::Rotate, GizmoMode::Scale] {
        let kind = if state.gizmo == g { BtnKind::Primary } else { BtnKind::Normal };
        button(&mut commands, &fonts, footer, g.label(), UiAction::Gizmo(g), kind, true);
    }
    button(
        &mut commands,
        &fonts,
        footer,
        if state.gizmo_local { "LOCAL · L" } else { "WORLD · L" },
        UiAction::Local,
        BtnKind::Normal,
        true,
    );
    if state.float_mode {
        text(&mut commands, &fonts, footer, format!("FLOAT +{:.2} m · F", state.float_offset_m), 13., kit::TEAL);
    }
    text(&mut commands, &fonts, footer, &state.status, 13., kit::TEXT_MID);
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn editor_ui_buttons_send_actions_only_when_active_and_only_on_press() {
        let mut app = App::new();
        app.add_message::<EditorAction>().insert_resource(EditorActive(false)).add_systems(Update, dispatch);
        let button = app.world_mut().spawn((EditorButton(UiAction::Save), Interaction::Pressed)).id();
        app.update();
        assert!(app.world().resource::<Messages<EditorAction>>().is_empty());
        app.world_mut().resource_mut::<EditorActive>().0 = true;
        *app.world_mut().get_mut::<Interaction>(button).unwrap() = Interaction::Hovered;
        app.update();
        *app.world_mut().get_mut::<Interaction>(button).unwrap() = Interaction::Pressed;
        app.update();
        let sent: Vec<_> = app.world_mut().resource_mut::<Messages<EditorAction>>().drain().collect();
        assert_eq!(sent.len(), 1);
        assert!(matches!(sent[0], EditorAction::Save));
        app.update();
        assert!(app.world().resource::<Messages<EditorAction>>().is_empty());
    }
}
