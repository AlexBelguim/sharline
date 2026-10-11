# Wervik full map: plan (phase A, revised after your answers)

![zone plan](images/zone_plan.png)

**Status:** phase A, revised on 2026-10-11 with your answers (`art/DIRECTION_LOG.md`, item 26). Nothing is built
until you approve this boundary.

**Files:**
- `DATA.md`: the real-world numbers;
- `LANDMARKS.md` and `REFERENCE_BOARD.jpg`: what has to be recognisable;
- `images/real_area_labelled.jpg`: the new boundary on the real map.

**Frame:** all coordinates are in the local frame: metres, x east, y north, origin at the town hall. Real north is
kept. With no cuts, this is also the game frame: every building stands where it really is.

## Your answers (DIRECTION_LOG 26), built in

| Topic | Your answer | In this plan |
|---|---|---|
| Scale | none of the three options: "crop the top". The old cemetery is out; the edge runs along the top of the new cemetery, and from there along a good road to the station. | New boundary (section 1). With the crop the map fits at 1:1, so **no cuts**. |
| Hot zone | the three squares together | Town Hall Square, Market Square and Church Square (zones 1–3) |
| Road bridge | Border Post extract only; no invented lock walkway | C3 leads only to the Border Post pocket (X3). De Balokken is reached only over the two footbridges. |
| Church | one stair to a belfry at ~30 m; the only high nest; no loot there | section 4 |
| Extracts | always-open ones at the far ends; tune after playtests | X1 West Road and X2 Rail Yard (section 2) |
| River | no swimming; quay ladders about every 120 m | section 4 |
| Names | **English only** | every callout below is English; Dutch names appear only in brackets, as real-world references |
| Defaults | real north; the French bank out of bounds except the Border Post; a TDM/FFA arena later | kept |

## 1. The boundary: the top cropped

![the boundary on the real map](images/real_area_labelled.jpg)

### Which cemetery is which

There are two cemeteries in the area:
- **The old one** is the Oude Stedelijke Begraafplaats (OSM name; "oude" = old). It is about 2 ha, walled, and
  holds war graves. It sits on Komenstraat by the railway, at about (−875, 211). **It is out.**
- **The new one** is the Parkbegraafplaats (the park cemetery). It is about 4.7 ha, a triangle at the west end by
  the river, round a circular centre, at about (−1480, −280). **Its top (north edge, y ≈ −195 to −230) is the edge.**

### The edge road

From the new cemetery's north-east corner, the road that fits best is the one that starts right there and leads,
on through roads only, to the station:

