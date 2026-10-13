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
| wervik.vibrant | 36 | 0.29 | 5.2 | 6.5 | 57 | 62 | 69 | 3.2 | 4 | 1 | 0.77 | 1.37 | 0.86 | 0.24 |
| wervik_ground | 18 | 0.16 | 2.4 | 3.3 | 45 | 58 | 62 | 3.9 | 14 | 2 | 1.21 | 1.61 | 1.48 | 0.19 |
| wervik_ground.vibrant | 18 | 0.25 | 3.7 | 4.1 | 53 | 69 | 72 | 1.8 | 3 | 1 | 0.58 | 0.95 | 0.93 | 0.12 |
| showhome_full | 71 | 0.09 | 0.9 | 1.8 | 36 | 53 | 66 | 9.8 | 37 | 2 | 1.61 | 3.89 | 4.38 | 0.26 |
| showhome_full.vibrant | 71 | 0.24 | 3.5 | 5.5 | 44 | 55 | 64 | 6.3 | 9 | 1 | 1.50 | 3.11 | 2.08 | 0.19 |
| extraction_terrain | 23 | 0.37 | 6.5 | 8.1 | 56 | 62 | 67 | 4.4 | 4 | 2 | 1.37 | 1.87 | 2.28 | 0.24 |
| extraction_terrain.vibrant | 23 | 0.67 | 9.6 | 14.5 | 61 | 66 | 73 | 5.9 | 5 | 1 | 1.17 | 2.21 | 3.17 | 0.31 |
| extraction_kit | 6 | 0.06 | 1.3 | 1.5 | 63 | 66 | 67 | 0.9 | 2 | 1 | 0.13 | 0.20 | 0.62 | 0.04 |
| extraction_kit.vibrant | 6 | 0.16 | 1.9 | 2.3 | 66 | 67 | 68 | 0.5 | 1 | 1 | 0.06 | 0.13 | 0.32 | 0.04 |
| extraction_sites | 41 | 0.18 | 2.7 | 3.0 | 54 | 65 | 70 | 2.3 | 4 | 1 | 0.34 | 0.58 | 1.19 | 0.08 |
| extraction_sites.vibrant | 41 | 0.25 | 4.2 | 4.6 | 60 | 66 | 69 | 1.2 | 1 | 1 | 0.19 | 0.33 | 0.52 | 0.07 |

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
| full map | the concept palette, not grey | each structural grey its own hue (sand, terracotta, sage, teal), plus VIBRANT factors for factor-coloured materials (look.ron `material_colours`); see SHOWHOME_FULL.md |

Gains as finally set: Wervik x1.6 (greys at least 3.4), its ground x1.6, the full map's worksite x1.6 with the palette
floors (3.5-8.5), the extraction kit x1.6 (greys at least 3.8). The first pass (x1.3-1.45) matched the reference's
numbers but read timid on screen; the renders (sheet_*.jpg) are the judge.

## Per texture (original, then vibrant)

### wervik

