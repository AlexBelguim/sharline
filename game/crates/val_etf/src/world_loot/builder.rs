//! The LOOT BUILDER (DIRECTION_LOG 53; design/systems/LOOT_SPAWNS.md): the host places a code-built map's loot spawn
//! points in the running game and saves them to `maps/<map id>/loot.ron` ([`super::spawn_file`]).
//!
//! - **Open** with F8 on a map without the props editor (Harbour Yard, the new maps), or LOOT BUILDER in the host's
//!   ESC menu. It is the builder's LOOT tab (DIRECTION_LOG 55): F6 goes on to the BUILD and PROPOSALS tabs
//!   (`build_editor::switch_tabs`). The host only (it writes the game's files); the match stands still while it is open, as in the props
//!   editor ([`crate::build_editor::EditorActive`]).
//! - **Fly**: hold the right button to look, WASD, Space up, C down, Shift fast.
//! - **Points**: a marker each (orange: a container, cyan: loose loot, white: selected), with a see-through ghost of
//!   the container its heaviest choice would put there, turned to its yaw. Left click selects the one under the
//!   cursor. P places the brush's point at the cursor (`[` / `]` pick the brush), G moves the selected one there, R and
//!   Shift+R turn it, the arrows and PgUp / PgDn nudge it, Delete removes it, X snaps on and off
//!   (`build_mode.ron`: 0.25 m, 15°).
//! - **Chances**: the panel lists the selected point's rows (spawn chance, compartments' empty chance, the loose
//!   count, its group and the group's min / max, each choice's weight): J / K pick a row, - / = change it, N adds the
//!   next container to its choices, T moves it to the next group, Shift+T makes a new group for it.
//! - **Undo, redo, save**: Ctrl+Z / Ctrl+Y (every change is a [`EditSession`] step), Ctrl+S saves atomically (a backup
//!   of the old file beside it). The next match lays the saved points.
//!
//! The editing itself is plain functions over [`LootSpot`] (tested below); the Bevy systems only read the keys and
//! draw.

use super::cabinet;
use crate::AppState;
use crate::build_editor::{EditorActive, EditorLook};
use crate::config::CurrentLevel;
use crate::harbour::containers::{self, State};
use crate::harbour::mesh::ArtMesh;
use crate::net::{Role, Session};
use crate::render::ViewCamera;
use bevy::asset::RenderAssetUsages;
use bevy::input::mouse::AccumulatedMouseMotion;
use bevy::mesh::{Indices, PrimitiveTopology};
use bevy::prelude::*;
use bevy::window::PrimaryWindow;
use std::collections::HashMap;
use std::path::PathBuf;
use vetf_sim::build_mode::collision::{design_to_bevy, design_to_bevy_matrix};
use vetf_sim::build_mode::{
    EditCommand, EditSession, EditableItem, EditorOptions, LootGroup, LootSpot, Placements, save_atomic, sha256,
};

pub struct LootBuilderPlugin;

impl Plugin for LootBuilderPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<LootBuilder>()
            .add_systems(
                Update,
                (toggle, fly, builder_keys, draw_points, panel)
                    .chain()
                    .after(crate::screens::EscSystems::Read)
                    .before(crate::screens::EscSystems::Back)
                    .run_if(in_state(AppState::InGame)),
            )
            .add_systems(OnExit(AppState::InGame), forget);
    }
}

/// Run condition for the props editor's systems: not while the loot builder has the editor's mode.
pub fn props_editor(b: Option<Res<LootBuilder>>) -> bool {
    !b.is_some_and(|b| b.active)
}

// ---------------------------------------------------------------------------------------------- the editing

/// What P places.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Brush {
    pub name: &'static str,
    /// A loose box type (`shelf`, `desk`, ...), or "" with `choices`.
    pub table: &'static str,
    pub choices: &'static [(&'static str, f64)],
    /// Loose loot: how many items and how far they spread.
    pub count: Option<(u32, u32)>,
    pub spread_m: Option<f64>,
}

