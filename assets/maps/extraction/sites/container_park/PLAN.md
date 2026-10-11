# Container park (recycling park, L2 with an L3 e-waste shed): phase-A plan

Inputs: `design/maps/extraction/LAYOUT.md` ("Container park (recycling park), L2, with an L3 e-waste shed"), the
concept art `art/briefs/showhome_v3_handoff/concept_areas/06_container_park_aerial.png` and
`06_container_park_ground.png`, the greybox in `assets/maps/extraction/src/build_map_data.py` (ring deck, ramps,
skips, the shed block), and the props agent's container-park batch (`rolloff_skip` and its `_rubble`, `_wood`,
`_green`, `_metal` fills, `bottle_bank`, `textile_bank`, `hazmat_cage`, `guard_hut`, `boom_barrier`,
`ewaste_cage`) with the junk batch (`flytip_pile`, `bin_bag_heap`, `scrap_heap`, `tyre_stack`, `skip`).

`plan.py` writes `plan.png` (the plan with a scale bar and a north-south section) and `plan.json` (what phase B
builds from), and prints the travel and sight numbers below. Extra concept art: `art/briefs/extraction_sites/
container_park/` (see the end). The questions for the user are at the end, each with a recommendation.

![plan](plan.png)

## The site

- **Where:** x 797..920, y 586..680 (123 x 94 m), on a flat pad at +1.2, north of the Old Road. The gate K9 is at
  the crossroads with the plant road: the treatment plant's north gate K7 is 190 m due south down that road.
  The river and the Road Bridge (C2) are 180-200 m west, the riverside woods 50 m north, open fields east (the
  embankment field track reaches the east fence).
- **What it is:** a municipal drop-off park built as a one-way drive-through ring. Cars drive up a ramp onto a
  15 m wide deck at +2.5, round it, and tip their waste over the outer edge into 16 roll-off skips standing at
  ground level below, then drive down the other ramp. The deck rings an open courtyard at ground level, the staff's
  yard, with the e-waste shed in it. Skip lorries swap the skips from a service lane round the outside.
- **Why fight here (layout):** height (the deck) against cover (the skips); the courtyard is a pit the ring
  overlooks; the deck sees the Road Bridge (L2, 181 m from the north-west corner: a scoped-gun angle).

## Structures

| Id | What | Where | Height | Notes |
|---|---|---|---|---|
| RING | Ring deck | outer 814..900 x 607..662, courtyard 829..885 x 622..647 | +2.5 | 15 m wide, one way (arrows). Outer 9 m on earth fill behind a retaining wall, inner 6 m on columns over the bays. Railings both edges (1.1 m, hop them), kerbs, two abandoned cars, concrete barriers |
| RAMP_W | Up-ramp | 814..829 x 592..607 | 0 to +2.5 | 9.5 degrees, railed, from the south yard |
| RAMP_E | Down-ramp | 885..900 x 592..607 | +2.5 to 0 | as the up-ramp |
| TUN | Underpass | 852..862 x 607..622 | 2.15 clear | under the south deck into the courtyard: the ground route into the pit |
| BAYS | Covered bays | the inner 6 m all round the courtyard | 2.15 clear | columns every 6 m; pallets, cages, bins, drums, the stores (close quarters) |
| EW | E-waste shed (L3) | 843..871 x 630..640 | 4.0..4.5 | steel frame, mono-pitch sheet roof, clad on three sides, open south; racks of PCs and TVs, cable pallets, two e-waste cages, a forklift. Roof: a jetpack perch in the pit |
| SKIPS | 16 roll-off skips | 10 north (y 662..665), 3 west, 3 east | rims 2.4 | catalog `rolloff_skip*`, long side against the retaining wall, rims level with the deck edge; hollow (see question 4) |
| CMP | Compactor | 900..908 x 608..620 | 3.2 | kit-built below the east deck edge: hopper at deck level, ram housing and closed container on the ground, hydraulic pack, control cabinet. Top non-walkable |
| GHUT | Guard hut | 866, 591.5 | 2.8 | catalog `guard_hut` inside the gate, its window on the barrier |
| BOOM | Boom barrier | 861.4, 592.2 | | catalog `boom_barrier`, arm snapped up; the sliding gate open |
| HZ | Hazardous-waste cage | 874, 590.4 | 2.0 | catalog `hazmat_cage` by the gate: gas bottles, paint tins, drums |
| BANKS | Bottle and textile banks | 831..849 x 594.5..598.5 | 1.6..1.8 | three `bottle_bank`, two `textile_bank`; broken glass round them |
| OFF | Site office | 910, 600 | 2.8 | catalog `site_office` cabin (enterable) in the south-east corner |
| STAIR | Courtyard stair | 882.4..884.8 x 627..643 | 0 to +2.5 | steel stair from the courtyard's north-east corner up to the east deck |
| Service lanes | ground | north y 666..675, west x 800..808, east x 906..916 | 0 | the skip lorries' lane round the outside, tyre marks, a stalled skip lorry (see question 7) |

