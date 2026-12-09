//! Breakable glass in a match (DESIGN_DELTAS 106; DIRECTION_LOG 65): one hit shatters a pane, the host decides it and
//! every player sees the same.
//!
//! - **The host** (`server::simulate_authoritative`): each shot's flight (`PenetrationFile::trace_as_of`) names the
//!   static brushes it struck; the breakable panes among those it reached before it ended (on a body, a wall or its
//!   range) break there and then (`CollisionWorld::break_pane`), and the bullet flies on through them at glass's cost.
//!   [`host_panes`] keeps one replicated [`BrokenPanes`] entity with every pane broken so far (a late joiner gets them
//!   all), and clears it, mending the panes, for a new match (the level and match phase change, as the doors reset).
//! - **Every client** (the host's own too), [`sync_panes`]: takes each pane in the list out of its collision (so
//!   prediction, sight and the bullet holes agree with the host), and puts back any that left the list. A pane that
//!   breaks while the client watches shatters: its shards fall ([`Shards`]) and it rings (a placeholder sound: the
//!   bullet impact, pitched up, until `sounds.ron` names a glass cue in `bullets.glass`). A late joiner's panes are
//!   simply gone.
//! - **The pane's glass is hidden** ([`cut_glass`]): the blockout's brush box ([`LevelBrush`]) is hidden; on the maps
//!   that draw their own art (the new maps' paints, Showhome's glTF kit) every glass mesh (a paint or material named
//!   like glass) loses the triangles that lie in a broken pane's volume, from a copy of its mesh (the original stays
//!   for a new match).

use crate::AppState;
use crate::config::CurrentLevel;
use crate::impacts::ImpactData;
use crate::server::is_hosting;
use crate::shared::SimSystems;
use bevy::asset::RenderAssetUsages;
use bevy::camera::primitives::Aabb;
use bevy::gltf::GltfMaterialName;
use bevy::light::NotShadowCaster;
use bevy::mesh::{Indices, PrimitiveTopology};
use bevy::prelude::*;
use lightyear::prelude::*;
use serde::Deserialize;
use std::collections::{HashMap, HashSet};
use vetf_net::{BrokenPane, BrokenPanes, MatchPhase, MatchState};
use vetf_sim::movement::collision::{Brush, CollisionWorld, Plane};
use vetf_sim::rng::SplitMix;

pub struct GlassPlugin;

impl Plugin for GlassPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<HostPanes>()
            .init_resource::<ClientPanes>()
            .init_resource::<PaneCuts>()
            .init_resource::<Shards>()
            .add_message::<PaneBroke>()
            .add_message::<GlassShattered>()
            .add_systems(
                FixedUpdate,
                host_panes.after(crate::server::simulate_authoritative).in_set(SimSystems::Resolve).run_if(is_hosting),
            )
            .add_systems(Update, (sync_panes, cut_glass, fly_shards).chain().run_if(in_state(AppState::InGame)))
            .add_systems(Update, demo_break.run_if(in_state(AppState::InGame)).run_if(is_hosting))
            .add_systems(OnEnter(AppState::InGame), spawn_shard_layer)
            .add_systems(OnExit(AppState::InGame), forget_panes);
    }
}

// ---------------------------------------------------------------------------------------------- demo

/// `--demo-ui glass` (pictures, DESIGN_DELTAS 106): this many seconds into the match, the host breaks the first
/// breakable pane on the line from the camera through the middle of the view (`glass:x,y,z`: toward that point), as
/// a shot along that line would, and the shatter plays out.
const DEMO_BREAK_AFTER_S: f32 = 1.5;

