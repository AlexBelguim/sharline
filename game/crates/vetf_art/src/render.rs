//! The few render types the maps' art shares with the game (`val_etf`'s `render.rs` and `render/interior.rs` re-export
//! them): the view camera's marker, the level's sun and the interior light's system set.

use bevy::prelude::*;

/// The first-person camera.
#[derive(Component)]
pub struct ViewCamera;

pub mod interior {
    use bevy::prelude::*;

    /// The interior light's systems (`PostUpdate`, after transform propagation). Another writer of the camera's fog
    /// or the global ambient that runs in `PostUpdate` goes `.before(InteriorSystems)`.
    #[derive(SystemSet, Debug, Clone, PartialEq, Eq, Hash)]
    pub struct InteriorSystems;

    /// The level's sun and its outdoor brightness. While the view camera is inside an interior volume, the light's
    /// `illuminance` is this scaled by the volume's `sun`; outdoors it is this. A system that changes the sun's
    /// brightness (a time of day) writes this field.
    #[derive(Component, Debug, Clone, Copy, PartialEq)]
    pub struct LevelSun {
        pub outdoor_lux: f32,
    }

    /// The key a map's level name goes by in `interiors.ron`: the canonical id for a Showhome v3 or Wervik map
    /// (whichever of its names was picked), else the name in lower case.
    pub fn map_key(level: &str) -> String {
        vetf_sim::maps::showhome_v3::canonical_id(level)
            .or_else(|| vetf_sim::maps::wervik::by_name(level).map(|m| m.id))
            .map_or_else(|| level.trim().to_ascii_lowercase(), str::to_owned)
    }
}
