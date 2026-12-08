# RIMEWELL: build notes

The build agent's running notes and final report (design/maps/BUILD_BRIEF.md). MAP_ID `rimewell`, display name
`RIMEWELL` (one const each in `vetf_sim::maps::new_maps::rimewell`). DIRECTION_LOG 52 applies: rime glass grows the
halo cores, station power wakes turrets that shoot everyone; no chill, no slower open-sky extracts in a storm, no
visible drop-pod trails.

## Files

| File | What |
|---|---|
| `game/crates/vetf_sim/src/maps/new_maps/rimewell.rs` | `build()`, `build_art()`, spawns, ziplines, bounds |
| `.../rimewell/ground.rs` | the height field: shelf, 12 m ice cliff, sea ice, ridge and saddle, knoll and its road, crevasses, pads; surfaces |
| `.../rimewell/layout.rs` | every building and cover piece as brushes tagged with a `Role` for the art |
| `.../rimewell/weather.rs` | the whiteout: a pure schedule from the raid seed |
| `.../rimewell/power.rs` | station power OFF / FULL from a log of breaker throws; X4; what the turrets read |
| `.../rimewell/ice.rs` | thin ice over the leads: panels, break, slush, refreeze |
| `.../rimewell/data.rs` | `game/assets/data/new_maps/rimewell.ron` |
| `.../rimewell/tests.rs` | 32 tests plus the ignored blockout exporter (`export_rimewell_blockout`) |
| `game/assets/data/new_maps/rimewell.ron` | every number: whiteout, power, turret, thin ice, insertion, extracts, KELVIN, machines, turret spots |
| `game/assets/maps/rimewell/loot.ron` | container and loose-loot spots (LOOT_SPAWNS.md format) |
| `game/crates/val_etf/src/new_maps/rimewell/` | the art (step 2) |
| `art/mocks/maps/rimewell/` | blockout.png, bird.png, views.png |

## Step 1: layout and collision (done, tests green)

- One height field at 2 m cells for the ground (960 x 800 m inside the bounds, 8 m margin): the shelf at z 12 with a
  gentle swell, the ice cliff (12 m) along a wavy line near y 600, the sea ice at z 0 north of it, two snow drifts down
  the cliff (x 116-170 and 636-694, the walk-up ramps), the ridge along the south with its saddle (X1, z 22) above the
  Met Garden, the Radar Knoll (a 52 degree cone, too steep to walk) with its road cut into it, five crevasses (floor z 6,
  tapering out at their ends so whoever falls in walks out) with snow bridges, and flat pads under every building.
- Buildings as brushes with roles: the Drill house on its base (floor 16, roof 24.4) with the derrick (to 47.5), the
  outside stairs to the roof and the flights to the monkey board (z 34); the Stilts (six modules at floor 15.5 joined by
  tube bridges, a stair at each outer door, the stilts under them); the Power Plant (the switch room and the breaker),
  the fuel tanks and their berm; the Cat Barn (catwalks at 18, two snowcats); the Met Garden (hut, balloon shed, met
  mast); the radar room and dome on the knoll; the skiway's tower, the hangar (door shut), the plane (wing ramp onto the
  fuselage, tail ramp inside); the frozen icebreaker (hull, the hold through its breach, the deck at 9, the
  superstructure and the bridge deck at 19.4, the gangway and its landing, the bow ridge); the Z3 platform; pressure
  ridges with gaps on the sea ice; ice steps up the cliff (4 m, 8 m, a jet to the shelf); drifts and boulders as cover.
- Ziplines Z1 (knoll top to the Cat Barn roof), Z2 (monkey board to the Lab roof), Z3 (cliff mast to the foredeck).
- TDM / FFA spawns: four in each drop-pod zone, 12 a side (Sea = team A, Land = team B), facing the Drill.
- Extraction features as data (`rimewell.ron` `features`): six insertion zones, five extracts (X1-X5 with their kinds),
  KELVIN's spawn, loop and leash, the machine groups, the five turret spots. Containers and loose loot in
  `game/assets/maps/rimewell/loot.ron` (76 spots, 63 for containers and 13 for loose loot, in 6 groups: core freezers in the drill's core store, lockers in the dorms,
  filing cabinets in Comms, the ship's cabins and hold, expedition boxes as survival caches in crevasses, on the knoll
  and on the sea ice; shelf, desk and ground loot so the cabins and offices feel lived in).
- Left for later in this pass: the ice caves, the Sea Cave (X5 stands at its mouth on the sea ice for now), the
  utilidor, the shaft and lift, the Corkscrew, the Brine Hall, the train, the serac, the turning dish. The Quonset
  hangar is a gable roof; the dome is drawn round three stepped boxes.

Fixes found by the tests: a drift sat on the east drift route's line (the route goes round it, as players will); the
gangway now ends on a landing at deck height through a gap in the bulwark; a turret spot stood on the drill's north
stair and a boulder in the S4 zone (both moved).

Blockout picture: `art/mocks/maps/rimewell/blockout.png` (from the ignored test `export_rimewell_blockout`).

## Step 2: art (done, tests green)

