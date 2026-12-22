//! The ship hub (DIRECTION_LOG 22 and 23, `art/briefs/ship_hub/LAYOUT.md` v3): the menu is Rain's ship.
//!
//! **On hold (DIRECTION_LOG 27):** off by default ([`enabled`]: `hub.ron` `enabled`, or `--hub` for a run). Off, none of
//! its plugins are added and the old 2D menu (`crate::menu`) is the menu; the code stays, compiled and tested.
//!
//! - [`ShipView`]: the ship is on screen in the menu (`AppState::MainMenu`) and in a match's lobby, where friends
//!   visit the host's ship ([`visitors`]); leaving it for the match plays the launch ([`pod`]).
//! - [`ship`]: the scene while it is shown: the art's ship ([`art`]:
//!   `maps/ship/ship_interior.glb`, its `sockets.json` and `collision.json`) or, while that is missing, the
//!   [`greybox`] (`maps/ship/ship_greybox.ron`); the suns and room lights, the ship and sky cameras.
//! - [`sky`]: the planet, the moons, the twin suns and the stars, as shader spheres on the sky layer.
//! - [`player`]: the boot view in the pilot seat, walking (the match's controller), F at the stations, the camera
//!   between framings, the ESC hint and the F prompt.
//! - [`console`]: the ship console, the menu while the hub is on; [`route`]: its routing (ESC anywhere, F at a
//!   station).
//! - [`maps`]: the map registry PLAY reads (`data/maps.ron` and `data/maps_*.ron`).
//! - [`hatch`]: the climb down the belly hatch into the pod as a launch begins.
//! - [`pod`]: the drop-pod launch that hides the map load.
//! - [`practice`]: the practice lane in the hold: the gun on the table, the board it marks.
//! - [`visitors`]: friends in the host's ship during the lobby: their replicated poses, drawn walking.
//! - [`data`]: `data/hub.ron`, every number of the hub.

pub mod art;
pub mod console;
pub mod data;
pub mod greybox;
pub mod hatch;
pub mod launch;
pub mod maps;
pub mod player;
pub mod pod;
pub mod practice;
pub mod route;
pub mod screens;
pub mod ship;
pub mod sky;
pub mod visitors;

use crate::AppState;
use bevy::prelude::*;
use vetf_net::{MatchPhase, MatchState};

/// The 3D ship hub is the menu this run: `--hub`, or `hub.ron` `enabled` (DIRECTION_LOG 27: off for now; the old 2D
/// menu, `crate::menu`, is the menu then, and none of the hub's plugins are added).
pub fn enabled(cli: &crate::config::Cli) -> bool {
    cli.hub || data::HubData::load().enabled
}

/// The ship's own render layer (its meshes, its lights, its camera): in a lobby the match's map is loaded too, and
/// neither may see the other.
pub const SHIP_LAYER: usize = 26;

/// Whether the ship is on screen: the menu, or a match's lobby (the host's ship, friends walking it).
#[derive(Resource, Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct ShipView {
    pub shown: bool,
    /// The ship is the lobby of a match (`MatchPhase::Lobby`): stations open the match's screens, not the console.
    pub lobby: bool,
}

/// The ship appears or goes (a lobby's ship and the menu's are separate showings).
#[derive(Message, Debug, Clone, Copy, PartialEq, Eq)]
pub enum ShipEdge {
    Shown { lobby: bool },
    Hidden { was_lobby: bool },
}

/// What the ship view should be: shown in the menu and in a match's lobby. A host creating a lobby keeps its own
/// ship on screen while its server starts (`hosting`), so CREATE LOBBY goes from the menu's ship to the lobby's with
/// no connecting screen between.
pub fn ship_view_for(state: AppState, in_lobby: bool, hosting: bool) -> ShipView {
    let lobby = state == AppState::InGame && in_lobby;
    let creating = state == AppState::Connecting && in_lobby && hosting;
    ShipView { shown: state == AppState::MainMenu || lobby || creating, lobby }
}

/// The edges from one view to the next: a change of showing hides the old ship before the new one shows.
pub fn ship_edges(from: ShipView, to: ShipView) -> Vec<ShipEdge> {
    let mut out = Vec::new();
    if from == to {
        return out;
    }
    if from.shown {
        out.push(ShipEdge::Hidden { was_lobby: from.lobby });
    }
    if to.shown {
        out.push(ShipEdge::Shown { lobby: to.lobby });
    }
    out
}

/// Run condition: the ship is on screen.
pub fn ship_shown(view: Res<ShipView>) -> bool {
    view.shown
}

