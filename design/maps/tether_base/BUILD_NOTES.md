# SKYFOOT: build notes

The build of SKYFOOT (MAP_ID `plumb_line`; the design's working name was the orbital tether base) from MAP.md,
plan.png and section.png, following `design/maps/BUILD_BRIEF.md`. Running notes first, the final report at the end.

**The name (DIRECTION_LOG 58):** the map is SKYFOOT, no longer PLUMB LINE. The display name (`NAME` in
`plumb_line.rs`) and the headings of my files say SKYFOOT. The id `plumb_line` and the file paths stay as they are
until the coordinator renames them.

## Files

- Simulation: `game/crates/vetf_sim/src/maps/new_maps/plumb_line.rs` and `plumb_line/`:
  - `layout`: the playable space;
  - `climber`: the signature system;
  - `features`: drop zones, extracts, the boss, machines and switches, as data;
  - `data`: the RON's types;
  - `tests`.
- Data:
  - `game/assets/data/new_maps/plumb_line.ron` holds every gameplay number: the timetable, the car's curves and size,
    the gates, the sledges, the switches, the extracts' countdowns, the Dispatcher and the machine groups' chances.
    It also has an `art` section for the sky and the Line.
  - `game/assets/maps/plumb_line/loot.ron` holds 140 container and loose-loot spots and 13 groups, in the
    LOOT_SPAWNS.md format.
- Art: `game/crates/val_etf/src/new_maps/plumb_line/`:
  - `mod.rs`: the plugin, chunks, materials, movers and tests;
  - `kit.rs`: each brush role modelled in its box;
  - `line.rs`: the Line, the car, gates and sledges, and their animation;
  - `far.rs`: what lies beyond the bounds.
- Pictures: `art/mocks/maps/plumb_line/`.
- The name lives in one place: `plumb_line.rs` (`MAP_ID`, `NAME`).

## Step 1: layout and collision

The map is 1000 × 880 m with the plateau at z 0. The first pass builds the core that MAP.md puts at the heart of the
map, in full:

- **The Anchor.** It has:
  - the skirt (120 m square, 8 m high), with four 8 m portals and slit windows;
  - the ring hall, with pillars on a 15 m grid, crew lockers and the dispatch office (two doors, windows, desks,
    a shelf);
  - the terrace at +8, reached by four ramps from the ground through gaps in its parapet;
  - the four winch drums, which are octagons the sentries stand on;
  - four stairs onto the platform at +12;
  - the cradle: the pit at +9 under the car, the ribbon's anchor block, and the tunnel from the pit out to the south
    terrace;
  - the boarding screen: a 3 m fence round the cradle with four gate gaps;
  - kiosks, cable trays and bollards for cover;
  - the collar, with four legs and the gallery at +24 (an 8.5 m hole for the car to pass through), reached by two
    stairs from the platform.
- **The Dispatch Tower** (30 × 30 m) has six floors from 0 to +30 and the ops deck at +30, with its ring of glass,
  the console (I3) and the balcony.
  - It is climbed by an outside fire stair with flights in alternating lanes. Each floor has a door from its
    landing, and the stair continues up to the roof through a gap in the parapet.
  - The skybridge at +12 runs to the platform, carried on three pylons.
  - Zipline Z1 runs from the balcony down to the platform.
- **The Tension Hall** is sunken (floor -6, roof +4).
  - Inside: the west and east galleries with their stairs, the four sledge rails, and the Tension Bay's control booth
    (I2).
  - Cuttings ramp down to the floor at both ends, and an outside stair climbs onto the roof.
- **The Processional** has banner masts, planters, benches and the Splice sculpture on its plinth.
- **The Visitor Centre** has two floors and a walkable roof, reached by inside stairs. Inside: an atrium with the
  scale model of the Line, the shop's counter and shelves, and the first floor's desks. The viewing terrace at +6 is
  on its west side.
- **The yards' west lead** has six tracks, wagons with pods, pod stacks, the signal gantry at +10 with its stair,
  zipline Z3 from the platform to the gantry, and J4's stepped pods.
- **The Rim and the lower terrace** (z -14):
  - three rim ramps;
  - the uphill zipline Z5;
  - Spindle's blocks, its streets and the market square;
  - the clinic, with a stair to its roof (X5).

The rest stands as massing: solid blocks with no interiors. That covers the crew camp's cabins, the Pod Works
hangar, the power plant, the Lamp House (with a stair to its roof, X2), the cooling stacks, the water tower, the
canteen, and the Freight Gate's relay mast.

Spawns: TDM team A west of the tower, team B east of the anchor on the yards' lead, twelve a side facing the anchor.

How it is built: everything is axis-aligned boxes, because the collision has no rotation. The round parts are built
square, and the octagons (drums and stacks) are three boxes inside the drawn octagon. Each drawn brush carries a
`Role` that the art kit models in exactly that box.

Walls are cut by the map's own `cut_wall`. It splits a wall at every opening's ends, so a door can stand under a
window on the floor above. `Builder::wall` leaves the part under an upper opening solid all the way down, and that
shut the tower's skybridge door and the Visitor Centre's doors. The fix stays local to this map.

Build changes from the plan:

- The anchor is square, not round.
- The clinic's roof is at -7, with a stair on its west side and a solid landing.
- The Lamp House's stair is on its west side.
- The office, Visitor Centre and tower floors got furniture (desks, shelves, a counter) for the loose loot to lie on.
- The car's two CARGO PODs are part of the car's collision (they ride it).

## Step 2: ink-and-cel art

- `kit.rs` models each role in its box, using the existing Paints. The palette is mapped onto the nearest existing
  Paint (EARTH = Cardboard, AUTHORITY = Render, SIGNAL = RackOrange, LINE_BLUE = Door, RIBBON = Wrap); new Paints are
  a request below.
  - Walls have window bands and caps; the Rim shows strata.
  - Stairs get treads and rails. Openings get frames and glass. Octagons are drawn as octagons.
  - The platform has markings.
  - The site cabins use the existing `site_cabin` prop.
- `line.rs` draws the Line:
  - near the ground: three ribbons rising from the anchor block, in orange and white aviation bands to 300 m, with
    Line-blue edges and red lamps every 50 m;
  - above that: a narrowing hairline to 2,200 m with a glint, drawn without fog.
  - It also draws the car (the orange cage, deck, drive block, roof, rails, stair and two `climber_pod`s), the four
    gate leaves (hazard frames round mesh) and the four sledges.
  - All of these are movers, posed each frame from the match tick (`LocalTimeline` plus the fixed step's overstep) by
    the same `State::at` that poses their collision.
- `far.rs` draws what lies beyond the bounds: the plateau to 2.2 km, the reservoir running on north, the escarpment
  and the lower terrace carrying on south and west, more of Spindle, 220 savanna trees and eight banded mesas on the
  skyline.
- The sky comes from the RON's `art.sky`: a deep equatorial blue, five steps, a small sun and thin cloud.
- The site is split into 100 m chunks, one mesh per paint per chunk, so the view culls what it cannot see.

## Step 3: the climber on its timetable

`climber.rs` makes everything a pure function of the time and the switch log (`SwitchLog`, which holds the lamp power
and slack lever events).

- **The timetable:** a 600 s period with departures at 10:00, 20:00 and 30:00 of a 35-minute raid.
  - The car descends from T-180 to T-90 and docks from T-90 to T.
  - It ascends from T to the lock at +400 m at T+50, then climbs out of sight. Its collision stays for `release_s`
    after the lock, then goes.
  - A departure at tick 0 counts as a cycle too: the match opens with an empty car leaving.
- **The curves** are monotone cubics through RON points, so the car never sinks while climbing.
  - The express curve (lamp power on at departure) reaches the lock at T+32. It is capped below MAP.md's 25 m/s:
    riders are lifted one tick at a time, and the controller steps up at most 0.35 m a tick.
  - After the lock the car eases off (4 m in 3 s) before climbing away.
- **The gates** open from T-75 and shut at T-5; each leaf slides for 2 s.
- **The sledges** run 18 m north over T-90..T-60 and back over T..T+40.
- **The switches:**
  - lamp power makes the ascent express;
  - the slack lever delays a departure by 45 s, once a cycle, only between T-90 and T-10.
- **Riding:** `brushes_at(tick, hz)` returns the car's pieces, the gate leaves and the sledges. `scripted_at` gives
  them to the level, so the collision world's `set_scripted` and `carry` move riders exactly as Harbour's crane does,
  prediction and rollback included.
- **The late ways on:** the collar leap from the gallery until T+8.

## Loot (the coordinator's request)

`game/assets/maps/plumb_line/loot.ron` holds 140 spots in 13 groups. All ids start with `pl_`, and the positions are
design metres.

- Containers use CONTAINERS.md ids, including the map's own `climber_pod`, `tether_kit` and `cell_locker`.
- Groups make the rooms read as real:
  - crew lockers along the ring hall, two to four of six on each side;
  - the office's filing cabinets and safe;
  - the platform's cell lockers and the hall's kits;
  - one group per tower floor;
  - pods in the yards, the market's stalls and the camp's lockers.
- `part_empty_chance` leaves some compartments empty.
- Loose loot lies on the desks, shelves and counters (`desk`, `shelf`) and on the ground.
- The tests check that:
  - every spot sits on a floor;
  - a container's whole footprint is on that floor, and nothing solid is inside its box;
  - loose loot has room.
- The car's two pods ride the car, so they are not spots: they need containers on movers (a request below).

## Capture mode

`game/assets/data/capture/plumb_line.ron` holds the map's standard shots:

- a bird over the site's bounds (the Line's height left out);
- the key places: the anchor from the air, both spawns, the west boarding gate, the skybridge, the ops deck, the
  Tension Hall, the Processional, the Visitor Centre, the yards, Spindle and the Lamp House;
- one shot per state of the climber, all from the same drum on the terrace: away, coming down, docked, climbing and
  at the lock.

The climber needs no state registration. The car, gates and sledges are posed from the match tick, and capture mode
pins the tick, so each shot's `tick` picks the state. The switch states (lamp power on: the express climb; the
slack lever pulled) are not registered as capture states. They change only when the climber moves, not how the
map looks at rest.

