# HULLFALL: build notes

Map id `hullfall`, display name `HULLFALL` (one const each: `vetf_sim::maps::new_maps::hullfall::{MAP_ID, TITLE}`).
The relay is **the Listener** (CANON.md, DIRECTION_LOG 58), not the Lantern; its key is the LISTENER KEY. The
wreck is a colony hauler carrying a relay of the players' own people; the raid boss is THE CASTAWAY (THE SHEPHERD is
campaign-only). The Bow settles at 07:00, 14:00 and 20:00 of the raid clock (420, 840, 1200 s), and leaving by the
Listener (E3) counts as one extract. Built by the build agent from MAP.md, plan.png, section.png
and `src/layout.py`, following `design/maps/BUILD_BRIEF.md`.

## Files

- `game/crates/vetf_sim/src/maps/new_maps/hullfall.rs` and `hullfall/`:
  - `layout.rs`: the numbers: the scar's (s, t) frame, the scar's widths and floor, the gorge, the crater, the places, the
    roads;
  - `geom.rs`: oriented convex solids (frames rolled and pitched, boxes, wedges, stair slabs) and their brushes, with the
    bevel planes a turned brush needs;
  - `kit.rs`: `Role` (what each solid is, for the art and for bullets) and a small builder (walls with openings,
    floors with holes, stair towers);
  - `terrain.rs`: the ground, one 1 m height field (1001 x 801 samples);
  - `hulls.rs`: the Tail, Hold Aft, Hold Fore, the spine ramp, the keel spar, the Anvil and its scaffold, the derrick,
    the debris;
  - `bow.rs`: the Bow and MV1, the Settle;
  - `places.rs`: bridges, the camp, the lookout, the mast, Pinewatch, the Sawmill, the west bank, the south woods, the
    forest, the bounds;
  - `raid.rs`: spawns, ziplines, drop pods, extracts, the boss's lairs and patrol, the machine zones, the AI starts;
  - `data.rs` + `game/assets/data/new_maps/hullfall.ron`: every tunable number (the Settle's clock and poses, extract
    rules, drop zones, boss, machines);
  - `tests.rs`.
- `game/crates/val_etf/src/new_maps/hullfall/`: the art.
- `game/assets/maps/hullfall/loot.ron`: container and loose-loot spots (LOOT_SPAWNS.md format).
- `art/mocks/maps/hullfall/`: the pictures.

## Log

### Step 1: layout and collision

Built in `vetf_sim` from `src/layout.py`'s numbers: the scar's (s, t) frame (S0 (870, 640), running WSW), the gorge
and the river, the crater, the roads, then the solids on top.

- **Ground**: one 1 m height field over the whole 1000 x 800 m map, with the scar's floor, the gorge, the crater and
  the ridge carved into it. Every hull floor edge meets the ground on an **apron**: inside a hull's footprint the
  ground sits 5 cm under the floor; outside, a 1 m shelf level with the floor's edge, then a bank of at most 0.7/0.65
  slope. That is what lets you walk into every breach and broken end without a step (the 1 m height-field triangles
  span the footprint edge otherwise).
- **The wreck**: the Tail (three decks, a landing, the roof, the drive room fed by the three engine bells' throats),
  Hold Aft and Hold Fore (tank top, galleries, catwalks, top deck, the stairs between, side breaches, the broken and
  torn ends), the spine ramp between the holds' mezzanines, the keel spar, the Anvil and its scaffold, the derrick,
  the Listener (a tilted 26 m drum in its crater), the debris.
- **Places off the wreck**: the bridges and the gravel route, the logging camp (office, stairs), the 40 m lookout,
  the ridge mast (E2), Pinewatch (homes, clinic, store), the Sawmill, the ranger post, the Lifeboat, the west bank,
  the south woods, the forest (seeded pines, burnt near the wreck), the bounds.
- **Raid data** (`raid.rs`, `data.rs`, `game/assets/data/new_maps/hullfall.ron`): spawns (each at the highest
  ground under a 5-point footprint), ziplines Z1-Z4, drop pods, extracts E1-E4, the boss's lairs and patrol, the
  machine zones, the AI starts. Trees are kept 4 m clear of every zipline's track.
- **Loot** (`game/assets/maps/hullfall/loot.ron`, LOOT_SPAWNS.md format): about 158 spots in 16 groups (holds,
  Tail, Bow, crater, camp office safe and files, Pinewatch homes/clinic/store, Sawmill, lookout, ranger, Lifeboat,
  strays), containers and loose shelf/desk/ground loot, with `choices`, `part_empty_chance` and groups. Generated
  from a table of spots in each place's own frame (`hullfall/loot_spots.rs`, the ignored `write_hullfall_loot` test
  with `HULLFALL_LOOT=1`), each z snapped to the floor under it.

