//! Per-zone hitboxes posed on a player, and the host's lag-compensated check of a client's shot claim
//! (design/systems/diagrams/damage_flow.png, steps 2-3).

use crate::data::{GameData, MovementSpec};
use crate::movement::Stance;
use crate::movement::collision::CollisionWorld;
use crate::zone::Zone;
use glam::{Quat, Vec3};
use serde::{Deserialize, Serialize};
use std::collections::VecDeque;

/// Where a player's body is at one tick: enough to place the hitboxes.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Pose {
    /// Feet position.
    pub pos: Vec3,
    /// Body yaw (radians, same convention as the view yaw).
    pub yaw: f32,
    pub stance: Stance,
    /// The body's hitbox profile (their frame's, [`GameData::body_of`]; 0: the standard boxes).
    #[serde(default)]
    pub body: u8,
}

impl Pose {
    /// A standard body (hitbox profile 0) here.
    pub fn new(pos: Vec3, yaw: f32, stance: Stance) -> Self {
        Self { pos, yaw, stance, body: 0 }
    }

    /// The same pose on hitbox profile `body` (a frame's, [`GameData::body_of`]).
    pub fn with_body(self, body: u8) -> Self {
        Self { body, ..self }
    }

    fn height_scale(&self, m: &MovementSpec) -> f32 {
        let h = match self.stance {
            Stance::Stand => m.capsule.height_stand,
            Stance::Crouch => m.capsule.height_crouch,
            Stance::Slide => m.capsule.height_slide,
        };
        h / m.capsule.height_stand
    }

    fn lerp(&self, other: &Pose, t: f32) -> Pose {
        let d = (other.yaw - self.yaw + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU) - std::f32::consts::PI;
        Pose {
            pos: self.pos.lerp(other.pos, t),
            yaw: self.yaw + d * t,
            stance: if t < 0.5 { self.stance } else { other.stance },
            body: if t < 0.5 { self.body } else { other.body },
        }
    }
}

/// An oriented hitbox in world space (rotated about +Y only).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ZoneBox {
    pub zone: Zone,
    pub center: Vec3,
    pub half: Vec3,
    pub yaw: f32,
    /// A raised claw guard's box (`hitboxes.ron` `guard`): [`guard_blocks`].
    pub guard: bool,
}

impl ZoneBox {
    fn local(&self, p: Vec3) -> Vec3 {
        Quat::from_rotation_y(-self.yaw) * (p - self.center)
    }

    pub fn contains(&self, p: Vec3, inflate: f32) -> bool {
        let l = self.local(p).abs();
        let h = self.half + Vec3::splat(inflate);
        l.x <= h.x && l.y <= h.y && l.z <= h.z
    }

    /// Ray entry distance, if the ray hits the box.
    pub fn ray(&self, origin: Vec3, dir: Vec3) -> Option<f32> {
        let rot = Quat::from_rotation_y(-self.yaw);
        let o = rot * (origin - self.center);
        let d = rot * dir;
        let (mut tmin, mut tmax) = (0.0_f32, f32::MAX);
        for i in 0..3 {
            let (oi, di, hi) = (o[i], d[i], self.half[i]);
            if di.abs() < 1e-9 {
                if oi.abs() > hi {
                    return None;
                }
            } else {
                let (a, b) = ((-hi - oi) / di, (hi - oi) / di);
                tmin = tmin.max(a.min(b));
                tmax = tmax.min(a.max(b));
                if tmin > tmax {
                    return None;
                }
            }
        }
        Some(tmin)
    }
}

/// The zone hitboxes for a pose: its body's boxes (`hitboxes.ron`, the profile's scale about the feet), its stance's
/// height.
pub fn zone_boxes<'a>(data: &'a GameData, pose: &Pose) -> impl Iterator<Item = ZoneBox> + 'a {
    let (boxes, scale) = data.hitboxes.body(pose.body);
    match data.hitboxes.stance(pose.body, pose.stance) {
        Some(own) => place(own, scale, 1.0, *pose),
        None => place(boxes, scale, pose.height_scale(&data.movement), *pose),
    }
}

/// The boxes the host checks a claimed hit against: the pose's zone boxes, and the room its body's arms reach on a gun
/// (`hitboxes.ron` `reach`). The shooter tested the drawn body, bone by bone; the host only knows the stance.
pub fn claim_boxes<'a>(data: &'a GameData, pose: &Pose) -> impl Iterator<Item = ZoneBox> + 'a {
    let (_, scale) = data.hitboxes.body(pose.body);
    let reach = place(data.hitboxes.reach(pose.body), scale, pose.height_scale(&data.movement), *pose);
    zone_boxes(data, pose).chain(reach)
}

