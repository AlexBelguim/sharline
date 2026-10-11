# Extraction map: first whole-map pass (`extraction`, "EXTRACTION (WIP)")

The 1300 x 1100 m map of `design/maps/extraction/` (layout v0.2), built as data from the layout: terrain, roads,
crossings, woods, fields, POI greyboxes and markers, with the real Showhome v3 in its Showhome slot. The real
POIs replace their greyboxes area by area later.

## Rebuild

Run from `assets/maps/extraction/src/` (Blender: `"C:/Program Files/Blender Foundation/Blender 5.2/blender.exe"`):

1. `python export_layout.py`: the design layout (+ its derived geometry) into `data/layout_build.json`.
2. `python terrain.py`: the height field and land cover (`game/assets/maps/extraction/terrain/`).
3. `bash gen_textures.sh <flag dir>` (GPU, Krea2) then `python make_textures.py`: terrain, tree atlas, greybox grid.
4. `blender -b --factory-startup -P build_tree_kit.py`: the tree kit (`trees/tree_kit.glb`, `trees/species.json`,
   the impostor atlas, `renders/tree_kit_lineup.jpg`).
5. `python build_map_data.py`: static meshes, `collision.json`, `vegetation.json`, `placements.ron`, the manifest.
6. `blender -b --factory-startup -P blender_build.py -- --export` (kit GLB), `-- --render all` (review renders).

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
- **POI greyboxes:** farm, Forester's Hut, container park, water treatment plant (clarifiers, eggs, the sunken
  aeration basin with catwalks and ramps, drying beds), substation, self-storage (with stair ramps to the roofs),
  gas station (canopy, islands, car-wash tunnel, price pylon), sluice house, chapel, 14 field structures, 63 hay
  stacks, 8 pylons with wires, fences with their gates, the east industrial edge and roadblock, the dike fence.
- **Showhome v3** (the real kit, not a greybox): `showhome_full` loaded by its own loader in the world frame (kit
  scenes, props, foliage, collision), drawn by the existing kit, foliage and grass systems.
- **Hedgerows:** 49, as solid foliage collision (a 3.5 m gap every ~45 m) dressed with hawthorn/hazel shrubs and a
  tree every 25-40 m.
- **Markers** (`placements.ron`): 24 spawns (8 zones x 3, all open for 16-player raids, DIRECTION_LOG 21), the six
  extracts (X3 moved onto the jetty, its layout point is in the water), four bound clips.

## The tree kit (`src/build_tree_kit.py`, `src/tree_species.json`)

Eleven variants grown from species habits: oak (two, one with a dead limb), a dead oak snag, Lombardy poplar,
birch (two, one with a dead branch), Scots pine (two, one with a broken top), apple, hawthorn and hazel. Each has
LOD0 (bark + leaf cards, 1.6-5.9k triangles), LOD1 (0.6-2.3k) and a 12-triangle impostor (three crossed quads,
ambient-lit capture in `tree_impostors.png`).

The near leaf cards use **the game's foliage system**: they are built with its hedge-card conventions (card size,
tilt, normals bent from the clump volume, AO by depth and underside, value and hue jitter, sway weight in vertex
alpha), UV'd into its own hedge-card sheet and drawn with its hedge `FoliageMaterial`, so trees and hedges share
leaves, lighting and wind. The live foliage builder itself grows one box-shaped shell per volume, on the main thread,
open at the bottom, which cannot serve thousands of floating crowns; the cards are therefore baked per variant
and instanced. LOD1 and impostors use the tree atlas (`tree_atlas.png`: bark strips plus a copy of the hedge
cards).

Collision per tree (made by the simulation from `trees/species.json`): an octagonal trunk (wood, solid) and an
octagonal canopy (foliage_thin: stops bullets and sight, not players). Shrubs in the woods get a canopy volume.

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

## Performance (expected; measure with `VETF_PERF=1`)

- Terrain: 480 chunks x 4 LODs = 3,948 meshes; around a player about 580k terrain triangles are drawn in all
  directions (16 chunks at 1 m, 72 at 2 m, 288 at 4 m, 104 at 8 m), a third of that in view.
- Static kit: 415 meshes merged per 128 m chunk and material, 71.7k triangles.
- Trees: 11,304 plants as 40,068 entities (bark, leaves, LOD1, impostor) but 44 (mesh, material) pairs, so Bevy
  draws them as about 44 instanced batches (plus shadows). Tree triangles drawn: about 0.4M from the map centre,
  about 1.1M in the North Woods (all directions).
- Collision: the height field (1.97M samples, 3.9 MB), 2,135 kit volumes, the Showhome v3 volumes, a trunk and a
  canopy for 5,240 plants (about 16k brushes) behind the grid broad phase.
- No per-frame allocations: the terrain and trees are built once on entering the map; mip chains are built on
  background tasks.

## Known limits

- POIs are greyboxes; footstep and bullet-mark lookups do not know the terrain yet (default sounds, no decals on
  the ground); no wind on LOD1 and impostors; no crop rows yet; the basement interior light of Showhome v3 is keyed
  to `showhome_full` in `interiors.ron` only.
