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
    sand pieces are drawn as strata rock. 3486 pieces (1066 from the first pass, 2420 on the plateaus). `routes` holds the main routes (30 polylines) for the cover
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
  - **Loot:** 271 spots after the first pass, 288 with the plateaus' (107 before): the new places' rooms and yards with MAP.md 9.1's boxes (the village 27, the
    ranch 11, the Comms Array 7, the quarry 6, the Uplink's store 5, the Mirror Field 5, the Hoodoo Garden and the Spire
    4 survey cases and ground, the Boathouse 3, the Ranger Post 3, the Tram Tower 1), the Dam Crest (four boxes in a
    group, four ground), the Overlook's crates, the terminal's freight cages, desk and shelf loot, and 82 sparse ground
    points along the routes (one about every 90 m, there half the time). Groups with min and max counts everywhere a
    place has several.
  - **Spawns and extracts:** the drop-pod zones (S1-S8) and the four extracts are in `hollow_sun.ron` `raid` (MAP.md 7
    and 8.1); `raid::raid_spawns` gives the pods as spawn points (team A west, team B east) and `raid::extract_open`
    says whether each extract is open. The game has no extraction flow for code-built maps yet (the level's spawns are
    the TDM ones; extracts show only on Landfall Valley's minimap): see request 15.

- **The haul trucks and PURGE (DIRECTION_LOG 58: wanted now).**
  - `hollow_sun.ron` `haul_trucks`: two ore haulers (9 x 3.5 x 3.8 m, 5 m/s, 20 s at each stop, half a cycle apart),
    their route along the Shelf's wall side (46 points from the Core Portal's yard to the Overland Terminal's north
    end, 7 m in from the barriers) and three stops (`portal`, `haul_camp` just north of the Cliff Lift's crossing,
    `terminal`). A truck stands at each stop for now (`places::haul_trucks`: a bed, a cab at the front, a skirt; solid
    cover on the road). A test checks every stop is on the route and the road and leaves a way past on the drop side.
  - **The moving trucks need new code** (a mover like the trams, posed from the tick: along the route at
    `speed_mps`, waiting `dwell_s` at each stop, the two `count` trucks half a cycle apart, pushing and never hurting,
    the FRONTLINE rule), and two things on the route first: the Outfall Slot and the Corkscrew cross the Shelf (at
    about (693, 645) and (839, 474)), so a truck needs a bridge over each (the Slot Bridge is 3 m wide, a truck 3.5 m),
    and Haul Camp's fuel bowser (850-856, 432-434) stands in the lane. Until then the static trucks are the Shelf's
    moving cover's stand-ins.
  - PURGE: the red button (`vent.purge.console`, on the control gallery's middle console at (711, 729.5, 41.1)) is
    built; the clock already takes presses (`Schedule::purges`, once a cycle, not within 120 s of a vent, the vent 60 s
    after the press). The button's use (F at it, the host adds the press to the schedule and sends it) is request 7.
  - Kept as proposed (DIRECTION_LOG 58): power can be cut again after BLACK START (`black_start.cut_lock_s` 120 s),
    the vent every 6 minutes with the flood and the steam.

- **The overview pictures' fixes (the coordinator's notes on `bird.png` and `top.png`).**
  - **The saw-tooth rim and walls.** A cliff quad (its corners spanning over 2.5 m) and every not-level quad
    within two quads of one (the rim's lip and the wall's foot) is now drawn on a finer grid (2 m in thirds) from the ground's own function
    (`rock::fine_quad`): each small quad split along the diagonal that follows the true surface, and lit, and classed
    cliff or talus, by the true slope there. The 2 m grid's fixed split had drawn every wall running across it as a saw
    blade and its rim and beds as teeth, and its one light per 2 m quad stepped the light along the lip. Where a fine
    quad meets a coarse one their shared edge stays the 2 m grid's straight line (no cracks). The collision keeps the
    2 m grid: on the faces the art can stand up to about a metre off it (bullets hit the collision's facets); level
    ground is never fine, so where anyone stands the art is the collision. `rock::art_height` gives the drawn surface;
    the test `the_rims_are_smooth` walks both rims 1.5 m back from the lip and asserts the drawn height changes by
    under 0.5 m between samples about a metre apart wherever the true ground is level mesa.
  - **The pale bands and rings from above.** They were the mesas' gentle swells between their levels (the East Mesa
    82 to Signal Mesa 92 over y 520-600, the South Rim 74 to 82 over y 110-180, the Saddleback 78 to the West Mesa 86
    over y 360-420): sand lit by its own slope, so the south-facing swells came out a cel band lighter; and the two
    bowls (Dry Fork's head and the Corkscrew's head), whose 12-17 degree sides were drawn as strata (the pale cap
    rock) with the sand's tone stepping at z 75. The mesas' slopes up to 20 degrees are now sand, lit as level ground,
    in one tone. The thin pale line round the map's edge was the land beyond dropping 3 m into the seam in its last
    8 m cell (`far_height` now keeps the edge's own vertices at the ground's height).
  - **The empty plateaus** (they are playable: the drop pods and the mesa routes cross them) got places, breakup and
    cover, all in the `fill` data:
    - Lift Pump 2 on the West Mesa (the pump hall with two pumps, a header pipe, a desk and three boxes; two tanks; a
      1.3 m pipeline north to the reservoir's shore, broken at every route and every ~30 m, with valve posts);
    - two lines of 20 m power pylons (from the dam's west end south-west to the Saddleback, and from its east end to a
      new substation on Signal Mesa: a fenced yard of six transformers and a hut with loot), one pylon in each line
      fallen across the ground as cover;
    - the Stalled Convoy on the East Mesa (four trucks and pickups askew, loot beside them) and a survey plane down on
      the West Mesa's north (the fuselage, the wings, the tail; two cases);
    - 20 rock outcrops (pillars, slabs and boulders of sand rock with gaps to move through), over both plateaus and in
      the two bowls;
    - six dry washes (ribbons of pale gravel, not solid, with scrub along their banks), three a side;
    - breakup every ~24 m over both mesas from a jittered grid (ids by grid cell): scrub clumps (sage, not solid:
      concealment, not cover), boulders, low dunes (walkable slopes) and small sheds; within 25 m of a rim only sparse
      low scrub, so the sightlines over the canyon stay open. 485 scrub clumps, 308 boulder groups, 89 dunes (16-28 m
      long, up to 2.2 m, walkable flanks), 41 sheds;
    - 58 bigger outcrops on an ~80 m grid (pillars and slabs 4-10 m tall, none within 40 m of a rim) that read from
      above and break the long sightlines across the mesas.
    2420 pieces and 17 loot spots more (3486 fill pieces in all); the cover pieces and every earlier id are unchanged.
  - **The Turbine Hall reads as a powerhouse** (`places::turbine_hall`): three turbine sets, each a concrete plinth,
    a round generator housing (teal) with a steel stator band, the shaft cap and a yellow exciter on top; a gantry
    crane overhead (a rail on corbels along the south wall and one on the dam's face, the yellow bridge across at
    x 540 with its trolley and the hook block hanging over the floor); the control gallery at the west end (a grated
    deck on columns, consoles, rails, a ramp up along the dam's face); and sodium light (`art.hall_lamps`: nine warm
    high-bays in two rows and six wall lamps).
  - **The Core Hall reads as a reactor hall** (`places::core_hall`): a round plinth; the fusion ring's eight coil
    housings (teal, as before in plan: the floor's cover) with steel caps; the core vessel up the middle (white, three
    coral bands, a steel cap and a yellow dome); a catwalk ring over the coils on four columns; coolant risers up the
    north wall and a feed pipe from the core to the headers; two control desks with screens on the floor (south and
    east walls); the lamps warmer (`Core Hall lamp`) and six low warm work lights (`Core Hall work lamp`).
  - **The Corkscrew** read black (its floor is in the slot's shadow): seven warm fill lamps down the slot (`Corkscrew
    fill` in `art.hall_lamps`), and the shot now looks up the path from the slot's foot.
  - **The haul trucks and PURGE** were already in (the log's previous entry): a truck at each of the three stops on
    the Shelf, the route in data, the button on the gallery console.
  - **Capture:** a `top` shot (`ortho: 1800` centred on the map's middle: the whole 1200 x 1000 m map at 16:9), the
    bird shot with `fog: Off`, two new bird shots over the plateaus (`bird_west`, `bird_east`), and three for DIRECTION_LOG
    58's pieces: `haul_truck` (a truck at its portal stop), `bird_shelf` (the haul road and its stops from above) and
    `purge_console` (the button on the gallery's console).
  - **Colour of the fill on the mesas:** the builder's `sage` is now drawn olive (scrub reads as plants; it was
    cream), and the fill's sand rock on the mesas takes its beds from 20 m lower (rust, salmon, buff), with its gentle
    slopes (dunes) in the sand's colour: small pieces of the pale cap rock had read as white boxes.

## Tests

All through the build queue, one at a time (scratch logs t10-t13, a5-a9; the last runs t13 and a9 after the Core
Hall's dressing).

- **vetf_sim, `hollow_sun` (30 tests): 28 pass, 2 ignored** (the blockout and builder exports), with the plateaus'
  fill and the new Turbine Hall: every extract reached on foot from every drop-pod point, every loot spot (288) on
  walkable ground with room for its box, no main route open over 25 m, the fill valid blockout, the haul trucks on
  the Shelf at their stops, the movers, the vent, the connectors and the geometry tests.
  (Two failures on the way, both fixed: the pipeline crossed the Mesa Road's cut, which is not a route of the cover
  check, so the path down to Swallow Row was blocked at (378.6, 712); a fallen pylon's ground loot had no room
  beside the broken arm; and a plateau rock stood on a TDM spawn point by the Comms Array: the generator now keeps
  clear of both spawn grids.)
- **val_etf, `hollow_sun::tests` (6): all pass** (with the Core Hall's and Turbine Hall's dressing and the plateaus):
  - `the_rims_are_smooth` (new): both rims walked 1.5 m back from the lip.
  - `triangle_budget`: the rock's biggest 200 m chunk 91k triangles (limit 120k), the rock 845k in all, the land
    beyond 247k (limit 250k), the site 48k (whole map about 1.14M, limit 1.6M).
  - `no_faces_flicker`, `no_slivers`, `the_walls_are_layered`, `export_hollow_preview`.
  (Fixed on the way: the two-storey houses' upper slab shared faces with the walls and partitions (now 2 cm into
  the walls, its top 2 cm under theirs, partitions 2 cm short at both ends); the Ranger Post's shelf stood in its
  wall; slivers from bed lines passing a corner of a small face (fan triangles under a centimetre across are left
  out); the fine grid first at 0.5 m blew a chunk's budget (127k), now 2 m in thirds.)

## Pictures

In `art/mocks/maps/hollow_sun/`:

- `capture/`: the 21 standard shots after the overview fixes, the plateaus' fill and the halls' dressing, and
  `contact_sheet.png`: `top.png` (ortho 1800 m, the whole map), `bird.png` (fog off), `bird_west.png`, `bird_east.png`,
  `bird_reactor.png`, `bird_shelf.png` (the haul road and its stops), `turbine_hall.png` (generators, crane, gallery),
  `core_hall.png` (the core vessel, coils, catwalk), `haul_truck.png`, `purge_console.png`, `corkscrew.png` (re-aimed
  up the path), `west_rim.png`, the canyon shots. The Corkscrew still reads dark (a maroon slot): its fill lamps help
  only a little; a brighter slot needs the sun's shadows and ambient of request 10 or an interiors entry, outside this
  map's files.
- `capture/fill/`: 33 eye-height (1.6 m) pictures of the places after the fill (the village, a house inside, the
  Comms Array and its hut, the Ranger Post, the Tram Tower, the Hoodoo Garden, the quarry, the ranch and its barn,
  the Boathouse, the Mirror Field, the Uplink, Swallow Row and a home in it, the Overlook, the crest, the Shelf, Haul
  Camp, the terminal, the Strand, the Bone Bar, the east bank, a mesa path, and the plateaus' new places: Lift Pump 2
  and its hall, the pipeline, the west pylons, the substation, the Stalled Convoy, the plane wreck, an outcrop, the
  Corkscrew's bowl), and `contact_sheet.png`.
- `capture/vent/`: the 8 vent-state shots, recaptured with this pass's binary, and `contact_sheet.png`.

## Left for later

The playable core and, since the fill pass, every place of MAP.md 4 has its buildings or its blockout. Still empty or
missing:

- The places' detail: the village, the ranch, the quarry, the Comms Array, the Boathouse and the Ranger Post are
  blockout (painted boxes, walls, stairs, cylinders); the Mirror Field's panels are ramps; the Hoodoo Garden's pillars
  are cylinders; the Tram Tower has no cabin passing over it. The Spire and the hoodoo steps (J3) have no test.
- The sandbar's blocks by the canyon mouth are still placeholder boulders; the Bone Bar's machines are single boxes.
- Movers: the Overland Tram's cabin (its timetable is in the RON and `extract_open` uses it); the haul trucks move
  only in data (they stand at their stops; the mover, two bridges and a clear lane at Haul Camp are needed, see the
  log).
- Switches: BLACK START (its numbers are in the RON; the panel, the power chain and the pylon lights are not), PURGE's
  use (its button is built; the schedule already accepts a press), the Cask Vault key.
- The layout as live data (`respawn_level_on_change`): the plan is in the log; the fill is already data.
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
- Props from Harbour's set and the map's new props (MAP.md 12); the minimap (no cached picture yet:
  `make_minimaps`).
- The plateaus' breakup is blockout: scrub as olive cylinders, dunes as wedges, washes as flat gravel strips (the
  height field cannot carve them), sheds as closed boxes.
- Interiors still read dark blue-grey (the halls, the homes): an `interiors.ron` entry (request 11) and the sun's
  shadow cascades (request 10) are outside this map's files.
- The art stands up to about a metre off the 2 m collision on the cliff faces (the collision keeps the 2 m grid).

## Requests for the coordinator

1. **Hookups** (`maps/mod.rs`, `new_maps/mod.rs` in both crates, `render.rs`): register the map (`build`,
   `scripted_at`, the art plugin `new_maps::hollow_sun::Art`, `draws_own_art`). Done by the coordinator.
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
   25.0, 30.0)))` is my suggestion. (The saw teeth of the 2 m grid's facets are gone from the art: the cliffs are
   drawn on a finer grid along the true surface, see the log's overview fixes. The collision keeps the 2 m grid.)
11. **interiors.ron, volumes:** the Core Hall (min (700, 688, 30), max (756, 744, 55), openings: the Core Portal's
   tunnel and the crest tunnel's mouth at the gallery), the Turbine Hall (min (503.5, 671.5, 2), max (600.5, 700, 20),
   its doors), the Cask Vault, the galleries and the tunnels. Until then the halls have their own lamps
   (`hollow_sun.ron` `art.hall_lamps`).
12. **lighting.ron:** the fog. The first captures are hazy past 250 m (bird.png was a flat fog colour); a desert
   profile with the fog from about 700 m (request 2) fixes the bird views. Capture jobs cannot set the fog.
13. **The sky's clouds** (Harbour's sky, `harbour::sky`, which this map spawns as it is): hard straight cut edges and
   dashed seams in canyon_mouth.png's top. Not this map's code.
14. **Capture shots and states:** `game/assets/data/capture/hollow_sun.ron` (15 standard shots) and a `vent` state
   (quiet, warning, venting, flood, dry, refill) registered in `new_maps/hollow_sun/mod.rs`.
15. **An extraction raid on HOLLOW SUN** (the fill pass): a mode hookup that spawns players at
   `raid::raid_spawns(level)` (the drop pods, by side), shows `raid.extracts` on the minimap and ends a player's raid
   at an open one (`raid::extract_open(id, t, power, schedule)`; the stand time and the radius are in the RON). The
   tests already walk from every pod point to every extract.
16. **The builder's layer:** when it loads in-game, `hollow_sun.ron` `fill` can be copied into it as it is (the same
   fields); `places::fill` then drops it.
17. **The haul trucks' mover** (DIRECTION_LOG 58): a scripted mover posed from the tick along `haul_trucks.route`
   (5 m/s, 20 s at each stop, two trucks half a cycle apart, pushing and never hurting), replacing the static trucks of
   `places::haul_trucks`; the route needs bridges over the Outfall Slot and the Corkscrew where they cross the Shelf
   and Haul Camp's bowser moved out of the lane (all in this map's files; say if I should do them).
18. **PURGE's button in play:** F at `vent.purge.console` adds the press to the vent `Schedule` on the host, which
   sends it once (`Schedule::accepts` says whether it would move the clock).
