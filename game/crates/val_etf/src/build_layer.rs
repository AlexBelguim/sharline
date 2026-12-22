//! The placements layer every map has (DIRECTION_LOG 55, `design/systems/BUILDER_MODE.md`) in the game: loading it
//! with a code-built map ([`apply_code_layer`], from `showhome_v3::load`, so the host, the clients and capture read
//! the same files), drawing its blockout pieces ([`render_blockouts`]) and the ghosts of a proposal
//! ([`render_ghosts`]: added green, changed yellow, removed red), and the proposals panel over a capture picture.
//! The data and the collision are `vetf_sim::build_mode` (`layer`, `blockout`); the editor is `build_editor`.
use crate::build_editor::{BuilderTab, EditorActive, EditorState};
use crate::{AppState, config::CurrentLevel, showhome_v3::CurrentV3Preview};
use bevy::asset::RenderAssetUsages;
use bevy::light::NotShadowCaster;
use bevy::mesh::{Indices, PrimitiveTopology};
use bevy::prelude::*;
use std::collections::HashMap;
use std::ops::Range;
use vetf_sim::build_mode::collision::design_to_bevy_matrix;
use vetf_sim::build_mode::{
    BlockoutPiece, BuilderData, EditableItem, Placements, PropCatalog, ProposalChange, ProposalKind, compare_proposal,
    layer,
};
use vetf_sim::level::Level;

/// The layer the current level was built with (a code-built map's: `maps/<map>/placements.ron`). An authored map
/// (Showhome v3, Wervik) reads its own build-mode file in its loader; then `authored` and no `doc`.
#[derive(Resource, Clone, Debug, Default, PartialEq)]
pub struct MapLayer {
    /// The level's name (the layer is drawn only while that level is the current one).
    pub level: String,
    /// The layer's map id (its folder).
    pub map: String,
    pub doc: Option<Placements>,
    /// What the layer added to the level: its brushes (so the level's box renderer leaves them to the blockout
    /// meshes) and its spawns, both at the end of their lists.
    pub brushes: Range<usize>,
    pub spawns: Range<usize>,
    pub authored: bool,
    /// The map's base layer (DIRECTION_LOG 63-64: its dressing files, merged), under `doc`. Its brushes and spawns
    /// are the first of `brushes` and `spawns`.
    pub base: Option<Placements>,
    /// The kit pieces of both layers as placed (settings complete, on the ground): what [`render_kit`] draws.
    pub kit: Vec<vetf_sim::kit::PlacedPiece>,
    /// Every solid of those pieces with its stable id, material and brush (the breakable glass finds a pane by it).
    pub kit_solids: Vec<layer::KitSolidRef>,
    /// What was wrong with the kit pieces (an id the kit does not have yet, a setting out of range).
    pub kit_problems: Vec<String>,
    /// What each placement rule of the layers did (MAP_KIT.md phase 4), and its outline on the ground: what the
    /// builder draws of the rules ([`crate::build_rules`]).
    pub rules: Vec<vetf_sim::kit::rules::RuleReport>,
    pub rule_outlines: Vec<crate::build_rules::RuleOutline>,
    /// The map's weather and place, from its dressing's header (`env`): what the kit pieces are built for.
    pub env: vetf_sim::kit::Env,
    /// The dressing files did not load (the level has the last dressing that did, or none).
    pub dressing_error: Option<String>,
}

impl MapLayer {
    /// What a picture of this layer shows but should not (a capture job's report lists it).
    pub fn warnings(&self) -> Vec<String> {
        let dressing = self.dressing_error.iter().map(|e| format!("the dressing did not load: {e}"));
        dressing.chain(self.kit_problems.iter().map(|p| format!("kit: {p}"))).collect()
    }
}

/// The palette, the shapes and the ghost colours (`builder.ron`), read with the level (so a changed file shows with
/// the next level, and in the next capture picture).
#[derive(Resource, Clone, Debug)]
pub struct Palette(pub BuilderData);

impl Default for Palette {
    fn default() -> Self {
        Self(BuilderData::load(crate::config::assets_root()))
    }
}

/// Which layer a level loads with: the user's saved file, or (capture) the file with the proposal's pending changes
/// accepted. A capture job may name another layer file to stand in for the saved one (read only: a picture of a
/// proposal against a layer that is not saved).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum LayerChoice {
    #[default]
    Saved,
    ProposalApplied(Option<std::path::PathBuf>),
}

/// A proposal against the layer on screen: its ghosts in the scene and (capture) its panel.
#[derive(Resource, Clone, Debug, Default)]
pub struct ProposalView {
    /// The ghosts are drawn.
    pub show: bool,
    /// Capture: set with the level, not by the editor.
    pub pinned: bool,
    /// Capture: the PROPOSALS panel over the picture too.
    pub panel: bool,
    /// The proposal file (relative to the game folder).
    pub file: String,
    pub origin: [f64; 3],
    pub changes: Vec<ProposalChange>,
    /// Bumped when the changes change (the ghosts follow it).
    pub rev: u64,
    /// Capture: the change a `focus` shot frames, drawn with an outline (`builder.ron` `frame`), and how far the
    /// camera is from it (the outline's thickness follows).
    pub focus: Option<(String, f32)>,
}

impl ProposalView {
    /// The changes `proposal` makes to `current` (both full layer documents).
    pub fn of(current: &Placements, proposal: &Placements, file: String) -> Result<Self, String> {
        let changes = compare_proposal(current, proposal).map_err(|e| e.to_string())?;
        Ok(Self { file, origin: current.origin, changes, ..default() })
    }
}

/// A path for the screen and the log: relative to the game folder.
pub fn shown_path(path: &std::path::Path) -> String {
    let game = crate::config::assets_root().parent().map(std::path::Path::to_path_buf).unwrap_or_default();
    path.strip_prefix(&game).unwrap_or(path).to_string_lossy().replace('\\', "/")
}

