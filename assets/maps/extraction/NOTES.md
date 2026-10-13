# Landfall Valley: the extraction map (`extraction`, "Landfall Valley (WIP)"; DIRECTION_LOG 38)

The 1300 x 1100 m map of `design/maps/extraction/` (layout v0.2), built as data from the layout: terrain, roads,
crossings, woods, fields, POI greyboxes and markers, with the real Showhome v3 in its Showhome slot. The real
POIs replace their greyboxes area by area later.

## Rebuild

Run from `assets/maps/extraction/src/` (Blender: `"C:/Program Files/Blender Foundation/Blender 5.2/blender.exe"`):

1. `python export_layout.py`: the design layout (+ its derived geometry) into `data/layout_build.json`.
2. `python terrain.py`: the height field and land cover (`game/assets/maps/extraction/terrain/`), with the fill's
   ditches, hedge-banks, yards and pond (`fill_layout.py`; `build_map_data.py` reads the same additions).
3. `bash gen_textures.sh <flag dir>` (GPU, Krea2) then `python make_textures.py`: terrain, tree atlas, greybox grid;
   `python paint_plant.py`: the treatment plant's painted textures (decals, weeds, grating, egg plates, ...);
   `python paint_storage.py`: the storage site's (blockwork, roll-up curtains, teal metal, weld mesh);
   `python gen_landfall_textures.py` (GPU, Krea2) then `python landfall_textures.py`: the finish's path strips,
   stubble, mud strip and maize and reed cards (see "The finish" below).
4. `blender -b --factory-startup -P build_tree_kit.py`: the tree kit (`trees/tree_kit.glb`, `trees/species.json`,
   the impostor atlases, `renders/tree_kit_lineup.jpg`). `tree_lod_strip.py` renders the LOD switches of an older kit
   next to the current one (`renders/tree_lod_strip.jpg`; usage in its docstring).
5. `python build_map_data.py`: static meshes, `collision.json`, `vegetation.json`, `placements.ron`, the manifest.
   Then `python audit_terrain.py`: the ground audit (roads, decks, river, sites, vegetation, the edge) into
   `data/audit_report.json`, each problem with its position; after a rebuild its `fix` lines should be only the
   known, hidden ones (see "The ground pass" below).
6. `blender -b --factory-startup -P blender_build.py -- --export` (kit GLB), `-- --render all` (review renders;
   `-- --render plant_gate plant_control --no-v3` renders named views without the Showhome v3 kit, faster;
   `-- --render landfall --tag after --terrain-step 1 --vibrant` the ground review views of `review_views.py` into
   `renders/landfall/`).

Everything is seeded, so a rebuild gives the same files. `placements.ron` holds the editable markers; re-running
step 5 rewrites it, so copy edits back first.

## What is in it

- **Terrain:** a 1 m height field over x -118..1418, y -90..1190 (24 x 20 chunks of 64 m), u16 heights, SHA-256
  checked by the loader. Rolling fields (about +-1.5 m), hills under the woods (the North Woods rise to about 9 m),
  the river valley (bank tops level, 5 m riprap banks, water 2.3 m below upstream of the weir and 3.1 m below
  downstream, a 1.6 m bed), the highway's +6 m embankment and -6 m cutting with 12 m slopes, the Old Road at grade
  through U1, the +5 m dike, flat POI pads, ditches, hedge banks. The Showhome area (x 242..532, y 576..920) is at
  exactly z 0, Showhome v3's level, with holes over its basement and pits.
- **Land cover:** wheat, maize, ploughed, fallow and pasture fields, meadow parcels, forest floor, riprap, yards,
  verges; eight terrain materials with per-class tints. Textures: Krea2 (maize, ploughed; meadow and forest floor
  de-mirrored) and procedural (wheat rows, riprap), plus road surfaces from the Showhome v2 library.
- **Roads:** every road, track and path of the layout. Asphalt, gravel, dirt and paved ribbons on the terrain, kerbs
  and pavements on the streets, dashed and edge markings on the Old Road, lane markings, median and barriers on the
  highway. Round the Showhome the estate's V2 layout (art/briefs/extraction_fill/PLAN.md 5.4, DIRECTION_LOG 26; in
  `design/maps/extraction/src/layout_data.py`): one kerbed link from Showhome v3's public street's east end down to
  the Old Road by the bus stop, the old West Gate road as a paved footpath to the chapel crossroads lined with
  street trees, a footpath along the south row's fronts; the old ring (the front street, the map build's two street
  links, the stubs, the site track, the back road, the verge path) and three greybox vehicles are gone, and X2's
  mixer truck waits at the street's west end. The new homes are the Showhome v3 session's.
