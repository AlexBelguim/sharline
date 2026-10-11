# Prop library audit (2026-10-10)

The art lead checked every prop in the catalog (`game/assets/props/catalog.json`) for build errors, function and
style. The yardstick was the ammo can the user approved (`assets/props/ammocan`). Problems were then fixed in the
builder scripts. The user's complaints set the priorities:
- "a lot of the current props have gaps";
- "the cars and semi look bad";
- "some are just too low quality, like the hot tub".

**Scope.** The catalog holds 106 props, and all of them are procedural. The TRELLIS armchair and duffel tests and the
ammo can reference are not in the catalog. There is no semi in the catalog: the long `moving_truck` box truck is the
big truck the maps use, so it was treated as the semi.

## Summary

| verdict (before) | props | changed in this pass | still open |
|---|---|---|---|
| OK | 36 | 0 | 0 |
| FIX | 47 | 47: all fixed (the kerb pod by replacement) | small notes only |
| REBUILD | 23 | 11: hot_tub, sofa and ammo_box rebuilt, city_car and moving_truck replaced, bags and fence z-fight fixed | 12, listed below with plans; **all rebuilt in the second pass (2026-10-11, below)** |

- **Automatic flags** (`tools/prop_audit.py`): 192 before, 101 after. Props with no flag at all went from 29 to 46.
  Most of the flags that remain are by design (see "Reading the flags").
- **Map data still validates.** `cargo run -p vetf_sim --example build_mode_check -- showhome_v3` reports
  `"valid": true`: 106 catalog props, 371 instances and 3,318 prop collision volumes (after the long truck,
  2026-10-11). All 303 `vetf_sim` tests pass.
  `collision_assembled_qa.json` was regenerated for the new prop collision (`refresh_assembled_collision.py`).
- **Per prop:** verdict, problems, changes and what is open are in [`PROPS_TABLE.md`](PROPS_TABLE.md), generated from
  `verdicts.json`.
- **Sheets:**
  - [`OVERVIEW.jpg`](OVERVIEW.jpg): before, with a verdict colour bar on each prop (green OK, orange FIX, red REBUILD);
  - [`OVERVIEW_after.jpg`](OVERVIEW_after.jpg): after;
  - `sheets/<category>/<id>.jpg`: 4 angles, a close-up of the worst joint and the automatic flags;
  - `before_after/<id>.jpg`: each of the 59 changed props (for the 18 props of the second pass: before = the state
    after the first pass, after = the rebuild);
  - `sheets_after/<category>/<id>.jpg`: the 18 rebuilds of the second pass, with their flags after.

## Worst offenders, worst first

1. **city_car.** A 1,028-triangle box with a glass band that reads as a bus. It is placed 4 times. Now replaced by a
   TRELLIS car.
2. **hot_tub.** A closed cover slab with no depth. It is placed 3 times. Now rebuilt.
3. **Doors that swing into the cabinet.** The kitchen base, kitchen wall and wardrobe doors swung into the carcass
   when ajar, and both doors were hinged on the left. These are lootables placed 18 times. Every door now overlays the
   front and opens outward.
4. **Seven chests and cases with hovering lids.** The ammo box, gang box, metal crate, toolbox and weapon case lids
   sat 42 mm above the walls; the ammo crate and weapon crate lids 16 mm. That left a slit all round, and the lid and
   handle touched nothing.
5. **tower_crane.** The whole lattice was inside out: 77 % of outside views saw back faces.
6. **sofa.** A box with three moving cartons on its seat. It is placed 7 times. Now rebuilt.
7. **moving_truck.** 30 % of its visible surface z-fought, and its thin-plate collision missed 27 % of the art. Now
   replaced by a TRELLIS truck at the old 10.5 m length.
8. **box_stack and box_medium_open.** 29 % z-fighting, and see-through flaps (21 % back faces).
9. **Floating drawer boxes.** In the dresser, nightstand, kitchen drawer unit and garage cabinet, the drawer boxes
   floated 4 cm behind their fronts.
10. **Floating props.**
    - The bed frame floated 9 cm with no legs.
    - Every bookcase book hovered 9 mm above its shelf.
    - The dining-table legs stopped 17 mm short of the top.
    - The scaffold uprights hovered over their base plates, and the ladder floated.
    - The pallets floated 4 cm, the rebar 5 cm, and the privacy boards hung 1 cm off their rails.
11. **Shed, gates and doors.** The shed's open gables were see-through and one roof slab floated 5 cm. Gates, the
    greenhouse door and the site-office and toilet doors pivoted inside their frames.

## Rebuilds done

- **hot_tub.** An open acrylic spa:
  - a recessed basin with an inner wall, a seat ledge on all four sides and a footwell;
  - a translucent water surface 12 cm under a thick cream rim;
  - a stained-wood skirt on a dark plinth, head pillows and jets;
  - the same 2.5 m footprint, 0.98 m tall;
  - collision: rim walls with rounded corners, seats and floor, plus a bullet-only water volume.