fn demo_break(
    cli: Res<crate::config::Cli>,
    time: Res<Time>,
    level: Option<Res<CurrentLevel>>,
    camera: Query<&GlobalTransform, With<crate::render::ViewCamera>>,
    mut since: Local<Option<f32>>,
    mut pane: Local<Option<(usize, Vec3, Vec3)>>,
    mut broke: MessageWriter<PaneBroke>,
) {
    let Some(demo) = cli.demo_ui.as_deref().filter(|d| d.starts_with("glass")) else { return };
    let start = *since.get_or_insert(time.elapsed_secs());
    let (Some(level), Ok(cam)) = (level, camera.single()) else { return };
    if time.elapsed_secs() - start < DEMO_BREAK_AFTER_S {
        return;
    }
    if pane.is_none() {
        let origin = cam.translation();
        let aim: Vec<f32> =
            demo["glass".len()..].trim_start_matches(':').split(',').filter_map(|v| v.trim().parse().ok()).collect();
        let dir = match aim[..] {
            [x, y, z] => (Vec3::new(x, y, z) - origin).normalize_or(cam.forward().as_vec3()),
            _ => cam.forward().as_vec3(),
        };
        let (spans, _) = level.world.bullet_spans(origin, dir, 200.0, |_| false);
        let hit = spans
            .iter()
            .find_map(|s| s.brush.map(|b| (b as usize, s.enter)).filter(|(b, _)| level.world.breakable(*b)));
        let Some((i, t)) = hit else {
            warn!("demo glass: no breakable pane on the line from the camera");
            *pane = Some((usize::MAX, Vec3::ZERO, Vec3::ZERO));
            return;
        };
        *pane = Some((i, origin + dir * t, dir));
    }
    // sent until the host has broken it (a message read in FixedUpdate)
    let Some((i, at, dir)) = *pane else { return };
    if i == usize::MAX || level.world.pane_broken(i) {
        return;
    }
    let print = level.world.pane_print(i);
    broke.write(PaneBroke(BrokenPane { pane: i as u32, print, tick: 0, at, dir }));
}

// ---------------------------------------------------------------------------------------------- data

/// How a pane shatters (`impacts.ron` `shatter`): its shards, as many as its area calls for, fall from the pane, the
/// ones near where it was struck flung along the shot.
#[derive(Debug, Clone, Deserialize)]
pub struct ShatterLook {
    /// Shards per square metre of pane, and the fewest and most one pane throws.
    pub per_m2: f32,
    pub count: (u32, u32),
    /// A shard's size (m), how long it lasts and fades at its end (s).
    pub size_m: (f32, f32),
    pub life_s: (f32, f32),
    pub fade_s: f32,
    /// Speed along the shot (m/s), more within `burst_m` of where it struck (up to `burst_speed` more), and sideways.
    pub speed: (f32, f32),
    pub burst_m: f32,
    pub burst_speed: f32,
    pub spread: f32,
    /// How fast a shard tumbles (rad/s).
    pub spin: (f32, f32),
    /// sRGB and opacity.
    pub color: (u8, u8, u8),
    pub alpha: f32,
    /// Most shards in the air at once (the oldest go first).
    pub max: usize,
    /// The placeholder ring: the bullet impact cue's volume and pitch.
    pub volume: f32,
    pub pitch: f32,
}

// ---------------------------------------------------------------------------------------------- host

/// A pane a shot broke on the host this tick (`server::simulate_authoritative`).
#[derive(Message, Debug, Clone, Copy)]
pub struct PaneBroke(pub BrokenPane);

/// The host's [`BrokenPanes`] entity and the match it belongs to.
#[derive(Resource, Default)]
pub struct HostPanes {
    key: Option<(String, Option<MatchPhase>)>,
    entity: Option<Entity>,
}

impl HostPanes {
    /// The list after this tick: cleared (the world's panes mended) when the match changed (`key`: the level and the
    /// match phase), then this tick's breaks added. `None` when it is unchanged.
    pub fn step(
        &mut self,
        world: &CollisionWorld,
        key: (String, Option<MatchPhase>),
        list: &[BrokenPane],
        broke: &[BrokenPane],
    ) -> Option<Vec<BrokenPane>> {
        let mut out = list.to_vec();
        let mut changed = false;
        if self.key.as_ref() != Some(&key) {
            self.key = Some(key);
            world.mend_panes();
            changed = !out.is_empty();
            out.clear();
            // a shot on the tick the match changed broke its pane in the new match
            for b in broke {
                world.break_pane(b.pane as usize, b.tick);
            }
        }
        for b in broke {
            if !out.iter().any(|p| p.pane == b.pane) {
                out.push(*b);
                changed = true;
            }
        }
        changed.then_some(out)
    }
}

