//! Every client draws the range's targets: each [`DrillTarget`] posed from its motion at the tick this client sees
//! other players at (so what is drawn is what a shot claims against), and the grenade yard's dummies' readouts.
//!
//! - A bot is its hitboxes, drawn as hard-light blocks: what you see is what you hit. Its body glows a warm orange
//!   against the polar night, its head brighter (the precise target); a halo ring over the head in the armor tier's
//!   colour when it wears one. A dummy is bone-grey.
//! - An orb is a teal sphere.
//! - A peeker's cover is a teal glass panel, fixed where the bot hides.
//! - A downed or escaped target shrinks away over `run.down_s`.
//! - A dummy's readout floats over it on screen (within `yard.readout_m`): its armor, what it has left, the last hits
//!   (`-40 SH  -21 HP  FRAG`) and its state (IN SMOKE, IN GAS, BURNING, STUNNED, DOWN).

use super::{RangeData, view_tick};
use crate::AppState;
use crate::config::Data;
use crate::net::Session;
use crate::render::ViewCamera;
use crate::ui_kit::{self as kit, Face, UiFonts};
use bevy::light::NotShadowCaster;
use bevy::prelude::*;
use lightyear::prelude::*;
use vetf_net::*;
use vetf_sim::Zone;
use vetf_sim::drill::{Readout, Shape, Target, TargetState};
use vetf_sim::hitbox::{Pose, zone_boxes};
use vetf_sim::movement::Stance;

pub(super) fn plugin(app: &mut App) {
    app.init_resource::<LookAssets>().add_systems(
        Update,
        (spawn_looks, pose_looks, spawn_readouts, place_readouts).chain().run_if(in_state(AppState::InGame)),
    );
}

/// The targets' meshes and materials, made once.
#[derive(Resource, Default)]
struct LookAssets {
    made: bool,
    /// The standard body's zone boxes at the origin facing -Z: zone, mesh, place.
    boxes: Vec<(Zone, Handle<Mesh>, Transform)>,
    body: Handle<StandardMaterial>,
    head: Handle<StandardMaterial>,
    dummy: Handle<StandardMaterial>,
    dummy_head: Handle<StandardMaterial>,
    orb_mesh: Handle<Mesh>,
    orb: Handle<StandardMaterial>,
    cube: Handle<Mesh>,
    cover: Handle<StandardMaterial>,
    ring: Handle<Mesh>,
    rings: Vec<Handle<StandardMaterial>>,
}

impl LookAssets {
    fn make(&mut self, data: &vetf_sim::GameData, meshes: &mut Assets<Mesh>, mats: &mut Assets<StandardMaterial>) {
        if self.made {
            return;
        }
        self.made = true;
        let glow = |base: Color, e: (f32, f32, f32)| StandardMaterial {
            base_color: base,
            emissive: LinearRgba::rgb(e.0, e.1, e.2),
            perceptual_roughness: 0.55,
            ..default()
        };
        self.body = mats.add(glow(Color::srgb(0.95, 0.45, 0.25), (1.1, 0.4, 0.16)));
        self.head = mats.add(glow(Color::srgb(1.0, 0.82, 0.35), (1.8, 1.15, 0.3)));
        self.dummy = mats.add(glow(Color::srgb(0.74, 0.72, 0.68), (0.12, 0.12, 0.11)));
        self.dummy_head = mats.add(glow(Color::srgb(0.86, 0.84, 0.8), (0.3, 0.28, 0.22)));
        self.orb = mats.add(glow(Color::srgb(0.3, 1.0, 0.95), (0.25, 2.2, 2.0)));
        self.cover = mats.add(StandardMaterial {
            base_color: Color::srgba(0.25, 0.95, 0.9, 0.22),
            emissive: LinearRgba::rgb(0.04, 0.32, 0.3),
            alpha_mode: AlphaMode::Blend,
            unlit: true,
            double_sided: true,
            cull_mode: None,
            ..default()
        });
        self.rings = kit::TIERS
            .iter()
            .map(|c| {
                let l = c.to_linear();
                mats.add(glow(*c, (l.red * 2.0, l.green * 2.0, l.blue * 2.0)))
            })
            .collect();
        self.boxes = zone_boxes(data, &Pose::new(Vec3::ZERO, 0.0, Stance::Stand))
            .map(|b| {
                (
                    b.zone,
                    meshes.add(Cuboid::new(b.half.x * 2.0, b.half.y * 2.0, b.half.z * 2.0)),
                    Transform::from_translation(b.center),
                )
            })
            .collect();
        self.orb_mesh = meshes.add(Sphere::new(1.0).mesh().ico(3).expect("an ico sphere"));
        self.cube = meshes.add(Cuboid::new(1.0, 1.0, 1.0));
        self.ring = meshes.add(Torus::new(0.13, 0.17));
    }
}

