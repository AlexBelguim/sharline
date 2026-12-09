//! The maps' shared art, out of the game crate so a map's art builds and tests without it (game/DESIGN_DELTAS.md,
//! "Crate layout"):
//!
//! - [`harbour`]: Harbour Yard's art and the kit every map draws with: [`harbour::mesh`] (`ArtMesh`), the paints
//!   ([`harbour::Paint`]; a map adds its own with [`harbour::PaintDef`]), the cel material, [`harbour::kit`],
//!   [`harbour::props`], [`harbour::sky`], [`harbour::water`], containers, cranes, traffic.
//! - The game types the maps' art plugins use, which `val_etf` re-exports where they were: [`AppState`],
//!   [`config::CurrentLevel`] and [`config::assets_root`], [`render::ViewCamera`] and the interior light's
//!   [`render::interior`] pieces, the lighting data ([`lighting`]) and capture mode's map states
//!   ([`capture::states`]).

pub mod config;
pub mod harbour;
pub mod kit;
pub mod lighting;
pub mod render;
pub mod terrain;

pub mod capture {
    //! Capture mode's map states (design/systems/CAPTURE_MODE.md): `val_etf`'s `capture` re-exports [`states`].
    pub mod states;
}

use bevy::prelude::*;

#[derive(States, Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum AppState {
    #[default]
    MainMenu,
    /// Waiting for the netcode handshake (joining) or for our player to appear.
    Connecting,
    InGame,
}
