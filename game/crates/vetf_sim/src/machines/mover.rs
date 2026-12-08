//! The kinematic mover (AI_TECH 5, "machines on the host"): a machine follows what its brain wants ([`Motion`]) at its
//! speeds and turn rate, keeps its collision box out of the level, steps up what it can, slides along walls, feels
//! round obstacles with a few probes ahead (there is no navigation grid on the code-first maps yet: AI_TECH 3), and
//! falls when nothing holds it. No physics: a SKITTER's leap is a scripted arc.

use super::KindSpec;
use super::brain::Machine;
use crate::movement::collision::CollisionWorld;
use glam::{Quat, Vec3};

/// A scripted jump from `from` to `to` (feet) over `time_s`, rising `apex` above the straight line at its middle.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Leap {
    pub from: Vec3,
    pub to: Vec3,
    pub time_s: f32,
    pub apex: f32,
}

impl Leap {
    /// Where the feet are `t` seconds in.
    pub fn at(&self, t: f32) -> Vec3 {
        let k = (t / self.time_s.max(1e-3)).clamp(0.0, 1.0);
        self.from.lerp(self.to, k) + Vec3::Y * self.apex * 4.0 * k * (1.0 - k)
    }
}

/// What a machine wants its body to do this tick.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Motion {
    /// Where to go (horizontal, unit; zero: stay), and how fast.
    pub dir: Vec3,
    pub speed: f32,
    /// A point to turn toward (else it turns to where it goes).
    pub face: Option<Vec3>,
    /// Put the feet here (a latched SKITTER rides its frame).
    pub pin: Option<Vec3>,
    /// A leap in progress (its time is the machine's `act_t`).
    pub leap: Option<Leap>,
    /// A lunge: full speed at once, no probing round things.
    pub lunge: bool,
    /// The tick's length.
    pub dt: f32,
}

impl Motion {
    pub fn still(_look: Vec3) -> Self {
        Self::default()
    }

    pub fn face(at: Vec3) -> Self {
        Self { face: Some(at), ..Self::default() }
    }
}

/// The heading (yaw) that faces along `d` (horizontal).
pub fn yaw_of(d: Vec3) -> f32 {
    (-d.x).atan2(-d.z)
}

/// Turn `from` toward `to` by at most `max` radians.
pub fn turn_toward(from: f32, to: f32, max: f32) -> f32 {
    use std::f32::consts::{PI, TAU};
    let d = (to - from + PI).rem_euclid(TAU) - PI;
    from + d.clamp(-max, max)
}

const GRAVITY: f32 = 20.0;
/// The box's bottom rides this far over the feet, so small bumps do not stop it (steps take the rest).
const CLEAR: f32 = 0.04;

fn centre(pos: Vec3, half: Vec3) -> Vec3 {
    pos + Vec3::Y * (half.y + CLEAR)
}

/// Whether the box at `pos` (feet) could move `by` without meeting anything that stops players.
fn clear(world: &CollisionWorld, pos: Vec3, half: Vec3, by: Vec3) -> bool {
    let c = centre(pos, half);
    let t = world.trace_box(c, c + by, half);
    !t.start_solid && t.fraction >= 0.999
}