/// Put map `map`'s layer on its code-built `level` (nothing for an authored map or a map with no file). With
/// [`LayerChoice::ProposalApplied`] the proposal's pending changes are accepted first, and its view comes back for
/// the ghosts. A file that does not load is an error (the caller loads the map without it).
pub fn apply_code_layer(
    map: &str,
    level: &mut Level,
    choice: LayerChoice,
) -> Result<(MapLayer, Option<ProposalView>), String> {
    let root = crate::config::assets_root();
    let n = (level.world.brushes.len(), level.spawns.len());
    let mut out = MapLayer { level: level.name.clone(), brushes: n.0..n.0, spawns: n.1..n.1, ..default() };
    let Some(paths) = layer::layer_paths(root, map) else { return Ok((out, None)) };
    out.map = paths.map.clone();
    if paths.authored {
        out.authored = true;
        return Ok((out, None));
    }
    let base = match &choice {
        LayerChoice::ProposalApplied(Some(base)) => base.clone(),
        _ => paths.user.clone(),
    };
    let user = layer::load_file(&base, false).map_err(|e| e.to_string())?;
    // the map's own base layer: a file that does not load is said in the log and left out, the map still loads
    let mut dressing_error = None;
    let dressing = layer::load_base(root, &paths.map).unwrap_or_else(|e| {
        error!("{map}: the dressing does not load ({e}); the map loads without it");
        dressing_error = Some(e.to_string());
        None
    });
    let mut view = None;
    let doc = match choice {
        LayerChoice::Saved => user,
        LayerChoice::ProposalApplied(_) => match layer::load_file(&paths.proposal, false).map_err(|e| e.to_string())? {
            Some(proposal) => {
                let current = user.unwrap_or_else(|| Placements::empty(paths.map.clone()));
                view = Some(ProposalView::of(&current, &proposal, shown_path(&paths.proposal))?);
                Some(layer::with_proposal_applied(&current, &proposal).map_err(|e| e.to_string())?)
            }
            None => user,
        },
    };
    if doc.is_some() || dressing.is_some() {
        let data = BuilderData::load(root);
        let put = put_layers(level, dressing.as_ref(), doc.as_ref(), &data)?;
        info!(
            "{map}: dressing {} kit pieces; placements layer {} ({} blockout pieces, {} props); {} layer spawns",
            dressing.as_ref().map_or(0, |d| d.pieces.len()),
            shown_path(&base),
            doc.as_ref().map_or(0, |d| d.blockouts.len()),
            doc.as_ref().map_or(0, |d| d.instances.len()),
            put.spawns.len()
        );
        for p in &put.kit_problems {
            warn!("{map}: kit: {p}");
        }
        out = MapLayer { map: out.map, ..put };
    }
    out.doc = doc;
    out.base = dressing;
    out.dressing_error = dressing_error;
    Ok((out, view))
}

/// Put a map's two layers on `level`: its base layer (the dressing), then the builder's document. The brushes and
/// spawns they add are the end of the level's lists. (`map`, `doc` and `base` of the result are the caller's.)
pub fn put_layers(
    level: &mut Level,
    base: Option<&Placements>,
    doc: Option<&Placements>,
    data: &BuilderData,
) -> Result<MapLayer, String> {
    let root = crate::config::assets_root();
    let n = (level.world.brushes.len(), level.spawns.len());
    let mut out = MapLayer { level: level.name.clone(), ..default() };
    for layer_doc in [base, doc].into_iter().flatten() {
        let applied = layer::apply_to_level(level, layer_doc, data, root).map_err(|e| e.to_string())?;
        if !applied.skipped_spawns.is_empty() {
            warn!("{}: layer spawns with no room or ground, left out: {:?}", level.name, applied.skipped_spawns);
        }
        if let Some(env) = &layer_doc.env {
            out.env = env.clone();
        }
        out.kit.extend(applied.kit);
        out.kit_solids.extend(applied.kit_solids);
        if !applied.rules.is_empty() {
            // (the probe is the catalog's; with no catalog there are no rules either)
            if let Ok(catalog) = vetf_sim::kit::Catalog::try_load(root) {
                let probe = catalog.kit.ground_probe_m;
                out.rule_outlines.extend(crate::build_rules::outlines(level, layer_doc.origin, &applied.rules, probe));
            }
            out.rules.extend(applied.rules);
        }
        out.kit_problems
            .extend(applied.kit_problems.iter().map(|p| format!("{} ({}): {}", p.item_id, p.code, p.message)));
    }
    out.brushes = n.0..level.world.brushes.len();
    out.spawns = n.1..level.spawns.len();
    Ok(out)
}

/// `level` (the current level, with `old`'s layer in it) with `doc` in place of that layer: the brushes and spawns
/// `old` added come out, the base layer's (as `old` has it) and `doc`'s go in. The doors and machinery the level shares stay (a clone keeps them). `None`
/// when `old`'s brushes are not the end of the list (then rebuild the map from its code).
pub fn swap_layer(
    level: &Level,
    old: &MapLayer,
    doc: &Placements,
    data: &BuilderData,
) -> Option<Result<(Level, MapLayer), String>> {
    if old.level != level.name
        || old.brushes.end != level.world.brushes.len()
        || old.spawns.end != level.spawns.len()
        || old.brushes.start > old.brushes.end
    {
        return None;
    }
    let mut next = level.clone();
    let indexed = next.world.indexed();
    next.world.brushes.truncate(old.brushes.start);
    next.spawns.truncate(old.spawns.start);
    let result = put_layers(&mut next, old.base.as_ref(), Some(doc), data);
    if indexed {
        next.world.build_index();
    }
    Some(result.map(|put| {
        let layer = MapLayer { map: old.map.clone(), doc: Some(doc.clone()), base: old.base.clone(), ..put };
        (next, layer)
    }))
}

/// A capture session's live reload (`dev_reload::scope`): the map's dressing files read again and put on the level
/// on screen in place of the old ones. The level itself stays (no respawn, no loading wait) and [`render_kit`]
/// rebuilds only the chunks whose pieces changed. `Ok(false)`: no level with a layer is on screen.
pub fn reload_dressing(world: &mut World) -> Result<bool, String> {
    let (Some(level), Some(old)) = (world.get_resource::<CurrentLevel>(), world.get_resource::<MapLayer>()) else {
        return Ok(false);
    };
    if old.level != level.0.name || old.authored || old.map.is_empty() {
        return Ok(false);
    }
    let root = crate::config::assets_root();
    let base = match layer::load_base(root, &old.map) {
        Ok(b) => b,
        Err(e) => {
            // a file half written or wrong: the picture keeps the last dressing that loaded, and says so
            error!("{}: the dressing does not load ({e}); the last one stays", old.map);
            let kept = MapLayer { dressing_error: Some(e.to_string()), ..old.clone() };
            world.insert_resource(kept);
            return Ok(true);
        }
    };
    let data = BuilderData::load(root);
    let mut next = (*level.0).clone();
    if old.brushes.end != next.world.brushes.len() || old.spawns.end != next.spawns.len() {
        return Err("the layer's solids are not the level's last".into());
    }
    let indexed = next.world.indexed();
    next.world.brushes.truncate(old.brushes.start);
    next.spawns.truncate(old.spawns.start);
    let put = put_layers(&mut next, base.as_ref(), old.doc.as_ref(), &data)?;
    if indexed {
        next.world.build_index();
    }
    let layer = MapLayer { map: old.map.clone(), doc: old.doc.clone(), base, authored: false, ..put };
    for p in &layer.kit_problems {
        warn!("{}: kit: {p}", layer.map);
    }
    world.insert_resource(CurrentLevel(std::sync::Arc::new(next)));
    world.insert_resource(layer);
    Ok(true)
}