/// A target's drawn root (posed each frame), and its cover panel if it has one.
#[derive(Component)]
struct TargetLook {
    of: Entity,
    cover: Option<Entity>,
}

/// The rotation whose x is `across` (level), y up.
fn across_rotation(across: Vec3) -> Quat {
    let x = across.with_y(0.0).normalize_or(Vec3::X);
    Quat::from_mat3(&Mat3::from_cols(x, Vec3::Y, x.cross(Vec3::Y)))
}

/// Where a peeker's cover panel stands (centre, rotation, size): on the cover's side of its edge, a little toward the
/// shooter, as tall as the cover.
pub fn cover_place(t: &Target) -> Option<(Vec3, Quat, Vec3)> {
    let side = t.cover_side()?;
    let (w, h) = t.cover;
    let toward = vetf_sim::input::view_dir(t.yaw, 0.0);
    let centre = t.base - t.across * side * (w * 0.5) + toward * 0.35 + Vec3::Y * (h * 0.5);
    Some((centre, across_rotation(t.across), Vec3::new(w, h, 0.06)))
}

#[allow(clippy::too_many_arguments)]
fn spawn_looks(
    data: Res<Data>,
    added: Query<(Entity, &DrillTarget), Added<DrillTarget>>,
    looks: Query<(Entity, &TargetLook)>,
    live: Query<(), With<DrillTarget>>,
    mut assets: ResMut<LookAssets>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut mats: ResMut<Assets<StandardMaterial>>,
    mut commands: Commands,
) {
    // Gone targets: their look goes too.
    for (e, look) in &looks {
        if !live.contains(look.of) {
            if let Some(c) = look.cover {
                commands.entity(c).try_despawn();
            }
            commands.entity(e).despawn();
        }
    }
    if added.is_empty() {
        return;
    }
    assets.make(&data, &mut meshes, &mut mats);
    for (e, t) in &added {
        let t = &t.0;
        let cover = cover_place(t).map(|(at, rot, size)| {
            commands
                .spawn((
                    Name::new("Range cover"),
                    Mesh3d(assets.cube.clone()),
                    MeshMaterial3d(assets.cover.clone()),
                    Transform { translation: at, rotation: rot, scale: size },
                    NotShadowCaster,
                    DespawnOnExit(AppState::InGame),
                ))
                .id()
        });
        let root = commands
            .spawn((
                Name::new(format!("Range target look {:x}", t.id)),
                TargetLook { of: e, cover },
                Transform::from_translation(t.base),
                Visibility::Inherited,
                DespawnOnExit(AppState::InGame),
            ))
            .id();
        match t.shape {
            Shape::Orb { radius } => {
                commands.spawn((
                    Mesh3d(assets.orb_mesh.clone()),
                    MeshMaterial3d(assets.orb.clone()),
                    Transform::from_scale(Vec3::splat(radius)),
                    NotShadowCaster,
                    ChildOf(root),
                ));
            }
            Shape::Body => {
                let dummy = t.readout.is_some();
                for (zone, mesh, place) in &assets.boxes {
                    let mat = match (zone, dummy) {
                        (Zone::Head, false) => assets.head.clone(),
                        (Zone::Head, true) => assets.dummy_head.clone(),
                        (_, false) => assets.body.clone(),
                        (_, true) => assets.dummy.clone(),
                    };
                    commands.spawn((Mesh3d(mesh.clone()), MeshMaterial3d(mat), *place, ChildOf(root)));
                }
                if let Some(ring) = assets.rings.get(t.armor as usize).filter(|_| t.armor > 0) {
                    let top = assets.boxes.iter().map(|(_, _, p)| p.translation.y).fold(0.0, f32::max) + 0.28;
                    commands.spawn((
                        Mesh3d(assets.ring.clone()),
                        MeshMaterial3d(ring.clone()),
                        Transform::from_xyz(0.0, top, 0.0),
                        NotShadowCaster,
                        ChildOf(root),
                    ));
                }
            }
        }
    }
}

