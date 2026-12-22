//! Hit feedback on the player that was hit, not on the crosshair (user direction):
//!
//! - **Hit markers**: a small X where our shot landed on them, held on that spot of their body as they move, in
//!   the HUD's colours (shield blue, flesh white, head gold, kill in the enemy colour; a broken arc and a kill add
//!   a ring), popping in and fading fast. MOUSE & AIM's HIT MARKERS picks which kinds show. They come from the
//!   host's [`HitConfirm`]; the spot is the one our shot claimed ([`ClaimedHit`], matched by shot number), or the
//!   confirm's world point when the claim is not known.
//! - **Shield flashes**: a shot of ours that a target's shield took lights the shield over the body part it hit: a
//!   shell over that part's hitbox flashes in the part's tier colour, swells, fades and sheds shards; the shot that
//!   breaks the part's shield shatters it (more shards and a ring). Nothing is drawn over players (DIRECTION_LOG 42),
//!   and other players' shields are not on the wire: the host's [`HitConfirm`] carries the tier of the part our shot
//!   hit, so we see our own hits' flashes.
//!
//! Numbers in `feel.ron` ([`HitFeel`], [`ShieldFeel`]).

use super::feel::{FeelData, HitFeel, Shards};
use super::{PlayerVisual, ViewCamera, tier_color, vfov_of};
use crate::AppState;
use crate::client::Feedback;
use crate::config::{Cli, Data};
use crate::settings::{HitMarkers, Settings};
use crate::ui_kit as kit;
use bevy::light::{NotShadowCaster, NotShadowReceiver};
use bevy::prelude::*;
use bevy::window::PrimaryWindow;
use lightyear::prelude::*;
use std::collections::HashMap;
use std::f32::consts::SQRT_2;
use vetf_net::*;
use vetf_sim::Zone;
use vetf_sim::hitbox::{Pose, zone_boxes};

/// Markers on screen at once (the oldest gives way).
const SLOTS: usize = 8;
/// The markers' layer: over the scope picture (-10), under the HUD.
const MARKER_Z: i32 = -5;
const MARKER_OUTLINE: Color = Color::srgba(0.0, 0.0, 0.0, 0.55);

/// One of our shots hit a player on our screen (the claim we sent the host): the spot, in that player's own
/// frame (feet at the origin, turned to their yaw), so a marker can stay on it as they move.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ClaimedHit {
    pub seq: u32,
    pub victim: u64,
    pub local: Vec3,
}

impl ClaimedHit {
    /// A hit at world `point` on a player standing at `feet`, turned to `yaw`.
    pub fn new(seq: u32, victim: u64, point: Vec3, feet: Vec3, yaw: f32) -> ClaimedHit {
        ClaimedHit { seq, victim, local: Quat::from_rotation_y(-yaw) * (point - feet) }
    }
}

/// Where a marker sits: on a player (their id, a spot in their frame) or at a fixed world point.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Anchor {
    On { victim: u64, local: Vec3 },
    At(Vec3),
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Marker {
    pub anchor: Anchor,
    pub kind: HitKind,
    pub head: bool,
    pub broke: bool,
    /// The grade of the fuel that took it (its colour).
    pub tier: u8,
    /// The pellets of one shotgun shot it stands for (round 5); 1 for a bullet.
    pub pellets: u8,
    pub age: f32,
}

impl Marker {
    /// The marker of a confirm: on the spot our claim with its shot number hit, else at the confirm's point.
    pub fn of(confirm: &HitConfirm, claims: &[(ClaimedHit, f32)]) -> Marker {
        let claim = claims.iter().rev().find(|(c, _)| c.seq == confirm.seq && c.victim == confirm.victim);
        Marker {
            anchor: match claim {
                Some((c, _)) => Anchor::On { victim: c.victim, local: c.local },
                None => Anchor::At(confirm.point),
            },
            kind: confirm.kind,
            head: confirm.zone == Zone::Head,
            broke: confirm.shield_broke,
            tier: confirm.tier,
            pellets: confirm.pellets.max(1),
            age: 0.0,
        }
    }

    /// (scale, alpha) at its age: it pops in large, shrinks to size, holds, then fades out; `None` when done.
    pub fn look(&self, h: &HitFeel) -> Option<(f32, f32)> {
        if self.age >= h.life_s {
            return None;
        }
        let pop = (self.age / h.pop_s.max(1e-3)).min(1.0);
        let base = match (self.kind, self.head) {
            (HitKind::Kill, _) => h.kill_scale,
            (_, true) => h.head_scale,
            _ => 1.0,
        } * (1.0 + h.pellet_scale * self.pellets.saturating_sub(1) as f32);
        let half = h.life_s * 0.5;
        let alpha = if self.age < half { 1.0 } else { 1.0 - (self.age - half) / half };
        Some((base * (h.pop_scale + (1.0 - h.pop_scale) * pop), alpha.clamp(0.0, 1.0)))
    }

