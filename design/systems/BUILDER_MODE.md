# Builder mode: one builder for the user and for agents (DIRECTION_LOG 55)

The builder works on every map. The user edits in the game (F8, host or solo). Agents propose changes as a data file;
the user accepts or rejects them item by item in the game. Code: `game/crates/vetf_sim/src/build_mode/` (the
engine-free core: documents, edits, proposals, collision, the check) and `game/crates/val_etf/src/build_*.rs` (the
in-game editor). Numbers: `game/assets/data/builder.ron` (palette, shapes, ghost colours, check rules) and
`game/assets/data/build_mode.ron` (snapping, camera, autosave).

## The layer files

Every map has an optional placements layer on top of its own geometry. With no file a map is exactly as its code or
its kit builds it.

| Map | The user's edits | Agents' proposal |
| --- | --- | --- |
| Code-built maps (Harbour Yard, the new maps, the ranges) | `game/assets/maps/<map>/placements.ron` | `game/assets/maps/<map>/placements.proposal.ron` |
| Showhome v3 (and the optimized core) | `game/assets/maps/showhome_v3/placements.editor.ron` (as before) | `game/assets/maps/showhome_v3/placements.proposal.ron` |
| ShowhomeFull | `game/assets/maps/showhome_full/placements.editor.ron` | `.../showhome_full/placements.proposal.ron` |
| Wervik maps | `game/assets/maps/<folder>/placements.editor.ron` | `.../<folder>/placements.proposal.ron` |
| Landfall Valley (`extraction`) | no layer yet (its own placements) | |

`<map>` is the map id in lowercase (`harbour_yard`, `hullfall`, `rimewell`...). A code-built map's layer is in that
map's design frame: x east, y north, z up, metres, **origin `[0, 0, 0]`** (the frame of `design/maps/` and of the map's
layout code). Never write into a map's `placements.ron` as an agent: that file is the user's. Agents write only
`placements.proposal.ron`.

The loot builder's file stays where it was: `game/assets/maps/<map>/loot.ron` (the LOOT tab edits it; Harbour Yard's
37 points live there). Loot spots in the layer are added to it when the host lays a match's loot.

## The file format

A layer is a build-mode placements document (RON). Every field but `schema` and `map_id` is optional; lists that are
empty can be left out. Lists `[x, y, z]` and tuples `(x, y, z)` both work.

```ron
(
    schema: 1,
    map_id: "harbour_yard",
    blockouts: [
        // a box of cover by the quay, turned 30 degrees
        (id: "blk_quay_cover_1", shape: "box", position: [52.0, 31.5, 0.0], dimensions_m: [3.0, 1.0, 1.2],
         yaw_deg: 30.0, paint: "concrete"),
        // a ramp up to the mezzanine: rises along its local +X
        (id: "blk_mezz_ramp", shape: "ramp", position: [24.0, 6.0, 0.0], dimensions_m: [6.0, 2.0, 3.3],
         yaw_deg: 90.0, paint: "metal"),
        // stairs: steps is required for stairs
        (id: "blk_stairs_w", shape: "stairs", steps: 9, position: [20.0, 10.0, 0.0], dimensions_m: [3.0, 1.5, 1.8]),
        (id: "blk_wall_1", shape: "wall", position: [40.0, 30.0, 0.0], dimensions_m: [4.0, 0.3, 3.0], paint: "brick"),
        (id: "blk_pillar", shape: "cylinder", sides: 12, position: [45.0, 30.0, 0.0], dimensions_m: [1.2, 1.2, 4.0]),
        (id: "blk_berm", shape: "wedge", position: [60.0, 40.0, 0.0], dimensions_m: [3.0, 6.0, 1.2], paint: "sand",
         tilt_deg: [0.0, 5.0], collides: true, locked: false, mode: "all"),
    ],
    // anything else a placements document holds works too:
    spawns: [ (id: "user_spawn_a1", position: [8.0, 35.0, 0.0], yaw_deg: 0.0, team: "A", mode: "tdm") ],
    player_clips: [ (id: "user_clip_1", min: [0.0, 0.0, 0.0], max: [1.0, 10.0, 6.0]) ],
    loot_spots: [ (id: "user_loot_1", position: [30.0, 20.0, 0.0], loot_table: "ground") ],
    instances: [ (id: "user_prop_1", prop_id: "<a props/catalog.json id>", position: [30.0, 22.0, 0.0]) ],
)
```

A blockout piece:

| Field | Meaning |
| --- | --- |
| `id` | Stable id, unique in the file. Proposals compare items by id. |
| `shape` | `"box"`, `"wall"`, `"ramp"`, `"stairs"`, `"wedge"` or `"cylinder"`. |
| `position` | The ground-centre pivot (design metres): the middle of the piece's bottom face. `z` is its bottom. |
| `dimensions_m` | Local X width, Y depth, Z height (all positive). |
| `yaw_deg` | Turn about the vertical, counter-clockwise seen from above; 0: local +X faces east. Default 0. |
| `tilt_deg` | Optional `[x, y]` local tilt in degrees, applied before the yaw. |
| `steps` | Stairs only, required: 2..=64 steps. |
| `sides` | Cylinder only: 3..=64 sides (default 12). |
| `paint` | A name from `builder.ron` `paints` (default `"grey"`): the colour and the material bullets meet. |
| `collides` | Default `true`; `false` makes a picture-only piece. |
| `locked` | Default `false`. A locked piece cannot be edited (unlock it first). |
| `mode` | Default `"all"`; `"tdm"`, `"ffa"`... is kept with the piece (authored maps filter by it). |

