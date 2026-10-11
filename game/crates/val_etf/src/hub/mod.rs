//! The ship hub (DIRECTION_LOG 22 and 23, `art/briefs/ship_hub/LAYOUT.md` v3): the menu is Rain's ship.
//!
//! - [`ship`]: the scene while the menu is up (`AppState::MainMenu`): the art's ship ([`art`]:
//!   `maps/ship/ship_interior.glb`, its `sockets.json` and `collision.json`) or, while that is missing, the
//!   [`greybox`] (`maps/ship/ship_greybox.ron`); the suns and room lights, the ship and sky cameras.
//! - [`sky`]: the planet, the moons, the twin suns and the stars, as shader spheres on the sky layer.
//! - [`player`]: the boot view in the pilot seat, walking (the match's controller), F at the stations, the camera
//!   between framings, the ESC hint and the F prompt.
//! - [`route`]: the console's routing (ESC anywhere, F at a station). The console itself is the menu (`menu`).
//! - [`maps`]: the map registry PLAY reads (`data/maps.ron` and `data/maps_*.ron`).
//! - [`pod`]: the drop-pod launch that hides the map load.
//! - [`visitors`]: the plan for friends walking your ship (not built yet).
//! - [`data`]: `data/hub.ron`, every number of the hub.

pub mod art;
pub mod data;
pub mod greybox;
pub mod launch;
pub mod maps;
pub mod player;
pub mod pod;
pub mod route;
pub mod screens;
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
        // The art's ship when it is there (the glb, its sockets and its collision), else the greybox.
        let greybox = greybox::Greybox::load();
        let root = crate::config::assets_root();
        let (sockets, source, level) = match art::load(root) {
            Some((sockets, shadowed, level)) => (sockets, art::ShipSource { glb: true, shadowed }, level),
            None => (greybox.sockets(), art::ShipSource { glb: false, shadowed: Vec::new() }, greybox.level()),
        };
        // The console draws onto the art's screens; with the greybox it draws over the view.
        let screens = if source.glb {
            match screens::glb_json(&root.join(art::SHIP_GLB)) {
                Ok(json) => screens::ShipScreens(screens::screens_from_gltf(&json)),
                Err(e) => {
                    error!("ship: cannot read the screens of {} ({e}); the console draws over the view", art::SHIP_GLB);
                    screens::ShipScreens::default()
                }
            }
        } else {
            screens::ShipScreens::default()
        };
        app.insert_resource(data::HubData::load())
            .insert_resource(maps::MapRegistry::load())
            .insert_resource(sockets)
            .insert_resource(source)
            .insert_resource(screens)
            .insert_resource(player::ShipLevel(std::sync::Arc::new(level)))
            .insert_resource(ShipGreybox(greybox))
            .init_resource::<route::ConsoleState>()
            .configure_sets(Update, (HubSet::Scene, HubSet::Input, HubSet::Camera, HubSet::Ui).chain())
            // After the menu's keyboard (ESC opens or closes the console there) and before the screens draw.
            .configure_sets(Update, HubSet::Input.after(crate::screens::EscSystems::Base));
        sky::plugin(app);
        ship::plugin(app);
        player::plugin(app);
        pod::plugin(app);
        launch::plugin(app);
        app.add_systems(OnExit(AppState::MainMenu), |mut console: ResMut<route::ConsoleState>| console.close());
    }
}

/// The greybox as loaded (collision, and the drawing while there is no glb).
#[derive(Resource, Debug, Clone)]
pub struct ShipGreybox(pub greybox::Greybox);

/// The station Rain is at, if it has a console tab: the seat she sits in (the pilot seat), or, walking, the nearest
/// station within F's reach of her eye. ESC opens the console there.
pub fn esc_near(
    hub: &data::HubData,
    player: Option<&player::HubPlayer>,
    sockets: &greybox::ShipSockets,
    reach_m: f32,
) -> Option<(usize, route::ConsoleTab)> {
    let player = player?;
    let with_tab = |s: usize| hub.stations.get(s).and_then(|st| st.tab).map(|t| (s, t));
    match player.view {
        player::HubView::Seated(s) => with_tab(s),
        player::HubView::Walking => {
            let eye = player.mv.eye_pos();
            hub.stations
                .iter()
                .enumerate()
                .filter(|(_, st)| st.tab.is_some())
                .filter_map(|(i, st)| sockets.station(&st.id).map(|p| (i, p.aim_point().distance(eye))))
                .filter(|(_, d)| *d <= reach_m)
                .min_by(|a, b| a.1.total_cmp(&b.1))
                .and_then(|(i, _)| with_tab(i))
        }
    }
}