    /// Its colour (HUD rules) and whether it has a ring.
    pub fn color(&self, enemy: Color) -> (Color, bool) {
        match self.kind {
            HitKind::Kill => (enemy, true),
            // In the shield's own colour, so a hit says what you are up against.
            HitKind::Shield => (kit::tier_color(self.tier.max(1)), self.broke),
            HitKind::Health if self.head => (kit::TIERS[4], self.broke),
            HitKind::Health => (Color::WHITE, self.broke),
        }
    }
}

/// Whether HIT MARKERS shows a hit of this kind.
pub fn hit_marker_shown(setting: HitMarkers, kind: HitKind) -> bool {
    match setting {
        HitMarkers::ShieldFlesh => true,
        HitMarkers::FleshOnly => kind != HitKind::Shield,
        HitMarkers::Off => false,
    }
}

/// Where a world point shows on screen, as a share of the width and height from the top left; `None` behind
/// the camera. `vfov` is the vertical field of view (radians), `aspect` width / height.
pub fn on_screen(cam: &Transform, vfov: f32, aspect: f32, p: Vec3) -> Option<Vec2> {
    let v = cam.rotation.inverse() * (p - cam.translation);
    if v.z > -0.05 {
        return None;
    }
    let t = (vfov * 0.5).tan();
    let ndc = Vec2::new(v.x / (-v.z * t * aspect), v.y / (-v.z * t));
    Some(Vec2::new(0.5 + ndc.x * 0.5, 0.5 - ndc.y * 0.5))
}

/// Our recent claims (waiting for the host's confirm) and the markers showing.
#[derive(Resource, Default)]
pub struct HitMemory {
    claims: Vec<(ClaimedHit, f32)>,
    markers: Vec<Marker>,
}

#[derive(Component)]
pub(crate) struct MarkerLayer;
#[derive(Component)]
pub(crate) struct MarkerSlot(usize);
#[derive(Component)]
pub(crate) struct MarkerBar;
#[derive(Component)]
pub(crate) struct MarkerRing;

pub(crate) fn spawn_marker_layer(mut commands: Commands, feel: Res<FeelData>, mut memory: ResMut<HitMemory>) {
    *memory = HitMemory::default();
    let h = &feel.hits;
    let layer = commands
        .spawn((
            MarkerLayer,
            Node { position_type: PositionType::Absolute, width: percent(100), height: percent(100), ..default() },
            GlobalZIndex(MARKER_Z),
            Visibility::Inherited,
            Pickable::IGNORE,
            DespawnOnExit(AppState::InGame),
        ))
        .id();
    // Four short bars on the diagonals with a gap in the middle, and a ring for a broken arc or a kill.
    let reach = (h.gap_px + h.size_px * 0.5) / SQRT_2;
    for i in 0..SLOTS {
        let slot = commands
            .spawn((
                MarkerSlot(i),
                Node { position_type: PositionType::Absolute, width: px(0), height: px(0), ..default() },
                UiTransform::IDENTITY,
                Visibility::Hidden,
                Pickable::IGNORE,
                ChildOf(layer),
            ))
            .id();
        for (sx, sy) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
            let angle: f32 = if sx == sy { 45.0 } else { -45.0 };
            commands.spawn((
                MarkerBar,
                Node {
                    position_type: PositionType::Absolute,
                    left: px(sx * reach - h.size_px * 0.5),
                    top: px(sy * reach - h.thickness_px * 0.5),
                    width: px(h.size_px),
                    height: px(h.thickness_px),
                    ..default()
                },
                BackgroundColor(Color::WHITE),
                Outline::new(px(1), px(0), MARKER_OUTLINE),
                UiTransform::from_rotation(Rot2::degrees(angle)),
                ChildOf(slot),
            ));
        }
        commands.spawn((
            MarkerRing,
            Node {
                position_type: PositionType::Absolute,
                left: px(-h.ring_px * 0.5),
                top: px(-h.ring_px * 0.5),
                width: px(h.ring_px),
                height: px(h.ring_px),
                border: UiRect::all(px(h.ring_border_px)),
                border_radius: BorderRadius::MAX,
                ..default()
            },
            BorderColor::all(Color::WHITE),
            Visibility::Hidden,
            ChildOf(slot),
        ));
    }
}

/// New claims and confirms from `client` become markers (the kinds HIT MARKERS shows), and a confirm a shield took
/// lights that shield on the player hit ([`ShieldHit`]); old ones age out.
pub(crate) fn take_hits(
    time: Res<Time>,
    feel: Res<FeelData>,
    settings: Res<Settings>,
    mut feedback: ResMut<Feedback>,
    mut memory: ResMut<HitMemory>,
    players: Query<(Entity, &PlayerId), With<PlayerVisual>>,
    mut shields: MessageWriter<ShieldHit>,
) {
    let (dt, h) = (time.delta_secs(), &feel.hits);
    let HitMemory { claims, markers } = &mut *memory;
    for (_, age) in claims.iter_mut() {
        *age += dt;
    }
    claims.retain(|(_, age)| *age < h.remember_s);
    claims.extend(feedback.claims.drain(..).map(|c| (c, 0.0)));
    for m in markers.iter_mut() {
        m.age += dt;
    }
    markers.retain(|m| m.look(h).is_some());
    for confirm in feedback.hits.drain(..) {
        if let Some((zone, tier, broke)) = shield_flash(&confirm)
            && let Some((player, _)) = players.iter().find(|(_, id)| id.0 == confirm.victim)
        {
            let local = match Marker::of(&confirm, claims).anchor {
                Anchor::On { local, .. } => Some(local),
                Anchor::At(_) => None,
            };
            shields.write(ShieldHit { player, zone, tier, broke, local });
        }
        if hit_marker_shown(settings.crosshair.hit_markers, confirm.kind) {
            let m = Marker::of(&confirm, claims);
            debug!("hit marker {:?} (head {}, broke {}) {:?}", m.kind, m.head, m.broke, m.anchor);
            markers.push(m);
        }
    }
    let extra = markers.len().saturating_sub(SLOTS);
    markers.drain(..extra);
}

