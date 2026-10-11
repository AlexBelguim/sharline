# Water treatment plant (L3): phase-A plan

![site plan](plan.png)

`plan.py` draws `plan.png` and writes `plan.json` from the built layout (`../../data/layout_build.json`) plus the
site data in the script. Design metres: x east, y north, z up from the plant yard. Phase B builds from `plan.json`.

Sources: `design/maps/extraction/LAYOUT.md` ("Water treatment plant — L3", C3 Weir, L1/L3/L11, K3/K7/K9, Z2), the
concept art `art/briefs/showhome_v3_handoff/concept_areas/05_treatment_plant_*.png` and `04_weir_*.png`, and the
greybox already on the map. The concept art sets the mood and materials; the layout sets the positions.

## The user's answers (2026-10-11), built in

| Question | Answer | In this plan |
|---|---|---|
| Walk on tank rims and walkways? | Yes | Rims +1.5 (0.6 m wide), bridges and basin catwalks +1.5, all railed and walkable. |
| Tank water? | No entry for now | Invisible player clips over every tank and basin lane, as on the river; bullets and grenades pass. |
| Control building? | The plant's POI and loot hotspot | Three floors and a roof, the best loot, two ways up. |
| The weir crossing? | The plant overlooks it; the crossing gets cover, "not safe but some obstacles to hide behind" | A 3.2 m deck with seven cover pieces, alternating sides, mixed heights; no wall, no gate on the weir. |
| The eight open questions | Yes to all eight recommendations | See "Decisions" below. |
| The fence (Q8) | No vaulting, but more gaps and breaches, so players without a jetpack have several ways in; jetpackers may hop it | Eight ways in (three gates, five breaches); the fence's collision stops at its top, with no invisible ceiling. |
| Jetpacks | Some players have the jetpack skill | Every height re-checked for jetpack reach ("Jetpack reach" below). |

## The site