/// One tick of movement for `m` ([`Machine::motion`]).
pub fn step(m: &mut Machine, spec: &KindSpec, world: &CollisionWorld, dt: f32) {
    let mv = &spec.moves;
    let half = Vec3::new(mv.half.0, mv.half.1, mv.half.2);
    let motion = m.motion;
    if let Some(p) = motion.pin {
        m.pose.pos = p;
        m.vel = Vec3::ZERO;
        m.airborne = false;
        if let Some(f) = motion.face {
            let d = f - p;
            if d.x.abs() + d.z.abs() > 1e-3 {
                m.pose.yaw = yaw_of(d);
            }
        }
        return;
    }
    // turning
    let face_dir = motion
        .face
        .map(|f| Vec3::new(f.x - m.pose.pos.x, 0.0, f.z - m.pose.pos.z))
        .filter(|d| d.length_squared() > 1e-4)
        .or((motion.speed > 0.1 && motion.dir.length_squared() > 1e-4).then_some(motion.dir));
    if let Some(d) = face_dir {
        let max = mv.turn_deg_s.to_radians() * dt * if motion.lunge { 0.2 } else { 1.0 };
        m.pose.yaw = turn_toward(m.pose.yaw, yaw_of(d), max);
    }
    // a leap: the scripted arc until it lands or meets something
    if let Some(l) = motion.leap {
        let next = l.at(m.act_t);
        let by = next - m.pose.pos;
        if clear(world, m.pose.pos, half, by) {
            m.vel = by / dt.max(1e-4);
            m.pose.pos = next;
            m.airborne = true;
            return;
        }
        // it hit something: drop from where it is
        m.vel = Vec3::new(0.0, m.vel.y.min(0.0), 0.0);
    }
    // the wanted velocity, round obstacles
    let mut dir = motion.dir;
    if motion.speed > 0.05 && dir.length_squared() > 1e-4 && !motion.lunge {
        let len = (motion.speed * 0.45).clamp(0.6, 2.5);
        if way_clear(world, m.pose.pos, half, dir * len, mv.step_up_m) {
            m.detour_t -= dt;
            if m.detour_t <= 0.0 {
                m.detour = 0.0;
            }
        } else {
            if m.detour == 0.0 {
                m.detour = gap_side(world, m.pose.pos, half, dir, mv.step_up_m);
            }
            m.detour_t = 1.2;
            dir = feel_ahead(world, m.pose.pos, half, dir, mv.step_up_m, len, m.detour);
        }
    }
    let want = dir * motion.speed;
    let flat = Vec3::new(m.vel.x, 0.0, m.vel.z);
    let accel = if motion.lunge { 200.0 } else { mv.accel };
    let dv = want - flat;
    let flat = flat + dv.clamp_length_max(accel * dt);
    m.vel = Vec3::new(flat.x, m.vel.y, flat.z);
    // across: slide, or step up
    let before = m.pose.pos;
    let mut by = flat * dt;
    for _ in 0..3 {
        if by.length_squared() < 1e-10 {
            break;
        }
        let c = centre(m.pose.pos, half);
        let t = world.trace_box(c, c + by, half);
        if t.start_solid {
            // wedged (a door closed on it, it spawned in a wall): out the shortest way
            if let Some(p) = world.push_out(c, half, mv.step_up_m) {
                m.pose.pos += p;
            }
            break;
        }
        if t.fraction >= 0.999 {
            m.pose.pos += by;
            break;
        }
        // a step it can climb
        let up = Vec3::Y * mv.step_up_m;
        if !m.airborne && clear(world, m.pose.pos, half, up) && clear(world, m.pose.pos + up, half, by) {
            m.pose.pos += up + by;
            break;
        }
        m.pose.pos += by * (t.fraction - 0.01).max(0.0);
        let n = Vec3::new(t.normal.x, 0.0, t.normal.z).normalize_or_zero();
        let left = by * (1.0 - t.fraction);
        by = left - n * left.dot(n);
        let v = Vec3::new(m.vel.x, 0.0, m.vel.z);
        let v = v - n * v.dot(n).min(0.0);
        m.vel = Vec3::new(v.x, m.vel.y, v.z);
    }
    // down: stand on what is under it, else fall
    let fall = (-m.vel.y).max(0.0) * dt + GRAVITY * dt * dt;
    let reach = mv.step_up_m + 0.06 + fall;
    let c = centre(m.pose.pos, half);
    let t = world.trace_box(c, c - Vec3::Y * reach, half);
    if t.hit() && !t.start_solid && t.normal.y > 0.5 {
        let ground = t.end.y - half.y - CLEAR;
        let was_air = m.airborne;
        if was_air && m.vel.y > 0.0 {
            m.pose.pos.y += m.vel.y * dt;
        } else {
            m.pose.pos.y = ground;
            m.vel.y = 0.0;
            m.airborne = false;
        }
    } else if t.start_solid {
        m.vel.y = 0.0;
    } else {
        m.vel.y -= GRAVITY * dt;
        m.pose.pos.y += m.vel.y * dt;
        m.airborne = true;
    }
    // stuck: trying to go and not getting there
    let moved = Vec3::new(m.pose.pos.x - before.x, 0.0, m.pose.pos.z - before.z).length();
    if motion.speed > 0.5 && moved < motion.speed * dt * 0.2 {
        m.stuck_t += dt;
    } else {
        m.stuck_t = (m.stuck_t - dt).max(0.0);
    }
}