- **Crossings:** Road Bridge (13 m deck, parapets, piers, two wrecks), Dirt Bridge (timber deck, rails, old
  piers), the Weir (sill, 8 piers, 7 gates, railed catwalk), the Overpass, the U1 box tunnel (walls, deck slab,
  centre pillars), the dike sluice and gate bridge, the sluice-house jetty, the X6 culvert headwall. Each deck's
  ends and level are terrain.py's (`terrain.json` `crossings`): level with its road and its banks (the ground pass).
- **The river cannot be entered** (layout question 3, option A): player clips along both water edges, closed under
  the crossings; bullets and grenades pass them.
- **Highway:** stalled traffic (about one car every 30 m), the jackknifed lorry, three gantries, a 2 m fence
  (player clip, mantle-able) at the corridor's edge.
- **The water treatment plant** (`src/plant.py`, phase B of `sites/treatment_plant/PLAN.md`): built as
  procedural architecture in the Showhome v2/v3 texture families. The control building (three floors with rooms,
  glass, an inner stair and an open stair tower to a 13.65 m landing, a roof with a bulkhead), the brick pump house
  (pumps, mezzanine, a wet-well basement under a hatch, stairs to the roof), the screen annex and weir gate house,
  four clarifiers (walkable rims, railed bridges, no-entry clip rings), the aeration basin (walkable walls, railed
  catwalks, a collapsed section), the egg digesters on legs (curved non-walkable shells: nobody stands on them; a
  stair tower to the +12 m gallery rings, a pipe bridge), the boiler house and chimney, the gas holder, the blower
  house, six drying beds, the press shed and workshop, the chemical store, the outfall channel (a sunken lane
  under the fence), pipe racks, vehicles, and the palisade fence with three gates and five breaches (its clip
  stops at its top: jetpacks hop it). The weir crossing has its 3.2 m deck with seven cover pieces. 22 loot spots,
  with catalog containers placed as props (they ride with the Showhome v3 props, so the same code draws them
  and gives them collision). A sim test walks and shoots it. The **art pass** (`plant_kit.py`, `paint_plant.py`;
  PLAN.md "Art pass") gave it facades, a gable-roofed pump house with its crane and pumps, a lit and furnished
  control building, real weir cover pieces, scraper bridges and a collapsed basin catwalk, painted-stainless eggs,
  asphalt, yards, gravel, weeds and puddles, and 269 catalog props (dressing and every loot container).
- **The container park** (`src/container_park.py`, phase B of `sites/container_park/PLAN.md`): the one-way
  drive-through ring deck at +2.5 over covered bays and an underpass, 16 hollow roll-off skips at its edge, the
  e-waste shed (L3) in the courtyard, the compactor, the gate with its guard hut, barrier and hazmat cage, the
  banks, the site office, a 2.0 m weld-mesh fence a mantle clears; 17 loot spots. A sim test walks it.
- **The self-storage site** (`src/storage.py` with `storage_mats.py` and `paint_storage.py`, phase B of
  `sites/self_storage/PLAN.md`): five rows of 226 roll-up units built in the kit (each door at its plan state:
  closed, locked L4, ajar 0.5 m, half up 1.35 m to crouch under, up, looted), breezeways through R2 and R4, walkable
  roofs a jump and a mantle reach (caged ladders mark the way up); the two-storey block (drive-up units, corridors of
  indoor units under weld mesh, the raised goods-in hall, three stairs, the walkway, a parapeted roof); the covered
  loading bay with its dock and truck; the office and reception (the key cabinet); the vehicle canopy; the gate with
  its island and kiosk; the palisade with a rear gate and three breaches; cover stations in every aisle (standing
  lines at most 61 m); 31 loot spots with their catalog containers (tables in `game/assets/data/loot.ron`); the four
  locked units' roll-up doors are `DOOR-<unit>` kit nodes with their own collision, which the game raises for the
  holder of the unit's key (the keys lie in the office, DESIGN_DELTAS 76). Seven sim tests walk, mantle, crouch,
  sight it and open the locked units.