5.3 ha inside a 2.4 m green palisade (the west fence follows the river's east bank). Players enter by:

| Id | Where | What |
|---|---|---|
| K7 | north, (857, 396) | The main vehicle gate (layout K7), open, at the end of the plant road from the Old Road crossroads (K9). |
| GW | west, (641, 317) | The weir gate: the weir's east landing. |
| GE | east, (902, 250) | A service gate jammed half open (1.6 m), toward the substation track and the east spawns. |
| B1 | north, (712, 391) | A breach: three palisade panels down, from the riverbank path and the plant woods. |
| B2 | west, (649, 272) | The outfall culvert: the outfall channel runs under the fence through a broken grate (crouch). |
| B3 | west, (645, 362) | A breach by the screen annex: a panel bent in by a fallen poplar, from the bank path north of the weir. |
| B4 | south, (760, 181) | A breach behind the drying beds: panels flattened by a runaway skip, from the dike and the sluice house. |
| B5 | east, (902, 312) | A breach between the digesters: two panels cut and folded back, from the east fields. |

The fence is a 2.4 m palisade: higher than a mantle reaches (2.2 m), so nobody climbs it on foot, while a
jetpacker hops it (its collision stops at its top). Its collision follows the ground in short pieces, so it never
stands taller than the fence on a slope.

A ring road (6 m, gravel and concrete) loops the tank field: the north lane along the fence, the east lane past the
digesters, the south lane between the tanks and the drying beds, the west lane between the pump house and the
primary clarifiers. **Change from the layout** (decided): the layout's internal road ran straight south from the gate through the
control building's footprint; the control building moves 6 m south and the road becomes this loop.

### Structures

| Id | Structure | Size (m) | Height | In? | Purpose and play |
|---|---|---|---|---|---|
| CB | Control building | 42 x 30 | floors 0 / 3.5 / 7, roof 10.5 | yes | The stronghold and loot hotspot. Ground: lobby, lab, lockers, mess. First: three offices, a meeting room, the server room. Second: the control room (ribbon windows west and south over the tanks) and the supervisor's office. Roof with a 1.1 m parapet and HVAC boxes for cover. |
| T | Stair tower (CB) | 8 x 8 | top landing 13.5 | yes | Open steel stairs outside the SW corner to every floor and the roof: the second way up, so the building cannot be held from one stairwell. |
| PH | Inlet pump house | 30 x 28 | basement -3, hall 0, mezzanine 3.5, roof 7 | yes | Brick and concrete hall at the weir: four pumps on plinths, a mezzanine on the north wall, the wet-well basement (dark, flashlight play) under a hatch and stairs, a roof with a parapet (ladder inside, cage ladder on the east wall). It holds the weir crossing: L3, 35-83 m. |
| SA | Screen annex | 16 x 8 | 4 | yes | Inlet works north of the pump house: bar screens over the inlet channel, half-open sides, a skip. |
| GH | Weir gate house | 9 x 9 | 3.6 | yes | The sluice controls beside the weir's landing; it shelters the landing from the pump-house roof. |
| P1, P2 | Primary clarifiers | Ø 30 | rim 1.5 | rims, bridges | Round tanks with a full-width railed bridge to the drive housing; curved rim cover; steps up at both bridge ends. P2's bridge looks down the weir (92 m). |
| S1, S2 | Secondary clarifiers | Ø 28 | rim 1.5 | rims, bridges | As the primaries; algae-green water; S2's railing is broken and bent out. |
| AB | Aeration basin | 66 x 56 | wall 1.0, catwalks 1.5 | walls, catwalks | Four lanes of water at -3, catwalks on the three dividers and a gantry along the north end; lane 3's catwalk has collapsed half-way into the water (go around). A long internal lane with sight across the plant. |
| BL | Blower house | 18 x 14 | 5 | yes | Three blowers and a switchboard; cover between the basin and the digesters. |
| DG1, DG2 | Digesters | Ø 16 | 20 | no | The two silver eggs: the landmark, hard cover. |
| T | Digester stair tower | 8 x 8 | gallery 12 | yes | Stairs between the eggs to the gas-pipe bridge and gallery rings at +12; the flight above has collapsed (no 20 m nest). |
| BH, GHD | Boiler house, gas holder | 14 x 14, Ø 10 | 6, 6 | BH yes | Heat for the digesters, a 14 m chimney; the low dome is cover. |
| BEDS | Six sludge drying beds | 22 x 46 each | walls 0.8 | yes | Rows of crouch cover on the south side; the dry sludge floor is walkable. |
| PS | Sludge press shed | 17 x 32 | 7, platform 2.5 | yes | Two belt presses on a platform, a conveyor to a skip. |
| WS | Workshop and garage | 17 x 32 | 6, mezzanine 3 | yes | Roller door onto the east lane, a pickup, benches, an office mezzanine. |
| CS | Chemical store | 12 x 10 | 4.5 | yes | A bunded store: IBC tanks, drums, a dosing skid. |
| OF | Outfall channel | 1.6 wide, 110 long | -1.3 | yes | Treated water from S1 to the river: a dry sunken lane (crouched you are hidden), under a plate bridge at the west lane and under the fence (B2) to the outfall headwall below the weir. |

## The weir crossing (C3)

The 53 m crossing gets a **3.2 m service deck** (the layout's 1.4 m catwalk cannot hold cover on both sides) on the
downstream ends of the eight piers, railed on both sides (rails stop no bullets; side clips stop falls). Seven
abandoned pieces stand on it, alternating upstream and downstream, so a crossing player always has one within
7.5 m and there is cover against shots from both the plant side and the far bank:

| | s from the west end (m) | Side | Piece | Size (m) | Cover |
|---|---|---|---|---|---|
| W1 | 5.0 | upstream | sluice-gate gearbox housing | 1.4 x 1.0 x 1.9 | full |
| W2 | 12.0 | downstream | sandbag stack | 1.8 x 0.8 x 1.0 | crouch |
| W3 | 19.0 | upstream | cable drum with a toppled railing panel | 1.4 x 1.3 x 1.3 | crouch |
| W4 | 26.5 | downstream | control kiosk (mid-span) | 1.5 x 1.3 x 2.3 | full |
| W5 | 34.0 | upstream | stalled maintenance cart | 2.2 x 1.3 x 1.6 | full |
| W6 | 41.0 | downstream | debris pile (broken grating, a beam) | 1.6 x 1.2 x 0.9 | crouch |
| W7 | 48.0 | upstream | sluice-gate gearbox housing | 1.4 x 1.0 x 1.9 | full |

Gaps between cover: 5, 7, 7, 7.5, 7.5, 7, 7, 5 m. A clear lane of at least 1.8 m runs past every piece: no wall,
no gate, no chokepoint one team can lock. The seven gate-hoist frames over the upstream pier line are open steel
(bullets pass their openings; their posts are solid). The loud water masks footsteps on and near the deck. Bullet
collision follows each piece's own shape (boxes and hulls built from the same dimensions as the mesh, the drum a
12-sided prism), in the solid wood, metal and sandbag classes.

**Approaches from the weir into the plant** (three):
- A1: through the weir gate (GW) into the pump-house yard;
- A2: north along the bank path, outside the fence, to the breach B1 (or on to the north gate);
- A3: south along the bank to the outfall culvert (B2) and up the sunken channel into the tank field.

**Overlook** (2.5-D checks in `plan.py`, eye to a player's chest on the deck):

| From (eye above the yard) | To weir mid-span | To the east landing |
|---|---|---|
| Pump-house roof (8.6) | 53 m, clear | 35 m, screened by the gate house |
| P2 bridge (3.1) | 92 m, clear | 67 m, clear |
| P1 bridge (3.1) | blocked by the pump house | blocked |
| Basin catwalks (3.1) | 144 m, clear | 118 m, clear |
| Control roof (12.1) | 222 m, clear | 196 m, clear |
| Stair tower top (15.1) | 212 m, clear | 185 m, clear |
| Digester gallery (13.6) | 256 m, clear | 230 m, clear |

Close overwatch comes from the pump house, mid-range from the tank walkways, long range from the control roof and
the digester gallery. The landing itself is screened from the pump-house roof, so attackers can regroup there.

## Spawns and timing

Straight-line sprint times (7.0 m/s) from the nearest spawn zones:

| Spawn | To | Distance | Time |
|---|---|---|---|
| S6 Dike East | the east gate GE | 300 m | 43 s |
| S2 Dike West | the weir's west end | 372 m | 53 s |
| S5 East Field | the north gate K7 | 555 m | 79 s |
| S7 South-West Field | the weir's west end | 579 m | 83 s |
| S8 Riverside North | the north gate K7 | 713 m | 102 s |

An S6 squad reaches the plant about 10 s before an S2 squad reaches the weir: the east spawns take the plant and
the west spawns contest it across the weir. Without GE the S6 squad has to walk round to K7 (another ~200 m).

## Cover and sight lines

- Long internal lanes: the south lane (200 m, beds on one side, tanks on the other), the east lane (140 m), the
  basin catwalks (56 m).
- Curved cover: the clarifier rims (1.5 m) and the gas holder; the digester rings.
- Rows of crouch cover: the six drying-bed walls (0.8 m), the basin's perimeter wall (1.0 m).
- Sunken: the outfall channel (1.3 m).
- Hard cover in the open: the blower house, the boiler house, the chemical store, two abandoned vehicles (a tanker
  on the south lane, a van at the gate), skips, IBC tanks, pipe-rack legs.
- The layout's L3 (pump-house roof to the weir) holds; L1 (Road Bridge to the weir, 237 m) and L11 (weir to the
  sluice house, 298 m) cross the river and stay sniper lanes.

## Verticality

| Level | Where |
|---|---|
| -3 | pump-house wet well (basement) |
| -1.3 | outfall channel |
| +1.5 | tank rims, clarifier bridges, basin catwalks and gantry |
| +2.5 / +3 / +3.5 | press platform, workshop mezzanine, pump-house mezzanine |
| +7.3 / +10.3 | pump-house eaves and ridge (a walkable gable roof since the art pass) |
| +3.5 / +7 / +10.5 | control building floors and roof |
| +12 | digester gallery and gas-pipe bridge (the flight above collapsed) |
| +13.5 | the control building's stair-tower top landing |
| Zipline Z2 | control roof down to the pump-house roof (layout suggestion; see the questions) |

## Jetpack reach

A full jet from a standing start lifts the feet 5.65 m (Light halo; 5.25 Medium, 4.65 Heavy: `movement.ron`), and a
mantle climbs a ledge up to 2.2 m above the feet, so a jetpacker can stand on anything up to about 7.8 m above
where they took off. Every height in the plant against that:

| Place | Height | On foot | With a jetpack | Decision |
|---|---|---|---|---|
| Fence | 2.4 | no (mantle 2.2) | hops it | intended: no ceiling over it |
| Gate house roof | 3.6 | no | yes | intended: a small perch over the weir landing, open to the pump-house roof at 35 m |
| Clarifier rims, catwalks | 1.5 | steps | yes | intended |
| Tank water | -0.6 | no | no | clip walls ring each tank's water and the basin lanes up to 6.5 m over the rims (more than a jet from the rim reaches), with gaps where the bridges meet the rim; bullets and grenades pass |
| Blower, boiler, store roofs | 4.5-6 | no | yes | intended: low roofs, exposed to the control roof and the gallery |
| Pump-house roof | 7.3 eaves, 10.3 ridge | the hatch stair from the mezzanine, the outside stair to the east eave | to the eaves from the ground, then up the slope | intended: more ways onto the weir's overwatch; the ridge (10.3) is an exposed 11-degree slope, still below the control roof |
| Control building roof | 10.5 | two stairs | not from the ground (7.8 < 10.5) | stairs only, as planned |
| Stair tower | 13.5 | stairs | from the roof: the landing only | **no roof over the top landing**: nothing to stand on above 13.5 |
| Digester gallery | 12 | stairs | from the ground: no | the stairs above it have collapsed |
| Digester tops | 20 | no | from the gallery a jet reaches 17.6 m, a mantle about 19.8 | **the egg shells are non-walkable** (the collision kind that never lets a player stand) and end in a vent mast: nobody can stand on an egg, however they get there. The +12 gallery stays the highest standing point by the eggs |
| Boiler chimney | 14 | no | from the boiler roof a jet reaches about 11.6 m | non-walkable cap ring (players slide off) |
| Press platform, mezzanines | 2.5-3.5 | stairs | yes | intended |

So the jetpack opens the low roofs and the fence (more routes, more angles) but no new high nest: the highest
places stay the control roof (10.5), the stair-tower landing (13.5) and the digester gallery (12), all on stairs
someone can push up.

## Loot (L3 site; catalog containers where they exist)

| Where | Container | Tier |
|---|---|---|
| Control building, lab | medical cabinet (NEW) | L3 |
| Control building, lockers | 8 steel lockers (NEW), one L3 | L2 |
| Control building, lobby | reception desk drawers (NEW) | L1 |
| Control building, offices | 3 filing cabinets (NEW), desks | L2 |
| Control building, server room | 2 server racks (NEW), `weapon_case` | L3 (L4 candidate) |
| Control building, control room | console drawers (NEW) | L2 |
| Control building, supervisor | floor safe (NEW), `weapon_case` | L3 |
| Control building, roof | `ammo_crate` | L2 |
| Pump house hall / mezzanine | `garage_cabinet`, 2 `toolbox`, `gang_box` | L2 |
| Pump house wet well | `metal_crate` | L3 |
| Gate house | `ammo_box` | L2 |
| Weir kiosk (W4) | `ammo_box`, in the open | L1 |
| Workshop and garage | `workbench` + `toolbox`, `gang_box`, `garage_cabinet`, a `duffel_bag` in the pickup | L2 |
| Press shed, boiler house | `metal_crate` | L2 |
| Chemical store | `metal_crate`, first-aid cabinet (NEW) | L2 |
| Blower house | `toolbox`, `gang_box` | L1 |
| Digester gallery (+12) | `weapon_case`, exposed | L3 |
| P2 drive housing (bridge centre) | `backpack`, exposed | L2 |
| Basin north gantry | `ammo_box` | L1 |

## Props

From the catalog: `ammo_box`, `ammo_crate`, `weapon_case`, `weapon_crate`, `metal_crate`, `toolbox`, `gang_box`,
`garage_cabinet`, `backpack`, `duffel_bag`, `workbench`, `garage_shelving`, `concrete_barrier`,
`water_barrier`, `pallet_empty`, `box_*`, `wood_crate`, `traffic_cone`, `utility_pole`, `site_mesh_panel`,
`temporary_guardrail`. Expected from the props agent's round 3: railings, valves, pipe runs, IBC tanks, drums,
generators.

Still needed (none in the catalog yet): steel lockers, filing cabinet, office desk with drawers, office chair,
server rack, control console, mimic panel, lab bench, medical cabinet, floor safe, first-aid cabinet, electrical
cabinet; centrifugal pump with motor, bar screen, belt press, conveyor, hopper, blower unit, boiler, clarifier
drive housing; sluice-gate gearbox housing, control kiosk, maintenance cart, cable drum, sandbag stack, debris
pile; cage ladder, grating panels, a tanker truck, a pickup, a van, a forklift, skips. The buildings, tanks, basin,
digesters, stair towers, pipe racks, the weir deck and the fence are built procedurally in phase B (no TRELLIS for
architecture), in the Showhome v3 material families.

## Performance budget (the plant in view, everything near)

| Item | Budget |
|---|---|
| Architecture, LOD0 | 220k triangles (control building with its interior 45k, pump house 30k, other buildings 40k, tanks 24k, basin 15k, digesters and towers 25k, rails and pipe racks 30k, weir 10k); LOD1 shells past 120 m |
| Props | 120k triangles, about 400 instances, instanced per mesh |
| Draw calls | 250 or fewer (merged per material per site chunk; props instanced) |
| Textures | the v3 families; new: stained tank concrete, grating with alpha, a rust and algae decal sheet (2k each) |
| Collision | 1,500 or fewer convex volumes, 80 or fewer player clips (tank water, basin lanes, weir sides) |
| Water | 4 tank discs and 4 basin lanes with the existing water material |
| Light | the sun only; interiors get an `interiors.ron` entry like Showhome v3's basement |

## Decisions (2026-10-11, the user: yes to all eight)

1. The weir deck is 3.2 m wide, so the cover alternates sides.
2. The control building moves 6 m south and the ring road loops the tank field.
3. The east service gate GE is in (jammed half open).
4. The digester stairs reach the +12 gallery only; the eggs above are non-walkable (see "Jetpack reach").
5. The server room is L4 behind a plant keycard found elsewhere on the map.
6. Zipline Z2 runs one way, from the control roof down to the pump-house roof.
7. The basin lanes get the same no-entry clips as the tanks.
8. The fence: no vaulting; three gates and five breaches; jetpackers may hop it.

## Phase B: built (2026-10-11)

`assets/maps/extraction/src/plant.py` builds everything above as procedural architecture into the map's static
kit and collision (run `build_map_data.py`, then the Blender export); `terrain.py` cuts the pump house's wet well
and the outfall channel. It adds about 83k triangles to the static kit (155k in all) and about 1,600 collision
volumes, inside the budget. The yard sits at -0.68 m. The loot spots and catalog containers go to the map's
`placements.ron` (22 spots, 17 containers; spots for the new kinds of containers wait without one), and the sim
loads the containers with the Showhome v3 props. `the_treatment_plant_plays_as_planned` (sim test) checks the
no-entry tanks, every weir cover piece stopping a shot with a clear lane past it, the fence (stops a player, a jet
clears it, the gate is open), the control roof and tower landing heights, the non-walkable eggs and the walkable
gallery, no walkable top above 14 m anywhere in the plant, and the loot.

Renders: `assets/maps/extraction/renders/extraction_plant_*.jpg` (aerial, the weir deck, the north gate, a
clarifier bridge, the eggs, the control room).

## Art pass (2026-10-11)

The look moved from blockout to the concept art and the props' bar, area by area (`plant.py` with
`plant_kit.py`, textures from `paint_plant.py`; one commit per area):

