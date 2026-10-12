# Vendored crates

- `bevy_world_serialization` 0.19.1 (MIT OR Apache-2.0, from crates.io), with one patch in
  `src/world_asset_spawner.rs` `set_instance_parent_sync`: a scene instance whose parent was despawned while it waited
  to spawn is dropped instead of panicking ("Entity despawned"), which crashed the game when a map was left mid-load.
  Remove the `[patch.crates-io]` entry in `game/Cargo.toml` and this folder once a Bevy release has the fix.
