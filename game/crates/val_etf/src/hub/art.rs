//! The art's ship (`assets/maps/ship/README.md`): `maps/ship/ship_interior.glb` is drawn, `sockets.json` gives every
//! socket (Bevy positions, facings, suggested fields of view, the locker's interact spot) and the light list, and
//! `collision.json` the 207 convex volumes Rain walks against. The greybox (`greybox.rs`) stands in while any of them
//! is missing (or an unfetched Git LFS pointer).
//!
//! The glTF lights come in raw: their intensity is Blender's watts, which Bevy reads as 4π × W lumens. `hub.ron`
//! `ship.glb_light_scale` brings them to Bevy's exposure; the two marked `shadows: true` cast shadows; the reserved
//! bays' lights stay off while their doors are shut (`ship.dark_lights`).

use super::greybox::{Fov, ShipSockets, Socket};
use bevy::prelude::*;
use serde::Deserialize;
use std::path::Path;
use vetf_sim::level::{Level, SpawnPoint};
use vetf_sim::movement::collision::CollisionWorld;

pub const SHIP_GLB: &str = "maps/ship/ship_interior.glb";
pub const SOCKETS_JSON: &str = "maps/ship/sockets.json";
pub const COLLISION_JSON: &str = "maps/ship/collision.json";

#[derive(Debug, Clone, Deserialize)]
struct SocketsFile {
    schema: u32,
    sockets: Vec<SocketRow>,
    #[serde(default)]
    lights: Vec<LightRow>,
}

#[derive(Debug, Clone, Deserialize)]
struct SocketRow {
    name: String,
    position_bevy: [f32; 3],
    forward_bevy: [f32; 3],
    #[serde(default)]
    fov_v_deg: Option<f32>,
    #[serde(default)]
    fov_h_deg: Option<f32>,
    /// The locker: where F aims (the spot in front of it), while the socket is Rain's place on the mirror pad.
    #[serde(default)]
    interact_design: Option<[f32; 3]>,
}

#[derive(Debug, Clone, Deserialize)]
struct LightRow {
    name: String,
    #[serde(default)]
    shadows: bool,
}

/// The design frame (Blender, metres, Z up) to Bevy.
fn design_to_bevy(p: [f32; 3]) -> Vec3 {
    Vec3::new(p[0], p[2], -p[1])
}

/// `sockets.json`: the sockets, and the lights that cast shadows.
pub fn parse_sockets(text: &str) -> Result<(ShipSockets, Vec<String>), String> {
    let file: SocketsFile = serde_json::from_str(text).map_err(|e| e.to_string())?;
    if file.schema != 1 {
        return Err(format!("sockets.json schema {} (1 expected)", file.schema));
    }
    let by_name = file
        .sockets
        .into_iter()
        .map(|s| {
            let fov = s.fov_v_deg.map(Fov::Vertical).or(s.fov_h_deg.map(Fov::Horizontal));
            let socket = Socket {
                pos: Vec3::from_array(s.position_bevy),
                forward: Vec3::from_array(s.forward_bevy).normalize_or(Vec3::Z),
                fov,
                interact: s.interact_design.map(design_to_bevy),
            };
            (s.name, socket)
        })
        .collect();
    let shadowed = file.lights.into_iter().filter(|l| l.shadows).map(|l| l.name).collect();
    Ok((ShipSockets { by_name }, shadowed))
}

/// `collision.json` as the ship's level for the controller (the showhome_v3 volumes' format and brushes).
pub fn load_level(path: &Path, start: Vec3) -> Result<Level, String> {
    let doc = vetf_sim::build_mode::collision::CollisionDocument::load(path).map_err(|e| format!("{e:?}"))?;
    let mut world = CollisionWorld::default();
    for v in doc.in_bevy([0.0; 3]).map_err(|e| format!("{e:?}"))? {
        world.push(vetf_sim::maps::showhome_v3::brush(&v));
    }
    world.build_index();
    Ok(Level {
        name: "ship".into(),
        world,
        spawns: vec![SpawnPoint { pos: start, yaw: std::f32::consts::PI, team: None }],
        kill_y: -10.0,
        ..default()
    })
}

/// The art is there and usable: the glb (not an LFS pointer), its sockets and its collision.
pub fn art_files(root: &Path) -> bool {
    crate::render::rain::model_file(&root.join(SHIP_GLB)).is_ok()
        && root.join(SOCKETS_JSON).is_file()
        && root.join(COLLISION_JSON).is_file()
}

/// What the ship is built from this run.
#[derive(Resource, Debug, Clone)]
pub struct ShipSource {
    /// Draw `ship_interior.glb` (else the greybox).
    pub glb: bool,
    /// The glb's lights that cast shadows (`sockets.json` `lights[].shadows`).
    pub shadowed: Vec<String>,
}