/// One replicated [`BrokenPanes`] per match, kept in step with the panes the host's shots broke.
fn host_panes(
    level: Option<Res<CurrentLevel>>,
    matches: Query<&MatchState>,
    mut host: ResMut<HostPanes>,
    mut broke: MessageReader<PaneBroke>,
    mut panes: Query<&mut BrokenPanes>,
    mut commands: Commands,
) {
    let broke: Vec<BrokenPane> = broke.read().map(|b| b.0).collect();
    let Some(level) = level else { return };
    let key = (level.name.clone(), matches.iter().next().map(|m| m.phase));
    let live = host.entity.and_then(|e| panes.get(e).ok().map(|p| p.0.clone()));
    let list = live.clone().unwrap_or_default();
    let next = host.step(&level.world, key, &list, &broke);
    match (host.entity.filter(|_| live.is_some()), next) {
        (Some(e), Some(next)) => {
            if let Ok(mut p) = panes.get_mut(e) {
                p.0 = next;
            }
        }
        (Some(_), None) => {}
        (None, next) => {
            let e = commands
                .spawn((
                    Name::new("Broken panes"),
                    BrokenPanes(next.unwrap_or(list)),
                    Replicate::to_clients(NetworkTarget::All),
                    DespawnOnExit(AppState::InGame),
                ))
                .id();
            host.entity = Some(e);
        }
    }
}

fn forget_panes(
    mut host: ResMut<HostPanes>,
    mut client: ResMut<ClientPanes>,
    mut cuts: ResMut<PaneCuts>,
    mut shards: ResMut<Shards>,
) {
    *host = HostPanes::default();
    *client = ClientPanes::default();
    *cuts = PaneCuts::default();
    shards.list.clear();
}

// ---------------------------------------------------------------------------------------------- client

/// The panes this client has taken out of its level, from the host's list.
#[derive(Resource, Default)]
pub struct ClientPanes {
    /// The level and list entity they came from: another one starts afresh (and quietly: a late joiner's panes are
    /// simply gone).
    from: Option<(String, Entity)>,
    shown: HashMap<u32, BrokenPane>,
    /// The broken set changed since the glass was last cut.
    dirty: bool,
}

impl ClientPanes {
    /// Bring `world` in line with the host's `list` (from entity `entity` on level `level`): break what is new, mend
    /// what left it. The panes that broke while this client watched (to shatter): none on the first look at a list.
    pub fn sync(
        &mut self,
        world: &CollisionWorld,
        level: &str,
        entity: Entity,
        list: &[BrokenPane],
    ) -> Vec<BrokenPane> {
        let from = (level.to_string(), entity);
        let quiet = self.from.as_ref() != Some(&from);
        if quiet {
            for p in self.shown.keys() {
                world.mend_pane(*p as usize);
            }
            self.dirty |= !self.shown.is_empty();
            self.shown.clear();
            self.from = Some(from);
        }
        let mut fresh = Vec::new();
        for p in list {
            let i = p.pane as usize;
            if self.shown.contains_key(&p.pane) || world.pane_print(i) != p.print || !world.breakable(i) {
                continue;
            }
            world.break_pane(i, p.tick);
            self.shown.insert(p.pane, *p);
            self.dirty = true;
            if !quiet {
                fresh.push(*p);
            }
        }
        let gone: Vec<u32> = self.shown.keys().copied().filter(|k| !list.iter().any(|p| p.pane == *k)).collect();
        for k in gone {
            world.mend_pane(k as usize);
            self.shown.remove(&k);
            self.dirty = true;
        }
        fresh
    }

    /// The panes taken out.
    pub fn broken(&self) -> impl Iterator<Item = u32> + '_ {
        self.shown.keys().copied()
    }
}

/// A pane shattered in front of this client: the sound hook (`sound::glass_sounds` plays it).
#[derive(Message, Debug, Clone, Copy)]
pub struct GlassShattered {
    pub at: Vec3,
    pub volume: f32,
    pub pitch: f32,
}

/// Every client: the level follows the host's list; a pane that broke now shatters and rings.
fn sync_panes(
    level: Option<Res<CurrentLevel>>,
    list: Query<(Entity, &BrokenPanes)>,
    impacts: Res<ImpactData>,
    mut panes: ResMut<ClientPanes>,
    mut shards: ResMut<Shards>,
    mut rings: MessageWriter<GlassShattered>,
    mut marks: Option<ResMut<crate::impacts::Marks>>,
) {
    let Some(level) = level else { return };
    let Some((entity, list)) = list.iter().next() else { return };
    let fresh = panes.sync(&level.world, &level.name, entity, &list.0);
    let look = &impacts.shatter;
    for p in fresh {
        if let Some(b) = level.world.brushes.get(p.pane as usize) {
            shards.shatter(look, b, p.at, p.dir);
            // the holes in it fall with it
            if let Some(marks) = marks.as_deref_mut() {
                let volume = PaneVolume::of(b);
                marks.remove_where(|m| volume.contains(m.centre));
            }
        }
        rings.write(GlassShattered { at: p.at, volume: look.volume, pitch: look.pitch });
    }
}

