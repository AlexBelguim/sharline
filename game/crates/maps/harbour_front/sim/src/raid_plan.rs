//! HARBOUR FRONT's raid (`game/assets/data/new_maps/harbour_front_raid.ron`): the drops, the beam pads out and the
//! bonded store's override, as a [`RaidPlan`]. Every rule is one the raid itself knows: the map has no gate of its own.

use crate::level::{Level, Team};
use crate::maps::design_yaw;
use glam::Vec3;
use serde::Deserialize;
use vetf_sim::raid::switches::SwitchDef;
use vetf_sim::raid::{ExtractDef, ExtractKind, RaidPlan, RaidSpawn};

const RON: &str = include_str!("../../../../../assets/data/new_maps/harbour_front_raid.ron");

#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
pub enum Side {
    West,
    East,
}

impl Side {
    fn team(self) -> Team {
        match self {
            Side::West => Team::A,
            Side::East => Team::B,
        }
    }
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RaidFile {
    pub drops: Vec<Drop>,
    pub extracts: Vec<Extract>,
    pub switches: Vec<SwitchDef>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Drop {
    pub id: String,
    pub name: String,
    pub side: Side,
    /// (x, y, floor z, facing in degrees).
    pub points: Vec<(f32, f32, f32, f32)>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Extract {
    pub id: String,
    pub name: String,
    pub at: (f32, f32, f32),
    pub radius_m: f32,
    pub side: Side,
    #[serde(default)]
    pub stand_s: Option<f32>,
    #[serde(default)]
    pub capacity: u32,
    #[serde(default)]
    pub opens_at_s: f32,
    #[serde(default)]
    pub switch: Option<SwitchRule>,
    #[serde(default)]
    pub upgrade: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SwitchRule {
    pub switch: String,
    pub open_s: f32,
}

impl RaidFile {
    pub fn embedded() -> Self {
        ron::from_str(RON).expect("game/assets/data/new_maps/harbour_front_raid.ron is valid")
    }
}

/// The plan before raid.ron. On a deathmatch section ([`super::sections`]) only what lies inside it: nobody drops in or
/// leaves behind its gates.
pub fn plan(level: &Level) -> RaidPlan {
    let file = RaidFile::embedded();
    let area = super::sections::area_of(level);
    let inside =
        |x: f32, y: f32| area.as_ref().is_none_or(|a| a.iter().any(|r| x > r.x0 && x < r.x1 && y > r.y0 && y < r.y1));
    let mut p = RaidPlan::new(super::MAP_ID);
    for d in &file.drops {
        p.spawns.extend(d.points.iter().filter(|q| inside(q.0, q.1)).map(|&(x, y, z, deg)| RaidSpawn {
            pos: crate::maps::design(x, y, z),
            yaw: design_yaw(deg),
            side: Some(d.side.team()),
            zone: d.name.clone(),
        }));
    }
    for e in file.extracts.iter().filter(|e| inside(e.at.0, e.at.1)) {
        let mut x = ExtractDef::new(&e.id, &e.name, Vec3::new(e.at.0, e.at.1, e.at.2), e.radius_m);
        x.stand_s = e.stand_s.unwrap_or(x.stand_s);
        x.capacity = e.capacity;
        x.requires_upgrade = e.upgrade.clone();
        x.for_side = Some(e.side.team());
        x.kind = match &e.switch {
            Some(s) => ExtractKind::Switch { switch: s.switch.clone(), delay_s: 0.0, open_s: Some(s.open_s) },
            None if e.opens_at_s > 0.0 => ExtractKind::Timed { windows: vec![(e.opens_at_s, f32::MAX)] },
            None => ExtractKind::Always,
        };
        p.extracts.push(x);
    }
    p.switches = file.switches.into_iter().filter(|s| inside(s.at.0, s.at.1)).collect();
    p
}
