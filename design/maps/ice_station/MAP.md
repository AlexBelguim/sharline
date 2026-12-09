# Rimewell: the ice research station (map design)

**Status: a proposal.** Nothing here is decided. The user's calls are listed at the end ("Decisions for the user").
The name is the favoured one of three (section 2). Folder id: `design/maps/ice_station/`.

**The layout is being redesigned (DIRECTION_LOG 66):** see [`STORY_LAYOUT.md`](STORY_LAYOUT.md) and `story_plan.png`. It keeps
every building and system below and changes the roads, the perimeter, the cover, the big shapes, the views and the
cliff's descents. Where the two differ on layout, STORY_LAYOUT.md wins once the user approves it.

![plan](plan.png)

![section](section.png)

| File | What it is |
|---|---|
| `MAP.md` | This document. |
| `plan.svg`, `plan.png` | The top-down layout plan (2000 px wide): zones, POIs, routes, movers, extracts, spawns, the boss, scale and legend. |
| `section.svg`, `section.png` | A south-to-north section through the drill: the vertical layers, the caves, the shaft and the Brine Hall. |
| `src/make_plan.py` | The layout data (every point, route and zone in the plan) and the drawing code. It also prints the distance and travel-time tables used below. |
| `CONCEPT_PROMPTS.md` | Five concept-art prompts for the local Krea2 model (not rendered yet). |

Regenerate the images after editing `src/make_plan.py`:

```bash
cd "F:/git/val etf/design/maps/ice_station/src" && python make_plan.py
"C:/Program Files/Google/Chrome/Application/chrome.exe" --headless=new --hide-scrollbars --screenshot=plan.png --window-size=2000,1410 file:///F:/git/val%20etf/design/maps/ice_station/plan.svg
"C:/Program Files/Google/Chrome/Application/chrome.exe" --headless=new --hide-scrollbars --screenshot=section.png --window-size=2000,960 file:///F:/git/val%20etf/design/maps/ice_station/section.svg
```

---

## 1. The pitch

A polar research and drilling station on the ice moon's shelf, in the bright half of the year: a low sun that never
sets, long violet shadows, deep blue sky and the colony's planet hanging huge over the horizon. Red-orange modules stand
on stilts, a yellow derrick rises over a drill shaft that goes through the ice into the dark ocean below, a cream radar
dome sits on a rock knoll, and a red icebreaker lies frozen into the sea ice below the shelf's cliff.

Every seven to nine minutes a **whiteout** rolls over the whole map. For about a minute and a half nobody sees further
than 35 m. Long sightlines vanish, the snipers on the knoll and the ship go blind, and the fight moves to the hand lines,
the buildings and the caves. Then the storm clears and the long lines come back. The weather is the map's moving
objective: it is on a timer, the same for everyone, and it changes how every fight plays.

What this map adds to the brief:

- **The storm has roads.** Polar stations string rope **hand lines** between buildings so the crew can find their way
  in a whiteout. Here they carry **storm lamps** that glow through the fog. In a storm they are the only paths anyone can
  follow, so they become the storm's roads, and the places to ambush.
- **One thing still sees in the storm: the radar.** Once the station has power, the radar console in the dome pings
  everything outdoors within 300 m. It matters most in a whiteout, and using it lights the dome up for everyone.
- **The drill is the hot zone, literally.** Players start a **core pull**: 90 s of siren, steam and a hoist that is seen
  from anywhere on the map. It brings up the **core barrel** (top loot), wakes the boss in the shaft, and opens the drill
  floor's beam for 150 s.
- **The snowcat train** runs a flagged loop round the station, pulling three sledges. Players can ride it, loot it on the
  move, or use it as moving cover. In a whiteout its headlights are the only thing moving that you can see.
- **Halo cores come from the deep ice** (a lore proposal): the crystal at the heart of every halo core grows only under
  the pressure of deep ice. That is why the colony drilled here, why the orbiters put beam stations here, and why this map
  is the one where halo cores drop most.
- **The well goes all the way down.** The shaft ends in the Brine Hall, a chamber over open ocean. It is the boss arena,
  and a campaign hook to the underwater city (section 12).

## 2. The name

| Name | Why |
|---|---|
| **RIMEWELL** (favoured) | Rime (the frost) and the well (the drill shaft through the ice to the ocean). Short, readable on a map card, says what is there. "Rimewell Station" in lore. |
| PARHELION SHELF | A parhelion is a sundog, the bright spot beside a low sun in polar skies. It sells the sunny polar day, but is harder to say. |
| HOARLINE | Hoarfrost plus a line (the hand lines, the traverse line). Echoes SHARD/LINE. Less clear about what the place is. |

The map card: `id: "ice_station"`, `name: "Rimewell"`, `body: "ice_moon"`. It is the same moon as the fjord range: the
range is its polar night, Rimewell its polar day.

## 3. Lore hook

- **What it was.** The colony built Rimewell Station on the ice moon's polar shelf to core down through the ice shelf to
  the ocean below. The deep cores held something new: **rime glass**, a crystal that only forms under the pressure of
  deep ice. Rime glass is what a halo core is made from (proposal; LORE.md would gain one line).
- **Why there is a beam station.** Rime glass was worth more than anything else the colony made, and it was too fragile
  for drop pods going up. So the orbiters set beam receivers at the station: on the derrick's crown, on the ridge, on the
  dome and on the supply ship's mast. The extracts are those receivers (DIRECTION_LOG 43).
- **What happened.** At the end of the last season the drill broke through into the ocean. Brine blew up the shaft, froze
  into the Brine Hall's pillars, and flooded the lower galleries. The crew left for the supply plane, which slewed off the
  skiway on take-off and never flew. The icebreaker came for them and was frozen in at the shelf's foot. Nobody knows
  where the crew went (campaign mission 3).
- **What is still running.** The station's machines kept their last orders: keep the well open, keep the station safe.
  The drill still cycles when someone asks it to, the snowcat still runs its loop, the radar still turns, and the drill's
  maintenance walker (the boss) still tends the shaft.

## 4. Size and frame

- **Frame:** the project's design frame. x east, y north, z up, metres; origin at the south-west corner. Bevy is
  `(x, z, -y)`, as on every map.
- **Bounds:** x 0 to 960, y 0 to 800: **0.77 km²**, 54 % of Landfall Valley (1300 × 1100 m, 1.43 km²) and about 33 times
  Harbour Front's playable ground (23,000 m²).
- **Play area:** all of it: the shelf (about 0.50 km²), the sea ice (0.19 km²) and the ridge's front slope (0.07 km²), and
  under them about **10,700 m² of caves and halls** (the cave branches 5,600 m², the Brine Hall 3,500 m², the utilidor
  900 m², the Corkscrew 700 m²).
- **Crossing times** at a sprint of 7.0 m/s (`movement.ron`): east-west 137 s, north-south 114 s, corner to corner
  1250 m in **179 s** (Landfall: 4 min). Walked paths are about 1.2 × the straight line.
- **Raid:** 25 minutes (Landfall: 30). Two POIs, a weather cycle or two and an extract fit.
- **Players:** **10** today (the netcode cap: `net.ron` `max_remote_clients: 9`), **12** as the target. At 10 the map
  holds 13 players per km²; at 12, 15.6. Landfall at 16 holds 11.2. Rimewell is denser on purpose, because the whiteouts
  hide players from each other for a fifth of the raid.
- **Ceiling clip:** z 60. The derrick's crown is at 48.

### Heights

| What | z (m) |
|---|---|
| The Brine Hall's floor (boss arena), the well's water | -18, -24 |
| The Corkscrew ramp | -18 to 2 |
| Sea ice; the ice caves' floor and roof | 0; 2, 8-9 |
| The utilidor (tunnel) | 5-8 |
| The ship's deck, bridge deck, mast | 9, 19, 30 |
| The shelf's snow (the station's ground) | 11-14 (12 at the drill) |
| The drill house floor (the drill floor, X3), its roof | 16, 24 |
| The Stilts' floors, roofs | 15.5, 19 |
| The Cat Barn's roof | 22 |
| The saddle (X1) | 22 |
| The radar knoll's top (X4, the dome's floor); the dome's top | 32; 48 |
| The derrick: monkey board, crown | 34, 48 |
| The nunatak ridge | 25-44 |
| Ceiling clip | 60 |

### The edges