// ---------------------------------------------------------------------------------------------- the glass

/// A blockout brush's drawn box (`render::spawn_level`), on the panes that can break: hidden while it is broken.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct LevelBrush(pub u32);

/// The glass meshes cut for broken panes: each one's own mesh and the cut copy it draws instead, and the ones hidden
/// outright (every triangle in a broken pane, or the mesh's data not kept on the CPU) with their own visibility.
#[derive(Resource, Default)]
pub struct PaneCuts {
    cut: HashMap<Entity, (Handle<Mesh>, Handle<Mesh>)>,
    hidden: HashMap<Entity, Visibility>,
    /// Glass meshes that were spawned since the last cut (a late joiner's level, Showhome's kit loading).
    fresh: bool,
}

/// How far around a broken pane's solid its drawn glass may lie: along its thin side (the art's glass may sit off the
/// collision's middle, in the frame's depth) and in its plane (a few centimetres of the frame's rebate).
const DEPTH_SLACK_M: f32 = 0.12;
const EDGE_SLACK_M: f32 = 0.03;

/// A broken pane's volume grown by the slack, and its box.
#[derive(Debug, Clone)]
pub struct PaneVolume {
    planes: Vec<Plane>,
    min: Vec3,
    max: Vec3,
}

impl PaneVolume {
    pub fn of(b: &Brush) -> PaneVolume {
        let thin = b.thin_side().0;
        let planes: Vec<Plane> = b
            .planes
            .iter()
            .map(|p| {
                let slack = if p.normal.dot(thin).abs() > 0.9 { DEPTH_SLACK_M } else { EDGE_SLACK_M };
                Plane { normal: p.normal, dist: p.dist + slack }
            })
            .collect();
        let grow = Vec3::splat(DEPTH_SLACK_M);
        PaneVolume { planes, min: b.min - grow, max: b.max + grow }
    }

    pub fn contains(&self, p: Vec3) -> bool {
        p.cmpge(self.min).all() && p.cmple(self.max).all() && self.planes.iter().all(|q| q.normal.dot(p) <= q.dist)
    }
}

/// Whether a level mesh is drawn as glass: a blockout pane's box, a paint (the new maps name each mesh by its paint) or
/// a glTF material (Showhome's kit) named like glass.
pub fn glass_named(name: Option<&str>) -> bool {
    name.is_some_and(|n| n.to_ascii_lowercase().contains("glass"))
}

/// What is left of a glass mesh once the broken panes are cut out of it ([`cut_mesh`]).
#[derive(Debug)]
pub enum Cut {
    /// No broken pane reaches it.
    Whole,
    /// It lay wholly in broken panes.
    Gone,
    /// The rest of it: its triangles split along the broken panes' faces, the parts inside them dropped.
    Part(Mesh),
}

/// A corner of a piece of a triangle: where it is (world) and its weights over the triangle's three corners.
type Corner = (Vec3, Vec3);

/// `poly` (convex) split by plane `q`: the part outside it and the part inside.
fn split(poly: &[Corner], q: &Plane) -> (Vec<Corner>, Vec<Corner>) {
    let (mut out, mut inside) = (Vec::new(), Vec::new());
    for i in 0..poly.len() {
        let (a, b) = (poly[i], poly[(i + 1) % poly.len()]);
        let (da, db) = (q.normal.dot(a.0) - q.dist, q.normal.dot(b.0) - q.dist);
        if da > 0.0 {
            out.push(a)
        } else {
            inside.push(a)
        }
        if (da > 0.0) != (db > 0.0) {
            let s = da / (da - db);
            let c = (a.0.lerp(b.0, s), a.1.lerp(b.1, s));
            out.push(c);
            inside.push(c);
        }
    }
    (out, inside)
}