- **sofa.** Rolled arms, a back frame, three seat and three back cushions, legs and a clay accent pillow. Same
  2.5 x 0.9 m footprint.
- **ammo_box.** The approved ammo can, made lootable:
  - its geometry and textures, with OPEN_LID_0 on the end hinge, cracked 8°;
  - LOOT_SLOT_0 inside and sheet-metal collision;
  - built by `assets/props/containers/ammo_box/build_ammo_box.py`.

## Vehicles: the TRELLIS-first route

**Pipeline.**
- **Input images:** Krea2 Turbo with no LoRA, 1024², using the trellis2 test's style suffix and a front three-quarter
  view. Two seeds per vehicle; the picks are in `assets/props/vehicles/_trellis/inputs`.
- **TRELLIS.2:** 700k faces, a 2048 texture atlas, seed 42, and **upsample 1024 instead of 1536**. ComfyUI crashed out
  of VRAM at 1536 while the game and a second TRELLIS user shared the GPU. Times: car 353 s, truck 103 s, pod 845 s.
- **Game budget** (`process_vehicle.py`):
  - an exterior cull, then a collapse to 12k / 15k / 8.3k triangles;
  - Smart UV, then a rebake of the base colour (the truck at 4096, as JPEG) and a tangent normal map;
  - style-guide roughness 0.55 and metal 0;
  - 2–4 convex hulls each (the long truck has 4).
- `run_all.sh` lists every step.

| | procedural (before) | TRELLIS (now in the catalog) |
|---|---|---|
| city_car | 1,028 tris, a box with a glass band, reads as a bus, 67 thin-plate volumes | 12k tris, a chunky 1.9 x 3.16 x 1.52 m city microcar, 2 hulls. Clearly better |
| moving_truck | 11.7k tris, a clean but blocky cab-over mover, 30 % z-fight, 2.51 x 10.52 x 3.2 m | 15k tris, a three-axle cab-over box truck in clean flat paint, 2.29 x 10.52 x 3.19 m (2.74 m over the mirrors) on the old footprint, 4 hulls. Reads much better as a truck (see "The long truck" below) |
| kerb_pod | 6.8k tris, a rounded box | 8.3k tris, a delivery pod with a locker grid and roof sensor, 1.9 x 3.2 x 2.65 m |

**Honest verdict.**
- TRELLIS beats all three procedural vehicles at playing distance, so they are now in the catalog under the same ids.
  The procedural sources stay in `assets/maps/showhome/build_props.py`.
- The known weaknesses are real:
  - edges are softened;
  - the first truck's box rear carried painted grime and rust; the long truck's reference asked for clean flat paint,
    and only a few soft smudges remain at the cab corners;
  - the pod has a few jagged bake edges at the windscreen;
  - decimation leaves small trim islands, which the contact check reports as "floating".
- Per DIRECTION_LOG 11, these are placeholder-grade. A flat-albedo Krea2 input or a paint-over would raise them.

**Side effects.**
- **New facing.** The vehicles now face −Y (the style guide). The old ones faced +Y, so the 4 placed cars and the
  placed trucks now face the other way, on the same footprint. Turn them in the builder if the old facing mattered.
- **Truck length.** The first TRELLIS truck was 6.4 m, 4.1 m shorter than the old mover. The long truck below
  restores the 10.52 m length and the exact old footprint.
- **Blue car variant.** `showhome_kit.rs` paints the blue city-car variant by recolouring `M_CarSilver`, which the new
  car does not have. No placement uses the blue variant today; it needs a game-side mask if it comes back.

### The long truck (2026-10-11)

The user: the TRELLIS truck "is 6.4 m but the old one was 10.5 m, so it gives less cover". The first reference was a
front three-quarter view, and TRELLIS foreshortened the length (fit by its 2.5 m width it came out 6.4 m long).
- **Multi-image input is not available.** The installed `Trellis2Conditioning` node takes one image. A batch of images
  is encoded as separate conditionings, not fused views, so the fix had to be a better single reference.
- **References.** Krea2 Turbo, no LoRA, the same style suffix, in wide frames (1344x768, 1536x640, 1728x576). Four
  prompt rounds, 45 images (`truck_long_a` to `truck_long_f` in `gen_inputs.py`): three axles, the box about three
  times the cab, clean paint with no grime or rust. Krea2 keeps real truck proportions: no image reached the asked
  3.3–3.6 : 1 length:height (the best was 2.7 : 1, most were 2.0–2.4). So the candidates were judged by their 3D
  result instead.
- **TRELLIS.2.** The game was not running and VRAM was free, so the full template quality was used: upsample 1536,
  4096 atlas, 700k faces. One job at a time under `gpu_busy`. Seven runs:
  - near eye-level side views gave the right length but a body 2.4–2.7 m wide and 3.3–4.0 m tall at 10.5 m;
  - a high side three-quarter view that shows the box roof gave TRELLIS the width. `truck_long_f` seed 11 came out
    10.52 x 2.29 x 3.19 m (2.74 m over the wing mirrors), length:height 3.30, almost exactly the old mover's
    2.51 x 10.52 x 3.2 m.
