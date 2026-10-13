//! The gun range's modes (DIRECTION_LOG 35; `design/systems/RANGE_MODES.md`; DESIGN_DELTAS 86): stations where one
//! player runs a drill (target bots at a distance band with a behaviour, the AR and sniper modes, the Valorant-style
//! range round, gridshot, tracking, microflicks) and the grenade yard. The rules are `vetf_sim::drill`; the stations
//! are each map's in `range_stations.ron`, the numbers `range_modes.ron`.
//!
//! - [`host`]: the host runs every station (one replicated [`RangeStation`] each) and its targets (one replicated
//!   [`DrillTarget`] each), the menus' requests, the shots at targets (claims, checked like a player's), the owner's
//!   shot count, the drill's gun, and the grenade yard (throwables refilled, dummies hurt by every throwable).
//! - [`view`]: every client draws the targets (posed from their motion at the tick it sees others at) and the
//!   dummies' readouts.
//! - [`board`]: the holo scoreboards at the stations: two big numbers, a few metres ahead of the shooter.
//! - [`console`]: each station's console, drawn by the game: an angled screen with START and the options on it.
//! - [`menu`]: working a console (look at an item, F), the full station menu, the HUD's prompt, counter and results.

pub mod board;
pub mod console;
pub mod host;
pub mod menu;
pub mod view;

use crate::AppState;
use crate::config::Data;
use crate::net::{Role, Session};
use bevy::prelude::*;
use lightyear::prelude::*;
use std::sync::Arc;
use vetf_net::*;
use vetf_sim::drill::{RangeModesFile, StationDef, StationGeo, StationsFile};

pub struct RangePlugin;

impl Plugin for RangePlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(load_data())
            .init_resource::<RangeView>()
            .add_systems(Update, follow_map.run_if(in_state(AppState::InGame)))
            .add_systems(OnExit(AppState::InGame), |mut v: ResMut<RangeView>| *v = RangeView::default());
        host::plugin(app);
        view::plugin(app);
        board::plugin(app);
        console::plugin(app);
        menu::plugin(app);
    }
}

/// `range_modes.ron` and `range_stations.ron`.
#[derive(Resource, Clone)]
pub struct RangeData {
    pub modes: Arc<RangeModesFile>,
    pub stations: Arc<StationsFile>,
}

/// From the data folder (so they can be tuned without a rebuild), else the built-in copies.
fn load_data() -> RangeData {
    let dir = crate::config::assets_root().join("data");
    let modes = match std::fs::read_to_string(dir.join("range_modes.ron")).map(|t| RangeModesFile::parse(&t)) {
        Ok(Ok(m)) => m,
        Ok(Err(e)) => {
            error!("{e}; using the built-in copy");
            RangeModesFile::embedded()
        }
        Err(_) => RangeModesFile::embedded(),
    };
    let stations = match std::fs::read_to_string(dir.join("range_stations.ron")).map(|t| StationsFile::parse(&t)) {
        Ok(Ok(s)) => s,
        Ok(Err(e)) => {
            error!("{e}; using the built-in copy");
            StationsFile::embedded()
        }
        Err(_) => StationsFile::embedded(),
    };
    let (modes, stations) = match stations.check_drills(&modes) {
        Ok(()) => (modes, stations),
        Err(e) => {
            error!("{e}; using the built-in range data");
            (RangeModesFile::embedded(), StationsFile::embedded())
        }
    };
    RangeData { modes: Arc::new(modes), stations: Arc::new(stations) }
}

/// The match's map's stations as this client knows them (its own copy of `range_stations.ron`, in the map's order,
/// so a [`RangeStation`]'s index finds its definition and geometry).
#[derive(Resource, Default)]
pub struct RangeView {
    pub map: Option<String>,
    pub stations: Vec<(StationDef, StationGeo)>,
}

impl RangeView {
    pub fn get(&self, index: u16) -> Option<&(StationDef, StationGeo)> {
        self.stations.get(index as usize)
    }
}

/// Keep [`RangeView`] on the match's map.
fn follow_map(rdata: Res<RangeData>, matches: Query<&MatchState>, mut view: ResMut<RangeView>) {
    let map = matches.iter().next().map(|m| m.map.to_ascii_lowercase());
    if view.map == map {
        return;
    }
    let stations = map.as_deref().map_or(&[][..], |m| rdata.stations.for_map(m));
    *view = RangeView { map, stations: stations.iter().map(|s| (s.clone(), s.geo())).collect() };
}

/// The (fractional) host tick this client sees other players and the targets at: a joined client's interpolation
/// timeline, the host's own tick on the host. Shots claim at it (`client::fire_claims` takes the same), so a target
/// is drawn where a shot is checked against it.
pub fn view_tick(session: &Session, timeline: &LocalTimeline, interp: Option<&InterpolationTimeline>) -> f32 {
    match (&session.role, interp) {
        (Role::Client, Some(i)) if i.is_synced() => i.tick().0 as f32 + i.overstep().to_f32(),
        _ => timeline.tick().0 as f32,
    }
}

/// The session's tick rate.
pub fn tick_hz(data: &Data) -> u32 {
    data.net.tick_hz.max(1)
}