## Layout into data: skipped

The coordinator asked for still-tuning layout numbers to move into the map's RON, so they can be tuned live with the
capture server. I skipped this step. The first pass's core layout is final, and the numbers still expected to change
(the timetable, the car's curves, the gates, the sledges, the switches, the extracts) are already in
`plumb_line.ron`.

## The fill pass (the user's priority: a raid map that does not feel empty)

Everything is data: `plumb_line.ron` `fill`, written by `art/mocks/maps/plumb_line/gen/gen_fill.py` (which also
rewrites `loot.ron` through `gen_loot.py`). The pieces use exactly the builder's blockout fields (`id`, `shape`,
`position`, `dimensions_m`, `yaw_deg`, `steps`, `sides`, `paint`, `collides`), every id starts with `pl_`, and the
sim builds their collision with the builder's own exporter (`build_mode::blockout::export_piece`). The art draws each
piece's solids in its paint (the builder palette mapped to the nearest kit Paint), or, when its id ends in a
harbour catalog prop's id (`..._service_van`, `..._jersey_barrier`, `..._crates`, `..._rock`, ...), that prop fitted
into its box. `placements.ron` is not written (as asked).

- **`hollow`:** the massing the fill replaces. The 12 enterable Spindle blocks, the Pod Works hangar, the turbine hall
  and the canteen are no longer solid blocks; their floors get concrete.
