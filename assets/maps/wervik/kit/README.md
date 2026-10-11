# Wervik town kit: materials and modular facades

SHARD/LINE's second map is our own stylized take on a small Flemish town centre (Wervik, on the Leie). This folder
holds only its **building blocks**: painted material families for roads, facades and roofs, and a modular Blender
facade kit that assembles terraced town houses, shops, corners and street furniture. There is no map layout and no
downloaded data here (no OSM, GRB or DHMV, no Google imagery); every shape and texture is original and procedural,
with the painted colour from local Krea2 Turbo images (no LoRA).

```
kit/
  textures/            45 families x 4 maps (albedo sRGB, OpenGL normal, ORM, PNG16 height) + manifest.json + PROVENANCE.json
  pieces/              one GLB per kit piece (textures referenced from ../textures), collision.json, kit_manifest.json
  wervik_kit.blend     every piece on a lineup (collections per category, sockets, COL_ volumes)
  _demo/               wervik_demo.blend (the demo street block)
  _preview/            materials_sheet.png, materials_flat.jpg, kit_lineup.png, kit_thumbs/, demo_*.png,
                       style_match_vs_showhome_v3.png, wraps/ (per-family 2 x 2 wrap checks)
  _src/                builders (below) and raw/ (the Krea2 colour sources + KREA_PROVENANCE.json)
```

## Style

The town must sit next to Showhome v3 without a style jump, so the families are made **exactly the way the Showhome
v3 families are** (`assets/maps/showhome/textures/v2/_src/build_v3_families.py`): Krea2 paint mapped onto exact
procedural structure. The raw is flattened (light fall-off removed), made periodic with the same variance-preserving
cross-fade, and painted out with the same soft Kuwahara filter; then every brick, sett, slab, tile, board, slat,
shingle, seam and crack is procedural and pixel periodic, and every unit samples its own patch of the painted raw.
Same output conventions (1024 px, sRGB albedo, OpenGL normals from height at physical scale, ORM = AO / roughness /
metalness, 16-bit height with white = high), the same prompt style clause, the same Cycles swatch scene for the
sheet. Abandoned but stylized (DIRECTION_LOG 19): broad painted wear, moss, damp, soot, flaking paint, weeds in
joints, leaves, boarded and broken openings; no photographic grime.

## Material families

Texel density stays in the Showhome band (171-1024 px per metre; walls about 760 px/m). Map names, UV rules and the
manifest keys are those of the Showhome v2 manifest (`repeat_m`, `height_range_m`, `maps`, `target_linear`, ...)
plus `group`, `phys` (the MAP_MATERIALS_SPEC id) and `tiling`.

**UV rules.** Metre UVs divided by `repeat_m`. Walls: U along the facade, V up. Roofs: U along the eaves, V up the
slope. Ground: U/V on the plan. Kerb and gutter: U along the run. Strip families (`tiling: u_only`, the `*_damp`
bricks) are not periodic in V: they share every brick with their base family and add rising damp, for the wall strip
from the ground to V = 1 (1.35 m, with the plinth top at 0.45 m); the wall above continues with the base family and
the bond runs on seamlessly. `wv_gutter_channel` holds four 0.5 m gutter lanes across V: map a 0.5 m gutter to one
V quarter. `wv_market_slabs` puts its 300 mm blue-stone border band on U = 0 and V = 0 of every 3.6 m repeat: align
the band with the square edge (`wv_market_slabs_plain` is the same paving without the band). `wv_road_markings` is
an RGBA decal atlas (alpha = paint); its cells are listed in the manifest (`atlas_cells_m`, metres in the 4 m atlas,
PNG y down); `edge_line_4m_tiling` and `kerb_line_yellow_tiling` tile along U.

<!-- families:begin (written by _src/build_materials.py) -->
| Family | Group | Use | Repeat m | Relief mm | phys |
|---|---|---|---:|---:|---|
| `wv_asphalt_worn` | roads | Worn town street asphalt: stylized aggregate, polish, ravelled patches, oil, sealed cracks; calm over a whole street (the v3 asphalt recipe, a little warmer and darker) | 6 | 6 | asphalt |
| `wv_asphalt_patched` | roads | Worn asphalt with square repair patches and a sealed utility trench strip running along V (newer dark asphalt, tar-sealed edges, 1 mm proud) | 6 | 6 | asphalt |
| `wv_asphalt_repaired` | roads | Old asphalt crazed with tar-sealed cracks, round pothole fills and one open, ravelled pothole (abandoned street) | 6 | 10 | asphalt |
| `wv_concrete_tiles` | roads | Grey 300 x 300 mm concrete pavement tiles (the Belgian footpath tile): 5 mm joints, chamfered edges, cracked and settled units, weeds, gum spots, leaves | 2.4 | 10 | paving |
| `wv_kerb_granite` | roads | Flamed grey granite kerb: U along the kerb, one metre units with joints at 0.5 and 1.5 m of the 2 m repeat (as kerb_concrete), salt-and-pepper speckle; faces and chamfers are geometry | 2 | 4 | concrete |
| `wv_gutter_channel` | roads | Precast concrete gutter: four 0.5 m lanes across V (map one 0.5 m wide gutter to a V quarter), 0.5 m units along U, a dished profile, a dark wet flow line, silt and leaves in the dish | 2 | 16 | concrete |
| `wv_road_markings` | roads | Worn painted road-marking decal atlas (RGBA, alpha = paint): 3 m centre dash, tiling edge line, stop line, tiling yellow kerb dashes, zebra bars (fresh and worn), yield teeth, straight and turn arrows; white paint, yellow by its own cell; 4 m atlas, cells in manifest | 4 | 3 | asphalt |
<!-- families:end -->