/// The art's sockets and level, or `None` (with why) to fall back on the greybox.
pub fn load(root: &Path) -> Option<(ShipSockets, Vec<String>, Level)> {
    if !art_files(root) {
        return None;
    }
    let sockets =
        std::fs::read_to_string(root.join(SOCKETS_JSON)).map_err(|e| e.to_string()).and_then(|t| parse_sockets(&t));
    let (sockets, shadowed) = match sockets {
        Ok(s) => s,
        Err(e) => {
            error!("ship: {SOCKETS_JSON} is invalid ({e}); the greybox stands in");
            return None;
        }
    };
    let start = sockets.station("pilot_seat").map_or(Vec3::ZERO, |s| Vec3::new(s.pos.x, 0.0, s.pos.z));
    match load_level(&root.join(COLLISION_JSON), start) {
        Ok(level) => Some((sockets, shadowed, level)),
        Err(e) => {
            error!("ship: {COLLISION_JSON} is invalid ({e}); the greybox stands in");
            None
        }
    }
}

/// A glTF light was tuned for the hub (scaled, shadowed, or switched off).
#[derive(Component)]
pub(super) struct Tuned;

/// A light's name or its node's starts with one of `names` (Blender may add `.001` to a light's data name).
pub(super) fn named(light: Option<&Name>, node: Option<&Name>, names: &[String]) -> bool {
    [light, node].into_iter().flatten().any(|n| names.iter().any(|p| n.as_str().starts_with(p.as_str())))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hub::data::HubData;

    fn art() -> (ShipSockets, Vec<String>) {
        let text = std::fs::read_to_string(crate::config::assets_root().join(SOCKETS_JSON)).expect("sockets.json");
        parse_sockets(&text).unwrap()
    }

    /// The art's sockets cover the hub: the boot view, every station of `hub.ron` and its camera, eight guest pads
    /// and the hatch; a camera's forward is its view (the boot view looks out of the canopy, a little up).
    #[test]
    fn the_art_sockets_cover_every_station() {
        let (s, shadowed) = art();
        let hub = HubData::embedded();
        for st in &hub.stations {
            assert!(s.station(&st.id).is_some(), "STATION_{}", st.id);
            assert!(s.cam(&st.id).is_some(), "CAM_{}", st.id);
        }
        assert_eq!(s.spawn_pads().len(), hub.visitors.pads);
        assert!(s.get("HATCH_drop_pod").is_some());
        let boot = s.get("BOOT_CAM").unwrap();
        assert!(boot.forward.z > 0.95 && boot.forward.y > 0.0 && (boot.pos.y - 1.15).abs() < 0.05, "{boot:?}");
        assert!(matches!(boot.fov, Some(Fov::Horizontal(_))));
        assert!(s.cam("pilot_seat").unwrap().forward.y < -0.2, "tilted down onto the flight console");
        let locker = s.station("locker").unwrap();
        assert!(
            locker.interact.is_some_and(|p| p.distance(locker.pos) > 0.5),
            "F aims at the locker, Rain stands on the pad"
        );
        assert_eq!(shadowed.len(), 2, "two shadowed lights: {shadowed:?}");
        assert!(shadowed.iter().any(|n| n == "LIGHT_lounge_main") && shadowed.iter().any(|n| n == "LIGHT_locker_key"));
    }

    /// The art's collision loads as a level, and Rain stands up from the pilot seat onto a floor.
    #[test]
    fn the_art_collision_is_a_level() {
        let root = crate::config::assets_root();
        let Some((sockets, _, level)) = load(root) else {
            panic!("the art's ship should be in the checkout (git lfs pull?)");
        };
        assert!(level.world.brushes.len() > 100);
        let seat = sockets.station("pilot_seat").unwrap().pos;
        let down = level.world.trace_box(seat + Vec3::Y * 1.0, seat - Vec3::Y * 0.5, Vec3::new(0.3, 0.1, 0.3));
        assert!(down.hit() && down.end.y > -0.2 && down.end.y < 0.4, "a deck under the pilot seat: {:?}", down.end);
        // The aisle runs clear from the cockpit's doorway to the hold.
        let half = Vec3::new(0.3, 0.8, 0.3);
        let at = |z: f32| Vec3::new(0.0, 0.95, z);
        assert!(!level.world.trace_box(at(-7.0), at(-21.0), half).hit(), "down the aisle");
    }

    #[test]
    fn light_names_match_with_blender_suffixes() {
        let names = vec!["LIGHT_lounge_main".to_string()];
        assert!(named(Some(&Name::new("LIGHT_lounge_main.001")), None, &names));
        assert!(named(None, Some(&Name::new("LIGHT_lounge_main")), &names));
        assert!(!named(Some(&Name::new("LIGHT_lounge_lamp")), None, &names));
    }
}