fn area(poly: &[Corner]) -> f32 {
    (2..poly.len()).map(|i| (poly[i - 1].0 - poly[0].0).cross(poly[i].0 - poly[0].0).length() * 0.5).sum()
}

/// `mesh` (placed by `affine`) with the broken panes cut out: every triangle a pane reaches is split along the pane's
/// faces and the parts inside it dropped, so a wall of glass drawn as one quad loses just the broken pane's part (the
/// new corners take the triangle's attributes, interpolated). `None` when the mesh is not a triangle list with
/// positions in the main world, or has an attribute that cannot be interpolated where a triangle is split.
pub fn cut_mesh(mesh: &Mesh, affine: &bevy::math::Affine3A, panes: &[PaneVolume]) -> Option<Cut> {
    if mesh.primitive_topology() != PrimitiveTopology::TriangleList {
        return None;
    }
    let positions = mesh.try_attribute_option(Mesh::ATTRIBUTE_POSITION).ok()??.as_float3()?;
    let world: Vec<Vec3> = positions.iter().map(|p| affine.transform_point3(Vec3::from(*p))).collect();
    let idx: Vec<u32> = match mesh.try_indices_option().ok()? {
        Some(i) => i.iter().map(|k| k as u32).collect(),
        None => (0..positions.len() as u32).collect(),
    };
    let base = positions.len() as u32;
    let (mut kept, mut extra, mut changed) = (Vec::new(), Vec::<([u32; 3], Vec3)>::new(), false);
    for t in idx.as_chunks::<3>().0 {
        let c = t.map(|k| world.get(k as usize).copied().unwrap_or(Vec3::ZERO));
        let (lo, hi) = (c[0].min(c[1]).min(c[2]), c[0].max(c[1]).max(c[2]));
        let near = panes.iter().filter(|v| !(lo.cmpgt(v.max).any() || hi.cmplt(v.min).any()));
        let mut pieces = vec![vec![(c[0], Vec3::X), (c[1], Vec3::Y), (c[2], Vec3::Z)]];
        let mut dropped = false;
        for v in near {
            let mut next = Vec::new();
            for piece in pieces {
                let mut rest = piece;
                for q in &v.planes {
                    let (out, inside) = split(&rest, q);
                    if out.len() >= 3 {
                        next.push(out);
                    }
                    rest = inside;
                    if rest.len() < 3 {
                        break;
                    }
                }
                // what is left lies inside the pane
                dropped |= rest.len() >= 3 && area(&rest) > 1e-8;
            }
            pieces = next;
        }
        if !dropped {
            kept.extend_from_slice(t);
            continue;
        }
        changed = true;
        for piece in pieces.iter().filter(|p| area(p) > 1e-8) {
            let mut at = |w: Vec3| -> u32 {
                match (0..3).find(|&k| (w[k] - 1.0).abs() < 1e-6) {
                    Some(k) => t[k],
                    None => {
                        extra.push((*t, w));
                        base + extra.len() as u32 - 1
                    }
                }
            };
            let fan: Vec<u32> = piece.iter().map(|p| at(p.1)).collect();
            for i in 2..fan.len() {
                kept.extend_from_slice(&[fan[0], fan[i - 1], fan[i]]);
            }
        }
    }
    if !changed {
        return Some(Cut::Whole);
    }
    if kept.is_empty() {
        return Some(Cut::Gone);
    }
    let mut out = mesh.clone();
    if !extra.is_empty() {
        for (_, values) in out.try_attributes_mut().ok()? {
            fn grow<const N: usize>(v: &mut Vec<[f32; N]>, extra: &[([u32; 3], Vec3)]) -> Option<()> {
                for (t, w) in extra {
                    let mut x = [0.0; N];
                    for k in 0..3 {
                        let src = v.get(t[k] as usize)?;
                        for (o, s) in x.iter_mut().zip(src) {
                            *o += w[k] * s;
                        }
                    }
                    v.push(x);
                }
                Some(())
            }
            use bevy::mesh::VertexAttributeValues as V;
            match values {
                V::Float32x2(v) => grow(v, &extra)?,
                V::Float32x3(v) => grow(v, &extra)?,
                V::Float32x4(v) => grow(v, &extra)?,
                _ => return None,
            }
        }
    }
    out.insert_indices(Indices::U32(kept));
    Some(Cut::Part(out))
}

