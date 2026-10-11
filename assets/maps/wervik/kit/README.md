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
| `wv_setts_rows` | roads | Belgian cobblestone setts (porphyry/granite kasseien) in rows across U: 150 mm rows, 130-210 mm setts, 14 mm sand joints, domed and polished tops, a little moss | 2.4 | 30 | paving |
| `wv_setts_rows_weedy` | roads | The same setts as wv_setts_rows (identical stones) with grass, weeds and moss grown up in the joints and leaves (abandoned street) | 2.4 | 30 | paving |
| `wv_setts_fan` | roads | Setts laid in a fan (segmental arc) pattern: 1.2 m arcs on a half-offset lattice, 120 mm rings, 140 mm setts, sand joints; for squares, crossings and old lanes | 2.4 | 30 | paving |
| `wv_pavers_herringbone` | roads | Clay brick pavers (klinkers) in 90 degree herringbone: 200 x 100 mm, 3 mm sand joints, worn, a few sunk, weeds in places | 2 | 10 | paving |
| `wv_pavers_stretcher` | roads | Clay brick pavers in stretcher (running) bond, rows across U: 200 x 100 mm, 3 mm sand joints, worn and settled | 2 | 10 | paving |
| `wv_concrete_tiles` | roads | Grey 300 x 300 mm concrete pavement tiles (the Belgian footpath tile): 5 mm joints, chamfered edges, cracked and settled units, weeds, gum spots, leaves | 2.4 | 10 | paving |
| `wv_kerb_granite` | roads | Flamed grey granite kerb: U along the kerb, one metre units with joints at 0.5 and 1.5 m of the 2 m repeat (as kerb_concrete), salt-and-pepper speckle; faces and chamfers are geometry | 2 | 4 | concrete |
| `wv_gutter_channel` | roads | Precast concrete gutter: four 0.5 m lanes across V (map one 0.5 m wide gutter to a V quarter), 0.5 m units along U, a dished profile, a dark wet flow line, silt and leaves in the dish | 2 | 16 | concrete |
| `wv_market_slabs` | roads | Market-square paving: large-format natural stone slabs in random-course ashlar (400-600 mm courses, 400-900 mm slabs, 8 mm joints) framed by a 300 mm dark blue-stone border band along U = 0 and V = 0 of every 3.6 m repeat; align the band with the square edge | 3.6 | 10 | paving |
| `wv_market_slabs_plain` | roads | The market-square slabs without the border band (fills the field between bands, or plain pedestrian zones) | 3.6 | 10 | paving |
| `wv_road_markings` | roads | Worn painted road-marking decal atlas (RGBA, alpha = paint): 3 m centre dash, tiling edge line, stop line, tiling yellow kerb dashes, zebra bars (fresh and worn), yield teeth, straight and turn arrows; white paint, yellow by its own cell; 4 m atlas, cells in manifest | 4 | 3 | asphalt |
| `wv_brick_red_flemish` | facades | Red-brown Flemish brick in Flemish bond (215 x 102.5 x 65 mm, 10 mm joints; stretcher, header in every course, darker burnt headers); 4 bond units x 18 courses | 1.35 | 12 | brick |
| `wv_brick_red_stretcher` | facades | Red-brown brick in stretcher (half) bond, same brick and joint module; 6 bricks x 18 courses | 1.35 | 12 | brick |
| `wv_brick_yellow_flemish` | facades | Pale yellow Flemish brick (the Boom/Kempen yellow), Flemish bond, ochre and grey headers | 1.35 | 12 | brick |
| `wv_brick_yellow_stretcher` | facades | Pale yellow brick in stretcher bond | 1.35 | 12 | brick |
| `wv_brick_red_soot` | facades | Red Flemish-bond brick blackened by soot and traffic grime: run-down streaks, darkened brick faces in broad patches, black mortar (same bond as wv_brick_red_flemish) | 1.35 | 12 | brick |
| `wv_brick_yellow_stained` | facades | Yellow Flemish-bond brick with rain streaks, white salt bloom on some bricks, green algae patches and rust runs below old wall anchors | 1.35 | 12 | brick |
| `wv_brick_red_damp` | facades (V strip) | STRIP (not periodic in V): wv_brick_red_flemish with rising damp for the lowest 1.35 m of a wall above a 0.45 m plinth: dark wet band, white salt tide line, algae, eroded mortar; the top rows are identical to the base family | 1.35 | 12 | brick |
| `wv_brick_yellow_damp` | facades (V strip) | STRIP (not periodic in V): wv_brick_yellow_flemish with rising damp (see wv_brick_red_damp) | 1.35 | 12 | brick |
| `wv_brick_painted_white` | facades | Whitewashed Flemish brick: chalky lime white over brick and mortar, thin where the brick shows through, small flakes, faint streaks | 1.35 | 10 | brick |
| `wv_brick_painted_bone` | facades | Painted Flemish brick in the palette bone (STYLE_GUIDE bone), small flakes | 1.35 | 10 | brick |
| `wv_brick_painted_sage` | facades | Painted Flemish brick in a light Showhome sage, small flakes | 1.35 | 10 | brick |
| `wv_brick_painted_bone_peeling` | facades | Abandoned: bone paint faded, chalky and peeling off in big flakes to red brick (faded-paint variant) | 1.35 | 10 | brick |
| `wv_render_smooth` | facades | Smooth cream cement render / plaster: trowel marks, repair patches, hairline cracks, faint rain streaks | 2 | 2 | brick |
| `wv_render_spalled` | facades | Abandoned render: the cream plaster has fallen off in patches down to red stretcher brick (same brick module), with a raised broken edge, damp staining and cracks | 2.7 | 20 | brick |
| `wv_stone_plinth` | facades | Natural stone plinth / base course: grey sandstone ashlar, 0.45 m courses (one course = the kit plinth height), 0.45-0.9 m blocks, tooled faces with a smooth drafted margin, 8 mm lime joints, green and dirt splash at the course foot | 1.8 | 12 | concrete |
| `wv_bluestone` | facades | Dressed Belgian blue stone for sills, lintels, thresholds, copings and quoins: chiselled parallel lines across U (the classic tooled finish), pale fossil flecks, weathered paler patches; no joints (pieces are separate geometry) | 1 | 3 | concrete |
| `wv_wood_paint_green` | facades | Painted joinery (doors, window frames, shopfronts, benches): deep bottle green over timber, grain along V, cracks and small flakes to grey wood | 1 | 4 | wood_thin |
| `wv_wood_paint_oxblood` | facades | Painted joinery in oxblood red | 1 | 4 | wood_thin |
| `wv_wood_paint_cream` | facades | Painted joinery in cream (sash windows, fascias) | 1 | 4 | wood_thin |
| `wv_wood_paint_green_faded` | facades | Abandoned: the bottle green faded chalky and peeling to grey wood | 1 | 4 | wood_thin |
| `wv_wood_paint_oxblood_faded` | facades | Abandoned: the oxblood faded chalky pink-brown and peeling | 1 | 4 | wood_thin |
| `wv_wood_boarding` | facades | Boarded-up window / door timber: weathered sawn boards of mixed width (90-200 mm) running along U, dark gaps, butt joints, rusty nails on two battens, odd old painted boards | 1.2 | 14 | wood_thin |
| `wv_shutter_rusted` | facades | Rusted steel roller shutter: 75 mm slats along U (16 per repeat) with an interlock groove, faded grey-green paint, rust runs from every joint, dents | 1.2 | 12 | sheet_metal |
| `wv_awning_canvas` | facades | Faded striped awning canvas: 150 mm stripes along V (bottle green and cream), fine weave, sun-bleached, dirty; torn edges are geometry | 1.2 | 1.5 | fabric |
| `wv_roof_pantile` | roofs | Red clay pantiles (S tiles): 240 mm cover width along U, 300 mm gauge up the slope (V up), pan and roll, butt shadows, faint lime bloom; 10 x 8 tiles | 2.4 | 35 | cladding |
| `wv_roof_pantile_moss` | roofs | Abandoned pantiles: moss cushions in the pans along the butts, lichen on the rolls, dirt runs down the pans, a slipped and a broken tile, leaves (same tiles as wv_roof_pantile) | 2.4 | 35 | cladding |
| `wv_roof_slate` | roofs | Dark natural slate (Belgian town roofs): 250 mm slates, 200 mm gauge, half bond, galvanised hooks at each butt, a few chipped corners; 8 x 10 slates, V up the slope | 2 | 8 | cladding |
| `wv_roof_slate_moss` | roofs | Abandoned slate: moss along the butts, white lichen, two missing slates showing the dark battens, leaves (same slates as wv_roof_slate) | 2 | 8 | cladding |
| `wv_zinc_seam` | roofs | Pre-weathered zinc: standing seams every 0.5 m along U (V up), matte blue-grey patina, white oxidation runs, slight oil-canning; flashing, dormer cheeks, box gutter linings, bay roofs | 2 | 20 | sheet_metal |
| `wv_iron_painted` | street | Painted cast iron for lamp posts, railings, bollards and bench legs: very dark green paint chipped to rust at edges, faint runs | 1 | 2 | metal_heavy |
| `wv_concrete_cast` | street | Cast concrete for planters, bollards, copings and steps: smooth light grey, bug holes, faint form lines, rain stains and moss at the foot | 2 | 3 | concrete |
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