1. **Buildings.** Control building: dark plinth, blue-grey spandrels, concrete floor bands and fins, framed
   windows with sills and mullions (some boarded: a player clip fills those), door leaves, an entrance canopy
   (walkable at +3.3), parapet coping, signboard blanks, louvres, AC units, downpipes, soot streaks, rust runs,
   grime; roof plant (fans, ducts, a cable tray, a radio mast); stair-tower cladding strips (sheet metal, never
   walkable). Pump house: brick piers and corner piers, plinth, corbel course, tall small-paned windows with
   lintels, a **gable roof** (eaves +7.3, ridge +10.3, walkable sheet slabs, rooflights) with steel trusses, an
   overhead crane with its hook, pump sets with pipework, a grating mezzanine and the roof stair through a hatch.
   The gate house, boiler house, blower house, chemical store and sheds get frames, plinths, louvres, roller
   shutter boxes, downpipes, signs and weathering.
2. **Control room and the rest of the interior**, lit (LED panels, flush lights; the renders give each fixture a
   lamp) and furnished: three kit-built control desks with screens facing the windows, the mimic board, lockers,
   filing cabinets and binders, a supervisor desk, a meeting table, chairs, a suspended ceiling with fallen tiles,
   papers; the server room (the locked rack, cable trays, a card reader), offices, the lab, the locker room and the
   lobby. Every loot spot now has a catalog container (22 and 22).
