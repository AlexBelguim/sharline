//! The builder's on-screen handles (art/briefs/showhome_v3_handoff/04_BUILDER_UX.md, section 4): move along an
//! axis (x east red, y north green, z up blue), turn on a ring (props and markers only turn about the vertical),
//! and scale (a prop's one uniform handle; a hedge's three size handles). Grid and angle snapping unless Shift is
//! held; world or local axes (L). A drag is one undo step: each frame it takes back its own last step and puts
//! the new one in (`EditSession::transaction`), and the collision preview waits until the drag ends.
//!
//! Frames: design metres are x east, y north, z up; Bevy is x east, y up, z south (`design_to_bevy`).
use crate::build_editor::{EditorActive, EditorState};
use bevy::prelude::*;
use vetf_sim::build_mode::{self as bm, EditCommand, EditableItem};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum GizmoMode {
    #[default]
    Move,
    Rotate,
    Scale,
}

impl GizmoMode {
    pub fn label(self) -> &'static str {
        match self {
            GizmoMode::Move => "MOVE · G",
            GizmoMode::Rotate => "ROTATE · R",
            GizmoMode::Scale => "SCALE · T",
        }
    }
}

/// The handle a drag holds: an axis (0 x east, 1 y north, 2 z up) to move or size along, the ring, or the
/// uniform scale knob.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Handle {
    Axis(usize),
    Ring,
    Uniform,
}

/// One drag in progress: the handle, where it started, and the selection as it was.
#[derive(Clone, Debug)]
pub struct Drag {
    pub handle: Handle,
    pub pivot: Vec3,
    pub axis: Vec3,
    /// The axis parameter (metres) or the screen angle (radians) or the cursor's y (px) at the start.
    pub start: f32,
    pub items: Vec<EditableItem>,
    /// This drag has put a step in the history (taken back before the next one).
    pub applied: bool,
}

/// Bevy direction of design axis `i` (0 x east, 1 y north, 2 z up), turned by `yaw_deg` about the vertical for
/// local axes.
pub fn axis_dir(i: usize, yaw_deg: f64, local: bool) -> Vec3 {
    let world = [Vec3::X, Vec3::NEG_Z, Vec3::Y][i.min(2)];
    if local && i < 2 { Quat::from_rotation_y(yaw_deg.to_radians() as f32) * world } else { world }
}

/// A Bevy vector in design metres (x east, y north, z up).
pub fn to_design(v: Vec3) -> [f64; 3] {
    [v.x as f64, -v.z as f64, v.y as f64]
}

/// The handles' length in metres: a fixed share of the camera distance, so they keep their size on screen.
pub fn handle_len(camera: Vec3, pivot: Vec3) -> f32 {
    (camera.distance(pivot) * 0.14).max(0.35)
}

/// How far along the line `axis_o + t * axis_d` (unit) the closest point to a ray is (`None`: parallel).
pub fn along_axis(ray_o: Vec3, ray_d: Vec3, axis_o: Vec3, axis_d: Vec3) -> Option<f32> {
    let w = ray_o - axis_o;
    let (a, b, c, d, e) = (axis_d.dot(axis_d), axis_d.dot(ray_d), ray_d.dot(ray_d), axis_d.dot(w), ray_d.dot(w));
    let den = a * c - b * b;
    (den.abs() > 1e-6).then(|| (c * d - b * e) / den)
}

/// The distance (px) from `p` to the segment `a`-`b` on screen.
pub fn dist_to_segment(p: Vec2, a: Vec2, b: Vec2) -> f32 {
    let ab = b - a;
    let t = if ab.length_squared() > 1e-6 { ((p - a).dot(ab) / ab.length_squared()).clamp(0.0, 1.0) } else { 0.0 };
    p.distance(a + ab * t)
}

/// `v` rounded to a multiple of `step` (unchanged with no step).
pub fn snap(v: f64, step: f64) -> f64 {
    if step > 0.0 { (v / step).round() * step } else { v }
}

/// The screen angle (radians, counter-clockwise, screen y down) of `p` about `c`.
pub fn screen_angle(p: Vec2, c: Vec2) -> f32 {
    (-(p.y - c.y)).atan2(p.x - c.x)
}

/// An item's yaw (degrees), if it turns.
pub fn yaw_of(item: &EditableItem) -> Option<f64> {
    match item {
        EditableItem::Prop(p) => Some(p.yaw_deg),
        EditableItem::Foliage(p) => Some(p.yaw_deg),
        EditableItem::Spawn(p) => Some(p.yaw_deg),
        EditableItem::Extract(p) => Some(p.yaw_deg),
        EditableItem::Decal(p) => Some(p.yaw_deg),
        EditableItem::Blockout(p) => Some(p.yaw_deg),
        _ => None,
    }
}

