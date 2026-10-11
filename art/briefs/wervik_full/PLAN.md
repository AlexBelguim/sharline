# Wervik full map: phase-A plan

![zone plan](images/zone_plan.png)

**Status:** phase A only. These are the data, the reference board and this plan. Nothing is built into the game
until you approve it. The questions at the end can be answered "yes to all".

**Files:**
- `DATA.md`: the real-world numbers;
- `LANDMARKS.md` and `REFERENCE_BOARD.jpg`: what has to be recognisable;
- `images/`: the maps and the blockout renders.

**Frame:** all coordinates are in the local frame: metres, x east, y north, origin at the town hall. The centre
keeps its real coordinates; the west part moves east (section 1).

## 1. Scale: how much of Wervik fits

### The numbers

| | Extraction map (Showhome) | Wervik, the real area you outlined |
|---|---|---|
| Size | 1.3 × 1.1 km = **1.43 km²** | 2.39 km along the river × ~0.8 km (up to 1.2 km with De Balokken) = **1.83 km²** |
| Players | 16 (11.2 per km²) | 16 → 8.7 per km² |
| Buildings | about 30 POI buildings plus Showhome | **3,249 footprints, 2,197 main buildings** |
| Longest run | corner to corner about 4 min | end to end (cemetery → station) 1.8 km, about 4.3 min straight, 5+ min through streets |

Buildings cannot shrink. The kit is real scale: 4.05 and 6.075 m houses, 3.3 m storeys. So compression has to
**remove ground, not scale it**.

### Three options

| Option | What it is | Size | Main buildings | For | Against |
|---|---|---|---:|---|---|
| **A. Everything 1:1** | the whole outline as it is | 2.39 km, 1.83 km² | 2,197 | every street where it really is | 28 % bigger than the extraction map and thin for 16 players; the most houses to build and draw; 5-min runs |
| **B. Core crop 1:1** | the tobacco museum to the station, east half of De Balokken | ~1.3 km, ~1.0 km² | ~1,200 | true distances in the part people know best | loses the west end you asked for: the Parkbegraafplaats, the Balokkenbrug, the west residential streets, the west half of De Balokken |
| **C. Accordion cuts (recommended)** | centre 1:1; three bands of low-value ground removed across the strip, the west part slid east | **1.95 km, 1.37 km²** | **1,745** | every landmark at true size and true relative position in the centre; the whole outline is still there; about the size of the extraction map | the west part is 440 m closer to the centre than in reality; streets that cross a seam are re-joined |

### Option C in detail

The real map in `images/real_area_labelled.jpg` shows the three bands, red and hatched. All three are cut across
the strip's long axis (bearing 63°):

| Band | Width | What goes |
|---|---:|---|
| A | 210 m | the 1960s–80s estates round Hansbekestraat and Komenwegelke, the bare building plot by the river, and the west Balokken woods |
| B | 110 m | the Westmolenstraat and Wallestraat blocks, and the central Balokken meadow |
| C | 120 m | the Klapperstraat and Briekhoekstraat blocks, and the Balokken meadow between the museum footbridge and the marina |

**How the cuts work:**
- **East of a band:** everything stays where it is.
- **West of a band:** everything moves east by the band's width.
- **The river:** it gets 440 m shorter.

**What stays exactly true** (1:1, unmoved):
- **the centre:** the church, the Vrijdagmarkt, the town hall and Sint-Maartensplein, Steenakker, the road bridge,
  Leiekaai, the station;
- **its street pattern:** Leiestraat, Brugstraat, Nieuwstraat, Magdalenastraat, Duivenstraat, Molenstraat.

**What stays true in shape but moves east:**
- the tobacco museum with the windmill and its footbridge (120 m);
- the old cemetery (230 m);
- De Balokken's west half and the Balokkenbrug (440 m);
- the Parkbegraafplaats and the west residential streets (440 m).

**What is removed:** 662 footprints, mostly 1960s–80s detached houses. Removing them costs very little
recognition.