**No coplanar faces.** No face may lie on another face (a wall end on a facade, a slab end on a party wall, two
overlapping boxes): Cycles self-shadows them black and the game rasterizer z-fights. Pieces therefore have no end
caps at seams, slabs stop 10 mm short of walls, quoins are built from non-overlapping blocks, and the corner
cornice runs past the corner while the side cornice starts behind it.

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
| `wall_gf_1w` | walls | 2.025 / 0.3 / 3.3 | 144 | 4 | brick |
| `wall_uf_1w` | walls | 2.025 / 0.3 / 3 | 118 | 4 | brick |
| `wall_gf_2w` | walls | 4.05 / 0.3 / 3.3 | 256 | 7 | brick |
| `wall_uf_2w` | walls | 4.05 / 0.3 / 3 | 230 | 7 | brick |
| `wall_gf_3w` | walls | 6.075 / 0.3 / 3.3 | 368 | 10 | brick |
| `wall_uf_3w` | walls | 6.075 / 0.3 / 3 | 342 | 10 | brick |
| `wall_gf_door` | walls | 2.025 / 0.3 / 3.3 | 182 | 5 | brick, concrete |
| `wall_gf_carriage` | walls | 3.375 / 0.3 / 3.3 | 226 | 3 | brick |
| `wall_gf_blank_1g` | walls | 0.675 / 0.3 / 3.3 | 32 | 1 | brick |
| `wall_uf_blank_1g` | walls | 0.675 / 0.3 / 3 | 6 | 1 | brick |
| `wall_gf_blank_2g` | walls | 1.35 / 0.3 / 3.3 | 32 | 1 | brick |
| `wall_uf_blank_2g` | walls | 1.35 / 0.3 / 3 | 6 | 1 | brick |
| `plinth_course` | walls | 0.675 / 0.36 / 0.45 | 24 | 1 | concrete |
| `win_sash` | windows | 1.05 / 0.2 / 2.025 | 752 | 1 | glass |
| `win_sash_broken` | windows | 1.05 / 0.2 / 2.025 | 788 | 1 | glass |
| `win_casement` | windows | 1.05 / 0.2 / 2.025 | 752 | 1 | glass |
| `win_casement_broken` | windows | 1.05 / 0.2 / 2.025 | 708 | 1 | glass |
| `win_sash_curtain` | windows | 1.05 / 0.2 / 2.025 | 848 | 1 | glass |
| `win_boarded` | windows | 1.05 / 0.2 / 2.025 | 892 | 1 | wood_thin |
| `door_front` | doors | 1.05 / 0.2 / 2.775 | 1240 | 1 | wood_thin |
| `door_front_red` | doors | 1.05 / 0.2 / 2.775 | 1240 | 1 | wood_thin |
| `door_front_ajar` | doors | 1.05 / 0.2 / 2.775 | 1252 | 1 | wood_thin |
| `door_front_boarded` | doors | 1.05 / 0.2 / 2.775 | 1472 | 2 | wood_thin |
| `door_carriage` | doors | 2.4 / 0.2 / 2.925 | 928 | 1 | wood_thin |
| `door_shutter` | doors | 2.4 / 0.2 / 2.925 | 188 | 1 | sheet_metal |
| `door_shutter_half` | doors | 2.4 / 0.2 / 2.925 | 188 | 1 | sheet_metal |
| `shop_front_4` | shop | 4.05 / 0.3 / 3.3 | 2380 | 10 | glass, wood_thick, wood_thin |
| `shop_front_6` | shop | 6.075 / 0.3 / 3.3 | 2736 | 13 | glass, wood_thick, wood_thin |
| `shop_front_4_broken` | shop | 4.05 / 0.3 / 3.3 | 2380 | 9 | glass, wood_thick, wood_thin |
| `shop_front_6_shuttered` | shop | 6.075 / 0.3 / 3.3 | 3300 | 16 | glass, sheet_metal, wood_thick, wood_thin |
| `shop_awning_4` | shop | 4.05 / 1.7 / 0.8 | 624 | 1 | fabric |
| `shop_awning_4_torn` | shop | 4.05 / 1.7 / 0.8 | 574 | 1 | fabric |
| `shop_awning_6` | shop | 6.075 / 1.7 / 0.8 | 840 | 1 | fabric |
| `shop_awning_6_torn` | shop | 6.075 / 1.7 / 0.8 | 760 | 1 | fabric |
| `shop_sign_projecting` | shop | 0.12 / 0.9 / 0.9 | 384 | 1 | wood_thin |
| `gable_pitched_4` | gables | 4.05 / 0.3 / 2.325 | 596 | 2 | brick |
| `gable_stepped_4` | gables | 4.05 / 0.3 / 2.325 | 702 | 5 | brick |
| `gable_spout_4` | gables | 4.05 / 0.3 / 3.169 | 1548 | 18 | brick |
| `gable_pitched_6` | gables | 6.075 / 0.3 / 3.337 | 596 | 2 | brick |
| `gable_stepped_6` | gables | 6.075 / 0.3 / 3.675 | 918 | 9 | brick |
| `gable_spout_6` | gables | 6.075 / 0.3 / 4.312 | 1548 | 18 | brick |
| `roof_eaves_4` | roofs | 4.05 / 9.7 / 4.8 | 328 | 1 | cladding |
| `roof_eaves_6` | roofs | 6.075 / 9.7 / 4.8 | 468 | 1 | cladding |
| `roof_gablefront_4` | roofs | 4.05 / 9 / 2.025 | 692 | 2 | cladding |
| `roof_gablefront_6` | roofs | 6.075 / 9 / 3.0375 | 692 | 2 | cladding |
| `cornice_4` | details | 4.05 / 0.75 / 0.6 | 232 | 1 | wood_thick |
| `cornice_6` | details | 6.075 / 0.75 / 0.6 | 304 | 1 | wood_thick |
| `eaves_4` | details | 4.05 / 0.5 / 0.3 | 572 | 1 | wood_thin |
| `eaves_6` | details | 6.075 / 0.5 / 0.3 | 836 | 1 | wood_thin |
| `string_course` | details | 0.675 / 0.35 / 0.15 | 16 | 0 |  |
| `dormer_pitched` | details | 1.35 / 2.2 / 2.1 | 312 | 1 | cladding |
| `dormer_flat` | details | 1.35 / 2.2 / 2.1 | 316 | 1 | cladding |
| `dormer_pitched_broken` | details | 1.35 / 2.2 / 2.1 | 312 | 1 | cladding |
| `chimney_stack` | details | 0.9 / 0.5 / 2.3 | 380 | 1 | brick |
| `downpipe_3m` | details | 0.12 / 0.12 / 3 | 132 | 0 |  |
| `downpipe_hopper` | details | 0.36 / 0.4 / 0.5 | 100 | 0 |  |
| `downpipe_shoe` | details | 0.12 / 0.3 / 0.3 | 72 | 0 |  |
| `corner_gf` | corners | 0.675 / 0.675 / 3.3 | 760 | 2 | brick |
| `corner_uf` | corners | 0.675 / 0.675 / 3 | 676 | 2 | brick |
| `corner_chamfer_gf` | corners | 0.9546 / 0.9546 / 3.3 | 194 | 4 | brick |
| `corner_chamfer_uf` | corners | 0.9546 / 0.9546 / 3 | 118 | 4 | brick |
| `lamp_post` | street | 0.6 / 0.6 / 4.3 | 744 | 3 | metal_heavy |
| `lamp_wall` | street | 0.3 / 0.7 / 0.9 | 316 | 1 | metal_heavy |
| `bollard_iron` | street | 0.22 / 0.22 / 0.95 | 276 | 1 | metal_heavy |
| `bollard_stone` | street | 0.3 / 0.3 / 0.6 | 60 | 1 | concrete |
| `bench` | street | 1.8 / 0.7 / 0.85 | 352 | 2 | wood_thin |
| `planter` | street | 1 / 1 / 0.6 | 232 | 1 | concrete |
| `bike_rack` | street | 2 / 0.1 / 0.8 | 620 | 3 | metal_heavy |
| `iron_fence_2m` | street | 2 / 0.3 / 1.55 | 1056 | 2 | concrete, metal_heavy |
| `iron_fence_post` | street | 0.4 / 0.4 / 1.9 | 164 | 2 | concrete, metal_heavy |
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
7. Shell: back wall with dark windows and floors; party walls on both sides (plain where a neighbour stands);
   with `exposed=['left']` / `['right']` the row-end wall is dressed: small windows (one boarded), a ghost sign
   (faded painted-brick panels and a band, no lettering), iron wall anchors, the plinth and the damp strip slot.
   Rendered houses get brick end walls.