/// The edits a drag makes from the selection as it started: move every item by `delta` (design metres), turn
/// them all by `turn_deg` about the pivot (design xy), or scale them (props: `scale_mult`, clamped; a hedge's
/// size: `resize` on one axis, `None` elsewhere).
pub fn drag_commands(
    start: &[EditableItem],
    pivot_design: [f64; 3],
    delta: [f64; 3],
    turn_deg: f64,
    scale_mult: f64,
    resize: Option<(usize, f64)>,
    (min_scale, max_scale): (f64, f64),
) -> Vec<EditCommand> {
    let mut out = Vec::new();
    let (sin, cos) = turn_deg.to_radians().sin_cos();
    for item in start {
        let id = item.id().to_string();
        if item.locked() {
            continue;
        }
        let p = item.position();
        if delta != [0.0; 3] || turn_deg != 0.0 {
            let (dx, dy) = (p[0] - pivot_design[0], p[1] - pivot_design[1]);
            let turned = [pivot_design[0] + dx * cos - dy * sin, pivot_design[1] + dx * sin + dy * cos];
            out.push(EditCommand::Move {
                id: id.clone(),
                position: [turned[0] + delta[0], turned[1] + delta[1], p[2] + delta[2]],
            });
        }
        if turn_deg != 0.0
            && let Some(yaw) = yaw_of(item)
        {
            let tilt = match item {
                EditableItem::Prop(p) => p.tilt_deg,
                EditableItem::Blockout(p) => p.tilt_deg,
                _ => None,
            };
            out.push(EditCommand::Rotate {
                id: id.clone(),
                yaw_deg: (yaw + turn_deg).rem_euclid(360.0),
                tilt_deg: tilt,
            });
        }
        if scale_mult != 1.0
            && let EditableItem::Prop(p) = item
        {
            out.push(EditCommand::Scale { id: id.clone(), scale: (p.scale * scale_mult).clamp(min_scale, max_scale) });
        }
        let sized = match item {
            EditableItem::Foliage(f) => Some(f.dimensions_m),
            EditableItem::Blockout(b) => Some(b.dimensions_m),
            _ => None,
        };
        if let (Some((axis, by)), Some(mut dims)) = (resize, sized) {
            dims[axis] = (dims[axis] + by).max(0.1);
            out.push(EditCommand::Resize { id, dimensions_m: dims });
        }
    }
    out
}

/// The selection the handles work on: the primary item and any added with Ctrl+click, unlocked or not.
pub fn selection(s: &EditorState) -> Vec<EditableItem> {
    let Some(doc) = s.document() else { return vec![] };
    s.selected.iter().chain(s.extra.iter()).filter_map(|id| doc.item(id)).collect()
}

/// The handles' centre: the middle of the selection's positions (design metres).
pub fn pivot(items: &[EditableItem]) -> Option<[f64; 3]> {
    (!items.is_empty()).then(|| {
        let mut sum = [0.0; 3];
        for i in items {
            let p = i.position();
            for k in 0..3 {
                sum[k] += p[k];
            }
        }
        sum.map(|v| v / items.len() as f64)
    })
}

/// A copy of `item` with id `id`, moved so its position is `to` (design metres), unlocked (Ctrl+V).
pub fn moved_copy(item: &EditableItem, id: &str, to: [f64; 3]) -> EditableItem {
    let from = item.position();
    let d = [to[0] - from[0], to[1] - from[1], to[2] - from[2]];
    let mut c = item.clone();
    match &mut c {
        EditableItem::Prop(p) => (p.id, p.position, p.locked) = (id.into(), to, false),
        EditableItem::Foliage(p) => (p.id, p.position, p.locked) = (id.into(), to, false),
        EditableItem::Spawn(p) => (p.id, p.position, p.locked) = (id.into(), to, false),
        EditableItem::Extract(p) => (p.id, p.position, p.locked) = (id.into(), to, false),
        EditableItem::Loot(p) => (p.id, p.position, p.locked) = (id.into(), to, false),
        EditableItem::Decal(p) => (p.id, p.position, p.locked) = (id.into(), to, false),
        EditableItem::Blockout(p) => (p.id, p.position, p.locked) = (id.into(), to, false),
        EditableItem::Kit(p) => (p.id, p.position, p.locked) = (id.into(), to, false),
        EditableItem::Clip(p) => {
            (p.id, p.locked) = (id.into(), false);
            for (k, dk) in d.iter().enumerate() {
                p.min[k] += dk;
                p.max[k] += dk;
            }
        }
    }
    c
}

