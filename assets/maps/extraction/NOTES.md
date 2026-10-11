# Extraction map: first whole-map pass (`extraction`, "EXTRACTION (WIP)")

The 1300 x 1100 m map of `design/maps/extraction/` (layout v0.2), built as data from the layout: terrain, roads,
crossings, woods, fields, POI greyboxes and markers, with the real Showhome v3 in its Showhome slot. The real
POIs replace their greyboxes area by area later.

## Rebuild

Run from `assets/maps/extraction/src/` (Blender: `"C:/Program Files/Blender Foundation/Blender 5.2/blender.exe"`):

1. `python export_layout.py`: the design layout (+ its derived geometry) into `data/layout_build.json`.
2. `python terrain.py`: the height field and land cover (`game/assets/maps/extraction/terrain/`).
3. `bash gen_textures.sh <flag dir>` (GPU, Krea2) then `python make_textures.py`: terrain, tree atlas, greybox grid;
   `python paint_plant.py`: the treatment plant's painted textures (decals, weeds, grating, egg plates, ...).
4. `blender -b --factory-startup -P build_tree_kit.py`: the tree kit (`trees/tree_kit.glb`, `trees/species.json`,
   the impostor atlas, `renders/tree_kit_lineup.jpg`).
5. `python build_map_data.py`: static meshes, `collision.json`, `vegetation.json`, `placements.ron`, the manifest.
6. `blender -b --factory-startup -P blender_build.py -- --export` (kit GLB), `-- --render all` (review renders;
   `-- --render plant_gate plant_control --no-v3` renders named views without the Showhome v3 kit, faster).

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
- **Roads:** every road, track and path of the layout, plus two links joining Showhome v3's public street to the
  front street and the West Gate road. Asphalt, gravel and dirt ribbons on the terrain, kerbs and pavements on the
  streets, dashed and edge markings on the Old Road, lane markings, median and barriers on the highway.
- **Crossings:** Road Bridge (13 m deck, parapets, piers, two wrecks), Dirt Bridge (timber deck, rails, old
  piers), the Weir (sill, 8 piers, 7 gates, railed catwalk), the Overpass, the U1 box tunnel (walls, deck slab,
  centre pillars), the dike sluice and gate bridge, the sluice-house jetty, the X6 culvert headwall.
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
- **POI greyboxes:** farm, Forester's Hut, substation, self-storage (with stair ramps to the roofs),
  gas station (canopy, islands, car-wash tunnel, price pylon), sluice house, chapel, 14 field structures, 63 hay
  stacks, 8 pylons with wires, fences with their gates, the east industrial edge and roadblock, the dike fence.
- **Showhome v3** (the real kit, not a greybox): `showhome_full` loaded by its own loader in the world frame (kit
  scenes, props, foliage, collision), drawn by the existing kit, foliage and grass systems.
- **Hedgerows:** 49, as solid foliage collision (a 3.5 m gap every ~45 m) dressed with hawthorn/hazel shrubs and a
  tree every 25-40 m.
- **Markers** (`placements.ron`): 24 spawns (8 zones x 3, all open for 16-player raids, DIRECTION_LOG 21), the six
  extracts (X3 moved onto the jetty, its layout point is in the water), four bound clips.

## The tree kit (`src/build_tree_kit.py`, `src/tree_species.json`)

Thirteen variants: oak (a forest oak and a low-forking field oak with a dead limb), a dead oak snag, Lombardy
poplar, birch (two, one with a dead branch), Scots pine (two, one with a broken top), apple, hawthorn, hazel, and
two **cover trees**: a veteran oak and a beech. LOD0 is bark plus leaf cards (3.6-23.7k triangles; the cover trees
38-43k, but there are only 149 of them), LOD1 0.3-6k, the impostor 12.

**Leaves per species** (`src/paint_leaves.py` paints `tree_leaves.png`, 4 x 4 cells, with its normal map): lobed
dark oak leaves, small yellow-green triangular birch leaves on hanging twigs, rounded poplar leaves with silvery
undersides, pine needle tufts, apple leaves (one cell with apples and late blossom), small lobed hawthorn leaves
with haws, round toothed hazel leaves; the beech borrows the apple's ovate leaves, darker. Same painted style as
the hedge cards (a dark inner mass, lighter leaves on top, lit from the top left). Each variant picks its `cells`.
The hedge sheet stays for hedges and bushes. The tree atlas's leaf quadrant (LOD1) is a copy of this sheet.

**Cover trees**: trunks 1.2-1.8 m across at chest height (veteran oak about 1.7 m, beech about 1.4 m) with a short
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
flare: oak 0.8-1.0 m across, pine 0.5 m, poplar 0.5 m, birch 0.25-0.3 m.

