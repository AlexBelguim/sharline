# Harbour Front: the story layout

**Status: a proposal for the user to approve. Nothing here is built.** The story pass of DIRECTION_LOG 66-69
(`design/maps/STORY_PASS_BRIEF.md`). It sits on top of `LAYOUT.md` (the built map) and `BUILD_NOTES.md`; where they
disagree, those two describe today and this file describes the proposal. Names follow `design/systems/CANON.md`; new
names are proposals. Every number is a placeholder for data.

![the plan](story_plan.png)

![today beside the plan](story_before_after.png)

Pictures: `story_plan.svg` / `story_plan.png` (to scale, made by `src/make_story_plan.py`), `story_before_after.png`
(today's `art/mocks/maps/harbour_front/capture/harbour_front/top.png` beside the plan, same window and scale).

Frame: x east, y north, z up, metres; the origin is Harbour Yard's south-west corner, as in `LAYOUT.md`.

## 0. In short

- **Nothing that is built moves.** The yard, the road, the two sheds, the block, the cranes, the ship, the truck
  routes and the five FRONTLINE posts keep their places. Harbour Yard's inside is not touched (it is the yardstick).
- **What changes is why things are there.** The two twin sheds become two different buildings (a freight shed and
  the customs' bonded store). The gate becomes a gate (an office, a harbour master, barriers at the road's ends). The
  empty strip behind the sheds becomes the staff side (car park, canteen, the path to town). The bare 21 m east road
  gets the things a terminal keeps beside a block (a repair bay, a reefer rack, a charger bay). The hatch covers come
  off the crane rails into a gear yard behind the cranes. The ship gets a name and a crew that left mid-meal.
- **One new place:** BERTH 0, the covered pen at the quay's end that `CAMPAIGN.md` 1-3 already says this map must add.
- **Twenty small stories** fill the gaps, each made of things that belong in a port.
- **Views:** every strip of the port is walled by its own buildings, so no ground spot sees out of its strip. Two
  long lanes are kept on purpose (the road, the quay lane): they are truck lanes, and the cover in them is a truck.
  Four sniper nests, each a place. Sea fog (haar), squalls and a night shift cut the views further.
- **Raids:** the same site gets five drop zones and four beam-pad extracts, one of them (BERTH 0's lift) for DEEP SEAL.

## 1. Research

Short notes; principles only. All designs here are original.

**Games.**

- *Arc Raiders.* Embark builds maps from real reference places and treats layout as long iteration on how the map
  plays; when a point of interest draws too much traffic they add level design to it instead of removing it; each
  map's enemies, loot and events point at one theme; main extracts are free but draw attention, and fewer stay open
  as the raid goes on.
  [PC Gamer on real-world locations](https://www.pcgamer.com/games/action/huh-arc-raiders-maps-are-heavily-based-on-real-world-locations-spaceport-is-tenerife),
  [PC Gamer interview](https://www.pcgamer.com/games/third-person-shooter/arc-raiders-interview-embark-talks-behavior-based-matchmaking-map-updates-and-playing-nice-with-strangers/),
  [Embark: Refining Risk and Reward](https://arcraiders.com/news/risk-and-reward-blog),
  [Level Design Lobby podcast](https://podcastaddict.com/podcast/level-design-lobby/2937407).
- *Escape from Tarkov.* Each level designer owns an area and dresses it until it "looks alive", from props that are
  reused everywhere; small maps (Factory) carry themselves on dense, believable detail; the long street on Streets
  is a known danger watched by snipers; Customs is a customs and port-side industrial zone whose extracts are named
  places (a roadblock, a crossroads, an administration gate) and whose stashes sit by things with a reason.
  [80.lv: building Terminal](https://80.lv/articles/full-circle-building-terminal-escape-from-tarkov-s-final-location),
  [PCGamesN: Customs guide](https://www.pcgamesn.com/escape-from-tarkov/customs-map-guide-extracts-stashes),
  [NME: Streets of Tarkov](https://www.nme.com/guides/streets-of-tarkov-6-top-tips-to-boss-escape-from-tarkovs-new-map-3373737).
- *Hunt: Showdown.* Compounds are greyboxed from first-person sightlines; long views were broken up and more
  entrances added over time; sound traps (birds, dogs, glass, a wooden stage) tell defenders which way someone came.
  [PC Gamer on Mammon's Gulch](https://pcgamer.com/games/this-is-the-most-polished-map-we-ve-ever-shipped-hunt-showdown-1896-director-goes-deep-on-hunt-s-first-new-map-in-3-years),
  [Crytek: compound changes](https://huntshowdown.com/news/stillwater-and-lawson-details-of-the-compound-changes-coming-with-up).
- *Open worlds.* The "40 second rule" (something of interest every 30-40 s of travel) is a habit, not a law;
  overdoing it reads as clutter. [Thesis on The Witcher 3's points of interest](https://openaccess.library.uitm.edu.my/Record/ndltd-UPSALLA1-oai-DiVA.org-uu-446386).

**What we take.** One theme per map (here: a port that works for nobody). Points of interest are places with a job.
Cover is the place's own gear. Long lanes are few, named and dangerous on purpose. Sound tells stories (steel
stairs, a truck's horn). Extracts are places. Small stories every few seconds of walking, never a carpet.

**Real container ports.**

- A terminal runs in strips parallel to the water: the quay and its apron under the ship-to-shore cranes, the
  stacking yard in blocks under gantries, then the gate and the landside (sheds, customs, the road).
  Quay trucks and road trucks use separate circulation, and road trucks are cleared at the gate.
  [Port Economics, Management and Policy: terminal configurations](https://porteconomicsmanagement.org/pemp/contents/part6/container-terminal-design-equipment/conventional-automated-container-terminal-configurations/).
- Reefer stacks stand in racks with power, in the middle of the yard or near the gate; empties are block-stacked
  high, pier-side or at the back (same source). Crane rails are laid first and fix the block layout for good.
- Nothing is ever left on a crane rail. Hatch covers are landed in the crane's backreach or between its legs.
  Lashing cages and twistlock bins wait on the quay by the crane; lashing is where dockers get hurt.
  [HSA: container terminal hazards](https://hsa.ie/your_industry/docks/hazards_in_ports_and_docks/container_terminals/),
  [Marine Insight: completing cargo](https://www.marineinsight.com/guidelines/10-things-check-cargo-completion-container-ships/).
- A ship alongside has a gangway with a watch at its foot (a log, a lifebuoy), mooring lines to bollards, stores
  delivered by a chandler, a skip for her waste. The port has one fence, few gates and a logged way in.
- People leave marks: a canteen, a car park behind the sheds, a bus stop, a smoking corner by a back door.

## 2. The site's story

**Who built it, and why there.** Lisle Port is the Charter's one deep-water port on the ocean moon, built from
about year 45 in the lee of the breakwater, under the hill with the town (`CAMPAIGN_LORE_BIBLE.md` 8: "shuttles to
the moons; Lisle Port"). It grew in three steps, and the map shows all three:

1. **Berth 1 and the old yard** (Harbour Yard): the first quay, one gantry, the transit shed. Feeders and tugs.
2. **The landside** (years 60-90): the port road from town, the freight shed for island freight, the customs'
   bonded store, the main gate between them.
3. **Berth 2 and Block B** (years 105-120): the deep berth with two quay cranes and an automated block with two
   yellow gantries, run by CAIRN. Self-driving trucks, no drivers.

**What happened.** On the night of the Hush (year 128) the night shift was beamed out with everyone else. The
feeder **MV _Sanderling_** was half worked at Berth 2. A truck with a flat stood on the verge. The canteen had
plates on the tables.

**Who is there now.** CAIRN keeps the port running, because Lowhaven lives on it. Most of what moves is a decoy:
the same boxes go round between the _Sanderling_, the block and the road, so that from orbit the port looks busy
and aimless. The real freight is small. Depot trucks bring food, filters and medicine to the customs court; they
are re-boxed there and go down the quay to **BERTH 0**, a grey shed at the quay's end that is on no drawing, where
a lift lowers them into the water for the Mule. CAIRN's machines guard the gate and the quay. **THE STEVEDORE** and
its dockers (Unlinked: copies that forgot nearly everything) still turn up for a shift nobody gives them. They
sleep on the freight shed's deck, keep a fire by its back door and watch the gate from its roof.

**Why players drop in.** The port is where the colony's goods still flow: halo cores and parts in the bonded
store, ship's stores, and the trail of manifests that ends at BERTH 0. In FRONTLINE, two Claimant crews fight over
the port's five control points, which are the places that actually run it: customs, the gate, the old yard's crane,
Block B and the ship.

**What eleven years did.** CAIRN's machines drive, lift and guard. They do not sweep, mend or tidy. So: weeds in
the staff car park, dust on the cars, salt on the ship's lines, a broken truck pushed aside and never collected,
alarms blinking on the reefer rack, a wrecked PICKET nobody cleared.

## 3. Major points of interest

Sizes are footprints. Loot tiers L1-L4 as in the other maps. "Cover" lists only objects that belong.

| # | Place | Where (m) | Story | What is there | Why go | Cover that belongs |
|---|---|---|---|---|---|---|
| A | **Harbour Yard** (Berth 1), post P3 | x 0-105, y 0-62 | The first quay and yard. | As built. Unchanged. | L2; the STEVEDORE's haunt (the mezzanines, the crane); extract X1 on its quay. | As built. |
| B | **Main Gate**, post P2 | canopy x 45-60, y -12 to 0; office x 37-45, y -27 to -18 | Every road truck was checked here; CAIRN still stops each one for 6-8 s. | The canopy and booths as built. New: the **gate office**, the north-east corner of the freight shed made a two-floor office: a drivers' counter below, the **harbour master's office** above, with a window over the lanes. Lane numbers on the canopy's fascia. | L1 at the booths; L3 in the harbour master's office (locked: the STEVEDORE's harbour master key, `ENEMIES.md` C2); the booth override that powers extract X3. | Booths, kerb islands, the stopped truck. |
| C | **Freight Shed** (Depot West) | x 7-45, y -48 to -18 | Island freight for the town: flat-pack homes, farm gear. | Racks as built; three roller doors to the road (the fourth is the office). The storage deck is the dockers' **shift room**: bedding from packing foam, a wall of tally marks, lockers. | L2; a boss haunt (the deck). | Racks, pallets of flat-packs, a pallet jack, the stair. |
| D | **Customs Court**, post P1 | x 45-60, y -48 to -18 | Trucks pulled out of the gate lanes back in here to be opened. Now it is where the real freight is re-boxed for BERTH 0. | The court and its 3 m back wall as built (the wall is the bond line: blockwork, wire on top). Dock levellers, an inspection bench, open cartons of filters and medicine. | P1; L2 at the docks. | The reversing truck (30 s), dock bumpers, stacked pallets, a parked pallet jack. |
| E | **Bonded Store** (Depot East) | x 60-98, y -48 to -18 | Customs held goods here until duty was paid. | Same shell as built. Inside, instead of the twin's two long racks: three mesh **cages** (6 × 9 m, gated), and on the storage deck the **seizure cage** (locked). In the north-east corner a caged parcel receiver: the **bond pad** (extract X3). | L3 (the cages; the seizure cage holds weapon cases and cores); X3. | Cage mesh (see-through, stops nobody's eyes: it is fence, not cover), crate stacks inside the cages, benches. |
| F | **The staff side** | x 0-105, y -60 to -48 | Where the dockers parked, ate and smoked. | The car park (seven cars under eleven years of dust), a bike shelter, the **Bait Box** canteen, the staff gate and the path over the bund to town. | L1; drop zone D2; FRONTLINE team A's end. | Cars, the canteen cabins, bins, the bike shelter. |
| G | **Block B**, post P4 | x 105-165, y 0-44 | The automated block. | Stacks, rails, gantries, transfer lane as built. New on the east strip, where today is 21 m of bare asphalt: the **Box Clinic** (x 145-154, y 3-19: a lean-to repair bay with a crushed box on stands, half cut open, welding sets, a gas cage), the **Cold Row** (x 145.5-153, y 24-42: a reefer rack three boxes high with a walkway on each level and a stair at its south end; half its units blink an alarm) and the **charger bay** on the east kerb (three terminal tractors on charge). **Substation B** in the block's south-west corner feeds the gantries. | L2 (tools and parts in the Clinic; food and medicine in the reefers); P4. | Stacks, the Clinic's box and benches, the Cold Row's frame, parked tractors, the substation. |
| H | **Berth 2 apron** | x 105-256, y 44-62 | The working quay. | Cranes, stair towers, rails, lanes, bollards as built. The 4-high stack at the west end becomes the **empties** (one livery, "MT" stencils, a reach stacker parked at its foot). Along the block's fence: the **lashing gear line** (cages, twistlock bins, bar racks). At the gangway: the watch. | The way to the ship; L1-L2. | Crane legs and bogies, lashing cages, the trucks under the cranes (25 s each), the empties. |
| I | **The Backreach** (new ground) | x 170-206, y 32-44 | The gear yard behind the cranes, where a berth lands what it must not leave on a rail. | Two stacks of **hatch covers** on timber (the three that lie across the crane rails today), the **lashers' hut** (a site cabin: lockers, a kettle, a duty board), the **quay substation**, the **freight beam pad** (extract X2). Fenced on three sides, open to the apron. | L2; X2; the one pocket of hard cover off the quay lane. | Hatch covers (1.5 and 2.2 m), the hut, the substation, gear racks. |
| J | **MV _Sanderling_**, post P5 | hull x 125-255, y 65-95 | Half worked on the night of the Hush, never sailed. CAIRN loads and unloads her in a loop. | Deck, stacks, lashing bridges, well, forecastle, gangway as built. New: off the accommodation's corridor, the **mess room** (the meal still laid) and the **ship's office** (her papers, a safe). On the forecastle: winches, the windlass, the bosun's store. | L3 (office, mess); P5; drop zone D5. | Hatch coamings, deck stacks, winches, lashing bridges, the open hatch (the P5 well). |
| K | **BERTH 0** (new) | shed x 258-284, y 40-64 | The pen on no chart. The port's manifests end here. | A blank grey shed over a slot of water cut into the quay. A roller door faces the turning circle. Inside: the **box lift** (a cradle that lowers a box into the water), the Mule's mooring collar below, a small manifest office on a mezzanine. One armoured cable runs to it along the fence from the quay substation and is on no drawing. | L4 (the Mule's stores, the manifests); extract X4 (DEEP SEAL); `CAMPAIGN.md` 1-3's set piece. | The lift's frame, boxes waiting, the office. |

In FRONTLINE, BERTH 0's door is shut and the bound stays at x 256: it is a shed at the quay's end. Raids and the
campaign open it.

## 4. Small points of interest

Numbers as on the plan. Each is one story a player reads on sight.

| # | Name | Where | The story, in a line | Contents | Size |
|---|---|---|---|---|---|
| 1 | Town Barrier | road, x -13 to -6 | CAIRN shut the town side: boom arms, a booth, a sign: "THE PORT IS CLOSED. PLEASE RETURN TO YOUR HOMES." | Booth, two boom barriers (up for trucks), water barriers funnelling the pavement, the sign. L1. | 7 × 18 |
| 2 | The 06:10 stop | south pavement, x 20 | The dockers' bus stop; a kit bag still on the bench. | The one bus shelter that stays, a timetable, a bag (L1). | 4 × 2 |
| 3 | Drop trailers | verge, x 16-38 | Two trailers left on their legs for the freight shed; one box has its doors ajar. | A trailer with a box, a bare skeletal trailer, chocks. L1. | 22 × 3 |
| 4 | The stranded truck | verge, x 74-91 | A driver's truck with a flat on the night of the Hush: jack under it, wheel off, bonnet up. The dockers forced the box and took half. | Tractor and trailer askew over the kerb, cartons spilt, a stash in the cab's bunk. L1-L2. | 17 × 4 |
| 5 | Camera portal and kiosk | road, x 97-100 | Every plate was read here on the way out; the kiosk door is jemmied. | A steel portal over both lanes (legs on the pavements), a kiosk, a filing cabinet. L1. | 3 × 11 |
| 6 | The van that stopped | road's south-east corner, x 159-164 | A port service van whose driver was beamed out mid-turn: it rolled on into a lamp post. Door open, a mug on the dash, tools in the back. | The van, the bent lamp post, a tool chest (L1-L2). | 6 × 4 |
| 7 | Staff car park | x 8-42, y -60 to -55 | Seven cars nobody came back for; one boot open, shopping gone to dust. | Cars nose to the fence, a bike shelter, weeds. L1. | 36 × 5 |
| 8 | Back-door fire | x 24-28, y -51 to -49 | The dockers' break: an oil drum fire, crates to sit on, a tally of shifts chalked on the door. | Drum, crates, a cooler. L1. | 4 × 2 |
| 9 | Town Steps | fence, x 52.5, y -60 | The staff gate: a turnstile, steps over the bund to town. Chained by CAIRN. | Turnstile, a notice board, a cut in the mesh beside it. | 3 × 2 |
| 10 | The Bait Box | x 64-83, y -58.5 to -53 | The canteen: plates still on the tables, the menu board from that night. | Two site cabins under an awning, picnic tables, a vending machine, a cooler (L1). | 19 × 6 |
| 11 | Substation B | x 106-110.5, y 2-9 | It feeds the gantries; it hums; the door has claw marks. | Transformer and kiosk, a cable trench to the rail, hazard signs. L1 (copper). | 4.5 × 7 |
| 12 | Charger bay | x 161-164.5, y 6-22 | Three terminal tractors on charge for eleven years. | Tractors nose-in, chargers, cables. | 3.5 × 16 |
| 13 | Lashing gear line | x 122-141, y 44.2-46.3 | Where the lashers left their gear at shift's end. | Four lashing cages (2 m), twistlock bins, bar racks. L1. | 19 × 2 |
| 14 | Gangway watch | quay, x 128-131 | The ship's watch at the gangway's foot: a booth, the visitors' log open at the last night. | Booth, a lifebuoy, a "NO UNAUTHORISED BOARDING" board, a chain. L1. | 3 × 2 |
| 15 | Empties and the reach stacker | x 106-110.5, y 44-59 | Empty boxes of one line, stacked four high to go home; the stacker parked with its boom up. | Today's screen stack re-dressed; the reach stacker at its south end. | 5 × 15 |
| 16 | Chandler's van and the stores hoist | quay strip, x 180-191 | Stores for a crew that never came down for them; the ship's stores crane still hangs its pallet cage over the quay. | A van, pallets of provisions in shrink-wrap, the ship's waste skip, the pallet cage (section 8.1). L1-L2. | 11 × 2.2 |
| 17 | The hooked PICKET | x 226, y 45 | One of CAIRN's guards, wrecked, a cargo chain still round it: the STEVEDORE was here. | Machine wreck, chain. Salvage (L2). | 2 × 2 |
| 18 | Bosun's store | forecastle, x 244-250 | A deck hatch left open: paint, rope, shackles. | Hatch, a locker. L2. | 3 × 3 |
| 19 | The mess room | accommodation | Six places laid, the meal dried on the plates, a card game half dealt. | Table, galley hatch, lockers. L2-L3 with the office. | 8 × 6 |
| 20 | The cable on no drawing | fence, x 207-268 | One new armoured cable clipped along an old fence, from the quay substation to a shed that should need no power. | A clue, not loot: follow it to BERTH 0. | 60 m |

**The spacing rule.**

- On open ground (the road's verges, the staff side, the east strip, the apron's edges) a walk meets a small
  point of interest every **25-35 m** (4-5 s at a sprint). Two never stand closer than 15 m.
- The **truck lanes stay empty**: the road's two lanes, the transfer lane, the east strip's lane, the quay lane
  (the hatched bands on the plan). Nothing static stands in them, as today's tests demand. That is why they read
  as open: 5-10 m wide, up to 180 m long, and the only cover in them is a truck that will drive off.
- Nothing is mirrored and nothing is evenly spaced. Each thing stands where its job put it.
- A small point of interest is a group of 3-8 pieces round one idea, never a single piece.

## 5. Connections

**Roads in use** (CAIRN's trucks, as built, `harbour_front.ron`):

- The **port run**: in from town on the road's south lane, the gate, north up the east strip, east under both quay
  cranes, round the turning circle, back west along the quay lane, south down the transfer lane, out east.
- The **depot run**: in from the east on the north lane, reverses into the customs court, out west.
- Story reading: the port run is the decoy loop; the depot run is the real supply. In the campaign one box leaves
  the loop at the turning circle and goes into BERTH 0.

**Roads not used any more:**

- The road east of x 165, to Terminal 2: a barrier, and CAIRN's trucks only use it to leave the map.
- The staff path over the bund to town: chained at the turnstile.
- The freight shed's three roller doors to the road: no vans have come for eleven years; weeds at the thresholds.

**On foot** (worn lines, painted walkways): the zebra from the bus stop to the yard's south-west gate; the yellow
walkway along the block's fence to the gangway; the stair towers; the gangway; the dockers' track from the freight
shed's back door to the fire and the canteen.

**The perimeter.**

- One 2.4 m mesh fence with wire on top: along the bund (y -60), up both sides of the staff side, along the
  road's south side east of the sheds, round the east strip and behind the apron. The yard's own fence and four
  gates as built.
- **Gates:** the Town Barrier (road, west), the Terminal 2 barrier (road, east), the Main Gate (the canopy), the
  staff turnstile (Town Steps), BERTH 0's roller door.
- **Towers:** a port has none. Its watch is cameras on high masts, the gate office window and the cranes. The
  four nests in section 7 take the towers' role.
- The **bund** behind the staff side (4 m, trees on top, built in `scenery.rs`) is the port's noise and sight bank
  toward the town. It stays.

**Utilities.**

- **Power:** the town feed comes over the bund at x 101, runs in a duct past the bonded store and under the road
  to **Substation B**. From there: a trench along the west gantry rail to the apron, then along the land rail to
  both quay cranes' cable pits and the **quay substation** in the Backreach; a second feed along the block's south
  fence to the Cold Row. And the cable on no drawing, to BERTH 0.
- **Light:** four high masts (the staff car park, the road's east junction, Block B's north-east corner, the
  Backreach). At night they make the lit pools of section 6.
- **Fire main:** hydrants along the quay every 40 m; hose cabinets on the sheds' walls.
- **Water and waste for the ship:** a hydrant and the skip by the chandler's van.

## 6. Sightlines and weather

**What blocks views** (the thick lines on the plan):

- The **sheds** (walls 9 m, roofs to 12 m) wall the road from the staff side.
- The **yard's warehouse and stacks**, as today, wall the road from the quay.
- **Block B's stacks** (to 10.4 m), the **Box Clinic** (5 m) and the **Cold Row** (8.7 m) wall the block from the
  east, and the east strip from the gantry beams.
- The **empties** (10.4 m) close the line from the ship's stern down the yard's quay lane, as today.
- The ship's **hull** (12 m of steel) walls the apron from the bay, and the deck's rail hides the 3 m at its foot.
- **BERTH 0's shed** closes the quay lane's east end.

**Longest view per zone, clear weather, standing on the ground:**

| Zone | Longest view | Along what |
|---|---|---|
| The road | **180 m** (a deliberate lane) | The two truck lanes, end to end. Off the lanes, on the verges and pavements: 25-35 m between the barrier, the bus stop, the trailers, the gate's booths, the stranded truck, the portal and the van. |
| The staff side | 38 m | Between the cars, the fire, the bike shelter and the canteen. |
| Inside a shed | 38 m | The shed's length; 20 m between racks or cages. |
| Customs court | 30 m | The court, and out under the canopy to the yard's fence (48 m in all). |
| Harbour Yard | 105 m | Its quay lane, as today. |
| Block B | 70 m | The transfer lane, from the road to the apron. Alleys: 12 m. |
| The east strip | 70 m | The trucks' lane; 15 m anywhere else on it. |
| The apron | **144 m** (a deliberate lane) | The quay lane between the rails, from the empties to BERTH 0's door. |
| The ship's deck | 85 m | The two side walks. Across the bays: 13 m. |

No ground spot sees out of its own strip. From a nest (section 7) nobody sees more than two strips, except Block B's gantry beams, which see three, as today.

**The two long lanes are on purpose.** They are the trucks' lanes, so they cannot hold cover, and a port is long
straight lanes. Crossing them is the map's risk: the road divides the landside from the terminal, the quay lane
divides the terminal from the ship. Each has places to cross under cover (the canopy and its booths; a crane's
legs and bogies with a truck under it), and a truck passes every 40 s.

**Weather phases** (Lisle is a warm ocean moon: the weather comes off the water). One phase per FRONTLINE match
(a host setting); in a raid the phase changes once or twice. Numbers are how far a standing frame is seen.

| Phase | At the quay and ship | In the yards | On the road and landside | Notes |
|---|---|---|---|---|
| **CLEAR** | 220 m | 220 m | 220 m | Haze beyond; the layout holds the views (the table above). |
| **SEA HAAR** (fog bank off the bay) | 55 m | 70 m | 90 m | Thickest at the water. Cuts the quay lane to a third and the road to half. The ship's stern decks lose the apron. The cranes' beacons and the trucks' amber lights show through it. |
| **SQUALL** (rain band) | 85 m | 85 m | 85 m | Loud on steel: boxes, roofs and stairs drown footsteps beyond about 10 m. Wet ground shines under the lamps. |
| **NIGHT SHIFT** | lit pools 35-60 m | lit pools | lit pools | The high masts, the cranes and the canopy light islands; between them it is dark. Muzzle flashes and truck lights give positions away. (`CAMPAIGN.md` 1-1 is NIGHT SHIFT.) |

Clear weather does not open the map: the 220 m only ever applies along the two lanes, which are 180 and 144 m long.

## 7. Sniper nests

Four, plus the yard crane's beams inside Harbour Yard, which stay as they are.

| # | Nest | Height | The place | Sees (clear) | Does not see | Way up | Counter |
|---|---|---|---|---|---|---|---|
| N1 | **The gate roof** | 6 m | The canopy's flat roof. The dockers' lookout: a deckchair, a tarp windbreak, a crate of tally sheets. They still count trucks in. | The road both ways: 105 m east, 66 m west, in two narrow cones. | Both sheds' fronts under it, the customs court, anything north of the yard's fence. | A jet from a booth's roof (as built). | The gate office's upper window (12 m away, looking up at it); the yard crane's beams; it has no cover but the fascia boards. |
| N2 | **Block B's gantry beams** | 13-14 m | The gantries' maintenance walk. It drives to each job, so the nest moves. | The block's alleys, the apron's west end, the yard's east third. 60 m. | The east strip (behind the Cold Row and the Clinic), the road (behind the fence line's stacks), the Backreach. | A jet from a four-high stack (as built). | The STS West walkway at the same height, 45 m off; the Cold Row's top walkway from behind; it is open on every side. |
| N3 | **The quay cranes' walkways** | 12-13.6 m | The cranes' access decks, one per crane. | Across the ship's deck at deck height; along the quay lane, 62 m. | The strip right under its own deck; behind its own legs; the block. | The stair tower: five flights of ringing steel, in the open. | The ship's stern decks (4 m higher); the gantry beams; anyone at the tower's foot hears every step. |
| N4 | **The _Sanderling_'s stern decks** | 14.8 and 17.6 m | The watch decks on the accommodation: a binocular box, a flag locker, a cold mug. | East down the deck, 88 m, over the hatch covers; the apron's west end. | Astern; the 3 m at the hull's foot; the well's floor (walled by stacks three high). | An outside stair on each side, or the corridor from behind. | The STS West walkway (30 m, on its flank); the lashing bridges; the corridor door at its back. |

No nest sees X1 (it lies behind the yard's stacks). X2 is watched by one nest only, N3, from 15-40 m: whoever holds a
crane's walkway holds the pad, and the stair towers that reach the walkways stand at the pad's side. No nest sees a
drop zone.

## 8. The big shapes today

| Shape | Size | What it is | Verdict |
|---|---|---|---|
| The gate canopy | 15 × 12 m, 6 m up | A two-lane truck gate's roof. Right size. | Keep. Add lane numbers, lane lights, the office beside it. |
| The two sheds | 38 × 30 m, walls 9 m | Small port sheds. Right size. | Keep the shells. They stop being twins: different doors to the road, different insides (section 3). |
| The court's back wall | 15 m long, 3 m | Nothing, today: it closes the court. | Keep; it becomes the bond line (blockwork, wire on top, a locked steel door). |
| The bund | 4 m, trees | The port's bank toward town. | Keep. |
| The hatch covers on the apron | three, 13 × 4.2 m, 1.5 m | Ship's hatch covers, landed. But two lie **across the land crane rail** and one across the sea rail and the bollard line. No port does that. | Move all three to the Backreach, stacked on timber (one stack of two, one of three). |
| The screen stack | 2.4 × 12 m, 10.4 m | Today: a wall whose job is to block a view. | Keep the box; it becomes the empties, with the reach stacker that stacked them. |
| The east road | 21 × 44 m of asphalt | A two-lane road needs 8 m. | Keep the lane; fill the rest with the Box Clinic, the Cold Row and the charger bay. |
| The quay cranes' stair towers | five flights to 13.6 m | Real cranes have exactly this. | Keep. |
| The gangway | 20 m run, 12 m rise | A shore gangway at about 31°. Fine. | Keep; add the watch at its foot. |
| The accommodation block | 10 × 20 m, 21 m | A feeder's deckhouse. Fine, but solid. | Keep; open two rooms off the corridor. |
| The street's props | two bus shelters, two trailers, four barriers | Mirrored about the yard's axis, evenly spaced. | One shelter stays; the east trailer becomes the stranded truck; the barriers go to the Town Barrier. |

There are no ramps, berms or slabs here of the kind RIMEWELL had: the port's shapes are buildings and machines.

### 8.1 Height changes: machines, not ramps (DIRECTION_LOG 70)

The map's one big height change is the ship's deck, 12 m above the quay. Every way up is, and stays, real port
machinery; no ramp is added anywhere:

- **The gangway** (as built): the slow, open way.
- **The quay cranes' stair towers** (as built), then a jet from the seaward walkway.
- **New, proposed: the stores hoist.** The _Sanderling_'s stores crane (a small deck crane by the accommodation,
  as every ship has for provisions) still works its **pallet cage** between the quay by the chandler's van and the
  deck, because CAIRN keeps "taking on stores". The cage (2 × 2 m, mesh sides) rises 12 m in about 10 s, waits,
  and comes down, on a loop of about a minute. It is a scripted mover like the cranes' boxes, so a frame standing
  in it rides it. It is loud (a winch whine and a bell) and you arrive on deck in a cage.
- **BERTH 0's box lift** takes the other height change, from the quay down into the water (extract X4).
- Block B's gantry beams keep their jet from a four-high stack. The gantry's own ladder is not opened: the nest
  should stay hard to reach.

## 9. Gameplay

### 9.1 FRONTLINE (today's mode; kept)

- **Posts:** P1-P5 keep their ids, places and radii (`frontline.ron`). Only their stories change: P1 is the customs
  court, P2 the gate's lanes, P3 the yard crane's set-down, P4 Block B's buffer spot, P5 the open hatch.
- **Spawns:** as built, with three small moves so they stand among things that belong:
  - Team A at P1 and P2 (the staff side): the rects move 3-4 m north into the car park's aisle and east of the
    canteen (about x 10-40 and x 85-97, y -55 to -50). The sheds still screen the post.
  - Team B at P4 (the apron, x 140-150, y 57.5-58): unchanged. The west hatch cover that screened it from P4 is
    replaced by the lashing gear line (2 m), on the same line of sight. The spawn test has to pass again.
  - Team A at P5 (behind the empties): unchanged.
- **Active areas:** unchanged. The Backreach belongs to the apron's area. BERTH 0 is shut.
- **What changes in play:**
  - The apron between the cranes loses its three hatch covers. Cover there is now the cranes' legs and bogies,
    the trucks (25 s each), the chandler's van and the skip (2 m), and the Backreach, a pocket of hard cover 10 m
    back from the lane. The ship looks down on the apron as before. **Watch in the playtest:** is the push from
    the apron to the gangway still possible, or does the Backreach need a second opening nearer STS West?
  - The east strip becomes a covered flank from the road to the apron (Clinic, tractors, Cold Row) instead of a
    bare road. The Cold Row's walkways (2.9, 5.8, 8.7 m) are a new climb, lower than the gantry beams.
  - The sheds differ, so P1's two sides differ: the freight shed has racks and the office corner; the bonded store
    has cages, which are see-through. Team A spawns behind both, so neither team gains.
  - The gate office's window covers the gate roof. The roof gets weaker, on purpose (it sees 170 m of road).

### 9.2 Raids (a proposal; `ENEMIES.md` C2 and `CANON.md` 4.1 already call Harbour Front a raid map)

A small, dense raid, like the smallest maps of the genre: 6-10 players, 20 minutes, 271 × 157 m.

**Drop zones.** West side: **D1** Town Barrier, **D2** the car park, **D3** Berth 1's west end. East side: **D4**
the road's east junction, **D5** the ship's forecastle.

**Extracts** (beam pads, DIRECTION_LOG 43):

| # | Extract | Where | Condition | For | Story |
|---|---|---|---|---|---|
| X1 | **Berth 1 pad** | the yard's quay, (22, 58) | always | east drops (150-215 m) | The old quay's parcel pad, by the west gatehouse. `CAMPAIGN.md`'s quay beam pad. A placed prop: the yard's layout does not change. |
| X2 | **Backreach pad** | (199, 38) | always | west drops (190-215 m) | The berth's freight pad, where urgent boxes were beamed out. `CAMPAIGN.md` 1-3's "apron pad". |
| X3 | **Bond pad** | bonded store, (91, -26.5) | Hold the gate booth's override for 10 s (in the open, under N1). The pad is live for 90 s. | east drops | Customs' sealed parcel receiver, in its cage. |
| X4 | **BERTH 0 lift** | (272, 52) | **DEEP SEAL** (`FRAME_UPGRADES.md`). Ride the cradle down: 15 s under water at the Mule's collar. Opens at 5:00. One at a time. | west drops (265-285 m) | The collar has its own small coil, to confirm each delivery. |

- Every side has an always-open extract that needs no upgrade (X1, X2), as `FRAME_UPGRADES.md` principle 1 asks.
- X4 gives DEEP SEAL a second map, as its principle 5 asks ("a use on more than one map"). It is the far, quiet
  way out for the west side: no hold, no pad to defend, but only for a frame that brought the seal.
- `FRAME_UPGRADES.md` puts upgrade extracts 150 m from every spawn zone. X4 is 265 m or more from the west drops
  it serves, but only about 40 m from D5 (east), which cannot use it. The map is too small to do better.

**Loot tiers.** L1: the road, the staff side, the booths. L2: the freight shed, the yard, Block B (Clinic, Cold
Row), the Backreach, the ship's deck and forecastle. L3: the bonded store's cages, the harbour master's office,
the ship's office. L4: BERTH 0. Today's `loot.ron` spots keep their ids where their object stays and are re-seated
on the new objects where it moves (`hf_cover_*` to the Backreach, `hf_shelter_e` and `hf_trailer_e` to the
stranded truck, `hf_store_*_e` into the seizure cage).

**The boss.** THE STEVEDORE's spots (`ENEMIES.md` C2) stay: the yard's mezzanines, the customs court (now with its
shift room next door on the freight shed's deck), the yard crane's beams. The hooked PICKET and the tally marks
announce it before it is seen.

**Routes and rotations.**

- Three ways east-west: the **road** (fast, watched from N1), the **middle** (the yard's east gate into Block B's
  alleys: slow, close), the **quay** (the yard's quay lane, past the empties, onto the apron: long views).
- Four ways north-south: the yard's two south gates, the transfer lane, the east strip.
- The loop most raids will run: a drop on the landside, the sheds (L2-L3), the gate, then either the yard and its
  pad, or the east strip to the Backreach.
- The west drops have to cross the whole terminal to leave; the east drops have to cross the yard or hold the
  gate. So the two sides meet around Block B and the gate, between minutes 4 and 10.

## 10. The real place test

**These rules are this map's own** (DIRECTION_LOG 70: RIMEWELL's numbers are a reference, not a standard), and they
are set by what a container port is:

- **Small places every 25-35 m,** not RIMEWELL's 100-140 m. A port is dense and paved; the whole play space is
  271 × 157 m; a shift of dockers left things everywhere they worked. Wider spacing would leave three or four
  small places on the whole map.
- **Open ground means truck lanes,** not open country. A port has no empty land; what is empty is kept empty for
  vehicles. So "open on purpose" is narrow (5-10 m) and long, and the test for it is "would a truck drive here?".
- **Views are cut by rows,** not by terrain: sheds, stacks and the hull stand in strips parallel to the water, as
  terminals are laid out. So the rule is per strip (nobody on the ground sees out of their strip), and the two
  long lanes run along the strips, never across them.
- **Short view distances:** 220 m in clear weather is the map's own diagonal; the fog numbers (55-90 m) are a
  third to a half of the two lanes, so fog changes how the lanes play without blinding the alleys.
- **Nests are machines and roofs** (a gantry, crane walkways, a ship's watch decks, the gate's roof), because a port
  has no towers; four for a map this size, about one per 10,000 m².
- **No drop-pod husks** anywhere (DIRECTION_LOG 70). Every wreck here is the port's own: a truck, a van, a
  guard machine.
- **The checklist asks port questions** (are the rails clear, would a truck get through, where did the dockers
  eat) alongside the general ones.

| # | Question | Today | With this layout |
|---|---|---|---|
| 1 | Can you say who built each thing and what for? | Yard, cranes, ship: yes. Sheds, street props, apron covers: "cover". | Yes, section 3 and 4. |
| 2 | Is anything mirrored or evenly spaced without a reason? | **Fails.** Twin sheds, mirrored shelters, trailers and barriers. | The shells keep their size (sheds are built in rows); nothing else is mirrored. Harbour Yard's own mirror stays: it is the team deathmatch map. |
| 3 | Does every piece of cover belong to the place? | **Fails** on the apron (covers on rails) and the street. | Yes. |
| 4 | Would the place work? (Rails clear, lanes clear, doors reachable.) | **Fails:** hatch covers across both crane rails. | Rails and lanes clear. |
| 5 | Is there a perimeter with gates you can name? | Partly: a fence, and "a clip" at the road's ends. | Five named gates. |
| 6 | Do utilities run where they would? | **Fails:** nothing feeds the cranes or the gantries. | Intake, two substations, trenches, masts, hydrants. |
| 7 | Are there traces of the people? | **Fails** outside the yard: no canteen, cars, office or hut. | The staff side, the gate office, the lashers' hut, the mess room. |
| 8 | Is open ground open for a reason? | Partly: the lanes are, the east road is not. | Only the truck lanes are open. |
| 9 | Does any spot see most of the map? | No (the gantry beams see three zones). | No; the Cold Row cuts the beams' east view. |
| 10 | Is every nest a place, with a way up and a counter? | The beams and walkways: yes. The gate roof has no counter. | Four nests, section 7. |
| 11 | Is there a lone object you would ask "how did this get here" about? | The screen stack; the hatch cover on the quay edge; the trailer by nothing. | None. |
| 12 | Does the story show what happened, without text? | No. | The stranded truck, the plates, the tally marks, the hooked PICKET, the cable. |

## 11. What to remove, what to keep

**Remove or move:**

- The east bus shelter (x 85) and the four evenly spaced jersey barriers on the north pavement.
- The east parked trailer (it becomes the stranded truck, askew, with its tractor).
- The three hatch covers on the apron (to the Backreach).
- The bonded store's two long racks and its copy of the freight shed's deck layout (cages and the seizure cage).
- The freight shed's fourth roller door (the gate office's front).
- Two rows of scenery stacks south of the apron between x 170 and 206 (the Backreach's ground).

**Keep:** Harbour Yard whole; the road, kerbs, islands, canopy and booths; both shed shells, their docks and back
doors; the court and its wall; Block B's stacks, rails, gantries and lanes; the quay cranes, towers and bollards;
the empties (the screen stack); the ship; every truck route, stop and timing; the posts; the bund and the fence.

## 12. Building it with MAP_KIT

Harbour Front moves onto the kit after its art pass (`MAP_KIT.md` phase 5). This layout is **placed pieces only**:
a port has no natural ground. The only `scatter` is weeds along the staff side's fence and in the car park (no
collision). Groups that repeat use `grid` (cars, reefers in the Cold Row, cages), `along_path` (the fence, masts,
hydrants, the cable) and `cluster` (the back-door fire, the lashers' gear).

**Pieces the kit already has:** `container`; Harbour's props (`reach_stacker`, `terminal_tractor`, `service_van`,
`lashing_cage`, `twistlock_bin`, `reefer`, `gate_booth`, `boom_barrier`, `bus_shelter`, `site_cabin`, `substation`,
`ev_charger`, `water_barrier`, `jersey_barrier`, `cones`, `hydrant`, `hose_cabinet`, `skip`, `vending`, `bench`,
`pallets`, `crates`, `drums`, `gas_cage`, `pallet_jack`, `light_tower`, `tyre_stack`); `car`, `truck`,
`fence_chain_link`, `floodlight`, `rack_bay`, `stair`, `gallery`, `railing`, `building_shell`, `window_set`,
`door_set`, `roller_door`, `sign_board`, `floor_marks`, `cable_tray`, `cable_sag` (mooring lines), `transformer`,
`locker_bank`, `console_desk`, `crate_stack`, `fire_small`, `pavement`.

**Kit requests** (each needs the user's approval; to be copied into `design/maps/KIT_REQUESTS.md` under
"harbour_yard and harbour_front" once this layout is approved; the map uses the fallback meanwhile):

| Request | Kind | What | Fallback | Other maps |
|---|---|---|---|---|
| KR-harbour_front-01 `reefer_rack` | piece | A steel service frame for reefers, 1-3 tiers, a walkway and plug panels per tier, a stair at one end. Walkways and stair collide. | `gallery` | OPALINE (stores), CHARTER CROSS |
| KR-harbour_front-02 `hatch_cover` | piece | A ship's hatch cover, stacked 1-3 on timber (`stack`, `dunnage`). Today it is drawn in the map's own crate. Box. | `container` | OPALINE |
| KR-harbour_front-03 `truck` setting `stranded` | setting | Bonnet up, one wheel off on a jack, cab door open; `load` 0..1 for how much is left in the box. Also on Harbour's tractor and trailer. | `truck` | all with roads |
| KR-harbour_front-04 `car` setting `abandoned` | setting | Dust, flat tyres, glass whole; `boot_open`. (`wrecked` is too much.) | `car` | CHARTER CROSS, SKYFOOT, HOLLOW SUN |
| KR-harbour_front-05 `machine_wreck` | piece | A wrecked Caretaker (`kind`: picket, hound, lookout), optional chain. Box (low). | `scrap_heap` | every map |
| KR-harbour_front-06 `fence_chain_link` settings `cage`, `turnstile` | setting | A roofed mesh cage with a gate leaf; a full-height turnstile in a fence span. | `fence_chain_link` | RIMEWELL, HOLLOW SUN |
| KR-harbour_front-07 `lane_portal` | piece | A steel portal over a road with cameras and a sign board; only its legs collide. | `lamp_post` | CHARTER CROSS, SKYFOOT |
| KR-harbour_front-08 `harbour_front.berth0` | set piece (map-only) | The pen: shed, water slot, the lift's frame. The lift itself is a scripted mover in code (`CAMPAIGN.md` 1-3). | `hall_shell` | none |

The beam pads use the extraction maps' beam station. No request.

**Code this needs** (for the build's brief; not part of this pass): the Backreach's ground and bound; BERTH 0's
bound and door; the gate office's rooms and the bonded store's inside in `layout.rs` (or in data, if the layout
moves to data first, as `BUILD_NOTES.md` section 5 left open); the two rooms off the ship's corridor; the spawn
rects in `frontline.ron`; raid markers.

## 13. Questions for the user

1. **The hatch covers leave the apron for the Backreach.** It makes the quay real (nothing on a crane rail) but
   takes hard cover out of the push to the ship. *Recommended: yes, and check the push in the playtest; if it is
   too hard, add a second lashing gear line on the quay side between the cranes.*
2. **The Backreach is new ground** (36 × 12 m cut out of the scenery yard behind the cranes). *Recommended: yes.*
   Alternative: stack the covers on the ship's own deck and put nothing behind the cranes.
3. **The two sheds stop being twins** (freight shed with the gate office; bonded store with cages). *Recommended:
   yes.* It costs FRONTLINE nothing: team A spawns behind both.
4. **BERTH 0 at the quay's east end,** past the turning circle, shut in FRONTLINE, open in raids and the campaign.
   *Recommended: yes* (the campaign needs it anyway).
5. **Harbour Front as a raid map** with the drops and extracts of 9.2. *Recommended: yes, after FRONTLINE is
   playtested.* It is small: 6-10 players.
6. **The upgrade extract uses DEEP SEAL** (BERTH 0's lift), not a sixth upgrade. *Recommended: yes.* Alternative:
   PRY JAW on a jammed box that hides a pad.
7. **Weather:** SEA HAAR, SQUALL and NIGHT SHIFT as phases, one per FRONTLINE match as a host setting.
   *Recommended: yes; CLEAR as the default until the fog is tuned.*
8. **The ship's name, MV _Sanderling_,** and the place names (Freight Shed, Bonded Store, the Backreach, the Cold
   Row, the Box Clinic, the Bait Box, Town Steps). *Recommended: yes; all are new and clash with nothing in CANON.*
9. **The decoy loop** (the port run moves the same boxes round for show; the depot run is the real supply to
   BERTH 0) as the port's story. *Recommended: yes; it explains why the trucks never stop.*
10. **Should Harbour Yard's scenery follow** (its view of the sheds, the east strip and the Backreach), so both
    maps show the same port? This is `LAYOUT.md`'s open question again. *Recommended: yes, when Harbour Yard moves
    onto the kit.*
11. **The eight kit requests** of section 12, one by one.
12. **The stores hoist as a fourth way aboard** (section 8.1). *Recommended: yes, as a slow, exposed way that a
    team on deck can hear; it answers `LAYOUT.md`'s worry that the ship is too strong a last stand.*

**Answered 2026-12-09 (DIRECTION_LOG 71):** all questions as recommended; the kit requests wait for thumbnails.
