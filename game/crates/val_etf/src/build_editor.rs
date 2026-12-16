//! Solo in-game editor for a map's editable layer (DIRECTION_LOG 55, `design/systems/BUILDER_MODE.md`): any map but
//! Landfall Valley. An authored map (Showhome v3, Wervik) edits its build-mode file (`placements.editor.ron`; its fixed
//! art and owned placements.ron stay untouched); a code-built map (Harbour Yard, the new maps, the ranges) edits its
//! layer `maps/<map>/placements.ron`, loaded over the map's own geometry (`build_layer`). The tabs: BUILD (this
//! editor), LOOT (the loot builder, `world_loot::builder`) and PROPOSALS (an agent's `placements.proposal.ron`,
//! accepted or rejected item by item).
use crate::build_gizmo::{Drag, GizmoMode};
use crate::build_hotbar::{Hotbar, Slot, new_item, slot_from_item};
use crate::{
    AppState,
    config::{Cli, CurrentLevel},
    net::{Role, Session},
    render::{ViewCamera, Viewmodel},
    showhome_v3::CurrentV3Preview,
};
use bevy::input::{
    keyboard::KeyboardInput,
    mouse::{AccumulatedMouseMotion, AccumulatedMouseScroll},
};
use bevy::prelude::*;
use bevy::tasks::{AsyncComputeTaskPool, Task, futures::check_ready};
use std::{collections::HashMap, path::PathBuf, sync::Arc};
use vetf_net::{PlayerId, PlayerInfo, PlayerItems, PlayerLook, PlayerMove};
use vetf_sim::build_mode::collision::{ConvexVolume, instantiate_props};
use vetf_sim::build_mode::{
    self as bm, BuilderData, EditCommand, EditSession, EditableItem, EditorOptions, Placements, PropCatalog,
    PropInstance, ProposalChange, layer,
};
use vetf_sim::level::Level;
use vetf_sim::maps::showhome_v3::{CorePreview, load_with_placements, promote_fixed_foliage};

#[derive(Resource, Default)]
pub struct EditorActive(pub bool);
#[derive(Resource, Default)]
pub struct EditorLook(pub bool);
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub enum PlaceTool {
    Select,
    Prop(String),
    Hedge,
    Bush,
    SpawnA,
    SpawnB,
    SpawnFfa,
    Clip,
    Extract,
    Loot,
    /// A decal or a ground-paint brush (`decals/decals.ron`).
    Decal(String),
    /// A blockout piece (DIRECTION_LOG 55): its shape (`box`, `ramp`...), paint and, for stairs or a cylinder, its
    /// steps or sides.
    Blockout { shape: String, paint: String, count: Option<u32> },
}

/// The builder's tabs (DIRECTION_LOG 55): BUILD (this editor), LOOT (the loot builder) and PROPOSALS (an agent's
/// proposal, with its ghosts in the scene). F6 or the tab bar switches.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum BuilderTab {
    #[default]
    Build,
    Loot,
    Proposals,
}

impl BuilderTab {
    pub const ALL: [BuilderTab; 3] = [BuilderTab::Build, BuilderTab::Loot, BuilderTab::Proposals];
    pub fn label(self) -> &'static str {
        match self {
            BuilderTab::Build => "BUILD",
            BuilderTab::Loot => "LOOT",
            BuilderTab::Proposals => "PROPOSALS",
        }
    }
    pub fn next(self) -> Self {
        match self {
            BuilderTab::Build => BuilderTab::Loot,
            BuilderTab::Loot => BuilderTab::Proposals,
            BuilderTab::Proposals => BuilderTab::Build,
        }
    }
}
#[derive(Message, Clone, Debug)]
pub enum EditorAction {
    Save,
    /// Ctrl+Shift+P: write the selection as a prefab of this map (`assets/maps/<map>/prefabs/`, docs/dev/MAP_DATA.md).
    ExportPrefab,
    Reload,
    Undo,
    Redo,
    Delete,
    Duplicate,
    Drop,
    ToggleLock,
    ToggleLoot,
    Move([f64; 3]),
    Rotate(f64),
    Scale(f64),
    Resize(usize, f64),
    ToggleSnap,
    NextGrid,
    NextAngle,
    Search(String),
    SearchFocus(bool),
    Page(i32),
    Play,
    /// Hotbar (04_BUILDER_UX section 2): pick slot `n` (0-based), step through the slots (the wheel), put a tool in
    /// a slot, open or close the browser, pick a browser tab.
    SelectSlot(usize),
    StepSlot(i32),
    AssignSlot(usize, PlaceTool),
    ToggleBrowser,
    BrowserTab(String),
    /// Placing (04_BUILDER_UX section 3): stand on the surface, or keep a height and float (F), raised or lowered
    /// with PgUp / PgDn.
    ToggleFloat,
    FloatOffset(f64),
    /// Handles (04_BUILDER_UX section 4): the handle mode, world or local axes, copy and paste, and a typed value.
    Gizmo(GizmoMode),
    ToggleLocal,
    Copy,
    Paste,
    BeginType(Field),
    SetValue(Field, f64),
    /// Note to Claude (04_BUILDER_UX section 6): open the box (F9), send the text, fly back to a sent note.
    OpenNote,
    SendNote(String),
    GotoNote(usize),
    /// Comment pins (`build_pins`): fly to one, delete one.
    GotoPin(String),
    DeletePin(String),
    /// The tabs: BUILD, LOOT, PROPOSALS (F6 steps through them).
    SwitchTab(BuilderTab),
    /// PROPOSALS: accept or reject the change of an id (`None`: every pending one), read the proposal file again,
    /// fly to an item.
    AcceptProposal(Option<String>),
    RejectProposal(Option<String>),
    ReloadProposal,
    GotoItem(String),
    /// A blockout piece: step its paint through the palette (P / Shift+P), switch its collision, step its steps or
    /// sides.
    Paint(i32),
    ToggleCollides,
    Count(i32),
}

/// What a rebuild of the edited map gives: an authored map's whole snapshot, or a code-built map's level with the
/// edited layer in it.
enum Rebuilt {
    Authored(CorePreview),
    Layer(Level, crate::build_layer::MapLayer),
}

/// A value the inspector lets you type: the position on each axis, the yaw, the scale.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Field {
    X,
    Y,
    Z,
    Yaw,
    Scale,
}

#[derive(serde::Deserialize)]
#[serde(default)]
struct ViewOptions {
    camera_speed_mps: f32,
    camera_fast_mult: f32,
    mouse_radians_per_pixel: f32,
}
impl Default for ViewOptions {
    fn default() -> Self {
        Self { camera_speed_mps: 10., camera_fast_mult: 4., mouse_radians_per_pixel: 0.0025 }
    }
}