- **The fill** (`src/fill.py` with `fill_layout.py` and `fill_mats.py`; `art/briefs/extraction_fill/PLAN.md`,
  DIRECTION_LOG 26): small places between the POIs, L1-L2 loot only (tables `fill_*` in `loot.ron`). `fill_layout.py`
  adds its ditches, hedge-banks, flat yards and pond to the layout (`extend(L)`, called by `terrain.py` and
  `build_map_data.py`), so the terrain cuts them and the hedgerow system builds the hedges; it also says which
  layout greyboxes the fill rebuilds and where nothing else grows. Round 1:
  - zone 1, Bridgehead East: an evacuation checkpoint on the Old Road east of the Road Bridge (a barrier chicane, a
    queue of four abandoned vehicles with loot in a pickup bed, a van's tail and an open boot, the checkpoint hut,
    a triage shelter, sandbags, a light tower), south of the container deck's scoped lane to the bridge (kept open:
    a sim test sights it), and the apiary orchard north of it (24 apple trees, two hive stands and four hives, a
    post-and-rail fence with a field gate);
  - zone 2, Line Farm: the field barn as a burnt steel portal frame, its north half still sheeted (a perch 5-7 m
    above the yard: a jetpack and a mantle reach it), a three-bay silage clamp (2.4 m walls, open ends: two bays
    under sheeted silage with tyres, the middle one an open lane), two feed silos, a muck heap, wrapped silage, the
    yard's telehandler, tyres, drums and pickup, two field ditches and a hedge-bank;
  - zone 3, Dike Farm: a 28 m brick farmhouse (the ground floor enterable: kitchen, living room, store; a ceiling
    at 3 m, the upstairs closed and boarded), a timber barn on a brick plinth (a tractor, hay, the tools), a walled
    yard with its gates and a muck pad, a feed silo, an old pickup, a pond with pollard willows, a 12-tree orchard,
    the pollard-willow ditch toward the nursery and a hedge-bank;
  - the mid-field cover pass M1-M13: hedge-banks M1 (from the Showhome flat zone's edge; the estate's redesign owns
    the rest), M5 and M7; ditches M2 (with pollard willows), M6 and M13 (with a field gate); bale stacks M3 and M12;
    a tractor and bale trailer M4; a stalled van and cable drums M8; a removal lorry M9; a wreck and junk M10; flood
    debris and sandbags M11.
  Round 2:
  - zone 4, the embankment camp: squatters in the lee of the highway embankment. The cattle shelter is a tarped
    longhouse standing in a cut through the field hedge (`fill_layout.HEDGE_CUTS`: the hedge and its bank are gone
    there; with the lane south of it, the camp's way through). Tents, a lean-to, barricades of car doors, pallets
    and sheet metal, fire barrels, a generator with string lights, a car on blocks, a caravan, two tarped stashes
    (table `fill_stash`, one L2) and the scrap watchtower (its 3.5 m platform is the zone's one perch);
  - zone 5, the market garden on the West Fields' lane: four polytunnels (procedural galvanised hoops and torn film,
    `polytunnel_film.png` from `paint_fill.py`, alpha-blended; the film is a player clip, so bullets and sight pass
    it), raised beds, a glasshouse, the old field barn as the packing shed, water tanks, a caravan and a pickup;
  - zone 6, Line Junction: a palisaded switching station under the power line (three transformers, an isolator
    gantry, a control kiosk and an L2 cabinet), and a broken sandbag line 4 m off the dike path with a stalled lorry
    and pallets of bags;
  - zone 7, the logging camp: a new clearing on the Forest Track (two circles in `fill_layout.CLEARINGS`) with the
    forester's cabin (closed: the catalog cabin's door leaf leaves 0.6 m, so its L2 chest stands by the workbench),
    a site cabin, log stacks along the track, a bunded fuel tank, a generator and a pickup; no high seat (the camp's
    watchtower is the only new perch);
  - zone 8, the chapel crossroads: a south lay-by with a bus shelter and kerb, a zebra crossing to the West Gate
    footpath, a farm-gate stall, direction signs and two stalled cars on the Old Road; and the bus stop by the estate
    link (V2), the layout's greybox shelter rebuilt as the catalog shelter on a north lay-by.
  The camp, the garden's shed apron and the logging yard keep the field's own cover with patches of trodden dirt
  (`fill_layout.PAD_COVER` and `WORN`) instead of a gravel rectangle; the polytunnels stand on dirt. The places are
  named on the minimap and the diagram (`layout_data.FILL_POIS`; `export_layout.py` leaves them out of the build
  layout). 36 loot spots, 277 dressing props, 79 trees (with the estate's street trees). A sim test
  walks it (`the_fill_plays_as_planned`). Review views `fill_*` (`fill_mats.VIEWS`).
- **POI greyboxes:** farm, Forester's Hut, substation,
  gas station (canopy, islands, car-wash tunnel, price pylon), sluice house, chapel, 14 field structures, 62 hay
  stacks, 8 pylons with wires, fences with their gates, the east industrial edge and roadblock, the dike fence.
- **Showhome v3** (the real kit, not a greybox): `showhome_full` loaded by its own loader in the world frame (kit
  scenes, props, foliage, collision), drawn by the existing kit, foliage and grass systems.
- **Hedgerows:** 49, as solid foliage collision (a 3.5 m gap every ~45 m) dressed with hawthorn/hazel shrubs and a
  tree every 25-40 m.
- **Markers** (`placements.ron`): 24 spawns (8 zones x 3, all open for 16-player raids, DIRECTION_LOG 21), the six
  extracts (X3 moved onto the jetty, its layout point is in the water), four bound clips.

## The ground pass (Landfall Valley, DIRECTION_LOG 38; game/DESIGN_DELTAS.md 90)

The map's roads, paths and crossings, made usable before any more POI work. `audit_terrain.py` checks the result.

- **Beds** (`terrain.py` step 6): every road and path is level across and flat `ROAD_FLAT` past its surface (more than
  a grid cell, so the 1 m triangles under its edges are flat). Paths are smoothed along (`PATH_SIGMA`). Profiles come
  from the ground before the ditches and hedge banks, so a road crosses a ditch on a culvert and cuts a bank. Near a
  POI a road eases into the POI's yard level, and leaving the Showhome slot it eases out of z = 0. A bed stops where
  its surface stops: at the bank tops, at the highway corridor's edge.
- **The highway** is flat `HW_SHOULDER` past its asphalt. `build_map_data.highway()` lays a gravel strip on that
  shoulder and stands everything on the deck's own profile (`terrain.json` `highway.profile`), the U1 cut included.
- **Decks** (`BRIDGES`, `bridge_decks`, `deck_landings`):
  - Each deck's ends are where its road crosses the crossing's end lines (pushed out until both corners are on the
    bank tops). Its level: C2 at the bank tops, C1 at 0 (its west end is at the Showhome slot's flat ground), the Weir
    at the plant's yard, O1 at its road's own level at each end.
  - The road holds that level for `BRIDGE_LANDING` past each end and eases back over `BRIDGE_RAMP`. Every end gets a
    landing at its level. `terrain.json` `crossings` carries it all to `build_map_data.py`.
  - The Old Road's ribbon runs across C2 and the Forest Track's across O1 (`RIBBON_DECKS`), their stations on the deck's
    axis. At C1 the gravel stops at the timber deck's ends.
- **Ribbons:** `ribbon(fit=True)` raises a ribbon's vertices just enough that no point of it is under the ground
  (`conform`; the most it lifts is in `build_report.json` `ribbon_fit_m`). Kinds lie at different heights
  (`ROAD_LIFT`, 2 mm apart within a kind), so a junction never z-fights; markings, kerbs and pavements stop on a road
  that outranks theirs. Streets' kerbs and pavements have vertical faces (`curtain`). Gravel tracks get a row every
  2.5 m.
- **Hedgerows** open where a road or path crosses or runs along them, and stop short of the river and the highway
  (`hedge_clearings`; the dropped shrubs still draw their random numbers, so every other plant stays put). Nothing is
  planted on a road, a deck or the riprap. Hay keeps 3 m off roads and 30 m off the river, and reaches the ground on a
  slope. The highway fence opens where a road crosses the corridor's edge (`road_crosses`). Fence rails follow the
  ground every 2.5 m. The greybox cars stand on wheels.
- **Review:** `review_views.py` holds every crossing, junction, path, site edge and map edge. Run
  `blender_build.py -- --render landfall --tag before|after --terrain-step 1 --vibrant`, then `python review_sheet.py`
  for the before/after sheets and the overview map.
- **Left:**
  - the land cover's 1 m steps between classes (it is per quad);
  - paths that end at a POI's fence or building (the substation, the hut, the market garden's shed, the plant's gate
    house);
  - the pylon leg on FD_FARM_SOUTH;
  - surfaces the audit finds under floors and in walls (the pump house, the U1 walls' tops, the jetty's piles).

## The finish (Landfall Valley, DIRECTION_LOG 40; game/DESIGN_DELTAS.md 92)

The open map dressed to play, around the POIs (none built or changed). `src/dress.py` (called by
`build_map_data.py` after the sites and the fill) places catalog props (`dress_*` instances in `placements.ron`; no
loot containers: the battle royale keeps its loot in files of its own) and emits kit geometry; `src/dress_mats.py`
holds its materials. Every number is a constant at the top of its section in `dress.py`.

- **Highway** (`dress.highway`): catalog vehicles in a stalled-traffic queue. Right-hand traffic: the carriageway
  east of the median runs north and is blocked by the articulated lorry slewed across it at `lorry_y`, with two burnt
  cars, a third car, debris and a cone taper behind it. `QUEUE_E` and `QUEUE_W` give the density along the line, from
  bumper to bumper (a 1.8 m gap) to sparse (up to 55 m). Every 36-52 m a 4.6 m walk-through gap crosses each dense
  carriageway. Lorries keep out of the fast lane, a quarter of the SUVs and pickups tow a caravan, and open-door cars
  are more common near the crash. Luggage lies by the coach and some open cars. Each vehicle is pitched to the deck's
  grade and kept clear of the median and edge rails. The catalog sign gantries (signs facing the oncoming
  traffic), 4 m median barriers and double lamps replace the greybox; the edge rails are galvanised beams on posts.
- **Fields:** F_W and the east half of F_SE (`terrain.HARVEST_EDGE`, a line along its rows) are cut: the `stubble`
  class (texture `lf_stubble`) with round bales in windrows (`dress.bales`). The combine stands at F_SE's harvest
  edge facing the standing wheat, a tractor and tipping trailer beside it; a tractor and bale trailer work in F_W.
  The maize fields (F_SW_C, F_MID_E) carry rows of vertical alpha cards (`dress.maize`, `LfMaize`: 2.25 m tall, rows
  2.6 m apart along the crop rows, a 3.5 m headland, two rows in nine left out as tramlines). The cards have no
  collision: they hide a player but stop no bullet. The layout's 51 greybox hay stacks are catalog straw and silage
  stacks or groups of round bales (`dress.hay_stacks`). The pasture has troughs with a bale beside each, and every
  field has a gate set back from its lane with post-and-rail fence either side (fill.py's gate and fence). The
  layout's greybox tractor, camper, stalled lorry and wreck are catalog vehicles.
- **Paths:** footpaths, towpaths, field tracks and gravel lanes are textured strips (`LfPath`, `LfLane`, `LfGravel`,
  `build_map_data.path_strip`). U runs 0..1 across, and each strip is drawn `STRIP_WIDEN` wider than its path, so
  the ragged alpha edge keeps the path's mean width. The terrain under them keeps its own class (meadow, crop,
  forest floor), so the edges and a track's middle show the ground they cross; the old bed classes drew a stepped
  1 m band.
- **River:** riprap only within `terrain.RIPRAP_NEAR` of the crossings, at the sluice and at the plant's outfall.
  Elsewhere the bank is grass with a ragged mud strip at the water (`dress.shore`, `LfMud`, fitted 3 cm over the
  slope) and 208 reed clumps of two or three crossed cards (`dress.reeds`), in beds and gaps.
- **Bridges:** C2 and O1 are in the plant's concrete, and C2 has a coping, abutments, four lamps against its
  parapets (the footpaths stay open) and its two wrecks as catalog cars with no open doors (the walk across stays
  clear). C1 has stained boards on two stringers, a mid rail and stone piers and abutments. Warning signs stand at
  the ends of C1, C2 and O1. The abutments start where the bank has dropped under the deck (`clear_under`).
- **Woods:** a shrub belt in clumps along every wood's edge (hawthorn, hazel, a young birch; `dress.wood_edges`;
  the shrubs have no collision, like the hedgerows' shrubs). The West Woods plantation's grid is broken up
  (`WEST_JITTER`, `WEST_THIN`). No plant stands in a finish prop.
- **Roadside:** 26 utility poles with wires along the Old Road's north verge, signposts where side roads meet it,
  benches with a bin on the towpaths, cones at the underpass, and galvanised pylons.
- **Draw cost:** placed props get a distance range by size, a LOD1 swap past 45 m and shadows only from 2.5 m
  (`game/assets/data/view_distance.ron` `props`). Before the finish every prop drew at LOD0 at any distance.
- **Review:** `blender_build.py -- --render finish --tag before|after --terrain-step 1 --vibrant` (or an area prefix:
  `fin_hw`, `fin_fld`, ...), then `python review_sheet.py --finish`: `renders/landfall/finish/sheet_<area>.jpg`.
- **New vehicles** (TRELLIS, `assets/props/vehicles/_trellis/process_vehicle.py`): `semi_truck`, `coach`,
  `tipping_trailer` and `combine_harvester`. A front three-quarter reference made the long ones too wide, so they are
  fitted by height and narrowed (`VEH_XSCALE`): the lorry is 12.9 m and the coach 9.6 m.

## The tree kit (`src/build_tree_kit.py`, `src/tree_species.json`)

Fourteen variants: oak (a forest oak and a low-forking field oak with a dead limb), a dead oak snag, Lombardy
poplar, birch (two, one with a dead branch), Scots pine (two, one with a broken top), apple, hawthorn, hazel, two
**cover trees** (a veteran oak and a beech) and the **pollard willow** of the fill's ditches (a short thick leaning
bole cut at 2.3 m, a knotted head of 8-11 stubs, and from each a sheaf of straight leafy whips built as chains, not
grown: pollard shoots barely branch). LOD0 is bark plus leaf cards (3.6-23.7k triangles; the cover trees 38-43k,
but there are only 140 of them), LOD1 0.5-9k, the impostor 12.

