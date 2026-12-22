//! The LOOT SCANNER on the wire (DIRECTION_LOG 88; design/systems/LOOT_SPAWNS.md): which drawers can be opened this run
//! is the host's secret. A client learns of a container's parts only from [`LootScanFound`] (what its own scan reached)
//! and [`LootNear`] (what is about in arm's reach). Loose loot needs no message: a client already has the
//! [`crate::WorldItem`]s near it.
//!
//! Registered by [`register`] from `ProtocolPlugin` (one line there).

use bevy::prelude::*;
use lightyear::prelude::*;
use serde::{Deserialize, Serialize};

/// Parts of a container (a [`crate::WorldContainer`]'s id): bit k for part k; a container with no parts is bit 0.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
pub struct LootParts {
    pub id: u32,
    pub parts: u32,
}

/// Client -> host: scan for loot from where I stand (the Loot scanner key). The host answers with [`LootScanFound`], or
/// not at all: dead, still resting from the last scan, or a match without the scanner.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
pub struct LootScanAsk;

/// Host -> the scanner alone: what can be opened within `loot_scanner.ron` `range_m`, but what they emptied themselves.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct LootScanFound(pub Vec<LootParts>);

/// Host -> one player: all that can be opened within `loot_scanner.ron` `near_m` of them now, for the F prompt. Sent
/// when it changes.
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq, Eq)]
pub struct LootNear(pub Vec<LootParts>);

/// Host -> the other players in earshot: someone at `at` scanned.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq)]
pub struct LootScanHeard {
    pub at: Vec3,
}

/// Registers the scanner's messages (call from `ProtocolPlugin`, the same on every build).
pub fn register(app: &mut App) {
    app.register_message::<LootScanAsk>().add_direction(NetworkDirection::ClientToServer);
    app.register_message::<LootScanFound>().add_direction(NetworkDirection::ServerToClient);
    app.register_message::<LootNear>().add_direction(NetworkDirection::ServerToClient);
    app.register_message::<LootScanHeard>().add_direction(NetworkDirection::ServerToClient);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_scan_survives_the_wire_and_stays_small() {
        // a crowded storehouse: forty containers in range, every part of each
        let all: Vec<LootParts> = (0..40).map(|i| LootParts { id: 300 + i, parts: 0b1111 }).collect();
        let bytes = postcard::to_allocvec(&LootScanFound(all.clone())).unwrap();
        assert!(bytes.len() <= 128, "{} bytes", bytes.len());
        assert_eq!(postcard::from_bytes::<LootScanFound>(&bytes).unwrap(), LootScanFound(all));
        let near = LootNear(vec![LootParts { id: 7, parts: 1 << 31 }]);
        let bytes = postcard::to_allocvec(&near).unwrap();
        assert_eq!(postcard::from_bytes::<LootNear>(&bytes).unwrap(), near);
        let heard = LootScanHeard { at: Vec3::new(1.0, -2.0, 3.5) };
        let bytes = postcard::to_allocvec(&heard).unwrap();
        assert_eq!(postcard::from_bytes::<LootScanHeard>(&bytes).unwrap(), heard);
        let bytes = postcard::to_allocvec(&LootScanAsk).unwrap();
        assert_eq!(postcard::from_bytes::<LootScanAsk>(&bytes).unwrap(), LootScanAsk);
    }
}
