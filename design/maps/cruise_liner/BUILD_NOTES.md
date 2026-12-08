# OPALINE: build notes

The map is OPALINE (MAP_ID `opaline`, display name `NAME` in `vetf_sim::maps::new_maps::opaline`), the grounded cruise
liner from `MAP.md`, with CANON's names (OPALINE, the Opal Dome). Built by the map agent per `design/maps/BUILD_BRIEF.md`.

## Files

| What | Where |
|---|---|
| Layout and collision, movers, the list and the power switch, the raid markers, tests | `game/crates/vetf_sim/src/maps/new_maps/opaline.rs` and `opaline/` (`layout.rs`, `movers.rs`, `ship.rs`, `data.rs`, `raid.rs`, `tests.rs`) |
| Every number that plays, and the fill (cover and furniture, builder blockout format) | `game/assets/data/new_maps/opaline.ron` |
| Capture mode's standard shots | `game/assets/data/capture/opaline.ron` (added at the coordinator's request) |
| Container and loose-loot spots (Placements doc) | `game/assets/maps/opaline/loot.ron` |
| Art (ink and cel) | `game/crates/val_etf/src/new_maps/opaline/` (`mod.rs`, `kit.rs`, `far.rs`) |
| Pictures | `art/mocks/maps/opaline/` |

## Step 1: layout and collision (vetf_sim)

The ship frame: x east (stern 40, bow 304), y north (centreline 60; starboard = south = the low side), z up, sea level
0. Twelve decks from the keel (-9) to the sun deck (29.5), built band by band: each deck band is a slab with the
rooms, corridors and voids carved out of it (`FloorPlan` cuts), hull plating and walls as `Mass`, and the openings
(doors, arches, windows, watertight doors, shell doors) as cuts the art frames.

- **Rooms (MAP.md's core):** the lobby and the Opal Dome atrium (a void through L2-L8 under a glass dome, two glass
  lifts on its north and south edges), the theatre (raked stalls, the circle, the stage with its lift and the
  flying flats, backstage), the casino and the card room, the dining room and the terraces stepping down to the stern,
  the cabin decks (corridors north and south, cabins with beds, wardrobes and lockers), the officers' corridor, the
  bridge and its wings, the engine control room with the power switchboard, the engine room and the crew decks,
  the citadel, the stores, the medical bay, the lido with its pools, the slide tower, the funnel and the uplink,
  the helipad on the forecastle, the tender pontoons and the lifeboats in their davits.
- **Layer changes (every one has a test):** five stair towers A, B, D, E, F (switchback flights, landing every deck),
  the grand stair, the bridge-wing stairs, the funnel stair, the sun-deck stair, the forecastle hatch ladder-stair,
  the lifts (scripted), the stage lift, the stern terraces (a jet at a time), two ziplines from the slide tower
  (SKYLINE to the lido, PLUNGE to the dome roof), and the port ladder out of the sea (overboard, CANON 45).
- **Spawns:** ten a side. A on the sun deck aft (L9, x 61/76), B on the forecastle deck (L3, x 259-269).
- **Extraction features as data** (`opaline.ron`): insertion points, the extracts (tender, lifeboats, helipad, the
  rope at X2), the boss (the Purser) spawns and patrol, machine zones, turrets, the vault.
