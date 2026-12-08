//! The client's side of shooting a machine: the bullet meets the machine's parts where this client sees it (the
//! replicated, interpolated pose and broken parts) and the shot's claim names the machine's id as its victim. The host
//! checks it against the machine's pose history like a player's (`host::resolve_machine_claims`).
//!
//! One call from `client.rs`'s shooting, next to the gun range's drill targets.

use super::MachinesData;
use bevy::ecs::system::SystemParam;
use bevy::prelude::*;
use vetf_net::machines::{MachineMove, MachineStatus, MachineTag};
use vetf_sim::Zone;
use vetf_sim::hitbox::Pose;
use vetf_sim::machines::MachinePose;
use vetf_sim::machines::body;
use vetf_sim::machines::brain::Mind;
use vetf_sim::movement::Stance;

/// The machines a local shot can meet.
#[derive(SystemParam)]
pub struct MachineShots<'w, 's> {
    data: Res<'w, MachinesData>,
    machines: Query<'w, 's, (&'static MachineTag, &'static MachineMove, &'static MachineStatus)>,
}

impl MachineShots<'_, '_> {
    /// The nearest machine part a bullet from `origin` along `dir` meets before `max` metres: (its id, the zone,
    /// how far, a pose for the hit list). Wrecks take no more shots.
    pub fn ray(&self, origin: Vec3, dir: Vec3, max: f32) -> Option<(u64, Zone, f32, Pose)> {
        let mut best: Option<(u64, Zone, f32, Pose)> = None;
        for (tag, mv, st) in &self.machines {
            if st.0.mind == Mind::Destroyed {
                continue;
            }
            let spec = self.data.kind(tag.kind);
            let pose = MachinePose { pos: mv.pos, yaw: mv.yaw, crouch: mv.crouch };
            let reach = best.map_or(max, |b| b.2);
            if let Some((_, zone, t)) = body::raycast(spec, &pose, st.0.broken, origin, dir, reach) {
                best = Some((tag.id, zone, t, Pose::new(mv.pos, mv.yaw, Stance::Stand)));
            }
        }
        best
    }
}
