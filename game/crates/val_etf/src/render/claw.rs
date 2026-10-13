//! SCRAP CLAW's claw as others and its owner see it (DIRECTION_LOG 30; the swipe itself is `vetf_sim::claw`). The
//! robot's left arm is a crane arm ending in a grabber (`assets/characters/robots/frame_sc2.py`): its two jaws ride
//! two bones of the left hand, and each jaw has a hinge socket on its bone (`<P>_SOCKET_JawA` / `JawB`) whose X
//! axis is the hinge. [`ClawRig`] turns the jaws open and shut about those hinges; [`claw_motion`] says where the
//! arm is through a swipe (at rest, drawn back during the hydraulic wind-up, sweeping across, then back to rest) and
//! how far the jaws are open. Third person ([`super::rain`]) and first person ([`super::fp_arms`]) map its keys to
//! places of their own: from the left shoulder in the player's axes, and in view axes. Numbers: `player_anim.ron`
//! `claw`; the swipe's timing is the frame's (`frames.ron` `Claw`).
//!
//! SCRAP CLAW is melee only (DIRECTION_LOG 34): no gun shows, its right arm is free (the clip's own swing in third
//! person, low on the right of the view in first person), and its energy shows here too: the guard raises the claw in
//! front, the jaws shut ([`ClawAnim::guard`], blended by [`vetf_sim::claw::ClawState::guard_up`]), and the speed burst
//! leans the body forward ([`ClawAnim::burst_lean_deg`]).

use bevy::ecs::query::QueryFilter;
use bevy::prelude::*;
use serde::Deserialize;
use vetf_sim::ZoneTable;
use vetf_sim::claw::{ClawState, SwipeSpec};

/// The jaws' hinge sockets (suffixes: `SC2_SOCKET_JawA`).
pub const SOCKET_JAWS: [&str; 2] = ["_SOCKET_JawA", "_SOCKET_JawB"];

/// `player_anim.ron` `claw`.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct ClawAnim {
    /// How far the jaws stand open (degrees per jaw): at rest, drawn back for a swipe, and clamped as it lands.
    pub rest_deg: f32,
    pub open_deg: f32,
    pub shut_deg: f32,
    /// The share of the sweep spent swinging from the drawn-back place to the sweep's start (the rest sweeps across).
    pub lead: f32,
    /// After a swipe, the arm goes back to rest over this (s).
    pub recover_s: f32,
    /// Third person, from the left shoulder (the player's axes: +X right, +Y up, -Z ahead): hanging at rest, drawn
    /// back, and the sweep's start and end.
    pub hang: (f32, f32, f32),
    pub windup: (f32, f32, f32),
    pub sweep_from: (f32, f32, f32),
    pub sweep_to: (f32, f32, f32),
    /// The elbow bends toward itself plus this (the player's axes).
    pub pole: (f32, f32, f32),
    /// First person, in view axes (+X right, +Y up, -Z ahead): the same four places.
    pub fp_rest: (f32, f32, f32),
    pub fp_windup: (f32, f32, f32),
    pub fp_sweep_from: (f32, f32, f32),
    pub fp_sweep_to: (f32, f32, f32),
    /// The guard (DIRECTION_LOG 34): the claw raised in front, its jaws shut at `guard_deg`. Third person: the wrist
    /// from the left shoulder, the claw pointing along `guard_dir`, the elbow toward itself plus `guard_pole` (the
    /// player's axes); first person: the same in view axes.
    pub guard: (f32, f32, f32),
    pub guard_dir: (f32, f32, f32),
    pub guard_pole: (f32, f32, f32),
    pub guard_deg: f32,
    pub fp_guard: (f32, f32, f32),
    pub fp_guard_dir: (f32, f32, f32),
    /// The speed burst leans the body forward this much (degrees, over the spine), coming in over `burst_lean_s`.
    pub burst_lean_deg: f32,
    pub burst_lean_s: f32,
    /// A melee-only frame's free right hand in first person (view axes), low on the right; it bobs `fp_free_bob_m`
    /// up and down with the stride when moving.
    pub fp_free_r: (f32, f32, f32),
    pub fp_free_bob_m: f32,
    /// Third person: the free right hand hangs at `free_r` from the right shoulder (the player's axes) and swings
    /// opposite the right foot, `free_swing` of the feet's fore-and-aft spread, rising `free_lift` per metre it swings
    /// forward; the elbow bends toward itself plus `free_pole`.
    pub free_r: (f32, f32, f32),
    pub free_swing: f32,
    pub free_lift: f32,
    pub free_pole: (f32, f32, f32),
}