Tests (`hullfall/tests.rs`, `hullfall/loot_spots.rs`): it builds with its name and fits its size; spawns stand on open
ground and walk away; the ground is walkable where the routes cross it; the bridges and the gravel route; the Tail
from the scar floor to its roof (and up each bell's throat); Hold Aft and Hold Fore from every entry to the top deck,
stair by stair; the spine ramp both ways; layer changes off the wreck (camp, lookout, ranger); every zipline rides from
top to bottom; the spine gap by jet; every loot spot sits on a walkable floor (normal y > 0.69, within 5 cm), loose
spots are clear of every brush, containers fit their footprint on the floor, groups are valid, Bow spots are inside
the Bow. These walk a real player through `vetf_sim`'s movement, so a route that passes is one a player can walk.

Blockout picture: `art/mocks/maps/hullfall/blockout.png` (plan: the ground by height with 4 m contours, every solid
coloured by role, the trees, the spawns, ziplines Z1-Z4 and extracts E1-E5; the Bow at its start).

### Step 2: art (ink and cel)

`game/crates/val_etf/src/new_maps/hullfall/`:

- `kit.rs`: each solid's paint by its role and its faces drawn exactly from its collision planes (what you see is
  what you stand on), plus the Funnel's band.
- `ground.rs`: the height field in 100 m chunks, painted by place (scar gravel, forest floor, rock, aprons, road),
  merged into flat blocks where it is flat within a tolerance per paint, split along the collision's own diagonal;
  the river's water strip.
- `far.rs`: a ring of pine hills beyond the bounds to close the view.
- `mod.rs`: the plugin. Static solids and pine crowns chunked per 100 m; the Bow is one entity drawn in its own
  frame and put each frame where the collision's posed Bow is (`bow::frame_of(level.world.scripted())`), so the art
  never needs the tick; its jammed door leaves and its crew pad (lit/dead) follow the same brushes.

Tests (`new_maps/hullfall/tests.rs`): it only draws HULLFALL; no faces flicker (no coplanar overlapping faces);
the triangle budget holds (ground chunk <= 8k, ground <= 300k, site chunk <= 120k, Bow <= 60k, far <= 10k, all
<= 3M); the ground covers the map and matches the collision; the Bow's art goes where its collision is.

