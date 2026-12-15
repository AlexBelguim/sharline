# Harbour Front: build notes

**V2 (2026-12-15): `V2.md`** has the new ground, the sections, the raid and the current playtest checklist. What is
below is the first build.

The map's session writes here: running notes, the report, and requests for the coordinator (files this session may
not edit). Layout: `LAYOUT.md`. Code: `game/crates/maps/harbour_front/sim/` (layout, collision,
port), `game/crates/maps/harbour_front/art/src/` (art). Data: `game/assets/data/new_maps/harbour_front.ron`
(the port's numbers), the `harbour_front` entry of `game/assets/data/frontline.ron`, and
`game/assets/maps/harbour_front/loot.ron`.

## What is built

### 1. Layout and collision (`vetf_map_harbour_front::layout`)

- Harbour Yard as it is (its brushes, without its own outer bounds), plus five new sectors, in the yard's frame (the yard
  keeps its coordinates):
  - **The street** (x -15 to 165, y -18 to 0): kerbs and verges, bus shelters, parked trailers, jersey barriers. The
    port gate is a canopy over two lanes, with a booth island between them. From a booth's roof a jet reaches the
    canopy.
  - **The depots** (two sheds, mirrored on the axis x 52.5, y -48 to -18): roller doors to the street, dock doors to
    the court between them, a storage deck with its stair and racks inside. The court's south wall is 3 m high. Nobody
    stands on the roofs: they are clipped and drawn as sawtooth roofs.
  - **The block** (x 105 to 165, y 0 to 44): six columns of stacks 1 to 4 high in three bays. Two yellow gantries run
    on rails at x 112 and 142. The transfer lane is x 113 to 117, the east road x 144 to 165.
  - **The apron** (x 105 to 256, y 44 to 62): a screen stack at its west end, the two quay cranes (x 161.6 and 214.4)
    with legs, bogies and 3.2 m walkway beams at 12 to 13.6 m. Each crane has a stair tower of five switchback flights
    on its land side, up to the walkway. Hatch covers stand on the apron as cover, and bollards line the quay edge.
  - **The ship** (x 125 to 255, y 65 to 95, deck at 12 m): hatch covers per bay, deck stacks (rows left empty where
    the quay cranes work), the accommodation block with a corridor through it at deck level and two open decks above,
    the forecastle at 14.4 m with stairs, and a gangway from the quay. Its rails are clips drawn as rails.
- Bounds: perimeter clips at x -15 to 256, y -60 to 97, ceiling 28 m. The water east of x 104 has no floor, so a
  player who falls in dies at the kill height (-8). Quay-edge clips stand 3 m high where the ship's gap is not.
- Spawns:
  - FRONTLINE: per stage in `frontline.ron`. Only the harbour_front entry was edited. At P3 the teams use Harbour
    Yard's team deathmatch strips (x 5-7 and x 98-100), less y 35-40, where a gap in the screen stacks looks onto the
    post. At P1 and P2, A spawns on the verge behind the sheds, because inside them the dock and roller doors line up
    on the gate.
  - TDM: Harbour Yard's.
  - FFA: `harbour_front::ffa_spawns()` (Harbour Yard's for now; see the requests).

### 2. Art (`vetf_map_harbour_front_art`)

- `pieces.rs` draws every new piece in its own collision box. Pieces the Harbour kit already draws go through it:
  stacks, racks, stairs, the storage decks and rails, barriers, bollards and the quay wall. The new pieces are drawn
  here: the canopy, booths, shelters, depot walls and sawtooth roofs, the court wall, hatch covers, the hull, the
  forecastle, the accommodation block, the walkway gratings, fences, ship rails, door frames, gantry rails and the
  gate's stop lines.
- `scenery.rs` is a copy of Harbour Yard's `surroundings.rs`, because it is private there and the play space had to
  come out of it. A note at its top says so. Removed: the ground under the play space, the yard fence, the stacks the
  block replaces, the berth ship's play part, and the terminal lanes. The quay cranes' frames stay scenery: their
  legs, bogies and walkway beams have collision in the sim, and the art draws over it.
- The map's south edge (y -60, behind the depots' verge) is the port's perimeter: a chain-link fence just outside the
  bound and a grassed berm rising 4 m behind it with a row of trees on top (`scenery.rs`, `perimeter_fence`, `BERM`
  in `hill_height`). It was a bare beach strip at sea level and read as unfinished.
