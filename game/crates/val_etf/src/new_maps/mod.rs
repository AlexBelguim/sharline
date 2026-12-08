//! The new maps' art. Each map is its own crate (`game/crates/maps/<map>/art`, `vetf_map_<map>_art`) that one
//! build agent owns; this file only adds their plugins.

pub use vetf_map_harbour_front_art as harbour_front;
pub use vetf_map_hollow_sun_art as hollow_sun;
pub use vetf_map_plumb_line_art as plumb_line;
pub use vetf_map_hullfall_art as hullfall;
pub use vetf_map_rimewell_art as rimewell;
pub use vetf_map_opaline_art as opaline;
pub use vetf_map_lantern_reef_art as lantern_reef;

use bevy::prelude::*;

pub struct NewMapsPlugin;

impl Plugin for NewMapsPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins((harbour_front::Art, hollow_sun::Art, plumb_line::Art, hullfall::Art, rimewell::Art, opaline::Art, lantern_reef::Art));
    }
}

/// Whether a new map draws its own art (its brushes are collision only).
pub fn draws_own_art(name: &str) -> bool {
    harbour_front::draws_own_art(name) || hollow_sun::draws_own_art(name) || plumb_line::draws_own_art(name) || hullfall::draws_own_art(name) || rimewell::draws_own_art(name) || opaline::draws_own_art(name) || lantern_reef::draws_own_art(name)
}