8. Skins and weathering, then `world_uv`.

By hand in Blender the same works with the GLBs: place pieces on the grid, snap inserts to the opening sockets, and
re-run `world_uv` on the joined facade.

## Demo

`_src/build_demo.py` assembles six terraced houses and a corner shop in one row, four houses across the street,
the street (patched and worn asphalt, granite kerbs, gutters, footpath tiles, a weedy setts parking strip, painted
markings with a zebra crossing) and a market-square corner (border-banded paving, fan setts, a church-style railing
round a lost monument's plinth, lamps, bollards, benches, planters, a bike rack), only from kit pieces and town
families. Views: `_preview/demo_street.png`, `demo_three_quarter.png`, `demo_aerial.png`,
`demo_market_corner.png`; `style_match_vs_showhome_v3.png` puts them next to a Showhome v3 render and the v3 family
sheet under the same lighting.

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

## Game integration

Done for WERVIK (TEST) (`../test_map/build_test_map.py`, `../deploy.py`; the game side in `vetf_sim::maps::wervik`):

- **Kit depth (parallax).** `showhome_kit.rs` `KitDepthState` compiles in both texture manifests: Showhome v2's and
  this kit's (`game/assets/maps/wervik/textures/manifest.json`, copied by the deploy). The deploy rewrites every
  `height_source` to `maps/wervik/textures/<family>_height.png` and copies the heights there.
- **Ground arrays.** `_src/pack_ground_arrays.py --overlays` packs the 13 road families (not the decal atlas) plus the
  five Showhome v2 overlay layers the ground shader blends over any base (worn dirt, gravel, weedy verge, sand, mud)
  and the macro mask, heights bit-exact, into `game/assets/maps/wervik/ground_arrays/`. `showhome_ground.rs` loads
  this set on a Wervik map and Showhome's elsewhere. The deploy marks the road materials in `ground.glb` with the
  `showhome_ground_blend` contract and drops their textures.
- **Deploy.** `../deploy.py` copies the map's GLBs and the family PNGs they use into `game/assets/maps/wervik/`,
  with the collision, placements, layout report, thumbnail and `map_manifest.json`.
- **Map build.** `../test_map/build_test_map.py` assembles a made-up street block (houses, ground, street furniture),
  exports `houses.glb` / `ground.glb` joined per material and tile, the assembled collision (every piece's `COL_`
  volumes in the world, ground slabs, house clips, open-shop ceilings, bounds) and the catalog props and spawns.