## The facade kit

### Grid rules

| Rule | Value | Why |
|---|---|---|
| Horizontal module G | **0.675 m** | 2 Flemish-bond units (2 x 0.3375) = 3 stretchers (3 x 0.225): the bond continues across every seam |
| Bays | 1-window 3G = 2.025, 2-window 6G = 4.05, 3-window 9G = 6.075, door 3G, carriage 5G = 3.375, blanks 1G and 2G | |
| House widths | 4.05 (6G) and 6.075 (9G); corner houses add a 1G corner | gables, roofs, cornices and shopfronts come in both |
| Vertical module | brick course 0.075 m; every height is whole courses | |
| Storeys | ground floor 3.30 m (44 courses), upper floors 3.00 m (40) | 2 storeys = 6.30 m, 3 storeys = 9.30 m to the wall top |
| Plinth | 0.45 m stone base course with a blue-stone cap, 30 mm proud | built into ground-floor bays |
| Openings | every window 1.05 x 2.025 m; GF sill 0.90, UF sill 0.75 above the floor; front door 1.05 x 2.775 on a 0.15 m blue-stone step; carriage 2.40 x 2.925 | heads line up per floor |
| Wall | 0.30 m thick, outer brick face on y = 0, the street at -Y | |
| Frames | windows and doors sit 80-200 mm behind the brick face | real reveals |
| House depth | 9.0 m for roofs and shells | |

**Frames.** Walls, corners, gables, roofs, cornices and eaves: origin at the bottom-left corner of the outer face as
seen from the street (x along the street to the right, y = 0 on the brick face, z up), so pieces snap edge to edge
along +X and storey on storey along +Z. Window and door inserts: origin at the bottom centre of the opening on the
outer wall plane; every wall piece carries a `WVK_SOCKET_<piece>_opening_<k>` empty there (props `kind`, `width`,
`height`). Dormers: origin where the dormer front meets the 45 deg roof plane. Street pieces: base centre.

**Skins and slots.** Every facade surface uses the `brick` slot (the ground floor below 1.35 m uses `brick_low`, the
damp-strip slot). The assembler swaps in one skin per house: red or yellow Flemish or stretcher bond, sooty or
stained brick, whitewashed / bone / sage painted brick, peeling paint, smooth or spalled render; with `damp=True`
the low slot takes the skin's damp strip. Roofs swap between pantile, mossy pantile, slate and mossy slate; doors and
frames between the painted joinery families. Skins, plinths and roof skins get world-space UVs after assembly
(`assemble.world_uv`), so the bond and the tile courses run across every seam.

**Collision.** Each piece carries convex `COL_` volumes with a `phys` id and real thicknesses, the Showhome v3
contract (`assets/maps/showhome_v3/common.py`, `art/briefs/MAP_MATERIALS_SPEC.md`): brick walls with real gaps at
openings, `glass` panes where glass is intact (broken sashes leave the opening climbable at sill height), `wood_thin`
boards and door leaves (the ajar leaf is a rotated box), `sheet_metal` shutters, `fabric` awnings, `cladding` roofs
(not walkable), `metal_heavy` street iron. Church-style railings block players only (`player_clip`); their stone
base is solid. **Slide-only gap:** `door_shutter_half` is jammed 1.10 m up (a deliberate slide gap, 1.0-1.25 m).
`pieces/collision.json` holds the volumes per piece in the piece frame; the assembler keeps them on the placed pieces.

<!-- pieces:begin (written by _src/build_kit.py) -->
| Piece | Category | Size x/y/z m | Triangles | COL volumes | phys |
|---|---|---|---:|---:|---|
| `wall_gf_2w` | walls | 4.05 / 0.3 / 3.3 | 256 | 7 | brick |
| `win_sash` | windows | 1.05 / 0.2 / 2.025 | 752 | 1 | glass |
| `lamp_post` | street | 0.6 / 0.6 / 4.3 | 744 | 3 | metal_heavy |
<!-- pieces:end -->

