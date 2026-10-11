//! Friends in your lobby walking your ship (LAYOUT.md section 4b). **Not built yet** (a later step); the hub is shaped
//! for it, and this is the plan:
//!
//! - **Whose ship:** a lobby lives in the host's ship. Joining a friend's lobby loads their ship (the same greybox or
//!   glb: every ship is Rain's) and you board it; leaving puts you back in your own pilot seat (the boot view).
//! - **Boarding:** guests appear at `HATCH_drop_pod` and step to a free `SPAWN_PAD_<n>` ([`visitor_pad`]: eight pads,
//!   then a second wave on the same pads `hub.ron` `visitors.second_wave_s` later). The host never spawns: they are
//!   already aboard.
//! - **Walking:** guests walk with the same controller as the host ([`super::player`], walk and sprint only) against
//!   the same collision ([`super::player::ShipLevel`]). Players do not collide. Each shows as Rain
//!   (`render::rain`) with the callsign tag over the halo.
//! - **Stations:** the console is local UI, so every player's ESC and stations show their own loadout, friends and
//!   history. PLAY is the host's (read-only for guests, plus their own READY); the pilot seat is `host_only`
//!   (a guest's F there opens PLAY read-only without sitting); the co-pilot seat, the sofa and the other sit spots
//!   take one player each.
//! - **Netcode:** the ship is a no-combat scene on the host's listen server: only movement, seats and the Ready flags
//!   are replicated, at `visitors.send_hz` with interpolation.
//!
//! What it needs: a ship session before the match (today the lobby is the match's `MatchPhase::Lobby`, in its map),
//! a replicated `ShipVisitor` (position, yaw, seat), and bodies for them. The drop pod (`pod.rs`) then moves to the
//! host's START, played for everyone.

// The plan's API: used once visitors land.
#[allow(dead_code)]
/// Where guest `k` (0-based, in join order) appears: (pad index, delay in seconds). `None` without pads.
pub fn visitor_pad(k: usize, pads: usize, second_wave_s: f32) -> Option<(usize, f32)> {
    (pads > 0).then(|| (k % pads, (k / pads) as f32 * second_wave_s))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hub::data::HubData;
    use crate::hub::greybox::Greybox;

    /// Eight pads in the aisle; the 16-player raids take them twice, the second wave a second later.
    #[test]
    fn guests_take_the_pads_in_waves() {
        let hub = HubData::embedded();
        let pads = Greybox::embedded().sockets().spawn_pads();
        assert_eq!(pads.len(), hub.visitors.pads);
        let v = &hub.visitors;
        assert_eq!(visitor_pad(0, v.pads, v.second_wave_s), Some((0, 0.0)));
        assert_eq!(visitor_pad(7, v.pads, v.second_wave_s), Some((7, 0.0)));
        assert_eq!(visitor_pad(8, v.pads, v.second_wave_s), Some((0, v.second_wave_s)));
        assert_eq!(visitor_pad(15, v.pads, v.second_wave_s), Some((7, v.second_wave_s)));
        assert_eq!(visitor_pad(0, 0, 1.0), None);
    }
}