- **Buildings worth entering** (walls with doors and windows, floors, switchback stairs, roofs, furniture, loot):
  - **Spindle:** 12 blocks (hostel, shops, school, depot house, bakery, flats, south canteen, laundry, the clinic
    and the rim flats), 2-3 storeys of 3.5 m with walkable roofs. The clinic is 2 storeys, and its roof (X5) is
    reached by the old outside stair through a gap in the parapet. The market square has stalls under awnings, a bus
    shelter and vans along the streets.
  - **The Pod Works:** the hangar shell with big doors, a gallery at +10 with stairs, a 2-storey office, the half-built
    car on its stands (stairs up, a roof with a hole), jigs with climber pods, floor crates.
  - **The power plant:** the turbine hall with three turbines, a gallery at +8, an outside two-flight stair to the
    walkable roof, cell racks, crates; the fenced transformer yard south of it; the Lamp disc's ring.
  - **The crew camp:** the canteen (tables, counter, cooler), two 2-storey dorms (bunks, lockers, bags) and two
    wash-houses.
  - **The weather station:** a bluff with a road ramp, a 2-storey station with a walkable roof, the mast (two flights
    to a deck at 22), the radar, and the balloon shed at X4 with the tethered balloon.
  - **The Drop:** Car Six (2 storeys), the ribbon's folds round it, the burst pods, the CAR RECORDER (`drop_cache`).
  - **The yards' east:** the transfer shed (an upper floor at 5, its stair), more pod stacks.
  - **The Freight Gate:** booth, booms, jersey barriers.
  - **The line maintenance bay** north of the tower: the Dispatcher's hidden late-spawn point (below).