| texture | chroma | vibrant | L p50 | vibrant | L sd | vibrant | fine | vibrant | macro | vibrant |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| wv_asphalt_worn.png@M_WV_wv_asphalt_worn | 1.1 | 2.0 | 51 | 53 | 3.1 | 1.7 | 1.28 | 0.59 | 0.92 | 0.37 |
| wv_awning_canvas.png@M_WV_Canvas | 3.8 | 6.1 | 56 | 60 | 21.6 | 16.6 | 2.31 | 1.89 | 16.44 | 12.90 |
| wv_bluestone.png@M_WV_Bluestone | 1.7 | 2.8 | 48 | 51 | 2.7 | 1.2 | 0.54 | 0.30 | 1.83 | 0.72 |
| wv_brick_painted_bone.png@M_WV_wv_brick_painted_bone | 2.8 | 3.4 | 80 | 84 | 8.9 | 3.7 | 1.60 | 0.75 | 4.32 | 1.55 |
| wv_brick_painted_bone_peeling.png@M_WV_wv_brick_painted_bone_peeling | 3.4 | 3.4 | 74 | 85 | 11.8 | 4.9 | 1.82 | 0.85 | 6.95 | 2.51 |
| wv_brick_painted_sage.png@M_WV_wv_brick_painted_sage | 5.2 | 7.5 | 72 | 75 | 6.5 | 3.2 | 1.09 | 0.62 | 3.54 | 1.45 |
| wv_brick_painted_white.png@M_WV_wv_brick_painted_white | 2.3 | 1.7 | 92 | 92 | 12.1 | 5.4 | 1.92 | 1.03 | 7.54 | 2.48 |
| wv_brick_red_damp.png@M_WV_wv_brick_red_damp | 5.9 | 9.4 | 42 | 45 | 10.7 | 6.2 | 1.44 | 1.20 | 4.82 | 1.90 |
| wv_brick_red_flemish.png@M_WV_wv_brick_red_flemish | 6.6 | 10.4 | 43 | 47 | 11.5 | 7.1 | 1.58 | 1.40 | 2.15 | 0.87 |
| wv_brick_red_soot.png@M_WV_wv_brick_red_soot | 5.7 | 9.0 | 38 | 41 | 8.5 | 5.0 | 1.06 | 0.86 | 2.88 | 1.16 |
| wv_brick_red_stretcher.png@M_WV_wv_brick_red_stretcher | 7.4 | 11.7 | 45 | 49 | 9.5 | 5.8 | 1.30 | 1.12 | 2.03 | 0.82 |
| wv_brick_yellow_damp.png@M_WV_wv_brick_yellow_damp | 5.8 | 9.3 | 65 | 68 | 7.5 | 3.3 | 0.73 | 0.48 | 5.79 | 2.23 |
| wv_brick_yellow_flemish.png@M_WV_wv_brick_yellow_flemish | 6.1 | 9.8 | 71 | 73 | 6.0 | 3.2 | 0.76 | 0.52 | 2.22 | 0.87 |
| wv_brick_yellow_stained.png@M_WV_wv_brick_yellow_stained | 5.8 | 9.2 | 67 | 69 | 5.6 | 2.9 | 0.71 | 0.48 | 2.34 | 0.92 |
| wv_brick_yellow_stretcher.png@M_WV_wv_brick_yellow_stretcher | 6.5 | 10.3 | 72 | 73 | 4.7 | 2.4 | 0.56 | 0.34 | 2.08 | 0.81 |
| wv_concrete_cast.png@M_WV_Concrete | 0.9 | 3.4 | 70 | 72 | 0.6 | 0.3 | 0.18 | 0.08 | 0.36 | 0.14 |
| wv_concrete_tiles.png@M_WV_TileFloor | 1.2 | 3.4 | 71 | 72 | 6.8 | 5.0 | 2.84 | 2.57 | 1.53 | 0.57 |
| wv_iron_painted.png@M_WV_Iron | 2.1 | 3.4 | 30 | 33 | 2.4 | 1.4 | 0.57 | 0.42 | 0.86 | 0.36 |
| wv_kerb_granite.png@M_WV_wv_kerb_granite | 0.5 | 1.5 | 67 | 69 | 6.6 | 3.3 | 2.48 | 1.34 | 1.86 | 0.67 |
| wv_render_smooth.png@M_WV_Reveal | 3.2 | 4.7 | 78 | 77 | 0.8 | 0.2 | 0.15 | 0.05 | 0.63 | 0.16 |
| wv_render_smooth.png@M_WV_wv_render_smooth | 2.8 | 4.5 | 85 | 84 | 0.9 | 0.2 | 0.16 | 0.05 | 0.68 | 0.17 |
| wv_render_spalled.png@M_WV_wv_render_spalled | 3.7 | 3.1 | 74 | 90 | 9.0 | 1.3 | 1.43 | 0.45 | 6.14 | 0.67 |
| wv_road_markings.png@M_WV_wv_road_markings | 2.1 | 2.4 | 91 | 87 | 3.7 | 1.5 | 0.39 | 0.19 | 1.64 | 0.67 |
| wv_roof_pantile.png@M_WV_wv_roof_pantile | 10.6 | 14.0 | 54 | 56 | 5.3 | 2.9 | 1.18 | 0.91 | 2.94 | 1.16 |
| wv_roof_pantile_moss.png@M_WV_wv_roof_pantile_moss | 9.6 | 13.9 | 51 | 53 | 6.3 | 3.7 | 1.83 | 1.34 | 3.03 | 1.20 |
| wv_roof_slate.png@M_WV_wv_roof_slate | 1.7 | 3.0 | 37 | 40 | 4.0 | 2.4 | 1.47 | 1.13 | 2.11 | 0.85 |
| wv_roof_slate_moss.png@M_WV_wv_roof_slate_moss | 2.1 | 3.1 | 37 | 40 | 7.0 | 4.4 | 1.94 | 1.61 | 2.91 | 1.17 |
| wv_shutter_rusted.png@M_WV_Shutter | 2.8 | 4.4 | 57 | 58 | 6.0 | 3.5 | 0.83 | 0.57 | 1.65 | 0.66 |
| wv_stone_plinth.png@M_WV_Plinth | 2.2 | 6.5 | 64 | 76 | 3.1 | 2.6 | 0.32 | 0.33 | 2.53 | 1.84 |
| wv_wood_boarding.png@M_WV_Boards | 2.5 | 4.0 | 56 | 58 | 9.8 | 6.0 | 1.79 | 1.62 | 3.91 | 1.54 |
| wv_wood_paint_cream.png@M_WV_Frame | 3.5 | 5.7 | 85 | 84 | 5.1 | 2.8 | 1.54 | 1.13 | 1.92 | 0.69 |
| wv_wood_paint_green.png@M_WV_BenchWood | 4.4 | 7.0 | 39 | 42 | 3.2 | 2.0 | 0.97 | 0.77 | 1.21 | 0.48 |
| wv_wood_paint_green_faded.png@M_WV_Shop | 4.8 | 7.5 | 50 | 54 | 5.5 | 3.3 | 1.50 | 1.21 | 2.85 | 1.12 |
| wv_wood_paint_oxblood.png@M_WV_DoorRed | 9.0 | 14.0 | 38 | 41 | 3.2 | 2.0 | 0.97 | 0.77 | 1.33 | 0.53 |
| wv_wood_paint_oxblood_faded.png@M_WV_wv_wood_paint_oxblood_faded | 9.7 | 14.0 | 48 | 51 | 5.5 | 3.4 | 1.57 | 1.29 | 2.43 | 0.96 |
| wv_zinc_seam.png@M_WV_Zinc | 1.3 | 2.4 | 62 | 64 | 2.4 | 1.1 | 0.31 | 0.17 | 1.65 | 0.64 |

