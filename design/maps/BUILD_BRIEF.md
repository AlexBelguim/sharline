# Building the six new maps: the shared brief

Six agents build six maps at the same time, in one shared checkout (`F:\git\val etf`). Each agent owns one map. This
brief applies to all six; each agent's prompt names its map.

| Map id (MAP_ID) | Name | Design folder |
|---|---|---|
| `hollow_sun` | HOLLOW SUN | `design/maps/canyon_reactor/` |
| `plumb_line` | PLUMB LINE | `design/maps/tether_base/` |
| `hullfall` | HULLFALL | `design/maps/colony_wreck/` |
| `rimewell` | RIMEWELL | `design/maps/ice_station/` |
| `opaline` | OPALINE | `design/maps/cruise_liner/` |
| `lantern_reef` | LANTERN REEF | `design/maps/deep_city/` |

The names follow `design/systems/CANON.md`'s recommendations. The user hasn't answered its questions yet (form 2),
so keep names in one place (MAP_ID, one display-name const) so a rename is one edit.

## Read first
- `CLAUDE.md` (repo root) and `art/DIRECTION_LOG.md`, especially 48 (ink-and-cel), 52 (the user's answers for these
  maps) and 41-45. DIRECTION_LOG overrides everything.
- Your map's `MAP.md`, `plan.png` and `section.png`, plus `design/systems/CANON.md` (names, your map's boss and machines)
  and `design/systems/CONTAINERS.md` (your map's three containers, already modelled in
  `game/crates/val_etf/src/harbour/containers.rs`).
- Harbour Yard is the worked example of a finished map, so copy its structure:
  - layout and collision: `game/crates/vetf_sim/src/maps/harbour_yard.rs` (brushes carry a `Role`, a `HarbourArt`
    list of pieces for the art, scripted movers in `crane`);
  - art: `game/crates/val_etf/src/harbour/` (`mesh::ArtMesh`, `Paint`, `kit`, `props`, `sky`, `water`,
    `surroundings`, the cel material);
  - shared helpers in `game/crates/vetf_sim/src/maps/mod.rs` (`Builder`, `Rect`, `WallDef`, `Opening`, `FloorPlan`,
    `design()`, and `test_util` for spawn and walk tests).

## Files you own (only these)
- `game/crates/vetf_sim/src/maps/new_maps/<id>.rs`. You may turn it into `<id>.rs` plus a `<id>/` folder of
  submodules.
- `game/crates/val_etf/src/new_maps/<id>/` (the folder; `mod.rs` is already a stub).
- `game/assets/data/new_maps/<id>.ron` (create it) for your map's numbers: timers, vent clocks, mover speeds,
  extract rules. Embed it from your own module (`include_str!`). Every gameplay number lives in data.
