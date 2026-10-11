# Showhome painted material library v2

Continues v1 palette, helpers and metre UV convention. All four maps are 1024 x 1024 PNG. Albedo is sRGB; normals and ORM are linear; height is unsigned 16-bit linear grayscale (white = high).

Normals use OpenGL / glTF +U red, +V green. ORM = R occlusion, G roughness, B metalness. Use REPEAT samplers on both axes. All tint multipliers are white except neutral fibercement_panel, whose linear mean is .70 and is tinted by concept linear colour / .70. No baked directional light.

Each family shares the exact integrated linear mean from ../_src/palette.json, including cavities. Fresh/weathered variants may be mask blended without brightness changes. Krea2 provides broad paint colour; every seam, layer, shingle joint, tyre tread and height channel is exact procedural structure. No photographic grain and no micro dirt. Foliage cards and decal atlas remain on hold.

## Mapping and physical depth

Wall V runs up. Jointed cladding repeat is 4.8 m: U .125/.375/.625/.875, V .25/.75. Panels are 1.2 x 2.4 m, seams 14 mm wide with 9 mm recession and 2 mm rounded edges. Real panel meshes use seam-free fibercement_panel, so parallax does not duplicate their geometry. The top-of-panel brightening is an intrinsic painted wash, never a cast lighting highlight.

Printed beads are .04 m high, 32 per 1.28 m repeat. Roof V points up slope: .5 m shingle width and .25 m course pitch, half stagger, .010 m max relief. Paving is .6 m; kerb U follows length with joints at .5 and 1.5 m in the 2 m repeat. Low edging and trim profiles take physical depth from geometry. Do not displace their collision meshes.

Trim sheet keeps the v1 15 strips and UV rectangles in trims.json; U is still 4 m. The v2 sheet is square 1024 x 1024 (256 px/m along U); V rectangles are unchanged. It carries mixed strip colours and metalness, so its integrated colour is intentionally exempt from single-colour mean matching. Use the profile strip UV rectangles with a 2 px vertical inset.

## Textures

