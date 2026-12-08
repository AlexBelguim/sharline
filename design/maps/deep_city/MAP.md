# LANTERN REEF (deep_city): an underwater city

**Status: a proposal.** Nothing here is in `art/DIRECTION_LOG.md` yet. The user's idea (an underwater city with glass
domes, tunnels, a park under a hub dome, farms, a plant, a moon pool and pressure doors) is worked out here as a map for
the extraction mode, with hooks for the PvE campaign. Every number is a starting value to tune in playtests and in build
mode. Enemy names are placeholders; `design/systems/CANON.md` 5 maps them onto ENEMIES.md's roster (RATTER is a HOUND,
LIMPET a rail PICKET, BULKHEAD a PLOW; SKATE is proposed as a new aquatic drone). `CAMPAIGN.md` chapter 6 uses this map.

| File | What it is |
|---|---|
| `MAP.md` | This document. |
| `plan.svg`, `plan.png` | Top-down plan: zones, POIs, tubes, movers, extracts, spawns, robot groups, the boss, scale and north. |
| `section.svg`, `section.png` | North-south section along x = 300, from the seabed to the surface. |
| `CONCEPT_PROMPTS.md` | Five Krea2 prompts for concept art (not rendered yet). |
| `src/make_plan.py` | The layout as data. It draws both SVGs and prints the route table in section 6. Change the layout there. |

![plan](plan.png)

## 1. The pitch

A bright, still-running city on the floor of a shallow, clear sea. Glass domes glow on white sand between coral
bommies and swaying kelp; sunbeams fall through 36 m of turquoise water; schools of yellow and coral fish turn over the
tubes. The people are gone, but the city is not: the park under the big dome is still mowed, the farms still grow, the
supply sub still keeps its timetable, and the city's lower ring still floods and drains every five minutes like a slow
breath. Its machines treat every frame as a trespasser.

Three things make it play differently from every other map:

1. **Two worlds, one map.** Inside the domes it is dry and fast: sprint, slide, jetpack, ziplines. Outside, on the
   seabed, frames walk heavy and floaty, with no jetpack and a short view. Every route is a choice between the fast
   inside (where everyone else is) and the slow outside (where nobody sees you coming).
2. **Glass you can see through but not shoot through.** The domes and tubes are pressure hulls. You see the enemy
   crossing the next tube, you can call it out, you cannot hit them. Information is the currency, and the shot has to
   be earned by going round.
3. **The city moves on a clock.** A glass lift rises to the surface every 100 s, the supply sub docks every 6 minutes,
   the lower ring floods and drains every 5 minutes, the seed vault opens for 90 s every 6 minutes, and the farm racks
   turn all the time. Everything is a pure function of the match tick, like Harbour Yard's crane, so nothing is sent.

## 2. Lore hook: why it is here, and what happened

- **Where:** the **ocean moon** (DIRECTION_LOG 23 already puts the Showhome suburb on it). Its islands sit on a warm,
  shallow shelf along a line of volcanic vents.
- **Why a city:** the colony built it to feed and water the island towns. It grew food (hydroponic domes and fish
  pens), made fresh water (desalination) and power (the vents). Down here the sea is calm, warm and full of light.
- **What happened (a proposal; the reason the colonists left belongs to `CAMPAIGN.md`):** the people left on the lift
  and the supply sub. The city's caretaker system, called **KEEL** by the colonists, kept everything running: the farms
  grow, the café's menu board still cycles, the supply sub still runs its route to an empty surface depot, and the
  lower ring floods and drains on a cycle because the one ballast pump that was failing never got fixed. KEEL's
  security machines still guard the city against intruders. To them, frames are intruders.
