//! Comment pins (DIRECTION_LOG 64; `vetf_sim::kit::pins`): in the builder (F8), F9 on a spot drops a pin there with
//! the note typed (the same box as the note to Claude, which is still sent). The map's pins are listed in the
//! builder with their status and the agent's reply; a click flies to one, DELETE removes it. Every pin stands in
//! the world as a marker (coral: open, teal: done), in the builder and in a capture job that asks for the pins'
//! pictures (`pins: Some("open")`).
//!
//! The pins are data: `assets/data/maps/<map>/comments.ron`. The file is read again when it changes, so an agent's
//! reply shows in the builder a moment after it is written.

use crate::AppState;
use crate::build_editor::{EditorAction, EditorActive, EditorState};
use crate::config::CurrentLevel;
use bevy::light::NotShadowCaster;
use bevy::prelude::*;
use vetf_sim::kit::pins::{PinStatus, Pins};

/// The pins of the map on screen.
#[derive(Resource, Default)]
pub struct PinBoard {
    pub pins: Pins,
    /// A capture job wants the markers in its pictures.
    pub capture: bool,
    /// The comments file as it was last read (its modification time and length).
    stamp: Option<(std::time::SystemTime, u64)>,
    next_poll: f32,
    /// Bumped when the markers must be built again.
    rev: u32,
    drawn: Option<(u32, bool)>,
}

#[derive(Component)]
struct PinMarker;

pub struct BuildPinsPlugin;

impl Plugin for BuildPinsPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<PinBoard>()
            .add_systems(Update, (drop_and_delete, poll_pins, draw_markers).chain().run_if(in_state(AppState::InGame)));
    }
}

/// The map id the pins are stored under: the level's name as the maps' data folders spell it.
fn map_id(level: &CurrentLevel, layer: Option<&crate::build_layer::MapLayer>) -> String {
    match layer {
        Some(l) if !l.map.is_empty() && l.level == level.0.name => l.map.clone(),
        _ => level.0.name.trim().to_ascii_lowercase().replace([' ', '/', '\\'], "_"),
    }
}

fn now() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs())
}

/// A sent note drops a pin where the cursor points (where the camera is when it points at nothing); DELETE on a
/// listed pin removes it.
fn drop_and_delete(
    mut actions: MessageReader<EditorAction>,
    active: Res<EditorActive>,
    mut s: ResMut<EditorState>,
    mut board: ResMut<PinBoard>,
    cams: Query<&Transform, With<crate::render::ViewCamera>>,
) {
    let root = crate::config::assets_root();
    for action in actions.read() {
        if !active.0 || board.pins.map_id.is_empty() {
            continue;
        }
        match action {
            EditorAction::SendNote(text) if !text.trim().is_empty() => {
                let origin = s.document().map_or([0.0; 3], |d| d.origin);
                let eye = cams.iter().next().map(|t| {
                    let p = t.translation;
                    [p.x as f64 + origin[0], -p.z as f64 + origin[1], p.y as f64 + origin[2]]
                });
                let Some(at) = s.cursor_point.or(eye) else { continue };
                let rules = vetf_sim::kit::Catalog::load(root).kit.pins;
                let id = board.pins.add(at, eye, text, now(), &rules);
                match board.pins.save(root) {
                    Ok(()) => s.status = format!("Pin {id} dropped · note sent to Claude"),
                    Err(e) => s.status = format!("The pin was not saved: {e}"),
                }
            }
            EditorAction::DeletePin(id) => {
                if board.pins.remove(id) {
                    match board.pins.save(root) {
                        Ok(()) => s.status = format!("Pin {id} deleted"),
                        Err(e) => s.status = format!("The pins were not saved: {e}"),
                    }
                }
            }
            _ => continue,
        }
        board.rev += 1;
        board.stamp = None;
        s.pins = board.pins.pins.clone();
        s.ui_revision += 1;
    }
}

/// Read the map's comments file when the map changes, and again whenever the file does.
fn poll_pins(
    time: Res<Time<Real>>,
    level: Option<Res<CurrentLevel>>,
    layer: Option<Res<crate::build_layer::MapLayer>>,
    mut board: ResMut<PinBoard>,
    mut s: Option<ResMut<EditorState>>,
) {
    let Some(level) = level else { return };
    let map = map_id(&level, layer.as_deref());
    let new_map = board.pins.map_id != map;
    if !new_map && time.elapsed_secs() < board.next_poll {
        return;
    }
    board.next_poll = time.elapsed_secs() + 1.0;
    let root = crate::config::assets_root();
    let stamp = std::fs::metadata(vetf_sim::kit::pins::path(root, &map))
        .ok()
        .map(|m| (m.modified().unwrap_or(std::time::UNIX_EPOCH), m.len()));
    if !new_map && stamp == board.stamp {
        return;
    }
    board.stamp = stamp;
    match Pins::load(root, &map) {
        Ok(pins) => {
            if pins != board.pins {
                board.pins = pins;
                board.rev += 1;
            }
        }
        Err(e) => {
            warn!("pins: {e}");
            if new_map {
                board.pins = Pins { map_id: map, pins: Vec::new() };
                board.rev += 1;
            }
        }
    }
    if let Some(s) = s.as_mut()
        && s.pins != board.pins.pins
    {
        s.pins = board.pins.pins.clone();
        s.ui_revision += 1;
    }
}

/// The markers: a thin post with a ball on top at each pin, lit by nothing (they read in any light).
fn draw_markers(
    mut commands: Commands,
    active: Res<EditorActive>,
    mut board: ResMut<PinBoard>,
    old: Query<Entity, With<PinMarker>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let show = active.0 || board.capture;
    let want = (board.rev, show);
    // a new level took the markers with it
    if board.drawn == Some(want) && (!show || board.pins.pins.is_empty() || !old.is_empty()) {
        return;
    }
    board.drawn = Some(want);
    for e in &old {
        commands.entity(e).try_despawn();
    }
    if !show || board.pins.pins.is_empty() {
        return;
    }
    let (h, w) = vetf_sim::kit::Catalog::load(crate::config::assets_root()).kit.pins.marker_m;
    let post = meshes.add(Cuboid::new(w * 0.25, h, w * 0.25));
    let ball = meshes.add(Sphere::new(w * 0.5));
    let paint = |c: Color| StandardMaterial { base_color: c, unlit: true, ..default() };
    let open = materials.add(paint(Color::srgb(1.0, 0.36, 0.3)));
    let done = materials.add(paint(Color::srgb(0.2, 0.85, 0.75)));
    for p in &board.pins.pins {
        let material = if p.status == PinStatus::Open { open.clone() } else { done.clone() };
        let at = Vec3::new(p.position[0] as f32, p.position[2] as f32, -p.position[1] as f32);
        for (mesh, up) in [(post.clone(), h * 0.5), (ball.clone(), h + w * 0.5)] {
            commands.spawn((
                Name::new(format!("Pin {}", p.id)),
                PinMarker,
                Mesh3d(mesh),
                MeshMaterial3d(material.clone()),
                Transform::from_translation(at + Vec3::Y * up),
                NotShadowCaster,
                DespawnOnExit(AppState::InGame),
            ));
        }
    }
}
