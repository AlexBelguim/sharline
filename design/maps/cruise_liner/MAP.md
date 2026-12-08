# The cruise liner: OPALINE REEF (map design)

**Status: a proposal.** Nothing here is decided. It waits for the user's answers (section 18). The campaign and enemy
parts (sections 12 and 9) are proposals for `design/systems/CAMPAIGN.md` and `design/systems/ENEMIES.md`, which other
sessions are writing at the same time; the three get reconciled afterwards.

![deck plan](plan.png)

| File | What it is |
|---|---|
| `plan.svg`, `plan.png` | The deck plan: every playable deck as a strip, at one scale, with zones, POIs, movers, extracts, spawns, the boss, robots and special loot. The last strip shows the ship's waters and the raid's timetable. |
| `section.svg`, `section.png` | A long section along the centreline, a cross-section through the atrium with the sea plane at 0:00, 15:00 and 25:00, and the raid's list curve. |
| `src/make_plans.py` | Draws both and renders the PNGs (headless Chrome). It holds the list curve, so the numbers in this file and in the drawings come from one place. |
| `CONCEPT_PROMPTS.md` | Five Krea2 prompts (key art, bird's-eye view, the atrium, the pool deck, the set piece). Not rendered yet. |

## 1. The pitch

A 2060s resort liner, the size of a town, lies grounded on a reef at the mouth of a turquoise lagoon. She is listing
to starboard, her lifeboats are mostly gone, and her hotel is still running: the glass lifts go up and down the empty
atrium, the theatre still puts on its show to no one, the casino's vault still opens at shift change, and the ship's
security machines still keep the passengers out of the crew areas. Every rising tide fills her a little more and lays
her over a little further. A raid is one tide.

What makes the map, in one line: **one ship, eight decks, and one number (the list) that drives the whole raid.** As
the list grows, the sea climbs the starboard side, the starboard tender platform goes under, the lobby floods to the
atrium's edge, the port lifeboats jam against the hull, the pools spill, the piano slides, and the lower decks fill
compartment by compartment. Players can fight the ship (pumps, watertight doors, the power switch) or use it.

## 2. Lore hook (a proposal)

- **Where:** the **ocean moon** (Harbour Yard's and Model Row's body), in its warm belt of atolls. The planet hangs in
  the sky.
- **The ship:** the *MS Opaline*, the colony's flagship resort liner: 264 m, 4,000 passengers, fuel-cell electric. She
  sailed the "lagoon circuit" between the moon's resort atolls.
- **What happened:** when the colony called its evacuation (the campaign decides what drove it), the Opaline was
  chartered to carry colonists to a gathering point. Her manifest shows **4,112 people boarded and none got off**. The
  crew left in the lifeboats; the davits hang empty. The ship's management system, **STEWARD**, was left alone with the
  timetable. It kept the hotel running and tried to sail her "home", and ran her onto the reef at the mouth of her
  home lagoon. The cabins are still packed: suitcases on the beds, life jackets on the hooks.
- **Why a beam station is here:** going up needs a receiver on the planet (`LORE.md`, DIRECTION_LOG 43). The
  Opaline's power plant is the only working power within 40 km of open water, and her helipad is the only flat, clear
  deck. So the orbit dropped a receiver onto the helipad and wired it into the ship's switchboard. That is why the
  ship's power matters to the extract (section 7, the power switch). The ship's own satellite dish on the funnel was
  rigged as a second receiver, but its coil burnt out.
- **What's aboard worth the trip:** the evacuees' luggage (gear, backpacks, rigs), the casino's vault, the jewellers'
  stock, the ship's anti-piracy armoury in the Citadel, and STEWARD's logs: where the 4,112 went.
- **A hook for the campaign:** the log's last entry is a mass "disembarkation" through a receiver that was not on the
  ship's plans. Did someone beam the passengers up? That question could tie the Opaline into the overarching story; it
  is the campaign's call.
- **The orbital tether** (PLUMB LINE) stands on the big planet, not on this moon, so it is not on the horizon here
  (`design/systems/CANON.md`).

## 3. The name

| Proposal | Map name | The ship | Why |
|---|---|---|---|
| **1 (favoured)** | **OPALINE REEF** | MS *Opaline* | Sits with Landfall Valley, Old Haven and Harbour Yard: a place name, two words. "Opaline" gives the art a theme (the opal emblem, the milky white hull with pastel glints) and it says "luxury" without saying "cruise". |
| 2 | THE LONG HOLIDAY | MS *Long Holiday* | What the colonists called her after she never came back. Darker, more story; less a place name. |
| 3 | GILT SHOAL | MS *Gilt Star* | The gilded ship on the shoal. Short and hard, but "gilt" reads oddly out loud. |

Original names only: none of these is a real ship or another game's map as far as checked here; the user should
check before a release.

## 4. Size and frame

- **Frame: the ship frame.** x east (stern x 40, bow x 304), y north (the centreline at y 60; the **starboard** side at
  y 42 is south, the **port** side at y 78 is north), z up, metres. **z 0 is sea level on the centreline at the start
  of a raid.** Bevy = (x, z, -y), as every map.
- **The ship lies east-west, bow east**, so starboard (her right) is south. She lists to starboard: south is the low
  side.
- **Map bounds:** x 0-340, y 0-120. Everything off the ship is sea (out of play: falling in kills, as at the harbour),
  except the tender and the lifeboats, which are movers. The reef is scenery.
- **The hull:** 264 m long (x 40-304), 36 m wide (y 42-78), the bridge wings to 46 m (y 37-83). Keel at z -9.
- **Ceiling clip:** z 48 (the funnel top is 44).

### Decks

| Level | Name | Floor z | Playable part | What it is |
|---|---|---|---|---|
| L0 | Engine Flat | -7.0 | x 44-176 | Pod rooms, engine rooms A and B (6.6 m tall), the pump room |
| L1 | Crew Spine | -3.5 | x 44-290 | The crew alley along the ship, stores, the ECR and power switch, the Citadel, the bow thruster room |
| - | (tanks, crew cabins) | -0.4 to 2.4 | none | Solid; stairs B, D, E and F pass through |
| L2 | Lobby Deck | 2.4 | x 44-256 | The Grand Lobby (atrium floor), tender platforms, the galley, the medical centre, the theatre stalls and stage |
| L3 | Promenade Deck | 6.0 | x 40-304 | The boat deck outside, the dining room, the Arcade, the casino, the theatre's rear, the forecastle |
| L4 | Gallery Deck | 9.5 | x 43-270 | The dining room's mezzanine, the Arcade's upper gallery, the card room, the theatre circle, the fly floor |
| L5 | Cabin Deck | 13.0 | x 43-293 | Two cabin corridors, balconies, the atrium ring; **the helipad** at the bow is on this level |
| L6, L7 | (sealed cabin decks) | 16.2, 19.4 | atrium rings, stairs | Their corridor doors are jammed; only the atrium ring galleries and the stair landings are open |
| L8 | Bridge Deck | 22.6 | x 240-270 (+ rings) | The bridge with its wings, the captain's quarters |
| L9 | Pool Deck | 26.0 | x 58-256 | Pools, the Lantern (the atrium's glass top), the slide tower, the Lido |
| L10 | Sun Deck | 29.5 | rings, x 58-256 | The sun deck rings over the pool deck's sides, the forward sun deck |
| - | Slide tower top, funnel uplink | 38.0, 37.0 | platforms | The highest perches |

Deck heights are game heights (3.2-3.6 m, real ships use about 2.9) so that a 1.8 m frame, a 1.0 m jump and the
jetpack work: a one-deck climb (3.2-3.6 m plus a 1.1 m rail) is a jet and a mantle for every halo class (section 6).

### Scale compared to the other maps

| Map | Footprint | Walkable floor | Players | Raid | Corner to corner (sprint) |
|---|---|---|---|---|---|
| Landfall Valley (extraction) | 1300 × 1100 m (1.43 km²) | about 1.4 km² | 16 | 30 min | about 4 min |
| Harbour Yard (TDM) | 105 × 70 m | 7,350 m² | 10-12 | - | about 18 s |
| **Opaline Reef** | **264 × 36 m ship** in 340 × 120 m of sea | **about 37,000 m²** over 11 levels | **10** (8-12) | **25 min** | **about 60 s** stern to helipad |

So Opaline Reef has about 1/40 of Landfall Valley's floor and five times Harbour Yard's. It is a **small, dense,
vertical extraction map**: most of a raid is spent inside, where corners, doors and decks slow everyone down. Ten
players fit today's netcode cap of 10 (`net.ron` `max_remote_clients: 9` plus the host), with about 20 robots
alongside (section 9).

Floor by level (approximate): L0 2,300 m², L1 4,000, L2 6,000, L3 7,500 (with the promenades), L4 5,000, L5 4,500
(corridors, open cabins, balconies), L6-L7 400, L8 1,200, L9-L10 6,500, the helipad and towers 600.

## 5. Zones and POIs

The ship is divided into seven fire zones by bulkheads at x 64, 104, 140, 176, 210 and 248. On the lower decks they
are the watertight compartments **C7 (stern) to C1 (bow)**. Five stair towers stand at them:

| Stair | x | Decks it serves | Notes |
|---|---|---|---|
| A | 66-72 | L2-L10 | Rises through the dining room's middle; the stern stair |
| B | 106-112 | L0-L10 | The engine room's stair; the only one down to L0 |
| D | 177-183 | L1-L9 | Beside the atrium's forward end; the Citadel's stair |
| E | 204-210 | L1-L9 | Between the casino and the theatre |
| F | 249-255 | L1-L8, plus the helipad door on L5 | The crew stair forward: backstage, the bridge, the helipad |
| Grand stair | 141-147 | L2-L4 | The atrium's sweeping stair |
| Glass lifts N1, N2, S1, S2 | 151 and 164, on the void's north and south edges | L2, L3, L4, L5, L8, L9 | Movers (section 7) |

Each POI below gives its purpose, sightlines, cover, height, loot tier (L1 low to L4 high, as Landfall Valley) and its
ways in and out. The numbers match the plan.

### 1. The Helipad and beam station (L5, z 13.0) - L2, extract X1
- **What:** a round pad, radius 11 m, at (282, 60), on struts over the forecastle, with a safety net 1.5 m below its
  rim (a real helideck feature: a frame that slips off lands in the net, not the sea). The orbit's receiver stands in
  the middle, a ring 4 m across. A dropped supply crate (`crate`) by the pad door.
- **Sightlines:** open to the sky. The bridge windows look down on it from 9.6 m above, 1-25 m away; the Observatory
  lounge (L9) from 13 m up. Nothing else on the ship sees it, because the superstructure's front hides the pad from
  the pool deck.
- **Cover:** the receiver's ring (1.2 m), two equipment lockers, the bridge-wing stair feet; little else.
- **In and out (4 ways):** the pad door from the L5 corridor through the forward suites (x 255-270); the two outside
  stairs down from the bridge wings (22.6 to 13.0, exposed); the forecastle hatch stair from L3; a drop from the bridge
  wing (9.6 m: 31 HP to the legs, or a jet brake).
- **Two Bollard turrets** on the pad's aft corners guard it while the power is on HOTEL or PUMPS.

### 2. The Bridge (L8, z 22.6) - L4, the boss's lair
- **What:** a full-width wheelhouse (x 256-270) with consoles in a curve and **wings** out over the sea on both sides
  (y 37-83). Behind it: the chart room, the captain's quarters (the captain's safe, a `secure_box`; 10 % Receiver Coil),
  the security locker (`weapon_case`), the officers' corridor and stair F. **The door board** (watertight doors) and
  the general alarm panel are here.
- **Sightlines:** forward over the helipad; along the ship's sides from the wings (the wings see the whole length of
  the hull's sides, down onto the promenades' outer edges and the lifeboats' roofs: a 200 m line, broken by the
  lifeboat davits and the slight overhang of L4-L5).
