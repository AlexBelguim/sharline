# Showhome v3 core and extension

The TDM core has four homes in two attached sage/clay blocks, mirrored across the two-lane driveway. The existing Showhome remains unchanged. World metres use X east, Y north, Z up; map origin (330,620,0), glTF Bevy=(x,z,-y), TDM offset=(-330,0,+620).

## 2026-10-11 polish (DIRECTION_LOG 19): an abandoned, contested, finished POI

### Houses (`build_houses.py`)
One home design, authored in a home frame (u = garden facade 0 to driveway facade 10.3, v = outer gable 0 to the party-wall line 12.15) and placed four times; the north homes are mirrored about the party line, the east block about x 370. Each home builds only its own half of the 300 mm party wall, roof, chimney, seam pilaster and downpipe, so nothing is emitted twice at y 645 (the old overlap/z-fight is gone).

- **Ground floor:** rear kitchen-diner across the garden facade (patio doors, L-kitchen with worktops, sink, hob, hood, wall units and a fridge in the party corner); front living room (two front windows, a gable window on the south homes); hall with a straight stair (18 risers, 1.15 m wide, 35°) against the party wall, rising from the front door toward the garden.
- **Upper floor:** a gallery landing round the stair well with a balustrade; a front master bedroom; two rear bedrooms; a bathroom over the front door; a corridor to the gable (north homes: the garage-terrace door; south homes: an ensuite).
- **Partitions:** 120 mm drywall (wallbangable). Outer walls: 300 mm printed concrete.
- **Facades** sit on a 1.2 m panel module: every window and door spans whole panels; sills/heads share one line per floor (GF 0.8/2.4, UF 4.0/5.6, doors 2.4). The fibre-cement panels, the cream string course at the floor line and the box surrounds line up; gable panels continue the module up the triangle. Rounded printed corners, cream barge boards, soffits, fascia, gutters and downpipes.
- **The opposite (east) pair** has the timber front: vertical cedar boards on the upper floor (dark aluminium cover trims on the module joints) and on the entrance bay, and a shared timber porch (posts, slatted roof, planters) over the paired front doors. The west pair keeps cream canopies.
- **Abandoned:** smashed panes with shards (no collision), one cladding panel off per home, torn-down curtains, front doors kicked in or left open, dirty solar modules, a few missing shingles.
- **Glass:** the game treats `glass` volumes as bullet-only, so every intact pane also carries a coincident `player_clip` volume (bullets pass, players do not).
- Furniture and clutter are library props (houses_report `furniture`), placed by build_core; never in front of a window.

### Ground and boundary (`build_core.py`, `gardens.json`)
- Kerbs like the original Showhome: chamfered 1 m units with joints, radiused bellmouth at the drive mouth, dropped kerbs at the garage aprons and the zebra crossing. One edge treatment per boundary (`EDGE_RULES` in build_core / phase1_report).
- Gravel drip strips with steel edging round the houses; flush edging on pavement/lawn and patios; steel edging on beds.
- Markings: double yellow lines, worn centre dashes, give-way lines and triangle, a zebra crossing with beacons, patched and cracked asphalt panels, gullies, manholes. Ground blend masks add weeds along the kerbs, worn lawn edges and gravel spill.
- Boundary hedges overlap at every joint (no gaps); low hedges behind the pickets; framed hedges in the north gardens.
- **TDM boundary (user note 2026-10-11):** four invisible `player_clip` walls just inside the hedge line (west x331.65-331.85, east x408.15-408.35, south y621.85-622.05, north y669.5-669.7 across the roadside hedges and the drive mouth), 60 m tall, overlapping at the corners, mode tdm. **No ceiling.** The six concrete entrance barriers are gone; the closure is the same clip, marked by a painted line, tape posts and cones (none of them stop bullets or grenades). TDM play bounds: [331.85, 622.05, 408.15, 669.5].
- Gardens (gardens.json) each tell a story: SW family (trampoline, slide, paddling pool, washing line, kettle BBQ, patio set), NW gardener (greenhouse, raised beds, brick BBQ, loungers), SE party (raised deck, hot tub under a pergola, swing set), NE neglected (dry lawn, weedy patio, torn trampoline, toys). No paths cut from garden to garden.
- Street dressing: the removal truck and its spilled load, an estate car with its tailgate open, a burnt-out car and an open city car on the cross street, luggage, household barricades, decals (leaves, weeds, oil, tyre marks, cracks, puddles, soot, rust).

## Ownership and files

- kit/houses.glb and kit/ground.glb: fixed architecture/terrain, UVs, per-material meshes and physical material extras.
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

## Rebuild

Blender 5.2 headless: build_library.py --only <ids> (never a full run: it would revert the TRELLIS vehicles), build_garden_life.py, build_houses.py, build_core.py; python verify.py; python deploy.py --core-only; refresh_assembled_collision.py; then `cargo run -p vetf_sim --example build_mode_check -- showhome_v3`, `cargo test -p vetf_sim --lib showhome_v3`, `cargo test -p val_etf --bin val_etf showhome`.