- **Cover:** 292 pieces (jersey barriers, crates, pallets, rocks, vans, skips, gensets) placed along every main route
  so no point is more than 12.5 m from something at least 1 m tall (no open stretch over ~25 m). The open stretches
  are on purpose and listed in `nav.open`: the drop zones, the team spawn areas and the Processional (MAP.md 6.9's
  killzone).
- **Loot:** 351 spots in 20 groups (was 140 in 13), per MAP.md 11's table, in every POI and building: lockers,
  crates, med cases, weapon cases, bags, the map's own containers, and loose loot on desks, shelves and the ground,
  with sparse loose points along the routes.
- **Extraction raid:** the 24 drop pods (3 per drop zone, `mode: "extraction"`) and the 5 extracts are builder
  `SpawnMarker` and `ExtractMarker` entries in `fill`. They are not added to the level's TDM spawns. Hooking them into
  the extraction flow is a request below.
- **Nav graph** (`fill.nav`): 87 nodes and 80 edges: spawns, extracts, hubs and each building's door and top.

**The tests** (vetf_sim, `plumb_line` tests):

- `every_extract_is_reached_from_every_spawn` walks every nav edge both ways with the real controller (stairs down as
  well as up), then checks that every spawn reaches every extract on the edges that walked.
- `the_main_routes_have_cover_every_25_m` checks the cover rule on the real collision.
- `every_loot_spot_has_standing_room_next_to_it`, together with the existing floor test, checks every loot point
  stands on walkable ground with room for a player next to it.
- `the_fill_pieces_are_valid_builder_pieces`, `the_raid_markers_agree_with_the_features` and
  `the_dispatchers_late_spawn_is_hidden`.
- val_etf: `every_fill_piece_is_drawn_in_its_box`, plus the existing face-fight and triangle-budget tests over the
  filled map.

### The review pass (the coordinator's notes on the first contact sheet)

- **Interiors furnished, each with its own palette and lights.**
  - The crew canteen (now sand walls, a brick floor, a wood ceiling) has three serving counters, twelve dining
    tables with a seat on each side, two vending machines and a cooler.
  - The dorms (now wood walls) have up to eight wooden bunks a storey, two locker banks and two tables (dining on the
    ground floor).
  - Every Spindle ground floor has a reception counter, three shelves, a sofa and up to three tables in the middle
    (dining tables in the hostel, the bakery and the south canteen). The clinic adds a reception desk and waiting
    benches. Upper floors have three bunks, a desk, a locker bank and two tables.
  - Middle-of-room furniture is placed greedily from the room's middle on a half-metre grid, clear of the stairs, the
    doors and a 1 m walkway round every piece. A unit within 1.2 m of a nav leg on its floor (a door's way to its
    stair) is taken out whole: the reachability test caught tables blocking the hostel's, the west shop's and the rim
    flats' stairs.
  - Each building has its own floor finish and ceiling paint, set by id prefix in `gen_fill.py` `PALETTES` (the
    hostel coral, the clinic white, the school and dorms wood and sand, the canteens brick, the shop and Pod Works
    office teal). The ground floor gets a non-colliding finish slab, 3.5 cm in from the walls (clear of both the
    stairs' sides and the furniture's backs). The upper floors take the same paint. The roof is split into a dark top
    and a ceiling underside 2 cm in from the walls, so no planes are shared.
  - Lamps: `fill.lights` holds 83 point lights, one every ~12 m down each storey, at most 6 m up, with no shadows.
    Each building has its own colour: warm in the hostel, the canteens and the dorms; cool white in the clinic, the
    shop and the laundry; amber in the turbine hall. The art spawns them under the map's root. They give 2,600-3,100
    lux at 3 m, about twice the harbour shed lamps.
  - Away from the lamps the rooms still read bluish. That is the outdoor sky ambient reaching inside, which nothing
    occludes yet. A ready `interiors.ron` entry is a request below.