**Orientation:** keep **true north**, so the in-game map matches the real map Wervik players know. The strip runs
diagonally, so its bounding box (1.8 × 1.3 km) is bigger than the play area. Terrain and backdrop beyond about 200 m
outside the boundary are low-LOD only.

**Data:**
- `game_layout/play_boundary.geojson` and `stats.json`: the layout;
- `src/compress.py`: the mapping (any point → game position);
- `data/areas.geojson`: the bands.

## 2. Layout

**The concept:**
- **The hot centre:** a compact, dense brick core round three linked squares. It is overlooked by the church tower.
- **The quiet flank:** De Balokken, across the river. It is open, green and hilly, reached only over high
  footbridges.
- **The long residential west:** a slower, safer route.
- **The rail line:** a hard edge on the north.

Everyone has to pass through the centre or around it through Balokken to reach their always-open extract.

### Zones

| # | Zone | Heat | Loot | What is there |
|---:|---|---|---|---|
| 1 | Town Hall & Sint-Maartensplein | hot | **L4** | Town hall: mayor's office safe, archive vault, council chamber, two stairs and the attic. The square with the fountain basin. Shops on the square. |
| 2 | Church & Vrijdagmarkt | hot | L3 | The nave and sacristy (L3). The tower stair to the belfry (section 4). The care home on the quay (pharmacy, L3). The bridgehead lawn and parking. |
| 3 | Steenakker | hot | L3, police L4 | The big square: market stalls left standing. The chapel. The police station on the corner: armoury L4 behind a keycard found elsewhere. |
| 4 | Old-centre streets | warm | L2 | Leiestraat, Ooievaarsstraat, Nieuwstraat, Magdalenastraat: shops, a bank (L3 vault), cafés. Narrow 7–10 m streets. |
| 5 | Road bridge & Border Post | hot | L2 | The bridge deck: stalled cars and a toppled barrier. The customs booth. The south pocket with extract X3. |
| 6 | Station & rail yard | warm | L3 | Ticket office safe, parcel depot. Two platforms with a stalled train and freight wagons. Extracts X2 and X5. |
| 7 | Leiekaai & Speiestraat | warm | L2 | The east quay and the green: new apartment blocks (shells) and moored barges. |
| 8 | Lege Kruise & north centre | warm | L2 | Through roads (Duivenstraat, Magdalenastraat, Speldenstraat), corner shops, a garage, the roundabout. |
| 9 | Kasteelstraat & Koestraat | warm | L1–L2 | Long 19th–20th century terraces with small front yards, and back gardens. |
| 10 | Tobacco Museum & windmill | warm | L3 | Museum: collection store, curator's office. The windmill: base ring and ground floor. The park sloping to C1. |
| 11 | Balokken East | warm | L2 | The marina with pontoons, the campervan site (abandoned campers), the café, the harbour-master kiosk (X4). |
| 12 | Balokken nature park | quiet | L1 stashes | Ponds, reeds, meadow hills, woods, the bird hide, the steel lookout. Hidden stashes. |
| 13 | Parkbegraafplaats | quiet | L2 | The round centre, the columbarium walls, the groundskeeper's shed, the car park. |
| 14 | West residential & Komenstraat | quiet | L1–L2 | Post-war detached and semi-detached houses with gardens, the Komenstraat terraces, garages. |
| 15 | Old cemetery | quiet | L1 | Walled cemetery with war graves, on Komenstraat by the rail. A quiet route along the rail embankment. |

The user places the exact loot spots, spawns and extracts in build mode, as on the extraction map; the table gives
the starting values. Loot containers come from the props catalog (`ammo_box`, `weapon_case`, `metal_crate`,
`toolbox`, `garage_cabinet`, ...); the "lootable = slightly open" rule applies.

### River crossings (chokepoints)

The canal is **48–60 m wide**. A jetpack hop covers 20–28 m, so the water cannot be crossed in the air. Proposal:
no swimming (question 6).