**Leaves per species** (`src/paint_leaves.py` paints `tree_leaves.png`, 4 x 4 cells, with its normal map): lobed
dark oak leaves, small yellow-green triangular birch leaves on hanging twigs, rounded poplar leaves with silvery
undersides, pine needle tufts, apple leaves (one cell with apples and late blossom), small lobed hawthorn leaves
with haws, round toothed hazel leaves; the beech borrows the apple's ovate leaves, darker. Same painted style as
the hedge cards (a dark inner mass, lighter leaves on top, lit from the top left). Each variant picks its `cells`.
The hedge sheet stays for hedges and bushes. LOD1 uses the same sheet (the tree atlas's leaf quadrant, a copy of
it, is no longer used).

**Cover trees**: trunks 1.75-2 m across at chest height (veteran oak about 2.0 m, beech about 1.75 m) with a
root flare that sinks into the ground (no surface roots) and a low first fork. Every trunk starts 0.6 m below the
ground, so it sinks into slopes instead of standing on them. `build_map_data.py` places 149 where fights happen (a few metres inside forest edges,
about one per 40-80 m in the woods, hedgerow corners and ends, along the roads near the POIs; at least 35 m apart,
clearing the plants within 7 m). `species.json` marks them `cover: true` for the AI and sight-line tools.