### Assembling a terraced house

In Blender (headless or the live session), with `assets/maps/wervik/kit/_src` on `sys.path`:

```python
import kit_common as K, assemble as A
K.bc.reset_scene()
B = A.Builder('WV_Street')
x = 0.0
for i, spec in enumerate([
    dict(width=4.05, storeys=2, skin='red_flemish', damp=True, gf=['door', '1w'], uf=['2w'],
         top='gable_stepped', roof='pantile_moss', windows=['sash', 'sash_broken'], door='door_front'),
    dict(width=6.075, storeys=3, skin='yellow_flemish', gf=['1w', 'door', '1w'], uf=['3w'], top='cornice',
         roof='slate', windows=['casement', 'sash_curtain'], dormer='dormer_pitched', chimney='right'),
]):
    A.house(B, dict(spec, x0=x), f'H{i}')
    x += spec['width']
A.world_uv([o for o in bpy.data.objects if o.type == 'MESH'])
```

1. Pick a width (4.05 or 6.075) and 2 or 3 storeys.
2. Ground floor: bays left to right that add up to the width (`door`, `1w`, `2w`, `3w`, `carriage`, `1g`, `2g`), or
   one shopfront (`shop_front_4`, `shop_front_6`, and the broken / shuttered variants) with an awning and a sign.
3. Upper floors: the same width in `1w`/`2w`/`3w`/blank bays; every storey stacks 3.30 / 3.00 m higher.
4. Top: `cornice` (box-gutter cornice on consoles + eaves roof, optional dormer) or a front gable (`gable_pitched`,
   `gable_stepped`, `gable_spout`) with the gable-front roof behind it. Corner houses use `top='hip'` and a `side`
   facade (corner piece per storey, then side bays facing +X).
5. Inserts: the assembler drops a window insert (`sash`, `sash_broken`, `sash_curtain`, `casement`,
   `casement_broken`, `boarded`) on every window socket, the chosen door on the door socket, a carriage door or
   roller shutter on the carriage socket.
6. Dressing: chimney on the ridge or party line, downpipe with shoe and hopper, wall lantern, projecting sign.
7. Shell: back wall with dark windows, floors and the exposed party walls close the house.
8. Skins and weathering, then `world_uv`.

By hand in Blender the same works with the GLBs: place pieces on the grid, snap inserts to the opening sockets, and
re-run `world_uv` on the joined facade.

## Rebuild

```
bash assets/maps/wervik/kit/_src/gpu_batch.sh roads      # Krea2 raws (also facades, roofs); ComfyUI 8188 only,
bash assets/maps/wervik/kit/_src/gpu_batch.sh facades    # about ten images per batch, holding the shared GPU flag
bash assets/maps/wervik/kit/_src/gpu_batch.sh roofs
python assets/maps/wervik/kit/_src/build_materials.py              # maps, validation, manifest, README table
python assets/maps/wervik/kit/_src/render_sheets.py materials      # materials_sheet.png + materials_flat.jpg
blender -b --factory-startup -P assets/maps/wervik/kit/_src/build_kit.py        # pieces, collision, manifest, blend, thumbs
python assets/maps/wervik/kit/_src/render_sheets.py kit            # kit_lineup.png
blender -b --factory-startup -P assets/maps/wervik/kit/_src/build_demo.py -- --save   # demo renders + blend
python assets/maps/wervik/kit/_src/render_sheets.py style <v3 render> <v3 families sheet>
```

`_src/validation.json` records size, PNG16 height, seam ratios and normal length per family.

## Game integration (not done here: assets only)

- **Kit depth (parallax).** The game's kit depth loader reads only the Showhome v2 manifest
  (`showhome_kit.rs` `KitDepthState`, `include_str!` of `assets/maps/showhome/textures/v2/manifest.json`). The Wervik
  materials carry `height_source` / `white_is_high` extras exactly like v3, and `textures/manifest.json` has the same
  `repeat_m` / `height_range_m` / `metalness` keys; the loader needs to read this manifest too (or a merged one) and
  resolve `maps/wervik/...` height paths. Families are prefixed `wv_` so names never collide.
- **Ground arrays.** Road families are 1024 x 1024 with PNG16 heights, so they pack into the ground texture arrays
  unchanged; `pack_ground_arrays.py` needs a Wervik variant (or a GROUND_EXTRA list) that reads this manifest.
- **Deploy.** A Wervik `deploy.py` (like `showhome_v3/deploy.py`) should copy GLBs and textures into
  `game/assets/maps/wervik/` and rewrite `height_source` paths.
- **Map build.** The town layout, street network, collision export of the assembled map and placements are the next
  job; the kit pieces are ready for build mode as library instances (each has its own GLB and collision).