- The street's traffic island has a concrete top with hazard noses at its ends (an all-dark top read as a hole).
- `mod.rs`:
  - Spawns the site in 64 m chunks (casts shadows), the port beyond (no shadows), the sea and the sky.
  - Spawns the yard crane's parts (Harbour Yard's plugin animates every `YardPart`).
  - Spawns the working port's movers, posed from the match tick each frame (`animate`), the same way their collision
    is posed: trailers, tractors (one per cab colour), boxes (one per colour per box place), gantry parts, quay crane
    trolleys and ropes.
  - `draws_own_art("harbour_front")` is true.

### 3. The working port (`vetf_map_harbour_front::port`)

- **Trucks.** Two routes, numbers in `harbour_front.ron`:
  - **The port run:** in from the street's west end eastbound on the south lane (y -8.3), a stop at the gate (x
    52.5), on east and north up the east road (x 158) to the apron, a stop under each quay crane (x 161.6, then
    x 214.4), a loop round the turning circle at the east end, back west along the apron's north lane (y 55), south
    down the transfer lane (x 116) with a stop under a gantry (bay 1 or 2), and out east along the street's south
    lane. Trucks never cross each other: in and out share the south lane one way, and the apron has a lane each way.
  - **The depot run:** in from the street, reverses into a depot dock, unloaded there, out westbound on the north
    lane (y -3.7), which only depot trucks use.
  - A truck is a tractor and a trailer: three axles chained along the path (front axle, kingpin, back axle), driven at
    60 Hz with acceleration, cornering speed and stops. It is worked out once at load, so the pose at any tick is a
    lookup.
- **The master loop** (480 s: 12 port trips 40 s apart, plus the depot trips). Each trip takes a truck slot.
  `Plan::find` chooses which boxes start where, so every crane visit finds exactly one of crane and truck holding a
  box.
- **Cranes.**
  - The gantries drive along their rails to the truck, run the trolley over it, lower, latch, hoist, set the box on
    their own buffer stack spot, and so on.
  - The quay cranes do the same between the trucks and a ship cell.
  - A box changes hands at the moment the crane latches or lets go.
- **Collision.** Every moving piece is a brush, set each tick through `scripted_at`, the same as the yard crane:
  - trucks: trailer, cab and box, as oriented boxes;
  - gantries: legs, bogies, beams, trolley, cab, spreader, hung box and spot box;
  - quay cranes: spreader, hung box and spot box.
  
  A piece that is not on the map is parked under the world. Players can stand on trailers and boxes and ride them
  (`carry`). It is a pure function of the tick, so prediction and rollback stay exact.
- **Pushing** (`movement::mover_push`, `CollisionWorld::mover_push`). A mover that moves into a player shoves them:
  ahead along its motion, or sideways out through its nearest face, and only to a free spot. Their velocity into it is
  removed. It never hurts. Pushing runs before the stuck check, so a player in a lane is shoved, never trapped.

### 4. Part 2: trucks under Harbour Yard's yellow crane (DIRECTION_LOG 54)

Claude's calls, for the user to check in the playtest:

- **Where the lane runs.** The yard's south corridor (y 17-22, between the warehouse and the yard's stacks) is the
  one open east-west strip the crane can reach without crossing a spawn strip or moving cover. The lane is one-way:
  trucks turn in off the public road through a gate in the south fence at x 16, north up the yard's south-west, east
  along the corridor (lane middle y 18.8), south through a second gate at x 89 and out. The gates mirror each other
  about the axis.
- **The crane reaches it by a cantilever.** Its legs stay where they were, but its beams now run on 3.3 m past the
  south legs (to y 16.9), high over the warehouse's eaves, so the trolley and spreader can work a truck in the lane
  under it, as a real cantilever rail gantry does.
- **The loop** (`harbour_yard/crane.rs`, `ROUND`, 471 s):
  1. the middle box is shifted;
  2. the west box is loaded onto an empty truck, which drives off with it;
  3. the same for the east box;
  4. the middle box is shifted again;
  5. a loaded truck brings the west box back, onto its other spot;
  6. the same for the east box;
  7. both are shifted home.

  So the west and east cover changes more than before: a box is gone for a while, then comes back somewhere else.
- **Moved:** the south-west pallets, and their mirror, from the corridor to the inside of the lane's turns. One
  free-for-all point and its mirror, from (22, 18.5) to (22.5, 14.2), also inside the turn: it was in the lane.
