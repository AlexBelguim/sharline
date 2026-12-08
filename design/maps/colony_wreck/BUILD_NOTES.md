# HULLFALL: build notes

Map id `hullfall`, display name `HULLFALL` (one const each: `vetf_sim::maps::new_maps::hullfall::{MAP_ID, TITLE}`).
The relay is **the Listener** (CANON.md), not the Lantern. Built by the build agent from MAP.md, plan.png, section.png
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

- **Cover, in data:** `hullfall.ron` `fill: [...]`, about 200 pieces in the builder's blockout format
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

## Deviations from MAP.md

- **The stern entry over the keel spar.** MAP.md 6.3 has a 1.5 m mantle after settle 1 and a 4.2 m jet after settle 2.
  With the Bow tipping about the rim lip, 86 m from its stern, each settle lifts the stern 5-6 m and the slide opens a
  gap, so those numbers cannot both hold. Built: a walk at the start, a jump and jet (about 5 m up and 5.6 m across,
  Light and Medium halos) after settle 1, out of reach after settle 2.
- **The roof jet from the spar's top** (start and settle 1) cannot work: the Bow's roof is about 20 m over the spar's top.
  Left out.
- **The Hold Aft's broken end and the hulls' breaches** sit on banks of earth thrown up against the hulls (the ground is
  banked or dug so every floor edge meets the ground), so the broken end is a walk up a bank rather than a 3 m mantle.

## Requests for the coordinator

(collected as the build goes)