const fn pick(name: &'static str, choices: &'static [(&'static str, f64)]) -> Brush {
    Brush { name, table: "", choices, count: None, spread_m: None }
}

const fn loose(name: &'static str, table: &'static str, count: (u32, u32), spread: f64) -> Brush {
    Brush { name, table, choices: &[], count: Some(count), spread_m: Some(spread) }
}

/// The brushes, `[` / `]` step through them.
pub const BRUSHES: &[Brush] = &[
    pick("SUPPLIES", &[("supply_crate", 3.0), ("ammo_box", 2.0), ("med_case", 1.0)]),
    pick("OFFICE", &[("filing_cabinet", 3.0), ("locker", 2.0), ("none", 1.0)]),
    pick("WORKSHOP", &[("gang_box", 3.0), ("ewaste_cage", 1.0), ("supply_crate", 2.0)]),
    pick("BAG", &[("duffel", 2.0), ("backpack", 2.0), ("none", 2.0)]),
    pick("WEAPONS", &[("weapon_case", 3.0), ("ammo_box", 2.0)]),
    pick("HIGH TIER", &[("drop_cache", 1.0), ("secure_safe", 2.0), ("frame_canister", 1.0)]),
    pick("PORT", &[("reefer_locker", 4.0), ("stores_drum", 2.0), ("customs_crate", 1.0), ("none", 1.0)]),
    loose("SHELF", "shelf", (1, 2), 0.2),
    loose("DESK", "desk", (1, 2), 0.2),
    loose("FLOOR", "ground", (1, 3), 0.5),
];

/// A new point of brush `b` at `at` (design metres), its front to `yaw_deg`.
pub fn new_spot(b: &Brush, id: &str, at: [f64; 3], yaw_deg: f64) -> LootSpot {
    LootSpot {
        yaw_deg: b.count.is_none().then_some(yaw_deg),
        choices: b.choices.iter().map(|(k, w)| (k.to_string(), *w)).collect(),
        count: b.count,
        spread_m: b.spread_m,
        ..LootSpot::new(id, at, b.table)
    }
}

/// A free id for a new point ("<map>_loot_<n>").
pub fn fresh_id(doc: &Placements, map: &str) -> String {
    (1..).map(|n| format!("{map}_loot_{n}")).find(|id| doc.item(id).is_none()).unwrap_or_default()
}

/// `at` on the snap grid (x and y; the height stays where it was found).
pub fn snap_point(at: [f64; 3], step: f64, on: bool) -> [f64; 3] {
    if !on || step <= 0.0 {
        return at;
    }
    [(at[0] / step).round() * step, (at[1] / step).round() * step, at[2]]
}

/// `deg` turned by `by` (snapped to `step` when on), in 0..360.
pub fn turn(deg: f64, by: f64, step: f64, on: bool) -> f64 {
    let d = deg + by;
    let d = if on && step > 0.0 { (d / step).round() * step } else { d };
    d.rem_euclid(360.0)
}

/// One row of the chances panel.
#[derive(Debug, Clone, PartialEq)]
pub enum Row {
    Chance,
    Empty,
    CountMin,
    CountMax,
    Group,
    GroupMin,
    GroupMax,
    Choice(String),
}

/// The rows the panel shows for `s` in `doc`.
pub fn rows(s: &LootSpot) -> Vec<Row> {
    let mut v = vec![Row::Chance];
    if s.count.is_some() {
        v.extend([Row::CountMin, Row::CountMax]);
    } else {
        v.push(Row::Empty);
    }
    v.push(Row::Group);
    if s.group.is_some() {
        v.extend([Row::GroupMin, Row::GroupMax]);
    }
    v.extend(s.choices.keys().cloned().map(Row::Choice));
    v
}

/// What a change does to the document.
#[derive(Debug, Clone, PartialEq)]
pub enum Change {
    Spot(LootSpot),
    Group(LootGroup),
}

/// Row `row` of `s` changed one step (`up` or down): chances by 0.05, counts and weights by 1 (a weight taken below
/// 0 drops the choice), the group to the next of `groups` (or none). `empty_default` is the compartments' empty
/// chance a point without its own has.
pub fn adjust(s: &LootSpot, groups: &[LootGroup], row: &Row, up: bool, empty_default: f64) -> Option<Change> {
    let step = |v: f64, by: f64| ((v + if up { by } else { -by }) * 100.0).round() / 100.0;
    let mut s = s.clone();
    match row {
        Row::Chance => s.spawn_chance = step(s.spawn_chance, 0.05).clamp(0.0, 1.0),
        Row::Empty => {
            s.part_empty_chance = Some(step(s.part_empty_chance.unwrap_or(empty_default), 0.05).clamp(0.0, 1.0))
        }
        Row::CountMin | Row::CountMax => {
            let (mut lo, mut hi) = s.count.unwrap_or((1, 2));
            let by = |v: u32| if up { v.saturating_add(1) } else { v.saturating_sub(1) };
            if *row == Row::CountMin {
                lo = by(lo).min(hi);
            } else {
                hi = by(hi).clamp(lo.max(1), 12);
            }
            s.count = Some((lo, hi));
        }
        Row::Group => {
            let at = s.group.as_ref().and_then(|g| groups.iter().position(|x| &x.id == g));
            let n = groups.len() as i64 + 1;
            let i = at.map_or(0, |i| i as i64 + 1) + if up { 1 } else { -1 };
            let i = i.rem_euclid(n);
            s.group = (i > 0).then(|| groups[i as usize - 1].id.clone());
        }
        Row::GroupMin | Row::GroupMax => {
            let mut g = groups.iter().find(|g| Some(&g.id) == s.group.as_ref())?.clone();
            let by = |v: u32| if up { v.saturating_add(1) } else { v.saturating_sub(1) };
            if *row == Row::GroupMin {
                g.min = by(g.min).min(g.max);
            } else {
                g.max = by(g.max).max(g.min).max(1);
            }
            return Some(Change::Group(g));
        }
        Row::Choice(k) => {
            let w = s.choices.get(k).copied().unwrap_or(0.0);
            if !up && w <= 0.0 {
                s.choices.remove(k);
            } else {
                s.choices.insert(k.clone(), step(w, 1.0).max(0.0));
            }
        }
    }
    Some(Change::Spot(s))
}

/// The next container id `s`'s choices lack (in the catalogue's order), to add with weight 1.
pub fn next_choice(s: &LootSpot) -> Option<&'static str> {
    containers::CONTAINERS.iter().map(|c| c.id).find(|id| !s.choices.contains_key(*id))
}

/// What a point would put there at most: its heaviest choice (or its table).
pub fn heaviest(s: &LootSpot) -> Option<&str> {
    s.choices
        .iter()
        .filter(|(k, _)| k.as_str() != vetf_sim::loot::spawns::NONE)
        .max_by(|a, b| a.1.total_cmp(b.1))
        .map(|(k, _)| k.as_str())
        .or((!s.loot_table.is_empty()).then_some(s.loot_table.as_str()))
}

/// The panel's line for a row.
fn row_text(s: &LootSpot, groups: &[LootGroup], row: &Row, empty_default: f64) -> String {
    let group = || groups.iter().find(|g| Some(&g.id) == s.group.as_ref());
    match row {
        Row::Chance => format!("spawn chance      {:.2}", s.spawn_chance),
        Row::Empty => match s.part_empty_chance {
            Some(e) => format!("part empty        {e:.2}"),
            None => format!("part empty        {empty_default:.2} (default)"),
        },
        Row::CountMin => format!("count min         {}", s.count.map_or(1, |c| c.0)),
        Row::CountMax => format!("count max         {}", s.count.map_or(2, |c| c.1)),
        Row::Group => format!("group             {}", s.group.as_deref().unwrap_or("none")),
        Row::GroupMin => format!("  group min       {}", group().map_or(0, |g| g.min)),
        Row::GroupMax => format!("  group max       {}", group().map_or(0, |g| g.max)),
        Row::Choice(k) => format!("{k:<18}{}", s.choices.get(k).copied().unwrap_or(0.0)),
    }
}

// ---------------------------------------------------------------------------------------------- the state

/// The loot builder's state.
#[derive(Resource, Default)]
pub struct LootBuilder {
    pub active: bool,
    /// The ESC menu's LOOT BUILDER (or the builder's LOOT tab) asks for it.
    pub request: bool,
    /// The builder's tabs ask it to close (another tab opens: `build_editor::switch_tabs`).
    pub leave: bool,
    session: Option<EditSession>,
    map: String,
    path: PathBuf,
    saved_hash: Option<String>,
    options: EditorOptions,
    fly: Transform,
    yaw: f32,
    pitch: f32,
    selected: Option<String>,
    row: usize,
    brush: usize,
    snap: bool,
    dirty: bool,
    status: String,
    /// Bumped on every change: the markers and the panel follow it.
    rev: u64,
    drawn_rev: Option<u64>,
    panel_rev: Option<u64>,
    markers: Vec<Entity>,
    panel: Option<Entity>,
    ghosts: HashMap<&'static str, Vec<Handle<Mesh>>>,
    mats: Option<[Handle<StandardMaterial>; 4]>,
    /// Where the cursor's ray meets the world (design metres).
    cursor: Option<[f64; 3]>,
}

impl LootBuilder {
    fn doc(&self) -> Option<&Placements> {
        self.session.as_ref().map(EditSession::document)
    }

    fn spot(&self, id: &str) -> Option<LootSpot> {
        self.doc()?.loot_spots.iter().find(|s| s.id == id).cloned()
    }

    fn apply(&mut self, commands: &[EditCommand]) {
        let Some(s) = self.session.as_mut() else { return };
        match s.transaction(commands) {
            Ok(()) => {
                self.dirty = true;
                self.rev += 1;
            }
            Err(e) => self.status = e.to_string(),
        }
    }

    fn save(&mut self) {
        let Some(doc) = self.doc().cloned() else { return };
        match save_atomic(&self.path, &doc, &self.options, self.saved_hash.as_deref()) {
            Ok(r) => {
                self.saved_hash = Some(r.content_sha256);
                self.dirty = false;
                self.status = format!(
                    "Saved {} points to maps/{}/loot.ron (the next match lays them)",
                    doc.loot_spots.len(),
                    self.map
                );
            }
            Err(e) => self.status = format!("Not saved: {e}"),
        }
        self.rev += 1;
    }
}

fn forget(mut b: ResMut<LootBuilder>, mut active: ResMut<EditorActive>) {
    if b.active {
        active.0 = false;
    }
    *b = LootBuilder::default();
}

// ---------------------------------------------------------------------------------------------- the systems

#[allow(clippy::too_many_arguments)]
fn toggle(
    keys: Res<ButtonInput<KeyCode>>,
    net: Res<Session>,
    level: Option<Res<CurrentLevel>>,
    preview: Option<Res<crate::showhome_v3::CurrentV3Preview>>,
    cams: Query<&Transform, With<ViewCamera>>,
    mut esc: ResMut<crate::screens::EscPress>,
    mut b: ResMut<LootBuilder>,
    mut editor: ResMut<EditorActive>,
    mut look: ResMut<EditorLook>,
    mut control: ResMut<crate::client::LocalControl>,
    mut commands: Commands,
) {
    let f8 = keys.just_pressed(KeyCode::F8);
    if b.active {
        if f8 || std::mem::take(&mut b.leave) || esc.take() {
            b.active = false;
            editor.0 = false;
            look.0 = false;
            control.mouse_block = true;
            for e in b.markers.drain(..) {
                commands.entity(e).try_despawn();
            }
            if let Some(p) = b.panel.take() {
                commands.entity(p).try_despawn();
            }
            b.drawn_rev = None;
            b.panel_rev = None;
        }
        return;
    }
    let asked = std::mem::take(&mut b.request);
    // F8 on a map with the props editor is that editor's (`build_editor`).
    if !(asked || (f8 && preview.is_none())) || editor.0 {
        return;
    }
    let Some(level) = level else { return };
    if net.role != Role::Host {
        return;
    }
    if b.session.is_none() || b.map != level.name {
        let map = level.name.clone();
        let path = super::spawn_file::path(&map);
        let (doc, hash) = match std::fs::read(&path) {
            Ok(bytes) => match std::str::from_utf8(&bytes)
                .map_err(|e| e.to_string())
                .and_then(|t| Placements::from_ron(t).map_err(|e| e.to_string()))
            {
                Ok(d) => (d, Some(sha256(&bytes))),
                Err(e) => {
                    b.status = format!("{} does not load: {e}", path.display());
                    warn!("loot builder: {}", b.status);
                    return;
                }
            },
            Err(_) => (Placements::empty(map.clone()), None),
        };
        let Ok(session) = EditSession::new(doc) else { return };
        b.session = Some(session);
        b.saved_hash = hash;
        b.map = map;
        b.path = path;
        b.options = EditorOptions::load(&crate::config::assets_root().join("data/build_mode.ron")).unwrap_or_default();
        b.snap = true;
        b.dirty = false;
        b.selected = None;
    }
    if let Some(cam) = cams.iter().next() {
        b.fly = *cam;
        let (yaw, pitch, _) = cam.rotation.to_euler(EulerRot::YXZ);
        (b.yaw, b.pitch) = (yaw, pitch);
    }
    b.active = true;
    b.rev += 1;
    b.status = "LOOT BUILDER: RMB + WASD fly · LMB select · P place · Ctrl+S save · F6 BUILD / PROPOSALS · F8 / Esc close"
        .into();
    editor.0 = true;
    control.mouse_block = true;
}

/// The free camera: the right button looks, WASD / Space / C fly, Shift is fast.
fn fly(
    mut b: ResMut<LootBuilder>,
    mut look: ResMut<EditorLook>,
    keys: Res<ButtonInput<KeyCode>>,
    mouse: Res<ButtonInput<MouseButton>>,
    motion: Res<AccumulatedMouseMotion>,
    time: Res<Time>,
    mut cam: Query<&mut Transform, With<ViewCamera>>,
) {
    if !b.active {
        return;
    }
    look.0 = mouse.pressed(MouseButton::Right);
    let b = &mut *b;
    if look.0 {
        let sens = b.options.mouse_radians_per_pixel as f32;
        b.yaw -= motion.delta.x * sens;
        b.pitch = (b.pitch - motion.delta.y * sens).clamp(-1.55, 1.55);
        b.fly.rotation = Quat::from_euler(EulerRot::YXZ, b.yaw, b.pitch, 0.0);
        let axis = |p: KeyCode, n: KeyCode| (keys.pressed(p) as i32 - keys.pressed(n) as i32) as f32;
        let mut d =
            b.fly.rotation * Vec3::new(axis(KeyCode::KeyD, KeyCode::KeyA), 0.0, axis(KeyCode::KeyS, KeyCode::KeyW));
        d.y += axis(KeyCode::Space, KeyCode::KeyC);
        let fast = if keys.pressed(KeyCode::ShiftLeft) { b.options.camera_fast_mult as f32 } else { 1.0 };
        b.fly.translation += d.normalize_or_zero() * b.options.camera_speed_mps as f32 * fast * time.delta_secs();
    }
    for mut t in &mut cam {
        *t = b.fly;
    }
}

/// The keys and the mouse (see the module's notes).
#[allow(clippy::too_many_arguments)]
fn builder_keys(
    keys: Res<ButtonInput<KeyCode>>,
    mouse: Res<ButtonInput<MouseButton>>,
    windows: Query<&Window, With<PrimaryWindow>>,
    cams: Query<(&Camera, &GlobalTransform), With<ViewCamera>>,
    level: Option<Res<CurrentLevel>>,
    data: Res<crate::config::Data>,
    mut b: ResMut<LootBuilder>,
) {
    if !b.active || mouse.pressed(MouseButton::Right) {
        return;
    }
    let Some(level) = level else { return };
    let Some(origin) = b.doc().map(|d| d.origin) else { return };
    let to_design = design_to_bevy_matrix(origin).inverse();
    // the cursor's ray
    let ray = windows
        .iter()
        .next()
        .and_then(|w| w.cursor_position())
        .and_then(|c| cams.iter().next().and_then(|(cam, gt)| cam.viewport_to_world(gt, c).ok()));
    let hit = ray.and_then(|r| {
        let (o, d) = (r.origin, *r.direction);
        level.world.raycast(o, d, 400.0).map(|(t, _)| o + d * t)
    });
    let cursor = hit.map(|p| to_design.transform_point3(p.as_dvec3()).to_array());
    if cursor != b.cursor {
        b.cursor = cursor;
    }
    let ctrl = keys.any_pressed([KeyCode::ControlLeft, KeyCode::ControlRight]);
    let shift = keys.any_pressed([KeyCode::ShiftLeft, KeyCode::ShiftRight]);
    let b = &mut *b;
    if ctrl {
        if keys.just_pressed(KeyCode::KeyS) {
            b.save();
        }
        let undo = keys.just_pressed(KeyCode::KeyZ);
        if (undo || keys.just_pressed(KeyCode::KeyY))
            && let Some(s) = b.session.as_mut()
        {
            let done = if undo { s.undo() } else { s.redo() };
            if done {
                b.dirty = true;
                b.rev += 1;
            }
        }
        return;
    }
    // select: the marker nearest the cursor's ray
    if mouse.just_pressed(MouseButton::Left)
        && let (Some(r), Some(doc)) = (ray, b.doc())
    {
        let (o, d) = (r.origin, *r.direction);
        let near = doc
            .loot_spots
            .iter()
            .filter_map(|s| {
                let p = design_to_bevy(s.position, origin);
                let p = Vec3::new(p[0] as f32, p[1] as f32, p[2] as f32) + Vec3::Y * 0.6;
                let t = (p - o).dot(d);
                let off = (p - (o + d * t)).length();
                (t > 0.0 && off < 0.7).then_some((s.id.clone(), t + off * 4.0))
            })
            .min_by(|a, c| a.1.total_cmp(&c.1));
        b.selected = near.map(|n| n.0);
        b.row = 0;
        b.rev += 1;
    }
    if keys.just_pressed(KeyCode::BracketRight) || keys.just_pressed(KeyCode::BracketLeft) {
        let n = BRUSHES.len();
        b.brush = (b.brush + if keys.just_pressed(KeyCode::BracketRight) { 1 } else { n - 1 }) % n;
        b.rev += 1;
    }
    if keys.just_pressed(KeyCode::KeyX) {
        b.snap = !b.snap;
        b.rev += 1;
    }
    let (step_m, step_deg) = (b.options.position_snap_m, b.options.yaw_snap_deg);
    // place
    if keys.just_pressed(KeyCode::KeyP)
        && let (Some(at), Some(doc)) = (b.cursor, b.doc())
    {
        let id = fresh_id(doc, &b.map);
        let spot = new_spot(&BRUSHES[b.brush], &id, snap_point(at, step_m, b.snap), 0.0);
        b.apply(&[EditCommand::Add(EditableItem::Loot(spot))]);
        b.selected = Some(id);
        b.row = 0;
    }
    let Some(id) = b.selected.clone() else { return };
    let Some(spot) = b.spot(&id) else {
        b.selected = None;
        return;
    };
    let mut want: Option<LootSpot> = None;
    if keys.just_pressed(KeyCode::KeyG)
        && let Some(at) = b.cursor
    {
        want = Some(LootSpot { position: snap_point(at, step_m, b.snap), ..spot.clone() });
    }
    if keys.just_pressed(KeyCode::KeyR) {
        let by = if b.snap { step_deg } else { 5.0 } * if shift { -1.0 } else { 1.0 };
        want =
            Some(LootSpot { yaw_deg: Some(turn(spot.yaw_deg.unwrap_or(0.0), by, step_deg, b.snap)), ..spot.clone() });
    }
    let nudge = if shift { 0.5 } else { 0.1 };
    for (k, dx, dy, dz) in [
        (KeyCode::ArrowRight, 1.0, 0.0, 0.0),
        (KeyCode::ArrowLeft, -1.0, 0.0, 0.0),
        (KeyCode::ArrowUp, 0.0, 1.0, 0.0),
        (KeyCode::ArrowDown, 0.0, -1.0, 0.0),
        (KeyCode::PageUp, 0.0, 0.0, 1.0),
        (KeyCode::PageDown, 0.0, 0.0, -1.0),
    ] {
        if keys.just_pressed(k) {
            let p = spot.position;
            want =
                Some(LootSpot { position: [p[0] + dx * nudge, p[1] + dy * nudge, p[2] + dz * nudge], ..spot.clone() });
        }
    }
    if keys.any_just_pressed([KeyCode::Delete, KeyCode::Backspace]) {
        b.apply(&[EditCommand::Delete { id }]);
        b.selected = None;
        return;
    }
    // the chances panel
    let groups = b.doc().map(|d| d.loot_groups.clone()).unwrap_or_default();
    let list = rows(&spot);
    if keys.just_pressed(KeyCode::KeyJ) {
        b.row = (b.row + 1) % list.len();
        b.rev += 1;
    }
    if keys.just_pressed(KeyCode::KeyK) {
        b.row = (b.row + list.len() - 1) % list.len();
        b.rev += 1;
    }
    let empty_default = data.boxes.cabinets.part_empty_chance as f64;
    let up = keys.just_pressed(KeyCode::Equal) || keys.just_pressed(KeyCode::NumpadAdd);
    let down = keys.just_pressed(KeyCode::Minus) || keys.just_pressed(KeyCode::NumpadSubtract);
    let mut group_cmd = None;
    if (up || down)
        && let Some(row) = list.get(b.row.min(list.len() - 1))
    {
        match adjust(&spot, &groups, row, up, empty_default) {
            Some(Change::Spot(s)) => want = Some(s),
            Some(Change::Group(g)) => group_cmd = Some(EditCommand::SetLootGroup(g)),
            None => {}
        }
    }
    if keys.just_pressed(KeyCode::KeyN)
        && let Some(k) = next_choice(&spot)
    {
        let mut s = spot.clone();
        s.choices.insert(k.to_string(), 1.0);
        s.loot_table.clear();
        s.count = None;
        s.spread_m = None;
        s.fixture = None;
        want = Some(s);
    }
    if keys.just_pressed(KeyCode::KeyT) {
        if shift {
            let gid = (1..)
                .map(|n| format!("{}_group_{n}", b.map))
                .find(|g| !groups.iter().any(|x| &x.id == g))
                .unwrap_or_default();
            let s = LootSpot { group: Some(gid.clone()), ..spot.clone() };
            b.apply(&[
                EditCommand::SetLootGroup(LootGroup { id: gid, min: 1, max: 1 }),
                EditCommand::Replace(EditableItem::Loot(s)),
            ]);
            return;
        }
        if let Some(Change::Spot(s)) = adjust(&spot, &groups, &Row::Group, true, empty_default) {
            want = Some(s);
        }
    }
    if let Some(c) = group_cmd {
        b.apply(&[c]);
    }
    if let Some(s) = want.filter(|s| *s != spot) {
        b.apply(&[EditCommand::Replace(EditableItem::Loot(s))]);
    }
}

/// A container's shut look in one mesh (its ghost).
fn ghost_mesh(m: &ArtMesh) -> Mesh {
    let (mut pos, mut nor, mut idx): (Vec<[f32; 3]>, Vec<[f32; 3]>, Vec<u32>) = Default::default();
    for p in m.parts.values() {
        let base = pos.len() as u32;
        pos.extend_from_slice(&p.positions);
        nor.extend_from_slice(&p.normals);
        idx.extend(p.indices.iter().map(|i| i + base));
    }
    Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::default())
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, pos)
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, nor)
        .with_inserted_indices(Indices::U32(idx))
}

