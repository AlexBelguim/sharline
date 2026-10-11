//! Secondary motion for Rain: her ponytail, the strand of hair by her face and her scarf's tail swing on damped
//! springs. Each bone's tip is a point mass in the world pulled toward where the animation puts it, so it lags when
//! her root accelerates or turns and settles back; it keeps its bone's length, stays within `max_deg` of the
//! animated direction and never goes below her feet (`floor_m`), so a body lying dead keeps its ponytail on the
//! floor, not in it. Client-side and visual only, stepped at a fixed rate (`substep_hz`) so it behaves the same at any
//! frame rate. Numbers: `player_anim.ron` `springs`.

use super::PlayerVisual;
use super::rain::{PlayerAnimData, RainBody, turn_local};
use bevy::math::Affine3A;
use bevy::prelude::*;
use serde::Deserialize;
use vetf_net::PlayerMove;

/// `player_anim.ron` `springs`.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct SpringData {
    pub substep_hz: f32,
    /// A root that moved further than this in a frame (a respawn, a teleport) restarts the springs at rest.
    pub reset_m: f32,
    /// Tips stay this far above her feet.
    pub floor_m: f32,
    pub chains: Vec<SpringChain>,
}

/// One chain of bones (parent first), each a spring.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct SpringChain {
    pub bones: Vec<String>,
    /// Pull toward the animated tip (1/s^2) and damping (1/s).
    pub stiffness: f32,
    pub damping: f32,
    /// How much of gravity pulls the tip (0..1): a little sag.
    pub gravity: f32,
    pub max_deg: f32,
}

/// One tip's state in the world.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Tip {
    pub pos: Vec3,
    pub vel: Vec3,
}

/// Steps one tip `dt` toward its animated place `target`: a damped spring plus gravity, kept `len` from the bone's
/// `head`, within `max` radians of the animated direction and above `floor` (world height).
#[allow(clippy::too_many_arguments)]
pub fn step_tip(
    tip: Tip,
    head: Vec3,
    target: Vec3,
    c: &SpringChain,
    max: f32,
    floor: f32,
    dt: f32,
    substeps: u32,
) -> Tip {
    let len = (target - head).length().max(1e-4);
    let want = (target - head) / len;
    let h = dt / substeps.max(1) as f32;
    let Tip { mut pos, mut vel } = tip;
    for _ in 0..substeps.max(1) {
        let acc = (target - pos) * c.stiffness - vel * c.damping + Vec3::NEG_Y * (9.81 * c.gravity);
        vel += acc * h;
        pos += vel * h;
        // the bone's length: on the sphere around its head, moving along it
        let dir = (pos - head).normalize_or(want);
        pos = head + dir * len;
        vel -= dir * vel.dot(dir);
    }
    // within the cone around the animated direction
    let dir = (pos - head).normalize_or(want);
    let angle = dir.angle_between(want);
    if angle > max {
        let axis = want.cross(dir).normalize_or(want.any_orthonormal_vector());
        pos = head + Quat::from_axis_angle(axis, max) * want * len;
    }
    // above the floor: lifted onto it, as far as the bone's length allows
    if pos.y < floor {
        let dy = floor - head.y;
        let flat = Vec3::new(pos.x - head.x, 0.0, pos.z - head.z).normalize_or(Vec3::new(want.x, 0.0, want.z));
        let dy = dy.clamp(-len, len);
        pos = head + flat * (len * len - dy * dy).max(0.0).sqrt() + Vec3::Y * dy;
        vel.y = vel.y.max(0.0);
    }
    Tip { pos, vel }
}

/// The springs of one body: the chains' bones, the nodes above each chain, each bone's tip in its own frame, and
/// the tips' state.
#[derive(Component, Debug, Clone)]
pub struct Springs {
    chains: Vec<ChainState>,
    root: Option<Vec3>,
}

#[derive(Debug, Clone)]
struct ChainState {
    spec: usize,
    /// From her scene root down to the first bone's parent.
    above: Vec<Entity>,
    bones: Vec<Entity>,
    /// Each bone's tip in its own frame: the next bone's place, and the last bone repeats its parent's.
    tips_local: Vec<Vec3>,
    tips: Vec<Option<Tip>>,
}

impl Springs {
    /// The chains of `data` found under her scene root `body` (`find` gives a node by name; `transforms` their places).
    pub fn new(
        data: &SpringData,
        body: Entity,
        find: impl Fn(&str) -> Option<Entity>,
        parents: &Query<&ChildOf>,
        transforms: &Query<&Transform>,
    ) -> Springs {
        let mut chains = Vec::new();
        for (spec, c) in data.chains.iter().enumerate() {
            let Some(bones) = c.bones.iter().map(|b| find(b)).collect::<Option<Vec<_>>>() else { continue };
            if bones.len() < 2 {
                continue;
            }
            let mut above: Vec<Entity> = parents.iter_ancestors(bones[0]).take_while(|a| *a != body).collect();
            above.push(body);
            above.reverse();
            let mut tips_local: Vec<Vec3> =
                bones[1..].iter().map(|b| transforms.get(*b).map_or(Vec3::Y * 0.1, |t| t.translation)).collect();
            tips_local.push(*tips_local.last().unwrap());
            let n = bones.len();
            chains.push(ChainState { spec, above, bones, tips_local, tips: vec![None; n] });
        }
        Springs { chains, root: None }
    }
}