/// Each marker on its player's body this frame (after the camera and the players have moved).
pub(crate) fn place_markers(
    feel: Res<FeelData>,
    settings: Res<Settings>,
    screens: Res<crate::screens::Screens>,
    memory: Res<HitMemory>,
    windows: Query<&Window, With<PrimaryWindow>>,
    camera: Query<(&Transform, &Projection), With<ViewCamera>>,
    players: Query<(&PlayerId, &Transform), (With<PlayerVisual>, Without<ViewCamera>)>,
    mut layer: Query<&mut Visibility, With<MarkerLayer>>,
    mut slots: Query<(&MarkerSlot, &mut Node, &mut UiTransform, &mut Visibility, &Children), Without<MarkerLayer>>,
    mut bars: Query<&mut BackgroundColor, With<MarkerBar>>,
    mut rings: Query<
        (&mut BorderColor, &mut Visibility),
        (With<MarkerRing>, Without<MarkerSlot>, Without<MarkerLayer>),
    >,
) {
    // Hidden with the HUD while a hub screen is open over the match.
    let open = screens.is_empty();
    for mut v in &mut layer {
        v.set_if_neq(if open { Visibility::Inherited } else { Visibility::Hidden });
    }
    let Some((cam, projection)) = camera.iter().next() else { return };
    let aspect = windows.iter().next().map_or(16.0 / 9.0, |w| w.width() / w.height().max(1.0));
    let vfov = vfov_of(projection);
    let enemy = settings.team_colors().1;
    for (slot, mut node, mut transform, mut vis, children) in &mut slots {
        let placed = memory.markers.get(slot.0).and_then(|m| {
            let world = match m.anchor {
                Anchor::At(p) => p,
                Anchor::On { victim, local } => {
                    players.iter().find(|(id, _)| id.0 == victim).map(|(_, t)| t.transform_point(local))?
                }
            };
            Some((m, on_screen(cam, vfov, aspect, world)?, m.look(&feel.hits)?))
        });
        let Some((m, at, (scale, alpha))) = placed else {
            vis.set_if_neq(Visibility::Hidden);
            continue;
        };
        vis.set_if_neq(Visibility::Inherited);
        (node.left, node.top) = (percent(at.x * 100.0), percent(at.y * 100.0));
        transform.scale = Vec2::splat(scale);
        let (color, ring) = m.color(enemy);
        let color = color.with_alpha(alpha);
        for child in children.iter() {
            if let Ok(mut bg) = bars.get_mut(child) {
                bg.0 = color;
            }
            if let Ok((mut border, mut v)) = rings.get_mut(child) {
                *border = BorderColor::all(color);
                v.set_if_neq(if ring { Visibility::Inherited } else { Visibility::Hidden });
            }
        }
    }
}

// ---------------------------------------------------------------------------------------------- shield flashes

/// A shot of ours hit a player's shield (`broke`: that part's shield ran out): it flashes on that body part, in the
/// part's tier colour.
#[derive(Message, Debug, Clone, Copy, PartialEq)]
pub struct ShieldHit {
    /// The player hit (their [`PlayerVisual`] root).
    pub player: Entity,
    pub zone: Zone,
    pub tier: u8,
    pub broke: bool,
    /// Where our shot landed on them, in their own frame (feet at the origin, turned to their yaw), when our claim of
    /// it is known.
    pub local: Option<Vec3>,
}

/// The shield flash a confirm shows: (zone, tier, broke) when the shot met a shield (the host's confirm says the
/// part's tier; 0: no shield took it), else `None`.
pub fn shield_flash(c: &HitConfirm) -> Option<(Zone, u8, bool)> {
    (c.tier > 0 && (c.kind == HitKind::Shield || c.shield_broke)).then_some((c.zone, c.tier, c.shield_broke))
}

/// Where the shield shows on a body: the centre and half size (its own frame) of the hitbox of `zone` nearest the
/// spot hit (an arm: the arm hit), on the body's hitbox profile `body` in `stance`.
pub fn shield_box(
    data: &vetf_sim::GameData,
    body: u8,
    stance: vetf_sim::movement::Stance,
    zone: Zone,
    spot: Option<Vec3>,
) -> Option<(Vec3, Vec3)> {
    let pose = Pose::new(Vec3::ZERO, 0.0, stance).with_body(body);
    zone_boxes(data, &pose)
        .filter(|b| b.zone == zone && !b.guard)
        .min_by(|a, b| {
            let d = |c: Vec3| spot.map_or(0.0, |s| c.distance_squared(s));
            d(a.center).total_cmp(&d(b.center))
        })
        .map(|b| (b.center, b.half))
}