Pictures: `art/mocks/maps/hullfall/bird.png` (two bird's-eye views) and `views.png` (eight player-height views),
rendered from the exported meshes with a small WebGL viewer in headless Chrome (not the game).

### Step 3: the Bow settling (MV1)

`hullfall/bow.rs`, numbers in `hullfall.ron` `settle`:

- Three times a raid (raid clock 420 s, 840 s, 1200 s of a 1500 s raid) the Bow slides 4 m along its keel toward
  the gorge and tips about the rim lip (pitch 10 -> 14 -> 18 -> 22 degrees nose down), each settle 6 s, eased; the
  groan, dust and flicker cue leads by 20 s (`warn_s`).
- It is a pure function of the tick: `maps::scripted_at(tick, hz)` -> `bow::brushes_at` returns the posed Bow's
  brushes (cached per stage at rest) and, while it moves, each brush's displacement, plus carrier brushes over its
  decks so players standing on it ride it (`world.set_scripted`).
- From the second settle the crew bulkheads jam shut and the bridge door jams open; after the third the crew pad
  (E4) is dead (`pad_works`). The art reads both back from the brushes.
- `bow::frame_of` / `stage_of` read the Bow's pose back from its brushes (for the art and anyone else);
  `bow::holds` and `bow::carried_from_start` let the loot system carry the Bow's loot spots with it.

Tests: the settle runs three times a raid on its table; it is a pure function of the tick; the Bow's frame reads
back from its brushes at every stage; the second settle jams the crew doors; a player on the crew deck rides the
first settle (never inside anything, still on the crew deck at its height, within the slide of where the deck took
him; see the carry request below).

### The fill pass (cover, interiors, loot, reachability)

- **Cover, in data:** `hullfall.ron` `fill: [...]`, 280 pieces in the builder's blockout format
  (`design/systems/BUILDER_MODE.md`: `id`, `shape`, ground-centre `position`, `dimensions_m`, `yaw_deg`, `tilt_deg`,
  `sides`, `paint` from the builder palette), so moving them into the builder layer later is a copy. `hullfall/fill.rs`
  turns each into the map's own solids (the builder's paints map onto the map's roles), so the collision and the art read
  the same data. Written by a generator (the build agent's scratch `fill.py`) so that no point of a main route is more
  than 12.5 m from cover (a pine trunk within 6 m counts): the scar floor (hull plates waist to head high, rocks,
  pods, wreckage), the roads and tracks (rocks, log piles, cars left on the verge, crate stacks), the camp (crates,
  cable reels, barriers), Pinewatch (cars, wood piles, crates), the Sawmill and the Logging Landing (log decks, crates).
  Left open on purpose, as MAP.md asks: the North Ridge (the long lines), the Recovery Track along the north berm ("the
  burnt woods give it no cover"), the crater's floor beyond its glass ridges. Every piece keeps clear of loot spots,
  spawns, extracts, zipline ends, spawn clearings, the roads' running width and the hulls. Free to edit by hand.
- **Second fill round (after the first capture review): 280 pieces in all.**
  - The open meadow round the Listener's crater (46-95 m from its middle): 54 pieces (rocks, fallen trunks lying
    tilted, crate stacks), about one every 20-30 m.
  - The Furrow's flat sides (the scar floor's edges and the earth just past them, s 434-560): 17 pieces (hull plates,
    rocks, trunks, wreck jumbles). The berms' crests and outer slopes are too steep for a piece to sit on (the
    generator now checks the ground grid under each footprint, after one trunk hung 1.6 m over a crest), so the
    cover there is on the flat strips either side of them.
  - The Listener's clearing: the recovery crew's work site on the crater floor south of the spindle, round the foot of
    the Crater Cut: four relay racks (dark cabinets, head high) and five crate stacks. The Cut itself stays clear.
  - What still has no room: 67 sample points along the roads (where the road runs between cabins, spawn clearings or
    loot spots, or along a steep bank) and the berm crests above; the crew-cable runs to the spindle (the Listener's fins and the glass ridges leave no
    room for them as solids; they belong in the art).
- **Third round (second capture review): 326 pieces.**
  - The meadow round the crater now has cover every 15-20 m (77 pieces): boulders, low scrub (the builder's `sage`
    paint, a new `Scrub` role drawn in dark leaf), fallen trunks, torn hull debris, rocks and the recovery crew's
    orange survey tents (`wedge`s). The crater's outer flank (39-47 m from its middle) has 24 more; pieces there may
    bury their uphill side. The roadside cars moved from `sage` to `accent` (they look the same).
  - The Logging Landing has a crew hut (code, `places.rs`): a gabled cabin with a door, windows, a desk, a porch with
    a bench under its own roof, a woodpile on its back wall, fuel drums and a chopping block. Log stacks everywhere
    are now drawn with their cut ends and a rounded top row (art only, `kit::details`), not as plain brown boxes.
  - The Listener's art (`val_etf .../hullfall/listener.rs`, over the same collision): ceramic ribs and panels
    round the spindle, glowing seams along and round it and along the fins' edges, a ceramic tip, a dish and an
    antenna with a light at the end (out of reach, so no collision), five cables from its flanks down into the
    glass pond and on across the floor, and scorch on the glass round its foot.