pub struct BuildLayerPlugin;

impl Plugin for BuildLayerPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<ProposalView>()
            .init_resource::<Palette>()
            .init_resource::<KitView>()
            .add_systems(OnEnter(AppState::InGame), forget_kit_chunks)
            .add_systems(
                Update,
                (sync_view, render_blockouts, render_kit, pose_kit_movers, render_ghosts, capture_panel)
                    .chain()
                    .run_if(in_state(AppState::InGame)),
            );
    }
}

// ------------------------------------------------------------------------------------------------- the meshes

/// A blockout piece's mesh in its local design frame (draw it under [`piece_transform`]): every solid's faces,
/// flat shaded.
pub fn blockout_mesh(piece: &BlockoutPiece) -> Mesh {
    let mut positions: Vec<[f32; 3]> = Vec::new();
    let mut normals: Vec<[f32; 3]> = Vec::new();
    let mut indices: Vec<u32> = Vec::new();
    for solid in piece.solids() {
        for face in &solid.faces {
            let v = |i: usize| Vec3::from_array(solid.vertices[face[i]].map(|x| x as f32));
            let n = (v(1) - v(0)).cross(v(2) - v(0)).normalize_or_zero();
            let base = positions.len() as u32;
            for k in 0..face.len() {
                positions.push(v(k).to_array());
                normals.push(n.to_array());
            }
            for k in 1..face.len() as u32 - 1 {
                indices.extend_from_slice(&[base, base + k, base + k + 1]);
            }
        }
    }
    let uvs = vec![[0.0f32, 0.0]; positions.len()];
    Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::default())
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
        .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, uvs)
        .with_inserted_indices(Indices::U32(indices))
}

/// A piece's local design frame to the Bevy world, in a document whose origin is `origin`.
pub fn piece_transform(piece: &BlockoutPiece, origin: [f64; 3]) -> Transform {
    let m = design_to_bevy_matrix(origin) * piece.design_matrix();
    Transform::from_matrix(Mat4::from_cols_array(&m.to_cols_array().map(|v| v as f32)))
}

/// The blockout pieces to draw now, with their document's origin: the editor's working copy while it edits this
/// level, else the code-built map's layer, else the authored map's own placements (in its mode).
fn pieces_now(
    level: &str,
    editor: Option<&EditorState>,
    layer: Option<&MapLayer>,
    preview: Option<&CurrentV3Preview>,
) -> (Vec<BlockoutPiece>, [f64; 3]) {
    if let Some(s) = editor
        && s.map_name() == level
        && let Some(doc) = s.document()
    {
        let mode = s.asset_mode.as_deref();
        return (doc.blockouts.iter().filter(|p| p.in_mode(mode)).cloned().collect(), doc.origin);
    }
    // a code-built map: its dressing's blockouts (prefabs bring walls and decks) and then the user's layer's; both are
    // in the map's design frame
    if let Some(l) = layer.filter(|l| l.level == level && !l.authored)
        && (l.doc.is_some() || l.base.as_ref().is_some_and(|b| !b.blockouts.is_empty()))
    {
        let mut pieces: Vec<BlockoutPiece> = l.base.iter().flat_map(|b| b.blockouts.iter().cloned()).collect();
        pieces.extend(l.doc.iter().flat_map(|d| d.blockouts.iter().cloned()));
        return (pieces, [0.0; 3]);
    }
    if let Some(p) = preview.filter(|p| p.0.level.name == level) {
        let mode = Some(p.0.asset_mode.as_str());
        let pieces = p.0.placements.blockouts.iter().filter(|b| b.in_mode(mode)).cloned().collect();
        return (pieces, p.0.placements.origin);
    }
    (Vec::new(), [0.0; 3])
}

/// A drawn blockout piece (its id, for the inspector in a debugger).
#[derive(Component)]
#[allow(dead_code)]
pub struct BlockoutView(pub String);

/// Draw the blockout pieces of the level: a mesh per piece in its paint (`builder.ron`), redrawn when it changes.
#[allow(clippy::too_many_arguments)]
fn render_blockouts(
    mut commands: Commands,
    level: Option<Res<CurrentLevel>>,
    layer: Option<Res<MapLayer>>,
    preview: Option<Res<CurrentV3Preview>>,
    editor: Option<Res<EditorState>>,
    palette: Res<Palette>,
    alive: Query<(), With<BlockoutView>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut drawn: Local<HashMap<String, (BlockoutPiece, [f64; 3], Entity)>>,
    mut paints: Local<HashMap<String, Handle<StandardMaterial>>>,
) {
    let Some(level) = level else { return };
    let (pieces, origin) = pieces_now(&level.0.name, editor.as_deref(), layer.as_deref(), preview.as_deref());
    let data = &palette.0;
    if palette.is_changed() {
        paints.clear();
        drawn.retain(|_, (_, _, e)| {
            commands.entity(*e).try_despawn();
            false
        });
    }
    let want: HashMap<&str, &BlockoutPiece> = pieces.iter().map(|p| (p.id.as_str(), p)).collect();
    drawn.retain(|id, (piece, o, e)| {
        let keep = alive.contains(*e) && want.get(id.as_str()).is_some_and(|p| *p == piece && *o == origin);
        if !keep && alive.contains(*e) {
            commands.entity(*e).despawn();
        }
        keep
    });
    for piece in &pieces {
        if drawn.contains_key(&piece.id) {
            continue;
        }
        let paint = data.paint(&piece.paint);
        let material = paints
            .entry(paint.name.clone())
            .or_insert_with(|| {
                let (r, g, b) = paint.color;
                materials.add(StandardMaterial {
                    base_color: Color::srgb(r, g, b),
                    perceptual_roughness: paint.roughness,
                    ..default()
                })
            })
            .clone();
        let e = commands
            .spawn((
                Name::new(format!("Blockout {}", piece.id)),
                BlockoutView(piece.id.clone()),
                Mesh3d(meshes.add(blockout_mesh(piece))),
                MeshMaterial3d(material),
                piece_transform(piece, origin),
                DespawnOnExit(AppState::InGame),
            ))
            .id();
        drawn.insert(piece.id.clone(), (piece.clone(), origin, e));
    }
}