/// The whole body as the shield covers it: the centre and half size of all its hitboxes, in its own frame.
pub fn body_box(data: &vetf_sim::GameData, body: u8, stance: vetf_sim::movement::Stance) -> (Vec3, Vec3) {
    let pose = Pose::new(Vec3::ZERO, 0.0, stance).with_body(body);
    let (lo, hi) = zone_boxes(data, &pose)
        .filter(|b| !b.guard)
        .fold((Vec3::MAX, Vec3::MIN), |(lo, hi), b| (lo.min(b.center - b.half), hi.max(b.center + b.half)));
    ((lo + hi) * 0.5, (hi - lo) * 0.5)
}

/// A flashing shield shell over a body part or the whole body: its own material, swelling and fading over its life.
#[derive(Component, Default)]
pub(crate) struct ShieldShell {
    age: f32,
    life: f32,
    /// Its scale at the hit (the hitbox's half size times `shell_scale`).
    base: Vec3,
    color: LinearRgba,
    alpha: f32,
    material: Handle<StandardMaterial>,
}

/// A shard of a cracked or shattered shield, flying.
#[derive(Component)]
pub(crate) struct Shard {
    vel: Vec3,
    axis: Vec3,
    spin: f32,
    age: f32,
    life: f32,
    size: f32,
}

/// The ring flash of a breaking shield: its own material, fading as it grows.
#[derive(Component)]
pub(crate) struct BreakRing {
    age: f32,
    /// Its radius at the break (m).
    radius: f32,
    material: Handle<StandardMaterial>,
    color: LinearRgba,
}

/// The shards' mesh and a glowing material per tier, the shell's sphere and the break's ring.
#[derive(Resource, Default)]
pub(crate) struct ShardAssets {
    mesh: Option<Handle<Mesh>>,
    materials: HashMap<u8, Handle<StandardMaterial>>,
    sphere: Option<Handle<Mesh>>,
    ring: Option<Handle<Mesh>>,
}

/// A small repeatable random number stream for the shards' directions.
fn next_random(state: &mut u32) -> f32 {
    *state ^= *state << 13;
    *state ^= *state >> 17;
    *state ^= *state << 5;
    (*state & 0xFFFF) as f32 / 65535.0
}

/// A flat ring around +Y of radius 1 (a torus of `tube` radius), for a breaking shield.
fn ring_mesh(tube: f32) -> Mesh {
    use bevy::asset::RenderAssetUsages;
    use bevy::mesh::{Indices, PrimitiveTopology};
    let (seg, ring) = (32u32, 6u32);
    let mut positions = Vec::new();
    let mut normals = Vec::new();
    let mut indices = Vec::new();
    for i in 0..=seg {
        let a = std::f32::consts::TAU * i as f32 / seg as f32;
        let out = Vec3::new(a.cos(), 0.0, a.sin());
        for j in 0..=ring {
            let b = std::f32::consts::TAU * j as f32 / ring as f32;
            let n = out * b.cos() + Vec3::Y * b.sin();
            positions.push((out + n * tube).to_array());
            normals.push(n.to_array());
        }
    }
    let row = ring + 1;
    for i in 0..seg {
        for j in 0..ring {
            let (k0, k1) = (i * row + j, (i + 1) * row + j);
            indices.extend_from_slice(&[k0, k1, k0 + 1, k0 + 1, k1, k1 + 1]);
        }
    }
    let uvs = vec![[0.0, 0.0]; positions.len()];
    Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::default())
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
        .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, uvs)
        .with_inserted_indices(Indices::U32(indices))
}