3. **Weir cover pieces** as the concept's things: two gearbox housings with handwheels and gate stems, a
   sandbag wall, the catalog cable drum with a toppled railing panel, the control booth, the maintenance cart,
   a debris pile. Same footprints and heights: the test's shots and free lanes hold.
4. **Tanks and basins:** grating scraper bridges on trusses, centre drives and feed wells, V-notch weirs and
   launders, scum and algae, skimmer arms, end carriages; in the basin two lanes of scummy water and two drained to
   mud and weeds, penstock wheels and drop pipes on the gantry, and a collapse that reads (hanging catwalk, bent
   railing, rubble, rebar, hazard tape and boards).
5. **Eggs:** painted stainless plates mapped once round each egg (seams, welds, rust and grime runs),
   insulation straps and a clad band, a caged ladder, a manway, pipes into the base, leg bracing, the gas main.
6. **Ground:** patched asphalt roads with kerbs, concrete yards with joints, coarse gravel strips, weeds in the
   cracks, puddles, oil, drive marks to the gates, covered channels between the tanks, overgrown drying beds.
7. **Dressing** (catalog, 269 instances with the containers): round 3 batch 9's pipe runs, elbows, valves,
   control cabinets, palisade panels at the breaches and loose railing panels; IBC tanks, drums, generators, a fuel
   tank, pallets, cars, a skip, tyres, scrap, gas bottles, bins, bollards, street lamps, hydrants, lamps.