// ------------------------------------------------------------------------------------------------- the kit pieces

/// The kit pieces on screen (DIRECTION_LOG 63; `design/systems/MAP_KIT.md` 1.4): one mesh per paint per chunk, in
/// the maps' cel material. The built pieces (`draw.cache`) live across levels and reloads.
#[derive(Resource, Default)]
pub struct KitView {
    pub draw: vetf_art::kit::draw::KitDraw,
    /// The level the chunks were built for.
    level: String,
    entities: HashMap<(i32, i32), Vec<Entity>>,
    paints: HashMap<vetf_art::harbour::Paint, Handle<vetf_art::harbour::CelMaterial>>,
    /// The moving parts' entities (pieces with a `mover` id): drawn one by one, not in a chunk.
    movers: Vec<Entity>,
    /// How many chunks the last change rebuilt (a one-piece edit rebuilds one).
    pub last_rebuilt: usize,
}

/// A drawn chunk of kit pieces.
#[derive(Component)]
pub struct KitChunk;

/// A kit piece that moves (its `mover` setting names the map's mover that drives it): its mesh is built where it
/// was placed, and [`pose_kit_movers`] moves the entity from there each frame.
#[derive(Component)]
pub struct KitMover {
    /// The piece's `mover` id.
    pub id: String,
    /// The piece's pivot as placed, in the world.
    pub pivot: Vec3,
}

/// The transform of a moving part's entity (its mesh is in the world, built where the piece was placed) at `pose`:
/// turned about the piece's pivot, then moved. No pose: where it was placed.
pub fn kit_mover_transform(pivot: Vec3, pose: Option<vetf_sim::maps::registry::KitMoverPose>) -> Transform {
    let Some(pose) = pose else { return Transform::IDENTITY };
    Transform { translation: pose.apply(pivot, Vec3::ZERO), rotation: pose.turn, scale: Vec3::ONE }
}

/// Where a map's moving part with the id `mover` is drawn at `raid`: the map's `kit_mover_pose` hook, or where it
/// was placed when the map does not drive that id.
pub fn kit_mover_at(map: &str, mover: &str, pivot: Vec3, raid: &vetf_sim::raid_clock::RaidTime) -> Transform {
    kit_mover_transform(pivot, vetf_sim::maps::kit_mover_pose(map, mover, raid))
}

/// Each frame: the moving parts stand where the map's movers are at the level's raid moment (the one its collision
/// was last posed at, so the picture and the collision agree).
fn pose_kit_movers(level: Option<Res<CurrentLevel>>, mut movers: Query<(&KitMover, &mut Transform)>) {
    let Some(level) = level else { return };
    let raid = level.0.raid_time();
    for (mover, mut transform) in &mut movers {
        let at = kit_mover_at(&level.0.name, &mover.id, mover.pivot, &raid);
        if *transform != at {
            *transform = at;
        }
    }
}

/// A new match: the old level's chunk entities are gone with it.
fn forget_kit_chunks(mut view: ResMut<KitView>) {
    view.movers.clear();
    view.draw.chunks.clear();
    view.entities.clear();
    view.paints.clear();
    view.level.clear();
}

/// Draw the level's kit pieces: when the layer changes, only the chunks whose pieces changed are rebuilt.
fn render_kit(
    server: Res<AssetServer>,
    pods: Option<Res<crate::campaign::pods::PodAssets>>,
    mut commands: Commands,
    level: Option<Res<CurrentLevel>>,
    layer: Option<Res<MapLayer>>,
    mut view: ResMut<KitView>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: Option<ResMut<Assets<vetf_art::harbour::CelMaterial>>>,
) {
    let (Some(level), Some(layer)) = (level, layer) else { return };
    let ours = layer.level == level.0.name;
    if !layer.is_changed() && view.level == level.0.name {
        return;
    }
    view.level = level.0.name.clone();
    let empty = Vec::new();
    let placed = if ours { &layer.kit } else { &empty };
    if placed.is_empty() && view.draw.chunks.is_empty() && view.movers.is_empty() {
        return;
    }
    let Some(materials) = materials.as_mut() else { return };
    let root = crate::config::assets_root();
    let catalog = vetf_sim::kit::Catalog::load(root);
    let kit = vetf_art::kit::shared();
    let view = &mut *view;
    // the moving parts are drawn one by one; the rest by chunk
    let (moving, still): (Vec<_>, Vec<_>) = placed.iter().cloned().partition(|p| p.mover().is_some());
    let cel = vetf_art::harbour::HarbourArtData::load().cel.uniform();
    for e in view.movers.drain(..) {
        commands.entity(e).try_despawn();
    }
    for piece in &moving {
        let (mesh, pivot) = view.draw.piece_alone(piece, &kit, &catalog, &layer.env);
        let id = piece.mover().unwrap_or_default().to_string();
        for (paint, mesh) in mesh.into_meshes() {
            let material = view
                .paints
                .entry(paint)
                .or_insert_with(|| materials.add(vetf_art::harbour::material(paint, cel)))
                .clone();
            let e = commands.spawn((
                Name::new(format!("Kit mover {} {paint:?}", piece.id)),
                KitMover { id: id.clone(), pivot },
                Mesh3d(meshes.add(mesh)),
                MeshMaterial3d(material),
                Transform::default(),
                DespawnOnExit(AppState::InGame),
            ));
            view.movers.push(e.id());
        }
    }
    // Imported props have their own PBR primitives. Retire their roots with the unbatched movers.
    let mut still = still;
    still.retain(|p| {
        if p.drawn.as_deref() == Some("drop_pod")
            && let Some(a) = pods.as_ref()
        {
            view.movers.push(crate::campaign::pods::placed_pod(
                &mut commands,
                a,
                p.design_matrix().as_mat4(),
                p.settings.num("hatch"),
            ));
            return false;
        }
        if p.drawn.as_deref() != Some("beam_pad") {
            return true;
        }
        use vetf_sim::campaign::props::LOCK_X;
        // The kit already centres its footprint. The campaign instead places the lock point.
        let base = p.design_matrix().as_mat4() * Mat4::from_translation(Vec3::X * (LOCK_X - p.size[0] * 0.5));
        let root = commands
            .spawn((crate::campaign::props::uplink(&server, base, p.seed), DespawnOnExit(AppState::InGame)))
            .id();
        view.movers.push(root);
        false
    });
    let placed = &still;
    let diff = view.draw.update(placed, &kit, &catalog, &layer.env);
    view.last_rebuilt = diff.rebuilt.len();
    for c in diff.removed.iter().chain(&diff.rebuilt) {
        for e in view.entities.remove(c).unwrap_or_default() {
            commands.entity(e).try_despawn();
        }
    }
    if diff.is_empty() {
        return;
    }
    for c in &diff.rebuilt {
        let Some(chunk) = view.draw.chunks.get(c) else { continue };
        let mut spawned = Vec::new();
        for (paint, mesh) in chunk.mesh.clone().into_meshes() {
            let material = view
                .paints
                .entry(paint)
                .or_insert_with(|| materials.add(vetf_art::harbour::material(paint, cel)))
                .clone();
            let mut e = commands.spawn((
                Name::new(format!("Kit chunk {} {} {paint:?}", c.0, c.1)),
                KitChunk,
                Mesh3d(meshes.add(mesh)),
                MeshMaterial3d(material),
                Transform::default(),
                DespawnOnExit(AppState::InGame),
            ));
            if paint.emissive() != LinearRgba::BLACK {
                e.insert(NotShadowCaster);
            }
            spawned.push(e.id());
        }
        view.entities.insert(*c, spawned);
    }
    debug!(
        "kit: {} chunks rebuilt, {} removed, {} triangles",
        diff.rebuilt.len(),
        diff.removed.len(),
        view.draw.triangles()
    );
}