### wervik_ground

| texture | chroma | vibrant | L p50 | vibrant | L sd | vibrant | fine | vibrant | macro | vibrant |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| construction_sand | 5.1 | 5.1 | 75 | 75 | 0.9 | 0.9 | 0.05 | 0.05 | 0.67 | 0.67 |
| grass_verge_weeds | 10.8 | 10.8 | 61 | 61 | 1.3 | 1.3 | 0.07 | 0.07 | 1.16 | 1.16 |
| gravel | 3.3 | 3.3 | 70 | 70 | 1.4 | 1.4 | 0.16 | 0.16 | 0.99 | 0.99 |
| worksite_mud_tracks | 5.1 | 5.1 | 75 | 75 | 1.8 | 1.8 | 0.04 | 0.04 | 1.59 | 1.59 |
| worn_dirt | 4.1 | 4.1 | 43 | 43 | 0.6 | 0.6 | 0.04 | 0.04 | 0.48 | 0.48 |
| wv_asphalt_patched | 1.1 | 2.0 | 49 | 51 | 3.1 | 1.6 | 1.19 | 0.54 | 1.43 | 0.61 |
| wv_asphalt_repaired | 1.1 | 2.0 | 50 | 52 | 3.3 | 1.7 | 1.26 | 0.59 | 1.00 | 0.42 |
| wv_asphalt_worn | 1.1 | 2.0 | 51 | 53 | 3.1 | 1.6 | 1.28 | 0.58 | 0.92 | 0.39 |
| wv_concrete_tiles | 1.2 | 2.8 | 71 | 72 | 6.8 | 4.8 | 2.84 | 2.43 | 1.53 | 0.62 |
| wv_gutter_channel | 1.7 | 2.8 | 68 | 69 | 5.8 | 3.2 | 1.27 | 1.10 | 3.21 | 1.32 |
| wv_kerb_granite | 0.5 | 1.5 | 67 | 68 | 6.6 | 3.2 | 2.48 | 1.29 | 1.86 | 0.73 |
| wv_market_slabs | 2.6 | 3.0 | 68 | 68 | 10.2 | 5.5 | 2.22 | 1.86 | 7.31 | 3.27 |
| wv_market_slabs_plain | 2.5 | 3.0 | 67 | 69 | 7.1 | 4.5 | 2.39 | 2.02 | 3.89 | 1.73 |
| wv_pavers_herringbone | 8.7 | 13.7 | 49 | 51 | 3.8 | 1.8 | 0.73 | 0.40 | 1.87 | 0.78 |
| wv_pavers_stretcher | 8.8 | 13.9 | 50 | 52 | 4.0 | 1.9 | 0.81 | 0.46 | 2.06 | 0.86 |
| wv_setts_fan | 1.8 | 5.6 | 54 | 73 | 7.1 | 14.2 | 1.24 | 2.71 | 1.47 | 1.90 |
| wv_setts_rows | 1.7 | 5.6 | 53 | 72 | 6.6 | 13.2 | 1.10 | 2.34 | 1.47 | 2.08 |
| wv_setts_rows_weedy | 2.4 | 6.2 | 52 | 71 | 5.5 | 11.4 | 1.27 | 2.18 | 1.49 | 2.06 |

### showhome_full

