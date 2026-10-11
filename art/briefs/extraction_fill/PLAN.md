# Extraction map: filling the empty parts, and continuing the Showhome estate (phase A)

**Phase A: a plan and pictures only. Nothing here is built** until the user picks. Sources: the built map
(`assets/maps/extraction/`, its `data/layout_build.json`, `game/assets/maps/extraction/vegetation.json`), the layout
(`design/maps/extraction/LAYOUT.md`), Showhome v3 and its extension (`assets/maps/showhome_v3/`), the prop catalog
and the site plans of the other agents. The user asked:

> "should we start filling in the maps more empty parts? also the road around the show room is kind weird and
> should we add some more house around it to make a small cull the saq?"

| File | What it is |
|---|---|
| `fill_zones_map.jpg` | The whole map: fill zones 1-9 numbered and coloured, the Showhome estate area A, the mid-field cover pass M1-M13, the existing POIs, the sites other agents own (hatched), spawns, extracts, and the exposed stretches of likely routes (red) |
| `culdesac_now.jpg` | The Showhome surroundings today: what makes the road read wrong |
| `estate_V1.jpg`, `estate_V2.jpg` | The two ways to continue the existing estate round the Showhome (section 5) |
| `concepts/` | Concept art (Krea2): a street of the estate and three fill places |
| `src/render_topdown.py` | Blender 5.2: north-up orthographic renders of the built map (`renders/topdown_*.jpg`), read-only |
| `src/analyse.py` | Cover distance, "nothing here" distance, a route model and the before/after numbers (`data/analysis.json`) |
| `src/proposals.py` | **Every coordinate of this plan** (zones, pieces, mid-field pass, the two estate variants) and a footprint check against the owned sites, the river, the highway and Showhome v3 (`python proposals.py`: no conflicts) |
| `src/markup.py`, `src/budget.py` | The images; the budget table and the road metres (`data/budget.json`) |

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

- **The map is not short of cover. It is short of places.** Hedgerows every 60-80 m keep 76 % of the open ground
  within 20 m of cover and all of it within 46 m. What reads as empty is the long run of field, hedge, field with
  nothing to loot, no landmark and no story between the POIs. 3.2 ha of open ground is more than 150 m from anything.