- **Loot:** `loot.ron`, 109 spots in 12 groups: cabins (lockers, luggage, duffels: 3-6 of the 12 cabin lockers fill),
  offices (filing cabinets, the chief's office safe), the casino's cash carts, the purser's safes, the medical cases,
  backstage lockers, crew lockers, the engine room's gang boxes, the lido coolers; loose `shelf`/`desk`/`ground` loot
  in cabins, offices, bars and galleys.

## Step 3: the signature system, the list and the power switch

### Why the collision ship stays level

Tilting the whole walkable ship through `scripted_at` would make every one of its ~1,800 brushes a mover: rebuilt and
re-indexed every tick on the server and on every predicting client, every brush a sloped convex hull instead of an
axis-aligned box (the controller's step-up, ground snap and the stair flights are tuned for level floors), and every
rollback replaying all of it. That is far too heavy, and it makes the stairs and doors fight the list.

So the ship stays level in its own frame and **the world leans instead**:

- **The sea** is the one thing on the outside you touch. In the ship frame it is the plane
  `z = tide + (pivot_y - y) * tan(list)`; the swim floor round the hull is a set of PlayerClip wedges posed through
  `scripted_at` on that plane less `swim_depth_m`, so the starboard side's water climbs her plating as the list grows.
- **The art** hangs the sea, the reef and the islands under one entity that `world_tilt(tide, list)` turns
  about her long axis and lifts by the tide every frame, from the same raid clock and power log as the sim. From her
  deck the horizon leans and the starboard sea is higher, which is how a listing ship looks from on board. A test
  checks the art's sea lies exactly on the sim's sea at every y.
- **What moves on board:** the props that slide to starboard at each lurch (the grand piano in the lobby, two rows of
  loungers on the lido, the drinks cart), as scripted brushes posed from the lurch count.
- **What the frames feel** (drift toward the low side, the lurch push) is in data (`list.drift`, `lurches[].push_*`)
  with pure functions (`ship::drift`, `ship::lurch_push`) and tests; the movement hookup is a request below.

The list itself is a pure function of raid time and the power log (`ship::list_deg`): it starts at 3 degrees, grows
along a curve over the raid (half as fast while the power is on PUMPS), and adds half a degree at each of three
lurches. It resets every raid (CANON 55) because it is a function of the raid clock.

### The power switch: HOTEL / PUMPS / BEAM

`ship::PowerSwitch` (host side): hold for `throw_s` (6 s) at the ECR switchboard to throw it; taking damage lets go; a
45 s cooldown after. Its `PowerLog` (when it was thrown, to what) is the ship's only host state: every mover and the
list follow from it and the clock. `data.effects(mode)`:

- **HOTEL** (start): the HOTEL clock runs (lifts, the theatre's show, the vault's time lock), full lights, turrets armed.
- **PUMPS:** the HOTEL clock stops (lifts and show freeze where they are), emergency lights, the list grows at half rate.
- **BEAM:** the HOTEL clock stops, emergency lights, turrets off, the helipad warms in 20 s instead of 60 s, the funnel
  uplink is live.

Movers (through `scripted_at`, the same tick math as the sim, so prediction and rollback stay exact): the two
atrium lift cars (floor, roof, glass, door; the door shuts while moving), the stage lift and the four flats on the
show's clock, the sliding props, the sea's swim floor. The art draws each mover from its own brush.

## Step 2: art (val_etf)

- `kit.rs` models every role in its box. The decks' mass is painted face by face: a face that looks into a room takes
  that room's wall, floor or ceiling paint (24 zones), a face that looks out takes the hull's (red antifouling under
  the waterline, blue band, white superstructure, teak on the open decks), a face buried in another solid is not
  drawn. Flights, stalls and steps have hazard nosings; rails are teak-capped glass; glass walls and the dome have
  frames; lifeboats, davits, the windlass, the helipad marks, the switchboard and consoles, the gensets, the pools.
- `far.rs`: the sea (a hole where the hull is, so her lower decks stay dry), the reef she ran onto (rocks breaking the
  surface round her bow, sunk low in rings of pale shallows; the coral shelf), the atoll's islands with palms on the
  horizon. (The gas giant is gone: it read as a huge striped ball over the sea. The sky draws the moon's sky.)
- `mod.rs`: the ship in 48 m chunks; the world-lean entity; the movers (each mover brush's model mapped every frame
  onto where its brush is); the ship's lamps over the public rooms, dimming to red emergency light when the switch
  leaves HOTEL; Harbour's sky and water materials.

## Log

- **Step 1** (layout and collision) green: 36 vetf_sim tests (below). Blockout picture `art/mocks/maps/opaline/blockout.png`
  (a plan of every deck band and a section on the centreline, from `export_opaline_blockout`).
- **Step 3** (the list and the power switch) built with step 1 (the movers are part of the level), green in the same run.
- **Step 2** (art) built, `draws_own_art("opaline")` is on; art tests in val_etf (below).
- Found on the way: `Builder::wall` (maps/mod.rs) fills the wall above its first opening at a spot, so a stair tower
  with a door on every floor came out with every door but the lowest walled up. OPALINE uses its own
  `layout::stacked_wall` (strips cut at every opening's edge). Other maps with doors stacked in one wall may have the
  same problem (a request below).
- The coordinator's loot format: `loot.ron` is a Placements doc read by `build_mode::Placements::from_ron`; cabins
  with a balcony bay get a locker, the small inside cabins a bag on the floor by the bed (no room for a locker).

## Tests and results

vetf_sim (`cargo test -p vetf_sim --lib new_maps::opaline`): TESTS_SIM

- the map: builds by id and name; fits its stated size; every drawn brush has a piece of art;
- spawns: grounded, ten a side, each walks out;
- routes walked with the real controller: stairs A, B, D, E, F (tower up and down, every door), the grand stair, the
  spine from engine room B past the ECR to the stage, the officers' corridor to the bridge, the cabin deck to a
  balcony, the lobby out onto the tender pontoon, overboard to the port ladder and back in, the bridge-wing stairs to
  the helipad, the forecastle hatch to the helipad, the slide tower, the funnel stair to the uplink, the sun-deck
  stair, the stern terraces a jet at a time, both ziplines (SKYLINE to the sun deck, PLUNGE into the Lagoon Pool);
- the movers: they stay clear of the ship over a whole raid (swept boxes), nothing jumps between ticks, the lifts stop
  at the ring floors, a lift carries its rider from the lobby to the promenade ring, the lifts and the show stop when
  the power leaves HOTEL, the show sinks the stage and flies the flats, the props slide to starboard at each lurch, the
  sea rises on the low side;
- the systems: the list follows the map doc, PUMPS halves the list's growth and it resets every raid, the tender lands
  starboard until the pontoon is awash, the power switch's six-second hold (damage lets go) and cooldown, the vault on
  the HOTEL clock;
- data: every extraction feature (pods, extracts, the boss's spawns and patrol, machine homes, turrets) stands on a
  walkable floor; every loot spot sits on a floor or surface and none is inside a brush (read with the game's own
  Placements reader).

val_etf (`cargo test -p val_etf --bin val_etf new_maps::opaline`): TESTS_ART

- `no_faces_flicker` (Harbour's `fighting_faces` on the whole ship, the sea, the world beyond and the movers),
  `every_chunk_holds_its_triangle_budget`, `every_drawn_piece_is_drawn_in_its_box`,
  `the_world_leans_to_starboard_like_the_sims_sea` (the art's sea lies on the sim's sea for any tide and list),
  `the_movers_follow_their_collision`, `every_container_fits_its_spot`, `the_lamps_hang_in_rooms`,
  `it_only_draws_opaline`; `export_opaline_preview` (ignored, `OPALINE_PREVIEW=<folder>`).

## Pictures

`art/mocks/maps/opaline/`: `blockout.png` (step 1), `bird.png` and `views.png` (offline three.js previews of the
exported art at raid second 600, the list at about 4.4 degrees), CAPTURE_PICS

## Left for later

- The Corkscrew (the slide itself) and its splash pool; the tender and lifeboats as movers (the tender's schedule is
  in `ship::tender`, the boats' jam in `ship::port_boats_jammed`, both tested, not yet moving brushes).
- Watertight doors that close on PUMPS, wading water in the flooded starboard lower decks, the sealed areas and the
  Citadel vault's door opening (the vault's timer is in `ship::vault`), engine room A, the dining room's mezzanine,
  the L10 rings.
- The pool water stays level with the ship (it should lean like the sea).
- Art polish: interiors are flat-painted rooms with their furniture; no signage, carpets or wall details yet.

## Requests for the coordinator

1. **Shared state**: send the `PowerLog` from the host (`ship::PowerSwitch` steps on the host when a player holds F at
   the ECR switchboard, `ship::set_power_log` on every client; a small reliable message when it changes). Until then
   the power stays on HOTEL and the clients agree.
2. **Raid clock**: OPALINE reads raid time as `tick / hz` (`ship::raid_secs`); if a match's first tick is not 0, give
   `scripted_at` the match start (or an offset) so the list and the movers start at raid second 0.
3. **Movement hookup** (data and pure functions are ready, tested): on OPALINE, scale run speed by
   `ship::drift(list, dir_y).0` and add the air drift `.1` toward starboard (design -y); add `ship::lurch_push(t)` m/s
   toward starboard while it is non-zero; swimming in the sea band round the hull (the swim floor is a PlayerClip
   surface `sea.swim_depth_m` under the water) with a slower move speed.
4. **Lighting**: tilt the sun with the list (rotate `lighting.ron`'s sun direction about the x axis by
   `-list_deg`, the same turn as `world_tilt`), so shadows lean with the world; an `opaline` entry in
   `lighting.ron`/`interiors.ron` for the ship's interiors (they are dark-walled boxes under one slab each).
5. **Extraction**: the extraction code to read `opaline.ron`'s `insertion`, `extracts`, `boss`, `machines`, `turrets`
   and `vault` (all tested to stand on floors); the turrets disarm on BEAM (`effects.turrets_armed`).
6. **maps.ron / menu**: a card for OPALINE (name `NAME`), `map_perf.ron` budgets.
7. **Builder::wall** (maps/mod.rs) mishandles openings stacked at one spot (see the Log); `layout::stacked_wall` is a
   drop-in fix if you want it there.
8. **Paints**: the ship would like a teak deck paint, a carpet red and an antifouling red distinct from `HullRed`; it
   uses the nearest existing ones (`Wood`, `HullRed`) for now.
9. **Shared build folder**: before the move to `C:/vetf-target/b`, builds from other checkouts with stub copies of the
   map files kept overwriting vetf_sim's fingerprints, so OPALINE's tests silently compiled out ("0 tests").
   `touch`ing the map's files before each build worked round it.