| Edge | What the player sees (with `player_clip` behind it to z 60) |
|---|---|
| South | The nunatak ridge: violet-brown rock with snow chutes, rising to 44 m. Its back side falls away out of bounds. |
| West | The crevasse field breaks up into an icefall, a jumble of seracs and blue chasms nobody can cross. |
| North | The sea ice ends at a lead of open water with drifting floes, 40 m past the bounds. |
| East | The shelf runs on as an open plain to the Boundary Rift: a 40 m wide crevasse along x 975, unjumpable. |

## 5. Zones and points of interest

The shelf sits 12 m above the sea ice, ending in the **ice cliff** along y ≈ 600. The station is in the middle of the
shelf, the ridge and the knoll are south, the skiway and the plane east, the crevasse field west, the frozen ship north
on the sea ice. Under the shelf the caves join the crevasses, the drill shaft and the sea cave.

| POI | Loot | Footprint (m) | Node | Kind of fight |
|---|---|---|---|---|
| The Drill (hot zone) | L4 core, L3 around | pad x 420-585, y 368-472 | (485, 425) | Close and mid, vertical, indoor and out |
| The Stilts | L3 | x 318-436, y 478-556 | (375, 515) | Room clearing, under-floor fights |
| Power Plant and fuel farm | L2 | x 168-268, y 285-375 | (225, 335) | Mid range, tanks as cover, the breaker |
| Cat Barn (snowcat depot) | L2 | x 575-645, y 300-350 | (610, 325) | Big shed, catwalks, train stop |
| Radar Knoll and the dome | L3 | knoll r 56-78 m round (585, 135) | (585, 135) | Long range out, close in the dome |
| Met Garden | L1 | x 312-348, y 202-230 | (330, 215) | Small stop, the way to X1 |
| Skiway and tower | L1 | x 760-800, y 130-640 | (735, 400) | The longest line on the map |
| The Plane | L3 | round (835, 515) | (835, 515) | Wreck fight, cramped fuselage |
| Hangar and fuel bladders | L2 | x 830-885, y 262-304 | (857, 283) | One big room, two doors |
| The Ship | L3 | x 245-372, y 688-712 | (308, 700) | Deck vs hold, the bridge perch |
| Crevasse field | L1-L2 | x 30-235, y 390-600 | (130, 490) | Jumps, snow bridges, drops to the caves |
| Ice caves and the Sea Cave | L2 | under x 200-600, y 400-605 | (565, 603) | Close, dark-blue, no storm |
| The Brine Hall (boss) | L4 | under x 445-517, y 403-455, z -18 | (480, 430) | Boss arena |

### The Drill (the hot zone): L4 core, L3 around

- **What it is.** A graded pad (x 420-585, y 368-472) with the **drill house** in the middle (x 450-520, y 395-452):
  a heated yellow hall on a 4 m raised base, with the drill floor at z 16, the draw-works, the doghouse (the driller's cab)
  and the **core store** (four core racks). The **derrick** stands over the shaft at the drill house's north end (base
  12 × 12 m, crown at z 48), a lattice tower with a caged stair to the **monkey board** (z 34). East of it are the two
  **brine pits** (steaming, rust-stained slush) and a pipe rack along y 388.
- **Purpose.** The map's centre and its event: the core pull (section 7.3), the boss's home, the X3 extract and the best
  loot on the surface.
- **Sightlines.** From the monkey board (z 34) you see the whole station and the sea ice, but you stand on an open
  platform on the tallest thing on the map. Inside, sightlines are 10-30 m. The knoll sees the pad's south side from
  260 m.
- **Cover.** The drill house walls stop bullets; the pipe rack and the brine pits' berms are waist cover; the derrick's
  legs are thin. During a core pull, the steam vents fill the pad with clouds that block sight like smoke.
- **Verticality.** Pad z 12, drill floor 16, drill house roof 24 (walkable, reached by an outside stair at the south-west
  corner), monkey board 34. The shaft drops 34 m from the drill floor to the Brine Hall: the **man-rider lift** (M2)
  rides it; falling down it kills.
- **Ways in and out.** Four doors on the drill house (one per side) and the big roller door on the east, onto the brine
  pits. Hand lines run to the Stilts, the Cat Barn and the Power Plant. Zipline Z2 leaves the monkey board for the Stilts'
  roofs. Under it: the shaft and the Corkscrew ramp down to the Brine Hall, and the cave branches north (Sea Cave) and
  west (crevasses), and the utilidor south-west (Power Plant).

### The Stilts (the habitat): L3

- **What it is.** Six red-orange modules (24 × 8 m each) on stilts, floors at z 15.5, in a ring joined by enclosed **tube
  bridges**: Dorm A, Dorm B, the Mess, the Lab, the Med bay and **Comms** (which holds one guaranteed relay fuse). The
  ground under them is the **Undercroft**: open snow between stilts, 3.5 m of headroom, with drifts and stores.
- **Purpose.** The house-clearing POI: rooms, corridors, doors, short angles, the station's life (bunks, a mess, lab
  benches). Close to the drill (24 s), so it is where drill fights spill.
- **Sightlines.** Short inside (corridors up to 24 m). From the roofs (z 19) you see the drill pad (50-80 m) and the cliff
  top.
- **Cover.** Module walls are light (wallbang-able, `penetration.ron` thin metal); the floors are steel deck (not
  shootable through). The stilts give thin cover underneath.
- **Verticality.** Undercroft z 12, floors 15.5, roofs 19. Each module has a stair at each end; the roofs are reached by
  a jet from a tube bridge's roof (17.5) or a ladder hatch in the Mess.
- **Ways in and out.** Twelve stair doors on the outside, plus a floor hatch in Dorm B down to the Undercroft, and a cave
  entrance in the Undercroft (an old ice-cellar stair down to the west cave branch at z 2). Z2 lands on the Lab's roof.
  A hand line runs to the cliff top and Z3.

### Power Plant and fuel farm: L2

- **What it is.** The generator hall (x 225-268, y 320-342, blue cladding), four big fuel tanks (12 m across, 9 m tall)
  inside a snow berm, the stacks, and the **station breaker** (section 7.4) in the switch room.
- **Purpose.** The switch for the station's power, so the fight over whether X4 is open and the radar works. A warm
  building (it drains chill).
- **Sightlines.** 60-120 m across the open snow to the Met Garden and the crevasse field; the tanks block the rest.
- **Cover.** The tanks (round, tall) and the berm (1.5 m). The hall's walls stop bullets.
- **Verticality.** A catwalk ring on the tanks at 9 m (stairs on two tanks), the hall's roof at 10.
- **Ways in and out.** The traverse road (a train stop), hand lines to the Met Garden and the drill, and the **utilidor**:
  a concrete service tunnel (z 5-8, 4 m wide) from the hall's basement to the drill's shaft room.

### Cat Barn (the snowcat depot): L2

- **What it is.** A tall green shed (70 × 50 m, roof 22 m) with bays for snowcats, a workshop, parts racks and catwalks at
  6 m. The train stops inside it for 25 s (section 7.2). Zipline Z1 from the knoll lands on its roof.
- **Purpose.** The middle stop between the drill, the knoll and the skiway; the train's home.
- **Sightlines.** Inside, 40-60 m along the bays; roller doors on the north and south ends let long lines through when
  open (they are open).