/// One of the claw arm's places.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ClawKey {
    Rest,
    Windup,
    SweepFrom,
    SweepTo,
}

impl ClawAnim {
    /// A key's place in third person (from the left shoulder, the player's axes).
    pub fn third_person(&self, key: ClawKey) -> Vec3 {
        v3(match key {
            ClawKey::Rest => self.hang,
            ClawKey::Windup => self.windup,
            ClawKey::SweepFrom => self.sweep_from,
            ClawKey::SweepTo => self.sweep_to,
        })
    }

    /// A key's place in first person (view axes).
    pub fn first_person(&self, key: ClawKey) -> Vec3 {
        v3(match key {
            ClawKey::Rest => self.fp_rest,
            ClawKey::Windup => self.fp_windup,
            ClawKey::SweepFrom => self.fp_sweep_from,
            ClawKey::SweepTo => self.fp_sweep_to,
        })
    }

    /// The guard's place and the claw's direction there, in third person (`fp`: first person).
    pub fn guard_place(&self, fp: bool) -> (Vec3, Vec3) {
        if fp { (v3(self.fp_guard), v3(self.fp_guard_dir)) } else { (v3(self.guard), v3(self.guard_dir)) }
    }

    /// Every angle within (-30, 80) degrees, the jaws open wider drawn back than at rest, the sweep's lead a share,
    /// and the recovery some time; the guard's directions not zero, the lean within 0-30 degrees.
    pub fn validate(&self) -> Result<(), String> {
        let ok = |d: f32| d.is_finite() && (-30.0..80.0).contains(&d);
        let dir = |d: (f32, f32, f32)| v3(d).length() > 0.1;
        if !dir(self.guard_dir) || !dir(self.fp_guard_dir) || !(0.0..=30.0).contains(&self.burst_lean_deg) {
            return Err("claw: guard directions not zero, burst_lean_deg within 0-30".into());
        }
        if !ok(self.guard_deg) || self.burst_lean_s <= 0.0 || !self.fp_free_bob_m.is_finite() {
            return Err("claw: guard_deg within -30..80, burst_lean_s above 0".into());
        }
        if !(ok(self.rest_deg) && ok(self.open_deg) && ok(self.shut_deg)) || self.open_deg <= self.rest_deg {
            return Err("claw: jaw angles within -30..80 degrees, open wider than at rest".into());
        }
        if !(self.lead > 0.0 && self.lead < 1.0 && self.recover_s > 0.0) {
            return Err("claw: lead within (0, 1), recover_s above 0".into());
        }
        Ok(())
    }
}

/// Where the claw arm is between two of its places (`u` of the way, eased) and how far the jaws are open.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ClawMotion {
    pub from: ClawKey,
    pub to: ClawKey,
    pub u: f32,
    pub jaw_deg: f32,
}

impl ClawMotion {
    /// The place, given each key's.
    pub fn place(&self, key: impl Fn(ClawKey) -> Vec3) -> Vec3 {
        key(self.from).lerp(key(self.to), self.u)
    }
}

/// The guard's blend (0: the claw where its swipe or rest puts it, 1: up as a shield), eased.
pub fn guard_blend(state: &ClawState, frame: &vetf_sim::frame::FrameSpec, tick_hz: u32) -> f32 {
    frame.claw_abilities().map_or(0.0, |a| ease(state.guard_up(&a.guard, tick_hz)))
}