#[derive(Resource)]
pub struct EditorState {
    pub catalog: Option<PropCatalog>,
    /// The decals and ground brushes (`build_decals`).
    pub decals: crate::build_decals::DecalCatalog,
    /// The surface normal under the cursor (design metres), for decals.
    pub cursor_normal: [f64; 3],
    pub selected: Option<String>,
    pub placement: Option<PlaceTool>,
    pub search: String,
    pub search_focus: bool,
    pub page: usize,
    pub status: String,
    pub options: EditorOptions,
    pub snap: bool,
    pub dirty: bool,
    pub ui_revision: u64,
    /// The hotbar and the browser (`build_hotbar`), loaded from the player's settings on the first entry.
    pub hotbar: Hotbar,
    hotbar_loaded: bool,
    /// Where the active slot would place now (design metres) and whether it fits there (nothing solid in its
    /// box). `None`: not placing, or the cursor is off the world.
    pub hover: Option<([f64; 3], bool)>,
    /// Free standing: placed items float `float_offset_m` above the surface under the cursor.
    pub float_mode: bool,
    pub float_offset_m: f64,
    /// Holding the left button drags a row: the last point placed in this drag.
    drag_last: Option<[f64; 3]>,
    /// The handles: their mode, world or local axes, and the drag in progress (`build_gizmo`).
    pub gizmo: GizmoMode,
    pub gizmo_local: bool,
    pub drag: Option<Drag>,
    /// Items added to the selection with Ctrl+click (the primary is `selected`).
    pub extra: Vec<String>,
    /// Ctrl+C: the copied items; Ctrl+V puts them down at the cursor.
    clipboard: Vec<EditableItem>,
    /// The point under the cursor on the world (design metres), if any.
    pub cursor_point: Option<[f64; 3]>,
    /// A value being typed in the inspector, and the text so far.
    pub typing: Option<(Field, String)>,
    /// The note to Claude being typed (F9), the notes sent from this map with their replies, and the UI hidden
    /// for a note's clean screenshot (`build_notes`).
    pub note: Option<String>,
    pub notes: Vec<crate::build_notes::NoteEntry>,
    /// The map's comment pins (`build_pins` keeps them).
    pub pins: Vec<vetf_sim::kit::pins::Pin>,
    pub hide_ui: bool,
    /// The palette, the shapes' sizes and the ghost colours (`builder.ron`).
    pub builder: BuilderData,
    /// The mode an authored map shows (items of other modes are hidden); `None`: every item (a code-built map).
    pub asset_mode: Option<String>,
    /// The open tab, and one asked for (the tab bar, F6: `switch_tabs` takes it).
    pub tab: BuilderTab,
    pub want_tab: Option<BuilderTab>,
    /// The map is an authored one (its own build-mode file), not a layer over code-built geometry.
    authored: bool,
    play_bounds: Option<[f64; 4]>,
    proposal_path: PathBuf,
    proposal_note: Option<String>,
    session: Option<EditSession>,
    map: String,
    path: PathBuf,
    saved_hash: Option<String>,
    just_entered: bool,
    failed_version: Option<u64>,
    fly: Transform,
    yaw: f32,
    pitch: f32,
    view: ViewOptions,
    auto: bool,
    version: u64,
    physics_version: u64,
    pending: Option<(u64, Task<Result<Rebuilt, String>>)>,
    rendered: HashMap<String, PropInstance>,
    shapes: HashMap<(String, bool), Vec<ConvexVolume>>,
    last_save: f32,
    hidden_ui: HashMap<Entity, Display>,
}
impl Default for EditorState {
    fn default() -> Self {
        Self {
            catalog: None,
            decals: crate::build_decals::DecalCatalog::default(),
            cursor_normal: [0.0, 0.0, 1.0],
            selected: None,
            placement: None,
            search: String::new(),
            search_focus: false,
            page: 0,
            status: String::new(),
            options: EditorOptions::default(),
            snap: true,
            dirty: false,
            ui_revision: 0,
            hotbar: Hotbar::default(),
            hotbar_loaded: false,
            hover: None,
            float_mode: false,
            float_offset_m: 0.0,
            drag_last: None,
            gizmo: GizmoMode::Move,
            gizmo_local: false,
            drag: None,
            extra: Vec::new(),
            clipboard: Vec::new(),
            cursor_point: None,
            typing: None,
            note: None,
            notes: Vec::new(),
            pins: Vec::new(),
            hide_ui: false,
            builder: BuilderData::embedded(),
            asset_mode: None,
            tab: BuilderTab::Build,
            want_tab: None,
            authored: false,
            play_bounds: None,
            proposal_path: PathBuf::new(),
            proposal_note: None,
            session: None,
            map: String::new(),
            path: PathBuf::new(),
            saved_hash: None,
            just_entered: false,
            failed_version: None,
            fly: Transform::default(),
            yaw: 0.,
            pitch: 0.,
            view: ViewOptions::default(),
            auto: false,
            version: 0,
            physics_version: 0,
            pending: None,
            rendered: HashMap::new(),
            shapes: HashMap::new(),
            last_save: 0.,
            hidden_ui: HashMap::new(),
        }
    }
}
impl EditorState {
    pub fn document(&self) -> Option<&Placements> {
        self.session.as_ref().map(EditSession::document)
    }
    fn command(&mut self, c: EditCommand) {
        let Some(s) = self.session.as_mut() else { return };
        match s.apply(c) {
            Ok(()) => self.changed(),
            Err(e) => self.status = e.to_string(),
        }
    }
    fn changed(&mut self) {
        self.version += 1;
        self.failed_version = None;
        self.ui_revision += 1;
        self.dirty = true;
        self.status = "Edited · collision preview updating".into()
    }
    /// The prop the active slot would place under the cursor (the ghost `build_hotbar` draws): its row, its
    /// catalog entry and the map origin.
    pub fn ghost(&self) -> Option<(PropInstance, vetf_sim::build_mode::PropDescriptor, [f64; 3])> {
        let (point, _) = self.hover?;
        let slot = self.hotbar.current()?;
        let PlaceTool::Prop(id) = &slot.tool else { return None };
        let d = self.catalog.as_ref()?.get(id).ok()?.clone();
        let origin = self.document()?.origin;
        let Some(EditableItem::Prop(row)) =
            new_item(slot, "__ghost".into(), point, self.options.min_scale, self.options.max_scale)
        else {
            return None;
        };
        Some((row, d, origin))
    }
    /// The map being edited.
    pub fn map_name(&self) -> &str {
        &self.map
    }
    /// The proposal's changes against the working copy (pending, and rejected ones with their resolution).
    pub fn proposal_changes(&self) -> Vec<ProposalChange> {
        self.session.as_ref().and_then(|s| s.proposals().ok()).unwrap_or_default()
    }
    /// The proposal file (relative to the game folder), or why there is none.
    pub fn proposal_file(&self) -> String {
        match &self.proposal_note {
            Some(note) => note.clone(),
            None => crate::build_layer::shown_path(&self.proposal_path),
        }
    }
    /// Read the proposal file into the session (none: no proposal).
    fn load_proposal(&mut self) {
        self.proposal_note = None;
        let Some(session) = self.session.as_mut() else { return };
        match layer::load_file(&self.proposal_path, self.authored) {
            Ok(Some(p)) => {
                if let Err(e) = session.set_proposal(p) {
                    self.proposal_note = Some(format!("{} does not apply: {e}", self.proposal_path.display()));
                }
            }
            Ok(None) => {
                session.clear_proposal();
                self.proposal_note = Some(format!(
                    "No proposal: {} is not there",
                    crate::build_layer::shown_path(&self.proposal_path)
                ))
            }
            Err(e) => self.proposal_note = Some(format!("The proposal does not load: {e}")),
        }
        self.ui_revision += 1;
    }
    /// The editor's working file, relative to the game folder (never an absolute path).
    pub fn relative_path(&self) -> String {
        let game = crate::config::assets_root().parent().map(std::path::Path::to_path_buf).unwrap_or_default();
        self.path.strip_prefix(&game).unwrap_or(&self.path).to_string_lossy().replace('\\', "/")
    }
    /// The saved working file's hash, if it has been saved or loaded.
    pub fn saved_hash_str(&self) -> Option<&str> {
        self.saved_hash.as_deref()
    }
    /// One frame of a handle drag: take back this drag's last step and put `commands` in as one step, so the whole
    /// drag undoes at once. The collision preview waits for the drag to end (`refresh_world`).
    pub fn drag_step(&mut self, commands: Vec<EditCommand>) {
        let (Some(session), Some(drag)) = (self.session.as_mut(), self.drag.as_mut()) else { return };
        if drag.applied {
            session.undo();
            drag.applied = false;
        }
        if !commands.is_empty() {
            match session.transaction(&commands) {
                Ok(()) => drag.applied = true,
                Err(e) => self.status = e.to_string(),
            }
        }
        self.version += 1;
        self.dirty = true;
        self.ui_revision += 1;
    }
    /// Place with the active hotbar slot (or select, when it is empty), and keep the bar saved.
    fn follow_slot(&mut self) {
        self.placement = self.hotbar.current().map(|s| s.tool.clone()).filter(|t| *t != PlaceTool::Select);
        self.hotbar.save();
        self.ui_revision += 1;
    }
    fn next_id(&self, prefix: &str) -> String {
        let mut n = 1;
        loop {
            let id = format!("user_{prefix}_{n}");
            if self.document().is_none_or(|d| d.item(&id).is_none()) {
                return id;
            }
            n += 1
        }
    }
}

pub struct BuildEditorPlugin;
impl Plugin for BuildEditorPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<EditorActive>()
            .init_resource::<EditorLook>()
            .init_resource::<EditorState>()
            .init_resource::<crate::build_notes::NoteCapture>()
            .add_message::<EditorAction>();
        crate::build_editor_ui::plugin(app);
        app.add_plugins(MaterialPlugin::<crate::build_decals::MapDecalMaterial>::default());
        app.add_systems(Update, crate::build_decals::render_decals.run_if(in_state(AppState::InGame)));
        app.add_plugins((crate::build_layer::BuildLayerPlugin, crate::build_pins::BuildPinsPlugin));
        app.add_systems(Update, crate::build_rules::draw_rules.run_if(in_state(AppState::InGame)));
        // the tabs run whichever of the editor and the loot builder is open
        app.add_systems(
            Update,
            switch_tabs.after(crate::build_editor_ui::EditorUiSystems::Refresh).run_if(in_state(AppState::InGame)),
        );
        app.add_systems(OnEnter(AppState::InGame), |cli: Res<Cli>, mut s: ResMut<EditorState>| {
            s.auto = cli.build.is_some()
        });
        app.add_systems(
            OnExit(AppState::InGame),
            |mut a: ResMut<EditorActive>, mut l: ResMut<EditorLook>, mut s: ResMut<EditorState>| {
                a.0 = false;
                l.0 = false;
                *s = EditorState::default();
            },
        );
        app.add_systems(
            Update,
            (
                toggle_editor,
                editor_keys,
                apply_actions,
                fly_camera,
                reconcile_props,
                refresh_world,
                crate::build_gizmo::gizmo_system,
                draw_editor,
                crate::build_hotbar::ghost_preview,
                crate::build_notes::send_notes,
                crate::build_notes::poll_notes,
                hide_game_ui,
            )
                .chain()
                .after(crate::build_editor_ui::EditorUiSystems::Input)
                .before(crate::build_editor_ui::EditorUiSystems::Refresh)
                .after(crate::screens::EscSystems::Read)
                .before(crate::screens::EscSystems::Back)
                .run_if(in_state(AppState::InGame))
                // the loot builder borrows the editor's mode (`world_loot::builder`)
                .run_if(crate::world_loot::builder::props_editor),
        );
    }
}