| Id | Crossing | Game position | What it is | Risk |
|---|---|---|---|---|
| C1 | Museum footbridge | (−549, −355) | high steel footbridge, deck ~8 m over the water, 138 m with ramps | Long and exposed. Seen from the quays, the windmill base, the Balokken hills and the church belfry (405 m). Gets 5 cover pieces on the deck (a cargo bike, planters, a fallen lamp post), alternating sides. |
| C2 | Balokkenbrug | (−971, −271) | high footbridge on earth ramps, deck ~10 m over the water, 131 m | The quiet crossing. Far from the centre, covered by trees at both ends; the danger is an ambush at the ramps. |
| C3 | Road bridge | (−17, −154) | the 74 × 18 m road bridge | Fast, wide, and in plain view of the belfry (169 m) and the quays. Stalled traffic gives cover. Leads to the Border Post pocket. |
| C4 | Lock walkway (proposed) | (−262, −262) | a gate walkway over the old-arm mouth, from the bridge's south pocket to the marina | Invented (question 3). It makes C3 a real third way into Balokken; without it, C3 only reaches the Border Post. |

### Spawns (8 zones, 3 points each; S7 and S8 open in a 16-player raid, as on the extraction map)

| Spawn | Side | Game position | → town hall | Extracts it sees (sprint seconds, crossing) |
|---|---|---|---:|---|
| S1 West Gate | W | (−1335, −60) | 240 s | X2 335, X3 233, X4 184 (C1), X6 196 (C2) |
| S2 Komen Road | W | (−1190, 175) | 216 s | X2 300, X3 217, X4 183 (C1), X6 197 (C1) |
| S3 Old Cemetery | W | (−730, 372) | 147 s | X2 214, X3 161, X4 168 (C1), X6 182 (C1) |
| S7 Bird Hide | W | (−1000, −635) | 213 s | X2 330 (C1), X3 189 (C4), X4 119, X6 117 |
| S4 Speldenstraat | E | (−290, 440) | 94 s | X1 196, X3 124, X4 160 (C4), X5 96 |
| S5 Rail Yard | E | (430, 478) | 114 s | X1 322, X3 148, X4 216 (C4), X5 33 |
| S6 Leiekaai | E | (452, 120) | 82 s | X1 318, X3 105, X4 180 (C4), X5 67 |
| S8 Old Arm South | E | (−550, −775) | 172 s | X1 208 (C2), X3 146 (C4), X4 70, X5 260 (C4) |

**Route model:** straight line × 1.25 for the street grid, at the 7.0 m/s sprint, through the best crossing.
`game_layout/travel.json` has the full tables.

**The asymmetry is intended:**
- **East spawns** are near the hot centre, but their always-open extract is at the far west end.
- **West spawns** reach the centre in 2.5–4 minutes, and their always-open extract is past the station.

### Extracts (each player sees four: X3 and X4 shared, plus two for their side)

| Id | Name | Kind | For | Game position | Condition |
|---|---|---|---|---|---|
| X1 | Komen Road | always | east spawns | (−1330, 90) | the road west into Comines-Warneton, past the cemetery |
| X2 | Rail Yard | always | west spawns | (462, 486) | along the tracks east of the platforms |
| X3 | Border Post | conditional | everyone | (−38, −205) | raise the barrier from the booth on the north bridgehead; it opens 60 s later and a siren sounds. To reach it you cross the bridge. |
| X4 | Marina Boat | paid | everyone | (−370, −425) | pay at the harbour-master kiosk; a boat comes in 40 s |
| X5 | Last Train | timed | east spawns | (250, 437) | platform 1: opens at 20:00, one squad, leaves 60 s after the first squad boards |
| X6 | Old-Arm Footbridge | conditional | west spawns | (−350, −538) | no backpack: the footbridge is fenced off, squeeze round the end of the railing over the water |

**Flow:**
1. **0–2 min:** east spawns (S4–S6) reach the centre first (82–114 s). West spawns take the west quarter, the old
   cemetery, the Parkbegraafplaats or Balokken.