/// The markers and ghosts, drawn again whenever the points change.
fn draw_points(
    mut b: ResMut<LootBuilder>,
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    if !b.active || b.drawn_rev == Some(b.rev) {
        return;
    }
    let b = &mut *b;
    b.drawn_rev = Some(b.rev);
    for e in b.markers.drain(..) {
        commands.entity(e).try_despawn();
    }
    let Some(doc) = b.session.as_ref().map(|s| s.document().clone()) else { return };
    let mats = b
        .mats
        .get_or_insert_with(|| {
            let mut m = |c: Color, a: f32| {
                materials.add(StandardMaterial {
                    base_color: c.with_alpha(a),
                    emissive: LinearRgba::from(c) * 0.6,
                    alpha_mode: if a < 1.0 { AlphaMode::Blend } else { AlphaMode::Opaque },
                    unlit: true,
                    ..default()
                })
            };
            [
                m(Color::srgb(1.0, 0.55, 0.15), 1.0),
                m(Color::srgb(0.25, 0.85, 1.0), 1.0),
                m(Color::srgb(1.0, 1.0, 0.85), 1.0),
                m(Color::srgb(1.0, 0.75, 0.4), 0.35),
            ]
        })
        .clone();
    let pole = meshes.add(Cylinder::new(0.035, 1.2));
    let head = meshes.add(Sphere::new(0.14));
    for s in &doc.loot_spots {
        let p = design_to_bevy(s.position, doc.origin);
        let at = Vec3::new(p[0] as f32, p[1] as f32, p[2] as f32);
        let selected = b.selected.as_deref() == Some(s.id.as_str());
        let what = heaviest(s);
        let art = what.and_then(cabinet::art);
        let mat = if selected {
            &mats[2]
        } else if art.is_some() {
            &mats[0]
        } else {
            &mats[1]
        };
        let root = commands
            .spawn((Name::new(format!("Loot point {}", s.id)), Transform::from_translation(at), Visibility::Inherited))
            .id();
        commands.spawn((
            Mesh3d(pole.clone()),
            MeshMaterial3d(mat.clone()),
            Transform::from_xyz(0.0, 0.6, 0.0),
            ChildOf(root),
        ));
        commands.spawn((
            Mesh3d(head.clone()),
            MeshMaterial3d(mat.clone()),
            Transform::from_xyz(0.0, 1.25, 0.0),
            ChildOf(root),
        ));
        if let Some(art) = art {
            let id = art.id;
            let handles = b.ghosts.entry(id).or_insert_with(|| {
                containers::by_id(id)
                    .map(|c| vec![meshes.add(ghost_mesh(&containers::mesh(c, State::Closed)))])
                    .unwrap_or_default()
            });
            let yaw = super::host::spot_yaw(s);
            let place = cabinet::Place::new(art, at, yaw);
            let ghost = commands
                .spawn((
                    Transform::from_translation(Vec3::ZERO).with_rotation(place.rot),
                    Visibility::Inherited,
                    ChildOf(root),
                ))
                .id();
            for h in handles.iter() {
                commands.spawn((
                    Mesh3d(h.clone()),
                    MeshMaterial3d(mats[3].clone()),
                    Transform::from_translation(-crate::harbour::mesh::to_bevy(place.centre)),
                    ChildOf(ghost),
                ));
            }
        }
        b.markers.push(root);
    }
}

