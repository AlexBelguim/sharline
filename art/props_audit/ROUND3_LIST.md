# Round 3 prop list (2026-10-11)

This is the prop list for the extraction map's POIs. It comes from the area concept art
(`art/briefs/showhome_v3_handoff/concept_areas/*.png`) and `design/maps/extraction/LAYOUT.md` section 3, plus the
backlog the coordinator named. Everything is built at the round-2 bar (DIRECTION_LOG 21): real parts with depth, the
v3 palette and textures, abandoned touches (faded paint, rust, leaves, a door left ajar), no text or logos.

**How the props are built:**
- **Builder:** `assets/props/rebuilds/build_round3.py`, a procedural Blender builder that shares the round-1 and
  round-2 helpers.
- **TRELLIS:** only for soft or organic small props (bags). Never for buildings or architecture.
- **Every prop has:**
  - its own `COL_` volumes;
  - for lootables, `OPEN_DRAWER_n`, `OPEN_DOOR_n` or `OPEN_LID_n` on the real hinge or runner, cracked open per
    03_LOOT_CONTAINERS, with a `LOOT_SLOT_n` inside.
- **Sheets:** in `sheets_after/<category>/`.

**Columns:**
- **Priority:**
  - P1: a POI needs it for cover, loot or a landmark, or the coordinator named it.
  - P2: dressing that sells the place.
  - P3: nice to have.
- **Loot:** the lootable props say so, with the tier they suit (the user places the loot spots in build mode).

**Out of scope here (other owners):**
- **Vehicles**, the vehicle agent: the lorry, the stalled cars, the tractor, the tipper and the cement mixer.
- **Buildings and civil works**, the map agents: bridges, the weir, the sluice, clarifiers, digesters, the shop,
  the car-wash tunnel, the storage rows, the farm wings, the overpass and the underpass.
- **Clutter boxes:** the core map agent's `assets/props/clutter/`.
- **House furniture sets and lights:** the furniture agent.

Small buildings are mine: the forester's hut, the guard hut and the control kiosk. Each is a closed shell with a door,
windows and collision, enterable when small.

Status: `-` = to do, `done` = built, deployed to `game/assets`, and given a sheet.

## Batch 1: office and IT (`containers`, `furniture`)

Used in:
- the treatment plant's control building: the control room, offices, a lab, lockers and a possible L4 server room;
- the self-storage office, with the key cabinet;
- the site manager's office (worksite), the gas station's back office and the substation's control kiosk;
- the container park's e-waste shed (PCs, TVs).