#[allow(clippy::too_many_arguments)]
fn toggle_editor(
    keys: Res<ButtonInput<KeyCode>>,
    net: Res<Session>,
    preview: Option<Res<CurrentV3Preview>>,
    level: Option<Res<CurrentLevel>>,
    players: Query<&PlayerId, With<PlayerInfo>>,
    cams: Query<&Transform, With<ViewCamera>>,
    mut a: ResMut<EditorActive>,
    mut s: ResMut<EditorState>,
    mut control: ResMut<crate::client::LocalControl>,
    time: Res<Time>,
    perf: Option<Res<crate::map_perf::MapPerfData>>,
) {
    if a.0 && players.iter().any(|p| p.0 != 0) {
        s.status = "Editor requires a solo hosted session".into();
        return;
    }
    // F8 opens BUILD on a map drawn from its kit (Showhome v3, Wervik, the fjord range); on a code-built map it opens
    // the loot builder (the LOOT tab, `world_loot::builder`), and BUILD is a tab away (F6).
    let f8 = keys.just_pressed(KeyCode::F8) && preview.is_some();
    if a.0 || !(f8 || s.auto) {
        return;
    }
    let Some(level) = level else { return };
    let map = level.0.name.clone();
    let root = crate::config::assets_root();
    let Some(paths) = layer::layer_paths(root, &map) else {
        s.auto = false;
        s.status = "This map has its own placements; the builder does not edit it".into();
        return;
    };
    let authored = paths.authored;
    // A map with merged meshes (map_perf) no longer has its props one by one: edit the original map instead.
    if authored && perf.as_deref().is_some_and(|d| d.for_map(&map).merges().is_some()) {
        s.auto = false;
        s.status = "This is the optimized map (merged meshes): edit Showhome v3 instead".into();
        return;
    }
    let Some(cam) = cams.iter().next() else { return };
    if net.role != Role::Host || players.iter().any(|p| p.0 != 0) {
        s.auto = false;
        s.status = "Open a solo session to build".into();
        return;
    }
    if s.session.is_none() || s.map != map {
        let fallback = match (authored, preview.as_deref()) {
            (true, Some(p)) => p.0.placements.clone(),
            (true, None) => return,
            (false, _) => Placements::empty(paths.map.clone()),
        };
        let (mut doc, hash) = match load_editor_document(&paths.user, &fallback) {
            Ok(v) => v,
            Err(e) => {
                s.auto = false;
                s.status = e;
                return;
            }
        };
        if authored && let Some(p) = preview.as_deref() {
            if doc.origin != p.0.origin {
                s.status = "Editor document has a different map origin".into();
                return;
            }
            if let Err(e) = promote_fixed_foliage(&mut doc, &p.0.fixed_foliage) {
                s.status = e.to_string();
                return;
            }
            s.catalog = Some(p.0.catalog.clone());
            s.asset_mode = Some(p.0.asset_mode.clone());
            s.play_bounds = Some(p.0.play_bounds_design);
            s.rendered = p
                .0
                .placements
                .instances
                .iter()
                .filter(|r| r.mode == "all" || r.mode == p.0.asset_mode)
                .map(|r| (r.id.clone(), r.clone()))
                .collect();
        } else {
            if doc.origin != [0.0; 3] {
                s.auto = false;
                s.status = format!("{} must use the map's frame (origin [0, 0, 0])", paths.user.display());
                return;
            }
            s.catalog = PropCatalog::load(&root.join("props/catalog.json")).ok();
            s.asset_mode = None;
            s.play_bounds = None;
            s.rendered = HashMap::new();
        }
        s.map = map.clone();
        s.authored = authored;
        s.path = paths.user.clone();
        s.proposal_path = paths.proposal.clone();
        s.saved_hash = hash;
        s.decals = crate::build_decals::DecalCatalog::load();
        s.builder = BuilderData::load(root);
        s.options = EditorOptions::load(&root.join("data/build_mode.ron")).unwrap_or_default();
        s.view = std::fs::read_to_string(root.join("data/build_mode.ron"))
            .ok()
            .and_then(|t| ron::from_str(&t).ok())
            .unwrap_or_default();
        s.session = EditSession::new(doc).ok();
        s.load_proposal();
        s.version += 1;
        s.physics_version = 0;
    }
    if !s.hotbar_loaded {
        s.hotbar = Hotbar::load();
        s.hotbar_loaded = true;
    }
    // The blockout palette on the bar (its empty slots).
    let data = s.builder.clone();
    crate::build_hotbar::add_blockouts(&mut s.hotbar, &data);
    s.fly = *cam;
    let (yaw, pitch, _) = cam.rotation.to_euler(EulerRot::YXZ);
    s.yaw = yaw;
    s.pitch = pitch;
    s.auto = false;
    if s.tab == BuilderTab::Loot {
        s.tab = BuilderTab::Build;
    }
    s.last_save = time.elapsed_secs();
    s.ui_revision += 1;
    s.status = "RMB + WASD fly · 1-9 / wheel hotbar · TAB browse · MMB copy · F6 tabs · F8 play".into();
    s.just_entered = true;
    a.0 = true;
    control.mouse_block = true;
}

/// The tabs (DIRECTION_LOG 55): F6 or the tab bar moves between BUILD (this editor), LOOT (the loot builder) and
/// PROPOSALS (this editor with the proposal panel and its ghosts). Runs whichever of the two is open.
pub fn switch_tabs(
    keys: Res<ButtonInput<KeyCode>>,
    level: Option<Res<CurrentLevel>>,
    layer: Option<Res<crate::build_layer::MapLayer>>,
    mut a: ResMut<EditorActive>,
    mut s: ResMut<EditorState>,
    mut loot: ResMut<crate::world_loot::builder::LootBuilder>,
    mut roots: Query<&mut Node, With<crate::build_editor_ui::EditorUiRoot>>,
) {
    if loot.active {
        // The editor's panels stay away while the loot builder has the screen.
        for mut n in &mut roots {
            if n.display != Display::None {
                n.display = Display::None;
            }
        }
    }
    let open = if loot.active {
        Some(BuilderTab::Loot)
    } else if a.0 {
        Some(s.tab)
    } else {
        None
    };
    let Some(current) = open else {
        s.want_tab = None;
        return;
    };
    let mut want = s.want_tab.take();
    if keys.just_pressed(KeyCode::F6) {
        let mut next = current.next();
        // An authored map keeps its loot points in its placements (LOOT SPOT on the BUILD tab).
        let authored = layer.as_deref().is_some_and(|l| l.authored && level.as_ref().is_some_and(|v| v.0.name == l.level));
        if next == BuilderTab::Loot && authored {
            next = next.next();
        }
        want = Some(next);
    }
    let Some(t) = want.filter(|t| *t != current) else { return };
    match (current, t) {
        (BuilderTab::Loot, _) => {
            loot.leave = true;
            s.tab = t;
            s.auto = true;
        }
        (_, BuilderTab::Loot) => {
            let authored = layer.as_deref().is_some_and(|l| l.authored);
            if authored {
                s.status = "This map's loot points are in its placements: LOOT SPOT (BROWSE, MARKERS)".into();
                s.ui_revision += 1;
                return;
            }
            a.0 = false;
            s.tab = BuilderTab::Loot;
            loot.request = true;
        }
        _ => {
            s.tab = t;
            s.ui_revision += 1;
        }
    }
}

fn load_editor_document(path: &std::path::Path, fallback: &Placements) -> Result<(Placements, Option<String>), String> {
    if !path.exists() {
        return Ok((fallback.clone(), None));
    }
    let bytes = std::fs::read(path).map_err(|e| e.to_string())?;
    let text = std::str::from_utf8(&bytes).map_err(|e| e.to_string())?;
    let doc = Placements::from_ron(text).map_err(|e| e.to_string())?;
    Ok((doc, Some(bm::sha256(&bytes))))
}

#[allow(clippy::too_many_arguments)]
fn editor_keys(
    a: Res<EditorActive>,
    keys: Res<ButtonInput<KeyCode>>,
    mouse: Res<ButtonInput<MouseButton>>,
    scroll: Res<AccumulatedMouseScroll>,
    mut typed: MessageReader<KeyboardInput>,
    mut s: ResMut<EditorState>,
    mut out: MessageWriter<EditorAction>,
    mut esc: ResMut<crate::screens::EscPress>,
) {
    if !a.0 {
        return;
    }
    // Esc comes through the screens' routing (screens::EscPress): the editor takes it while active.
    let esc_pressed = esc.take();
    if s.just_entered {
        s.just_entered = false;
        typed.clear();
        return;
    }
    if let Some(mut text) = s.note.clone() {
        for e in typed.read() {
            if e.state == bevy::input::ButtonState::Pressed
                && let Some(t) = &e.text
            {
                text.extend(t.chars().filter(|c| !c.is_control()));
            }
        }
        if keys.just_pressed(KeyCode::Backspace) {
            text.pop();
        }
        if keys.just_pressed(KeyCode::Enter) {
            if !text.trim().is_empty() {
                out.write(EditorAction::SendNote(text.trim().to_string()));
            }
            s.note = None;
        } else if esc_pressed {
            s.note = None;
            s.status = "Note cancelled".into();
        } else if s.note.as_ref() != Some(&text) {
            s.note = Some(text);
        }
        s.ui_revision += 1;
        return;
    }
    if keys.just_pressed(KeyCode::F9) {
        out.write(EditorAction::OpenNote);
        typed.clear();
        return;
    }
    if let Some((field, mut text)) = s.typing.clone() {
        for e in typed.read() {
            if e.state == bevy::input::ButtonState::Pressed
                && let Some(t) = &e.text
            {
                text.extend(t.chars().filter(|c| c.is_ascii_digit() || matches!(c, '.' | '-' | ',')));
            }
        }
        if keys.just_pressed(KeyCode::Backspace) {
            text.pop();
        }
        if keys.just_pressed(KeyCode::Enter) {
            if let Ok(v) = text.replace(',', ".").parse::<f64>() {
                out.write(EditorAction::SetValue(field, v));
            }
            s.typing = None;
        } else if esc_pressed {
            s.typing = None;
        } else if s.typing.as_ref().map(|t| &t.1) != Some(&text) {
            s.typing = Some((field, text));
        }
        s.ui_revision += 1;
        return;
    }
    if s.search_focus {
        for e in typed.read() {
            if e.state == bevy::input::ButtonState::Pressed
                && let Some(t) = &e.text
            {
                s.search.extend(t.chars().filter(|c| !c.is_control()));
                s.page = 0;
                s.ui_revision += 1;
            }
        }
        if keys.just_pressed(KeyCode::Backspace) {
            s.search.pop();
            s.page = 0;
            s.ui_revision += 1
        }
        if keys.just_pressed(KeyCode::Enter) || esc_pressed {
            s.search_focus = false;
            s.ui_revision += 1
        }
        return;
    }
    typed.clear();
    let ctrl = keys.any_pressed([KeyCode::ControlLeft, KeyCode::ControlRight]);
    if keys.just_pressed(KeyCode::F8) {
        out.write(EditorAction::Play);
        return;
    }
    if ctrl && keys.any_pressed([KeyCode::ShiftLeft, KeyCode::ShiftRight]) && keys.just_pressed(KeyCode::KeyP) {
        out.write(EditorAction::ExportPrefab);
        return;
    }
    if ctrl {
        for (k, c) in [
            (KeyCode::KeyS, EditorAction::Save),
            (KeyCode::KeyZ, EditorAction::Undo),
            (KeyCode::KeyY, EditorAction::Redo),
            (KeyCode::KeyD, EditorAction::Duplicate),
            (KeyCode::KeyC, EditorAction::Copy),
            (KeyCode::KeyV, EditorAction::Paste),
        ] {
            if keys.just_pressed(k) {
                out.write(c);
            }
        }
        return;
    }
    if keys.just_pressed(KeyCode::Tab) {
        out.write(EditorAction::ToggleBrowser);
    }
    if esc_pressed {
        if s.hotbar.browser_open {
            out.write(EditorAction::ToggleBrowser);
        } else {
            s.placement = None;
            s.selected = None;
            s.extra.clear();
            s.ui_revision += 1
        }
    }
    if mouse.pressed(MouseButton::Right) {
        return;
    }
    // The hotbar: 1-9 pick a slot (over a browser tile they put that tile in the slot: `build_editor_ui`), the
    // wheel steps through them.
    if !s.hotbar.browser_open {
        for (i, k) in DIGITS.iter().enumerate() {
            if keys.just_pressed(*k) {
                out.write(EditorAction::SelectSlot(i));
            }
        }
        if scroll.delta.y.abs() > 0.0 {
            out.write(EditorAction::StepSlot(if scroll.delta.y > 0.0 { -1 } else { 1 }));
        }
    }
    if keys.just_pressed(KeyCode::KeyF) {
        out.write(EditorAction::ToggleFloat);
    }
    let step = s.options.position_snap_m;
    if s.placement.is_some() {
        for (k, d) in [(KeyCode::PageUp, step), (KeyCode::PageDown, -step)] {
            if keys.just_pressed(k) {
                out.write(EditorAction::FloatOffset(d));
            }
        }
    }
    for (k, v) in [
        (KeyCode::ArrowLeft, [-step, 0., 0.]),
        (KeyCode::ArrowRight, [step, 0., 0.]),
        (KeyCode::ArrowUp, [0., step, 0.]),
        (KeyCode::ArrowDown, [0., -step, 0.]),
        (KeyCode::PageUp, [0., 0., step]),
        (KeyCode::PageDown, [0., 0., -step]),
    ] {
        let float_key = matches!(k, KeyCode::PageUp | KeyCode::PageDown) && s.placement.is_some();
        if keys.just_pressed(k) && !float_key {
            out.write(EditorAction::Move(v));
        }
    }
    // R turns the ghost while placing; otherwise it picks the ring, and once the ring is up it turns a step.
    // G moves, T scales, L switches world / local axes.
    if keys.just_pressed(KeyCode::KeyR) {
        if s.placement.is_none() && s.gizmo != GizmoMode::Rotate {
            out.write(EditorAction::Gizmo(GizmoMode::Rotate));
        } else {
            out.write(EditorAction::Rotate(if keys.pressed(KeyCode::ShiftLeft) {
                -s.options.yaw_snap_deg
            } else {
                s.options.yaw_snap_deg
            }));
        }
    }
    for (k, g) in [(KeyCode::KeyG, GizmoMode::Move), (KeyCode::KeyT, GizmoMode::Scale)] {
        if keys.just_pressed(k) {
            out.write(EditorAction::Gizmo(g));
        }
    }
    if keys.just_pressed(KeyCode::KeyL) {
        out.write(EditorAction::ToggleLocal);
    }
    // P steps a blockout piece's paint (Shift+P back).
    if keys.just_pressed(KeyCode::KeyP) {
        out.write(EditorAction::Paint(if keys.pressed(KeyCode::ShiftLeft) { -1 } else { 1 }));
    }
    let prop = s
        .selected
        .as_deref()
        .and_then(|id| s.document().and_then(|d| d.item(id)))
        .is_some_and(|i| matches!(i, EditableItem::Prop(_)));
    for (k, c) in [
        (KeyCode::Delete, EditorAction::Delete),
        (KeyCode::End, EditorAction::Drop),
        (KeyCode::Equal, EditorAction::Scale(if prop { 0.05 } else { 1.05 })),
        (KeyCode::Minus, EditorAction::Scale(if prop { -0.05 } else { 0.95 })),
    ] {
        if keys.just_pressed(k) {
            out.write(c);
        }
    }
}