- **Cover:** consoles (1.1 m), the chart table, the captain's chair; glass all round the front.
- **In and out:** stair F; the lifts (to L8, then the officers' corridor, 20 m); the wing stairs up from the helipad.
- **Bollard turrets** on both wings.

### 3. The Pool Deck, slides and Sun Deck (L9-L10, z 26-38) - L1-L2, one L3 cache
- **What:** the open top of the ship, x 104-222: the **Lagoon Pool** (x 128-142), **the Lantern** (the atrium's glass
  pavilion, x 146-170, dome to 31 m), the **Main Pool** (x 176-204), the pool bar, cabanas and bars under the L10 sun
  deck rings, palm planters, loungers. Aft of it the **slide tower** (x 112-124, top at 38 m), with three rides
  (section 6). The **Lido buffet** (x 222-240) closes the forward end; the **forward sun deck** (L10) is on top of it.
- **Sightlines:** the longest open space on the ship: 120 m from the slide tower to the forward sun deck. It is broken
  by the tower, the Lantern (glass: it hides nothing but takes the eye), the pool bar, the planters and the cabanas.
  The sun deck rings (3.5 m up) look down on everything; the slide tower top and the funnel uplink (37-38 m) look down
  on the rings.
- **Cover:** planters (1.3 m), the bars (1.1 m), loungers (0.5 m, crouch), the pool edges, the Lantern's frame. **The
  pools are trenches when the list is high:** their water stays level with the world, so at 8 deg the north (high)
  half of a 20 m wide pool is dry: a 1.4 m deep trench with a slope, and the south edge overflows onto the deck.
- **Loot:** loungers and bars (ground loot), the lifeguard tower (`medical_box`), and a `weapon_case` on top of the
  slide tower (left by the ship's security when it evacuated).
- **In and out:** stairs A, B, D, E; the lifts' top stop inside the Lantern; the stern terraces; the zipline; the slides.

### 4. The Atrium and Grand Lobby (L2 to L9) - L2-L3
- **What:** the heart and hub. A void 36 × 20 m (x 140-176, y 50-70), from the lobby floor at 2.4 m to the Lantern's
  dome at 31 m. Ring galleries on L3, L4, L5, L6, L7 and L8 (3 m wide) run round it. Four **glass lifts** run up its
  long sides. The **grand stair** sweeps from L2 to L4 at its aft end. On the floor: the **purser's desk** (north),
  the shore-excursion kiosks, a grand piano, and the ship's emblem, a mobile of opal glass discs hanging from the dome
  (it hangs world-down, so it leans as the list grows: the first thing anyone notices). The **sea bays** on L3 are
  glass lounges between the void and the hull on both sides.
- **Sightlines:** up and down, 2 to 28 m; across, 20-36 m; ring to ring. Being seen in the atrium is easy; a
  frame on a ring is exposed from five other rings.
- **Cover:** the purser's desk (1.2 m), the piano (it moves), the kiosks, the ring parapets (1.1 m, solid), the lift
  cars (glass: bullets pass).
- **Drops:** L3 or L4 to the floor (3.6 and 7.1 m) are free. L5 to the floor (10.6 m) costs the legs 43 HP. From L8 or
  the Lantern (20+ m) the drop kills without a jet brake.
- **Loot:** bell carts on the floor and the rings, the purser's desk (a `crate` and keys: a 10 % Citadel Key), the
  kiosks (ground).
- **In and out:** everywhere: the lifts, the grand stair, stairs D and B, every ring's corridors, the tender lobbies.
- **The Bollard turret** behind the purser's desk covers the floor in HOTEL and PUMPS.

### 5. The Arcade (shops, L3-L4) - L3, the jeweller L4
- **What:** a double-height shopping street (x 112-140) with eight shops on L3 (a jeweller, electronics, a pharmacy,
  perfume, fashion, sweets, a logo shop, watches) and a gallery on L4 bridged at x 125.
- **Sightlines:** the street (28 m) and down from the gallery. Shop fronts are glass.
- **Cover:** counters, display islands (1.2 m), the gallery's parapets, racks.
- **Loot:** the jeweller's display safe (`secure_box`, L4), the pharmacy (`medical_box`), electronics (`weapon_case`:
  optics, lasers), and duffels in the stock rooms.
- **In and out:** stair B, the atrium's L3 and L4 rings, the dining room (aft), the promenade doors.

### 6. The Casino (L3) - L3, the vault L4
- **What:** x 183-204: slot rows, card tables, a ring bar under a mirrored ceiling, and **the Cage**: the cashier's
  counter with the vault behind it (x 197-204, y 67-74). The vault's time lock opens it on the HOTEL clock (section 7).
- **Sightlines:** short; 20 m at most, broken by slot rows.
- **Cover:** slot rows (1.6 m, solid), tables (1 m), the bar (1.2 m), the cage's grille (bullets pass).
- **Loot:** the **Cage Vault** (section 11, three containers), tips jars and chip racks (ground).
- **In and out:** the atrium's L3 ring (aft), stairs D and E, the promenade doors on both sides, the theatre's rear
  doors (forward).
- **A Bollard turret** inside the cage covers the floor in HOTEL and PUMPS.

### 7. The Theatre (L2-L4) - L3
- **What:** x 210-248: raked stalls from the stage front (z 2.4) up to the back (5.6, level with L3's doors), the circle
  on L4 (x 210-222), the stage (x 236-246, z 3.4) under a fly tower to 22.6 m, the wings and dressing rooms (x 248-256),
  the trap room under the stage (z -0.4, reached from the Spine by the stage stair).
- **Movers:** the stage lift and four fly flats run during the show (section 7).
- **Sightlines:** the stalls are a bowl: the circle sees all of it; the stage sees the stalls and the circle front.
- **Cover:** seat rows (0.9 m, crouch, bullets pass), the circle front (1.1 m, solid), the orchestra pit (a 1.4 m
  trench), the flats when they are down, the stage's set pieces.
- **Loot:** costume trunks backstage (duffels), the lighting store (`ammo_box`, `crate`).
- **In and out:** the stalls' side doors from L2 (E's lobby) and the rear doors from L3; the circle from L4; the
  stage from the wings and stair F; **the trap room from the Spine** (up through the stage lift's well: a quiet way in
  from below).
- **The alternative boss spawn** (30 %): the Commodore makes its entrance on the stage lift during the show.

### 8. The Cabin Deck (L5) - L2-L3; tight CQB
- **What:** two corridors (2.2 m wide, y 47.6-49.8 and 70.2-72.4) along the ship from x 46 to 262, with cabins either
  side: balcony cabins outboard, inside cabins inboard, a linen and service core in the middle. Five stair lobbies cut
  across at A, B, D, E and F. The atrium's L5 ring joins the corridors in the middle.
- **196 cabins, about 40 open** (fixed places; the rest are locked doors with no rooms behind them). An open cabin is
  3.2 × 6 m: a bed, a wardrobe with the **cabin safe**, a desk, suitcases, a bathroom pod, a balcony.
- **Sightlines:** each corridor segment is 34-40 m. The corridors **jog 1.5 m at every lobby**, so no straight line
  runs further than one segment. Fire doors at the lobbies are held open (the general alarm shuts them).
- **Cover:** door recesses (0.4 m), housekeeping and bell carts, the lobbies' corners.
- **The balcony line:** outboard, each side has a continuous 1.2 m wide balcony row (y 42-43.4 and 76.6-78). The
  dividers are 1.2 m planter screens: a frame vaults them (mantle). It is the cabin deck's quiet, exposed outside
  route, and it overlooks the lifeboat roofs 3 m below and 1-4 m out.
- **Loot:** cabin safes (25), suitcases (duffels), bell carts (6), housekeeping rooms (`medical_box`).
- **In and out:** five stairs, the lifts, the atrium ring, the stern terraces, the helipad door forward, the balconies.

### 9. The Promenade and lifeboats (L3 outside) - L1-L2, extract X2
- **What:** a 4 m teak walk round the ship's sides (x 60-250), broken at the atrium by the sea bays (glass lounges)
  and at the bow by the forecastle. Twelve davits (six a side, at x 92, 106, 120, 186, 200, 214) hang the boats
  outboard at z 6.6-10. **Only 2-3 a side still hold a working boat** (a green lamp on its davit); the others hang
  empty, their falls swinging, their lockers spilled on the deck.
- **Sightlines:** each run is 64-80 m, broken every 14 m by the davit frames and winch houses (2.4 m tall). The bridge
  wings see along the sides. From the cabin balconies above, frames on the promenade's outer edge are visible.
- **Cover:** winch houses, life jacket lockers (1.2 m), deck lockers, the boats themselves (fibreglass: bullets pass
  through the canopy, not through the engine box).
- **Loot:** lifeboat lockers in the working boats (section 11), spilled lockers on the deck (ground).
- **In and out:** promenade doors into the dining room, the Arcade, the sea bays and the casino; stairs A, B, D, E
  through their outside doors; drops from the balconies above; a drop to the tender platform (3.6 m, free) at the atrium.

### 10. The Tender platforms (L2, z 2.4) - L2, extract X3
- **What:** the shell doors in the hull at x 150-158 on both sides, opening the Grand Lobby to the sea. Starboard: a
  pontoon platform (y 35-42) at z 2.4. Port: three fixed landings stepping down the hull (z 2.4, 0.9 and -0.6),
  joined by steel stairs. Old tyres (`tyre_stack`) hang as fenders.
- **Sightlines:** from the promenades and the cabin balconies above (3.6-10.6 m up), and from the sea bays. A frame on
  a platform is overlooked from three decks.
- **Cover:** the shell door's frame, bollards, bell carts, the tender itself while it waits.
- **The sea comes in:** the starboard platform goes awash at about 15:00, and the starboard half of the lobby floods
  after it (section 7).

### 11. The Main Dining Room and stern (L3-L4) - L2
- **What:** a two-storey dining room across the stern (x 46-100) with a mezzanine on L4 round a void, the stern
  windows, and stair A through its middle. Outside, the **stern terraces**: the aft-facing suites' terraces step back
  3 m a deck from L3 to L9, a climbable face (section 6).
- **Sightlines:** inside, 30-50 m across the tables; outside, the terraces look aft over the sea (nothing to see but the
  lagoon) and up at each other.
- **Cover:** tables (1 m), serving stations, the mezzanine parapets, pillars.
- **Loot:** the wine store (`crate`), the maitre d's desk, waiters' stations (ground).

### 12. The Engine Room and ECR (L0-L1) - L3
- **What:** two engine rooms (x 64-140), each with two fuel-cell gensets (14 × 7 m blocks, 6 m tall), steel catwalks at
  L1 level, ladders and pipes in colour codes. The **Engine Control Room** (x 126-140, y 62-76, L1) overlooks engine room
  B through its windows and holds **the power switch** (section 7). The **chief engineer's office** (x 126-138, y 44-54)
  has his locker: 25 % a **Receiver Coil**. The **Kennel** of dog pack R1 is a charging bay at x 92-100.
- **Sightlines:** 40 m down each engine room; down from the catwalks onto the floor. The gensets block the middle.
- **Cover:** gensets, pumps, pipe runs (bullets pass at the thin ones), switchboard cabinets.
- **Loot:** tool lockers (`crate`), the ECR's ammo locker (`ammo_box`), spare-part racks (ground).
- **In and out:** stair B (L0-L10), the Spine through the WT doors at x 104 and 140, the pod rooms aft (WT door at x 64).

### 13. The Crew Spine (L1, z -3.5) - L2
- **What:** the crew's own main street, 4 m wide and 246 m long (x 44-290), with stores off both sides: the pump room's
  stair, the crew bar and laundry, provisions, cold stores, the garbage room, the bow thruster room and the chain locker.
  **Six watertight doors** cross it at the bulkheads (section 7). It **jogs 2 m at every WT door**, so no straight line
  is longer than one compartment (34-40 m).
- **Floods from the bow** (section 7): wading in the forward compartments early, over the head late.
- **Loot:** provisions (`crate`), cold stores (ground), the crew bar, crew lockers (duffels).
- **In and out:** stairs B, D, E, F; the engine rooms; the stage stair up to the theatre's trap room.

### 14. The Citadel (L1, x 185-201) - L4
- **What:** the ship's anti-piracy safe room: a steel box with a vault door, where the crew would shelter if boarded. It
  holds the **armoury** (two `weapon_case`, a `secure_box`) and STEWARD's core (a campaign objective).
- **Locked:** the door opens with the **Master Key** (the boss carries it) or the **Citadel Key** (10 % at the purser's
  desk, 10 % in the captain's quarters). Keys are 1 × 1 items, as `INVENTORY.md` keeps them.
- **It is in compartment C3**, which floods from about 12:00: a frame looting it late wades.

### 15. The Funnel Uplink (z 37) - extract X4
- **What:** the ship's satellite dish on a platform cantilevered off the funnel's forward face (x 102-107), 37 m up,
  rigged as a receiver. Reached by the stair inside the funnel casing (one 1.6 m stair: a choke) or by a 5 m jet from
  the slide tower's top.
- **The highest perch on the ship** with the slide tower. It sees the whole pool deck, the zipline and the forward sun
  deck (120 m). Open on every side.

### 16. The Forecastle (L3, z 6.0) - L2
- **What:** the mooring deck under the helipad: anchor windlasses, chain pipes, mooring winches, rope bins; dim and
  cluttered, open to the sea at the forepeak. The hatch stair up to the helipad.
- **Cover:** windlasses (1.6 m), winches, bitts (0.8 m). Short sightlines.
- **Spawn P6** is on the open forepeak.

## 6. Movement routes

All numbers from `game/assets/data/movement.ron`: sprint 7.0 m/s, jog 4.8; a slide from a sprint peaks at 10 m/s and
runs about 11.6 m on the flat; jump 1.0 m; mantle up to 2.2 m above the feet; jetpack rise (jump plus full jet) 5.65 m
Light, 5.25 Medium, 4.65 Heavy, horizontal cap 7 m/s, 1.6 s of fuel; ziplines 11 m/s on the flat (8-13); fall damage
free to 7 m, then 12 HP a metre to the legs.

### Routes along the ship

| Route | Length | Sprint time | Character |
|---|---|---|---|
| L5 cabin corridor, stern lobby A to F | 183 m, 5 segments | about 30 s | Loud (sprint noise 28 m) but hidden; fire doors and jogs every 36 m |
| L5 balcony line | 216 m | about 45 s (vaults every 3.2 m: slow) | Quiet, outside, exposed to the bridge wings and the sea side |
| L3 promenade | 2 runs of 64-80 m | about 25 s with the sea bay | Outside, overlooked by the balconies and the bridge wings |
| L1 Spine | 246 m | about 40 s with the WT doors open | Hidden, wet forward, gated by WT doors |
| L9 pool deck | 120 m | about 20 s | Open, fast, overlooked from four perches |
| Skyline zipline (tower 38 m to the forward sun deck mast 33.5 m) | 118 m | about 11 s | Fast, exposed, loud (zipline noise 30 m) |

### Vertical routes

| Route | Rise | How | Check |
|---|---|---|---|
| Stair towers A, B, D, E, F | per deck | stairs; about 1.5 s a deck at a run | - |
| Glass lifts | L2 to L9 (23.6 m) | ride (section 7) | Players on a scripted mover ride it (`CollisionWorld::carry`) |
| Atrium ring to ring | 3.2-3.6 m | jet from the ring's floor to the parapet above (rail top 4.3-4.7 m above), then mantle | Heavy rise 4.65 m; mantle reaches 2.2 m above the feet, so the feet need 2.1-2.5 m: every class |
| **Stern terraces** L3 to L9 | 6 steps of 3.2-3.5 m, each 3 m back | jet and mantle, step by step | As above. Six jets in a row need the fuel to regenerate (1.0 s delay, 3.2 s to full): about 25 s for the whole face |
| Promenade to tender platform | -3.6 m | drop | Free |
| Tender platform to promenade | +3.6 m (rail at 4.7 m) | jet and mantle | Every class |
| Balcony (L5) to lifeboat roof | -3.0 m, 1-4 m out | step off | Free |
| Bridge wing to helipad | -9.6 m | outside stairs, or drop | Drop costs 31 HP to the legs without a jet brake |
| Slide tower top to funnel uplink | 5 m gap, -1 m | jet | Horizontal 7 m/s for about 1 s: 7 m reach; easy |
| Funnel uplink to slide tower top | 5 m gap, +1 m | jet | Rise needs about 1.5 m including the 0.5 m rail: every class |
| Skyline zipline: drop off mid-ride | 4-11 m drops | detach (`detach_keep_frac` 0.7) | Onto the Lantern's dome (about 6 m: free) or the pool deck (up to 11 m: 48 HP) |
| Stage lift (trap room to stage) | -0.4 to 3.4 (to 6.4 in the show) | ride, or jump into the well | - |

### The slides (water rides as ziplines)

The slides are zipline paths through the existing zipline system (the rider sits in the flume instead of hanging).
Each is one way, top to bottom.

| Slide | From | To | Path | Time |
|---|---|---|---|---|
| **Plunge** | tower top (118, 60, 38) | Lagoon Pool (135, 60, 26.2) | 21 m, steep | about 2 s (13 m/s cap) |
| **Corkscrew** | tower top (122, 55, 37) | Main Pool (198, 52, 26.2) | about 110 m, out over the starboard side (to y 34.5) and back | about 9 s |
| **Skyline** (a zipline, the ship's own attraction) | tower top (124, 64, 38) | forward sun deck mast (236, 66, 33.5) | 118 m | about 11 s |

The Corkscrew needs a curved zipline path (a polyline). If the zipline code only does straight lines, it is three
straight legs with short hops between (a code question for the build, section 17).

### How the list works with movement

**The decision (proposed): the sim keeps the ship level; the world tilts around it.** All collision stays as it is
(axis-aligned brushes and ramps, the `CollisionWorld` the yard crane uses). The list is three things:

1. **What you see:** the renderer turns the sea plane, the sky, the sun, the reef and the distant islands about the
   ship's roll axis (along x, at y 60, z -9) by the list angle. From inside the ship the horizon leans; from the deck the
   sea climbs one side. Things that hang (the opal mobile, lamp cords, the lifeboats' falls) hang world-down, and water
   surfaces (pools, floods) lie world-level: all lean against the decks.
2. **What you feel (a small drift):** on the ship, moving toward the low side (south) is a little faster and toward
   the high side a little slower: the run speed is scaled by `1 ± 0.0125 × list_deg` along y (±10 % at 8 deg). In the
   air a frame drifts south at `0.16 × list_deg` m/s² (1.3 m/s² at 8 deg), so long jets across gaps drift. Both in
   data. Slides drift too.
3. **What rolls:** throwables get the true tilted gravity, so a grenade dropped on a deck rolls south, and the lurches
   (section 7) slide some props.

Why not tilt the floors for real: every brush would turn by the list angle and change every tick. Brushes are plane
sets, so tilted boxes are possible, but the ramps are built for ±x / ±z rises, the world grid would rebuild, and a
listing ship is hundreds of brushes. The drift gives the feel of an 8 deg floor (a real 8 deg slope is easy to walk
anyway: `max_slope_deg` is 46) at no collision cost, and the movement prediction stays exact because the list is a
known function of time on both host and client.

**Comfort:** a 3-8 deg lean of the horizon is mild, but a setting **KEEP HORIZON LEVEL** (off by default) turns the
visual tilt off for one player; the drift and the water stay.

## 7. Moving and interactable objectives

Two kinds, as the harbour already has:
- **Scripted movers** whose pose is a pure function of a clock (`Level::pose_scripted`, `CollisionWorld::set_scripted`):
  the host and every client agree without sending anything. Players standing on one ride it.
- **Switches with state**, owned by the host like the doors in `interact.rs` (`DoorState`): the power switch, the WT
  doors, the lifeboats' launches. The host sends their changes.

One small new message, the **ship state**, carries the rest at 2 Hz (about 60 bytes): the list and tide (derived, but
sent to stay safe), the seven compartment levels, the power mode and since when, the HOTEL clock, the pump-seconds,
the WT doors' bits, the lifeboats' launch ticks, the vault. Clients interpolate it.

### 7.1 The list and the tide (the clock of the whole map)

| | |
|---|---|
| **Trigger** | The raid's start. Every raid starts at low tide with the ship at 3.0 deg. |
| **Curve** | `list = 3.0 + 3.5 × (t / 25 min)^1.3 + 0.5 per lurch passed`; lurches at **8:00, 15:00, 21:00**. At 25:00: **8.0 deg**. The tide rises 1.0 m over the raid. |
| **Pumps** | While the power is on PUMPS, the base part grows at half rate (the lurches stay). A raid on PUMPS the whole time ends at 6.25 deg. |
| **A lurch** | +0.5 deg over 1.5 s: a deep groan, a camera shake (respects the shake setting), a 2 m/s push south for 0.5 s, loose things slide, the pools slosh over. Never throws anyone overboard: every open edge has a 1.1 m rail, and the push is short. |
| **What it changes** | The sea's height at the hull (below), the pools, the sliding props, which lifeboats work, where the tender lands, the drift. |
| **Data** | `opaline_reef.ron` `list` and `tide` (section 15). A test checks the curve's values at 0, 8, 13, 15, 21 and 25 min. |

The sea at the hull, in the ship frame: `z = tide + (60 - y) × tan(list)`.

| Time | List | Sea at the starboard side (y 42) | Sea at the port side (y 78) | What happens |
|---|---|---|---|---|
| 0:00 | 3.0 | +0.94 | -0.94 | Starboard pontoon 1.5 m above the water |
| 8:00 | 4.3 | +1.67 | -1.03 | First lurch |
| about 13:00 | 5.0 | +2.09 | -1.05 | **Port lifeboats jam** against the hull |
| 15:00 | 5.8 | +2.43 | -1.23 | Second lurch: **the starboard pontoon goes awash** (it is at 2.4) and the sea runs in through the shell door |
| 21:00 | 7.3 | +3.14 | -1.46 | Third lurch |
| 25:00 | 8.0 | +3.53 | -1.53 | **The lobby's starboard half is flooded to the atrium's edge** (1.1 m deep at the hull wall, dry at y 50) |

The section's chart (`section.png`) draws this.

### 7.2 Flooding and the watertight doors (L0-L2)

| | |
|---|---|
| **Trigger** | The breach: the reef holed compartments C1 and C2 (x 210-304) at the bilge. The rock half plugs it; water seeps in at a rate that grows with the head (the sea outside against the level inside). |
| **Model** | Each compartment C1-C7 has one water level. Its surface lies world-level, so in the ship frame it is a plane deeper on the starboard side, like the sea. Water flows between neighbours through an **open** WT door at a rate with the square root of the head above the sill. PUMPS drains C3-C7 at 4 mm/s. The starboard shell door lets the sea into the lobby once the sea is above 2.4 m. |
| **Default targets** (all doors open, HOTEL) | C1 wading at 0:00, chest-deep 6:00, over the head 12:00. C2 wading 6:00, over the head 18:00. C3 (the Citadel) wading 12:00, chest-deep 20:00. C4 wading 18:00. C5-C7 dry. A test checks these. |
| **Closing the doors** | With the door at x 210 shut, C1 and C2 rise faster and C3-C7 stay dry. Opening a door against a head of water releases a **surge**: 3 s of a 3 m/s push along the Spine as the levels even out. |
| **Water and frames** | Depth from the frame's feet: below 0.3 m, splashes (noise 18 m, like a jog); 0.3-1.0 m, **wading**: speed × 0.6, no sprint or slide; 1.0-1.6 m, **chest-deep**: × 0.4, no jet take-off; over 1.6 m (the head under), **shorting**: after 3 s, 6 HP/s to the torso and a fizzing screen. Frames don't drown, they short out. Water stops bullets after 1 m. Robots: dogs avoid water over 0.6 m and path round; drones fly over. |

**The watertight doors** (six on the Spine at x 64, 104, 140, 176, 210, 248, and two on L0 at x 64 and 104): sliding
steel doors with yellow-black edges.

| | |
|---|---|
| **The door board** (the bridge) | A player holds F for 2 s on CLOSE ALL or OPEN ALL. CLOSE ALL: 10 s of alarm bells and strobes on L0-L1, then every WT door slides shut over 8 s. A door stops where it would cut into a frame and pushes it out to the side it came from, like the crane's box: it never traps anyone. Cooldown 90 s. |
| **The local lever** (each side of each door) | Hold F: the door opens over 3 s and stays open while held; it closes 4 s after the lever is let go. So one frame holds the door while the others pass, which is how real WT doors work. It works whatever the board says. |
| **Robots** | Dogs cannot open WT doors. Closing them cuts the dog pack in the Spine off from half the ship: a PvE tool. |
| **Data** | `opaline_reef.ron` `wt_doors`, `wt_rules`. New code: `DoorMotion::Slide` and hold-to-open in `interact.rs`. |

### 7.3 The power switch (the ECR, L1)

The ship's switchboard decides where the power plant's output goes. One lever, three positions.

| Mode | Lifts, show, vault | Interior lights | Pumps | Bollard turrets | Helipad warm-up | Funnel uplink |
|---|---|---|---|---|---|---|
| **HOTEL** (start) | run (the HOTEL clock runs) | full | off | armed | 60 s | off |
| **PUMPS** | stop where they are | emergency: amber strips, the atrium lit by its dome | drain C3-C7; the list grows at half rate | armed | 60 s | off |
| **BEAM** | stop where they are | emergency | off | **offline** | **20 s** | **on** (needs the coil) |

| | |
|---|---|
| **Trigger** | Hold F for 6 s at the switchboard (taking damage cancels it). Cooldown 45 s. The whole ship hears it: a PA chime, the lights changing, the lifts groaning to a stop. |
| **What it changes** | Everything above. It makes the ECR a fought-over room: frames heading for the helipad want BEAM, frames looting the lower decks want PUMPS, the boss wants HOTEL (section 9). |
| **The HOTEL clock** | A second clock that only runs while the mode is HOTEL. The lifts, the theatre's show and the vault's time lock run on it, so they stay pure functions of a clock the host sends. |
| **Data** | `opaline_reef.ron` `power`. |

### 7.4 The glass lifts (the atrium)

| | |
|---|---|
| **Cars** | Four, 2.6 × 2.6 m, glass above a 1.1 m solid rail (bullets pass the glass), on the void's long sides at x 151 and 164. |
| **Cycle** | 2.4 m/s. Up from L2 stopping 5 s at L3, L4, L5 and L8, 8 s at L9 (the Lantern); express down; 8 s at L2. About 60 s a loop. The cars are offset by 15 s, so one car is at some stop every few seconds. |
| **Trigger and state** | Pure function of the HOTEL clock. Off HOTEL, they stop where they are, even between decks: a stopped car becomes a fixed platform in the void (jet onto it, or off it onto a ring). |
| **What it changes** | The fastest way up the ship (L2 to L9 in about 30 s with stops), and the most exposed: a rider is in a glass box in the middle of the atrium. The car's roof is a platform too: frames jump onto it from a ring as it passes. |
| **Data** | `opaline_reef.ron` `lifts`. |

### 7.5 The theatre's show

| | |
|---|---|
| **Cycle** | On the HOTEL clock: the first show at 1:30, then every 5:00, 100 s long. |
| **What moves** | House lights down, music, follow spots sweeping set patterns (looking into one whites out the view for a moment). The **four fly flats** (14 × 7 m painted walls) fly in one by one onto the stage and out again, so the stage's cover changes every 20 s. The **stage lift** (8 × 8 m) sinks to the trap room (-0.4), then rises to 3 m above the stage for the finale, and settles. |
| **What it changes** | The stage becomes a fort with walls that come and go; the trap room route opens and closes with the lift; the show's noise (music) masks footsteps in the theatre. **With 30 % chance the boss enters on the lift** in the first show. |
| **Data** | `opaline_reef.ron` `theatre`. |

### 7.6 The lifeboats (extract X2)

| | |
|---|---|
| **Which** | 12 davits; each raid, 2-3 per side hold a working boat (random, a green lamp). |
| **Launch** | Hold F 5 s at the davit's winch house. The boat lowers to the promenade's rail (10 s), opens its hatches for 25 s (board), lowers to the water (20 s), then motors straight out (25 s) and leaves the bounds: every frame aboard extracts. About 85 s from the lever to the extract. Four frames per boat. One launch per boat per raid. |
| **The list** | Port (high side) boats **jam against the hull from 5.0 deg** (about 13:00; about 16:30 on PUMPS): the winch refuses. Starboard boats work all raid. |
| **Noise** | The winch and the boat's siren carry 60 m; the boat's lowering is in sight of both decks above and the bridge wing. |
| **Movers** | The boat's pose is a function of (tick - launch tick): host-sent once, then pure. Frames aboard ride it. |
| **Data** | `opaline_reef.ron` `lifeboats`. |

### 7.7 The tender (extract X3)

| | |
|---|---|
| **Timetable** | Pure tick. Arrives at 2:30, 7:30, 12:30, 17:30 and 22:30, waits 45 s, leaves. Out of the bounds 20 s later: every frame aboard extracts. Eight frames. |
| **Which side** | The starboard pontoon while it is above the water (until about 15:00); after that the **port landings** (the lowest landing at -0.6 sits 0.3-0.9 m above the water). The side is decided from the sea's height, which is known to every client. |
| **What it changes** | A hard, loud deadline every 5 minutes, at the bottom of a well overlooked by three decks. |
| **Data** | `opaline_reef.ron` `tender`. |

### 7.8 The sliding props

Big props that move to a new spot at each lurch, as a function of the list: so the cover changes three times a raid.

| Prop | From | To | When |
|---|---|---|---|
| The grand piano (atrium floor) | (162, 62) | (162, 54) against the south kiosks | 8:00 halfway, 15:00 all the way |
| A row of six loungers (pool deck) | the north side | piled against the south planters | each lurch |
| The pool bar's drinks cart and two bell carts (L2, L5) | middle of the room | the south wall | 8:00 |
| A slot machine row's end (casino) | standing | toppled (a 0.8 m wall instead of 1.6) | 15:00 |

All scripted movers; they push frames aside, never crush.

### 7.9 The casino vault

Opens on the HOTEL clock at **7:00 and 17:00 for 90 s**, or at any time with the Master Key. A bell rings in the
casino 10 s before. Then the door swings shut again (it pushes frames out). One of the map's two L4 hot spots.

## 8. Extracts

Every player sees all four. None of them is free: each costs time, noise, a key or a deadline.

| Extract | Where | Kind | Condition | Countdown | Capacity | What makes it contested |
|---|---|---|---|---|---|---|
| **X1 Helipad Beam** | the helipad's ring, (282, 60, 13) | always, powered | Activate at the console (hold F 2 s). Warm-up **60 s** (HOTEL, PUMPS) or **20 s** (BEAM). Then the pad is live for 30 s: stand 5 s inside the 4 m ring to beam up. Cooldown 120 s. | 60-65 s, or 25 s on BEAM | anyone in the ring | A column of light grows over the bow and a hum carries 150 m: the whole top of the ship knows. The bridge (and the boss) looks down on the pad; two turrets guard it until BEAM takes their power. **The live column blocks sight like smoke** (bullets pass), so frames inside are hidden but not safe. |
| **X2 Lifeboat** | the working davits, L3 outside | conditional | A working boat; on the port side only below 5 deg | about 85 s | 4 a boat | Loud and slow; the boat hangs in sight of the balconies and the bridge wing while it lowers. |
| **X3 Tender** | the tender platforms, L2 | timed | Aboard when it casts off (2:30, 7:30, 12:30, 17:30, 22:30) | wait for it; 20 s run out | 8 | A deadline everyone can read, in a well overlooked from three decks. Late in the raid it moves to the port side. |
| **X4 Funnel Uplink** | the funnel platform, (104.5, 60, 37) | key | A **Receiver Coil** in the inventory, and the power on **BEAM**. Insert the coil (hold F 3 s); warm-up 20 s; live 20 s; stand in the 3 m ring 4 s. **One use**: the coil burns out. | 24 s | up to 4 | The highest, most exposed spot on the ship. Its condition needs the ECR (BEAM) and a coil (the boss, the chief engineer's locker 25 %, the captain's safe 10 %). |

Extract numbers go in `rules.ron` (extract kinds) and `opaline_reef.ron` (the ship's parts).

## 9. Spawns

### Players: drop pods

Players arrive by drop pod (DIRECTION_LOG 40, 43), onto open decks only. A pod's shell stays where it lands, as 2 m
cover. Six zones, two pods each (12 points for up to 10 players); a squad shares a zone; solos get their own.

| Zone | Where | Nearest extract (sprint) | To the atrium |
|---|---|---|---|
| P1 Stern | the stern sun terrace, L3 (x 41-46) | X2 port boats, about 15 s | about 25 s |
| P2 Aft Sun Deck | L9 (x 60-80) | X4 (needs a coil), about 12 s; X1 about 50 s | about 15 s |
| P3 Forward Sun Deck | L10 (x 224-252) | X1 via stair F and the bridge, about 25 s | about 20 s |
| P4 Port Promenade aft | L3 (x 66-86, y 74-78) | X2 port boats, about 10 s | about 12 s |
| P5 Starboard Promenade fwd | L3 (x 218-246, y 42-46) | X2 starboard boats, about 5 s; X1 about 40 s | about 12 s |
| P6 Forepeak | L3 (x 293-302) | X1 up the hatch, about 10 s | about 25 s |

Spawns only happen at the raid's start, so a spawn near an extract is no trap (Landfall Valley's rule). The zones are
spread so no two see each other: the superstructure stands between the stern, the sun decks and the bow.

### AI players (rogue frames)

Bot frames (`bot.rs`): three at the start in the unused player zones, then **two more drop at 6:00 onto the pool deck
and two at 14:00 onto the promenades**. They loot, fight and head for X1 or the tender. The late drops keep the end of
a raid from going quiet.

### Robot groups (the ship's security, run by STEWARD)

Proposed names and roles for `ENEMIES.md`; the generic types are the user's (dog, drone, turret, heavy walker).

| Group | Type | Count | Home (spawn) | Patrol and behaviour |
|---|---|---|---|---|
| **R1** | Deck Dogs (quadruped) | 3 | the Kennel in engine room A (L1, x 92-100) | Patrol the Spine and the engine rooms' catwalks; avoid water over 0.6 m; cannot open WT doors |
| **R2** | Deck Dogs | 3 | housekeeping by stair D (L5) | Patrol the cabin corridors from lobby to lobby; react to sprinting (noise) |
| **R3** | Deck Dogs | 3 | the guest services back office (L2) | Patrol the Grand Lobby, the galley and the theatre's lobby |
| **G1** | Gull drones | 2 | the pool bar's roof (L9) | Orbit the Lantern and the slide tower (radius 13 m); stun-zap; mark targets for others |
| **G2** | Gull drones | 2 | the atrium's dome | Spiral up and down the atrium's void, L2 to L9 |
| **Turrets** | Bollard anti-piracy turrets (fixed) | 6 | the bridge wings (2), the helipad's aft corners (2), the purser's desk (1), the casino cage (1) | Armed on HOTEL and PUMPS, offline on BEAM; an EMP stuns one for its duration |

About 19 robots plus the boss's three. In PvE missions, the counts come from the mission.

### The boss: THE COMMODORE

| | |
|---|---|
| **What** | The ship's anti-piracy security frame: a heavy bipedal walker about 3.2 m tall, built to hold the Citadel against boarders, in STEWARD's livery (navy and white with gold trim). On its back, a small stack like a funnel (its cooling): the weak spot (double damage). Original design: it reads as "a ship's officer made of a gun turret", with a peaked cap-like sensor head. |
| **Weapons** | A twin deck autogun (bursts), and a **horn**: a 15 m cone that staggers frames, distorts the screen and fills the HUD with noise for 3 s (a 2060s acoustic anti-piracy device, made a weapon). |
| **Chance** | 35 % of extraction raids; always in the boss mission. |
| **Spawn** | The bridge (70 %), or the theatre stage, making its entrance on the stage lift in the first show (30 %). |
| **Guards** | Two **Bosuns** (heavy Deck Dogs with a shield plate on the front: flank them) and one **Lookout** drone (a spotter that marks frames it sees for the Commodore; kill it first). |
| **Patrol: the Captain's Rounds** | A 6-minute loop on the HOTEL clock: the bridge, down the wing stairs to the helipad, in by the pad door, down stair F to the theatre's stage, through the stalls to the Grand Lobby, the purser's desk, up a lift to L8, back to the bridge. It stops at each for 30 s. |
| **Behaviour** | **It keeps the ship's power on HOTEL.** When anyone switches to PUMPS or BEAM, it breaks off its rounds and walks to the ECR (by lift and stair B, about 70-90 s) to put it back, fighting whoever is there. So switching the power baits the boss: a way to lure it off the bridge, or a trap for a careless looter. |
| **Phases** | Above 60 %: fights from cover, horn at close range. **Below 60 %: the general alarm** (seven short blasts and one long): it closes every WT door and every fire door, wakes every turret within 40 m, and calls the nearest Gull pair. **Below 25 %: "goes down with the ship"**: it anchors its legs, its back plates open (the weak spot grows), it fires without moving until destroyed. |
| **Drops** | The **Master Key** (the Citadel, the vault), the **Receiver Coil** (100 %), a `secure_box`-tier roll on its body, its autogun's parts (a later item). |

## 10. Loot

| Where | Tier | Boxes (existing `loot_boxes.ron` types and the new ones, section 11) |
|---|---|---|
| The Citadel (armoury) | L4 | 2 `weapon_case`, 1 `secure_box` (locked) |
| The casino's Cage Vault | L4 | 3 `cage_vault` (timed or the Master Key) |
| The captain's quarters | L4 | 1 `secure_box` (captain's safe; 10 % coil, 10 % Citadel Key), 1 `duffel` |
| The bridge's security locker | L3-L4 | 1 `weapon_case`, 1 `ammo_box` |
| The jeweller (Arcade) | L4 | 1 `secure_box` |
| Engine room and ECR | L3 | 2 `crate`, 1 `ammo_box`; the chief engineer's locker (`crate` + 25 % coil) |
| The Arcade's shops | L3 | `medical_box` (pharmacy), `weapon_case` (electronics), 2 `duffel` (stock rooms) |
| The theatre | L3 | 3 `duffel` (costume trunks), `ammo_box`, `crate` |
| The atrium and Grand Lobby | L2-L3 | 4 `bell_cart`, a `crate` at the purser's desk, ground loot |
| The cabin deck | L2-L3 | 25 `cabin_safe`, 10 `duffel` (suitcases), 6 `bell_cart`, 2 `medical_box` |
| The medical centre | L3 | 2 `medical_box`, 1 `crate` |
| The Spine and its stores | L2 | 4 `crate`, ground loot, crew lockers (`duffel`) |
| The dining room and galley | L2 | 2 `crate`, ground loot |
| The pool deck and sun decks | L1-L2 | ground loot (`ground`), the lifeguard tower's `medical_box`, the slide tower top's `weapon_case` (L3) |
| The lifeboats | L2 | a `lifeboat_locker` in each working boat; spilled lockers (`ground`) at empty davits |
| The helipad | L2 | 1 `crate` |
| The forecastle | L2 | 1 `crate`, 1 `ammo_box` |

Loot placement follows DIRECTION_LOG 47 ("loot has to make sense"): safes in wardrobes, suitcases on beds, medical
boxes in the medical centre, guns in the armoury, ammunition with the security posts.

## 11. Map-specific containers

Four new box types for `loot_boxes.ron`, in its ticket format. Odds are placeholders, like every other box.

| Box | Look | Size (m) and grid | Where | Bag and what it holds |
|---|---|---|---|---|
| **CABIN SAFE** (`cabin_safe`) | A small steel safe set in a wardrobe shelf: cream door, a round keypad, one amber light. Opens with a beep and a clunk. | 0.45 × 0.35 × 0.40; grid 3 × 2 | 25 on the cabin deck | 2 tickets, pulls 1-2: `"safe"` (types Core 3, Attachment 2, Meds 2, Ammo 1; raise rare 0.10, epic 0.05). Passengers kept their valuables here: small and good. |
| **BELL CART** (`bell_cart`) | A brass luggage cart with a curved top bar, three or four hard-shell suitcases in the ship's pastel colours and a garment bag. | 1.2 × 0.7 × 1.9; grid 6 × 4 | 10 in the lobby, corridors, tender platforms | 6 tickets, pulls 2-5: `("plain", 4), ("luggage", 2)`, where `"luggage"` is types Gear 4 (rigs and backpacks: the evacuees' own), Meds 2, Ammo 1, Throwable 1. The map's main source of bags and rigs. |
| **CAGE VAULT** (`cage_vault`) | A bank of brushed-steel deposit drawers behind the casino's round vault door; each bank is one container. Gold-lit inside. | a wall, 2.4 × 0.6 × 2.2 each; grid 4 × 3 | 3 in the casino's vault | 3 tickets, pulls 2-3: `("secure", 3)`, as the `secure_box`. The highest tier on the map; opens twice a raid or with the Master Key. |
| **LIFEBOAT LOCKER** (`lifeboat_locker`) | A safety-orange fibreglass locker under a lifeboat's thwart, white stencil-free lid with a reflective strip. | 0.9 × 0.5 × 0.5; grid 4 × 2 | one in each working lifeboat (5-6 a raid) | 3 tickets, pulls 2-3: `("meds", 2), ("flare", 1)`, where `"flare"` is types Throwable 2 (smokes as flares), Ammo 1. The survival kit: a frame that launches a boat gets a heal for the ride. |

Props for them are new, in the ink-and-cel kit (section 14).

## 12. PvE campaign hooks (proposals for `CAMPAIGN.md`)

| Mission | Brief | Objectives | Enemies | Extract |
|---|---|---|---|---|
| **1. The Manifest** (the map's story mission) | Find out where the 4,112 passengers went. | Download the passenger manifest at the purser's desk (hold 20 s while R3 and the lobby turret wake); climb to the bridge and pull the voyage recorder; read STEWARD's last log entry. | Dogs R2, R3; the Gulls; turrets; no boss | The tender (the next one after the recorder) |
| **2. Keep Her on the Reef** (a defence mission) | The rising tide will float the holed ship off the reef and sink her with the archive cores still in her forward stores. | Switch the power to PUMPS and hold the ECR for 4 minutes while the Spine floods; close the WT doors at the right time to keep C3 dry; carry three archive cores (heavy, two hands) from the cold stores (C2, wading) up to the helipad. | Waves of Deck Dogs through the Spine (they cannot open WT doors, so the doors are the players' tool); Gulls down stair B | X1, warmed on BEAM after the pumping |
| **3. The Captain's Table** (the boss mission) | STEWARD's security frame holds the ship's master key and its secrets. | Bait the Commodore off the bridge by switching the power; fight it in the ECR, the theatre or the lobby; take the Master Key; open the Citadel and STEWARD's core; extract by the funnel uplink with the Commodore's coil. | The Commodore, two Bosuns, a Lookout; turrets | X4 (coil and BEAM) |

Mission 1's answer (the mysterious receiver) should hand the player to another map; mission 3's STEWARD core could
point at the underwater city or the tether, wherever the campaign wants the trail to lead. `CAMPAIGN.md` chapter 5
(second pass, 2026-12-07) uses all three missions: the hidden receiver is in the Citadel, and its route log leads
under the sea, to the underwater city's LANTERN REEF and the hidden habitat below it. The card name proposed there is
**OPALINE** (two "REEF" maps on one moon would read alike), and the atrium's glass top "the Opal Dome" (LANTERN REEF
is the user's pick); see `design/systems/CANON.md`.

## 13. How it plays in PvP extraction

**The arc of a raid (25 minutes, 10 players):**

1. **0:00-5:00, the loot sprint.** Pods land on the open decks. Most players dive inside for the cabins (safes, bags),
   the Arcade and the lobby. The first tender at 2:30 is for the frame who wants to leave early with little.
2. **5:00-13:00, the hot spots.** The AI drop at 6:00 stirs up the pool deck. The vault opens at 7:00 and the casino
   becomes the fight of the raid. The first lurch at 8:00 moves the piano and the loungers mid-fight. The theatre's
   show every five minutes covers footsteps. The port lifeboats are the easy way out, until they jam at about 13:00.
3. **13:00-25:00, the ship turns on you.** The starboard pontoon goes under at 15:00 and the lobby fills. The lower
   decks are deep. The tender moves to the port landings. The second AI drop at 14:00 hits the promenades. Now the
   fights are over the ECR (BEAM for a fast helipad, PUMPS for the lower decks), the helipad and the remaining boats.
   The boss, if it is here, keeps walking into the ECR to put the power back.

**Fights the map makes:** corridor CQB on the cabin deck (shotguns, SMGs), ring-to-ring duels in the atrium (rifles),
the long top-deck line between the slide tower, the funnel and the forward sun deck (DMRs), the bridge against the
helipad, the well of the tender platforms, and the ECR's power fights.

**Quiet players have routes:** the balcony line, the Spine behind closed WT doors, the stern terraces, the trap room
under the stage, the card room on L4. **Loud players have routes:** the lifts, the slides, the zipline.

**Reading a ship from inside:** the list tells the time; the power tells you what someone else did; the lights tell
you the power; the hum over the bow tells you someone is leaving.

## 14. Art direction: ink and cel

The harbour's style (DIRECTION_LOG 48): flat bright colour per surface, a cel shader with banded light, black ink
outlines, faces turned different ways differing in shade (DIRECTION_LOG 47), a calm saturated environment; **the
players stand out**. Built in code like Harbour Yard (`kit.rs` style roles, art drawn inside each collision box, a test
that checks it), with no textures.

**Time of day:** late morning, high sun, a few trade-wind clouds with ink outlines, the lagoon turquoise and clear over
the reef. The planet hangs large and pale in the north-western sky. Bright daylight on deck; inside, each space has
its own light colour (warm lobby, green casino, plum theatre, cool crew decks).

**Palette** (sRGB; reuses Harbour Yard's paints where it can):

| Surface | Colour | Note |
|---|---|---|
| Hull above the waterline, superstructure | opal white (240, 238, 232) | `ShipWhite` |
| Hull below the line | sea-glass teal (60, 150, 140) | calmer than the characters' teal accent |
| Boot-top band, the funnel's fin | soft coral (220, 118, 96) | calmer than `SignCoral` |
| Livery stripe and trim | pale gold (236, 200, 104) | |
| Decks | teak (200, 156, 100) | `Wood`, with ink lines between planks every 0.15 m only near the camera |
| Pools | aqua (92, 200, 210) over a pale tile (210, 236, 236) | |
| Atrium | terrazzo cream (236, 226, 204), brass (224, 176, 76), palm green (58, 120, 80) | the opal mobile in pale lilac (200, 184, 230) and ice blue (150, 196, 224) bands |
| Casino | emerald felt (46, 140, 100), plum carpet (90, 58, 110), gold | |
| Theatre | plum velvet (110, 58, 94), midnight stage (44, 58, 110), gold proscenium | |
| Cabins | sand (232, 214, 168), sea-blue carpet (56, 112, 176), coral cushions | |
| Crew decks | pale grey-green (168, 188, 168), hazard yellow (246, 202, 64) | `LineYellow` |
| Engine rooms | machinery green-grey (110, 140, 128), pipes in colour codes | |
| Lifeboats | safety orange (240, 138, 48) with white canopies | the brightest thing on the hull, on purpose: they are extracts |
| STEWARD's robots | navy (42, 60, 110) and white with gold trim; eye lights in warm red | they must read against the cream and teal ship |

**Landmarks** (one per direction, for orientation): the coral **Corkscrew slide** looping over the starboard side;
the **funnel** with its fin and the dish; the **Lantern** dome in the middle of the pool deck; the **bridge** and the
green helipad at the bow; the **orange lifeboats** along both sides; outside, the **reef** with its white surf line
and the resort atoll to the south.

**Props from `harbour/props.rs` it reuses:** `tree_palm`, `bush_flowering`, `agave`, `hedge`, `planter` (pool deck and
atrium planters), `tree_young` (atrium grates), `bench`, `litter_bin`, `vending`, `life_ring`, `hose_cabinet`,
`tyre_stack` (fenders), `crates`, `pallets`, `drums`, `ibc`, `gas_cage`, `cable_reel`, `genset` (spares), `compressor`,
`hvac` (sun deck and funnel air handlers), `substation` (deck electrical cabinets), `wheelie_bins` (galley waste),
`pallet_jack` (stores), `scissor_lift` (atrium and theatre maintenance), `lashing_cage` (the Spine's stores),
`ev_charger` (the dogs' charging docks), `cones`, `water_barrier`, `rock` (the reef's dry tops). About 26 of the 55.

**New props it needs** (in the same kit, the forklift's standard):
- *Ship parts:* the hull and superstructure kit (deck slab, wall with window bands, balcony bay, rail with a teak cap,
  stair tower, fire door, WT door), the bridge's consoles, the funnel with its fin, the dish, bollards and mooring
  winches, an anchor windlass, chain pipes, the helideck with its net, davits and winch houses, the lifeboat, the
  tender, the stage's flats and lift.
- *Hotel parts:* deck loungers and umbrellas, cabanas, pool edges and ladders, the slide tower and flumes, the
  Lantern's glass frame, glass lift cars, the opal mobile, the grand piano, the purser's desk, kiosks, slot machines,
  card tables, the ring bar, theatre seats in rows, a cabin set (bed, wardrobe, desk, bathroom pod), suitcases, a
  bell cart, a housekeeping cart, shop counters and displays, buffet counters, dining tables.
- *Containers:* the cabin safe, the bell cart, the vault's drawer banks, the lifeboat locker.
- *The beam station:* the receiver ring, shared with the other maps.

## 15. Data (proposed)

A new `game/assets/data/opaline_reef.ron` for the ship's systems; the extracts in `rules.ron`; the boxes in
`loot_boxes.ron`; a card in `maps.ron`; volumes in `interiors.ron`; a merge in `map_perf.ron`. A sketch of the first:

```ron
// The ship's systems (design/maps/cruise_liner/MAP.md). Ship frame: x east, y north, z up, metres.
(
    list: (
        start_deg: 3.0, base_add_deg: 3.5, curve_pow: 1.3, raid_s: 1500.0,
        lurches: [
            (at_s: 480.0, add_deg: 0.5, over_s: 1.5, push_mps: 2.0, push_s: 0.5),
            (at_s: 900.0, add_deg: 0.5, over_s: 1.5, push_mps: 2.0, push_s: 0.5),
            (at_s: 1260.0, add_deg: 0.5, over_s: 1.5, push_mps: 2.0, push_s: 0.5),
        ],
        pumps_rate_mult: 0.5,
        roll_axis: (y: 60.0, z: -9.0),
        drift: (speed_frac_per_deg: 0.0125, air_accel_per_deg: 0.16),
    ),
    tide: (rise_m: 1.0),
    compartments: [
        (id: "C1", x: (248.0, 304.0), floor_m2: 1700.0, start_z: -3.2, breach_k: 0.0040),
        (id: "C2", x: (210.0, 248.0), floor_m2: 1300.0, start_z: -3.6, breach_k: 0.0016),
        (id: "C3", x: (176.0, 210.0), floor_m2: 1150.0, start_z: -3.6),
        // C4-C7 ...
    ],
    water: (wade_m: 0.3, wade_speed: 0.6, chest_m: 1.0, chest_speed: 0.4, short_m: 1.6, short_delay_s: 3.0,
            short_hp_s: 6.0, stops_bullets_m: 1.0),
    wt_doors: [(id: "WT64", x: 64.0, deck: "L1"), (id: "WT104", x: 104.0, deck: "L1"), /* ... */],
    wt_rules: (board_hold_s: 2.0, warn_s: 10.0, close_s: 8.0, open_s: 3.0, release_close_s: 4.0,
               board_cooldown_s: 90.0, flow_k: 0.6, surge_mps: 3.0, surge_s: 3.0),
    power: (start: Hotel, throw_s: 6.0, cooldown_s: 45.0, pump_mps: 0.004,
            helipad_warm_s: (hotel: 60.0, pumps: 60.0, beam: 20.0)),
    lifts: [
        (id: "N1", at: (151.0, 68.7), stops: ["L2", "L3", "L4", "L5", "L8", "L9"], mps: 2.4, dwell_s: 5.0,
         end_dwell_s: 8.0, offset_s: 0.0),
        // N2, S1, S2 at offsets 15, 30, 45 s
    ],
    theatre: (first_s: 90.0, period_s: 300.0, show_s: 100.0, flat_step_s: 20.0, lift_low_z: -0.4, lift_high_z: 6.4),
    lifeboats: (slots_x: [92.0, 106.0, 120.0, 186.0, 200.0, 214.0], working_per_side: (2, 3), hold_s: 5.0,
                to_rail_s: 10.0, board_s: 25.0, to_sea_s: 20.0, run_out_s: 25.0, seats: 4, high_side_jam_deg: 5.0),
    tender: (first_arrive_s: 150.0, period_s: 300.0, dwell_s: 45.0, run_out_s: 20.0, seats: 8,
             starboard_awash_z: 2.3),
    vault: (opens_at_s: [420.0, 1020.0], open_s: 90.0, bell_s: 10.0),
    sliding_props: [(id: "piano", from: (162.0, 62.0), to: (162.0, 54.0), list_deg: (4.0, 5.8))],
)
```

## 16. Performance

The Opaline is mostly interior: the risk is not triangles but **draw calls and overdraw through many rooms**, which is
what made the big maps lag (DIRECTION_LOG 46).

- **Cells:** the ship splits into 7 fire zones × 11 levels. A cell is drawn only if the camera is in it, next to it, or
  sees into it through an opening (the atrium's void, a stair tower's door, the promenade's doors, open decks). Fire
  doors and WT doors are the portals. This needs a small cell-and-portal pass (new code); until then, the 32 m merge
  plus distance culling of interiors more than two decks from the camera.
- **Merge:** a `map_perf.ron` entry with the 32 m cell merge (as Landfall Valley), so each cell is a few meshes per
  paint. The ink-and-cel kit is code-built and textureless, so merges are cheap.
- **Locked cabins have no rooms behind their doors.** About 156 of 196 cabins are a door and nothing else.
- **Budget (proposed):** about 2.5 M triangles loaded, 900 k in a typical view; 2,500 draw calls after the merge at
  most; the sun as the only shadow-casting light; 16 point lights a cell at most, none with shadows; corridors lit by
  emissive strips (the cel bands do the rest).
- **Interiors:** `interiors.ron` volumes for every interior space (about 45), with `occlude_sun` on, so the lobby, the
  casino and the corridors get their own ambient; the atrium's volume opens to the dome.
- **The world tilt** turns the sky, the sun, the sea and the far scenery once a frame: cheap. The sun's direction moves
  5 deg over a raid; the cascades are recomputed every frame anyway.
- **Water:** each flooded compartment and pool is one flat plane (tilted by the list); the harbour's water shader reads
  depth for its shallows and foam lines.
- **Movers:** about 30 scripted brushes (lifts, flats, the stage lift, boats, tender, sliding props), the same order as
  Harbour Front's trucks and cranes.

## 17. Build plan

Each step is playable on its own, as the project's rule says.

| Step | What | Code and data | Done when |
|---|---|---|---|
| 1. Blockout | The decks, stairs, rails, hull shell, rooms as brushes; spawns; extracts as plain always-open zones; no movers | `vetf_sim::maps::opaline_reef`; `maps.ron` card (`modes: ["extraction"]`) | Walk every route; tests: every deck reachable, jet gaps within section 6, no corridor line over 40 m |
| 2. Clock movers | The lifts (on the raw tick at first), the tender, the theatre's flats and lift, the slides and zipline | `maps::scripted_at` for the new map; zipline paths | Ride everything; nothing traps a frame |
| 3. The ship state and the list | List and tide, the drift, the world tilt in the renderer, the sliding props, the lifeboats (a switch), the tender's side, the starboard awash | new `vetf_sim::ship` (engine-free, tested); a `ShipState` message in `vetf_net`; render tilt | Tests: the curve, the jam at 5 deg, the awash time |
| 4. Water and WT doors | Compartments, flood planes, wading and shorting, the door board, `DoorMotion::Slide`, hold-to-open, surges | `ship` module, `movement` (water), `interact` (doors) | Tests: the flood targets of section 7.2; doors never trap |
| 5. Power | The switch, the HOTEL clock, lights, turrets' power, pumps, the helipad's warm-up, the funnel uplink | `ship`, `rules.ron` extracts | The ECR changes the ship |
| 6. Loot | The four new boxes, placements, keys, the vault | `loot_boxes.ron`, the map's loot spots | Loot makes sense where it lies |
| 7. PvE | Dogs, Gulls, turrets, the Commodore and its guards | once `ENEMIES.md` has the base types | The boss's power behaviour works |
| 8. Art | Ink-and-cel kit for the ship, the new props, the palette, `interiors.ron`, `map_perf.ron` | `val_etf::liner` (like `harbour/`) | A test checks every piece in its box |
| 9. Missions | The three campaign missions | the campaign's system | |

**Risks:**
- **Interior size.** Eleven levels of rooms is a lot of modelling. Mitigated by the locked cabins, two sealed decks,
  a repeated cabin module and code-built kit parts.
- **Too many systems in one map.** The list, the water, the doors, the power, lifts, a show, boats and a tender. Each
  is a data switch: if playtests find it noisy, any one turns off without breaking the rest.
- **Falling overboard** may frustrate. Rails everywhere except the jet routes; the helideck net; a playtest question
  whether the sea should let a frame climb back up the port landings instead of killing.
- **Motion comfort** with the leaning horizon (the KEEP HORIZON LEVEL setting).
- **Zipline paths:** the Corkscrew needs curved paths; fallback: three straight legs.
- **Netcode:** water levels and the power are host state. A late joiner needs the ship state at once (it is sent with
  the level).
- **Performance** of a dense interior map before the cell culling exists (step 1 should measure it early).

## 18. Questions for the user

1. **The name:** OPALINE REEF (MS *Opaline*), THE LONG HOLIDAY, or GILT SHOAL?
2. **Grounded on a reef** with a rising tide that lays her over, rather than adrift or moored: agreed?
3. **The list:** the "world tilts, the decks stay level" approach with a drift, from 3 to 8 deg a raid? Should it
   reset every raid (the tide) or carry on from raid to raid (a world that changes over the weeks)?
4. **Water:** frames short out under water (damage), rather than drowning or swimming. Agreed? And should falling
   overboard kill, or let a frame climb back at the port landings?
5. **The power switch** (HOTEL / PUMPS / BEAM): a good centre for the map, or one system too many?
6. **Players:** 10 (today's cap) and 25-minute raids?
7. **The body:** the ocean moon, with the planet in the sky; and the tether on the horizon if the tether map is there?
8. **The boss:** THE COMMODORE at 35 %, baited by the power switch?
9. **The lore hook:** the 4,112 passengers who "disembarked" through an unknown receiver: for the campaign to use, or
   too much?
10. **Modes:** extraction and the PvE missions only, or a TDM cut-out too (the atrium and the casino would make one)?
