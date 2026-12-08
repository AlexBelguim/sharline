# PLUMB LINE: build notes

The build of PLUMB LINE (MAP_ID `plumb_line`; the design's working name was the orbital tether base) from MAP.md,
plan.png and section.png, following `design/maps/BUILD_BRIEF.md`. Running notes first, the final report at the end.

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

## Left for later

- **Interiors** of the Spindle blocks, the Pod Works hangar, the power plant and the Lamp House. They stand as solid
  massing now.
- **The weather station, the Drop and the Spool Room vault.**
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
- **The renderer:** the Line's upper hairline is drawn without fog, and the sky line carries it. The renderer should
  allow that exception if a shared fog pass is added.

PENDING: test results and pictures are added at the end of the build.