/// The world box of a mesh entity's local box.
fn world_box(aabb: &Aabb, at: &GlobalTransform) -> (Vec3, Vec3) {
    let (c, h) = (Vec3::from(aabb.center), aabb.half_extents);
    let m = at.affine();
    let wc = m.transform_point3(c);
    let mat = m.matrix3;
    let wh = Vec3::new(mat.row(0).abs().dot(h), mat.row(1).abs().dot(h), mat.row(2).abs().dot(h));
    (wc - wh, wc + wh)
}

/// Hide the broken panes' glass: a blockout box outright; a glass mesh loses the triangles inside a broken pane (from
/// a copy: the original comes back when the pane is mended).
#[allow(clippy::type_complexity)]
fn cut_glass(
    level: Option<Res<CurrentLevel>>,
    mut panes: ResMut<ClientPanes>,
    mut cuts: ResMut<PaneCuts>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut glass: Query<(
        Entity,
        &mut Mesh3d,
        &GlobalTransform,
        Option<&Aabb>,
        Option<&Name>,
        Option<Ref<GltfMaterialName>>,
        Option<&LevelBrush>,
        &mut Visibility,
    )>,
) {
    let Some(level) = level else { return };
    // Newly spawned meshes matter only while a pane is broken (a late joiner's level drawing in, the kit loading).
    if !panes.shown.is_empty()
        && glass
            .iter_mut()
            .any(|(_, mesh, _, _, _, material, ..)| mesh.is_added() || material.is_some_and(|m| m.is_added()))
    {
        cuts.fresh = true;
    }
    if !panes.dirty && !cuts.fresh {
        return;
    }
    panes.dirty = false;
    cuts.fresh = false;
    let broken: HashSet<u32> = panes.broken().collect();
    let volumes: Vec<PaneVolume> =
        broken.iter().filter_map(|&p| level.world.brushes.get(p as usize)).map(PaneVolume::of).collect();
    let overlaps = |lo: Vec3, hi: Vec3| volumes.iter().any(|v| !(lo.cmpgt(v.max).any() || hi.cmplt(v.min).any()));
    let mut retry = false;
    for (e, mut mesh, at, aabb, name, material, brush, mut vis) in &mut glass {
        // The blockout: the pane's own box.
        if let Some(b) = brush {
            let hide = broken.contains(&b.0);
            let want = if hide { Visibility::Hidden } else { Visibility::Inherited };
            vis.set_if_neq(want);
            continue;
        }
        let is_glass = glass_named(name.map(Name::as_str)) || glass_named(material.as_deref().map(|m| m.0.as_str()));
        if !is_glass {
            continue;
        }
        let Some(aabb) = aabb else {
            retry |= !volumes.is_empty();
            continue;
        };
        // Put it back first; cut it again below if a broken pane still reaches it.
        let original = match cuts.cut.remove(&e) {
            Some((original, copy)) => {
                meshes.remove(&copy);
                mesh.0 = original.clone();
                original
            }
            None => mesh.0.clone(),
        };
        if let Some(v) = cuts.hidden.remove(&e) {
            *vis = v;
        }
        let (lo, hi) = world_box(aabb, at);
        if !overlaps(lo, hi) {
            continue;
        }
        let affine = at.affine();
        match meshes.get(&original).and_then(|m| cut_mesh(m, &affine, &volumes)) {
            Some(Cut::Whole) => {}
            Some(Cut::Gone) => {
                cuts.hidden.insert(e, *vis);
                *vis = Visibility::Hidden;
            }
            Some(Cut::Part(copy)) => {
                let copy = meshes.add(copy);
                mesh.0 = copy.clone();
                cuts.cut.insert(e, (original, copy));
            }
            // Its data is on the GPU only, or it is not triangles: hidden if it lies wholly in a broken pane.
            _ => {
                let corners = (0..8).map(|k| {
                    Vec3::new(
                        if k & 1 == 0 { lo.x } else { hi.x },
                        if k & 2 == 0 { lo.y } else { hi.y },
                        if k & 4 == 0 { lo.z } else { hi.z },
                    )
                });
                if corners.into_iter().all(|c| volumes.iter().any(|v| v.contains(c))) {
                    cuts.hidden.insert(e, *vis);
                    *vis = Visibility::Hidden;
                }
            }
        }
    }
    cuts.fresh |= retry;
}