fn place(
    boxes: &[crate::data::HitboxSpec],
    (kx, ky, kz): (f32, f32, f32),
    s: f32,
    pose: Pose,
) -> impl Iterator<Item = ZoneBox> + '_ {
    let rot = Quat::from_rotation_y(pose.yaw);
    boxes.iter().map(move |b| {
        let c = Vec3::new(b.center.0 * kx, b.center.1 * ky * s, b.center.2 * kz);
        ZoneBox {
            zone: b.zone,
            center: pose.pos + rot * c,
            half: Vec3::new(b.half.0 * kx, b.half.1 * ky * s, b.half.2 * kz),
            yaw: pose.yaw,
            guard: b.guard,
        }
    })
}

/// Whether a raised claw guard on this pose (its body is the guard's profile, [`GameData::body_now`]) blocks a
/// bullet flying from `origin` along `dir`: the first box the ray meets is a guard box, and the bullet comes from the
/// front, within `front_arc_deg` of the body's facing either side (a shot from the side or behind that meets the
/// raised claw hits it as its zone). Where it is blocked.
pub fn guard_blocks(data: &GameData, pose: &Pose, origin: Vec3, dir: Vec3, front_arc_deg: f32) -> Option<Vec3> {
    let dir = dir.normalize_or_zero();
    let (b, t) =
        zone_boxes(data, pose).filter_map(|b| b.ray(origin, dir).map(|t| (b, t))).min_by(|a, b| a.1.total_cmp(&b.1))?;
    if !b.guard {
        return None;
    }
    let facing = Quat::from_rotation_y(pose.yaw) * Vec3::NEG_Z;
    let to_shooter = Vec3::new(origin.x - pose.pos.x, 0.0, origin.z - pose.pos.z).normalize_or_zero();
    if to_shooter == Vec3::ZERO || facing.angle_between(to_shooter) > front_arc_deg.to_radians() + 1e-4 {
        return None;
    }
    Some(origin + dir * t)
}

/// The zone a thing that met a body at `height` over its feet lands on (a thrown knife, which meets the body's capsule,
/// not a box): the head from the head box's bottom up, the torso down to the torso box's bottom, the legs below (the
/// arms hang beside the torso and count as it). The stance scales the boxes as [`zone_boxes`] does.
pub fn zone_at_height(data: &GameData, stance: crate::movement::Stance, height: f32) -> Zone {
    zone_at_height_on(data, 0, stance, height)
}

/// [`zone_at_height`] on hitbox profile `body` (a frame's, [`GameData::body_of`]).
pub fn zone_at_height_on(data: &GameData, body: u8, stance: crate::movement::Stance, height: f32) -> Zone {
    let pose = Pose::new(Vec3::ZERO, 0.0, stance).with_body(body);
    let bottom = |zone: Zone| {
        zone_boxes(data, &pose).filter(|b| b.zone == zone).map(|b| b.center.y - b.half.y).fold(f32::INFINITY, f32::min)
    };
    if height >= bottom(Zone::Head) {
        Zone::Head
    } else if height >= bottom(Zone::Torso) {
        Zone::Torso
    } else {
        Zone::Legs
    }
}

/// First zone a ray hits on this pose: (zone, distance).
pub fn raycast(data: &GameData, pose: &Pose, origin: Vec3, dir: Vec3, max_dist: f32) -> Option<(Zone, f32)> {
    zone_boxes(data, pose)
        .filter_map(|b| b.ray(origin, dir).map(|t| (b.zone, t)))
        .filter(|(_, t)| *t <= max_dist)
        .min_by(|a, b| a.1.total_cmp(&b.1))
}

/// The centre of a pose's hitbox for `zone` (the head: where a bot aims).
pub fn zone_center(data: &GameData, pose: &Pose, zone: Zone) -> Option<Vec3> {
    zone_boxes(data, pose).find(|b| b.zone == zone).map(|b| b.center)
}

// ---------------------------------------------------------------------------------------------- history

/// Recent poses of one player, one per tick, for rewinding.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct PoseHistory {
    entries: VecDeque<(u32, Pose)>,
}

impl PoseHistory {
    pub fn push(&mut self, tick: u32, pose: Pose, keep_ticks: u32) {
        // Re-recording a tick (should not happen on the host) replaces the newer entries.
        while self.entries.back().is_some_and(|(t, _)| *t >= tick) {
            self.entries.pop_back();
        }
        self.entries.push_back((tick, pose));
        while self.entries.front().is_some_and(|(t, _)| tick.saturating_sub(*t) > keep_ticks) {
            self.entries.pop_front();
        }
    }

    pub fn clear(&mut self) {
        self.entries.clear();
    }

    pub fn latest(&self) -> Option<(u32, Pose)> {
        self.entries.back().copied()
    }

