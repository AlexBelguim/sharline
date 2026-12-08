//! The six new maps' art. Each map is one folder that one build agent owns; this file only adds their plugins.

pub mod harbour_front;
pub mod hollow_sun;
pub mod plumb_line;
pub mod hullfall;
pub mod rimewell;
pub mod opaline;
pub mod lantern_reef;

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