pub(crate) const DIGITS: [KeyCode; 9] = [
    KeyCode::Digit1,
    KeyCode::Digit2,
    KeyCode::Digit3,
    KeyCode::Digit4,
    KeyCode::Digit5,
    KeyCode::Digit6,
    KeyCode::Digit7,
    KeyCode::Digit8,
    KeyCode::Digit9,
];

fn save(s: &mut EditorState) {
    if s.document().is_none() {
        return;
    }
    if s.saved_hash.is_none() && s.path.exists() {
        s.status = "Editor file appeared on disk; reload before saving".into();
        return;
    }
    // a code-built map's folder may not be there yet (a map with no art files)
    if let Some(dir) = s.path.parent()
        && !dir.exists()
        && let Err(e) = std::fs::create_dir_all(dir)
    {
        s.status = format!("Not saved: {e}");
        return;
    }
    let Some(doc) = s.document() else { return };
    match bm::save_atomic(&s.path, doc, &s.options, s.saved_hash.as_deref()) {
        Ok(r) => {
            s.saved_hash = Some(r.content_sha256);
            s.dirty = false;
            s.status = if s.authored {
                format!("Saved {} · owned placements.ron preserved", s.path.display())
            } else {
                format!("Saved {} · the map loads with it", crate::build_layer::shown_path(&s.path))
            };
        }
        Err(e) => s.status = e.to_string(),
    }
}