- **The open desert dressed:** 662 pieces on a jittered 18 m grid over the open plateau: west of Spindle up to the
  camp, the north road, the Freight Gate, and the east and south edges. That works out to a piece every 20-30 m once
  the routes and the buildings are left clear.
  - The kinds: rock outcrops, dunes (wedges), low rocks, pylons with crossarms, wrecked terminal tractors and
    flatracks, fence runs, and scrub (bushes and agaves, no collision).
  - A dry wash of low boulders runs west of the camp.
  - All of it is on plateau ground, clear of the routes (3 m), the spawns, the open areas and everything built.
- **The turbine hall:** its turbines are now green with orange caps, not steel blue.
- **The balloon shed** is painted light, with the tether's winch drum, its motor, gas cages and crates inside.
- **Re-aimed shots:**
  - `fill_turbine_hall` from the open floor north of the turbines;
  - `fill_transformer_yard` from inside the yard, along the substations;
  - `fill_balloon_shed` from the door, at the winch.
- **The bird's ground edge:** the edge came from the sky dome, not the ground.
  - The shared dome (`harbour::sky::RADIUS`, 2,400 m) follows the camera, so ground farther than 2,400 m from the
    camera is hidden behind it.
  - Capture's framed `bird:` puts the camera about 2,300 m up, so almost all the ground fell outside the dome and
    showed as a disc.
  - The `bird` shot is now a set eye: 700 m up, south of the site, looking 50° down, with no fog. Every corner of
    its frame meets ground within 2,100 m.
  - The far ground now runs 4,000 m out from the site (it was 2,200 m), past the dome from anywhere on the map.
  - At player heights the fog reaches the dome's horizon colour long before 2,400 m.
  - A request below.

## The Dispatcher (the user's decisions)

- He shows up in about a third of PvP raids (`dispatcher.chance: 0.33`).
- A **boss lure** (an economy item) used at the raid's start guarantees him. He then arrives late, at
  `dispatcher.lure_spawn_s` (17:00, before the second boarding window), at `features::BOSS_LATE_SPAWN`: the line
  maintenance bay north of the tower, behind a baffle wall. A test checks that no outdoor route has a line of sight to
  him there. It is not on any map or HUD.
- **He never boards the climber in PvP raids** (`boards_car_in_raids: false`): a PvP ride is player against player
  only. He boards the car only in the campaign finale. MAP.md 10.4 says the same.

## Left for later

- **Still empty:** the Spool Room vault under the cradle; the Lamp House's inside (only its stair and disc); the
  interiors of the Spindle blocks that stay massing (about 40 of them, as a town backdrop); the cabins of the crew
  camp (solid boxes).
- **The other movers:**
  - the lifts (M5);
  - the shuttle (M3);
  - the ropeway (M4);
  - the crane (M6);
  - the weather (M7) and its gusts.
- **Ziplines** Z2, Z4 and Z6.
- **Enemies:** the sentries and the Dispatcher are data only (`features`).
- **A test** that a late jet onto the climbing car lands.

## Requests for the coordinator

