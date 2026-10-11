# Self-storage (L3, locked units L4): phase-A plan

![site plan](plan.png)

![the block's floors and four viewsheds](plan_details.png)

`plan.py` draws both images and writes `plan.json` from the built layout (`../../data/layout_build.json`) plus the
site data in the script: every building, all 226 storage units with their door states, the gates and breaches,
the aisle cover, the ladders, the loot spots and the perches. It also prints the travel times, the aisle sight
lines and the viewshed shares quoted below. Design metres: x east, y north, z up from the storage yard (the
terrain pad at z 3.5). Phase B builds from `plan.json`, as the plant did.

## The user's answers (2026-10-11)

**Yes to all twelve recommendations** (the questions are at the end of this file). So:
1. The layout as planned: five rows with breezeways through R2 and R4, the two-storey block at 18 x 56 m with its
   walkway, external and internal stairs and the covered loading bay, the office and the vehicle canopy at the gate.
2. Fixed door states now (up, half up at 1.35 m, ajar, closed); interactive roll-up doors later, with item 3.
3. Locked L4 units open later by a key (one random unit key a raid in the office's key cabinet, rare keys elsewhere)
   or a loud crowbar. Until the game has a roll-up door mover and key items, they are built shut with their loot
   spots marked `locked`.
4. Four locked units.
5. Two gates (the rear gate on the north fence) and three breaches; jetpackers hop the fence.
6. The cover as planned (99 pieces, 23 vehicles); swap up to eight vehicles for skips and pallets if the frame
   budget pushes back.
7. Walkable row roofs with low cover only, ladders at both ends, no parapets.
8. Ask the props agent for a camper van, a cage trolley and a pallet truck; stand-ins until then.
9. Interior light as at the plant (emissive fixtures, an `interiors.ron` entry after a walk-through).
10. Roll-up curtains and the block's partitions are sheet metal (wallbangs); the row walls and spine are concrete.
11. The abandoned story as planned.
12. The concept's colours: teal doors and fascia on beige, the green palisade.

Sources:
- `design/maps/extraction/LAYOUT.md`: "Self-storage — L3 (locked units L4)", K8, the Forest Track and O1, the NE
  woods path, the S4 and S5 spawns, question 7;
- `art/DIRECTION_LOG.md` 11 (no image-to-3D for maps), 19 (the world is abandoned), 21 (the props' quality bar,
  16-player raids), 23, 24;
- the concept art `art/briefs/showhome_v3_handoff/concept_areas/07_self_storage_aerial.png` and `_ground.png`;
- the greybox already on the map, and the treatment plant's plan and build as the template.

The concept art sets the look (teal roll-up doors between beige concrete pilasters, grey corrugated roofs with a
teal fascia, a green palisade, a two-storey block with a teal-green lower band, a small office at the gate). The
layout sets the size, the rows and the gates.

## The site

The rect is 140 x 128 m: x 1077..1217, y 762..890 (1.79 ha). It sits in the NE pocket, behind the highway:
- the highway cutting is about 70 m to the west;
- the NE woods are to the north;
- the east field and S5 are to the east;
- the storage road runs south to the Old Road, U1 and the gas station.

The yard is flat at z 3.5. Around it the ground does three different things:
- **south:** it rises about 1.8 m over 20 m toward the road, so a bank outside the south fence looks over it;
- **north:** it drops about 2.5 m to the woods;
- **east:** it drops about 2 m to the field.

A **2.4 m green palisade** runs round the rect. It is built like the plant's: a mantle reaches 2.2 m, so nobody
climbs it on foot. Its collision stops at its top, so a jetpacker hops it. Bullets pass between the pales.

### Ways in

| Id | Where | What |
|---|---|---|
| K8 | south, (1145.5, 762) | The front gate (layout K8). A cantilever sliding gate has run two-thirds open off its track (6 m clear). The storage road comes in here, and a dead car blocks the exit lane. |
| GR | north-west, (1087, 890) | The rear gate: a double gate with one leaf hanging open (3 m). The Forest Track (from O1 and C1) and the NE woods path (from S4) both end here. **Change from the greybox:** its gap was in the west fence at y 880; it moves to the north fence, where both paths arrive. |
| B1 | east, (1217, 868) | Two panels cut by thieves and folded back, toward the east field and S5. |
| B2 | west, (1077, 833) | An SUV rammed through the fence; its nose sits in the west lane. Toward the highway and the NE copse. |
| B3 | north, (1183, 890) | The bank slipped and three panels lean out over the drop, at the north end of aisle A5. Toward the NE woods. |

So there are two gates, three breaches, and a jetpack hop anywhere on the fence. The plant had the same rule
from the user: no vaulting, more gaps.

## The buildings

| Id | What | Size (m) | Heights | Purpose and play |
|---|---|---|---|---|
| R1-R5 | Five single-storey rows of roll-up units (the layout's rows) | 8 x 80 each, N-S, 12 m aisles between | roof +3.0 (fascia lip +3.15) | Each row is two units back to back: 3.85 m deep, 3.2 m pitch, 2.6 m doors. There are 22 units on each long face, and an end unit with a 4.6 m door at each end facing the lanes, so 226 units in all. R2 and R4 each have a **covered breezeway**, one unit wide (3.2 m), at staggered places (R2 at y 844-848, R4 at y 822-825). It is a dark tunnel through the row and a flank between two aisles. A line through a breezeway is at most 32 m, because the next rows stop it. |
| H | The two-storey block (climate-controlled units) | 18 x 56 (x 1189..1207, y 806..862) | floors 0 and +3.6, roof +7.2, parapet to +8.2 | **Ground floor:** the goods-in hall behind the loading dock (two dock doors, one stuck at 2.4 m, the internal stair, a dead goods lift); a central corridor with indoor units on both sides; a cross corridor to side doors west (onto A5) and east (onto the east lane); a north door; drive-up units on both outer faces. **Upper floor:** exterior-access units off the walkway, a central corridor with indoor units, deep units on the east side, two fire doors onto the walkway (north end and mid-way), and the roof hatch. This is the close-quarters ground the layout asks for. |
| WK, ST | The upper walkway and its external stair (the brief's) | 1.8 wide x 56, a stair of 8 m | +3.6 | A railed gallery along the block's west face over A5, on posts. The steel stair at its north end comes down to the north lane. Its south end meets the loading-bay canopy (a 1.4 m mantle up). |
| LB | Covered loading bay | canopy 23 x 16 | dock +1.2, canopy +5.0 | A flat steel canopy on three columns over the dock along the block's south face. The dock has steps at its west end and a ramp at its east end, and a box truck is backed up to it. The canopy top is a walkable perch over the apron and the gate. |
| OF | Office and reception | 18 x 12, at the gate | floor 0, roof +3.6, parapet to +4.2 | Its south wall is the fence line, so its windows look out through the bars at the road. Rooms: reception and shop (counter, a retail wall of boxes, tape and padlocks, a glass front door onto the gate lane); the manager's office (**the key cabinet** with the unit keys, a desk with a floor safe, filing cabinets); the CCTV and staff room (monitors, lockers, a kitchenette); a WC. A back door leads north into the yard. A wall ladder on the west wall goes to the roof. |
| VC | Vehicle canopy (RV and van bays) | 34 x 12, along the south fence | canopy +4.2 | Four open bays with a corrugated back wall on the fence line: a box truck (the layout's camper stands here; the catalog has no camper yet), a pickup, an empty bay with an oil stain, a panel van. The roof is a low perch. |
| GI | Gate island | 2 x 12 | kiosk 2.6 | The keypad kiosk and the boom barrier between the in and out lanes. |
| SY | Skip yard | 18 x 20, north of the block | | Two roll-off skips, two dumpsters, bin bags and a fly-tipped heap. |

## Which units open

Most of the 226 units stay **closed and padlocked** (decor). The rest come in six kinds, set per unit in
`plan.json` (`door_raise` gives the curtain's height):

| State | Door | Count | Play |
|---|---|---|---|
| **up** | fully raised (2.45 m) | 4 (one of them, O6, is a row's end unit) | Walk in. **Open L3 units** with themed interiors, some spilling into the aisle as cover. |
| **half** | raised to 1.35 m | 2 in the rows + 2 in the block | Crouch in (the crouch capsule is 1.25 m) or **slide under**. Open L3 units, the risky ones: you are low and slow going in, and an enemy sees your legs under the door. |
| **locked** | closed, a disc lock and an orange overlock tag | 3 in the rows + 1 in the block | **L4.** The interior and the loot spot are built now and marked `locked` (like the plant's server room). They wait for a roll-up door mover and a key or crowbar in the game (question 3). |
| **ajar** | the catalog `roller_door_ajar` (0.5 m) | 5 | Nobody fits under. Three have a duffel bag or backpack pulled half out under the curtain: L1 or L2 loot you take from the aisle. Two are decor. |
| **looted** | up, emptied | 4 in the rows + 1 in the block | Cover and a pocket to duck into, with no loot (one is a squatter's camp with an L1 cool box). |
| **closed** | padlocked | 208 | Decor. The curtain is sheet metal, so a bullet goes through it into the unit, and the spine wall behind stops it (question 10). |

The open and locked units:

| Tag | Unit | State | Theme | Tier |
|---|---|---|---|---|
| O1 | R1W17 (west lane) | up | A contractor's unit: workbench, tool chest, gang box, cable drum, timber spilling out | L3 |
| O2 | R2E04 (A2) | up | A move-out left half done: wardrobe, chest of drawers, sofa and mattress spilling into the aisle, the removal van backed up to it | L3 |
| O3 | R3W16 (A2) | half | A prepper's stash: weapon crate, ammo crates, jerry cans, shelving | L3 |
| O4 | R4E09 (A4) | half | An electronics reseller: server rack, network cabinet, PC towers, boxed stock | L3 |
| O5 | R5W03 (A4) | up | A hoarder: boxes to the ceiling, a fly-tip heap, a duffel bag | L2 |
| O6 | R5N00 (north lane) | up | A classic-car garage (end unit, 8 m deep): a sedan, a tool chest, tyres | L3 |
| H0_pharm | block ground floor | half | Pharmacy stock: first-aid cabinets, a metal crate, boxed supplies | L3 |
| H1_guns | block upper floor, off the walkway | half | A gun collector's unit: weapon case, ammo boxes | L3 |
| K1 | R1E10 (A1) | locked | weapon crate | L4 |
| K2 | R3E05 (A3, the main aisle) | locked | floor safe, metal crate | L4 |
| K3 | R4W18 (A3) | locked | weapon crate, ammo crate | L4 |
| H1_lock | block upper corridor | locked | weapon crate, floor safe | L4 |

They are spread out so that every aisle, the west lane and the block each have one open unit, and the three row
L4s sit in the two aisles nearest the gate (A1, A3).

## Cover and sight lines

**The aisles are 80 m long between the row ends, and 128 m fence to fence**, because the aisles open onto the
north lane and the south apron, and the palisade is see-through. Each aisle gets three **stations** of cover,
staggered from aisle to aisle:
- a station's pieces cover about two-thirds of the width at standing height;
- each station leaves a 3.5-6 m walking gap, on alternate sides from one station to the next;
- so a line down the aisle meets a station every 20-30 m, every station has a way past, and there is cover within
  about 10 m of any spot.

More pieces stand at the aisle mouths in the north lane and the apron. The pieces tell the site's story:
- vans with their back doors open;
- the removal van at the half-done move-out;
- the moving truck parked across the main aisle with its ramp down;
- roll-off skips, pallet stacks, concrete pipes and scrap heaps;
- the contractor's shelving dragged out;
- the hoarder's boxes;
- IBC tanks and drums;
- condenser units behind the block.

In all there are 99 pieces, 23 of them vehicles (see the budget).

The longest standing line at chest height (1.3 m) down each lane, fence to fence, comes from `plan.py`. It counts
bands at least 0.75 m wide; a sliver that only one exact spot sees down does not count.

| Lane | Longest line | Share of the width with a line over 45 m | Median |
|---|---|---|---|
| West lane | 55 m | 29 % | 43 m |
| A1 | 62 m | 22 % | 44 m |
| A2 | 51 m | 27 % | 44 m |
| A3 (the main aisle from the gate) | 72 m (the gate to the moving truck) | 51 % | 55 m |
| A4 | 54 m | 93 % | 52 m |
| A5 | 51 m | 100 % | 48 m |
| East lane | 44 m | 0 % | 36 m |
| North lane (E-W) | 53 m | 69 % | 51 m |
| South apron (E-W) | one 1 m band runs 123 m along the fence side of the yard; the rest is 55-77 m | 89 % | 63 m |

So the aisles are AR fights at 35-60 m with cover every station. The main aisle keeps one longer line from the gate
to the truck (72 m), which is a gate entry under fire. The apron is an open yard by design: the gate, the office,
the canopies and the dock face each other across it.

**Perches** (2.5-D viewsheds, `plan_details.png`): the share of the site's open ground where a standing player's
chest is visible.

| Perch | Eye above the yard | Sees | Mostly |
|---|---|---|---|
| Block roof | 8.8 | 40 % | A5 and the east lane (84-85 %), A4 (35 %), the apron's east half, the north lane |
| Walkway | 5.2 | 27 % | A5, the east lane |
| Loading-bay canopy | 6.6 | 32 % | the apron and the gate |
| A row roof (R3) | 4.6 | 24 % | its two aisles (80-85 %) and nothing else |
| Office roof | 5.2 | 41 % | A2 (66 %), A3, the apron |
| Vehicle canopy | 5.8 | 35 % | the west lane and A1, the apron's west half |
| The bank outside the south fence | 3.1 | 23 % | the apron, A3 up to the truck (28 %) |

No perch sees more than half the site. Each row roof sees only its own two aisles. The block roof is the
strongest perch, and it is countered from the R5 roof (12 m away), the walkway, the loading-bay canopy and its
hatch.

## Verticality and jetpack reach

A full jet lifts the feet 5.65 m (Light halo; 5.25 Medium, 4.65 Heavy), and a mantle climbs a ledge up to 2.2 m
above the feet. So a jetpacker can stand on anything up to about 7.85 m above where they took off.

| Place | Height | On foot | With a jetpack | Decision |
|---|---|---|---|---|
| Fence | 2.4 | no (a mantle reaches 2.2) | hops it | intended: no ceiling over it |
| Row roofs | 3.0 (lip 3.15) | 10 caged wall ladders (catalog `wall_ladder`, one at each end of each row on alternate faces); a mantle from a van roof (2.4), a skip rim (2.8), a box truck (3.2) or a 1.6 m pallet stack | yes, from the ground | intended: everyone gets up; low cover only (box vents 0.6 m, flush rooflights); 12 m aisles are a jet hop between roofs |
| Office roof | 3.6 (parapet 4.2) | the wall ladder | yes | intended: a low perch over the gate lane |
| Vehicle canopy | 4.2 | a mantle from the box truck in bay 1 | yes | intended |
| Walkway | 3.6 | the external stair, the internal stair and the fire doors | yes | intended |
| Loading-bay canopy | 5.0 | a mantle from the dock truck's box or the walkway's end | yes | intended |
| Block roof | 7.2 (parapet top 8.2) | the hatch ladder from the upper corridor | from the walkway, the canopy or a row roof; **not from the ground** (7.85 < 8.2) | intended: the highest place, with three ways up and a counter from the R5 roof |
| HVAC units on the block roof | 8.7 | from the roof | yes | not a nest: 1.5 m over the roof inside the parapet, and more exposed than the parapet |
| Lamp and CCTV poles | 6.4 | no | no: thin, non-walkable caps | nothing to stand on |

The highest standing point is the block roof, about 9 m above the yard. There is no zipline.

## Spawns and timing

Straight lines at a sprint of 7.0 m/s to the nearest way in:

| From | To | Distance | Time |
|---|---|---|---|
| S5 East Field | K8 (or B1, the same) | 148 m | 21 s |
| Gas station | K8 | 176 m | 25 s |
| O1 Overpass | GR | 192 m | 27 s |
| U1, east mouth | K8 | 200 m | 29 s |
| S4 NE Woods | B3 (GR 210 m) | 206 m | 29 s |
| S8 Riverside North | GR | 437 m | 62 s |

Both east spawns that face the pocket arrive within 30 s:
- S5 comes in from the south and east (K8, B1), into the apron, the office and the block;
- S4 comes in from the north (B3, GR), into the north lane and the skip yard.

They meet in the aisles and around the block. Later traffic comes through O1 (the Forest Track, to GR) and U1
(the road, to K8).

## Loot (31 spots: 4 L4, 9 L3, 11 L2, 7 L1)

| Where | Container | Tier |
|---|---|---|
| Office, manager's office | `key_cabinet` (the unit keys: they open the L4 units), `floor_safe` under the desk | L3, L3 |
| Office | `filing_cabinet_4`; the CCTV room's `network_cabinet`; the staff room's `locker_bank`; the till (`shop_counter`) | L2, L2, L2, L1 |
| Open units O1-O6 | per theme: `tool_chest` and `gang_box`, `wardrobe` and `chest_of_drawers`, `weapon_crate` and `ammo_crate`, `server_rack_open` and `network_cabinet`, `duffel_bag`, `tool_chest` | L3 (O5 L2) |
| Block units H0_pharm, H1_guns | `first_aid_cabinet` and `metal_crate`; `weapon_case` and `ammo_box` | L3 |
| Locked units K1-K3, H1_lock | `weapon_crate`, `floor_safe` and `metal_crate`, `weapon_crate` and `ammo_crate`, `weapon_crate` and `floor_safe` | L4 (locked) |
| Ajar doors | `duffel_bag` or `backpack` pulled half out under the curtain (3) | L2, L1, L2 |
| Squatter's unit | `cool_box` | L1 |
| Loading bay | `gang_box` on the dock, a `duffel_bag` in the truck's load bay; the goods-in hall's `garage_cabinet` | L2 |
| Roofs | an `ammo_crate` by the block's HVAC, a lookout's `backpack` on R3 (both exposed) | L2 |
| Vehicles and bins | the panel van's `backpack`, the pickup's `toolbox`, two `dumpster`s | L1 |

The loot tables are `storage_common` (L1), `storage_household` (L2), `storage_valuable` (L3) and
`storage_locked` (L4), in the plant's naming style. The game side fills them.

## Look and story (DIRECTION_LOG 19: abandoned, stylized)

- **Materials**, from the concept and the catalog's storage batch:
  - roll-up doors: teal curtains (the `roller_door` prop's `door_teal`, linear (0.22, 0.40, 0.38)) in beige concrete
    jambs and pilasters (its `store_grey`);
  - rows: grey corrugated roofs with a teal fascia, gutters and downpipes;
  - the block: beige with a teal-green lower band;
  - the fence: a green palisade;
  - asphalt with patches, cracks, oil, puddles and weeds along the walls.
- **The kit doors match the catalog door.** The 226 doors are built in the kit with the catalog door's measures
  and materials (about 110 triangles each). The catalog `roller_door` is 1,520 triangles, which would be 340k for
  all 226 doors. Only the five ajar doors use the catalog prop.
- **What happened here:**
  - the site was abandoned mid-eviction: orange overlock tags on unpaid units, some of them the L4s;
  - a tenant's move-out stopped half done (the removal van and the moving truck);
  - thieves cut the east fence and kicked in a door;
  - someone camped in a unit;
  - evicted tenants' things were fly-tipped in the skip yard;
  - an SUV went through the west fence;
  - a car died in the gate's exit lane.
- **Weathering:** rust runs from the gutters, grime at the door bottoms, dead leaves in the corners, moss on the
  roofs, faded parking-bay lines in the apron. All stylized, no photoreal grime.

## Props

**From the catalog:**
- the storage batch: `roller_door_ajar` x5 and `wall_ladder` x11;
- vehicles: `panel_van*`, `suv_car*`, `suv_car_open`, `sedan_car*`, `pickup_truck*`, `moving_truck`;
- junk: `rolloff_skip*`, `skip`, `dumpster`, `scrap_heap`, `flytip_pile`, `bin_bag_heap`, `tyre_stack`;
- building materials: `pallet_empty`, `block_pallet`, `timber_stack`, `insulation_rolls`, `tarped_stack`,
  `concrete_pipe`, `cable_drum`, `pipe_stack`;
- industrial: `ibc_tank`, `drum_cluster`, `jerry_cans`, `generator_standby`, `fuel_tank_bunded`, `gas_bottle`,
  `hazmat_cage`;
- furniture and household: `sofa`, `mattress`, `wardrobe`, `chest_of_drawers`, `tv_old`, `box_*`, `suitcase*`,
  `bicycle`;
- office: `office_desk`, `filing_cabinet_*`, `key_cabinet`, `floor_safe`, `locker_bank`, `office_pc`,
  `server_rack_open`, `network_cabinet`, `shop_counter`, `shop_shelf`, `water_cooler`, `office_chair`,
  `printer_copier`;
- the loot containers named above;
- utilities: `boom_barrier`, `street_lamp`, `bollard_*`, `fire_hydrant`, `litter_bin`;
- lighting: `led_panel`, `flush_light`, `wall_lantern`.

**Built in the kit (procedural, in phase B):** the rows, the doors in every state, the breezeways, the block, its
partitions, stairs and walkway, the office, the canopies, the dock, the gate and its kiosk, the fence and its
breaches, unit plates, disc locks, overlock tags and the ground.

**Missing from the catalog (question 8):**
- a camper van (the layout's camper);
- a cage trolley and a pallet truck;
- pallet racking (for the goods-in hall);
- a boat on a trailer (for an RV bay);
- a CCTV camera on a pole.

Box trucks, pallet stacks and kit parts stand in until they exist.

## Performance budget (the site in view, everything near)

| Item | Budget |
|---|---|
| Architecture, LOD0 | 130k triangles: rows 45k (226 kit doors plus shells, fascia, gutters, roof vents), the block 35k, the office 12k, canopies and the dock 6k, the fence 10k, ground, decals and weeds 20k. The plant and weir were about 210k. |
| Props | about 300 instances, instanced per mesh. LOD0 is about 330k if every one were in view, and the 23 vehicles are about 280k of that. The rows hide most of them, and the props' LOD1 takes over with distance. Phase B swaps up to eight vehicles for skips and pallet stacks if the frame budget needs it. |
| Draw calls | the site spans four 128 m map chunks: about 25 kit materials each (about 100), plus instanced props |
| Collision | 1,400 or fewer convex volumes (a door and a partition per unit, the block's cells, the cover), 20 or fewer player clips |
| Textures | one new 2k atlas (the roll-up curtains in four states of wear, unit plates, overlock tags, hazard stripes); the rest from the plant's and Showhome v3's families |
| Light | the sun only. The fixtures in the block and the office are emissive; an `interiors.ron` entry follows once someone has walked them (as for the plant) |

## Phase B: how it gets built (after the answers)

As the plant did:
- **Code:** `src/storage.py` (with `plant_kit.py`'s parts reused for frames, decals and weeds) and
  `src/paint_storage.py` (the door atlas), called from `build_map_data.py`. Its greybox goes: the five rows, the
  indoor block, the office, the camper, the storage fence and the stair wedges.
- **Placements:** the units' loot spots and catalog props go into `placements.ron`, alongside the plant's.
- **Sim test:** `the_self_storage_plays_as_planned` in `vetf_sim maps::extraction`. It checks:
  - the fence (stops a player, a jet clears it, both gates are open);
  - the half-up doors (a crouching player gets in, a standing player does not);
  - the closed and locked doors stop players;
  - every ladder reaches its roof;
  - the roof and walkway heights;
  - nothing walkable above the block roof;
  - a clear walking lane past every cover station;
  - the loot.
- **Renders:** `renders/extraction_storage_*.jpg` (an aerial, an aisle, an open unit, the office, the block and
  its walkway, the rooftops, the indoor corridor).
- **Shared files:** I touch only my own hunks of `build_map_data.py`, `blender_build.py`, `tests.rs` and `NOTES.md`,
  because the container-park agent works in the same files.

## Phase B: as built (2026-10-11)

The site is built: `src/storage.py` (the kit, the dressing, the loot), `src/storage_mats.py` (its materials and
render views) and `src/paint_storage.py` (the beige and teal render, the curtain atlas in four states of wear, the
teal sheet metal, the fence mesh). `build_map_data.py` calls it in its own marked blocks and drops the site's
greybox. Everything follows `plan.json` (the rows, all 226 units and their door states, the block's units, the
gates and breaches, the loot), except where this list says otherwise.

What changed from the plan, and why:
- **Cover stations.** The plan's boxes for the cover were too low or too narrow to stop a line at chest height. The
  build places its own stations instead: 29 of them (four or five per aisle), 116 pieces sized by their chest-height
  width, each with a 3.5-6 m walking gap on alternate sides. Seven cars stand between the stations, and the pieces
  at the aisle mouths come from the plan. The 23 vehicles are as planned. A sim test walks every aisle and sweeps it
  at 1.3 m.
- **The moving truck in A3** stands at 50 degrees, not straight across, so A3 keeps a walking gap past it. The
  72 m line from the gate to the truck is gone.
- **Chest-height lines (exact, from the deployed collision and props, bands 0.75 m wide):** west lane 56 m, A1
  44 m, A2 50 m, A3 61 m, A4 54 m, A5 53 m, east lane 57 m. The plan had 44-72 m.
- **The ajar doors** are kit doors (open 0.5 m at the foot, collision above that). The catalog's `roller_door_ajar`
  rendered off-white at first. The teal version that came later is a whole unit with its own frame and back box, so
  it does not fit the rows' piers, and the kit doors stay. The ladders stay kit-built as well (caged, with grab hoops
  over the fascia).
- **Pallet stacks and condenser stacks** are kit geometry (two boxes per pallet, one collision box per stack)
  instead of catalog props: hundreds of pallet instances would have cost more than their look is worth.
- **New props** from the props agent (answer 8):
  - the camper van, in RV bay 1 and the SE corner (box trucks stood in);
  - cage trolleys at the move-out, by the moving kits for sale and in the goods-in hall;
  - pallet trucks in the hall, on the dock and by the yard's pallet stack.
- **The layout's hay stack** at (1209, 855.6) stood inside the yard; `build_map_data.py` now skips hay stacks on
  the site.
- **The sim test** is six tests in `game/crates/vetf_sim/src/maps/extraction/storage_tests.rs`:
  - `storage_fence_gates_and_breaches`;
  - `storage_rows_doors_and_roofs` (roofs at +3.0 and a jump-mantle onto them, a half door a crouching player
    passes and a standing one does not, a closed curtain that stops players and bullets, the breezeways);
  - `storage_block_stairs_walkway_and_canopy` (the walkway, block roof, canopies, office, dock heights, every stair
    and the parapet out of jet reach);
  - `storage_loot_matches_the_plan`;
  - `storage_aisles_have_lanes_and_broken_lines` (a walking route down every aisle, no line over 80 m);
  - `storage_has_no_nest` (nothing walkable above the block roof that a jet and a mantle reach).

**The locked L4 units open with their keys** (game/DESIGN_DELTAS.md section 76, answers 2-4).
- Each unit's roll-up door is a kit node of its own with its own collision, and the game raises it.
- F moves it only for a player holding its key.
- The office's key cabinet holds three of the keys every raid, and the floor safe holds the fourth.
- Their loot spots stay marked `locked: true`.

The loot is 31 spots, each in a container: 4 L4, 9 L3, 11 L2 and 7 L1, as planned. Its tables are defined in
`game/assets/data/loot.ron`:
- `storage_common`, `storage_household`, `storage_valuable`, `storage_electronics`, `storage_medical`,
  `storage_weapons`, `storage_keys`, `storage_safe` and `storage_locked`;
- each with items from the game's own lists and the lowest tier each turns up at.

Interior light: `interiors.ron` has the block's ground floor, goods-in hall and upper floor, and the office (answer
9). No one has walked them yet, so the numbers are a first guess.

| Item | Plan | Built |
|---|---|---|
| Architecture, LOD0 | 130k triangles | 161k (the curtains' ridges, the roof decking and the block's interiors) |
| Collision | 1,400 or fewer volumes | 1,076 (4 of them the locked doors, which move) |
| Props | about 300 instances, about 330k triangles at LOD0 | 457 instances (31 loot containers, 426 dressing), 684k at LOD0 if all were in view; the 23 vehicles are 291k of it, the 143 box stacks in the units 68k |
| Textures | one new 2k atlas | the curtain atlas, the beige and teal render, teal sheet metal and the fence mesh (2k each, with normal maps) |

The props are over the plan. Most of them stand inside units, behind the rows. If `VETF_PERF=1` shows the site too
heavy, swap vehicles for skips first (answer 6), then thin the box stacks in the closed units.

Renders: `../../renders/extraction_storage_*.jpg` (air, gate, aisle, aisle_mid, block, roofs, unit, office,
corridor, walkway, garage, hall, moveout). `blender_build.py --render storage_air ...` makes them.

Still to do:
- a walk-through to tune the interior light;
- an inventory, so the containers' guns, halos and rounds can be carried (today only the keys spawn);
- a crowbar for the locked units (answer 3's loud way in);
- pallet racking, a boat on a trailer and a CCTV pole (answer 8's rest; kit parts stand in).

## Open questions for the user (each with a recommendation)

1. **Layout.** Five rows of 8 x 80 m with 12 m aisles (the layout), plus covered breezeways through R2 and R4.
   The two-storey block shrinks from the greybox's 22 x 82 m to 18 x 56 m. It gets the brief's external stair and
   walkway, the layout's internal corridors and stair, and the covered loading bay. The office and a vehicle canopy
   stand at the gate. *Recommendation: yes.*
2. **How players get into open units.** The doors are fixed: up (walk in), half up at 1.35 m (crouch or slide
   under), ajar at 0.5 m (decor, or a bag pulled out under it). The alternative is interactive roll-up doors that F
   raises and lowers, which needs game code (`interact.rs` only swings doors about a vertical axis today).
   *Recommendation: fixed states now, interactive doors later together with question 3.*
3. **Locked L4 units: keys, a crowbar, or both?** *Recommendation: both, later.*
   - **Keys:** the office's key cabinet holds one random unit key per raid. More keys are rare drops in L3
     containers elsewhere. A key is single use.
   - **Crowbar:** a loud breaching tool, about 4 s, consumed.
   - **Now:** the four units are built with their interiors and with loot spots marked `locked`, and their doors
     stay shut. The game needs a vertical roll-up door mover and key items.
4. **How many locked units:** four (three in the rows, one in the block), or more? *Recommendation: four for the
   slice; a few more can be switched on in `plan.json` without new art.*
5. **Ways in.** Two gates (the rear gate moves to the north fence, where the Forest Track and the NE woods path
   end) and three breaches (east, west, north), plus jetpack hops. *Recommendation: yes; it follows your fence answer
   for the plant.*
6. **Aisle cover density.** There are three staggered cover stations per aisle, 99 pieces in all, 23 of them
   vehicles. The longest lines in the aisles are 51-62 m, and 72 m from the gate up the main aisle.
   *Recommendation: yes. If the frame budget pushes back, swap up to eight vehicles for skips, pallets and pipes.*
7. **Rooftops.** The row roofs are walkable, with low cover only and ladders at both ends of every row. The
   rooflights are flush and walkable (no breakable glass yet). *Recommendation: yes, with no parapets on the rows:
   a roof is a strong but exposed angle.*
8. **New props for the props agent:** a camper van, a cage trolley, a pallet truck, pallet racking, a boat on a
   trailer, a CCTV camera pole. *Recommendation: ask for the camper van, the cage trolley and the pallet truck now;
   stand-ins until then.*
9. **Interior light.** The block's corridors and the office use emissive fixtures, as the plant does. In the game
   interiors take the outdoor ambient for now. *Recommendation: as the plant; an `interiors.ron` entry after a
   walk-through.*
10. **Wallbangs.** The roll-up curtains and the block's indoor partitions are sheet metal: bullets pass with a
    loss. The row walls and the spine wall are concrete block and stop them. So a closed door is not cover, but the
    row behind it is. *Recommendation: yes.*
11. **The abandoned story:** overlock tags, the half-done move-out, the thieves' breach, the squatter's camp, the
    fly-tip heap, the SUV through the fence, the car dead in the gate. *Recommendation: yes.*
12. **Colours:** the concept's teal doors and fascia on beige, and the green palisade. *Recommendation: yes. Its
    one accent colour (teal) also reads at a distance as "the storage site".*

## Concept art

`art/briefs/extraction_sites/self_storage/` (README and `_sheet.jpg`): an aisle at eye level with its cover, an
open unit seen from inside under a half-raised door, the reception, the two-storey block with its walkway and
the loading bay, the rooftops, and the block's indoor corridor. Krea2 Turbo with no LoRA, two seeds each, and the
better one kept. `gen_concepts.py` regenerates them (it claims the GPU flag per subject).

What they settle for phase B:
- unit side walls and the block's partitions are corrugated steel, with steel mesh from the partitions up to the
  ceiling in the block (bullets and sight pass the mesh, players do not);
- the half-up curtain reads well at about 1.35 m;
- the rows' roofs have box vents and flush rooflights, and the ladders end in two grab hoops over the fascia;
- the block has a teal-green lower band, the dock has a leveller and bumpers, and the bays have yellow lines.

They are mood only. The concept places the block's stair half-way along the walkway; the plan keeps it at the
north end, where it leaves A5 clear.