| texture | chroma | vibrant | L p50 | vibrant | L sd | vibrant | fine | vibrant | macro | vibrant |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| 02043c23fff08db60395a954.jpg@M_VEH_city_car_open_b | 0.5 | 0.6 | 6 | 7 | 19.7 | 18.5 | 5.89 | 5.70 | 6.65 | 6.30 |
| 0372ac5afdcd60120a433348.png@M_EXT_ParkingGrate | 1.2 | 1.2 | 41 | 39 | 13.2 | 9.1 | 3.07 | 3.04 | 1.85 | 0.93 |
| 0956f904346e7319a5638e56.png@M_EXT_GarageWall | 0.6 | 5.0 | 70 | 72 | 5.0 | 2.4 | 0.68 | 0.38 | 2.36 | 0.89 |
| 11a92993c24fb2a04d4c0fa8.jpg@M_VEH_burnt_car | 0.6 | 0.8 | 9 | 9 | 15.4 | 14.5 | 3.68 | 3.59 | 6.86 | 6.30 |
| 129bae273a2b1cce9e54b8d8.png@M_EXT_BrickStack | 6.1 | 9.7 | 52 | 54 | 9.7 | 5.9 | 1.63 | 1.50 | 5.75 | 2.78 |
| 132b4224cddc4b45428d28a8.png@M_EXT_FacadeBand | 0.5 | 7.1 | 69 | 70 | 4.2 | 1.8 | 0.41 | 0.23 | 3.26 | 1.24 |
| 132b4224cddc4b45428d28a8.png@M_EXT_GarageColumn | 0.6 | 7.5 | 71 | 73 | 4.4 | 1.8 | 0.42 | 0.23 | 3.38 | 1.29 |
| 132b4224cddc4b45428d28a8.png@M_EXT_GarageCore | 0.5 | 7.2 | 69 | 71 | 4.3 | 1.8 | 0.41 | 0.23 | 3.28 | 1.25 |
| 132b4224cddc4b45428d28a8.png@M_EXT_RampPortal | 0.5 | 7.3 | 70 | 72 | 4.3 | 1.8 | 0.42 | 0.23 | 3.32 | 1.26 |
| 19d1768750430e684bf66a0c.jpg@M_VEH_suv_car_red | 1.0 | 1.4 | 0 | 0 | 20.8 | 19.5 | 3.96 | 4.10 | 11.58 | 10.62 |
| 1a4f955cab826dec791a6a7c.jpg@M_VEH_estate_car_open | 0.4 | 0.5 | 6 | 7 | 17.2 | 16.6 | 5.25 | 5.17 | 5.93 | 5.68 |
| 1d160a78583a2e73f8ca178a.jpg@M_VEH_suv_car_clay | 1.0 | 1.4 | 0 | 0 | 21.7 | 20.3 | 4.04 | 4.20 | 12.27 | 11.21 |
| 25d46f68dabf63b4988b50b3.jpg@M_VEH_mixer_truck | 1.5 | 1.8 | 7 | 8 | 18.9 | 18.1 | 5.18 | 5.10 | 7.55 | 6.91 |
| 28557adeaff198ff0661a757.jpg@M_VEH_bulldozer | 0.8 | 0.9 | 0 | 0 | 17.5 | 17.0 | 5.26 | 5.38 | 6.26 | 5.98 |
| 29be0aca65254755bb19576d.jpg@M_BAG_duffel_bag | 2.4 | 3.2 | 30 | 33 | 18.4 | 16.7 | 3.03 | 2.91 | 11.79 | 10.27 |
| 31b16397fca3b2503ad9bf07.jpg@M_VEH_sedan_car_sage | 1.0 | 1.3 | 6 | 7 | 21.3 | 20.1 | 5.04 | 4.92 | 11.11 | 10.04 |
| 35cda3d7cc8b5e86fb348d78.png@M_EXT_RampRibbed | 0.4 | 6.5 | 64 | 65 | 5.8 | 3.4 | 0.69 | 0.37 | 1.41 | 0.67 |
| 373ba58be0152f39546c800f.png@M_EXT_GarageFloor | 0.4 | 3.5 | 67 | 68 | 1.8 | 0.7 | 0.27 | 0.12 | 1.20 | 0.45 |
| 373ba58be0152f39546c800f.png@M_EXT_GarageFloorDark | 0.4 | 3.3 | 64 | 65 | 1.7 | 0.7 | 0.26 | 0.11 | 1.14 | 0.44 |
| 377524101e9a74402bd95883.jpg@M_VEH_sedan_car_graphite | 0.6 | 0.6 | 6 | 7 | 18.5 | 17.6 | 4.82 | 4.66 | 8.60 | 8.08 |
| 42ddf43836229891a587e907.png@M_EXT_Ground_paver_polygon | 0.6 | 5.5 | 74 | 75 | 8.9 | 6.7 | 3.70 | 3.28 | 2.76 | 1.30 |
| 44e7e491b48f4172204aa731.png@M_EXT_GroundDecals | 2.5 | 3.9 | 56 | 58 | 18.9 | 18.3 | 0.75 | 0.49 | 18.74 | 18.15 |
| 4d0ce9aea2de963fab42ecbe.png@M_EXT_PourCracked | 0.7 | 5.0 | 67 | 68 | 3.6 | 1.4 | 0.30 | 0.15 | 2.86 | 1.09 |
| 5a6eadb3604b55ac687f5e25.png@M_EXT_GarageLane | 0.2 | 6.0 | 62 | 64 | 2.1 | 1.0 | 0.13 | 0.08 | 1.42 | 0.67 |
| 5da8e9f1b11387819b15c9bc.png@M_EXT_Ground_paver_diamond | 0.5 | 5.0 | 64 | 66 | 11.4 | 7.7 | 2.87 | 2.61 | 3.09 | 1.45 |
| 5f8cdaeb5011c2b040dc82d2.jpg@M_VEH_pickup_truck_sage | 0.5 | 0.7 | 8 | 8 | 21.4 | 19.9 | 4.49 | 4.50 | 11.73 | 10.45 |
| 65e8bd7f69b420a07a170ae9.png@M_EXT_PlanterSoil | 2.4 | 3.8 | 36 | 39 | 3.9 | 2.3 | 0.52 | 0.36 | 0.90 | 0.43 |
| 73401a5937e19635ece39f5c.jpg@M_VEH_sedan_car_slate | 1.0 | 1.3 | 7 | 7 | 21.1 | 19.9 | 5.01 | 4.90 | 10.94 | 9.91 |
| 750d783fc4e5433f34b501d0.jpg@M_VEH_city_car | 0.5 | 0.6 | 14 | 18 | 17.7 | 16.5 | 3.99 | 3.93 | 8.46 | 7.80 |
| 78a7d37dd73ceac2bb832085.jpg@M_VEH_pickup_truck_cream | 0.4 | 0.6 | 8 | 8 | 25.7 | 23.3 | 4.91 | 4.98 | 14.30 | 12.46 |
| 8022a3e57f585eef1eda2ce0.png@M_EXT_CorridorFloor | 0.8 | 4.5 | 63 | 65 | 5.6 | 2.4 | 0.42 | 0.28 | 3.80 | 1.45 |
| 8022a3e57f585eef1eda2ce0.png@M_EXT_ParkingWheelStop | 1.6 | 5.2 | 63 | 65 | 5.6 | 2.4 | 0.42 | 0.28 | 3.79 | 1.45 |
| 8022a3e57f585eef1eda2ce0.png@M_EXT_RampWheelGuard | 1.1 | 4.8 | 63 | 65 | 5.6 | 2.4 | 0.42 | 0.28 | 3.80 | 1.45 |
| 8022a3e57f585eef1eda2ce0.png@M_EXT_RockStone | 1.6 | 4.9 | 62 | 64 | 5.5 | 2.3 | 0.41 | 0.27 | 3.75 | 1.43 |
| 90de3fa128b84b74982b5f8d.png@M_EXT_Ground_paver_basket | 0.5 | 5.0 | 57 | 59 | 10.3 | 6.3 | 1.61 | 1.51 | 4.79 | 2.28 |
| 9506e3d1b1dfc3ab02eb9eaf.png@M_V3_ShedShiplap | 1.7 | 3.8 | 60 | 62 | 4.7 | 2.8 | 1.02 | 0.76 | 2.09 | 1.00 |
| 984d5551dca130d7f26fb00c.jpg@M_VEH_pickup_truck_slate | 0.5 | 0.7 | 8 | 8 | 21.3 | 19.8 | 4.48 | 4.49 | 11.67 | 10.41 |
| 98f1fdea92b89d9393bedfb9.jpg@M_VEH_suv_car_cream | 0.4 | 0.6 | 0 | 0 | 26.1 | 24.0 | 4.39 | 4.66 | 15.96 | 14.15 |
| 9e0288c201e5e8daf97b46cf.png@M_EXT_WallStreaks | 0.5 | 0.8 | 39 | 40 | 15.3 | 11.4 | 1.07 | 0.88 | 5.21 | 4.03 |
| 9fc149b26f7d0cf87ab4c740.jpg@M_VEH_telehandler | 1.1 | 1.3 | 6 | 7 | 16.2 | 15.8 | 4.61 | 4.55 | 6.12 | 5.74 |
| a1eefc1da8e78e8ff3500beb.jpg@M_VEH_suv_car | 0.5 | 0.7 | 0 | 0 | 21.2 | 19.9 | 4.08 | 4.19 | 11.84 | 10.84 |
| a77a840af02a063c4445e299.png@M_EXT_Ground_paver_diamond_worn | 1.1 | 5.0 | 63 | 64 | 10.4 | 6.5 | 2.19 | 1.91 | 3.74 | 1.77 |
| a98cc422255ad0a0e77e9331.jpg@M_VEH_moving_truck | 0.8 | 1.1 | 16 | 24 | 32.1 | 29.1 | 4.56 | 4.87 | 25.02 | 21.53 |
| ac32aeda7f1294bb61d0f694.png@M_EXT_EarthRubble | 1.9 | 3.5 | 59 | 60 | 9.8 | 5.1 | 0.88 | 0.50 | 5.55 | 2.66 |
| af5d547db0019c45426fbc04.png@M_EXT_GarageColumnBand | 7.2 | 7.9 | 68 | 66 | 22.8 | 18.0 | 2.79 | 2.45 | 14.43 | 11.64 |
| bc1dc4ced1f90621af1c0efd.png@M_EXT_EarthGravel | 2.6 | 4.3 | 61 | 63 | 5.8 | 3.3 | 0.75 | 0.58 | 2.66 | 1.26 |
| beadaa994f491c0b0dcde21c.jpg@M_VEH_city_car_open | 1.0 | 1.3 | 6 | 7 | 15.5 | 15.0 | 4.54 | 4.43 | 5.33 | 5.07 |
| c0dfd1861e3388170797d237.jpg@M_VEH_suv_car_slate | 0.5 | 0.8 | 0 | 0 | 20.9 | 19.6 | 3.98 | 4.10 | 11.64 | 10.66 |
| c19273e0de0e26e297566749.png@M_EXT_Ground_paver_polygon_worn | 1.0 | 5.5 | 72 | 73 | 9.0 | 6.1 | 2.92 | 2.57 | 4.38 | 2.08 |
| c7c7e45b6507eceeaa6fec3f.jpg@M_BAG_backpack | 2.5 | 3.4 | 35 | 37 | 19.9 | 18.1 | 3.04 | 2.94 | 12.68 | 11.34 |
| c801a201c3cccaa6b46274b6.jpg@M_VEH_site_dumper | 1.9 | 2.5 | 21 | 26 | 20.3 | 19.1 | 4.16 | 4.14 | 10.09 | 9.10 |
| c94682bccac0a3435e618db1.png@M_EXT_GarageSoffit | 0.5 | 3.5 | 52 | 54 | 2.0 | 1.0 | 0.28 | 0.14 | 1.23 | 0.60 |
| cd611686a2ecf986cc8997f4.png@M_EXT_StoneCladding | 1.6 | 3.8 | 59 | 60 | 6.5 | 3.9 | 1.08 | 0.84 | 1.97 | 0.94 |
| d1cc9287f5c8e0d5c449d6ce.png@M_EXT_SiteTarpBlue | 13.3 | 8.9 | 50 | 52 | 3.9 | 1.9 | 0.23 | 0.13 | 2.63 | 1.27 |
| d905e1b5e8823cca351a33dd.png@M_EXT_FacadeRender | 0.9 | 5.5 | 74 | 76 | 2.5 | 1.0 | 0.13 | 0.08 | 2.13 | 0.81 |
| d905e1b5e8823cca351a33dd.png@M_EXT_FootingPour | 1.1 | 5.5 | 72 | 74 | 2.4 | 0.9 | 0.13 | 0.08 | 2.07 | 0.79 |
| d905e1b5e8823cca351a33dd.png@M_EXT_PourFreshWarm | 1.9 | 6.2 | 74 | 76 | 2.5 | 1.0 | 0.13 | 0.08 | 2.12 | 0.81 |
| d905e1b5e8823cca351a33dd.png@M_EXT_WindowSill | 1.1 | 5.5 | 72 | 73 | 2.4 | 0.9 | 0.12 | 0.08 | 2.06 | 0.78 |
| dc8a85b129141013d3fe9323.png@M_EXT_GarageLineWhite | 0.8 | 1.2 | 90 | 87 | 4.0 | 1.9 | 1.26 | 0.69 | 1.42 | 0.50 |
| dc8a85b129141013d3fe9323.png@M_EXT_GarageLineYellow | 12.2 | 12.0 | 83 | 80 | 3.7 | 1.8 | 1.16 | 0.63 | 1.31 | 0.46 |
| dc8a85b129141013d3fe9323.png@M_EXT_RoadYellow | 11.7 | 11.5 | 83 | 80 | 3.7 | 1.8 | 1.16 | 0.63 | 1.31 | 0.46 |
| dee912b97e21282b7f09a3c8.png@M_EXT_ContainerSteel32 | 7.7 | 4.4 | 60 | 57 | 5.6 | 3.5 | 0.55 | 0.42 | 3.27 | 1.77 |
| dee912b97e21282b7f09a3c8.png@M_EXT_ContainerSteel62 | 5.9 | 10.2 | 65 | 66 | 6.6 | 3.3 | 0.65 | 0.45 | 3.83 | 1.62 |
| dee912b97e21282b7f09a3c8.png@M_EXT_TrenchSheet | 0.6 | 6.3 | 60 | 60 | 5.9 | 3.2 | 0.59 | 0.42 | 3.47 | 1.58 |
| e2a53cffc3c04f43ec6637b8.jpg@M_VEH_panel_van_sage | 0.5 | 0.7 | 0 | 0 | 20.0 | 18.6 | 4.45 | 4.49 | 11.77 | 10.52 |
| e8c031c89e0091fa974d58a3.jpg@M_VEH_panel_van_clay | 0.9 | 1.2 | 0 | 0 | 20.1 | 18.7 | 4.46 | 4.49 | 11.89 | 10.60 |
| f092e451c8fe2b185c991d20.jpg@M_VEH_suv_car_open | 0.5 | 0.7 | 3 | 4 | 18.5 | 17.4 | 4.14 | 4.16 | 8.61 | 7.88 |
| f0abc7016979eed209c6a3f8.png@M_V3_RoofLichen | 0.9 | 2.6 | 43 | 46 | 1.4 | 0.8 | 0.37 | 0.19 | 0.67 | 0.32 |
| f27dd70b71f877cfa0e89563.png@M_EXT_FacadeBrick | 7.1 | 11.3 | 53 | 55 | 8.1 | 4.4 | 0.95 | 0.77 | 4.96 | 2.41 |
| f49f7d3679fcb6abf7fd263b.jpg@M_VEH_car_boot_open | 1.3 | 1.7 | 8 | 9 | 18.6 | 17.9 | 4.67 | 4.64 | 8.69 | 8.14 |
| f8d25f1dc8ac0805d72ef6bd.jpg@M_VEH_excavator | 1.8 | 2.1 | 7 | 8 | 17.1 | 16.2 | 4.85 | 4.68 | 6.44 | 6.09 |