The shapes, each filling its `dimensions_m` box: **box** and **wall** (the same solid; two names for cover and walls),
**ramp** (a slope rising along local +X from the ground at -X), **stairs** (solid steps rising along local +X),
**wedge** (a gable: a ridge along local Y over the middle of X), **cylinder** (an upright prism; an ellipse when width
and depth differ). Collision is the same convex solids the renderer draws (stairs: one solid per step).

Paints (`builder.ron`): grey, white, dark, concrete, brick, wood, metal, sheet, sand, sage, teal, coral, accent.

## Proposals (agents)

A proposal is the **whole layer as you want it**: copy the user's file (or start from `schema: 1, map_id: ...` if
there is none) and change it. Every item is compared with the user's file by id:

- an id only in the proposal is **added** (green ghost in the game);
- an id in both with any field different is **changed** (yellow ghost where it would go);
- an id only in the user's file is **removed** (red ghost on it). So leaving an item out of the proposal proposes
  deleting it.

The user accepts or rejects each change (or all of them) in the builder's PROPOSALS panel. Accepted changes go into
the user's file when they save. A rejection is remembered for that exact proposed item: change the item and it shows
as pending again. For an authored map the user's file holds the whole kit layer (hundreds of props): copy it and
change only what you mean to.

## The agent loop

1. **Write a proposal**: `game/assets/maps/<map>/placements.proposal.ron` as above. New ids for new things; keep ids
   of what you change.
2. **Run the check** (no Bevy, a quick build):

   ```
   cd game && CARGO_TARGET_DIR=C:/vetf-target/<yours> node ../tools/build_queue.mjs --label "builder check" -- \
     node F:/git/host-agent/tools/with-slot.mjs --cpu --label "builder check" -- \
     cargo run -p vetf_sim --example builder_check -- harbour_yard
   ```

   It prints JSON: the layer's counts, the proposal's added / changed / removed / pending, and `diagnostics` (each
   with `severity`, `code`, `item_id`, `in_proposal`, `message`). Exit code 0: no errors; 1: errors; 2: the files
   could not be read. By default it checks the layer with your proposal's pending changes accepted; `--saved` checks
   the user's file alone. Rules (numbers and severities in `builder.ron` `check`):
   `spawn_overlap` (a piece takes up a spawn), `spawn_exit` (a piece closes a spawn's ways out),
   `floating` (nothing under any part of its bottom), `buried` (wholly inside the ground) and `sunk` (deeper than
   `buried_tolerance_m`, a warning), `outside_bounds`, `unknown_paint`, `invalid_document`, `spawn_unsafe` (a layer
   spawn marker with no ground or no room, a warning).
3. **Drop a capture job** with the proposal highlighted: `builder: (proposal: true)` in the job renders the map with
   the proposal's pending changes applied, added items green, changed yellow, removed red (the in-game ghosts).
   `panel: true` also shows the PROPOSALS panel over the picture. `base: "<path>"` (repo-relative or absolute)
   compares the proposal with another file instead of the user's `placements.ron` (for a test picture; nothing is
   written).

   ```ron
   (
       map: "harbour_yard",
       out: "art/mocks/builder",
       builder: (proposal: true, panel: true),
       shots: [
           // one change, framed by itself where nothing hides it, with an outline
           (name: "stairs", focus: (id: "blk_stairs_mid")),
           (name: "proposal_bird", bird: (yaw_deg: 20, pitch_deg: 55, bounds: ((36, 22, 0), (70, 40, 3)))),
       ],
   )
   ```

   A `focus` shot is the simplest way to look at one change: no camera numbers to guess. It finds a viewpoint from
   which the piece is in plain sight (rays past walls, roofs and containers), sized to about a third of the picture,
   and outlines the piece (`builder.ron` `frame`).

   Run it once (`val_etf.exe --capture job.ron`) or drop it into the capture server's folder
   (`design/systems/CAPTURE_MODE.md`). The placements files are opted into live reload: with a `dev-reload` build and
   `rerun_on_change: true`, the server takes the job again a moment after you save the proposal.
4. **Read the picture** (open the PNG), fix and repeat, then tell the user the proposal is ready: they open the
   builder (F8), go to PROPOSALS and accept or reject.

## In the game

- **F8** (host or solo) opens the builder on any map. On a code-built map it opens on the LOOT tab (the loot builder,
  as before; Harbour Yard's points and `loot.ron` load as they did); on Showhome v3, the Wervik maps and the fjord on
  the BUILD tab. The tab bar at the top left (or **F6**) switches BUILD / LOOT / PROPOSALS. LOOT is for code-built
  maps only (the kit maps keep their loot in their placements, edited on BUILD).
- **BUILD and PROPOSALS need a solo host** (no one else in the match): an edit rebuilds the map's collision on this
  machine only. LOOT works with others in, as before.
- **BUILD**: the hotbar, the browser (TAB) with a BLOCKOUT tab (box, wall, ramp, stairs, wedge, cylinder), the
  inspector (position, yaw, size, paint, steps / sides, collides), handles, undo / redo, Ctrl+S save.
  The `P` key (or the inspector's PAINT button) steps the selected piece's paint through the palette.
  **Ctrl+Shift+P** writes the selection (the selected item and those added with Ctrl+click) as a prefab of the map,
  `assets/maps/<map>/prefabs/<map>_selection_<n>.ron`, its origin under the items' middle; place it from a sector file
  (`docs/dev/MAP_DATA.md`). Foliage volumes are left out.
- **PROPOSALS**: the pending changes, each with ACCEPT / REJECT, plus ACCEPT ALL / REJECT ALL; their ghosts are in
  the scene (added green, changed yellow, removed red). Save to keep what you accepted.
- **LOOT**: the loot builder (as before): points, chances, groups, `loot.ron`.
- A saved layer loads with the map for everyone (host and clients read the same files; no network message carries
  it, so every player needs the same files).