- **Fit.** Scaled uniformly (no stretch) to 10.52 m and moved onto the old mover's footprint (AABB y −4.0 to 6.52),
  so every placement in the core map and the worksite extension keeps its spot. 15k triangles, 4096 base colour,
  style-guide roughness. Four convex hulls along the length: the cab (metal_heavy, wing mirrors left out), the chassis
  band under the box (metal_heavy) and the cargo box in two halves (sheet_metal).
- **Checks.** `build_mode_check` is valid, `collision_assembled_qa.json` is regenerated, and all 303 `vetf_sim` tests
  pass, the 39 map tests among them.
- **Sheet:** [`before_after/moving_truck_long.jpg`](before_after/moving_truck_long.jpg). It shows the old 10.5 m
  procedural truck, the 6.4 m first pass and the new truck at the same scale beside a 1.8 m figure, plus the new
  truck's audit views and its reference. The picked reference is
  `assets/props/vehicles/_trellis/inputs/PICK_moving_truck_long_f_s11.png`.

## Second pass (2026-10-11): the open REBUILD list, rebuilt

All 18 props of the list below are rebuilt under the same ids and catalog fields, with glb, lod1 and collision
re-exported and staged into `game/assets`. Per-prop details are in [`PROPS_TABLE.md`](PROPS_TABLE.md); sheets are in
`sheets_after/` and `before_after/`.

- **16 procedural props** come from a new builder, `assets/props/rebuilds/build_rebuilds.py`, in the v3 kit's look
  and with DIRECTION_LOG 19's abandoned dressing. `import_legacy_props.py` now skips them. The old builders in
  `assets/maps/showhome/build_props.py` stay as they were, because the old Showhome map still draws them.
  - parcel_hub, shed_clay and shed_sage: real buildings (doors left open, a hatch, lockers, windows, gables).
  - kitchen_island, workbench, garage_shelving, model_table, armchair_boxed: real furniture.
  - chest_of_drawers: four real drawers, lootable like the dresser. It moved to category `containers`
    (`props/containers/chest_of_drawers`), so build mode closes it when it is decor.
  - bin_store, rain_tank, shuttle_stop: real utilities.
  - The four picket fences: open and thin, in the picket_panel style, now along X.
- **The two bags** are TRELLIS.2 bases:
  - original Krea2 concepts, `assets/props/containers/_trellis/` (`gen_inputs.py`, `inputs/PICK_*.png`,
    `run_all.sh`);
  - processed by `bag_common.py`: a voxel remesh first (it fixes TRELLIS's double sheets, which collapse into
    flipped faces at a small budget), then a collapse, a CPU rebake and a plane cut. The lid or top panel becomes
    `OPEN_LID_Flap`, hinged on its back edge and exported half open, with a lined cavity and `LOOT_SLOT_0`;
  - built by `build_backpack.py` and `build_duffel_bag.py` in their folders.
- **Automatic flags** on these 18 props went from 8 to 22. The old blocks were plain boxes. The new props have
  real joinery and gaps, so most of their flags are the informational SEAMS (bar-pull clearance, slat and shelf
  gaps) and PIERCE (seated roofs, rails through posts). The remaining real notes:
  - backpack: the audit reports a 17 mm lid overlap at the strap junction. A ray-parity check finds no overlap
    closed and at most 3 mm fully open, so this is the nearest-face test misreading the junction.
  - duffel_bag: 0.4% back faces where the cut meets the handle roots.
  - kitchen_island: HIDDEN (the dark core that makes the door reveals read).
- **Facing.** The rebuilt buildings and furniture face −Y and pivot on the base centre. The fences run along X. None of
  these 18 props are placed in a map, so no placement changes.
- **Map data.** `build_mode_check showhome_v3` is still valid: 106 props, 371 instances, unchanged prop collision. The
  `vetf_sim` showhome_v3 tests and the closed-decor container test (which uses the backpack) pass.

## Round 2 (2026-10-11): loot boxes, playground, garden, street