**Branches: space colonization** (Runions et al. 2007). Attraction points fill the species' crown envelope (a
lobed dome for the oak, a column for the poplar, an oval for the birch, flat tiers at the whorls for the pine, a
dome or a vase for the shrubs), thinned by a lumpy field so the crown grows in masses with gaps. Branch nodes grow
toward their points, one segment a step, bent by the species' tropism (the birch's tips droop, the poplar sweeps
up, the pine's branches stay flat). The oak grows its scaffold first (a few far points: 4-6 heavy limbs leaving a
short bole at different heights), then the twigs. Radii follow the pipe rule (r^2.4 of a branch = the sum over
its children, a little more each segment so limbs taper), scaled so the trunk has the species' radius, with a root
flare (`flare` times wider at the ground, fading over `flare_h` metres).

**Stocky trunks** (the user, 2026-10-13: the trees looked "way too thin for their length"; the thick-trunked
broadleaves "look way better"). Both kits share the skeletons, so the collision is one: chest-height diameter
now 3.7-12 % of the height (was 1.8-9 %): oak 1.4-1.5 m (was 0.8-1.0), pine 1.0-1.1 m (0.45-0.5), poplar 0.9 m
(0.5), birch 1.1-1.25 m (0.25-0.33; first 0.55-0.65, doubled again after the user's "the birch ones still look too
thin", with a flare of 0.7 over 0.9 m: sturdy cartoon birches, `renders/tree_birch_trunks.jpg` before/after from
`tree_compare_render.py`), apple 0.5 m (0.3). The pines are shorter and less pencil-like (20 and 17.5 m,
were 23 and 20; crown_frac 0.5). The crowns stay up: no crown was lowered, so a forest keeps its clear view at
eye level. The lowest leaves (vibrant kit): oak 6.4 / 4.5 m, poplar 4.2, birch 5.7 / 4.3, pine 10.1 / 8.3 (were
13.1 / 11.5), veteran oak 4.4, beech 6.9, willow 2.5; only the apple (1.5 m) and the shrubs reach eye level.
`val_etf extraction::trees` tests check the trunk collision against both kits' bark at chest height.