// ------------------------------------------------------------------------------------------------- boxes, framing

/// An item as a box: its transform (Bevy) and the box's local corners. A blockout piece's is its `dimensions_m`
/// round its ground-centre pivot; anything else's is the editor's selection box.
pub fn item_box(item: &EditableItem, origin: [f64; 3], catalog: &PropCatalog) -> (Transform, Vec3, Vec3) {
    match item {
        EditableItem::Blockout(p) => {
            let [w, d, h] = p.dimensions_m.map(|v| v as f32);
            (piece_transform(p, origin), Vec3::new(-w / 2.0, -d / 2.0, 0.0), Vec3::new(w / 2.0, d / 2.0, h))
        }
        other => {
            let (lo, hi, t) = crate::build_editor::bounds(other, origin, catalog);
            (t, lo, hi)
        }
    }
}

/// The item a change shows: the proposed one (added, changed) or the one it removes.
pub fn change_item(c: &ProposalChange) -> Option<&EditableItem> {
    match c.kind {
        ProposalKind::Removed => c.current.as_ref(),
        _ => c.proposed.as_ref(),
    }
}

/// A box's eight corners in the world.
pub fn box_corners(t: &Transform, lo: Vec3, hi: Vec3) -> [Vec3; 8] {
    std::array::from_fn(|i| {
        let p = Vec3::new(
            if i & 1 == 0 { lo.x } else { hi.x },
            if i & 2 == 0 { lo.y } else { hi.y },
            if i & 4 == 0 { lo.z } else { hi.z },
        );
        t.transform_point(p)
    })
}

/// Where a capture camera stands to show one box (Bevy frame).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Framed {
    pub eye: Vec3,
    pub target: Vec3,
    /// The share of the box's sample points in plain sight from `eye`.
    pub seen: f32,
    pub heading_deg: f32,
    pub pitch_deg: f32,
}

/// Find a camera place for the box `(t, lo, hi)` (`builder.ron` `frame`): it fills `fill` of a picture `vfov`
/// (radians) high, and nothing that stops a bullet in `world` stands between the camera and the box. Pitches lowest
/// first, then distances, then headings; the first place that sees `min_visible` of the box wins, else the best.
pub fn frame_box(
    world: &vetf_sim::movement::collision::CollisionWorld,
    t: &Transform,
    lo: Vec3,
    hi: Vec3,
    vfov: f32,
    fill: f32,
    rules: &vetf_sim::build_mode::FrameRules,
) -> Framed {
    let corners = box_corners(t, lo, hi);
    let centre = t.transform_point((lo + hi) * 0.5);
    let (wmin, wmax) =
        corners.iter().fold((Vec3::splat(f32::MAX), Vec3::splat(f32::MIN)), |(a, b), p| (a.min(*p), b.max(*p)));
    let radius = corners.iter().map(|p| p.distance(centre)).fold(0.5, f32::max);
    let base = (radius / (fill * vfov * 0.5).tan().max(1e-3)).max(rules.min_distance_m);
    // the box's corners (a little in), its middle and the middles of its faces
    let mid = (lo + hi) * 0.5;
    let mut samples: Vec<Vec3> = corners.iter().map(|p| p.lerp(centre, 0.12)).collect();
    samples.push(centre);
    for axis in 0..3 {
        for end in [lo[axis], hi[axis]] {
            let mut p = mid;
            p[axis] = end;
            samples.push(t.transform_point(p).lerp(centre, 0.05));
        }
    }
    let margin = Vec3::splat(0.15);
    let visible = |eye: Vec3, s: Vec3| {
        let to = s - eye;
        let len = to.length();
        if len < 1e-3 {
            return true;
        }
        let dir = to / len;
        match world.raycast(eye, dir, len) {
            None => true,
            // the box itself (it may be in the collision) does not hide it
            Some((d, _)) => {
                let hit = eye + dir * d;
                d >= len - 0.05 || (hit.cmpge(wmin - margin).all() && hit.cmple(wmax + margin).all())
            }
        }
    };
    let c = rules.eye_clearance_m;
    let clear = |eye: Vec3| {
        !world.solid_at(eye)
            && [Vec3::X, Vec3::NEG_X, Vec3::Y, Vec3::NEG_Y, Vec3::Z, Vec3::NEG_Z]
                .iter()
                .all(|d| !world.solid_at(eye + *d * c))
    };
    let mut best: Option<Framed> = None;
    for &pitch in &rules.pitches_deg {
        for &scale in &rules.distances {
            for &heading in &rules.headings_deg {
                let (h, p) = (heading.to_radians(), pitch.to_radians());
                let look = Vec3::new(h.sin() * p.cos(), -p.sin(), -h.cos() * p.cos());
                let eye = centre - look * base * scale;
                if !clear(eye) {
                    continue;
                }
                let seen = samples.iter().filter(|s| visible(eye, **s)).count() as f32 / samples.len() as f32;
                let f = Framed { eye, target: centre, seen, heading_deg: heading, pitch_deg: pitch };
                if seen >= rules.min_visible {
                    return f;
                }
                if best.is_none_or(|b| seen > b.seen) {
                    best = Some(f);
                }
            }
        }
    }
    // nothing clear: straight above, as high as the farthest try
    best.unwrap_or(Framed {
        eye: centre
            + Vec3::new(0.0, 1.0, 0.01).normalize() * base * rules.distances.iter().copied().fold(1.0, f32::max),
        target: centre,
        seen: 0.0,
        heading_deg: 0.0,
        pitch_deg: 89.0,
    })
}