- **Harbour Front** embeds the yard without its truck lane (the street runs where the yard's trucks would come in).
  Its yard crane runs the old loop without trucks (`crane::CLASSIC`), in both collision and art. It has the
  cantilever too.
- **Files:**
  - `vetf_sim/src/maps/harbour_yard/crane.rs`: the crane module, moved out of `harbour_yard.rs`, with the truck jobs.
  - `harbour_yard/trucks.rs` and its tests.
  - `game/assets/data/harbour_yard_trucks.ron`: the trucks' numbers.
  - `val_etf/src/harbour/yard_trucks.rs`: the trucks' art and the lane's markings.
  - Gates in `surroundings.rs`'s fence.
  - `capture/harbour_yard.ron`'s `trucks_crane` shot moved to frame the loading place.
- The trucks reuse Harbour Front's truck model (`port::drive_route`). They are collision that moves, a function of the
  tick, and they push and never hurt. The public road's scenery trucks run on each player's frame clock, so one of
  them can now and then drive through a yard truck out on the road.

### 5. Layout numbers in data, live reload: skipped

The coordinator's step to move the still-changing layout numbers into `harbour_front.ron`, read by both crates, with
`respawn_level_on_change`, was skipped: the map is nearly done. What was still being tuned is in RON already: the
truck routes, paces, stops, offsets and crane timings in `new_maps/harbour_front.ron`, the FRONTLINE spawns and posts
in `frontline.ron`, and the yard trucks in `harbour_yard_trucks.ron`. The sim's `port_report` and `spawn_report`
read those files from disk, so they can be tried without a rebuild. The sector layout (walls, stacks, ship) is final
and stays in `layout.rs`. If the playtest asks for layout changes, that move is the next step.

## Tests

`cargo test -p vetf_sim --lib new_maps::harbour_front` (26 tests, two tuning reports ignored):

- **The level:** it builds with the yard inside and its movers; team spawns stand on the ground; every FRONTLINE
  spawn stands in its area on flat open ground; no spawn sees its live post's zone; every post stands on open,
  reachable ground; every drawn brush has art; nothing static overlaps the port's lanes, cranes or trucks at rest.
- **Routes**, walked with the real character controller (jumping when it stalls, never inside anything):
  - the depots' verge, through a depot, to the court and the gate;
  - the gate, into the yard, on into the block;
  - the block, up a quay crane's stair tower to its seaward beam;
  - the gangway, across the deck into the well;
  - the accommodation's two decks;
  - the forecastle;
  - a depot's stair to its storage deck.
- **Layer changes by jet:** the seaward beam to the deck; a booth's roof to the gate canopy; a four-high stack to a
  resting gantry's beam.
- **The port:**
  - the loop works out: every trip placed, the box plan sound, at most 4 to 9 trucks on the map at once;
  - every crane latches while its truck stands under it;
  - no two trucks ever meet, and none runs into the map (every 0.1 s over the whole loop);
  - no crane part runs into the map or a truck;
  - no spawn is ever in a truck's or a crane's path;
  - the movers are a pure function of the tick: the same tick gives the same brushes, the loop comes round, and
    nothing moves more than a truck or crane can in a tick.
- **Pushing:** a moving box shoves a player ahead of it; it shoves a pinned player out at its side; on the real map,
  a player standing in the eastbound lane as trucks come by is never inside a truck.
- **Tuning reports** (ignored; they read the RON from disk, so numbers can be tried without a rebuild):
  - `port_report` (`HF_RON`, `HF_LEGS`): the loop, crane legs and every clash.
  - `spawn_report` (`HF_FRONT`, `HF_PROBE="post,x0,y0,x1,y1,z"`): spawns that see their post, and a map of a rect's
    hidden ground.

`cargo test -p val_etf --bin val_etf new_maps::harbour_front` (4 tests, plus the ignored preview export): it draws
its own art and only its own; the art builds within budget, with something drawn in each new sector; no faces
flicker; the movers follow their collision (a box shows where its box brush is, one tractor per truck slot with a
truck).

Harbour Yard's truck lane, `cargo test -p vetf_sim --lib harbour_yard` (all pass with the rest of `harbour`: 50
tests, 3 ignored reports; `spawn_pick` 9):

- `trucks::tests`: the data parses and every crane truck job has a trip; each truck stands under the crane while the
  crane works it, and the box changes hands at the latch; trucks come and go off the site; no truck ever meets the
  yard, another truck or the crane (every 0.1 s over the loop); no spawn, team or FFA, is ever in a truck's path; the
  trucks are a pure function of the tick and never jump; players in the lane are pushed, never trapped.
- `harbour_yard::tests`: the crane never runs into the yard (with the cantilever); the crane and its trucks never
  move onto a spawn, team or FFA, over the whole loop; the loop holds with boxes away on trucks.