**Leaves: the hedge's own algorithm.** Leaf puffs sit on the outer twigs (the last 1.3-2.2 m before each tip; none
on the inner underside of a tree's crown, so its limbs show from below). On the union of those puffs the builder
grows a hedge shell the way `foliage.rs` `hedge_shell` grows one on a box: cards spread evenly at a density per
m2 (15-18 on trees, 20 on shrubs; the hedges use 12-20), 0.18-0.44 m (the hedges' 0.32-0.6 m, a little smaller),
framed up the surface with a random roll and tilt (a sixth tilted much more), poked a little in or out; the cards
buried inside a neighbouring puff are dropped, so only the canopy's outer surface carries them, plus few deep
inside the crown. Corner normals are bent out of the mass (crown and puff) with a little of the card and a small
sphere; AO is a gradient by depth into the puff union and into the crown (never black), darker undersides, value
and hue jitter; vertex alpha is the sway weight. No clump cores (they read as dark balls). The leaves of LOD0 and
LOD1 are drawn with the foliage system's hedge `FoliageMaterial` (its sheet, light wrap, translucency and wind), so
trees, shrubs and hedges share one leaf look. `renders/tree_kit_hedge_compare.jpg` puts them next to a hedge built
by a Python port of the game's hedge builder.

**LOD1 matches LOD0** (the user saw "a weird animation between the quality types": the old LOD1 was another,
darker tree with dark cores, a copy of the sheet, a plain material and no wind, inside a wide dithered band): the
same crown and puffs, bark down to 5 cm radius (LOD0 2 cm), and 2.2x bigger cards, 1 / 2.2^2 as many (the same leaf
cover), sunk a little so the crown keeps its size, on the same sheet and material. Each LOD1 card corner takes the
colour (AO, value), bent normal and sway weight of the LOD0 corners around it (Gaussian-weighted, a card's
half-size), times the card's own jitter, so LOD1 is lit and moves as LOD0 does. The builder prints how close LOD1
comes from the impostor's view (`MATCH`): mean colour within 1-2 %, leaf cover 1.00-1.03, height and width within
3 %, silhouette overlap 0.75-0.96 at 1/8 size (birch and apple, with their small loose puffs, lowest).

**Impostors**: three crossed double-faced quads; the game culls the back face. Each quad shows its own view of
LOD0 (three captures per variant in an 8 x 8 atlas of 256 px cells): its albedo (texture x vertex colour, so the
cards' own AO and nothing more; `tree_impostors.png`) and its bent normals in the quad's tangent space
(`tree_impostors_normal.png`; the quads' normals face the way they face). The game draws them with the leaves'
own foliage material on those two textures, so a far crown is lit, wrapped and back-lit as its LOD0 is, with its
sunny side bright and its far side dark on all three planes alike. Every transparent pixel's colour is filled
(push-pull), as the game's mip chain averages colour without weighting by alpha. The alpha is remapped so that the
game's cut at 0.5 keeps LOD0's leaf cover, single pinholes filled; and as the three planes seen together fill each
other's gaps (about 20 % more cover than the tree), each plane keeps only 0.7-0.97 of its view's cover (found by
bisection on the planes' own masks), so the impostor covers what LOD0 does (+0-9 % measured from six yaws).
(The old impostors had an extra lit term and Cycles AO in the capture, flat mostly-up normals, a closed alpha 5-27 %
denser than LOD0 and the planes' overlap on top: far crowns came out denser and, against the sun, half as bright
again as LOD1.)

`renders/tree_lod_strip.jpg`: oak (sun behind / against the sun), birch, pine and hawthorn at each switch distance,
the old kit against this one, in shading that follows the game's (foliage wrap and translucency, no shadows), with
the value and cover of each LOD against the one it replaces. Before: LOD1 0.64-0.86 of LOD0's value, the impostor
up to 1.49 of LOD1's and 1.32 its cover. Now: 0.98-1.04 and 0.99-1.10.

Collision per tree (made by the simulation from `trees/species.json`): the trunk where its bark is, as octagonal
pieces up the bole to the first big fork (`collision.trunk`: each as wide as the bark in it and centred on it, so a
leaning trunk is followed; finer near the root flare; solid wood: stops bullets and players), and an octagonal
canopy (foliage_thin: stops bullets and sight, not players). Shrubs in the woods get a canopy volume. A sim test
shoots and walks into cover and ordinary trunks and checks both stop at the bark.

### The vibrant trees (TEXTURE STYLE, DIRECTION_LOG 31)

The user likes the hedges and bushes; the trees looked photographic and scraggly next to them (small leaf sprays
with sky through every crown). Under TEXTURE STYLE VIBRANT the game draws a second kit,
`trees/tree_kit_vibrant.glb`, in the concept art's look: the same trees (growth, bark and so collision: a test
compares every bark mesh), their leaf puffs merged into fewer, bigger, rounder clumps (the crown's place and size
kept: canopy radius 0.88-1.04, height 0.94-1.05 of the original), carrying bigger painted clump cards (0.4-0.85 m,
8-9 per m2) with softer AO, a warm light on each clump's upper side and a cool one below, and a tone per clump;
40-60 % of the original's leaf triangles. ORIGINAL keeps `tree_kit.glb`. `extraction/trees.rs` picks the kit by
the same rule that picks the leaf sheet (VIBRANT, the extraction family Vibrant in look.ron, both files deployed)
and swaps it live on a style change (the trees on show stay until the other kit is in).

1. `python vibrant_trees.py gen` (Krea2, claims the shared GPU flag): painterly round foliage clumps per species
   and painted bark, raws in `art/briefs/style_pass/krea_raw/trees/` with their prompts and seeds.
2. `python vibrant_trees.py build`: `textures_vibrant/tree_leaves.png` (+ normals; the original cell layout, each
   clump recoloured to its species' saturated green with its painted light kept and red fruit left alone) and
   `textures_vibrant/tree_atlas.png` (the bark strips: light taken out across each, then made to wrap round).
3. `blender -b --factory-startup -P build_tree_kit.py -- --vibrant`: the kit, its impostors
   (`textures_vibrant/tree_impostors*.png`), `renders/*_vibrant.jpg` and `_work/impostors_vibrant/species.json`
   (for comparison only: the game's species.json stays the original kit's). Its numbers are in
   `tree_species.json` "vibrant".

`blender_build.py -- --render <views> --vibrant` renders the map as VIBRANT shows it (`extraction_<view>_vibrant.jpg`).

## Crop rows with the game's instanced grass

The maize stands as kit cards since the finish (`dress.maize`); the wheat's rows are still its texture's. The grass
tufts (`val_etf/src/foliage/grass.rs`) could grow both instead, nearer the camera:
1. Add a `crops` block to `foliage.ron` (wheat: 0.9-1.1 m blades in rows 0.3 m apart; maize: 1.8-2.3 m in rows
   0.75 m apart; widths, colours, sway), separate from `tufts` (its tests cap tufts at 0.25 m).
2. Generate `Tuft`s along the rows instead of `place_tufts`: for the cover map's wheat and maize quads within about
   40 m of the camera, step along the class's row direction (+-60 degrees, `TerrainHeader::ROW_BIT`) and put the
   roots on the height field (`Heightfield::height_at`).
3. Build them with `tuft_blades` into 12 m chunk meshes with the `GrassMaterial`, tinted through `GrassUniform`
   (`ground_tint`, `tip`), culled per chunk like the tufts; the shader already shrinks blades into the ground with
   distance, where the crop texture takes over.
4. Optionally a `foliage_thin` volume per maize strip, so tall maize hides players from bullets and sight.

## View distance: LOD fades, scopes and fog (`game/assets/data/view_distance.ron`)

- Every LOD switch (trees, shrubs and terrain chunks) is a dithered crossfade over a band of max(2 m, 3 % of the
  switch distance) either side (it was max(4 m, 7 %): with LODs that did not match, both showed at once, dithered,
  over a wide band). Trees switch at 45 m and 150 m, shrubs at 34 m and 100 m (were 40/140 and 30/90), times the
  plant's scale (0.7-1.4).
- LOD follows screen size: aimed through an optic every `VisibilityRange` is scaled by the zoom
  (`view_distance.rs`), so a tree 400 m away through a 12x scope uses the LOD it has at 33 m. The ranges are
  rewritten when the zoom has moved past a 1.2x step, not every frame: while the lens is on its way to a known zoom
  (the ADS blend toward the optic in hand, a variable scope easing to its scrolled zoom) once it is half-way there
  in log zoom, so the LODs change inside the zoom-in or zoom-out and never on the settled scope image; else once
  the zoom has settled. Backdrop plants that skip their near LODs show their first LOD from 0 m, so a scope never
  finds a gap. Players and loot have no ranges.
- Fog: linear from 200 m (clear fight ranges) to 1,400 m in the sky's colour, the same through a scope.

## Performance (expected; measure with `VETF_PERF=1`)

- Terrain: 480 chunks x 4 LODs = 3,948 meshes; around a player about 580k terrain triangles are drawn in all
  directions (16 chunks at 1 m, 72 at 2 m, 288 at 4 m, 104 at 8 m), a third of that in view.
- Static kit: 702 meshes merged per 128 m chunk and material (16 of them the locked storage doors' own nodes),
  537.2k triangles (the treatment plant and the weir deck about 210k of them, the self-storage site 161k, the fill
  71k (round 2 40k, most of it the polytunnels' film and hoops and the sandbags), the container park 27k). The
  plant's 269, the park's 170 and the storage site's 457 catalog props add about 355k, 150k and 684k triangles at
  LOD0 if all were in view (the storage site's 23 vehicles are 291k of that, and most of its dressing stands inside
  units); the fill's 313 are spread over the map, one zone in view at a time.
- Trees: 11,355 plants (131 of them cover trees, 79 the fill's orchards, willows and street trees) as about 50,300 entities (bark and leaves of LOD0 and LOD1,
  impostor) but 64 (mesh, material) pairs, so Bevy draws them as about 64 instanced batches (plus shadows). Tree
  triangles drawn: about 0.65M from the map centre, about 1.96M in the North Woods (all directions; LOD0 to 45 m,
  LOD1 to 150 m, a third of it in view; it was 0.44M and 1.32M with the old LOD1 and 40/140 m).
- Collision: the height field (1.97M samples, 3.9 MB), 5,412 kit volumes (4 of them the locked storage doors, which
  move), the Showhome v3 volumes, a trunk and a canopy for 5,261 plants (about 16k brushes) behind the grid broad
  phase.
- No per-frame allocations: the terrain and trees are built once on entering the map; mip chains are built on
  background tasks.

## Known limits

- POIs are greyboxes; footstep and bullet-mark lookups do not know the terrain yet (default sounds, no decals on
  the ground); no wind on the impostors (LOD1 sways as LOD0 does); the wheat's rows are texture only (the maize's cards do not
  sway); the basement interior light of Showhome v3 is keyed
  to `showhome_full` in `interiors.ron` only.