- **Cover.** Parked snowcats and sledges, workbenches, racks, the scissor lift and the pallet stacks.
- **Verticality.** Floor 12, catwalks 18, roof 22 (reached by Z1 or a roof hatch from the catwalks).
- **Ways in and out.** The two big doors (the train's path), two side doors, the roof hatch, hand lines to the drill and
  the skiway tower.

### Radar Knoll and the dome: L3

- **What it is.** A rock knoll rising to z 32, with a switchback road on its north side and the **radome** on top: a
  cream sphere 18 m across with a coral band. Inside: the radar dish on a turntable (M4) and the **radar console**
  (section 7.5). X4 is the dome's beam ring.
- **Purpose.** The map's sniper perch (260 m to the drill pad, 120 m to the Cat Barn) and its intel tool. Strong in clear
  weather, blind in a whiteout except for the console.
- **Sightlines.** Over the whole south half of the station. It cannot see the sea ice (the shelf's edge hides it) or into
  the Cat Barn.
- **Cover.** Rock ledges round the top, the dome itself (its skin stops bullets), the generator hut by the door. Inside, the
  turning dish is moving cover.
- **Verticality.** Knoll top 32, the dome's catwalk at 38 (inside), the dome's top 48 (not walkable).
- **Ways in and out.** The switchback road (slow, open), two rock chutes on the west and east (jet from ledge to ledge:
  4-5 m steps), and Z1 down to the Cat Barn. Coming up the knoll is hard; leaving is quick.

### Met Garden: L1

- A fenced plot of weather instruments, the 30 m met mast, a small hut and the **balloon shed** (a tall shed with a door
  wide open to the sky). A stop on the way to X1 and the ridge.
- The met mast's siren sounds the whiteout warning (section 7.1).
- Loot: survival caches, a medical box in the hut.

### Skiway, the tower and the Plane: L1 tower, L3 plane

- **The skiway** (x 760-800, y 130-640) is a groomed strip 480 m long and 40 m wide with red marker flags: **the longest
  sightline on the map**. Two drifts across it (at y 260 and y 470, 1.2 m high) give crouch cover, and the whiteouts cut
  it. The train's loop turns at x 690 and never crosses it. Crossing it in clear weather is a risk.
- **The skiway tower** (735, 400): a small control cab on 6 m legs. A perch over the skiway's middle.
- **The Plane** (835, 515): a four-engine ski cargo plane slewed off the skiway, its left wing tip buried, its tail high
  with an orange fin. Inside: a cramped cargo hold full of cargo sledges and crates, the cockpit (flight recorder:
  mission 3). Its tail ramp and a crew door are the ways in; its wing is a ramp up onto the fuselage's top (z 5).
  A heavy walker sometimes stands guard (section 10).
- **The Hangar** (x 830-885, y 262-304): a Quonset arch with one big door (opens on power, section 7.4) and a side door,
  two fuel bladders outside (low black pillows: crouch cover).

### The Ship: L3

- **What it is.** A red icebreaker frozen into the sea ice (hull x 245-372, y 688-712), bow east, listing 5° to the north.
  Deck at z 9, the accommodation and bridge at the stern (bridge deck z 19), a foremast with the **X2** beam array.
- **Purpose.** The sea side's stronghold: loot in the hold and the cabins, a perch (the bridge) that looks along the
  cliff, and X2.
- **Sightlines.** From the bridge: the whole sea ice west half and the cliff top (100 m). The cliff top sees the deck.
- **Cover.** Hatch covers, deck cranes, lashing cages, life rafts; inside, corridors.
- **Verticality.** Sea ice 0, hold floor 1 (through the breach), deck 9, bridge 19.
- **Ways in and out.** The gangway on the south side (a stair, exposed), the **hull breach** at the waterline (the ice
  crushed it; into the hold), the **bow ridge** (pressure-ridge blocks piled to the deck: 3 m and 6 m steps, then a 3 m
  jet), and Z3 from the cliff top onto the foredeck.

### The Crevasse field: L1-L2

- Five crevasses (3, 4, 6 and 9 m wide) running north-south, with **snow bridges** (white on the plan) and **rescue ladders**
  laid across (orange). Survival caches sit on ledges inside them.
- A fall into a crevasse drops to a ledge at z 7 (5 m: no damage) or to the cave floor at z 2 (10 m: 36 HP to the legs).
  Each crevasse joins the west cave branch, so they are also the caves' skylights and entrances.
- Purpose: a slow, risky flank from the Power Plant and the Stilts to the sea ice, and a movement playground. Low loot,
  high skill.

### The Ice caves and the Sea Cave: L2

- Caves at sea-ice level (floor z 2, roof 8-9) under the shelf. **West branch**: from the crevasses east under the Stilts
  to the shaft room. **North branch**: from the shaft room to the **Sea Cave**, whose mouth opens at the cliff's foot onto
  the sea ice (X5). A short **Undercroft stair** joins the Stilts.
- Blue ice walls, frozen brine pillars, rime-glass crystals (glowing), and fourteen breakable **ice curtains** (section 7.8).
- No storm reaches the caves: they are the whiteout-proof route across the map, and the darkest, closest fights.
- Purpose: the hidden way between the sea side and the drill, the X5 route, and the way to the boss.

### The Brine Hall: L4 (the boss arena)

- A chamber at the shaft's foot (z -18, about 70 × 50 m, roof at -6 to -8), made when brine blew up the well. Frozen brine
  geysers stand as pillars (cover). In the middle, **the well**: open ocean water. A fall into it kills.
- The **sample vault** (a secure container, opened with Kelvin's key) and two core racks.
- Ways in: the man-rider lift (M2) and the **Corkscrew**, a 3 m wide ramp spiralling down 20 m from the shaft room.

## 6. Movement routes and distances

All numbers are from `movement.ron` (and `armor.ron` `weight_effects` for the halo weight). Travel times are the
straight line × 1.2 at a sprint of 7.0 m/s (`src/make_plan.py` prints them).

### Travel times between POIs (seconds)

| From \ to | Drill | Stilts | Power | Cat Barn | Knoll | Plane | Ship | Crevasses |
|---|---|---|---|---|---|---|---|---|
| The Drill | - | 24 | 47 | 27 | 53 | 62 | 56 | 62 |
| The Stilts | 24 | - | 40 | 52 | 74 | 79 | 34 | 42 |
| Power Plant | 47 | 40 | - | 66 | 71 | 109 | 64 | 31 |
| Cat Barn | 27 | 52 | 66 | - | 33 | 50 | 83 | 87 |
| Radar Knoll | 53 | 74 | 71 | 33 | - | 78 | 108 | 99 |
| The Plane | 62 | 79 | 109 | 50 | 78 | - | 96 | 121 |
| The Ship | 56 | 34 | 64 | 83 | 108 | 96 | - | 47 |
| Crevasse field | 62 | 42 | 31 | 87 | 99 | 121 | 47 | - |

The Ship's times to the shelf add the climb: about 6 s by a drift ramp, 9 s by Z3 in the other direction.

### Movement checks

| Thing | Number | Check against `movement.ron` |
|---|---|---|
| Plain jump gap (sprint) | 4.5 m on the level | jump_v0 6.16, gravity 19: 0.65 s in the air at 7 m/s. **Design jump gaps at 3 m.** |
| Jump + jet gap (sprint) | about 15 m Light, about 10 m Heavy, on the level | fuel 1.6 s, climb cap 6, fade 4-5 m (Light); Heavy: fade 3-4 m, fuel × 0.75, move × 0.88. **Design jet gaps at 9 m at most**, so every weight makes them from a sprint (and none from a walk). A jog reaches about 10 m with a Light halo. |
| Highest jet rise | 5.65 m Light, 4.65 m Heavy | `max_rise_m`. **Every jet-up step on the map is 4 m or less** (the knoll's chutes, the bow ridge's 3 m, the ice steps at the cliff). |
| Crevasse widths | 3 m (jump), 4 and 6 m (jump + jet), 9 m (jet) | As above. A fall: 5 m to a ledge (free, `free_drop_m` 7) or 10 m to the cave floor (36 HP to the legs at 12 HP a metre). |
| The ice cliff | 12 m | Too high to jet up (5.65). Up: the West and East Drifts (12 m over 40 m, 17°, under `max_slope_deg` 46), the **Ice Steps** (fallen blocks at 4 and 8 m, then a 4 m jet) at x 230 and x 840, the Sea Cave, and the Serac ramp after it falls. A fall off it costs the legs 60 HP. |
| Slide on snow | 11.6 m from a sprint | `slide` block. |
| Slide on blue ice | about 33 m from a sprint | Proposal: blue ice multiplies slide friction by 0.35 (3.75 to 1.31): (10 - 3.6) / 1.31 = 4.9 s. Downhill on the drifts, a slide reaches `max_speed` 13. |
| Ziplines (11 m/s on the flat, 8-13) | Z1 knoll to Cat Barn roof: 123 m, 12 m drop (5.6°), about 11 s. Z2 monkey board to the Stilts' Lab roof: 100 m, 15 m drop (8.6°), about 8 s. Z3 cliff top (mast at z 20) to the ship's foredeck: 99 m, 10 m drop (5.8°), about 9 s. | All three can be ridden uphill too, at `speed_min` 8 m/s. |
| The train | 5 m/s, 3 m/s on bends | Slower than a sprint (7), a little faster than a jog (4.8): you catch it by sprinting. |
| Mantle | 0.6-2.2 m | The sledges' decks (1.1 m), the drill house base (4 m: stairs, not a mantle), crate stacks. |

### Main routes

1. **The traverse road** (the flagged loop, 1406 m): the open, quick way round the station. The train runs on it.
2. **The hand lines** (lamp-lit ropes, 6 lines): Drill-Stilts, Drill-Cat Barn, Drill-Power Plant, Cat Barn-tower,
   Met Garden-Power Plant, Stilts-cliff top. The whiteout routes.
3. **The cave route**: Crevasse field → west branch → shaft room → north branch → Sea Cave (465 m, about 66 s). Never in
   the storm, never seen from above.
4. **The utilidor**: Power Plant → shaft room, 226 m, about 32 s, one 4 m wide corridor.
5. **The cliff descents**: West Drift, East Drift, the Ice Steps, Z3, the Sea Cave, the Serac ramp (after minute 11-14).
6. **The ziplines**: Z1 (knoll → Cat Barn), Z2 (derrick → Stilts), Z3 (cliff → ship).

## 7. Moving and interactable objectives

Two kinds, as on Harbour Yard:

- **Scripted movers** (M1 to M4, the whiteout, the serac): where they are is a **pure function of the match tick** (and the
  raid seed, which every client already has for loot). Nothing is sent. They plug into `maps::scripted_at` and
  `CollisionWorld::set_scripted`, and players ride them through `CollisionWorld::carry`, like the yard crane.
- **Switches** (the core pull, the breaker, the radar console, thin ice, ice curtains): a player acts, and the host records
  `(switch id, tick, state)` and sends it once, reliably, as a small new `MapSwitch` message; a player who joins late gets
  the list in the welcome. From then on everything the switch drives (the hoist's height, a lamp, a timer) is again a pure
  function of `tick - switch tick`. So a switch costs a few bytes once, and all clients agree.

All numbers go in a new `game/assets/data/ice_station.ron` (sketch in 7.10).

### 7.1 The whiteout (map-wide, scheduled)

**The cycle.**

| Phase | Length | What happens |
|---|---|---|
| CLEAR | 300-420 s (the first one 360-480 s) | Bright polar day, visibility to the fog's far end (650 m). |
| WARNING | the last 60 s of CLEAR | The met mast's siren sounds (heard everywhere), the HUD shows **WHITEOUT IN 60**, a wall of white rises on the horizon from the wind's side. |
| BUILD-UP | 40 s | Wind and snow streamers rise; visibility falls from 650 m to 35 m; the sky goes from blue to luminous white. |
| WHITEOUT | 75-105 s | Visibility 35 m (fog from 8 m, fully opaque at 35 m). Wind howl; footsteps quieter. |
| CLEARING | 30 s | Visibility comes back to 650 m; the sun burns through; sundogs appear. |

In a 25-minute raid this gives **two or three whiteouts** (for example at 7:10, 14:40 and 22:00), so about 20 % of the raid
is in the storm. The first storm never starts before 6:00, so the opening loot and first fights happen in clear weather.
The cycle is generated from the raid seed: every raid's storm times differ, but every player in a raid sees the same ones.

**How it works, technically and fairly.**

- **One function decides it.** `vetf_sim::weather::at(seed, tick, hz, &data) -> Weather { phase, visibility_m, wind_dir,
  phase_t }`. The host and every client call it. Nothing about the weather is sent.
- **The fog carries the gameplay, and it is the same at every quality setting.** The renderer lerps the map's
  `lighting.ron` fog (start and end) toward the whiteout's (8 m and 35 m) and the fog colour toward a bright, warm white
  (not grey). The fog is not a setting. Snow particles and the screen-space streak layer are cosmetic: their density is a
  quality setting, but they never hide more than the fog does (at most 15 % opacity), so a low setting never sees
  further than a high one.
- **The ink outlines fade with the fog.** The ink pass takes the same fog factor, so a player's black outline does not
  show through the storm.
- **Scopes see no further.** The fog is by distance, so zooming does not help.
- **What still shows through the storm, for everyone alike:** the hand lines' storm lamps, the train's headlights and
  beacon, the derrick's crown beacon and the extracts' beacons glow to 90 m (glow sprites that ignore the fog). **Muzzle
  flashes** glow through to 80 m. Shooting in the storm gives you away; standing still does not.
- **Sound:** footstep noise radii are multiplied by 0.6 in a whiteout (`movement.ron` `noise_radius_m`, scaled), and the
  wind ambience rises. Gunfire is unchanged.
- **Bots and robots** cap their sight at the visibility (the same as smoke hides heads from bots today, `bot.rs`).
  Drones cannot fly in a whiteout: they land and switch off until it clears (and can be shot on the ground).
- **Against fog cheats:** during BUILD-UP and WHITEOUT the host stops sending an enemy's position to a client when the
  enemy is further than **visibility + 20 m** from them, unless the enemy fired in the last 2 s within 80 m (the flash
  shows) or is a teammate. A client that removes its fog then has nothing to see. This is new netcode (interest
  management) and is the biggest single piece of work for the whiteout (section 16).
- **The HUD and the map stay honest:** teammates' markers, the minimap and the extract markers still work. The minimap
  frosts over at its edge, nothing more.
- **Extracts under open sky are slower** in a whiteout: the beam fights the storm, so the countdown is 16 s instead of
  8 s at X1-X4. X5 (in the Sea Cave) is sheltered.

**What it changes for play.** Snipers on the knoll, the bridge and the monkey board go blind. Fights collapse onto the
hand lines, the buildings and the caves. Players caught in the open move by lamps or by the train. The radar console
becomes the only long-range eye. Wounded players use the storm to get away, healthy ones to push the snipers who just
went blind. When it clears, everyone who moved is suddenly in the open.

### 7.2 M1: the snowcat train (scripted mover, rideable)

- A tracked snowcat (7 m, a plough blade, an amber beacon, headlights) pulls three sledges: a **fuel sledge** (a tank), a
  **cargo sledge** (a map container, section 11) and a **living van** (a hut on skis, 6 × 2.6 m, with doors at both ends:
  a moving room). About 36 m long.
- **Route:** the flagged traverse road, a loop of 1406 m: Cat Barn → the knoll's foot → past the Met Garden → the Power
  Plant → up the west side → along the cliff top → down the east side → Cat Barn. Stops: **Cat Barn 25 s, Power Plant
  15 s**. At 5 m/s (3 m/s on the bends) the loop takes about **5.5 minutes**. One train.
- **Collision:** the snowcat, the sledges and the van are moving brushes, as the yard crane's box. A player in the way is
  pushed aside, never hurt (Harbour Front's rule). The snowcat's horn sounds and its beacon flashes 2 s before it moves
  off a stop.
- **Riding:** players standing on a sledge or in the van are carried (`CollisionWorld::carry`). Riding is a slow, safe
  ride in a storm, and a moving box in a gunfight.
- **What it changes:** moving cover across the open snow; a predictable thing to ambush; a cargo sledge whose loot comes to
  you; and in a whiteout, headlights moving through the white.
- **Data:** the route's points, speeds, stops and the train's makeup in `ice_station.ron` `train`. A test checks that the
  train never overlaps a building or a stilt, that the road has 1.5 m of clear verge on at least one side everywhere,
  and that the loop closes.

### 7.3 The drill: the core pull (switch), with M2, the steam vents and the boss

- **Trigger:** the **drill console** on the drill floor. Hold interact for 3 s. Available from minute 5. At most **two
  pulls a raid**, at least 6 minutes apart (the console shows READY or the time left).
- **The hoist (90 s):** a siren, an amber strobe on the derrick's crown (seen from anywhere, through the storm), the
  draw-works' roar (footstep noise in the drill house × 0.5), and the core barrel rising up the derrick.
- **The steam vents:** every 20 s during the hoist, the brine pits and two floor vents blow steam for 8 s: smoke volumes
  (the smoke grenade's own sight blocking) over the pad's east half and the drill floor's edge.
- **The boss:** if Kelvin is alive, he rides the lift up when the pull starts and arrives on the drill floor about 40 s in
  (section 10).
- **The reward:** at 90 s the barrel swings onto its cradle and becomes a **CORE BARREL** container (rolled when first
  opened, section 11). **X3 opens** for 150 s from that moment.
- **M2, the man-rider lift:** a 3 × 3 m cage in the shaft, from the drill floor (z 16) to the Brine Hall (z -18): 34 m at
  2 m/s (17 s), waiting 10 s at each end: a **54 s cycle**, pure tick. Players ride it (carry). The shaft's gate on the
  drill floor is open only while the cage is there, so nobody walks into the shaft.
- **What it changes:** the core pull is a timed hot zone that a player chooses to start. It gives everyone on the map a
  reason and a moment to come to the drill, and it is a gamble for the player who starts it: 90 s of noise, the boss, and
  then the best box on the map with an extract right beside it.

### 7.4 The station breaker (switch, toggle)

- **Where:** the switch room of the Power Plant. Hold 2 s to switch STATION POWER between LOW and FULL. Cooldown 45 s.
  The raid starts on LOW.
- **On FULL (after a 10 s spin-up: the generators roar, the stacks smoke):** the station's lights come on, the modules'
  heaters drain chill (7.9), the radar console works (7.5), the hangar's big door can be opened, **X4 warms up for 60 s
  and then opens**, and **the station's turrets wake up** (section 10): they shoot every frame and robot that is not
  station property, so turning the power on makes the station more dangerous for everyone, you too.
- **Back to LOW:** X4 closes at once (anyone counting down there is cut off), the turrets and the radar stop.
- **Everyone knows:** a horn at the Power Plant (heard 150 m away) and the station's lights going on or off.
- **What it changes:** a tug of war over power between a team that wants X4 and the radar, and a team that wants them off.
  The Power Plant (west) and the dome (south-east) are 412 m apart: about 70 s at a sprint.

### 7.5 The radar console and M4, the dish (switch, interactable)

- **The console** in the dome works only on FULL power. Hold 2 s: a **sweep** shows every player, AI frame and robot that
  is outdoors within 300 m of the dome (not in a building or the caves) as blips on the user's and their squad's minimap
  for 6 s. Shared cooldown 90 s.
- **The cost:** the dome's red beacon flashes and a deep tone sounds map-wide on every sweep. Everyone knows someone is in
  the dome.
- **In a whiteout** it is the only way to see beyond 35 m.
- **M4, the dish:** the radar dish turns on its turntable inside the dome, one turn in 20 s, pure tick. Its frame is a
  moving brush that pushes players: moving cover in the one room.

### 7.6 Thin ice over the leads (switch, breakable and refreezing)

- **Lead A** (x 420-760 on the sea ice, near y 700) and **Lead B** (x 40-230, near y 645): refrozen cracks 5 m wide, in
  5 × 5 m panels of thin, glassy dark-teal ice.
- **An explosion** (grenade, launcher, the boss's stomp) within 3 m of a panel breaks it. The panel becomes **slush**:
  water 1.2 m deep. In it a frame wades at crouch speed (2.4 m/s), cannot jump or jet, and climbs out at the edge with a
  low mantle (1.2 m). Never lethal. Slush fills chill in 5 s (7.9).
- **Refreezing:** after 120 s the panel refreezes to new ice (paler, cracked look) that breaks to any explosion within 5 m.
  After another 120 s it is thin ice again. Pure function of the break's tick.
- **What it changes:** a grenade can cut a crossing on the sea ice, trap a squad in slush, or open a moat in front of the
  ship. Host event `IceBreak { panel, tick }`.

### 7.7 The serac (scripted, once a raid)

- A leaning tower of blue ice on the cliff's edge at (490, 600). Before it falls, its top is a perch over the sea ice
  (reached by a jet from the cliff top).
- **At a time drawn from the raid seed in minutes 11 to 14** it collapses. Twenty seconds before, it cracks and groans and
  sheds snow (every player near it hears it).
- It falls onto the sea ice below and becomes the **Serac ramp**: a slope of ice blocks from the shelf down to the sea
  ice, a new way up and down between the Sea Cave and the drill. Anyone where it lands is pushed out (never killed).
- Pure tick and seed: nothing is sent.

### 7.8 Ice curtains (switch, break once)

- Fourteen curtains of icicles in the caves (2-3 m wide), each hiding a shortcut or a sightline. One closes the Brine
  Hall's back gallery.
- They break after 60 damage or one melee hit, with a shatter that is heard 30 m away, and stay broken for the raid.

### 7.9 Chill (simple, optional)

- Only **during BUILD-UP and WHITEOUT**, and only **outdoors** (not under a roof, not in a cave): a frame builds CHILL
  from 0 to 100 over 60 s. In slush, over 5 s.
- At 100: sprint speed × 0.85 and jetpack regeneration × 0.5. No damage. Frost creeps round the HUD's edge as it builds.
- It drains over 10 s indoors, in the caves, near a heat source (the drill house, the Power Plant, the brine pits'
  steam, a heated module on FULL power, the train's living van), or when the storm clears.
- **Why:** it pushes players to shelter in the storm, so the storm makes indoor fights, and the drill becomes the hot zone
  in both senses. A data switch: `chill.enabled`. If it feels like a chore, it goes.

### 7.10 Data sketch: `game/assets/data/ice_station.ron`

```ron
(
    whiteout: (
        first_clear_s: (360, 480), clear_s: (300, 420), warning_s: 60,
        build_up_s: 40, whiteout_s: (75, 105), clearing_s: 30,
        visibility: (clear_end_m: 650.0, storm_start_m: 8.0, storm_end_m: 35.0),
        fog_color: (0.96, 0.97, 1.0), fog_intensity: 1.35,
        glow_through_m: 90.0, muzzle_glow_m: 80.0,
        footstep_noise_mult: 0.6, extract_time_mult: 2.0,
        net_cull_margin_m: 20.0, shot_reveal_s: 2.0,
        drones_grounded: true,
    ),
    chill: (enabled: true, build_s: 60.0, slush_build_s: 5.0, drain_s: 10.0, sprint_mult: 0.85, jet_regen_mult: 0.5),
    train: (
        route: [(610, 312), (585, 205), (340, 238), (250, 288), (292, 470), (330, 582), (620, 582), (690, 520),
                (690, 365), (650, 318)],
        speed_mps: 5.0, bend_speed_mps: 3.0, ease_s: 2.0, horn_lead_s: 2.0,
        stops: [(point: 0, wait_s: 25.0), (point: 3, wait_s: 15.0)],
        cars: [Snowcat, FuelSledge, CargoSledge, LivingVan],
    ),
    lift: (top_z: 16.0, bottom_z: -18.0, speed_mps: 2.0, wait_s: 10.0),
    core_pull: (first_at_s: 300, max_per_raid: 2, gap_s: 360, hold_s: 3.0, hoist_s: 90.0,
                vent_every_s: 20.0, vent_s: 8.0, extract_open_s: 150.0, box: "core_barrel"),
    power: (start: Low, hold_s: 2.0, cooldown_s: 45.0, spin_up_s: 10.0, x4_warm_up_s: 60.0, horn_radius_m: 150.0),
    radar: (range_m: 300.0, show_s: 6.0, cooldown_s: 90.0, needs_power: true, dish_turn_s: 20.0),
    thin_ice: (panel_m: 5.0, break_radius_m: 3.0, slush_depth_m: 1.2, refreeze_s: 120.0, new_ice_break_radius_m: 5.0,
               new_ice_s: 120.0),
    serac: (fall_window_s: (660, 840), warning_s: 20.0),
    ice_curtain: (hp: 60.0, shatter_sound_m: 30.0),
)
```

## 8. Extracts

Each is a beam station (DIRECTION_LOG 43). Standing time 8 s inside r 10 m (`rules.ron`), 16 s in a whiteout for X1-X4.
Each player sees **four**: the always-open one for their spawn side, plus the three shared conditional ones.

| Extract | Where (design m) | Kind | Condition | For |
|---|---|---|---|---|
| **X1 Saddle Beacon** | (300, 48), z 22 | always | A beam mast on the ridge's saddle, up a path from the Met Garden. | Sea spawns |
| **X2 Ship's Mast** | (350, 700), z 9 | always | The beam array on the frozen ship's foremast; you stand on the foredeck. | Land spawns |
| **X3 Drill Floor** | (485, 438), z 16 | timed | Open for 150 s after each core pull (two at most a raid). The crown's uplink. | everyone |
| **X4 Radar Dome** | (585, 135), z 32 | conditional | STATION POWER on FULL, then 60 s warm-up; closes at once if the power goes LOW. | everyone |
| **X5 Sea Cave Relay** | (568, 616), z 0 | key | Needs a **RELAY FUSE** (used up, one per player): one guaranteed in Comms (the Stilts), one in Kelvin's wreck, rare in survival caches. Sheltered: not slowed by the storm. | everyone |

**Spawn to extract (seconds at a sprint):**

| Spawn | Side | To the drill | Nearest POI | X1 | X2 | X3 | X4 | X5 |
|---|---|---|---|---|---|---|---|---|
| S1 Sea Ice West | Sea | 94 | Crevasse field 43 | 124 | (57) | 93 | 139 | 96 |
| S2 Sea Ice North | Sea | 63 | Sea Cave 31 | 133 | (37) | 61 | 112 | 29 |
| S3 Sea Ice East | Sea | 95 | The Plane 47 | 163 | (98) | 94 | 123 | 65 |
| S4 Ridge West | Land | 87 | Met Garden 45 | (37) | 112 | 89 | 85 | 120 |
| S5 Ridge East | Land | 79 | Radar Knoll 31 | (75) | 132 | 81 | 31 | 103 |
| S6 East Plain | Land | 79 | Hangar 25 | (126) | 114 | 79 | 77 | 74 |

(Brackets: that side cannot use that extract.) Every side's always-open extract is on the far side of the map
(Sea spawns go south to the ridge, Land spawns north to the ship), so everyone crosses the station once.

**What makes each one contested:**

- **X1:** the saddle is open, 300 m from the knoll and 22 m below the ridge's shoulders, and Land spawns S4 start 37 s away
  (they cannot use it, but they can wait there). Its approach from the Met Garden is a 200 m slope with only rocks for cover.
- **X2:** the ship's three ways up are all exposed (the gangway, the bow ridge, Z3), and the bridge looks down on the foredeck.
- **X3:** announced to the whole map by the core pull's siren and beacon, beside the best loot, with the boss on the floor.
- **X4:** everyone hears the Power Plant's horn and sees the lights; whoever holds the breaker can close it on you.
- **X5:** few have a fuse, so it is quiet, but it is at the end of the caves' north branch, a dead end with one way in from
  the sea ice and one from the caves.

## 9. Spawns (players)

- **Drop pods** (lore: going down is easy). Six zones on the edges, two halves: **Sea** (S1 to S3, on the sea ice) and
  **Land** (S4 to S6, on the ridge and the east plain). Each zone has three points; a squad drops together in one zone; solos
  get their own zone where they can. The closest pair of zones is 365 m apart (S2 and S3).
- Players spawn at the start of the raid only.
- Pods come down in the raid's first 10 s with a short contrail. **Proposal:** the contrails are visible to everyone (an
  honest bit of information at the start: you know roughly where the others came down). A data switch.

| Zone | Side | Area (design m) |
|---|---|---|
| S1 Sea Ice West | Sea | x 5-25, y 660-760 |
| S2 Sea Ice North | Sea | x 500-600, y 775-795 |
| S3 Sea Ice East | Sea | x 880-950, y 760-790 |
| S4 Ridge West | Land | x 40-140, y 92-112 |
| S5 Ridge East | Land | x 690-790, y 28-48 |
| S6 East Plain | Land | x 935-955, y 330-470 |

## 10. AI players, robots and the boss

These are this map's parts of `design/systems/ENEMIES.md` (being written in parallel): the names and numbers are to be
reconciled with it.

### AI players

Rival frames on autopilot (the existing bots). Five at the start (the yellow dots on the plan): one each at the Ship, the
Plane, the Stilts, the Cat Barn and the Power Plant. Two more arrive by drop pod at 8:00 and 16:00, at random zones. They fight
robots too. In a whiteout they cap their sight like everyone.

### Robot groups

| Group | Where | Count and chance | Behaviour |
|---|---|---|---|
| **Plough dogs** (quadrupeds with a snow-plough blade on the chest) | The traverse road's east half (Cat Barn to the skiway's south end), and the skiway to the hangar | 2 packs of 2, always | Patrol the road and the skiway; the blade is frontal armour, so they are flanked or shot in the back. They follow the train's tracks when they lose a target. |
| **Survey drones** | Over the crevasse field, the sea ice west (round the ship), the sea ice east | 3, always | Circle, spot and buzz in close with a small gun. **In a whiteout they land and switch off** until it clears: easy to kill on the ground, if you find them. |
| **Station turrets** | A tube bridge in the Stilts, both drill house doors, the hangar, the Cat Barn's north door | 5, asleep until FULL power | Shoot every frame and robot in their arc (90°, 40 m). Can be destroyed. Off again on LOW power. |
| **Heavy walker** | At the Plane | 1, 25 % | Stands guard over the plane's cargo, walks a short loop round the wreck. Slow, armoured, hits hard. |

### The boss: KELVIN, the drill's maintenance walker

- **What it is.** A heavy six-legged maintenance walker that tended the shaft, with a hoist arm, a thermal lance and a
  rivet gun. The crew painted "KELVIN" on its hull ("because it never once warmed up to anyone"). Original design: a low,
  broad body like a capsized barrel on six short legs, a yellow-and-black hazard paint, one big round sensor lamp at the
  front, and on its back a **heat exchanger** that glows orange.
- **Spawn:** **35 %** of PvP raids (100 % in the campaign's missions). **Brine Hall 60 %, drill floor 40 %.**
- **Guards:** two **plough dogs** with heat-lamp eyes (they stay within 25 m of Kelvin) and two **spotter drones** that
  laser-mark a player for Kelvin's rivet gun (the marked player sees the red dot on themselves). The Brine Hall is indoors,
  so its drones fly in a whiteout.
- **Patrol:** every 3 minutes it rides the lift up, walks a loop of the drill house and the brine pits (90 s), and rides
  down again. When a core pull starts it rides up at once and guards the core cradle until the pull ends, then goes back
  down 60 s later.
- **Behaviour:**
  - Slow (2.5 m/s). Heavy armour on the front (T4 halo arcs on its head and body); the **heat exchanger on its back takes
    × 2.5 damage**. Fights are about flanking it while the dogs guard its sides.
  - **Thermal lance:** a 25 m beam, damage over time, swept across the floor. Where it sweeps snow or ice, steam rises
    (a short smoke screen), which it uses to break line of sight.
  - **Rivet gun:** mid range (40 m), heavy single shots, aimed at a drone-marked player first.
  - **Steam purge:** when shot from behind, it vents a 10 m ring of steam (5 s) and turns.
  - **Stomp:** breaks ice curtains and thin ice within 6 m (it does not break the Brine Hall's floor).
  - It never leaves the drill's pad, the shaft and the Brine Hall.
- **Loot:** its wreck is a container: a secure-tier roll weighted to halo cores, plus a relay fuse and the **Well key**
  (opens the sample vault in the Brine Hall).

## 11. Loot

Loot tiers L1 to L4 as on Landfall. Box types are from `loot_boxes.ron`; the map-specific ones are new types there.

| POI | Tier | Standard boxes | Map-specific |
|---|---|---|---|
| The Drill | L4 core, L3 pad | weapon_case ×2, crate ×3, secure_box ×1 (the driller's cab), ammo_box ×2 | core_rack ×4 (core store), core_barrel (from a pull) |
| The Brine Hall | L4 | secure_box ×1 (the **sample vault**, Well key) | core_rack ×2 |
| The Stilts | L3 | duffel ×4 (dorms), medical_box ×2 (Med), crate ×2, weapon_case ×1 (Comms), ground ×6 | specimen_freezer ×2 (Lab, Med), core_rack ×2 (Lab), the guaranteed relay fuse (Comms) |
| The Ship | L3 | crate ×4 (hold), duffel ×3 (cabins), weapon_case ×1 (the armoury locker), medical_box ×1 | cargo_sledge ×1 (on the deck) |
| The Plane | L3 | crate ×3, weapon_case ×1, ammo_box ×2 | cargo_sledge ×2 (in the hold) |
| Radar Knoll | L3 | weapon_case ×1, crate ×1, ammo_box ×1 | survival_cache ×2 (on the road) |
| Cat Barn | L2 | crate ×3, ammo_box ×2, ground ×4 | cargo_sledge ×2 (parked) |
| Power Plant | L2 | crate ×2, ammo_box ×1, ground ×3 | survival_cache ×1 |
| Hangar | L2 | crate ×2, duffel ×1 | cargo_sledge ×1 |
| Caves, Sea Cave | L2 | ground ×6 (the lost crew's kit) | core_rack ×2 (the old sample cache), survival_cache ×2 |
| Crevasse field | L1-L2 | ground ×4 | survival_cache ×4 (on ledges inside the crevasses) |
| Met Garden, tower, the road | L1 | medical_box ×1, ground ×4 | survival_cache ×4 (along the road's flags) |
| The train | L2 | | cargo_sledge ×1 (moving) |

### Map-specific containers

| Container | Look | Size, grid | What it holds |
|---|---|---|---|
| **CORE RACK** (`core_rack`) | A refrigerated steel cabinet, 1.9 m tall and 1.2 m wide, with a frosted glass door; behind it a row of aluminium core tubes with coloured end caps, frost on the shelves, a small blue status light. | prop 1.2 × 0.7 × 1.9 m; grid 4 × 3; 4 tickets, pulls 2-3 | **Halo cores** above all (the deep-core lore), then attachments and a few meds. Tickets: `rime` (Core 4, Attachment 1, Meds 1) with Core's rarity raised (rare +0.15, epic +0.08). |
| **CARGO SLEDGE** (`cargo_sledge`) | A long wooden-slatted sledge on steel runners with a blue tarp lashed over crates and drums with orange straps; a tow bar at the front. | prop 4.0 × 1.8 × 1.4 m; grid 6 × 4; 6 tickets, pulls 2-5 | A supply crate's mix with more throwables and meds (`plain` ×4, `good` ×1, plus a `sledge` ticket: Throwable 2, Meds 2, Ammo 2). One rides the train. |
| **SURVIVAL CACHE** (`survival_cache`) | A squat orange fibreglass drum, half buried in snow, with a tall bamboo flag and a reflective band. | prop 0.7 × 0.7 × 0.9 m; grid 3 × 3; 3 tickets, pulls 1-3 | Meds, ammo, a throwable; a small chance of a relay fuse (proposal: 3 %). Tickets: `meds` ×1, `ammo` ×1, `ground` ×1. |
| **SPECIMEN FREEZER** (`specimen_freezer`) | A white chest freezer with a lab-orange lid; cold vapour spills out when it is opened; sample racks inside. | prop 1.5 × 0.8 × 0.9 m; grid 4 × 3; 4 tickets, pulls 2-3 | Good meds (`meds_good` ×2) and cores (`rime` ×1) and one `good`. |

Two more boxes only come from events:

- **CORE BARREL** (`core_barrel`): from a core pull. A 3 m steel barrel in a cradle, its end cap swung open, with a glowing
  rime-glass core inside. Grid 6 × 3; 4 tickets (`secure` ×2, `rime_good` ×2), pulls 3-4. The best box on the surface.
- **SAMPLE VAULT**: a `secure_box` behind a steel door in the Brine Hall, opened with Kelvin's Well key.

**New items this needs:** the RELAY FUSE and the WELL KEY are not guns, parts, meds or gear. They need a small new item
kind for map items (keys and fuses), 1 × 1, with no other use. That is a decision (section 17).

## 12. PvE campaign hooks

Proposals for `design/systems/CAMPAIGN.md` (being written in parallel).

1. **COLD START** (the map's first mission). The orbiters lost contact with a survey team of frames sent to Rimewell. Drop
   in, restart the station (throw the breaker), climb the knoll and use the radar to find the team's wrecks in the
   crevasse field. A forced whiteout hits on the way: follow the hand lines. Recover their link logs and extract at the
   dome. It teaches power, the radar, the storm and the hand lines.
2. **DEEP CORE.** The orbiters want a whole rime-glass core. Start a core pull, hold the drill floor for 90 s against
   Kelvin rising from the shaft and robot waves, then carry the **deep core** (a heavy mission item, 2 × 3: no jetpack
   while carrying it) up the derrick's stair to the crown's uplink. A boss fight, a defence and a carry.
3. **DOWN THE WELL.** The plane's flight recorder says the crew never boarded. Follow lamps someone re-lit along the
   hand lines, through the caves and down the Corkscrew into the Brine Hall. Beside the well: a submersible's empty dock and
   a tether cut clean. The crew went down into the ocean. (`CAMPAIGN.md` chapter 3, second pass: the crew stayed under Calve's
   ice to watch the Lodestone, a House-made seed marker in the Brine Hall's ice; the underwater city, LANTERN REEF, is
   on the ocean moon and comes later in the campaign.)

## 13. How it plays in PvP extraction

| Raid time | What happens |
|---|---|
| 0:00-6:00 | Clear weather. Sea spawns loot the ship, the plane or the caves; Land spawns the knoll, the Met Garden, the hangar. Snipers take the knoll, the bridge and the monkey board. First fights at the drill, the Stilts and the Cat Barn. |
| 5:00 on | The first core pull is possible. Whoever starts it tells the map. |
| about 6:00-8:00 | The first WARNING, then the first whiteout. Snipers leave their perches or go blind; players run the hand lines and the caves; the radar becomes worth a fight; the train's lights come through the white. |
| 8:00-15:00 | Rotations, the second pull, the power tug of war (X4), the serac falls (11-14), more storms. |
| 15:00-25:00 | Extraction. X1 and X2 across the map, X3 after a pull, X4 if someone holds the power, X5 for fuse holders. Storms slow the open-sky beams. |

- **Three ranges in one map:** the long lines in clear weather (the skiway, the knoll, the sea ice, the ship's bridge),
  the mid fights round the station's buildings and the train, and the close fights in the Stilts, the drill house and the
  caves. The weather switches between them.
- **Information is the currency:** the radar (seen and costly), the core pull's beacon, the breaker's horn and lights,
  muzzle flashes in the storm, drop pods' contrails.
- **Risks with an answer:** the long open snow (drifts, pressure ridges, the train, the storms); the knoll's sniper (the
  storms, Z1 leaving it fast, the chutes for flanking); campers in the Sea Cave (two ways in, ice curtains to open a third).

## 14. Art direction (ink and cel)

**Time of day:** the polar midsummer's low sun: elevation 18°, from the south-south-west (azimuth 200°), warm white
light, long violet-blue shadows, never dark. A deep cobalt sky fading to pale turquoise at the horizon, the **planet huge
in the sky** to the north-east (the ice moon orbits it), and a painted **22° halo with sundogs** round the sun. In a
whiteout everything dissolves into a bright, warm white with the sun a pale disc: luminous, not grey.

**Palette** (sRGB; flat, one colour per surface, cel bands, black ink):

| Use | Colour |
|---|---|
| Sunlit snow | warm cream #F4F0E6 |
| Snow in shadow (the cel band) | periwinkle #9DB4E8 |
| Drift crests and sastrugi tops | white #FFFFFF with ink edges |
| Blue ice (glare ice) | pale cyan-blue #8FD3EC (kept away from the players' teal) |
| Packed snow on the road, the tracks | warm grey-beige #CFC6B6, ruts #A99F92 |
| Brine-stained snow by the drill | ochre #C98A4B, rust #A85A32 |
| Soot by the stacks | blue-grey #5B6070 |
| Crevasse throats, the caves | from #5FA8E0 at the lip to deep navy #24446E |
| Rime-glass crystals (caves) | glowing ice white-blue #CFF3FF (the only emissive in the caves) |
| Rock (ridge, knoll) | violet-brown #6E5D73, ochre lichen #C9A54B |
| Station modules | red-orange #E8553A |
| Derrick, drill house | safety yellow #F2B33A, black hazard stripes |
| Radome | cream #FBF6EA with a coral band #E86A50 |
| Cat Barn | deep green #3E8F7A |
| Power Plant | blue #5F8FCF |
| The ship | red hull #C8382E, white accommodation, black boot top |
| The plane | silver-grey #CFD6DF, orange fin and wingtips #F08A24 |
| Hand-line lamps, beacons | warm yellow #FFD34D, amber #F2A11A |

**Snow that isn't flat white everywhere.** Cream in the sun, periwinkle in shadow (the low sun makes a lot of shadow),
white crests with ink lines on every drift and sastrugi band, cyan-blue glare ice, beige roads and tracks, rust and ochre
round the drill, dark slush near heat, navy throats in the crevasses. Snow lies as **caps** on every up-facing surface of
the props (a cream lip with an ink edge), so a crate in the snow reads as a crate. The snowcat's tracks are modelled ruts
(lifted, depth-biased, as Harbour Yard's paints, so nothing flickers).

**Landmarks** (each its own colour, each visible from the whole map): the yellow derrick with its red crown beacon (the
middle), the cream radome on its violet knoll (south-east), the red icebreaker (north-west, on the sea ice), the silver
plane with its orange fin (east), the six red modules on stilts (north of the drill), the met mast and its siren (south-west).

**Players stand out.** The environment's colours are calm and broad; nothing at player height uses the players' teal or
coral at full saturation. The blue ice is lighter and bluer than the teal.

**Props reused from `harbour/props.rs`** (with a snow-cap pass): light_tower, fuel_bowser, site_cabin, genset, gas_cage,
drums, ibc, cable_reel, pallets, crates, pipes, hvac, substation, compressor, scissor_lift, pallet_jack, skip,
wheelie_bins, toilet, vending (the mess), bench, litter_bin, ev_charger (snowmobile chargers), jersey_barrier, cones,
boom_barrier and gate_booth (the skiway's gate), street_lamp (yard lights), terminal_tractor (the aircraft tug), reefer
(an irony on ice), flatrack (on sledges), lashing_cage, life_ring and hose_cabinet (the ship), rock (snow-capped), and the
kit's `container`. Not used: the trees, bushes, hedges, grass, agave, bus shelter, traffic light, planter and service van.

**New props and kit pieces:** the snowcat, the cargo sledge, the fuel sledge, the living van; a snowmobile; traverse flag
poles; hand-line posts with storm lamps; fuel bladders; big fuel tanks; the stilt module and the tube bridge (kit); the
derrick and the drill house (kit); the draw-works; the core rack, the core barrel, the survival cache and the specimen
freezer; the radome and the dish turntable; the met mast and its instruments; the balloon shed; the Quonset hangar; the
ski cargo plane; the icebreaker (a new hull, reusing the harbour ship's railings, radar mast and funnel); crevasse ladders
and snow bridges; drift and sastrugi meshes; pressure-ridge ice blocks; the serac; icicle curtains; cave crystals and brine
pillars; brine pits and steam vents; the sample vault; the lift cage; and a **beam receiver** kit (mast, ring and pad) that
every map's extracts could share.

## 15. Performance

- **Draw distance:** the fog ends at 650 m in clear weather; beyond the bounds, a ring of distant mountains and the icefall
  are cheap cards in front of the painted sky. Catalog props use `view_distance.ron` `props` bands, as Landfall Valley.
- **The storm is cheaper:** during BUILD-UP and WHITEOUT, everything past the visibility plus 20 m is culled (it is fully
  fogged anyway). The snow layer is one screen-space pass plus at most 4,000 GPU particles near the camera.
- **Triangle budget** (visible, typical view; to be measured): about **1.5 M**, at most **2.5 M**.

| Part | Budget (triangles) |
|---|---|
| Terrain: the shelf, drifts, sastrugi, the ridge, the sea ice | 180k |
| The Drill (drill house, derrick, pits, pad props) | 250k |
| The Stilts | 200k |
| The Ship | 180k |
| The Plane and the hangar | 120k |
| Power Plant, Cat Barn, radar, Met Garden | 220k |
| Caves and the Brine Hall (drawn only from inside or near a mouth) | 250k |
| Catalog props | 300k |
| The train, movers | 40k |

- **Lights:** the sun (shadows) and two shadowless fills (`lighting.ron` `fill`, so flat faces still read, DIRECTION_LOG 47).
  At most 16 point lights, no shadows, culled by interior volume: the modules, the drill house, the caves. Lamps and
  beacons are emissive meshes with glow sprites, not lights.
- **Shadows:** the low sun makes long shadows. Keep the shadow cascades' far end short (about 120 m) and let the cel band
  carry distant shading; watch for shadow acne on the flat snow.
- **Occlusion:** the 12 m ice cliff hides most of the sea ice from the shelf and the station from the sea ice. The caves are
  their own interior volumes (`interiors.ron`): hidden from above z 10 except near a mouth or crevasse. Module interiors
  are hidden from outside.
- **Merge:** `map_perf.ron` merge in 32 m cells, as Landfall Valley and Old Haven.
- **Network:** the movers and the weather cost nothing (pure tick). Switches send a few bytes once.

## 16. Build plan

Each step leaves the map loadable and playable (the user does the playtesting; agents write tests and a checklist).

| Step | What | Code and data |
|---|---|---|
| 1. Blockout | The shelf, the cliff, the ridge, the knoll, the sea ice and the crevasses as terrain and brushes; the buildings as boxes; the caves, the shaft and the Brine Hall as brushes; spawns, extracts (always-open only), bounds and clip. Card in `maps.ron` (body `ice_moon`, modes `["extraction"]`). Flat placeholder paints. | `vetf_sim::maps::ice_station` (tagged brushes, as Harbour Yard), `ice_station.ron` (bounds, spawns, extracts), `lighting.ron` entry `ice_station`. Tests: spawn spacing, every gap within the movement limits of section 6, no spawn sees the drill. |
| 2. Pure-tick movers | M1 the train (with carry and push), M2 the lift, M3 the serac, M4 the dish. | `maps::scripted_at("ice_station")`; `ice_station.ron` `train`, `lift`, `serac`. Tests: the train never overlaps buildings, the verge rule, the loop closes; the lift gate; the serac's push-out. |
| 3. The whiteout | The schedule, the fog lerp, the ink fade, the glow-through sprites, the snow layer, the HUD warning, the siren, the footstep multiplier, bot sight caps, drones landing. | `vetf_sim::weather` (pure), `ice_station.ron` `whiteout`, `lighting.rs` (lerp), the ink pass, `hud.rs`, `bot.rs`. Tests: the schedule is deterministic per seed, the first storm is after 6:00, phases in range, two to three storms in 25 min. |
| 4. Switches | `MapSwitch` and `IceBreak` messages; the breaker, the core pull, the radar console, thin ice, ice curtains. | `vetf_net` protocol (+ serialization tests), the host's switch table and the welcome list; `ice_station.ron` `power`, `core_pull`, `radar`, `thin_ice`, `ice_curtain`. |
| 5. Extract rules | The conditional kinds: power, after-a-pull window, fuse item, the whiteout multiplier. The relay fuse and Well key (a new map-item kind). | `rules.ron`, extract code, `items.ron`. |
| 6. Loot | The new box types and the map's loot spots. | `loot_boxes.ron` (`core_rack`, `cargo_sledge`, `survival_cache`, `specimen_freezer`, `core_barrel`; tickets `rime`, `rime_good`, `sledge`), `ice_station_loot.ron`. Odds test as today. |
| 7. Art | The ink-and-cel kit: snow paints and caps, sastrugi, the modules, the derrick, the drill house, the ship, the plane, the hangar, the radome, the caves; the new props; the sky with the planet and the sundogs. Concept art from `CONCEPT_PROMPTS.md` first. | `harbour`-style art module (`ice_station/kit.rs`, `props.rs` additions), a test that every piece is drawn inside its collision box. |
| 8. Surfaces and chill | Blue ice (slide friction, grip), slush, chill. | `movement.ron` gains a `surfaces` block; `ice_station.ron` `chill`. Tests: slide distances on each surface. |
| 9. Fog-cheat culling | The host's per-client relevance during storms. | `server.rs`, `net.ron`. Tests: a far enemy is not sent in a storm, a shooter is. |
| 10. PvE | Robot groups, turrets on power, Kelvin and his guards, the sample vault. | With `ENEMIES.md`'s systems. |
| 11. Performance | Merge, culling, the storm's draw-distance clamp, budgets measured. | `map_perf.ron`, `view_distance.ron`. |

### Risks

- **Fog cheats.** Without step 9, a client that removes its fog sees through the storm. Step 9 is new netcode. Until it
  lands, the whiteout is fair only between honest players.
- **The storm's fun.** Too long or too often, and it is a chore; too short, and it is decoration. Every length is data.
- **Flat, white and empty.** A snow map can read as a white void. The snow paints, the caps, the sastrugi and the cover
  rhythm (drifts, ridges, flags, caches) carry it; a cover check like Landfall's should run on the blockout.
- **Long open lines** (the skiway, the sea ice, the knoll): sniping could dominate in clear weather. Drifts, ridges and
  the storms are the answer; watch it in playtests.
- **Riding at 5 m/s.** `carry` was built for the slow crane; a faster platform may jitter on clients. Lower the train's
  speed if it does.
- **Big unique assets** (the ship, the plane, the derrick, the caves) are most of the art work.
- **Low-sun shadows** on large flat snow (acne, shimmer).
- **Lore:** "halo cores come from deep ice" is new and needs the user's yes.

## 17. Decisions for the user

1. **The name:** RIMEWELL (favoured), PARHELION SHELF or HOARLINE?
2. **The whiteout:** first storm at 6-8 min, every 7-9 min, 75-105 s of full whiteout at 35 m, with the warning and
   the glowing lamps and muzzle flashes. Right cadence? And should open-sky extracts take twice as long in a storm?
3. **Chill:** on (as proposed) or off?
4. **Lore:** halo cores are made from rime glass from the deep ice, so this is the halo-core map. Yes?
5. **The boss:** Kelvin, the drill's maintenance walker, 35 % of raids. Name and chance?
6. **Station power wakes the turrets** (they shoot everyone). Keep that edge, or keep power purely helpful?
7. **Thin ice:** slush you wade out of (proposed), never lethal; only the well kills. OK?
8. **Keys and fuses:** a new small map-item kind for the relay fuse and the Well key. OK?
9. **Ziplines and riding the train:** both in?
10. **Drop-pod contrails** visible to everyone at the start: yes or no?
11. **Modes:** extraction only, or also the battle royale on it later, and a TDM cut-out (the drill pad alone is 165 ×
    105 m, about Harbour Yard's size with its surroundings)?
12. **Players:** sized for 10 now and 12 later. Raise the netcode cap for this map, or keep 10?