const GRAB_PX: f32 = 12.0;
const RED: Color = Color::srgb(0.95, 0.3, 0.3);
const GREEN: Color = Color::srgb(0.35, 0.9, 0.4);
const BLUE: Color = Color::srgb(0.35, 0.55, 1.0);
const GOLD: Color = Color::srgb(1.0, 0.8, 0.3);

/// Draw the handles on the selection, grab one with the left button, and drag it.
#[allow(clippy::too_many_arguments)]
pub fn gizmo_system(
    a: Res<EditorActive>,
    mut s: ResMut<EditorState>,
    mouse: Res<ButtonInput<MouseButton>>,
    keys: Res<ButtonInput<KeyCode>>,
    windows: Query<&Window, With<bevy::window::PrimaryWindow>>,
    camera: Query<(&Camera, &GlobalTransform), With<crate::render::ViewCamera>>,
    panels: Query<&Interaction, With<crate::build_editor_ui::EditorPanel>>,
    mut gizmos: Gizmos,
) {
    if !a.0 || s.placement.is_some() || s.hotbar.browser_open {
        s.drag = None;
        return;
    }
    let items = selection(&s);
    let (Some(pivot_design), Some(doc)) = (pivot(&items), s.document()) else {
        s.drag = None;
        return;
    };
    let origin = doc.origin;
    let pivot = Vec3::from_array(bm::collision::design_to_bevy(pivot_design, origin).map(|v| v as f32));
    let (Ok(w), Some((cam, cam_t))) = (windows.single(), camera.iter().next()) else { return };
    let len = handle_len(cam_t.translation(), pivot);
    let yaw = items.first().and_then(yaw_of).unwrap_or(0.0);
    let local = s.gizmo_local;
    // hedges and blockout pieces have a handle per axis (their width, depth and height)
    let foliage = items.iter().all(|i| matches!(i, EditableItem::Foliage(_) | EditableItem::Blockout(_)));
    let to_screen = |p: Vec3| cam.world_to_viewport(cam_t, p).ok();
    // Draw.
    match s.gizmo {
        GizmoMode::Move => {
            for (i, c) in [RED, GREEN, BLUE].into_iter().enumerate() {
                gizmos.arrow(pivot, pivot + axis_dir(i, yaw, local) * len, c);
            }
        }
        GizmoMode::Rotate => {
            gizmos.circle(Isometry3d::new(pivot, Quat::from_rotation_x(-std::f32::consts::FRAC_PI_2)), len, GOLD);
        }
        GizmoMode::Scale if foliage => {
            for (i, c) in [RED, GREEN, BLUE].into_iter().enumerate() {
                let tip = pivot + axis_dir(i, yaw, true) * len;
                gizmos.line(pivot, tip, c);
                gizmos.cube(Transform::from_translation(tip).with_scale(Vec3::splat(len * 0.12)), c);
            }
        }
        GizmoMode::Scale => {
            let tip = pivot + Vec3::Y * len;
            gizmos.line(pivot, tip, GOLD);
            gizmos.cube(Transform::from_translation(tip).with_scale(Vec3::splat(len * 0.15)), GOLD);
        }
    }
    let Some(cursor) = w.cursor_position() else { return };
    let Ok(ray) = cam.viewport_to_world(cam_t, cursor) else { return };
    let free = keys.any_pressed([KeyCode::ShiftLeft, KeyCode::ShiftRight]);
    // Grab.
    if mouse.just_pressed(MouseButton::Left) && !panels.iter().any(|i| *i != Interaction::None) {
        let Some(c) = to_screen(pivot) else { return };
        let axes = s.gizmo == GizmoMode::Move || (s.gizmo == GizmoMode::Scale && foliage);
        let grabbed = if axes {
            (0..3).find_map(|i| {
                let tip = to_screen(pivot + axis_dir(i, yaw, local || s.gizmo == GizmoMode::Scale) * len)?;
                (dist_to_segment(cursor, c, tip) < GRAB_PX).then_some(Handle::Axis(i))
            })
        } else if s.gizmo == GizmoMode::Scale {
            to_screen(pivot + Vec3::Y * len).filter(|t| cursor.distance(*t) < GRAB_PX * 1.5).map(|_| Handle::Uniform)
        } else {
            let near = (0..48).any(|k| {
                let a = k as f32 / 48.0 * std::f32::consts::TAU;
                to_screen(pivot + Vec3::new(a.cos(), 0.0, a.sin()) * len).is_some_and(|p| cursor.distance(p) < GRAB_PX)
            });
            near.then_some(Handle::Ring)
        };
        if let Some(handle) = grabbed {
            let axis = match handle {
                Handle::Axis(i) => axis_dir(i, yaw, local || s.gizmo == GizmoMode::Scale),
                _ => Vec3::Y,
            };
            let start = match handle {
                Handle::Axis(_) => along_axis(ray.origin, *ray.direction, pivot, axis).unwrap_or(0.0),
                Handle::Ring => screen_angle(cursor, c),
                Handle::Uniform => cursor.y,
            };
            s.drag = Some(Drag { handle, pivot, axis, start, items: items.clone(), applied: false });
        }
        return;
    }
    // Drag.
    let Some(drag) = s.drag.clone() else { return };
    if !mouse.pressed(MouseButton::Left) {
        s.drag = None;
        s.status = "Edited · collision preview updating".into();
        return;
    }
    let grid = if s.snap && !free { s.options.position_snap_m } else { 0.0 };
    let angle = if s.snap && !free { s.options.yaw_snap_deg } else { 0.0 };
    let limits = (s.options.min_scale, s.options.max_scale);
    let commands = match drag.handle {
        Handle::Axis(i) => {
            let Some(t) = along_axis(ray.origin, *ray.direction, drag.pivot, drag.axis) else { return };
            let by = snap((t - drag.start) as f64, grid);
            if s.gizmo == GizmoMode::Scale {
                // A hedge grows on both sides across, and upward in height.
                let by = if i < 2 { by * 2.0 } else { by };
                drag_commands(&drag.items, pivot_design, [0.0; 3], 0.0, 1.0, Some((i, by)), limits)
            } else {
                let d = to_design(drag.axis * by as f32);
                drag_commands(&drag.items, pivot_design, d, 0.0, 1.0, None, limits)
            }
        }
        Handle::Ring => {
            let Some(c) = to_screen(drag.pivot) else { return };
            let turn = (screen_angle(cursor, c) - drag.start).to_degrees() as f64;
            let turn = snap((turn + 540.0).rem_euclid(360.0) - 180.0, angle);
            drag_commands(&drag.items, pivot_design, [0.0; 3], turn, 1.0, None, limits)
        }
        Handle::Uniform => {
            let mult = (1.0 + (drag.start - cursor.y) as f64 / 250.0).max(0.1);
            let mult = if free { mult } else { snap(mult, 0.05) };
            drag_commands(&drag.items, pivot_design, [0.0; 3], 0.0, mult, None, limits)
        }
    };
    s.drag_step(commands);
}

