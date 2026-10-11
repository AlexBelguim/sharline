//! F to interact (weapon slots round, DESIGN_DELTAS.md section 66): doors that swing open and shut, and things lying
//! in the world that a player picks up (the thrown knife now; loot later). Everything here is engine-free and
//! deterministic; the host decides (it owns the doors and the pick-ups) and every client mirrors it.
//!
//! - **What F reaches** ([`target`]): the nearest door piece on the view ray within `reach_m` of the eye, or the
//!   nearest pick-up within `reach_m` and `aim_cone_deg` of the view, whichever is nearer. The client draws its prompt
//!   from the same function the host acts on.
//! - **Doors** ([`DoorSpec`], [`DoorState`]): a door is the collision pieces under an `OPEN_DOOR_*` pivot of a placed
//!   prop (the site office, the portable toilets, sheds, greenhouses, gates), turned about the vertical axis through
//!   its pivot. It starts in its authored pose (often ajar); F swings it to its far limit, or shut (0 degrees) if it is
//!   open more than half way. It turns at `speed_deg_s` and stops where its next pose would cut into a player, so it
//!   never traps anyone. Its pieces block players, bullets and throwables in whatever pose it is in (the level's
//!   movers, [`crate::movement::collision::CollisionWorld::set_movers`]).
//! - **Pick-ups** ([`GroundItem`], [`take_pickups`]): walking over one (`pickup.walk_radius_m`) or pressing F on it
//!   takes it if the player has room for it; first come, first served (the host takes the seekers in order, so of two
//!   on the same tick the first gets it and the second finds it gone).
//!
//! Numbers: `game/assets/data/interact.ron`.

use crate::movement::collision::{Brush, BrushKind, Look, Plane};
use glam::{Quat, Vec3};
use serde::{Deserialize, Serialize};

// ---------------------------------------------------------------------------------------------- data

/// `interact.ron`.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct InteractFile {
    /// F reaches this far from the eye (m).
    pub reach_m: f32,
    /// A pick-up must lie within this angle of the view (degrees) for F; a door must be on the view ray itself.
    pub aim_cone_deg: f32,
    pub pickup: PickupSpec,
    pub doors: DoorRules,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct PickupSpec {
    /// Walking over one picks it up: its point within this of the feet across...
    pub walk_radius_m: f32,
    /// ... and within this of them up or down.
    pub walk_height_m: f32,
    /// A pick-up nobody takes is gone after this long (s; 0: never).
    pub life_s: f32,
    /// At most this many lie in the world at once; past it the oldest goes.
    pub max_items: u16,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct DoorRules {
    /// How fast a door swings (degrees a second).
    pub speed_deg_s: f32,
}

impl InteractFile {
    pub fn validate(&self) -> Result<(), String> {
        let n = [
            self.reach_m,
            self.aim_cone_deg,
            self.pickup.walk_radius_m,
            self.pickup.walk_height_m,
            self.pickup.life_s,
            self.doors.speed_deg_s,
        ];
        if n.iter().any(|x| !x.is_finite() || *x < 0.0) {
            return Err("interact.ron: every number finite and 0 or more".into());
        }
        if self.reach_m <= 0.0 || self.doors.speed_deg_s <= 0.0 || !(0.0..90.0).contains(&self.aim_cone_deg) {
            return Err("interact.ron: reach and door speed above 0, the aim cone under 90 degrees".into());
        }
        if self.pickup.max_items == 0 {
            return Err("interact.ron: pickup.max_items at least 1".into());
        }
        Ok(())
    }
}

// ---------------------------------------------------------------------------------------------- doors

/// One convex piece of a door, in its authored pose (the level's frame): the volume's own planes and corners.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DoorPiece {
    pub planes: Vec<Plane>,
    pub vertices: Vec<Vec3>,
    pub kind: BrushKind,
    pub look: Look,
    /// What it is made of (bullet penetration); `None`: what its look says.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub phys: Option<crate::penetration::Phys>,
}