Notes:
- The catalog's `railing_2m` and `palisade_fence_panel` collide as solid metal (they stop bullets); the kit's
  railings and fence let bullets pass. So the catalog pieces are used only where that is right (the toppled and
  loose railings, the breach panels); the tank, catwalk and fence lines keep their kit railings and clips.
- In the game the fixtures glow (emissive) but cast no light; interiors take the outdoor ambient. An
  `interiors.ron` entry for the control building and the pump house (darker, warmer inside) is the follow-up once
  someone has walked them.
- Numbers: the static kit is 282.2k triangles (the plant and weir about 210k), 3,684 collision volumes; the
  catalog dressing is about 355k triangles at LOD0 if every instance were in view (cars, lockers, racks and desks
  are most of it), over the 120k planned for props: the props' own LOD1 and the rooms' walls keep what is drawn
  well below that.
- Renders (`renders/extraction_plant_*.jpg`): air, weir, weir_mid, gate, tanks, basin, eggs, pump, pump_in,
  control, control_desk, server.

## Concept art

`art/briefs/extraction_sites/treatment_plant/` (README and `_sheet.jpg`): the weir crossing with its cover pieces,
the control room, a clarifier bridge at eye level, the pump-house hall, the digester eggs and the abandoned basin
with its collapsed gantry. Krea2 Turbo, two seeds each, the better one kept; `gen_concepts.py` regenerates them
(it claims the GPU flag per subject).