/// The pending change a focus shot frames: the one called `id`, else the first pending one.
pub fn focus_change<'a>(changes: &'a [ProposalChange], id: Option<&str>) -> Option<&'a ProposalChange> {
    let mut pending = changes.iter().filter(|c| c.resolution.is_none());
    match id {
        Some(id) => pending.find(|c| c.id == id),
        None => pending.next(),
    }
}

// ------------------------------------------------------------------------------------------------- the ghosts

/// The editor's proposal into the view while the PROPOSALS tab is open (capture pins its own).
fn sync_view(active: Option<Res<EditorActive>>, editor: Option<Res<EditorState>>, mut view: ResMut<ProposalView>) {
    if view.pinned {
        return;
    }
    let show = active.is_some_and(|a| a.0) && editor.as_ref().is_some_and(|s| s.tab == BuilderTab::Proposals);
    if !show {
        if view.show {
            view.show = false;
            view.rev += 1;
        }
        return;
    }
    let Some(s) = editor else { return };
    let changes = s.proposal_changes();
    let origin = s.document().map_or([0.0; 3], |d| d.origin);
    if !view.show || view.changes != changes || view.origin != origin {
        view.show = true;
        view.changes = changes;
        view.origin = origin;
        view.file = s.proposal_file();
        view.rev += 1;
    }
}

#[derive(Component)]
pub struct ProposalGhost;

/// The proposal's pending changes in the scene: an added item green, a changed one yellow (where it would go), a
/// removed one red (over it), each a see-through copy a little larger than the item, with a marker above it so a small
/// one shows from afar.
#[allow(clippy::too_many_arguments)]
fn render_ghosts(
    mut commands: Commands,
    view: Res<ProposalView>,
    palette: Res<Palette>,
    ghosts: Query<Entity, With<ProposalGhost>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut drawn: Local<Option<u64>>,
    mut catalog: Local<Option<Option<PropCatalog>>>,
) {
    let pending = view.changes.iter().any(|c| c.resolution.is_none());
    if *drawn == Some(view.rev) && (ghosts.iter().next().is_some() || !view.show || !pending) {
        return;
    }
    *drawn = Some(view.rev);
    for e in &ghosts {
        commands.entity(e).despawn();
    }
    if !view.show {
        return;
    }
    let g = &palette.0.ghost;
    let material = |c: (f32, f32, f32, f32), materials: &mut Assets<StandardMaterial>| {
        materials.add(StandardMaterial {
            base_color: Color::srgba(c.0, c.1, c.2, c.3),
            unlit: true,
            alpha_mode: AlphaMode::Blend,
            double_sided: true,
            cull_mode: None,
            ..default()
        })
    };
    let added = material(g.added, &mut materials);
    let changed = material(g.changed, &mut materials);
    let removed = material(g.removed, &mut materials);
    let marker = meshes.add(Cuboid::from_length(g.marker_m));
    for c in view.changes.iter().filter(|c| c.resolution.is_none()) {
        let (item, mat) = match c.kind {
            ProposalKind::Added => (c.proposed.as_ref(), added.clone()),
            ProposalKind::Changed => (c.proposed.as_ref(), changed.clone()),
            ProposalKind::Removed => (c.current.as_ref(), removed.clone()),
        };
        let Some(item) = item else { continue };
        let inflate = g.inflate_m;
        let (mesh, transform, top) = match item {
            EditableItem::Blockout(piece) => {
                let t = piece_transform(piece, view.origin);
                let [w, d, h] = piece.dimensions_m.map(|v| v as f32);
                // grown about its middle by `inflate` on every side
                let centre = Vec3::new(0.0, 0.0, h / 2.0);
                let s = Vec3::new((w + 2.0 * inflate) / w, (d + 2.0 * inflate) / d, (h + 2.0 * inflate) / h);
                let grow = Transform::from_translation(centre - centre * s).with_scale(s);
                (meshes.add(blockout_mesh(piece)), t * grow, t.transform_point(Vec3::new(0.0, 0.0, h)))
            }
            other => {
                if matches!(other, EditableItem::Prop(_)) && catalog.is_none() {
                    *catalog = Some(PropCatalog::load(&crate::config::assets_root().join("props/catalog.json")).ok());
                }
                let empty = PropCatalog { schema: 1, props: Vec::new(), extras: Default::default() };
                let cat = catalog.as_ref().and_then(Option::as_ref).unwrap_or(&empty);
                let (lo, hi, t) = crate::build_editor::bounds(other, view.origin, cat);
                let size = (hi - lo).max(Vec3::splat(0.05)) + Vec3::splat(2.0 * inflate);
                let mid = (lo + hi) / 2.0;
                let top = t.transform_point(Vec3::new(mid.x, hi.y, mid.z));
                (meshes.add(Cuboid::from_size(size)), t * Transform::from_translation(mid), top)
            }
        };
        commands.spawn((
            Name::new(format!("Proposal ghost {}", c.id)),
            ProposalGhost,
            Mesh3d(mesh),
            MeshMaterial3d(mat.clone()),
            transform,
            NotShadowCaster,
            DespawnOnExit(AppState::InGame),
        ));
        commands.spawn((
            ProposalGhost,
            Mesh3d(marker.clone()),
            MeshMaterial3d(mat),
            Transform::from_translation(top + Vec3::Y * (0.6 + g.marker_m))
                .with_rotation(Quat::from_rotation_y(std::f32::consts::FRAC_PI_4) * Quat::from_rotation_x(0.6)),
            NotShadowCaster,
            DespawnOnExit(AppState::InGame),
        ));
        // a capture focus shot's change: a bright outline round its box
        if let Some((_, dist)) = view.focus.as_ref().filter(|(id, _)| *id == c.id) {
            let empty = PropCatalog { schema: 1, props: Vec::new(), extras: Default::default() };
            let cat = catalog.as_ref().and_then(Option::as_ref).unwrap_or(&empty);
            let (t, lo, hi) = item_box(item, view.origin, cat);
            let f = &palette.0.frame;
            let w = (dist * f.outline_per_m).max(0.02);
            let (lo, hi) = (lo - Vec3::splat(inflate + w * 0.5), hi + Vec3::splat(inflate + w * 0.5));
            let (r, gr, b) = f.outline_color;
            let line = materials.add(StandardMaterial { base_color: Color::srgb(r, gr, b), unlit: true, ..default() });
            for axis in 0..3 {
                let (u, v) = ((axis + 1) % 3, (axis + 2) % 3);
                for (a, b) in [(lo[u], lo[v]), (lo[u], hi[v]), (hi[u], lo[v]), (hi[u], hi[v])] {
                    let mut p = (lo + hi) * 0.5;
                    p[u] = a;
                    p[v] = b;
                    let mut size = Vec3::splat(w);
                    size[axis] = hi[axis] - lo[axis] + w;
                    commands.spawn((
                        ProposalGhost,
                        Mesh3d(meshes.add(Cuboid::from_size(size))),
                        MeshMaterial3d(line.clone()),
                        t * Transform::from_translation(p),
                        NotShadowCaster,
                        DespawnOnExit(AppState::InGame),
                    ));
                }
            }
        }
    }
}

