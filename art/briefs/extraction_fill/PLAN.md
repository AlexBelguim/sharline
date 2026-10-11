# Extraction map: filling the empty parts, and a cul-de-sac for the Showhome (phase A)

**Phase A: a plan and pictures only. Nothing here is built** until the user picks. Sources: the built map
(`assets/maps/extraction/`, its `data/layout_build.json`, `game/assets/maps/extraction/vegetation.json`), the layout
(`design/maps/extraction/LAYOUT.md`), Showhome v3 and its extension (`assets/maps/showhome_v3/`), the prop catalog
and the site plans of the other agents. The user asked:

> "should we start filling in the maps more empty parts? also the road around the show room is kind weird and
> should we add some more house around it to make a small cull the saq?"

| File | What it is |
|---|---|
| `fill_zones_map.jpg` | The whole map: fill zones 1-9 numbered and coloured, the cul-de-sac area A, the mid-field cover pass M1-M13, the existing POIs, the sites other agents own (hatched), spawns, extracts, and the exposed stretches of likely routes (red) |
| `culdesac_now.jpg` | The Showhome surroundings today: what makes the road read wrong |
| `culdesac_option_A.jpg`, `_B.jpg`, `_C.jpg` | The three cul-de-sac options on the same top-down render |
| `concepts/` | Concept art (Krea2): the cul-de-sac street and three fill places |
| `src/render_topdown.py` | Blender 5.2: north-up orthographic renders of the built map (`renders/topdown_*.jpg`), read-only |
| `src/analyse.py` | Cover distance, "nothing here" distance, a route model and the before/after numbers (`data/analysis.json`) |
| `src/proposals.py` | **Every coordinate of this plan** (zones, pieces, mid-field pass, the three options) and a footprint check against the owned sites, the river, the highway and Showhome v3 (`python proposals.py`: no conflicts) |
| `src/markup.py`, `src/budget.py` | The images; the budget table (`data/budget.json`) |