| Name | Use | Repeat m | Tint | Roughness | Height range m |
|---|---|---:|---|---:|---:|
| `fibercement_sage` | 1.2 x 2.4 m fibre cement panels; jointed sheet | 4.8 | white | 0.65 | 0–0.00900 |
| `fibercement_sage_weathered` | Soft painted water streaks below joints | 4.8 | white | 0.67 | 0–0.00900 |
| `fibercement_clay` | 1.2 x 2.4 m fibre cement panels; jointed sheet | 4.8 | white | 0.65 | 0–0.00900 |
| `fibercement_clay_weathered` | Soft painted water streaks below joints | 4.8 | white | 0.67 | 0–0.00900 |
| `printed_concrete_layers` | Horizontal printed beads at 40 mm pitch | 1.28 | white | 0.8 | 0–0.00900 |
| `printed_concrete_layers_dusty` | Printed beads with soft dusty base wash | 1.28 | white | 0.82 | 0–0.00900 |
| `trim_sheet_house` | Frames, sills, coping, gutters, fascia, flashing; see trims.json | 4 | white | 0.65 | 0–0.00600 |
| `roof_shingle_dark` | Half-bond shingles, 500 x 250 mm | 2 | white | 0.7 | 0–0.01000 |
| `roof_shingle_dark_lichen` | Sparse subtle painted lichen spots | 2 | white | 0.74 | 0–0.01000 |
| `roof_ridge_verge` | Ridge cap and verge pieces, joints every .5 m along U | 2 | white | 0.7 | 0–0.00800 |
| `paving_slabs` | 600 mm paving slabs, 10 mm recessed joints | 2.4 | white | 0.8 | 0–0.01000 |
| `paving_slabs_moss` | Paving with soft moss only in the joints | 2.4 | white | 0.84 | 0–0.01000 |
| `kerb_concrete` | One metre kerb units, U runs along kerb | 2 | white | 0.8 | 0–0.00900 |
| `edging_strip` | Concrete garden edging; one metre units along U | 2 | white | 0.8 | 0–0.00600 |
| `asphalt` | Fresh calm violet grey asphalt | 4 | white | 0.85 | 0–0.00300 |
| `asphalt_patched` | Repaired square patches, same average as fresh asphalt | 4 | white | 0.87 | 0–0.00400 |
| `asphalt_cracked` | Sparse cracks sealed with broad tar lines | 4 | white | 0.82 | 0–0.00400 |
| `grass_lawn` | Lush lawn ground; foliage cards intentionally on hold | 2 | white | 0.9 | 0–0.01400 |
| `grass_lawn_dry` | Dry patchy lawn, same family mean | 2 | white | 0.93 | 0–0.01000 |
| `grass_verge_weeds` | Verge with simple broad painted weed marks | 2 | white | 0.9 | 0–0.01600 |
| `garden_soil` | Soft garden soil | 1 | white | 0.95 | 0–0.01400 |
| `worn_dirt` | Trodden garden dirt without photographic grit | 1 | white | 0.93 | 0–0.01000 |
| `bark_mulch` | Broad stylized bark pieces, same soil family mean | 1 | white | 0.96 | 0–0.02400 |
| `gravel` | Loose stylized pebbles | 1 | white | 0.9 | 0–0.02800 |
| `gravel_compacted` | Compacted gravel path | 1 | white | 0.92 | 0–0.01500 |
| `worksite_packed_dirt` | Packed worksite dirt | 6 | white | 0.95 | 0–0.02200 |
| `worksite_mud_tracks` | Two repeating tyre track lanes in painted mud | 6 | white | 0.8 | 0–0.03200 |
| `construction_sand` | Soft construction sand; no stamped round blotches | 6 | white | 0.95 | 0–0.02200 |
| `foundation_slab` | Printed concrete foundation slab, .6 m sections | 2.4 | white | 0.84 | 0–0.00800 |
| `timber_pallets` | Unbranded pallet timber; V follows board length | 2 | white | 0.8 | 0–0.00700 |
| `wood_boards_stained` | Stained garden boards and fences | 2 | white | 0.8 | 0–0.00800 |
| `metal_corrugated_site` | Painted cream corrugated site fence; .1 m flutes | 2 | white | 0.6 | 0–0.01800 |
| `metal_scaffold_tube` | Muted galvanized scaffold metal | 1 | white | 0.48 | 0–0.00080 |
| `fibercement_panel` | Seam-free neutral painted panel face; real mesh seams supply depth | 2.4 | white | 0.65 | 0–0.00035 |
| `concrete_smooth` | Cast concrete blocks, rocks, coping and poles | 2 | white | 0.8 | 0–0.00300 |
| `picket_wood_white` | Painted white pickets; V follows timber length | 1 | white | 0.65 | 0–0.00300 |
| `metal_painted_yellow` | Crane and barrier yellow painted metal | 2 | white | 0.55 | 0–0.00100 |
| `truck_paint_white` | Plain white painted props and delivery vehicle | 3 | white | 0.42 | 0–0.00050 |
| `cardboard` | Plain kraft cardboard for unbranded site bags | 1 | white | 0.85 | 0–0.00100 |

Every row has `.png`, `_normal.png`, `_orm.png` and `_height.png`. Compatibility support surfaces are included for the existing kit rather than rewriting its material names.

## Macro breakup

`macro_ground.png` and `macro_walls.png`: seamless 1024², 16-bit linear greyscale, 32 m repeat, neutral .5. Suggested subtle multiplier: `1 + (mask - .5) * .12`; ground and walls use different seeds. Do not multiply AO or height by this mask.

## Rebuild and checks

1. `python assets/maps/showhome/textures/v2/_src/generate_painted_raws.py` (ComfyUI 8188; no use of 8199).
2. `python assets/maps/showhome/textures/v2/_src/build_v2.py`.
3. Inspect `_preview/contact_sheet.png`, `_preview/material_reference_board.png` and every `<name>_wrap.png`; each includes the matching concept crop. House wall, roof and street geometry renders are produced by build_houses.py.

Seed/prompt/reference provenance is `_src/KREA_PROVENANCE.json`. The repository helper uses its required Krea2 identity-edit adapter for `--ref`; no LoRAs are loaded for text-to-image. Reference raws are filtered to broad colour and mean-normalized; image structure is never used as geometry.