`game/crates/val_etf/src/new_maps/rimewell/`, Harbour Yard's kit and cel material (copied where private):
- `ground.rs`: the ground drawn from the collision's own samples in 64 m chunks. Each chunk is a quadtree that merges
  blocks lying within 4 cm of their samples and of one surface, down to the collision's 2 m cells. A block's edges
  carry its finer neighbours' vertices (it is drawn as a fan), so no T-junction cracks. Surfaces: snow, packed road and
  pads, violet rock on the ridge and the knoll, sea ice, blue ice, brine, the crevasse throats (blue walls, navy
  floors), the ice cliff's face.
- `kit.rs`: every role modelled in its box:
  - the yellow drill house and the lattice derrick with its red beacon;
  - the red-orange modules with snow-capped roofs, the steel tubes and the stilts;
  - the blue Power Plant, the teal roof and the stacks, the round fuel tanks;
  - the green Cat Barn with its snowcats, catwalks and railings;
  - the met hut, the balloon shed and the mast;
  - the radome (cream, coral band) and the dish;
  - the tower, the hangar and its door, the silver plane (orange fin and wingtip);
  - the red icebreaker (tapered bow, white superstructure, deck crane);
  - ice blocks, boulders, drifts and berms as mounds;
  - door and window frames, with glass in the windows.

  Props without collision: the zipline cables and their masts, the hand lines with storm lamps, red flags along the
  traverse road and the skiway, the five turret mounts.
- `far.rs`: a skirt from the ground's edge out to 1.4 km (the shelf on, the frozen sea north, the ridge's back closing
  the saddle and climbing south), a ring of snow-topped mountains south, and icebergs in the sea ice.
- `mod.rs`: the plugin (spawns on entering a match when the level is `rimewell`; the ground's chunks are separate
  meshes and cast no shadows; the sky is Harbour Yard's `sky::spawn`), `draws_own_art`, `paint_for` (the one place
  that maps MAP.md 14's palette onto the existing paints).
- Containers: the game's `world_loot` places them from `loot.ron`, so the static art does not draw them (that would
  draw them twice). A test checks that every container `loot.ron` can roll fits its spot.

Tests (`cargo test -p val_etf new_maps::rimewell`), all pass:
- no_faces_flicker: no faces fight in the ground, the station, the surroundings, or the station against the ground;
- the_triangle_budget_holds: the ground is 60,210 triangles in 208 chunks (the worst chunk 1,500, the budget 4,200;
  MAP.md's 180k for the terrain); the station is about 24k, the surroundings about 11.5k;
- the_ground_covers_the_map_and_matches_the_collision;
- every_container_fits_its_spot;
- the_palette_is_never_black_and_the_blue_ice_is_not_the_players_teal;
- it_only_draws_rimewell.

`export_rimewell_preview` (ignored, `RIME_PREVIEW=<folder>`) writes the meshes for the headless preview.

Pictures: `art/mocks/maps/rimewell/bird.png` (from the south over the ridge, and from straight above) and `views.png`
(ten player-height views: the derrick from the road, the Stilts, the icebreaker from S1, the knoll from the Met Garden,
the monkey board, the east drift below the cliff, the skiway from the tower, the crevasse field, inside the Cat Barn,
the Power Plant and the fuel farm). The preview's lighting is MAP.md 14's low sun (azimuth 200, elevation 18). The
game's own lighting for the map is a request below.

Build note: while this was built, other sessions' half-finished files kept the shared tree from compiling (hullfall,
ai/plan.rs, bots.rs, world_loot/builder.rs, royale/host.rs, loot/boxes_tests.rs). RIMEWELL's tests were run in a
mirror of the workspace in the scratch folder: the same sources, with the other new maps stubbed and those files
patched in the mirror only. Nothing outside RIMEWELL's files was edited in the real tree.

## Step 3: the signature system (sim part done with step 1)

- **The whiteout** (`weather.rs`): a pure schedule from the raid seed and the tick: CLEAR (6-8 min first, 5-7 min
  later), WARNING (its last 60 s: the siren and WHITEOUT IN n), BUILD-UP 40 s, WHITEOUT 75-105 s, CLEARING 30 s.
  Visibility falls geometrically from 650 m to 35 m and back; fog start and end, footstep noise, grounded drones and
  the fog-cheat culling rule (`relevant`: visibility + 20 m, a shooter's flash to 80 m for 2 s, teammates always) all
  come from it. Every raid of 1500 s has two or three storms, the first after six minutes (tested over 500 seeds).
- **Station power** (`power.rs`): the raid starts OFF; a throw of the breaker (held 2 s, 45 s cooldown) turns it FULL
  after a 10 s spin-up; FULL wakes the turrets, the radar, the lights and the hangar door, and starts X4's 60 s warm-up;
  OFF is at once and closes X4. `turret_engages` is what a PICKET reads: awake, in its 90 degree arc, within 40 m, in
  sight, and not station property (the player who threw the breaker too).
- **Thin ice** (`ice.rs`): 5 m panels over the leads; an explosion within 3 m (5 m on new ice) breaks a panel to slush
  (1.2 m deep, wade at 2.4 m/s), new ice after 120 s, thin again 120 s later. Never lethal: slush is shallower than a
  mantle and far above the kill plane.

## Requests for the coordinator

(collected through the build; see the final report)