Design frame throughout: metres, x east, y north, z up (the layout's).

![fill zones](fill_zones_map.jpg)

## 1. What is empty, and why it matters

`analyse.py` rasterises the built map at 2 m and measures three things over the **open ground** (everything that is
not woods, a POI, Showhome v3, the river channel, the highway corridor, the nursery or the dike: 68 ha, 48 % of the map):

- **Cover distance:** how far to the nearest thing to duck behind (woods, buildings, hedgerows, ditches, hay, pylons,
  every colliding tree outside the woods, the highway slopes, the dike foot).
- **Content distance:** how far to the nearest reason to be there (a POI, a field structure, a crossing, the chapel).
- **Traffic:** shortest sprint paths (river only at C1-C3, the highway slower except at U1 and O1) for 46 rotations a
  16-player raid runs: each spawn to its first loot, POI to POI, and POI to the extracts of each side, weighted by
  how many players run them. A stretch counts as **exposed** where cover is more than 20 m away.

What it finds:

- **The map is not short of cover. It is short of places.** Hedgerows every 60-80 m keep 77 % of the open ground
  within 20 m of cover and all of it within 47 m. What reads as empty is the long run of field, hedge, field with
  nothing to loot, no landmark and no story between the POIs. 3.2 ha of open ground is more than 150 m from anything.
- **The busiest rotations still have long exposed runs.** Showhome to the container park (the map's main rotation)
  is 88 m exposed, with a 60 m run across the verge east of the Showhome. Substation to the sluice is 81 m in one
  run along the dike. S2 to the farm is 117 m exposed. The container park to X4 is 193 m.
- **Spawn spread is uneven.** To the edge of the nearest loot site, S2 Dike West is 49 s and S8 Riverside North 50 s
  away; S5 East Field is 12 s. S1 West Fields is 35 s.
- **The extract runs that cross open fields:** X4 (pylon field, substation), X6 (the south fields), X3 (along the
  dike), and X1 and X5 through C1 and O1 (wooded, fine).

| Empty area found | Size | Cover gap | Traffic | Becomes |
|---|---|---|---|---|
| South fields (F_SW_A/B), centred (334, 88) | 4.9 ha | 47 m (the map's worst) | low, S2 and X6 runs | zone 3 |
| Pylon field, centred (1025, 424) | 3.7 ha | 44 m | medium: plant <-> substation, X4 | zone 2 |
| Showhome verge, centred (354, 585) | 1.5 ha | 38 m | high | cul-de-sac A |
| Farm to the Old Road, centred (412, 445) | 2.1 ha | 39 m | low | zone 8, M-pass |
| SE strip along the dike, centred (857, 65) | 1.3 ha | 42 m | medium: X3, sluice | zone 6 |
| Bridgehead East, centred (721, 621) | 0.6 ha | 46 m | **the highest** | zone 1 |
| Meadow north of the container park, centred (882, 742) | 1.0 ha | 44 m | medium | zone 4, M5 |
| South of the plant, centred (911, 160) | 1.1 ha | 44 m | medium | zone 6, M7 |
| NE pocket by O1, centred (1067, 942) | 0.9 ha | 34 m | low | (left alone) |
| The bare dirt pads beside the worksite extension | 0.8 + 0.9 ha | inside the flat zone | medium | zone 9 (a note) |

## 2. The fill zones

Each zone has a **recommended pick** (drawn on the map) and one alternative. All of it is built the map's way:
procedural architecture in the Showhome v3 and plant texture families (no TRELLIS for architecture), catalog props
as placements, the tree kit for trees, the foliage system for hedges. Loot stays **L1-L2** so the existing POIs keep
their pull. Footprints avoid every site another agent owns (the plant, the container park, the self-storage, the
Showhome v3 core, street and extension): `proposals.py` checks this.

### Zone 1: Bridgehead East (x 690..796, y 548..712): a bridge checkpoint and an apiary orchard (L1-L2)

- **Why:** the east end of C2 is on every Showhome <-> container park / plant rotation and holds the map's worst
  cover gap on a busy route (up to 46 m from cover; the layout's own cover check put its worst point, 45 m, at
  692, 596). Players leaving the
  bridge eastward have the plant woods on their right and nothing on their left.
- **Pick:** an abandoned **evacuation checkpoint** on the Old Road 10-90 m east of the bridge: a staggered chicane of
  concrete and water barriers, a queue of four abandoned vehicles heading for the bridge (pickup, panel van, burnt
  SUV, sedan; boots and gloveboxes are L1-L2), a checkpoint hut (`guard_hut`) with a gang box, a triage tent
  (`tarp_lean_to`) with a first-aid cabinet, sandbag walls, a light tower and a snapped boom barrier.
  North of the road, between the L2 line and the existing ditch and hedge 26, an **apiary orchard**: 25 apple trees on
  a 9 m grid around the existing beehives (moved in), with a field gate. The checkpoint stays south of L2 and the
  orchard north of it, so the container deck still has its scoped lane onto the bridge (question 7).
- **Play:** the bridgehead becomes a real fight (vehicles at standing height, barriers at crouch height, the orchard
  as a soft screen) instead of a 46 m sprint across grass.
- **Alternative:** a crashed convoy jammed across the bridge mouth (heavier, and it blocks C2 itself more).

### Zone 2: Pylon Field (x 905..1100, y 398..560): Line Farm (L1-L2)

- **Why:** plant <-> substation, plant <-> X4 and gas <-> substation all cross it: 3.7 ha that is far from cover and
  from anything else (113-193 m exposed per run). Its only structure is a lone field barn under the power line.
- **Pick:** the field barn grows into **Line Farm**, a small abandoned dairy yard: the barn as a burnt steel frame
  with half its roof (a jetpack perch at about 6 m), a three-bay **silage clamp** (2.4 m concrete walls, open both
  ends: three parallel cover lanes), two feed silos, a muck heap, a yard of machinery, tyres and drums, a pickup.
  Two ditches and a hedge-bank tie it to the plant woods and the East copse.
- **Alternative:** the power company's cable depot (pole stacks, cable drums, a transformer kiosk).

### Zone 3: South Fields (x 300..500, y 30..160): Dike Farm (L1-L2)

- **Why:** the emptiest part of the map: 4.9 ha, 47 m from cover at (347, 89), 128 m on average from anything.
  S2 Dike West spawns beside it and walks 49 s to its first loot.
- **Pick:** **Dike Farm**, a small farmstead between hedgerows 48, 24 and 5: a long brick farmhouse (ground floor
  enterable, upstairs closed), a timber barn, a walled yard with a muck pad, a feed silo, an old pickup, a pond with
  willows, a 12-tree orchard, a hedge-bank, and a **pollard-willow ditch** across F_SW_B toward the nursery (a crouch
  lane with knotted willow trunks every 8 m, the Flemish field edge).
- **Spawn spread:** S2 gets a first stop 8 s away. It stays L1-L2, so it is a start, not a prize.
- **Alternative:** a hamlet of three farm cottages on the dike track (needs the farm's brick kit first).

### Zone 4: Embankment Field (x 930..1030, y 600..700): the embankment camp (L1-L2, one tarped stash L2)

- **Why:** between the container park, U1 and the storage road. S4 to the container park and the container park to
  the gas station cross it; the cattle shelter is its only structure.
- **Pick:** a **squatters' camp** in the lee of the highway embankment, west of its fence and slope (checked clear of
  the corridor): the cattle shelter tarped into a longhouse, dome tents and lean-tos, barricades of car doors, sheet
  metal and pallets, fire barrels, a generator with string lights, a car on blocks, two `loot_stash_tarped`, and a
  **scrap watchtower** (5.6 m: a low, exposed perch over the field and the container park's east fence at 60-100 m).
  It uses the props agent's camps batch (on `integrate-r1`, not yet on `main`).
- **Alternative:** the cattle shelter grows into a roofless cattle barn with pens.

### Zone 5: West Fields (x 132..228, y 625..712): a market garden (L1)

- **Why:** S1 West Fields is 35 s from its first loot and its run to the worksite has 79 m exposed. The fallow field
  has a field barn and hay, nothing else.
- **Pick:** a **market garden** on the field lane: the field barn becomes the packing shed, four **polytunnels**
  (7 x 34 m hoops with torn film: they block sight, not bullets), a glasshouse, raised beds and water tanks, a caravan
  and a pickup. S1 reaches it in 20 s.
- **Alternative:** a hunter's stand line along the West Woods edge (three high seats, feeders, a stash).

### Zone 6: SE Strip (x 800..1010, y 24..140): Line Junction and the dike sandbags (L2)

- **Why:** substation -> sluice is the longest exposed run on the map (81 m in one go along the dike); S6 -> plant
  has 68 m; plant -> X3 crosses the strip too.
- **Pick:** **Line Junction**, a small fenced switching station under the power line (three transformers, an
  isolator gantry, a control kiosk with an L2 cabinet; palisade from the plant), and a broken **sandbag line** along
  the dike foot where someone tried to hold back a flood, with a stalled lorry. M2 and M7 (section 3) finish it.
- **Alternative:** a crashed convoy on the dike track.

### Zone 7: Riverside Woods, on the Forest Track (around 738, 942): a logging camp (L1-L2)

- **Why:** S8 Riverside North is 50 s from its first loot, the worst with S2. The Forest Track between C1 and O1 (the
  X1 and X5 runs) has nothing on it.
- **Pick:** a new clearing (r about 24 m; it removes about 40 forest trees and shrubs) with a **logging camp**: a forester's
  cabin (catalog `foresters_hut`), log stacks along the track, a site cabin, a bunded fuel tank, a generator, a pickup
  and a high seat at the clearing edge. S8 reaches it in 23 s.
- **Alternative:** a hunters' lodge.

### Zone 8: Chapel crossroads (x 170..330, y 482..548): lay-by, bus stop, stalled cars (L1)

- **Why:** S7 and the farm cross the Old Road here to reach the Showhome. With cul-de-sac option B it is the estate's
  way in, so it should look like a junction somebody uses.
- **Pick:** a lay-by and bus stop on the south side, two stalled cars, a farm-gate vegetable stall (crate tables),
  direction signs. Cover only: car boots are the loot.
- **Alternative:** hedges and a ditch along the farm lane only.

### Zone 9: the worksite flanks (a note for the worksite owner, not part of this plan)

Two bare dirt pads lie inside the flat Showhome zone on either side of the extension: x 244..308, y 688..812 and
x 486..530, y 703..900. They belong with the worksite. Suggestion for its owner: the contractor's yard on the west
pad (site cabins, the excavator and telehandler parked, material stacks) and spoil heaps with the haul road on the east
pad. Option B puts its under-construction home B7 on the south tip of the east pad.

## 3. The mid-field cover pass (M1-M13)

The zone picks fix the gaps they sit on. Thirteen small pieces target what is left (each is drawn and numbered on
the map; `analyse.py` found each run):

| Id | Piece | Where | Breaks |
|---|---|---|---|
| M1 | Hedge along the new footpath (option B) or the lane's verge (A, C) | (498, 621) -> (588, 578) | Showhome <-> container park / plant / X1: 56 m |
| M2 | Pollard-willow ditch on the plant's outfall to the dike | x 765, y 56..128 | plant -> X3 and the sluice: 44 m |
| M3 | Row of round-bale stacks on the S1 path | (78..102, 726) | S1 -> worksite: 42 m |
| M4 | Tractor and bale trailer | (203, 724) | S1 -> worksite: 36 m |
| M5 | Hedge-bank from the Riverside Woods corner | (836, 798) -> (878, 744) | S8 and S4 -> container park: 40-46 m |
| M6 | Ditch along the substation track | (990, 358) -> (1040, 318) | plant -> substation and X4: 32 m |
| M7 | Hedge-bank from the pylon woods to Line Junction | (926, 172) -> (976, 128) | S6 -> plant, substation -> sluice: 42-64 m |
| M8 | Stalled maintenance van and cable drums | (1270, 206) | the X4 approach: 36-40 m |
| M9 | Abandoned removal lorry | Old Road (1041, 557) | container park -> gas: 26 m |
| M10 | Wrecked car and junk pile | (955, 684) | container park -> storage: 30 m |
| M11 | Flood debris and sandbags at the dike foot | (153, 39) | the X6 approach: 36-38 m |
| M12 | Bale stack | (1166, 279) | gas -> substation: 42 m |
| M13 | Ditch with a field gate | (1180..1240, 744) | S5 -> storage: 40 m |

Near X4 and X6 the pieces stay small on purpose: an extract approach may be exposed, but not bare.

## 4. What the plan changes (zones 1-8, M1-M13 and cul-de-sac option B)

| Measure | Today | With the plan |
|---|---|---|
| Open ground within 20 m of cover | 77 % | 84 % |
| Exposed metres on the likely routes (weighted by players) | 3,165 | 1,146 (-64 %) |
| Longest exposed run on any route | 81 m (substation -> sluice) | 34 m |
| Open ground more than 150 m from any place | 3.2 ha | 1.8 ha |
| Spawn to its first loot (s) | S1 35, S2 49, S8 50 | S1 20, S2 8, S8 23 (the others unchanged: 12-32) |

| Route (players) | Exposed today | With the plan | Longest run |
|---|---|---|---|
| Showhome -> container park (3) | 88 m | 16 m | 60 -> 16 m |
| S2 -> farm (2) | 117 m | 47 m | 69 -> 25 m |
| Plant -> X4 (2) | 113 m | 36 m | 46 -> 22 m |
| Container park -> X4 (1) | 193 m | 63 m | 48 -> 17 m |
| Container park -> X1 (2) | 81 m | 16 m | 53 -> 16 m |
| S1 -> worksite (2) | 79 m | 2 m | 42 -> 2 m |
| Showhome -> plant (2) | 62 m | 2 m | 60 -> 2 m |
| Substation -> sluice (1) | 118 m | 57 m | 81 -> 18 m |
| S5 -> gas (2) | 59 m | 59 m | 33 m: left open (the spawn edge) |

The route model is rough (shortest paths, no sight lines), but it points the pieces at where players actually run.

## 5. The Showhome cul-de-sac

![today](culdesac_now.jpg)

### 5.1 Why the road reads wrong today

- The v3 core turns its back on the layout's front street: its four homes face an inner drive that opens **north**
  onto the v3 public street (y 673..681), and its lock-up garages back onto the south hedge.
- The extraction builder kept the layout's front street at y 612 and joined the public street's two open ends to it
  (`STREET_LINKS` SH_LINK_W and SH_LINK_E in `build_map_data.py`). The result is a loop round the core that serves no
  door. The old central street survives as an 8 m stub into the south hedge, and the T at the loop's south-east
  corner leads the front street off to Bridgehead West.
- Inside the loop, the core's own standalone ground (`ground.glb`, `SH3_Ground_soil`, material `M_GND_SoilFar`) shows
  outside its hedges: an empty pad of 160 x 71 m (x 290..450, y 600..671). It is dark in the review renders.
- Leftovers of the layout's worksite sketch: the West Gate gravel spur and a parallel site track, two back-road
  stubs either side of the extension, the dirt verge loop, and three greybox "vehicle" boxes the builder still emits
  (one stands in for X2's mixer truck at 256..260, 620..630).

### 5.2 What every option shares

- **Removed:** both links, the old front street, the central-street stub, the site track, the back-road stubs, the
  dirt loop, the three greybox boxes. Every option needs the **pad trimmed** in the extraction map: the v3 session
  flags the core's far-field ground the way the extension's `EXT_FarField` is already dropped (question 4).
- **The public street becomes the close.** On each pad beside the core, a **semi-detached pair faces the street**
  (x 296..320 and 420..444, y 650..661), mirroring the extension's homes opposite. The showhome then sits in the
  middle of a short residential street instead of on an island.
- **Homes** are clones of the v3 house kit (`kit/houses.blend`), as the extension's three homes are: the same home in
  the sage, clay and cedar fronts, pairs with a party wall, detached homes with the party wall finished as a gable.
  **Enterable** homes have the full furnished interior and L2 household loot. **Closed** homes are boarded and locked
  (curtains drawn, no interior, a LOD1 shell). One plot is **under construction**: printed walls to the first floor,
  scaffold, no roof: walkable and cheap. A home whose upstairs would be a sniper nest over C2 stays closed.
- **Gardens:** front lawns with picket runs, back gardens behind hedges, divider fences with gates (DIRECTION_LOG 19:
  no garden-to-garden paths), sheds, bins, garden life in the v3 style.
- **Street:** kerbs and pavements as in v3, a turning circle (kerb radius 12 m, a planted island), street lamps,
  bins, bollards, a few parked and looted cars, and the estate's **sales suite** (catalog `sales_office`, single
  storey) with visitor parking beside the core: the real-world anchor for a row of show homes.
- **The core's 6 m hedges** stand higher than an upstairs eye (4.8 m), so no new window looks down into the core's
  gardens; new homes see the core's upper facades and roofs at 30-70 m, which makes house-to-house duels, not perches.
- **TDM is unaffected:** everything new is outside the 80 x 60 rect and its clips; it only adds a backdrop.

### 5.3 Option A: West Close

![option A](culdesac_option_A.jpg)

- **The way in:** a 6.5 m kerbed lane from Bridgehead West (the old front street's east curve rebuilt) to the public
  street's east end. The street's west end becomes the **turning circle where the West Gate was** (centre 274, 677).
  A footpath leaves the circle for the chapel crossroads.
- **Homes: 7.** A1-A2 (east pair on the street), A3-A4 (pair north of the circle), A5-A6 (pair south of the circle),
  A7 (under construction, north-west). **Enterable: A1, A3, A5; closed: A2, A4, A6; shell: A7.** Sales suite and
  parking on the west pad.
- **X2 moves into the circle:** the mixer truck waits at the head for the next plot, so the 20:00 fight for X2
  happens in a ring of seven homes (A3's upstairs window is 24 m from the truck).
- **Sight lines:** A1-A2's rear windows look 254 m to C2 (A2 closed); A5's gable looks 251 m over the West Fields.
- **For:** the cleanest dead end; the late X2 fight becomes close quarters.
- **Against:** the C2 side, the busiest exposed run, gets only the lane and one pair; X2 moves; A7 and the path need
  the flat zone 10 m wider to the west.

### 5.4 Option B: East Close (recommended)

![option B](culdesac_option_B.jpg)

- **The way in:** the West Gate road from the **chapel crossroads** on the Old Road, rebuilt as a kerbed street with
  street trees, past X2, into the public street's west end. The street's east end becomes the **turning circle**
  (centre 476, 670), clear of the extension's edge. The old front street east becomes a **footpath with bollards to
  Bridgehead West**, lined by the M1 hedge: players from C2 walk in, cars cannot.
- **Homes: 7.** B1-B2 (west pair on the street), B3-B4 (pair east of the circle, backs to the river), B5-B6 (pair
  south of the circle), B7 (under construction on the tip of the east pad). **Enterable: B1, B5, B6; closed: B2, B3,
  B4; shell: B7.** Sales suite and visitor parking on the east pad. Three foundation slabs ready for printing on the
  west lawn (cheap low cover, and the estate's next phase).
- **X2 stays at the West Gate** (264, 628): the real mixer truck (catalog `mixer_truck`) parked on the way in.
  B1's west window overlooks it at 44 m.
- **Sight lines:** B3-B4's rear windows would see C2 at 192 m, so both stay closed; B5 sees the Clay hedge at 70 m;
  B7's first-floor slab (3.2 m) sees the worksite's east fence at 79 m (a low, open perch).
- **For:** the C2 side, the most exposed busy run on the map, becomes gardens, hedges and homes (Showhome ->
  container park: 88 m exposed down to 16 m); L8 (the bridge onto the Clay side) is gone for good; X2 does not move;
  the estate reads from the Old Road; every home fits the existing flat zone.
- **Against:** the dead end faces the bridge, so the circle becomes a hot spot about 150 m up the footpath from
  Bridgehead West (214 m from C2 in a straight line); the B3-B4 pair must stay closed.

### 5.5 Option C: South Close

![option C](culdesac_option_C.jpg)

- **The way in:** the public street stays a through street (west road to the chapel crossroads, east lane to
  Bridgehead West). A new 6 m close runs north off the Old Road (x 370) to a turning circle below the lock-ups.
- **Homes: 6.** C1-C2 and C3-C4 (pairs facing across the close), C5 and C6 at the head. **Enterable: C1, C3, C6;
  closed: C2, C4, C5.** Sales suite on the east pad; a green with young trees on the west pad.
- **X2 stays.** Sight lines: C5 and C6 back onto the lock-ups and the south gardens at 34-35 m; C3 sees 131 m along
  the Old Road.
- **For:** a second small block between the Showhome and the Old Road; the most close-quarters ground.
- **Against:** the showhome itself is still on a through road, so the loop shrinks but stays; the close needs the
  flat zone moved 36 m south and hedgerow 16 cut (the most terrain work); the homes back onto the core at 10-20 m.

### 5.6 Side by side

| | A West Close | B East Close | C South Close |
|---|---|---|---|
| The showhome on a dead-end street | yes | yes | no (through street) |
| Way in | Bridgehead West lane | chapel crossroads | both ends + a close off the Old Road |
| New homes (enterable / closed / shell) | 7 (3 / 3 / 1) | 7 (3 / 3 / 1) | 6 (3 / 3 / 0) |
| X2 | moves into the circle | stays | stays |
| Covers the C2 approach | partly | **yes** | no |
| Terrain change | flat zone 10 m west | none | flat zone 36 m south, a hedgerow cut |
| LOD0 if all in view | about 559k | about 571k | about 535k |

## 6. Budget

For scale, from the map's notes and reports: the static kit is 282k triangles in 518 meshes (the plant and weir about
210k); the plant's budget was 220k architecture + 120k props and 250 draws or fewer; the self-storage plan's 130k + about
330k props and about 100 draws. The Showhome slot already carries about 714k kit triangles (homes 165k, ground 189k,
extension 360k) plus 1,233 placed props (1.75M at LOD0, 181 unique meshes).

`budget.py`, LOD0 triangles if everything in a zone were in view at once (props have LOD1; trees use LOD0 only within
40 m and LOD1 to 140 m); draw calls with catalog props instanced per mesh and material and the procedural pieces
merged per 128 m chunk and kit material (shadows double both):

| Zone | Props (unique) | Props LOD0 | Built pieces | New trees | Total LOD0 | Draws | New textures |
|---|---|---|---|---|---|---|---|
| 1 Bridgehead East | 38 (17) | 69k | 3k | 25 apple: 133k | 205k | about 36 | a beehive prop (request) |
| 2 Line Farm | 24 (11) | 55k | 14k | | 69k | about 28 | none (plant families) |
| 3 Dike Farm | 17 (11) | 33k | 26k | 12 apple: 64k | 123k | about 30 | brick trims from the farm's art pass |
| 4 Embankment camp | 32 (20) | 48k | 2k | | 49k | about 41 | none |
| 5 Market garden | 20 (10) | 40k | 14k (polytunnels) | | 54k | about 24 | polytunnel film, 1k |
| 6 Line Junction | 11 (8) | 57k | 9k | | 66k | about 19 | none |
| 7 Logging camp | 18 (12) | 52k | 1k | (-40 forest plants) | 53k | about 25 | none |
| 8 Chapel crossroads | 9 (7) | 30k | 2k | | 32k | about 16 | none |
| M1-M13 | 22 (9) | 76k | 6k | 70 hedge shrubs: 285k | 367k, spread over the map | about 20 | pollard willow (tree kit) |

No two zones are in view at full detail at once (they are 150-400 m apart), so a frame sees one zone's LOD0 plus
far LODs. Collision: about 30-120 convex volumes per zone and no new player clips (fences reuse the plant's
palisade clip rule).

The cul-de-sac (option B; A and C within 5 %):

| Item | LOD0 |
|---|---|
| 7 homes: 3 enterable (41k each), 3 closed (35k), 1 shell (12k) | 240k |
| Furnished interiors of the 3 enterable homes (about 30 pieces each) | 153k |
| 7 cars, the mixer truck included | 84k |
| Sales suite | 33k |
| Gardens (fences, gates, sheds, bins, garden life) | 34k |
| Street (lamps, bins, bollards, kerbs, markings) and ground (street, circle, pavements, drives, lawns) | 27k |
| **Total if everything were in view** | **about 571k** |

That is about a quarter of what the Showhome slot already carries, at its edge. To keep the frame in line:
- **a LOD1 shell per home variant** (about 5k: the printed beads as a normal map), switched past 60 m. The v3 homes have
  none today, so the core and the extension's homes gain from it too;
- **closed homes carry no interior** (they are what makes 3 of 7 cheap);
- six cars at most outside the core;
- homes are clones of a few meshes (pair, detached, shell), so Bevy batches them: **about 100 new draw calls** with
  the three interiors in view, about 40 from the street;
- collision: about 650 convex volumes (the core's homes carry about 120 each with their interiors, the extension's
  about 65; a closed home about 35), plus the props' own hulls; no player clips beyond the glass clips v3 already uses.

## 7. Who builds what in phase B

| Work | Owner | Where |
|---|---|---|
| Remove the loop and stubs, add the way in, the circle, the footpath, kerbs; the three greybox boxes go | extraction builder | `build_map_data.py` (`STREET_LINKS`, the layout's road list), `V3_RECTS` grown to the new plots |
| Trim the core's far-field pad in the extraction map | Showhome v3 session | `ground.glb` (a far-field node the loader drops, like `EXT_FarField`) |
| The homes, gardens, sales suite and street dressing | Showhome v3 session (it owns the house kit) | a new extension module, e.g. `extension/close.py`, cloning `kit/houses.blend` as `residential.py` does |
| Zones 1-8 and M1-M13 | extraction builder | a `fill.py` site module like `plant.py`, placements into `placements.ron` |
| Beehives, tractor and bale trailer, wrapped silage bales, a caravan; the camps batch merged to `main` | props agent | catalog |
| Pollard willow | tree kit | `build_tree_kit.py`, `tree_species.json` |
| Zone 9 | the worksite owner | a note only |

## 8. Questions for the user

Reply "yes to all" to take every recommendation.

1. **Cul-de-sac:** which option? *Recommendation: B (East Close): the street ends in a turning circle on the C2
   side and the way in is the West Gate road from the chapel crossroads.*
2. **Homes:** seven new homes from the v3 kit: three enterable with full interiors and L2 loot, three closed and
   boarded, one under construction. Homes whose upstairs would overlook C2 stay closed. *Recommendation: yes.*
3. **Sales suite:** the estate's sales office (catalog `sales_office`) with visitor parking beside the core, enterable,
   L2 with a small L3 chance (a key cabinet and the sales desk). *Recommendation: yes.*
4. **The pad:** the v3 session trims the core's far-field ground in the extraction map and builds the new homes in
   its extension pipeline; the extraction builder does the roads. *Recommendation: yes.*
5. **Fill zones:** build the recommended pick in every zone, in two rounds: first the cul-de-sac with zones 1, 2, 3
   and M1-M13, then zones 4-8. *Recommendation: yes.*
6. **Loot:** the new places stay L1-L2 (Line Junction's kiosk L2, the sales suite L2-L3), so the existing POIs keep
   their pull. *Recommendation: yes.*
7. **L2 sight line** (container deck -> Road Bridge, 167 m): keep it as a deliberate scoped lane between the
   checkpoint (south) and the orchard (north). *Recommendation: yes.*
8. **New props:** ask the props agent for beehives, a tractor with a bale trailer, wrapped silage bales and a caravan;
   the tree kit gets a pollard willow; polytunnels are built procedurally. Stand-ins until they arrive.
   *Recommendation: yes.*
9. **New perches:** only the camp's scrap watchtower (5.6 m), Line Farm's half roof (about 6 m) and the shell home's
   first-floor slab (3.2 m); none over 7 m. *Recommendation: yes.*
10. **Zone 9:** the bare pads beside the worksite go to the worksite owner as a note, not built by this plan.
    *Recommendation: yes.*

## 9. Concept art

Krea2 Turbo through local ComfyUI (`src/gen_concepts.py`, prompts in `concepts/_prompts.json`; the same style suffix
and light as the plant's and the self-storage's sets). One pick per subject out of two seeds; the candidates are not
committed. These set the mood and the materials, not the layout: the plan's coordinates rule.

![concept sheet](concepts/_sheet.jpg)

| Image | Shows | Take from it |
|---|---|---|
| `concepts/culdesac_street.jpg` | Option B's turning circle: a printed-concrete semi in sage and cedar with boarded windows, the sales cabin with tattered flags, the cranes and the apartment skeleton behind | the street reads as one estate; the planted island; picket fronts with hedges; bins and parked cars as cover |
| `concepts/bridge_checkpoint.jpg` | Zone 1 from the bridge: the barrier chicane, the queue of abandoned vehicles, the guard hut and boom, the triage shelter, sandbags; the orchard with hives behind a hedge to the north, the woods to the south, the container park ramp beyond | barriers at crouch height and vehicles at standing height; the orchard as a soft screen |
| `concepts/line_farm.jpg` | Zone 2: the half-roofed barn, the three-bay silage clamp, feed silos, the pickup and trailer, the pylons overhead, maize, the highway embankment with lorries | the clamp's three lanes; the barn's bare purlins as the perch |
| `concepts/embankment_camp.jpg` | Zone 4: the tarped cattle shelter, tents and lean-tos, the car-door and pallet barricades, the scrap watchtower, fire barrels, string lights, a car on blocks, the embankment with its fence and a lorry above | the camp's palette (blue and green tarps on rust); the tower as a small landmark |

The houses in the street concept are drawn in brick at the frame edges: the build uses the v3 kit's printed
concrete everywhere.