/// A shot of ours a shield took: a shell over that body part's hitbox flashes in its tier colour and sheds a few
/// shards; the shot that breaks it shatters it, with more shards and a ring.
#[allow(clippy::too_many_arguments)]
pub(crate) fn flash_shields(
    mut commands: Commands,
    feel: Res<FeelData>,
    data: Res<Data>,
    mut hits: MessageReader<ShieldHit>,
    players: Query<(&GlobalTransform, &PlayerMove, &PlayerLoadout), With<PlayerVisual>>,
    shards: Query<(), With<Shard>>,
    mut assets: ResMut<ShardAssets>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut seed: Local<u32>,
) {
    let f = &feel.shield;
    let mut room = f.max_shards.saturating_sub(shards.iter().count());
    for hit in hits.read() {
        let Ok((root, mv, loadout)) = players.get(hit.player) else { continue };
        let body = data.body_of(&loadout.0.frame);
        let Some((center, half)) = shield_box(&data, body, mv.0.stance, hit.zone, hit.local) else { continue };
        let color = tier_color(hit.tier);
        // The shells, on the player (they follow them), each its own material to fade: bright where the shot met the
        // shield, and the whole shield faintly round the body (DIRECTION_LOG 83: it is one shield); the last of the fuel
        // lights all of it.
        let base = half * f.shell_scale;
        let sphere = assets.sphere.get_or_insert_with(|| meshes.add(Sphere::new(1.0).mesh().ico(3).unwrap())).clone();
        let whole = body_box(&data, body, mv.0.stance);
        let all = if hit.broke { f.shell_alpha } else { f.body_alpha };
        for (center, base, alpha) in [(center, base, f.shell_alpha), (whole.0, whole.1 * f.shell_scale, all)] {
            let material = materials.add(StandardMaterial {
                base_color: Color::from(color * f.shell_glow).with_alpha(alpha),
                unlit: true,
                alpha_mode: AlphaMode::Blend,
                ..default()
            });
            commands.spawn((
                ShieldShell { age: 0.0, life: f.flash_s.max(1e-3), base, color, alpha, material: material.clone() },
                Mesh3d(sphere.clone()),
                MeshMaterial3d(material),
                Transform::from_translation(center).with_scale(base),
                NotShadowCaster,
                NotShadowReceiver,
                ChildOf(hit.player),
            ));
        }
        // The shards fly off where the shot met the shell (the part's front without a claim), out from its middle.
        let mid = root.transform_point(center);
        let toward = hit.local.map_or(Vec3::NEG_Z * half.z, |l| l - center);
        let spot = root.transform_point(center + toward.normalize_or(Vec3::NEG_Z) * base.max_element());
        let out = (spot - mid).normalize_or(Vec3::Y);
        let spec: Shards = if hit.broke { f.shatter } else { f.crack };
        let mesh = assets.mesh.get_or_insert_with(|| meshes.add(Tetrahedron::default())).clone();
        let shard_mat = assets
            .materials
            .entry(hit.tier)
            .or_insert_with(|| {
                materials.add(StandardMaterial { base_color: Color::from(color * 1.8), unlit: true, ..default() })
            })
            .clone();
        let mut state = if *seed == 0 { 0x2545_F491 } else { *seed };
        let n = (spec.count as usize).min(room);
        room -= n;
        let fly = &f.shards;
        for _ in 0..n {
            let mut r = || next_random(&mut state) * 2.0 - 1.0;
            let scatter = Vec3::new(r(), r(), r()) * fly.scatter + Vec3::Y * fly.lift;
            let dir = (out + scatter).normalize_or(Vec3::Y);
            let speed = spec.speed_mps * (1.0 - fly.speed_jitter + fly.speed_jitter * r());
            let axis = Vec3::new(r(), r(), r()).normalize_or(Vec3::X);
            let size = spec.size_m * (1.0 - fly.size_jitter * 0.5 + fly.size_jitter * r().abs());
            commands.spawn((
                Shard {
                    vel: dir * speed,
                    axis,
                    spin: f.spin_rps * std::f32::consts::TAU,
                    age: 0.0,
                    life: spec.life_s,
                    size,
                },
                Mesh3d(mesh.clone()),
                MeshMaterial3d(shard_mat.clone()),
                Transform::from_translation(spot + scatter * base.max_element() * fly.spread)
                    .with_scale(Vec3::splat(size)),
                NotShadowCaster,
                NotShadowReceiver,
                DespawnOnExit(AppState::InGame),
            ));
        }
        *seed = state;
        if hit.broke {
            let glow = color * 2.0;
            let material = materials.add(StandardMaterial {
                base_color: Color::from(glow),
                unlit: true,
                alpha_mode: AlphaMode::Blend,
                ..default()
            });
            let ring = assets.ring.get_or_insert_with(|| meshes.add(ring_mesh(0.06))).clone();
            let radius = base.x.max(base.z) * 1.1;
            commands.spawn((
                BreakRing { age: 0.0, radius, material: material.clone(), color: glow },
                Mesh3d(ring),
                MeshMaterial3d(material),
                Transform::from_translation(mid).with_scale(Vec3::splat(radius)),
                NotShadowCaster,
                NotShadowReceiver,
                DespawnOnExit(AppState::InGame),
            ));
        }
    }
}

/// A shell's look at `k` of its life (0..1): (scale over its base, alpha share): it swells a little as it fades out.
pub fn shell_look(k: f32, pulse_scale: f32) -> (f32, f32) {
    let k = k.clamp(0.0, 1.0);
    (1.0 + pulse_scale * k, 1.0 - k)
}

/// Shields fade and swell, then go.
pub(crate) fn fade_shells(
    mut commands: Commands,
    time: Res<Time>,
    feel: Res<FeelData>,
    mut shells: Query<(Entity, &mut ShieldShell, &mut Transform)>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let f = &feel.shield;
    for (e, mut s, mut t) in &mut shells {
        s.age += time.delta_secs();
        if s.age >= s.life {
            commands.entity(e).despawn();
            continue;
        }
        let (scale, alpha) = shell_look(s.age / s.life, f.pulse_scale);
        t.scale = s.base * scale;
        if let Some(mut m) = materials.get_mut(&s.material) {
            m.base_color = Color::from(s.color * f.shell_glow).with_alpha(s.alpha * alpha);
        }
    }
}

