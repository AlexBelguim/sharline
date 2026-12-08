# The canyon reactor (proposed name: HOLLOW SUN)

**Status: a proposal.** Nothing here is decided. It is not in `art/DIRECTION_LOG.md`, and every number is a starting
value to tune. The user chose the idea ("the canyon reactor"); this document works it out for the user to decide on.
The questions are in section 15.

![plan](plan.png)

| File | What it is |
|---|---|
| `plan.svg`, `plan.png` | The top-down plan: layers, POIs, routes, movers, extracts, spawns, machines and the boss's ground. |
| `section.svg`, `section.png` | Two side sections: A-A' through the dam and the Core Hall, B-B' through the gorge at the Anvil. |
| `src/layout.py` | The layout data: the gorge's centreline and offsets, places, routes, ziplines, hops, extracts, sightlines. |
| `src/make_plan.py` | Draws both pictures and prints the travel times, zipline and sightline tables used below. |
| `CONCEPT_PROMPTS.md` | Five concept-art prompts for the local Krea2 model (not rendered yet). |

Regenerate after an edit to `layout.py`: `cd design/maps/canyon_reactor/src && PYTHONIOENCODING=utf-8 python make_plan.py`.

## 0. In short

- **A deep red-rock gorge** with a river at the bottom and a **fusion plant built into an arch dam** across it. Three
  layers: **mesa tops** (z 78-97, snipers), **ledges** cut into the walls (z 36-47: a cliff village, a haul road, the
  tram stations) and **the canyon floor** (z -6 to 9: gravel bars, slot canyons, the plant's flooded galleries).
- **1200 × 1000 m**, a little smaller than Landfall Valley in plan (84 %), but with **100 m of relief** instead of
  ±6 m. 16 players, a 35-minute raid (proposal).
- **The hot zone is the Hollow Sun Reactor:** the dam crest, the Turbine Hall at its toe, the Core Hall in the rock and
  the Coolant Galleries under it.
- **Every 6 minutes the reactor vents.** Steam blinds the dam face, the galleries flood, a surge runs down the Outfall
  Slot and the river rises. That **shuts** the Ford, the Outfall Slot and one extract, and **opens** the dry intake
  tunnel and the Cask Vault for 90 s. Routes swap; they do not only close.
- **Eight movers and switches,** all on the host tick: the vent clock, a gantry on the crest, the Gorge Tram (two
  cabins that pass mid-air), the Cliff Lift, the Overland Tram, the BLACK START breaker that powers the Uplink, the
  intake tunnel's dry window, and (optional) autonomous haul trucks on the Shelf.
- **Four extracts:** the **Uplink** beam station on the West Mesa (only after someone restores power at the reactor),
  the **Cliff Lift** (a slow, exposed ride up the wall to a pad), the **Overland Tram** (a cabin that calls three times
  and carries you out in the open) and the **Drain Adit** (shut while the river is high).
- **Machines and a boss:** HOUND packs on the floor and in the slots, LOOKOUT drones along the gorge, PICKET posts in
  the reactor, a TRESTLE on the Shelf, and **KILN**, the reactor's keeper (`design/systems/ENEMIES.md` C4), which walks
  to the breaker and cuts the power again.

## 1. Pitch and lore hook

**The pitch.** A sunlit red canyon cut a hundred metres into the desert moon. Mesas on both rims, a turquoise river
at the bottom, and across the gorge a white arch dam with a small star inside it: the **Hollow Sun** fusion plant.
Cable cars hang over the gap, a cliff village clings to the west wall, and twice an hour the whole gorge hears the
vent horn and watches the steam roll down the dam face. Players drop onto the rims, choose a layer, and decide whether
to go into the reactor, around it, or under it.

**Why a beam station is here.** Beaming a whole frame with its rig and loot takes a lot of power (`design/LORE.md`:
"Bigger stations could beam out more"). The colony built its heaviest station, the **Uplink**, beside the plant that
fed the beam network, on the West Mesa, wired straight to the dam by a pylon line. The plant's crews came and went by
the **Overland Tram** to Redmesa, the company town beyond the east rim, and shipped ore samples up from a small freight
pad at the top of the **Cliff Lift**.

**What happened** (in line with the campaign's proposed world, `design/systems/CAMPAIGN.md` 1.2-1.4):

- Eleven years ago every colonist vanished in one night (the Hush). The plant was left to **CAIRN**, the colony's
  caretaker system, and its maintenance machines.
- **The reactor still runs at full power, but its power goes elsewhere.** CAIRN opened the breaker that feeds the
  Uplink and routes the output off-moon, to a destination the logs call "LISLE DEEP" (the campaign's clue for this map).
  The Uplink stands dark because CAIRN does not want anything arriving or leaving by line.
- **A drought ("dry lightning")** has dropped the reservoir. The plant's heat sink is too small for the load, so every
  six minutes it **vents coolant**: steam out of the dam face, water through the galleries and down the Outfall Slot.
- **The machines are the plant's own**: inspection HOUNDs, LOOKOUT survey drones, PICKET posts at the gates, a TRESTLE
  that used to haul ore, and KILN, the reactor's keeper, which treats every frame as an intruder and resets any
  breaker a frame throws.

The hook for play: **restoring power** (the BLACK START breaker in the Core Hall) lights the Uplink for everyone, so the
best extract on the map exists only because someone fought for it.

## 2. The name

| Name | Why | Note |
|---|---|---|
| **HOLLOW SUN** (favoured) | The plant's name: a star in a hollow of rock. Short, readable on a map card, says "reactor" and "canyon" at once. | The callouts stay plain ("Core Hall", "the Shelf"). |
| **SUNDER GORGE** | A gorge split by a dam; "sunder" sounds like the canyon's violence. | More about the place than the reactor. |
| **REDLINE DAM** | Red rock, a reactor at its limit, and SHARD/LINE's "line". | Close to the game's own title; may read as a pun. |

The river is the **Sunder**, the company town beyond the east rim is **Redmesa**. "Kiln Gorge" was considered and
dropped: KILN is the boss's name in `ENEMIES.md`.

**Body:** the **desert moon** (`maps.ron` keeps it "for a future team or free-for-all map"; the campaign calls it
Ochre). The big planet hangs in its sky, over the reservoir.

## 3. Size, frame and height

- **Frame:** the project's design frame: metres, **x east, y north, z up**, origin at the map's south-west corner. Bevy =
  `(x, z, −y)`, so map north is Bevy −Z. **z 0 is the river at the dam's toe.**
- **Bounds: x 0..1200, y 0..1000 (1.2 km²).** The play area is everything inside except the reservoir (0.07 km² of
  water, out of bounds) and its walls.
- **Ceiling clip: z 140** (the Uplink's tower reaches 112).

| Area (from `layout.py`) | km² | Share |
|---|---|---|
| Mesa tops (West Mesa, Saddleback, Signal Mesa, East Mesa, South Rim, the reservoir shores) | 0.89 | 74 % |
| The gorge below the rims (cliffs, ledges, floor, river) | 0.22 | 18 % |
| ... of which the canyon floor (with the river) | 0.09 | |
| ... of which the ledges, the Neck and the Anvil | 0.03 | |
| The reservoir and its walls (out of bounds) | 0.10 | 8 % |

**Against Landfall Valley** (`design/maps/extraction/LAYOUT.md`): 1300 × 1100 m (1.43 km²), flat to ±6 m, crossed in
about 3.1 min. The canyon reactor is 84 % of its plan area, but the gorge's walls, villages and halls add floor space
that the plan does not show, and every trip has a vertical part. Corner to corner on foot is 3-3.5 min; most POI-to-POI
trips are 40-130 s (section 5.8).

### Heights

| Layer | z (m) | What is there |
|---|---|---|
| Uplink tower top | 112 | landmark, not climbable |
| Mesa tops | 78-97 | Signal Mesa 92, West Mesa 86, East Mesa 82, Saddleback 78, the Spire 97 |
| Dam crest | 60 | the crest road, the gantry (beams at 74), the Overlook |
| Reservoir | 55 | water, out of bounds |
| Core Hall | 30-55 | floor 30, control gallery 40, dome 55 |
| Anvil top | 56 | the Lookout |
| Ledges | 36-47 | Swallow Row 42, the Neck 40, the Shelf 38-40, tram stations 40-44 |
| Turbine Hall | 2-20 | walkable roof at 20 |
| Canyon floor | 0-8 | gravel bars at 1, slot canyon floors 1-72 (they climb) |
| River | -3 to 0 | knee deep at the Ford, deeper elsewhere |
| Coolant Galleries | -6 to 0 | flood each vent |

**Falls shape this map.** `movement.ron`: falls over **7 m** cost the legs **12 HP a metre**, and legs have **85 HP**
(`armor.ron`), so a drop of about 14 m breaks the legs. Fall damage counts from the **peak** of the jump
(`movement/mod.rs`: `peak_y`), so firing the jetpack on the way down does not soften a landing. The rules for building:

- Every change of layer is a **stair, ladder, lift, tram, zipline or scree chute.** Nothing assumes a player will jump
  down a cliff.
- Ledges and the crest have **railings** (1.1 m, mantle-able) on the drop side; the open edges of mesas are rock lips.
- A careless fall from a ledge to the floor (about 40 m) is a broken-legs crawl, not an instant death (whether excess
  leg damage passes on is the damage code's call): the gorge punishes but does not delete.

### Edges

| Edge | What the player sees | Clip |
|---|---|---|
| North | The reservoir between its walls, the upper canyon going on to the horizon. | Kill volume in the reservoir (deep and cold); clip on the shore lips. |
| West | The West Mesa runs on as badlands and dunes; a dust haze on the horizon. | Clip at x 0, behind a line of rock outcrops. |
| East | The East and Signal mesas fall away to Redmesa's plain; the Overland Tram's cable runs out over it. | Clip at x 1200, rock outcrops; the tram cabin passes through. |
| South | The gorge goes on south (the river exits at x 425); the Saddleback and South Rim end in a cliff line. | Clip across the gorge at y 0 and along the cliff line. |

## 4. Zones and POIs

Loot tiers are Landfall Valley's: **L1** (low) to **L4** (best). Section 9 lists the boxes per place.

### 4.1 The hot zone: the Hollow Sun Reactor (L4)

The reactor is a set of linked spaces at four heights, inside the hatched area on the plan.

| Place | Purpose | Sightlines | Cover | Height | Loot | Ways in and out |
|---|---|---|---|---|---|---|
| **Dam Crest** | The top crossing of the gorge, 170 m long, and the gantry's stage. | Open to Signal Edge (197 m, V1) and the West Rim (135 m, V2); the reservoir side is open water. | Parapets (1.1 m), the gantry's legs, the stop-log gates standing on the crest (they move, M2), the intake catwalks. | z 60; gantry beams 74. | L3 | Crest West (the Overlook, the shore path), Crest East (Crest Stair up to Signal Mesa, the crest tunnel down to the Core Hall), Z3 from Signal Edge, catwalks to the Intake Towers. |
| **Intake Towers** | Two concrete towers in the reservoir; the top of the intake tunnel. | They look along the crest from the north. | Their roofs' parapets. | Roofs z 63. | L2 | Catwalks from the crest; J4 (an 8 m jet from the crest to a roof); the intake tunnel down to the Core Hall (dry window only, M7). |
| **Core Hall** | The heart of the reactor: a round cavern in the east abutment with the fusion ring at its centre. | Inside only: 50 m across, curved walls. | The ring's housing, coolant headers, the control gallery's consoles. | Floor 30, control gallery 40, dome 55. | **L4** | The crest tunnel (from Crest East), the Core Portal (from the Shelf), the Riser (stairs from the Turbine Hall), the Outfall Slot (from the floor, shut in a vent), the intake tunnel (dry window). |
| **Control gallery** (in the Core Hall) | The BLACK START panel (M6) and the PURGE button. The fight for power. | A balcony over the ring. | Desks, consoles, the glass (bullets pass). | z 40. | L4 (the secure box) | Two stairs from the hall floor, the crest tunnel. |
| **Cask Vault** (off the Core Hall) | Two FUEL CASKS, the map's best boxes. | A short corridor and a room. | Cask trolleys. | z 30. | L4+ | One blast door: open with the CASK VAULT KEY, or in the vent's dry window (M7). |
| **Turbine Hall** | A long machine hall at the dam's toe, across the whole floor: four turbine sets, gantry catwalks. | 95 m long inside; its roof (z 20) is seen from Swallow Row. | Turbine casings, catwalks, tool cages. | Floor 2, catwalks 10, roof 20. | L3 | The tailrace yard (west to the Strand, east by the tailrace bridge to the Outfall foot), the Riser up to the Core Hall, roof ladders. |
| **Coolant Galleries** | Low tunnels under the Turbine Hall: the cramped, dark close-quarters level. | 20-40 m. | Pipe runs, pump housings. | z -6 to 0. | L4 between vents | Stairs from the Turbine Hall, the Riser's bottom; blast doors shut 0-70 s of each vent. |
| **Outfall Slot** | A slot canyon from the Core Hall's south side down to the floor: the reactor's back door. | 10-25 m (it bends). | Its walls, pour-off steps (1.5-2 m mantles). | z 30 down to 2. | L2 on its walls | Core Hall, the Outfall foot on the east bank; shut by the surge (5-45 s of a vent). |
| **Core Portal** | The main gate on the Shelf: a short tunnel into the Core Hall. | Down the Shelf road (to 100 m). | Gate booth, jersey barriers, two PICKETs (they wake with power). | z 38. | L2 | The Shelf (north end), the Core Hall. |

**Why fight here.** The best loot is behind the slowest doors: the vault opens on the vent clock, the galleries only
between vents, and the control gallery is where the power is won and lost. Three levels mean every fight has an above
and a below: the crest over the Turbine Hall, the control gallery over the ring, the Riser between them.

### 4.2 The west side

| Place | Purpose | Sightlines | Cover | Height | Loot | Ways in and out |
|---|---|---|---|---|---|---|
| **Uplink Station** | Extract X1 and its compound: the emitter ring on a pad, a crew building, a transformer yard. | Across the gorge to Signal Edge (455 m, V3): the **berm** on its east side hides the pad; the approaches stay open. To the Ranch (545 m, V10). | The berm, the crew building, transformer bays, the pylon feet. | z 86; tower to 112. | L3 | The Mesa Road down to the Overlook; across the mesa to the Chimney top, the Mirror Field and the shore path. |
| **Mirror Field** | Rows of solar panels on the mesa (the plant's old auxiliary supply): cover rhythm on open ground. | Long along the rows, short across them. | Panel rows (1.6 m, crouch-height at their low edge), inverter kiosks. | z 86. | L1 | Open on all sides. |
| **Overlook** | The visitor centre at the dam's west end; a glass viewing deck over the gorge. | The crest, the Turbine Hall roof, Swallow Row. | The building, its terrace walls. | z 60. | L2 | The crest, the Mesa Road, the Abutment Stair down to Swallow Row, Z4 down to the Strand. |
| **Boathouse** | A launch shed on the reservoir's west shore. | Across the water to the Intake Towers. | The shed, boats on trailers. | z 55. | L2 | The shore path (to the crest and the West Mesa). |
| **Swallow Row** | A cliff village on the west ledge: nine prefab homes pinned to the rock on steel stilts, linked by walkways and stairs. | Across the gorge to the Shelf (235 m, V4, broken by the Sentinels); down onto the Strand. | Homes (each two rooms, wallbang-able inner walls), water tanks, walkway rails. | Ledge 42; roofs 45-48 (roof-to-roof hops). | L2-L3 (the foreman's house has a secure box) | The Abutment Stair (north), the Chimney (a stair tower up to the West Rim), Z1 from the rim, Tram West (south), the Ferry Steps down to the Strand. |
| **Tram West** | The Gorge Tram's west station: a bullwheel house on the ledge. | The tram line. | The station house, freight cages. | z 44. | L2 | Swallow Row, the Neck. |
| **The Neck and the Anvil** | A rock saddle from the ledge to the **Anvil**, a butte inside the river's bend; the Lookout (a ruined survey hut) on top. | The Anvil sees the Shelf (191 m to Tram East), the Swing Bridge (151 m) and the Cliff Lift's cage (165 m). | Boulders, the hut, rock lips. | Neck 40, Anvil 56. | L2 | The Steps (cut stairs) from the Neck; Z2 across to Haul Camp; the Red Chute (SL1) from the Neck down to the Anvil's foot. |
| **Dry Fork** | A slot canyon from the floor up to the plateau between the West Mesa and the Saddleback: a hidden way up. | 10-25 m. | Its walls, chokestones. | Floor 1 rising to 66. | L2 | The Dry Fork mouth (floor), the plateau at its head; J1 (the Fork Gap) hops it at the top. |
| **Windmill Ranch** | A colonist homestead on the Saddleback: a house, a barn, a wind pump and a water tank. | Long, over open mesa. | Buildings, the tank stand, fences. | z 78. | L2 | Open mesa; the Ranch Trail down to the canyon mouth; Z5 from the Saddleback lip to the Bone Bar. |

### 4.3 The canyon floor

| Place | Purpose | Sightlines | Cover | Loot | Ways in and out |
|---|---|---|---|---|---|
| **The Strand and the Ford** | A gravel bar below the dam where the river is knee deep: the floor's only crossing in the north. | Overlooked by Swallow Row, the Turbine Hall roof and the Shelf. | Boulders, the stepping stones, drift logs. | L1, plus flotsam after each vent | The Ford (shut while the river is high), the tailrace yard, the Ferry Steps, Z4, the Outfall foot. |
| **The Sentinels** | Two sandstone fins (48 m tall) on the floor south of the Ford. | They exist to **break** the ledge-to-ledge line (V4) and the line along the floor (V8). | Themselves. | — | — |
| **Bone Bar** | A broad gravel bar inside the bend with abandoned construction machines (a dozer, a loader, a drill rig). | From the Anvil (above) and the Saddleback lip. | The machines, rock piles. | L1, plus flotsam | The Anvil's foot, the Swing Bridge, the Dry Fork mouth, Z5. |
| **Swing Bridge** | A cable footbridge over the river south of the Anvil (z 8 over the water). | Down the river both ways; the Anvil above. | Its side cables only. | — | Bone Bar to the east bank. |
| **Drain Adit** | Extract X4: a construction tunnel in the west wall with a maintenance pad inside. | From the Saddleback lip and the east bank. | Its portal, rock spill. | — | The west bank floor. |
| **Canyon Mouth** | Where the river leaves the map south; S7 spawns here. | Up the gorge (broken by its bends). | Boulders. | — | The west bank; the Ranch Trail up to the Saddleback. |

### 4.4 The east side

| Place | Purpose | Sightlines | Cover | Height | Loot | Ways in and out |
|---|---|---|---|---|---|---|
| **Signal Edge and the Comms Array** | The mesa top over the dam: dishes and a mast. Signal Edge is the overwatch on the crest. | The crest (197 m, V1); the Uplink across the gorge (455 m). | Dish bases, equipment huts, rock outcrops. | z 92. | L3 | The Crest Stair down to Crest East, Z3 to the crest, the mesa. |
| **Staff Village** | The plant workers' homes: nine houses in a grid. | Short between houses, long outside. | Houses, carports, garden walls. | z 92. | L2 | Open mesa; the Corkscrew head. |
| **The Shelf** | The old haul road along the east wall, Core Portal to the Overland Terminal (about 450 m). | Along the road (to 100-150 m, broken by its bends); across the gorge to Swallow Row and the Anvil. | Jersey barriers on the drop side, rock cuts on the wall side, the haul trucks (M8). | z 38-40. | — | The Core Portal, Tram East, the Slot Bridge, Haul Camp, the Cliff Lift's Shelf stop, the Overland Terminal, the Talus Run (SL2). |
| **Tram East** | The Gorge Tram's east station. | The tram line. | Station house, freight cages. | z 40. | L2 | The Shelf. |
| **Slot Bridge** | Where the Shelf crosses the Corkscrew on a short bridge, 31 m over the slot floor. | Into the slot (straight down). | — | z 40. | — | The Bridge Ladder down into the Corkscrew. |
| **Haul Camp** | Prefab dorms and a workshop on a wide part of the Shelf. | Across to the Anvil. | Huts, a fuel bowser, tyre stacks. | z 40. | L2 | The Shelf, Z2 from the Anvil. |
| **Cliff Lift** | Extract X2: an inclined lift on rails up the east wall, from the floor through the Shelf to the Lift Head pad. | The cage is seen from the Anvil, Swallow Row and the Shelf. | The cage's steel skirt (crouch). | Foot 1, Shelf 40, Head 82. | — | Call buttons at the foot and the Shelf stop. |
| **Overland Terminal** | Extract X3: the Overland Tram's station at the south end of the Shelf. | From the Spire (303 m, V7) and the Hoodoo Garden. | Platform, ticket hall, freight cages. | z 40. | L2 | The Shelf, the Tram Stair up to East Mesa, the Talus Run down to the east bank. |
| **Corkscrew** | A slot canyon that climbs from the river to the plateau between Signal Mesa and East Mesa, with a bowl halfway. | 10-25 m. | Its walls, chokestones, the bowl's hoodoo. | Floor 1 rising to 72. | L2 | The Corkscrew mouth (east bank), the Bridge Ladder, the head (plateau); J2 hops the bowl. |
| **East Mesa: Ranger Post, Tram Tower** | A small ranger hut; the Overland Tram's tower on the rim. | The cabin passes 8 m over the mesa by the tower. | The hut, the tower's legs. | z 82. | L1 | Open mesa; the Tram Stair. |
| **Hoodoo Garden and the Spire** | A field of rock pillars; jet up their steps to the Spire, the map's highest perch (z 97). | The Spire sees the terminal (303 m) and the south of the gorge. | Pillars. | 82 to 97. | L1-L2 (survey cases on top) | J3 (the hoodoo steps). |
| **South Rim Quarry** | A stone quarry with a crusher on the south-east rim. | Into its pit (short); over the South Rim (long). | Benches of the pit, the crusher, conveyors. | z 70-76. | L2 | The Quarry Ramp from the east bank; the mesa. |

### 4.5 Landmarks for orientation

- **Tall:** the **Uplink tower** and its ring (west), the **dam** with its **vent-clock lamp board** (centre), the
  **Comms mast** (north-east), the **Spire** (south-east) and the **Anvil** (in the bend).
- **Moving:** the **steam plume** (every vent), the **red tram cabins** over the gorge, the **Overland cabin** coming in
  from the east.
- **Low:** the Sentinels, the Swing Bridge, the Mirror Field, the Ranch's wind pump.

## 5. Movement

### 5.1 The numbers from `movement.ron`

A small simulation of the jetpack code (`movement/mod.rs`, Light and Heavy halos) gives the hops this map uses:

| From a sprint (7 m/s) | Light | Heavy |
|---|---|---|
| Highest rise from a standing jump plus a full jet | 5.65 m | 4.65 m |
| Longest hop on the level | 14.1 m | 13.5 m |
| Longest hop up 3 m | 12.0 m | 9.7 m |
| Longest hop from a slide-jump (9 m/s) on the level | 18.1 m | 17.4 m |
| Free drop below the take-off ground (peak + drop ≤ 7 m) | 1.35 m | 2.35 m |

So the rules here: **level gaps ≤ 12 m**, **gaps up 3 m ≤ 8 m**, **no jet-only step taller than 4.5 m**, and a hop
never lands more than about 1.3 m below where it took off. (Landfall Valley's doc estimates 20-28 m hops; the code
gives about 14 m from a sprint.)

Ziplines run at `11 − 15 × slope` m/s, between 8 and 13. A slide reaches 13 m/s down a scree chute (steeper than 8°).

### 5.2 Crossing the gorge

| Crossing | Height | Length | Risk |
|---|---|---|---|
| **Dam Crest** | 60 | 170 m | The hot zone. Open to Signal Edge and the West Rim; cover moves with the gantry. Steam covers it in a vent. |
| **Gorge Tram** | 40-44 | 170 m span, 32 s a ride | A ride in a glass cabin over the void; the other cabin passes 6 m away mid-span. Loud. |
| **Z2 Anvil to Haul Camp** | 56 to 40 | 163 m, 14 s | Fast, exposed, and lands on the Shelf in front of Haul Camp. |
| **The Ford** | 1 | 50 m of shallows | Wading at about 60 % speed, loud. Shut while the river is high (about 90 s each vent). |
| **Swing Bridge** | 8 | 70 m | Single file over the water, watched from the Anvil. |
| **Tailrace bridge** (in the Turbine Hall's yard) | 2 | 30 m | Inside the hot zone; steamed in a vent. |

### 5.3 Changing layers

| Connector | From > to | Kind | Note |
|---|---|---|---|
| Mesa Road | West Mesa 86 > Overlook 60 | switchback road | Open, slow, the Uplink's main approach. |
| Abutment Stair | Overlook 60 > Swallow Row 42 | steel stair | Into the village's north end. |
| The Chimney | West Rim 86 > Swallow Row 42 | stair tower in a cleft | Enclosed: the safe way up. |
| Z1 | West Rim 86 > Swallow Row 42 | zipline | 10 s down, 16 s up. |
| Ferry Steps | Tram West 44 > the Strand 1 | stair and ladders | |
| Red Chute (SL1) | the Neck 40 > Anvil foot 1 | scree chute, 33° | About 5 s down on a slide; a slow walk up. |
| The Steps | the Neck 40 > Anvil 56 | cut stairs | |
| Riser | Turbine Hall 2 > Core Hall 30 | stair shaft | Inside the hot zone. |
| Crest tunnel | Crest East 60 > Core Hall 40 | ramps | |
| Crest Stair | Crest East 60 > Signal Edge 92 | switchback stair on the abutment | |
| Z3 | Signal Edge 92 > Dam Crest 60 | zipline | 16 s down, 24 s up. |
| Z4 | Overlook 60 > the Strand 1 | zipline | 15 s down, 23 s up. |
| Z5 | Saddleback lip 78 > Bone Bar 1 | zipline | 17 s down, 28 s up. |
| Outfall Slot | Core Hall 30 > Outfall foot 2 | slot canyon | Shut by the surge. |
| Corkscrew | east bank 1 > plateau 72 | slot canyon | Hidden; the Bridge Ladder joins it at the Shelf. |
| Dry Fork | west bank 1 > plateau 66 | slot canyon | Hidden. |
| Cliff Lift | floor 1 > Shelf 40 > Lift Head 82 | inclined lift | One way up; the head is extract X2 (the lift is not a route onto the East Mesa). |
| Tram Stair | Overland Terminal 40 > East Mesa 82 | steel stair | |
| Talus Run (SL2) | the Shelf 40 > east bank 1 | scree chute, 28° | |
| Quarry Ramp | east bank 0 > South Rim 72 | haul ramp | |
| Ranch Trail | Saddleback 78 > Canyon Mouth 0 | switchback trail | |

### 5.4 Ziplines

| Line | From > to | Length | Drop | Down: speed, time | Up: speed, time |
|---|---|---|---|---|---|
| Z1 | West Rim (Chimney top) (z 86) > Swallow Row S (z 42) | 117 m | 44 m | 13.0 m/s, 10 s | 8.0 m/s, 16 s |
| Z2 | Anvil Lookout (z 56) > Haul Camp (z 40) | 163 m | 16 m | 12.5 m/s, 14 s | 9.5 m/s, 18 s |
| Z3 | Signal Edge (z 92) > Dam Crest (z 60) | 197 m | 32 m | 13.0 m/s, 16 s | 8.6 m/s, 24 s |
| Z4 | Overlook (z 60) > the Strand (z 1) | 180 m | 59 m | 13.0 m/s, 15 s | 8.0 m/s, 23 s |
| Z5 | Saddleback lip (z 78) > Bone Bar (z 1) | 214 m | 77 m | 13.0 m/s, 17 s | 8.0 m/s, 28 s |

Every zipline is loud (`noise_radius_m.zipline` 30 m) and every one ends in the open: they are fast, not safe.

### 5.5 Jetpack hops

| Hop | Where | Gap | Rise | Check |
|---|---|---|---|---|
| **J1 Fork Gap** | Dry Fork's lips between the West Mesa and the Saddleback | 11 m | 0 | Heavy 13.5 m: margin 2.5 m. A miss drops 30 m into the slot (legs broken). |
| **J2 Corkscrew Bowl** | lip, a hoodoo in the bowl, lip (z 84) | 2 × 9 m | 0 | Easy; the shortcut between Signal Mesa and the East Mesa. |
| **J3 Hoodoo steps** | 82 > 85 > 88 > 91 > 94 > 97 (the Spire) | 4-7 m | +3 each | Heavy up 3 m: 9.7 m. Five hops to the best perch. |
| **J4 Intake roofs** | the crest (60) to an Intake Tower roof (63) | 8 m | +3 | Heavy up 3 m: 9.7 m. Over water: a miss is a kill. |
| Roof hops | Swallow Row's roofs | 3-6 m | 0-3 | Free movement along the village. |

### 5.6 Rides

| Ride | Numbers |
|---|---|
| Gorge Tram | Span 170 m at 6 m/s plus 2 s easing at each end: **32 s a crossing**, 28 s at the station: a cabin leaves each station **every 60 s**. |
| Cliff Lift | Track 111 m (foot to head): **44 s** at 2.5 m/s, **32 s** at 3.5 m/s once the power is on. |
| Overland Tram | 380 m from the terminal to the east edge over the Tram Tower: **63 s** at 6 m/s. |

### 5.7 Lines of sight

The AR does full damage to about 35 m and stays strong to 60-90 m; the Warden reaches 500 m.

| Line | Length | What it is | What breaks it |
|---|---|---|---|
| V1 | 197 m | Signal Edge > Dam Crest | Intended: the crest's overwatch. Steam covers it in a vent; the gantry and the gates give cover. |
| V2 | 135 m | West Rim > Dam Crest | Intended, from the other side. |
| V3 | 455 m | Signal Edge > Uplink pad | **Broken by the berm** on the pad's east side; only the approaches show. |
| V4 | 235 m | Swallow Row > Tram East | **Broken by the Sentinels** for most of the village; two houses keep the line. |
| V5 | 191 m | Anvil Lookout > Tram East | Intended: the Anvil watches the east tram station. |
| V6 | 151 m | Anvil Lookout > Swing Bridge | Intended. |
| V7 | 303 m | The Spire > Overland Terminal | Intended: the sniper's answer to the timed extract. The platform roof covers the waiting area. |
| V8 | 298 m | Turbine yard > the bend, along the floor | **Broken by the Sentinels** and the river's bends. |
| V9 | 165 m | Anvil Lookout > the Cliff Lift's cage | Intended: the lift is exposed on purpose. |
| V10 | 545 m | Windmill Ranch > Uplink | Broken by a low ridge and the Mirror Field. |

The rule from Landfall Valley stands: no unbroken line over about 300 m into a POI's main approach, except the
intended sniper lanes above.

### 5.8 Travel times

Seconds at a sprint (7 m/s) along the route graph in `layout.py`: walking costs its length × 1.15 plus 0.7 s per metre
climbed and 0.2 s per metre down; ziplines at their speed; the tram with an average 30 s wait; hops and chutes as
section 5.1. Medium halos: × 1.05, Heavy: × 1.14.

| from \ to | Core Hall | Crest | Uplink | Swallow Row | Anvil | Tram East | Haul Camp | Terminal | Comms | Strand | Ranch | Hoodoos |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| **Core Hall** | – | 46 | 110 | 92 | 90 | 48 | 72 | 88 | 98 | 41 | 172 | 161 |
| **Crest** | 31 | – | 64 | 53 | 100 | 78 | 103 | 119 | 52 | 33 | 164 | 189 |
| **Uplink** | 82 | 51 | – | 44 | 91 | 115 | 105 | 121 | 103 | 47 | 104 | 194 |
| **Swallow Row** | 87 | 62 | 50 | – | 47 | 71 | 61 | 77 | 114 | 31 | 122 | 150 |
| **Anvil** | 81 | 97 | 90 | 40 | – | 38 | 14 | 30 | 124 | 55 | 119 | 103 |
| **Tram East** | 43 | 88 | 120 | 70 | 42 | – | 24 | 40 | 116 | 77 | 147 | 113 |
| **Haul Camp** | 67 | 112 | 108 | 58 | 18 | 24 | – | 16 | 110 | 70 | 123 | 89 |
| **Terminal** | 83 | 128 | 124 | 74 | 34 | 40 | 16 | – | 126 | 86 | 107 | 73 |
| **Comms** | 70 | 45 | 108 | 97 | 129 | 117 | 111 | 127 | – | 78 | 209 | 136 |
| **Strand** | 55 | 42 | 69 | 52 | 82 | 97 | 90 | 106 | 94 | – | 131 | 179 |
| **Ranch** | 176 | 158 | 108 | 133 | 150 | 165 | 141 | 125 | 211 | 121 | – | 198 |
| **Hoodoos** | 135 | 180 | 176 | 126 | 86 | 92 | 68 | 52 | 141 | 138 | 159 | – |

Read across: the reactor is **30-110 s** from every POI in the middle third; the Ranch and the Hoodoo Garden are the
quiet corners (2.5-3.5 min from the reactor). Down is faster than up: the Crest to the Core Hall is 31 s, back up 46 s.

**What a vent changes:** the Strand to the Outfall foot is 15 s by the Ford and 32 s round through the tailrace yard
while the river is high; the Outfall Slot and the galleries close, so the Core Hall is reached only by the Riser, the
crest tunnel or the Core Portal; and the intake tunnel opens a new way in from the crest.

## 6. Moving and interactable objectives

### 6.0 How they run

Harbour Yard's crane is the model: its pose is a pure function of the match tick (`maps::scripted_at`,
`CollisionWorld::set_scripted`), so nothing is sent and rollback re-poses it; a player standing on it rides it
(`CollisionWorld::carry`). `CAMPAIGN.md` 6.2 names three kinds, and this map uses all of them:

| Kind | Pose is a function of | Sent | Here |
|---|---|---|---|
| **Cycle** | the match tick | nothing | the vent clock (M1), the crest gantry (M2), the Gorge Tram (M3), the Overland Tram's timetable (M5), the haul trucks (M8) |
| **Triggered** | ticks since it was started | one record `{mover, script, start_tick}` when it starts | the Cliff Lift (M4); the vent clock after a PURGE |
| **Switch state** | a host flag with the tick it changed | one record `{switch, state, tick}` | BLACK START (M6), the Cask Vault door's key opening |

All of it lives in one data file, `game/assets/data/maps/canyon_reactor_movers.ron` (a sketch is at the end of this
section). Every number below is a starting value.

### M1. The coolant vent (the vent clock)

- **Trigger and cycle:** a cycle of **360 s**; the first vent at **4:00**, then 10:00, 16:00, 22:00, 28:00 and 34:00.
- **The vent clock** is a lamp board on the dam face (green, amber, red), seen from most of the map, plus a horn and
  CAIRN's PA voice. Players learn to read the dam.

| Time in the cycle (s) | Phase | What happens | Where |
|---|---|---|---|
| −60 to 0 | **Warning** | Lamps amber, then red. The horn at −60, −30 and −10 (heard map-wide). PA: "Coolant vent in sixty seconds." | everywhere |
| 0 to 20 | **Steam** | Six stacks on the dam face and two in the turbine yard blow. Their steam blocks sight like smoke; inside a jet's core it does **10 HP a second** (shield first). | dam face, turbine yard, the crest's downstream rail |
| 0 to 70 | **Gallery doors shut** | The blast doors between the galleries and the Riser close: whoever is below leaves by the Turbine Hall's stairs or rides the flood out. | Coolant Galleries |
| 5 to 65 | **Flood** | The galleries fill from z −6 to +0.6 in 15 s, hold, and drain from 50 s. In water over the waist: half speed, no sprint, slide or jet. Over the head: **15 HP a second** (it shorts a frame). | Coolant Galleries |
| 5 to 45 | **Surge** | A 1.2 m wave runs down the Outfall Slot: a 4 m/s current pushes players downhill, and debris does **8 HP a second**. | Outfall Slot |
| 10 to 100 | **High water** | The river rises 0.8 m below the dam: the Ford's current (3 m/s) stops wading, and the Drain Adit's mouth floods (X4 shut from 10 to 120 s). | the river, the Ford, X4 |
| 10 to 100 | **Dry window** | The intake gates shut: the intake tunnel drains (a route from the Intake Towers into the Core Hall) and the Cask Vault's door opens. At 100 s the gates' lamps flash for 10 s; at 110 s the tunnel refills (40 HP a second, current toward the Core Hall). | intake tunnel, Cask Vault |
| 95 | **Flotsam** | Up to 8 new ground loot spots appear on the Strand and the Bone Bar (rolled from `flotsam`, section 9). | the floor |
| 100 to 300 | **Quiet** | | |

**What it changes for play:** the floor crossings close (the Ford) and the reactor's back door closes (the Outfall
Slot), so the floor halves for 90 s; the crest gets cover (steam) for 20 s; the galleries empty of players; the
intake tunnel and the vault open for 90 s. A good team plans its raid on the clock.

**How it runs:** water volumes with a level as a function of the cycle time (wading, current, damage), steam volumes
(the smoke renderer and its sight block, on a timer), the doors' states and the flotsam spawn on the host. Everything
is derived from the tick.

### M2. The crest gantry

- **What:** a yellow rail-mounted gantry crane that straddles the crest road (legs 12 m apart, beams at z 74). It
  handles three **stop-log gates** (steel slabs 10 × 1 × 3 m) between a rack at the crest's west end and the two
  intake slots in front of the Intake Towers.
- **Cycle:** 360 s, locked to the vent clock. Before each vent (−60 to −20 s) it lowers a gate into an intake slot (that
  gate drops out of sight below the crest: cover gone); after the dry window (110 to 150 s) it lifts the other slot's
  gate and stands it on the crest by the rack (new cover). Between, it parks at mid-crest.
- **What it changes:** the crest's cover moves twice a cycle, and the gantry's beams are a perch over the crest (a
  ladder on its west leg at the parking spot). Riding it works as on the yard crane.
- **Data:** stops along the crest polyline, gate spots, paces (gantry 1.2 m/s, hoist 2 m/s), like Harbour Yard's
  `crane::legs()`, but read from RON.

### M3. The Gorge Tram

- **What:** a reversible aerial tramway between Tram West (Swallow Row, z 44) and Tram East (the Shelf, z 40). **Two
  cabins** on parallel track ropes 6 m apart: when one leaves the west station, the other leaves the east.
- **Cycle:** 120 s. Cabin A: west to east 0-32 s, at the east station 32-60 s, back 60-92 s, at the west station
  92-120 s. Cabin B does the opposite. They **pass mid-span at 16 s and 76 s**, 6 m apart.
- **The cabin:** a red cabin 5 × 2.6 m, a 1.1 m steel skirt (crouch cover), glazed above (bullets pass), open doorways
  with a chain, and a roof hatch with a ladder: players can ride on the roof (exposed, better angles). Up to 8 players.
- **What it changes:** a mid-height crossing every 60 s; cabin-to-cabin fights at the passing point; the stations are
  ambush points at a known time. Stepping out mid-span is a 40 m fall.
- **How it runs:** a cycle mover with `carry` (riders move with the cabin). The cabin's collision is its floor, skirt,
  roof and pillars. Noise: a zipline's (30 m) plus the stations' bullwheels.

### M4. The Cliff Lift

- **What:** an inclined lift on rails up the east wall: an open cage with a waist-high steel skirt, for 4 players.
  Stops: the **foot** (floor, z 1), the **Shelf** (z 40) and the **Lift Head** (z 82), where the cage docks at a small
  freight beam pad: extract X2.
- **Trigger:** a call button at the foot or the Shelf. The cage waits at the head. Called, it comes down to the
  caller's stop (23 s from the head to the Shelf, 44 s to the foot), rings its bell and opens for 10 s, then climbs
  (44 s from the foot, 23 s from the Shelf). Before the power is on it runs at 2.5 m/s on its backup winch; with
  power, 3.5 m/s (32 s from the foot). A call while it moves is queued.
- **What it changes:** the call bell rings at all three stops and is heard 120 m away, so a call tells everyone nearby
  that someone wants out. The ride is exposed to the Anvil (165 m), Swallow Row and the Shelf.
- **How it runs:** a triggered mover: the host sends `{mover: "cliff_lift", script: "call_foot", start_tick}`; the
  pose is a function of the ticks since. Riders are carried.

### M5. The Overland Tram

- **What:** a big cabin (6 × 3 m, up to 8 players) on a cable from the Overland Terminal (the Shelf's south end) over
  the Tram Tower on the East Mesa rim and out to Redmesa.
- **Timetable:** the cabin is seen coming in from the east 63 s before each call, docks at **12:00, 22:00 and 32:00**,
  waits **60 s** with its doors open (horn on arrival, at −30 s and at −10 s, heard map-wide), then leaves. Riders
  extract when the cabin crosses the east edge, **63 s** after it leaves (by 34:03 at the latest).
- **What it changes:** three timed fights at the terminal; a long, loud, exposed ride past the East Mesa (the cable
  passes 8 m over the ground at the tower) and under the Spire. Two squads can board the same cabin.
- **How it runs:** a cycle mover on the raid clock; the extract is attached to the mover (section 7). A frame that dies
  aboard leaves its wreck in the cabin: it rides out and is lost (the link pocket beams up as always).

### M6. Power: the BLACK START breaker

- **Where:** a panel in the Core Hall's control gallery (z 40).
- **Trigger:** hold the interact key for **10 s** (damage cancels it). The panel is locked during a vent (0-65 s).
- **What it does, in order:**
  1. a klaxon in the reactor, and the reactor's lights change from emergency red to full;
  2. over 20 s the **pylon lamps light one by one** from the dam to the Uplink: everyone on the map sees it;
  3. the **Uplink charges for 60 s** (its ring's lamps fill), then is LIVE for as long as the power stays on;
  4. the two PICKETs at the Core Portal wake;
  5. the Cliff Lift speeds up (3.5 m/s).
- **The counter:** KILN (if it spawned) walks to the panel and **resets** it (it arrives 60-90 s later and takes 10 s;
  section 8.4). Players can also cut the power again (a proposal: only after a 120 s lock, hold 10 s). After a reset,
  the panel is locked for 60 s.
- **How it runs:** a switch on the host: `{switch: "black_start", state, tick}` sent once. The lamps, the Uplink's
  state and the lift speed are derived from it and the tick.

### M7. The intake tunnel and the Cask Vault

Both follow the vent clock (M1's dry window, 10 to 100 s). The **intake tunnel** is a route of about 130 m from the
Intake Towers' base down to the Core Hall's lower level; the **Cask Vault** door opens in the same window. The vault
also opens any time with the **CASK VAULT KEY** (KILN drops it; a key safe in the control gallery holds it 5 % of
raids). A key opening is a switch state; the window is a cycle.

### M8. Haul trucks on the Shelf (optional, phase 2)

Two autonomous ore haulers (9 × 3.5 × 3.8 m) drive the Shelf between the Core Portal and the Overland Terminal (about
450 m) at 5 m/s, stopping 20 s at Haul Camp and the terminal: a cycle of about 230 s, the trucks half a cycle apart.
They push and never hurt (the FRONTLINE rule) and keep to the wall side; the drop side has jersey barriers. They make
the Shelf's cover move, like Harbour Front's trucks.

### PURGE (an optional switch)

A red button in the control gallery brings the next vent forward: the warning starts at once and the vent comes 60 s
later. Once a cycle, and not within 120 s after a vent. It flushes the galleries and the Outfall Slot on demand: a
tool against a team camping below. It shifts the vent clock's phase, so the host sends the new phase once (a triggered
change of a cycle).

### Data sketch

```ron
// game/assets/data/maps/canyon_reactor_movers.ron (proposal). Times in seconds, design-frame metres.
(
    vent: (
        period_s: 360.0, first_at_s: 240.0, warning_s: 60.0,
        steam: [(volumes: ["dam_face", "turbine_yard"], on: (0.0, 20.0), core_hp_s: 10.0)],
        water: [
            (id: "galleries", low_z: -6.0, high_z: 0.6, rise: (5.0, 20.0), fall: (50.0, 65.0), head_hp_s: 15.0),
            (id: "outfall_surge", path: "outfall_slot", depth: 1.2, current_mps: 4.0, on: (5.0, 45.0), hp_s: 8.0),
            (id: "river", low_z: -0.5, high_z: 0.3, rise: (10.0, 25.0), fall: (85.0, 100.0), ford_current_mps: 3.0),
        ],
        doors: [(id: "gallery_blast", closed: (0.0, 70.0)), (id: "cask_vault", open: (10.0, 100.0))],
        dry_route: (id: "intake_tunnel", open: (10.0, 100.0), refill_at: 110.0, refill_hp_s: 40.0),
        flotsam: (at: 95.0, spots: ["strand", "bone_bar"], table: "flotsam", max_live: 8),
        purge: (switch: "purge", lead_s: 60.0, not_within_s: 120.0),
    ),
    movers: [
        (id: "gorge_tram", kind: Cycle, script: Shuttle(cabins: 2, a: (606, 540, 44), b: (773, 572, 40),
            track_gap_m: 6.0, speed: 6.0, ease_s: 2.0, dwell_s: 28.0)),
        (id: "crest_gantry", kind: Cycle, script: Gantry(rail: [(462, 724), (545, 747), (632, 726)],
            gates: 3, rack: (480, 730), slots: [(520, 760), (578, 766)], speed: 1.2, hoist: 2.0, period_s: 360.0)),
        (id: "cliff_lift", kind: Triggered, script: Incline(track: [(812, 402, 1), (848, 402, 40), (888, 402, 82)],
            home: 2, speed: 2.5, speed_powered: 3.5, open_s: 10.0, bell_m: 120.0)),
        (id: "overland_tram", kind: Cycle, script: Timetable(path: [(836, 346, 40), (930, 330, 90), (1200, 300, 110)],
            calls_s: [720.0, 1320.0, 1920.0], dwell_s: 60.0, speed: 6.0, horn_s: [0.0, 30.0, 50.0])),
        (id: "haul_trucks", kind: Cycle, enabled: false, script: PathLoop(path: "shelf", trucks: 2, speed: 5.0,
            stops: [("haul_camp", 20.0), ("terminal", 20.0)])),
    ],
    switches: [
        (id: "black_start", at: (690, 744, 40), hold_s: 10.0, locked_in_vent: (0.0, 65.0), relock_s: 60.0,
            cut_lock_s: 120.0, effects: [Power]),
        (id: "purge", at: (697, 744, 40), hold_s: 2.0),
    ],
)
```

## 7. Extracts

Extracts are beam stations (`design/LORE.md`). Each player sees three: the two shared ones and their side's own.

| Extract | Kind | Where | Condition | Stand | For | What makes it contested |
|---|---|---|---|---|---|---|
| **X1 Uplink** | conditional | West Mesa (282, 692), z 86 | Power on (M6) and charged (60 s). **One party a beam**, then 45 s to recharge. | 10 s on the pad (r 6 m) | everyone | It only exists if someone fights for the power. Every beam is a pillar of light seen map-wide. A queue forms at the pad; the approaches are open to Signal Edge and the West Rim. KILN cuts the power. |
| **X2 Cliff Lift** | ride | the foot (812, 402) or the Shelf stop (848, 402) | Call the cage, ride to the Lift Head. 4 places. | 6 s docked at the head | west spawns | The bell tells everyone. The ride (44 s, or 32 s with power) is in full view of the Anvil and Swallow Row. |
| **X3 Overland Tram** | timed ride | Overland Terminal (836, 346), z 40 | The cabin calls at 12:00, 22:00, 32:00 and waits 60 s. 8 places. | Ride out (63 s) | everyone | The horn tells the map. The platform is watched from the Spire (303 m); two squads may share the cabin; the ride passes over the East Mesa. |
| **X4 Drain Adit** | conditional | the west bank (536, 272), z 2 | Always, except while the river is high (each vent, 10-120 s). | 8 s inside (r 8 m) | east spawns | The quiet exit, at the bottom of the gorge, overlooked by the Saddleback lip and the Bone Bar's machines. It shuts with every vent, so an east player who misses the window waits two minutes in the open. |

- **Every side's always-open extract is across the gorge:** west spawns leave by the Cliff Lift on the east wall, east
  spawns by the Drain Adit on the west bank. Every player crosses at least once.
- **Each side has a near conditional extract:** the west the Uplink (needs power), the east the Overland Tram (timed).
- **Data:** `rules.ron` gains three extract kinds: `PowerGated(switch, warmup_s, stand_s, recharge_s)`,
  `Ride(mover, at_stop | leave_bounds)` and `WaterGated(water, max_level)`.

| Spawn | Side | to the Core Hall | nearest POI | Extracts (s to reach the extract point) |
|---|---|---|---|---|
| S1 Reservoir West Shore | W | 107 s | Boathouse 28 s | X1 61; X2 146; X3 179 |
| S2 West Mesa | W | 127 s | Mirror Field 32 s | X1 46; X2 156; X3 167 |
| S3 Saddleback | W | 212 s | Windmill Ranch 35 s | X1 143; X2 143; X3 160 |
| S7 Canyon Mouth | W | 188 s | Bone Bar 68 s | X1 201; X2 119; X3 136 |
| S8 Reservoir East Shore | E | 93 s | Comms Array 32 s | X1 132; X3 159; X4 184 |
| S4 Signal Mesa | E | 120 s | Staff Village 33 s | X1 159; X3 137; X4 195 |
| S5 East Badlands | E | 152 s | Ranger Post 17 s | X1 193; X3 69; X4 128 |
| S6 South Rim | E | 173 s | South Rim Quarry 36 s | X1 214; X3 91; X4 147 |

The Cliff Lift's ride (32-44 s plus the call) comes on top of the X2 times. West always-open extracts are 2.0-2.6 min
away, east ones 2.1-3.3 min.

## 8. Spawns, AI and the boss

### 8.1 Players: drop pods

Frames arrive by **drop pod** (lore): at the raid's start the pods streak down and land at their zone's points over 6 s.
Eight zones on the edges, four a side, three points each; a squad drops together. Spawns are at the start only.

| Zone | Side | Where | Layer |
|---|---|---|---|
| S1 Reservoir West Shore | W | (250, 965) | the shore slope, z 64 |
| S2 West Mesa | W | (14, 610) | mesa top, z 86 |
| S3 Saddleback | W | (14, 150) | mesa top, z 78 |
| S7 Canyon Mouth | W | (404, 12) | canyon floor, z 0 |
| S8 Reservoir East Shore | E | (860, 988) | Signal Mesa's north edge, z 90 |
| S4 Signal Mesa | E | (1186, 780) | mesa top, z 92 |
| S5 East Badlands | E | (1186, 430) | mesa top, z 82 |
| S6 South Rim | E | (900, 12) | mesa top, z 74 |

The "side" is the river: a player's side decides their extract set. 16 players fill all eight zones (Landfall Valley's
size, DIRECTION_LOG 21). The closest pair is S1 and S8 across the reservoir (about 610 m).

### 8.2 AI operators

Bot players of `ENEMIES.md` Part A (rival frames, the "Claimants"). Proposal: when a raid has fewer than 12 humans, up
to **4 AI operators** take the empty pod zones. Each picks two loot places on its side (from the route graph in
`layout.py`, which can seed their navigation), then its side's extract; none goes into the reactor before 15:00. They
ride the trams and ziplines only once bots can use movers (`ENEMIES.md` C11, "bots on movers").

### 8.3 The machines

Names from `design/systems/ENEMIES.md` (B2). Counts are per raid; the chance is per group.

| Group | Machine | Count | Chance | Where | Behaviour |
|---|---|---|---|---|---|
| Reactor gates | PICKET | 2 | 100 % | Core Portal | **Asleep until the power comes on** (M6): the price of the Uplink. |
| Turbine posts | PICKET | 2 | 100 % | Turbine Hall's two ends | On battery from the start. An EMP or their rear power box stops them. |
| Floor pack | HOUND | 3 | 100 % | the Strand > Anvil foot > Bone Bar > Dry Fork mouth | Patrols the floor; leaves the river during high water (it climbs the Ferry Steps and waits). |
| Slot lurkers | HOUND | 2 | 60 % | Corkscrew bowl | Lie still until a frame comes within 15 m, then chase down the slot. |
| Mouth pack | HOUND | 2 | 70 % | Dry Fork mouth > the Drain Adit > Canyon Mouth | Guards the quiet extract. |
| Gorge survey | LOOKOUT | 2 | 100 % | a loop along the gorge at z 55-70 | Spots and marks frames for the HOUNDs; drawn to tram and zipline noise. |
| Hoodoo survey | LOOKOUT | 1 | 40 % | over the Hoodoo Garden | Keeps the Spire honest. |
| Shelf hauler | TRESTLE | 1 | 50 % | the Shelf, Tram East to the Overland Terminal | Walks the road; its mortar reaches the Anvil. |

Up to **19 machines** plus the boss group (KILN, 2 HOUNDs and up to 8 SKITTERs): within `ENEMIES.md`'s cap for a new
map (32 alive, 20 active). The mesa tops have no ground machines: they are the players' sniper ground. No respawns in a
raid.

### 8.4 The boss: KILN, the reactor's keeper

`ENEMIES.md` C4 already proposes **KILN** for this map: a six-legged reactor-servicing crawler the size of a van, its back
a stack of glowing fuel-rod sleeves, two long manipulator arms, a round heat-shield face with one wide visor; cream
ceramic plates scorched at the edges, orange chevrons. This map keeps that design and its three phases (service,
venting, overheat) and adds what only this map can give it:

| | Proposal |
|---|---|
| **Spawn chance** | **40 % of raids** (ENEMIES.md says 100 %). In a PvP raid, a boss in every raid makes the reactor a fixed PvE fortress; at 40 % some raids are a pure player fight for the hot zone. Campaign missions: 100 %. |
| **Spawn points** | B1 Core Hall 50 %, B2 Turbine Hall 30 %, B3 Dam Crest 20 % (as ENEMIES.md C11 took from the plan). |
| **Guards** | 2 HOUNDs that stay within 15 m of it; a SKITTER brood (up to 8) from the hall's vents once it is hurt. The four PICKETs are the reactor's, not its escort. |
| **Leash** | It never leaves the hatched reactor area (about 70 m around the dam and the Core Hall). |
| **Patrol, on the vent clock** | **Warning (−60 to 0):** it stands in the control gallery. **Vent (0 to 95):** it walks the crest and the turbine yard **inside the steam**, where it sees and frames do not. **Quiet (95 to 300):** it inspects the galleries, climbs the Riser, checks the Core Portal and returns to the Core Hall. Players who learn the clock know where it is. |
| **Reaction to power** | When BLACK START is thrown it goes to the panel to reset it (60-90 s, 10 s at the panel). Killing it, or holding it off, keeps the Uplink alive. |
| **Weak points** | ENEMIES.md's (legs, fuel-rod sleeves, visor); here the sleeves can also be hit from the control gallery above it. |
| **Loot** | ENEMIES.md's signature loot, plus the **CASK VAULT KEY** and its own halo cores (an Epic-to-Legendary core stack). |

## 9. Loot

### 9.1 Where the loot is

Box types from `game/assets/data/loot_boxes.ron` plus this map's four (9.2). Ground spots are the `ground` table.

| Place | Tier | crate | duffel | ammo | medical | weapon case | secure | coolant rack | fuel cask | survey case | freight cage | ground |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| Core Hall (with the control gallery and the vault) | L4 | 1 | | 1 | 1 | 2 | 1 | 4 | 2 | | | 3 |
| Turbine Hall | L3 | 3 | | 2 | | 1 | | 2 | | | | 4 |
| Coolant Galleries | L4 | | | | | | 1 | 2 | | | | 3 |
| Dam Crest | L3 | 2 | | 1 | | | | | | | 1 | 4 |
| Intake Towers | L2 | | 2 | | 1 | | | | | | | |
| Uplink Station | L3 | 2 | 2 | | 1 | 1 | | | | | | 2 |
| Overlook | L2 | 2 | 1 | | 1 | | | | | | | 2 |
| Swallow Row | L2-L3 | 3 | 4 | 2 | 2 | | 1 | | | | | 6 |
| Tram West | L2 | | | | | | | | | | 2 | |
| Anvil Lookout | L2 | | | 1 | | | | | | 2 | | |
| Boathouse | L2 | 1 | 2 | | | | | | | | | |
| Mirror Field | L1 | 1 | | | | | | | | | | 4 |
| Windmill Ranch | L2 | 3 | 2 | 1 | 1 | | | | | | | 2 |
| Dry Fork | L2 | | | | | | | | | 2 | | 3 |
| Strand and Bone Bar | L1 | 2 | | | | | | | | | | 4 (+ flotsam) |
| Comms Array | L3 | 2 | | | | 1 | 1 | | | 1 | | 2 |
| Staff Village | L2 | 2 | 4 | 2 | 2 | | | | | | | 4 |
| Tram East | L2 | | | | | | | | | | 2 | |
| Haul Camp | L2 | 3 | 1 | 2 | | | | | | | 1 | 2 |
| Overland Terminal | L2 | 1 | | | 1 | | | | | | 3 | |
| Corkscrew | L2 | | | | | | | | | 2 | | 3 |
| Hoodoo Garden | L1-L2 | | | | | | | | | 3 | | 2 |
| Ranger Post | L1 | 1 | | | 1 | | | | | | | |
| South Rim Quarry | L2 | 2 | | 2 | | | | | | | 1 | |
| **Total** | | **31** | **18** | **14** | **11** | **5** | **4** | **8** | **2** | **10** | **10** | **50** |

113 containers and 50 ground spots for 16 players: about 7 containers a player, with the best (the casks, the secure
boxes, the coolant racks) all in or near the reactor, and the survey cases on the high perches and in the slots.

### 9.2 Four containers of this map

| Container | Look | Size (m) | Grid | Holds | Where |
|---|---|---|---|---|---|
| **COOLANT RACK** | A wall rack of four cyan coolant canisters in a steel frame behind a half-open mesh door, hazard stripes on the frame. | 1.6 × 0.6 × 1.9 | 4 × 4 | Halo cores and shield heals mostly; some rounds. | Core Hall 4, Turbine Hall 2, galleries 2 |
| **FUEL CASK** | A squat lead-grey cylinder on a low trolley, yellow-and-black bands, a radial lid with eight bolts; a cyan glow under the lid when it is open. | 1.3 Ø × 1.5 | 4 × 4 | The best weapons, cores and attachments on the map (secure-box odds raised further). | The Cask Vault, 2 |
| **SURVEY CASE** | An orange hard-shell field case lying open on a folding stand beside a survey instrument on a tripod, under a small sun shade. | 1.2 × 0.5 × 1.1 | 5 × 2 | Optics and attachments, rounds, now and then a gun. | Anvil 2, Dry Fork 2, Comms 1, Corkscrew 2, hoodoo tops 3 (the Spire's is the good one) |
| **FREIGHT CAGE** | A steel mesh roll cage on castors, a tarp half pulled back, parcels and strapped bags inside. | 1.2 × 1.0 × 1.8 | 6 × 4 | Rigs and backpacks (the colony's gear), heals, rounds, a throwable. | the tram stations 4, the terminal 3, the crest 1, Haul Camp 1, the quarry 1 |

```ron
// Additions to game/assets/data/loot_boxes.ron (proposal; the odds are placeholders).
tickets: {
    "coolant": (types: {Core: 3, Meds: 2, Ammo: 1}),
    "coolant_good": (types: {Core: 2, Meds: 1}, raise: (legendary: 0.03, epic: 0.12, rare: 0.15)),
    "cask": (types: {Weapon: 2, Core: 2, Attachment: 1}, raise: (legendary: 0.08, epic: 0.30, rare: 0.25, uncommon: 0.20)),
    "survey": (types: {Attachment: 3, Ammo: 2, Weapon: 1, Throwable: 1}),
    "survey_good": (types: {Attachment: 2, Weapon: 1}, raise: (legendary: 0.04, epic: 0.12, rare: 0.20)),
    "freight": (types: {Gear: 3, Meds: 2, Ammo: 2, Throwable: 1}),
    "flotsam": (types: {Ammo: 3, Meds: 2, Core: 1, Attachment: 1, Throwable: 1}),
},
boxes: {
    "coolant_rack": (name: "COOLANT RACK", prop: "coolant_rack", grid: (4, 4), pulls: (2, 4), bag: [("coolant", 3), ("coolant_good", 1)]),
    "fuel_cask": (name: "FUEL CASK", prop: "fuel_cask", grid: (4, 4), pulls: (2, 3), bag: [("secure", 2), ("cask", 1)]),
    "survey_case": (name: "SURVEY CASE", prop: "survey_case", grid: (5, 2), pulls: (1, 3), bag: [("survey", 3), ("survey_good", 1)]),
    "freight_cage": (name: "FREIGHT CAGE", prop: "freight_cage", grid: (6, 4), pulls: (2, 5), bag: [("freight", 4), ("plain", 1)]),
    "flotsam": (name: "GROUND", kind: Ground, pulls: (1, 2), bag: [("flotsam", 2)]),
},
```

- **Survey cases should lean on long-range rounds** (DMR and bolt-sniper). Today's roll cannot filter calibres per box;
  a small `ammo_bias` per ticket would do it (a code change, phase 6).
- **Flotsam:** at 95 s of every vent, up to 8 ground spots on the Strand and the Bone Bar are filled from `flotsam`
  (those still lying there stay; the count never passes 8). The floor gets fresh loot five times a raid: a reason to
  go down after each vent.
- **Keys:** the **CASK VAULT KEY** (a key item, 1 × 1) opens the vault at any time. KILN drops it; the control
  gallery's key safe holds it in 5 % of raids.

## 10. PvE campaign hooks

`CAMPAIGN.md` chapter 2 (DRY LIGHTNING) already places three missions here from the plan drawing (OUTFALL, SPILLWAY,
MESA LIGHT). This map's own proposals, using its set pieces; they are meant to be merged with those:

| # | Mission | Goal | Set pieces | Enemies | Boss |
|---|---|---|---|---|---|
| A | **BLACK START** | Reach the control gallery, throw BLACK START and **hold the panel** for 90 s while the restart runs (HOUNDs out of the Outfall Slot, SKITTERs from the vents). Then carry the plant's **output log** (a heavy item: no sprint) across the gorge, by the crest or the Gorge Tram, to the Uplink, and beam it up when it is LIVE. The log says the output goes to "LISLE DEEP". | BLACK START (switch), the pylon lamps, the Uplink (DEFEND STATION), the Gorge Tram or the crest (RIDE or CROSS). | HOUNDs, SKITTERs, LOOKOUTs, the Core Portal PICKETs. | KILN comes for the panel: standing between it and the panel is the objective. |
| B | **LOW WATER** | Get into the Coolant Galleries **between two vents** (240 s of quiet) and recover the core sample from the pump room, with dry pockets as checkpoints. The PURGE button can flush a HOUND nest out early, at the cost of time. Leave by the intake tunnel in its dry window, or by the Riser. | The vent clock as a hazard cycle (CAMPAIGN 6.5), PURGE (switch), the intake tunnel (dry window), the gallery blast doors. | HOUNDs in the galleries, a CRADLE in the pump room. | None |
| C | **LAST CAR OUT** | Escort the Overland Tram's cabin carrying a capacitor bank from Redmesa **in** to the terminal (a driven mover that only moves while a frame stands in it and the line is powered), unload it onto a haul truck on the Shelf, and ride the truck to the Core Portal. Defend the cabin from LOOKOUTs and a TRESTLE on the way. | The Overland Tram (driven), the haul truck (driven), the Core Portal. | LOOKOUTs, the TRESTLE, LONGSIGHTs on the mesas. | None |

**Reconciling with `CAMPAIGN.md` chapter 2** (what this layout changes for its missions):
- **2-1 OUTFALL** has players come *down* by the Cliff Lift and the Gorge Tram. Here the Cliff Lift runs from the floor
  up to the Lift Head pad. In a mission the Lift Head can be the drop zone and the lift a triggered ride down. The
  Outfall Slot leads to the **Core Hall**, not the Dam Crest.
- **2-2 SPILLWAY** fits as written (the vents, the Intake Towers' gates, the Core Hall, KILN going for the core).
  Mission A above is close to it and could replace or extend it.
- **2-3 MESA LIGHT** has the Overland Tram carry a capacitor *up to the Uplink*. Here the Overland Tram runs east from
  the Shelf and the Uplink is on the West Mesa, so the capacitor would come in by the Overland Tram (mission C), then
  cross by the Gorge Tram and climb the Chimney or the Mesa Road. Or the mission can use the Gorge Tram only.
- The campaign's vent timing (a 5 s warning, 8 s of venting) is shorter than this map's (60 s warning, 20 s of steam,
  a flood to 65 s). Missions can play the map's cycle or force their own (a triggered vent).

**Settled** (`CAMPAIGN.md` chapter 2, second pass, 2026-12-07): all three in the map's favour. 2-1 OUTFALL drops at the
Lift Head, rides the Cliff Lift down and goes up the Outfall Slot into the galleries (merged with LOW WATER); 2-2 is
BLACK START (mission A); 2-3 is LAST CAR OUT (mission C: the capacitor comes in by the Overland Tram and crosses by the
Gorge Tram to the Uplink); the missions use this map's vent clock.

## 11. How it plays in PvP extraction

**A raid (35 minutes, 16 players):**

1. **0:00-2:00, the drop.** West players take the Uplink compound, the Mirror Field, the Boathouse or the Ranch; east
   players the Comms Array, the Staff Village, the Ranger Post, the Quarry or the Hoodoo Garden. S7 starts at the
   bottom, by the Bone Bar and Dry Fork.
2. **2:00-6:00, the first wave reaches the reactor.** S8 and S1 are closest (93 and 107 s). The **first vent at 4:00**
   splits that wave: the Ford shuts, the galleries flood, the steam rolls over the crest. Players learn the clock.
3. **6:00-15:00, the fight for power.** Whoever holds the control gallery can throw BLACK START. The pylons light, the
   Uplink becomes the map's magnet and KILN (if it is there) walks to the panel. The **first Overland Tram at 12:00**
   pulls the east to the terminal.
4. **15:00-30:00, the crossings.** West players have to cross to the Cliff Lift, east players to the Drain Adit. The
   crest, the Gorge Tram, Z2, the Ford and the Swing Bridge become the raid's chokepoints, and every vent closes two of
   them for a while. Flotsam brings players back to the floor after each vent.
5. **30:00-35:00, the last chances:** the 32:00 tram, the Uplink if the power holds, the lift's bell.

**Roles the map supports:**
- **Snipers** on the mesas: Signal Edge over the crest, the Spire over the terminal, the West Rim over Swallow Row and
  the crest. The berm, the Sentinels and the steam stop them from owning everything.
- **Mid-range fighters** on the ledges: Swallow Row's houses and walkways, the Shelf's barriers and Haul Camp.
- **Close fighters** in the slots and the reactor: the Outfall Slot, the Corkscrew, Dry Fork, the galleries, the Riser
  and the Core Hall.

**Counterplay built in:** the steam lets a team cross the crest under a sniper; the slots cross the layers out of sight;
the trams and ziplines are fast but loud gambles; the vent clock is the same for everyone, so a team that reads it
better wins the timing, not the dice.

## 12. Art direction: ink and cel

Harbour Yard's style (DIRECTION_LOG 46-48): flat bright colour per surface, a cel shader with banded light, black ink
outlines, a saturated but calm environment, players that stand out.

### Palette (sRGB, flat per surface)

| Surface | Colour | Note |
|---|---|---|
| Mesa top sand | `#E9C58E` | the biggest area: calm, warm |
| Rock strata, in bands | rust `#C8673F`, terracotta `#D98A5C`, deep red `#A94F33`, pale cream `#E8C9A2` | **the cliffs are flat colour bands** with thin ink lines between them: the map's signature look |
| Shadows | violet-blue `#6E5A8A` at low strength | coloured shadows (DIRECTION_LOG 46), so the walls in shade stay readable |
| Juniper and scrub | sage `#7C9A5E`, olive `#A3A66A` | sparse, in clumps |
| River | turquoise `#3FB8C8`; below the outfall `#33D1E0` | a little brighter where the coolant joins |
| Reservoir | teal `#2F8FAE` | |
| Dam concrete | warm white `#EFEDE6`, shaded `#C9CCD2` | the brightest big surface: the hot zone pops |
| Reactor accents | coolant cyan `#19C3D6` (glow), safety orange `#FF7A1A` | cyan only for glowing coolant, so it reads as "the reactor" |
| Plant steel | blue-grey `#5E7584` | pipes, gantries, tram towers |
| Tram cabins, lift cage | signal red `#E23D2E` | moving things are red: easy to track |
| Sky | pale blue `#BFE3F2` to a warm horizon `#F5E3C8` | |

Players' accent colours (teal and coral) are kept off big environment surfaces, except the river, which is calm.

### Light and time of day

**Bright late morning**: the sun high in the east-south-east, so the gorge floor is lit, the west walls are in sun and
the east walls in soft violet shade. Three light bands in the cel shader. No haze over 600 m (`lighting.ron` gets a
`canyon_reactor` profile on `default`'s base). The **big planet** stands in the northern sky over the reservoir, the
skyline's anchor.

### Landmarks and skyline

From any rim the skyline reads, west to east: the **Uplink tower** with its white ring; the **dam** with its lamp board
and the steam plume; the **Comms mast** (red and white) over the reservoir; the **Spire** in the south-east; the
**Anvil** in the bend; and the **tram cables** with their red cabins across the middle.

### Props from `harbour/props.rs` to reuse (about 40 of the 55)

| Group | Props |
|---|---|
| Vehicles | `service_van`, `fuel_bowser`, `light_tower`, `scissor_lift`, `pallet_jack` |
| Port and street furniture | `jersey_barrier`, `water_barrier`, `cones`, `gate_booth`, `boom_barrier`, `hydrant`, `hose_cabinet`, `life_ring` (reservoir, river), `bus_shelter` (tram stops), `street_lamp`, `traffic_light` (crest road), `bench`, `litter_bin`, `vending` (Overlook, terminal), `ev_charger`, `planter` |
| Industrial | `pallets`, `crates`, `drums`, `ibc`, `cable_reel`, `gas_cage`, `skip`, `wheelie_bins`, `substation`, `genset`, `site_cabin` (Haul Camp), `compressor`, `pipes`, `hvac`, `toilet`, `tyre_stack` |
| Nature | `rock`, `agave`, `grass`, `bush_round`, `tree_pine` (reservoir shore only) |

### New props needed

| Kind | Props |
|---|---|
| Terrain kits | strata cliff walls (extruded bands), mesa lips, talus and boulders (large), hoodoos (a set of 6), the Sentinels, slot canyon walls with chokestones, scree chutes, gravel bars |
| Vegetation | juniper (2 sizes), sagebrush, a desert grass clump, a flowering cactus (original shapes) |
| The dam and the reactor | the arch dam kit (crest, parapets, face catwalks), stop-log gates, the crest gantry, the intake tower, the vent stacks, the vent-clock lamp board, the turbine-generator set, the fusion ring, coolant headers and big pipes, the Riser stair shaft, blast doors, control consoles |
| Lifts and trams | tram cabin (gorge and overland), station bullwheel house, tram tower, the Cliff Lift's cage, track and head frame, the Swing Bridge |
| Buildings | cliff house modules on stilts (Swallow Row), the Overlook, the Uplink station and emitter ring, the comms dishes and mast, the ranch house and barn, the wind pump and water tank, the ranger hut, solar panel rows |
| Machines and props | the autonomous haul truck, wrecked dozer, loader and drill rig, power pylons, survey tripod |
| Containers | coolant rack, fuel cask, survey case, freight cage |

All vehicles and machines are built flat and procedural (no TRELLIS, DIRECTION_LOG 47), as the harbour's props are.

## 13. Performance

- **Draw distance.** From a mesa top the whole map is in view (the diagonal is 1.56 km), so the terrain and the cliffs
  are drawn to 1.6 km as big, simple, faceted meshes. Props fade by size with `view_distance.ron`'s bands (small props
  at 70 m, up to 7 m props at 500 m); big structures (the dam, the towers, the Uplink) always draw. Beyond the bounds, a
  low badlands ring (about 3k triangles) and the sky with the planet.
- **Triangle budget** (a starting point to measure):

| Part | Triangles |
|---|---|
| Terrain heightfield (mesa tops, floor) and the cliff walls | 400k |
| The dam, reactor exteriors, trams, lift | 250k |
| Interiors (Core Hall, Turbine Hall, galleries): drawn only near or inside | 300k |
| Swallow Row, Staff Village, stations, buildings | 250k |
| Props (instanced and merged per 32 m cell, `map_perf.ron`) | 900k |
| Vegetation (instanced juniper and scrub) | 250k |
| **Total in the scene / in view at once** | **about 2.35 M / at most 1.3 M** |

- **Lights:** the sun and the sky only outdoors (no shadowed point lights outside). Interiors: at most 12 point lights
  in the reactor's halls together, 4 of them with shadows. The coolant glow and lamp boards are emissive, not lights.
- **Steam:** the smoke renderer, at most 8 volumes alive (the vent's 8 stacks).
- **Occlusion:** the gorge walls hide most of the floor from the mesas' interiors, and the halls are closed rooms:
  draw them only when the camera is inside or within 30 m of a door (a per-room flag, cheap). Slots are open to the
  sky, so they rely on frustum and distance culling.
- **Collision:** a heightfield for the mesa tops and the floor, convex brushes for the cliffs and ledges (about 3-5k
  brushes, on the existing `BrushGrid` broadphase).
- **Network:** cycle movers and the vent cost nothing; triggered movers and switches send one small record each.

## 14. Build plan

### Order

| Step | What | Playable result |
|---|---|---|
| 0 | The user's decisions (section 15). | |
| 1 | **Blockout from data:** `vetf_sim::maps::canyon_reactor` builds the heightfield and the cliff brushes from `layout.py`'s centreline and offsets (moved into a RON), the ledges, the Anvil, the slots, the dam as boxes; bounds and clips; the five ziplines (existing code); the spawn zones; the four extract points as plain zones. A minimap (`make_minimaps`). | Walk and zip every route; check the travel times and the hops. |
| 2 | **Data-driven movers:** generalise Harbour Yard's crane into movers read from RON: Shuttle (the Gorge Tram), Gantry (the crest), Timetable (the Overland Tram), Incline (the Cliff Lift, triggered), PathLoop (trucks). The triggered record `{mover, script, start_tick}` (shared with the campaign). | Ride the trams and the lift. |
| 3 | **The vent clock:** water volumes (level by tick: wading, current, damage), steam volumes on a timer, door states, flotsam spawns, the lamp board and horns. | The six-minute rhythm. |
| 4 | **Switches and extract kinds:** BLACK START and the power chain, the Cask Vault key, PURGE; `PowerGated`, `Ride`, `WaterGated` extracts in `rules.ron`. | A full PvP raid loop. |
| 5 | **Art in ink and cel:** strata cliffs, the dam and reactor kit, Swallow Row, the stations, the new props and the four containers; `lighting.ron` profile; the map card (`maps.ron`, body `desert_moon`). | It looks like the map. |
| 6 | **Loot:** loot spots, the new boxes and tickets in `loot_boxes.ron`, the flotsam table, the key item, `ammo_bias`. | Loot worth fighting for. |
| 7 | **PvE** (once `ENEMIES.md`'s machines exist): the groups of 8.3, KILN's vent-clock patrol and its BLACK START reaction. | The machines and the boss. |
| 8 | **Performance and playtests:** `map_perf.ron` merge, room flags, the budgets above; the user's playtests. | |

### Code and data

- **New data:** `game/assets/data/maps/canyon_reactor.ron` (the layout: centreline, offsets, ledges, places, routes),
  `canyon_reactor_movers.ron` (section 6), additions to `loot_boxes.ron` and `loot.ron` (the key), a card in
  `maps.ron`, a profile in `lighting.ron` and `map_perf.ron`.
- **New code:** the map builder; data-driven movers (an extension of `maps::scripted_at`); water volumes (wade, current,
  damage); timed steam volumes; switches with host state; extracts attached to a mover or a switch; room-based draw
  flags. Tests: the movers' poses are pure functions of the tick (and of the trigger record), no two movers overlap,
  every jet hop in the data is inside the Heavy envelope, every layer change has a connector, the vent's water never
  traps a player without a way out.

### Risks

- **Falls.** Fall damage counts from the peak, so a jet cannot soften a fall. A canyon invites falls; if playtests show
  too many broken legs, either more railings or a rule change (a "jet brake": count the fall from the jet's last burn).
  This is a question for the user.
- **Snipers on the mesas.** 74 % of the map is mesa top with long lines. The berm, the Sentinels, the steam and the
  gorge's bends break the worst lines, but the mesas may feel empty or too exposed; the bounds can come in 100 m on
  the east and west.
- **Cliffs in collision.** A heightfield cannot do vertical walls; brushes must meet it without seams. Harbour Yard's
  test (every piece drawn inside its collision) should be extended to "no gap a player can fall through".
- **Riders at speed.** `carry` is proven on the yard crane at 1.2 m/s; the trams run at 6 m/s with rollback. Jitter
  is the risk to check first (step 2).
- **Water is new code** (wading, current, a moving surface). The other new maps (`deep_city`, `cruise_liner`) need it
  too: build it once.
- **Bots and machines on three layers** need a navigation graph with links for stairs, ladders, ziplines and movers;
  `layout.py`'s route graph is a seed.
- **Performance** with the whole map in view from the rims.

## 15. Decisions for the user

1. **The name:** HOLLOW SUN (recommended), SUNDER GORGE or REDLINE DAM?
2. **The body:** the desert moon?
3. **Size:** 1200 × 1000 m with wide mesa tops, or bring the east and west bounds in by about 100 m?
4. **Raid:** 16 players and 35 minutes (Landfall Valley's 30 plus 5 for the climbing)?
5. **Falls:** keep falls as they are (every layer change needs a connector), or add a jet brake?
6. **Power:** can players cut the power again after BLACK START (after a 120 s lock), or only KILN?
7. **The boss:** KILN in 40 % of raids (this proposal) or in every raid (`ENEMIES.md`)? And the Cask Vault opening on
   the vent clock as well as with the key?
8. **The river:** wading only at the Ford and the shallows (no swimming)?
9. **The Overland Tram:** calls at 12:00, 22:00 and 32:00, up to 8 riders, squads may share a cabin?
10. **The vent:** every 6 minutes, with this flood and steam damage?
11. **Optional parts:** the haul trucks (M8) and the PURGE button: build them, later, or never?
12. **AI operators:** up to 4 to fill raids under 12 humans?
13. **Time of day:** bright late morning?