/// After the animation and her aim turns: each chain's bones turned toward their springs' tips.
pub fn swing_rain(
    time: Res<Time>,
    data: Res<PlayerAnimData>,
    players: Query<(&Transform, &PlayerMove), (With<PlayerVisual>, Without<RainBody>)>,
    mut bodies: Query<(&ChildOf, &mut Springs)>,
    mut transforms: Query<&mut Transform, Without<PlayerVisual>>,
) {
    let s = &data.springs;
    let dt = time.delta_secs().min(0.1);
    let substeps = ((dt * s.substep_hz).ceil() as u32).clamp(1, 16);
    for (child_of, mut springs) in &mut bodies {
        let Ok((player, mv)) = players.get(child_of.parent()) else { continue };
        let world = player.compute_affine();
        let world_rot = player.rotation;
        let reset = springs.root.is_none_or(|r| r.distance(player.translation) > s.reset_m);
        springs.root = Some(player.translation);
        let floor = mv.0.pos.y + s.floor_m;
        for chain in &mut springs.chains {
            let c = &s.chains[chain.spec];
            let max = c.max_deg.to_radians();
            let mut parent = chain
                .above
                .iter()
                .filter_map(|e| transforms.get(*e).ok())
                .fold(Affine3A::IDENTITY, |acc, t| acc * t.compute_affine());
            for (k, bone) in chain.bones.iter().enumerate() {
                let Ok(mut t) = transforms.get_mut(*bone) else { break };
                let model = parent * t.compute_affine();
                let head = world.transform_point3(model.translation.into());
                let target = world.transform_point3(model.transform_point3(chain.tips_local[k]));
                let tip = match chain.tips[k] {
                    Some(tip) if !reset => step_tip(tip, head, target, c, max, floor, dt, substeps),
                    _ => Tip { pos: target, vel: Vec3::ZERO },
                };
                chain.tips[k] = Some(tip);
                let from = world_rot.inverse() * (target - head);
                let to = world_rot.inverse() * (tip.pos - head);
                let turn = Quat::from_rotation_arc(from.normalize_or_zero(), to.normalize_or_zero());
                let parent_rot = parent.to_scale_rotation_translation().1;
                t.rotation = turn_local(parent_rot, t.rotation, turn);
                parent *= t.compute_affine();
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn chain() -> SpringChain {
        PlayerAnimData::embedded().springs.chains[0].clone()
    }

    /// At rest on its target a tip stays there (with no gravity); pulled aside it swings back and settles.
    #[test]
    fn a_tip_settles_on_its_target() {
        let c = SpringChain { gravity: 0.0, ..chain() };
        let (head, target) = (Vec3::ZERO, Vec3::new(0.0, 0.0, 0.15));
        let still = step_tip(Tip { pos: target, vel: Vec3::ZERO }, head, target, &c, 1.0, -10.0, 1.0 / 60.0, 2);
        assert!(still.pos.abs_diff_eq(target, 1e-6));
        let mut tip = Tip { pos: Vec3::new(0.1, 0.0, 0.11), vel: Vec3::ZERO };
        let mut moved = false;
        for _ in 0..240 {
            let next = step_tip(tip, head, target, &c, 1.5, -10.0, 1.0 / 60.0, 2);
            moved |= next.pos.distance(tip.pos) > 1e-3;
            tip = next;
            assert!(((tip.pos - head).length() - 0.15).abs() < 1e-4, "keeps the bone's length");
        }
        assert!(moved && tip.pos.distance(target) < 0.005, "settled: {}", tip.pos);
    }

    /// A tip never leaves its cone around the animated direction, and never goes below the floor: a ponytail on a
    /// body lying on the ground lies along it.
    #[test]
    fn tips_stay_in_their_cone_and_above_the_floor() {
        let c = chain();
        let max = c.max_deg.to_radians();
        let (head, target) = (Vec3::new(0.0, 0.05, 0.0), Vec3::new(0.0, 0.05, 0.2));
        let flung = Tip { pos: head + Vec3::new(0.2, 0.0, 0.0), vel: Vec3::new(30.0, 0.0, 0.0) };
        let t = step_tip(flung, head, target, &c, max, -10.0, 1.0 / 60.0, 2);
        assert!((t.pos - head).angle_between(target - head) <= max + 1e-3);
        // lying: the animated ponytail points into the ground (target below the floor)
        let down = Vec3::new(0.0, -0.15, 0.1);
        let mut tip = Tip { pos: down, vel: Vec3::ZERO };
        for _ in 0..120 {
            tip = step_tip(tip, head, down, &c, max, 0.03, 1.0 / 60.0, 2);
            assert!(tip.pos.y >= 0.03 - 1e-4, "above the floor: {}", tip.pos);
        }
    }

    #[test]
    fn the_springs_data_names_her_bones() {
        let s = &PlayerAnimData::embedded().springs;
        assert!(s.substep_hz >= 60.0 && s.reset_m > 0.5 && s.floor_m >= 0.0);
        for c in &s.chains {
            assert!(c.bones.len() >= 2 && c.stiffness > 0.0 && c.damping > 0.0 && c.max_deg > 0.0, "{c:?}");
            assert!(c.bones.iter().all(|b| b.starts_with("hair_") || b.starts_with("scarf_")), "{:?}", c.bones);
        }
    }
}