fn apply_actions(
    mut actions: MessageReader<EditorAction>,
    mut s: ResMut<EditorState>,
    mut active: ResMut<EditorActive>,
    level: Option<Res<CurrentLevel>>,
    preview: Option<Res<CurrentV3Preview>>,
    mut control: ResMut<crate::client::LocalControl>,
    mut people: Query<(
        &PlayerId,
        &mut PlayerMove,
        &mut PlayerLook,
        &mut PlayerItems,
        Option<&mut crate::client::Smoothed>,
    )>,
    time: Res<Time>,
) {
    if !active.0 {
        actions.clear();
        return;
    }
    for action in actions.read() {
        match action {
            EditorAction::SelectSlot(i) => {
                s.hotbar.active = (*i).min(crate::build_hotbar::SLOTS - 1);
                s.follow_slot();
            }
            EditorAction::StepSlot(d) => {
                s.hotbar.step(*d);
                s.follow_slot();
            }
            EditorAction::AssignSlot(i, t) => {
                // The slot keeps its settings when the same tool goes back in.
                let keep = s.hotbar.slots.get(*i).cloned().flatten().filter(|old| old.tool == *t);
                let mut fresh = Slot::of(t.clone());
                if let PlaceTool::Decal(id) = t {
                    let w = s.decals.get(id).map_or(1.5, |d| d.size_m);
                    fresh.dims = Some([w, w, 1.0]);
                }
                if let PlaceTool::Blockout { shape, paint, .. } = t
                    && let Ok(shape) = bm::BlockoutShape::try_from(shape.clone())
                {
                    // builder.ron's size and steps or sides, in the tile's paint
                    fresh = crate::build_hotbar::blockout_slot(shape, &s.builder);
                    if let PlaceTool::Blockout { paint: p, .. } = &mut fresh.tool {
                        *p = paint.clone();
                    }
                }
                s.hotbar.assign(*i, keep.unwrap_or(fresh));
                s.follow_slot();
                s.status = format!("Slot {} · {}", i + 1, crate::build_hotbar::tool_label(t));
            }
            EditorAction::ToggleBrowser => {
                s.hotbar.browser_open = !s.hotbar.browser_open;
                s.search_focus = false;
                s.page = 0;
            }
            EditorAction::BrowserTab(tab) => {
                s.hotbar.tab = tab.clone();
                s.page = 0;
            }
            EditorAction::Gizmo(g) => {
                s.gizmo = *g;
                s.status = format!("Handles: {}", g.label());
            }
            EditorAction::ToggleLocal => {
                s.gizmo_local = !s.gizmo_local;
                s.status = if s.gizmo_local { "Local axes" } else { "World axes" }.into();
            }
            EditorAction::ExportPrefab => {
                let items = crate::build_gizmo::selection(&s);
                let dir = vetf_sim::build_mode::prefab::map_dir(crate::config::assets_root(), s.map_name());
                let id = (1..)
                    .map(|n| format!("{}_selection_{n}", s.map_name().replace('-', "_")))
                    .find(|id| !dir.join(format!("{id}.ron")).exists())
                    .unwrap_or_default();
                s.status = match vetf_sim::build_mode::prefab::from_items(&items, &id, &id.replace('_', " ")) {
                    Ok((text, skipped)) => {
                        let path = dir.join(format!("{id}.ron"));
                        match std::fs::create_dir_all(&dir).and_then(|_| std::fs::write(&path, text)) {
                            Ok(()) => format!(
                                "Prefab {id}: {} item(s){} · {}",
                                items.len() - skipped,
                                if skipped > 0 { format!(" ({skipped} foliage left out)") } else { String::new() },
                                crate::build_layer::shown_path(&path)
                            ),
                            Err(e) => format!("Prefab not written: {e}"),
                        }
                    }
                    Err(e) => format!("No prefab: {e}"),
                };
            }
            EditorAction::Copy => {
                let items = crate::build_gizmo::selection(&s);
                s.status = format!("Copied {} item(s) · Ctrl+V puts them at the cursor", items.len());
                s.clipboard = items;
            }
            EditorAction::Paste => {
                let (Some(at), Some(pivot)) = (s.cursor_point, crate::build_gizmo::pivot(&s.clipboard)) else {
                    s.status = "Point at the world to paste".into();
                    continue;
                };
                let mut adds = Vec::new();
                let mut ids = Vec::new();
                for (n, item) in s.clipboard.clone().into_iter().enumerate() {
                    let id = format!("{}_{n}", s.next_id("paste"));
                    let p = item.position();
                    let to = [at[0] + p[0] - pivot[0], at[1] + p[1] - pivot[1], at[2] + p[2] - pivot[2]];
                    adds.push(EditCommand::Add(crate::build_gizmo::moved_copy(&item, &id, to)));
                    ids.push(id);
                }
                let applied = s.session.as_mut().map(|session| session.transaction(&adds));
                match applied {
                    Some(Ok(())) => {
                        s.changed();
                        s.selected = ids.first().cloned();
                        s.extra = ids.into_iter().skip(1).collect();
                    }
                    Some(Err(e)) => s.status = e.to_string(),
                    None => {}
                }
            }
            EditorAction::OpenNote => {
                s.note = Some(String::new());
                s.status =
                    "Note to Claude: type, Enter sends (with a screenshot and where you are), Esc cancels".into();
            }
            EditorAction::GotoNote(i) => {
                if let Some(n) = s.notes.get(*i).cloned() {
                    s.fly.translation = Vec3::from_array(n.camera);
                    s.yaw = n.yaw;
                    s.pitch = n.pitch;
                    s.fly.rotation = Quat::from_euler(EulerRot::YXZ, n.yaw, n.pitch, 0.);
                    s.status = format!("Back where you wrote: {}", n.text.chars().take(60).collect::<String>());
                }
            }
            EditorAction::SendNote(_) | EditorAction::DeletePin(_) => {}
            EditorAction::GotoPin(id) => {
                if let Some(p) = s.pins.iter().find(|p| &p.id == id).cloned() {
                    let origin = s.document().map_or([0.0; 3], |d| d.origin);
                    let bevy = |q: [f64; 3]| {
                        Vec3::new((q[0] - origin[0]) as f32, (q[2] - origin[2]) as f32, -(q[1] - origin[1]) as f32)
                    };
                    let rules = vetf_sim::kit::Catalog::load(crate::config::assets_root()).kit.pins;
                    let (eye, at) = (bevy(p.view_eye(&rules)), bevy(p.position));
                    let look = Transform::from_translation(eye).looking_at(at, Vec3::Y);
                    let (yaw, pitch, _) = look.rotation.to_euler(EulerRot::YXZ);
                    s.fly.translation = eye;
                    (s.yaw, s.pitch) = (yaw, pitch);
                    s.fly.rotation = Quat::from_euler(EulerRot::YXZ, yaw, pitch, 0.);
                    s.status = format!("{}: {}", p.id, p.note.chars().take(60).collect::<String>());
                }
            }
            EditorAction::BeginType(field) => {
                s.typing = Some((*field, String::new()));
                s.status = "Type a value · Enter sets it · Esc cancels".into();
            }
            EditorAction::SetValue(field, v) => {
                let Some(item) = s.selected.clone().and_then(|id| s.document().and_then(|d| d.item(&id))) else {
                    continue;
                };
                let id = item.id().to_string();
                let command = match field {
                    Field::X | Field::Y | Field::Z => {
                        let mut p = item.position();
                        p[*field as usize] = *v;
                        Some(EditCommand::Move { id, position: p })
                    }
                    Field::Yaw => crate::build_gizmo::yaw_of(&item).map(|_| EditCommand::Rotate {
                        id,
                        yaw_deg: v.rem_euclid(360.0),
                        tilt_deg: tilt_of(&item),
                    }),
                    Field::Scale => matches!(item, EditableItem::Prop(_))
                        .then(|| EditCommand::Scale { id, scale: v.clamp(s.options.min_scale, s.options.max_scale) }),
                };
                if let Some(c) = command {
                    s.command(c);
                }
            }
            EditorAction::ToggleFloat => {
                s.float_mode = !s.float_mode;
                s.status = if s.float_mode {
                    format!("Free standing: {:.2} m above the surface · PgUp / PgDn", s.float_offset_m)
                } else {
                    "Standing on the surface".into()
                };
            }
            EditorAction::FloatOffset(d) => {
                s.float_mode = true;
                s.float_offset_m = (s.float_offset_m + d).max(0.0);
                s.status = format!("Free standing: {:.2} m above the surface · PgUp / PgDn", s.float_offset_m);
            }
            EditorAction::Save => {
                save(&mut s);
                s.last_save = time.elapsed_secs()
            }
            EditorAction::SwitchTab(t) => s.want_tab = Some(*t),
            EditorAction::ReloadProposal => {
                s.load_proposal();
                s.version += 1;
                s.status = s.proposal_file();
            }
            EditorAction::AcceptProposal(id) | EditorAction::RejectProposal(id) => {
                let accept = matches!(action, EditorAction::AcceptProposal(_));
                let ids: Vec<String> = match id {
                    Some(id) => vec![id.clone()],
                    None => {
                        s.proposal_changes().into_iter().filter(|c| c.resolution.is_none()).map(|c| c.id).collect()
                    }
                };
                let mut done = 0;
                let mut last_error = None;
                for id in &ids {
                    let Some(session) = s.session.as_mut() else { break };
                    let r = if accept { session.accept(id) } else { session.reject(id) };
                    match r {
                        Ok(()) => done += 1,
                        Err(e) => last_error = Some(e.to_string()),
                    }
                }
                if done > 0 {
                    s.changed();
                }
                let verb = if accept { "accepted" } else { "rejected" };
                s.status = match last_error {
                    Some(e) => format!("{done} of {} {verb}; {e}", ids.len()),
                    None => format!("{done} {verb} · Ctrl+S saves the layer"),
                };
            }
            EditorAction::GotoItem(id) => {
                let found = s.proposal_changes().into_iter().find(|c| &c.id == id);
                let Some(item) = found.and_then(|c| c.proposed.or(c.current)) else { continue };
                let origin = s.document().map_or([0.0; 3], |d| d.origin);
                let at = Vec3::from_array(bm::collision::design_to_bevy(item.position(), origin).map(|v| v as f32));
                // above it to the south-east, looking down at it
                s.fly = Transform::from_translation(at + Vec3::new(6.0, 7.0, 6.0)).looking_at(at, Vec3::Y);
                let (yaw, pitch, _) = s.fly.rotation.to_euler(EulerRot::YXZ);
                (s.yaw, s.pitch) = (yaw, pitch);
                s.selected = s.document().and_then(|d| d.item(id)).map(|_| id.clone());
            }
            EditorAction::Reload => match Placements::load(&s.path) {
                Ok(d) => {
                    s.session = EditSession::new(d).ok();
                    s.saved_hash = std::fs::read(&s.path).ok().map(|b| bm::sha256(&b));
                    s.selected = None;
                    s.changed();
                    s.dirty = false;
                    s.load_proposal();
                    s.status = "Reloaded saved working copy".into()
                }
                Err(e) => s.status = e.to_string(),
            },
            EditorAction::Undo => {
                if s.session.as_mut().is_some_and(EditSession::undo) {
                    s.changed()
                }
            }
            EditorAction::Redo => {
                if s.session.as_mut().is_some_and(EditSession::redo) {
                    s.changed()
                }
            }
            EditorAction::Search(t) => {
                s.search = t.clone();
                s.page = 0
            }
            EditorAction::SearchFocus(b) => s.search_focus = *b,
            EditorAction::Page(delta) => s.page = (s.page as i32 + delta).max(0) as usize,
            EditorAction::ToggleSnap => s.snap = !s.snap,
            EditorAction::NextGrid => {
                s.options.position_snap_m = if s.options.position_snap_m < 0.5 {
                    0.5
                } else if s.options.position_snap_m < 1. {
                    1.
                } else {
                    0.25
                }
            }
            EditorAction::NextAngle => {
                s.options.yaw_snap_deg = if s.options.yaw_snap_deg < 45. {
                    45.
                } else if s.options.yaw_snap_deg < 90. {
                    90.
                } else {
                    15.
                }
            }
            EditorAction::Play => {
                if s.pending.is_some() || s.version != s.physics_version {
                    s.status = "Collision preview updating; wait before playing".into();
                    continue;
                }
                let Some(world) = level.as_ref() else { continue };
                let feet = s.fly.translation - Vec3::Y * 1.6;
                if let (Some(b), Some(origin)) = (s.play_bounds, s.document().map(|d| d.origin)) {
                    let x = feet.x as f64 + origin[0];
                    let y = -feet.z as f64 + origin[1];
                    if x <= b[0] || x >= b[2] || y <= b[1] || y >= b[3] {
                        s.status = "Fly inside the play bounds before playing".into();
                        continue;
                    }
                }
                let hit =
                    world.world.trace_solid(feet + Vec3::Y * 0.9, feet + Vec3::Y * 0.9, Vec3::new(0.32, 0.9, 0.32));
                if hit.start_solid {
                    s.status = "Camera is inside collision; fly into free space before playing".into();
                    continue;
                }
                for (id, mut mv, mut look, mut items, smoothed) in &mut people {
                    if id.0 == 0 {
                        mv.0 = vetf_sim::movement::MoveState::spawn(feet, mv.0.fuel);
                        look.yaw = s.yaw;
                        look.pitch = s.pitch;
                        items.0.throw.selected = None;
                        items.0.throw.windup = None;
                        items.0.throw.charge_ticks = 0;
                        if let Some(mut smooth) = smoothed {
                            smooth.prev = feet;
                            smooth.curr = feet;
                        }
                    }
                }
                control.yaw = s.yaw;
                control.pitch = s.pitch;
                control.mouse_block = true;
                control.held = 0;
                control.latched = vetf_sim::input::Buttons::THROW_CANCEL;
                active.0 = false;
            }
            // R while placing turns the ghost (the active slot keeps it).
            EditorAction::Rotate(delta) if s.placement.is_some() => {
                if let Some(slot) = s.hotbar.current_mut() {
                    slot.yaw_deg = (slot.yaw_deg + delta).rem_euclid(360.0);
                }
                s.hotbar.save();
            }
            _ => {
                let Some(id) = s.selected.clone() else { continue };
                let Some(item) = s.document().and_then(|d| d.item(&id)) else { continue };
                let command = match action {
                    EditorAction::Delete => Some(EditCommand::Delete { id: id.clone() }),
                    EditorAction::Duplicate => Some(EditCommand::Duplicate {
                        id: id.clone(),
                        new_id: s.next_id("copy"),
                        offset: [s.options.position_snap_m, 0., 0.],
                    }),
                    EditorAction::ToggleLock => Some(EditCommand::SetLocked { id: id.clone(), locked: !item.locked() }),
                    EditorAction::ToggleLoot => {
                        if let EditableItem::Prop(p) = &item {
                            Some(EditCommand::SetLootable { id: id.clone(), lootable: !p.lootable })
                        } else {
                            None
                        }
                    }
                    EditorAction::Move(delta) => {
                        let p = item.position();
                        Some(EditCommand::Move { id: id.clone(), position: std::array::from_fn(|i| p[i] + delta[i]) })
                    }
                    EditorAction::Rotate(delta) => {
                        let yaw = match &item {
                            EditableItem::Prop(p) => p.yaw_deg,
                            EditableItem::Foliage(p) => p.yaw_deg,
                            EditableItem::Spawn(p) => p.yaw_deg,
                            EditableItem::Extract(p) => p.yaw_deg,
                            EditableItem::Blockout(p) => p.yaw_deg,
                            _ => {
                                s.status = "This marker has no rotation".into();
                                continue;
                            }
                        };
                        Some(EditCommand::Rotate { id: id.clone(), yaw_deg: yaw + delta, tilt_deg: tilt_of(&item) })
                    }
                    EditorAction::Scale(delta) => {
                        let scale =
                            if let EditableItem::Prop(p) = &item { (p.scale + delta).clamp(0.8, 1.25) } else { *delta };
                        if matches!(item, EditableItem::Blockout(_)) && !(0.2..=5.0).contains(&scale) {
                            continue;
                        }
                        Some(EditCommand::Scale { id: id.clone(), scale })
                    }
                    EditorAction::Resize(axis, delta) => {
                        let sized = match &item {
                            EditableItem::Foliage(p) => Some(p.dimensions_m),
                            EditableItem::Blockout(p) => Some(p.dimensions_m),
                            _ => None,
                        };
                        if let Some(mut dims) = sized {
                            if *axis < 3 {
                                dims[*axis] = (dims[*axis] + delta).max(0.1)
                            }
                            Some(EditCommand::Resize { id: id.clone(), dimensions_m: dims })
                        } else {
                            None
                        }
                    }
                    EditorAction::Drop => {
                        let p = item.position();
                        let origin = s.document().unwrap().origin;
                        let mut start = p;
                        if let EditableItem::Clip(c) = &item {
                            start[2] = c.min[2]
                        }
                        let top = Vec3::from_array(bm::collision::design_to_bevy(start, origin).map(|x| x as f32))
                            + Vec3::Y * 0.1;
                        let mut support = vetf_sim::movement::collision::CollisionWorld::default();
                        let own = |v: &ConvexVolume| {
                            ["instance_id", "editable_id"]
                                .iter()
                                .any(|k| v.extras.get(*k).and_then(|x| x.as_str()) == Some(id.as_str()))
                        };
                        match (s.authored, preview.as_ref()) {
                            (true, Some(preview)) => {
                                for v in &preview.0.volumes {
                                    if !own(v) && v.walkable {
                                        support.push(vetf_sim::maps::showhome_v3::brush(v));
                                    }
                                }
                            }
                            // A code-built map: its level as it is (the ray starts inside the item's own pieces, and
                            // a ray skips the volumes it starts in).
                            _ => {
                                if let Some(world) = level.as_ref() {
                                    support = world.world.clone();
                                }
                            }
                        }
                        support.raycast(top, Vec3::NEG_Y, 200.).map(|(d, _)| {
                            let mut pos = p;
                            pos[2] = (top.y - d) as f64 + origin[2];
                            if let EditableItem::Clip(c) = &item {
                                pos[2] += (c.max[2] - c.min[2]) / 2.
                            }
                            EditCommand::Move { id: id.clone(), position: pos }
                        })
                    }
                    EditorAction::Paint(step) => match &item {
                        EditableItem::Blockout(b) => {
                            let names: Vec<String> = s.builder.paints.iter().map(|p| p.name.clone()).collect();
                            let at = names.iter().position(|n| *n == b.paint).unwrap_or(0) as i32;
                            let next = names[(at + step).rem_euclid(names.len().max(1) as i32) as usize].clone();
                            s.status = format!("Paint {next} · P / Shift+P");
                            let piece = bm::BlockoutPiece { paint: next, ..b.clone() };
                            Some(EditCommand::Replace(EditableItem::Blockout(piece)))
                        }
                        _ => None,
                    },
                    EditorAction::ToggleCollides => match &item {
                        EditableItem::Blockout(b) => {
                            let piece = bm::BlockoutPiece { collides: !b.collides, ..b.clone() };
                            Some(EditCommand::Replace(EditableItem::Blockout(piece)))
                        }
                        _ => None,
                    },
                    EditorAction::Count(step) => match &item {
                        EditableItem::Blockout(b) if b.shape == bm::BlockoutShape::Stairs => {
                            let n = (b.steps.unwrap_or(9) as i32 + step).clamp(2, 64) as u32;
                            let piece = bm::BlockoutPiece { steps: Some(n), ..b.clone() };
                            Some(EditCommand::Replace(EditableItem::Blockout(piece)))
                        }
                        EditableItem::Blockout(b) if b.shape == bm::BlockoutShape::Cylinder => {
                            let n = (b.sides.unwrap_or(bm::blockout::DEFAULT_SIDES) as i32 + step).clamp(3, 64) as u32;
                            let piece = bm::BlockoutPiece { sides: Some(n), ..b.clone() };
                            Some(EditCommand::Replace(EditableItem::Blockout(piece)))
                        }
                        _ => None,
                    },
                    _ => None,
                };
                if let Some(c) = command {
                    s.command(c)
                }
            }
        };
        s.ui_revision += 1;
    }
    if s.dirty && time.elapsed_secs() - s.last_save >= s.options.autosave_seconds as f32 {
        save(&mut s);
        s.last_save = time.elapsed_secs();
        s.ui_revision += 1
    }
}