/// Shards fly out, fall, spin and shrink away; break rings grow and fade.
pub(crate) fn fly_shards(
    mut commands: Commands,
    time: Res<Time>,
    feel: Res<FeelData>,
    mut shards: Query<(Entity, &mut Shard, &mut Transform), Without<BreakRing>>,
    mut rings: Query<(Entity, &mut BreakRing, &mut Transform), Without<Shard>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let (dt, f) = (time.delta_secs(), &feel.shield);
    for (e, mut s, mut t) in &mut shards {
        s.age += dt;
        if s.age >= s.life {
            commands.entity(e).despawn();
            continue;
        }
        s.vel.y -= f.gravity_mps2 * dt;
        s.vel *= (-f.shards.drag_per_s.max(0.0) * dt).exp();
        t.translation += s.vel * dt;
        t.rotate(Quat::from_axis_angle(s.axis, s.spin * dt));
        let k = s.age / s.life;
        t.scale = Vec3::splat(s.size * (1.0 - k * k));
    }
    for (e, mut r, mut t) in &mut rings {
        r.age += dt;
        let k = r.age / f.ring_s.max(1e-3);
        if k >= 1.0 {
            commands.entity(e).despawn();
            continue;
        }
        t.scale = Vec3::splat(r.radius * (1.0 + (f.ring_grow - 1.0) * k));
        if let Some(mut m) = materials.get_mut(&r.material) {
            m.base_color = Color::from(r.color.with_alpha(1.0 - k));
        }
    }
}

/// When `--demo-ui hit-fx` fires the next tracer and the next hit, and how many of each so far.
#[derive(Default)]
pub(crate) struct DemoClock {
    tracer_at: f32,
    hit_at: f32,
    tracers: u32,
    hits: u32,
}

/// `--demo-ui hit-fx`: for screenshots, our view stays on the nearest other player, who is hit over and over, cycling through the
/// marker kinds (a shield hit, flesh, a headshot, a broken shield, a kill), the shield hits flashing on the part hit
/// (the broken one shattering), while tracers fly both ways: ours from the gun to them, theirs past our head.
#[allow(clippy::too_many_arguments)]
pub(crate) fn demo_hit_fx(
    cli: Res<Cli>,
    time: Res<Time>,
    settings: Res<Settings>,
    rig: Res<super::ViewmodelRig>,
    mut control: ResMut<crate::client::LocalControl>,
    me: Query<(&PlayerMove, &PlayerWeapon, &PlayerLoadout), With<Controlled>>,
    players: Query<(&PlayerId, &PlayerMove, &PlayerLook), (With<PlayerVisual>, Without<Controlled>)>,
    mut feedback: ResMut<Feedback>,
    mut clock: Local<DemoClock>,
) {
    if cli.demo_ui.as_deref() != Some("hit-fx") {
        return;
    }
    let Some((mine, weapon, loadout)) = me.iter().next() else { return };
    let eye = mine.0.eye_pos();
    let Some((id, mv, look)) =
        players.iter().min_by(|a, b| a.1.0.pos.distance_squared(eye).total_cmp(&b.1.0.pos.distance_squared(eye)))
    else {
        return;
    };
    // Our view stays on them.
    let to = mv.0.eye_pos() - Vec3::Y * 0.4 - eye;
    control.yaw = (-to.x).atan2(-to.z);
    control.pitch = to.y.atan2(to.xz().length());
    let t = time.elapsed_secs();
    if t >= clock.tracer_at {
        clock.tracer_at = t + 0.12;
        clock.tracers += 1;
        let theirs = mv.0.eye_pos();
        if clock.tracers.is_multiple_of(2) {
            let ads = weapon.0.ads;
            let fov = super::camera_fov(&settings.mouse, control.scope.of(loadout.0.held(&weapon.0)), ads);
            let lens = super::viewmodel_lens(fov, settings.mouse.viewmodel_fov);
            let at = vetf_sim::input::view_rotation(control.yaw, control.pitch);
            let from = eye + at * super::own_tracer_start(&rig, ads, lens);
            feedback.tracers.push((from, mv.0.pos + Vec3::Y * 1.3, 0.0, true, 1.0, false));
        } else {
            let past = (eye - theirs).normalize_or(Vec3::X);
            let side = past.cross(Vec3::Y).normalize_or(Vec3::X) * 0.8;
            // Long, so one is always in flight: a screenshot catches a streak.
            feedback.tracers.push((theirs, eye + side + past * 60.0, 0.0, false, 1.0, false));
        }
    }
    if t < clock.hit_at {
        return;
    }
    clock.hit_at = t + 0.3;
    clock.hits += 1;
    let n = clock.hits;
    debug!("demo hit {n} on {:x} standing at {}", id.0, mv.0.pos);
    // Each kind's spot (height, across), on the side facing us: chest, a little right, the head, a little left,
    // the hips.
    let toward = Quat::from_rotation_y(-look.yaw) * (eye - mv.0.pos).with_y(0.0).normalize_or(Vec3::NEG_Z);
    let spots = [(1.25, 0.0), (1.15, 0.12), (1.62, 0.0), (1.3, -0.15), (1.0, 0.05)];
    let (height, across) = spots[n as usize % spots.len()];
    let local = toward * 0.25 + toward.cross(Vec3::Y) * across + Vec3::Y * height;
    let (kind, zone, broke) = match n % 5 {
        0 => (HitKind::Shield, Zone::Torso, false),
        1 => (HitKind::Health, Zone::Torso, false),
        2 => (HitKind::Health, Zone::Head, false),
        3 => (HitKind::Shield, Zone::Arms, true),
        _ => (HitKind::Kill, Zone::Torso, false),
    };
    let seq = 1_000_000 + n;
    feedback.claims.push(ClaimedHit { seq, victim: id.0, local });
    let point = mv.0.pos + Quat::from_rotation_y(look.yaw) * local;
    // The shield hits go through the four grades (a real confirm carries the shield's).
    let tier = if kind == HitKind::Shield { 1 + (n / 5 % 4) as u8 } else { 0 };
    feedback.hits.push(HitConfirm { victim: id.0, zone, kind, shield_broke: broke, seq, point, pellets: 1, tier });
}