/// A door of the level: its pieces, the vertical hinge through `pivot`, and its swing (degrees about +Y, the prop's
/// authored `min_deg..max_deg`; 0 is shut). The pieces are given in the authored pose, `ajar_deg`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DoorSpec {
    /// `<instance id>/<OPEN_DOOR_* node>`: names it to the drawn prop (its node turns with it).
    pub key: String,
    /// The prop instance and the node, apart.
    pub instance: String,
    pub node: String,
    pub pivot: Vec3,
    pub ajar_deg: f32,
    pub min_deg: f32,
    pub max_deg: f32,
    pub pieces: Vec<DoorPiece>,
}

/// Turn `p` about the vertical axis through `pivot` by `q`.
fn about(pivot: Vec3, q: Quat, p: Vec3) -> Vec3 {
    pivot + q * (p - pivot)
}

impl DoorSpec {
    /// The far end of the swing (the limit further from shut).
    pub fn open_deg(&self) -> f32 {
        if self.min_deg.abs() > self.max_deg.abs() { self.min_deg } else { self.max_deg }
    }

    /// An angle kept within the swing.
    pub fn clamp(&self, deg: f32) -> f32 {
        deg.clamp(self.min_deg.min(self.max_deg).min(0.0), self.min_deg.max(self.max_deg).max(0.0))
    }

    /// The door's collision at `angle_deg`: each piece turned about the hinge from its authored pose, with its
    /// bounds and (for a turned piece) axial bevel planes from its turned corners, as the level's brushes have.
    pub fn posed(&self, angle_deg: f32) -> Vec<Brush> {
        let q = Quat::from_rotation_y((angle_deg - self.ajar_deg).to_radians());
        self.pieces
            .iter()
            .map(|piece| {
                let vertices: Vec<Vec3> = piece.vertices.iter().map(|v| about(self.pivot, q, *v)).collect();
                let min = vertices.iter().copied().fold(Vec3::splat(f32::INFINITY), Vec3::min);
                let max = vertices.iter().copied().fold(Vec3::splat(f32::NEG_INFINITY), Vec3::max);
                let mut planes: Vec<Plane> = piece
                    .planes
                    .iter()
                    .map(|p| {
                        let normal = (q * p.normal).normalize_or_zero();
                        let point = about(self.pivot, q, p.normal * p.dist);
                        Plane { normal, dist: normal.dot(point) }
                    })
                    .collect();
                if planes.iter().any(|p| p.normal.abs().max_element() < 0.999) {
                    for (normal, dist) in [
                        (Vec3::X, max.x),
                        (Vec3::NEG_X, -min.x),
                        (Vec3::Y, max.y),
                        (Vec3::NEG_Y, -min.y),
                        (Vec3::Z, max.z),
                        (Vec3::NEG_Z, -min.z),
                    ] {
                        if !planes.iter().any(|p| p.normal.abs_diff_eq(normal, 1e-4)) {
                            planes.push(Plane { normal, dist });
                        }
                    }
                }
                Brush { planes, min, max, kind: piece.kind, look: piece.look, ramp: None, phys: piece.phys }
            })
            .collect()
    }

    /// Where the view ray from `origin` along `dir` (unit) first meets the door at `angle_deg`, within `max` (m).
    pub fn ray(&self, angle_deg: f32, origin: Vec3, dir: Vec3, max: f32) -> Option<f32> {
        self.posed(angle_deg).iter().filter_map(|b| ray_brush(b, origin, dir, max)).min_by(|a, b| a.total_cmp(b))
    }
}

/// Where a ray enters a convex brush (0 if it starts inside), within `max`.
pub fn ray_brush(b: &Brush, origin: Vec3, dir: Vec3, max: f32) -> Option<f32> {
    let (mut enter, mut exit) = (0.0f32, max);
    for p in &b.planes {
        let denom = p.normal.dot(dir);
        let dist = p.dist - p.normal.dot(origin);
        if denom.abs() < 1e-9 {
            if dist < 0.0 {
                return None;
            }
            continue;
        }
        let t = dist / denom;
        if denom < 0.0 {
            enter = enter.max(t);
        } else {
            exit = exit.min(t);
        }
        if enter > exit {
            return None;
        }
    }
    Some(enter)
}

/// Whether a box (`half` extents, centred at `c`) cuts into any of `brushes` (the expanded planes of the swept-box
/// trace: inside means behind every one of them).
pub fn box_cuts(brushes: &[Brush], c: Vec3, half: Vec3) -> bool {
    brushes.iter().any(|b| {
        b.max.cmpge(c - half).all()
            && b.min.cmple(c + half).all()
            && b.planes.iter().all(|p| c.dot(p.normal) - (p.dist + half.dot(p.normal.abs())) < 0.0)
    })
}