**Leaves: the hedge's own algorithm.** Leaf puffs sit on the outer twigs (the last 1.3-2.2 m before each tip; none
on the inner underside of a tree's crown, so its limbs show from below). On the union of those puffs the builder
grows a hedge shell the way `foliage.rs` `hedge_shell` grows one on a box: cards spread evenly at a density per
m2 (15-18 on trees, 20 on shrubs; the hedges use 12-20), 0.18-0.44 m (the hedges' 0.32-0.6 m, a little smaller),
framed up the surface with a random roll and tilt (a sixth tilted much more), poked a little in or out; the cards
buried inside a neighbouring puff are dropped, so only the canopy's outer surface carries them, plus few deep
inside the crown. Corner normals are bent out of the mass (crown and puff) with a little of the card and a small
sphere; AO is a gradient by depth into the puff union and into the crown (never black), darker undersides, value
and hue jitter; vertex alpha is the sway weight. No clump cores near (they read as dark balls from below); LOD1
has small leaf-coloured cores under its bigger, fewer cards. The near leaves are drawn with the foliage system's
hedge `FoliageMaterial` (its sheet, light wrap, translucency and wind), so trees, shrubs and hedges share one leaf
look. `renders/tree_kit_hedge_compare.jpg` puts them next to a hedge built by a Python port of the game's hedge
builder.

**Impostors**: three crossed double-faced quads; the game culls the back face (`Mask(0.5)`, back-face culling, no
specular). Each quad shows its own view of LOD0 (three captures per variant in an 8 x 8 atlas of 256 px cells,
`tree_impostors.png`). The capture is unlit (albedo x the cards' AO x the crown's own occlusion), so the game
lights the far trees as it lights the near ones; pinholes in the alpha are closed and every transparent pixel's
colour is filled (push-pull), because the game's mip chain averages colour without weighting by alpha. Face
normals are mostly up, so the three planes light alike.

Collision per tree (made by the simulation from `trees/species.json`): the trunk where its bark is, as octagonal
pieces up the bole to the first big fork (`collision.trunk`: each as wide as the bark in it and centred on it, so a
leaning trunk is followed; finer near the root flare; solid wood: stops bullets and players), and an octagonal
canopy (foliage_thin: stops bullets and sight, not players). Shrubs in the woods get a canopy volume. A sim test
shoots and walks into cover and ordinary trunks and checks both stop at the bark.

## Crop rows with the game's instanced grass

Not built yet; the crop textures carry the rows. The grass tufts (`val_etf/src/foliage/grass.rs`) can grow them:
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

- Every LOD switch (trees, shrubs and terrain chunks) is a dithered crossfade over a band of max(4 m, 7 % of the
  switch distance) either side; the foliage shader now dithers too, so leaves fade into LOD1 instead of popping.
- LOD follows screen size: aimed through an optic every `VisibilityRange` is scaled by the zoom
  (`view_distance.rs`), so a tree 400 m away through a 12x scope uses the LOD it has at 33 m. The ranges are
  rewritten once the zoom settles past a 1.2x step, not every frame. Backdrop plants that skip their near LODs
  show their first LOD from 0 m, so a scope never finds a gap. Players and loot have no ranges.
- Fog: linear from 200 m (clear fight ranges) to 1,400 m in the sky's colour, the same through a scope.

## Performance (expected; measure with `VETF_PERF=1`)

- Terrain: 480 chunks x 4 LODs = 3,948 meshes; around a player about 580k terrain triangles are drawn in all
  directions (16 chunks at 1 m, 72 at 2 m, 288 at 4 m, 104 at 8 m), a third of that in view.
- Static kit: 565 meshes merged per 128 m chunk and material, 309.5k triangles (the treatment plant and the weir
  deck about 210k of them, the container park 27k). The plant's 269 and the park's 170 catalog props add about 355k and
  150k triangles at LOD0 if all were in view.
- Trees: 11,165 plants (149 of them cover trees) as about 38,900 entities (bark, leaves, LOD1, impostor) but 52
  (mesh, material) pairs, so Bevy draws them as about 52 instanced batches (plus shadows). Tree triangles drawn:
  about 0.42M from the map centre, about 1.35M in the North Woods (all directions; LOD0 to 40 m, LOD1 to 140 m, a
  third of it in view).
- Collision: the height field (1.97M samples, 3.9 MB), 3,919 kit volumes, the Showhome v3 volumes, a trunk and a
  canopy for 5,240 plants (about 16k brushes) behind the grid broad phase.
- No per-frame allocations: the terrain and trees are built once on entering the map; mip chains are built on
  background tasks.

## Known limits

- POIs are greyboxes; footstep and bullet-mark lookups do not know the terrain yet (default sounds, no decals on
  the ground); no wind on LOD1 and impostors; no crop rows yet; the basement interior light of Showhome v3 is keyed
  to `showhome_full` in `interiors.ron` only.