    /// Pose at a fractional tick, interpolated between recorded ticks and clamped to the recorded span.
    pub fn sample(&self, tick: f32) -> Option<Pose> {
        let (first_t, first) = *self.entries.front()?;
        if tick <= first_t as f32 {
            return Some(first);
        }
        for w in self.entries.iter().zip(self.entries.iter().skip(1)) {
            let ((ta, a), (tb, b)) = (*w.0, *w.1);
            if tick <= tb as f32 {
                let t = (tick - ta as f32) / (tb - ta).max(1) as f32;
                return Some(a.lerp(&b, t));
            }
        }
        self.latest().map(|(_, p)| p)
    }

    /// Average horizontal+vertical speed around a tick (m/s), for the hitbox inflation.
    pub fn speed_at(&self, tick: f32, tick_hz: u32) -> f32 {
        match (self.sample(tick - 1.0), self.sample(tick + 1.0)) {
            (Some(a), Some(b)) => a.pos.distance(b.pos) * tick_hz as f32 / 2.0,
            _ => 0.0,
        }
    }
}

/// What a claim is checked against at a past tick: a player's recorded poses ([`PoseHistory`]), or anything else that
/// knows where its zone boxes were then (a range drill's target, posed from its motion: `crate::drill`).
pub trait Rewind {
    /// Its zone boxes at the (fractional) tick; `None` when it is not known then.
    fn boxes_at(&self, data: &GameData, tick: f32) -> Option<Vec<ZoneBox>>;
    /// How fast it moved around the tick (m/s), for the hitbox inflation.
    fn speed_at(&self, tick: f32, tick_hz: u32) -> f32;
}

impl Rewind for PoseHistory {
    fn boxes_at(&self, data: &GameData, tick: f32) -> Option<Vec<ZoneBox>> {
        self.sample(tick).map(|pose| claim_boxes(data, &pose).collect())
    }

    fn speed_at(&self, tick: f32, tick_hz: u32) -> f32 {
        PoseHistory::speed_at(self, tick, tick_hz)
    }
}

// ---------------------------------------------------------------------------------------------- claims

/// A shot as the host simulated it from the shooter's inputs.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct FiredShot {
    pub seq: u32,
    pub tick: u32,
    /// Shooter eye position at the shot.
    pub origin: Vec3,
    /// Aim direction from the shooter's input at that tick.
    pub aim: Vec3,
    pub spread_deg: f32,
    /// The magazine slot it came from: its ammo decides the damage.
    pub ammo_slot: u8,
    /// A shotgun's pellets and their cone (degrees), as the host fired them (round 5); 1 and 0 for a bullet.
    pub pellets: u8,
    pub cone_deg: f32,
    /// The pellets (bit `i`; bit 0 for a bullet) already claimed: each lands once, on one player.
    pub claimed: u16,
    /// The weapon slot of the gun that fired it (weapon slots round): its damage and ammo are that gun's, whatever is
    /// in hand when the claim comes in.
    pub slot: crate::weapon::WeaponSlot,
    /// What its bullets bring to a wall (DESIGN_DELTAS 69): the host re-traces a claim through the level with it.
    #[serde(default)]
    pub round: crate::penetration::Round,
}

impl FiredShot {
    /// A shot of one bullet, nothing claimed yet.
    pub fn bullet(seq: u32, tick: u32, origin: Vec3, aim: Vec3, spread_deg: f32, ammo_slot: u8) -> Self {
        Self {
            seq,
            tick,
            origin,
            aim,
            spread_deg,
            ammo_slot,
            pellets: 1,
            cone_deg: 0.0,
            claimed: 0,
            slot: crate::weapon::WeaponSlot::Primary,
            round: crate::penetration::Round::NONE,
        }
    }

    /// With the round its bullets fire (their power through walls).
    pub fn with_round(self, round: crate::penetration::Round) -> Self {
        Self { round, ..self }
    }
}

/// One pellet of a shotgun shot that hit the claim's victim (round 5): which one, the zone and where.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct PelletHit {
    pub pellet: u8,
    pub zone: Zone,
    pub point: Vec3,
}