### extraction_terrain

| texture | chroma | vibrant | L p50 | vibrant | L sd | vibrant | fine | vibrant | macro | vibrant |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| dirt@dirt | 4.2 | 6.8 | 62 | 64 | 0.9 | 0.5 | 0.08 | 0.04 | 0.77 | 0.41 |
| dirt@nursery | 4.8 | 7.1 | 58 | 60 | 0.9 | 0.5 | 0.07 | 0.04 | 0.72 | 0.39 |
| dirt@riverbed | 3.9 | 6.0 | 53 | 55 | 0.8 | 0.4 | 0.07 | 0.04 | 0.66 | 0.35 |
| dirt@site | 5.2 | 7.7 | 64 | 66 | 1.0 | 0.5 | 0.08 | 0.05 | 0.79 | 0.42 |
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
| wheat_rows@wheat | 11.8 | 13.2 | 74 | 74 | 8.2 | 6.4 | 2.37 | 1.91 | 2.91 | 1.63 |
| yard@deck | 0.7 | 2.6 | 50 | 51 | 0.7 | 0.4 | 0.08 | 0.04 | 0.51 | 0.27 |
| yard@pad_concrete | 1.3 | 3.8 | 67 | 68 | 1.0 | 0.5 | 0.11 | 0.06 | 0.68 | 0.35 |
| yard@pad_gravel | 2.1 | 4.4 | 62 | 64 | 0.9 | 0.5 | 0.11 | 0.06 | 0.64 | 0.33 |
| yard@road_bed | 1.1 | 3.2 | 57 | 58 | 0.8 | 0.4 | 0.10 | 0.05 | 0.58 | 0.30 |