/// A door as the host runs it and every client sees it: where it is (degrees) and where it is going.
#[derive(Debug, Clone, Copy, PartialEq, Default, Serialize, Deserialize)]
pub struct DoorState {
    pub angle_deg: f32,
    pub target_deg: f32,
}

impl DoorState {
    /// A door as the map was authored (it stays so until someone presses F on it).
    pub fn authored(spec: &DoorSpec) -> Self {
        let a = spec.clamp(spec.ajar_deg);
        Self { angle_deg: a, target_deg: a }
    }

    /// Open (or opening) more than half way to its far limit.
    pub fn is_open(&self, spec: &DoorSpec) -> bool {
        let open = spec.open_deg();
        open != 0.0 && self.target_deg / open > 0.5
    }

    /// F on the door: shut it if it is open (or opening), else swing it open.
    pub fn toggle(&mut self, spec: &DoorSpec) {
        self.target_deg = if self.is_open(spec) { 0.0 } else { spec.open_deg() };
    }

    /// One tick of `dt`: turn toward the target at `speed_deg_s`, unless the next pose would cut into something
    /// (`blocked`, given the next pose's brushes: a player): then it waits where it is. Returns whether it moved.
    pub fn step(&mut self, spec: &DoorSpec, rules: &DoorRules, dt: f32, blocked: impl Fn(&[Brush]) -> bool) -> bool {
        let gap = self.target_deg - self.angle_deg;
        if gap == 0.0 {
            return false;
        }
        let step = rules.speed_deg_s * dt;
        let next = if gap.abs() <= step { self.target_deg } else { self.angle_deg + step * gap.signum() };
        if blocked(&spec.posed(next)) {
            return false;
        }
        self.angle_deg = next;
        true
    }
}

// ---------------------------------------------------------------------------------------------- pick-ups

/// What lies in the world to pick up.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
pub enum PickupKind {
    /// A thrown knife (it goes back into its finder's throwables, up to `knife.carry_max`).
    #[default]
    Knife,
}

impl PickupKind {
    /// The prompt's words ("F: Pick up knife").
    pub fn label(self) -> &'static str {
        match self {
            PickupKind::Knife => "knife",
        }
    }
}

/// A thing lying in the world: the host's (replicated to everyone as it is).
#[derive(Debug, Clone, Copy, PartialEq, Default, Serialize, Deserialize)]
pub struct GroundItem {
    /// The host's number for it.
    pub id: u32,
    pub kind: PickupKind,
    /// Where it lies (its point on the floor).
    pub pos: Vec3,
    /// Its heading as it lies (radians about +Y; the look).
    pub yaw: f32,
    /// Seconds it has lain there.
    pub age_s: f32,
}

/// A player looking for pick-ups this tick, as the host takes them.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Seeker {
    pub player: u64,
    pub feet: Vec3,
    pub eye: Vec3,
    /// The view direction (unit).
    pub dir: Vec3,
    /// F was pressed this tick (and reached no door nearer).
    pub pressed: bool,
    /// Room for one more knife (fewer than `knife.carry_max`).
    pub knife_room: bool,
}

impl Seeker {
    /// Room for one more of `kind`.
    pub fn has_room(&self, kind: PickupKind) -> bool {
        match kind {
            PickupKind::Knife => self.knife_room,
        }
    }
}

/// A player and what they took.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Taken {
    pub player: u64,
    pub item: GroundItem,
}

/// Whether `item` is within F's reach from `eye` along `dir`: within `reach_m` and `aim_cone_deg` of the view. The
/// distance to it if so.
pub fn in_reach(spec: &InteractFile, item: &GroundItem, eye: Vec3, dir: Vec3) -> Option<f32> {
    let to = item.pos + Vec3::Y * 0.05 - eye;
    let d = to.length();
    if d > spec.reach_m {
        return None;
    }
    let cos = if d < 1e-4 { 1.0 } else { to.dot(dir) / d };
    (cos >= spec.aim_cone_deg.to_radians().cos()).then_some(d)
}