The fence (see question 2) has the main gate K9, a west pedestrian gate GW, an east service gate GE and a north
breach B1.

## Entries and approaches

| Entry | Where | From | Notes |
|---|---|---|---|
| K9 main gate | 857, 586 (10 m) | the Old Road crossroads and the plant road (A1) | open; boom barrier, guard hut, hazmat cage: the busiest way in |
| GW west gate | 797, 668 (2.5 m) | the riverside footpath (A2), the Road Bridge side | a pedestrian gate onto the west service lane |
| GE east gate | 920, 642 (6 m) | the embankment field track (A4), the east fields | chained, one leaf pushed in: a gap |
| B1 north breach | 842, 680 (5 m) | the meadow and the riverside woods (A3) | two panels flattened by a skip lorry backing in |

Travel to K9 (straight line, sprint 7 m/s): the plant's gate K7 190 m (27 s), the Road Bridge 195 m (28 s), the
self-storage gate 338 m (48 s), the gas station 380 m (54 s), Showhome 411 m (59 s); spawns: S5 East Field
461 m (66 s), S8 Riverside North 530 m (76 s), S4 NE Woods 582 m (83 s), the rest 620-900 m. The park is a
mid-raid site between the plant (L3) and the storage (L3), on the Old Road.

## Cover and sight lines

- **The deck** is the high ground: open, 220 m round, a 1.1 m railing on both edges (bullets pass it). Cover on it:
  two abandoned cars (one with its boot open: loot), concrete barriers at the corners where the one-way lane
  turns, bags and junk dumped at the skip edge. From the outer edge a player looks down over the skip rims into
  the service lane; from the inner edge down into the courtyard (25 m across, 56 m long).
- **The skips** stand against the retaining wall, 2.4 m high: solid walls along the lanes. A player in a lane
  behind a skip is hidden from the deck unless someone comes to the edge and looks down. Inside a skip the walls
  hide you but the deck sees in from above.
- **The courtyard** is the pit: the e-waste shed (three walls) is its only big cover, then the bay columns, cages,
  pallets, the forklift and a few small skips. The bays under the deck are the dark ring round it.
- **The south yard** (between the ramps) has the banks, the guard hut, the hazmat cage and the site office: low,
  scattered cover in the open, all seen from the south deck.
- **Long lines** (2.5-D check, no trees): the deck's north-west corner to the Road Bridge 181 m (the layout's L2,
  clear: keep the west lane and the riverside clear of tall screens); the deck's south edge down the plant road to
  the plant's gate K7 212 m and its control roof 242 m (the plant woods line the road's west side, so it is a
  narrow lane); the e-waste roof sees the deck ring all round (38-60 m) and the north service lane over the deck.

## Verticality

| Level | Where |
|---|---|
| 0 | the pad: the south yard, the service lanes, the courtyard, the bays and the underpass |
| 0.2 | inside the skips (fill up to 1.4 in the rubble and metal ones) |
| 2.0 | the hazmat cage's top (mantle) |
| 2.15 | the ceiling of the bays and the underpass |
| 2.4 | the skip rims (a thin wall top) |
| 2.5 | the deck and the ramps' tops |
| 2.8 | the guard hut and site office roofs |
| 3.2 | the compactor's hopper hood (non-walkable) |
| 4.0..4.5 | the e-waste shed's roof (mono-pitch) |

## Jetpack reach