### extraction_kit

| texture | chroma | vibrant | L p50 | vibrant | L sd | vibrant | fine | vibrant | macro | vibrant |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| asphalt.png@M_X_Asphalt | 0.8 | 1.9 | 45 | 47 | 0.6 | 0.3 | 0.05 | 0.04 | 0.46 | 0.25 |
| asphalt.png@M_X_AsphaltDark | 0.8 | 2.0 | 40 | 41 | 0.5 | 0.3 | 0.05 | 0.03 | 0.41 | 0.22 |
| gravel_compacted.png@M_X_Gravel | 3.8 | 5.7 | 68 | 69 | 1.0 | 0.5 | 0.11 | 0.06 | 0.68 | 0.36 |
| kerb_concrete.png@M_X_Kerb | 1.7 | 3.7 | 64 | 65 | 0.8 | 0.4 | 0.14 | 0.07 | 0.55 | 0.29 |
| polytunnel_film.png@M_X_FFilm | 1.5 | 1.7 | 89 | 86 | 5.5 | 1.9 | 0.59 | 0.28 | 4.57 | 1.55 |
| road_markings.png@M_X_Marking | 1.2 | 1.4 | 87 | 84 | 8.0 | 4.7 | 3.65 | 2.49 | 0.83 | 0.48 |