#[allow(clippy::too_many_arguments)]
fn follow_ship_view(
    state: Res<State<AppState>>,
    session: Res<crate::net::Session>,
    cli: Res<crate::config::Cli>,
    (hub, time): (Res<data::HubData>, Res<Time>),
    matches: Query<&MatchState>,
    climb: Option<ResMut<hatch::HatchClimb>>,
    mut view: ResMut<ShipView>,
    mut edges: MessageWriter<ShipEdge>,
    mut commands: Commands,
) {
    use crate::net::Role;
    let in_lobby = matches.iter().any(|m| m.phase == MatchPhase::Lobby);
    let hosting = session.role == Role::Host;
    let want = ship_view_for(*state.get(), in_lobby, hosting);
    // Leaving the ship for a launch: Rain climbs down the hatch first, the ship held on screen until she is down.
    match climb {
        Some(mut c) => {
            c.t += time.delta_secs();
            if !want.shown && !hatch::climb_frame(&hub.hatch, c.t).done {
                return;
            }
            commands.remove_resource::<hatch::HatchClimb>();
        }
        None => {
            let leaving = view.shown && !want.shown;
            let launch =
                pod::launches(*state.get(), view.lobby, in_lobby) && !cli.automated() && session.role != Role::Offline;
            if leaving && launch && hatch::climbs(view.lobby, hosting) {
                commands.insert_resource(hatch::HatchClimb::default());
                return;
            }
        }
    }
    for e in ship_edges(*view, want) {
        edges.write(e);
    }
    if *view != want {
        *view = want;
    }
}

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
            .insert_resource(maps::MapRegistry::load_shown())
            .insert_resource(sockets)
            .insert_resource(source)
            .insert_resource(screens)
            .insert_resource(player::ShipLevel(std::sync::Arc::new(level)))
            .insert_resource(ShipGreybox(greybox))
            .init_resource::<route::ConsoleState>()
            .init_resource::<ShipView>()
            .add_message::<ShipEdge>()
            .configure_sets(Update, (HubSet::Scene, HubSet::Input, HubSet::Camera, HubSet::Ui).chain())
            .add_systems(Update, follow_ship_view.in_set(HubSet::Scene).before(ShipEdges))
            .add_systems(
                Update,
                hide_connecting.in_set(HubSet::Scene).after(ShipEdges).run_if(in_state(AppState::Connecting)),
            )
            .configure_sets(Update, ShipEdges.in_set(HubSet::Scene))
            // After the menu's keyboard (ESC opens or closes the console there) and before the screens draw.
            .configure_sets(Update, HubSet::Input.after(crate::screens::EscSystems::Base));
        sky::plugin(app);
        ship::plugin(app);
        player::plugin(app);
        pod::plugin(app);
        hatch::plugin(app);
        practice::plugin(app);
        launch::plugin(app);
        visitors::plugin(app);
        app.add_systems(OnExit(AppState::MainMenu), |mut console: ResMut<route::ConsoleState>| console.close());
    }
}

/// While the ship stays on screen through the connection (a host creating its lobby), the connecting screen stays
/// hidden under it.
fn hide_connecting(view: Res<ShipView>, mut roots: Query<(&DespawnOnExit<AppState>, &mut Visibility), With<Node>>) {
    let want = if view.shown { Visibility::Hidden } else { Visibility::Inherited };
    for (scope, mut vis) in &mut roots {
        if scope.0 == AppState::Connecting {
            vis.set_if_neq(want);
        }
    }
}

/// The systems that answer [`ShipEdge`]s (after the view is followed).
#[derive(SystemSet, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ShipEdges;

/// Every entity of a showing of the ship (despawned when it goes).
#[derive(Component, Debug, Clone, Copy)]
pub struct ShipScene;

#[cfg(test)]
mod tests {
    use super::*;

    /// The ship shows in the menu and in a match's lobby; menu to lobby goes through the connecting screen for a join
    /// but not for the host's CREATE LOBBY (its ship stays), and a lobby back to the menu (LEAVE) is a new showing.
    #[test]
    fn the_ship_shows_in_the_menu_and_the_lobby() {
        let menu = ship_view_for(AppState::MainMenu, false, false);
        let lobby = ship_view_for(AppState::InGame, true, false);
        let live = ship_view_for(AppState::InGame, false, true);
        let connecting = ship_view_for(AppState::Connecting, true, false);
        assert_eq!((menu.shown, menu.lobby), (true, false));
        assert_eq!((lobby.shown, lobby.lobby), (true, true));
        assert!(!live.shown && !connecting.shown);
        assert_eq!(ship_edges(menu, connecting), [ShipEdge::Hidden { was_lobby: false }]);
        assert_eq!(ship_edges(connecting, lobby), [ShipEdge::Shown { lobby: true }]);
        // CREATE LOBBY: the menu's ship stays through the connection, then the lobby's shows in its place.
        let creating = ship_view_for(AppState::Connecting, true, true);
        assert_eq!(creating, menu, "no connecting screen");
        assert!(!ship_view_for(AppState::Connecting, false, true).shown, "hosting a match (no lobby) launches");
        assert_eq!(
            ship_edges(creating, ship_view_for(AppState::InGame, true, true)),
            [ShipEdge::Hidden { was_lobby: false }, ShipEdge::Shown { lobby: true }]
        );
        assert_eq!(ship_edges(lobby, live), [ShipEdge::Hidden { was_lobby: true }], "START: the launch");
        assert_eq!(ship_edges(live, lobby), [ShipEdge::Shown { lobby: true }], "the match ends: back in the ship");
        assert_eq!(
            ship_edges(lobby, ship_view_for(AppState::MainMenu, false, false)),
            [ShipEdge::Hidden { was_lobby: true }, ShipEdge::Shown { lobby: false }],
            "LEAVE: back to your own ship"
        );
        assert!(ship_edges(menu, menu).is_empty());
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
