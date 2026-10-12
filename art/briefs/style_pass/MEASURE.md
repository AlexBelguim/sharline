# Texture style pass: measurements

DIRECTION_LOG 31. The user: the Showhome (v3) and the playground props are the look; Wervik, parts of the worksite,
the container park, the treatment plant and then the whole extraction map are not ("highly saturated and colourful,
more cartoon"; later "a colourful land, a little futuristic, and fit the concept art"). These are the numbers behind
the vibrant grade (`tools/style_pass/grade.py`) and the Krea2 terrain (`tools/style_pass/krea_terrain.py`).

Made by `python tools/style_pass/measure.py` (raw numbers per texture in `measure.json`).

## How it is measured

- **Effective albedo.** A texture is measured as its material shows it: the image times the glTF baseColorFactor
  and each common vertex colour (Bevy multiplies COLOR_0 in). This matters: the Showhome paints neutral, clean
  textures with vertex colours (its fibre-cement cladding carries [0.60, 0.37, 0.19] on average), the playground props
  tint flat textures with their factor, and the extraction terrain multiplies each family by its land-cover class
  tint. Measured alone, those images read grey.
- **Concept** frames and **render** frames are whole images (lit, with sky), so their value spread is lighting; use
  them for colour energy, not for albedo targets. The render rows are the maps' own Blender review renders.
- All metrics at <= 1024 px, OKLab (L and chroma x 100), medians over the set:
  - **HSV sat / chroma / chroma p90**: how colourful;
  - **L p5 / p50 / p95, L sd**: value range and global contrast;
  - **hue sd, hue bins**: hue spread inside one texture (chroma-weighted circular SD; 30 degree bins >= 8 %);
  - **fine**: grain (L minus its 1.5 px blur); **mid**: shape detail (1.5 to 6 px: joints, seams, bricks);
    **macro**: blotches and stains (the 24 px blur's spread); **chroma noise**: colour speckle (a/b minus a 2 px blur).

## Reference and off-style sets (original and vibrant)

| set | n | HSV sat | chroma | chroma p90 | L p5 | L p50 | L p95 | L sd | hue sd | hue bins | fine | mid | macro | chroma noise |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| showhome_v3 | 30 | 0.18 | 2.8 | 3.4 | 44 | 58 | 65 | 5.0 | 4 | 2 | 1.33 | 2.04 | 1.98 | 0.09 |
| showhome_ground | 8 | 0.12 | 1.9 | 1.9 | 62 | 64 | 65 | 0.8 | 2 | 1 | 0.09 | 0.15 | 0.58 | 0.04 |
| playground | 7 | 0.21 | 2.2 | 2.3 | 67 | 68 | 69 | 0.7 | 1 | 1 | 0.04 | 0.07 | 0.53 | 0.04 |
| concept | 15 | 0.28 | 3.8 | 6.8 | 22 | 48 | 83 | 20.0 | 73 | 4 | 3.51 | 4.83 | 14.38 | 0.64 |
| wervik | 36 | 0.21 | 3.5 | 4.0 | 46 | 59 | 69 | 5.8 | 11 | 2 | 1.23 | 2.22 | 2.18 | 0.45 |
| wervik.vibrant | 36 | 0.29 | 5.0 | 6.9 | 53 | 62 | 66 | 3.4 | 5 | 1 | 0.94 | 1.63 | 0.98 | 0.29 |
| wervik_ground | 18 | 0.16 | 2.4 | 3.3 | 45 | 58 | 62 | 3.9 | 14 | 2 | 1.21 | 1.61 | 1.48 | 0.19 |
| wervik_ground.vibrant | 18 | 0.20 | 3.0 | 3.9 | 52 | 59 | 61 | 1.8 | 4 | 2 | 0.59 | 0.96 | 0.70 | 0.11 |
| worksite | 30 | 0.05 | 0.7 | 1.1 | 51 | 66 | 76 | 4.4 | 20 | 2 | 0.72 | 1.68 | 2.46 | 0.11 |
| worksite.vibrant | 30 | 0.20 | 3.0 | 3.6 | 58 | 65 | 73 | 2.3 | 2 | 1 | 0.44 | 0.98 | 1.17 | 0.08 |
| extraction_terrain | 23 | 0.37 | 6.5 | 8.1 | 56 | 62 | 67 | 4.4 | 4 | 2 | 1.37 | 1.87 | 2.28 | 0.24 |
| extraction_terrain.vibrant | 23 | 0.67 | 9.6 | 14.1 | 61 | 66 | 73 | 5.9 | 5 | 1 | 1.17 | 2.21 | 3.17 | 0.31 |
| extraction_kit | 6 | 0.06 | 1.3 | 1.5 | 63 | 66 | 67 | 0.9 | 2 | 1 | 0.13 | 0.20 | 0.62 | 0.04 |
| extraction_kit.vibrant | 6 | 0.12 | 1.6 | 2.1 | 66 | 67 | 67 | 0.5 | 2 | 1 | 0.06 | 0.13 | 0.34 | 0.05 |
| extraction_sites | 41 | 0.18 | 2.7 | 3.0 | 54 | 65 | 70 | 2.3 | 4 | 1 | 0.34 | 0.58 | 1.19 | 0.08 |
| extraction_sites.vibrant | 41 | 0.22 | 3.5 | 4.1 | 60 | 66 | 68 | 1.2 | 2 | 1 | 0.19 | 0.34 | 0.53 | 0.07 |

## Whole frames: the maps' review renders (originals)

| set | n | HSV sat | chroma | chroma p90 | L p5 | L p50 | L p95 | L sd | hue sd | hue bins | fine | mid | macro | chroma noise |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| render_showhome | 6 | 0.28 | 3.2 | 4.7 | 26 | 49 | 66 | 12.1 | 26 | 3 | 1.58 | 2.65 | 9.19 | 0.31 |
| render_wervik | 8 | 0.18 | 2.1 | 3.9 | 28 | 54 | 67 | 12.6 | 44 | 3 | 2.23 | 2.82 | 9.52 | 0.47 |
| render_worksite | 6 | 0.28 | 2.9 | 3.8 | 26 | 64 | 66 | 11.5 | 13 | 2 | 1.84 | 2.90 | 8.03 | 0.33 |
| render_extraction | 11 | 0.16 | 2.0 | 3.6 | 30 | 58 | 71 | 12.8 | 33 | 3 | 2.41 | 3.41 | 9.90 | 0.29 |

## What the numbers say

- **The reference is clean colour on clean surfaces.** Showhome v3 and the playground: one hue per texture (hue sd
  1-4 degrees), almost no colour speckle (chroma noise 0.04-0.09), and flat painted areas (playground L sd 0.7, fine
  0.04). Their ground layers are nearly flat colour (fine 0.09, L sd 0.8): shape comes from the normal and height
  maps. The colour lives in the paint (vertex colours, factors): cladding chroma 5-11, the playground plastics 9.
- **Wervik** has the colour but not the cleanliness: chroma noise 0.45 (five times the Showhome's), hue sd 11 (setts
  70-80: blue, brown and green stones mixed), stains and soot (macro 2.2), and its ground layers carry far more grain
  than the Showhome's (fine 1.21 against 0.09). In the renders it reads duller (sat 0.18 against 0.28) and busier
  (hue sd 44 against 26).
- **The worksite** extension textures are grey and noisy-hued: chroma 0.7 (the Showhome's tinted concretes are
  1.6-3.5) with a random hue (hue sd 20), and blotchy (macro 2.5).
- **The extraction map** is pale and beige in its renders (sat 0.16, chroma 2.0 against the Showhome's 0.28 and 3.2).
  Its site textures are mostly clean already (many are Showhome v2 library copies) but untinted: in the Showhome a
  vertex colour paints them, here nothing does. Its terrain was deliberately desaturated (the meadow by 55 %) and its
  wheat was a procedural stand-in.

## What the vibrant set does (targets)

| metric | target | how |
|---|---|---|
| chroma noise | <= 0.1 on surfaces (reference 0.04-0.09) | colour smoothed, hues pulled to the texture's 1-3 main hues |
| hue sd | <= 5 degrees (reference 1-4) | same; distinct features (a red brick in sage paint, moss on tiles) keep theirs |
| fine / macro | about half (walls), a third (ground) | grain, stains and blotches turned down; joints and seams kept |
| chroma | x 1.35-1.45, and greys at least 2-3 | a gain, and an even tint of the texture's own hue (warm greys, cool slate and steel) |
| value | p95 down a little, darks up a little | very light surfaces carry colour; gamma 0.95 |
| terrain | lush greens, golden wheat, rich earth | repainted with Krea2 (6 families, normals rebuilt from them) |

## Per texture (original, then vibrant)

### wervik

| texture | chroma | vibrant | L p50 | vibrant | L sd | vibrant | fine | vibrant | macro | vibrant |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| wv_asphalt_worn.png@M_WV_wv_asphalt_worn | 1.1 | 1.5 | 51 | 52 | 3.1 | 1.7 | 1.28 | 0.60 | 0.92 | 0.41 |
| wv_awning_canvas.png@M_WV_Canvas | 3.8 | 5.5 | 56 | 60 | 21.6 | 16.8 | 2.31 | 1.92 | 16.44 | 13.07 |
| wv_bluestone.png@M_WV_Bluestone | 1.7 | 2.5 | 48 | 50 | 2.7 | 1.3 | 0.54 | 0.30 | 1.83 | 0.82 |
| wv_brick_painted_bone.png@M_WV_wv_brick_painted_bone | 2.8 | 4.0 | 80 | 80 | 8.9 | 5.1 | 1.60 | 1.37 | 4.32 | 1.98 |
| wv_brick_painted_bone_peeling.png@M_WV_wv_brick_painted_bone_peeling | 3.4 | 4.9 | 74 | 73 | 11.8 | 6.5 | 1.82 | 1.62 | 6.95 | 3.08 |
| wv_brick_painted_sage.png@M_WV_wv_brick_painted_sage | 5.2 | 7.4 | 72 | 72 | 6.5 | 3.7 | 1.09 | 0.96 | 3.54 | 1.57 |
| wv_brick_painted_white.png@M_WV_wv_brick_painted_white | 2.3 | 3.3 | 92 | 86 | 12.1 | 5.5 | 1.92 | 1.45 | 7.54 | 2.77 |
| wv_brick_red_damp.png@M_WV_wv_brick_red_damp | 5.9 | 8.5 | 42 | 44 | 10.7 | 6.5 | 1.44 | 1.21 | 4.82 | 2.15 |
| wv_brick_red_flemish.png@M_WV_wv_brick_red_flemish | 6.6 | 9.4 | 43 | 46 | 11.5 | 7.4 | 1.58 | 1.41 | 2.15 | 0.98 |
| wv_brick_red_soot.png@M_WV_wv_brick_red_soot | 5.7 | 8.2 | 38 | 40 | 8.5 | 5.3 | 1.06 | 0.87 | 2.88 | 1.30 |
| wv_brick_red_stretcher.png@M_WV_wv_brick_red_stretcher | 7.4 | 10.6 | 45 | 48 | 9.5 | 6.1 | 1.30 | 1.13 | 2.03 | 0.92 |
| wv_brick_yellow_damp.png@M_WV_wv_brick_yellow_damp | 5.8 | 8.5 | 65 | 67 | 7.5 | 3.7 | 0.73 | 0.49 | 5.79 | 2.54 |
| wv_brick_yellow_flemish.png@M_WV_wv_brick_yellow_flemish | 6.1 | 8.9 | 71 | 73 | 6.0 | 3.4 | 0.76 | 0.53 | 2.22 | 0.99 |
| wv_brick_yellow_stained.png@M_WV_wv_brick_yellow_stained | 5.8 | 8.3 | 67 | 68 | 5.6 | 3.1 | 0.71 | 0.49 | 2.34 | 1.04 |
| wv_brick_yellow_stretcher.png@M_WV_wv_brick_yellow_stretcher | 6.5 | 9.4 | 72 | 73 | 4.7 | 2.5 | 0.56 | 0.35 | 2.08 | 0.92 |
| wv_concrete_cast.png@M_WV_Concrete | 0.9 | 2.4 | 70 | 71 | 0.6 | 0.3 | 0.18 | 0.08 | 0.36 | 0.16 |
| wv_concrete_tiles.png@M_WV_TileFloor | 1.2 | 2.4 | 71 | 72 | 6.8 | 5.1 | 2.84 | 2.59 | 1.53 | 0.62 |
| wv_iron_painted.png@M_WV_Iron | 2.1 | 3.0 | 30 | 32 | 2.4 | 1.5 | 0.57 | 0.42 | 0.86 | 0.41 |
| wv_kerb_granite.png@M_WV_wv_kerb_granite | 0.5 | 1.5 | 67 | 68 | 6.6 | 3.4 | 2.48 | 1.36 | 1.86 | 0.73 |
| wv_render_smooth.png@M_WV_Reveal | 3.2 | 4.3 | 78 | 77 | 0.8 | 0.3 | 0.15 | 0.05 | 0.63 | 0.18 |
| wv_render_smooth.png@M_WV_wv_render_smooth | 2.8 | 4.1 | 85 | 84 | 0.9 | 0.3 | 0.16 | 0.05 | 0.68 | 0.19 |
| wv_render_spalled.png@M_WV_wv_render_spalled | 3.7 | 5.4 | 74 | 74 | 9.0 | 4.9 | 1.43 | 1.24 | 6.14 | 2.71 |
| wv_road_markings.png@M_WV_wv_road_markings | 2.1 | 2.4 | 91 | 87 | 3.7 | 1.6 | 0.39 | 0.20 | 1.64 | 0.69 |
| wv_roof_pantile.png@M_WV_wv_roof_pantile | 10.6 | 13.0 | 54 | 55 | 5.3 | 3.0 | 1.18 | 0.92 | 2.94 | 1.31 |
| wv_roof_pantile_moss.png@M_WV_wv_roof_pantile_moss | 9.6 | 13.0 | 51 | 53 | 6.3 | 3.8 | 1.83 | 1.35 | 3.03 | 1.36 |
| wv_roof_slate.png@M_WV_wv_roof_slate | 1.7 | 2.5 | 37 | 39 | 4.0 | 2.5 | 1.47 | 1.14 | 2.11 | 0.96 |
| wv_roof_slate_moss.png@M_WV_wv_roof_slate_moss | 2.1 | 2.8 | 37 | 39 | 7.0 | 4.5 | 1.94 | 1.61 | 2.91 | 1.32 |
| wv_shutter_rusted.png@M_WV_Shutter | 2.8 | 4.0 | 57 | 58 | 6.0 | 3.7 | 0.83 | 0.58 | 1.65 | 0.74 |
| wv_stone_plinth.png@M_WV_Plinth | 2.2 | 3.1 | 64 | 65 | 3.1 | 1.5 | 0.32 | 0.16 | 2.53 | 1.11 |
| wv_wood_boarding.png@M_WV_Boards | 2.5 | 3.6 | 56 | 58 | 9.8 | 6.3 | 1.79 | 1.63 | 3.91 | 1.74 |
| wv_wood_paint_cream.png@M_WV_Frame | 3.5 | 5.1 | 85 | 84 | 5.1 | 3.0 | 1.54 | 1.16 | 1.92 | 0.79 |
| wv_wood_paint_green.png@M_WV_BenchWood | 4.4 | 6.3 | 39 | 41 | 3.2 | 2.1 | 0.97 | 0.77 | 1.21 | 0.54 |
| wv_wood_paint_green_faded.png@M_WV_Shop | 4.8 | 6.8 | 50 | 53 | 5.5 | 3.4 | 1.50 | 1.23 | 2.85 | 1.27 |
| wv_wood_paint_oxblood.png@M_WV_DoorRed | 9.0 | 13.0 | 38 | 40 | 3.2 | 2.1 | 0.97 | 0.77 | 1.33 | 0.60 |
| wv_wood_paint_oxblood_faded.png@M_WV_wv_wood_paint_oxblood_faded | 9.7 | 13.0 | 48 | 51 | 5.5 | 3.5 | 1.57 | 1.30 | 2.43 | 1.08 |
| wv_zinc_seam.png@M_WV_Zinc | 1.3 | 1.9 | 62 | 63 | 2.4 | 1.2 | 0.31 | 0.18 | 1.65 | 0.73 |

### wervik_ground

| texture | chroma | vibrant | L p50 | vibrant | L sd | vibrant | fine | vibrant | macro | vibrant |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| construction_sand | 5.1 | 5.1 | 75 | 75 | 0.9 | 0.9 | 0.05 | 0.05 | 0.67 | 0.67 |
| grass_verge_weeds | 10.8 | 10.8 | 61 | 61 | 1.3 | 1.3 | 0.07 | 0.07 | 1.16 | 1.16 |
| gravel | 3.3 | 3.3 | 70 | 70 | 1.4 | 1.4 | 0.16 | 0.16 | 0.99 | 0.99 |
| worksite_mud_tracks | 5.1 | 5.1 | 75 | 75 | 1.8 | 1.8 | 0.04 | 0.04 | 1.59 | 1.59 |
| worn_dirt | 4.1 | 4.1 | 43 | 43 | 0.6 | 0.6 | 0.04 | 0.04 | 0.48 | 0.48 |
| wv_asphalt_patched | 1.1 | 1.4 | 49 | 51 | 3.1 | 1.6 | 1.19 | 0.54 | 1.43 | 0.62 |
| wv_asphalt_repaired | 1.1 | 1.4 | 50 | 51 | 3.3 | 1.7 | 1.26 | 0.60 | 1.00 | 0.42 |
| wv_asphalt_worn | 1.1 | 1.4 | 51 | 52 | 3.1 | 1.6 | 1.28 | 0.58 | 0.92 | 0.39 |
| wv_concrete_tiles | 1.2 | 2.0 | 71 | 71 | 6.8 | 4.8 | 2.84 | 2.46 | 1.53 | 0.62 |
| wv_gutter_channel | 1.7 | 2.3 | 68 | 69 | 5.8 | 3.2 | 1.27 | 1.11 | 3.21 | 1.34 |
| wv_kerb_granite | 0.5 | 1.5 | 67 | 68 | 6.6 | 3.3 | 2.48 | 1.31 | 1.86 | 0.74 |
| wv_market_slabs | 2.6 | 3.0 | 68 | 67 | 10.2 | 5.6 | 2.22 | 1.88 | 7.31 | 3.30 |
| wv_market_slabs_plain | 2.5 | 3.0 | 67 | 68 | 7.1 | 4.6 | 2.39 | 2.04 | 3.89 | 1.75 |
| wv_pavers_herringbone | 8.7 | 11.6 | 49 | 51 | 3.8 | 1.8 | 0.73 | 0.41 | 1.87 | 0.78 |
| wv_pavers_stretcher | 8.8 | 11.7 | 50 | 51 | 4.0 | 1.9 | 0.81 | 0.46 | 2.06 | 0.87 |
| wv_setts_fan | 1.8 | 2.6 | 54 | 57 | 7.1 | 3.8 | 1.24 | 0.84 | 1.47 | 0.53 |
| wv_setts_rows | 1.7 | 2.6 | 53 | 56 | 6.6 | 3.5 | 1.10 | 0.77 | 1.47 | 0.53 |
| wv_setts_rows_weedy | 2.4 | 3.0 | 52 | 55 | 5.5 | 2.9 | 1.27 | 0.79 | 1.49 | 0.54 |

### worksite

| texture | chroma | vibrant | L p50 | vibrant | L sd | vibrant | fine | vibrant | macro | vibrant |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| 0372ac5afdcd60120a433348.png@M_EXT_ParkingGrate | 1.2 | 1.2 | 41 | 38 | 13.2 | 9.1 | 3.07 | 3.03 | 1.85 | 0.92 |
| 075767322793e58c9cc610e6.png@M_EXT_EarthDirt | 4.6 | 6.2 | 70 | 70 | 4.3 | 2.3 | 0.40 | 0.26 | 2.42 | 1.16 |
| 075767322793e58c9cc610e6.png@M_EXT_EarthSite | 4.2 | 5.9 | 71 | 72 | 4.5 | 2.3 | 0.41 | 0.27 | 2.49 | 1.19 |
| 0956f904346e7319a5638e56.png@M_EXT_GarageWall | 0.6 | 3.0 | 70 | 71 | 5.0 | 2.7 | 0.68 | 0.39 | 2.36 | 1.13 |
| 132b4224cddc4b45428d28a8.png@M_EXT_FacadeBand | 0.5 | 2.7 | 69 | 70 | 4.2 | 2.1 | 0.41 | 0.23 | 3.26 | 1.58 |
| 132b4224cddc4b45428d28a8.png@M_EXT_GarageColumn | 0.6 | 3.0 | 71 | 72 | 4.4 | 2.2 | 0.42 | 0.24 | 3.38 | 1.63 |
| 132b4224cddc4b45428d28a8.png@M_EXT_GarageCore | 0.5 | 2.8 | 69 | 70 | 4.3 | 2.2 | 0.41 | 0.23 | 3.28 | 1.59 |
| 132b4224cddc4b45428d28a8.png@M_EXT_RampPortal | 0.5 | 2.8 | 70 | 71 | 4.3 | 2.2 | 0.42 | 0.23 | 3.32 | 1.60 |
| 3114a9fcd944195bfecfc049.png@M_EXT_EarthClay | 6.4 | 9.0 | 51 | 52 | 2.9 | 1.4 | 0.25 | 0.14 | 2.01 | 0.97 |
| 35cda3d7cc8b5e86fb348d78.png@M_EXT_RampRibbed | 0.4 | 3.0 | 64 | 65 | 5.8 | 3.4 | 0.69 | 0.38 | 1.41 | 0.67 |
| 373ba58be0152f39546c800f.png@M_EXT_GarageFloor | 0.4 | 3.0 | 67 | 68 | 1.8 | 0.9 | 0.27 | 0.12 | 1.20 | 0.58 |
| 373ba58be0152f39546c800f.png@M_EXT_GarageFloorDark | 0.4 | 2.8 | 64 | 65 | 1.7 | 0.8 | 0.26 | 0.11 | 1.14 | 0.56 |
| 42ddf43836229891a587e907.png@M_EXT_Ground_paver_polygon | 0.6 | 3.0 | 74 | 75 | 8.9 | 6.8 | 3.70 | 3.32 | 2.76 | 1.32 |
| 44e7e491b48f4172204aa731.png@M_EXT_GroundDecals | 2.5 | 3.4 | 56 | 58 | 18.9 | 18.4 | 0.75 | 0.49 | 18.74 | 18.34 |
| 55ba471c8f5758de774946f6.png@M_EXT_EarthMud | 2.4 | 3.4 | 40 | 42 | 3.0 | 1.7 | 0.39 | 0.23 | 1.76 | 0.87 |
| 5a6eadb3604b55ac687f5e25.png@M_EXT_GarageLane | 0.2 | 3.0 | 62 | 63 | 2.1 | 1.1 | 0.13 | 0.08 | 1.42 | 0.69 |
| 5da8e9f1b11387819b15c9bc.png@M_EXT_Ground_paver_diamond | 0.5 | 3.0 | 64 | 65 | 11.4 | 7.8 | 2.87 | 2.63 | 3.09 | 1.47 |
| 76fcad5da1580b2a70c8d1cc.png@M_EXT_FloorDigits | 0.7 | 0.8 | 90 | 87 | 0.0 | 0.0 | 0.00 | 0.00 | 0.00 | 0.00 |
| 90de3fa128b84b74982b5f8d.png@M_EXT_Ground_paver_basket | 0.5 | 3.0 | 57 | 59 | 10.3 | 6.4 | 1.61 | 1.52 | 4.79 | 2.30 |
| 9e0288c201e5e8daf97b46cf.png@M_EXT_WallStreaks | 0.5 | 0.7 | 39 | 39 | 15.3 | 11.5 | 1.07 | 0.89 | 5.21 | 4.06 |
| a77a840af02a063c4445e299.png@M_EXT_Ground_paver_diamond_worn | 1.1 | 3.0 | 63 | 64 | 10.4 | 6.6 | 2.19 | 1.93 | 3.74 | 1.79 |
| ac32aeda7f1294bb61d0f694.png@M_EXT_EarthRubble | 1.9 | 2.9 | 59 | 59 | 9.8 | 5.2 | 0.88 | 0.51 | 5.55 | 2.68 |
| af5d547db0019c45426fbc04.png@M_EXT_GarageColumnBand | 7.2 | 7.8 | 68 | 65 | 22.8 | 18.1 | 2.79 | 2.47 | 14.43 | 11.73 |
| bc1dc4ced1f90621af1c0efd.png@M_EXT_EarthGravel | 2.6 | 3.7 | 61 | 62 | 5.8 | 3.4 | 0.75 | 0.59 | 2.66 | 1.28 |
| c19273e0de0e26e297566749.png@M_EXT_Ground_paver_polygon_worn | 1.0 | 3.0 | 72 | 73 | 9.0 | 6.2 | 2.92 | 2.60 | 4.38 | 2.11 |
| c94682bccac0a3435e618db1.png@M_EXT_GarageSoffit | 0.5 | 3.0 | 52 | 54 | 2.0 | 1.0 | 0.28 | 0.14 | 1.23 | 0.60 |
| cd611686a2ecf986cc8997f4.png@M_EXT_StoneCladding | 1.6 | 3.0 | 59 | 60 | 6.5 | 3.9 | 1.08 | 0.85 | 1.97 | 0.95 |
| dc8a85b129141013d3fe9323.png@M_EXT_GarageLineWhite | 0.8 | 1.1 | 90 | 86 | 4.0 | 2.0 | 1.26 | 0.71 | 1.42 | 0.51 |
| dc8a85b129141013d3fe9323.png@M_EXT_GarageLineYellow | 12.2 | 11.9 | 83 | 80 | 3.7 | 1.8 | 1.16 | 0.65 | 1.31 | 0.48 |
| dc8a85b129141013d3fe9323.png@M_EXT_RoadYellow | 11.7 | 11.5 | 83 | 80 | 3.7 | 1.8 | 1.16 | 0.65 | 1.31 | 0.48 |

### extraction_terrain

| texture | chroma | vibrant | L p50 | vibrant | L sd | vibrant | fine | vibrant | macro | vibrant |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| dirt@dirt | 4.2 | 6.0 | 62 | 64 | 0.9 | 0.5 | 0.08 | 0.05 | 0.77 | 0.40 |
| dirt@nursery | 4.8 | 6.4 | 58 | 59 | 0.9 | 0.5 | 0.07 | 0.04 | 0.72 | 0.38 |
| dirt@riverbed | 3.9 | 5.3 | 53 | 54 | 0.8 | 0.4 | 0.07 | 0.04 | 0.66 | 0.34 |
| dirt@site | 5.2 | 6.9 | 64 | 65 | 1.0 | 0.5 | 0.08 | 0.05 | 0.79 | 0.41 |
| forest_floor@forest | 6.3 | 8.5 | 42 | 44 | 9.1 | 6.3 | 2.14 | 1.26 | 3.65 | 3.45 |
| maize_rows@maize | 7.6 | 9.6 | 52 | 54 | 12.0 | 12.4 | 5.30 | 3.13 | 0.60 | 2.60 |
| meadow@bank_grass | 8.0 | 16.4 | 63 | 72 | 4.4 | 5.8 | 1.35 | 1.17 | 2.45 | 3.43 |
| meadow@clearing | 7.9 | 16.5 | 64 | 73 | 4.5 | 5.9 | 1.38 | 1.20 | 2.51 | 3.51 |
| meadow@dike | 8.5 | 17.1 | 64 | 73 | 4.4 | 5.9 | 1.38 | 1.19 | 2.48 | 3.48 |
| meadow@ditch | 7.5 | 15.5 | 58 | 67 | 4.1 | 5.4 | 1.26 | 1.09 | 2.26 | 3.17 |
| meadow@fallow | 7.6 | 16.5 | 68 | 77 | 4.8 | 6.4 | 1.46 | 1.27 | 2.69 | 3.79 |
| meadow@hedge_bank | 6.5 | 14.5 | 58 | 66 | 4.1 | 5.4 | 1.25 | 1.08 | 2.28 | 3.20 |
| meadow@meadow | 7.9 | 16.9 | 66 | 75 | 4.6 | 6.1 | 1.41 | 1.23 | 2.57 | 3.60 |
| meadow@pasture | 9.3 | 17.7 | 64 | 73 | 4.4 | 5.9 | 1.38 | 1.19 | 2.46 | 3.46 |
| meadow@slope | 7.6 | 16.2 | 64 | 72 | 4.5 | 5.9 | 1.37 | 1.19 | 2.51 | 3.52 |
| meadow@verge | 7.5 | 16.5 | 66 | 75 | 4.6 | 6.2 | 1.42 | 1.24 | 2.60 | 3.65 |
| ploughed@ploughed | 4.9 | 7.3 | 43 | 42 | 10.1 | 15.2 | 3.06 | 2.20 | 0.75 | 1.88 |
| riprap@riprap | 1.0 | 2.7 | 57 | 55 | 9.5 | 12.8 | 1.95 | 1.12 | 2.68 | 8.95 |
| wheat_rows@wheat | 11.8 | 12.8 | 74 | 71 | 8.2 | 12.2 | 2.37 | 3.61 | 2.91 | 3.10 |
| yard@deck | 0.7 | 2.0 | 50 | 51 | 0.7 | 0.4 | 0.08 | 0.04 | 0.51 | 0.27 |
| yard@pad_concrete | 1.3 | 3.0 | 67 | 68 | 1.0 | 0.5 | 0.11 | 0.06 | 0.68 | 0.35 |
| yard@pad_gravel | 2.1 | 3.7 | 62 | 63 | 0.9 | 0.5 | 0.11 | 0.05 | 0.64 | 0.33 |
| yard@road_bed | 1.1 | 2.6 | 57 | 58 | 0.8 | 0.4 | 0.10 | 0.05 | 0.58 | 0.30 |

### extraction_kit

| texture | chroma | vibrant | L p50 | vibrant | L sd | vibrant | fine | vibrant | macro | vibrant |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| asphalt.png@M_X_Asphalt | 0.8 | 1.4 | 45 | 46 | 0.6 | 0.3 | 0.05 | 0.04 | 0.46 | 0.25 |
| asphalt.png@M_X_AsphaltDark | 0.8 | 1.5 | 40 | 41 | 0.5 | 0.3 | 0.05 | 0.03 | 0.41 | 0.22 |
| gravel_compacted.png@M_X_Gravel | 3.8 | 5.1 | 68 | 69 | 1.0 | 0.5 | 0.11 | 0.06 | 0.68 | 0.37 |
| kerb_concrete.png@M_X_Kerb | 1.7 | 2.9 | 64 | 65 | 0.8 | 0.5 | 0.14 | 0.07 | 0.55 | 0.31 |
| polytunnel_film.png@M_X_FFilm | 1.5 | 1.7 | 89 | 86 | 5.5 | 2.0 | 0.59 | 0.29 | 4.57 | 1.58 |
| road_markings.png@M_X_Marking | 1.2 | 1.4 | 87 | 84 | 8.0 | 4.8 | 3.65 | 2.55 | 0.83 | 0.49 |

### extraction_sites

| texture | chroma | vibrant | L p50 | vibrant | L sd | vibrant | fine | vibrant | macro | vibrant |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| asphalt_aged.png@M_X_PAsphalt | 1.4 | 1.9 | 54 | 55 | 2.6 | 1.6 | 1.32 | 0.70 | 0.79 | 0.42 |
| brick_red.png@M_X_PBrick | 8.5 | 11.8 | 45 | 47 | 6.3 | 4.4 | 1.78 | 1.47 | 1.64 | 0.88 |
| ceiling_tiles.png@M_X_PCeiling | 1.7 | 3.0 | 80 | 81 | 3.3 | 1.5 | 1.55 | 0.67 | 1.50 | 0.67 |
| concrete_smooth.png@M_X_PConcreteDark | 1.4 | 2.5 | 70 | 71 | 0.7 | 0.4 | 0.04 | 0.03 | 0.54 | 0.28 |
| concrete_yard.png@M_X_PYard | 1.3 | 3.0 | 67 | 67 | 5.2 | 3.4 | 1.76 | 1.36 | 2.66 | 1.42 |
| console_paint.png@M_X_PConsole | 2.7 | 3.7 | 65 | 66 | 8.5 | 6.1 | 3.95 | 3.41 | 2.07 | 1.11 |
| egg_plates.png@M_X_PEgg | 0.6 | 3.0 | 68 | 69 | 5.1 | 2.9 | 1.51 | 0.93 | 3.31 | 1.76 |
| ewaste_stack.png@M_X_PStack | 1.3 | 1.8 | 26 | 33 | 20.7 | 14.4 | 4.38 | 3.88 | 9.88 | 6.86 |
| fibercement_panel.png@M_X_PFence | 4.2 | 4.8 | 63 | 61 | 1.4 | 0.5 | 0.06 | 0.03 | 1.04 | 0.36 |
| fibercement_panel.png@M_X_PPanel | 0.7 | 3.5 | 88 | 86 | 1.9 | 0.7 | 0.08 | 0.04 | 1.47 | 0.50 |
| fibercement_panel.png@M_X_PPanelBlue | 3.0 | 1.0 | 72 | 69 | 1.6 | 0.5 | 0.06 | 0.03 | 1.19 | 0.41 |
| fibercement_panel.png@M_X_PRoof | 0.5 | 1.2 | 50 | 48 | 1.1 | 0.4 | 0.04 | 0.02 | 0.83 | 0.28 |
| foundation_slab.png@M_X_PSlab | 3.6 | 5.0 | 84 | 83 | 1.4 | 0.5 | 0.32 | 0.10 | 0.97 | 0.33 |
| gravel.png@M_X_PGravel | 3.3 | 4.6 | 70 | 71 | 1.4 | 0.8 | 0.16 | 0.08 | 0.99 | 0.53 |
| metal_corrugated_site.png@M_X_PRoofSheet | 1.7 | 2.7 | 69 | 67 | 0.7 | 0.2 | 0.05 | 0.03 | 0.37 | 0.13 |
| metal_corrugated_site.png@M_X_PSheet | 2.5 | 3.7 | 86 | 84 | 0.8 | 0.3 | 0.06 | 0.04 | 0.46 | 0.16 |
| metal_corrugated_site.png@M_X_SSheet | 2.9 | 4.0 | 85 | 83 | 0.8 | 0.3 | 0.06 | 0.04 | 0.46 | 0.15 |
| metal_painted_yellow.png@M_X_PYellow | 12.3 | 13.0 | 71 | 72 | 0.7 | 0.4 | 0.03 | 0.03 | 0.58 | 0.31 |
| metal_scaffold_tube.png@M_X_PGalv | 1.1 | 1.6 | 48 | 49 | 0.5 | 0.3 | 0.03 | 0.03 | 0.37 | 0.20 |
| mimic_panel.png@M_X_PMimic | 3.5 | 4.7 | 72 | 72 | 9.3 | 7.8 | 3.99 | 3.87 | 2.94 | 1.56 |
| paving_slabs.png@M_X_Paving | 2.2 | 3.2 | 69 | 70 | 1.1 | 0.6 | 0.26 | 0.12 | 0.79 | 0.43 |
| plant_concrete.png@M_X_PConcrete | 1.0 | 3.0 | 88 | 86 | 0.9 | 0.3 | 0.05 | 0.03 | 0.70 | 0.24 |
| plant_concrete_stain.png@M_X_PConcreteStain | 4.6 | 6.4 | 87 | 85 | 1.2 | 0.5 | 0.41 | 0.12 | 0.57 | 0.20 |
| plant_decals.png@M_X_PDecal | 3.0 | 3.5 | 30 | 32 | 8.7 | 8.2 | 2.25 | 1.76 | 7.14 | 7.06 |
| plant_signs.png@M_X_PSign | 7.2 | 8.6 | 71 | 71 | 18.6 | 16.6 | 2.57 | 2.46 | 12.66 | 11.77 |
| plant_weeds.png@M_X_PWeeds | 8.3 | 11.1 | 45 | 46 | 9.8 | 9.1 | 2.17 | 1.55 | 9.46 | 9.67 |
| plaster_interior_stained.png@M_X_PPlaster | 1.1 | 3.0 | 89 | 86 | 1.2 | 0.4 | 0.34 | 0.16 | 0.89 | 0.31 |
| recycle_signs.png@M_X_PSignR | 6.3 | 7.8 | 54 | 57 | 20.5 | 17.1 | 3.82 | 3.50 | 9.31 | 8.07 |
| steel_grating.png@M_X_PGrating | 0.3 | 0.4 | 13 | 18 | 13.8 | 10.3 | 7.50 | 6.83 | 0.51 | 0.28 |
| steel_painted.png@M_X_PSteel | 2.2 | 3.0 | 39 | 40 | 3.3 | 1.9 | 1.27 | 0.79 | 2.08 | 1.14 |
| storage_curtain.png@M_X_SCurtain | 6.3 | 8.3 | 48 | 49 | 6.4 | 3.8 | 1.00 | 0.64 | 4.46 | 2.41 |
| storage_mesh.png@M_X_SMesh | 0.4 | 1.2 | 65 | 66 | 2.3 | 1.2 | 0.14 | 0.09 | 1.47 | 0.78 |
| storage_render.png@M_X_SRender | 3.9 | 5.5 | 70 | 71 | 2.9 | 1.5 | 1.18 | 0.50 | 2.12 | 1.13 |
| storage_render_teal.png@M_X_SRenderTeal | 5.8 | 8.1 | 46 | 48 | 2.5 | 1.6 | 1.06 | 0.72 | 1.24 | 0.67 |
| storage_teal_metal.png@M_X_STeal | 6.6 | 8.3 | 46 | 48 | 1.9 | 1.2 | 0.69 | 0.53 | 1.07 | 0.58 |
| tile_floor_grimy.png@M_X_PTile | 1.1 | 2.7 | 64 | 64 | 5.9 | 4.0 | 1.40 | 1.23 | 2.22 | 0.99 |
| water_scum.png@M_X_PAlgae | 2.8 | 3.9 | 21 | 24 | 4.7 | 2.7 | 0.28 | 0.19 | 3.50 | 1.93 |
| weld_mesh.png@M_X_PMesh | 0.6 | 1.2 | 62 | 63 | 4.0 | 2.2 | 0.33 | 0.20 | 2.31 | 1.23 |
| wood_boards_stained.png@M_X_PBoard | 1.8 | 3.0 | 41 | 43 | 0.8 | 0.4 | 0.17 | 0.09 | 0.43 | 0.23 |
| worn_dirt.png@M_X_Dirt | 4.5 | 6.0 | 41 | 42 | 0.6 | 0.3 | 0.04 | 0.04 | 0.46 | 0.24 |
| worn_dirt.png@M_X_PMud | 3.8 | 5.0 | 32 | 33 | 0.4 | 0.2 | 0.03 | 0.03 | 0.36 | 0.19 |