/// A target's place and size this frame: posed at `tick`, and shrinking away once down or gone (`down_s`).
pub fn look_transform(t: &Target, tick: f32, tick_hz: u32, down_s: f32) -> Transform {
    let pose = t.pose_at(tick, tick_hz);
    let gone = match t.state {
        TargetState::Up => None,
        TargetState::Down { tick, .. } | TargetState::Escaped { tick } => Some(tick),
    };
    let fade = gone.map_or(1.0, |g| (1.0 - (tick - g as f32) / (tick_hz as f32 * down_s.max(1e-3))).clamp(0.0, 1.0));
    let rotation = match t.shape {
        Shape::Body => Quat::from_rotation_y(pose.yaw),
        Shape::Orb { .. } => Quat::IDENTITY,
    };
    Transform { translation: pose.pos, rotation, scale: Vec3::splat(fade.max(0.001)) }
}

#[allow(clippy::too_many_arguments)]
fn pose_looks(
    data: Res<Data>,
    rdata: Res<RangeData>,
    session: Res<Session>,
    timeline: Res<LocalTimeline>,
    interp: Option<Res<InterpolationTimeline>>,
    targets: Query<&DrillTarget>,
    mut looks: Query<(&TargetLook, &mut Transform)>,
) {
    if looks.is_empty() {
        return;
    }
    let tick = view_tick(&session, &timeline, interp.as_deref());
    let (hz, down_s) = (super::tick_hz(&data), rdata.modes.run.down_s);
    for (look, mut tf) in &mut looks {
        let Ok(t) = targets.get(look.of) else { continue };
        let want = look_transform(&t.0, tick, hz, down_s);
        if *tf != want {
            *tf = want;
        }
    }
}

// ---------------------------------------------------------------------------------------------- dummy readouts

/// A dummy's readout on screen.
#[derive(Component)]
struct ReadoutUi {
    of: Entity,
}

#[derive(Component)]
struct ReadoutText;

/// A dummy's readout, line by line: its armor and what it has left, the last hits, its state.
pub fn readout_lines(t: &Target) -> Vec<String> {
    let Some(r) = &t.readout else { return Vec::new() };
    let armor = if t.armor == 0 { "NO HALO".to_string() } else { format!("T{} HALO", t.armor) };
    let mut out = vec![format!("{armor} · SH {:.0} · HP {:.0}", r.shield, r.hp)];
    for l in &r.lines {
        let mut parts = Vec::new();
        if l.shield > 0.0 {
            parts.push(format!("-{:.0} SH", l.shield));
        }
        if l.hp > 0.0 {
            parts.push(format!("-{:.0} HP", l.hp));
        }
        if parts.is_empty() {
            parts.push("NO DAMAGE".into());
        }
        out.push(format!("{}  {} {}", parts.join(" "), l.source.label(), l.zone.label()));
    }
    let mut state = Vec::new();
    if matches!(t.state, TargetState::Down { .. }) {
        state.push("DOWN");
    }
    for (bit, word) in [
        (Readout::IN_SMOKE, "IN SMOKE"),
        (Readout::IN_GAS, "IN GAS"),
        (Readout::BURNING, "BURNING"),
        (Readout::STUNNED, "STUNNED"),
    ] {
        if r.flags & bit != 0 {
            state.push(word);
        }
    }
    if !state.is_empty() {
        out.push(state.join(" · "));
    }
    out
}