### extraction_sites

| texture | chroma | vibrant | L p50 | vibrant | L sd | vibrant | fine | vibrant | macro | vibrant |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| asphalt_aged.png@M_X_PAsphalt | 1.4 | 2.1 | 54 | 56 | 2.6 | 1.5 | 1.32 | 0.69 | 0.79 | 0.42 |
| brick_red.png@M_X_PBrick | 8.5 | 13.5 | 45 | 47 | 6.3 | 4.4 | 1.78 | 1.46 | 1.64 | 0.88 |
| ceiling_tiles.png@M_X_PCeiling | 1.7 | 3.8 | 80 | 81 | 3.3 | 1.4 | 1.55 | 0.64 | 1.50 | 0.64 |
| concrete_smooth.png@M_X_PConcreteDark | 1.4 | 3.2 | 70 | 71 | 0.7 | 0.4 | 0.04 | 0.03 | 0.54 | 0.27 |
| concrete_yard.png@M_X_PYard | 1.3 | 5.0 | 67 | 68 | 5.2 | 3.4 | 1.76 | 1.34 | 2.66 | 1.40 |
| console_paint.png@M_X_PConsole | 2.7 | 4.2 | 65 | 66 | 8.5 | 6.0 | 3.95 | 3.38 | 2.07 | 1.10 |
| egg_plates.png@M_X_PEgg | 0.6 | 3.0 | 68 | 69 | 5.1 | 2.8 | 1.51 | 0.92 | 3.31 | 1.74 |
| ewaste_stack.png@M_X_PStack | 1.3 | 2.0 | 26 | 34 | 20.7 | 14.4 | 4.38 | 3.87 | 9.88 | 6.83 |
| fibercement_panel.png@M_X_PFence | 4.2 | 5.1 | 63 | 61 | 1.4 | 0.5 | 0.06 | 0.03 | 1.04 | 0.35 |
| fibercement_panel.png@M_X_PPanel | 0.7 | 4.3 | 88 | 86 | 1.9 | 0.7 | 0.08 | 0.05 | 1.47 | 0.49 |
| fibercement_panel.png@M_X_PPanelBlue | 3.0 | 1.1 | 72 | 69 | 1.6 | 0.5 | 0.06 | 0.04 | 1.19 | 0.40 |
| fibercement_panel.png@M_X_PRoof | 0.5 | 1.7 | 50 | 48 | 1.1 | 0.4 | 0.04 | 0.03 | 0.83 | 0.28 |
| foundation_slab.png@M_X_PSlab | 3.6 | 5.8 | 84 | 83 | 1.4 | 0.5 | 0.32 | 0.10 | 0.97 | 0.33 |
| gravel.png@M_X_PGravel | 3.3 | 5.3 | 70 | 71 | 1.4 | 0.7 | 0.16 | 0.08 | 0.99 | 0.52 |
| metal_corrugated_site.png@M_X_PRoofSheet | 1.7 | 3.1 | 69 | 67 | 0.7 | 0.2 | 0.05 | 0.03 | 0.37 | 0.12 |
| metal_corrugated_site.png@M_X_PSheet | 2.5 | 4.2 | 86 | 84 | 0.8 | 0.3 | 0.06 | 0.04 | 0.46 | 0.16 |
| metal_corrugated_site.png@M_X_SSheet | 2.9 | 4.6 | 85 | 83 | 0.8 | 0.3 | 0.06 | 0.04 | 0.46 | 0.15 |
| metal_painted_yellow.png@M_X_PYellow | 12.3 | 15.4 | 71 | 72 | 0.7 | 0.4 | 0.03 | 0.03 | 0.58 | 0.30 |
| metal_scaffold_tube.png@M_X_PGalv | 1.1 | 1.8 | 48 | 50 | 0.5 | 0.3 | 0.03 | 0.03 | 0.37 | 0.19 |
| mimic_panel.png@M_X_PMimic | 3.5 | 5.4 | 72 | 73 | 9.3 | 7.7 | 3.99 | 3.83 | 2.94 | 1.54 |
| paving_slabs.png@M_X_Paving | 2.2 | 4.0 | 69 | 71 | 1.1 | 0.6 | 0.26 | 0.12 | 0.79 | 0.41 |
| plant_concrete.png@M_X_PConcrete | 1.0 | 3.8 | 88 | 86 | 0.9 | 0.3 | 0.05 | 0.03 | 0.70 | 0.23 |
| plant_concrete_stain.png@M_X_PConcreteStain | 4.6 | 7.3 | 87 | 85 | 1.2 | 0.4 | 0.41 | 0.12 | 0.57 | 0.19 |
| plant_decals.png@M_X_PDecal | 3.0 | 3.5 | 30 | 33 | 8.7 | 8.2 | 2.25 | 1.75 | 7.14 | 7.09 |
| plant_signs.png@M_X_PSign | 7.2 | 8.6 | 71 | 72 | 18.6 | 16.4 | 2.57 | 2.43 | 12.66 | 11.62 |
| plant_weeds.png@M_X_PWeeds | 8.3 | 11.7 | 45 | 47 | 9.8 | 9.0 | 2.17 | 1.54 | 9.46 | 9.68 |
| plaster_interior_stained.png@M_X_PPlaster | 1.1 | 3.8 | 89 | 86 | 1.2 | 0.4 | 0.34 | 0.15 | 0.89 | 0.30 |
| recycle_signs.png@M_X_PSignR | 6.3 | 7.8 | 54 | 58 | 20.5 | 16.9 | 3.82 | 3.45 | 9.31 | 7.98 |
| steel_grating.png@M_X_PGrating | 0.3 | 0.4 | 13 | 19 | 13.8 | 10.4 | 7.50 | 6.89 | 0.51 | 0.28 |
| steel_painted.png@M_X_PSteel | 2.2 | 3.8 | 39 | 41 | 3.3 | 1.9 | 1.27 | 0.79 | 2.08 | 1.14 |
| storage_curtain.png@M_X_SCurtain | 6.3 | 8.6 | 48 | 50 | 6.4 | 3.8 | 1.00 | 0.64 | 4.46 | 2.39 |
| storage_mesh.png@M_X_SMesh | 0.4 | 1.2 | 65 | 67 | 2.3 | 1.2 | 0.14 | 0.09 | 1.47 | 0.77 |
| storage_render.png@M_X_SRender | 3.9 | 6.2 | 70 | 71 | 2.9 | 1.5 | 1.18 | 0.50 | 2.12 | 1.11 |
| storage_render_teal.png@M_X_SRenderTeal | 5.8 | 8.9 | 46 | 48 | 2.5 | 1.6 | 1.06 | 0.72 | 1.24 | 0.67 |
| storage_teal_metal.png@M_X_STeal | 6.6 | 8.4 | 46 | 48 | 1.9 | 1.2 | 0.69 | 0.52 | 1.07 | 0.58 |
| tile_floor_grimy.png@M_X_PTile | 1.1 | 3.3 | 64 | 64 | 5.9 | 3.9 | 1.40 | 1.22 | 2.22 | 0.96 |
| water_scum.png@M_X_PAlgae | 2.8 | 4.5 | 21 | 24 | 4.7 | 2.7 | 0.28 | 0.19 | 3.50 | 1.95 |
| weld_mesh.png@M_X_PMesh | 0.6 | 1.2 | 62 | 64 | 4.0 | 2.2 | 0.33 | 0.20 | 2.31 | 1.22 |
| wood_boards_stained.png@M_X_PBoard | 1.8 | 3.8 | 41 | 43 | 0.8 | 0.4 | 0.17 | 0.09 | 0.43 | 0.23 |
| worn_dirt.png@M_X_Dirt | 4.5 | 6.8 | 41 | 43 | 0.6 | 0.3 | 0.04 | 0.04 | 0.46 | 0.25 |
| worn_dirt.png@M_X_PMud | 3.8 | 5.6 | 32 | 34 | 0.4 | 0.3 | 0.03 | 0.03 | 0.36 | 0.20 |

