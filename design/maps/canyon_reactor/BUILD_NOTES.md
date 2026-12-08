# HOLLOW SUN: build notes

Running notes and the final report of the build (design/maps/BUILD_BRIEF.md). MAP_ID `hollow_sun`, name HOLLOW SUN.
The design is MAP.md beside this file; where the build differs from it, it says so below.

## Files

- `game/crates/vetf_sim/src/maps/new_maps/hollow_sun.rs` and `hollow_sun/`: the sim side.
  - `data.rs`: the map's numbers, `game/assets/data/new_maps/hollow_sun.ron` (embedded with `include_str!`).
  - `geo.rs`: the river's centreline (layout.py's points, smoothed), gorge coordinates (u along, offset across),
    convex prisms and sloped planes.
  - `terrain.rs`: the ground as one height field (1200 x 1000 m at 2 m): the gorge from layout.py's offsets, both
    ledges, the Anvil, the Neck, the Sentinels, the reservoir basin, three slot canyons, pads levelled for the
    buildings, ramps, chutes and stair cuts, and the holes for the halls and tunnels inside the abutment.
  - `layout.rs`: the kit (walls with openings, buildings, switchback stair towers, ramps, rails), the hole floors and
    roofs, the bounds, the spawns, `level()`.
  - `places.rs`: everything built on the ground: the dam, the Turbine Hall and the Coolant Galleries, the Core Hall
    with its control gallery and the Cask Vault, the abutment (intake shaft, Crest Stair, portal yard), the Overlook,
    Swallow Row, both tram stations, the Shelf (Haul Camp, the Overland Terminal), the Cliff Lift's track and head, the
    floor (Swing Bridge, Drain Adit, the Bone Bar's machines, boulders), the Uplink, the five ziplines.
  - `vent.rs`: the vent clock (signature system), pure: the schedule, every window, the hazards at a point.
  - `movers.rs`: every mover as a pure function of time: the gallery blast door, the intake tunnel's doors, the vault
    door, the outfall grille, the crest gantry and its two stop-log gates, the two Gorge Tram cabins, the Cliff Lift's
    cage. `brushes_at(tick, hz)` is what `scripted_at` returns.
  - `raid.rs`: the extraction layer on the level: drop-pod points, `extract_open`, KILN's patrol by vent phase.
  - `tests.rs`: the level's tests (below).
- `game/crates/val_etf/src/new_maps/hollow_sun/`: the art (`mod.rs` plugin and tests, `rock.rs` strata, `kit.rs`).
- `game/assets/data/new_maps/hollow_sun.ron`: every gameplay number of the map.
- `game/assets/maps/hollow_sun/loot.ron`: the loot spots (Placements, LOOT_SPAWNS.md format).
- `art/mocks/maps/hollow_sun/`: the pictures.

## Log

- **Step 1, layout and collision.** The ground is one height field built from layout.py's centreline and offsets (the
  numbers are in `terrain.rs`; layout.py is the source). Layer changes all have connectors (MAP.md 5.3): the Chimney,
  the Ferry Steps, the Tram Stair, the Red Chute, the Anvil Steps, the Talus Run, the Bridge Steps, the Ranch Trail,
  the Quarry Ramp, the Dry Fork and the Corkscrew as cuts in the ground; the Riser, the Abutment Stair, the Crest
  Stair and the intake shaft as switchback stair towers (flights of at most 3.5 m); the Mesa Road from the West Mesa
  down to the Overlook; the Cliff Lift; five ziplines. Nothing needs a jet hop of more than about 14 m (MAP.md's
  J1-J4 hops are shortcuts, not the only way). 12 spawns a side for TDM/FFA on the two mesas, facing the dam.
  Extraction data (drop pods, the four extracts, KILN, the machine groups) is in the RON with 3D points.
  - Fixed during step 1: the ziplines (a rider hangs 2 m under the cable and the ride ends at the first touch, so a
    line 2.5 m over a rim scrapes the lip within a metre). Each line's ends now come from a clearance search over the
    built map (scratch script `zipsearch.py`): every high end stands on a launch deck (1 to 2 m, a ramp up behind it)
    at the lip, and every line clears the ground and the pieces under it by at least 0.6 m. Z1 now lands by Tram West,
    Z5 at the Bone Bar's east end (the old line ran over the Anvil). Lengths: Z1 119 m, Z2 149 m, Z3 123 m, Z4 180 m,
    Z5 214 m.
  - Also fixed: the crest's east part stood on a rock knob (a seat is cut under it); the east part's sloping face ran
    into the Turbine Hall's corner (clipped at the hall's north wall); the portal yard's pad started on the Riser's
    top landing (the drop between the pads now falls beyond the tower, a grate bridges it); the control gallery's first
    console stood in the crest tunnel's mouth (the consoles stand along the glass); the Uplink's berm crossed the Mesa
    Road.
  - The cut connectors are at least 3 m to each side of their line (narrower, the 2 m height field leaves jagged walls
    that catch a player), and no boulder lies on a cut. The Bridge Steps (MAP.md: from the Slot Bridge down into the
    Corkscrew) were dropped: in a 2 m height field they stood as a causeway across the slot and blocked it, and their
    last leg was 65°. In their place the Slot Bridge (a deck at 40 over the slot where it cuts the Shelf) keeps the
    Shelf whole; the Corkscrew is entered from the floor at its mouth or from its east end. A cut laid along a cliff's
  edge stands half on the face, a ledge with a sheer side and ends that slide off; three were moved: the Ferry Steps
  start on the ledge behind the wall's edge (offset 56 west) and run 3 m deeper in the wall, their foot turning out
  onto the Strand; the Ranch Trail starts at the floor's own height (11, not 0: its foot was a pit) and its last leg
  is a cutting inside the mesa; the Quarry Ramp (three legs on embankments up to 25 m high in MAP.md's layout) is one
  straight cutting at 22 degrees from the east wall's foot (514, 53) into the South Rim (660, 22).
- **Step 2, art.** Ink and cel, Harbour Yard's materials. Every built piece is drawn exactly as its prism, painted by
  its role (`kit.rs`). The rock is the priority (the user's note on gradients):
  - **Strata:** 16 beds of flat colour through every wall (cream, buff, salmon, rust, deep red, purple-brown and the
    pale cap rock, thick and thin), with a slight dip across the map so the bands are not ruler-straight. Every wall
    face is split at each bed boundary, so the bands are sharp lines in the cel look.
  - **Depth tone:** the beds step cooler and darker toward the floor and the slots, warmer and lighter toward the rim
    (by height zone, as flat steps, not a smooth gradient).
  - **Variation:** desert-varnish streaks (dark vertical bands) on the steepest faces below ledges, lighter talus at
    the walls' feet, odd boulders in a contrasting bed colour.
  - Fixed after the first views (the coordinator's notes): the walls had saw teeth along the band tops and rims. They
    were not meshes poking out of the wall (the bands are only colours on the ground's own faces) but colour choices
    made per face on the 2 m grid, whose faces on a cliff are 2 m wide and up to 9 m tall: the depth tone (by the
    face's height), the talus tint (by the face's slope, which flips between neighbouring faces near a rim) and the
    varnish's lower end. Now the depth tone is taken per bed (it steps exactly at the bed lines), the talus tint only
    on the aprons' slopes (14-34 degrees), and each varnish streak ends on a level line cut through the face. The dark
    slivers in "the canyon floor at the Ford" were the inside of the north Sentinel: that view's camera stood in the
    hoodoo (moved to the east bank; the Bone Bar view's camera was in the west wall's foot, moved too). Faces now drop
    repeated corners and corners on a straight edge (there were zero-area triangles on the dam's clipped faces), and
    a test (`no_slivers`) fails on any zero-area triangle or any over 10 m long and under 1 cm across.
  - The colours are vertex colours on one white cel material (Harbour's cel shader reads them), so no new paints
    were needed for the rock; see "Requests" for the optional named paints.
  - The land beyond the bounds (the gorge running on south, the reservoir's far shore) at 8 m, the river and the
    reservoir as water, Harbour's sky.
  - The movers are drawn once and moved every frame to the sim's pose at the match's tick.
- **Step 3, the signature system: the vent clock.** Pure in the sim (`vent.rs`): every 360 s from 240 s, a 60 s
  warning (horns, the lamp board), steam on the dam face and in the turbine yard, the gallery blast doors shut, the
  galleries flood and drain, a surge down the Outfall Slot with its grille shut, the river rises (the Ford shuts, the
  Drain Adit's extract shuts), the dry window (the intake tunnel drains, its doors and the Cask Vault open, refill
  warning, refill), flotsam on the Strand and the Bone Bar, PURGE (a vent brought forward, once a cycle). The movers
  that follow it (gallery door, intake doors, vault door, outfall grille, the gantry's gate moves) are pure functions
  of the tick in `scripted_at`, so the host and every client pose them alike. `hazard_at(t, p)` gives a point's water
  depth, current, damage and steam; hooking that into movement and damage is a request (below).
- **Loot.** `game/assets/maps/hollow_sun/loot.ron`: containers and loose loot in every built interior and on the
  floor, with groups so the rooms vary (2-4 of 6 lockers in the Turbine Hall, 1-2 of 3 in the Core Hall, some drawers
  empty), the map's own `fuel_cask` (the Cask Vault, on the trolleys), `survey_case` (the Anvil, the Dry Fork, the
  Corkscrew) and `blasting_box` (the portal yard).

- **Layout as data (the user's step of 2026-12-08): not done in this pass.** HOLLOW SUN's layout is not a list of
  placed pieces: the ground is a height field computed from the river's centreline, the ledges, buttes, pads and the
  cut connectors, and the built pieces are generated by code along it (Swallow Row's homes along the ledge, the
  boulders along the floor, the zipline decks from the ground under them). The numbers still being tuned are the cut
  connectors' polylines (`terrain.rs` `cuts()`), the pads and the zipline ends (`places.rs` `ZIPS`). Moving them into
  `hollow_sun.ron` alone would not end the builds: the RON is embedded (`include_str!`) and the ground, the cuts and
  the level are built once per process (`OnceLock`), so a reload needs the data read from disk and those caches made
  rebuildable first. Plan for the next pass: read `hollow_sun.ron` from `assets/` at level build (embedded copy as the
  fallback for tests), move `cuts`, `PADS` and `ZIPS` into it as named entries (`id`, `kind: "cut" | "pad" | "zip"`,
  points in the design frame, half widths, heights), make the ground and the level's caches rebuildable, and opt the
  file in with `respawn_level_on_change("data/new_maps/hollow_sun.ron")`. The capture shots and the `vent` state are in
  place for tuning with the capture server once that lands.

- **The fill pass (the user's priority of 2026-12-08: "by morning the map must not feel empty").**
  - **In data.** Everything the pass adds is in `hollow_sun.ron` `fill` as the builder's blockout pieces, with exactly
    the builder's fields (`id`, `shape`, `position` = the ground-centre pivot with z the bottom, `dimensions_m`,
    `yaw_deg`, `steps`, `sides`, `paint` of `builder.ron`'s palette, `collides`), so a move into the builder's layer is
    a copy. `places::fill` builds them into the level (collision and art from the same prisms: boxes, walls and
    cylinders upright, a ramp's top rising along its local +x, stairs as a box a step, a wedge as its two slopes; no
    tilts). The paint picks the bullets' material (sand is rock, wood timber, metal steel...) and the kit's colour;
    sand pieces are drawn as strata rock. 1076 pieces. `routes` holds the main routes (30 polylines) for the cover
    check. A scratch script (`fill.py`) laid them out from the blockout's height grid; it rewrites only the block
    between `// FILL-BEGIN` and `// FILL-END` (and the marked block of `loot.ron`), and the ids are stable, so the
    builder can take the pieces over as they are.
  - **The mesa places, built with interiors:** the Staff Village (nine houses of two rooms each, three with an upper
    floor and an inner stair, beds, tables, counters, sofas, wardrobes; carports with cars, garden walls, the water
    tower), the Comms Array (three dishes on plinths, the 36 m mast, the equipment hut of two rooms with racks and
    desks, cabinets and cable drums round the dishes), the Ranger Post (two rooms, a desk, a bunk, its truck),
    the Overland Tram's tower (legs and head), the Hoodoo Garden (pillars) with the J3 hoodoo steps (85, 88, 91, 94)
    up to the Spire (97), the South Rim Quarry (the crusher, its hopper and conveyor, stone piles, cut blocks, the
    site office, a loader and a hauler), Windmill Ranch (the house with an upper floor, the barn with a hay loft up a
    stair, a shed, the wind pump, the water tank on its stand, fences, a tractor), the Boathouse (the shed, a boat,
    boats on trailers), the Mirror Field (seven rows of panels in three stretches each, inverter kiosks), the Uplink's
    store.
  - **Furniture in the buildings that were shells:** Swallow Row's nine homes (a bed, a counter, a table each), the
    Overlook (an office partition, a desk, the reception counter, a plinth), the Uplink's crew building (a partition, a
    table), Haul Camp's dorms (bunks) and workshop (a bench), the Overland Terminal (the ticket counter, benches).
  - **Cover:** a cover check walks every main route (the floor's two banks, the west ledge, the Shelf, the crest, 24
    mesa paths between the drop-pod zones and the places) and finds every stretch over 25 m with nothing 1 m tall
    within 6 m; 41 stretches were open, cover went in every 18 m along each (boulders and rock piles on the floor and
    the ledges, crates and barriers on the Shelf, boulders, crates, barriers, rock piles and wrecked cars on the
    mesas), placed beside the route on flat ground away from the loot. None is open now (in the script's grid; the
    test checks the built level).
  - **Loot:** 279 spots (107 before): the new places' rooms and yards with MAP.md 9.1's boxes (the village 27, the
    ranch 11, the Comms Array 7, the quarry 6, the Uplink's store 5, the Mirror Field 5, the Hoodoo Garden and the Spire
    4 survey cases and ground, the Boathouse 3, the Ranger Post 3, the Tram Tower 1), the Dam Crest (four boxes in a
    group, four ground), the Overlook's crates, the terminal's freight cages, desk and shelf loot, and 82 sparse ground
    points along the routes (one about every 90 m, there half the time). Groups with min and max counts everywhere a
    place has several.
  - **Spawns and extracts:** the drop-pod zones (S1-S8) and the four extracts are in `hollow_sun.ron` `raid` (MAP.md 7
    and 8.1); `raid::raid_spawns` gives the pods as spawn points (team A west, team B east) and `raid::extract_open`
    says whether each extract is open. The game has no extraction flow for code-built maps yet (the level's spawns are
    the TDM ones; extracts show only on Landfall Valley's minimap): see request 15.

## Tests

RESULTS_PLACEHOLDER

## Pictures

In `art/mocks/maps/hollow_sun/`:

PICTURES_PLACEHOLDER

## Left for later

The first pass is the playable core: the gorge, the dam and the reactor, the west and east ledges, the stations, the
Shelf, the Uplink, the slots and the floor. Not built yet:

- Places: the Staff Village, Windmill Ranch, the South Rim Quarry's buildings, the Hoodoo Garden and the Spire, the
  Mirror Field, the Boathouse, the Comms Array, the Ranger Post (their ground and connectors are there; the
  buildings are not).
- Movers: the Overland Tram's cabin (its timetable is in the RON and `extract_open` uses it), the haul trucks (M8,
  optional).
- Switches: BLACK START (its numbers are in the RON; the panel, the power chain and the pylon lights are not), PURGE's
  button (the schedule already accepts a purge), the Cask Vault key.
- Water as physics: wading, the current, the flood and the head damage (the sim computes all of it in `hazard_at`;
  nothing reads it yet), swimming in the reservoir (an invisible floor at its surface for now).
- The Intake Towers reach the intake tunnel only through the shaft on the abutment (MAP.md has a second way from the
  towers' wells).
- The Bridge Steps (a stair tower or ladder from the Slot Bridge down into the Corkscrew; see the log).
- MAP.md's container types COOLANT RACK and FREIGHT CAGE (CONTAINERS.md has neither; the nearest general ones stand in
  their places).
- Rides of the Gorge Tram and the Cliff Lift with `pose_scripted` and the real controller are not tested yet (the
  movers' own tests check their poses, docks and timings).
- The J1-J4 jet hops have no tests.
- Props from Harbour's set and the map's new props (MAP.md 12); the minimap.

## Requests for the coordinator

1. **Hookups** (`maps/mod.rs`, `new_maps/mod.rs` in both crates, `render.rs`): register the map (`build`,
   `scripted_at`, the art plugin `new_maps::hollow_sun::Art`, `draws_own_art`).
2. **lighting.ron:** a desert profile: a high hard sun (azimuth about 205°, elevation about 44°), warm key and cool
   blue shadows, a pale hazy sky, distance fog from about 700 m to 2600 m in a dusty buff. The preview uses these.
3. **maps.ron:** the card: HOLLOW SUN, body `desert_moon` (MAP.md 15.2), 16 players, a 35 min raid.
4. **The vent clock's hazards:** read `vent::hazard_at(schedule, t, p)` in movement (wading over `wade_depth_m`:
   half speed, no sprint, slide or jet; the current as a push) and in damage (`hp_s` in water over the head, in the
   surge and in a steam jet's core, shield first). The steam should block sight like smoke.
5. **The raid clock:** the vent clock counts from the match's tick 0; if raids start later than tick 0, the sim needs
   the raid's start tick (one number) so the vents land at the RON's times.
6. **Extract kinds:** `PowerGated` (needs BLACK START), `Ride` (the Cliff Lift's cage at the head), `Timed` (the
   Overland Tram's calls), `WaterGated` (shut while the river is high). `raid::extract_open` answers all four; the
   extraction rules need to call it.
7. **Switches:** BLACK START, PURGE (into the schedule's purges, so `scripted_at` moves the vent), the lift's call
   buttons (the lift runs a demo cycle until then), the Cask Vault key.
8. **Loot types:** the box types `fuel_cask`, `survey_case`, `blasting_box` in `loot_boxes.ron` with props
   (CONTAINERS.md lists them; MAP.md 9.2 has the tickets), the flotsam table (`ground` stands in for it now).
9. **Optional paints** for the strata if named paints are wanted instead of vertex colours (`Paint::RockCream`,
   `RockBuff`, `RockSalmon`, `RockRust`, `RockRed`, `RockPurple`, `RockCap`, `Varnish`, `Talus`); not needed for the
   look, the vertex colours already give it.
10. **interiors.ron, the sun's shadows:** HOLLOW SUN has no entry, so it gets the default cascades (150 m reach,
   the first cascade 10 m). Its walls are 40-90 m high and seen from 100-500 m: past 150 m they are all sunlit, and
   inside the reach the shadow texels are metres wide on the cliffs (the blocky shading the first captures show). A
   `"hollow_sun"` entry with `sun_shadows: Some((max_distance_m: (300.0, 450.0, 600.0), first_cascade_far_m: (20.0,
   25.0, 30.0)))` is my suggestion. The saw teeth that remain on the cliffs are the sun's shadow on the height field's
   own facets (a 2 m grid split one way; on a wall running across the split, half the facets face away from the sun
   and the shadow map marks them): the colours and the light no longer make teeth (lit by the smoothed slope).
   Removing the last of it needs the shared height field to split each quad along its flatter diagonal (collision and
   art together), or a shadow-only smoothed proxy for the rock; either is a change outside this map's files.
11. **interiors.ron, volumes:** the Core Hall (min (700, 688, 30), max (756, 744, 55), openings: the Core Portal's
   tunnel and the crest tunnel's mouth at the gallery), the Turbine Hall (min (503.5, 671.5, 2), max (600.5, 700, 20),
   its doors), the Cask Vault, the galleries and the tunnels. Until then the halls have their own lamps
   (`hollow_sun.ron` `art.hall_lamps`).
12. **lighting.ron:** the fog. The first captures are hazy past 250 m (bird.png was a flat fog colour); a desert
   profile with the fog from about 700 m (request 2) fixes the bird views. Capture jobs cannot set the fog.
13. **The sky's clouds** (Harbour's sky, `harbour::sky`, which this map spawns as it is): hard straight cut edges and
   dashed seams in canyon_mouth.png's top. Not this map's code.
15. **An extraction raid on HOLLOW SUN** (the fill pass): a mode hookup that spawns players at
   `raid::raid_spawns(level)` (the drop pods, by side), shows `raid.extracts` on the minimap and ends a player's raid
   at an open one (`raid::extract_open(id, t, power, schedule)`; the stand time and the radius are in the RON). The
   tests already walk from every pod point to every extract.
16. **The builder's layer:** when it loads in-game, `hollow_sun.ron` `fill` can be copied into it as it is (the same
   fields); `places::fill` then drops it.
14. **Capture shots and states:** `game/assets/data/capture/hollow_sun.ron` (15 standard shots) and a `vent` state
   (quiet, warning, venting, flood, dry, refill) registered in `new_maps/hollow_sun/mod.rs`.
