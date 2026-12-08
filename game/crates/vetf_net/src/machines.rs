//! Machines on the wire (AI_TECH 6, machines; the rules are `vetf_sim::machines`). The host runs them; clients draw
//! what it sends and never run their minds (nothing is predicted, the legs are cosmetic).
//!
//! - [`MachineTag`] on spawn (which machine, what kind);
//! - [`MachineMove`] every snapshot, interpolated like remote players (its feet, heading, head and crouch);
//! - [`MachineStatus`] on change only (its mind, its act and the tick it began, its broken parts, who it holds);
//! - [`MachineWreck`] once it is destroyed (what it left: salvage and scrap).
//!
//! Body HP is not sent (players read a machine from its broken parts and its behaviour). [`MachineNews`] carries the
//! moments clients show (its shots, the battery's burst, a part breaking, the net's chirp). A shot at a machine is an
//! ordinary `ShotClaim` with the machine's id as the victim (`vetf_sim::machines::machine_id`).
//!
//! Registered by [`register`] from `ProtocolPlugin` (one line there).

use bevy::prelude::*;
use lightyear::prelude::*;
use serde::{Deserialize, Serialize};
use vetf_sim::machines::Kind;
use vetf_sim::machines::brain::Status;
use vetf_sim::machines::drops::Drop;

/// Which machine this is (its id is the victim in shot claims) and its kind.
#[derive(Component, Serialize, Deserialize, Clone, Copy, Debug, PartialEq)]
pub struct MachineTag {
    pub id: u64,
    pub kind: Kind,
}

/// Where it is: its feet, its heading (radians about +Y, 0 facing -Z), its head's turn from that, and its crouch
/// (0..1). 24 bytes a snapshot.
#[derive(Component, Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Default)]
pub struct MachineMove {
    pub pos: Vec3,
    pub yaw: f32,
    pub look: f32,
    pub crouch: f32,
}

/// Its mind, act and broken parts (changed only when they change).
#[derive(Component, Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Default)]
pub struct MachineStatus(pub Status);

/// A wreck's drops (intact parts as salvage, broken ones as scrap).
#[derive(Component, Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
pub struct MachineWreck(pub Vec<Drop>);

/// Host -> everyone: a machine moment to show and hear.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq)]
pub enum MachineNews {
    /// A pod round from `from` to where it stopped (a tracer and a flash).
    Shot { from: Vec3, to: Vec3 },
    /// A battery overload's burst.
    Burst { at: Vec3, radius: f32 },
    /// A SKITTER popped (destroyed, or spent discharging).
    Pop { at: Vec3 },
    /// A part broke off (it falls from the body).
    Broke { id: u64, part: u8 },
    /// The Caretaker net's two-tone chirp.
    Chirp { at: Vec3 },
}

fn lerp_move(a: MachineMove, b: MachineMove, t: f32) -> MachineMove {
    use std::f32::consts::{PI, TAU};
    let turn = |x: f32, y: f32| x + ((y - x + PI).rem_euclid(TAU) - PI) * t;
    MachineMove {
        pos: a.pos.lerp(b.pos, t),
        yaw: turn(a.yaw, b.yaw),
        look: turn(a.look, b.look),
        crouch: a.crouch + (b.crouch - a.crouch) * t,
    }
}

/// Registers the machines' components and message (call from `ProtocolPlugin`, the same on every build).
pub fn register(app: &mut App) {
    app.component::<MachineTag>().replicate();
    app.component::<MachineMove>().replicate().add_interpolation_with(lerp_move);
    app.component::<MachineStatus>().replicate();
    app.component::<MachineWreck>().replicate();
    app.register_message::<MachineNews>().add_direction(NetworkDirection::ServerToClient);
}

#[cfg(test)]
mod tests {
    use super::*;
    use vetf_sim::machines::brain::{Act, Mind};
    use vetf_sim::machines::machine_id;

    fn roundtrip<T: Serialize + for<'de> Deserialize<'de> + PartialEq + std::fmt::Debug>(v: &T) -> usize {
        let bytes = postcard::to_allocvec(v).unwrap();
        let back: T = postcard::from_bytes(&bytes).unwrap();
        assert_eq!(&back, v);
        bytes.len()
    }

    #[test]
    fn machines_survive_the_wire_and_stay_small() {
        let tag = MachineTag { id: machine_id(7), kind: Kind::Skitter };
        roundtrip(&tag);
        let mv = MachineMove { pos: Vec3::new(12.5, 0.25, -40.0), yaw: 1.2, look: -0.3, crouch: 0.5 };
        assert!(roundtrip(&mv) <= 24, "a snapshot's worth");
        let st = MachineStatus(Status { mind: Mind::Engaged, act: Act::BurstWindup, act_tick: 123_456, broken: 0b1010, latch: Some(5) });
        assert!(roundtrip(&st) <= 16);
        roundtrip(&MachineStatus::default());
        let wreck = MachineWreck(vetf_sim::machines::drops::drops(&vetf_sim::machines::MachinesFile::embedded().hound, 0b11, 4));
        roundtrip(&wreck);
        for n in [
            MachineNews::Shot { from: Vec3::ONE, to: Vec3::X },
            MachineNews::Burst { at: Vec3::Y, radius: 4.0 },
            MachineNews::Pop { at: Vec3::Z },
            MachineNews::Broke { id: machine_id(1), part: 5 },
            MachineNews::Chirp { at: Vec3::NEG_Y },
        ] {
            roundtrip(&n);
        }
    }

    #[test]
    fn the_move_interpolates_the_short_way_round() {
        let a = MachineMove { yaw: 3.0, ..default() };
        let b = MachineMove { yaw: -3.0, pos: Vec3::X * 2.0, ..default() };
        let m = lerp_move(a, b, 0.5);
        assert!((m.pos.x - 1.0).abs() < 1e-5);
        assert!(m.yaw.abs() > 3.0, "through pi, not through 0: {}", m.yaw);
    }
}