/// A UI root capture leaves on screen (its `hide_ui` hides every other).
#[derive(Component)]
pub struct KeepInCapture;

/// Capture: the PROPOSALS panel over the picture (`builder: (panel: true)` in a job).
fn capture_panel(
    mut commands: Commands,
    view: Res<ProposalView>,
    fonts: Option<Res<crate::ui_kit::UiFonts>>,
    roots: Query<Entity, With<KeepInCapture>>,
    cameras: Query<Entity, With<crate::render::ViewCamera>>,
    mut drawn: Local<Option<(u64, Entity)>>,
) {
    let want = view.pinned && view.panel;
    if !want {
        for e in &roots {
            commands.entity(e).despawn();
        }
        *drawn = None;
        return;
    }
    // capture renders the view camera into an image: the panel goes onto that camera, not the window's
    let Some(camera) = cameras.iter().next() else { return };
    if *drawn == Some((view.rev, camera)) && !roots.is_empty() {
        return;
    }
    let Some(fonts) = fonts else { return };
    for e in &roots {
        commands.entity(e).despawn();
    }
    *drawn = Some((view.rev, camera));
    let root = commands
        .spawn((
            KeepInCapture,
            Node { width: percent(100), height: percent(100), position_type: PositionType::Absolute, ..default() },
            GlobalZIndex(60),
            UiTargetCamera(camera),
            DespawnOnExit(AppState::InGame),
        ))
        .id();
    let panel = commands
        .spawn((
            crate::ui_kit::panel_bg(
                Node {
                    width: px(380),
                    flex_direction: FlexDirection::Column,
                    padding: UiRect::all(px(14)),
                    row_gap: px(8),
                    ..crate::ui_kit::abs(None, Some(16.), Some(16.), None)
                },
                crate::ui_kit::PANEL_SOLID,
            ),
            ChildOf(root),
        ))
        .id();
    crate::build_editor_ui::proposals_panel(&mut commands, &fonts, panel, &view.file, &view.changes, false);
}

#[cfg(test)]
mod tests {
    use super::*;
    use vetf_sim::build_mode::BlockoutShape;

    #[test]
    fn a_moving_kit_piece_is_drawn_at_its_maps_pose() {
        use vetf_sim::maps::registry::{self, KitMoverPose, MapDef};
        use vetf_sim::raid_clock::RaidTime;
        fn pose(mover: &str, raid: &RaidTime) -> Option<KitMoverPose> {
            (mover == "lift").then(|| KitMoverPose {
                offset: Vec3::Y * raid.tick as f32 * 0.01,
                turn: Quat::from_rotation_y(std::f32::consts::FRAC_PI_2),
            })
        }
        static MAP: MapDef = MapDef { id: "kit_mover_draw_test", kit_mover_pose: pose, ..MapDef::NONE };
        registry::register(&MAP);
        // the mesh is built in the world where the piece was placed: a vertex 1 m east of the pivot
        let (pivot, vertex) = (Vec3::new(10.0, 2.0, 5.0), Vec3::new(11.0, 2.0, 5.0));
        let at = kit_mover_at("kit_mover_draw_test", "lift", pivot, &RaidTime::new(300, 60.0));
        let drawn = at.transform_point(vertex);
        assert!((drawn - Vec3::new(10.0, 5.0, 4.0)).length() < 1e-4, "turned about its pivot, 3 m up: {drawn}");
        assert!((at.transform_point(pivot) - Vec3::new(10.0, 5.0, 5.0)).length() < 1e-4);
        // an id the map does not drive, or a map without the hook: where it was placed
        let raid = RaidTime::new(300, 60.0);
        assert_eq!(kit_mover_at("kit_mover_draw_test", "other", pivot, &raid), Transform::IDENTITY);
        assert_eq!(kit_mover_at("no_such_map", "lift", pivot, &raid), Transform::IDENTITY);
    }

    #[test]
    fn blockout_meshes_match_their_solids_and_turn_with_the_piece() {
        for shape in BlockoutShape::ALL {
            let mut p = BlockoutPiece::new("p", shape, [10.0, 20.0, 1.0], [3.0, 2.0, 1.5]);
            if shape == BlockoutShape::Stairs {
                p.steps = Some(5);
            }
            let mesh = blockout_mesh(&p);
            let n = mesh.count_vertices();
            let expected: usize = p.solids().iter().flat_map(|s| s.faces.iter().map(Vec::len)).sum();
            assert_eq!(n, expected, "{shape:?}");
        }
        let mut p = BlockoutPiece::new("p", BlockoutShape::Box, [10.0, 20.0, 1.0], [4.0, 2.0, 1.0]);
        p.yaw_deg = 90.0;
        let t = piece_transform(&p, [0.0; 3]);
        // the pivot: design (10, 20, 1) is Bevy (10, 1, -20)
        assert!(t.translation.distance(Vec3::new(10.0, 1.0, -20.0)) < 1e-5);
        // local +X (east at yaw 0) faces north at 90 degrees: Bevy -Z
        assert!((t.rotation * Vec3::X).distance(Vec3::NEG_Z) < 1e-5);
        // the top of the piece is up
        assert!(t.transform_point(Vec3::new(0.0, 0.0, 1.0)).distance(Vec3::new(10.0, 2.0, -20.0)) < 1e-5);
    }

