//! The ship hub (DIRECTION_LOG 22 and 23, `art/briefs/ship_hub/LAYOUT.md` v3): the menu is Rain's ship.
//!
//! - [`ship`]: the scene while the menu is up (`AppState::MainMenu`): the art's `maps/ship/ship_interior.glb` or the
//!   [`greybox`] (`maps/ship/ship_greybox.ron`, also the collision and the sockets), the suns and room lights, the
//!   ship and sky cameras.
//! - [`sky`]: the planet, the moons, the twin suns and the stars, as shader spheres on the sky layer.
//! - [`player`]: the boot view in the pilot seat, walking (the match's controller), F at the stations, the camera
//!   between framings, the ESC hint and the F prompt.
//! - [`route`]: the console's routing (ESC anywhere, F at a station). The console itself is the menu (`menu`).
//! - [`maps`]: the map registry PLAY reads (`data/maps.ron` and `data/maps_*.ron`).
//! - [`pod`]: the drop-pod launch that hides the map load.
//! - [`visitors`]: the plan for friends walking your ship (not built yet).
//! - [`data`]: `data/hub.ron`, every number of the hub.

pub mod data;
pub mod greybox;
pub mod maps;
pub mod player;
pub mod pod;
pub mod route;
pub mod ship;
pub mod sky;
pub mod visitors;

use crate::AppState;
use bevy::prelude::*;

/// The hub's frame: the scene's upkeep, input, the camera, then the overlays.
#[derive(SystemSet, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum HubSet {
    Scene,
    Input,
    Camera,
    Ui,
}

pub struct HubPlugin;

impl Plugin for HubPlugin {
    fn build(&self, app: &mut App) {
        let greybox = greybox::Greybox::load();
        app.insert_resource(data::HubData::load())
            .insert_resource(maps::MapRegistry::load())
            .insert_resource(greybox.sockets())
            .insert_resource(ShipGreybox(greybox))
            .init_resource::<route::ConsoleState>()
            .configure_sets(Update, (HubSet::Scene, HubSet::Input, HubSet::Camera, HubSet::Ui).chain())
            // After the menu's keyboard (ESC opens or closes the console there) and before the screens draw.
            .configure_sets(Update, HubSet::Input.after(crate::screens::EscSystems::Base));
        sky::plugin(app);
        ship::plugin(app);
        player::plugin(app);
        pod::plugin(app);
        app.add_systems(OnExit(AppState::MainMenu), |mut console: ResMut<route::ConsoleState>| console.close());
    }
}

/// The greybox as loaded (collision, and the drawing while there is no glb).
#[derive(Resource, Debug, Clone)]
pub struct ShipGreybox(pub greybox::Greybox);

#[allow(dead_code)] // the console (menu) uses it next
/// The seat whose console ESC frames (Rain sits at a station with a tab: the pilot seat), if any.
pub fn esc_seat(hub: &data::HubData, player: Option<&player::HubPlayer>) -> Option<usize> {
    match player?.view {
        player::HubView::Seated(s) => hub.stations.get(s).filter(|st| st.tab.is_some()).map(|_| s),
        player::HubView::Walking => None,
    }
}