- **Interiors (code, `places::furnish`):** every enterable cabin has furniture as cover: the Pinewatch homes a
  shoot-through partition closing off a back room, a bed and a table; the clinic two cots and a counter; the store two
  shelf runs and its till counter; the camp's site office and the Ranger Post a desk. The holds already have their
  galleries, stairs, catwalks and pods; the Tail its decks and stairs; the Bow its three decks, cabins and bulkheads.
- **Loot:** `game/assets/maps/hullfall/loot.ron` as above (every POI of MAP.md, tiers by place, groups with min/max).
- **Reachability** (`hullfall/reach.rs`): a walk graph on a 1 m grid over the whole map (every walkable floor in each
  column, joined to a neighbour's floor when a player-sized box passes between them), flooded from the first spawn: every
  spawn and every extract (E1-E5; E4 on the Bow's crew deck at its start) must be in it. Plus: the fill is valid builder
  pieces in palette paints, sat on the ground, and no spawn stands in it.
- **The layout move (data instead of code):** done for the fill only. The wreck, the places and the terrain stay code:
  they are built in the scar's rolled and pitched frames (not a flat piece list) and are locked by the walk tests, and
  the layout is all but final. `hullfall.ron` is embedded (`include_str!`) and the pieces are built once, so editing it
  still needs a build; reading it from disk at level build for live reload is left for the coordinator (it needs the
  static piece cache dropped and the embedded copy kept for clients).

### Capture mode

- Standard shots in `game/assets/data/capture/hullfall.ron`: two bird views (the map; the wreck), the Ember Field, the
  Tail's roof, inside Hold Aft, the Furrow, the Listener, the camp, Pinewatch, the Fire Lookout, and the Bow from the
  north-west after 0, 1, 2 and 3 settles.
- A capture state `settle` (0-3) registered by the art plugin: the Bow at rest at that stage (with its doors and crew
  pad), whatever the tick. The shots also set the matching raid-clock tick so the collision agrees.
- Added after the first review: `listener` is now at eye height on the crater floor by the crew's racks
  (`listener_rim` keeps the old view from the rim), plus eye-height (1.6 m) shots of the Sawmill, the Logging Landing,
  the Ranger Post and the Lifeboat.
- Pictures: `art/mocks/maps/hullfall/capture/` (one PNG per shot, `capture.md`, and a contact sheet
  `contact_sheet.png`); the blockout plan is `art/mocks/maps/hullfall/blockout.png`.
- **Terrain seams (from the first review):** the ground art merged flat runs of cells into big quads whose edges
  passed through the corners of the smaller cells beside them (T-junctions), which leave hairline cracks. Each merged
  block is now a fan from its middle round every grid point of its border, so neighbouring blocks and chunks meet at
  exactly the same vertices. Test: `neighbouring_ground_tiles_share_their_edges` (no ground triangle edge passes
  through another vertex). Done cheaply: the ground is first split into its flat runs everywhere, then each run is
  drawn with only the border points where another run has a corner (two triangles when there are none), so the
  chunks stay inside their 8k triangle budget.

### State at hand-off (2026-12-08)

- **Second review round (same day):** meadow and rim cover, the Listener's art, the Landing's crew hut, log ends,
  and new eyes for `camp`, `pinewatch`, `landing` and `listener_rim` (which now looks across the meadow's cover
  with the Listener's crown in frame), and the Bow settle shots raised above the pines. Tests as below, rerun after it.
- **Tests:** `vetf_sim` hullfall 32 of 32 pass (with the two ignored exports: loot spots and blockout); `val_etf`
  hullfall 6 of 6 pass (no faces flicker, triangle budget, ground matches collision, no T-junctions in the ground,
  the Bow's art follows its collision). Fixed on the way: the Hold Fore south stair (now 3.2 m wide, like the
  north one), the Hold Aft bulwarks, the Tail's upper stairs (their ends and undersides off the decks' planes),
  the hold plating's lip, the camp's second stair, two pine crowns sharing a plane.
- **Pictures:** `art/mocks/maps/hullfall/blockout.png` (the plan with every solid, the fill included), and
  `art/mocks/maps/hullfall/capture/`: 23 shots, all retaken after the second review (`top`, `top_scar`, `top_listener`, `top_furrow` straight down
  with no fog; two bird views; eye-height shots of every POI; the four Bow settle stages), with
  `contact_sheet.png` (the POIs at eye height) and `contact_sheet_overview.png` (the overviews and the settles).
- **Builder:** the fill stays in `hullfall.ron` (no `placements.ron` or proposal written). The `builder_check`
  example was not run: it checks a placements layer, and HULLFALL has none yet.

## Deviations from MAP.md

- **The stern entry over the keel spar.** MAP.md 6.3 has a 1.5 m mantle after settle 1 and a 4.2 m jet after settle 2.
  With the Bow tipping about the rim lip, 86 m from its stern, each settle lifts the stern 5-6 m and the slide opens a
  gap, so those numbers cannot both hold. Built: a walk at the start, a jump and jet (about 5 m up and 5.6 m across,
  Light and Medium halos) after settle 1, out of reach after settle 2.
- **The roof jet from the spar's top** (start and settle 1) cannot work: the Bow's roof is about 20 m over the spar's top.
  Left out.
- **The Hold Aft's broken end and the hulls' breaches** sit on banks of earth thrown up against the hulls (the ground is
  banked or dug so every floor edge meets the ground), so the broken end is a walk up a bank rather than a 3 m mantle.

## Still empty (known gaps)

- The Lifeboat's inside (a shell you can see into, no furniture), the Listener's vault under the spindle (V1/V2 need
  the switch and item systems), the props that should slide off the Bow's decks on each settle, fire pools and smoke
  on the Ember Field and in the Tail (no effects system hooked up), the crew-cable runs in the Listener's clearing.
- `hullfall.ron` changes still need a build (no live reload yet, see below).

## Requests for the coordinator

Things outside this build's files that the map needs:

1. **Raid clock:** `scripted_at` counts from tick 0 of the level. If the raid starts later than level build (lobby,
   drop-in), the Bow's settle table needs the raid-start tick as an offset.
2. **Cards:** a `maps.ron` entry and a lobby card for HULLFALL (extraction map, 1000 x 800 m).
3. **Paints:** the art borrows harbour paints for scar earth, crater glass, hull plating and the Listener; real paints
   (hull white/grey, scorched hull, glass, relay teal) would read better. Plus a `lighting.ron` entry: fog from 200 to
   700 m, a low late sun.
4. **Switches and movers:** SW1 (wakes the Listener, E3), SW2/SW3, the vault doors V1/V2, movers MV2-MV4 from MAP.md
   (only MV1, the Bow, is built). Items: the FUEL CELL and the LISTENER KEY (DIRECTION_LOG 58).
5. **Loot wiring:** the loot system should read `game/assets/maps/hullfall/loot.ron`, draw the containers, and carry
   the `hf_bow_*` spots with `bow::carried_from_start(p, stage)` after each settle.
6. **Extraction:** the extract code should read E1-E5 from the hullfall data (E3 counts once a raid; E4 is dead after
   the third settle: `bow::pad_works`).
7. **Movement:** a player on a deck that rises and slides at once lags a little behind it (the carrier's `moved.y`
   is applied before the slide); the unstick on the last tick can pop into a Slide. A carrier window that encodes the
   vertical move separately would fix both.
8. **Bots:** navigation per Bow stage (the Bow's decks, doors and the stern entry change at each settle).
9. **Effects:** smoke and fire on the Ember Field, the Tail and the Bow's settles (dust).
10. **Live reload of `hullfall.ron`:** read it from disk at level build in dev builds and drop the `OnceLock` caches
    (`HullfallData::get`, the static pieces), keeping the embedded copy for clients.
11. **Build queue:** slot takes are random, not first come first served; waits ran one to two hours. A FIFO would help.