- `cargo test -p val_etf --bin val_etf harbour::yard_trucks`: the trucks' art follows their collision; a box on a
  truck is the crane's box about its bottom.

## Pictures

- `art/mocks/maps/harbour_front/`: `bird.png`, `views.png`, `truck_under_crane.png` (rendered offline from the built
  art, not from the game).
- `art/mocks/maps/harbour_front/capture/harbour_front/`: the game's renderer, Harbour Front's standard shots
  (`game/assets/data/capture/harbour_front.ron`) at tick 25200.
- `art/mocks/maps/harbour_front/capture/harbour_yard/`: the game's renderer, Harbour Yard's truck lane under the
  yellow crane at a few ticks: the west box going onto a truck, a player's eye from the yard's south-west alley, the
  east box lifted off a returning truck, standing in the lane, and the lane from above.

## What is left

- The four requests below (map card, FFA hook, lag compensation for movers, sounds).
- FFA on Harbour Front uses Harbour Yard's points only; a spread over the street, depots, block and ship can follow
  once the hook is in.
- The public road's scenery trucks (Harbour Yard) are not synced with the yard's lane trucks, so one can drive through
  a yard truck out on the road now and then. Moving the scenery traffic onto the match tick would fix it.
- Harbour Front's standard capture shots are in `game/assets/data/capture/harbour_front.ron` (six: the gantry over a
  truck, the street gate, the depot court, the apron, the ship from the apron, a bird view). It has no capture states
  of its own (Harbour Yard's `road_trucks` and the like are not registered for it).

## Playtest checklist

Harbour Front (FRONTLINE, through the console until it has a card):

1. Walk each stage's spawns (P1, P2, P3, both teams): you spawn on open ground and can't see the live post from it.
2. Street and gate: jet from a booth's roof onto the canopy; trucks stop at the gate, then drive on.
3. Depots: in through a roller door, out through a dock door to the court; up the stair to the storage deck. A depot
   truck reversing into its dock pushes you out of the way and never hurts.
4. The block: stand in the transfer lane while a truck comes. It pushes you, you never end up inside it. Ride a
   trailer or a box top. A gantry lowers onto a truck and swaps a box: is it readable, and is the cover change fair?
5. The apron: up a quay crane's stair tower to the walkway, jet across to the ship's deck. Bollards and hatch covers
   as cover.
6. The ship: up the gangway, through the accommodation corridor, the two open decks, the forecastle stairs. Fall in
   the water between the ship and the quay: you die at the kill height.
7. Look at the gate booths, the gangway foot and the forecastle's west face up close: no flickering faces. From the
   verge behind the depots, the perimeter fence and the grassed berm should read as the edge of the map.
8. Frame rate over the whole map, above all on the apron looking at the ship and the port beyond.

Harbour Yard's truck lane (TDM and FFA):

1. A truck turns in at the south-west gate, drives along the corridor and stops under the crane's cantilever. The
   crane lifts the west box off its stack onto the truck (about 70 s into the 471 s loop; the east box at about
   130 s), and the truck drives out at the south-east gate.
2. Later (about 231 s and 302 s) a truck brings each box back and the crane sets it on its other spot.
3. Stand in the corridor as a truck comes: it pushes you along and never hurts you or traps you against the warehouse.
4. The moved pallets in the south-west and south-east turns still work as cover; the FFA point at (22.5, 14.2) and
   its mirror are fine to spawn at.
5. Is the corridor still a good fight lane with trucks in it, or does it get blocked too long?
6. The crane's cantilever over the warehouse eaves: it looks right and nothing clips.

## Requests for the coordinator

1. **`maps.ron`**: a card for HARBOUR FRONT with `modes: ["frontline"]` (it is made for FRONTLINE; TDM also works on
   it with Harbour Yard's spawns).
2. **FFA spawns**: a hook so `maps::ffa_spawns` returns `new_maps::harbour_front::ffa_spawns()` for `harbour_front`
   (it is Harbour Yard's list now; a spread over the new sectors can follow).
3. **Lag compensation for shots at movers**: the rewind should pose the scripted movers at the shot's tick too
   (`Level::pose_scripted(tick, hz)`), or a shot at a moving truck or a hung box is judged against where it is now.
4. **Sounds**: a reversing beep for the depot trucks (`Trip::reversing` has the windows), a horn when a truck starts
   off, the cranes' hoist hum and the twistlock clunk at each latch (`CraneLoop::latches`). Needs entries in
   `sounds.ron` and a small system; the times are all in the port model.