- **Why frames come:** the **seed vault** (the colony's seed stock, the most valuable thing a young colony owns), the
  plant's parts, and everything the people left behind.
- **The beam hook (DIRECTION_LOG 43):** a beam cannot reach through 36 m of water. A pod can fall in, but anything that
  leaves must reach a **dry receiver**. The city has four kinds, and they are the extracts:
  - the **buoy station** on the surface, at the top of the Glass Lift;
  - the **snorkel bells**: diving bells on the seabed with a dry tube up to a small receiver at the surface, so the
    beam comes down the tube (two frames at a time);
  - the **dry dock's freight receiver**, built to beam heavy cargo, which only works when the dock is pumped dry;
  - the **lifeboat capsules**, each with a one-seat receiver for when it bobs up: too little bandwidth for a backpack.
  - The supply sub (the **Mule**) simply carries frames up to the surface, where the buoy station takes them.

## 3. Name

| Name | Why |
|---|---|
| **TIDEGLASS** (favoured) | The city's own name on its signs: tides and glass domes. Short, reads well on the map card, original. |
| LANTERN REEF | The domes glow like lanterns on the reef at the edge of the fog. |
| KELPHOLM | A colony place name ("holm": a small island), plain and believable next to Old Haven. |

The folder and map id stay `deep_city`; the card says **LANTERN REEF** (the user's pick, DL 52).

## 4. Size and frame

- **Frame:** x east, y north, z up, metres, origin at the south-west corner, like every map in `design/maps/`.
  Bevy = `(x, z, -y)`.
- **Bounds:** x 0-600, y 0-480: **0.29 km²**.
  - Landfall Valley is 1300 × 1100 m (1.43 km²), so Lantern Reef is about **a fifth** of it.
  - Harbour Yard is 105 × 62 m; the Commons dome alone (100 m across) is about as wide as it.
- **Built floor area (dry):** about 38,000 m²: the Commons 7,850 plus its promenade 1,700; the Greenhouse 4,500; the
  Archive 3,400; the Bubbles about 3,500 over two floors; the Ventworks 4,400 plus catwalks; the Wet Dock 2,900; the Dry
  Dock 2,600; the Undercroft 2,200; the tubes about 3,000.
- **Why it is big enough:** outside, everyone moves at 60 % speed. A crossing of the map outside takes as long as a
  crossing of a map about 1,000 m wide on foot (section 6), so the slow seabed spreads players out while the dry
  centre pulls them together.
- **Height range:**

| What | z (m) |
|---|---|
| Sub channel (a dredged trench to the moon pool) | -8 |
| Pump Hall floor | -4 |
| Undercroft (the Ballast Ring): floor, ceiling | -2, 2.5 |
| Seabed (the sand on the shelf) | 0 (the reef rises to 18 in the north; the drop-off falls away in the east) |
| Archive vault floor | 0 |
| Dome and tube floors (domes sit on 4 m plinths, tubes on 4 m stilts) | 4 |
| Lift Island in the Commons pond | 6 |
| Archive floor (the reef rises) | 6 |
| Bubbles upper floors; Wet Dock mezzanine | 8.5; 9 |
| Ventworks catwalks; roof | 10 and 16; 22 |
| Commons promenade ring | 12 |
| Greenhouse upper gantry | 14 |
| Dry Dock pump room; the water in the dock when flooded | 12; 15 |
| Crown Walk (outside ring on the Commons dome) | 20 |
| Vent lift tops | 20-21 |
| Commons dome apex | 30 |
| Ceiling clip outside | 30 |
| Sea surface | 40 |
| Buoy station (scenery, only seen from the lift) | 40-48, mast to 54 |

![section](section.png)

## 5. Zones and POIs

The layout is a hub and four spokes, with two outer arcs and two open flanks:

- **The centre:** the Commons, with the Glass Lift (X1).
- **Four glass spokes** to the Archive (north), the Bubbles (north-east), the Wet Dock (south) and the Greenhouse
  (north-west). Each spoke has a **junction node** 12 m outside the Commons, with a pressure door and stairs down to the
  Undercroft.
- **The north arc:** the Reef Gallery tube from the Archive to the Bubbles.
- **The south arc:** the Dry Dock, the Hangar Link, the Wet Dock, the Pipe Gallery and the Ventworks.
- **The Undercroft:** a ring tunnel under the city that joins all four spokes and floods on a cycle.
- **The open flanks:** the kelp forest (west) and the wreck and vent field (east) are seabed only. Going round outside
  is the only way between the two arcs that avoids the Commons and the Undercroft.

### The Commons (hub dome): L3

- **What it is:** a glass dome 100 m across and 26 m high on a 4 m plinth, the city's park. Lawn terraces, round and
  blossom trees, a pond in the middle with the **Lift Island** (z 6) and the Glass Lift's open cage rising from it. Round
  the edge, a ring of two-storey shop fronts (the **Arcade**): a café, the **Exchange** (a small bank with a vault room),
  a clinic, a security kiosk and shops. Over them runs the **promenade** at z 12.
- **Sightlines:** up to 100 m across the park, broken by trees, terraces, the island's lift cage and kiosks. From the
  promenade every bridge to the island is in view (35-44 m).
- **Cover:** terrace walls (0.9 m), planters, café seating, kiosks, tree trunks, the pond's 0.6 m rim, the Arcade's
  pillars.
- **Verticality:** the promenade (z 12) by four stairs and by jet from the terraces; two ziplines from the promenade's
  west and east ends down to the island (about 36 m, about 3 s); the Crown Walk outside on the dome (z 20, see the
  seabed below).
- **Ways in:** four spokes (N, E, S, W), four wet porches at the diagonals, and the Undercroft stairs in each node.
- **Loot (L3):** the Exchange's vault room (2 secure boxes), the clinic (3 medical boxes), the security kiosk
  (1 weapon case), shops and café (4 crates, 6 ground).
- **Why fight here:** it is the shared extract. Everyone passes through or near it; the lift's timetable makes the
  fights come in waves.

### The Greenhouse (hydroponic dome): L2

- **What it is:** a dome 76 m across, 18 m high, full of stepped grow beds under warm lamps, a fish nursery pool, a seed
  shed, and **six carousel racks** (M5): 10 m tall loops of grow trays that turn all the time.
- **Sightlines:** short and changing: the racks and their trays cut the dome into lanes that open and close.
- **Cover:** grow beds (1.1 m), the racks' frames, trays at every height, the seed shed.
- **Verticality:** ride a tray up to the **upper gantry** (z 14) or jet to it from the top bed (z 9.5, a 4.5 m jet).
  The gantry overlooks the whole dome and the W spoke's door.
- **Ways in:** the W spoke (73 m from the Commons' rim), two wet porches (west into the kelp, north toward the pens).
- **Loot (L2):** 6 hydro cabinets, 2 crates, 4 ground.

### The Archive (seed vault and labs): L4

- **What it is:** an opaque block built into the reef, 70 × 36 m. Labs, offices and an observation gallery at z 6; under
  them the **cold vault** (z 0), banks of seed drawers in frosted white light. The vault's door (M6) opens on a clock.
- **Sightlines:** the long lab corridor (60 m) east-west; the gallery's glass band looks out over the fish pens (see
  only). The vault is close quarters: drawer banks 2.5 m tall in rows 3 m apart.
- **Cover:** lab benches, cold cabinets, the drawer banks, a security desk at the north spoke's door.
- **Verticality:** the vault is a pit under the labs; a mezzanine bridge crosses it at z 6 with two stairs down.
- **Ways in:** the N spoke (102 m from the Commons), the Reef Gallery (from the Bubbles, 109 m), one wet porch on the
  west end, and the vault's **one-way sea hatch** (out only, onto the reef crest).
- **Loot (L4):** 8 seed drawers (vault), 2 secure boxes (labs), 2 weapon cases (security), 2 medical boxes.

### The Bubbles (homes): L2, with an L3 penthouse

- **What it is:** seven small domes (22-26 m across) joined by short tubes 4 m wide: flats on two floors (z 4 and z 8.5),
  the **Snug** (a bar, B1), a school room, laundry, and the **penthouse** dome (B6) with a private garden. The
  **Capsule Bay** (X4) hangs off B6's east side.
- **Sightlines:** short. Rooms, stairwells and bending tubes; the longest is about 35 m along a tube.
- **Cover:** furniture, kitchen islands, partition walls (wallbangable), bunk beds, the bar.
- **Ways in:** the E spoke (83 m from the Commons), the Reef Gallery, wet porches at B3 (south) and B4 (north).
- **Loot (L2-L3):** 8 duffels, 3 crates, 6 ground, 2 medical boxes; the penthouse holds 1 secure box.

### The Ventworks (geothermal plant and desalination): L3

- **What it is:** an industrial hall 80 × 55 m, half sunk into the reef rock. The **turbine hall** in the middle (two
  turbines, catwalks at z 10 and z 16), the **desal gallery** along the north (membrane racks), the **control room** on
  the west side (z 10). Outside to the east, the vent field.
- **Sightlines:** the turbine hall is 40 × 35 m, crossed by catwalks; the desal gallery is one long lane (70 m).
- **Cover:** turbine casings, pipe runs, pumps, membrane racks (shootable through their mesh, not their tanks).
- **Verticality:** two stair towers to the catwalks; a roof hatch from the top catwalk to the roof (z 22), which is
  outside: reach it from the vent lifts.
- **The purge (M7):** the turbine hall's floor vents steam every 5 minutes (section 7).
- **Ways in:** the Pipe Gallery (85 m from the Wet Dock), wet porches east (vent field) and south (sand flats), the roof
  hatch.
- **Loot (L3):** 4 crates, 3 ammo boxes, 2 weapon cases, 4 ground; the control room holds 1 secure box.

### The Wet Dock (moon pool): L3

- **What it is:** a hangar 80 × 36 m with a **moon pool** (36 × 12 m) open to the sea in its floor. The **Mule** (M2)
  surfaces in it on its timetable; a **dock crane** (M3) on rails over the pool moves cargo pods between the Mule and the
  quay. Dive lockers along the north wall, offices on a mezzanine (z 9) along the south.
- **Sightlines:** across the pool (12-36 m); along the quay (80 m), broken by cargo pods and the crane's legs.
- **Cover:** cargo pods, crates and lashing cages on the quay; the Mule's hull while it is docked.
- **Verticality:** the mezzanine (z 9); the crane's beam (z 17) by its leg ladder; the Mule's sail (z 7.6).
- **Ways in:** the S spoke (87 m from the Commons), the Hangar Link (60 m from the Dry Dock), the Pipe Gallery, and
  **the moon pool itself**: swim in along the sub channel and climb out of the pool.
- **Loot (L3):** 6 dive lockers, 4 crates, 2 ammo boxes, 1 weapon case; the Mule's hold (2 cargo pods rolled anew at
  each docking).

### The Dry Dock (flooded hangar): L2-L3

- **What it is:** a barrel-roofed hangar 80 × 32 m, flooded to z 15 most of the raid. An old research sub, the
  **Pelican**, sits on its cradle; the freight receiver (X3) is a ring in the floor. The **pump room** (z 12, dry) looks
  down on it through windows, at the end of the Hangar Link.
- **When flooded:** a slow underwater room; divers come in through its sea-door porch on the south side. The Pelican's
  hold is lootable underwater.
- **When drained (M10):** an 80 m dry hall with long sightlines, the Pelican as the only big cover, and the receiver
  live in the middle.
- **Loot (L2-L3):** the Pelican (2 cargo pods, 1 weapon case), 2 crates, 2 ammo boxes.

### The Undercroft (the Ballast Ring): L2

- **What it is:** a ring tunnel 5 m wide under the city, at radius 62 m round the Commons (a lap is 389 m). Pipes,
  ballast tanks, pump rooms. Each junction node has stairs down to it. The **Pump Hall** (18 × 14 m, floor z -4) sits on
  its north-west, where the boss may live.
- **It floods on a cycle (M4):** dry it is the fastest way round the city (a lap in 56 s); flooded it is slow (93 s)
  but its four **sea gates** open, so the sea comes straight into the heart of the city.
- **Loot (L2):** 4 crates, 2 ammo boxes; the Pump Hall holds 1 secure box.

### The seabed (outside)

| Area | Where | What it is | Sight | Cover | Loot |
|---|---|---|---|---|---|
| **Kelp forest** | x 0-85 (bulging to 110 by the Greenhouse) | Kelp 15-22 m tall in groves, rocks, a few drift pods. Spawns S1, S4. | 15-25 m | kelp stalks (they hide, they don't stop bullets), rocks | L1-L2 drift pods |
| **Reef crest** | y 440-480 | Coral reef rising to z 18, bommies, sea fans. The North Bell (X5). Spawn S2. | up to 75 m (fog), broken by coral | coral heads, ledges | L1 |
| **Mariculture pens** | x 190-255, y 395-440 | Six net pens (12 m round, 8 m tall), mussel lines on buoys. | short through nets | nets hide, don't stop bullets; anchor blocks do | L1-L2 |
| **Pipe Road** | y 135, x 200-420 | A pipeline on the sand (1.6 m pipes on saddles) from the Ventworks to the Dry Dock, crossing under the S spoke. Two bubble curtains cross it. | long (up to 75 m) | the pipes, saddles, valve housings | L1 |
| **Sand flats** | y 0-55 | Open sand, ripples, a few rocks and dropped cargo; the sub channel; the South Bell (X6); bubble curtain C3. Spawn S5. | 75 m (fog) | rocks, dropped cargo, the channel's lip | L1 drift pods |
| **Vent field** | x 500-578, y 60-205 | Black rock pillars, warm shimmer, five vent lifts (M9). Spawn S6. | broken | rock pillars 3-14 m tall | L1-L2 |
| **The wreck Kittiwake** | (548, 248) | A cargo sub 58 m long lying on its side on the shelf edge; a walkable hull with two holds. | short inside | the hull | L2-L3 (4 cargo pods, 2 weapon cases) |
| **The drop-off** | x 578-600 | The shelf edge: the sand falls away into deep blue. It is the map's east edge. | | | |
| **Crown Walk** | on the Commons dome, z 20 | An outside maintenance ring. Two **rib stairs** (NE and SW) of 2 m steps climb to it (underwater jumps). It sees down into the whole park through the glass and 75 m round outside. | 75 m | the ring's rail | none |

**Edges:** the kelp forest thickens to a wall in the west; the reef rises past the clip in the north; the drop-off in
the east (a clip at its lip); the sand flats end at a line of old anchor blocks and a fence of marker buoys in the south.

## 6. Movement

### Dry (domes, tubes, the drained docks)

Movement is as `movement.ron` has it: sprint 7.0 m/s, slide about 11.6 m from a sprint, jump 1.0 m, jet rise 5.65 /
5.25 / 4.65 m (Light / Medium / Heavy), mantle up to 2.2 m, ziplines 8-13 m/s. The layout keeps to these limits:

- **Every main route** needs no jet. Every jet route is at most 4.6 m up (Heavy can do it): the Greenhouse gantry from
  the top bed (4.5 m), the Commons promenade from the upper terrace (4.0 m), the Ventworks top catwalk from the lower
  one's handrail box (4.5 m).
- **Sprint-jump gaps** are at most 4 m (a 7 m/s sprint jump covers about 4.5 m on the flat). **Jet gaps** are at most
  8 m on the level.
- **Ziplines:** two in the Commons, promenade (z 12) to the Lift Island (z 7), about 36 m each, about 3 s.

### Underwater (the sea, the flooded Undercroft, the flooded Dry Dock)

Robots need no air, so frames simply walk on the seabed. The rules are few and all of them are data (a new `water`
block in `movement.ron`):

| Rule | Value | What it gives |
|---|---|---|
| Speed | × 0.6: sprint 4.2, jog 2.9, walk 1.6 m/s | Outside is slow and committing. |
| Gravity | × 0.4 (7.6 m/s²) | Jumps rise **2.5 m** and hang for 1.6 s; a running jump crosses about 6.5 m. Floaty, not swimming. |
| Fall | terminal 5 m/s, no fall damage | Step off anything. |
| Jetpack | off | The outside has no fast verticals except the vent lifts. |
| Slide | off | |
| Mantle | on (2.2 m) | With a jump, ledges up to about 4.5 m can be climbed: the rib stairs, the reef ledges. |
| View | fog in three flat bands: clear to 20 m, then 45 m, solid at 75 m (bright aqua, never dark) | Mid range at most; ambush ground. |
| Bullets | lose 1.5 % damage a metre in water; stop after 60 m of water | Shooting into or across water is weaker. |
| Throwables | frag radius × 0.8; smoke is a silt cloud (same function); molotov fizzles; EMP radius × 1.25 | |
| Sound | footsteps' noise radius × 0.5; everything muffled (a low-pass) | Outside is quiet. |
| Frames in the fog | frames are fogged at 60 % of the world's rate, and keep their ink outline | Players stand out (the art rule) up to about 50 m. |

**Getting in and out of the water: wet porches.** Every dome has open arches in its plinth below the water line. From
the sand a ramp rises through the arch into a pool inside the dome's rim; the pool's surface sits at the dome's floor,
held down by the dome's air (the diving-bell principle). You walk up out of the water onto the floor. **No door, no
cycle, no wait.** The bells work the same way: walk in under the skirt and rise into the air pocket.

**Vent lifts (M9).** Five vents in the vent field blow on a cycle. A frame in a vent's column while it blows is pushed
up at 6 m/s to z 20-21, then floats down at 5 m/s. They are the outside's only fast verticals: onto the Ventworks roof,
onto rock pinnacles over the vent field and the sand flats.

**What it costs to build:**
- A water volume list in the level (boxes with a water surface height, which can be a function of the tick: section 7).
- A per-player "in water" test (the capsule's middle under the surface) that swaps the movement numbers.
- The client look in water: fog bands, a tint, caustics.
- The bullet loss along a ray's water length (a box-segment test).
- Throwable tweaks, and an up-current volume for the vents.

Each is small and testable. The biggest unknown is how it feels: test it in greybox first (build plan, step 2).

### Routes and times

Times at full sprint: 7.0 m/s dry, 4.2 m/s in water. Straight lines between door points, so real times run about
10-20 % longer. (Printed by `src/make_plan.py`.)

| Route | Length (m) | Of it dry (m) | Sprint time | Note |
|---|---|---|---|---|
| Commons rim to Greenhouse rim (W spoke) | 73 | 73 | 10 s |  |
| Commons rim to Archive door (N spoke) | 102 | 102 | 15 s |  |
| Commons rim to the Bubbles' B1 (E spoke) | 83 | 83 | 12 s |  |
| Commons rim to the Wet Dock door (S spoke) | 87 | 87 | 12 s |  |
| Wet Dock to Dry Dock (Hangar Link) | 60 | 60 | 9 s |  |
| Wet Dock to Ventworks (Pipe Gallery) | 85 | 85 | 12 s |  |
| Archive to the Bubbles' B5 (Reef Gallery) | 109 | 109 | 16 s |  |
| Undercroft, a full lap, dry | 389 | 389 | 56 s |  |
| Undercroft, a full lap, flooded | 389 | 0 | 93 s |  |
| Greenhouse to Archive, outside through the pens | 152 | 0 | 36 s | seabed |
| Greenhouse to Dry Dock, outside through the kelp edge | 246 | 0 | 58 s | seabed |
| Bubbles to Ventworks, outside past the wreck | 167 | 0 | 40 s | seabed |
| Pipe Road, Ventworks to Dry Dock | 241 | 0 | 57 s | seabed, 2 curtains |
| S1 Kelp North to the Greenhouse porch | 148 | 0 | 35 s |  |
| S2 Reef Crest to the Archive porch | 91 | 0 | 22 s |  |
| S3 Wreck Shelf to the Bubbles' B4 porch | 98 | 0 | 23 s |  |
| S4 Kelp South to the Dry Dock porch | 128 | 0 | 31 s |  |
| S5 Sand Flats into the moon pool (sub channel) | 111 | 0 | 26 s | swim up the pool |
| S6 Vent Field to the Ventworks porch | 64 | 0 | 15 s |  |
| S1 to X6 South Bell, through the city | 703 | 476 | 122 s | the shortest mixed route |
| S3 to X6 South Bell, all outside | 329 | 0 | 78 s |  |
| S4 to X5 North Bell, up the kelp | 429 | 0 | 102 s | outside |
| S6 to X5 North Bell, through the city | 666 | 478 | 113 s |  |
| S2 to X3 Dry Dock, through the city | 540 | 449 | 86 s |  |
| S5 to X4 Capsule Bay, through the city | 551 | 440 | 89 s |  |
| Commons park to X2 The Mule (S spoke) | 155 | 155 | 22 s |  |

**Long sightlines in the tubes.** The spokes are straight and up to 102 m long. Each junction node offsets its two doors
by 3 m and has a planter island in the middle, so no line runs the whole spoke; the longest clear line in a tube is
about 60 m.

## 7. Moving and interactable objectives

Two kinds, as in the harbour:

- **Scripted movers:** where they are depends only on the match tick (`maps::scripted_at`, `Level::pose_scripted`,
  `CollisionWorld::set_scripted` and `carry`, as for Harbour Yard's crane). Host and clients agree with nothing sent.
  Some take a **phase offset from the raid seed**, so nobody can learn the timings off by heart, and every client still
  agrees.
- **Switches:** a player's action starts them. The host sends one small event (a start tick, or a door's state), and
  from then on the mover is again a function of the tick.

| # | Mover | Kind | Trigger and cycle | What it changes in play |
|---|---|---|---|---|
| M1 | **Glass Lift** (X1) | scripted | A 100 s loop from 3:00: doors open 30 s at the island, 30 s up, 10 s at the buoy, 30 s down. Holds 4. | The shared extract. The car is visible to the whole dome; for its first 8 s (z 6-16) it rises through an **open cage**, and riders can be shot. Then the glass sleeve covers it. A frame killed in the car rides back down as a wreck on the island. |
| M2 | **The Mule** (X2) | scripted | Docks at 6:00, 12:00, 18:00 and 24:00: 12 s surfacing, 75 s docked, 10 s dive. The hatch shuts 5 s before the dive. Holds 4. | Its deck bridges the moon pool (new cover and a new lane across the dock); its hold is rolled anew each docking; it is a timed extract. |
| M3 | **Dock crane** | scripted (tied to M2) | During each docking it lifts two cargo pods off the Mule's deck onto the quay; between dockings it carries two back aboard the next. | Cover on the quay moves twice a docking, like the yard crane's boxes. Its beam (z 17) is a perch over the pool. |
| M4 | **Ballast flood** (the Undercroft) | scripted, seed offset | 300 s: 180 s dry, 25 s filling, 70 s flooded, 25 s draining. The node stair doors seal while the water moves; the four sea gates open only while it is flooded. | Dry: the fastest loop under the city (56 s). Flooded: slow, quiet, and joined to the sea, so the outside reaches the middle of the city. Frames caught in it are not hurt, only slowed. |
| M5 | **Greenhouse carousels** | scripted | Six racks, 8 trays each, a lap every 42 s; neighbours turn opposite ways. | Cover at every height comes and goes; trays carry players up to the gantry (z 14). |
| M6 | **Archive vault door** | scripted | Opens 4:00-5:30, then for 90 s every 6 min (10:00, 16:00, 22:00). A city chime and the Archive's lights announce it 20 s before. | The L4 loot has a window. Anyone inside after it shuts must leave by the one-way sea hatch onto the reef. |
| M7 | **Ventworks purge** | scripted, seed offset | Every 300 s: 6 s klaxon and amber strobes, then 8 s of steam over the turbine hall floor (20 HP a second to the legs). | Clears the floor; pushes fights onto the catwalks. |
| M8 | **Bubble curtains** C1, C2, C3 | scripted, seed offset | A 90 s loop: each line blows for 20 s, 30 s apart. 14 m tall walls of bubbles. | Moving sight screens across the Pipe Road and the sand flats (sight only: bullets pass, as through smoke). |
| M9 | **Vent lifts** V1-V5 | scripted | Each blows 10 s in 18, staggered. | The outside's only fast way up: the Ventworks roof and the pinnacles. |
| M10 | **Dry Dock drain** (X3) | switch | A lever in the pump room. 60 s draining (loud pumps, alarm), 180 s dry with the receiver live, then 45 s refilling. 120 s before it can be pulled again. | Opens X3; turns an underwater room into a long dry hall. Everyone near hears it. |
| M11 | **Emergency seals** | switch | Seven seal levers (the four nodes, the Gallery node, the middle of the Hangar Link and the Pipe Gallery). A pull closes that door for 40 s; then 90 s before it works again. | Cut off a chase, split a squad, or buy time at an extract. A closed door is bulletproof. |
| M12 | **Ascent capsules** (X4) | switch, single use | Three capsules. A frame without a backpack climbs in; the hatch stays open 12 s, then it shuts and the capsule launches. Each capsule works once a raid. | A solo, light escape; the launch (a bright capsule streaking up with a bubble trail) tells everyone someone left. |

### The user's answers (DIRECTION_LOG 52) and the breach

- **The name is LANTERN REEF.** The map id stays `deep_city`.
- **Some glass cracks.** Most panels still stop bullets, but marked **weak panels** (a hairline frame, a slightly
  greener tint) crack under fire and then fail. That is what makes the breach below possible.
- **Players can't seal doors.** M11's seals close only for the city's own events: the breach (below) and the boss.
  The levers are gone.
- **UNDERTOW also appears in PvP raids.**

**M13 The Breach (the user's idea).** "A breach point that floods a street or area and spawns robot eels as a wave or
raid objective." Here is how it works:

| | |
|---|---|
| **Where** | One of three breach sites, drawn from the raid seed: the **Pipe Road** (the street between the Wet Dock and the Ventworks), the **Greenhouse west aisle**, or the **Bubbles' lower lane**. Each is a run of weak panels along a street or room, with its own seal doors at both ends. |
| **Triggers** | (a) **Scripted:** one breach a raid at a seed-drawn minute between 9:00 and 15:00. (b) **Player-made:** enough damage to a site's weak panels (explosives or sustained fire) breaks it early. That's a deliberate choice that floods your rivals' route. (c) **Campaign:** a mission scripts it as a wave objective. |
| **What happens** | 10 s of creaking, dripping and amber strobes. Then the panel bursts: a jet knocks back players in its line, and the area floods to chest height in 20 s, playing by the seabed rules (slow, floaty, no jetpack). The area's seal doors close after 25 s, **trapping anyone still inside** until the area drains, unless they get out through the wet porch the breach makes. |
| **The wave** | The flood brings a wave of **LAMPREY eels** (ENEMIES.md) through the hole: 3 in PvP raids, or 4-6 in PvE in two pulses. They hunt in the water and break the surface to strike anyone on the edges or the catwalks. An EMP thrown into the water floats every eel in it. |
| **The objective** | A **patch rig** (a carried tool, found in the Wet Dock's workshop) can be fitted at the hole: a 12 s interaction with the eels still coming. Patch it and the area drains in 40 s, the seals reopen and a **salvage reward** pops (a dive locker and the eels' parts). Leave it, and the area stays flooded for the rest of the raid: a slow wet shortcut, open to the sea. In PvE it is a named wave objective: *hold the street, patch the breach*. |
| **Fair for all** | The time and site come from the seed and the tick, so every client agrees. A player-made breach is one host event (the tick it broke). The eels are ordinary AI. |

```ron
breach: (sites: ["pipe_road", "greenhouse_west", "bubbles_lane"], scripted_window_s: (540.0, 900.0), warn_s: 10.0,
         fill_s: 20.0, water_z: 1.4, seal_after_s: 25.0, panel_hp: 900.0, eels_pvp: 3, eels_pve: (4, 6),
         patch_s: 12.0, drain_s: 40.0, stays_flooded_if_unpatched: true),
```

**Priority.** A first build needs M1, M2, M4 and M5: the lift and the Mule are two extracts, and the flood and the
carousels give the map its character. M3, M6, M7 and M10 come next; M8, M9, M11 and M12 last.

**Data** (a new `game/assets/data/deep_city.ron`; a sketch):

```ron
(
    lift: (opens_at_s: 180.0, board_s: 30.0, up_s: 30.0, top_s: 10.0, down_s: 30.0, z_bottom: 6.0, z_top: 42.0,
           cage_top_z: 16.0, capacity: 4),
    mule: (docks_at_s: [360.0, 720.0, 1080.0, 1440.0], surface_s: 12.0, docked_s: 75.0, hatch_shuts_before_s: 5.0,
           dive_s: 10.0, capacity: 4),
    dock_crane: (pods_per_docking: 2, hang_z: 9.0, travel_mps: 1.5),
    flood: (period_s: 300.0, dry_s: 180.0, fill_s: 25.0, full_s: 70.0, drain_s: 25.0, floor_z: -2.0, full_z: 2.5,
            seed_offset: true),
    carousels: (lap_s: 42.0, trays: 8, height_m: 10.0, alternate: true),
    vault_door: (first_open_s: 240.0, first_open_for_s: 90.0, every_s: 360.0, open_s: 90.0, warn_s: 20.0),
    purge: (period_s: 300.0, klaxon_s: 6.0, steam_s: 8.0, legs_hp_per_s: 20.0, seed_offset: true),
    curtains: (period_s: 90.0, on_s: 20.0, starts_s: {"C1": 0.0, "C2": 30.0, "C3": 60.0}, height_m: 14.0, seed_offset: true),
    vents: (period_s: 18.0, on_s: 10.0, up_mps: 6.0, top_z: 21.0),
    dry_dock: (drain_s: 60.0, dry_s: 180.0, refill_s: 45.0, cooldown_s: 120.0, flooded_z: 15.0, dry_z: 0.0),
    seals: (closed_s: 40.0, cooldown_s: 90.0),
    capsules: (count: 3, hatch_open_s: 12.0, no_backpack: true),
)
```

Tests to write with them: the lift and Mule timetables (the extract counts the right frames at the right tick); no
mover ever overlaps static collision; every tray and the lift car carry a standing player; the flood never reaches the
spokes; a seal door never closes on a player (it waits 1 s while one stands in the doorway).

## 8. Extracts

Each player sees four extracts: the two shared ones plus the pair for their spawn side. As on Landfall Valley, **each
side's always-open extract is on the far side of the city**, so everyone crosses it or goes round it.

| Extract | Kind | Where | For | Condition and countdown | What makes it contested |
|---|---|---|---|---|---|
| **X1 Glass Lift** | scheduled | Lift Island, Commons (300, 240) | all | Board while the doors are open (every 100 s from 3:00). The ride is the countdown: 30 s up, the beam locks at the buoy. Up to 4 frames. | The whole dome sees the island; four bridges and two ziplines lead to it; riders are open for 8 s in the cage. |
| **X2 The Mule** | timed | Wet Dock moon pool (300, 85) | all | Be in the hold when it dives (6:00, 12:00, 18:00, 24:00 dockings; 75 s docked). Up to 4. | Everyone knows the timetable; the dock has three ways in plus the pool; the hold is a small room to fight over. |
| **X3 Dry Dock** | conditional (drain) | the ring in the Dry Dock's floor (175, 86) | north spawns | Pull the drain lever (M10); once dry, 10 s in the ring. Live for 180 s. | The pumps are loud for 60 s, and the drained hall is 80 m of open floor. |
| **X4 Capsule Bay** | conditional (no backpack) | off the Bubbles' B6 (543, 345) | south spawns | No backpack. 12 s in a capsule with its hatch open, then launch. Three capsules, once each. | The bay's gallery is narrow; the open hatch faces the door. |
| **X5 North Bell** | always | reef crest (150, 462) | south spawns | 12 s inside the bell. Two frames at a time. | Far from the south side; the walk in is up open reef. |
| **X6 South Bell** | always | sand flats (430, 22) | north spawns | 12 s inside the bell. Two frames at a time. | Far from the north side; curtain C3 hides or reveals the approach. |

- **Raid length:** 25 minutes (Landfall Valley's proposal is 30: this map is a fifth of its size).
- **Extract kinds the game does not have yet:** a **ride** (the extract volume moves with a mover: the lift car, the
  Mule's hold), a **capacity** (bells: two), and **single use** (capsules). The rest (always, timed, conditional on a
  switch or on no backpack) are Landfall Valley's kinds.

## 9. Spawns

### Players: drop pods into the sea

- Pods fall as everywhere (DIRECTION_LOG 43), hit the surface in a white splash, and **sink**: a drag skirt opens and
  the pod drops the last 36 m in about 4 s on a bubble trail, braking onto the sand in a puff of silt. The hatch blows,
  and the frame steps out onto the seabed. Players feel the water before they see the city.
- **Six spawn zones on the seabed, three a side, two points each: 12 players.** Today's cap is 10 (`net.ron`
  `max_remote_clients: 9`); at 10, one zone a side stays empty.

| Spawn | Side | Zone (design m) | First cover | Nearest dry entry |
|---|---|---|---|---|
| S1 Kelp North | north | x 12-52, y 388-446 | kelp | Greenhouse west porch, 35 s |
| S2 Reef Crest | north | x 305-365, y 448-472 | coral | Archive porch, 22 s |
| S3 Wreck Shelf | north | x 556-576, y 282-336 | the wreck | Bubbles' B4 porch, 23 s |
| S4 Kelp South | south | x 12-52, y 28-92 | kelp | Dry Dock porch, 31 s |
| S5 Sand Flats | south | x 215-275, y 8-28 | the sub channel's lip | the moon pool, 26 s |
| S6 Vent Field | south | x 550-576, y 100-160 | rock pillars | Ventworks porch, 15 s |

- Players spawn at the start only, so the spawns' nearness to the other side's bells is safe; no spawn sees another.
  The closest pair across sides is S3 and S6, about 180 m apart round the vent field's pillars.

### AI players

Up to four bot frames (the existing bots, `vetf_sim::bot`) drop in later in pairs, at 2:00 and 9:00, into random spawn
zones: everyone sees their bubble trails. They loot along the POI routes, fight robots and players, and leave by the
lift or a bell.

### Robot groups (KEEL's security)

Placeholder names; the types go to `ENEMIES.md` (section 13). Robots start in place at the raid's start. A LIMPET that
sees a frame raises the zone's alarm: 30 s later a RATTER pair comes up from the nearest junction node's stairs (at
most three calls a zone in a raid).

| Group | Where | Robots | Behaviour |
|---|---|---|---|
| E1 | Commons park | 2 RATTER | Patrol the terraces and bridges; light, so the shared extract is not a PvE wall. |
| E2 | Greenhouse | 3 RATTER, 1 LIMPET | The limpet crawls the gantry's rail; ratters hunt between the racks. |
| E3 | Archive | 1 BULKHEAD, 2 RATTER, 2 LIMPET | The bulkhead holds the vault's stairs; limpets on the vault ceiling rails. |
| E4 | Bubbles | 2 RATTER | Roam the tubes. |
| E5 | Ventworks | 1 BULKHEAD, 2 RATTER, 1 LIMPET | The bulkhead holds the control room; the limpet rides the top catwalk. |
| E6 | Wet Dock | 2 RATTER, 1 LIMPET | The limpet rides the crane's beam. |
| E7 | Kelp forest | 2 SKATE | Swim loops through the kelp, west edge. |
| E8 | Pipe Road | 2 SKATE | Run the pipeline between the curtains. |
| E9 | The wreck | 2 SKATE | Circle the hull. |

### The boss: UNDERTOW

**What it is (an original design):** KEEL's heavy salvage walker. A squat, round hull like a diving bell (sun yellow
and navy, teal-lit portholes), on four jointed legs with broad pads; a harpoon winch on one shoulder, a valve-wheel
claw on the other arm, and two big yellow **ballast tanks** on its back (its weak points). About 3.2 m tall and 5 m
long. It works both dry and wet, and it is **built for water: you are not**.

- **Spawn:** 35 % of raids. Lair A, the **Pump Hall** under the Commons (60 % of its spawns), or lair B, the **flooded
  Dry Dock** (40 %). It starts to patrol at 3:00.
- **Patrol (about 7 minutes a loop):** Pump Hall, the Undercroft's west half, the S node, the S spoke, the Wet Dock, the
  Hangar Link, the Dry Dock, out through its sea door, along the Pipe Road, back in through the south-west sea gate when
  the Undercroft is flooded (or a wet porch when it is not), and home. It goes to gunfire it hears within 40 m.
- **Guards:** 2 RATTER always with it; 2 SKATE that join it whenever it is in water.
- **Abilities:**
  - **SEAL:** every 25 s it slams the nearest pressure door behind its target (the M11 doors, ignoring their cooldown)
    for 20 s. It cuts off retreats.
  - **FLOOD:** once a fight, under 60 % health, it opens the flood valves of the section it is in (the Undercroft, the
    Wet Dock's lower quay or the Dry Dock). The water rises over 15 s and stays 60 s. In water it moves 1.5 × faster;
    you move 0.6 ×.
  - **HARPOON:** a 30 m line-of-sight shot every 12 s, after a 0.5 s glint. A hit drags the frame 8 m toward it and does
    30 damage. Breaking line of sight during the glint, or shooting the cable, cancels it.
  - **STOMP:** close in, a 4 m shockwave (40 damage, a knock back).
- **Weaknesses:** in the dry it is slower (0.8 ×). A hit on a ballast tank takes double damage, and each tank vents and
  staggers it for 3 s once it breaks. **Beached:** if the Dry Dock is drained with it inside, it is stunned for 20 s.
- **Health:** about 2,400, its front plate T4; a placeholder for `ENEMIES.md`.
- **Drop:** its wreck holds an **UNDERTOW HOLD** (a secure bag of 2-3 pulls plus one Legendary core roll of 4-6 halo
  cores) and, for the campaign, the **TRIM KEY**.
- **Why it suits the map:** it uses the map's own systems against you (the doors and the water), and the map gives the
  answer (fight it dry, drain the dock on it).

## 10. Loot

Loot tiers L1-L4 as on Landfall Valley; the exact spots are set in build mode. The box types are `loot_boxes.ron`'s, plus
the four new containers below.

| Where | Tier | Boxes |
|---|---|---|
| Commons | L3 | 2 secure box (the Exchange), 3 medical box (clinic), 1 weapon case (security kiosk), 4 crate, 6 ground |
| Greenhouse | L2 | 6 **hydro cabinet**, 2 crate, 4 ground |
| Archive | L4 | 8 **seed drawer** (vault), 2 secure box (labs), 2 weapon case, 2 medical box |
| Bubbles | L2 (B6 L3) | 8 duffel, 3 crate, 6 ground, 2 medical box; 1 secure box in the penthouse |
| Ventworks | L3 | 4 crate, 3 ammo box, 2 weapon case, 4 ground; 1 secure box in the control room |
| Wet Dock | L3 | 6 **dive locker**, 4 crate, 2 ammo box, 1 weapon case; the Mule's hold (2 **cargo pods** with the `mule_hold` bag, rolled anew each docking) |
| Dry Dock | L2-L3 | the Pelican: 2 **cargo pod**, 1 weapon case; 2 crate, 2 ammo box |
| Undercroft | L2 | 4 crate, 2 ammo box; 1 secure box in the Pump Hall |
| Wreck Kittiwake | L2-L3 | 4 **cargo pod**, 2 weapon case, 2 ground |
| Seabed | L1-L2 | 10 **cargo pods** (drift pods in the kelp, the pens, the flats), 8 ground |

### The four new containers

| Container | Look | Size (m) | Grid | Holds |
|---|---|---|---|---|
| **SEED DRAWER** | A pull-out drawer in a wall bank of eight: white enamel, a frosted glass front with a teal status light, frost on the handle; a pulled-out drawer shows rows of seed cassettes. | bank 2.4 × 0.8 × 2.5; a drawer 0.55 × 0.7 × 0.5 | 4 × 3 | The vault's best: cores, heals and attachments, raised odds (`seed` tickets). Later, campaign seed cassettes. |
| **HYDRO CABINET** | A green nutrient cabinet on legs beside the grow beds: two glass doors, jugs of coloured nutrient, a pump on the side, a hose coil. | 1.2 × 0.6 × 1.6 | 4 × 4 | Mostly heals, some throwables and rounds (`hydro` tickets); low tier. |
| **DIVE LOCKER** | A tall open locker with a frame-sized dive harness hanging in it, fins on the shelf, a lamp, stencilled number; orange and navy. | 0.9 × 0.6 × 2.1 | 4 × 5 | Rigs and backpacks, attachments (`gear` tickets). |
| **CARGO POD** | A buoyant yellow capsule (a pill on a cradle skid) with a white band, lifting eyes, a hinged lid on clasps and a blinking beacon; seabed pods have a coral crust. | 2.0 × 1.0 × 1.0 | 6 × 4 | A duffel's mix with more good tickets; on the Mule, the richer `mule_hold` bag. |

**Data (a sketch for `loot_boxes.ron`; existing item types only):**

```ron
// tickets
"seed": (types: {Core: 3, Meds: 2, Attachment: 1}, raise: (legendary: 0.04, epic: 0.18, rare: 0.20, uncommon: 0.15)),
"hydro": (types: {Meds: 3, Throwable: 1, Ammo: 1}),
"gear": (types: {Gear: 3, Attachment: 1, Throwable: 1}, raise: (epic: 0.08, rare: 0.15, uncommon: 0.15)),
// boxes
"seed_drawer": (name: "SEED DRAWER", prop: "seed_drawer", grid: (4, 3), pulls: (1, 3), bag: [("seed", 3)]),
"hydro_cabinet": (name: "HYDRO CABINET", prop: "hydro_cabinet", grid: (4, 4), pulls: (2, 4), bag: [("hydro", 4), ("good", 1)]),
"dive_locker": (name: "DIVE LOCKER", prop: "dive_locker", grid: (4, 5), pulls: (2, 4), bag: [("gear", 3), ("plain", 1), ("good", 1)]),
"cargo_pod": (name: "CARGO POD", prop: "cargo_pod", grid: (6, 4), pulls: (2, 5), bag: [("plain", 4), ("good", 2)]),
"mule_hold": (name: "MULE HOLD", prop: "cargo_pod", grid: (6, 4), pulls: (3, 5), bag: [("plain", 2), ("good", 3), ("secure", 1)]),
```

The Mule's hold is rolled anew at each docking: its spot id includes the docking's number, and the roll is still made
on the host when the first player opens it.

## 11. How it plays in PvP extraction

- **0:00-3:00, the outside.** Twelve frames step out of pods onto the seabed, slow and quiet. The first choice is the
  nearest porch (15-35 s away) or the loot outside (drift pods, the wreck, the pens). Skates make the outside unsafe to
  linger in.
- **3:00-6:00, the clock starts.** The lift opens at 3:00, the vault at 4:00, the Mule docks at 6:00. Players who went
  for the Archive meet at its window; the first loaded players test the lift. The Commons fills.
- **6:00-18:00, the middle.** Fights move with the timetable: the dock at each docking, the island at each lift, the
  Undercroft at each flood (a dry flank becomes a wet back door from the sea). Squads use the glass to read each other
  and the seals to cut each other off. The outside is where you reposition unseen.
- **18:00-25:00, getting out.** Each side heads for its own extracts: the far bell, or the conditional one, or the
  shared clock. The last Mule (24:00) and the last lifts make a late rush in the centre.
- **Guns:** the map rewards mid range. SMGs and shotguns in the Bubbles, the Undercroft and the vault; rifles in the
  park, the spokes and the drained Dry Dock; DMRs on the Crown Walk and the reef. The fog caps everything outside at
  about 75 m, so bolt snipers are weaker here than on Landfall Valley.
- **What it asks of players:** read the city's clock, use the glass for information, and pick when to go outside.

## 12. PvE campaign hooks

Three mission ideas for `CAMPAIGN.md` to reconcile:

1. **Seed Run (an introduction).** Drop on the reef, find a way in, reach the Archive as the vault opens, take three
   SEED CASSETTES (a quest item) and ride the Glass Lift out. It teaches the wet porches, the clock and the lift. The
   seed stock is the reason the orbit crews come here; KEEL's logs in the Archive tell what it was told to protect.
2. **Dry Out (the boss).** UNDERTOW holds the Dry Dock (lair B, forced). Make noise to lure it in, reach the pump room,
   drain the dock while it is inside (beached: 20 s stunned), and finish it in the dry. Its TRIM KEY overrides KEEL's
   control of the docks.
3. **The Last Mule (a set piece).** With the trim key, call the Mule for one long docking (3 minutes) and hold the Wet
   Dock while the dock crane loads the seed stock aboard. Ratters come up the spokes and the Undercroft; skates come
   through the moon pool. Ride the Mule out: a cinematic ascent through the sunbeams, the city shrinking below.

## 13. Enemy proposals for `ENEMIES.md`

| Name (placeholder) | What it is | Where | Notes |
|---|---|---|---|
| RATTER | The shared quadruped ("dog") robot, KEEL's colours (white with teal). | everywhere; slowed in water like frames | Packs of 2-3. |
| **SKATE** (aquatic) | A flat, manta-shaped swimming drone, 2 m across, a dart gun under its nose. | water only: the sea, the flooded Undercroft, the Dry Dock | Pairs, strafing runs, low health, EMP does double. Never leaves the water: the dry is safe from it. |
| **LIMPET** | A crab-sized turret that crawls along rails on ceilings and dome frames. | interiors | Short bursts; retreats along its rail when hit; raises the zone alarm. Predictable because of its rail. |
| **BULKHEAD** | A slow, heavy security walker with a riot shield and a shotgun. | L3-L4 rooms | Holds doors and stairs; guard class. |
| **UNDERTOW** (boss) | Section 9. | Pump Hall / Dry Dock | |
| MOWER (harmless) | The park's robot mowers and the pens' feeder drones. | Commons, pens | Ambient. A fun option: they "tattle" (beep and flash) when a frame passes, giving it away. |

## 14. Art direction: ink and cel

The style of Harbour Yard (DIRECTION_LOG 48): flat bright colour per surface, a cel shader with banded light, black ink
outlines, calm saturated environments, players who stand out. Underwater, the rules are: **bright, never dark; light
from above; the water is a colour, not a darkness.**

### Palette

| Use | Colour | Hex |
|---|---|---|
| Shallow water, near the surface | bright aqua | `#8FE3E0` |
| Water at mid distance (fog band 1) | turquoise | `#47B5C9` |
| Water at the fog wall (band 2) | sea blue (never darker) | `#2C86AE` |
| Sand | warm cream | `#F2DDB0` |
| Coral and sea fans | coral pink, violet, sun yellow | `#FF8A7A`, `#9C7BEA`, `#FFD25A` |
| Kelp | olive green, lighter tips | `#6FA65A`, `#A9D47E` |
| Dome frames, tubes | white with a teal band | `#F4F7F6`, `#1C9CB0` |
| Commons signage | sun yellow | `#FFC93C` |
| Greenhouse | leaf green, warm lamp light | `#58B368`, `#FFE6A8` |
| Archive | ice blue, white | `#BFE3FF` |
| Bubbles | coral, peach | `#FF9F80`, `#FFD3B5` |
| Ventworks | safety orange, warm grey | `#F2782B`, `#B9AFA4` |
| Wet Dock, the Mule | yellow and navy | `#FFD24A`, `#22345C` |
| Lifeboat capsules, the buoy | orange | `#FF8A5B` |

The environment stays in the mid range of saturation; frames keep their full colours, their ink outline and a slight
rim light, and the fog takes them at 60 % of its rate.

### Landmarks (for finding your way outside)

- **The Glass Lift's column** rising from the Commons to the orange buoy: a lit line visible from everywhere outdoors,
  the city's compass.
- **The Commons dome**, glowing warm from the park lamps inside.
- **The Ventworks' bubble plumes and orange stacks** in the south-east.
- **The Archive's ice-blue window band** set into the reef in the north.
- **The Greenhouse's green glow** in the north-west, at the edge of the kelp.
- **The coral-coloured Bubbles** in the north-east, and the tilted hull of the **Kittiwake** past them.
- **The yellow Mule**, when it is in.

### Water and light

- **Fog in three flat bands** (clear, band 1, band 2), not a smooth gradient: it matches the cel look and reads as
  depth.
- **Sunbeams:** flat, hard-edged additive cards that sway slowly. **Caustics:** a two-tone animated pattern projected
  from above onto upward faces (a shader term, not lights).
- **Inside the domes:** warm lamp light as the key, the sea's blue as the fill; the glass shows the sea outside with a
  fresnel rim and a few white highlight streaks. The glass gets a thick ink-drawn frame lattice so it always reads as a
  wall.
- **Bubbles:** white circles with ink outlines. **Sea life:** schools of small fish in three or four bright colours on
  slow loops, two manta rays high up, turtles by the reef, pastel jellies near the surface. Kelp sways. All of it is
  friendly and none of it is in the way.
- **The surface from below:** a bright, rippled sheet at z 40 with the sun as a white disc and the planet as a pale
  shape through it.

### Props from `harbour/props.rs` to reuse (about 38 of 55)

| Group | Props | Where |
|---|---|---|
| Nature | `tree_round`, `tree_blossom`, `tree_palm`, `tree_young`, `bush_round`, `bush_flowering`, `hedge`, `grass`, `planter`, `rock` (recoloured) | the Commons park, the Greenhouse, the Bubbles' penthouse garden; rocks on the seabed |
| Street | `bench`, `litter_bin`, `vending`, `street_lamp` (park lamps), `ev_charger` (frame charging posts), `bus_shelter` (the lift's queue shelter), `gate_booth` (dock security), `boom_barrier` | the Commons, the Arcade, the Wet Dock |
| Port | `life_ring`, `hose_cabinet`, `lashing_cage`, `twistlock_bin`, `tyre_stack` (pool fenders), `water_barrier`, `jersey_barrier`, `cones`, `reefer`, `flatrack` (on the Mule's deck) | the Wet Dock, the Dry Dock |
| Vehicles | `pallet_jack`, `scissor_lift`, `light_tower` | the docks |
| Industrial | `pallets`, `crates`, `drums`, `ibc`, `cable_reel`, `gas_cage` (gas cylinders), `skip`, `wheelie_bins`, `substation`, `genset`, `site_cabin` (dock office), `compressor`, `pipes`, `hvac` | the docks, the Ventworks, the Undercroft, the Bubbles' back tubes |

### New props and kit (about 40)

| Group | Pieces |
|---|---|
| Architecture kit | dome cap segments with ribs (three sizes), dome plinth collar, wet porch (arch, ramp, pool rim), glass tube segment on stilts (straight, bend, end), junction node, round pressure door with its wheel and seal lever, Undercroft ring segments (pipes, tanks), stair hatch, Crown Walk and rib stairs, Arcade shop fronts |
| Set pieces | the Glass Lift (island, open cage, glass sleeve, car, the buoy station), the Mule, the Pelican, the dock crane, a carousel rack with trays, turbines, desal membrane racks, the control room desk, vent chimneys, bubble-curtain manifold, ascent capsule and its cradle, snorkel bell with its mast, sea gate valve, the wreck Kittiwake |
| Loot containers | seed drawer bank, hydro cabinet, dive locker, cargo pod |
| Interiors | grow beds and trays, lab bench, cold cabinet, café kiosk, bar, flats' furniture (or Landfall Valley's furniture sets, flattened), dive harness rack |
| Sea life and seabed | kelp strand, brain coral, branch coral, sea fan, table coral, anemone, tube sponge, giant clam, sea grass tuft, fish (four species, instanced), manta ray, turtle, jellyfish, net pen, mussel line with buoys, rock pillar, anchor block |

## 15. Performance

The fog is this map's best friend: nothing outside is ever seen past 75 m, so the world beyond about 90 m of the camera
need not be drawn at all, except for the landmarks as simple impostors (the lift column, the Commons dome's outline).

- **Glass:** one transparent mesh per dome and per tube run; the frame lattice is opaque and merged. No refraction, no
  reflection; a flat tint, a fresnel rim and highlight cards. Glass seen through glass at most twice in any view.
  **Budget: 40 transparent draws in a view.**
- **Interiors and occlusion:** the opaque buildings (the Archive, the Ventworks, both docks, the Undercroft, the Bubbles'
  rooms) are **cells**. A small table in data says which cells each cell can see (through doors, porches and glass);
  the rest are hidden. Glass is not an occluder, walls are.
- **Merging:** `map_perf.ron`'s merge (32 m cells), as on Landfall Valley and the fjord range.
- **Movers:** about 70 moving brushes (48 of them carousel trays). Each is a cheap function of the tick.
- **Budgets:**

| Item | Budget |
|---|---|
| Triangles in the worst view (the Commons' promenade looking across the park) | 450k (Old Haven's worst view is about 340k) |
| The whole map, LOD0 | 1.2 M |
| Lights | one sun (2 shadow cascades, 90 m); up to 16 unshadowed point or spot lights in a view; light probes per dome. Caustics and sunbeams are shader and cards, not lights. |
| Fish | up to 1,500, instanced, one draw per species, vertex-animated |
| Bubbles | up to 2,000 sprites |
| Water surfaces | the pools, the moon pool and the sea surface: flat planes with a scrolling two-tone pattern |

## 16. Build plan

| Step | What | Code and data | Size |
|---|---|---|---|
| 1 | **Greybox.** Brushes from this layout: domes as rings of brushes, tubes, nodes, the Undercroft, the docks. Walk it dry. | `vetf_sim::maps::deep_city`; `maps.ron` card; the `src/make_plan.py` numbers. | M |
| 2 | **Water.** Water volumes, the movement swap, the client fog and tint, bullet loss, throwables. Tune the feel in greybox before anything else. | `Level.water`, `movement.ron` `water`, a fog and tint pass, tests (jump 2.5 m, sprint 4.2, no fall damage in water). | M |
| 3 | **Tick movers.** The lift, the Mule, the carousels and the flood first; then the crane, the vault door, the purge, the curtains and the vents. | `deep_city::movers`, `maps::scripted_at`, `deep_city.ron`; tests per section 7. | M |
| 4 | **New extract kinds.** Ride, capacity, single use. | the extraction rules, `rules.ron`. | S |
| 5 | **Switches.** The drain lever, the seals, the capsules: a small replicated switch state. | a `MapSwitches` resource on the host, one message, a serialization test. | S |
| 6 | **Ink-and-cel kit.** As Harbour Yard: each brush tagged with a role, the kit draws inside its box, a test checks it. | `val_etf::deep_city::kit`, reuse of `harbour::props`, the new pieces. | L |
| 7 | **Loot.** The spots, the four containers, the bags. | `loot_boxes.ron`, a `deep_city_loot.ron` of spots. | S |
| 8 | **Water look.** Fog bands, caustics, sunbeams, bubbles, sea life. | shader and particles; `lighting.ron` profile. | M |
| 9 | **Performance.** Draw distance under the fog, cells, the merge. | `map_perf.ron`, a cell table in data. | M |
| 10 | **PvE.** Once `ENEMIES.md` settles: robots, the alarm calls, UNDERTOW. | the enemy code. | L |

**Risks:**

- **Water may feel sluggish.** Keep every outside stretch under about 60 s between dry entries (the table in section 6
  holds to this except the deliberate far-bell walks), and tune the speed and gravity first, in greybox.
- **"I can see him and can't shoot him"** may frustrate. Thick frames and a clear dull-thud impact on glass make the
  rule obvious in one shot; glass only separates spaces where seeing across is interesting.
- **Glass cost.** Many big transparent surfaces; the one-mesh-per-dome rule and the fog distance are the answer, and the
  budget must be measured early (step 1 with stand-in glass).
- **Lift camping.** Four bridges, two ziplines and the 8 s open cage keep it a fair fight; watch it in playtests.
- **Readability in the fog.** Frames are fogged less than the world; check it against every frame's colours.
- **Bots in water.** The bot code walks; it must learn the water speed, porches and vent lifts.
- **The boss's FLOOD** is host state on top of the tick-driven flood; it is sent like the drain lever (a start tick).
- **Player count.** 12 needs the net cap raised (today 10).

## 17. Questions for the user

1. **The name:** TIDEGLASS, LANTERN REEF or KELPHOLM? (Answered: LANTERN REEF, DL 52.)
2. **Bulletproof glass:** domes and tubes stop bullets (see but don't shoot). Yes, or should some panels crack (and
   what happens then)?
3. **Underwater movement:** walking with floaty jumps and no jetpack, as proposed? Or should frames get a small water
   thruster later (a frame skill)?
4. **The surface:** the buoy station is scenery (you never step off the lift). Or should the surface platform be a
   playable deck (more fights, but it can be camped)?
5. **Players and raid length:** 12 players and 25 minutes?
6. **The boss's chance:** 35 % a raid, and does UNDERTOW belong in PvP raids at all, or only in the campaign?
7. **The seals:** may any player close a pressure door for 40 s, or is that too strong?
8. **Mowers that tattle:** a fun touch or an annoyance?

## 18. What to watch in playtests

- Does the outside feel like a choice or a chore? How often do players go out after the first minute?
- Are the lift and the Mule fair, or do campers win them?
- Does the flood cycle change routes, or is the Undercroft ignored?
- Is the glass rule clear in the first minute?
- Can players read each other at 40-60 m in the water?
