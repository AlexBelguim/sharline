//! A machine's own movement on top of its gait (`MotionSpec` in `machines.ron`, drawn only, never sent): what its
//! body, head and pod do with its mind and its act at a moment. A pure function of the moment, so two clients that
//! see the same machine see the same tell, and so it can be tested without a world.

use bevy::prelude::*;
use std::f32::consts::{PI, TAU};
use vetf_sim::machines::MotionSpec;
use vetf_sim::machines::brain::{Act, Mind};

/// The moment a machine is drawn at.
#[derive(Clone, Copy, Debug)]
pub struct Moment {
    /// Seconds this machine has been drawn.
    pub clock: f32,
    /// How much of its walking speed it moves at (0 standing .. 1 and over).
    pub pace: f32,
    /// The gait's cycle (0..1).
    pub stride: f32,
    /// Its turn, radians a second (positive: to its left).
    pub yaw_rate: f32,
    pub mind: Mind,
    pub act: Act,
    /// Seconds since its act began (as this client saw it).
    pub act_s: f32,
    /// 1 as a part breaks, falling to 0.
    pub flinch: f32,
    /// 1 as the pod fires a round, falling to 0.
    pub kick: f32,
    /// How far it has rolled onto its back (0..1).
    pub flip: f32,
    /// -1 or 1, its own for each machine (the side it cocks its head to, the beat of its twitch).
    pub side: f32,
}

impl Default for Moment {
    fn default() -> Self {
        Self {
            clock: 0.0,
            pace: 0.0,
            stride: 0.0,
            yaw_rate: 0.0,
            mind: Mind::Idle,
            act: Act::None,
            act_s: 0.0,
            flinch: 0.0,
            kick: 0.0,
            flip: 0.0,
            side: 1.0,
        }
    }
}

/// What a machine's pieces do at a moment, on top of the gait.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Motion {
    /// The body rides this much higher (m).
    pub lift: f32,
    /// Nose up (radians).
    pub pitch: f32,
    /// A roll about its length (radians; positive leans to its left).
    pub roll: f32,
    /// The body's shift in its own frame (m): a tremble.
    pub shift: Vec3,
    /// The head: nose up, and cocked to a side (radians).
    pub head_pitch: f32,
    pub head_roll: f32,
    /// The pod, kicked back along the body (m).
    pub pod_back: f32,
}

fn smooth(x: f32) -> f32 {
    let x = x.clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}

/// A machine's movement at a moment.
pub fn motion(m: &MotionSpec, at: &Moment) -> Motion {
    let mut out = Motion::default();
    // a part breaking jolts it, alive or as it dies
    let jolt = at.flinch.clamp(0.0, 1.0);
    out.pitch -= m.flinch_rad * jolt * jolt;
    out.lift -= m.flinch_m * (jolt * PI).sin();
    // rolled onto its back: half a turn about its length
    out.roll += PI * smooth(at.flip) * at.side.signum();
    if at.mind == Mind::Destroyed {
        return out;
    }
    let t = at.clock;
    let still = 1.0 - at.pace.clamp(0.0, 1.0);
    let quiet = matches!(at.act, Act::None | Act::Recover) && at.mind != Mind::Stunned;
    if quiet {
        // it breathes and shifts its weight standing, and a SKITTER twitches
        out.lift += m.breathe_m * (TAU * m.breathe_hz * t).sin() * still;
        out.roll += m.sway_rad * (TAU * m.sway_hz * t + at.side).sin() * still;
        if m.twitch_every_s > 0.0 {
            let beat = (t / m.twitch_every_s + at.side * 0.31).rem_euclid(1.0) * m.twitch_every_s;
            if beat < 0.09 {
                out.lift += m.twitch_m * (beat / 0.09 * PI).sin() * still;
            }
        }
    }
    // it leans into a turn as it moves, and its head nods with its steps
    let lean = (at.yaw_rate * m.turn_lean_s).clamp(-m.turn_lean_rad, m.turn_lean_rad);
    out.roll += lean * (1.0 - still);
    out.head_pitch += m.nod_rad * (TAU * 2.0 * at.stride).sin() * (1.0 - still);
    // what its mind shows
    match at.mind {
        Mind::Suspicious => out.head_roll += m.tilt_rad * at.side.signum(),
        Mind::Searching => {
            out.head_pitch -= m.sniff_rad * (0.8 + 0.2 * (TAU * m.sniff_hz * t).sin());
        }
        Mind::Stunned => {
            out.head_pitch -= m.droop_rad;
            out.shift.x += m.shake_m * (TAU * m.shake_hz * t).sin();
        }
        _ => {}
    }
    // what its act shows
    let tremble = |gain: f32| {
        let a = TAU * m.shake_hz * t;
        Vec3::new(a.sin(), (a * 1.31).sin() * 0.5, (a * 0.77).cos() * 0.4) * m.shake_m * gain
    };
    match at.act {
        Act::BurstWindup => out.shift += tremble(0.6),
        Act::MeleeWindup => {
            // coiled: the chest down, the hips up, the head low, shaking harder as the wind-up runs
            let k = smooth(at.act_s * 4.0);
            out.pitch -= m.coil_rad * k;
            out.head_pitch -= m.droop_rad * 0.5 * k;
            out.shift += tremble(0.5 + (at.act_s * 2.0).min(1.0));
        }
        Act::Melee if m.lunge_s > 0.0 => {
            // the launch: the nose up, settling as it flies
            let k = 1.0 - smooth(at.act_s / m.lunge_s);
            out.pitch += m.lunge_rad * k;
            out.head_pitch += m.lunge_rad * 0.5 * k;
        }
        Act::Overload => out.shift += tremble(2.0),
        _ => {}
    }
    out.pod_back = m.pod_kick_m * at.kick.clamp(0.0, 1.0);
    out
}

