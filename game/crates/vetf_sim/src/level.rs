//! A playable level as the simulation sees it: collision brushes, ziplines, spawns and the kill plane.
//! Visual meshes are built from the same data by the game crate.

use crate::movement::collision::CollisionWorld;
use glam::Vec3;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Zipline {
    pub a: Vec3,
    pub b: Vec3,
}

impl Zipline {
    /// Closest point parameter (0..1) and distance from `p`.
    pub fn closest(&self, p: Vec3) -> (f32, f32) {
        let ab = self.b - self.a;
        let s = ((p - self.a).dot(ab) / ab.length_squared().max(1e-6)).clamp(0.0, 1.0);
        (s, p.distance(self.a + ab * s))
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Team {
    /// Teal (west side on Showhome).
    A,
    /// Coral (east side).
    B,
    /// Nobody's side but their own: a boss and its crew ([`crate::boss`]), hostile to both teams. No player joins it.
    C,
}

impl Team {
    pub fn other(self) -> Team {
        match self {
            Team::A => Team::B,
            Team::B | Team::C => Team::A,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct SpawnPoint {
    pub pos: Vec3,
    pub yaw: f32,
    /// `None` = any team (free-for-all / range).
    pub team: Option<Team>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Level {
    pub name: String,
    pub world: CollisionWorld,
    pub ziplines: Vec<Zipline>,
    pub spawns: Vec<SpawnPoint>,
    /// Falling below this height kills / resets the player.
    pub kill_y: f32,
    /// The doors (F to interact, [`crate::interact`]): their pieces are not in `world.brushes` but in its movers, posed
    /// by [`Level::pose_doors`].
    #[serde(default)]
    pub doors: Vec<crate::interact::DoorSpec>,
}

impl Level {
    /// Put the map's scripted movers where they are at `tick` (`hz` ticks a second) of a raid that started on the
    /// level's tick 0 with seed 0 ([`Self::pose_raid`] with the default [`crate::raid_clock::RaidClock`]): tests and
    /// tools.
    pub fn pose_scripted(&self, tick: u32, hz: f32) {
        self.pose_raid(crate::raid_clock::RaidClock::default().at(tick, hz));
    }

    /// Put the map's scripted movers (machinery that runs on the raid clock: Harbour Yard's crane, HULLFALL's Bow) where
    /// they are at `raid` (the match's [`crate::raid_clock::RaidClock`] at the current tick). Host and clients call it
    /// every fixed tick before the simulation, replays included, so collision is a pure function of the tick and the
    /// replicated clock and needs no replication of its own. It also stamps the moment on the world
    /// ([`crate::movement::collision::CollisionWorld::raid_time`]), which the map's environment hooks read. Maps
    /// without movers: only the stamp.
    pub fn pose_raid(&self, raid: crate::raid_clock::RaidTime) {
        self.world.set_raid_time(raid);
        self.world.set_env_hooks(crate::maps::env_hooks(&self.name));
        if let Some((brushes, moved)) = crate::maps::scripted_at(&self.name, &raid) {
            self.world.set_scripted(brushes, moved);
        }
    }

    /// [`Self::pose_raid`] for a campaign mission: the map's movers with the mission's triggered runs
    /// ([`crate::maps::scripted_at_runs`]), and the mission's own static props (`extra`: a console, posed every tick
    /// like the movers, never moving) after them. No runs and no props: exactly [`Self::pose_raid`].
    pub fn pose_raid_runs(
        &self,
        raid: crate::raid_clock::RaidTime,
        runs: &crate::movers::MoverRuns,
        extra: &[crate::movement::collision::Brush],
    ) {
        if runs.is_empty() && extra.is_empty() {
            return self.pose_raid(raid);
        }
        self.world.set_raid_time(raid);
        self.world.set_env_hooks(crate::maps::env_hooks(&self.name));
        let (mut brushes, mut moved) = crate::maps::scripted_at_runs(&self.name, &raid, runs).unwrap_or_default();
        brushes.extend(extra.iter().cloned());
        moved.extend(std::iter::repeat_n(Vec3::ZERO, extra.len()));
        self.world.set_scripted(brushes, moved);
    }

    /// The raid moment the level was last posed at ([`Self::pose_raid`]).
    pub fn raid_time(&self) -> crate::raid_clock::RaidTime {
        self.world.raid_time()
    }

    /// Put every door's collision where `states` (one per door, in order) says it is. A door without a state stays
    /// in its authored pose.
    pub fn pose_doors(&self, states: &[crate::interact::DoorState]) {
        let brushes = self
            .doors
            .iter()
            .enumerate()
            .flat_map(|(i, d)| {
                let angle = states.get(i).map_or(d.ajar_deg, |s| s.angle_deg);
                d.posed(angle)
            })
            .collect();
        self.world.set_movers(brushes);
    }

    pub fn nearest_zipline(&self, p: Vec3, radius: f32) -> Option<(usize, f32)> {
        self.ziplines
            .iter()
            .enumerate()
            .map(|(i, z)| {
                let (s, d) = z.closest(p);
                (i, s, d)
            })
            .filter(|(_, _, d)| *d <= radius)
            .min_by(|a, b| a.2.total_cmp(&b.2))
            .map(|(i, s, _)| (i, s))
    }

    pub fn spawns_for(&self, team: Option<Team>) -> impl Iterator<Item = &SpawnPoint> {
        self.spawns.iter().filter(move |s| s.team.is_none() || team.is_none() || s.team == team)
    }
}