A full jet lifts the feet 5.65 m (Light; 5.25 Medium, 4.65 Heavy) and a mantle climbs 2.2 m, so a jetpacker stands on
anything up to about 7.8 m above where they took off. Nothing in the park is higher than the shed roof (4.5):

| Place | Height | On foot | With a jetpack | Decision |
|---|---|---|---|---|
| Fence | 2.0 or 2.4 | climb (2.0) or not (2.4) | hops it | see question 2; no ceiling over it |
| Deck from the ground or the courtyard | 2.5 | ramps, the stair | yes | intended: a jet from the pit to the deck is the escape |
| Skip rims | 2.4 | from the deck | yes | standable, thin |
| Guard hut, site office | 2.8 | no | yes | small perches over the gate and the south yard |
| E-waste shed roof | 4.5 | no | yes, from the courtyard or the deck | intended: the pit's high point, seen from everywhere on the ring |
| Compactor | 3.2 | no | yes | non-walkable hood: nobody perches on it |
| Light masts | 6.4 | no | yes | non-walkable lamp heads |

So the jetpack adds the shed roof and the small roofs, and makes the pit less of a trap; no new high nest.

## Loot (L2, the e-waste shed L3)

| Where | Container | Tier |
|---|---|---|
| E-waste shed | two `ewaste_cage` | L3 |
| E-waste shed | a `pc_tower` in the stacks | L2 |
| Guard hut | `first_aid_cabinet`; a `duffel_bag` under the desk | L1, L2 |
| Hazmat cage | `metal_crate` | L2 |
| Site office | `filing_cabinet_2` | L2 |
| Bays (north, west, east, by the underpass) | `gang_box`, `toolbox`, `garage_cabinet`, `metal_crate` | L1-L2 |
| Inside skips N4 (rubble), N8 (green waste), W2 (metal) | `backpack`, `toolbox`, `ammo_box` | L1-L2 |
| The estate car on the south deck | `duffel_bag` in the boot | L2 |
| Compactor | `control_cabinet` | L2 |
| By the textile banks | `backpack` | L1 |

17 spots, two of them L3, all with catalog containers.

## Props

From the container-park batch: 16 `rolloff_skip` (3 rubble, 3 wood, 3 green, 3 metal, 4 empty), 3 `bottle_bank`,
2 `textile_bank`, `hazmat_cage`, `guard_hut`, `boom_barrier`, 2 `ewaste_cage`. Junk: `flytip_pile`, `bin_bag_heap`,
`scrap_heap`, `tyre_stack`, small `skip`s in the courtyard. Earlier batches: `site_office`, `estate_car_open`,
`suv_car_open`, `concrete_barrier`, `water_barrier`, `pallet_empty`, `timber_pallet`, `wheelie_bin`,
`oil_drum`, `drum_cluster`, `gas_bottle`, `jerry_cans`, `garage_cabinet`, `gang_box`, `toolbox`, `metal_crate`,
`pc_tower`, `tv_old`, `office_pc`, `street_lamp`, `traffic_cone`, `light_tower`, plus the containers above.

Kit-built (procedural, as the plant): the deck, ramps, retaining walls, columns and bays, the underpass, railings and
kerbs, the e-waste shed, its racks and the stacks of electronics (cheap boxes with a painted texture behind a few
catalog PCs and TVs), the compactor, the forklift, a stalled skip lorry if wanted (question 7), the fence, the
ground (concrete deck, asphalt yard and lanes, gravel margins, weeds, puddles, tyre marks, broken glass), signs.

## Performance budget (the park in view, everything near)

| Item | Budget |
|---|---|
| Architecture, LOD0 | 60k triangles (deck, ramps, walls and bays 25k, shed and racks 10k, compactor 4k, railings 8k, ground and weeds 13k) |
| Props | 120k triangles, about 180 instances (the 16 skips 30k, the two cars 24k, the rest small) |
| Draw calls | merged per material per 128 m chunk; props instanced per mesh |
| Collision | about 400 kit volumes, the props' own (the skips are hollow: 5-6 volumes each) |
| Textures | the plant's kit (concrete, steel, decals, weeds, signs) plus a painted electronics-stack sheet and a recycling sign sheet (pictograms only, no text) |

## Questions for the user (with recommendations)