/// The free right hand's place from the right shoulder (third person, the player's axes, -Z ahead) for a stride:
/// `stride` is the right foot's z less the left's (negative with the right foot ahead), and the hand swings the other
/// way, rising a little as it comes forward.
pub fn free_arm(anim: &ClawAnim, stride: f32) -> Vec3 {
    let swing = -anim.free_swing * stride;
    let fwd = (-swing).max(0.0);
    v3(anim.free_r) + Vec3::new(0.0, anim.free_lift * fwd, swing)
}

/// How far the speed burst leans the body (radians): `burst_lean_deg`, coming in over `burst_lean_s`.
pub fn burst_lean(anim: &ClawAnim, state: &ClawState, tick_hz: u32) -> f32 {
    match state.burst {
        Some(t) => {
            let k = (t as f32 + 1.0) / (anim.burst_lean_s * tick_hz.max(1) as f32).max(1.0);
            anim.burst_lean_deg.to_radians() * ease(k)
        }
        None => 0.0,
    }
}

pub fn ease(x: f32) -> f32 {
    let x = x.clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}

/// The claw at `since` seconds into a swipe (None between swipes), `after` seconds since the last one ended (None:
/// none yet, or long ago): at rest with the jaws a little open; during the wind-up drawn back while the jaws open;
/// then swung to the sweep's start (`lead` of the sweep) and across to its end, the jaws clamping shut when it lands
/// (`hit_s`); then back to rest over `recover_s`.
pub fn claw_motion(anim: &ClawAnim, swipe: &SwipeSpec, since: Option<f32>, after: Option<f32>) -> ClawMotion {
    let at = |from, to, u: f32, jaw_deg| ClawMotion { from, to, u: ease(u), jaw_deg };
    let Some(s) = since else {
        return match after.filter(|a| *a < anim.recover_s) {
            Some(a) => {
                let u = a / anim.recover_s;
                at(ClawKey::SweepTo, ClawKey::Rest, u, anim.shut_deg + (anim.rest_deg - anim.shut_deg) * ease(u))
            }
            None => at(ClawKey::Rest, ClawKey::Rest, 0.0, anim.rest_deg),
        };
    };
    let jaw = if s >= swipe.hit_s { anim.shut_deg } else { anim.open_deg };
    if s < swipe.windup_s {
        let u = s / swipe.windup_s.max(1e-4);
        return at(ClawKey::Rest, ClawKey::Windup, u, anim.rest_deg + (anim.open_deg - anim.rest_deg) * ease(u));
    }
    let k = (s - swipe.windup_s) / swipe.swipe_s.max(1e-4);
    if k < anim.lead {
        at(ClawKey::Windup, ClawKey::SweepFrom, k / anim.lead, jaw)
    } else {
        at(ClawKey::SweepFrom, ClawKey::SweepTo, (k - anim.lead) / (1.0 - anim.lead), jaw)
    }
}

/// A swipe's timing for a claw whose frame has none (a body with a claw worn by another frame): it only rests.
pub const RESTING: SwipeSpec = SwipeSpec {
    windup_s: 0.1,
    swipe_s: 0.3,
    hit_s: 0.2,
    cooldown_s: 1.0,
    reach_m: 2.0,
    arc_deg: 0.0,
    damage: ZoneTable { head: 0.0, torso: 0.0, arms: 0.0, legs: 0.0 },
};

/// The claw's clock from its replicated state: seconds into the swipe in progress, and seconds since the last one
/// ended while its cooldown runs (what [`claw_motion`] takes).
pub fn claw_clock(state: &ClawState, swipe: &SwipeSpec, tick_hz: u32) -> (Option<f32>, Option<f32>) {
    let hz = tick_hz.max(1) as f32;
    let since = state.since_s(tick_hz);
    let full = (swipe.cooldown_s * hz).round();
    let after = (since.is_none() && state.count > 0 && state.cooldown > 0)
        .then(|| (full - state.cooldown as f32).max(0.0) / hz);
    (since, after)
}

fn v3(t: (f32, f32, f32)) -> Vec3 {
    Vec3::new(t.0, t.1, t.2)
}

// ---------------------------------------------------------------------------------------------- the jaws