fn fly_camera(
    a: Res<EditorActive>,
    mut look: ResMut<EditorLook>,
    mut s: ResMut<EditorState>,
    keys: Res<ButtonInput<KeyCode>>,
    mouse: Res<ButtonInput<MouseButton>>,
    motion: Res<AccumulatedMouseMotion>,
    time: Res<Time>,
    mut cam: Query<&mut Transform, With<ViewCamera>>,
    mut gun: Query<&mut Visibility, With<Viewmodel>>,
) {
    look.0 = a.0 && mouse.pressed(MouseButton::Right);
    if !a.0 {
        return;
    }
    for mut v in &mut gun {
        *v = Visibility::Hidden
    }
    if look.0 {
        let sensitivity = s.view.mouse_radians_per_pixel;
        s.yaw -= motion.delta.x * sensitivity;
        s.pitch = (s.pitch - motion.delta.y * sensitivity).clamp(-1.55, 1.55);
        s.fly.rotation = Quat::from_euler(EulerRot::YXZ, s.yaw, s.pitch, 0.);
        let horizontal = Vec3::new(
            (keys.pressed(KeyCode::KeyD) as i32 - keys.pressed(KeyCode::KeyA) as i32) as f32,
            0.,
            (keys.pressed(KeyCode::KeyS) as i32 - keys.pressed(KeyCode::KeyW) as i32) as f32,
        );
        let mut direction = s.fly.rotation * horizontal;
        direction.y += (keys.pressed(KeyCode::Space) as i32 - keys.pressed(KeyCode::KeyC) as i32) as f32;
        let speed =
            s.view.camera_speed_mps * if keys.pressed(KeyCode::ShiftLeft) { s.view.camera_fast_mult } else { 1. };
        s.fly.translation += direction.normalize_or_zero() * speed * time.delta_secs();
    }
    for mut t in &mut cam {
        *t = s.fly
    }
}

/// A prop of a code-built map's layer (the editor and [`reconcile_props`] own it; an authored map's props are its
/// kit's).
#[derive(Component)]
pub struct LayerProp;

/// The props of the document on screen: the working copy while editing; on a code-built map also after, from its
/// layer (an authored map's kit draws its own when the editor is closed).
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn reconcile_props(
    mut commands: Commands,
    server: Res<AssetServer>,
    a: Res<EditorActive>,
    mut s: ResMut<EditorState>,
    level: Option<Res<CurrentLevel>>,
    layer: Option<Res<crate::build_layer::MapLayer>>,
    mut roots: Query<(Entity, &crate::showhome_kit::PreviewInstanceId, &mut Transform, Has<LayerProp>)>,
    mut last: Local<Option<(String, Vec<PropInstance>, usize)>>,
) {
    let Some(level) = level else { return };
    let editing = a.0 && s.session.is_some() && s.map == level.0.name;
    let code_layer = layer.as_deref().filter(|l| l.level == level.0.name && !l.authored);
    let (doc, layer_props) = if editing {
        (s.document().cloned(), !s.authored)
    } else if let Some(l) = code_layer {
        let doc = if s.map == level.0.name && s.session.is_some() { s.document().cloned() } else { l.doc.clone() };
        (doc, true)
    } else {
        return;
    };
    let doc = doc.unwrap_or_else(|| Placements::empty(level.0.name.clone()));
    let mode = s.asset_mode.clone().filter(|_| editing);
    let rows: HashMap<_, _> = doc
        .instances
        .iter()
        .filter(|r| mode.as_deref().is_none_or(|m| r.mode == "all" || r.mode == m))
        .map(|r| (r.id.clone(), r.clone()))
        .collect();
    if !editing {
        // closed: only when the layer changed (or its props went with the level)
        let alive = roots.iter().filter(|r| r.3).count();
        let key = (level.0.name.clone(), doc.instances.clone(), alive);
        if last.as_ref() == Some(&key) {
            return;
        }
        *last = Some(key);
        if rows.is_empty() && alive == 0 {
            return;
        }
    }
    if !rows.is_empty() && s.catalog.is_none() {
        s.catalog = PropCatalog::load(&crate::config::assets_root().join("props/catalog.json")).ok();
    }
    let Some(cat) = s.catalog.clone() else { return };
    let mut found = std::collections::HashSet::new();
    for (e, id, mut t, ours) in &mut roots {
        if id.0.starts_with("__ghost") || (layer_props && !ours) {
            continue;
        }
        if let Some(row) = rows.get(&id.0) {
            let respawn = s.rendered.get(&id.0).is_some_and(|old| {
                old.prop_id != row.prop_id || old.lootable != row.lootable || old.color_variant != row.color_variant
            });
            if respawn {
                commands.entity(e).despawn();
            } else {
                *t = crate::showhome_kit::preview_prop_transform(row, doc.origin);
                found.insert(id.0.clone());
            }
        } else {
            commands.entity(e).despawn();
        }
    }
    for row in rows.values() {
        if !found.contains(&row.id)
            && let Ok(d) = cat.get(&row.prop_id)
        {
            let e = crate::showhome_kit::spawn_preview_prop(&mut commands, &server, row, d, doc.origin);
            if layer_props {
                commands.entity(e).insert(LayerProp);
            }
        }
    }
    s.rendered = rows;
}

