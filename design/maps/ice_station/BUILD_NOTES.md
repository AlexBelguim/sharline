# RIMEWELL: build notes

The build agent's running notes and final report (design/maps/BUILD_BRIEF.md). MAP_ID `rimewell`, display name
`RIMEWELL` (one const each in `vetf_map_rimewell`). DIRECTION_LOG 52 applies: rime glass grows the
halo cores, station power wakes turrets that shoot everyone; no chill, no slower open-sky extracts in a storm, no
visible drop-pod trails.

## Files

| File | What |
|---|---|
| `game/crates/maps/rimewell/sim/src/lib.rs` | `build()`, `build_art()`, spawns, ziplines, bounds |
| `.../rimewell/ground.rs` | the height field: shelf, 12 m ice cliff, sea ice, ridge and saddle, knoll and its road, crevasses, pads; surfaces |
| `.../rimewell/layout.rs` | every building and cover piece as brushes tagged with a `Role` for the art |
| `.../rimewell/weather.rs` | the whiteout: a pure schedule from the raid seed |
| `.../rimewell/power.rs` | station power OFF / FULL from a log of breaker throws; X4; what the turrets read |
| `.../rimewell/ice.rs` | thin ice over the leads: panels, break, slush, refreeze |
| `.../rimewell/data.rs` | `game/assets/data/new_maps/rimewell.ron` |
| `.../rimewell/tests.rs` | 36 tests plus the ignored blockout exporter (`export_rimewell_blockout`) |
| `game/assets/data/new_maps/rimewell.ron` | every number: whiteout, power, turret, thin ice, insertion, extracts, KELVIN, machines, turret spots; `art` (the cel tints, the hall lamps); `fill` (about 1,770 builder pieces) |
| `game/assets/maps/rimewell/loot.ron` | container and loose-loot spots (LOOT_SPAWNS.md format) |
| `game/crates/maps/rimewell/art/src/` | the art (step 2): `ground.rs`, `kit.rs`, `far.rs`, `dressing.rs`, `lib.rs` (plugin, capture states) |
| `game/assets/data/capture/rimewell.ron` | capture mode's standard shots |
| `art/mocks/maps/rimewell/` | blockout.png, bird.png, views.png (offline previews); `capture/` (in-game pictures and `contact_sheet.png`) |
| `game/assets/data/lighting.ron` | the `rimewell` entry only (the one edit outside the map's own files) |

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

`game/crates/maps/rimewell/art/src/`, Harbour Yard's kit and cel material (copied where private):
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
- the_triangle_budget_holds: the ground is 90,648 triangles in 208 chunks (MAP.md's 180k for the terrain; the worst
  chunk, the knoll's finer cone and road bank, 15,700 of its 16,000), the decals 15,231, the station with the fill
  157,760, the surroundings 11,508;
- the_knoll_is_drawn_smooth (4,650 ring samples: at most 0.02 m off the true surface, 0.28 m steps; anywhere on the
  knoll at most 0.26 m off);
- the_ground_covers_the_map_and_matches_the_collision;
- every_container_fits_its_spot;
- the_palette_is_never_black_and_the_blue_ice_is_not_the_players_teal;
- the_snow_is_cold;
- it_only_draws_rimewell.

**The ground's dressing** (`dressing.rs`; the coordinator's notes on the first pictures: the open snow and sea ice
read as one flat plane, the crevasses as stray blue slashes, the tower view showed only its cab wall):
- decals a few centimetres over the ground, depth-biased paints, no shadows: wind-packed bands along the katabatic
  wind (grey crust, some whiter), white snow patches on the sea ice, the train's ruts along the traverse road and the
  knoll road, the leads' darker blue-grey refrozen margins and their thin-ice panels (darker still, a crack between);
- low pieces (no collision, so never more than 0.45 m over the ground round them: never cover that isn't): sastrugi
  fields (about 4,600 ridges, blunt ends to the wind), white snow lips along the crevasses' rims, half-buried crates
  and drums with snow caps;
- markers (a pole's width): survey stakes with orange tops, black flags along the crevasses (they read as crevasses
  from above now: MAP.md 5's crevasse field, its throats lip blue to navy) and orange flags at each snow bridge.
  The crevasses are what MAP.md means (the crevasse field west of the station), not cable trenches.
- The tower view's camera now stands at the east window, looking out over the skiway to the plane. (The offline
  preview draws glass nearly opaque, so that view still looks closed there; capture mode shows the real glass.)
- Sastrugi are two-tone: the sunward half snow, the lee half pale ice-blue (MAP.md 14), drawn without bottoms and
  never overlapping one another (about 3,000).

Tests in `dressing.rs`: the_open_ground_is_dressed (counts), the_dressing_is_never_cover, the_dressing_stands_clear_of_the_brushes,
the_decals_lie_on_the_ground; no_faces_flicker and the budget test include the decals.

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

## Art pass to Harbour Yard's standard (2026-12-08/09)

Art only: the layout, the collision, the extracts and the sim are unchanged. Code in
`game/crates/maps/rimewell/art/src/`:

- `station.rs`: every outside wall clad (ribs or seams, a plinth, a band under the eaves); windows framed with
  mullions, a transom, a sill with snow, glints; doors with their leaf swung open, a canopy with snow and a lamp;
  roller doors with guide rails, hazard feet and the drum box; roofs with coping on their open edges, a snow cap and
  roof kit (vents, hatches, aerials, dishes, a beacon mast, cable trays); open steel stairs and concrete steps with
  snow on the treads; braced landing towers; stilts with footings, snow cones and knee braces; floor girders under
  the modules and tubes; hall trusses; a power line on poles with sagging cables, trays and pipes under the tubes,
  fuel lines, floodlights, signs.
- `props.rs`: the fill drawn in its boxes: wind-shaped drifts (smooth lofts, the crest to the lee), faceted rocks and
  ice blocks with snow, crate stacks and cargo sledges, drums on pallets (one colour per group), drifted containers in
  a calm set of colours, field huts, snow fences with their drifts, snowcats.
- `surface.rs`: the road and the blue ice are drawn smooth over snow-toned cells (implicit shapes clipped out of the
  collision's triangles): the packed road bed with rounded corners, the ruts with cleat breaks, the plough's broken
  windrows, the red flag line; blue ice with a scoured rim, a deeper middle and cracks; the brine pits' skins, cracks
  and frost rims; the leads' smooth margins with cracked panels; footpaths along the hand lines; snowcat tracks; the
  skiway's groomed strip, corduroy, centre dashes, threshold bars, edge lights and red end lights.
- `dressing.rs`: the even scatter of small caches is now a few work sites on a 96 m grid (a flagged fuel cache, a
  survey line with a pennant line, an instrument mast on its guys with a logger box); sastrugi only in wind-scoured
  fields.
- `wreck.rs`: the plane drawn whole: a rounded fuselage (outer and inner skin, the crew door and tail ramp cut
  through), the nose with its glazing, the tail cone, the fin with its band and beacon, tailplanes, wings with seams,
  orange tips and soot, nacelles with bent props, a torn panel, snow banked along the belly and over the buried tip.
- `halls.rs`: the Cat Barn, the drill hall and the hangar: dado band and bump rail, a cable tray, fire points, tool
  boards, switch panels and hose reels between the doors, chain hoists, oil stains, a drain channel.
- `game/assets/data/interiors.ron` `rimewell`: the Cat Barn's and the drill hall's volumes (cold, 0.28-0.3 ambient,
  the sun shell on, the doors, windows and the derrick's roof hole as openings).

Paints: MAP.md 14's paints are in the shared palette (Snow .. Soot, layered so decals and ribs never fight);
`rime_srgb` is gone. Pictures: `art/mocks/maps/rimewell/before/` (the shots before the pass),
`art/mocks/maps/rimewell/before_after/` (side by side), `capture/` (the new shots and contact sheet),
`flythrough.mp4`.

Still short of Harbour: the open-snow fill itself (its count and placement are gameplay) still reads as many separate
pieces from height; the halls have structure and wall fittings but not the warehouse's dense racking; the plane's south
wing is the collision's plain ramp with seams; no destructible or animated details.

## Capture mode (design/systems/CAPTURE_MODE.md)

- Standard shots: `game/assets/data/capture/rimewell.ron` (two birds and twelve places at eye height).
- States, registered in `mod.rs`: `whiteout=off|on` (the view's fog closes to `rimewell.ron`'s storm: 8 m to 35 m,
  white) and `power=off|full` (the station's lamps dark or lit). These show what the game's hookups will look like;
  the hookups themselves are requests below.
- Pictures: `art/mocks/maps/rimewell/capture/`: the 21 standard shots (bird with no fog, `top` an ortho 980 m wide
  over the playable area, `top_station`, eighteen places at eye height, inside the Cat Barn, the ship's hold and the
  hangar among them), the states in `power_off/`, `power_full/` (cat_barn, drill_hall, ship_hold, hangar) and
  `whiteout_on/` (bird, drill_road), and
  `contact_sheet.png` of all of them. The bird shot sets `fog: Off`, so `whiteout=on` does not show in it (it does in
  drill_road).

## Fill pass (the coordinator's priority: a raid map that does not feel empty)

The layout itself is final (step 1, 32 route and feature tests), so it stays in code; the coordinator's "move the
layout into data" step is skipped as allowed for a nearly finished map. The **fill** is data: `rimewell.ron` `fill`, a
flat list of builder blockout pieces (design/systems/BUILDER_MODE.md fields: `id`, `shape` box or wall, `position`
the bottom face's middle, `dimensions_m`, `yaw_deg` in quarter turns, `paint` from the builder palette, `collides`).
The paint picks the drawing: white a snow drift, grey a rock, sheet an ice block, wood crates or a loaded sledge,
metal a rack, dark a workbench, any other furniture. One loader (`layout::fill`) makes the collision; the kit draws
the pieces by their roles. Moving them into the builder layer later is a copy.

- **Cover:** 92 pieces along the traverse road and the six hand lines (drifts, crate stacks, rocks, loaded sledges),
  one every 17 m or so, 7.5 m to alternate sides. Test `the_main_routes_have_cover`: no stretch of the road or a hand
  line runs more than 25 m without something crouch high within 8 m, except across the skiway (MAP.md's open strip).
  The skiway stays open on purpose (MAP.md's open strip).
- **The open ground** (the coordinator's notes on the pictures: the crevasse field, the sea ice, the east drift and
  the ground between the places had almost no cover): 332 more pieces, one cluster every 32 m or so wherever
  nothing else stands: snow drifts 1.2-2.2 m, rocks, crate stacks, loaded sledges, cargo containers (coral, teal,
  sage), fuel drum clusters, wind fences, small huts (solid, not enterable), and ice blocks on the sea ice beside
  the pressure ridges. They keep clear of the roads, the hand lines, the routes the tests walk, the crevasses, the
  leads, the skiway, the spawns, the extracts and the loot. The kit draws containers as ribbed boxes with snow caps,
  huts in cladding with a snow cap, drums as round drums (by the furniture piece's size).
- **Interiors:** the Cat Barn gets a parts rack, crate stacks either side of the train's lane, a second workbench
  and a drum cluster (it had its two snowcats, two benches, three pallets and a rack), and lamps under its roof; the
  drill house's hall (70 x 57 m, which had only the draw-works and the doghouse) gets crate stacks,
  a pipe rack, a workbench, shelves and lockers; the ship's hold three crate stacks; the Power Plant's hall a crate
  stack. Lamps hang under the barn's and the drill hall's roofs (Lamp paint: dark with capture's `power=off`; the
  hall lights themselves are an `interiors.ron` request). Already furnished: the Stilts' modules (bunks, tables, benches), the Cat Barn (snowcats, racks, benches,
  pallets), the hangar (tug, pallets, bladders), the Power Plant (generators, the breaker), the dome (console).
- **Loot:** 83 spots: 63 containers (MAP.md 11's per-place tables, the map's own core freezers, sled crates and
  expedition boxes) and 20 loose points, in 7 groups with min and max counts (the core store, the dorms, the comms
  files, the hold, the cabins, and the new `rw_routes`: eight loose points along the routes between the places, four
  to seven each raid).
- **Spawns and extracts:** the six insertions (S1-S6) and five extracts (X1-X5) are in `rimewell.ron`. Test
  `every_extract_is_reachable_from_every_spawn`: a flood over the ground (1 m steps, 45 degrees at most, a player's box
  free at every step) from each insertion reaches every extract (X2 and X3 at their stairs' feet; the route tests walk
  those stairs with the real controller). Wiring them into the extraction mode's raid flow is a request below.
- Test `the_fill_is_well_formed_and_stands_on_something` (ids unique, builder shapes and paints, on the ground or a
  floor); every loot spot stands on a surface and in no brush (existing test, now with the fill).
- **Still empty:** the plane's hold is left to its sledges (5 m wide; more would block the tail ramp route); the met
  hut, the balloon shed and the tower cab have only their loot; the caves and the utilidor (MAP.md routes 3 and 4) are
  not built (left for later since step 1).

**Second pass (picture feedback on the 09:34 captures, 2026-12-08: the snow read as sand, the open snow was still flat
at eye height, the Cat Barn a dark navy box):**
- **Cold snow.** Harbour Yard's paints that stand in for the snow are warm (cream, lilac, tan). `mod.rs` `rime_srgb`
  recolours them on this map only: open snow a blue-white (226, 236, 248), fresh crests and caps (244, 248, 255),
  wind-packed crust bands grey-blue, the sastrugi's lee pale ice-blue, the packed roads and ruts darker blue-grey, sea
  ice pale blue, the rock slate (it was violet). The cel light's tints here come from `rimewell.ron` `art` (full sun
  neutral, shadow blue), and a `rimewell` entry in `lighting.ron` gives a nearly white low sun (azimuth 200, elevation
  26), a strong blue sky light and a pale blue fog to 650 m (the default's sun was orange). Test `the_snow_is_cold`.
- **Chest-high cover every 15-25 m.** About 1,330 more fill pieces in two passes (all in `rimewell.ron` `fill`, builder
  fields): a 21 m grid of drifts 0.9-1.8 m high and 5-10 m long, berms, slatted wind fences on posts (orange boards),
  parked snowcats, drum clusters, drifted-in containers (sunk about a metre, a drift on their windward side), loaded
  sledges, pallets, rocks and ice blocks on the sea ice; then a gap pass that put a drift, fence, drum cluster or
  sledge wherever open snow still had no cover within 15 m. The builder has no vehicles or fences, so the id names them
  (`snowcat`, `windfence`, `tyre_rack`, `track_rack`; `buried` marks a sunk container). Survey stakes are more common
  and one in three is a 2.8 m marker pole with a red flag. Nothing went on the drill pad (the TDM arena), the
  skiway, the roads, the hand lines, the leads, the crevasses, the spawns, the extracts or the loot.
  Test `the_open_snow_has_cover_every_25_m`: of about 7,400 open spots on an 8 m grid (the skiway, knoll, crevasses,
  drill pad and the station's yards left out), 95 % have a piece at least 0.6 m tall within 15 m (90 % required).
- **The Cat Barn.** Light inside: the walls carry a white lining on their inner face, a white ceiling under the roof, a
  light floor, and twelve work lamps (four by three) that are real point lights (`rimewell.ron` `art.hall_lamps`: 800 lux on the
  floor, warm, no shadows, each light 2.5 m under its lamp so the floor takes it; the drill hall's six too;
  capture's `power=off` turns them off). Furnished: a third snowcat over a
  service pit (a dark well with a yellow kerb in the floor), a mezzanine (the parts loft) off the west catwalk on two
  posts with its own stair down, tyre and track racks on the long walls, a bench on the north wall, the bench moved
  clear of the new stair, drums by the pit and the north door, and the rack that half-blocked the north roller door
  moved beside it. The middle lane between the two roller doors stays clear.

**Third pass (notes on the second contact sheet):**
- **The ship's hold** (was a dark maroon room with one crate): a light steel lining on its walls, a deck-grey floor,
  four lamps under the deck (one by the hatch) with point lights, two steel ladders on the north wall (dressing: the way
  up stays the hatch stair), two crate stacks under cargo nets, the cargo winch, two more crate stacks and drums
  (fill ids `cargo_net`, `winch`). The breach-to-hatch route stays clear (its route test passes).
- **The hangar** (was an empty dark hall): six lamps with point lights, two spare engines on yellow stands, a wing
  section on trestles, three red tool carts, two drum clusters and two crate stacks round the tug and pallets (fill ids
  `engine`, `wing_panel`, `toolcart`). The plane itself stands outside on the skiway.
- **The Radar Knoll's saw teeth.** The 2 m grid drew its road's cut walls and the cone's rock edge as teeth.
  `ground.rs` now draws every not-level cell within 40 m of the knoll's middle (`FINE_CONE_R`), and its neighbours,
  and out to 45 m (`FINE_R`) the cells by the road's outer bank where it leaves the foot (`BANK_SPAN`), on a 0.5 m grid
  from the ground's own function (the way Hollow Sun did its rims). Each small quad splits along the diagonal nearer the
  true surface and takes its tone from its own slope. Where a fine cell meets a coarse one their edge stays the 2 m
  line, so there are no cracks. The collision keeps the 2 m grid: the cone is 52 degrees and nobody stands on it, and
  the road's bed and the top are level. The road's cut above it and its bank below were sheer steps in the ground's
  function, which any grid draws as teeth; they are now 2.5 m wide steep banks (`ground::ROAD_BANK`, 60-70 degrees, still
  far too steep to walk; the road's 7 m bed is unchanged), and the road's two ends ease into the cone over 14
  degrees (`ROAD_END_DEG`) instead of stopping as a sheer face; the inner bank eases into the summit too (a radius
  cut-off there had left a 2 m step). Test `the_knoll_is_drawn_smooth` (in `mod.rs`): on rings round the cone every
  half degree, where the true ground is smooth, the drawn ground stays within 0.3 m of it (worst 0.02 m) and steps under
  0.5 m between neighbouring samples (worst 0.28 m); anywhere from the summit's edge to the knoll's base (r 21-48 m,
  every 0.5 m and quarter degree), the cut and banks included, within 0.5 m (worst 0.26 m; it was 4.7 m). The
  collision-match test leaves the knoll's fine ring out. The big triangle spikes are gone from `knoll_foot`; a fine
  comb of light and dark 0.5 m facets still shows along the road's crests from far off (each small quad takes its own
  cel band), left for later.
- **cat_barn's shot**: the pale slab across the bottom was the floor washed out to the top cel band under the nearest
  lamp. The lamps are softer (800 lux on the floor), the barn's floor is the blue-grey concrete instead of the paler
  apron, and the eye stands back by the south door, a little higher, with a narrower lens (72 degrees).

**The drill pad as a TDM arena (DIRECTION_LOG 58).** The pad is closed enough to cut out: bounds x 415-590, y 362-478
(the pad, 420-585 x 368-472, with a 5 m margin; the pipe racks along y 387-389, the brine pits' berms, the drill house
and its stairs inside), clip walls on those lines from z 10 to 40 (the derrick and its monkey board inside them).
Team A spawns on the pad's west end by the west stair (x 425-438, y 400-445, z 12), team B on its east end past the
brine pits (x 568-583, y 378-412, z 12); ten points each, 1.5 m apart, facing the drill house. No fill cover was put
on the pad, so it stays as the layout has it. Making the cut-out (a map id, its bounds and spawns) is a request below.

DIRECTION_LOG 58 also: KELVIN is the raid boss (as built); the sniper is SNOWBLIND, a campaign elite only (nothing of
it is in RIMEWELL's files); the whiteout as proposed; thin ice is slush you wade out of, never lethal (as built).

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

## Final test run (2026-12-08)

- `cargo test -p vetf_sim rimewell`: 36 passed, 1 ignored (the blockout exporter).
- `cargo test -p val_etf new_maps::rimewell -- --include-ignored`: 13 passed.
- `cargo test --workspace --no-fail-fast`: everything passes but three tests in `val_etf`, none of them RIMEWELL's:
  `lighting::tests::bright_has_fill_lights_and_the_others_none` (fails on `lantern_reef`'s lighting entry),
  `app_tests::leaving_a_game_returns_to_the_menu_and_keeps_the_app_running` (a duplicate `Node` in the lobby's
  `LobbyMapCard` bundle) and `map_perf::tests::the_optimized_core_draws_the_same_kit_with_fewer_of_everything`
  (186 against 198).

Left for later: the plane's own hold, the met hut and balloon shed interiors, the tower cab's furniture, the ice
caves, the Sea Cave, the utilidor (and step 1's list above); the fine comb along the knoll road's crests seen from far
off; cat_barn_loft and the whiteout pictures predate the last floor-paint change.

## Requests for the coordinator

Collected through the build. None of these files are RIMEWELL's own, so they were left alone.
1. **Lobby card**: a `maps.ron` entry for `rimewell` (RIMEWELL, extraction, the TDM drill pad once cut out).
2. **Paints**: MAP.md 14's palette asks for its own paints (snow, packed, sea ice, blue ice, brine, slate rock, the
   throats, the module red, the barn green, the radome). Until then `paint_for` picks the nearest Harbour Yard paint
   and `rime_srgb` recolours the snow-like ones on this map only.
3. **Sky**: the planet over the horizon is drawn in `far.rs`; the 22 degree halo with sundogs needs the sky shader.
4. **Containers**: `"rimewell"` in `containers::Group::Ice.maps()` so the ice-map containers (core freezers, sled crates,
   expedition boxes) roll here.
5. **PICKET turrets**: turret entities at `rimewell.ron`'s five turret spots that read `PowerState` and
   `power::turret_engages`; then the static mounts in `kit.rs` (`turrets`) go.
6. **The whiteout in game**: replicate `weather::phase` from the raid seed, lerp the fog to its visibility, fade the
   ink lines, the HUD's WHITEOUT IN n, footstep noise, the bots' sight, grounded drones; cull by `weather::relevant`.
7. **Station power in game**: the breaker as an interaction (hold 2 s), `PowerLog` replicated; X4 driven by power;
   the hangar door opening on FULL; the hall lamps (`HallLight`, `StationLamps`) and the Lamp paint driven by power
   (capture's `power` state shows the look).
8. **Thin ice in game**: `IceLog` breaks replicated, the slush floor, per-panel decals replacing the static panels.
9. **Extraction flow**: the insertions and extracts from `rimewell.ron` wired into the raid flow; an extract beacon kit.
10. **Interiors**: `interiors.ron` light volumes for the Cat Barn and the drill hall (the sky light inside them).
11. **TDM cut-out**: the drill pad arena (bounds and spawns above).
12. **Lighting**: a `rimewell` entry was added to `lighting.ron` (the only edit outside RIMEWELL's own files, as the
    other new maps did): a nearly white low sun, a strong blue sky light, a pale fog to 650 m. Check it sits well with
    the lighting owner.
13. **Commits**: this brief said never to commit or stage, so nothing was committed; the last message asked for a
    commit per loadable step. Every step was left loadable (tests green at each) for whoever commits.