| Part | Road | Length | Why |
|---|---|---:|---|
| 1 | Top of the new cemetery, from the west road (Rue de l'Europe) to its north-east corner | 475 m | your edge |
| 2 | **Hansbekestraat** | 540 m | starts at the cemetery's north-east corner and curves north-east. It is a wide residential collector (12.5 m road, 25 m between front gardens). North-west of it lies the Comines-Warneton strip (Wallonia), which is out now. |
| 3 | **Barrierestraat** | 110 m | one block north, to the main road |
| 4 | **Komenstraat** | 560 m | the main road west (13.8 m). The old cemetery is just north of it, so it is out. |
| 5 | the Lege Kruise roundabout, then **Duivenstraat** | 330 m | the old through road, 9 m between facades |
| 6 | Market Square (Steenakker) | 200 m | the edge takes in the chapel block on the square's north side (question 2) |
| 7 | **Molenstraat** | 170 m | the road north to the station forecourt |
| 8 | the railway, east past the platforms | 310 m | as before |

**How the edge works:**
- **The edge roads stay playable.** The boundary runs 5–9 m beyond each centreline, on the far kerb.
- **The far side is the wall.** Its closed facades are the visible edge, with a player clip up to the ceiling.
  Nothing on the far side is enterable.
- **The rest is unchanged:** the east end at Leiekaai, the canal, the old Leie arm round De Balokken, the west edge
  at the Rue de l'Europe.

### The new size

| | Phase-A outline | **New boundary** | Extraction map |
|---|---|---|---|
| Area | 1.83 km² | **1.55 km²** (0.29 km² cropped) | 1.43 km² |
| Length × width | 2.39 × ~0.8 km | **2.39 km × 0.66 km** median (0.42–1.0 km; 1.0 km with De Balokken) | 1.3 × 1.1 km |
| 16 players | 8.7 per km² | **10.3 per km²** | 11.2 per km² |
| Main buildings | 2,197 | **1,651** (2,528 footprints with annexes) | — |

### Are the 440 m cuts still needed? No.

The crop takes away the thin northern strip, and that brings the area down to the size of the extraction map
(+8 %). The density, 10.3 players per km², is close to its 11.2. **The simplest option that fits 16 players is the
real town at 1:1 with no cuts.** Every street, square and landmark is where it really is, which is the best for
recognition, and phase B needs no stitching of streets across seams.

The cost is run length. The map is still 2.39 km long, so the far-end always-open extracts are 4–7 minutes from
the far spawns (next table). If playtests find that too long, there are two fixes, and the order matters:
1. **First,** move the always-open extracts inward, or add one.
2. **Only then,** cut band A again: 210 m through the Hansbekestraat estates, giving 1.38 km², 2.18 km long, and
   about 35 s off the longest runs.

`src/compress.py` keeps the phase-A bands for that; today `BANDS` is empty.

## 2. Layout

The plan in brief:
- **The hot centre:** the three squares, with the church tower over them.
- **The north edge:** the main roads now form it.
- **De Balokken:** a quiet, green flank, reached only over two high footbridges (C1, C2).
- **The road bridge:** leads only to the Border Post.

Players either cross the centre or go round it through De Balokken (two river crossings) to reach their far
extract.

### Zones (English callouts)

| # | Callout | Real place | Heat | Loot | What is there |
|---:|---|---|---|---|---|
| 1 | Town Hall Square | Sint-Maartensplein, the town hall | hot | **L4** | Town hall: mayor's office safe, archive vault, council chamber, two stairs, the attic. The square with the dry fountain basin. Shops on the square. |
| 2 | Church Square | Vrijdagmarkt, Sint-Medarduskerk | hot | L3 | The nave and the sacristy. The tower stair to the belfry. The care home on the quay (pharmacy, L3). The bridgehead lawn. |
| 3 | Market Square | Steenakker | hot | L3, police L4 | Market stalls left standing. The chapel on the north side. The police station on the corner: armoury L4 behind a keycard found elsewhere. |
| 4 | Old Town | Leiestraat, Ooievaarsstraat, Nieuwstraat | warm | L2 | Shops, cafés, a bank (L3 vault). Narrow 7–10 m streets. |
| 5 | Border Bridge | the road bridge | hot | L2 | Stalled cars and a toppled barrier on the deck. The customs booth. The south pocket with the Border Post extract. |
| 6 | Station | the station, the tracks | warm | L3 | Ticket office safe, parcel depot. A stalled train and freight wagons. Extracts X2 and X5. |
| 7 | East Quay | Leiekaai, Speiestraat | warm | L2 | The east quay and green, new apartment blocks (shells), moored barges. |
| 8 | North Roads | Komenstraat, Duivenstraat, Magdalenastraat, Ten Brielenlaan | warm | L2 | The edge roads and the blocks behind them: corner shops, a garage, the roundabout. |
| 9 | Long Terraces | Kasteelstraat, Koestraat, Elf Juliplein | warm | L1–L2 | Long 19th–20th century terraces, small front yards, back gardens. |
| 10 | Tobacco Museum & Windmill | Nationaal Tabaksmuseum, Briekenmolen | warm | L3 | Museum: collection store, curator's office. The windmill's base ring and ground floor. The park down to C1. |
| 11 | Marina | the Balokken marina | warm | L2 | Pontoons, the campervan site (campers left open), the café, the harbour-master kiosk (X4). |
| 12 | Nature Park | De Balokken | quiet | L1 stashes | Ponds, reeds, meadow hills, woods, the bird hide, the steel lookout. Hidden stashes. |
| 13 | West Cemetery | Parkbegraafplaats (the new cemetery) | quiet | L2 | The round centre, columbarium walls, the groundskeeper's shed, the car park. |
| 14 | West Estate | Hansbekestraat, Westmolenstraat, Wallestraat | quiet | L1–L2 | Post-war houses with gardens; the bare building plot by the river becomes an abandoned building site. |

The user places the exact loot spots, spawns and extracts in build mode, as on the extraction map. The
lootable-is-slightly-open rule applies.

### Crossings (chokepoints)

The canal is 48–60 m wide, so nobody jumps it. A jetpack hop covers 20–28 m, and there is no swimming.

| Id | Callout | Where | What | Risk |
|---|---|---|---|---|
| C1 | Museum Footbridge | (−656, −409) | high steel footbridge, deck ~8 m above the water, 138 m with ramps | The busy way into De Balokken. Long and exposed: seen from the quays, the windmill ring and the belfry (572 m). Five cover pieces on the deck, alternating sides. |
| C2 | West Footbridge | (−1364, −468) | high footbridge on earth ramps, deck ~10 m above the water, 131 m | The quiet way in. Trees at both ends; the danger is an ambush at the ramps. |
| C3 | Border Bridge | (−17, −154) | the road bridge, 74 × 18 m | Fast and in plain view of the belfry (169 m) and the quays. Stalled traffic gives cover. **Leads only to the Border Post pocket**, not into De Balokken. |

De Balokken therefore has two ways in from town, 710 m apart. The old-river footbridge on its south-east corner
is the X6 extract, not a crossing.

### Spawns (8 zones, 3 points each; S7 and S8 open in a 16-player raid)

| Spawn | Callout | Side | → town hall | Extracts it sees (sprint seconds, crossing) |
|---|---|---|---:|---|
| S1 | Cemetery Gate | W | 316 s | X2 418, X3 321 (C3), X4 245 (C1), X6 245 (C2) |
| S2 | West Estate | W | 212 s | X2 309, X3 221 (C3), X4 164 (C1), X6 166 (C1) |
| S3 | Main Road West | W | 161 s | X2 246, X3 177 (C3), X4 163 (C1), X6 166 (C1) |
| S7 | Bird Hide (16 players) | W | 256 s | X2 372 (C1), X3 252 (C1 + C3), X4 163, X6 152 |
| S4 | Roundabout | E | 91 s | X1 266, X3 123 (C3), X4 196 (C1), X5 112 |
| S5 | Rail Yard | E | 114 s | X1 408, X3 151 (C3), X4 302 (C1), X5 33 |
| S6 | East Quay | E | 82 s | X1 397, X3 109 (C3), X4 270 (C1), X5 67 |
| S8 | Old River Bend (16 players) | E | 228 s | X1 218 (C2), X3 224 (C1 + C3), X4 105, X5 310 (C1) |

**Route model:** straight line × 1.25 for the street grid, at the 7.0 m/s sprint, through the best crossing.
`game_layout/travel.json` has the full tables.

**Spacing:** the spawn zones are at least 350 m apart.

### Extracts (each player sees four: X3 and X4 shared, plus two for their side)

| Id | Callout | Kind | For | Where | Condition |
|---|---|---|---|---|---|
| X1 | West Road | always | east spawns | (−1742, −232) | the road west out of town, at the cemetery corner |
| X2 | Rail Yard | always | west spawns | (462, 486) | along the tracks east of the platforms |
| X3 | Border Post | conditional | everyone | (−30, −222) | raise the barrier from the booth on the north bridgehead; it opens 60 s later and a siren sounds |
| X4 | Marina Boat | paid | everyone | (−370, −425) | pay at the harbour-master kiosk; a boat comes in 40 s |
| X5 | Last Train | timed | east spawns | (250, 437) | platform 1: opens at 20:00, one squad, leaves 60 s after the first squad boards |
| X6 | Old River Footbridge | conditional | west spawns | (−400, −563) | no backpack: the footbridge over the old river arm is fenced off; squeeze round the end of the railing |

**Flow:**
1. **0–2 min:** the east spawns reach the centre first (82–114 s). The west spawns take the West Estate, the
   cemetery, the Long Terraces, the museum or De Balokken.
2. **2–10 min:** the west squads push through the centre, or round it through De Balokken (C2 or C1). The bridge and
   the footbridges heat up as squads head for their far extracts.
3. **20:00:** the Last Train draws east players back to the station. The Border Post siren is a map-wide tell.

**Raid length:** 30 minutes.

### Key sight lines (and how they are broken)

| Id | Line | Length | Treatment |
|---|---|---:|---|
| L1 | Belfry → Town Hall Square | 253 m | Sniper range. The kiosk and trees break the square; the town-hall front stays in view on purpose (the belfry's reward). |
| L2 | Belfry → Border Bridge | 169 m | The bridge is the belfry's main target. Stalled lorries on the deck give cover. |
| L3 | Belfry → Market Square | 380 m | The market stalls and young trees break it. |
| L4 | Border Bridge → Museum Footbridge, along the water | 688 m | The canal is straight. Moored barges and quay cranes break it into lines under 200 m. |
| L5 | Museum Footbridge → West Footbridge, along the water | 710 m | A half-sunk barge and the reeds of the De Balokken bank. |
| L6 | Station platforms → East Quay | 381 m | Freight wagons and the bike shelters. |

## 3. Buildings: what is enterable

This is the same rule as elsewhere: **a few houses per block are enterable, the rest are closed**. A closed house
has kit facades with real outer-wall and glass collision, and a player clip inside up to the ceiling. The edge roads'
far-side facades are always closed.

| Where | Rule | Count |
|---|---|---:|
| Landmarks | all enterable: town hall, church nave and tower stair, station, tobacco museum, police station, chapel, care home (ground floor), marina café, bird hide, windmill ground floor | 10 |
| Hot zones 1–3 and 5 | 3–4 per block, at least one shop open front-to-back | ~55 |
| Warm zones 4 and 6–11 | 2 per block | ~110 |
| Quiet zones 12–14 | 1 per block | ~40 |
| **Total** | about 215 of 1,651 main buildings (about 13 %) | |

**Interiors:**
- **Houses:** about 12 templates (2 kit widths × 2–3 storeys × 3 layouts), mirrored and re-dressed.
- **Shops:** 4 templates.
- **Landmarks:** bespoke.

**Other buildings:**
- **Annexes:** garden sheds and garages from the prop library, or merged into the main shell.
- **Newer buildings:** the 356 footprints built after the lidar flight are modern shells or apartment blocks.

## 4. Verticality (jetpack check)

A full jet lifts 5.65 m (Light), 5.25 m (Medium) or 4.65 m (Heavy), and a mantle adds 2.2 m. So a jetpacker
reaches about 7.8 m above where they took off.

| Place | Height | On foot | Jetpack | Decision |
|---|---|---|---|---|
| Terraced houses, 2 storeys | wall top 6.3 m, ridge 9–11 m | no | the gutter, yes | **Pitched kit roofs are non-walkable** (cladding): a jetpacker who lands slides off. No rooftop running. |
| Terraced houses, 3 storeys | 9.3 m | no | no | |
| Flat-roofed shops and annexes | 3–4.5 m | via a few back stairs | yes | Intended low perches into gardens and lanes. |
| Apartment blocks, care home | 9–18 m flat roofs | no | no | **No roof access**; their roofs are clipped. |
| Town hall | cornice ~9.5 m, ridge 13 m | the attic, by the stairs | no | Attic dormers are an interior perch over the square (~8 m), the counter-angle to the belfry (~250 m). |
| Church nave, aisles, apse | 10–25 m | no | no | All church roofs are non-walkable. |
| **Church belfry** | ~30 m (shaft top ~42 m, spire 72 m+) | **one stair from the nave** | no | **The only high nest.** Balanced by: one narrow stair (about 20 s up, noisy planks); louvred openings with two firing slots per side; no loot up there; counter-snipe from the town-hall attic (~250 m) and Market Square (~380 m); grenades from the stair. Everything above the belfry is closed or non-walkable. |
| Market Square chapel turret | ~24 m | no | no | non-walkable |
| Windmill | base ring ~3 m; cap ~14 m; sails to 20 m | the ring by its steps | the ring | A low perch over the park and C1. The cap and sails are non-walkable. |
| Footbridge decks C1, C2 | 8–10 m above the water | ramps | — | Walkable and exposed, with cover pieces and side clips. The piers give cover at the waterline. |
| Border Bridge masts | ~11 m above the deck | no | no | round, non-walkable |
| Nature-park lookout | platform ~6 m | stairs | yes | A view over the meadows, open to the hills round it. |
| Station roof; platform shelters | 4.8–7.8 m; ~3 m | no | yes | The roof is non-walkable; the shelters are walkable. |
| Quays | 2.5–6.5 m above the water | **ladders about every 120 m** | — | No swimming (water clip), but a fall is not a death trap. |

**Hard ceiling:** about 45 m. Nothing walkable is above the belfry.

## 5. Budget

**Reference:** WERVIK (TEST) is 97 houses = 641k triangles (about 6.6k per house at full kit detail), 668 meshes,
and 3,530 collision volumes. The full map has **1,651 main buildings**, so it uses three LODs.

| Item | Plan | Budget |
|---|---|---|
| Houses, LOD0 | kit pieces merged per material per 64 m tile, to 80 m | ~60 in view at the worst spot = **~400k** triangles |
| Houses, LOD1 | one shell per house with a baked facade atlas, per 128 m chunk, 80–300 m | ~300 each, ~350 in view = **~105k** |
| Houses, LOD2 | block massing per 256 m chunk, beyond 300 m and from the belfry | ~40 each = **~40k** |
| Landmarks | church 60k / 8k / 1k (LOD0 / LOD1 / LOD2); town hall 25k; station 10k; bridges 15k; mill 6k | **~120k** in view |
| Props | instanced: cars, stalls, barges, street furniture, loot containers | **~150k**, ~150 batches |
| Terrain and De Balokken | the extraction terrain system, the tree and reed kit | ~200k terrain + ~300k foliage |
| **Worst view** (the belfry, or the Church Square looking along the water) | | **≤ 1.5M triangles** |
| **Draw calls** | LOD0 ~180, LOD1 ~30, LOD2 ~20, props ~150, terrain ~60, foliage ~52, landmarks ~20 | **≤ 800** before shadows |
| Collision | closed house ~8 volumes plus a clip; enterable ~36 | ≈ 1,450 × 8 + 215 × 36 + 6k = **≤ 30k convex volumes** |
| Textures | the 45 existing `wv_*` families | new: `wv_stone_church`, `wv_gravel_sand`, `wv_riprap`, `wv_steel_painted_white`, and a 4k LOD1 facade atlas |

**Fog** starts at about 250 m. The church spire's LOD2 is never culled, because it is the orientation landmark.

## 6. What differs from the real town (on purpose)

- **The north strip is cropped:** the strip between the edge roads and the railway (with the old cemetery) and the
  Comines-Warneton strip north-west of Hansbekestraat are backdrop only.
- **Invented:**
  - the Border Post pocket on the French bank;
  - barges and quay cranes as cover;
  - the market stalls;
  - the police armoury and the bank vault as loot rooms.
- **There is no lock walkway** (your answer).
- **Signage:** every shop name, sign, emblem and flag is original. All callouts are English.
- **The abandoned world** (DIRECTION_LOG 19): stalled traffic on the bridge, boarded windows, a half-sunk barge, the
  dry fountain, campers left open in De Balokken. The style stays painted, not grimy.

## 7. Phase B outline (after you approve the boundary)

1. **Ground:** the vector layer inside `game_layout/play_boundary.geojson`, at 1:1 (no `compress.py` cuts), plus the
   terrain from the DTM, with the canal, quays, riprap and ladders.
2. **Streets:** the street network with the kit ground families and kerbs; the edge roads playable, with closed
   far-side facades and the boundary clip.
3. **Houses:** footprints → kit houses (width, storeys, top and skin from the footprint and the DSM height); closed
   shells with clips; the enterable houses from the interior templates.
4. **Landmarks:** bespoke procedural builds, in this order: church, town hall, Border Bridge and Border Post,
   station, windmill, footbridges.
5. **De Balokken:** its terrain and foliage.
6. **Finishing:** the LOD1/LOD2 generation, the collision export, a review sheet, and the hand-off to build mode for
   loot, spawns and extracts.

## 8. Open questions (each with a recommendation)

1. **East of the roundabout:** I followed the road to the station: Duivenstraat → Market Square → Molenstraat. That
   also crops the quarter between Duivenstraat and the railway (Speldenstraat, Gasstraat). The alternative is to
   keep that quarter and run the edge along the railway from the roundabout. **Recommendation: the road, as drawn.**
2. **Market Square:** the edge takes in the chapel block on the square's north side (its back is the wall), rather
   than running along the square's north kerb. **Recommendation: yes, it keeps the chapel landmark.**
3. **Run length:** at 1:1 the far-end always-open extracts are 6–7 min from the far spawns (S1 → X2, S5 → X1).
   Should it stay like that for the first playtest? **Recommendation: yes. If it is too long, move the extracts
   inward before cutting any town.**