#[cfg(test)]
mod tests {
    use super::*;
    use vetf_sim::build_mode::{FoliageKind, FoliageVolume, PropInstance};

    fn prop(id: &str, at: [f64; 3], yaw: f64, scale: f64) -> EditableItem {
        EditableItem::Prop(PropInstance {
            id: id.into(),
            prop_id: "ammo_box".into(),
            position: at,
            yaw_deg: yaw,
            tilt_deg: None,
            scale,
            color_variant: None,
            lootable: false,
            locked: false,
            mode: "all".into(),
        })
    }

    #[test]
    fn axes_point_east_north_up_and_turn_with_local_yaw() {
        assert_eq!(to_design(axis_dir(0, 0.0, false)), [1.0, 0.0, 0.0]);
        assert_eq!(to_design(axis_dir(1, 0.0, false)), [0.0, 1.0, 0.0]);
        assert_eq!(to_design(axis_dir(2, 0.0, false)), [0.0, 0.0, 1.0]);
        // A prop turned 90 deg: its local x points north (the same turn `preview_prop_transform` gives it).
        let d = to_design(axis_dir(0, 90.0, true));
        assert!((d[0]).abs() < 1e-6 && (d[1] - 1.0).abs() < 1e-6, "{d:?}");
        assert_eq!(axis_dir(2, 90.0, true), Vec3::Y, "up stays up");
    }