/// Whether feet at `feet` stand over `item` (walking over it picks it up).
pub fn walked_over(spec: &InteractFile, item: &GroundItem, feet: Vec3) -> bool {
    let p = &spec.pickup;
    let across = Vec3::new(item.pos.x - feet.x, 0.0, item.pos.z - feet.z).length();
    across <= p.walk_radius_m && (item.pos.y - feet.y).abs() <= p.walk_height_m
}

/// The pick-ups taken this tick, first come, first served: each seeker in turn (the host's order: who claimed first)
/// takes what they press F on, else what they stand over, if they have room for it; a taken item is gone for the
/// ones after. One item each per tick.
pub fn take_pickups(spec: &InteractFile, items: &mut Vec<GroundItem>, seekers: &[Seeker]) -> Vec<Taken> {
    let mut out = Vec::new();
    for s in seekers {
        let aimed = s
            .pressed
            .then(|| {
                items
                    .iter()
                    .enumerate()
                    .filter(|(_, it)| s.has_room(it.kind))
                    .filter_map(|(i, it)| in_reach(spec, it, s.eye, s.dir).map(|d| (i, d)))
                    .min_by(|a, b| a.1.total_cmp(&b.1))
                    .map(|(i, _)| i)
            })
            .flatten();
        let under = || items.iter().position(|it| s.has_room(it.kind) && walked_over(spec, it, s.feet));
        if let Some(i) = aimed.or_else(under) {
            out.push(Taken { player: s.player, item: items.remove(i) });
        }
    }
    out
}

/// Age the pick-ups by `dt` and drop the ones past `life_s` (and the oldest past `max_items`).
pub fn age_pickups(spec: &InteractFile, items: &mut Vec<GroundItem>, dt: f32) -> Vec<GroundItem> {
    let mut gone = Vec::new();
    for it in items.iter_mut() {
        it.age_s += dt;
    }
    if spec.pickup.life_s > 0.0 {
        items.retain(|it| {
            let keep = it.age_s < spec.pickup.life_s;
            if !keep {
                gone.push(*it);
            }
            keep
        });
    }
    while items.len() > spec.pickup.max_items as usize {
        gone.push(items.remove(0));
    }
    gone
}

// ---------------------------------------------------------------------------------------------- the F target

/// What F would act on.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Target {
    /// Door `index` of the level's doors.
    Door(usize),
    /// The pick-up with this id.
    Pickup(u32, PickupKind),
}

/// What F reaches from `eye` along `dir` (unit): the nearer of the first door piece on the view ray and the nearest
/// pick-up in reach and in the aim cone (that the player has `room` for). `doors` pairs each door with its state.
pub fn target(
    spec: &InteractFile,
    doors: &[(&DoorSpec, DoorState)],
    items: &[GroundItem],
    eye: Vec3,
    dir: Vec3,
    room: impl Fn(PickupKind) -> bool,
) -> Option<Target> {
    let door = doors
        .iter()
        .enumerate()
        .filter_map(|(i, (d, s))| d.ray(s.angle_deg, eye, dir, spec.reach_m).map(|t| (i, t)))
        .min_by(|a, b| a.1.total_cmp(&b.1));
    let item = items
        .iter()
        .filter(|it| room(it.kind))
        .filter_map(|it| in_reach(spec, it, eye, dir).map(|d| (it, d)))
        .min_by(|a, b| a.1.total_cmp(&b.1));
    match (door, item) {
        (Some((i, td)), Some((it, ti))) => {
            Some(if td <= ti { Target::Door(i) } else { Target::Pickup(it.id, it.kind) })
        }
        (Some((i, _)), None) => Some(Target::Door(i)),
        (None, Some((it, _))) => Some(Target::Pickup(it.id, it.kind)),
        (None, None) => None,
    }
}

/// The HUD's prompt for a target ("Open door", "Close door", "Pick up knife"), without the key.
pub fn prompt(t: Target, doors: &[(&DoorSpec, DoorState)]) -> String {
    match t {
        Target::Door(i) => match doors.get(i) {
            Some((d, s)) if s.is_open(d) => "Close door".into(),
            _ => "Open door".into(),
        },
        Target::Pickup(_, kind) => format!("Pick up {}", kind.label()),
    }
}

#[cfg(test)]
mod tests;