    #[test]
    fn a_code_map_without_a_layer_file_is_unchanged_and_swapping_keeps_the_rest() {
        let mut level = vetf_sim::maps::by_name("harbour_yard").unwrap();
        let before = (level.world.brushes.len(), level.spawns.len());
        // the repository has no harbour_yard/placements.ron: nothing is added
        if !crate::config::assets_root().join("maps/harbour_yard/placements.ron").exists() {
            let (layer, view) = apply_code_layer("harbour_yard", &mut level, LayerChoice::Saved).unwrap();
            assert_eq!((level.world.brushes.len(), level.spawns.len()), before);
            assert!(layer.doc.is_none() && view.is_none() && layer.brushes.is_empty());
            // swap in a layer, then an empty one: back where it started
            let mut doc = Placements::empty("harbour_yard");
            doc.blockouts.push(BlockoutPiece::new("b", BlockoutShape::Box, [40.0, 30.0, 0.0], [2.0, 2.0, 1.0]));
            let data = BuilderData::embedded();
            let (with, l2) = swap_layer(&level, &layer, &doc, &data).unwrap().unwrap();
            assert_eq!(with.world.brushes.len(), before.0 + 1);
            assert_eq!(l2.brushes, before.0..before.0 + 1);
            let (back, l3) = swap_layer(&with, &l2, &Placements::empty("harbour_yard"), &data).unwrap().unwrap();
            assert_eq!(back.world.brushes, level.world.brushes);
            assert!(l3.brushes.is_empty());
            assert!(swap_layer(&level, &l2, &doc, &data).is_none(), "a layer that is not this level's end");
        }
        // an authored map's layer is its own loader's
        let mut v3 = vetf_sim::maps::by_name("range").unwrap();
        let (l, _) = apply_code_layer("showhome_v3", &mut v3, LayerChoice::Saved).unwrap();
        assert!(l.authored && l.doc.is_none());
    }

    #[test]
    fn a_focus_shot_frames_the_change_from_where_nothing_hides_it() {
        use vetf_sim::movement::collision::{Brush, BrushKind, CollisionWorld};
        let rules = BuilderData::embedded().frame;
        let mut world = CollisionWorld::default();
        world.push(Brush::cuboid(Vec3::new(-60.0, -2.0, -60.0), Vec3::new(60.0, 0.0, 60.0), BrushKind::Solid));
        let piece = BlockoutPiece::new("p", BlockoutShape::Box, [0.0, 0.0, 0.0], [2.0, 2.0, 1.5]);
        let (t, lo, hi) = item_box(
            &EditableItem::Blockout(piece),
            [0.0; 3],
            &PropCatalog { schema: 1, props: Vec::new(), extras: Default::default() },
        );
        let centre = Vec3::new(0.0, 0.75, 0.0);
        assert!(t.transform_point((lo + hi) * 0.5).distance(centre) < 1e-5);
        let vfov = crate::capture::view::vertical_fov(70.0, 16.0 / 9.0);
        // open ground: the first try (lowest pitch, first heading), at the distance where the box fills `fill`
        let open = frame_box(&world, &t, lo, hi, vfov, rules.fill, &rules);
        assert_eq!((open.pitch_deg, open.heading_deg), (rules.pitches_deg[0], rules.headings_deg[0]));
        assert!(open.seen >= rules.min_visible && open.target.distance(centre) < 1e-5);
        let r = box_corners(&t, lo, hi).iter().map(|p| p.distance(centre)).fold(0.0, f32::max);
        let d = (r / (rules.fill * vfov * 0.5).tan()).max(rules.min_distance_m);
        assert!((open.eye.distance(centre) - d).abs() < 1e-3, "{} vs {d}", open.eye.distance(centre));
        // a tall wall south of it (design y -4..-3): the camera goes round to the north side
        world.push(Brush::cuboid(Vec3::new(-40.0, 0.0, 3.0), Vec3::new(40.0, 60.0, 4.0), BrushKind::Solid));
        let walled = frame_box(&world, &t, lo, hi, vfov, rules.fill, &rules);
        assert!(walled.seen >= rules.min_visible, "{walled:?}");
        assert!(walled.eye.z < 3.0, "north of the wall (Bevy z < 3): {walled:?}");
        assert!(world.line_of_sight(walled.eye, centre + Vec3::Y * 0.7));
        assert!(!world.solid_at(walled.eye));
        // the outline's change: the named one, else the first pending one
        let mut doc = Placements::empty("m");
        doc.blockouts.push(BlockoutPiece::new("a", BlockoutShape::Box, [0.0; 3], [1.0; 3]));
        let mut proposal = doc.clone();
        proposal.blockouts.push(BlockoutPiece::new("b", BlockoutShape::Wall, [5.0, 0.0, 0.0], [2.0, 0.3, 2.0]));
        proposal.blockouts[0].yaw_deg = 45.0;
        let view = ProposalView::of(&doc, &proposal, "x".into()).unwrap();
        assert_eq!(focus_change(&view.changes, Some("b")).map(|c| c.id.as_str()), Some("b"));
        assert!(focus_change(&view.changes, None).is_some());
        assert!(focus_change(&view.changes, Some("nope")).is_none());
        // a focus shot places its own camera
        use crate::capture::job::{Focus, Shot, check_view};
        let shot = |s: Shot| check_view(&Shot { name: "f".into(), ..s });
        assert!(shot(Shot { focus: Some(Focus::default()), ..Default::default() }).is_ok());
        assert!(
            shot(Shot { focus: Some(Focus::default()), eye: Some((0.0, 0.0, 2.0)), ..Default::default() }).is_err()
        );
        let fill = |f: f32| Some(Focus { fill: Some(f), ..Default::default() });
        assert!(shot(Shot { focus: fill(0.95), ..Default::default() }).is_err());
    }
}