impl Motion {
    /// The body's transform with this movement on it (`body` is the gait's: `model::body_transform`).
    pub fn on_body(&self, body: Transform) -> Transform {
        let rotation = body.rotation * Quat::from_rotation_x(self.pitch) * Quat::from_rotation_z(self.roll);
        Transform { translation: body.translation + Vec3::Y * self.lift + body.rotation * self.shift, rotation, ..body }
    }

    /// The head's turn on its neck, on top of its look.
    pub fn head(&self) -> Quat {
        Quat::from_rotation_x(self.head_pitch) * Quat::from_rotation_z(self.head_roll)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use vetf_sim::machines::{Kind, MachinesFile};

    fn spec(kind: Kind) -> MotionSpec {
        MachinesFile::embedded().kind(kind).anim.motion
    }

    #[test]
    fn both_machines_have_their_movement_in_the_data() {
        for kind in [Kind::Hound, Kind::Skitter] {
            let m = spec(kind);
            assert!(m.breathe_m > 0.0 && m.breathe_hz > 0.0, "{kind:?} breathes");
            assert!(m.shake_m > 0.0 && m.lunge_rad > 0.0 && m.flip_s > 0.0, "{kind:?} shows its attacks");
        }
        assert!(spec(Kind::Hound).pod_kick_m > 0.0 && spec(Kind::Hound).tilt_rad > 0.0);
        assert!(spec(Kind::Skitter).twitch_m > 0.0);
    }

    #[test]
    fn a_standing_machine_breathes_and_a_wreck_lies_still() {
        let m = spec(Kind::Hound);
        let lifts: Vec<f32> =
            (0..40).map(|i| motion(&m, &Moment { clock: i as f32 * 0.1, ..default() }).lift).collect();
        let (lo, hi) = lifts.iter().fold((f32::MAX, f32::MIN), |(l, h), &x| (l.min(x), h.max(x)));
        assert!(hi - lo > m.breathe_m, "it rises and falls ({lo}..{hi})");
        assert!(hi <= m.breathe_m + 1e-5 && lo >= -m.breathe_m - 1e-5);
        for i in 0..40 {
            let at = Moment { clock: i as f32 * 0.1, mind: Mind::Destroyed, act: Act::Overload, ..default() };
            assert_eq!(motion(&m, &at), Motion::default(), "a wreck does not move");
        }
        // running, it does not breathe: the gait's bob is its movement
        let run = motion(&m, &Moment { clock: 0.6, pace: 1.0, ..default() });
        assert_eq!(run.lift, 0.0);
    }

    #[test]
    fn its_mind_shows_on_its_head() {
        let m = spec(Kind::Hound);
        let idle = motion(&m, &Moment::default());
        assert_eq!((idle.head_pitch, idle.head_roll), (0.0, 0.0));
        let left = motion(&m, &Moment { mind: Mind::Suspicious, side: 1.0, ..default() });
        let right = motion(&m, &Moment { mind: Mind::Suspicious, side: -1.0, ..default() });
        assert!(left.head_roll > 0.2 && right.head_roll < -0.2, "it cocks its head, to its own side");
        let sniff = motion(&m, &Moment { mind: Mind::Searching, ..default() });
        assert!(sniff.head_pitch < -0.2, "the nose goes down to search");
        let stun = motion(&m, &Moment { mind: Mind::Stunned, clock: 0.31, ..default() });
        assert!(stun.head_pitch < -0.3 && stun.shift.x != 0.0, "stunned, the head hangs and it shakes");
    }

    #[test]
    fn an_attack_is_told_before_it_lands() {
        for kind in [Kind::Hound, Kind::Skitter] {
            let m = spec(kind);
            let engaged = Moment { mind: Mind::Engaged, clock: 1.23, ..default() };
            let coil = motion(&m, &Moment { act: Act::MeleeWindup, act_s: 0.4, ..engaged });
            assert!(coil.pitch < -0.1, "{kind:?} coils, chest down");
            assert!(coil.shift.length() > 0.0, "{kind:?} trembles");
            let launch = motion(&m, &Moment { act: Act::Melee, act_s: 0.0, ..engaged });
            assert!(launch.pitch > 0.25, "{kind:?} throws its nose up into the lunge");
            let flying = motion(&m, &Moment { act: Act::Melee, act_s: m.lunge_s * 2.0, ..engaged });
            assert!(flying.pitch.abs() < 1e-4, "and has settled by the end of it");
        }
        let m = spec(Kind::Hound);
        let aim = motion(&m, &Moment { mind: Mind::Engaged, act: Act::BurstWindup, clock: 0.52, ..default() });
        assert!(aim.shift.length() > 0.0 && aim.pitch == 0.0, "the pod's wind-up is a tremble, no crouch");
        let shot = motion(&m, &Moment { mind: Mind::Engaged, act: Act::Burst, kick: 1.0, ..default() });
        assert!((shot.pod_back - m.pod_kick_m).abs() < 1e-6, "a round kicks the pod back");
    }

    #[test]
    fn nothing_moves_a_machine_out_of_its_place() {
        // whatever the moment, the body stays within a hand of where the gait put it and no angle runs away
        for kind in [Kind::Hound, Kind::Skitter] {
            let m = spec(kind);
            let acts =
                [Act::None, Act::BurstWindup, Act::Burst, Act::MeleeWindup, Act::Melee, Act::Recover, Act::Overload];
            let minds = [Mind::Idle, Mind::Suspicious, Mind::Engaged, Mind::Searching, Mind::Stunned];
            for (i, act) in acts.into_iter().enumerate() {
                for (j, mind) in minds.into_iter().enumerate() {
                    for k in 0..30 {
                        let at = Moment {
                            clock: k as f32 * 0.173 + i as f32,
                            pace: (k % 3) as f32 * 0.6,
                            stride: k as f32 * 0.07 % 1.0,
                            yaw_rate: (k as f32 - 15.0) * 0.8,
                            mind,
                            act,
                            act_s: k as f32 * 0.05,
                            flinch: (k % 5) as f32 * 0.25,
                            kick: (k % 4) as f32 * 0.33,
                            flip: 0.0,
                            side: if (i + j) % 2 == 0 { 1.0 } else { -1.0 },
                        };
                        let o = motion(&m, &at);
                        assert!(o.lift.abs() < 0.1 && o.shift.length() < 0.05, "{kind:?} {act:?} {mind:?}: {o:?}");
                        assert!(o.pitch.abs() < 0.8 && o.roll.abs() < 0.4, "{kind:?} {act:?} {mind:?}: {o:?}");
                        assert!(o.head_pitch.abs() < 0.9 && o.head_roll.abs() < 0.5 && o.pod_back <= m.pod_kick_m);
                    }
                }
            }
        }
    }

    #[test]
    fn a_flipped_skitter_lies_on_its_back() {
        let m = spec(Kind::Skitter);
        let o = motion(&m, &Moment { act: Act::Flipped, flip: 1.0, ..default() });
        let body = o.on_body(Transform::from_xyz(1.0, 0.2, 3.0));
        assert!((body.rotation * Vec3::Y).y < -0.99, "its back is down");
        assert!(body.translation.distance(Vec3::new(1.0, 0.2, 3.0)) < 0.05);
    }
}