1. **What is under the deck?** (a) solid fill all through: the courtyard is a pure pit; (b) columns all through: a
   15 m deep, 2.15 m high dark ring round the pit; (c) the inner 6 m on columns as covered bays facing the
   courtyard, the outer 9 m filled, and a 10 m underpass under the south deck into the courtyard.
   **Recommendation: (c).** It gives the pit a close-quarters edge and a ground way in without making the whole
   ring a cave.
2. **The fence:** (a) a 2.0 m weld-mesh fence a player can climb (mantle), as recycling parks have; (b) a 2.4 m
   palisade like the plant's (no climbing, a jetpack hops it). **Recommendation: (a).** The park is the L2 stop
   between two L3 sites; it should be easy to get in and out of, and the gates still carry most of the traffic.
3. **Out of the pit without a jetpack:** (a) only the underpass; (b) the underpass and one steel stair up to the
   east deck; (c) stairs at two corners. **Recommendation: (b).**
4. **The skips:** (a) hollow, as the catalog builds them: drop in from the deck, climb out where the fill is high,
   three loot spots inside; (b) filled to the rim, solid tops you can walk on from the deck. **Recommendation: (a).**
5. **The e-waste shed:** (a) three walls, open to the south, its roof a jetpack perch; (b) a closed shed with doors
   (a close-quarters room); (c) an open canopy as in the aerial concept. **Recommendation: (a).**
6. **The L3 loot in the shed:** (a) the two e-waste cages unlocked; (b) one cage locked, its key found elsewhere on
   the map. **Recommendation: (a)**, so the park stays L2-friendly; the plant and the storage carry the locked loot.
7. **Cover on the deck:** (a) two abandoned cars, concrete barriers where the lane turns, junk dumped at the skip
   edge; (b) as (a) plus a stalled skip lorry on the north deck (a big wall); (c) a bare deck (a pure sniper loop).
   **Recommendation: (a)**, with the stalled skip lorry in the north service lane instead, where it shields the lane
   from the deck without blocking the deck's lines.
8. **Entries:** the main gate K9, a west pedestrian gate (the riverside path and the Road Bridge side), an east
   service gate (the embankment track) and a north breach (the meadow and the woods). **Recommendation: yes, all
   four.** Fewer would make K9 a choke into an L2 site.
9. **The compactor** (no catalog prop): build it in the kit under the east deck edge by the down-ramp, its hopper at
   deck level, its top non-walkable. **Recommendation: yes.**

## Phase B: built (2026-10-11; the user: yes to all nine)

`assets/maps/extraction/src/container_park.py` builds the park from `plan.json` into the static kit and collision,
with the plant's primitives and art kit, and writes its loot and dressing to `placements.ron`
(`build_map_data.py` skips the park's greyboxes and the gate's greybox hut, and cuts the east hedgerow at the
gates). What is in it: the ring deck (fill, retaining walls with coping and pilasters, slab and columns over the
bays, the underpass, ramps, kerbs, railings, markings, pictogram signs at every skip), the courtyard stair, the
e-waste shed with its racks and stacks, the compactor, the hook-lift lorry in the north lane, the 2.0 m weld-mesh
fence with its four entries, the ground (asphalt, concrete, gravel, weeds, puddles, tyre marks, glass) and 170
catalog props (153 dressing: the 16 skips, the gate's hut, barrier and hazmat cage, banks, the site office, cars, barriers, junk,
shelving, lamps; and 17 loot containers with their spots, two L3).

Numbers: about 27k kit triangles and 240 collision volumes for the park; its props about 150k triangles at LOD0
if all were in view (the skips and the three cars are most of it).
`the_container_park_plays_as_planned` (sim test) checks the deck and ramp heights, the open underpass, the bays'
head room, a hollow skip, the stair, the walkable shed roof, the non-walkable compactor, the fence (stops a walker,
a mantle clears it, bullets pass), the open entries and the loot. Renders: `renders/extraction_cp_*.jpg` (air, gate,
deck, courtyard, bays, lane).

## Concept art

New in `art/briefs/extraction_sites/container_park/` (Krea2 Turbo, two seeds each, the better kept;
`gen_concepts.py` regenerates them, claiming the GPU flag per subject): the courtyard and the e-waste shed, the
gate, the bays under the deck, and the compactor and service lane. They add to the two existing area concepts.
