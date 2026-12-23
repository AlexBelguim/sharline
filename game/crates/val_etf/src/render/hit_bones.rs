//! Hitboxes on the drawn body: each box of a frame's hitbox profile (`hitboxes.ron` `bones`) hangs on one bone of the
//! body we draw, so it moves and turns with it in every pose (running, crouched, sliding, aiming, leaning). Our own
//! shots are tested against these: what you see is what you hit.
//!
//! The host draws nobody, so it checks a claimed hit against the profile's upright boxes for the stance, widened by
//! its `reach` (`vetf_sim::hitbox::claim_boxes`). A body that is not drawn yet, or a profile without `bones`, is
//! tested against the upright boxes here too.
//!
//! A model gets its boxes from `tools/hitboxes/fit_hitboxes.py`: paste its output into the profile its frame names.

use super::PlayerVisual;
use crate::config::Data;
use bevy::ecs::system::SystemParam;
use bevy::math::Affine3A;
use bevy::prelude::*;
use std::collections::HashMap;
use vetf_net::{PlayerItems, PlayerLoadout};
use vetf_sim::data::BoneBox;
use vetf_sim::hitbox::{Pose, raycast};
use vetf_sim::{GameData, Zone};

/// A body's bones by name (the bones some profile hangs a box on), on its scene root.
#[derive(Component, Debug, Clone, Default)]
pub struct HitBones(pub HashMap<String, Entity>);

impl HitBones {
    pub fn new(game: &GameData, get: impl Fn(&str) -> Option<Entity>) -> Self {
        let names = game.hitboxes.profiles.iter().flat_map(|p| &p.bones).map(|b| &b.bone);
        Self(names.filter_map(|n| get(n).map(|e| (n.clone(), e))).collect())
    }
}

/// Where a ray enters a box carried by a bone at `bone`, if it does (metres along `dir`, which is a unit vector).
pub fn ray_on_bone(bone: &Affine3A, b: &BoneBox, origin: Vec3, dir: Vec3) -> Option<f32> {
    let into = bone.inverse();
    let o = into.transform_point3(origin) - Vec3::from(b.center);
    let d = into.transform_vector3(dir);
    let (mut near, mut far) = (0.0_f32, f32::MAX);
    for i in 0..3 {
        let half = Vec3::from(b.half)[i];
        if d[i].abs() < 1e-9 {
            if o[i].abs() > half {
                return None;
            }
            continue;
        }
        let (p, q) = ((-half - o[i]) / d[i], (half - o[i]) / d[i]);
        near = near.max(p.min(q));
        far = far.min(p.max(q));
        if near > far {
            return None;
        }
    }
    Some(near)
}

/// The bodies we draw, as shots meet them.
#[derive(SystemParam)]
pub struct DrawnBodies<'w, 's> {
    players: Query<'w, 's, &'static Children, With<PlayerVisual>>,
    bodies: Query<'w, 's, &'static HitBones>,
    at: Query<'w, 's, &'static GlobalTransform>,
}

impl DrawnBodies<'_, '_> {
    /// The boxes of hitbox profile `body` on the body drawn for `player`, each with its bone's place in the world;
    /// `None` when any is missing (not drawn yet, another skeleton, or a profile without bone boxes).
    pub fn boxes<'a>(&self, data: &'a GameData, player: Entity, body: u8) -> Option<Vec<(Affine3A, &'a BoneBox)>> {
        let spec = data.hitboxes.bones(body);
        if spec.is_empty() {
            return None;
        }
        let bones = self.players.get(player).ok()?.iter().find_map(|c| self.bodies.get(c).ok())?;
        spec.iter().map(|b| Some((self.at.get(*bones.0.get(&b.bone)?).ok()?.affine(), b))).collect()
    }

    /// The first zone a ray meets on `player`, posed as `pose` in the sim: on the drawn body where it can be.
    pub fn raycast(
        &self,
        data: &GameData,
        player: Entity,
        pose: &Pose,
        origin: Vec3,
        dir: Vec3,
        max: f32,
    ) -> Option<(Zone, f32)> {
        let Some(boxes) = self.boxes(data, player, pose.body) else {
            return raycast(data, pose, origin, dir, max);
        };
        boxes
            .iter()
            .filter_map(|(at, b)| ray_on_bone(at, b, origin, dir).map(|t| (b.zone, t)))
            .filter(|(_, t)| *t <= max)
            .min_by(|a, b| a.1.total_cmp(&b.1))
    }
}