2. **2–10 min:** the west squads push into the centre, or round it through Balokken (C2 → C1 or C4). The bridge and
   the footbridges heat up as squads head for their far extracts.
3. **20:00:** the Last Train pulls east players back to the station for a late fight. The Border Post siren is a
   map-wide tell.

**Raid length:** 30 minutes, as on the extraction map.

### Key sight lines (and how they are broken)

| Id | Line | Length | Treatment |
|---|---|---:|---|
| L1 | Belfry → Sint-Maartensplein | 253 m | Sniper range. Trees and the market kiosk break the square; the town-hall front stays in view on purpose: the belfry's reward. |
| L2 | Belfry → road bridge | 169 m | The bridge is the belfry's main target. Stalled lorries on the deck give cover. |
| L3 | Belfry → Steenakker | 380 m | Long. Market stalls and the young trees break it. |
| L4 | Road bridge → museum footbridge, along the water | 569 m | The canal is straight. Three moored barges and quay cranes break it into lines under 200 m. |
| L5 | C1 deck → C2 deck, along the water | 430 m | Same treatment: a half-sunk barge and the reeds of the Balokken bank. |
| L6 | Station platforms → Leiekaai | 381 m | Freight wagons and the bike shelters. |

The AR does full damage to about 35 m and stays strong to 60–90 m (`weapons.ron`). Inside the centre, the narrow
streets keep most fights under 60 m.

## 3. Buildings: what is enterable

This is the same rule as elsewhere: **a few houses per block are enterable; the rest are closed**. A closed house
is the kit facade with real collision on its outer walls and glass, and a player clip filling the inside to the
ceiling, as in WERVIK (TEST).

| Where | Rule | Count |
|---|---|---:|
| Landmarks | all enterable: town hall, church nave and tower stair, station, tobacco museum, police station, Steenakker chapel, care home (ground floor), marina café, bird hide, windmill ground floor | 10 |
| Hot zones 1–5 | 3–4 per block, with at least one shop with an open front and a back door, so no house is a dead end | ~60 |
| Warm zones 4, 6–11 | 2 per block | ~110 |
| Quiet zones 12–15 | 1 per block, or 1 per 15 houses in the open estates | ~50 |
| **Total** | about 230 enterable of 1,745 main buildings in play (about 13 %); 120–140 blocks | |

**Interiors:**
- **Houses:** about 12 templates, for the two kit widths × 2 or 3 storeys × 3 layouts (living room, kitchen,
  stairs that make sense), mirrored and re-dressed.
- **Shops:** 4 shop templates.
- **Landmarks:** bespoke.

**Outbuildings:** annexes and sheds (GRB *bijgebouw*) become garden sheds and garages from the prop library, or
merge into the main shell.

**Newer buildings:** the 356 footprints built after the 2013–2015 lidar flight are modern shells or apartment blocks.

## 4. Verticality (jetpack check)

A full jet lifts 5.65 m (Light), 5.25 m (Medium) or 4.65 m (Heavy), and a mantle adds 2.2 m. So a jetpacker
reaches **about 7.8 m above where they took off**.

