//! SHARD/LINE launcher: keeps friends' game installs up to date peer to peer and starts the game.
//!
//! One exe, two modes. On the publisher's PC (where the release private key exists) it builds, signs and
//! seeds releases; everywhere else it pulls signed releases from the publisher or from any friend whose
//! launcher is open, verifies every file, and starts the game. See `README.md` in this crate.
//!
//! - [`core`]: the headless launcher (network, discovery, updates, publishing), used by the GUI and tests.
//! - [`manifest`]: signed release manifests. [`install`]: the install folder. [`download`]: swarm fetching.
//! - [`gamedir`]: where the game is kept, and moving it.
//! - [`publish`]: the publisher's tools (cargo build, friend launcher zip).

pub mod account;
pub mod core;
pub mod download;
pub mod embedded;
pub mod gamedir;
pub mod icon;
pub mod install;
pub mod manifest;
pub mod proto;
pub mod publish;
pub mod rates;
pub mod selfupdate;
pub mod settings;
pub mod setup;
pub mod stage;
pub mod testutil;
pub mod version;