// ---------------------------------------------------------------------------------------------- the shards

/// One falling shard of glass: a sliver of a triangle tumbling as it falls, lying still once it lands.
#[derive(Debug, Clone)]
pub struct Shard {
    pub pos: Vec3,
    pub vel: Vec3,
    pub rot: Quat,
    pub axis: Vec3,
    pub spin: f32,
    /// Its corners about `pos`, unturned.
    pub corners: [Vec3; 3],
    pub age_s: f32,
    pub life_s: f32,
    pub landed: bool,
}

/// The shards in the air (one mesh, rebuilt every frame while any fly).
#[derive(Resource, Default)]
pub struct Shards {
    pub list: std::collections::VecDeque<Shard>,
    shatters: u64,
}

impl Shards {
    /// A pane (brush `b`) shatters where a shot along `dir` struck it at `at`: shards over its whole face, as many as
    /// its area calls for, flung along the shot (faster near where it struck).
    pub fn shatter(&mut self, look: &ShatterLook, b: &Brush, at: Vec3, dir: Vec3) {
        self.shatters += 1;
        let mut rng = SplitMix::from_parts(&[self.shatters, at.x.to_bits() as u64, at.z.to_bits() as u64]);
        let range = |r: &mut SplitMix, (a, z): (f32, f32)| a + (z - a) * r.next_f32();
        let (n, _) = b.thin_side();
        let size = b.max - b.min;
        let count =
            ((face_area(b, n) * look.per_m2).round() as u32).clamp(look.count.0, look.count.1.max(look.count.0));
        let mid = 0.5 * (b.min + b.max);
        let dir = if dir.length_squared() > 0.0 { dir.normalize() } else { -n };
        for _ in 0..count {
            // A point on the pane: somewhere in its box, onto its middle plane, inside it.
            let mut p = mid;
            for _ in 0..6 {
                let q = b.min + size * Vec3::new(rng.next_f32(), rng.next_f32(), rng.next_f32());
                let q = q - n * n.dot(q - mid);
                if b.planes.iter().all(|pl| pl.normal.dot(q) <= pl.dist + 1e-3) {
                    p = q;
                    break;
                }
            }
            let near = (1.0 - p.distance(at) / look.burst_m.max(1e-3)).clamp(0.0, 1.0);
            let side = Vec3::new(rng.next_signed(), rng.next_signed() * 0.5, rng.next_signed()) * look.spread;
            let vel = dir * (range(&mut rng, look.speed) + near * look.burst_speed * rng.next_f32()) + side;
            let s = range(&mut rng, look.size_m);
            let corner = |a: f32, r: &mut SplitMix| {
                let k = s * (0.45 + 0.55 * r.next_f32());
                Vec3::new(a.cos() * k, a.sin() * k * (0.4 + 0.6 * r.next_f32()), 0.0)
            };
            let a0 = rng.next_f32() * std::f32::consts::TAU;
            let corners = [
                corner(a0, &mut rng),
                corner(a0 + 2.1 + rng.next_signed() * 0.5, &mut rng),
                corner(a0 + 4.2 + rng.next_signed() * 0.5, &mut rng),
            ];
            let axis = Vec3::new(rng.next_signed(), rng.next_signed(), rng.next_signed()).normalize_or(Vec3::X);
            let rot =
                Quat::from_rotation_arc(Vec3::Z, n) * Quat::from_rotation_z(rng.next_f32() * std::f32::consts::TAU);
            while self.list.len() >= look.max.max(1) {
                self.list.pop_front();
            }
            self.list.push_back(Shard {
                pos: p,
                vel,
                rot,
                axis,
                spin: range(&mut rng, look.spin),
                corners,
                age_s: 0.0,
                life_s: range(&mut rng, look.life_s),
                landed: false,
            });
        }
    }