/// One jaw: its bone, the bone's rest turn and its hinge (in the bone's frame).
#[derive(Debug, Clone, Copy, PartialEq)]
struct Jaw {
    bone: Entity,
    rest: Quat,
    hinge: Vec3,
}

/// A body's (or first-person arms') claw jaws.
#[derive(Debug, Clone, PartialEq)]
pub struct ClawRig {
    jaws: Vec<Jaw>,
}

impl ClawRig {
    /// From a rig's nodes (`get` by key, [`super::rain::rig_key`]): each jaw socket's parent bone, the bone's rest
    /// turn, and the socket's X axis in the bone's frame. None when the body has no claw.
    pub fn new(
        get: impl Fn(&str) -> Option<Entity>,
        parent: impl Fn(Entity) -> Option<Entity>,
        local: impl Fn(Entity) -> Option<Transform>,
    ) -> Option<ClawRig> {
        let jaws: Vec<Jaw> = SOCKET_JAWS
            .iter()
            .filter_map(|k| {
                let socket = get(k)?;
                let bone = parent(socket)?;
                Some(Jaw { bone, rest: local(bone)?.rotation, hinge: (local(socket)?.rotation * Vec3::X).normalize() })
            })
            .collect();
        (!jaws.is_empty()).then_some(ClawRig { jaws })
    }

    /// The jaws open `deg` each (negative: pressed shut), over whatever the clip did to their bones.
    pub fn pose<F: QueryFilter>(&self, transforms: &mut Query<&mut Transform, F>, deg: f32) {
        for j in &self.jaws {
            if let Ok(mut t) = transforms.get_mut(j.bone) {
                t.rotation = j.rest * Quat::from_axis_angle(j.hinge, deg.to_radians());
            }
        }
    }
}