    #[test]
    fn dragging_along_an_axis_follows_the_cursor_ray() {
        // A ray straight down onto x = 3 meets the east axis through the origin at 3 m.
        let t = along_axis(Vec3::new(3.0, 10.0, 0.0), Vec3::NEG_Y, Vec3::ZERO, Vec3::X).unwrap();
        assert!((t - 3.0).abs() < 1e-5);
        assert!(along_axis(Vec3::ZERO, Vec3::X, Vec3::Y, Vec3::X).is_none(), "parallel");
        assert!((dist_to_segment(Vec2::new(5.0, 3.0), Vec2::ZERO, Vec2::new(10.0, 0.0)) - 3.0).abs() < 1e-5);
        assert!((dist_to_segment(Vec2::new(-4.0, 0.0), Vec2::ZERO, Vec2::new(10.0, 0.0)) - 4.0).abs() < 1e-5);
        assert_eq!(snap(1.37, 0.25), 1.25);
        assert_eq!(snap(1.37, 0.0), 1.37);
    }

    #[test]
    fn a_drag_moves_turns_and_scales_the_whole_selection() {
        let items = [prop("a", [0., 0., 0.], 0.0, 1.0), prop("b", [2., 0., 0.], 10.0, 1.2)];
        let piv = pivot(&items).unwrap();
        assert_eq!(piv, [1.0, 0.0, 0.0]);
        let moved = drag_commands(&items, piv, [0.5, 0.0, 1.0], 0.0, 1.0, None, (0.8, 1.25));
        assert!(matches!(&moved[1], EditCommand::Move { id, position } if id == "b" && *position == [2.5, 0.0, 1.0]));
        // A quarter turn about the pivot: b (east of it) goes north of it, and turns with it.
        let turned = drag_commands(&items, piv, [0.0; 3], 90.0, 1.0, None, (0.8, 1.25));
        let b_pos = turned.iter().find_map(|c| match c {
            EditCommand::Move { id, position } if id == "b" => Some(*position),
            _ => None,
        });
        let b = b_pos.unwrap();
        assert!((b[0] - 1.0).abs() < 1e-9 && (b[1] - 1.0).abs() < 1e-9, "{b:?}");
        assert!(turned.iter().any(
            |c| matches!(c, EditCommand::Rotate { id, yaw_deg, .. } if id == "b" && (*yaw_deg - 100.0).abs() < 1e-9)
        ));
        // Scale clamps to the allowed range.
        let scaled = drag_commands(&items, piv, [0.0; 3], 0.0, 2.0, None, (0.8, 1.25));
        assert!(scaled.iter().all(|c| matches!(c, EditCommand::Scale { scale, .. } if *scale == 1.25)));
        // Locked items stay put.
        let mut locked = prop("c", [0.; 3], 0.0, 1.0);
        if let EditableItem::Prop(p) = &mut locked {
            p.locked = true;
        }
        assert!(drag_commands(&[locked], piv, [1.0, 0.0, 0.0], 0.0, 1.0, None, (0.8, 1.25)).is_empty());
    }

    #[test]
    fn a_pasted_copy_gets_its_own_id_and_place() {
        let mut item = prop("a", [1., 2., 0.], 30.0, 1.1);
        if let EditableItem::Prop(p) = &mut item {
            p.locked = true;
        }
        let c = moved_copy(&item, "user_paste_1_0", [10., 20., 1.]);
        let EditableItem::Prop(p) = c else { panic!() };
        assert_eq!(
            (p.id.as_str(), p.position, p.yaw_deg, p.scale, p.locked),
            ("user_paste_1_0", [10., 20., 1.], 30.0, 1.1, false)
        );
    }

    #[test]
    fn a_hedge_resizes_one_axis_and_never_below_ten_cm() {
        let hedge = EditableItem::Foliage(FoliageVolume {
            id: "h".into(),
            kind: FoliageKind::Hedge,
            position: [0.; 3],
            yaw_deg: 0.,
            dimensions_m: [6., 1.2, 3.],
            density: 1.,
            tint: "sage_hedge".into(),
            mode: "all".into(),
            locked: false,
        });
        let c = drag_commands(std::slice::from_ref(&hedge), [0.; 3], [0.; 3], 0.0, 1.0, Some((2, 0.5)), (0.8, 1.25));
        assert!(matches!(&c[0], EditCommand::Resize { dimensions_m, .. } if *dimensions_m == [6., 1.2, 3.5]));
        let c = drag_commands(&[hedge], [0.; 3], [0.; 3], 0.0, 1.0, Some((1, -5.0)), (0.8, 1.25));
        assert!(matches!(&c[0], EditCommand::Resize { dimensions_m, .. } if dimensions_m[1] == 0.1));
    }
}