#[cfg(test)]
mod tests {
    use super::*;

    fn confirm(seq: u32, kind: HitKind, zone: Zone) -> HitConfirm {
        let point = Vec3::new(1.0, 1.4, -10.0);
        HitConfirm { victim: 7, zone, kind, shield_broke: false, seq, point, pellets: 1, tier: 0 }
    }

    /// A claim's spot is kept in the victim's own frame, so it follows them as they move and turn.
    #[test]
    fn a_claimed_spot_stays_on_the_player() {
        let (feet, yaw) = (Vec3::new(3.0, 0.5, -8.0), 0.9);
        let point = Vec3::new(3.2, 1.9, -8.3);
        let c = ClaimedHit::new(4, 7, point, feet, yaw);
        let root = Transform::from_translation(feet).with_rotation(Quat::from_rotation_y(yaw));
        assert!(root.transform_point(c.local).abs_diff_eq(point, 1e-5), "the same spot where it hit");
        let moved = Transform::from_translation(feet + Vec3::X * 2.0).with_rotation(Quat::from_rotation_y(yaw + 1.0));
        let there = moved.transform_point(c.local);
        assert!((there.y - point.y).abs() < 1e-5 && there.distance(moved.translation) - point.distance(feet) < 1e-5);
    }

    /// A confirm finds our claim by shot number and victim; without one it marks the confirm's point.
    #[test]
    fn a_confirm_marks_the_spot_our_shot_claimed() {
        let claims = [
            (ClaimedHit { seq: 3, victim: 7, local: Vec3::Y }, 0.1),
            (ClaimedHit { seq: 4, victim: 8, local: Vec3::X }, 0.0),
        ];
        let m = Marker::of(&confirm(3, HitKind::Health, Zone::Head), &claims);
        assert_eq!(m.anchor, Anchor::On { victim: 7, local: Vec3::Y });
        assert!(m.head);
        let lost = Marker::of(&confirm(4, HitKind::Shield, Zone::Torso), &claims);
        assert_eq!(lost.anchor, Anchor::At(Vec3::new(1.0, 1.4, -10.0)), "seq 4 hit another player");
    }

    /// Colours follow the HUD's rules; a broken arc and a kill get a ring; the markers pop, then fade fast.
    #[test]
    fn markers_pop_fade_and_take_the_hud_colours() {
        let h = FeelData::embedded().hits;
        let enemy = kit::ENEMY;
        let mk = |kind, head, broke| Marker { anchor: Anchor::At(Vec3::ZERO), kind, head, broke, tier: 2, pellets: 1, age: 0.0 };
        assert_eq!(mk(HitKind::Shield, false, false).color(enemy), (kit::TIERS[2], false));
        assert_eq!(mk(HitKind::Shield, false, true).color(enemy), (kit::TIERS[2], true), "a broken arc rings");
        assert_eq!(mk(HitKind::Health, false, false).color(enemy), (Color::WHITE, false));
        assert_eq!(mk(HitKind::Health, true, false).color(enemy).0, kit::TIERS[4], "a headshot is gold");
        assert_eq!(mk(HitKind::Kill, true, false).color(enemy), (enemy, true));
        let mut m = mk(HitKind::Health, false, false);
        let (pop, a0) = m.look(&h).unwrap();
        assert!(pop > 1.2 && a0 == 1.0, "pops in");
        m.age = h.pop_s;
        assert!((m.look(&h).unwrap().0 - 1.0).abs() < 1e-5, "settles at its size");
        m.age = h.life_s * 0.75;
        let (_, a) = m.look(&h).unwrap();
        assert!(a > 0.0 && a < 1.0, "fading");
        m.age = h.life_s;
        assert_eq!(m.look(&h), None, "gone");
        assert!(h.life_s < 0.6, "fast");
        let kill = Marker { age: h.pop_s, ..mk(HitKind::Kill, false, false) };
        assert!(kill.look(&h).unwrap().0 > 1.0, "a kill marker is bigger");
        // A shotgun shot's pellets on one player are one marker, larger the more landed (round 5).
        let shot = |pellets| Marker { pellets, age: h.pop_s, ..mk(HitKind::Health, false, false) }.look(&h).unwrap().0;
        assert!(shot(8) > shot(3) && shot(3) > shot(1) && (shot(1) - 1.0).abs() < 1e-5);
        assert!(shot(8) < 1.5, "still a marker, not a target");
        let m = Marker::of(&HitConfirm { pellets: 6, ..confirm(3, HitKind::Health, Zone::Torso) }, &[]);
        assert_eq!(m.pellets, 6);
    }

