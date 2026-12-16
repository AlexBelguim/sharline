# Build profiles and build times

| Profile | Command | For |
|---|---|---|
| `dev` | `node tools/dev.mjs build` | everyday work: deps optimized, game crates opt-level 1, live reload on (`dev-reload`) |
| `playtest` | `node tools/dev.mjs build --profile playtest` | an optimized game that rebuilds in seconds: playtests, profiling on this PC |
| `release` | `node tools/dev.mjs build --profile release` | what ships; unchanged |

`playtest` inherits `release` (same opt-level, no debug assertions) but compiles the workspace's own crates
incrementally in 256 codegen units (dependencies: 16 units, not incremental). Its code can be a little slower than
`release` (fewer cross-unit optimizations): measure performance on `release` when it matters.

## Measured (16 Dec 2026, this PC, `val_etf`, other agents' builds sometimes running)

Seconds, from `node tools/dev.mjs bench` (`tools/build_bench.mjs`; results in `tools/build_bench/*.json`). Each
scenario touches one file (its time stamp only) and rebuilds.

| Change | dev | playtest | release |
|---|---|---|---|
| clean build | 628 | 472 | 796 |
| nothing | 5.9 | 0.7 | 5.9 |
| a game-crate file (`val_etf`) | 14.8 | 28.4 | 423 |
| a map's art crate | 18.4 | 30.1 | 391 |
| the sim (`vetf_sim`: every crate above it) | 21.0 | 48.0 | - |
| `data/lighting.ron` (embedded by `vetf_art`) | 15.3 | 71.5 | - |
| `data/movement.ron` (embedded by `vetf_sim`) | 20.6 | - | - |
| a map sector file | 0.8 (nothing rebuilt) | - | - |

A playtest build after a code change is about 15 times faster than a release build (28 s against 7 min).

## What rebuilds what

- Map sector files, prefabs, `maps/<map>/lighting.ron`, `map.ron`, capture shots, the kit catalog, `map_check.ron`:
  read at run time, nothing rebuilds.
- Files under `game/assets/data/` that a crate embeds with `include_str!` (the built-in fallback copies: the
  gameplay files of `vetf_sim::data`, `lighting.ron` in `vetf_art`, ...): cargo tracks them, so editing one rebuilds
  that crate and everything above it, although the game reads the file from disk at run time anyway. A possible next
  step (not done): embed only in `release` builds, behind a feature, and read from disk otherwise.
- The checks and the index (`map_check`, `dev_index`, `kit_check`) are small binaries in `vetf_maps` without the
  renderer: they run in well under a second for most maps.

## Not done, and why

- Bevy `dynamic_linking`: not turned on. It changes how every crate links and is a known source of Windows link
  failures with many workspace crates; worth a trial on its own branch.
- sccache: not installed; with one machine and incremental builds it mostly helps clean builds.
- The 5.9 s "nothing changed" in `dev` and `release` (0.7 s in `playtest`): not investigated.