/// What a client says one of its shots hit.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct HitClaim {
    pub origin: Vec3,
    pub dir: Vec3,
    /// The (fractional) server tick the shooter was seeing other players at.
    pub view_tick: f32,
    pub zone: Zone,
    pub point: Vec3,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Verdict {
    /// It landed: on `zone` at `range_m`, through `walls` surfaces that left `wall_mult` of its damage (DESIGN_DELTAS
    /// 69; 0 and 1 in the open), as the host's own re-trace found them.
    Hit {
        zone: Zone,
        range_m: f32,
        wall_mult: f32,
        walls: u8,
    },
    Rejected(Reject),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Reject {
    /// The claimed muzzle is far from where the host had the shooter.
    Origin,
    /// The claimed direction is outside the spread cone around the host's copy of the aim.
    Aim,
    /// The claimed point is not on the claimed ray.
    Ray,
    /// No pose history for the victim at that time.
    NoHistory,
    /// The point is not inside the (inflated) zone hitbox at the rewound time.
    Hitbox,
    /// The level stops the bullet before the point: something it cannot pass (concrete, too thick, a fourth surface).
    Blocked,
    /// Beyond the weapon's range.
    Range,
    /// The shot (or this pellet of it) was claimed already: each lands once.
    Duplicate,
    /// No such pellet in the shot.
    Pellet,
}

/// The claim's muzzle and direction against the host's copy of the shot: near where the host had the shooter, and
/// within the shot's spread (plus a tolerance for recoil and input timing) of the host's copy of the aim. The
/// direction (normalised) if they pass.
fn check_shot(data: &GameData, shot: &FiredShot, claim: &HitClaim) -> Result<Vec3, Reject> {
    let v = &data.combat.shot_validation;
    if claim.origin.distance(shot.origin) > 0.75 {
        return Err(Reject::Origin);
    }
    let dir = claim.dir.normalize_or_zero();
    let max_angle = (shot.spread_deg + v.aim_tolerance_deg).to_radians();
    if dir == Vec3::ZERO || dir.angle_between(shot.aim) > max_angle {
        return Err(Reject::Aim);
    }
    Ok(dir)
}

/// A hit at `point` on `zone`, along the ray from `origin` along `dir`: on the ray, within range, inside the victim's
/// inflated zone box at the rewound time, and reached by the bullet: the host re-traces it through the level with the
/// shot's round, the same rules as the client's (bullet penetration), and keeps what the walls on the way left of it.
#[allow(clippy::too_many_arguments)]
fn check_hit(
    data: &GameData,
    world: &CollisionWorld,
    (origin, dir, view_tick): (Vec3, Vec3, f32),
    (round, fired): (crate::penetration::Round, u32),
    zone: Zone,
    point: Vec3,
    victim: &(impl Rewind + ?Sized),
    server_tick: u32,
    max_range_m: f32,
) -> Verdict {
    let v = &data.combat.shot_validation;
    let hz = data.net.tick_hz;
    let along = (point - origin).dot(dir);
    let off_ray = (point - (origin + dir * along)).length();
    if along <= 0.0 || off_ray > 0.1 {
        return Verdict::Rejected(Reject::Ray);
    }
    if along > max_range_m {
        return Verdict::Rejected(Reject::Range);
    }
    let max_rewind = v.max_rewind_s * hz as f32;
    let view = view_tick.clamp(server_tick as f32 - max_rewind, server_tick as f32);
    let Some(boxes) = victim.boxes_at(data, view) else {
        return Verdict::Rejected(Reject::NoHistory);
    };
    let inflate = v.hitbox_inflate_m + v.hitbox_inflate_per_speed_s * victim.speed_at(view, hz);
    if !boxes.iter().any(|b| b.zone == zone && b.contains(point, inflate)) {
        return Verdict::Rejected(Reject::Hitbox);
    }
    // The level as it stood when the shot was fired: a pane it (or another shot that tick) broke still costs glass's
    // share (DESIGN_DELTAS 106).
    let flight = data.penetration.trace_as_of(world, origin, dir, along, round, fired);
    if !flight.alive_at(along - data.penetration.claim_slack_m) {
        return Verdict::Rejected(Reject::Blocked);
    }
    Verdict::Hit { zone, range_m: along, wall_mult: flight.damage, walls: flight.through.len() as u8 }
}

/// Check a claim the way the design describes: rewind the victim (at most `max_rewind_s`), test the
/// claimed point against the inflated zone box, and re-trace the bullet through the level (it may pass what its round
/// can pay for: bullet penetration). A shot already claimed is refused (each bullet lands once).
#[allow(clippy::too_many_arguments)]
pub fn validate_claim(
    data: &GameData,
    world: &CollisionWorld,
    shot: &FiredShot,
    claim: &HitClaim,
    victim: &(impl Rewind + ?Sized),
    server_tick: u32,
    max_range_m: f32,
) -> Verdict {
    if shot.claimed & 1 != 0 {
        return Verdict::Rejected(Reject::Duplicate);
    }
    let dir = match check_shot(data, shot, claim) {
        Ok(dir) => dir,
        Err(why) => return Verdict::Rejected(why),
    };
    let ray = (claim.origin, dir, claim.view_tick);
    check_hit(data, world, ray, (shot.round, shot.tick), claim.zone, claim.point, victim, server_tick, max_range_m)
}

/// Check a shotgun claim pellet by pellet (round 5): the claim's direction is the shot's own (before the pellets'
/// offsets) and is checked like a bullet's; then every pellet must fly exactly where the shot's seed puts it
/// ([`crate::weapon::pellet_dir`] from that direction: the client cannot steer a pellet), be a pellet the shot has and
/// not claimed before (in this claim or another), and hit its point like a bullet. One verdict per pellet, in order.
#[allow(clippy::too_many_arguments)]
pub fn validate_pellets(
    data: &GameData,
    world: &CollisionWorld,
    shot: &FiredShot,
    seed: u64,
    claim: &HitClaim,
    pellets: &[PelletHit],
    victim: &(impl Rewind + ?Sized),
    server_tick: u32,
    max_range_m: f32,
) -> Vec<(u8, Verdict)> {
    let base = check_shot(data, shot, claim);
    let mut seen = shot.claimed;
    pellets
        .iter()
        .map(|p| {
            let bit = 1u16.checked_shl(p.pellet as u32).unwrap_or(0);
            let verdict = match base {
                Err(why) => Verdict::Rejected(why),
                Ok(_) if p.pellet >= shot.pellets || bit == 0 => Verdict::Rejected(Reject::Pellet),
                Ok(_) if seen & bit != 0 => Verdict::Rejected(Reject::Duplicate),
                Ok(dir) => {
                    seen |= bit;
                    let pd = crate::weapon::pellet_dir(dir, shot.cone_deg, shot.pellets, seed, p.pellet);
                    check_hit(
                        data,
                        world,
                        (claim.origin, pd, claim.view_tick),
                        (shot.round, shot.tick),
                        p.zone,
                        p.point,
                        victim,
                        server_tick,
                        max_range_m,
                    )
                }
            };
            (p.pellet, verdict)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::movement::collision::{Brush, BrushKind};

    fn stand(pos: Vec3) -> Pose {
        Pose::new(pos, 0.0, Stance::Stand)
    }

    #[test]
    fn ray_hits_head_and_torso() {
        let d = GameData::embedded();
        let p = stand(Vec3::new(0.0, 0.0, -10.0));
        let eye = Vec3::new(0.0, 1.6, 0.0);
        let (zone, t) = raycast(&d, &p, eye, Vec3::NEG_Z, 100.0).unwrap();
        assert_eq!(zone, Zone::Head);
        assert!((t - (10.0 - 0.12)).abs() < 1e-3);
        let (zone, _) = raycast(&d, &p, Vec3::new(0.0, 1.1, 0.0), Vec3::NEG_Z, 100.0).unwrap();
        assert_eq!(zone, Zone::Torso);
        let (zone, _) = raycast(&d, &p, Vec3::new(0.11, 0.4, 0.0), Vec3::NEG_Z, 100.0).unwrap();
        assert_eq!(zone, Zone::Legs);
        assert!(raycast(&d, &p, Vec3::new(1.0, 1.6, 0.0), Vec3::NEG_Z, 100.0).is_none());
    }

    /// A ray through the head's centre hits the head (a bot aims there).
    #[test]
    fn the_head_centre_is_in_the_head() {
        let d = GameData::embedded();
        let p = stand(Vec3::new(3.0, 0.0, -10.0));
        let head = zone_center(&d, &p, Zone::Head).unwrap();
        let eye = Vec3::new(0.0, 1.6, 0.0);
        assert_eq!(raycast(&d, &p, eye, (head - eye).normalize(), 100.0).map(|h| h.0), Some(Zone::Head));
    }

    #[test]
    fn crouching_lowers_the_head() {
        let d = GameData::embedded();
        let mut p = stand(Vec3::new(0.0, 0.0, -10.0));
        p.stance = Stance::Crouch;
        let hit = raycast(&d, &p, Vec3::new(0.0, 1.6, 0.0), Vec3::NEG_Z, 100.0);
        assert!(hit.is_none(), "a standing-head-height ray passes over a crouched player");
    }

    #[test]
    fn rotated_boxes() {
        let d = GameData::embedded();
        let mut p = stand(Vec3::ZERO);
        p.yaw = std::f32::consts::FRAC_PI_2;
        let arm = zone_boxes(&d, &p).find(|b| b.zone == Zone::Arms).unwrap();
        // the arm offset (x = +/-0.25, hugging Rain's shoulders: DESIGN_DELTAS 51) is now along z
        assert!(arm.center.x.abs() < 1e-4 && (arm.center.z.abs() - 0.25).abs() < 1e-4);
    }

    #[test]
    fn history_interpolates_and_trims() {
        let mut h = PoseHistory::default();
        for t in 0..100 {
            h.push(t, stand(Vec3::new(t as f32, 0.0, 0.0)), 30);
        }
        assert_eq!(h.entries.len(), 31);
        assert!((h.sample(80.5).unwrap().pos.x - 80.5).abs() < 1e-4);
        assert_eq!(h.sample(10.0).unwrap().pos.x, 69.0, "clamped to oldest");
        assert!((h.speed_at(90.0, 60) - 60.0).abs() < 1e-3);
    }

    fn claim_setup() -> (GameData, CollisionWorld, PoseHistory, FiredShot) {
        let d = GameData::embedded();
        let mut h = PoseHistory::default();
        // victim strafes along +x at 6 m/s, 20 m north of the shooter, and is at x = 5 at tick 100 (the history
        // keeps `history_s` of it, in ticks of the data's rate)
        let hz = d.net.tick_hz as f32;
        let keep = (d.combat.shot_validation.history_s * hz).ceil() as u32;
        for t in 0..=100 {
            h.push(t, stand(Vec3::new(5.0 - (100 - t) as f32 * 6.0 / hz, 0.0, -20.0)), keep);
        }
        let shot = FiredShot::bullet(1, 100, Vec3::new(0.0, 1.6, 0.0), Vec3::NEG_Z, 0.5, 0);
        (d, CollisionWorld::default(), h, shot)
    }

    #[test]
    fn rewound_claim_is_accepted() {
        let (d, w, h, shot) = claim_setup();
        // 0.1 s before the shot the victim was at x = 4.4: the client saw it there and shot it.
        let target = Vec3::new(4.4, 1.15, -20.0);
        let dir = (target - shot.origin).normalize();
        let mut s = shot;
        s.aim = dir;
        let view_tick = 100.0 - 0.1 * d.net.tick_hz as f32;
        let claim = HitClaim { origin: shot.origin, dir, view_tick, zone: Zone::Torso, point: target };
        assert!(matches!(validate_claim(&d, &w, &s, &claim, &h, 100, 300.0), Verdict::Hit { zone: Zone::Torso, .. }));
    }

    #[test]
    fn rewind_is_capped() {
        let (d, w, h, shot) = claim_setup();
        // Claiming where the victim was 0.5 s ago: further back than 200 ms, so it fails.
        let target = Vec3::new(2.0, 1.15, -20.0);
        let dir = (target - shot.origin).normalize();
        let mut s = shot;
        s.aim = dir;
        let view_tick = 100.0 - 0.5 * d.net.tick_hz as f32;
        let claim = HitClaim { origin: shot.origin, dir, view_tick, zone: Zone::Torso, point: target };
        assert_eq!(validate_claim(&d, &w, &s, &claim, &h, 100, 300.0), Verdict::Rejected(Reject::Hitbox));
    }

    /// Round 5, the shotgun: the host checks every pellet. Each must fly exactly where the shot's seed puts it from the
    /// claimed direction (a client cannot steer a pellet onto the head), be one the shot has, and land once.
    #[test]
    fn pellet_claims_are_checked_pellet_by_pellet() {
        use crate::weapon::{pellet_dir, shot_seed};
        let d = GameData::embedded();
        let w = CollisionWorld::default();
        let mut h = PoseHistory::default();
        let target = stand(Vec3::new(0.0, 0.0, -5.0));
        for t in 0..=100 {
            h.push(t, target, 120);
        }
        let origin = Vec3::new(0.0, 1.6, 0.0);
        let torso = zone_center(&d, &target, Zone::Torso).unwrap();
        let aim = (torso - origin).normalize();
        let (count, cone) = (8u8, 3.4_f32);
        let shot = FiredShot { pellets: count, cone_deg: cone, ..FiredShot::bullet(7, 100, origin, aim, 0.0, 0) };
        let seed = shot_seed(42, 7);
        let base = HitClaim { origin, dir: aim, view_tick: 100.0, zone: Zone::Torso, point: torso };
        // Where the pellets really go: those that meet the body.
        let hits: Vec<PelletHit> = (0..count)
            .filter_map(|i| {
                let dir = pellet_dir(aim, cone, count, seed, i);
                raycast(&d, &target, origin, dir, 100.0).map(|(zone, t)| PelletHit {
                    pellet: i,
                    zone,
                    point: origin + dir * t,
                })
            })
            .collect();
        assert!(hits.len() >= 6, "most pellets hit a body at 5 m: {}", hits.len());
        let ok = |v: &[(u8, Verdict)]| v.iter().filter(|(_, x)| matches!(x, Verdict::Hit { .. })).count();
        let all = validate_pellets(&d, &w, &shot, seed, &base, &hits, &h, 100, 60.0);
        assert_eq!(ok(&all), hits.len(), "{all:?}");
        // Steered: every pellet claimed on the head centre. Only one that really flew there could pass.
        let head = zone_center(&d, &target, Zone::Head).unwrap();
        let steered: Vec<PelletHit> =
            (0..count).map(|i| PelletHit { pellet: i, zone: Zone::Head, point: head }).collect();
        let v = validate_pellets(&d, &w, &shot, seed, &base, &steered, &h, 100, 60.0);
        assert!(ok(&v) <= 1, "pellets cannot be steered: {v:?}");
        assert!(v.iter().any(|(_, x)| *x == Verdict::Rejected(Reject::Ray)));
        // A pellet twice in one claim, or one the shot does not have.
        let twice = [hits[0], hits[0]];
        let v = validate_pellets(&d, &w, &shot, seed, &base, &twice, &h, 100, 60.0);
        assert_eq!(v[1].1, Verdict::Rejected(Reject::Duplicate));
        let ninth = [PelletHit { pellet: 8, ..hits[0] }];
        assert_eq!(
            validate_pellets(&d, &w, &shot, seed, &base, &ninth, &h, 100, 60.0)[0].1,
            Verdict::Rejected(Reject::Pellet)
        );
        // A pellet the host already took (another claim on this shot) lands no more.
        let taken = FiredShot { claimed: 1 << hits[0].pellet, ..shot };
        let v = validate_pellets(&d, &w, &taken, seed, &base, &hits, &h, 100, 60.0);
        assert_eq!(v[0].1, Verdict::Rejected(Reject::Duplicate));
        assert_eq!(ok(&v), hits.len() - 1);
        // The wrong seed (another shot's pattern) puts the pellets elsewhere.
        let v = validate_pellets(&d, &w, &shot, shot_seed(42, 8), &base, &hits, &h, 100, 60.0);
        assert!(ok(&v) < hits.len(), "{v:?}");
        // A bullet lands once too.
        let mut s = FiredShot::bullet(1, 100, origin, aim, 0.0, 0);
        let claim = HitClaim { origin, dir: aim, view_tick: 100.0, zone: Zone::Torso, point: torso };
        assert!(matches!(validate_claim(&d, &w, &s, &claim, &h, 100, 60.0), Verdict::Hit { .. }));
        s.claimed = 1;
        assert_eq!(validate_claim(&d, &w, &s, &claim, &h, 100, 60.0), Verdict::Rejected(Reject::Duplicate));
    }

    /// Bullet penetration (DESIGN_DELTAS 69): the host re-traces a claim through the level with the shot's own round and
    /// the same rules as the client. A hit through an interior wall a 5.56 can pass is accepted with the wall's damage
    /// share; the same claim through a concrete wall, or with a round that cannot pass the wall, is refused.
    #[test]
    fn a_claim_through_a_wall_is_re_traced_with_the_shots_round() {
        use crate::data::{AmmoChoice, AmmoKind};
        use crate::penetration::Phys;
        let (d, _, h, shot) = claim_setup();
        let target = Vec3::new(5.0, 1.15, -20.0);
        let dir = (target - shot.origin).normalize();
        let rifle = d.penetration.round("ar7_mako", AmmoChoice::STANDARD);
        let s = FiredShot { aim: dir, ..shot }.with_round(rifle);
        let claim = HitClaim { origin: shot.origin, dir, view_tick: 100.0, zone: Zone::Torso, point: target };
        let wall = |phys: Phys, t: f32| {
            let mut w = CollisionWorld::default();
            w.push(
                Brush::cuboid(Vec3::new(-10.0, 0.0, -10.0 - t), Vec3::new(10.0, 3.0, -10.0), BrushKind::Solid)
                    .with_phys(phys),
            );
            w
        };
        let drywall = wall(Phys::Drywall, 0.12);
        match validate_claim(&d, &drywall, &s, &claim, &h, 100, 300.0) {
            Verdict::Hit { zone: Zone::Torso, wall_mult, walls: 1, .. } => {
                assert!(wall_mult > 0.55 && wall_mult < 0.65, "{wall_mult}")
            }
            v => panic!("a valid claim through drywall: {v:?}"),
        }
        // AP keeps more of it.
        let ap = s.with_round(d.penetration.round("ar7_mako", AmmoChoice { kind: AmmoKind::ArmorPiercing, tier: 3 }));
        let Verdict::Hit { wall_mult: ap_mult, .. } = validate_claim(&d, &drywall, &ap, &claim, &h, 100, 300.0) else {
            panic!("AP passes too")
        };
        assert!(ap_mult > 0.75, "{ap_mult}");
        // Forged: the same claim through concrete, or through the drywall with a round that cannot pass it.
        let concrete = wall(Phys::Concrete, 0.12);
        assert_eq!(validate_claim(&d, &concrete, &s, &claim, &h, 100, 300.0), Verdict::Rejected(Reject::Blocked));
        let weak = s.with_round(d.penetration.round("bk12_bison", AmmoChoice::STANDARD));
        assert_eq!(validate_claim(&d, &drywall, &weak, &claim, &h, 100, 300.0), Verdict::Rejected(Reject::Blocked));
        assert_eq!(
            validate_claim(&d, &wall(Phys::Drywall, 1.0), &s, &claim, &h, 100, 300.0),
            Verdict::Rejected(Reject::Blocked),
            "a metre of plasterboard is too much"
        );
        // In the open nothing changes: the whole damage, no walls.
        let open = CollisionWorld::default();
        assert!(matches!(
            validate_claim(&d, &open, &s, &claim, &h, 100, 300.0),
            Verdict::Hit { wall_mult: 1.0, walls: 0, .. }
        ));
    }

    /// The Bison's pellets are re-traced one by one: behind a fence board (pellets pass it) and a drywall panel (they do
    /// not), the pellets through the board land with the board's share and those into the drywall are refused, in the
    /// same claim. A slug goes through both.
    #[test]
    fn pellets_are_re_traced_through_walls_one_by_one() {
        use crate::data::{AmmoChoice, AmmoKind};
        use crate::penetration::Phys;
        use crate::weapon::{pellet_dir, shot_seed};
        let d = GameData::embedded();
        let mut h = PoseHistory::default();
        let target = stand(Vec3::new(0.0, 0.0, -5.0));
        for t in 0..=100 {
            h.push(t, target, 120);
        }
        let origin = Vec3::new(0.0, 1.6, 0.0);
        let torso = zone_center(&d, &target, Zone::Torso).unwrap();
        let aim = (torso - origin).normalize();
        let (count, cone) = (8u8, 2.6_f32);
        let pellets = d.penetration.round("bk12_bison", AmmoChoice::STANDARD);
        let shot = FiredShot { pellets: count, cone_deg: cone, ..FiredShot::bullet(7, 100, origin, aim, 0.0, 0) }
            .with_round(pellets);
        let seed = shot_seed(42, 7);
        // At 3 m: a 2 cm board on the right half (x > 0), 12 cm of drywall on the left.
        let mut w = CollisionWorld::default();
        let at = |x0: f32, x1: f32, t: f32, phys: Phys| {
            Brush::cuboid(Vec3::new(x0, 0.0, -3.0 - t), Vec3::new(x1, 3.0, -3.0), BrushKind::Solid).with_phys(phys)
        };
        w.push(at(0.0, 2.0, 0.02, Phys::WoodThin));
        w.push(at(-2.0, 0.0, 0.12, Phys::Drywall));
        let hits: Vec<PelletHit> = (0..count)
            .filter_map(|i| {
                let dir = pellet_dir(aim, cone, count, seed, i);
                raycast(&d, &target, origin, dir, 100.0).map(|(zone, t)| PelletHit {
                    pellet: i,
                    zone,
                    point: origin + dir * t,
                })
            })
            .collect();
        let base = HitClaim { origin, dir: aim, view_tick: 100.0, zone: Zone::Torso, point: torso };
        let verdicts = validate_pellets(&d, &w, &shot, seed, &base, &hits, &h, 100, 60.0);
        let (mut board, mut refused) = (0, 0);
        for (hit, (_, v)) in hits.iter().zip(&verdicts) {
            let right = pellet_dir(aim, cone, count, seed, hit.pellet).x > 0.0;
            match v {
                Verdict::Hit { wall_mult, walls: 1, .. } if right => {
                    assert!((wall_mult - 0.85).abs() < 1e-3);
                    board += 1;
                }
                Verdict::Rejected(Reject::Blocked) if !right => refused += 1,
                v => panic!("pellet {} ({}) got {v:?}", hit.pellet, if right { "board" } else { "drywall" }),
            }
        }
        assert!(board >= 2 && refused >= 2, "both halves are in the pattern: {board} through, {refused} refused");
        // A slug (one projectile, straight along the shot) goes through the drywall.
        let slug = d.penetration.round("bk12_bison", AmmoChoice { kind: AmmoKind::Slug, tier: 1 });
        let left = hits.iter().find(|p| pellet_dir(aim, cone, count, seed, p.pellet).x < 0.0).unwrap();
        let dir = (left.point - origin).normalize();
        let s = FiredShot::bullet(8, 100, origin, dir, 0.0, 0).with_round(slug);
        let claim = HitClaim { origin, dir, view_tick: 100.0, zone: left.zone, point: left.point };
        assert!(matches!(validate_claim(&d, &w, &s, &claim, &h, 100, 60.0), Verdict::Hit { walls: 1, .. }));
    }

    #[test]
    fn walls_and_aim_are_checked() {
        let (d, mut w, h, shot) = claim_setup();
        let target = Vec3::new(5.0, 1.15, -20.0);
        let dir = (target - shot.origin).normalize();
        let claim = HitClaim { origin: shot.origin, dir, view_tick: 100.0, zone: Zone::Torso, point: target };
        // aim far off the host's copy of the shooter's view
        assert_eq!(validate_claim(&d, &w, &shot, &claim, &h, 100, 300.0), Verdict::Rejected(Reject::Aim));
        let mut s = shot;
        s.aim = dir;
        w.push(Brush::cuboid(Vec3::new(-10.0, 0.0, -11.0), Vec3::new(10.0, 3.0, -10.0), BrushKind::Solid));
        assert_eq!(validate_claim(&d, &w, &s, &claim, &h, 100, 300.0), Verdict::Rejected(Reject::Blocked));
        let mut bad = claim;
        bad.origin.x += 2.0;
        assert_eq!(validate_claim(&d, &w, &s, &bad, &h, 100, 300.0), Verdict::Rejected(Reject::Origin));
    }
}