fn refresh_world(
    mut commands: Commands,
    mut s: ResMut<EditorState>,
    a: Res<EditorActive>,
    level: Option<Res<CurrentLevel>>,
    layer: Option<Res<crate::build_layer::MapLayer>>,
) {
    if !a.0 {
        return;
    }
    let ready = s.pending.as_mut().and_then(|(_, task)| check_ready(task));
    if let Some(result) = ready {
        let revision = s.pending.take().unwrap().0;
        if revision == s.version {
            match result {
                Ok(Rebuilt::Authored(snapshot)) => match CurrentV3Preview::from_snapshot(snapshot) {
                    Ok(preview) => {
                        commands.insert_resource(CurrentLevel(Arc::new(preview.0.level.clone())));
                        commands.insert_resource(preview);
                        s.physics_version = revision;
                        s.status = "Preview collision and foliage ready".into();
                    }
                    Err(e) => {
                        s.failed_version = Some(revision);
                        s.status = e;
                    }
                },
                Ok(Rebuilt::Layer(level, layer)) => {
                    commands.insert_resource(CurrentLevel(Arc::new(level)));
                    commands.insert_resource(layer);
                    s.physics_version = revision;
                    s.status = "Collision ready".into();
                }
                Err(e) => {
                    s.failed_version = Some(revision);
                    s.status = e;
                }
            }
            s.ui_revision += 1;
        }
    }
    if s.pending.is_none() && s.drag.is_none() && s.version != s.physics_version && s.failed_version != Some(s.version)
    {
        let Some(doc) = s.document().cloned() else { return };
        let map = s.map.clone();
        let root = crate::config::assets_root().to_path_buf();
        let revision = s.version;
        let task = if s.authored {
            AsyncComputeTaskPool::get()
                .spawn(async move { reload_map(&root, &map, &doc).map(Rebuilt::Authored).map_err(|e| e.to_string()) })
        } else {
            // The level on screen with its layer swapped for the edited one (its doors and machinery stay); the map
            // from its code if the level is not the one the layer was put on.
            let current = level.as_ref().map(|l| l.0.clone()).filter(|l| l.name == map);
            let old = layer.as_deref().cloned();
            let data = s.builder.clone();
            AsyncComputeTaskPool::get().spawn(async move {
                if let (Some(current), Some(old)) = (&current, &old)
                    && let Some(swapped) = crate::build_layer::swap_layer(current, old, &doc, &data)
                {
                    return swapped.map(|(l, m)| Rebuilt::Layer(l, m));
                }
                let mut level =
                    layer::code_level(&root, &map).ok_or_else(|| format!("{map} is not a code-built map"))?;
                let base = old.as_ref().and_then(|o| o.base.clone());
                let put = crate::build_layer::put_layers(&mut level, base.as_ref(), Some(&doc), &data)?;
                let m = crate::build_layer::MapLayer { map: map.clone(), doc: Some(doc), base, ..put };
                Ok(Rebuilt::Layer(level, m))
            })
        };
        s.pending = Some((revision, task));
    }
}

/// The map rebuilt around an edited document (exact collision, props, spawns), off the main thread.
fn reload_map(
    root: &std::path::Path,
    map: &str,
    doc: &vetf_sim::build_mode::Placements,
) -> Result<CorePreview, vetf_sim::build_mode::BuildError> {
    match vetf_sim::maps::wervik::by_name(map) {
        Some(m) => m.load_with_placements(root, Some(doc)),
        None => load_with_placements(root, map, Some(doc)),
    }
}

/// A turning item's tilt (props and blockout pieces have one).
fn tilt_of(item: &EditableItem) -> Option<[f64; 2]> {
    match item {
        EditableItem::Prop(p) => p.tilt_deg,
        EditableItem::Blockout(p) => p.tilt_deg,
        _ => None,
    }
}

fn in_ui(w: &Window, pos: Vec2) -> bool {
    pos.x > w.width() - 380. || pos.y < 80. || pos.y > w.height() - 150.
}
fn ray_box(origin: Vec3, dir: Vec3, min: Vec3, max: Vec3) -> Option<f32> {
    let mut near = 0f32;
    let mut far = f32::INFINITY;
    for i in 0..3 {
        if dir[i].abs() < 1e-7 {
            if origin[i] < min[i] || origin[i] > max[i] {
                return None;
            }
        } else {
            let a = (min[i] - origin[i]) / dir[i];
            let b = (max[i] - origin[i]) / dir[i];
            near = near.max(a.min(b));
            far = far.min(a.max(b));
            if far < near {
                return None;
            }
        }
    }
    Some(near)
}
fn mode(item: &EditableItem) -> &str {
    match item {
        EditableItem::Prop(p) => &p.mode,
        EditableItem::Foliage(p) => &p.mode,
        EditableItem::Clip(p) => &p.mode,
        EditableItem::Spawn(p) => &p.mode,
        EditableItem::Extract(p) => &p.mode,
        EditableItem::Loot(p) => &p.mode,
        EditableItem::Decal(p) => &p.mode,
        EditableItem::Blockout(p) => &p.mode,
        EditableItem::Kit(p) => &p.mode,
    }
}
/// Whether an item shows in the editor's mode (`None`: every item).
fn shown(item: &EditableItem, asset_mode: Option<&str>) -> bool {
    asset_mode.is_none_or(|m| mode(item) == "all" || mode(item) == m)
}
/// An item's box: its local corners (Bevy axes, under the transform) and its transform.
pub(crate) fn bounds(item: &EditableItem, origin: [f64; 3], cat: &PropCatalog) -> (Vec3, Vec3, Transform) {
    let p = Vec3::from_array(bm::collision::design_to_bevy(item.position(), origin).map(|v| v as f32));
    match item {
        EditableItem::Prop(row) => {
            let d = cat.get(&row.prop_id).map(|p| p.size_m).unwrap_or([1.; 3]);
            let size = Vec3::new(d[0] as f32, d[2] as f32, d[1] as f32);
            (
                -size * Vec3::new(0.5, 0., 0.5),
                size * Vec3::new(0.5, 1., 0.5),
                crate::showhome_kit::preview_prop_transform(row, origin),
            )
        }
        EditableItem::Foliage(f) => {
            let size = Vec3::new(f.dimensions_m[0] as f32, f.dimensions_m[2] as f32, f.dimensions_m[1] as f32);
            (
                -size * Vec3::new(0.5, 0., 0.5),
                size * Vec3::new(0.5, 1., 0.5),
                Transform::from_translation(p).with_rotation(Quat::from_rotation_y(f.yaw_deg.to_radians() as f32)),
            )
        }
        EditableItem::Clip(c) => {
            let d = Vec3::new((c.max[0] - c.min[0]) as f32, (c.max[2] - c.min[2]) as f32, (c.max[1] - c.min[1]) as f32);
            (-d / 2., d / 2., Transform::from_translation(p))
        }
        EditableItem::Decal(d) => {
            let t = crate::build_decals::decal_transform(d, origin);
            (Vec3::new(-0.5, -0.05, -0.5), Vec3::new(0.5, 0.05, 0.5), t)
        }
        EditableItem::Blockout(b) => {
            // design X width, Y depth, Z height: Bevy X, Z, Y; the yaw about Bevy Y, the tilt about X and -Z
            let [w, d, h] = b.dimensions_m.map(|v| v as f32);
            let [tx, ty] = b.tilt_deg.unwrap_or([0.0, 0.0]).map(|v| v.to_radians() as f32);
            let rotation = Quat::from_rotation_y(b.yaw_deg.to_radians() as f32)
                * Quat::from_rotation_z(-ty)
                * Quat::from_rotation_x(tx);
            let t = Transform::from_translation(p).with_rotation(rotation);
            (Vec3::new(-w / 2.0, 0.0, -d / 2.0), Vec3::new(w / 2.0, h, d / 2.0), t)
        }
        _ => (Vec3::splat(-0.35), Vec3::splat(0.35), Transform::from_translation(p)),
    }
}
fn box_lines(g: &mut Gizmos, min: Vec3, max: Vec3, t: Transform, color: Color) {
    let v = [
        Vec3::new(min.x, min.y, min.z),
        Vec3::new(max.x, min.y, min.z),
        Vec3::new(max.x, min.y, max.z),
        Vec3::new(min.x, min.y, max.z),
        Vec3::new(min.x, max.y, min.z),
        Vec3::new(max.x, max.y, min.z),
        Vec3::new(max.x, max.y, max.z),
        Vec3::new(min.x, max.y, max.z),
    ]
    .map(|p| t.transform_point(p));
    for [i, j] in [[0, 1], [1, 2], [2, 3], [3, 0], [4, 5], [5, 6], [6, 7], [7, 4], [0, 4], [1, 5], [2, 6], [3, 7]] {
        g.line(v[i], v[j], color)
    }
}

#[allow(clippy::too_many_arguments)]
/// Nothing solid inside a placed item's box (its corners' world bounds, a few centimetres smaller, lifted off the
/// surface it stands on).
fn box_fits(world: &vetf_sim::movement::collision::CollisionWorld, lo: Vec3, hi: Vec3, t: Transform) -> bool {
    let corners = [
        Vec3::new(lo.x, lo.y, lo.z),
        Vec3::new(hi.x, lo.y, lo.z),
        Vec3::new(lo.x, hi.y, lo.z),
        Vec3::new(hi.x, hi.y, lo.z),
        Vec3::new(lo.x, lo.y, hi.z),
        Vec3::new(hi.x, lo.y, hi.z),
        Vec3::new(lo.x, hi.y, hi.z),
        Vec3::new(hi.x, hi.y, hi.z),
    ]
    .map(|p| t.transform_point(p));
    let min = corners.iter().fold(Vec3::splat(f32::MAX), |a, b| a.min(*b));
    let max = corners.iter().fold(Vec3::splat(f32::MIN), |a, b| a.max(*b));
    let half = ((max - min) * 0.5 - Vec3::splat(0.04)).max(Vec3::splat(0.01));
    let centre = (min + max) * 0.5 + Vec3::Y * 0.03;
    !world.trace_solid(centre, centre, half).start_solid
}

