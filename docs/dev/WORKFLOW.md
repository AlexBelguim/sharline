# Development workflow

The short version is `AGENTS.md` at the repo root. This page says why the loop is shaped as it is.

## Three speeds

1. **Data, no build** (seconds): map sector files, prefabs, a map's lighting, capture shots, kit catalog, gameplay
   numbers read at run time. Check with `node tools/dev.mjs check <map>`; look with `view` / `capture`.
2. **One crate** (15-30 s): a Rust change in the game crate or one map's art crate, `node tools/dev.mjs build`.
3. **The sim or a shared crate** (20-70 s): `vetf_sim`, `vetf_art`, or a data file they embed
   (`include_str!`): every crate above rebuilds.

Work at the fastest speed the change allows: if a change could be data, make it data.

## Commands

All in `tools/dev.mjs` (`scripts\*.cmd` on Windows): `build`, `run`, `view`, `capture`, `check`, `index`, `test`,
`bench`, `where`. Cargo runs through the build queue (`tools/build_queue.mjs`, one cargo at a time on this PC) and the
host agent's CPU slot; the game through the GPU slot. `VETF_NO_QUEUE=1` skips both on a machine without them.

## Parallel agents

- One target folder per agent or worktree (`VETF_TARGET`), so builds do not block on each other's lock.
- Prefer a worktree (`git worktree add`) when the main tree has other agents' half-done edits that do not compile.
- One agent per sector file; new content in a new sector file. Map data has no central registry: a data map is found
  by its folder, a prefab by its file, a sector by its file name.
- Generated files (`game/index/`) are ignored by git; regenerate instead of committing them.

## Tests

- `node tools/dev.mjs test <crate> [filter]`: the crate you changed. Map crates: `vetf_map_<map>` and
  `vetf_map_<map>_art`; slow map tests with `--slow`.
- Map data: `node tools/dev.mjs check <map>` before tests; `cargo test -p vetf_sim build_mode` covers the
  document, prefabs and data maps; `cargo test -p vetf_maps` the map registry.