    /// Move every shard on by `dt` under `gravity`: one that meets the level lies there; the old ones go.
    pub fn fly(&mut self, world: &CollisionWorld, gravity: f32, dt: f32) {
        for s in &mut self.list {
            s.age_s += dt;
            if s.landed {
                continue;
            }
            s.vel.y -= gravity * dt;
            let step = s.vel * dt;
            let len = step.length();
            if len > 1e-6
                && let Some((t, normal)) = world.raycast(s.pos, step / len, len)
            {
                s.pos += step / len * (t - 0.005).max(0.0);
                // flat on what it landed on
                s.rot = Quat::from_rotation_arc(s.rot * Vec3::Z, normal) * s.rot;
                s.pos += normal * 0.004;
                s.vel = Vec3::ZERO;
                s.landed = true;
                continue;
            }
            s.pos += step;
            s.rot = Quat::from_axis_angle(s.axis, s.spin * dt) * s.rot;
        }
        self.list.retain(|s| s.age_s < s.life_s);
    }
}

/// The area of an upright pane's face (its thin side `n` sideways): the length of its footprint (the diagonal of its
/// box seen from above: a slanted pane's too) times its height.
fn face_area(b: &Brush, n: Vec3) -> f32 {
    let s = b.max - b.min;
    if n.y.abs() < 0.5 { Vec2::new(s.x, s.z).length() * s.y } else { s.x * s.z }
}

/// The shards' mesh and material, shown while any fly.
#[derive(Component)]
struct ShardLayer;

fn spawn_shard_layer(
    mut commands: Commands,
    impacts: Res<ImpactData>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let (r, g, b) = impacts.shatter.color;
    let material = materials.add(StandardMaterial {
        base_color: Color::srgba_u8(r, g, b, 255).with_alpha(impacts.shatter.alpha),
        perceptual_roughness: 0.08,
        reflectance: 0.6,
        alpha_mode: AlphaMode::Blend,
        double_sided: true,
        cull_mode: None,
        ..default()
    });
    commands.spawn((
        Name::new("Shatter shards"),
        ShardLayer,
        Mesh3d(meshes.add(shards_mesh(&[], 0.0).unwrap_or_else(empty_mesh))),
        MeshMaterial3d(material),
        Transform::IDENTITY,
        Visibility::Hidden,
        NotShadowCaster,
        DespawnOnExit(AppState::InGame),
    ));
}

/// A degenerate triangle with every attribute (an empty mesh upsets the mesh allocator).
fn empty_mesh() -> Mesh {
    let z = vec![[0.0f32; 3]; 3];
    Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::default())
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, z.clone())
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, z)
        .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, vec![[0.0f32; 4]; 3])
        .with_inserted_indices(Indices::U32(vec![0, 1, 2]))
}

/// Every shard as a triangle, fading over the last `fade_s` of its life (`None`: none).
pub fn shards_mesh(shards: &[&Shard], fade_s: f32) -> Option<Mesh> {
    if shards.is_empty() {
        return None;
    }
    let (mut pos, mut nor, mut col) = (Vec::new(), Vec::new(), Vec::new());
    for s in shards {
        let a = ((s.life_s - s.age_s) / fade_s.max(1e-3)).clamp(0.0, 1.0);
        let n = s.rot * Vec3::Z;
        for c in s.corners {
            pos.push((s.pos + s.rot * c).to_array());
            nor.push(n.to_array());
            col.push([1.0, 1.0, 1.0, a]);
        }
    }
    let idx: Vec<u32> = (0..pos.len() as u32).collect();
    Some(
        Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::default())
            .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, pos)
            .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, nor)
            .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, col)
            .with_inserted_indices(Indices::U32(idx)),
    )
}

fn fly_shards(
    time: Res<Time>,
    level: Option<Res<CurrentLevel>>,
    impacts: Res<ImpactData>,
    mut shards: ResMut<Shards>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut layer: Query<(&Mesh3d, &mut Visibility), With<ShardLayer>>,
    mut was: Local<bool>,
) {
    if shards.list.is_empty() && !*was {
        return;
    }
    if let Some(level) = &level {
        shards.fly(&level.world, impacts.debris.gravity, time.delta_secs());
    }
    let list: Vec<&Shard> = shards.list.iter().collect();
    let mesh = shards_mesh(&list, impacts.shatter.fade_s);
    *was = mesh.is_some();
    for (handle, mut vis) in &mut layer {
        vis.set_if_neq(if mesh.is_some() { Visibility::Visible } else { Visibility::Hidden });
        if let Some(m) = mesh.clone()
            && let Err(e) = meshes.insert(&handle.0, m)
        {
            warn!("cannot update the glass shards: {e:?}");
        }
    }
}

#[cfg(test)]
#[path = "glass_tests.rs"]
mod tests;
