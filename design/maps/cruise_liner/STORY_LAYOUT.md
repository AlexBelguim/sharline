# OPALINE: the story layout

**Status: approved by the user, with one change** (DIRECTION_LOG 72; the pass is DIRECTION_LOG 66-69, and it takes in
DIRECTION_LOG 70: this map's own rules, no drop-pod husks, real machinery for height changes). The change: the
frame-upgrade extract is a jammed lifeboat freed with PRY JAW, not the Stores Pad (section 9, items 8-9). Building it is the next step; this pass changed nothing in `game/`. `MAP.md` stays the source for the ship's systems (the list, the power switch, the lifts,
the extracts' numbers); this file says why each thing on the ship is where it is, what stands in the rooms, what you
can see from where, and what goes.

![story plan](story_plan.png)

| File | What it is |
|---|---|
| `story_plan.svg`, `story_plan.png` | The plan, to scale, in `plan.png`'s deck strips: the crew's ship and the passengers' ship, 20 major and 34 small points of interest, the Hush queue, the feeder cable, spawns, extracts, four sniper nests with their cones, lanes with their lengths, what blocks views. |
| `story_before_after.png` | Today's capture (`art/mocks/maps/opaline/capture/pass3/bird.png`) and today's built decks (`blockout.png`) beside the plan. A top-down capture of a ship shows only her roof, so the built decks stand in for it. |
| `src/make_story_plan.py` | Draws both. It holds the small points of interest and the nests, so the table in section 4 and the plan come from one list (`--table` prints it). |

**In one paragraph.** The ship is built right: her decks, rooms, stairs and systems are a liner's. What fails the
user's test is what stands in the rooms and on the decks. Lockers and planters are spaced evenly as cover, the funnel
and the slide tower are plain boxes, there is no crew's ship behind the passengers' ship, the top deck is one 120 m
lane, and nothing says what happened here. This pass keeps every deck, room, stair, mover, spawn and extract, and
changes four things: **(1)** the ship gets her story written into her (the night of the Hush, the grounding, eleven
years of STEWARD's housekeeping, the salvors, the stowaways, the players' own orbit); **(2)** the crew's ship is made
readable (green doors, the galley, the laundry, the stores, the service cores); **(3)** all cover becomes things that
belong, and the list itself places it (everything loose is on the low side); **(4)** the top deck is cut into three
rooms and gets four sniper nests, each a place.

## 1. Research

Principles only; every design here is original (CLAUDE.md).

**Extraction maps.**
- Points of interest sit close together and the space between is filled by small things dropped into the
  environment, so a round always has something near; map layout is tuned by playing it over and over
  ([PC Gamer on Arc Raiders' maps](https://www.pcgamer.com/games/action/huh-arc-raiders-maps-are-heavily-based-on-real-world-locations-spaceport-is-tenerife),
  [Kotaku](https://kotaku.com/arc-raiders-pvpve-extraction-maps-embark-studios-2000639945)). Their maps start from
  real places, and each new one ships with a written backstory for its points of interest
  ([Insider Gaming](https://insider-gaming.com/embark-preview-post-arc-raiders-riven-tides-map/)).
- Tarkov's maps are praised for small hints scattered through a level that teach and tell without words
  ([Vocal](https://Vocal.media/gamers/the-genius-behind-tarkov-s-beginner-friendly-map)); its first level, Factory,
  made the studio's name for environmental detail
  ([GamesRadar](https://www.gamesradar.com/games/fps/we-never-planned-the-game-to-be-for-everyone-escape-from-tarkovs-creator-reflects-on-the-unwavering-vision-that-pioneered-an-fps-genre)).
  Its interior maps are the nearest kin to a ship: shops, service corridors and back rooms behind the public floor.
- Hunt: Showdown builds maps from compounds, each a place, with the ground between kept readable; where players
  stand still (a boss room) the metrics get strict
  ([CRYENGINE interview](https://www.cryengine.com/news/cryengine-forge-making-hunt-showdown),
  [The Gamer](https://www.thegamer.com/hunt-showdown-desalle-map-3-review/)).
- General level design: landmarks seen from many places keep players oriented; cover must read at a glance; long
  range does not belong in tight corridors
  ([Game Developer, first-person level design](https://gamedeveloper.com/design/practical-guide-on-first-person-level-design),
  [Game Developer, hallways](https://gamedeveloper.com/design/making-better-hallways)).

**A real cruise ship.**
- She is two ships. Passengers see lobbies, stairs in banks fore, mid and aft, and corridors of cabins. The crew
  have their own stairs, lifts and corridors, which almost never cross the passengers'
  ([Cruise Critic](https://www.cruisecritic.com/articles/getting-around-on-a-cruise-ship-what-to-expect),
  [cruiseshiptracking](https://www.cruiseshiptracking.com/blog/cruise-ship-below-deck-crew-areas)). A crew main
  street runs most of her length on a low deck and joins the mess, the crew cabins, the provision stores, the
  laundry, the medical centre and the engine spaces; on embarkation day the stores come along it on pallets
  ([Cruise Hive](https://www.cruisehive.com/places-on-a-carnival-cruise-ship-only-crew-members-can-go/15950),
  [Royal Caribbean Blog](https://royalcaribbeanblog.com/2022/10/26/look-the-secret-crew-only-areas-the-worlds-biggest-cruise-ship)).
  The Opaline's Spine is that street.
- Safety rules shape the plan: main vertical fire zones no more than about 40 m long, a stair tower in each as the
  escape route to the boat deck, muster stations beside the stairs, lifts not counted as escape, the engine control
  room as a control station ([UK MCA, means of escape](https://assets.publishing.service.gov.uk/media/5a80f3c6ed915d74e33fd543/Regulation_13_-_Means_of_Escape.pdf),
  [University of Genoa paper](https://iris.unige.it/retrieve/e268c4c8-548e-a6b7-e053-3a05fe0adea1/paper%20ZIGNEGO%20eng%20def%2025.05.2015.pdf)).
  The Opaline's seven zones at 34-40 m and five stair towers already follow this; it is why no corridor runs longer.
- A grounded, listing liner: on the Costa Concordia the boats on the high side could not be launched once the list
  passed about 20 degrees; boats are designed for a 20 degree list
  ([Wikipedia](https://en.wikipedia.org/wiki/Costa_Concordia_disaster),
  [Chalmers thesis](https://odr.chalmers.se/server/api/core/bitstreams/0a71c442-e6f8-45b5-86eb-c50261e59a7e/content)).
  MAP.md's port boats jam at 5 degrees: a game number, kept, and said so here.
- Abandoned liners: the American Star off Fuerteventura was stripped by people who rigged a line out to her and took
  even the porthole frames; the World Discoverer was ransacked for equipment
  ([Soundings](https://soundingsonline.com/features/history/the-shipwreck-of-the-ss-american-star/),
  [Wikipedia](https://www.wikipedia.org/wiki/MS_World_Discoverer)). Salvors come by rope over the low quarter and
  go for what unbolts: this is the Claimants' net and the split radome.

RIMEWELL's pilot (`design/maps/ice_station/STORY_LAYOUT.md`) was not written yet when this was; its plan picture
was, and this plan follows its legend (major and small points, nests with cones, lanes with lengths, "what goes").

## 2. The ship's story

Tied to `design/systems/CAMPAIGN_LORE_BIBLE.md` (sections 5.5, 7, 8) and `CANON.md`. Year numbers are the colony's.

1. **Who built her and why here.** The colony's resort line built the MS *Opaline* in its years of big works
   (about year 110): 264 m, 4,000 passengers, fuel-cell electric. She sailed the lagoon circuit on Lisle, the ocean
   moon: seven atolls, a week, home to the same lagoon. Her stores came aboard at the port landings and went
   forward along the Spine; her passengers came by tender to the starboard pontoon and through the security arch
   into the Grand Lobby.
2. **The night of the Hush (year 128).** CAIRN chartered her to gather the atolls' people. Her boats ran as tenders
   all night; the davits that hang empty are the boats that were never hoisted back (see question 1). 4,112 people
   walked through the arch, were checked off at the purser's desk and photographed at the gangway as on any cruise,
   waited at their muster stations (the theatre, the dining room, the casino), and were then called by station down
   stair D, through a CREW ONLY door propped open with a bell cart, to the **Citadel** and the receiver hidden in it.
   One bag each: the rest is still stacked at the bag drop. The crew went last. Their mess has the list with their
   own names ticked.
3. **The grounding.** STEWARD, the ship's management system, was left with the timetable. It sailed her home and
   put her on the reef at the mouth of her own lagoon, bow first, at low water. It let go the port anchor too late:
   the chain still runs bar-taut to the reef. The rock opened compartments C1 and C2 on the starboard bilge. She
   lists to starboard, more with every rising tide, and settles back on the ebb. A raid is one tide.
4. **Eleven years of housekeeping (128-139).** STEWARD kept the hotel running, as CAIRN keeps the surface running.
   Its bellhops (SKITTERs) make the beds, lay the captain's table, fold the pool towels and push back whatever the
   last tide slid, wherever they can reach. Where they cannot reach (past a warped door, behind a barricade, under
   water) the ship is as that night left it, or as someone since has left it. **Tidy means STEWARD's. Mess means
   someone else.** A player can read that from a doorway.
5. **The salvors (133-138).** A Claimant salvage crew came over the port quarter on a cargo net from a barge, cut
   at the casino vault with a lance, split a radome for its dish, and tried the bridge. THE COMMODORE ended it at the
   cage. Their splinters stayed aboard and faded into the **Unlinked**: the stowaways. They live on the high, dry
   side where the bellhops do not go: a cabana, four cabins knocked into one, the theatre's fly floor.
6. **Now (139), and why players drop in.** The orbit needs a receiver on the planet to bring anyone home. The
   Opaline has the only working power plant within 40 km of open water and the only flat, clear deck. So the orbit
   dropped a receiver onto her helipad in a shock frame and ran an orange feeder cable from it to her switchboard,
   down the service core and stair B. The first try, the ship's own dish on the funnel, burnt its coil. Aboard is
   everything 4,112 people could not take, the casino's vault, the jeweller, the Citadel's armoury, and STEWARD's
   logs.

In five lines: a resort liner carried the atolls' people to a hidden receiver and was left to her hotel system; it
ran her onto her home reef; it has kept house for eleven years while each tide lays her over; salvors came and their
leftovers squat on the dry side; the players' orbit has wired a receiver to her power and sends frames for what was
left behind.

## 3. Major points of interest

Numbers 1-16 are MAP.md's (its section 5 has the geometry, sightlines and ways in and out, all kept). 17-20 are
places the ship has and MAP.md only mentions. "Cover" lists objects that belong; anything not listed goes (section 11).

| # | Place, size | Its story | What is there; cover that belongs | Why go |
|---|---|---|---|---|
| 1 | **Helipad and beam station** (L5), pad 22 m across | The only flat clear deck, so the orbit's receiver stands here. Before that: the medevac pad, with its crash box and its net. | The receiver ring (1.2 m), the helideck crash box and foam monitor (ship's own), the drop frame and cable reel by the pad door (small 11), the two turrets. The feeder cable leaves by the pad door. | **X1** (always, powered). L2 crate. |
| 2 | **The Bridge** (L8), 14 x 46 m with the wings | STEWARD still stands the watch. The salvors got as far as the door: it is scorched, not open. The chute of the drop frame is draped over the front windows on the port side. | Consoles (1.1 m), the chart tables, the captain's chair, the door board; in the captain's quarters his safe, a made bed, a packed case he did not take. | L4: the captain's safe, the security locker. The boss's lair. The door board. The wings (nest N2). |
| 3 | **Pool deck, slides, sun deck** (L9-L10), 118 x 34 m | The lido on the last morning: the crew had stowed for the crossing, so loungers are stacked and strapped, umbrellas furled and lashed, cabanas tied. The pools have emptied down the starboard side: a green stain runs from each to the rail. | Three rooms (section 6): the Lagoon Pool apron; the Opal Dome; the Main Pool under the screen. Cover: strapped lounger stacks (1.6 m), the bar and its gantry, the screen's legs, towel hut, cabanas, the ring bars under shade sails, the palm planters **at the bars and the dome's doors only** (8, not 17), pool edges and the dry pool as a trench. | L1-L2 ground loot, the lifeguard's medical box, the weapon case on the tower. The fast way along the ship. Nest N1. |
| 4 | **Atrium and Grand Lobby** (L2-L9), void 36 x 20 m | The way aboard, and where the Hush queue formed. The opal mobile hangs world-down. The piano slides because nobody ever locked its castors again. | The purser's desk (1.2 m), excursion kiosks, the piano, the four pillars, the Hush queue's stanchions and the bag drop (small 20: a 6 x 3 m bank of luggage, the lobby's best cover, with a reason), banners from the L4 ring ("WELCOME ABOARD", hung for the charter: they cut ring-to-ring views across the void's ends). | L2-L3: bell carts, the purser's safe and keys. The hub: lifts, grand stair, every ring. Nest N4. |
| 5 | **The Arcade** (L3-L4), 28 x 28 m | The shops closed at sailing, as shops do: shutters down, tills cashed up. One shutter is forced (small 16). | Counters, display islands, the gallery's parapets. Shop fronts are glass that breaks (DIRECTION_LOG 65); shutters that are down are steel. Four of eight shops open; the others are shutters. | L3 shops; the jeweller L4. |
| 6 | **The Casino** (L3), 21 x 28 m | Still dealing to nobody; the vault still opens at shift change. The salvors died here (small 17). | Slot rows (regular, as a casino's are), tables, the ring bar, the cage; the lance cart and bottle cage; one row already down under a salvor's frame, the other end topples at 15:00 as now. | The Cage Vault (L4), muster station C. THE PURSER's spot. |
| 7 | **The Theatre** (L2-L4), 38 x 28 m | Muster station D: 900 people waited here. Life-jacket bins stand open at the rear doors, programmes on seats. The show still runs. | Seat rows, the circle front, the pit, the flats, the stage's set; life-jacket bins (1.2 m) at the four rear doors; under the stage the prop store (small 33). | L3. The trap-room route. Nest N3 on the fly floor. |
| 8 | **The Cabin Deck** (L5), 216 x 36 m | Most cabins were never slept in: cases on beds. The bellhops still service the ones they can reach. | In the corridors only what a corridor has: door recesses, the stair lobbies' corners, **one** thing per segment at most (a parked cart at a pantry door, the room-service jam, the Squat's mattresses). Inside, between the corridors, the **service core** (crew): linen rooms, pantries, the cable. | Cabin safes, suitcases. The quiet balcony line. A second way along the deck through the service core (section 9). |
| 9 | **Promenade and boats** (L3 outside), 2 x 190 m | The boat deck tells the night: which boats left, which were lowered to the rail and never used, and the one that jammed in her falls (small 12). | Winch houses (2.4 m), davit frames, **muster boards and one life-jacket locker at each davit** (where the muster is, not every 13 m), two liferaft racks a side, the stowed gangway on the port side, boats at the rail. | **X2**, and **X5** the jammed boat (PRY JAW). Lifeboat lockers. |
| 10 | **The gangways** (L2): pontoon 8 x 7 m, landings 8 x 6 m | Passengers boarded to starboard through security (small 21). Stores and crew came over the port landings behind the purser's desk (small 22). | Starboard: the arch, the scanner, card posts, fenders. Port: a roller conveyor, a pallet scale, the time clock, pallets of water. | **X3**. L2. |
| 11 | **Main Dining Room and stern** (L3-L4), 54 x 28 m | Muster station A, and laid for dinner: STEWARD lays it every evening. The chairs are in a drift along the starboard wall where each tide puts them. | Tables in their grid (a dining room is regular) on the port half; on the starboard half tables shoved and chairs heaped against the windows; waiter stations at the pillars; the folding wall drawn for a private party at x 84; the captain's table (small 15). | L2: the wine store. The waiters' escalators down to the galley. The stern terraces. |
| 12 | **Engine rooms and ECR** (L0-L1), 76 x 34 m | Running, clean, and nobody's. The chief's last job sheet is on his bench (small 28). | Gensets, pumps and manifolds **on the pipe runs they serve**, switchboard cabinets, catwalks, the spares cage bolted by the workshop (not a lone crate), the Kennel (small 27). | L3. **The power switch.** The start of the feeder cable. |
| 13 | **The Crew Spine** (L1), 246 x 4 m | The crew's street: a taped pallet lane down one side, the fire main and a hydrant station at every stair, notice boards, scuffed corners. | Nothing stands in the lane except where work stopped: a pallet jack with half a pallet at the marshalling area, the laundry's cart jam at its door, a hose run out at WT 210 where the chief was working. Cover is the doors, the jogs and the rooms off it. | L2. The hidden way along the ship. The end of the Hush queue. |
| 14 | **The Citadel** (L1), 16 x 10 m | The safe room against boarders, and where 4,112 people left. The queue's last stanchions stand at its vault door; inside, the receiver nobody listed, and the armoury racks. | The vault door, racks, STEWARD's core. | L4. The campaign's answer. |
| 15 | **The funnel and the uplink** (z 37), funnel 20 x 16 m | The funnel is the uptakes and fan rooms, with a fin; the orbit's first try at a receiver is the dish on its forward face, coil burnt. | The casing's doors and louvres, the inner stair, the dish, the burnt coil's housing left open. | **X4**. |
| 16 | **The Forecastle** (L3), 42 x 26 m | The mooring deck, crew only, as she came to rest: one anchor out (small 18), mooring lines never touched on their reels. | Windlasses (1.6 m), winches, bitts, rope bins, the hatch stair. | L2. Spawn P6. The hatch to X1. |
| 17 | **The Galley** (L2), 32 x 32 m | Where dinner for 4,000 was half-made. A hot line, a cold pantry, a dish pit, a bakery, in that order from the stores lift to the escalators, because that is the way food travels. | Steel counters and ranges in rows (1.0 m), hanging racks, tray trolleys, walk-in fridges (rooms), the stores lift (small 25), the two waiters' escalators up to the dining room. | L2 crates and ground loot. Two new links: up to the dining room, down to the Spine. |
| 18 | **The crew quarter** (L1, C4), 36 x 32 m | Where the crew lived their off hours: the mess and the bar either side of the Spine, the laundry, the brig by the security lockers. | Mess tables bolted down (they did not slide: the chairs did), the bar, washers and presses, the linen-cart jam, two cells (smalls 29-31). | L2 lockers, the brig's bag. The linen chute's landing (question 5). |
| 19 | **The forward stores** (L1, C1-C2), 80 x 32 m | Provisions for a week at sea, a week before nobody ate again. The reef came in under them. | Pallet racks, cold-room doors hanging open, floated pallets heaped to starboard, the bow thruster's housing, the rock (small 34). **The tide line**: weed and barnacles on every wall at the height the water will reach, so a player sees how deep it gets before it does. | L2. The campaign's archive cores. The dead stores pad (section 9, item 9): no extract. |
| 20 | **Medical centre and guest services** (L2), 26 x 32 m | The medical centre overflowed that night (small 23). Behind guest services is the security office: the CCTV wall still cycles through empty corridors. | Beds and screens, the dispensary counter; in the back office desks, filing cabinets, the brig's key. | L3 medical boxes. The deck dogs R3 live in the back office. |

## 4. Small points of interest

**The spacing rule (this ship's own; RIMEWELL's 100-140 m is for open ice, DIRECTION_LOG 70).** A ship is walked
in 24-40 m pieces, because a fire door, a stair lobby or a watertight door ends every one; a player meets a door
about every 5 s at a sprint. So the unit here is the segment, not the hundred metres. One small story for each corridor segment (the stretch between two fire doors or two
watertight doors, 24-40 m) or each 30-40 m of open deck; never two within 15 m; never the same kind twice on one
deck; and **about a third of the segments stay plain**, so an empty corridor still reads as an empty corridor and the
open aprons of the pool deck stay open. A player walking the ship end to end on any deck passes four to six.

Positions are approximate, in the ship frame. Numbers match the plan (brown circles).

| # | Small point of interest | Deck, about (x, y) | Its story | What is there |
|---|---|---|---|---|
| 1 | **The half-painted fin** | L9, (74, 61) | The deck crew were repainting the funnel's fin when the charter came: a painters' stage hangs half-way up it, the stripe stops mid-stroke, the drums stand at its foot. | the stage's frame and ropes at the funnel's aft foot (2 m), a pallet of paint drums, the bosun's locker |
| 2 | **Strapped loungers** | L9, (137, 74.3) | The deck crew stacked and strapped the loungers for the crossing, as they do before weather. One stack burst its strap in a lurch: those are the loungers that slide. | 3 stacks 1.6 m tall under the port ring, 1 burst (the sliding rows) |
| 3 | **The stowaway's cabana** | L9, (192, 75.2) | An Unlinked frame lives in the last cabana on the high, dry side: a tarp, cabin bedding, a rain barrel under the ring's downpipe, a hand line over the rail. | tarp lean-to, bedding, barrel, a duffel stash |
| 4 | **The downed Gull** | L10, (168, 44.6) | A Gull drone flew into a shade sail in a squall and hangs in it, still twitching. Someone has already had its battery. | the sail sagging to the deck, the drone, electronics loot |
| 5 | **Towel hut and lifeguard chair** | L9, (174, 48.2) | The pool attendants' post between the two pools. STEWARD's bellhops still fold the towels. | hut 3 x 2 m, the tall chair, a medical box |
| 6 | **Radomes and the mast** | L10, (246, 60) | The ship's satcom radomes and radar mast over the bridge. The salvors cracked one radome open for its dish. | 2 radomes 3 m across (one split), the mast's base, a tool bag |
| 7 | **The room-service jam** | L5, (92, 48.7) | A bellhop has pushed the same breakfast trolley into the same warped fire door every morning for eleven years. The plates are a drift. | trolley, a heap of trays, the bellhop (a SKITTER), shelf loot |
| 8 | **The Squat** | L5, (126, 74.6) | Stowaways took the partition panels out of four balcony cabins (cabins are modules: the panels unscrew) and blocked the corridor with mattresses, leaving a crawl gap. | a rat-run through 4 cabins beside the corridor, mattress barricade, 2 stashes |
| 9 | **The linen chute** | L5 to L1, (141.5, 73.6) | Housekeeping's chute from the cabin deck to the laundry. Its hatch stands open; the bin at the bottom is full. | a one-way drop into the laundry (proposal, question 5) |
| 10 | **The housekeeping pantry** | L5, (186, 60) | The cabin stewards' pantry by stair D: linen shelves, a sink, the cleaning carts' park. The deck dogs of R2 charge here. | shelves, 3 carts parked in a row, a medical box, the dogs' dock |
| 11 | **The drop frame** | L5, (268, 66.5) | The orbit's receiver came down in a shock frame under a chute. The frame and the empty cable reel stand by the pad door; the chute is draped over the bridge front. | frame 2 x 2 m, cable reel, the crate (X1's supply crate) |
| 12 | **The jammed boat (X5)** | L3 starboard, (83, 39.6) | Boat 7 was being lowered for one more run when the call came that everyone was aboard. The winch was stopped mid-fall and its brake seized. She has hung there since, 2 m below her davit heads: the one boat that neither left nor was stowed. | the boat on her falls, canopy level with the rail; the seized winch (tagged jammed); the frame-upgrade extract |
| 13 | **The salvors' net** | L3 port quarter, (61, 79.2) | How the Claimant salvage crew came aboard: a cargo net over the rail down to where their barge lay, a hand winch, two emptied gear cases. | net, winch, 2 cases (one ammo box) |
| 14 | **The raft that never left** | L3 stern, (47, 47.5) | A liferaft inflated on the terrace and never launched. A turret's holes in it say why. | a raft 3 m across (soft: bullets pass), its empty canister, a flare kit |
| 15 | **The captain's table** | L3, (54, 60) | Laid for the charter night's dinner at the stern windows. STEWARD lays it again every evening. | one long table laid for 16, a wine crate |
| 16 | **The jeweller's shutter** | L3, (118, 49.5) | The roller shutter is forced up a third and jammed on a pry bar. Whoever did it did not come back for the bar. | the half-open shutter (crouch under), the display safe |
| 17 | **The salvors' cut** | L3, (200, 65.5) | A lance cart and gas bottles in front of the cage, a scorched arc on the vault door, a salvor's frame under a toppled slot row. The Commodore's work. | cart and bottle cage (cover), the toppled row (0.8 m), a tool crate |
| 18 | **The run-out anchor** | L3, (290, 66) | STEWARD let go the port anchor too late. The chain runs bar-taut from the windlass out through the hawse to the reef; the brake drum is blue from the heat. | the chain across the deck (0.5 m), the other anchor still housed |
| 19 | **The boarded bay** | L3 starboard, (160, 44.2) | The hull racked on the reef and cracked the starboard sea bay's glass. Stowaways boarded it with table tops against the spray. | 3 panes boarded (block sight, not bullets past 1 layer), 2 still glass |
| 20 | **The Hush queue** | L2 to L1, (169, 64) | Rope stanchions snake from the gangway past the purser's desk to the CREW ONLY door of stair D, propped with a bell cart. A sign: ONE BAG. Behind it, the bags nobody could take. | stanchion rows (many down), the bag drop (a 6 x 3 m bank of luggage, 1.4 m), life jackets down the stair |
| 21 | **The gangway checkpoint** | L2 starboard, (154, 46) | Ship security's screening at the passenger gangway: an arch, a belt scanner, card posts. Everyone who boarded that night walked through it. | arch, scanner (1.1 m), 2 card posts, the security office's hatch |
| 22 | **The stores landing** | L2 port, (154, 75.4) | The crew's and the stores' way in, behind the purser's desk: a roller conveyor from the shell door, a pallet scale, the crew's time clock. | conveyor (0.9 m), 2 pallets of bottled water, the clock |
| 23 | **Triage and the morgue** | L2, (118, 72) | The medical centre overflowed on the night: beds in the corridor, drips still hung. The two-berth morgue's drawers stand open and empty. | 4 beds and screens in the corridor, the morgue (2 drawers), medical boxes |
| 24 | **The photo wall** | L2, (193, 60) | The ship's photographers shot everyone at the gangway, as on any cruise. The gallery's racks hold the last night's prints: every face that boarded. | 6 print racks (1.8 m, block sight), a counter |
| 25 | **The stores lift** | L2 to L1, (101, 72) | The galley's goods lift: an open steel platform with a pallet of water still on it, a gate at each deck, a call button. It is how every meal's stores came up from the Spine. | a working freight lift between the Spine and the galley (3 x 2.5 m, slow, loud; question 10) |
| 26 | **The garbage room** | L1, (54, 50) | Compactor, glass crusher, a wall of bales waiting for a port that never came. The bellhops still bring the bins. | bales (1.2 m, stacked 2 high), bins, low loot |
| 27 | **The Kennel** | L1, (96, 66) | The deck dogs' charging bay beside engine room A, where security kept them out of the passengers' sight. | 3 docks, a parts cage, a tool locker |
| 28 | **The chief's workshop** | L1, (132, 49) | Lathe, vice, a spare pump impeller on the bench, the chief engineer's locker. His last job sheet is the watertight door at frame 210. | benches, the locker (25 % coil) |
| 29 | **The brig** | L1, (146, 50) | Two cells by the security lockers. A stowaway's frame sits in one, locked in by the dogs years ago, with its bag. | 2 cells (bars: bullets pass), a duffel behind a door a map key opens |
| 30 | **The laundry** | L1, (146, 70) | Tunnel washers, presses, the linen chute's bin. The carts are jammed nose to tail where they slid. | machines (1.8 m), a jam of 6 linen carts, the chute's landing |
| 31 | **The last hand** | L1, (164, 50) | The crew mess: a card game left mid-hand, the muster list for the night of the Hush still on the notice board, crew names ticked off last. | mess tables, the board, crew lockers |
| 32 | **The marshalling area** | L1, (196, 50) | Where pallets from the stores waited for the Spine: two pallet jacks, wrapped pallets, the cold rooms' doors. The floor is taped in lanes. | pallets (1.2 m), 2 pallet jacks, crates |
| 33 | **The prop store** | L1 (trap room), (238, 68) | Under the stage: costume rails, a throne, a painted ship's wheel. The stage lift comes down into the middle of it every show. | rails and flats (soft and hard cover), duffels |
| 34 | **The breach** | L1, (268, 45) | The reef itself, through the plating of the bow thruster room: grey rock, torn frames, green daylight in the water. This is why she lists. | rock and torn plate, the tide line on every wall |

Not numbered, because they are everywhere and are the ship's own: muster boards and a life-jacket locker at each
davit, hydrant stations at each stair on the Spine, CREW ONLY doors, the starboard drift of chairs in every room the
bellhops no longer reach.

## 5. Connections: roads, perimeter, utilities

A ship's roads are her corridors and stairs, and she has two sets.

**The passengers' streets (in use: STEWARD's machines walk them).**
- *The boulevard* on L3: dining room, Arcade, atrium ring, casino, theatre. One wide walk bow to stern, doglegged
  at each stair tower.
- *The cabin corridors* on L5, the *pool deck* on L9, the *promenade* outside on L3.
- Stairs A, D and E and the grand stair, in the passengers' pastel; the glass lifts.

**The crew's streets (grey-green, scuffed, signed in stencil).**
- *The Spine* on L1 with its taped pallet lane: stores forward, the marshalling area, then aft to the stores lift
  under the galley.
- Stairs B and F are crew stairs top to bottom. A, D and E have a crew door on each landing.
- *The service core* on L5 between the two cabin corridors: linen rooms and pantries joined end to end, a crew door
  at each stair lobby. Today it is a solid block; opened, it is a third, hidden way along the cabin deck
  (section 9).
- *The galley's links*: the stores lift down to the Spine, the waiters' escalators up to the dining room.
- *The linen chute* from L5 to the laundry (question 5).

**The abandoned road: the Hush queue.** Starboard pontoon, security arch, purser's desk, across the lobby, the
propped CREW ONLY door at stair D, down two flights, 8 m of Spine, the Citadel's vault door. Stanchions (many down),
dropped life jackets, a pushchair, the bag drop. It is the one route on the ship a new player can follow without a
map, and it leads from an extract to the L4 room.

**Outside.** The tender's lane to the pontoon (to the port landings once the pontoon is awash); the boats' lanes
straight out; the salvors' net on the port quarter; the anchor chain off the port bow to the reef; the furrow she
ploughed in the coral astern of the bow (far art, section 8).

**The perimeter.** The hull and the rails are the fence. The gates are the two shell doors (the passenger gangway
with its checkpoint and the lobby turret; the stores landing), the stern terraces (the unintended way in: the
salvors' net is here), and the sky (pods, the helipad). **The inner perimeter is the green door**: passengers' side
against crew's side. Past it the paint, the floor, the lights and the signs change. STEWARD's checkpoints stand on
both: turrets at the gangway, the cage, the bridge wings and the helipad, and the three places that were always
locked (the bridge door, the cage, the Citadel). The watchtowers are the bridge wings, the lifeguard's chair and the
slide tower's top.

**Utilities, where they would run.**
- *Power:* gensets, main switchboard in the ECR, risers in stair B's casing and the funnel casing, a distribution
  board at each stair on each deck. **The orbit's feeder cable** (orange, as thick as an arm, taped down and hung on
  hooks) runs from the switchboard up stair B and forward through the L5 service core to the pad door. It never
  crosses a watertight door, so the doors still close. It tells every player that the engine room and the helipad
  are one system.
- *Fire main:* a red pipe along the Spine with a hydrant station at each stair; hose reels at each lobby above.
- *Air:* fan rooms in the funnel casing and on the sun deck rings (the `hvac` units belong there, in rows by the
  casing, not dotted on the deck).
- *Water and waste:* the pools' pump room under the Lagoon Pool; the garbage room aft on L1 with its own small
  shell hatch; the laundry mid-ship.
- *Fuel:* the cells' tanks are aft and low, under the pod rooms, with a vent mast on the funnel: as far from the
  cabins as the hull allows.

## 6. Sightlines and weather

**This ship's own numbers** (each map sets its own, DIRECTION_LOG 70): she is 264 m long and mostly indoors, so a
long view here is 40 m, a very long one 80 m, and there is exactly one of those. Fights are meant at 5-40 m.

**Rule: no spot on the ship sees more than one of her rooms, and clear weather changes nothing below decks and
little above.** Inside, the fire zones already do it (the corridors jog at every stair lobby, the Spine at every
watertight door). The top deck does not: today the slide tower and the funnel look down 120 m of deck and both sun
deck rings.

**The top deck becomes three rooms.**
1. *The Opal Dome is milky.* Its lower walls are opal glass: they glow, and nothing is seen through them. It is
   also tough glass (DIRECTION_LOG 65: structural glass cracks and holds). From the tower's top (z 38) the dome
   (31 m) hides the whole Main Pool behind it.
2. *The screen.* An outdoor cinema screen, 16 x 7.5 m, on a gantry over the pool bar at x 206, facing aft over the
   Main Pool. It still plays the safety film. It closes the forward end of the pool deck: nothing aft of it sees the
   Lido or the forward sun deck. The Skyline zipline passes its port edge.
3. *Shade sails* over the ring bars on L10 (x 150-170 both sides, x 108-122 port). A ring top is seen from the tower
   as far as the first sail (46 m), then not until a **far window** between x 197 and 206: the one long shot on the
   ship (about 80 m), 9 m wide, and anyone crossing it can see the tower.

**Longest views, clear weather.**

| Zone | Longest view | What stops it |
|---|---|---|
| Aft sun deck (L9) | 40 m | The funnel across its middle; open on purpose (spawn P2) |
| Lagoon Pool apron | 30 m, 86 m from the tower's top down the lane | The dome, the tower's own body |
| Main Pool room | 28 m along each apron | The dome aft, the screen forward, the ring bars |
| Sun deck rings (L10) | 46 m, and the far window | The sails |
| Forward sun deck and Lido | 30 m | The screen, the radomes, the mast |
| Promenade | 40-58 m | Winch houses and davit frames, raft racks, the sea bay's bulge, boats at the rail, the stowed gangway |
| Helipad | 25 m, from the bridge only | The superstructure's front |
| Atrium | 36 m across, 28 m up | On purpose: the ship's arena. Banners cut the ring-to-ring views at the ends |
| Dining room | 38 m | The stair core, the folding wall |
| Casino, Arcade | 20-28 m | Slot rows, islands, shutters |
| Theatre | 26 m | The bowl; the flats |
| Cabin corridors | 24-36 m | A fire door and a jog at every lobby |
| The Spine | 34-40 m | A watertight door and a jog at every bulkhead |
| Engine rooms | 40 m | The gensets |

**Weather, on top of the layout.** Trade-wind weather over a warm lagoon. Proposed data: a `weather` block in
`opaline.ron`.

| Phase | When | You see, on open decks | And |
|---|---|---|---|
| **CLEAR** | Most of the raid | What the layout allows (the table) | Hard light, sharp shadows; the horizon leans |
| **SQUALL** | Once or twice a raid, 3-4 minutes, never before 4:00; a dark band on the windward horizon 60 s before | **40 m** | Rain hides footsteps outside (hearing radius x 0.5 on open decks); glass streams, so nobody sees through a window past 10 m; the far window and the tower lane are gone; the beam column still shows |

Inside, the ship's power is the weather (already built: MAP.md 7.3), plus one new state:

| Light | When | You see |
|---|---|---|
| **HOTEL** | Power on HOTEL | A segment or a compartment: 24-40 m |
| **EMERGENCY** | PUMPS or BEAM | **22 m**: amber floor strips and lit door signs, silhouettes beyond |
| **DARK** | A compartment whose water has reached its lamps (C1 from the start, C2 and C3 as they fill) | **10 m**, the frame's own lamp, and the breach's green glow in C1 |

## 7. Sniper nests

Four. Each is a place with a story, sees one room, has a known way up and a counter. None sees the way in to an
always-open extract except the bridge wings over the helipad, which is the map's oldest fight and is guarded by the
ship itself.

| Nest | Where, its story | Sees | Does not see | Way up | Counter |
|---|---|---|---|---|---|
| **N1 The Crow's Nest** | The slide tower's top (z 38): the lifeguards' start platform, a rail, a parasol, the rides' start gates. The weapon case is theirs. | The Lagoon Pool apron (30 m below and ahead), the ring tops to the first sail (46 m), the far window (80 m). Cone 60 degrees, forward only. | The Main Pool (the dome), anything aft (the funnel), anything under a sail or a ring. | Three open flights round the tower; a 5 m jet from the uplink. | The uplink platform is 5 m away at the same height. The flights come up on its blind aft side. The Plunge takes a rusher down in 2 s. Squalls close it. |
| **N2 The bridge wings** | The lookouts' posts, port and starboard (z 22.6), each with a pelorus and a searchlight. | The outer edge of its own promenade through the gaps of the missing boats, to the first boat still on its davits: 49-77 m, different each raid. The helipad below (10-25 m). | The inner 2.5 m of the promenade (the deck overhang), anything past a boat, the pool deck. | Through the bridge, or the open wing stair from the helipad. | A turret holds each wing on HOTEL and PUMPS, so the nest is only yours on BEAM or over its wreck. The L5 balcony line is above the promenade and behind the wing's view. |
| **N3 The fly floor** | The theatre's loading gallery (L4, z 9.5), among the counterweights: a stowaway's bed, a rope ladder. | The stage and the first six rows (24 m). | The circle and the rear stalls (the proscenium). | The wing ladder; the L4 crew door. | The trap room is under it and the stage lift comes up beside it. The door is behind it. During the show the flats fly through its view. |
| **N4 The Captain's Gallery** | The atrium's top ring (L8), where the captain's cocktail party stood: a lectern, a dropped tray, a banner rail. | The lobby floor 20 m below, the three rings opposite. | Any ring on its own side (under its parapet), the tender doors, the sea bays. | The lifts; stairs D and B. | The lifts arrive behind it. A frame under its own side is invisible to it. The banners. A jet from the ring below. |

## 8. The big shapes today

| Shape | Today | What it is, and the verdict |
|---|---|---|
| The funnel | A 20 x 16 x 18 m orange and blue box | **Keep the size, change the shape.** A funnel this size is right for the ship. It needs its fin, casing louvres, doors and the vent mast, so it reads as uptakes and fan rooms and not as a block. |
| The slide tower | A 12 x 12 x 12 m white block | **Keep, open it up.** Lower half clad (the rides' pump and filter house), upper half a steel frame with the stair round it and the flumes leaving it. |
| The Opal Dome | A dark slab roof | **Keep.** Milky lower walls, clear stepped roof (section 6). |
| The stern terraces | Six steps of 3.2-3.5 m, 3 m deep | **Keep.** Aft suites' terraces do step like this. They need their rails, loungers and dividers so they read as terraces, not a staircase for giants. |
| The raked stalls, the grand stair, the stair towers | As built | **Keep.** Right sizes for what they are. |
| The helipad on struts | A 22 m disc at L5 over the forecastle | **Keep.** Add the net, the crash box and the lighting ring. |
| The pontoon | A grey box 8 x 7 m | **Keep, dress.** A tender platform: fenders, bollards, a folding boarding stage, the awning's frame. |
| The forward sun deck | A bare 34 x 34 m teak square with three planters | **Fill with what is there on a ship:** the radomes, the radar mast, a netted sports court on the port half. Open on purpose on the starboard half (spawn P3). |
| The aft sun deck | Bare, with planters | **Open on purpose** (spawn P2): the fan-room units in a row by the funnel casing, the painters' stage at the fin's foot (small 1), nothing else. No husks of old drop pods here or at any spawn (DIRECTION_LOG 70). |
| The pale rectangles under the water | Sand shelves as rectangles | **Go.** The reef is nature: coral heads, sand patches and the white surf line by scatter rules that follow the reef's edge, plus one placed story: the furrow she ploughed, a straight trough of broken coral astern of the bow, with the anchor chain across it. |

## 9. Gameplay: what stays, what changes

**Stays:** the raid (25 minutes, 10 players), the list and the lurches, the power switch, the lifts, the show, the
vault, the six pod zones and the TDM spawns, extracts X1-X4 and their numbers (X5 is new), the loot tiers and every container,
the boss and the machines, every stair and route the tests walk.

**Changes:**

1. **A third way along the cabin deck: the service core.** Crew doors at the stair lobbies open the linen rooms
   and pantries into a chain of small rooms between the two corridors. Short views (6-10 m), many doors, the
   feeder cable overhead. It lets a quiet player pass a held corridor, and gives the deck dogs of R2 a home that
   makes sense (the pantry by stair D).
2. **The galley links the stern.** Waiters' escalators (stopped: they are stairs) from the galley to the dining
   room, and the **stores lift** down to the Spine: a real freight lift, 3 x 2.5 m, open, with a gate at each deck. Hold F at
   its button: it travels the 5.9 m in 6 s, heard 25 m away, and carries whoever stands on it. It runs on HOTEL and
   PUMPS and stops where it is on BEAM; stopped, its open shaft is still a jet up or a drop down. Today stair A is the stern's only
   way between L2 and L3, and nothing but stair B joins the Spine to the decks above aft of the atrium.
3. **The Squat's rat-run:** four balcony cabins joined on the port side between stair B and the atrium, beside a
   corridor blocked to a crawl gap. The corridor is slow there; the rat-run is fast and blind.
4. **The top deck in three rooms** (section 6). The loud fast route along the top stays (20 s end to end, the
   zipline 11 s), but it is no longer watched end to end from one perch.
5. **Cover follows the list.** In every room the bellhops do not reach, loose furniture is heaped along the
   starboard wall, so the low side of a room is cluttered and the high side is open. The same rule on every deck:
   players learn it once. The sliding props (piano, loungers, drinks cart, slot row) are the same idea, moving.
6. **Loot moves to its story, tiers unchanged:** the three Spine crates become the marshalling area's pallets and
   the crew lockers; the lobby's luggage pile becomes the bag drop; the forecastle's crate becomes the bosun's
   locker; one duffel each goes to the cabana, the Squat, the brig and the fly floor (stowaways' stashes: small,
   decent, guarded by nothing but being known).
7. **Rotations, named.** *The top loop*: pool deck, forward sun deck, bridge, helipad, back by the cabin deck.
   *The hotel loop*: the boulevard on L3 and the lobby below it, round the atrium. *The crew loop*: Spine, stair B
   or the stores lift, galley, service core, stair F. Each loop touches two extracts and one L4 room; the three
   meet at the atrium and at stair B.
8. **The frame-upgrade extract: X5 the Jammed Boat (PRY JAW).** The user's choice (DIRECTION_LOG 72); it goes
   into `FRAME_UPGRADES.md` section 7 as OPALINE's.
   - *Its story:* boat 7, the aft starboard davit (x 92). She was being lowered for one more run to the atolls when
     the call came that everyone was aboard. The winchman stopped her mid-fall, the brake seized on a riding turn,
     and nobody came back to clear it. Every other boat either ran as a tender and was never hoisted, came back to
     her chocks (the ones that still work: X2), or stands at the rail. Boat 7 alone did neither: she has hung on her
     falls for eleven years, 2 m below her davit heads, her canopy level with the promenade rail and her keel at
     about z 4.0, above the highest water of a raid (3.5 m). The bellhops cannot reach her, so she is the one dirty
     boat: salt-streaked, a gull's nest on the canopy.
   - *Where:* the starboard promenade aft, (92, 40, 6.0), outside the dining room's windows. In the plan she is
     small point 12.
   - *How the jaw frees her:* the seized brake on her winch house is tagged `jammed`. A PRY JAW forces it in 1.5 s
     (`force_jammed_s`; nobody else can, and SCRAP CLAW's claw counts as it does at HULLFALL). The winch runs out
     with a shriek heard 40 m away and she drops the last 0.5-3 m to the water in about 4 s (less late in the raid,
     as the sea climbs the low side). She stays on her falls alongside; she does not motor off.
   - *How the beam picks you up:* every lifeboat carries a rescue receiver in her beacon mast, made to lift
     survivors off at sea. A water switch in the keel wakes it, which is why it has slept all these years. Afloat,
     the beacon's lamp turns from amber to white and the orbit can lock: stand inside the boat for 10 s, one frame
     at a time, 20 s between frames, each with its own jaw. After 60 s afloat the winch's auto-recovery (STEWARD,
     tidying) hauls her back up to where the brake grabs again, and she needs a jaw once more. No light column, no
     run out to sea.
   - *Condition in data:* `requires_upgrade: Some("pry_jaw")`, a `Timed` window from 5:00 to the raid's end. It needs
     no power mode.
   - *Access:* step over the rail onto her canopy from the starboard promenade (from the dining room's doors, or
     the outside doors of stairs A and B); a 5.6 m drop from the L5 balcony line above (free); from her canopy,
     the roof hatch.
   - *For whom:* the forward pods (P3, P5, P6). The aft zones (P1, P2, P4) land within 60 m of her and see the
     marker hollow. The davits span x 92-214 and the pods sit at both ends, so `FRAME_UPGRADES.md`'s 150 m cannot be
     met in a straight line: she is 130 m from P5's nearer pod, 138 m from P3 (and 23 m below it), 202 m from P6,
     and every walk to her passes the atrium. Proposed for the data test: on OPALINE, 120 m and across the atrium,
     with zones in place of sides.
   - *Why it is worth it:* about 16 s from the brake to the beam, against 85 s for a working boat, a timetable for
     the tender, or a 60 s column of light on the helipad. It works all raid, on any power.
   - *Why it is not the only way:* X1 and X3 are always there; X2 while a boat works.
   - *Counterplay:* the winch is loud; the L5 balconies look straight down on her; a frame inside is in a fibreglass
     shell (bullets pass the canopy, not the engine box); the jaw on the forearm says where its owner is going; and
     she is one grenade wide.
   - *It does not repeat the port boats' jam:* those are working boats that the list pins from 5 degrees, and no jaw
     frees them. Boat 7 is on the low side and is jammed in her winch, not against the hull.
9. **The Stores Pad is a place, not an extract** (recommended; it was this pass's first proposal for X5). The
   ship's freight receiver stays in the forward cold stores' starboard corner, about (242, 48), as a dead ring 3 m
   across under the water, with its coil housing open and empty: the orbit's crew pulled its coil for the funnel
   uplink, and that is the coil that burnt. It gives the forward stores their reason (stores came through it, the
   campaign's archive cores wait beside it) and ties to X4's Receiver Coil. Not a normal extract, because the ship
   already has four ways out plus the boat, each loud or timed on purpose, and a quiet always-open ring in the
   bilge would undercut all of them. If a later mission wants it live, fitting a Receiver Coil is the hook.

## 10. The real place test

For a ship: her own checklist, not RIMEWELL's (DIRECTION_LOG 70). A land site is tested on roads, fences and
spacing; a ship is tested on whether her crew could work her, whether her two sides (crew and passenger, port and
starboard) read, and whether the casualty shows. Each line: the test, then how OPALINE stands today, then the fix.

| # | The test | Today | Fix |
|---|---|---|---|
| 1 | Could the crew run this ship? Food, linen, waste and stores each have a path from where they come aboard to where they are used, without crossing the passengers' rooms. | **Fails.** Stores, a galley and a dining room exist, with nothing joining them; no laundry, no garbage room, no service core. | Section 5: the Spine's lane, the stores lift, the escalators, the service core, the laundry, the garbage room. |
| 2 | Can you tell the crew's side from the passengers' at a glance? | **Fails.** One paint per room, no door language. | The green door; grey-green and stencil behind it, pastel and brass in front. |
| 3 | Is every object where its user would put it? | **Fails.** Twelve lockers every 13 m "so no open run is longer than about 25 m", 17 planters dotted on the top decks, six carts spaced along the corridors, three lone crates on the Spine, one in the engine room. | Lockers at the davits (the muster); planters at the bars and doors; carts at the pantries; crates gone (section 11). |
| 4 | Is anything there only to be cover? | **Fails**, as 3. | Nothing in sections 3-4 is. Where there is no reason for cover, the space is open (aft sun deck, pool aprons, the lobby's middle, a third of the corridors). |
| 5 | The ship is symmetric, as built ships are. Is the *state* of the two sides different for a reason? | **Fails.** Fill is mirrored port and starboard. | The list heaps the low side; boats differ by what happened to each; salvors on the port quarter and at the cage; stowaways on the high side; passengers' gangway to starboard, stores to port. |
| 6 | Does the grounding show? | **Partly.** The world leans, the sea is higher to starboard, four props slide. Inside, nothing is out of place. | Section 2-3, and the list below. |
| 7 | Does the evacuation show? | **Fails.** A luggage pile. | The Hush queue, the bag drop, muster stations, the photo wall, triage, the crew's list. |
| 8 | Do the years since show, and who was here? | **Fails.** | Tidy against mess; the salvors' three sites; the stowaways' three; the orbit's cable and drop frame. No old drop pods (DIRECTION_LOG 70). |
| 9 | Do safety things sit where the rules put them? | **Passes** for fire zones, stair towers, rails, watertight doors. **Fails** for muster stations (none marked), hydrants, liferafts, the helideck's net and crash box. | Added as the ship's own fittings. |
| 10 | Are the big shapes what they would be? | **Fails** for the funnel and the tower (boxes) and the reef's sand rectangles. | Section 8. |
| 11 | Does any spot see too much? | **Fails** on the top deck (120 m, from two perches). Passes inside. | Section 6. |
| 12 | Accepted game scale, said out loud | Twelve boats for 4,000 people (a real ship carries about 27); decks 3.2-3.6 m apart (real: 2.9); the port boats jam at 5 degrees (real: about 20); 40 open cabins of 196. | Kept. The raft racks cover the missing boats in the story. |

**What the grounding did, as a list to build from.** The rock in the bow thruster room and the tide line in C1-C2.
The starboard drift in every untended room. Pools emptied to starboard, with the stain. The hull racked: the L6-L7
corridor doors jammed (the reason those decks are sealed), the starboard sea bay's glass cracked and boarded, one
L5 fire door warped. The port anchor out. The port boats swung in against the plating. The lower gangway step of
the port landings wet. Lamps dead where the water has been. The opal mobile, the lamp cords and the boats' falls
hanging off the vertical.

## 11. What goes, what stays

**Goes** (all in `opaline.ron`'s `fill`, or art; none of it is collision the tests walk):
- `promenade_locker_*` (12, evenly spaced, mirrored): replaced by one locker and a muster board at each davit.
- `pool_planter_1..14`, `sundeck_planter_1..3`: replaced by 8 planters at the bars and the dome's doors.
- `spine_crate_1..3`, `engine_crate`: lone crates.
- `cabin_cart_1..6`: replaced by carts parked at the pantries and the one jam.
- `lobby_luggage`: replaced by the bag drop.
- `pool_lounger_1..4` as loose singles: replaced by the strapped stacks (the two sliding rows stay as movers).
- The funnel and the slide tower as plain boxes; the sand rectangles; the mirrored placement of everything.

**Stays:** the whole layout in `layout.rs`; every mover; the casino's slot rows and tables, the theatre's seats, the
dining tables (their port half), the Arcade's islands and counters, the ECR's and engine room's machines, the
bridge's tables, the crew bar and mess tables, the cabanas, the lifeguard's chair, the purser's desk, kiosks and
pillars.

## 12. Building it with MAP_KIT

Placed pieces for everything with a story; scatter only for the reef.

- **It is a dressing pass, not a rebuild.** The ship's collision stays code. The fill moves from `opaline.ron`
  `fill` into the map's placement data as kit pieces, zone by zone, with before and after pictures (MAP_KIT 3.3's
  steps). Each small point of interest is one named group of pieces, so the user can pin a comment to it.
- **Three collision changes need code** (the layout is code): the service core's doors and rooms on L5, the galley's
  escalators and the stores lift (its shaft, and the platform as a mover with a button, like the lifeboats' winch),
  and the Squat's joined cabins. A fourth, the linen chute, waits for
  question 5.
- **Kit pieces already planned that it uses:** `hull_plating`, `hull_ribs`, `hull_breach` (the bow thruster room),
  `porthole`, `door_set` (`bulkhead`, `hazard`), `sign_board` (muster letters, CREW ONLY, ONE BAG), `locker_bank`,
  `lifeboat`, `lashed_crates`, `rack_bay`, `machine_housing`, `tank`, `console_desk`, `pipe_run` and `cable_tray`
  (the fire main, the feeder cable), `cable_sag`, `wall_fittings` (hydrant stations), `floor_marks` (the pallet
  lane), `stair`, `gallery`, `railing`, `roof_kit` and `hvac` (fan rooms), `dish`, `mast_lattice`, `tent` (the
  cabana's tarp), `fire_small`, `crate_stack`, `drum_group`, `barnacles`, `sea_weed`, and Harbour's props
  (`planter`, `tree_palm`, `bench`, `vending`, `life_ring`, `hose_cabinet`, `pallet_jack`, `pallets`,
  `wheelie_bins`, `gas_cage`, `compressor`, `cable_reel`, `scissor_lift`, `tyre_stack`).
- **Scatter rules (nature only):** `coral`, `boulder` and `ground_patch` along the reef's edge and in the shallows;
  `barnacles` and `sea_weed` along the tide line in C1-C2 and on the hull at the waterline.
- **Fake cover is an error:** the shade sails and banners block sight, not bullets, and hang overhead or between
  rings where nobody shelters behind them; the raft and the boarded bay are marked soft in the table.

**Kit requests** (to go into `design/maps/KIT_REQUESTS.md` under `opaline` when the layout is approved; the user
approves each). Shared pieces first; a stand-in is named for each so the map never waits.

| Request | Kind | What | Stand-in | Other maps |
|---|---|---|---|---|
| KR-opaline-01 `luggage_pile` | piece | A bank of suitcases and bags; settings `count`, `spill`, `h` | `crate_stack` | CHARTER CROSS, Harbour Front |
| KR-opaline-02 `queue_stanchions` | piece (Path) | Posts and belts along a path; setting `fallen` 0..1 | `railing` | CHARTER CROSS |
| KR-opaline-03 `furniture_heap` | piece | Chairs, tables, loungers or mattresses slid into a heap against a wall; settings `kind`, `count`, `lean`; collides as stepped boxes | `scrap_heap` | CHARTER CROSS, HULLFALL |
| KR-opaline-04 `service_cart` | piece | One cart, by `kind`: bell, housekeeping, linen, room service, drinks, tray trolley | `pallet_jack` | CHARTER CROSS |
| KR-opaline-05 `lifeboat.hang` | setting | On `lifeboat`: `stowed`, `at_rail`, `one_fall`, with the davit and falls | `lifeboat` as it is | HULLFALL |
| KR-opaline-06 `davit` | piece | A davit frame with its winch house and muster board | `stilt_frame` | none known |
| KR-opaline-07 `liferaft_rack` | piece | Raft canisters on a cradle; setting `empty` | `drum_group` | Harbour Front, LANTERN REEF |
| KR-opaline-08 `shade_sail` | piece | A fabric sail on four posts, overhead; blocks sight, not bullets | `tent` (`open`) | CHARTER CROSS, HOLLOW SUN |
| KR-opaline-09 `screen_gantry` | piece | A big outdoor screen on a frame; setting `glow`; solid | `sign_board` on a `gallery` | CHARTER CROSS |
| KR-opaline-10 `security_arch` | piece | A walk-through arch and a belt scanner | `gate_booth` | CHARTER CROSS, SKYFOOT |
| KR-opaline-11 `cargo_net` | piece (on a face) | A net hung down a wall or over a rail | `cable_sag` | HULLFALL, Harbour Front |
| KR-opaline-12 `chain` | setting | On `cable_sag`: heavy chain links, taut | `cable_sag` | Harbour Yard |
| KR-opaline-13 `radome` | setting | On `dish`: a closed ball, or split open | `dish` | RIMEWELL, SKYFOOT |
| KR-opaline-14 `galley_line` | piece | A run of steel counters, ranges and a hood; setting `kind` (hot, cold, dish, bakery) | `console_desk` | CHARTER CROSS |
| KR-opaline-15 `banner_drape` | piece | A hanging fabric banner with text; blocks sight, not bullets | `sign_board` | CHARTER CROSS |

The hotel's own furniture that the art already draws from fill ids (slot rows, card tables, theatre seats, shop
counters, the cabin's bed and wardrobe, loungers, cabanas, the piano) should be lifted into the kit as it stands,
as MAP_KIT 8.1 does for the other maps: no request, only the move.

## 13. Questions for the user: answered

All answered on 2026-12-09 (DIRECTION_LOG 72): as recommended, except question 4.

| # | Question | The user's answer |
|---|---|---|
| 1 | The empty davits | **As recommended.** Nobody left by boat. The boats ran as tenders that night and never came back. (MAP.md's "the crew left in the lifeboats" is superseded.) |
| 2 | The salvors and the stowaways as "someone was here since" | **Yes.** |
| 3 | The top deck in three rooms (milky dome, the screen, shade sails) | **Yes.** |
| 4 | The frame-upgrade extract | **Changed: a jammed lifeboat freed with PRY JAW**, not X5 Stores Pad with DEEP SEAL. Section 9, item 8. The Stores Pad stays as a place with no extract (item 9, this pass's recommendation). |
| 5 | The linen chute | **Later**, as recommended (it needs a soft-landing rule). |
| 6 | Weather | **CLEAR and SQUALL, plus DARK flooded compartments.** No fog. |
| 7 | The service core on the cabin deck | **Yes, now.** |
| 8 | Glass | **Tough glass on the Opal Dome and the lift cars; the rest breaks at one hit.** |
| 9 | Tidy against mess, with bellhops at work | **Yes**, harmless bellhops. |
| 10 | The stores lift as a working freight lift | **Yes, it works.** |
| 11 | The 15 kit requests | **Waiting:** the user sees a picture of each piece before approving it (DIRECTION_LOG 72, every map). |

**Still open, one small one** (for the coordinator and `FRAME_UPGRADES.md`, not a design choice): the 150 m rule
between an upgrade extract and the spawn zones that may use it cannot be met on this ship. Proposed: 120 m and across
the atrium (section 9, item 8).