/// Draws everyone's boxes over them (a capture job's `cast: (hitboxes: true)`).
#[derive(Resource, Debug, Clone, Copy, Default, PartialEq)]
pub struct ShowHitboxes(pub bool);

pub struct HitBonesPlugin;

impl Plugin for HitBonesPlugin {
    fn build(&self, app: &mut App) {
        app.init_gizmo_group::<HitboxLines>()
            .init_resource::<ShowHitboxes>()
            .add_systems(Startup, on_top)
            .add_systems(PostUpdate, draw.after(TransformSystems::Propagate).run_if(|s: Res<ShowHitboxes>| s.0));
    }
}

/// The boxes' lines show through the bodies.
#[derive(Default, Reflect, GizmoConfigGroup)]
pub struct HitboxLines;

fn on_top(mut store: ResMut<GizmoConfigStore>) {
    let (config, _) = store.config_mut::<HitboxLines>();
    config.depth_bias = -1.0;
    config.line.width = 2.5;
}

fn draw(
    mut lines: Gizmos<HitboxLines>,
    data: Res<Data>,
    drawn: DrawnBodies,
    players: Query<(Entity, &PlayerLoadout, Option<&PlayerItems>), With<PlayerVisual>>,
) {
    for (e, loadout, items) in &players {
        let body = items.map_or_else(|| loadout.0.body(&data), |i| loadout.0.body_now(&data, &i.0));
        for (at, b) in drawn.boxes(&data, e, body).into_iter().flatten() {
            let color = match b.zone {
                Zone::Head => Color::srgb(1.0, 0.25, 0.2),
                Zone::Torso => Color::srgb(1.0, 0.8, 0.2),
                Zone::Arms => Color::srgb(0.25, 0.8, 1.0),
                _ => Color::srgb(0.4, 1.0, 0.4),
            };
            let place = at
                * Affine3A::from_scale_rotation_translation(
                    Vec3::from(b.half) * 2.0,
                    Quat::IDENTITY,
                    Vec3::from(b.center),
                );
            lines.cube(GlobalTransform::from(place), color);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn forearm() -> BoneBox {
        BoneBox { zone: Zone::Arms, bone: "lowerarm_l".into(), center: (0.0, 0.15, 0.0), half: (0.05, 0.15, 0.05) }
    }

    /// A box goes where its bone goes: straight ahead of a raised arm, and no longer where the arm hung.
    #[test]
    fn a_box_follows_its_bone() {
        let b = forearm();
        let shoulder = Vec3::new(0.0, 1.4, 0.0);
        // The bone runs along its own +Y: hanging, then raised to point ahead (-Z).
        let hanging = Affine3A::from_rotation_translation(Quat::from_rotation_x(std::f32::consts::PI), shoulder);
        let raised = Affine3A::from_rotation_translation(Quat::from_rotation_x(-std::f32::consts::FRAC_PI_2), shoulder);
        let side = Vec3::new(-5.0, 0.0, 0.0);
        let low = |m: &Affine3A| ray_on_bone(m, &b, side + Vec3::new(0.0, 1.2, 0.0), Vec3::X);
        let ahead = |m: &Affine3A| ray_on_bone(m, &b, side + Vec3::new(0.0, 1.4, -0.2), Vec3::X);
        assert!((low(&hanging).unwrap() - 4.95).abs() < 1e-3 && ahead(&hanging).is_none());
        assert!((ahead(&raised).unwrap() - 4.95).abs() < 1e-3 && low(&raised).is_none());
    }

    /// Every frame players, bots and the harbour crew wear has a box on the bones for each zone, and every bone it names is in its model.
    #[test]
    fn every_robot_carries_its_boxes() {
        let game = GameData::embedded();
        let crew = ["docker_lasher", "docker_tallyman", "docker_winchman", "stevedore"];
        for id in ["android", "rearview", "workframe"].into_iter().chain(crew) {
            let bones = game.hitboxes.bones(game.body_of(id));
            for zone in [Zone::Head, Zone::Torso, Zone::Arms, Zone::Legs] {
                assert!(bones.iter().any(|b| b.zone == zone), "{id}: no {zone:?} box");
            }
            let path = crate::config::assets_root().join(super::super::rain::model_files(&game.frame(id).model).0);
            let Ok(raw) = std::fs::read(&path) else { continue };
            if !raw.starts_with(b"glTF") {
                continue; // a Git LFS pointer
            }
            let text = String::from_utf8_lossy(&raw[..raw.len().min(400_000)]).into_owned();
            for b in bones {
                assert!(text.contains(&format!("\"{}\"", b.bone)), "{id}: its model has no bone {}", b.bone);
            }
        }
    }
}