#[allow(clippy::too_many_arguments)]
fn draw_editor(
    mut s: ResMut<EditorState>,
    a: Res<EditorActive>,
    mouse: Res<ButtonInput<MouseButton>>,
    keys: Res<ButtonInput<KeyCode>>,
    windows: Query<&Window, With<bevy::window::PrimaryWindow>>,
    camera: Query<(&Camera, &GlobalTransform), With<ViewCamera>>,
    level: Option<Res<CurrentLevel>>,
    panels: Query<&Interaction, With<crate::build_editor_ui::EditorPanel>>,
    mut gizmos: Gizmos,
) {
    if !a.0 {
        return;
    }
    let empty = PropCatalog { schema: 1, props: Vec::new(), extras: Default::default() };
    let (Some(doc), cat, Some(world)) = (s.document().cloned(), s.catalog.clone().unwrap_or(empty), level) else {
        return;
    };
    let asset_mode = s.asset_mode.clone();
    let teal = Color::srgb(0.1, 0.9, 0.75);
    for item in doc.items() {
        if !shown(&item, asset_mode.as_deref()) {
            continue;
        }
        if s.selected.as_deref() == Some(item.id()) || !matches!(item, EditableItem::Prop(_)) {
            let (lo, hi, t) = bounds(&item, doc.origin, &cat);
            box_lines(
                &mut gizmos,
                lo,
                hi,
                t,
                if s.selected.as_deref() == Some(item.id()) { teal } else { Color::srgba(0.3, 0.6, 0.9, 0.65) },
            )
        }
    }
    // Cleared here; set again below while the cursor is on the world (with a slot placing, for the ghost).
    if s.hover.is_some() {
        s.hover = None;
    }
    if s.cursor_point.is_some() {
        s.cursor_point = None;
    }
    let (Ok(w), Some((cam, transform))) = (windows.single(), camera.iter().next()) else { return };
    let Some(pos) = w.cursor_position() else { return };
    if s.hotbar.browser_open
        || in_ui(w, pos)
        || panels.iter().any(|i| *i != Interaction::None)
        || mouse.pressed(MouseButton::Right)
    {
        return;
    }
    let Ok(ray) = cam.viewport_to_world(transform, pos) else { return };
    let dir = *ray.direction;
    if let Some((d, normal)) = world.world.raycast(ray.origin, dir, 500.) {
        let hit = ray.origin + dir * d;
        s.cursor_normal = [normal.x as f64, -normal.z as f64, normal.y as f64];
        let mut point = [hit.x as f64 + doc.origin[0], -hit.z as f64 + doc.origin[1], hit.y as f64 + doc.origin[2]];
        // Snap to the grid (Shift: free for a moment), then stand on the surface or float above it.
        let shift = keys.any_pressed([KeyCode::ShiftLeft, KeyCode::ShiftRight]);
        if s.snap && !shift {
            let z = point[2];
            point = s.options.snap_position(point);
            point[2] = z;
        }
        s.cursor_point = Some(point);
        if s.float_mode {
            point[2] += s.float_offset_m;
        }
        let centre = Vec3::from_array(bm::collision::design_to_bevy(point, doc.origin).map(|v| v as f32));
        for k in -8..=8 {
            let off = k as f32 * s.options.position_snap_m as f32;
            gizmos.line(
                centre + Vec3::new(off, 0.012, -2.),
                centre + Vec3::new(off, 0.012, 2.),
                Color::srgba(0.1, 0.8, 0.65, 0.25),
            );
            gizmos.line(
                centre + Vec3::new(-2., 0.012, off),
                centre + Vec3::new(2., 0.012, off),
                Color::srgba(0.1, 0.8, 0.65, 0.25),
            );
        }
        // The ghost: the slot's box where it would go, teal where it fits, coral where it would sit in something
        // solid (`build_hotbar::ghost_preview` draws the model itself).
        let slot = s.hotbar.current().cloned().filter(|_| s.placement.is_some());
        let fits = slot
            .as_ref()
            .and_then(|slot| new_item(slot, "__ghost".into(), point, s.options.min_scale, s.options.max_scale))
            .map(|item| {
                let (lo, hi, t) = bounds(&item, doc.origin, &cat);
                let ok = matches!(item, EditableItem::Decal(_)) || box_fits(&world.world, lo, hi, t);
                box_lines(&mut gizmos, lo, hi, t, if ok { teal } else { Color::srgb(1.0, 0.45, 0.4) });
                ok
            });
        let hover = fits.map(|ok| (point, ok));
        if s.hover != hover {
            s.hover = hover;
        }
        // Left click places; held, it drags a row at the grid step (props and foliage).
        if !mouse.pressed(MouseButton::Left) {
            s.drag_last = None;
        }
        // A ground brush paints: stamps every ~40 % of its width while the button is held.
        let brush = slot.as_ref().and_then(|sl| match &sl.tool {
            PlaceTool::Decal(id) if s.decals.is_ground(id) => Some(sl.dims.map_or(3.0, |d| d[0]) * 0.4),
            _ => None,
        });
        let drag_step = brush.unwrap_or(s.options.position_snap_m.max(0.25));
        let row_on = brush.is_some()
            || slot
                .as_ref()
                .is_some_and(|sl| matches!(sl.tool, PlaceTool::Prop(_) | PlaceTool::Hedge | PlaceTool::Bush));
        let place = mouse.just_pressed(MouseButton::Left)
            || (row_on
                && mouse.pressed(MouseButton::Left)
                && s.drag_last.is_some_and(|last| crate::build_hotbar::row_step_due(last, point, drag_step)));
        if place && let Some(slot) = slot {
            let id = s.next_id("item");
            if let Some(mut item) = new_item(&slot, id.clone(), point, s.options.min_scale, s.options.max_scale) {
                if let EditableItem::Decal(d) = &mut item {
                    d.normal = s.cursor_normal;
                    if brush.is_some() {
                        // Each stamp of a stroke turns a little, so the paint does not repeat.
                        d.yaw_deg = (d.yaw_deg + (s.version % 12) as f64 * 31.0).rem_euclid(360.0);
                    }
                }
                s.command(EditCommand::Add(item));
                s.selected = Some(id);
                s.drag_last = Some(point);
                if fits == Some(false) {
                    s.status = "Placed into something solid · Ctrl+Z to undo".into();
                }
            }
        }
    }
    // Left click selects (with no slot placing); middle click copies the item into the active hotbar slot.
    let copy = mouse.just_pressed(MouseButton::Middle);
    if (s.placement.is_none() && mouse.just_pressed(MouseButton::Left) && s.drag.is_none()) || copy {
        let wall = world.world.raycast(ray.origin, dir, 500.).map_or(500., |(d, _)| d + 0.08);
        let mut nearest = None;
        for item in doc.items() {
            if !shown(&item, asset_mode.as_deref()) {
                continue;
            }
            let (lo, hi, t) = bounds(&item, doc.origin, &cat);
            let inverse = t.to_matrix().inverse();
            let from = inverse.transform_point3(ray.origin);
            let direction = inverse.transform_vector3(dir);
            let distance = if let EditableItem::Prop(row) = &item {
                let key = (row.prop_id.clone(), row.lootable);
                if !s.shapes.contains_key(&key) {
                    let mut one = doc.clone();
                    one.origin = [0.; 3];
                    let mut r = row.clone();
                    r.id = "probe".into();
                    r.position = [0.; 3];
                    r.yaw_deg = 0.;
                    r.tilt_deg = None;
                    r.scale = 1.;
                    r.mode = "all".into();
                    one.instances = vec![r];
                    if let Ok(shapes) = instantiate_props(crate::config::assets_root(), &cat, &one, None) {
                        s.shapes.insert(key.clone(), shapes);
                    }
                }
                s.shapes.get(&key).and_then(|shapes| {
                    shapes.iter().filter_map(|v| ray_hull(from, direction, v)).min_by(f32::total_cmp)
                })
            } else {
                ray_box(from, direction, lo, hi)
            };
            if let Some(d) = distance
                && d <= wall
                && nearest.as_ref().is_none_or(|(old, _): &(f32, String)| d < *old)
            {
                nearest = Some((d, item.id().to_string()))
            }
        }
        if copy {
            if let Some(item) = nearest.and_then(|(_, id)| doc.item(&id)) {
                let slot = slot_from_item(&item);
                let i = s.hotbar.active;
                s.status = format!("Copied {} into slot {}", slot.label(), i + 1);
                s.hotbar.assign(i, slot);
                s.follow_slot();
            }
        } else if keys.any_pressed([KeyCode::ControlLeft, KeyCode::ControlRight]) {
            // Ctrl+click adds to (or takes from) the selection.
            if let Some((_, id)) = nearest {
                if s.selected.as_deref() == Some(id.as_str()) {
                    s.selected = (!s.extra.is_empty()).then(|| s.extra.remove(0));
                } else if let Some(i) = s.extra.iter().position(|e| *e == id) {
                    s.extra.remove(i);
                } else if s.selected.is_none() {
                    s.selected = Some(id);
                } else {
                    s.extra.push(id);
                }
            }
        } else {
            s.selected = nearest.map(|(_, id)| id);
            s.extra.clear();
        }
        s.ui_revision += 1;
    }
}

fn ray_hull(from: Vec3, dir: Vec3, hull: &ConvexVolume) -> Option<f32> {
    let mut near = 0f32;
    let mut far = f32::INFINITY;
    for p in &hull.planes {
        let n = Vec3::new(p[0] as f32, p[1] as f32, p[2] as f32);
        let distance = p[3] as f32 - n.dot(from);
        let denominator = n.dot(dir);
        if denominator.abs() < 1e-7 {
            if distance < 0. {
                return None;
            }
        } else {
            let t = distance / denominator;
            if denominator < 0. {
                near = near.max(t)
            } else {
                far = far.min(t)
            }
            if near > far {
                return None;
            }
        }
    }
    Some(near)
}

fn hide_game_ui(
    a: Res<EditorActive>,
    mut s: ResMut<EditorState>,
    mut nodes: Query<(Entity, &mut Node), (Without<ChildOf>, Without<crate::build_editor_ui::EditorUiRoot>)>,
) {
    for (e, mut n) in &mut nodes {
        if a.0 {
            s.hidden_ui.entry(e).or_insert(n.display);
            n.display = Display::None;
        } else if let Some(display) = s.hidden_ui.remove(&e) {
            n.display = display;
        }
    }
}