/// The panel: the map, the brush, the keys, the selected point's rows and the status.
fn panel(
    mut b: ResMut<LootBuilder>,
    data: Res<crate::config::Data>,
    mut commands: Commands,
    mut texts: Query<&mut Text>,
) {
    if !b.active || b.panel_rev == Some(b.rev) {
        return;
    }
    let b = &mut *b;
    b.panel_rev = Some(b.rev);
    let Some(doc) = b.doc() else { return };
    let brush = &BRUSHES[b.brush];
    let what = if brush.choices.is_empty() {
        brush.table.to_string()
    } else {
        brush.choices.iter().map(|(k, w)| format!("{k} {w}")).collect::<Vec<_>>().join(", ")
    };
    let mut t = format!(
        "BUILD · [LOOT] · PROPOSALS   (F6)
LOOT BUILDER · {} · {} points{}\nbrush [ ]  {} ({what}) · snap {} (X)\n\
         RMB+WASD fly · LMB select · P place · G move here · R / Shift+R turn · arrows, PgUp/PgDn nudge · Del remove\n\
         J/K row · -/= change · N add a container · T group · Shift+T new group · Ctrl+Z/Y · Ctrl+S save · F8/Esc close\n",
        b.map,
        doc.loot_spots.len(),
        if b.dirty { " · UNSAVED" } else { "" },
        brush.name,
        if b.snap { "on" } else { "off" },
    );
    if let Some(s) = b.selected.as_ref().and_then(|id| doc.loot_spots.iter().find(|s| &s.id == id)) {
        let p = s.position;
        t += &format!(
            "\n{}  [{:.2}, {:.2}, {:.2}]  yaw {}\n",
            s.id,
            p[0],
            p[1],
            p[2],
            s.yaw_deg.map_or("from id".into(), |y| format!("{y:.0}")),
        );
        let empty_default = data.boxes.cabinets.part_empty_chance as f64;
        for (i, r) in rows(s).iter().enumerate() {
            let mark = if i == b.row { ">" } else { " " };
            t += &format!("{mark} {}\n", row_text(s, &doc.loot_groups, r, empty_default));
        }
    }
    if !b.status.is_empty() {
        t += &format!("\n{}", b.status);
    }
    match b.panel.and_then(|p| texts.get_mut(p).ok()) {
        Some(mut text) => text.0 = t,
        None => {
            let e = commands
                .spawn((
                    Name::new("Loot builder panel"),
                    Text::new(t),
                    TextFont::from_font_size(15.0),
                    TextColor(Color::srgb(0.95, 0.93, 0.85)),
                    Node {
                        position_type: PositionType::Absolute,
                        left: Val::Px(16.0),
                        top: Val::Px(16.0),
                        padding: UiRect::all(Val::Px(10.0)),
                        ..default()
                    },
                    BackgroundColor(Color::srgba(0.05, 0.06, 0.08, 0.78)),
                    GlobalZIndex(50),
                    DespawnOnExit(AppState::InGame),
                ))
                .id();
            b.panel = Some(e);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn doc() -> Placements {
        let mut d = Placements::empty("harbour_yard");
        d.loot_groups.push(LootGroup { id: "g".into(), min: 1, max: 2 });
        d
    }

    /// Every brush makes a point the placements accept, with a fresh id; a container brush's point has a yaw and its
    /// choices, a loose one its count.
    #[test]
    fn every_brush_makes_a_valid_point() {
        let d = vetf_sim::GameData::embedded();
        let mut session = EditSession::new(doc()).unwrap();
        for b in BRUSHES {
            let id = fresh_id(session.document(), "harbour_yard");
            let s = new_spot(b, &id, [10.0, 20.0, 0.0], 90.0);
            for name in s.choices.keys().chain(std::iter::once(&s.loot_table)).filter(|n| !n.is_empty()) {
                assert!(name == "none" || d.boxes.boxes.contains_key(name), "{}: {name}", b.name);
            }
            assert_eq!(s.yaw_deg.is_some(), b.count.is_none());
            session.apply(EditCommand::Add(EditableItem::Loot(s))).unwrap_or_else(|e| panic!("{}: {e}", b.name));
        }
        assert_eq!(session.document().loot_spots.len(), BRUSHES.len());
        let back = Placements::from_ron(&session.document().to_ron().unwrap()).unwrap();
        assert_eq!(&back, session.document());
    }

    #[test]
    fn snapping_and_turning() {
        assert_eq!(snap_point([1.13, 2.62, 3.31], 0.25, true), [1.25, 2.5, 3.31]);
        assert_eq!(snap_point([1.13, 2.62, 3.31], 0.25, false), [1.13, 2.62, 3.31]);
        assert_eq!(turn(350.0, 15.0, 15.0, true), 0.0);
        assert_eq!(turn(10.0, -15.0, 15.0, true), 0.0);
        assert_eq!(turn(10.0, -15.0, 15.0, false), 355.0);
    }

    /// The panel's rows change as they say and stay valid: chances within 0..1, counts min <= max, a weight taken
    /// below 0 drops the choice, the group steps through the file's groups and none, a group's min stays <= its max.
    #[test]
    fn the_chances_panel_changes_and_stays_valid() {
        let d = doc();
        let s = new_spot(&BRUSHES[6], "p", [0.0; 3], 0.0);
        let spot = |c: Option<Change>| match c {
            Some(Change::Spot(s)) => s,
            other => panic!("{other:?}"),
        };
        let up = spot(adjust(&s, &d.loot_groups, &Row::Chance, true, 0.25));
        assert_eq!(up.spawn_chance, 1.0, "capped at 1");
        let down = spot(adjust(&s, &d.loot_groups, &Row::Chance, false, 0.25));
        assert!((down.spawn_chance - 0.95).abs() < 1e-9);
        let e = spot(adjust(&s, &d.loot_groups, &Row::Empty, true, 0.25));
        assert_eq!(e.part_empty_chance, Some(0.3));
        let mut w = s.clone();
        for _ in 0..3 {
            w = spot(adjust(&w, &d.loot_groups, &Row::Choice("customs_crate".into()), false, 0.25));
        }
        assert!(!w.choices.contains_key("customs_crate"), "{:?}", w.choices);
        let g = spot(adjust(&s, &d.loot_groups, &Row::Group, true, 0.25));
        assert_eq!(g.group.as_deref(), Some("g"));
        let none = spot(adjust(&g, &d.loot_groups, &Row::Group, true, 0.25));
        assert_eq!(none.group, None, "past the last group: none");
        assert_eq!(rows(&g).iter().filter(|r| matches!(r, Row::GroupMin | Row::GroupMax)).count(), 2);
        match adjust(&g, &d.loot_groups, &Row::GroupMin, true, 0.25) {
            Some(Change::Group(x)) => assert_eq!((x.min, x.max), (2, 2)),
            other => panic!("{other:?}"),
        }
        let mut grp = d.loot_groups[0].clone();
        grp.min = 2;
        match adjust(&g, std::slice::from_ref(&grp), &Row::GroupMin, true, 0.25) {
            Some(Change::Group(x)) => assert_eq!((x.min, x.max), (2, 2), "min never passes max"),
            other => panic!("{other:?}"),
        }
        let l = new_spot(&BRUSHES[7], "l", [0.0; 3], 0.0);
        let mut c = l.clone();
        for _ in 0..4 {
            c = spot(adjust(&c, &d.loot_groups, &Row::CountMin, true, 0.25));
        }
        let (lo, hi) = c.count.unwrap();
        assert!(lo <= hi && hi >= 1, "{lo} {hi}");
        // every result is a point the placements accept
        let mut session = EditSession::new(d.clone()).unwrap();
        for x in [up, down, e, w, g, none, c] {
            let x = LootSpot { id: format!("x{}", session.document().loot_spots.len()), ..x };
            session.apply(EditCommand::Add(EditableItem::Loot(x))).unwrap();
        }
    }

    /// An edit undoes and redoes, and the saved file reads back as the session's document (the save is atomic: a
    /// stale editor's save is refused).
    #[test]
    fn undo_redo_and_an_atomic_save() {
        let dir = std::env::temp_dir().join(format!("vetf_loot_builder_{}", std::process::id()));
        let path = dir.join("loot.ron");
        let mut session = EditSession::new(doc()).unwrap();
        let s = new_spot(&BRUSHES[0], "a", [1.0, 2.0, 0.0], 90.0);
        session.apply(EditCommand::Add(EditableItem::Loot(s.clone()))).unwrap();
        let moved = LootSpot { position: [3.0, 2.0, 0.0], ..s.clone() };
        session.apply(EditCommand::Replace(EditableItem::Loot(moved.clone()))).unwrap();
        assert!(session.undo());
        assert_eq!(session.document().loot_spots[0], s);
        assert!(session.redo());
        assert_eq!(session.document().loot_spots[0], moved);
        let opts = EditorOptions::default();
        let saved = save_atomic(&path, session.document(), &opts, None).unwrap();
        let back = Placements::load(&path).unwrap();
        assert_eq!(&back, session.document());
        assert!(save_atomic(&path, session.document(), &opts, Some("stale")).is_err());
        save_atomic(&path, session.document(), &opts, Some(&saved.content_sha256)).unwrap();
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn the_heaviest_choice_is_drawn() {
        let s = new_spot(&BRUSHES[6], "p", [0.0; 3], 0.0);
        assert_eq!(heaviest(&s), Some("reefer_locker"));
        let only_none = LootSpot { choices: [("none".to_string(), 3.0)].into(), ..s.clone() };
        assert_eq!(heaviest(&only_none), None);
        assert!(next_choice(&s).is_some_and(|k| !s.choices.contains_key(k)));
    }
}