| id | what | where | P | loot | status |
|---|---|---|---|---|---|
| `filing_cabinet_2` | 2-drawer steel filing cabinet, a drawer out | plant offices, storage office, site office | P1 | yes (L2-L3), 2 drawers | done |
| `filing_cabinet_4` | 4-drawer steel filing cabinet, one drawer out, a dent | plant offices, storage office | P1 | yes (L2-L3), 4 drawers | done |
| `office_desk` | steel-frame PC desk with a drawer pedestal | every office | P1 | yes (L2), pedestal drawers | done |
| `office_desk_l` | L-shaped desk with a pedestal and a cable tray | control room, storage office | P1 | yes (L2-L3), pedestal drawers | done |
| `office_pc` | PC tower, monitor, keyboard and mouse (sits on a desk) | desks, e-waste shed | P1 | no | done |
| `pc_tower` | PC tower on the floor, side panel ajar (the brief's `pc_case`) | offices, e-waste shed | P2 | yes (L2-L3), side panel | done |
| `server_rack` | closed 42U rack, perforated doors | plant server room | P1 | no | done |
| `server_rack_open` | 42U rack, front door ajar, a server half out | plant server room (L4) | P1 | yes (L3-L4), door | done |
| `network_cabinet` | wall-hung 12U network cabinet, glass door ajar | offices, the substation kiosk | P2 | yes (L2), door | done |
| `printer_copier` | floor copier with a paper tray out | plant offices, storage office | P2 | no | done |
| `water_cooler` | bottle water cooler, the bottle half empty | offices | P2 | no | done |
| `locker_bank` | three steel lockers, one door ajar | plant lockers, site office | P1 | yes (L2-L3), door | done |
| `key_cabinet` | wall key cabinet, door ajar, hooks with tags | storage office (the key cabinet) | P2 | yes (L3), door | done |
| `first_aid_cabinet` | white wall first-aid cabinet, green cross, door ajar (the brief's `medical`) | plant, site office, gas station | P2 | yes (L2), door | done |
| `floor_safe` | small floor safe, door ajar (the brief's `safe`) | gas station back office, storage office | P2 | yes (L3-L4), door | done |
| `office_chair` | swivel office chair, a tilted back | offices (only if the core agent's chair does not fit) | P3 | no | done |

## Batch 2: power (`industrial`)

| id | what | where | P | loot | status |
|---|---|---|---|---|---|
| `generator_site` | site generator on a two-wheel trailer, a service door ajar | worksite office compound, the farm | P1 | no | done |
| `generator_standby` | containerised standby generator (6 m), louvres, an exhaust stack, a door ajar | plant, substation, self-storage | P1 | no | done |
| `fuel_tank_bunded` | bunded diesel tank on skids, a hose reel | worksite compound, the farm | P2 | no | done |
| `jerry_cans` | three jerry cans, one tipped over | compounds, the farm, the gas station | P2 | no | done |

## Batch 3: farm and industrial (`farm`, `industrial`)

| id | what | where | P | loot | status |
|---|---|---|---|---|---|
| `grain_silo` | tall concrete-stave silo, about 9 m across and 18 m tall, a caged ladder and a dome roof | farm (landmark) | P1 | no | done |
| `feed_silo` | feed hopper silo on four legs, a discharge auger | farm, the machine shed | P1 | no | done |
| `ibc_tank` | caged 1000 L IBC on its pallet, a cloudy bottle and a tap | farm, plant, worksite | P1 | no | done |
| `oil_drum` | open-head 200 L drum, lid cracked (the brief's `barrel`) | everywhere | P1 | yes (L1-L2), lid | done |
| `drum_cluster` | four drums on a pallet, one tipped | plant, farm, container park | P1 | no | done |
| `hay_bale_round` | round bale with a net wrap | farm, open fields (cover rhythm) | P1 | no | done |
| `hay_bale_stack` | pyramid of round bales, 3 m high | open fields (cover), farm | P1 | no | done |
| `water_trough` | galvanised field water trough | farm, fields | P3 | no | done |

## Batch 4: street (`utilities`)

| id | what | where | P | loot | status |
|---|---|---|---|---|---|
| `fire_hydrant` | pillar fire hydrant, faded paint, a cap chain | Old Road, plant, storage, gas station | P1 | no | done |
| `bollard_steel` | steel bollard, a reflective band | gas station, storage, container park | P1 | no | done |
| `bollard_concrete` | round concrete bollard | Old Road, plant gate | P2 | no | done |
| `street_lamp` | single-arm street lamp on a base | Old Road, container park, weir, underpass | P1 | no | done |
| `street_lamp_double` | double-arm lamp for the highway median | highway | P2 | no | done |
| `litter_bin` | post-mounted litter bin, the liner hanging out | roads, bus stops | P2 | no | done |
| `wheelie_bin_lootable` | 240 L wheelie bin, lid ajar (the brief's `barrel`) | houses, storage, gas station | P2 | yes (L1), lid | done |
| `bike_rack` | five-stand bike rack with a bent rear wheel locked to it | gas station, plant | P2 | no | done |

## Batch 5: junk (`junk`)

| id | what | where | P | loot | status |
|---|---|---|---|---|---|
| `bin_bag_heap` | heap of black and grey bin bags, split open | gas station, storage, houses | P1 | no | done |
| `flytip_pile` | fly-tipped pile: a mattress, cartons, bags, a broken chair | roadsides, forest tracks, underpass | P1 | no | done |
| `skip` | builders' skip (3.7 m, tapered), empty, chained lifting lugs | worksite, streets, the farm | P1 | no | done |
| `dumpster` | 1100 L four-wheel bin, split lid cracked (the brief's `barrel`) | gas station, storage, plant | P1 | yes (L1), lids | done |
| `scrap_heap` | scrap metal heap: sheets, pipes, a wheel rim | container park, farm, worksite | P2 | no | done |
| `tyre_stack` | stacked and loose tyres | gas station, farm, container park | P2 | no | done |

## Batch 6: forest (`buildings`, `forest`)

| id | what | where | P | loot | status |
|---|---|---|---|---|---|
| `foresters_hut` | log cabin, about 5 x 4 m: a porch, a door ajar, two windows, a stove pipe; enterable, with an empty interior for furniture | Forester's Hut POI (260, 975) | P1 | no (loot goes on the furniture inside) | done |
| `hunting_stand` | hunter's high seat: a closed box on four legs at 3.5 m, a ladder, a walkable floor | forester's clearing edge, woods, fields | P1 | no | done |
| `woodpile` | split firewood stacked between posts under a small roof | hut, farm | P1 | no | done |
| `log_stack` | felled logs (5 m) on skid logs, chained | forest tracks, the clearing | P1 | no | done |
| `log_pile_small` | three loose logs | woods | P2 | no | done |
| `cool_box` | camping cool box, lid cracked (the brief's `cooler`) | the hut, the farm | P2 | yes (L1-L2), lid | done |

## Batch 7: building materials (`worksite`)

| id | what | where | P | loot | status |
|---|---|---|---|---|---|
| `brick_pallet` | strapped bricks on a pallet, the wrap torn | worksite material yard | P1 | no | exists (worksite agent's `brick_pallet`, `brick_pallet_used`): dropped here |
| `block_pallet` | grey concrete blocks on a pallet | worksite | P1 | no | done |
| `timber_stack` | sawn timber in bearers, banded | worksite, the farm | P1 | no | done |
| `plasterboard_stack` | plasterboard sheets on bearers, the top sheet broken | worksite (in the Shells) | P2 | no | done |
| `insulation_rolls` | wrapped insulation rolls on a pallet | worksite | P2 | no | done |
| `pipe_stack` | stacked PVC drain pipes in a timber cradle | worksite material yard | P1 | no | done |
| `concrete_pipe` | 1.2 m concrete culvert ring, crawl-through cover | worksite, the dike, fields | P1 | no | done |
| `cable_drum` | large wooden cable drum, cable on it | worksite, substation | P1 | no | done |
| `tarped_stack` | a pallet stack under a roped tarp | worksite, the farm | P1 | no | done |

## Batch 8: gas station (`utilities`)

| id | what | where | P | loot | status |
|---|---|---|---|---|---|
| `fuel_pump` | old fuel dispenser, faded panels, a hose on the ground | pump islands | P1 | no | done |
| `pump_island` | island kerb with two pumps, end bollards, a bin and a screen stand | forecourt (three islands, hard cover) | P1 | no | done |
| `canopy_bay`, `canopy_bay_edge`, `canopy_bay_corner` | 8 x 10 m canopy modules with a walkable top at 5 m: inner, with fascia on one side, with fascia on two | forecourt canopy (32 x 20 m from 4 x 2 modules) | P1 | no | done |
| `canopy_column` | clad canopy column with a footing | forecourt | P1 | no | done |
| `price_pylon` | 12 m price pylon, faded blank panels | gas station landmark | P1 | no | done |
| `air_water_stand` | air and water stand, its hose coiled | forecourt | P2 | no | done |
| `shop_shelf` | gondola shelf unit, half stocked, a shelf down | shop | P2 | no | done |
| `shop_counter` | till counter, a cash drawer out | shop (tills) | P2 | yes (L2), drawer | done |
| `drinks_fridge` | upright drinks fridge, glass door ajar | shop | P2 | yes (L1-L2), door | done |

## Batch 9: treatment plant (`industrial`, `fences`)

| id | what | where | P | loot | status |
|---|---|---|---|---|---|
| `railing_2m` | galvanised handrail section with a toe board, yellow top rail | catwalks, clarifier rims, the pump house | P1 | no | done |
| `railing_corner` | corner section | same | P2 | no | done |
| `pipe_run_6m` | 0.4 m steel pipe on two supports, flanged | between tanks, along the plant road | P1 | no | done |
| `pipe_elbow` | 90-degree elbow with a riser to the ground | pipe runs | P1 | no | done |
| `pipe_valve` | gate valve with a handwheel, flanged | pipe runs, the pump house | P1 | no | done |
| `control_cabinet` | outdoor electrical control cabinet on a plinth, door ajar | plant, substation, the weir | P2 | yes (L2), door | done |
| `palisade_fence_panel` | 2.4 m steel palisade panel and post, green | plant, self-storage, substation | P1 | no | done |

## Batch 10: container park (`junk`, `utilities`, `buildings`)

| id | what | where | P | loot | status |
|---|---|---|---|---|---|
| `rolloff_skip`, `rolloff_skip_rubble`, `rolloff_skip_wood`, `rolloff_skip_green`, `rolloff_skip_metal` | 6 x 2.5 m roll-off skip, empty and filled by type (rubble, timber, green waste, metal) | the 16 skips along the deck ring | P1 | no | done |
| `bottle_bank` | bottle bank (igloo) | gate area, roadsides | P2 | no | done |
| `textile_bank` | clothes bank, its flap ajar | gate area | P2 | no | done |
| `hazmat_cage` | mesh cage with drums and gas bottles, gate ajar | by the gate | P2 | no | done |
| `ewaste_cage` | roll cage stacked with old PCs, monitors and TVs | e-waste shed (L3 pocket) | P1 | yes (L3), cage gate | done |
| `crt_tv` | old CRT TV | e-waste shed, houses | P2 | no | exists (core agent's `tv_old`): dropped here |
| `guard_hut` | gate guard hut (2.4 x 2 m): a door, a window, a desk shelf, enterable | container park gate K9, plant gate | P2 | no | done |
| `boom_barrier` | gate barrier arm, raised | container park, plant, storage | P2 | no | done |

## Batch 11: substation (`industrial`)

| id | what | where | P | loot | status |
|---|---|---|---|---|---|
| `power_transformer` | yard transformer: a tank with radiator banks, bushings, a conservator, on a plinth | the 12-transformer grid (`metal_heavy` cover) | P1 | no | done |
| `substation_gantry` | lattice gantry (12 m span) with insulator strings | the yard | P1 | no | done |
| `isolator_switch` | disconnector on a steel stand, post insulators | the yard rows | P2 | no | done |
| `substation_fence_panel` | 2.4 m chain-link panel with barbed wire | the yard fence | P1 | no | done |
| `control_kiosk` | small concrete kiosk (3 x 2.5 m), a door ajar, the breaker panel inside | X4 breaker | P1 | no (the breaker is a map object) | done |

## Batch 12: self-storage (`buildings`)

| id | what | where | P | loot | status |
|---|---|---|---|---|---|
| `roller_door` | 3 m roll-up unit door in its frame, closed, a padlock | storage rows | P1 | no | done |
| `roller_door_ajar` | the same door raised 0.5 m, a padlock on the ground (a lootable unit; the loot sits inside the unit) | storage rows | P1 | no | done |
| `roller_door_strip` | 5-unit facade strip: doors, pilasters and a gutter, one door ajar | storage rows (quick dressing) | P1 | no | done |
| `wall_ladder` | 3 m caged wall ladder, its top level with the roof edge (batch 16: no grab hoops above it) | row ends (roof access) | P1 | no | done |

## Batch 13: highway (`utilities`)

| id | what | where | P | loot | status |
|---|---|---|---|---|---|
| `median_barrier` | 4 m concrete median barrier | highway deck | P1 | no | done |
| `guardrail` | 4 m steel W-beam guardrail on posts | deck edges, the overpass | P1 | no | done |
| `sign_gantry` | sign gantry spanning the 34 m deck: lattice columns and a truss, blank dark-green panels, a walkway | three gantries (landmarks) | P1 | no | done |
| `road_sign_round`, `road_sign_triangle`, `road_sign_direction` | blank road signs on posts (round, triangle, rectangle) | Old Road, the farm lane | P2 | no | done |
| `highway_fence` | 2 m mesh motorway fence, 4 m bay | slope tops and feet | P2 | no | done |

## Batch 14: camps and squatters (`camp`, added 2026-10-11)

The user wants the basement parking lived in and looted, plus a big raider camp. Barricades are full cover, and their
collision matches what you see.

| id | what | where | P | loot | status |
|---|---|---|---|---|---|
| `tent_dome` | pitched dome tent, poles, guy ropes | camps, the woods | P1 | no | done |
| `tent_dome_collapsed` | collapsed dome tent, a snapped pole | camps | P2 | no | done |
| `tarp_lean_to` | tarp tied to a wall over two poles, pallet floor | basement parking, camps | P1 | no | done |
| `cardboard_shelter` | cardboard A-frame shelter with a plastic sheet | basement parking, underpass | P1 | no | done |
| `sleeping_bag_pile` | sleeping bags, one rolled | camps | P2 | no | done |
| `mattress_dirty` | stained floor mattress with bedding (the core's `mattress` is the clean one) | squats | P2 | no | done |
| `fire_barrel` | fire barrel with emissive embers, LIGHT_Fire marker | camps | P1 | no | done |
| `camp_stove` | two-burner stove on a crate, kettle | camps | P2 | no | done |
| `cooking_pot_rack` | fire pit with a tripod and a hanging pot, LIGHT_Fire | camps | P2 | no | done |
| `shopping_trolley` | shopping trolley | camps, streets | P2 | no | done |
| `shopping_trolley_tipped` | tipped trolley, cans spilled | camps, streets | P2 | no | done |
| `crate_table` | crates under an old door, three stools | camps | P2 | no | done |
| `camp_sofa_wrecked` | wrecked sofa on pallets | camps | P2 | no | done |
| `laundry_line_camp` | rope between poles with rags | camps | P3 | no | done |
| `generator_camp` | small portable generator, extension cable | camps | P2 | no | done |
| `string_lights` | emissive bulbs on a cable between poles, LIGHT_ markers | camps | P2 | no | done |
| `barricade_car_doors` | wall of welded car doors (full cover) | raider camp | P1 | no | done |
| `barricade_sheet_metal` | corrugated sheet barricade (full cover) | raider camp | P1 | no | done |
| `barricade_pallet_wall` | pallet wall with sandbags (full cover) | raider camp | P1 | no | done |
| `watchtower_scrap` | climbable scaffold lookout with sheet sides | raider camp | P1 | no | done |
| `loot_stash_tarped` | crates under a tarp, front flap turned up (`hidden_stash`) | raider camp | P1 | yes (L2-L3), flap | done |
| `spikes_tyre_wall` | tyre wall with rebar spikes (full cover) | raider camp | P1 | no | done |

## Batch 15: looted car dressing (`junk`, added 2026-10-11)

Kit-bash pieces for the TRELLIS cars. The burnt car is the core agent's `burnt_car`.

| id | what | where | P | loot | status |
|---|---|---|---|---|---|
| `car_door_loose` | a torn-off car door lying on the ground | by cars | P1 | no | done |
| `car_bonnet_loose` | a loose bonnet propped on a brick | by cars | P1 | no | done |
| `car_wheel_loose` | two loose wheels | by cars | P1 | no | done |
| `car_seat_loose` | a pulled-out car seat | by cars, camps | P2 | no | done |
| `broken_glass_scatter` | a flat scatter of car glass (decal-like, no collision) | by cars | P1 | no | done |
| `car_on_blocks_kit` | cinder block stacks and a jack to set a wheel-less car on | parking, streets | P1 | no | done |

## Batch 16: self-storage follow-ups (`buildings`, `industrial`, `vehicles`, added 2026-10-11)

From the playtest: the roll-up doors rendered off-white, and the wall ladder blocked the mantle onto the roof. The
doors now use the self-storage kit's own teal paint texture (batch 12 rows rebuilt), with two colour variants. The
ladder ends level with the roof edge. Three new stand-ins dress the storage yard.

| id | what | where | P | loot | status |
|---|---|---|---|---|---|
| `roller_door_orange` | the unit door in faded orange, its padlock cut and dropped | storage rows | P2 | no | done |
| `roller_door_blue` | the unit door in faded blue, padlocked | storage rows | P2 | no | done |
| `cage_trolley` | a roll cage trolley on castors with mesh sides and some cartons | storage corridors, loading bay | P1 | no | done |
| `pallet_truck` | a hand pallet truck, parked with its forks lowered and its tiller dropped back | loading bay, storage yard | P1 | no | done |
| `camper_van` | a stored camper van (TRELLIS placeholder from a Krea2 reference) | storage yard | P1 | no | done |

## Batch 17: extraction fill, farm props (`farm`, `vehicles`, added 2026-10-11)

The new props ordered for the extraction fill (DIRECTION_LOG 26). The terrain agent swaps them in for its stand-ins.
The tractor and the caravan are TRELLIS placeholders from clean Krea2 references, like the vehicle set and
`camper_van`.

| id | what | where | P | loot | status |
|---|---|---|---|---|---|
| `beehive` | a wooden hive on its stand: brood box, two supers, roof with a block on it | Line Farm, market garden | P1 | no | done |
| `beehive_row` | an apiary row: four hives on rails over blocks, one roof off | Line Farm, market garden | P1 | no | done |
| `silage_bale_wrapped` | one round silage bale in black film, torn | farms, field edges | P1 | no | done |
| `silage_bale_stack` | wrapped bales stored on end in black and green, two high, one fallen | farms (cover) | P1 | no | done |
| `bale_trailer` | a flatbed bale trailer with three round bales, on its jack | farms, with the tractor | P1 | no | done |
| `tractor` | a 2060s electric farm tractor (TRELLIS placeholder) | farms | P1 | no | done |
| `caravan` | a touring caravan in the camper van's style (TRELLIS placeholder) | embankment camp, lay-by | P1 | no | done |

## Notes from the concept art

- **Worksite** (`01`): brick and block pallets, timber piles, rebar, pipes and mesh fencing on concrete feet. Batch 7
  covers the materials. The fences exist already (`site_mesh_panel`).
- **Bridges, the weir and the dike** (`02`, `03`, `04`, `12`): mostly civil works. The props there are railings (batch
  9), street lamps (batch 4), a jetty and a call post (map objects; X3 is an extract).
- **Treatment plant** (`05`): yellow railings, big silver pipes and grey cabinets. Batch 9.
- **Container park** (`06`): rusty skips in four colours, a hazardous cage with black bags, a guard hut and a barrier
  gate. Batches 5 and 10.
- **Self-storage** (`07`): teal roller doors, row-end ladders, cartons inside. Batches 12 and 1.
- **Gas station** (`08`): a faded canopy with grass on it, pumps on islands, a price pylon with blank panels, ivy.
  Batch 8.
- **Highway** (`09`): blank dark-green gantry signs, a concrete median, mesh fences and stalled cars. Batch 13; the
  cars belong to the vehicle agent.
- **Farm** (`10`): a concrete silo, round bales, a wooden cart and a tractor. Batch 3; the tractor belongs to the
  vehicle agent.
- **Forester's hut** (`11`): a log cabin with a porch, two high seats, log piles and a rail fence. Batch 6.
- **Substation** (`11`): transformers with radiator fins and brown bushings, lattice gantries, a kiosk and a
  chain-link fence. Batch 11.