- `art/mocks/maps/<id>/` for your preview pictures.
- `design/maps/<folder>/BUILD_NOTES.md`: your running notes and final report.
- A scratch folder of your own under `C:\Users\alexw\AppData\Local\Temp\claude\s\037412368932\scratchpad\maps\<id>\`.

The stubs are already wired in, so you never need to touch the shared files:
- `vetf_sim::maps::by_name` falls through to `new_maps::by_name`, which calls your `build()`. Return `Some(level)`
  once it builds; the level's `name` must be your MAP_ID.
- `vetf_sim::maps::scripted_at` calls your `scripted_at(tick, hz)` for movers.
- `val_etf` adds your `Art` plugin. Make your `draws_own_art(name)` return `name == MAP_ID` once your art draws the
  map, so the grey collision boxes aren't drawn under it.

**Do not edit anything else.** That includes `maps/mod.rs`, `new_maps/mod.rs` (both crates), `harbour/`, `render.rs`,
`main.rs`, `maps.ron`, `Paint`, shaders, other maps and other agents' files. Five other agents are editing next to
you, and earlier sessions' work in the tree is uncommitted.
- Use anything that is already `pub` in `harbour/` and `maps/mod.rs`. If you need something private, copy it into
  your own folder with a comment saying where it came from.
- If you need a new paint colour, a shared helper made public, a lobby card or anything else outside your files,
  write it under "Requests for the coordinator" in your BUILD_NOTES.md. The coordinator adds those at the end. Until
  then, use the nearest existing `Paint`.

## What to build, in this order
Finish each step to a loadable, test-green state before starting the next, and log it in BUILD_NOTES.md.
1. **Layout and collision (vetf_sim).** The playable space from MAP.md: ground and terrain, buildings with doors and
   windows, the main routes, cover, layer changes (ramps, ladders, lifts, ziplines; per CANON's recommendation, every
   layer change needs one), map bounds, and team spawns for TDM/FFA (at least 10 per side). Put the extraction
   features in as data the extraction code can read later: insertion points, extracts, the boss's spawn and patrol
   points, machine spawn zones and container spots (use CONTAINERS.md ids). Look at `maps/extraction` for what
   already exists.

   Tests:
   - every spawn is grounded and can walk away;
   - the main routes can be walked with the real controller;
   - every layer change can be climbed;
   - no spawn is inside a brush;
   - the map fits its stated size.
2. **Art (val_etf), in ink and cel like Harbour Yard.**
   - A kit that models each brush role in exactly its box, so what you see is what you stand on.
   - The map's own props, and its sky, water or atmosphere.
   - Surroundings beyond the playable bounds that sell the place.
   - Use the map's three containers from `harbour::containers` at the container spots.

   Tests: no faces fight (copy Harbour's `fighting_faces` check); the triangle budget per chunk holds.
3. **One signature system**, the map's main idea from MAP.md, built as data with tests:

   | Map | Signature system |
   |---|---|
   | HOLLOW SUN | the vent clock that swaps routes |
   | PLUMB LINE | the climber on its timetable |
   | HULLFALL | the Bow settling |
   | RIMEWELL | the whiteout and station power |
   | OPALINE | the list and the power switch |
   | LANTERN REEF | the breach (M13) |

   Movers go through `scripted_at` like Harbour's crane, so prediction and rollback stay exact. If the system needs
   netcode or shared state you don't own, build the pure, tested sim part and write the hookup under "Requests for
   the coordinator".

Large maps: keep the first pass to the playable core MAP.md marks as most important, built well. Note what you left
for later; don't half-build everything.

## Pictures
The user does all playtesting: never launch the game or take game screenshots. Offline previews are wanted:
- export your art meshes the way Harbour does (`export_harbour_preview`, an ignored test with `HARBOUR_PREVIEW=<folder>`);
- render them headless with a copy of `...\scratchpad\hy\preview.html` and `shoot.py` (three.js in headless Chrome).
  Copy them into your own scratch folder; don't edit the originals.

Save these to `art/mocks/maps/<id>/`:
- `bird.png`: a bird's-eye view of the whole map;
- `views.png`: four or more player-height views of the key places;
- after step 1, a quick blockout picture.

## Rules
- **Heavy CPU work goes through the host agent:**
  `node F:/git/host-agent/tools/with-slot.mjs --cpu --label "<map> build" -- cargo test -p vetf_sim new_maps::<id>`
  The same applies to `cargo check` and `cargo build`. Six agents share one `game/target`, so expect waits for the
  build lock.
  - Prefer `cargo test -p vetf_sim <your tests>` and `cargo check -p val_etf --tests`.
  - Run the full workspace tests only at the end.
  - If another agent's half-finished edit breaks the build, wait and retry; never edit their files.
- `cargo fmt` only on your own files (`rustfmt <file>`), never `cargo fmt --all`.
- **Never commit, stage or run `git add`.** The user decides on commits.
- Keep the C: and F: drives in mind. F: has about 20 GB free; don't create a separate target folder.
- Original designs only. Don't copy any other game's map, asset or code.
- No exact ammo counters anywhere.

## The report
Finish with a short report: what you built (steps done), the tests and their results, the preview pictures, what you
left for later, and the requests for the coordinator. Put the same in BUILD_NOTES.md.