| Place | Height | On foot | With a jetpack | Decision |
|---|---|---|---|---|
| Terraced houses, 2 storeys | wall top 6.3 m, ridge 9–11 m | no | the gutter, yes | **Pitched kit roofs are non-walkable** (the kit's cladding roofs): a jetpacker who lands slides off. No rooftop running in the centre. |
| Terraced houses, 3 storeys | 9.3 m | no | no | |
| Flat-roofed shops and annexes | 3–4.5 m | via a few back stairs | yes | Intended: low perches into back gardens and lanes. |
| Modern apartment blocks and the care home | 9–18 m flat roofs | no | no | **No roof access**; their roofs are clipped. |
| Town hall | cornice ~9.5 m, ridge 13 m | the attic, by the stairs | no | Attic dormers are an interior perch over the square (~8 m), counter-angle to the belfry (~250 m). |
| Church nave, aisles, apse | 10–25 m, slate | no | no | All church roofs are non-walkable. |
| **Church tower** | belfry ~30 m; shaft top ~42 m; spire to 72 m+ | **one stair from the nave to the belfry** | no (nothing within 7.8 m of any walkable surface) | **The belfry is the map's only high nest.** It is balanced by: one narrow stair (about 20 s up, noisy planks); louvred openings with two firing slots per side, so it cannot cover every angle; no loot up there; counter-snipe from the town-hall attic (~250 m), the Steenakker roofs (~380 m) and the C1 deck (~400 m); and grenades from the stair. The shaft top, the octagon and the spire are closed or non-walkable. |
| Steenakker chapel turret | ~24 m | no | no | non-walkable |
| Windmill | base ring ~3 m; cap ~14 m; sails to 20 m | the ring by its steps; the ground floor | the ring, yes | Intended: a low perch over the park and C1. The cap and sails are non-walkable. |
| Footbridge decks C1, C2 | 8–10 m over the water | ramps | — | Walkable and exposed, with cover pieces. Side clips stop falls. Under the decks, the piers give cover at the waterline. |
| Road bridge masts | ~11 m above the deck | no | no | Round, non-walkable. |
| Balokken lookout | platform ~6 m | stairs | yes | Intended: sight over the meadows, open to the hills around. |
| Balokken hills | up to ~8 m over the water | yes | — | Natural cover rhythm on the quiet flank. |
| Station roof; platform shelters | 4.8–7.8 m; ~3 m | no; no | yes; yes | The station roof is non-walkable; the shelters are walkable (low). |
| Quays | 2.5–6.5 m above the water | ladders about every 120 m | — | So falling in is not a death trap (question 6). |

**Hard ceiling:** about 45 m. Nothing walkable is above the belfry.

## 5. Budget

**References:**
- The WERVIK (TEST) block is **97 houses = 641k triangles** (about 6.6k per house at full kit detail), merged per
  material per 24 m tile into 668 meshes, with 3,530 collision volumes.
- The extraction map draws about 0.6M terrain triangles around a player, and 0.4–1.35M tree triangles.

The full map has **1,745 main buildings** in play, so it needs LODs.

| Item | Plan | Budget |
|---|---|---|
| Houses, LOD0 | kit pieces, merged per material per 64 m tile; shown to 80 m | 6.6k triangles per house; about 60 in view at the worst spot = **~400k** |
| Houses, LOD1 | one shell per house (walls, roof, baked facade atlas), merged per 128 m chunk; 80–300 m | ~300 per house, ~350 in view = **~105k** |
| Houses, LOD2 | block massing (extruded footprints and roof planes), one mesh per 256 m chunk; beyond 300 m and from the belfry | ~40 per house = **~40k** |
| Landmarks | church LOD0 60k / LOD1 8k / LOD2 1k; town hall 25k; station 10k; bridges 15k; mill 6k | **~120k** in view |
| Props | instanced per mesh (cars, stalls, barges, street furniture, loot containers) | **~150k**, ~150 batches |
| Terrain and Balokken | the extraction terrain system (chunks with LODs), the tree and reed kit | ~200k terrain + ~300k foliage (looking over Balokken) |
| **Worst view** (the belfry, or the Vrijdagmarkt looking along the water) | | **≤ 1.5M triangles** |
| **Draw calls** | LOD0 ≤ 9 tiles × ~20 materials ≈ 180; LOD1 ~30; LOD2 ~20; props ~150; terrain ~60; foliage ~52 instanced; landmarks ~20 | **≤ 800** before shadows |
| Collision | closed house: about 8 volumes (walls, glass, roof) plus one clip; enterable house: the kit's ~36 | ≈ 1,500 × 8 + 230 × 36 + 6k street and props = **≤ 30k convex volumes** in the grid broad phase |
| Textures | the 45 existing `wv_*` families (1024²) | new: `wv_stone_church`, `wv_gravel_sand`, `wv_riprap`, `wv_steel_painted_white`, and a 4k LOD1 facade atlas |

**Draw distance:** fog from about 250 m. The church spire LOD2 is never culled; it is the orientation landmark.

## 6. What changes from the real town (on purpose)

- Three bands of housing and meadow are removed (section 1).
- **Invented:**
  - the C4 lock walkway;
  - the Border Post pocket on the French bank;
  - barges and quay cranes as cover;
  - the market stalls;
  - the police armoury and the bank vault as loot rooms.
- **Signage:** every shop name, sign, emblem and flag is original. The town hall carries an invented emblem.
- **The abandoned world** (DIRECTION_LOG 19): stalled traffic on the bridge, boarded and broken windows, a
  half-sunk barge, the dry fountain, campers left open in Balokken. The style stays painted, not grimy.

## 7. Phase B outline (after approval)

1. **The game frame:** `compress.py` → the game-frame vector layer, plus the terrain from the DTM, with the
   centre at its real heights and the canal, quays and riprap modelled.
2. **Streets and squares:** the street network with kit ground families and kerbs.
3. **Houses:** footprints → kit houses, with the assembler choosing width, storeys, top and skin from footprint
   width and DSM height.
4. **Closed and enterable:** closed shells with clips, and the enterable houses from the interior templates.
5. **Landmarks:** the bespoke procedural landmarks, in this order: church, town hall, road bridge, station, mill,
   footbridges.
6. **Ground and LODs:** De Balokken terrain and foliage, then the LOD1/LOD2 generation and the collision export.
7. **Hand-off:** a review sheet, then build-mode hand-off for loot, spawns and extracts.

## 8. Questions (each with a recommendation; "yes to all" works)

1. **Scale:** go with option C? This means:
   - the centre at 1:1;
   - 440 m of 1960s–80s housing and Balokken meadow cut in three bands;
   - the result 1.95 km × ~0.75 km, 1.37 km² (the extraction map is 1.43 km²).

   **Recommendation: yes.**
2. **"The market":** Wervik has no square signed "Grote Markt". Should the hot zone be Sint-Maartensplein (the town
   hall), Steenakker (the big square) and the Vrijdagmarkt (the church bridgehead) together? **Recommendation: yes.**
3. **Road bridge:**
   - its south end is France: make it the **Border Post** extract (X3, conditional with a siren);
   - add the invented **C4 lock walkway** over the old-arm mouth, so the bridge is also a third way into Balokken.

   **Recommendation: yes to both.**
4. **Church tower:** enterable by one interior stair up to a louvred belfry at ~30 m, with no loot and everything
   above non-walkable (section 4)? **Recommendation: yes.**
5. **Extract distances:** should the always-open extracts sit at the far ends (Komen Road, Rail Yard: 3.5–5.5 min
   from the far spawns), so everyone passes through the centre or Balokken? The alternative is to move them to the
   inner thirds (about 3 min). **Recommendation: far ends for the first playtest; tune after.**
6. **River:**
   - no swimming (a clip at the water, as on the extraction map);
   - quay ladders about every 120 m, so a fall is not a death trap.

   **Recommendation: yes.**
7. **Orientation:** keep true north, so the in-game map matches the real one? **Recommendation: yes.**
8. **Outside the line:**
   - the French bank (Wervicq-Sud) and the Comines-Warneton strip stay visible backdrop and out of bounds;
   - the exceptions are the Border Post pocket and the Komen Road extract.

   **Recommendation: yes.**
9. **Names:**
   - English callouts for features ("Town Hall", "Station", "Marina", "Border Post");
   - the real Dutch names for places and streets that locals use (Steenakker, Vrijdagmarkt, Leiekaai, De Balokken,
     Leiestraat).

   This is a change from the English-only callouts of the extraction map, and it is for recognition.
   **Recommendation: yes.**
10. **TDM/FFA later:** after the extraction build, carve a TDM/FFA arena of about 180 × 120 m round
    Sint-Maartensplein, Leiestraat and the Vrijdagmarkt, with the church as its backdrop. It would sit next to
    WERVIK (TEST), which stays a separate invented block. **Recommendation: yes, later.**