    #[test]
    fn hit_markers_follow_the_setting() {
        assert!(hit_marker_shown(HitMarkers::ShieldFlesh, HitKind::Shield));
        assert!(!hit_marker_shown(HitMarkers::FleshOnly, HitKind::Shield));
        assert!(hit_marker_shown(HitMarkers::FleshOnly, HitKind::Health));
        assert!(hit_marker_shown(HitMarkers::FleshOnly, HitKind::Kill));
        assert!(!hit_marker_shown(HitMarkers::Off, HitKind::Kill));
    }

    /// The marker sits where the world point is drawn: centre ahead, right to the right, nothing behind.
    #[test]
    fn markers_land_where_the_point_is_drawn() {
        let cam = Transform::from_xyz(0.0, 1.6, 0.0).with_rotation(Quat::from_rotation_y(0.4));
        let vfov = 70f32.to_radians();
        let ahead = cam.translation + cam.forward() * 20.0;
        assert!(on_screen(&cam, vfov, 16.0 / 9.0, ahead).unwrap().abs_diff_eq(Vec2::splat(0.5), 1e-5));
        let right = on_screen(&cam, vfov, 16.0 / 9.0, ahead + cam.right() * 2.0).unwrap();
        let up = on_screen(&cam, vfov, 16.0 / 9.0, ahead + Vec3::Y * 2.0).unwrap();
        assert!(right.x > 0.5 && (right.y - 0.5).abs() < 1e-5 && up.y < 0.5);
        assert_eq!(on_screen(&cam, vfov, 16.0 / 9.0, cam.translation - cam.forward() * 5.0), None);
        // The top edge of the view is the top of the screen.
        let edge = cam.translation + cam.rotation * Vec3::new(0.0, (vfov * 0.5).tan() * 10.0, -10.0);
        assert!(on_screen(&cam, vfov, 16.0 / 9.0, edge).unwrap().y.abs() < 1e-5);
    }

    /// A confirm a shield took flashes that part's shield in its tier (the host's confirm says the tier); a shot that
    /// breaks it shatters it; flesh hits, and hits on a part without a shield, show none.
    #[test]
    fn a_shield_hit_flashes_on_the_part_hit() {
        let c = |kind, zone, tier, broke| HitConfirm { tier, shield_broke: broke, ..confirm(1, kind, zone) };
        assert_eq!(shield_flash(&c(HitKind::Shield, Zone::Torso, 3, false)), Some((Zone::Torso, 3, false)));
        assert_eq!(shield_flash(&c(HitKind::Health, Zone::Arms, 1, true)), Some((Zone::Arms, 1, true)), "a break");
        assert_eq!(shield_flash(&c(HitKind::Kill, Zone::Head, 4, true)), Some((Zone::Head, 4, true)));
        assert_eq!(shield_flash(&c(HitKind::Health, Zone::Legs, 2, false)), None, "flesh: the shield was down");
        assert_eq!(shield_flash(&c(HitKind::Shield, Zone::Legs, 0, false)), None, "no tier: nothing to show");
        // The whole shield is round every part.
        let d = vetf_sim::GameData::embedded();
        let (mid, all) = body_box(&d, 0, vetf_sim::movement::Stance::Stand);
        for z in Zone::ALL {
            let (c, h) = shield_box(&d, 0, vetf_sim::movement::Stance::Stand, z, None).unwrap();
            assert!(((c - mid).abs() + h).cmple(all + 1e-4).all(), "{z:?} is inside");
        }
        // The shell sits over the part's hitbox (an arm hit: that arm), and swells while it fades.
        let d = vetf_sim::GameData::embedded();
        let stand = vetf_sim::movement::Stance::Stand;
        let (head, half) = shield_box(&d, 0, stand, Zone::Head, None).unwrap();
        assert!(head.y > 1.4 && half.min_element() > 0.0, "the head's box: {head}");
        let left = shield_box(&d, 0, stand, Zone::Arms, Some(Vec3::new(0.4, 1.2, 0.0))).unwrap().0;
        let right = shield_box(&d, 0, stand, Zone::Arms, Some(Vec3::new(-0.4, 1.2, 0.0))).unwrap().0;
        assert!(left.x > 0.0 && right.x < 0.0, "the arm hit: {left} / {right}");
        let pulse = FeelData::embedded().shield.pulse_scale;
        assert_eq!(shell_look(0.0, pulse), (1.0, 1.0), "at the hit: its size, fully lit");
        let (scale, alpha) = shell_look(0.5, pulse);
        assert!(scale > 1.0 && alpha < 1.0);
        assert_eq!(shell_look(1.0, pulse).1, 0.0, "gone at the end");
    }
}