/// Whether the box can go `by` from `pos`, on the level or up a step.
fn way_clear(world: &CollisionWorld, pos: Vec3, half: Vec3, by: Vec3, step_up: f32) -> bool {
    clear(world, pos, half, by) || clear(world, pos + Vec3::Y * step_up, half, by)
}

/// The first way round from `dir` that is clear for `len` metres (a step up allowed): further and further to the
/// `side` it committed to (+1: turning left, -1: right, 0: either, left first), then the other; `dir` when none is.
pub fn feel_ahead(world: &CollisionWorld, pos: Vec3, half: Vec3, dir: Vec3, step_up: f32, len: f32, side: f32) -> Vec3 {
    let s = if side < 0.0 { -1.0 } else { 1.0 };
    for deg in [0.0f32, 30.0, 60.0, 95.0, 130.0, -30.0, -60.0, -95.0] {
        let d = Quat::from_rotation_y((deg * s).to_radians()) * dir;
        if way_clear(world, pos, half, d * len, step_up) {
            return d;
        }
    }
    dir
}

/// Which way round a wall ahead is shorter: the side (+1 left, -1 right, as [`feel_ahead`]) where, stepping sideways
/// a metre at a time, the way along `dir` opens first (looking up to 10 m each side).
pub fn gap_side(world: &CollisionWorld, pos: Vec3, half: Vec3, dir: Vec3, step_up: f32) -> f32 {
    let left = Quat::from_rotation_y(std::f32::consts::FRAC_PI_2) * dir;
    let opens = |sign: f32| {
        (1..=10).find(|k| {
            let at = pos + left * sign * (*k as f32 + half.x);
            let c = centre(at, half);
            !world.trace_box(c, c, half).start_solid && way_clear(world, at, half, dir * 2.0, step_up)
        })
    };
    match (opens(1.0), opens(-1.0)) {
        (Some(a), Some(b)) => {
            if b < a {
                -1.0
            } else {
                1.0
            }
        }
        (None, Some(_)) => -1.0,
        _ => 1.0,
    }
}

/// Pushes machines that overlap apart (they never stand in one another), each by half of it.
pub fn separate(machines: &mut [&mut Machine], radius: impl Fn(&Machine) -> f32) {
    let n = machines.len();
    for i in 0..n {
        for j in (i + 1)..n {
            if !machines[i].alive()
                || !machines[j].alive()
                || machines[i].motion.pin.is_some()
                || machines[j].motion.pin.is_some()
            {
                continue;
            }
            let (a, b) = (machines[i].pose.pos, machines[j].pose.pos);
            let d = Vec3::new(b.x - a.x, 0.0, b.z - a.z);
            let min = radius(machines[i]) + radius(machines[j]);
            let len = d.length();
            if len < min && (a.y - b.y).abs() < 1.0 {
                let push = if len > 1e-4 { d / len } else { Vec3::X } * (min - len) * 0.5;
                machines[i].pose.pos -= push;
                machines[j].pose.pos += push;
            }
        }
    }
}