/// The rotation that turns a hand reaching along `was` (with turn `turn`) to reach along `want` instead: the clip's
/// roll kept, the claw lined up with the arm.
pub fn reach_turn(turn: Quat, was: Vec3, want: Vec3) -> Quat {
    match (was.try_normalize(), want.try_normalize()) {
        (Some(a), Some(b)) => Quat::from_rotation_arc(a, b) * turn,
        _ => turn,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::render::rain::PlayerAnimData;

    fn anim() -> &'static ClawAnim {
        &PlayerAnimData::embedded().claw
    }

    fn swipe() -> SwipeSpec {
        SwipeSpec {
            windup_s: 0.12,
            swipe_s: 0.28,
            hit_s: 0.26,
            cooldown_s: 0.8,
            reach_m: 2.0,
            arc_deg: 70.0,
            damage: vetf_sim::ZoneTable { head: 1.0, torso: 1.0, arms: 1.0, legs: 1.0 },
        }
    }

    /// The claw's data is sane.
    #[test]
    fn the_claw_data_is_sane() {
        anim().validate().unwrap();
        assert!(anim().shut_deg < anim().rest_deg, "it clamps tighter than it rests");
        assert!(anim().hang.1 < -0.4, "at rest it hangs low");
        // The guard is up in front of the chest, the claw pointing up; the free right hand rests low on the right.
        let (at, dir) = anim().guard_place(false);
        assert!(at.z < -0.25 && at.y > -0.3 && dir.y > 0.5, "{at} {dir}");
        let (fp_at, fp_dir) = anim().guard_place(true);
        assert!(fp_at.z < -0.2 && fp_dir.y > 0.5);
        assert!(anim().fp_free_r.0 > 0.1 && anim().fp_free_r.1 < -0.2);
        assert!(anim().guard_deg <= anim().shut_deg + 1.0, "jaws shut as a shield");
    }

    /// The free right hand swings opposite the right foot: back with the right foot ahead, ahead (and a little higher)
    /// with the left foot ahead, hanging at rest with the feet together.
    #[test]
    fn the_free_arm_swings_opposite_the_right_foot() {
        let a = anim();
        let rest = free_arm(a, 0.0);
        assert!(rest.y < -0.4, "it hangs: {rest}");
        let right_ahead = free_arm(a, -0.5);
        let left_ahead = free_arm(a, 0.5);
        assert!(right_ahead.z > rest.z + 0.1, "the right foot ahead: the hand back");
        assert!(left_ahead.z < rest.z - 0.1 && left_ahead.y > rest.y, "the left foot ahead: the hand ahead, higher");
    }

    /// The guard blends in as it rises and out as it rests; the burst leans in over `burst_lean_s` and drops at once.
    #[test]
    fn the_guard_and_the_lean_blend() {
        let game = vetf_sim::GameData::embedded();
        let f = game.frame("scrap_claw");
        let a = f.claw_abilities().unwrap();
        let hz = game.net.tick_hz;
        let rest = ClawState::default();
        assert_eq!(guard_blend(&rest, f, hz), 0.0);
        let up = ClawState { guard: Some(60), ..Default::default() };
        assert_eq!(guard_blend(&up, f, hz), 1.0);
        let rising = ClawState { guard: Some(1), ..Default::default() };
        let b = guard_blend(&rising, f, hz);
        assert!(b > 0.0 && b < 1.0);
        let resting = ClawState {
            guard_rest: vetf_sim::weapon::secs_to_ticks(a.guard.cooldown_s * 0.5, hz),
            ..Default::default()
        };
        let b = guard_blend(&resting, f, hz);
        assert!(b > 0.0 && b < 1.0, "half way back down");
        assert_eq!(guard_blend(&up, game.frame("standard"), hz), 0.0, "no claw, no guard");
        assert_eq!(burst_lean(anim(), &rest, hz), 0.0);
        let leaned = burst_lean(anim(), &ClawState { burst: Some(120), ..Default::default() }, hz);
        assert!((leaned - anim().burst_lean_deg.to_radians()).abs() < 1e-5);
    }

    /// At rest the claw hangs with its jaws a little open; the wind-up draws it back and opens them; the sweep goes
    /// from its start to its end, the jaws clamping shut when it lands; then it settles back to rest.
    #[test]
    fn a_swipe_draws_back_sweeps_and_settles() {
        let (a, s) = (anim(), swipe());
        let m = |since, after| claw_motion(a, &s, since, after);
        let rest = m(None, None);
        assert_eq!((rest.from, rest.to, rest.jaw_deg), (ClawKey::Rest, ClawKey::Rest, a.rest_deg));
        let start = m(Some(0.0), None);
        assert_eq!((start.from, start.to, start.u), (ClawKey::Rest, ClawKey::Windup, 0.0));
        let drawn = m(Some(s.windup_s - 1e-3), None);
        assert!(drawn.u > 0.99 && (drawn.jaw_deg - a.open_deg).abs() < 0.1, "{drawn:?}");
        let lead = m(Some(s.windup_s + s.swipe_s * a.lead * 0.5), None);
        assert_eq!((lead.from, lead.to), (ClawKey::Windup, ClawKey::SweepFrom));
        let before = m(Some(s.hit_s - 1e-3), None);
        let landed = m(Some(s.hit_s), None);
        assert_eq!((landed.from, landed.to), (ClawKey::SweepFrom, ClawKey::SweepTo));
        assert_eq!((before.jaw_deg, landed.jaw_deg), (a.open_deg, a.shut_deg), "open until it lands, then shut");
        let end = m(Some(s.windup_s + s.swipe_s - 1e-4), None);
        assert!(end.u > 0.99, "the sweep reaches its end: {end:?}");
        let back = m(None, Some(a.recover_s * 0.5));
        assert_eq!((back.from, back.to), (ClawKey::SweepTo, ClawKey::Rest));
        assert!(back.jaw_deg > a.shut_deg && back.jaw_deg < a.rest_deg);
        assert_eq!(m(None, Some(a.recover_s)), rest, "settled");
        // the place follows the keys
        let key = |k| a.third_person(k);
        assert!(m(Some(0.0), None).place(key).abs_diff_eq(key(ClawKey::Rest), 1e-6));
        assert!(end.place(key).distance(key(ClawKey::SweepTo)) < 1e-3);
    }

    /// The sweep crosses in front of the body from the claw's side (left) to the right, ahead of the shoulder, in
    /// both views; drawn back is behind where it hangs.
    #[test]
    fn the_sweep_crosses_the_front() {
        let a = anim();
        for key in [|k| anim().third_person(k), |k| anim().first_person(k)] as [fn(ClawKey) -> Vec3; 2] {
            let (from, to) = (key(ClawKey::SweepFrom), key(ClawKey::SweepTo));
            assert!(from.x < to.x && to.x > 0.0 && from.x < 0.0, "left to right: {from} -> {to}");
            assert!(to.z < 0.0, "ahead: {to}");
            assert!(key(ClawKey::Windup).z > key(ClawKey::Rest).z, "drawn back");
        }
        assert!(a.third_person(ClawKey::SweepTo).length() < 0.95, "within the crane arm's reach");
    }

    /// A jaw turns about its hinge from its rest turn, whatever the clip did.
    #[test]
    fn the_jaws_turn_about_their_hinges() {
        use bevy::ecs::system::RunSystemOnce;
        let mut world = World::new();
        let hand = world.spawn(Transform::default()).id();
        let rest = Quat::from_rotation_z(0.3);
        let bone = world.spawn((Transform::from_rotation(rest), ChildOf(hand))).id();
        let hinge = Quat::from_rotation_z(std::f32::consts::FRAC_PI_2); // its X axis is the bone's +Y
        let socket = world.spawn((Transform::from_rotation(hinge), ChildOf(bone))).id();
        let names = [("_SOCKET_JawA", socket)];
        let rig = ClawRig::new(
            |k| names.iter().find(|(n, _)| *n == k).map(|(_, e)| *e),
            |e| world.get::<ChildOf>(e).map(ChildOf::parent),
            |e| world.get::<Transform>(e).copied(),
        )
        .expect("one jaw");
        world.get_mut::<Transform>(bone).unwrap().rotation = Quat::from_rotation_x(1.0); // the clip's
        world.run_system_once(move |mut q: Query<&mut Transform>| rig.pose(&mut q, 30.0)).unwrap();
        let got = world.get::<Transform>(bone).unwrap().rotation;
        let want = rest * Quat::from_axis_angle(Vec3::Y, 30f32.to_radians());
        assert!(got.abs_diff_eq(want, 1e-5), "{got} vs {want}");
        assert!(ClawRig::new(|_| None, |_| None, |_| None).is_none(), "no sockets: no claw");
    }

    /// The clock runs through a swipe, then counts the time since it ended while the cooldown runs.
    #[test]
    fn the_claw_clock_follows_the_swipe() {
        let s = swipe();
        let hz = 60;
        let mut st = ClawState::default();
        assert_eq!(claw_clock(&st, &s, hz), (None, None), "never swiped");
        st.step(&s, true, true, hz);
        assert_eq!(claw_clock(&st, &s, hz), (Some(0.0), None));
        for _ in 0..s.total_ticks(hz) {
            st.step(&s, false, true, hz);
        }
        let (since, after) = claw_clock(&st, &s, hz);
        assert_eq!(since, None);
        assert!(after.is_some_and(|a| a < 0.05), "just ended: {after:?}");
        for _ in 0..10 {
            st.step(&s, false, true, hz);
        }
        assert!(claw_clock(&st, &s, hz).1.is_some_and(|a| (a - 10.0 / 60.0).abs() < 0.03));
    }

    /// Lining the claw up with the arm turns the hand's reach onto the new direction and keeps its turn otherwise.
    #[test]
    fn the_claw_lines_up_with_the_arm() {
        let turn = Quat::from_rotation_y(0.4);
        let r = reach_turn(turn, Vec3::X, Vec3::NEG_Y);
        assert!((r * (turn.inverse() * Vec3::X)).abs_diff_eq(Vec3::NEG_Y, 1e-5));
        assert_eq!(reach_turn(turn, Vec3::ZERO, Vec3::X), turn);
    }
}
