# AGENTS.md: how to work on VAL ETF fast

Read `CLAUDE.md` first (the hard rules, who owns what, commit rules). This page is the short way to get things done;
`docs/dev/` has one page per system.

## The loop in one screen

| I want to | Run (from the repo root) | Rebuilds Rust? |
|---|---|---|
| see a map, fly round it, inspect things | `node tools/dev.mjs view <map> [--camera c] [--sector s]` | no (needs a built exe) |
| pictures of every named camera, then exit | `node tools/dev.mjs view <map> --capture-all` | no |
| the map's standard capture shots | `node tools/dev.mjs capture <map>` | no |
| check a map (errors and warnings, by sector file and item id) | `node tools/dev.mjs check <map>` | only the small check tool |
| find a kit piece, prop or prefab with its size | `node tools/dev.mjs index` then open `game/index/catalog.html` or read `game/index/*.json` | only the small index tool |
| build the game for development | `node tools/dev.mjs build` | yes (dev profile, live reload on) |
| an optimized build that rebuilds in ~30 s | `node tools/dev.mjs build --profile playtest` | yes |
| targeted tests | `node tools/dev.mjs test vetf_sim build_mode` | yes |
| what exe and target folder are used | `node tools/dev.mjs where` | no |

Every cargo command in `tools/dev.mjs` goes through the build queue and the host agent's CPU slot; every game run through
the GPU slot. Set `VETF_TARGET` to your own target folder (one per agent or worktree) so builds never fight over a lock.
Windows shortcuts: `scripts\*.cmd` (same commands).

## Change a map without touching Rust

A map's editable content is data under `game/assets/maps/<map>/`:

- `dressing/*.ron`: **sector files** (one per area: `warehouse.ron`, `yard.ron`, ...). Kit pieces, blockouts, props,
  prefab instances, lights, spawns, extracts, loot spots, markers, zones, decals. Merged in name order; every id unique
  across the map. See `docs/dev/MAP_DATA.md`.
- `prefabs/*.ron`: the map's own prefabs (the shared library is `game/assets/prefabs/`).
- `lighting.ron`: the map's own lighting (a partial override of `data/lighting.ron`), `docs/dev/MATERIALS.md`.
- `map.ron`: only for **data maps** (a map with no Rust at all, like `dev_yard` and `lookdev`).
- `game/assets/data/capture/<map>.ron`: the named cameras (capture shots and viewer teleports).

With the viewer open (`dev` build), saving any of these files shows the change in about a second, the camera where it
was. A broken file keeps the last good version on screen and says which file and why in the log.

Example task: *"redesign the warehouse, add an office, furnish it, change the lighting, show me pictures"*:

1. `node tools/dev.mjs index` and search `game/index/prefabs.json` / `kit.json` for `office`, `rack`, `desk` (sizes in metres).
2. Edit `game/assets/maps/<map>/dressing/warehouse.ron`: add `prefabs: [(id: "wh_office", prefab: "office_small",
   position: [x, y, 0], yaw_deg: 90)]`, move kit pieces, add `lights:`.
3. `node tools/dev.mjs check <map>`: fix what it names (sector file + item id).
4. `node tools/dev.mjs view <map> --sector warehouse` to look; `--capture-all` for pictures
   (`art/mocks/capture/<map>/viewer/`).
5. Tune `game/assets/maps/<map>/lighting.ron`; look again.

## Where things are

| Area | Files |
|---|---|
| Rust workspace | `game/` (crates: `vetf_sim` sim + map data, `vetf_art` shared art, `val_etf` the game, `vetf_net`, `vetf_maps`, `crates/maps/<map>/{sim,art}`) |
| Map data format, prefabs, data maps | `game/crates/vetf_sim/src/build_mode/` (`mod.rs` the document, `prefab.rs`, `scene.rs` lights/markers/zones, `layer.rs` sector loading), `.../maps/data_map.rs` |
| Map checks | `vetf_sim/src/kit/check.rs` (kit), `vetf_sim/src/build_mode/scene_check.rs` (scene, walkability), `vetf_maps/src/bin/map_check.rs` |
| Viewer | `val_etf/src/viewer.rs`, `viewer/inspect.rs`, `viewer/overlay.rs` |
| Live reload | `val_etf/src/dev_reload.rs` (+ `scope.rs`, `watch.rs`) |
| Kit catalog (placeable pieces) | `game/assets/data/kit/*.ron` (`design/systems/MAP_KIT.md`) |
| Builder (in-game editor, F8) | `val_etf/src/build_*.rs` (`design/systems/BUILDER_MODE.md`) |
| Gameplay numbers | `game/assets/data/*.ron` (never hard-coded) |

## Rules that save time

- Do not run a full workspace build to check a data change: `check` and `view` cover it.
- `cargo test -p <crate>` for the crate you touched; map crates: `-p vetf_map_<map>` / `-p vetf_map_<map>_art`.
- Editing a file under `game/assets/data/` that a crate embeds (`include_str!`) rebuilds that crate and everything above it;
  map sector files, prefabs, map lighting and capture shots are read at run time and rebuild nothing.
- One agent per sector file at a time; new content goes in a new sector file rather than a shared one.
- Commit only your own paths: `git commit -m "..." -- <paths>`.
- The user does the playtesting: pictures (capture, `--capture-all`) are fine, play sessions are theirs.