36 props from a sibling builder, `assets/props/rebuilds/build_round2.py` (it reuses `build_rebuilds.py`'s helpers).
15 are rebuilt under their ids and catalog fields; 21 are new ids. All have glb, lod1, collision.json, metadata and
QA, and are staged into `game/assets`. Rows are in [`PROPS_TABLE.md`](PROPS_TABLE.md) (new ids have the verdict
NEW); every prop has a sheet in `sheets_after/<category>/`, and the 15 rebuilt ones also have `before_after/<id>.jpg`.

- **Loot boxes** (`containers`, at the ammo-can bar, 03_LOOT_CONTAINERS): ammo_crate, weapon_crate, weapon_case,
  toolbox, gang_box, metal_crate, garage_cabinet and the new tool_chest. Lids are cracked 7-8 deg on their real
  hinge line (`OPEN_LID_*`, axis X, ajar negative), drawers are out 3-5 cm (`OPEN_DRAWER_n`), and every `LOOT_SLOT_n`
  sits in a real cavity. Every openable has its own `COL_`. Colour codes: ammo is olive steel or olive wood with a
  yellow band and no stencils, weapons are the long case and the long crate, tools are red or charcoal.
  tool_chest: a top lid (`OPEN_LID_0`, `LOOT_SLOT_4`) and four drawers (`OPEN_DRAWER_0-3`, `LOOT_SLOT_0-3`) on casters.
- **Playground** (`garden`, tag `playground`): playground_set rebuilt (a seat hanging by one chain, a slide tower);
  new see_saw, roundabout, spring_rider (pony) and spring_rider_car, climbing_dome, monkey_bars, basket_swing,
  sandpit (sleeper edge, sand, a bucket on its side), play_tower (tower, slide, net), safety_tiles_2m (walkable, one
  tile missing, one lifted). They are abandoned: faded sage, clay and ochre, leaf litter, one ear or rung missing.
- **Garden** (`garden`): raised_planter and raised_green_bed rebuilt; new raised_bed_sleeper, raised_bed_steel
  (corten) and raised_bed_brick (real brick courses). All have a soil surface (`soil_top_m` in the catalog) and
  overgrown planting as `FOL_bush_*` volumes. Roses: rose_bush_small, rose_bush, rose_bush_large, rose_arch,
  trellis_panel_roses and hedge_frame_roses (the rose hedge on the frame). hedge_frame, pergola and arbour are at the
  bar; arbour is now an open walk with a bench instead of a solid vine block.
- **Street** (`utilities`): utility_pole (concrete, crossarm, four pin insulators, fuse box, step bolts, footing),
  the new utility_pole_transformer (a transformer can and a guy stay) and utility_pylon (the zipline pylon: service
  pad at Z 4.0, anchor at +X Z 6.3).

**Contracts kept:**
- Placed props keep their footprint and pivot: garage_cabinet, hedge_frame, pergola, raised_planter and utility_pole
  are in Showhome v3, and `refresh_assembled_collision.py` has been re-run (3240 assembled volumes).
- Wire ends: the core map's baked wires end at the pole's top centre, Z 6.4. The top insulator's groove is there
  (`POLE_SOCKET_Wire_Top`); the crossarm pins are `POLE_SOCKET_Wire_0-3` for future spans. The pylon's zipline
  anchor is `POLE_SOCKET_Zipline` at (+X, Z 6.3), the old layout.
- Foliage: `FOL_<kind>_<name>` meshes use `M_V3_FoliageProxy*` materials (the hedge-leaf texture, so the proxy reads
  in renders); the game dresses them as it does hedges. Catalog entries list them in `foliage_volumes`. Bed plants
  and the pergola's climber have **no** collision. A placed prop must not add foliage-phys collision outside the
  foliage layer (the `vetf_sim` test `promoted_fixed_foliage_can_be_moved_or_deleted_without_phantom_collision`).
  The free-standing rose bushes, the arch, the trellis, hedge_frame_roses and the arbour do have foliage collision; none
  is placed yet, so a map that places them should check that test.

**Flags.** The 15 rebuilt props went from 9 flags to 25. Across all 36 there are 74, nearly all informational:
SEAMS (lid and drawer reveals, slat gaps), PIERCE (rails through posts, roses into leaf volumes) and COLLISION
SMALLER (leaves, chains, ropes and thin parts with no collision). COLLISION GAPS on the five raised beds and the
pergola are the plants without collision, on purpose.

**heat_pump** (after the user's playtest: a flat white box with a painted fan circle and louvres) is rebuilt in the
same builder under its id and 2.0 x 1.0 x 1.2 m footprint. It has a recessed round grille with real rings and spokes
over a shroud, with the fan, hub and motor bracket behind it. The back has the coil behind a wire guard, the sides
deep louvres, and the front a service panel with screws. It stands on a slab with pads and rails, and brass valves
feed the line set into a wall collar at the back. Leaves are caught in the grille, and dirt streaks run down the
front. The four placed heat pumps keep their positions; `build_library.py main` would still overwrite it from the
old Showhome kit (`models`). Sheet: [`before_after/heat_pump.jpg`](before_after/heat_pump.jpg).

**Things to know:**
- `extension/build_communal_props.py` still builds playground_set and raised_green_bed. Re-running it would
  overwrite these versions; it should skip them as `import_legacy_props.py` does.
- `build_library.py main` would overwrite backpack and duffel_bag (round 1), as before.
- Checks: `build_mode_check showhome_v3` is valid (127 catalog props, 371 instances); the `vetf_sim` showhome_v3
  tests and the closed-decor container test pass.

## Round 3 (2026-10-11): props for the extraction map

The list, with ids, places, priorities and loot, is [`ROUND3_LIST.md`](ROUND3_LIST.md). The builder is
`assets/props/rebuilds/build_round3.py`. Each batch is committed on its own, with sheets in
`sheets_after/<category>/` and rows in `PROPS_TABLE.md` (verdict NEW). All round-3 props carry the tag
`extraction`, and wall-hung ones carry `mount: wall` (back face on Y = 0).

- **Batch 1, office and IT (16 props):**
  - lootable (`containers`): filing_cabinet_2, filing_cabinet_4, office_desk, office_desk_l, pc_tower,
    server_rack_open, network_cabinet, locker_bank, key_cabinet, first_aid_cabinet, floor_safe;
  - decor (`furniture`): office_pc, server_rack, printer_copier, water_cooler, office_chair.

  Container types follow 03_LOOT_CONTAINERS: `filing_cabinet`, `pc_case`, `electrical_box`, `site_locker`,
  `medical` and `safe`. Doors are ajar 10-15 deg on their real hinge (lockers on the front edge so neighbours never
  collide), and drawers are out 3-5 cm. Every openable has its `COL_`, and every `LOOT_SLOT_n` sits in a real
  cavity.

## Furniture sets (2026-10-11)

101 props from `assets/props/furniture_sets/` (one parametric builder, three styles), at the second-pass bar. Sheets are
in [`sets/`](sets/): per set a lineup, an L kitchen run, a bedroom, living and dining, and every piece with its triangles
and lootable parts; the shared bathroom; the light fixtures lit; the nine upgraded set-A ids before and after.

- **Set A "sage modern"** (plain ids) brings `kitchen_base`, `kitchen_wall`, `kitchen_drawer`, `dining_table`, `bed`,
  `bookcase`, `wardrobe`, `nightstand` and `dresser` up to the bar with the same ids, OPEN_* parts and loot slots. Set
  B "warm oak" (`*_oak`) and set C "slate loft" (`*_slate`) complete the kitchens, dining, living and bedrooms. The
  bathroom and the 17 light fixtures are shared (lamps have per-set colour variants).
- **Kitchens** use the Showhome v3 fitted-kitchen grid (`kitchens.json` on the core map branch), so they swap into its
  slots 1:1; `furniture_sets/kitchen_modules.json` maps each module type to the set ids.
- **Lights:** each fixture carries a KHR_lights_punctual point light `LIGHT_0` (warm, ranged, no shadows) and an
  emissive bulb, diffuser or shade.
- **The audit** (`prop_audit.py` now knows ceiling mounts, rugs, the `lighting` category and checks fixtures for a light):
  every real flag is fixed. What remains is by design: SEAMS on 84 props (the bar-pull clearance, the gaps of ajar doors
  and drawers, shaker-frame reveals), PIERCE on 37 (joinery, cloth on cloth, plates in racks, hangers in garments),
  HIDDEN on 8 (crockery and clothes inside closed units, hood undersides that only a camera below would see) and
  UNDER-DETAILED on the three 18 mm worktop end panels.
- **Map data.** `build_mode_check showhome_v3` is valid (198 catalog props), `collision_assembled_qa.json` is regenerated
  for the placed set-A ids, and the `vetf_sim` maps (39) and build_mode (18) tests pass.

- **Batch 2, power (4 props, decor, new category `industrial`):** generator_site (a towable generator on a trailer,
  its service door hanging open on the engine), generator_standby (a 6 m containerised set with real corrugation and a
  roof silencer), fuel_tank_bunded (its dispenser cabinet open, the hose trailing to a nozzle in a stain) and
  jerry_cans. Doors on decor props hang wide open, never 10-15 deg, so they do not read as lootable.

- **Batch 3, farm and industrial (8 props):** new category `farm` with grain_silo (the farm landmark, 9 x 19 m),
  feed_silo, hay_bale_round, hay_bale_stack and water_trough; in `industrial`, ibc_tank and drum_cluster. oil_drum is
  a lootable `barrel` (`containers`): its lid is cracked on the back rim. Hay bales collide as `soil`, so they are
  solid field cover and add no foliage collision.

- **Batch 4, street (8 props, `utilities` with the tag `street`):** fire_hydrant, bollard_steel, bollard_concrete,
  street_lamp, street_lamp_double, litter_bin, bike_rack, and the lootable wheelie_bin_lootable (`barrel`, `containers`, lid
  cracked on its back hinge).

- **Batch 5, junk (6 props, new category `junk`):** bin_bag_heap, flytip_pile, skip (the builders' skip; the container
  park's 6 m roll-off skips come in batch 10), scrap_heap and tyre_stack, plus the lootable dumpster (`barrel`, split
  lid cracked). The bags are procedural soft bodies, not TRELLIS.

- **Batch 6, forest (6 props):** foresters_hut (`buildings`: an enterable log cabin, procedural, with the door open,
  windows, a porch and an empty plank floor), and in the new category `forest`: hunting_stand (a walkable high seat),
  woodpile, log_stack and log_pile_small. There is also a lootable cool_box (the brief's `cooler`) for the hut.

- **Batch 7, building materials (8 props, `worksite`, tag `building_materials`):** block_pallet, timber_stack,
  plasterboard_stack, insulation_rolls, pipe_stack, concrete_pipe (crawl-through: its collision is a ring of slabs),
  cable_drum and tarped_stack. brick_pallet is dropped: the worksite agent already made `brick_pallet` and
  `brick_pallet_used`.

- **Batch 8, gas station (11 props, tag `gas_station`):**
  - `utilities`: fuel_pump, pump_island (hard cover), price_pylon (the 12 m landmark), air_water_stand, and the canopy
    kit. The kit is canopy_column plus three 8 x 10 m deck modules with a walkable top at 5 m: canopy_bay (inner),
    canopy_bay_edge (fascia on one side) and canopy_bay_corner (fascia on two). The layout's 32 x 20 m canopy is 4 x 2
    modules. The modules sit on the columns, so the audit calls them floating when they are on their own.
  - `furniture`: shop_shelf.
  - Lootable: shop_counter (the till's cash drawer, new type `cash_register`) and drinks_fridge (door ajar, new type
    `fridge`). 03_LOOT_CONTAINERS names both as examples of extra types.

- **Batch 9, treatment plant (7 props):**
  - `fences`: railing_2m and railing_corner (tile every 2 m), and palisade_fence_panel (2.4 m, tiles every 2.75 m; also
    for the self-storage and substation fences).
  - `industrial`: pipe_run_6m, pipe_elbow and pipe_valve, all at a 0.8 m centre height, so they join flange to flange.
  - Lootable: control_cabinet (`electrical_box`, its door ajar on breakers).

- **Batch 10, container park (11 props, tag `container_park`):**
  - `junk`: the 6 m roll-off skip, empty (rolloff_skip) and filled by type: rolloff_skip_rubble, _wood, _green and
    _metal. The rim is at 2.4 m, so a skip set against the 2.5 m deck sits just under its edge.
  - `utilities`: bottle_bank, textile_bank, boom_barrier.
  - `industrial`: hazmat_cage.
  - `buildings`: guard_hut (enterable).
  - Lootable: ewaste_cage (`pc_case`, the e-waste shed's L3 pocket). crt_tv is dropped because the core agent's
    `tv_old` exists.

- **Batch 11, substation (5 props, tag `substation`):**
  - `industrial`: power_transformer (`metal_heavy` cover), substation_gantry (12 m lattice) and isolator_switch.
  - `fences`: substation_fence_panel (chain link with barbed wire, tiles every 3 m).
  - `buildings`: control_kiosk (enterable). The X4 breaker stays a map object.

- **Batch 12, self-storage (4 props, `buildings`, tag `self_storage`):**
  - roller_door, and roller_door_ajar with its dark unit volume, cartons and walls. The loot goes in the unit as a map
    loot spot, so the door itself is not a container.
  - roller_door_strip: five units between pilasters under a fascia and gutter.
  - wall_ladder: a caged ladder to the 3 m roofs.

- **Batch 13, highway (7 props, tag `highway`):**
  - `utilities`: median_barrier (cover), guardrail (tiles every 4 m) and sign_gantry (a 36 m landmark with blank
    panels).
  - Blank road signs: road_sign_round, road_sign_triangle and road_sign_direction. These three ids replace the list's
    single road_sign_post.
  - `fences`: highway_fence (tiles every 4 m).
  - The stalled cars and the lorry stay with the vehicle agent.

- **Batch 14, camps and squatters (22 props, new category `camp`):**
  - Camp life: tents (pitched and collapsed), tarp_lean_to, cardboard_shelter, sleeping_bag_pile, mattress_dirty,
    fire_barrel, camp_stove, cooking_pot_rack, crate_table, camp_sofa_wrecked, laundry_line_camp, generator_camp,
    string_lights. The trolleys (standing and tipped) are in `junk`.
  - Raider camp: barricade_car_doors, barricade_sheet_metal, barricade_pallet_wall and spikes_tyre_wall are full
    cover, with one solid volume matching each wall (`metal_heavy`, `wood_thick` or `soil`). watchtower_scrap is
    climbable. loot_stash_tarped is lootable (`hidden_stash`).
  - Lights: fire_barrel, cooking_pot_rack and string_lights glow (emissive materials). They also carry `LIGHT_*`
    empties with `light_color`, `light_intensity`, `light_radius` and `light_flicker`, so the game can add warm
    flickering point lights later. No glTF light is exported now, to keep props cheap.

- **Batch 15, looted car dressing (6 props, `junk`, tag `car_parts`):** car_door_loose, car_bonnet_loose,
  car_wheel_loose, car_seat_loose, broken_glass_scatter (flat, with a thin walkable collision) and car_on_blocks_kit
  (block stacks at 0.4 m for a wheel-less car, plus a jack). They are kit-bash pieces for the TRELLIS cars; the burnt
  car is the core agent's `burnt_car`.

- **Batch 16, self-storage follow-ups (from the playtest):**
  - Roll-up doors: `roller_door`, `roller_door_ajar` and `roller_door_strip` rendered off-white, because their tint
    (linear 0.22, 0.40, 0.38 over a white paint texture) was too pale. The slats and the strip's fascia now use the
    self-storage kit's own paint texture, `storage_teal_metal.png` with its normal map, at factor 1, so they match
    the kit doors. Two colour variants are the same texture recoloured, with the chips and rust kept
    (`assets/props/rebuilds/textures/roller_paint_*.png`): `roller_door_orange` (its padlock cut and dropped) and
    `roller_door_blue`.
  - Wall ladder: `wall_ladder` carried its stiles 1.1 m above the roof edge into grab hoops, which blocked the
    mantle onto the roof. The stile tops now bend back into the wall on bolted brackets just under the roof edge,
    the cage runs from 2.0 to 2.9 m, and the mesh and its walkable ladder collision both end at Z = 3.0, level with
    the roof. The self-storage site builds its own ladder (`assets/maps/extraction/src/storage.py`), so its
    placements are not affected.
  - Storage yard stand-ins (`industrial`, tags `self_storage` and `warehouse`, decor): `cage_trolley` is a roll
    cage on castors with mesh sides and back, its shelf folded up, cartons on the deck, a loose load strap and torn
    stretch wrap. It is separate from the lootable `ewaste_cage`. `pallet_truck` is a hand pallet truck with channel
    forks, rollers, a pump on a steering turntable and a loop-grip tiller dropped back, with paint scraped off the
    fork tops. Both are convex boxes for collision; the cartons carry their own.
  - `camper_van` (`vehicles`, tags `self_storage` and `extraction`): a TRELLIS.2 placeholder like the vehicle set,
    for the RV bays where a box truck stands in now. The Krea2 reference uses the vehicle set's EV/TOY/DARK wording
    (`assets/props/rebuilds/_trellis/gen_camper.py`, which also lists the exact steps). The pick is s23, because s11
    and s51 had an emblem on the nose (`vehicles/camper_van_refs.jpg`). The model went through TRELLIS.2 at upsample
    1536, then `process_vehicle.py` (13k triangles, a 4k CPU rebake, car-mode collision with two hulls). It is
    fitted to 3.1 m high, 2.34 x 4.58 m, because fitting it to a 5.4 m length made it 3.66 m tall. The audit flags
    13 tiny loose TRELLIS fragments (FLOATING), like the other TRELLIS vehicles.

- **Batch 17, extraction fill farm props (DIRECTION_LOG 26):** the props ordered for the fill; the terrain
  agent swaps them in for its stand-ins.
  - `beehive` (`farm`, tag `apiary`): a wooden hive of original design on a timber stand. It has a floor with a
    landing board and an entrance slot, a blue brood box and two supers (cream and green, worn painted wood) with
    hand-hold recesses, a crown board, and a roof with a galvanised cap, moss and a concrete block on top.
  - `beehive_row`: four of those hives on two timber rails over concrete blocks, each a different height and
    colour. One roof sits askew; one hive has lost its roof, so its frame top bars and old comb show, and that
    roof leans against the rail.
  - `silage_bale_wrapped`: a round silage bale in black film, lying on its side. The film bands show as a star
    on each end and laps round the barrel. A ragged rip shows the silage, with the torn film peeled down below
    it and two pecked holes.
  - `silage_bale_stack`: wrapped bales stored on end in black and green, two rows of three with the back row
    two high (about 2.4 m, field cover). An old tyre sits on a top bale, and one top bale has fallen and lies
    torn at the end. The bales are a lighter version of the single one, to stay under 8k triangles.
  - `bale_trailer`: a flatbed bale trailer for the tractor. It has a 6 m timber deck (one board missing) on a
    red frame, a ladder headboard, a tandem axle with one flat tyre, and an A-frame drawbar parked on its jack.
    The empty `VEH_SOCKET_DRAWBAR_EYE` marks the hitch eye. It carries three round bales across the deck; the
    fourth slot is empty.
  - `tractor` (`vehicles`, tags `farm` and `extraction`): a TRELLIS.2 placeholder like the vehicle set. The
    Krea2 reference (`assets/props/rebuilds/_trellis/gen_refs.py`, pick s11 in `vehicles/tractor_refs.jpg`) is an
    original 2060s electric tractor: sage green, a cream roof and hubs, a battery bonnet with a light bar, no
    exhaust and no brand. It went through TRELLIS.2 at upsample 1536, then `process_vehicle.py` (14k triangles,
    a 4k rebake), and is 2.53 x 4.05 x 2.85 m. Its collision is three hulls from `_trellis/hulls/tractor.json`:
    the front wheels and bonnet, the rear wheels and body, and the cab. The audit flags tiny TRELLIS fragments
    (FLOATING) and a stray point 2 cm below the ground (PIVOT); the tyres themselves sit on Z = 0.
  - `caravan` (`vehicles`, tags `camp` and `extraction`): a touring caravan in the camper van's style (cream
    over sage with the clay-orange stripe), a TRELLIS.2 placeholder; the pick is s37 in
    `vehicles/caravan_refs.jpg`. Its axles sit in the middle and its jockey wheel at the drawbar, so the vehicle
    script's four-corner tyre check would have sunk it 19 cm into the ground. `_trellis/ground_fix.py` levels
    the underside on the main wheels first, and `_trellis/run_vehicle.py` runs `process_vehicle.py` unchanged
    but without that shift. It is 2.38 x 5.28 x 2.60 m. Its collision is six hulls: the body in four, so the
    rounded box is not shaved, plus the running gear and the drawbar.

## REBUILD list as it stood after the first pass (now rebuilt, see above)

| prop | missing | plan |
|---|---|---|
| parcel_hub | reads as a printed crate; no door, window or counter from the front or back | door and hatch on −Y, a locker wall, a canopy |
| shed_clay, shed_sage | 500-triangle dark boxes, no door or gable | retire for `shed`, or rebuild on its design in clay |
| kitchen_island | a white block, inset doors only on ±X | rebuild with the `cabinet()` builder: drawers and doors on both sides, plinth, worktop |
| workbench | a 4 m block, no legs or tools | bench frame, shelf, vice, pegboard |
| chest_of_drawers | a solid block, faces +X, nothing opens | replace with the lootable `dresser`, or rebuild with `cabinet()` |
| garage_shelving | cartons as flat panels | real shelves with depth and boxed stock |
| model_table | a solid plinth with a flat lid | legs or a skirt, and a raised site model |
| armchair_boxed | a block with a carton in its seat | replace with `armchair` or a moving-day sofa variant |
| bin_store | a dark box | slatted enclosure, hinged lids, bins inside |
| rain_tank | a 3.2 m cube | rounded tank with ribs, lid, outlet and gauge |
| shuttle_stop | a closed box | open shelter: posts, roof, glass sides, bench, a blank timetable frame |
| backpack, duffel_bag (both placeable lootables) | still read as tubs; the function is fixed | soft bags from a TRELLIS base or `assets/props/duffel_procedural`, keeping OPEN_LID / LOOT_SLOT / COL_ |
| picket_fence_1m, picket_fence_2m, picket_run_5m, picket_run_10m | 0.3 m solid slabs, against "fences are open and thin"; the z-fight is fixed | replace with `picket_panel` |

**Other open notes:**
- The old buildings face +Y or ±X and pivot on a wall, not on the base centre (parcel_hub and the two sheds no longer
  do).
- `sales_office` has 33k triangles against a 30k target.

## Reading the flags

The tool runs as follows:

    blender -b --factory-startup -P tools/prop_audit.py -- --catalog game/assets/props/catalog.json --root game/assets --out <dir> [--only ..] [--skip-render] [--tag ..] [--data-tag ..]
    python tools/prop_audit.py sheets|table|compare --out <dir> --verdicts art/props_audit/verdicts.json --dest art/props_audit

**Checks:**
- **Holes, open shells, flipped normals:** about 45k rays from 37 outside directions; the ground hides what is below
  Z = 0. A back-face hit means you can see through the surface.
- **Z-fighting:** a visible point lies inside another same-facing triangle within 0.5 mm.
- **Floating parts and seams:** a contact graph of loose parts. Parts touch when they intersect or come within 5 mm.
  A seam is a gap of 5–25 mm, facing across, that you can see from outside.
- **Interpenetration:** buried parts, and parts that pass right through another. The "pierce" check is informational;
  it also catches normal joinery.
- **Normals:** closed parts with negative volume.
- **UVs and textures:** missing UVs or images, degenerate UVs, stretch over 3:1. Texel density is flagged below
  100 px/m or above 4,096 px/m; the library measured 167–3,240 px/m, so there are no flags.
- **Triangle budget:** per category. Containers follow 03_LOOT_CONTAINERS (small 1.5k, large 5k); vehicles 6–15k.
- **Collision:** volumes present, size against the art, visible surface more than 5 cm from collision, volume corners
  more than 15 cm from the art.
- **Openables:**
  - the pivot sits on the hinge edge;
  - the closed pose is flush;
  - nothing passes through the body in the ajar or open pose;
  - lootables open outward and are exported inside the loot rule (doors 10–15°, lids 5–10°, drawers 3–5 cm, bag flaps
    15–45°).
- **Loot slots:** inside the container, enclosed on most sides, with a floor below.
- **Scale and front:** the lowest point on Z = 0, a real-world size table, the front at −Y.

**Remaining flags that are by design:**
- the 1 cm door reveals, the clearance behind bar pulls, and the gaps between books and shelves;
- joinery caught by "pierce";
- the mesh-fence wires, which have no collision so bullets pass through;
- the ammo can's gasket, which nests 8 mm into the can's mouth;
- the trim islands on the TRELLIS vehicles.

## Style judgement

- **v3 kit** (`build_library.py` and the extension kit). It is on-style: bevelled boxes, painted v2 textures and the
  sage, clay and cream palette. Its faults were functional. Next steps would be worktops and plinths for the kitchen
  units, and new bags.
- **Legacy kit** (`assets/maps/showhome/build_props.py`). It was built to fill the old map's collision boxes, so many
  props are solid painted blocks; the REBUILD list above names them. None are placed in the current maps.