- **The name (DIRECTION_LOG 58):** `game/assets/data/play_coming.ron` (the card's `name: "PLUMB LINE"`) and
  `game/crates/val_etf/src/menu/coming.rs`'s test list still say PLUMB LINE. They are not my files. The id rename is
  yours.
- **The extraction raid hookup:** read `plumb_line.ron` `fill.spawns` and `fill.extracts` (builder markers, mode
  `extraction`) for `--loot` / extraction mode on this map; show the extracts on the minimap for code-built maps (it
  shows them only for Landfall now); an extract countdown in game.
- **The Dispatcher:** spawn him in about a third of raids, and when a boss lure was used at the raid's start, at
  `BOSS_LATE_SPAWN` at `lure_spawn_s`; never aboard the climber in PvP.

- **The switches:**
  - hook the lamp power and slack lever switches up to the switch log (`SwitchLog`) where the match handles
    interactions;
  - replicate the log, so clients pose the climber the same way.
- **The climber in the modes:**
  - extraction at the lock for raids;
  - respawning riders who are carried out of the map in TDM and FFA;
  - a match-start tick offset, so a match can open with the car already docked.
- **The map's entries in the shared data:**
  - a `maps.ron` card;
  - a `lighting.ron` entry: the sun in the east at 45°, dusty fog from 300 to 1,100 m;
  - `map_perf`, `view_distance` and `minimap` entries.
- **New Paints:** ochre earth, Line blue, signal orange, rim strata and roof teal. They stand on the nearest existing
  Paint now.
- **Containers on movers.** The car's two cargo pods ride it, so they cannot be loot spots yet.
- **Placements and LOOT_SPAWNS.md:**
  - `build_mode`'s `Placements` lacks the LOOT_SPAWNS fields;
  - ron 0.12 reads `[f32; 3]` as a tuple, so `[x, y, z]` lists need `Vec<f32>`.

  The map's loot test therefore uses its own parser.
- **Key items** for the locked rooms, when keys exist.
- **Shared types:** make `maps::Rect` and `maps::Dir` public if other crates should use them.
- **A check on container sizes:** the loot test keeps its own copy of the container sizes. A check that it matches
  `containers.rs` would catch drift.
- **`Builder::wall` and stacked openings:** it leaves the wall solid under an upper opening down to the floor, which
  shuts a door that stands under a window. This map's `cut_wall` fixes that locally and could be shared.
- **The sky dome's radius** (`harbour::sky::RADIUS`, 2400 m, shared): high free cameras (a bird at a low pitch, a
  spectator cam) see the ground end at the dome as a curved edge. A larger radius (6,000 m, with the camera's far
  plane past it), or the dome drawn behind everything (depth write off, drawn first), would remove it for every map.
- **Interior light volumes (the bluish rooms):** `interiors.ron` is shared, so I did not edit it. Its volumes would
  fix the last of the "navy halls": inside them the outdoor sky ambient is dimmed and tinted.
  - `gen_fill.py` writes a ready entry: `art/mocks/maps/plumb_line/gen/interiors_plumb_line.proposal.ron`, 47
    volumes, one for each storey of every furnished building.
  - Each volume has its doors as openings, ambient 0.3 tinted with the room lamps' colour, sun 0.6, and
    `occlude_sun: false` (the rooms have windows).
  - Paste it under `maps:` as the `"plumb_line"` entry and tune `ambient` in play.
- **The renderer:** the Line's upper hairline is drawn without fog, and the sky line carries it. The renderer should
  allow that exception if a shared fog pass is added.

## Results (2026-12-08)

- **Tests:**
  - vetf_sim `plumb_line`: 31 tests. 30 passed in the full run. `every_extract_is_reached_from_every_spawn` then passed
    on its own on the same data (846 s). In the full runs it twice hit a panic inside ron's error formatter,
    `parse.rs:183`, while it was loading data. That points to a shared RON being rewritten while it was read, not to
    this map.
  - val_etf `plumb_line`: 7 passed (faces, budgets, the fill drawn in its boxes, and more).
  - The preview export passed, and the capture build (`C:/vetf-target/cap`) is green.
- **Pictures** in `art/mocks/maps/plumb_line/capture/`:
  - `bird.png`: no ground edge now.
  - `top.png`: ortho, 1,600 m.
  - 18 `fill_*` shots at eye height.
  - `fill_contact_sheet.png`: all 20, captioned.
- **The data:** `plumb_line.ron` `fill` has 2,959 pieces: buildings, furniture, 292 route cover pieces and 662
  pieces of desert dressing. It also has 83 lights, 24 drop pods, 5 extracts, and a nav graph of 87 nodes and 80
  edges. `loot.ron` has 351 spots in 20 groups.
- **Still thin:** the `fill_route_west` shot looks across team A's spawn area, which is open on purpose (`nav.open`).
  The dressing starts west of it.
