//! The beams a boss's big hook can hang from: Harbour Front's two block gantries and the gantry over the west yard. Read
//! from the cranes' own scripts (their poses are a pure function of the raid's clock), so the wire follows a crane that
//! drives, on the host and on every client alike.

use vetf_sim::boss::swing::Beam;
use vetf_sim::maps::design;
use vetf_sim::maps::harbour_yard::{Role, crane};
use vetf_sim::raid_clock::RaidClock;

/// The yard gantry's number in [`Beam::crane`]; the block gantries are 0 and 1.
const YARD: u8 = 2;

/// Every beam on `map` at simulation tick `tick` plus `frac` of one (none on a map without cranes).
pub fn beams(map: &str, clock: &RaidClock, tick: u32, frac: f32, hz: f32) -> Vec<Beam> {
    if !map.eq_ignore_ascii_case(vetf_maps::harbour_front::MAP_ID) {
        return Vec::new();
    }
    let raid = clock.raid_tick(tick);
    let mut out = Vec::with_capacity(8);
    let port = vetf_maps::harbour_front::port::port();
    let pose = port.pose(port.secs(raid, frac, hz));
    use vetf_maps::harbour_front::port::gantry::{BEAMS, HALF_DEPTH, LEG, LEGS_X};
    for (g, c) in pose.cranes.iter().take(2).enumerate() {
        for (i, side) in [-1.0f32, 1.0].into_iter().enumerate() {
            let y = c.drive + side * (HALF_DEPTH - LEG / 2.0);
            let (a, b) = (design(LEGS_X[0] + LEG, y, BEAMS.0), design(LEGS_X[1], y, BEAMS.0));
            out.push(Beam { crane: g as u8, beam: i as u8, a, b });
        }
    }
    let classic = crane::classic();
    let pose = classic.pose(classic.secs(raid, frac, hz));
    for (i, (_, lo, hi)) in crane::pieces(&pose).iter().filter(|p| matches!(p.0, Role::CraneBeam)).enumerate() {
        let mid = (*lo + *hi) * 0.5;
        let (a, b) = if hi.x - lo.x > hi.y - lo.y {
            (design(lo.x, mid.y, lo.z), design(hi.x, mid.y, lo.z))
        } else {
            (design(mid.x, lo.y, lo.z), design(mid.x, hi.y, lo.z))
        };
        out.push(Beam { crane: YARD, beam: i as u8, a, b });
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use vetf_sim::boss::BossesFile;
    use vetf_sim::boss::swing::plan;
    use vetf_sim::level::Level;

    fn level() -> Level {
        vetf_maps::register();
        vetf_maps::harbour_front::build().unwrap()
    }

    #[test]
    fn the_three_gantries_have_beams_and_they_move_with_the_crane() {
        let c = RaidClock::default();
        let at = |t: u32| beams("harbour_front", &c, t, 0.0, 60.0);
        let first = at(0);
        assert_eq!(first.len(), 2 + 2 + 4);
        assert!(first.iter().all(|b| b.a.y > 9.0 && b.a.distance(b.b) > 5.0), "{first:?}");
        assert!((1..40).any(|i| at(i * 600) != first), "they drive");
        assert!(beams("hullfall", &c, 0, 0.0, 60.0).is_empty());
    }

    /// Over the open ground under the cranes there are places he can catch someone, and the swing goes through nothing.
    #[test]
    fn the_crane_can_reach_someone_on_the_harbour() {
        let level = level();
        let spec = BossesFile::embedded().crews["stevedore"].swing.unwrap();
        let c = RaidClock::default();
        level.pose_raid(c.at(0, 60.0));
        let beams = beams("harbour_front", &c, 0, 0.0, 60.0);
        let mut found = [0u32; 3];
        for b in &beams {
            for i in 1..10 {
                for off in [-3.0f32, 0.0, 3.0] {
                    let mid = b.a.lerp(b.b, i as f32 / 10.0);
                    let out = (b.b - b.a).cross(bevy::prelude::Vec3::Y).normalize_or_zero() * off;
                    let from = mid + out;
                    let Some((d, _)) = level.world.raycast(from - bevy::prelude::Vec3::Y * 0.5, -bevy::prelude::Vec3::Y, 20.0)
                    else {
                        continue;
                    };
                    let feet = from - bevy::prelude::Vec3::Y * (0.5 + d);
                    if feet.y < 1.0 && plan(&spec, &level.world, &beams, feet, feet, 0).is_some() {
                        found[b.crane as usize] += 1;
                    }
                }
            }
        }
        println!("places in reach per crane: {found:?}");
        assert!(found.iter().sum::<u32>() > 0, "{found:?}");
    }
}