fn spawn_readouts(
    fonts: Res<UiFonts>,
    changed: Query<(Entity, &DrillTarget), Changed<DrillTarget>>,
    uis: Query<(Entity, &ReadoutUi)>,
    mut texts: Query<(&ChildOf, &mut Text), With<ReadoutText>>,
    live: Query<(), With<DrillTarget>>,
    mut commands: Commands,
) {
    for (e, ui) in &uis {
        if !live.contains(ui.of) {
            commands.entity(e).despawn();
        }
    }
    for (e, t) in &changed {
        if t.0.readout.is_none() {
            continue;
        }
        let text = readout_lines(&t.0).join("\n");
        match uis.iter().find(|(_, u)| u.of == e) {
            Some((root, _)) => {
                for (parent, mut tx) in &mut texts {
                    if parent.parent() == root && tx.0 != text {
                        tx.0 = text.clone();
                    }
                }
            }
            None => {
                commands.spawn((
                    ReadoutUi { of: e },
                    kit::panel_bg(
                        Node {
                            position_type: PositionType::Absolute,
                            padding: UiRect::axes(px(8), px(5)),
                            ..default()
                        },
                        kit::PANEL.with_alpha(0.5),
                    ),
                    Visibility::Hidden,
                    GlobalZIndex(-6),
                    Pickable::IGNORE,
                    DespawnOnExit(AppState::InGame),
                    children![(ReadoutText, fonts.text(text, Face::Display, 600, 14.0, kit::TEAL_INK, 0.06))],
                ));
            }
        }
    }
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn place_readouts(
    rdata: Res<RangeData>,
    screens: Res<crate::screens::Screens>,
    ui_scale: Res<UiScale>,
    camera: Query<(&Camera, &GlobalTransform), With<ViewCamera>>,
    targets: Query<&DrillTarget>,
    mut uis: Query<(&ReadoutUi, &mut Node, &mut Visibility, &ComputedNode)>,
) {
    let Some((cam, cam_tf)) = camera.iter().next() else { return };
    let (max, up) = (rdata.modes.yard.readout_m, rdata.modes.yard.readout_up_m);
    for (ui, mut node, mut vis, computed) in &mut uis {
        let at = targets.get(ui.of).ok().and_then(|t| {
            let head = t.0.base + Vec3::Y * up;
            (screens.is_empty() && head.distance(cam_tf.translation()) <= max).then_some(head)
        });
        let Some(p) = at.and_then(|head| cam.world_to_viewport(cam_tf, head).ok()) else {
            vis.set_if_neq(Visibility::Hidden);
            continue;
        };
        let s = ui_scale.0.max(1e-3);
        let size = computed.size() * computed.inverse_scale_factor();
        node.left = px(p.x / s - size.x * 0.5);
        node.top = px(p.y / s - size.y);
        vis.set_if_neq(Visibility::Inherited);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use vetf_sim::drill::Motion;
    use vetf_sim::drill::target::{ReadoutLine, Source};

    fn dummy() -> Target {
        Target {
            id: vetf_sim::drill::target_id(19, 1),
            station: 19,
            owner: None,
            shape: Shape::Body,
            base: Vec3::new(64.0, 0.0, -38.0),
            yaw: 0.0,
            across: Vec3::X,
            motion: Motion::Static,
            spawn_tick: 10,
            state: TargetState::Up,
            armor: 2,
            cover: (0.0, 0.0),
            readout: Some(Readout::default()),
        }
    }

    #[test]
    fn a_dummy_reads_what_hurt_it_and_where_it_stands() {
        let mut t = dummy();
        let r = t.readout.as_mut().unwrap();
        (r.shield, r.hp) = (54.4, 301.0);
        r.lines = vec![
            ReadoutLine { source: Source::Blast, zone: Zone::Torso, shield: 40.0, hp: 21.0 },
            ReadoutLine { source: Source::Emp, zone: Zone::Torso, shield: 0.0, hp: 0.0 },
        ];
        r.flags = Readout::IN_SMOKE | Readout::BURNING;
        let lines = readout_lines(&t);
        assert_eq!(lines[0], "T2 HALO · SH 54 · HP 301");
        assert_eq!(lines[1], format!("-40 SH -21 HP  FRAG {}", Zone::Torso.label()));
        assert!(lines[2].starts_with("NO DAMAGE  EMP"));
        assert_eq!(lines[3], "IN SMOKE · BURNING");
        t.state = TargetState::Down { tick: 20, head: false };
        assert!(readout_lines(&t).last().unwrap().starts_with("DOWN"));
    }

    #[test]
    fn targets_shrink_away_once_down() {
        let mut t = dummy();
        let up = look_transform(&t, 100.0, 60, 0.45);
        assert_eq!((up.translation, up.scale), (t.base, Vec3::ONE));
        t.state = TargetState::Down { tick: 100, head: true };
        let half = look_transform(&t, 100.0 + 60.0 * 0.225, 60, 0.45);
        assert!((half.scale.x - 0.5).abs() < 1e-3);
        assert!(look_transform(&t, 200.0, 60, 0.45).scale.x < 0.01);
    }

    #[test]
    fn a_peekers_cover_stands_on_its_side_of_the_edge() {
        let mut t = dummy();
        t.motion =
            Motion::Peek { out: 0.9, hide: 0.5, speed: 4.5, hold: (1.0, 1.0), wait: (1.0, 1.0), side: 1.0, seed: 1 };
        t.cover = (1.3, 2.0);
        let (centre, rot, size) = cover_place(&t).unwrap();
        assert!(centre.x < t.base.x, "the bot peeks out to the right: its cover is left of the edge");
        assert!((centre.y - 1.0).abs() < 1e-4 && size == Vec3::new(1.3, 2.0, 0.06));
        assert!((rot * Vec3::X).abs_diff_eq(Vec3::X, 1e-5));
        assert!(t.covered(Vec3::new(centre.x, 1.0, t.base.z)), "the panel's spot hides the bot");
        t.cover = (0.0, 0.0);
        assert!(cover_place(&t).is_none());
    }
}