`manifest.json` is the machine-readable mapping contract. `validation.json` records dimensions, linear mean errors, seam ratios, height encoding and normal unit-length errors. Texture data and wrap tests cannot alone certify in-game parallax response; the separate game session implements height blending and sampler colour spaces.

<!-- v3-families:begin (written by _src/build_v3_families.py) -->
## v3 families (abandoned, characterful)

Thirteen extra families for Showhome v3: six wood families that differ in colour, board size and wear (decking, fence, cedar cladding, painted shed shiplap, rough sleeper timber, worn white paint) plus aged asphalt, weedy paving (identical joints to `paving_slabs`), an abandoned roof and weathered printed concrete (both reuse the exact height and normal of `roof_shingle_dark` / `printed_concrete_layers`), stained interior plaster, a worn oak floor and grimy floor squares. Same map conventions as above; board gaps, joints, fixings and checks are exact procedural structure; Krea2 Turbo raws (`_src/raw_v3/`, seeds and prompts in `_src/raw_v3/KREA_PROVENANCE_V3.json`) give the painted colour, each board sampling a strip from inside one painted plank. Order: run `build_v2.py` first (it rewrites `manifest.json` and this README), then `python assets/maps/showhome/textures/v2/_src/build_v3_families.py` (add `--gen-raws` first only if raws are missing), which merges these entries into both `manifest.json` copies (assets and game) and rewrites this section; `--sheet` renders the Blender preview `_preview/v3_families_sheet.png`; per-family wraps are `_preview/v3_families_wrap_<name>.png`.

| Name | Use | Repeat m | Height range m |
|---|---|---:|---:|
| `wood_decking_weathered` | Weathered garden decking: 145 mm boards along V, 6 mm gaps, faint ribs, screws on 3 joists per repeat; U across boards | 1.45 | 0–0.0120 |
| `wood_fence_boards` | Vertical sawn fence boards: 150 mm along V (boards vertical), 4 mm gaps, faded honey stain, two replacement boards, nails on two rails | 1.5 | 0–0.0080 |
| `wood_cladding_cedar` | Vertical cedar facade cladding: 120 mm boards along V, 10 mm crisp shadow gaps, alternate faces proud, silvering; house wood element | 2.4 | 0–0.0100 |
| `wood_shed_shiplap` | Horizontal painted shiplap: courses run along U, 150 mm courses stacked along V, lap channel at each course top, sage paint flaking to bare wood | 1.2 | 0–0.0100 |
| `wood_rough_sleeper` | Rough sawn heavy timber (sleepers, pergola posts and beams, raised planters): one continuous face, grain and deep drying checks along V | 1 | 0–0.0120 |
| `wood_painted_white_worn` | White painted timber (pickets, trims): paint cracked along the grain and flaking to grey wood; grain along V | 1 | 0–0.0040 |
| `asphalt_aged` | Aged road asphalt: stylized aggregate, tar-sealed crack lines, oil blotches, worn polish; calm over a road | 6 | 0–0.0060 |
| `paving_slabs_weedy` | 600 mm paving, exactly the paving_slabs joints (10 mm deep): weeds and moss in the joints, cracked slabs, leaf stains, dirt | 2.4 | 0–0.0120 |
| `roof_shingle_abandoned` | Half-bond shingles 500 x 250 mm, V up the slope (exact roof_shingle_dark height and normal): moss along the butts, lichen, slipped shingles, leaves | 2 | 0–0.0100 |
| `printed_concrete_weathered` | Printed beads 40 mm, 32 per repeat (exact printed_concrete_layers height and normal): dust, faint rain streaks, slight algae, hairline stains; calm for big walls | 1.28 | 0–0.0090 |
| `plaster_interior_stained` | Interior emulsion wall, near-neutral off-white (tinted per room): water stains, scuffs, pale picture marks, slight mould; V up | 2 | 0–0.0006 |
| `floor_oak_worn` | Interior oak floor: 14 boards (~143 mm) along V, staggered butt joints, worn finish, scratches, dust, a water-damaged cupped patch | 2 | 0–0.0030 |
| `tile_floor_grimy` | 300 mm ceramic floor squares (kitchen, bathroom): 5 mm dirty grout, grime at the joints, two cracked units and a chipped corner | 1.2 | 0–0.0040 |
<!-- v3-families:end -->
