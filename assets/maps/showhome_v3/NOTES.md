# Showhome v3 core and extension

The TDM core has four homes in two attached sage/clay blocks, mirrored across the two-lane driveway. The existing Showhome remains unchanged. World metres use X east, Y north, Z up; map origin (330,620,0), glTF Bevy=(x,z,-y), TDM offset=(-330,0,+620).

## 2026-10-11 polish (DIRECTION_LOG 19): an abandoned, contested, finished POI

### Houses (`build_houses.py`)
One home design, authored in a home frame (u = garden facade 0 to driveway facade 10.3, v = outer gable 0 to the party-wall line 12.15) and placed four times; the north homes are mirrored about the party line, the east block about x 370. Each home builds only its own half of the 300 mm party wall, roof, chimney, seam pilaster and downpipe, so nothing is emitted twice at y 645 (the old overlap/z-fight is gone).

- **Ground floor:** rear kitchen-diner across the garden facade (patio doors, L-kitchen with worktops, sink, hob, hood, wall units and a fridge in the party corner); front living room (two front windows, a gable window on the south homes); hall with a straight stair (18 risers, 1.15 m wide, 35°) against the party wall, rising from the front door toward the garden.
- **Upper floor:** a gallery landing round the stair well with a balustrade; a front master bedroom; two rear bedrooms; a bathroom over the front door; a corridor to the gable (north homes: the garage-terrace door; south homes: an ensuite).
- **Partitions:** 120 mm drywall (wallbangable). Outer walls: 300 mm printed concrete.
- **Facades** sit on a 1.2 m panel module: every window and door spans whole panels; sills/heads share one line per floor (GF 0.8/2.4, UF 4.0/5.6, doors 2.4). The fibre-cement panels, the cream string course at the floor line and the box surrounds line up; gable panels continue the module up the triangle. Rounded printed corners (the print beads wrap round a 5 cm radius; no coplanar or overlapping faces at a corner), printed-bead UVs continuous in height on every face, cream barge boards, soffits, fascia and half-round gutters.
- **Downpipes (user playtest note):** real round 68 mm pipes standing 35 mm off the wall on band brackets every 1.6 m, a 45-degree swan neck to the gutter outlet, and at the foot a kicked-out shoe over a gully grate (outer corners) or a ground collar (the party seam). The seam pipe belongs to the south home and covers the join between the two homes; the garden divider fences and the front picket stop short of it.
- **The opposite (east) pair** has the timber front: vertical cedar boards on the upper floor (dark aluminium cover trims on the module joints) and on the entrance bay, and a shared timber porch (posts, slatted roof, planters) over the paired front doors. The west pair keeps cream canopies.
- **Abandoned:** smashed panes with shards (no collision), one cladding panel off per home, torn-down curtains, front doors kicked in or left open, dirty solar modules, a few missing shingles.
- **Glass:** the game treats `glass` volumes as bullet-only, so every intact pane also carries a coincident `player_clip` volume (bullets pass, players do not); the smashed panes are the vault routes. The garage-terrace balustrades have no clip: their solid steel handrail stops players. Small clips like these are allowed in the extraction map's Showhome slot (its test only forbids invisible walls taller than a storey or longer than a garage).
- **Furnished and lit (DIRECTION_LOG 21):** living rooms have a sofa, two armchairs, TV unit, coffee table, bookcase (on the hall partition, never in front of a window), a lootable chest of drawers and a rug; kitchens have drawer stacks, worktop clutter (kettle, toaster, chopping board, jars, mugs, dish rack), the rebuilt lootable kitchen island and a dining table with four chairs. Bedrooms keep beds, wardrobes, dressers and nightstands.
- **Fitted kitchens (user playtest note):** `kitchens.json` lays out one L-kitchen per home on a 60 cm grid (party run: blind corner, narrow unit, door unit, loot drawers, hob, drawers, door unit, tall fridge; garden run from the party run's worktop front: door unit, dishwasher, drawers, sink under the window, door unit, drawers, worktop end; wall units 0.54 m above the worktop on the same rhythm with the hood over the hob). Every slot is filled with the furniture agent's kitchen set units (`assets/props/furniture_sets/kitchen_modules.json`): set A in sage_south and clay_north, B (oak) in sage_north, C (slate) in clay_south. Each unit carries its own worktop and plinth, so a run reads as one continuous worktop; the loot unit is the set's `kitchen_drawer` (drawers ajar 4 cm); wall units hang on their back face at 1.45 m above the floor. Unmapped module types fall back to the baked units in `build_houses.kitchen()`. The island is the only free-standing unit. `houses_report.json` `kitchens.slots` lists every slot (type, width, set id, world position, yaw); the units are locked in build mode.
- **Lighting:** pendant fixtures in the living room, kitchen (three), hall, landing and bedrooms, flush discs elsewhere, and a floor lamp in the living room. Six warm point lights per home (living, kitchen, hall, landing, master, floor lamp; 35-60 W, 7 m cutoff) are exported as KHR_lights_punctual in `houses.glb` (RAW units), named `SH3_<home>_Light_<room>_<n>`.
- Furniture and clutter are library props (houses_report `furniture`), placed by build_core.

### Ground and boundary (`build_core.py`, `gardens.json`)
- Kerbs like the original Showhome: chamfered 1 m units with joints, radiused bellmouth at the drive mouth, dropped kerbs at the garage aprons and the zebra crossing. One edge treatment per boundary (`EDGE_RULES` in build_core / phase1_report).
- Gravel drip strips with steel edging round the houses; flush edging on pavement/lawn and patios; steel edging on beds.
- Markings: double yellow lines, worn centre dashes, give-way lines and triangle, a zebra crossing with beacons, patched and cracked asphalt panels, gullies, manholes. Ground blend masks add weeds along the kerbs, worn lawn edges and gravel spill.
- Boundary hedges overlap at every joint (no gaps); low hedges behind the pickets; rose hedge frames in the north gardens and by the SW patio.
- **Lock-up garages (user playtest note):** three 3.3 x 5.6 m lock-ups (`lockup_garage_closed`, `_open`, `_half`) stand side by side at the south end of the drive with their backs on the boundary (y 622.12), doors to the north: a closed blue up-and-over door, an open rust-red one lifted into a canopy with the cream SUV parked nose-in, and a half-open cream one (1.0 m clear under its edge) with boxes inside. The utility poles moved to y 634.6 / 662, clear of the garage fronts. Every placed car is now the SUV (`suv_car` and its colour variants: sage in the sage garage, clay in the clay garage, cream in the lock-up, slate at the user-marked spot on the drive); its tyre contact is at z 0 in the file, so it stands on its floor (lock-up 0.05 m, attached garages 0.03 m) and fits both garage types (2.31 m over the mirrors, 4.40 m long).
- **Side gaps (user playtest note):** the side of each house, between its gable (or garage) and the boundary hedge, is closed a little and differently, on a line 0.25 m behind the drive facade: SW a dark close-boarded fence with a side gate swung open and the bins outside it; NW a timber bin store, an open picket gate and a hedge; SE a bin store against the gable corner and a low hedge with a gap; NE a picket fence with a gate by the garage.
- **TDM boundary (user note 2026-10-11):** four invisible `player_clip` walls just inside the hedge line (west x331.65-331.85, east x408.15-408.35, south y621.85-622.05, north y669.5-669.7 across the roadside hedges and the drive mouth), 60 m tall, overlapping at the corners, mode tdm. **No ceiling.** The six concrete entrance barriers are gone; the closure is the same clip, marked by a painted line, tape posts and cones (none of them stop bullets or grenades). TDM play bounds: [331.85, 622.05, 408.15, 669.5].
- Gardens (gardens.json, DIRECTION_LOG 21) each tell a story: SW play garden (trampoline, swing set, slide, washing line, shed, bike); NW vegetable garden (walk-through greenhouse, raised beds, compost, wheelbarrow, tools, framed hedge with rose frames); SE BBQ garden (raised deck with hot tub under a pergola, patio set, brick and kettle BBQs, gas bottle, parasol, loungers, shed, rose arch); NE overgrown garden (dry lawn, weedy patio with one chair, paddling pool, toys, kid's bike, washing line, a rose-covered arbour, rose hedge frames). No paths cut from garden to garden.
- **Roses:** the props agent's rose props (main cdbc088): `rose_bush`, `rose_bush_large` and `rose_bush_small` at every rose spot, `hedge_frame_roses` for the framed hedges, `trellis_panel_roses` on two garden fences, `rose_arch` in the BBQ garden and the rebuilt `arbour` in the overgrown garden; `rose_blooms_low` stays on the front low hedges. These props carry their own foliage collision, so the promoted-foliage test only requires the FIXED foliage collision to go. The older `rose_blooms_*` and `rose_arbour` props stay in the library, unplaced.
- **Greenhouse:** the vegetable garden's walk-through greenhouse (aluminium apex frame, glass panes with player clips, a sliding door, staging, beds, three panes gone and five cracked) has two foliage-system plant volumes inside, the overgrown left bed and a clump by the grow bag (thin foliage: players brush through).
- Street dressing: the removal truck and its spilled load, an estate car with its tailgate open on the drive, a burnt-out car, an open hatchback and an open microcar on the cross street, luggage, household barricades, decals (leaves, weeds, oil, tyre marks, cracks, puddles, soot, rust). The four abandoned cars are TRELLIS placeholders (`assets/props/vehicles/_trellis`, review sheet `abandoned_cars_sheet.png`) with hand-specified convex hulls: open boots are real pockets, the burnt car's empty window band has no hull.

## 2026-10-13 seam fixes (playtest: see-through cladding, roof edges, gutters, stair well)

The game culls back faces, so a one-sided face seen from behind is a hole. `check_shell_leaks.py` checks the exported
GLBs for that: wherever the collision is solid and a camera can stand in front of it (a flood fill of the reachable
air), rays into the solid must meet a front-facing triangle before they leave it; it also reports flipped faces after
welding. `render_seam_review.py` renders the playtest spots from the game's GLBs with the culling emulated in Cycles
(`--style vibrant` swaps in the vibrant set). Both run headless in Blender; see their docstrings.

- **Cladding joints.** Every fibre-cement field has the dark joint floor 9 mm behind the panel crests (`JD`, v2's
  `C_JOINT` plane that the v3 rebuild had lost) and reveals round the field, so the 14 mm joints read as shadow lines
  instead of slits through the wall. The gable's joint floor runs on behind the eave band and up the triangle to the
  roof's underside, where the printed fill now reaches too (the 3 cm shadow gap looked into the loft). The fallen panel
  shows its membrane in a lined recess.
- **Roof edges.** Closed barge boards from 2 cm over the shingles to 26 cm under the slab, 6 mm proud of the shingle
  ends (the slab's verge edge was open above the old boards: a dashed line from the side); the verge soffit runs into
  the wall; the eave fascia starts inside the board.
- **Gutters and ridge caps.** `sweep_closed` orients every face by the profile's winding; `S.sweep` turned faces "away
  from the centroid", which flipped the inside of the half-round gutter, so from above the game culled it.
- **Stair well.** The last riser up to the landing and the party wall between the two floors close the well (from the
  stair the landing floor was paper-thin with the kitchen showing under it). Interior wall faces are cut per room in
  front of them: a strip under the upper-floor sills that ran across two bedrooms sampled the partition and was dropped.
- **Garages.** Thresholds in the side door and under the shutter; the north gable's ground-floor strip beside the
  garage (which stands 15 cm back) is printed.
- **Chimney.** The half stack's party face is drawn: unseen inside the joined stack, it closes a home standing alone
  (the extension's street homes and the estate's closed homes, see extension/NOTES.md).

Collision is unchanged. Leak rays on the core's walls, slabs and roofs: 440,165 of 27.3 M before, 484 after (rays
that meet a shingle course's edge exactly, and the ends of the rounded corners: sub-millimetre). Flipped faces: the
gutters' and ridge caps' are gone; the curtains and glass shards are two-faced on purpose.

## Ownership and files

- kit/houses.glb and kit/ground.glb: fixed architecture/terrain, UVs, per-material meshes and physical material extras.
  The soil pad round the core's hedges (x 290..450, y 600..671 outside the core) is its own mesh, `SH3_FarField_soil`
  (build_core.py; `split_far_field.py` patches an existing GLB): the extraction map hides it like the extension's
  `EXT_FarField_*` backdrop, so its terrain and the estate's gardens are the ground there (estate V2).
- collision.json: fixed convex collision only, world design axes, inside dot(n,p)<=d.
- kit/ground_steps.json: kerbs and decks included in collision.json; do not add them twice.
- kit/foliage.json: volumes for the game's bushes/hedges; FOL meshes are preview silhouettes, not final leaves.
- placements.ron: user-owned, preserved (it still lists the old clips and ceiling until the user accepts the proposals). New changes are in placements.proposed.ron and placements.generated.json; deployment names the JSON placements.reference.json, which the game loads when no placements.editor.ron exists.
- assets/props/catalog.json: reusable props, GLB/LOD1, real size, physical materials, convex collision and openable pivots.
- QA.json and phase1_report.json: measured export and alignment checks.
- extension/: separately loadable surrounding residential/worksite kit (another owner). `deploy.py --core-only` keeps the staged extension section of the map manifest.

## Collision and containers

Interior partitions are 120 mm drywall, printed outer walls concrete, cladding cladding, glass 15 mm glass plus a player clip, shutters 10-15 mm sheet_metal. Garage shutter clearance 1.1 m is intentionally slide-only. Follow convex planes for entry/exit thickness rather than AABB depth. Moving collision follows its OPEN parent. Prop instance hulls are rebuilt at world coordinates; build_core/refresh merge points under 1.8 mm and dissolve coplanar triangles so float32 slivers cannot break the convexity checks.

Containers keep OPEN_DOOR/OPEN_DRAWER/OPEN_LID pivots, axis/limits, closed locations and LOOT_SLOT empties. Lootable containers preview ajar; decor containers closed.

## Ground contract and textures

COLOR_0 is independent linear RGBA masks, not albedo or opacity: R=worn_dirt, G=gravel, B=grass_verge_weeds (hard/lawn) or wet worksite_mud_tracks (earth), A=construction_sand (hard) or mud_tracks (lawn/earth). Blend sequentially R,G,B,A:

    d=m+0.18*(H1-H0)/0.020
    t=clamp((d-0.25)/0.50,0,1)
    w=t*t*(3-2*t); force w=0 for m<=0, w=1 for m>=1
    mix albedo,height,ORM by w; normalize mixed world-space normals

Contrast 2.0; macro multiplier 1+0.12*(macro_ground(worldXY/32)-0.5). ground_blend_contract.json is authoritative.

Textures: the Krea2-painted v2 library plus the 2026-10-11 families (`textures/v2/_src/build_v3_families.py`): six woods (decking, fence boards, cedar cladding, shed shiplap, rough sleeper, worn white paint), asphalt_aged, paving_slabs_weedy, roof_shingle_abandoned, printed_concrete_weathered, plaster_interior_stained, floor_oak_worn, tile_floor_grimy. The ground arrays (`game/assets/maps/showhome/ground_arrays`, `pack_ground_arrays.py`) keep their original 39 layers and append only asphalt_aged and paving_slabs_weedy.

## Look development

Sun azimuth188/elevation54, linear RGB(1,.84,.66); fog80-420m, sRGB(.66,.76,.86). `render_review.py` renders the same named eye-level cameras for before/after sheets (interior shots +1.3 stops: the game lights interiors with the unoccluded sky ambient).

## Ownership of shared props

`build_library.py` (and `build_garden_life.py` through it) never writes the props the props agent owns since 2026-10-11 (`OWNED_ELSEWHERE`: heat pump, pergola, hedge frames, raised beds, utility poles and pylon, arbour, loot boxes, bags, office chair; the furniture agent's bed, bookcase, dining table, dresser, nightstand and wardrobe), even on a full run.

## Rebuild

Blender 5.2 headless: build_library.py --only <ids> (never a full run: it would revert the TRELLIS vehicles), build_garden_life.py, build_houses.py, build_core.py; python verify.py; python deploy.py --core-only; refresh_assembled_collision.py; then `cargo run -p vetf_sim --example build_mode_check -- showhome_v3`, `cargo test -p vetf_sim --lib showhome_v3`, `cargo test -p val_etf --bin val_etf showhome`.