- **The busiest rotations still have long exposed runs.** Showhome to the container park (the map's main rotation)
  is 82 m exposed, with a 60 m run across the verge east of the Showhome. Substation to the sluice is 81 m in one
  run along the dike. S2 to the farm is 121 m exposed (an 83 m run). The container park to X4 is 193 m.
- **Spawn spread is uneven.** To the edge of the nearest loot site, S2 Dike West is 49 s and S8 Riverside North 50 s
  away; S5 East Field is 12 s. S1 West Fields is 35 s.
- **The extract runs that cross open fields:** X4 (pylon field, substation), X6 (the south fields), X3 (along the
  dike), and X1 and X5 through C1 and O1 (wooded, fine).

| Empty area found | Size | Cover gap | Traffic | Becomes |
|---|---|---|---|---|
| South fields (F_SW_A/B), centred (335, 88) | 4.9 ha | 43 m | low, S2 and X6 runs | zone 3 |
| Pylon field, centred (1025, 422) | 3.9 ha | 43 m | medium: plant <-> substation, X4 | zone 2 |
| Showhome verge, centred (346, 583) | 1.4 ha | 38 m | high | the estate (section 5) |
| Farm to the Old Road, centred (426, 434) | 2.3 ha | 42 m | low | zone 8, M-pass |
| SE strip along the dike, centred (793, 85) | 0.9 ha | 42 m | medium: X3, sluice | zone 6 |
| Bridgehead East, around (691, 595) | about 0.6 ha | 46 m (the map's worst) | **the highest** | zone 1 |
| Meadow north of the container park, centred (884, 742) | 1.1 ha | 44 m | medium | zone 4, M5 |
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
  cover gap on a busy route (46 m from cover at 691, 595, the worst point on the map; the layout's own cover check
  found the same spot). Players leaving the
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

- **Why:** plant <-> substation, plant <-> X4 and gas <-> substation all cross it: 3.9 ha that is far from cover and
  from anything else (113-193 m exposed per run). Its only structure is a lone field barn under the power line.
- **Pick:** the field barn grows into **Line Farm**, a small abandoned dairy yard: the barn as a burnt steel frame
  with half its roof (a jetpack perch at about 6 m), a three-bay **silage clamp** (2.4 m concrete walls, open both
  ends: three parallel cover lanes), two feed silos, a muck heap, a yard of machinery, tyres and drums, a pickup.
  Two ditches and a hedge-bank tie it to the plant woods and the East copse.
- **Alternative:** the power company's cable depot (pole stacks, cable drums, a transformer kiosk).

### Zone 3: South Fields (x 300..500, y 30..160): Dike Farm (L1-L2)

- **Why:** the emptiest part of the map: 4.9 ha, up to 43 m from cover and 130 m on average from anything.
  S2 Dike West spawns beside it and walks 49 s to its first loot (S2 -> farm: 121 m exposed).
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

- **Why:** S7 and the farm cross the Old Road here to reach the Showhome. With estate V1 it is the estate's way in;
  with V2 the footpath from the street arrives here. Either way it should look like a junction somebody uses.
- **Pick:** a lay-by and bus stop on the south side, two stalled cars, a farm-gate vegetable stall (crate tables),
  direction signs. Cover only: car boots are the loot.
- **Alternative:** hedges and a ditch along the farm lane only.

### Zone 9: the worksite flanks (a note for the worksite owner, not part of this plan)

Two bare dirt pads lie inside the flat Showhome zone on either side of the extension: x 244..308, y 688..812 and
x 486..530, y 703..900. They belong with the worksite. Suggestion for its owner: the contractor's yard on the west
pad (site cabins, the excavator and telehandler parked, material stacks) and spoil heaps with the haul road on the east
pad. Estate V1 puts its corner home W4 on the south tip of the west pad.

## 3. The mid-field cover pass (M1-M13)

The zone picks fix the gaps they sit on. Thirteen small pieces target what is left (each is drawn and numbered on
the map; `analyse.py` found each run):

| Id | Piece | Where | Breaks |
|---|---|---|---|
| M1 | Hedge along the old front street's line (beside the V2 link, or the V1 footpath) | (498, 621) -> (588, 578) | Showhome <-> container park / plant / X1: 56 m |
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

## 4. What the plan changes (zones 1-8, M1-M13 and estate V2)

| Measure | Today | With the plan |
|---|---|---|
| Open ground within 20 m of cover | 76 % | 83 % |
| Exposed metres on the likely routes (weighted by players) | 3,336 | 1,257 (-62 %) |
| Longest exposed run on any route | 83 m (S2 -> farm) | 34 m |
| Open ground more than 150 m from any place | 3.2 ha | 1.8 ha |
| Spawn to its first loot (s) | S1 35, S2 49, S8 50 | S1 20, S2 8, S8 23 (the others unchanged: 12-32) |

| Route (players) | Exposed today | With the plan | Longest run |
|---|---|---|---|
| Showhome -> container park (3) | 82 m | 16 m | 60 -> 16 m |
| S2 -> farm (2) | 121 m | 37 m | 83 -> 25 m |
| Plant -> X4 (2) | 113 m | 36 m | 46 -> 22 m |
| Container park -> X4 (1) | 193 m | 63 m | 48 -> 17 m |
| Container park -> X1 (2) | 75 m | 16 m | 53 -> 16 m |
| S1 -> worksite (2) | 79 m | 2 m | 42 -> 2 m |
| Showhome -> plant (2) | 62 m | 2 m | 60 -> 2 m |
| Substation -> sluice (1) | 137 m | 77 m | 81 -> 34 m |
| S5 -> gas (2) | 59 m | 59 m | 33 m: left open (the spawn edge) |

The new homes are closed, so they add cover and screens but no loot. The route model is rough (shortest paths, no
sight lines), but it points the pieces at where players actually run.

## 5. The Showhome surroundings: continue the estate (redo after DIRECTION_LOG 25)

The user turned down cul-de-sac options A, B and C: "noneof them make sense to me should be the same kinda estates
like we have already right? and do we need that much road going one?". The area should continue the estate that is
already there, with much less road, and **every new home is closed for now** (facades only).

![today](culdesac_now.jpg)

### 5.1 Why the road reads wrong today

- The v3 core turns its back on the layout's front street: its four homes face an inner drive that opens **north**
  onto the v3 public street (y 673..681), and its lock-up garages back onto the south hedge.
- The extraction builder kept the layout's front street at y 612 and joined the public street's two open ends to it
  (`STREET_LINKS` SH_LINK_W and SH_LINK_E in `build_map_data.py`). The result is a loop round the core that serves no
  door. The old central street survives as an 8 m stub into the south hedge.
- Inside the loop, the core's own standalone ground (`ground.glb`, `SH3_Ground_soil`, material `M_GND_SoilFar`) shows
  outside its hedges: an empty pad of 160 x 71 m (x 290..450, y 600..671). It is dark in the review renders.
- Leftovers of the layout's worksite sketch: the West Gate gravel spur and a parallel site track, two back-road
  stubs, the dirt verge loop, and three greybox "vehicle" boxes (one stands in for X2's truck at 256..260, 620..630).
- **Road round the Showhome today, besides the v3 street (160 m):** 568 m of kerbed street (the two links 95 + 108 m,
  the front street 357 m, the stub 8 m), 243 m of gravel track and 85 m of dirt track: **896 m in all.**

### 5.2 The existing estate, and what both variants share

Measured from Showhome v3's GLBs, the estate has two building blocks:
- **the street homes** (the extension's three): detached, 12.8 m wide and 12.5 m deep, on 26 m plots that front the
  public street behind 7 m front gardens, about 28 m of back garden, hedges between the plots, a car on the drive;
- **the core:** four homes round a private drive that opens onto the same street.

Both variants continue the street homes, with the same home, plot, garden, hedge and fence and the v3 sage, clay and
cedar fronts:
- **Removed:** the ring (both links and the old front street), the central-street stub, the gravel spur, the site
  track, the back-road stubs, the dirt loop, the three greybox boxes, and the **dark pad** (the v3 session drops the
  core's far-field ground in the extraction map, the way the extension's `EXT_FarField` already is).
- **The v3 public street stays the estate's street.** No turning circle, no sales office, no new street layout.
- **One home on each pad beside the core (P1, P2)**, facing the extension's homes across the street. The street then
  has homes on both sides, with the core in the middle of its south side.
- **One short link** to the outside and footpaths everywhere else.
- **Every new home is closed:** the v3 facade (boarded or curtained windows, locked doors), the front and back garden,
  hedges, a picket front, a car, garden props (shed, bins, washing line, toys). No interiors and no loot.
- **Sight lines and cover:** closed homes have no upstairs to stand in, so they add no perch. They are solid cover and
  screens. The core's 6 m hedges stand above any upstairs eye (4.8 m), so the core's gardens stay hidden either way.
  The worksite is unchanged. TDM is unaffected: everything new is outside the 80 x 60 rect.

### 5.3 V1: the estate grows west

![V1](estate_V1.jpg)

- **The link:** the old West Gate road from the street's west end to the chapel crossroads, rebuilt as a kerbed
  street like the v3 one: **187 m**. A footpath (199 m) replaces the front street's east curve to Bridgehead West.
- **Homes: 6, all closed.** P1 and P2 on the pads; W1-W3 face the link (26 m apart, the extension's spacing); W4 on
  the corner north of the street's west end, at the edge of the worksite's west pad.
- **X2** stays on the link, 14 m west of today's point (a front garden takes the old spot); the mixer truck becomes
  the catalog prop.
- **Cover and sight lines:** the homes screen the Sage side and X2 from the West Fields (S1, S7). The C2 side stays
  open apart from the footpath and the M1 hedge.
- **For:** an estate entered from the chapel crossroads, with homes along its way in; X2 hardly moves.
- **Against:** it adds nothing on the busy C2 side; W4 sits on the worksite's pad.

### 5.4 V2: a compact row across the south (recommended)

![V2](estate_V2.jpg)

- **The link:** from the street's east end down to the Old Road at the existing bus stop: **154 m**, the shortest
  possible. Footpaths: one along the row's fronts, and the old West Gate road becomes a footpath to the chapel
  crossroads, lined with street trees (438 m of footpath in all).
- **Homes: 7, all closed.** P1 and P2 on the pads, and S1-S5: a row of five street homes across the south, centred on
  the core (26 m apart), facing a footpath and a green with young trees by the Old Road avenue. Their back gardens run
  up to the core's south hedge and the pads.
- **X2** moves about 50 m to the street's west end: the mixer truck waits at the worksite's west fence, facing up the
  street.
- **Cover and sight lines:** the row fills the busiest empty patch, the verge south of the core (1.4 ha, high
  traffic), and screens the core's lock-ups and south gardens from the Old Road and the verge. The link runs on the
  C2 side with the M1 hedge along its verge.
- **For:** the least road; the estate gets a face on the Old Road; every home fits the existing flat zone.
- **Against:** X2 moves 50 m; the row's gardens close the open ground behind the core.

### 5.5 Side by side

| | V1 grows west | V2 south row |
|---|---|---|
| New homes (all closed) | 6 | 7 |
| Kerbed street besides the v3 street | 187 m (today 568 m) | **154 m** (today 568 m) |
| Gravel and dirt track | 0 (today 328 m) | 0 (today 328 m) |
| Footpath | 199 m | 438 m |
| Link | the West Gate road to the chapel crossroads | the street's east end to the Old Road at the bus stop |
| X2 | moves 14 m (onto the link) | moves 50 m (the street's west end) |
| Fills the busy verge south of the core | no | **yes** |
| Homes LOD0 / everything | 210k / about 330k | 245k / about 370k |

**Recommendation: V2.** It has the least road, it puts the new homes where players actually run, and it reads as one
estate: homes on both sides of the street, and a row facing the Old Road.

## 6. Budget

For scale, from the map's notes and reports: the static kit is 282k triangles in 518 meshes (the plant and weir about
210k); the plant's budget was 220k architecture + 120k props and 250 draws or fewer; the self-storage plan's 130k +
about 330k props and about 100 draws. The Showhome slot already carries about 714k kit triangles (homes 165k, ground
189k, extension 360k) plus 1,233 placed props (1.75M at LOD0, 181 unique meshes).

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

No two zones are in view at full detail at once (they are 150-400 m apart), so a frame sees one zone's LOD0 plus far
LODs. Collision: about 30-120 convex volumes per zone and no new player clips.

The estate (V2; V1 is about 10 % less):

| Item | LOD0 |
|---|---|
| 7 closed homes (facade shells, no interiors, about 35k each) | 245k |
| 6 cars, the mixer truck included | 72k |
| Gardens (picket fronts, gates, sheds, bins, garden life) | 35k |
| Street furniture, kerbs, the link, pavements, drives, lawns | 17k |
| **Total if everything were in view** | **about 370k** |

Closed homes are clones of one detached mesh set, so Bevy batches them: about 35 new draw calls. A LOD1 shell for the
home (about 5k: the printed beads as a normal map) past 60 m would help the core's and the extension's homes too (they
have none today). Collision: about 35 convex volumes per closed home, about 300 in all, and no player clips.

## 7. Who builds what in phase B

| Work | Owner | Where |
|---|---|---|
| Remove the ring and stubs, add the one link and the footpaths, kerbs; the three greybox boxes go | extraction builder | `build_map_data.py` (`STREET_LINKS`, the layout's road list), `V3_RECTS` grown to the new plots |
| Drop the core's far-field pad in the extraction map | Showhome v3 session | `ground.glb` (a far-field node the loader drops, like `EXT_FarField`) |
| The closed homes, their gardens and the street dressing | Showhome v3 session (it owns the house kit) | a new extension module cloning the extension's street home (`residential.py`), facades only |
| Zones 1-8 and M1-M13 | extraction builder | a `fill.py` site module like `plant.py`, placements into `placements.ron` |
| Beehives, tractor and bale trailer, wrapped silage bales, a caravan; the camps batch merged to `main` | props agent | catalog |
| Pollard willow | tree kit | `build_tree_kit.py`, `tree_species.json` |
| Zone 9 | the worksite owner | a note only |

## 8. Questions for the user

**The estate (new):**
1. **V2, the compact row across the south** (7 closed homes, a 154 m link to the Old Road at the bus stop), or V1?
   *Recommendation: V2.*
2. **X2** moves about 50 m to the street's west end, and the old West Gate road becomes a footpath.
   *Recommendation: yes.*
3. **The dark pad:** the v3 session drops the core's far-field ground in the extraction map, and builds the closed
   homes by cloning the extension's street home. *Recommendation: yes.*

**The fill zones (open from the first round; numbers 1-4 there were about the cul-de-sac and are replaced above):**

5. Build the recommended pick in every zone, in two rounds: first the estate with zones 1, 2, 3 and M1-M13, then
   zones 4-8. *Recommendation: yes.*
6. The new places stay L1-L2 (Line Junction's kiosk L2). *Recommendation: yes.*
7. Keep L2 (container deck -> Road Bridge, 167 m) as a deliberate scoped lane: the checkpoint south of it, the orchard
   north. *Recommendation: yes.*
8. Ask the props agent for beehives, a tractor with a bale trailer, wrapped bales and a caravan; a pollard willow in
   the tree kit; polytunnels built procedurally. *Recommendation: yes, with stand-ins until they arrive.*
9. The only new perches: the camp's scrap watchtower (5.6 m) and Line Farm's half roof (about 6 m).
   *Recommendation: yes.*
10. Zone 9 (the bare pads beside the worksite) goes to the worksite owner as a note. *Recommendation: yes.*

## 9. Concept art

Krea2 Turbo through local ComfyUI (`src/gen_concepts.py`, prompts in `concepts/_prompts.json`; the same style suffix
and light as the plant's and the self-storage's sets). One pick per subject out of two seeds; the candidates are not
committed. These set the mood and the materials, not the layout: the plan's coordinates rule.

![concept sheet](concepts/_sheet.jpg)

| Image | Shows | Take from it |
|---|---|---|
| `concepts/culdesac_street.jpg` | Drawn for the rejected option B (a turning circle, a sales cabin). Still useful for the estate's look: a printed-concrete home in sage and cedar with boarded windows, picket fronts, hedges, bins, parked cars, the cranes and the apartment skeleton behind | the closed homes' facades and front gardens; ignore the circle and the cabin |
| `concepts/bridge_checkpoint.jpg` | Zone 1 from the bridge: the barrier chicane, the queue of abandoned vehicles, the guard hut and boom, the triage shelter, sandbags; the orchard with hives behind a hedge to the north, the woods to the south, the container park ramp beyond | barriers at crouch height and vehicles at standing height; the orchard as a soft screen |
| `concepts/line_farm.jpg` | Zone 2: the half-roofed barn, the three-bay silage clamp, feed silos, the pickup and trailer, the pylons overhead, maize, the highway embankment with lorries | the clamp's three lanes; the barn's bare purlins as the perch |
| `concepts/embankment_camp.jpg` | Zone 4: the tarped cattle shelter, tents and lean-tos, the car-door and pallet barricades, the scrap watchtower, fire barrels, string lights, a car on blocks, the embankment with its fence and a lorry above | the camp's palette (blue and green tarps on rust); the tower as a small landmark |
