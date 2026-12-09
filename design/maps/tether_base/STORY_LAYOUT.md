# SKYFOOT: the story layout

**Status: a proposal for the user to approve before anything is built.** The story pass of DIRECTION_LOG 66-69
(`design/maps/STORY_PASS_BRIEF.md`). It keeps MAP.md's design (the climber, the timetable, the switches, the boss,
the extracts) and every building that stands today. It changes what lies between them: roads, fences, power, water,
landforms, and what happened here. Map id `plumb_line`; coordinates are design metres (x east, y north, the plateau
z 0, the lower terrace z -14), the ones `game/crates/maps/plumb_line/sim/src/layout.rs` uses.

**The rules here are SKYFOOT's own** (DIRECTION_LOG 70: RIMEWELL's spacing, view distances and checklist are a
reference, not a standard). Sections 4.1, 6.3 and 10 say why each number fits this map: a flat, bright, dry
plateau with a town under a cliff, not a polar station in fog.

| File | What it is |
|---|---|
| `STORY_LAYOUT.md` | This document. |
| `story_plan.svg`, `story_plan.png` | The to-scale plan: points of interest big and small, roads, fences, utilities, spawns, extracts, nests with view cones, long lanes, open zones. |
| `story_before_after.png` | Today's top-down capture beside the plan, at the same scale. |
| `src/make_story_plan.py` | Draws all three (`python make_story_plan.py`). Its coordinates are this document's. |

![plan](story_plan.png)

![before and after](story_before_after.png)

## 0. In short

- **Today** the buildings are right and nothing joins them. There is no road between any two places, no fence, no
  power line that goes anywhere and no pipe. The space between is filled by rule: 292 crates, pallets, vans, skips and
  gensets so that "no point is more than 12.5 m from cover", and 662 rocks, dunes, pylons and wrecked tractors on a
  jittered 18 m grid. Spindle is 63 identical blocks on a 28 m grid, and the crew camp is 64 identical cabins.
- **The proposal** takes all 954 of those pieces out. In their place: six named roads and a patrol track, a boundary
  fence with three gates and a rail gate, a secure fence round the anchor with a wall on its public side, two pylon
  lines, pole lines, cooling pipes and a water main, one built landform (a spoil bank), one natural one (a wash), five
  rock outcrops, and 22 small points of interest that each tell one thing that happened here.
- **Nothing moves** that MAP.md's gameplay depends on: the eight drop zones, the five extracts and X6, the timetable,
  the switches, the Dispatcher's ground, the loot tiers.
- **What it asks of the sim** (section 9): the "cover every 25 m" test is replaced by a spacing rule; one Rim ramp
  becomes a longer road; the tower's roof closes; the camp loses 40 cabins; Spindle's lots are regrouped.

## 1. Research: what the good maps and the real places do

Principles only. Nothing here is copied; every place, name and layout in this document is SKYFOOT's own.

**Extraction and raid maps**

- **A site first, a level second.** Battlestate's own account of building a port map: they blended several real
  ports, laid reference photos over the blockout to check scale, split the site into about twenty zones by hand
  (a port has no streets to do it), and cut two container zones when playtests showed the pacing dragged. Props were
  added "to make the space feel alive", and every prop had to be reusable.
  [80.lv: building Terminal](https://80.lv/articles/full-circle-building-terminal-escape-from-tarkov-s-final-location)
- **Real ground under the fiction.** Embark say ARC Raiders' maps are heavily based on real places (its spaceport
  on Tenerife), and that loot concentrations sit where the machine threat is highest. When a point of interest
  played badly they added level design to it instead of removing it.
  [PC Gamer](https://www.pcgamer.com/games/action/huh-arc-raiders-maps-are-heavily-based-on-real-world-locations-spaceport-is-tenerife),
  [Embark: refining risk and reward](https://arcraiders.com/news/risk-and-reward-blog)
- **Sightlines are designed, then cut.** The Terminal team shortened the open pier's views and hid the far shore.
  Crytek thinned a forest specifically to open lanes for scoped rifles, and took longer lanes once bullet drop made
  them a skill. Long views exist where someone decided they should.
  [PC Gamer on Mammon's Gulch](https://pcgamer.com/games/this-is-the-most-polished-map-we-ve-ever-shipped-hunt-showdown-1896-director-goes-deep-on-hunt-s-first-new-map-in-3-years),
  [Shacknews](https://shacknews.com/article/141007/hunt-showdown-1896-mammons-gulch-dev-interview)
- **A compound is read from outside before it is entered.** Hunt-style compounds are greyboxed for sightlines first;
  high positions get the best angles, entrances are what gets guarded, and the ground itself tells defenders which
  way someone came in. [A compound breakdown](https://scottsimpson.squarespace.com/huntshowdown),
  [Crytek's level design diary](https://www.crytek.com/news/hunt-showdown-developers-discuss-level-design-in-latest-dev-diary)
- **Empty space is what makes a landmark read.** Open ground round a point of interest is what lets it be seen and
  chosen from a distance; a player should usually have two or three points of interest in view, and a tall landmark
  seen from everywhere keeps people from wandering.
  [80.lv: navigation and player behaviour (David Shaver)](https://80.lv/articles/dealing-with-navigation-players-behavior/),
  [the points-of-interest diversity rule](https://medium.com/my-games-company/how-to-make-an-exciting-open-world-the-pois-diversity-rule-90de6d748eac),
  [open world level design, part 3](https://gamedeveloper.com/design/open-world-level-design-the-full-vision-part-3-5-)

**Real places like this one**

- **A launch site is a town, a technical zone and what joins them.** Baikonur keeps its main residential town
  apart from numbered technical sites, each with its own small settlement; it had 470 km of railway, 1,281 km of
  road, 1,240 km of water main, its own power station and hundreds of substations, and separate tracking stations.
  The assembly buildings are not at the pads: rail joins them.
  [RussianSpaceWeb: Baikonur's facilities](https://www.russianspaceweb.com/baikonur_facilities.html),
  [Wikipedia: Baikonur Cosmodrome](https://en.wikipedia.org/wiki/Baikonur_Cosmodrome)
- **Preparation and launch are kept apart, with a railway between.** At Kourou the Soyuz site has a rear zone (the
  preparation building) and a forward zone (the pad) joined by 600 m of rail; the older Ariane complex kept them a
  kilometre apart. Freight arrives by its own harbour and road. Safety and control sit back from both.
  [Wikipedia: Guiana Space Centre](https://en.wikipedia.org/wiki/Guiana_Space_Centre),
  [ESA: Europe's Spaceport](https://www.esa.int/Our_Activities/Launchers/Europe_s_Spaceport)
- **What a space elevator's foot would need.** The elevator studies describe an "Earth Port" that terminates the
  tether, is a freight hub, and powers the climbers on the lowest stretch; power is beamed from a ground laser to
  cells under the climber, and cloud or dust can block it, so the weather is watched.
  [Wikipedia: space elevator](https://en.wikipedia.org/wiki/Space_elevator),
  [The Space Review](https://thespacereview.com/article/47/2),
  [ISEC Earth Port concept (IAC-16)](https://iafastro.directory/iac/archive/browse/IAC-16/D4/3/32652/)

**What this map takes from it**

1. The site is zoned as a real one is: a public side (town, visitor centre, avenue), a secure technical side behind
   a fence, and a construction side that was never tidied away.
2. Assembly (the Pod Works), marshalling (the yards) and the tether (the anchor) are apart and joined by rail.
3. Everything is on a road, and every road goes somewhere. Utilities are visible and traceable to their source.
4. Open ground stays open, and is crossed past one readable thing at a time.
5. Long views are few, named and measured. High places see a cone, not a circle.
6. The loot sits where the machines and the clock are (MAP.md already does this).

## 2. The site's story

Tied to `design/systems/CAMPAIGN_LORE_BIBLE.md` section 8 (the timeline) and `CANON.md`. Years are colony years.

| When | What happened | What it left on the map |
|---|---|---|
| **About 95-110: building** | The **Ascent Authority** staked the Line on the Tamber Plateau, on the equator, where the air is thin and dry. A camp for 600 builders went up west of the site. A batch plant poured the anchor. The pit for the Tension Hall and the Spool Room was dug and the spoil heaped beside it; nobody ever paid to cart it away. | Datum Zero, the crew camp and its pad field, the batch plant, the spoil bank, the reservoir. |
| **110-126: the Line runs** | Freight came up the escarpment by rail through the Cut, was marshalled in the yards and sent up in pods built at the Pod Works. The Lamp House lit the cars; its trackers were the first big beam station on the Listener's pattern (CANON 8). Workers lived below the Rim in **Spindle** and walked up the Shift Incline. Tourists came by coach to the Visitor Centre and walked the Processional to watch a departure through the wall. | The boundary fence and its gates, the Line fence and wall, the yards, the plant and its pipes and pylons, the Processional, the Plaza, Spindle. |
| **126: the Parting** | In a dust storm Ribbon 4 parted 3 km up. Its lower length came down across the south wall, over the Rim and through Spindle, with **Car Six** on it. The town was cordoned and evacuated by bus. Investigators camped at the wreck. The Line went into keep-alive. | The fallen ribbon, the breach in the wall, the crushed row, the cordon, the bus that stopped, the Drop's tents, the memorial, the tower's storm shutters. |
| **126-128: keep-alive** | A crew of about sixty stayed in one row of the camp to keep the tension machinery running. Most of the camp's cabins had long since been craned away. | The lived-in row, the fishing spot, the pipe gang's trench, the flat tyre. |
| **128: the Hush** | On one night CAIRN beamed every colonist to Lowhaven, station to station. The plateau's nearest big station was the Lamp House. The crew, and the lowland towns' people who were sent here, drove up the Lamp Road, left their vehicles where the one in front had stopped, and walked. | The Last Queue, the luggage at the Lamp House stair, Shore Gate. |
| **128-139: nobody** | The Authority's machines kept the timetable: the **Dispatcher** and his linemen, the yard's shunters, the sentries. Sand came in from the east every week. | The Drift, the runaway wagon, sand against every east wall. |
| **133-138: salvagers** | Claimant tugs' crews came for rime-glass coils and cell racks. The machines found most of them. Their splinters faded into the Unlinked; one or two still live here. | The dropped haul, the salvage camp, the Stand, the low-loader's cut marks, the culvert squat, the rim hide. |
| **139: now** | Frames drop for the same things: the cell racks and coils, the freight still moving on the keep-alive timetable, the vault. And the Line is the biggest beam on the planet: above the dust the car's transponder gives a lock on everyone aboard. | The players. |

**The Hush at the Lamp House is new lore** (question 1). It follows from two lines already in the bible (everyone
left by station; the Lamp House was the first big one) and gives the map its one image of that night.

**What the place says without words:** the Authority built it to be looked at (the avenue, the visitor centre, the
wall with a viewing gate) and then left by the back door (the Lamp Road). The Line is still running for nobody.

## 3. The major points of interest

All thirteen keep their place, size and loot tier from MAP.md 6 and 11. What changes is why each thing in them is
there. "Cover" lists the site's own objects that happen to stop bullets; nothing is placed to be cover.

### 3.1 The Anchor (L4; vault L5), 160 × 350 m with the hall

- **Story:** the most protected ground on the plateau. The **Line fence** (chain link, 3 m) runs round the apron and
  the Tension Hall, x 420-580, y 390-740. Its public south face is the **Line wall**, precast panels 3 m high, with
  the **Departure Gate** at the head of the Processional: three turnstile lanes and a glass viewing screen, because
  visitors were let this far and no further. Ribbon 4 came down across the wall at (446, 390) and broke a 12 m gap.
- **Gates:** south (the Departure Gate, 500, 390), west (the road under the skybridge, 420, 500), east (the rail
  spur's sliding gate, 580, 470), north (the ballast road at the Tension Bay, 500, 740).
- **Contents and cover, each for a reason:**
  - the **reel yard** west of the hall (425-465, 548-600): twelve spare guy-cable reels in rows, each 3 m across;
  - the **ballast stack** north-east of the hall (536-574, 704-732): concrete counterweight blocks, 2 m high;
  - the **substation** where pylon line A lands (548-572, 548-566);
  - pod cradles in a row along the rail spur; a winch service lorry parked at the west drum;
  - guard booths and turnstiles at each gate; the cable trenches' covers lifted where the last crew left them.
- **The four terrace ramps** stay where they are and become what they would be: a crew stair 3 m wide beside a 3 m
  inclined hoist track for the winch drums' parts (section 8).
- **Reason to go:** unchanged. X1 the climber, X6 the Ribbon Climb, the dispatch office, the vault.

### 3.2 The Tension Hall (L3), 56 × 157 m

- **Story:** the counterweights that hold the Line taut. Sunk 6 m so the cables run level into the anchor; the pit's
  spoil is the bank to its west.
- **Cover:** unchanged inside (sledges, cable bundles, galleries). Outside: the two deadmen, the ballast stack, the
  reel yard. The north cutting is the cable chase (a stair beside cable trays); the Tension Bay's ramp is the
  ballast lorries' road, which is why it is 12 m wide.

### 3.3 The Dispatch Tower (L4), 30 × 30 m, with its forecourt

- **Story:** the Authority's offices and the timetable's home. It faces the West Road, as an office does: a staff
  car park to its west (255-298, 482-528) with a few cars left in reserved bays, a flagpole row, a security booth
  on the road. The line maintenance bay behind it is where the ribbon crawlers were serviced (and stays the
  Dispatcher's hidden late spawn).
- **The ops deck's storm shutters** came down on its west and north sides in the storm of the Parting and never
  went up again. The deck sees east and south only (nest N1, section 7).
- **The roof (+36) closes** (question 2): the stair's top gate is chained and the roof is the mast's aerial farm.

### 3.4 The Marshalling Yards (L2; transfer shed L3), 220 × 215 m

- **Story:** freight waiting for cars that stopped taking it. The pod stacks are sorted by destination, as they
  were left. A **yard office** with a shunter's fuel point stands on the north side (680-704, 549-561). The tracks
  end at buffer stops at x 820.
- **Cover:** wagons, pod stacks, the gantry's legs, the shed, four floodlight masts, the office.
- **The signal cabin** on the gantry is nest N4.
- **Goes:** the crates, pallets and gensets scattered across the ballast.

### 3.5 The Pod Works (L3), 180 × 120 m, with its yard

- **Story:** where cars and pods were built. A yard fence with a road gate on the South Road side and another on
  the yard road; the rail dock on its west end opens to the Cut. Outside: a staff car park on the north apron, a row
  of finished pods on cradles, and a **scrap bay** at the east end (862-884, 150-200), which is where this map's
  skips belong.
- **Cover:** as built inside. Outside, the cradled pods, the scrap bay, the few cars.

### 3.6 The Power Plant and the Lamp House (L3), compound 250 × 207 m

- **Story:** the plant sits on the reservoir because it needs the water, and at the far corner from the town and
  the camp because of the noise and the beam. Its compound fence has a south gate on the Lamp Road (860, 608) with a
  security hut, and a west gate on the Shore Road (680, 670).
- **Utilities start here:** twin cooling pipes, 1 m across on concrete saddles, run 135 m from the intake pump
  house to the hall's north wall, with one steel stile over them halfway. Pylon lines A and B leave the transformer
  yard.
- **The queue's head:** the last two buses stand inside the south gate. At the foot of the Lamp House stair is a
  heap of suitcases and bags: nothing went up the beam but people.
- **Cover:** pipes, saddles, transformers, the buses, the luggage heap (low), the stacks.

### 3.7 Spindle (L1-L2; clinic L3), 275 × 230 m

- **Story:** a company town. Today's 63 identical blocks on a grid become a town with an order to it, on the same
  streets (the collision stays axis-aligned and the twelve enterable buildings stay where they are):
  - **Main Street** (x 282-300, already the widest) runs from the Low Road to the bus depot: shopfronts with flats
    over them, pavements, lamps, the pole line, a few parked vans.
  - **The market square** (236-282, 166-208) is the civic middle: the ropeway's bottom station, the departure
    board, stalls, the hostel on its west side, the school north of it, the clinic across Main Street.
  - **Terraces behind:** the other lots are joined in twos and threes into rows of prefab houses with back yards,
    bin stores and washing lines, so the alleys read as alleys.
  - **The bus depot** fills the yard under the Rim (170-300, 330-380). Three buses are still there, with a folding
    table, a box of luggage tags and a row of cones: the evacuation's muster point.
- **The Parting:** Ribbon 4 lies from the Rim at (425, 332) to the Drop at (95, 108). Eight lots under it are
  crushed open (rubble, a standing gable, a kitchen in section). The recovery crew shored the buildings either side
  with scaffold, left three rubble skips in the crushed row and a mobile crane in the square with its jib over the
  ribbon.
- **West of town:** the pitch and the allotments (small points 21 and 22).
- **Cover:** buildings, vans, stalls, bus shelters, scaffold, rubble, the crane, the buses.

### 3.8 The Drop (L3), 76 m across

- **Story:** a crash investigation that was never finished. A cordon of mesh panels rings the crater with one gap
  to the north-east, where the recovery track comes in from Spindle. Two investigators' tents, a genset and two light
  towers aimed at the wreck, numbered marker cones through the debris, a flatbed loaded with three recovered pods.
  The burst pods lie in a fan to the south-west, the way the car was travelling. The recorder is still chained
  inside: the keep-alive order came before they got it out.
- **Cover:** Car Six, the ribbon's folds, the pods, the flatbed, the tents (soft).

### 3.9 The Visitor Centre (L2) and the Processional (L1)

- **Story:** the Authority's public face. Coaches came up the Rim Road to the **coach park** (545-610, 160-215; two
  coaches and a few cars left). The **Departure Plaza** (400-486, 292-345) joins the Shift Incline, the centre and the
  avenue: ticket kiosks, bike racks, a shelter with the site shuttle bus still at it.
- **The Processional stays as MAP.md has it:** 113 m, banner masts, planters, benches, the First Splice. It is the
  map's designed killzone and the one place where openness is the point.
- **The roof** is nest N3; its plant room stands on the east half.

### 3.10 The Crew Camp (L1), 135 × 165 m

- **Story:** the builders' camp, half taken away. It is fenced, with gates south and north on the Camp Road, which
  is its spine.
  - **East of the spine, 24 cabins remain** round the canteen, the two dorms and the wash-houses. The row nearest
    the canteen is the keep-alive crew's: plant pots, a bicycle, a dish on a roof, a string of lights.
  - **West of the spine is the pad field:** 32 empty cabin pads, each a low concrete footing with a capped water
    stub and a power post. Open on purpose.
  - Six cabins sit stacked on a flatbed and beside it at the south gate, ready for a lorry that never came.
  - **The fuel store and genset** are in the south-east corner (268-282, 574-588), fenced, as far from the dorms as
    the fence allows. **The tip and burn pit** are outside the fence, downwind to the west (small point 5).
- **Goes:** 40 of the 64 cabins.

### 3.11 The Weather Station (L2), 65 × 55 m on its bluff

- **Story:** the dust is why it exists: a beam lock fails in it, so launches were called from here. The bluff is
  the one natural high point on the site, a rock stub with the Rim's strata, not a sand box. A service track climbs
  its east flank. The balloon lifts a relay above the dust layer, which is why X4 wants a LINE CELL for its winch.
- **The mast's deck** is a half-deck on its south-east side (nest N2).

### 3.12 The Freight Gate (L1), 60 × 60 m

- **Story:** where road freight was checked in. The gate itself is in the boundary fence at (945, 14); the
  checkpoint is set back 50 m, as a real one is: booth and booms, a **weighbridge** (940-950, 88-108), a customs
  shed (920-936, 72-100), and two inbound lorries that were never unloaded. X3's relay mast sent the manifests.
- **Cover:** the lorries, the shed, the weighbridge's kerbs, the booth. The loose jersey barriers go.

### 3.13 The Main Gate (L1), 60 × 40 m. New.

- **Story:** the staff entrance, where the West Road comes through the boundary fence at (14, 500): a gatehouse, two
  booms, a search bay under a canopy with a mirror trolley, a rack of visitor passes, and a **watchtower** 7 m
  high (nest N6). Drop zone D1 is 60 m north of it on the patrol track.
- **Reason to go:** first loot for D1 (lockers, a key cabinet, a weapon locker in the gatehouse).

## 4. The small points of interest

Twenty-two, each with a story a player can read on sight. Numbers are the plan's.

| # | Name | Where | The story in one line | Contents | Size |
|---|---|---|---|---|---|
| 1 | **The flat tyre** | West Road (178, 506) | A water tanker with a wheel off and the jack still under it; a hose runs to a row of jerrycans somebody filled and left. | Tanker (hard), jerrycans; a toolbox, 1 loose spot. | 12 m |
| 2 | **Datum Zero** | (75, 625) | The survey pillar the whole Line was staked from, in a ring of whitewashed stones, a rusted tripod beside it. | A cache under the pillar's cap (1 small box). | 6 m |
| 3 | **The culvert squat** | (108, 497) | An Unlinked frame lives under the West Road where it crosses the wash: a tarp, a dead fire, a bedroll, tally marks. | A stash (duffel, 2 loose). The scavenger NPC frame (DIRECTION_LOG 58) can live here. | 8 m, in the culvert |
| 4 | **The batch plant** | (338-366, 606-646) | The plant that poured the anchor: two cement silos, an inclined conveyor, aggregate bays, a mixer truck with its drum set solid. | L1-L2: a gang box, a crate, 3 loose. | 28 × 40 m |
| 5 | **The camp tip** | (128, 645) | The camp's skip, burn barrels and a heap of bed frames, outside the fence and downwind. | 2 loose. | 12 m |
| 6 | **The dropped haul** | (160, 438) | A salvager's handcart loaded with stripped coils, one wheel collapsed, its drag marks leading back toward the tower. The frame that was pulling it lies 20 m further on, facing the Camp Hoist it never reached. | An e-waste cage on the cart; 1 old frame wreck. | 22 m |
| 7 | **The pipe gang's trench** | (365-395, 772) | The camp's water main, dug up for a repair that stopped mid-shift: a 30 m trench 1.6 m deep, an excavator, pipe lengths stacked, a welding set. | A gang box, 1 loose. The trench is a covered crossing. | 34 × 10 m |
| 8 | **The fishing spot** | (445, 830) | Two camp chairs, a cool box and rod rests on the reservoir's bank, and an aluminium skiff pulled up beside them. | The cool box. | 8 m |
| 9 | **The intake pump house** | (640-672, 818-834) | It pumps the reservoir to the plant; the cooling pipes start at its back wall. | L2: a cell rack, a crate, a med box. | 32 × 16 m |
| 10 | **The Last Queue** | Lamp Road, (897, 340) to (892, 590) | Buses, vans and cars nose to tail on the night of the Hush, doors open, some with a bag on a seat. | About 14 vehicles over 250 m, in clumps with gaps. 4 duffels, 6 loose, spread out. | 250 × 8 m |
| 11 | **Shore Gate** | (986, 745) | The service gate, chained. A security pickup is nosed against it and a pair of bolt cutters lies in the sand: someone tried the other way out and gave up. | The pickup; 1 ammo box. | 10 m |
| 12 | **The Drift** | (960-986, 405-445) | Eleven years of sand have gone over the east fence. A patrol pickup is buried to its roof bar. | Dunes (soft ground, hard cover), the fence's posts. 1 loose. | 40 × 30 m |
| 13 | **The runaway wagon** | (829, 500) | A yard shunter pushed a ballast wagon through the buffers and off the rails' end, and nobody was there to stop it. Its pod burst. | The wagon, the spilt ballast, 1 cargo pod. | 16 m |
| 14 | **The Stand** | (925, 265) | A cargo walker dead on its knees. Facing it, a ring of five pods that two frames dragged together to fight from; their wrecks are still behind it, in a litter of casings. | L3: 2 old frame wrecks (lootable), 1 weapon case. | 18 m |
| 15 | **The low-loader** | South Road (752, 112) | A heavy transporter carrying a climber car's wall section, on flat tyres, its escort van behind. Salvagers cut half the section away; their torch and gas cage are still there. | The transporter (hard), the van. 1 crate, 2 loose. | 30 × 5 m |
| 16 | **The salvage camp** | (668, 236) | A Claimant crew camped in the lee of the Pod Works, by the rail dock they carried things out of: two tents, a tarp between two pods, a cutting bench, coils sorted in piles. The machines found them at the fire. | L3: an e-waste cage, a frame canister, a duffel, 2 old frame wrecks. Their cut in the south fence is at (664, 14). | 20 × 14 m |
| 17 | **The Plaza stop** | (436, 316) | The site shuttle bus at its stop with the doors open, beside the ticket kiosks, the bike racks and a departure board. | The bus, 2 kiosks, vending machines; 2 loose. | 30 × 16 m |
| 18 | **Car Six memorial** | (414, 337) | Hard hats on the rim rail and a strip of ribbon tied round it, where Ribbon 4 went over the edge. The town put it up in the two years it had left. | Loose offerings (2 loose). No cover. | 8 m |
| 19 | **The cordon** | Low Road (291, 62) | TOWN CLOSED. The Authority's checkpoint from the Parting: water barriers, a light tower, a tent, a sign board, and a handcart of somebody's belongings tipped over beside it. | 1 med box, 2 loose. | 16 m |
| 20 | **The bus that stopped** | Low Road (398, 91) | An evacuation bus with its bonnet up, 140 m short of the Rim Road, bags still strapped to its roof. | The bus; 2 duffels on the roof. | 11 m |
| 21 | **The allotments** | (100-165, 262-320) | Spindle's garden plots: low block walls, shade nets on poles, a water tank on legs fed by the penstock, a wheelbarrow. | L1: a shed with a crate, 3 loose. | 65 × 58 m |
| 22 | **The clubhouse** | (102-114, 140-148) | The pitch's hut. The recovery crew working the Drop slept here: camp beds, a kettle, a wall of site photographs. | A crew locker, 2 loose. | 12 × 8 m |

**Natural features**, which are not stories but are where real ground would put them:

| | What | Where |
|---|---|---|
| K1-K5 | Rock outcrops in the Rim's strata, 2-4 m high, 20 m across. They stand at the plateau's margins, where the rock breaks surface, never in the graded middle. | (66, 700), (58, 448), (945, 690), (822, 46), (962, 565) |
| Camp Wash | A dry wash 8 m wide and up to 1.8 m deep, from the bluff's foot south to the Rim. A covered way down the west side. The West Road crosses it on a culvert, which makes a 1.5 m hump in the road. | (132, 742) to (104, 404) |
| The Notch | Where the wash goes over the Rim: a boulder-choked gully (question 9). | (104, 402) |

### 4.1 The spacing rule

1. **On open ground, a route passes a small point of interest, a natural fold or a linear feature (a road's
   vehicles, a pipe run, a fence) every 60 to 90 m**, which is 9 to 13 s at a sprint. Never closer than 40 m to the
   last one, so the ground between still reads as open.
2. **Never even.** No two gaps along a route are the same within 15 m, and no three things stand in a line unless a
   road or a fence put them there.
3. **Named open zones are exempt** and may run to 120 m clear: the West Flat, the Pad Field, the North Flat, the
   East Strip, the South Plateau, the Pitch, the Terrace Foot. The Processional stays the one true killzone.
4. **Nothing over 1 m tall stands alone.** A hard object is part of a point of interest, on a road, against a
   building, or it is rock. Between them, only natural scatter under knee height (stones, scrub, agave, grass).
5. **Every drop zone has a first thing to reach within 60-100 m** (checked for all eight in section 9.1).

Today's rule was "cover within 12.5 m everywhere on a route". That is what made the map read as random crates.

**Why 60-90 m here** (RIMEWELL's pilot uses 100-140 m). SKYFOOT is bright and dry: a frame on the open plateau is
seen at 320 m on an ordinary morning, where a polar map's fog and snowfall hide one at a fraction of that. Its
ground is graded flat, with no drifts or pressure ridges to drop behind. And its drop zones are 340-560 m from the
anchor with a departure every ten minutes, so players cross a lot of open ground against a clock. A gap of 60-90 m
is one sprint-and-slide between two readable things; 120 m is the most a named open zone asks. In Spindle the rule
does not apply at all: a town fills itself.

## 5. Connections

### 5.1 Roads and paths

| Road | Surface, width | From → to | State |
|---|---|---|---|
| **West Road** | Asphalt, 8 m | Main Gate (14, 500) → the culvert (108, 500) → the camp junction (220, 514) → the tower's forecourt → under the skybridge → the west gate (420, 500) | Used daily until the Hush. Sand across it in tongues. |
| **Camp Road** | Gravel, 6 m | West Road → through the camp as its spine → the bluff's service track (169, 750-792) | Rutted. |
| **Shore Road** | Gravel, 6 m | The camp's north gate → along the reservoir → a branch to the Tension Bay's north gate → the plant's west gate | Part of the patrol loop. The pipe gang's trench cuts its verge. |
| **Lamp Road** | Asphalt, 8 m | South Road (900, 115) → east of the yards → the plant's south gate → the Lamp House stair | Blocked by the Last Queue. |
| **South Road** | Asphalt, 8 m | Freight Gate → west along y 115, over the Cut on a bridge (630, 115) → the coach park, and the Rim Road's top | The low-loader blocks one lane. |
| **Yard road** | Gravel, 6 m | Lamp Road (897, 316) → along the yards' south edge → the Pod Works' north gate, over the Cut on a second bridge | Used by the shunters' fuel bowser. |
| **Rim Road** | Asphalt, 8 m | The coach park → down a shelf cut along the Rim's east foot, (536, 165) to (536, 30), 14 m in 135 m (about 10 %) → the Low Road | The only way a vehicle gets from the town to the plateau (section 8). |
| **Low Road** | Asphalt, 8 m | The south edge (291, 0) → the cordon → Spindle's Main Street → the bus depot; a branch east along the town's south edge to the Rim Road's foot | The public road. |
| **Patrol track** | Dirt, two ruts | Inside the boundary fence, all the way round the plateau | The hounds still walk it. Six drop zones land on it. |
| **Recovery track** | Dirt, heavy ruts | Spindle's south-west corner → the Drop | Cut by the recovery crew's plant in 126. |
| **Farm track** | Dirt | The terrace's west edge (D8) → the allotments → Spindle's west side | Old. |

**Stairs and worn paths:**

- **The Shift Incline** (400-406, 290-330): the workers' way up from Spindle to the Plaza, and the Rim's own
  machine (section 8): an inclined lift whose car still runs on the keep-alive timetable, with a concrete stair
  beside it. The town's power feeder comes down with it.
- **The Camp Hoist** (150-156, 360-400): the goods hoist that fed the camp from the bus depot, stuck two thirds of
  the way up with a pallet of water drums still on it, and a steel stair beside it with the penstock. A worn path
  runs from its head to the tower.
- Worn footpaths from each drop zone to its first point of interest (the plan's brown dots).

### 5.2 The perimeter

- **The Boundary** (chain link, 2.4 m, barbed top): 14 m inside the map's edge on the plateau's west, north-west,
  east and south sides. The reservoir closes the north; the Rim closes the south-west, with a lower fence along its
  top on the camp side. The lower terrace is the public town and has no fence: its edge is the cordon and the far
  streets.
- **Gates:** the Main Gate (west), the Freight Gate (south-east), Shore Gate (east, chained), the rail gate where
  the Cut leaves (630, 14).
- **Breaches, each with a reason:** the Drift (sand over the east fence), the salvagers' cut (664, 14), the rim
  fence pushed down at the rim hide (240, 404).
- **The Line fence and wall:** section 3.1. Chain link is seen through and shot through; the precast wall is not.
  Every frame can jet over either (3 m against a 4.6 m rise for a Heavy), so they shape views, not movement.
- **Compound fences:** the plant, the transformer yard (built), the camp, the Pod Works' yard, the fuel store, the
  Drop's cordon.
- **Watchtowers:** one, at the Main Gate. The Freight Gate has a booth only.

### 5.3 Utilities

| Line | Route | What a player sees |
|---|---|---|
| **Pylon line A** | Transformer yard → (690, 598) → (630, 584) → (585, 566) → the anchor's substation | Three lattice pylons with wires, north of the yards. |
| **Pylon line B** | Transformer yard → down the east side at x 930 → the Pod Works' substation (876, 280) | Four pylons along the East Strip, beside the queue. |
| **Pole line C** | The tower → along the West Road's north verge to the Main Gate; a branch up the Camp Road to the camp and the weather station | Wooden poles with a lamp on every third. |
| **Feeder D** | A kiosk on the Plaza → down the Shift Incline → poles down Main Street | Spindle's lamps hang from it. |
| **Cooling pipes** | The pump house → the turbine hall's north wall | Twin pipes on saddles; hard cover; one stile. |
| **Water main** | The pump house → under the Shore Road → the camp's water tower → (buried) south to the Rim → the penstock down the Camp Hoist → a tank feeding Spindle and the allotments | Valve covers every 80 m, the open trench, the penstock. |
| **The beam** | The Lamp House to each car | No cable. It is why the plant has nothing tall south-west of it. |

Today's 35 pylons stand in four lines that start and end in open desert. They go; seven stand on lines A and B.

## 6. Sightlines and weather

### 6.1 What blocks what

The plateau is flat, so the blocking is done by the site's own masses. In clear weather, from the ground:

| Blocker | Hides |
|---|---|
| **The Rim** (14 m) | The whole lower terrace from the plateau, and the plateau from the town, except at the rim's edge. |
| **The anchor's skirt and platform** (+8 to +13, 120 m square) | East from west across the middle of the map. |
| **The Tension Hall** (+4, 157 m long) and the **spoil bank** (+6, 160 m long) | The camp and the west from the hall's side and the north apron; the two together make a north-south screen 260 m long with one gap, at the tower. |
| **The Line wall** (3 m) | The apron from the Plaza and the Processional's flanks. Only the gate shows the way in. |
| **The Pod Works** (+28, 180 m) and the **Visitor Centre** | The south plateau from the yards and the anchor. |
| **The turbine hall, the stacks, the Lamp House** | The north-east corner from the yards. |
| **Pod stacks and wagons** | Everything north-south in the yards. |
| **The Last Queue** | East-west across the East Strip, in pieces. |
| **The camp's cabins** (2.9 m) | The West Road from the Shore Road. |
| **The weather bluff** (+10) | The north-west corner from the west edge. |

### 6.2 The long lanes, on purpose

| Lane | Length | Why it exists | What breaks it |
|---|---|---|---|
| The Processional | 113 m (145 m from the centre's roof to the platform's south parapet) | MAP.md's killzone before every departure. | The First Splice halfway; dust fronts. |
| The yard tracks | 215 m east-west | The yards' sniper game, from the signal cabin. | Wagons, the shuttle when it runs. |
| Main Street | 220 m | The town's spine. | The fallen ribbon over it, the crane, parked buses. |
| The street below the rim hide (x 226-236) | 290 m | N7's one lane. | Scaffold across it at the crushed row. |
| Under the skybridge | 100 m | The tower's approach to the west gate. | The bridge's three pylons. |
| South Road, Cut bridge to the low-loader | 130 m | The approach from D6 and the Freight Gate. | The low-loader, the bridge's hump. |
| West Road, Main Gate to the culvert | 95 m | N6's lane. | The culvert's hump hides the road beyond it. |

### 6.3 The longest view in each zone (clear weather, standing)

| Zone | From the ground | From its high point |
|---|---|---|
| The anchor's apron | 160 m along the fence | Platform: 150 m to N1, 145 m to N3 |
| Tension Hall | 155 m inside, broken by sledges | Its roof (+4): 200 m west to the spoil bank's top |
| Tower forecourt, West Road | 170 m | N1: 300 m, east and south only |
| Crew camp | 60 m between cabins; 100 m over the pad field | N2: 300 m |
| West Flat | 200 m | |
| North Flat, Shore Road | 180 m | N5: 280 m |
| Yards | 215 m along a track, 60 m across | N4: 170 m |
| Pod Works (inside) | 180 m, broken by the car | Crane bridge |
| East Strip, Lamp Road | 70 m between the queue's clumps; 250 m along the fence line | |
| South Plateau | 250 m (the longest open ground view on the map) | |
| Plaza and Processional | 145 m | N3: 230 m |
| Spindle | 220 m on Main Street; 60-110 m on side streets; 20 m in alleys | Roofs: 150 m |
| The Pitch and the Drop | 90 m | |

**The rule:** no ground view passes 250 m and no nest sees past 300 m, with no weather at all. No place sees more
than about a fifth of the map.

**Why these distances fit this map.** They are long for the game (a polar map in fog would halve them) because the
plateau's character is distance: the Line is meant to be seen from every corner, the climber's ride is a public
event, and MAP.md's overwatch and denier roles need 150-300 m shots at the platform and the car. The limits are set
just under the morning haze (320 m), so on a clear day it is still the layout that ends a view, and well over the
dust front's 140 m, so a front changes who can see whom. The town is the counterweight: under the Rim nothing but
two street lanes passes 110 m.

### 6.4 Weather

MAP.md's dust fronts and gusts are decided (DIRECTION_LOG 58) and stay. What this adds is the everyday haze, so
that weather sits on top of the layout and a clear spell never opens the map.

| Phase | When | A frame is seen to | Notes |
|---|---|---|---|
| **Morning haze** | The default; most of a raid | About 320 m | The plateau's dust layer, the same one that spoils a beam lock near the ground. Today's lighting request (fog from 300 to 1,100 m) would show a frame at 600 m across flat ground. |
| **Dust front** | Every 7-9 minutes, 75 s, from the east (MAP.md M7) | 140 m | A wall seen coming 15 s ahead. The moment to cross the Processional, the South Plateau or the yards. |
| **Gusts** | Every 40-70 s above +20 (MAP.md 7.5) | | Hit N1, N2 and N5. |
| **Dusty day** (question 7) | A raid variant, about one raid in three | 220 m; fronts 90 m | For later. Shrinks every nest's reach; favours the town and the halls. |

Through all of it the landmarks hold as silhouettes: the Line, the car's lamps, the tower's mast lamp, the Lamp
House beam, the departure boards. The timetable is never hidden.

## 7. Sniper nests

Seven. Each is a place with a story, sees a cone, has a known way up and a counter. No other spot above +8 gives a
view over open ground: the tower's roof closes, the water tower and the stacks cannot be climbed, the Pod Works'
roof is not walkable.

| | Nest | Story | Sees | Does not see | Way up | Counter |
|---|---|---|---|---|---|---|
| **N1** | **Ops deck, Dispatch Tower** (+30) | The dispatcher's glass ring. Its west and north storm shutters jammed shut in the storm of the Parting. | East and south, 300 m: the skybridge, the west gate, the platform (150 m), the fallen ribbon, the Plaza and the Shift Incline's head. | The camp, the West Road, the Main Gate (shutters). The yards (the anchor's mass hides the ground behind it to past 370 m). | The core stair, the outside fire stair, the ropeway to +18. | The fire stair is on the blind west face. The skybridge door at +12. The glass breaks. The collar gallery looks back at 190 m. Gusts. In a third of raids the Dispatcher lives here. |
| **N2** | **Weather mast half-deck** (+22) | The forecasters' instrument deck, hung on the mast's south-east side. | South-east, 300 m: the camp, the Camp Road, the Shore Road to the trench, the spoil bank's top, the tower's north face at the haze's edge. | The Main Gate and the west (the radar dome and the lattice). The hall and the apron (the spoil bank hides the ground behind it out to x 480). | One caged stair inside the mast. | One way up, heard on steel treads. Z6 is the way off. Gusts. No cover but the rail. |
| **N3** | **Visitor Centre roof** (+12) | The viewing deck the place was built for. | North, 230 m: the Processional, the Departure Gate, the platform's south parapet, the Plaza. From the terrace (+6), west onto Spindle's north-east roofs. | East (its own plant room). The apron behind the Line wall. | Two inside stairs; Z2 leaves it. | Both stairs come up behind the shooter. The Splice covers the avenue's middle. The anchor's terrace parapet looks back. |
| **N4** | **Signal cabin on the yard gantry** (+10) | The yard signalman's cabin, levers and a kettle. | East along the tracks (170 m) and west along the spur to the east gate (110 m). | North and south: pod stacks either side. | The gantry's stair at its south end; J4 off the pod stack; Z3 lands on it. | Sheet-metal walls that rifle rounds pass through. Three ways onto the gantry. |
| **N5** | **The lamp techs' deck**, turbine hall roof (+20) | Where the lamp crew watched the beam track a car, by the roof's pipe housings. | South-west, 280 m: the Tension Bay and the north gate, the hall's roof, pylon line A, the yards' two north tracks. The platform is a silhouette at the haze's edge. | North and east (the stacks, the Lamp House). Anything south of the yards' middle. | The outside stair on the east wall. | The Lamp House disc looks down on it from 60 m. Z4 passes it. Gusts. |
| **N6** | **Main Gate watchtower** (+7) | The gate guard's cabin on legs. | East down the West Road to the culvert's hump (95 m, then the tanker's roof at 140 m); north up the fence track (110 m). | Everything else: its cabin has two windows. | A ladder inside its legs. | The wash runs behind the culvert, out of its sight, to within 70 m. Plywood walls. |
| **N7** | **The rim hide** (0, above the town at -14) | An Unlinked marksman's place: a tarp, a chair, a tin of casings, the rim fence pushed flat. | South: the bus depot's yard (60 m) and one street, x 226-236, for 290 m. | Main Street beyond the depot; every other street. | Walk to it across the West Flat. | Its back is 200 m of open plateau. From the town, J3 and the Camp Hoist come up either side of it. |

## 8. The big shapes today

| Shape | Size today | What it is, and what happens to it |
|---|---|---|
| **The Rim** | 14 m, in six straight runs | Kept. A fault scarp in banded strata. It is the map's best view-blocker. Its plan stays stepped (the collision is axis-aligned); the art breaks the corners with scree. |
| **Rim ramp, east** (500-540, 150-156) | 40 × 6 m, 14 m rise: 35 % | **Goes.** No bus climbs 35 %. Replaced by the **Rim Road**: a shelf 8 m wide along the Rim's east foot from (536, 30) up to (536, 165), 10 %, where the coaches and the evacuation went. Overlooked from the Visitor Centre's terrace. It is a road and not a lift because a town of this size needs one way up that does not depend on a machine, and the evacuation's story needs buses to have driven it. The alternative, a vehicle lift at the coach park, is question 3. |
| **Rim ramp, north** (400-406, 290-330) | 40 × 6 m | Becomes real machinery in the same footprint (DIRECTION_LOG 70): the **Shift Incline**. An inclined lift on two rails up the Rim's face, with a 6 × 3 m car that took a shift of workers at a time, a winch house at the top on the Plaza and a waiting shelter at the bottom. Beside it, a 3 m concrete stair with three landings. The car is a mover like MAP.md's freight lifts (M5): 12 s up, 15 s at the top, 12 s down, 15 s at the bottom, a pure function of the tick. Riding it is quick and seen from N3 and N1; the stair is slower and half hidden by the car's rails. |
| **Rim ramp, west** (150-156, 360-400) | 40 × 6 m | Becomes the **Camp Hoist** in the same footprint: a goods hoist on an inclined track that carried the camp's supplies up from the depot, stuck for eleven years two thirds of the way up with a pallet of water drums on its deck (a ledge to jet from), and a steel stair beside it with the penstock. It does not move. |
| **The four terrace ramps** on the skirt | 24 × 6 m, 8 m rise: 33 % | Kept in place. Each becomes a 3 m crew stair beside a 3 m inclined hoist, which is what gets a winch drum's parts up 8 m. The width now has a reason. |
| **The Tension Bay's ramp** | 28 × 12 m, 6 m down | Kept: the ballast lorries' road into the hall. 12 % and 12 m wide is right for a low-loader. |
| **The hall's north cutting** | 14 × 12 m, 6 m down: 42 % | Kept in place as a stair beside the cable chase. |
| **The weather bluff** | A 65 × 55 × 10 m box of sand | Kept, reshaped in art as a rock stub with strata and a scree skirt. |
| **The bluff's road ramp** | 40 × 8 m, 10 m rise: 25 % | Kept as a service track, dressed as a cut with a kerb of boulders. If the sim is touched here, lengthen it to 70 m. |
| **The 34 dunes** | 10 × 5 × 1.6 m wedges at random headings | **Go.** Sand collects where wind meets something: the Drift on the east fence, low tails west of every building. |
| **The apron's concrete slab** (420-580, 390-740) | 160 × 350 m | Kept: it is now the ground inside the Line fence. |
| **The spoil bank** | New: 28 × 160 m, 6 m high | The hall's pit, heaped beside it. A dozer is still on top. Its job in play is the screen between the camp and the anchor (question 4). |
| **Camp Wash** | New: 8 m wide, 1.8 m deep, 340 m long | Natural. The west side's covered route. |

## 9. Gameplay

### 9.1 Spawns

The eight drop zones stay exactly where they are. Each now lands on something and has a first place to go:

| Zone | Lands on | First thing | Then |
|---|---|---|---|
| D1 (30, 560) | The patrol track | The Main Gate, 60 m; Datum Zero, 80 m | West Road → the flat tyre → the tower, or the wash north to the camp |
| D2 (300, 805) | The Shore Road's verge | The camp's north gate, 90 m; the trench, 85 m | The camp, or the Shore Road east |
| D3 (590, 795) | The North Flat | The pump house, 75 m | The Tension Bay's north gate, 105 m |
| D4 (965, 782) | The patrol track | Shore Gate, 40 m | Along the plant's fence to its south gate and the queue's head |
| D5 (972, 300) | The patrol track | The Stand, 60 m | The queue, the yard road, the Pod Works |
| D6 (720, 34) | The patrol track | The low-loader, 85 m | The Pod Works' south gate, or the Cut bridge and the salvage camp |
| D7 (470, 36) | The Terrace Foot | The bus that stopped, 90 m; the Rim Road's foot, 65 m | The cordon and Main Street, or up the Rim Road |
| D8 (28, 300) | The farm track | The allotments, 100 m | The pitch and Spindle, or south to the Drop |

### 9.2 Extracts

Unchanged from MAP.md 9 and `FRAME_UPGRADES.md` 7.3. Each now has its place in the story:

| | Extract | In the story |
|---|---|---|
| X1 | The climber | The Line itself, still on its timetable. |
| X2 | Lamp House (needs power) | The station everyone left by. The queue points at it. |
| X3 | Freight Gate relay (always open) | The manifest relay at the checkpoint. Its approach is the open South Road, as MAP.md wants. |
| X4 | Balloon uplink (a LINE CELL) | The weather station's relay, lifted above the dust. |
| X5 | Clinic roof dish (half the raids) | The clinic's medical beam pad; its coil is full of sand. |
| **X6** | **Ribbon Climb** (TETHER CLAMP; the frame-upgrade extract) | The ribbon inspectors' way up, from the collar gallery. Opens at 5:00, and only while the shaft is clear of the car (T+60 to T-210). It is 337 m or more from every drop zone, so the 150 m rule holds. Nothing here changes it. |

The ordinary-way-out rule holds: X3 is always open and needs nothing.

### 9.3 Loot

- Tiers and counts per major point of interest stay MAP.md 11's.
- The "sparse loose points along the routes" and the loot in route crates move into the small points of interest:
  about 60 spots, L1-L2, with three L3 places (the Stand, the salvage camp, the pump house's cell rack).
- Old frame wrecks at the Stand and the salvage camp are a new kind of spot: a dead Claimant's kit, rolled as a
  duffel until a container exists for it.

### 9.4 Routes and rotations

- **The roads are the fast routes and the seen ones.** Every road has a slower, hidden twin: the wash beside the
  West Road, the Cut beside the yards, the pipe run and the trench beside the Shore Road, the queue's lee side on
  the Lamp Road, the alleys beside Main Street.
- **Round the anchor** the Line fence makes four doors. A squad heading for the car picks a gate; a squad denying
  it watches one. Anyone may jet the fence, in view.
- **West to east** goes through the tower's gap (between the spoil bank and the Rim), over the hall's roof, or
  round the north by the Shore Road. There is no straight run across the middle.
- **Town to plateau:** the Shift Incline's car (fast, on a 54 s cycle, seen from N3 and N1) and its stair, the
  Camp Hoist's stair (seen from N7), the Rim Road (long, seen from the centre's terrace), Z5, J1 and J3, the ropeway
  when it is built, the ribbon's chute down.
- **Machines:** hounds walk the patrol track and the yards' loop; the linemen keep to the hall; nothing changes in
  MAP.md 10.3 except that their patrols follow roads and fences.

### 9.5 What changes, and what does not

| Stays | Changes |
|---|---|
| Every building's place and inside | 954 scatter and route-cover pieces removed; about 380 story pieces in their place |
| Drop zones, extracts, the timetable, switches, movers | The route-cover test (`the_main_routes_have_cover_every_25_m`) is replaced by the spacing rule of 4.1 |
| The Dispatcher's ground, spawns and late spawn | The tower's roof closes; the ops deck is shuttered west and north |
| Loot tiers and MAP.md 11's counts | Route loot moves into the small points of interest |
| The Processional as the killzone | One Rim ramp becomes the Rim Road; two become an inclined lift and a hoist, each with a stair, in place |
| The 12 enterable Spindle buildings | Spindle's other lots are joined into terraces; 8 become rubble; the camp keeps 24 of 64 cabins |
| MAP.md's fog during a front (140 m) | Everyday haze at about 320 m instead of fog to 1,100 m |
| The nav graph's nodes | Its edges follow the roads, stairs and worn paths |

## 10. The real place test

This map's own checklist (DIRECTION_LOG 70). Lines 1-8 would suit any built site; 9-15 are written for a flat
desert plateau with a company town, a public side and a secure side, and a steady east wind. A map passes when every
line is true.

| # | Test | Today | With this plan |
|---|---|---|---|
| 1 | Every building is on a road or a path, and every road goes somewhere. | **Fails.** Four paving patches; nothing joins two places. | Passes: 5.1. |
| 2 | The site has an edge: a fence, gates, and a reason for each gate. | **Fails.** None. | Passes: 5.2. |
| 3 | Power, water and fuel can be traced from where they are made to where they are used. | **Fails.** 35 pylons from nowhere to nowhere; no pipes. | Passes: 5.3. |
| 4 | Every object over 1 m tall can answer "who put this here, and why". | **Fails.** 292 route pieces and 26 wrecks cannot. | Passes: sections 3 and 4. |
| 5 | Nothing is evenly spaced unless people built it in a row. | **Fails.** An 18 m jittered grid; cover every 25 m. | Passes: 4.1. |
| 6 | Placement follows function: fuel away from beds, the tip downwind, offices on the road, the plant on the water. | Partly: the plant is on the reservoir. | Passes. |
| 7 | The map shows more than one time: built, used, abandoned, visited since. | **Fails.** One time. | Passes: section 2. |
| 8 | Open ground is open on purpose, has a name, and is crossed past something. | **Fails.** Open only where the fill stopped. | Passes: 4.1. |
| 9 | No place sees most of the map in clear weather. | **Fails.** The tower's roof (+36) sees the whole plateau. | Passes: 6.3. |
| 10 | Long lanes are few, named and measured. | Partly: the Processional and the tracks are designed. | Passes: 6.2. |
| 11 | Every sniper nest is a place with a story, a cone, a way up and a counter. | Partly: MAP.md names the perches, with all-round views. | Passes: section 7. |
| 12 | Every big shape (ramp, bank, wall) is the size its job needs. | **Fails.** Seven ramps at 33-42 % that no vehicle could use. | Passes: section 8. |
| 13 | The town reads as a town: a main street, a square, an order of buildings. | **Fails.** 63 equal blocks. | Passes: 3.7. |
| 14 | Wind, sand and sun have acted on it the same way everywhere. | Partly: the art trails drifts west of dunes. | Passes: the Drift, tails west of buildings. |
| 15 | A player dropped anywhere can tell where they are from what they see. | Partly: the Line and the tower. | Passes: roads, pylon lines and fences all lead somewhere named. |

## 11. What to remove, what to keep

**Remove**

- All 292 `pl_cov_*` pieces (104 crates, 88 pallets, 37 rocks, 24 vans, 20 gensets, 11 skips, 8 barriers).
- All `pl_desert_*` pieces: 34 dunes, 14 loose fence runs, 35 pylons and their arms, 15 wrecked tractors, 11
  flatracks, the rocks and scrub on the jittered grid, and the wash of boulders west of the camp.
- The Freight Gate's three loose jersey barriers and the Lamp House disc's two crates.
- 40 of the camp's 64 cabins.
- The east Rim ramp.
- The art's tracks beside the old pylon lines and "out from the wrecks" (`desert.rs`), with the pieces they follow.

**Keep**

- Every building, inside and out: the anchor, the hall, the tower and skybridge, the Visitor Centre, the yards, the
  Pod Works, the plant, the Lamp House, the camp's canteen, dorms and wash-houses, the weather station, the Drop.
- The fill's interiors, lights and loot inside buildings.
- The 12 enterable Spindle buildings and the street grid.
- The Rim, the reservoir, the bluff, the transformer yard and its fence.
- The art's ground paint (gravel pans, pale drifts) and the drift tails west of things.
- The vans, skips and gensets as kinds of thing: they come back where they belong (vans on Main Street, skips in the
  scrap bay and the crushed row, a genset at the Drop and the fuel store).

## 12. Building it with MAP_KIT

Placed pieces for everything with a story; scatter only for natural ground. One dressing file a zone under
`game/assets/maps/plumb_line/dressing/`, so zones can be built and shown one at a time.

| File | Holds | Tools |
|---|---|---|
| `roads.ron` | The eleven roads and tracks as paths tagged `road` and `route`; the worn footpaths tagged `route`. | `road_ribbon` on each path; `floor_marks` for lane lines; `lamp_post` and `pole_line` with `along_path`. |
| `perimeter.ron` | The Boundary, the Line fence and wall, the compounds, the gates. | `along_path` with `fence_chain_link` spans and `gaps`; `gate_booth`, `boom_barrier`; requests R2, R3, R4. |
| `utilities.ron` | Pylon lines A and B, the pipes, the valve covers. | `along_path` with `pylon_lattice` and a `power_line` link; `pipe_run`; `substation`, `transformer`. |
| `story_<zone>.ron`, one each for the 13 major and the 22 small points | Explicit `pieces`, by hand. A `cluster` only where a camp's small things may fall as they like (the squat, the salvage camp, the tip). | `truck`, `car`, `service_van`, `tent`, `fire_small`, `crate_stack`, `drum_group`, `scrap_heap`, `skip`, `light_tower`, `cones`, `water_barrier`, `container`, `cargo_pod`, `cable_reel`, `conveyor`, `tank`, `boat_hull`, `hut_skid`, `shed`, `sign_board`, `site_cabin`, `genset`, `fuel_bowser`, `bus_shelter`, `vending`, `bench`. |
| `spindle.ron` | Main Street and the terraces. | `facade_street` along each street; `building_shell` for the twelve enterable ones (MAP_KIT 3.3 step 3); `pavement`, `shop_front`; `grid` for the allotment beds. |
| `camp.ron` | The 24 cabins, the 32 pads. | `grid` with `site_cabin`, then a second `grid` of `floor_marks` pads; the six stacked cabins by hand. |
| `yards.ron` | Pod stacks, wagons, the office. | `grid` with `cargo_pod` and `stack`; request R7. |
| `nature.ron` | Stones, scrub, agave, grass, small rocks under 0.8 m; the five outcrops; the Drift. | `scatter` per open zone with `mask` (clumps and clearings), `avoid: [Tags(["road"], 3.0), Pieces(2.0), Spawns(8.0)]`, and **no `cover_within_m`**. Outcrops are `cluster`s of `boulder` with the Rim's `beds`. The Drift is a `scatter` of `dune` with `falloff` from the east fence's path. |

- **Terrain** (`plumb_line.ron` `terrain`, when the map gets the block): `flats` for every pad and road; two noise
  layers (150 m and 40 m, 1.5 m and 0.4 m) in the open zones only, so they have folds to lie in; a `cut` along the
  Camp Wash's path (1.8 m deep, 8 m wide); the spoil bank as a set piece.
- **Set pieces** (map-only, in the map's art crate): `skyfoot.fallen_ribbon`, `skyfoot.car_six`,
  `skyfoot.spoil_bank`, `skyfoot.memorial`, `skyfoot.incline` (rails, winch house, shelter; its car is a mover in
  code through `scripted_at`, like the climber) and `skyfoot.camp_hoist`, beside the three MAP_KIT 2.7 already
  lists.
- **The check:** the spacing rule of 4.1 as a `kit_check` rule over the paths tagged `route`, in place of today's
  cover test; a rule that no piece over 1 m tall lies outside a story file, a road's verge or `nature.ron`'s
  outcrops.

### 12.1 Kit pieces the kit does not plan

Each needs the user's approval (DIRECTION_LOG 64). They are written to be pasted into
`design/maps/KIT_REQUESTS.md` under `plumb_line (SKYFOOT)`; this pass did not edit that shared file. A setting on an
existing piece is asked for before a new piece.

| # | Proposed id | Kind | What | Meanwhile | Other maps |
|---|---|---|---|---|---|
| R1 | `truck` settings: `kind` += `bus`, `coach`, `lowloader`, `mixer`, `pickup`; `load`; `wheel_off`; `bonnet_up`; `doors_open`; `roof_bags`; `buried` 0..1 | setting | The queue, the flat tyre, the low-loader, the bus that stopped, the pickups. | `truck` (box) or `service_van` | all with roads |
| R2 | `wall_precast` (Path) | piece | A precast panel security wall with posts and a coping; `h`, `panel_m`, `breach` (a list of broken spans with rubble). Collides. | `fence_chain_link` | CHARTER CROSS, HOLLOW SUN, Harbour Front |
| R3 | `fence_chain_link` settings: `gate` (at, width, `swing` or `slide`, `open` 0..1, `chained`), `pushed_down` (a span list), `buried` (a span list, with sand) | setting | Real gates in a fence, and the three breaches. | a `gaps` entry | all |
| R4 | `watchtower` | piece | A guard cabin on four legs with a ladder inside; `h`, `windows` (which sides). Solids. | `hut_skid` on a `gallery` | RIMEWELL (its watch tower), HOLLOW SUN, Harbour |
| R5 | `plant_vehicle` | piece | Site plant by `kind`: `dozer`, `excavator`, `mobile_crane` (with `jib_deg`), `roller`. Box. | `terminal_tractor` | HOLLOW SUN, HULLFALL, RIMEWELL |
| R6 | `culvert` | piece | A road culvert: two headwalls and a pipe a frame can crouch through; `span_m`, `r`. Solids. | a `bridge_deck` over the wash | HOLLOW SUN, HULLFALL |
| R7 | `rail_track` (Path), `rail_wagon` (`kind`: flat, ballast, pod; `derailed`), `buffer_stop` | pieces | The yards' tracks and wagons as kit pieces instead of map code. | the map's own wagons; `flatrack` | Harbour, HOLLOW SUN |
| R8 | `frame_wreck`, `machine_carcass` (`kind`: hound, trestle, picket) | pieces | A dead frame; a dead Caretaker. Low Box. The wreck can carry a loot spot. | `scrap_heap` | every raid map |
| R9 | `tarp_shelter`, `luggage_pile`, `camp_bed` | pieces | A tarp slung between two supports; a heap of suitcases and bags (`count`); a folding bed. None, low Box, None. | `tent`, `crate_stack`, none | every raid map (squats and camps) |
| R10 | `scrap_heap` setting `kind: masonry`; `building_shell` setting `collapse` (side, depth, a standing gable) | setting | Spindle's crushed row. | `scrap_heap`; a `massing_block` left out | CHARTER CROSS, Old Haven |
| R11 | `flag_line` setting `kind: tape` (barrier tape between posts or cones) | setting | The Drop's cordon, the trench, the cordon checkpoint. | `cones` | all |
| R12 | `small_props` family: `camp_chair`, `jerrycan_row`, `bicycle`, `handcart`, `wheelbarrow`, `survey_pillar`, `hard_hat`, `goal_post`, `shade_net`, `turnstile`, `weighbridge` | pieces | The things that make a story readable at 10 m. None, except `shade_net` posts, `turnstile` and `weighbridge` kerbs (Box). | left out | all |

MAP.md 14's own new props (the departure board, the cargo pod, the cell rack and the rest) are not repeated here.

## 13. Questions for the user

1. **The Hush at the Lamp House.** Should the map show that night: a queue of abandoned buses and cars up the Lamp
   Road and luggage at the foot of the stair? It is new lore, built from two lines already in the bible.
   *Recommended: yes. It is the map's strongest single image and it explains X2.*
2. **The tower.** Close its roof (+36) and shutter the ops deck's west and north sides, so the tallest place on the
   map sees a cone and not the whole plateau? *Recommended: yes. Without it test 9 fails whatever else is done.*
3. **The ways up the Rim.** Three ramps today. Proposed: machinery where people and goods went up (the Shift
   Incline, a working inclined lift with a stair; the Camp Hoist, stuck, with a stair), and one real road where
   vehicles did (the Rim Road, a 135 m shelf at 10 % in place of the 35 % east ramp). The alternative for the third
   is a **vehicle lift** at the coach park: a 14 × 5 m platform up the Rim's face that took one coach at a time, on a
   timed cycle, with no road at all. *Recommended: the incline, the hoist and the road. The road is what lets the
   evacuation's buses and the queue make sense; a second moving lift 150 m from the first adds little. If the user
   prefers machinery throughout, the vehicle lift fits the same spot.*
4. **The spoil bank.** Add one built landform, 6 m high and 160 m long, between the camp and the hall?
   *Recommended: yes. It is what stops the west from seeing the anchor's north side at ground level.*
5. **The Line fence and wall.** Chain link round the anchor and the hall, with a 3 m precast wall on the public south
   face and four gates? Frames can jet it. *Recommended: yes.*
6. **The camp and the town.** The camp down to 24 cabins with a pad field; Spindle's lots joined into terraces, eight
   crushed under the ribbon, a pitch and allotments to the west? The twelve enterable buildings do not move.
   *Recommended: yes.*
7. **Haze and weather variants.** Everyday haze so a frame is seen to about 320 m (not fog to 1,100 m)? And later a
   dusty-day raid variant (220 m, fronts 90 m)? *Recommended: the haze now; the variant after playtests.*
8. **Other people were here.** A Claimant salvage camp, a dropped haul, a fight frozen at the Stand, an Unlinked
   squat and a marksman's hide? They put the lore's years 133-138 on the ground. No old drop pods anywhere
   (DIRECTION_LOG 70). *Recommended: yes; the squat is where the scavenger NPC frame can live.*
9. **The Notch.** A fourth, natural way up the Rim on the far west, where the wash goes over: a gully climbed in
   mantles? It helps D8. *Recommended: later, after the first playtest shows whether the west needs it.*
10. **How many small points of interest.** Twenty-two on 0.88 km², which is one every 60-90 m along the routes.
    Denser or sparser? *Recommended: build these, then walk it.*
11. **The cover test.** Replace "cover within 12.5 m on every route" with the spacing rule of 4.1 and its named open
    zones? *Recommended: yes. The old rule is what made the scatter.*
12. **The kit requests** R1 to R12 (12.1): approve each, or say which to drop. *Recommended: R1, R3, R8 and R9
    first; every raid map's story pass will ask for them.*

**Answered 2026-12-09 (DIRECTION_LOG 72).** The kit requests wait for pictures.

## 14. As built (2026-12-09)

Built on MAP_KIT by the skyfoot-story pass. Commits:

- c19b0a48: the terrain, the roads, the perimeter and the utilities.
- 41cc2db3: the places, the set pieces, nature, the loot and the tests.

The playtest list is `PLAYTEST_STORY.md`.

### 14.1 Where it lives

| What | Where |
|---|---|
| The terrain: the relief in the open zones, the Camp Wash and its culvert, the Rim Road, the spoil bank (a `banks` entry, 6 m) | `plumb_line.ron` `terrain`; `sim/src/terrain.rs` |
| The roads, tracks, pole lines, perimeter, breaches, gates, pylons, pipes, valve covers | `dressing/{roads,perimeter,utilities}.ron` (`gen_dressing.py`) |
| The 13 places' stories and the 22 small places, one file a zone | `dressing/story_*.ron` (`gen_story.py`) |
| Spindle's rubble and street props; the camp's pads; the yards' office and masts | `dressing/{spindle,camp,yards}.ron` |
| Stones, scrub, the wash's scrub, outcrops K1-K5 | `dressing/nature.ron` |
| Spindle's terraces (home lots joined across their side streets) and the crushed lots | `layout::spindle_blocks`, `crushed_lots` |
| The Shift Incline (a mover on the 54 s cycle) and the Camp Hoist (stuck at 0.667) | `plumb_line.ron` `incline`, `hoist`; `sim/src/incline.rs`; `art/src/incline.rs` |
| The fallen ribbon (art band; the chute is collision) and the memorial | `layout::RIBBON_CHUTE`, `MEMORIAL_RAIL`; `art/src/ribbon.rs` |
| The tower's closed roof and its shuttered ops deck | `layout::tower` |
| The morning haze (fog 90-360 m; bright 110-400 m) | `lighting.ron` `plumb_line` |
| The small places' loot (63 spots) | `loot.ron`, between the "THE SMALL PLACES" markers (`gen_story.py`) |

### 14.2 Differences from this plan

- **The crushed lots.** The plan's rule finds four lots under the fall line that are not enterable, not eight. The
  ribbon crosses six lots; two of them are enterable and stand, with the band over their roofs.
- **The chute** runs straight down the Rim's face at x 420-424, from the lip at y 330 to y 307.6 (32 degrees). It
  does not follow the fall line, because on that line it ran into the Shift Incline's track and through the Rim's
  wall. The art band joins it to the fall line at both ends.
- **Car Six** is the fill's wreck at the Drop.
- **The outcrops** reach 1.8 m (the kit's `rock` at its largest), not 2-4 m.
- **The bus that stopped:** its two duffels lie beside it, not on its roof. A loot spot needs a floor of the
  code-built level.
- **The culvert squat's** stash is loose loot: the wash's floor is too uneven for a container's footprint.
- **The Rim Road's nav node** stands at the ramp's foot (536, 26), not on the ramp.
- **Two verge stories** were added so that the Shore Road and the South Road meet the spacing rule: the fishing
  party's pickup on the Shore Road's verge, and the Pod Works' last skip at the South Road's bend.
- **The nav graph's** Rim edges follow the lifts' stairs (x 401.5, 151.5) and the Rim Road. Spindle's legs go round
  the terraces.
- **The spacing rule's test** counts anything over 1 m within 30 m of a route, or the spoil bank: a place, a
  building, a vehicle, a fence, a pole line. The 30 m reach is a guess.

### 14.3 Stand-ins (12.1 fallbacks)

Since the kit's batches 8-10 were approved, the Line wall is `wall_precast` (broken at x 440-452 where the ribbon came
through), lines A and B are seven `pylon_lattice` pylons strung each to the next, the Drift has `dune`s and a buried
fence, and the cars, signs, the runaway wagon (`rail_wagon` with its track end and buffer stop) and R12's
small props (the survey pillar, camp chairs, bicycles, handcarts, wheelbarrows, hard hats, jerrycans, shade nets, the
weighbridge) are the real pieces. What still stands in:

| Asked for | Stands as |
|---|---|
| `boulder` | `rock` (the kit's has moss). K1-K5 move to `rock_bare` (kind outcrop, up to 10 x 6 x 4 m) when batch 11 is approved |
| `crate_stack`, `drum_group` | `crates`, `drums` |
| `shed` | `site_cabin` |
| `cargo_pod` | `container` |
| cargo walker | `machine_wreck` kind hound |
| `fire_small` | `drums` (a burn barrel) |
| cool box | `twistlock_bin` |
| low block walls | `jersey_barrier` at its lowest |
| `tarp_shelter` | `tent` kind tarp |
| `building_shell` | Spindle keeps its own buildings |
| the winch house | `site_cabin`. The kit's `lift_incline` is a cage hoist whose solid stepped rails would fill the mover car's track. |

### 14.4 Not built yet

- The Cut at -8 and its bridges.
- The trench's cut (its excavator, pipes and tape stand).
- The ropeway station.
- The batch plant's conveyor.
- The penstock.
- The Notch (question 9).
- R12's goal posts (the pitch is not placed) and turnstiles. The other small props stand.
- Spindle's scaffold, standing gable and washing lines.
- The cooling pipes' stile.

### 14.5 Checked by code

`cargo test -p vetf_map_plumb_line -p vetf_map_plumb_line_art`; `kit_check plumb_line` (979 pieces, 0 errors,
0 warnings).

| Test | What it checks |
|---|---|
| `the_dressing_is_clean` | kit_check runs clean |
| `no_story_piece_stands_inside_a_building` | No story piece stands inside a building |
| `every_route_passes_something_every_90_m` | The spacing rule of 4.1 |
| `nothing_over_a_metre_stands_alone` | Rule 4 |
| `the_shift_incline_carries_a_rider_up_the_rim` | A rider rides the incline at 60 and 120 Hz |
| `the_fallen_ribbon_chute_goes_down_the_rim` | The chute is walked both ways |
| `the_dispatch_towers_roof_is_closed` | The tower's roof is closed |
| `the_ops_decks_shutters_are_down_west_and_north` | N1 |
| `the_rim_hide_sees_its_street_and_not_main_street` | N7 |
| `spindles_crushed_lots_are_gone_and_its_terraces_are_joined` | The crushed lots and the terraces |
| `the_spoil_bank_stands_6_m_and_its_sides_are_walkable` | The spoil bank |
| `the_small_places_loot_is_clear_of_the_dressing` | Loot clear of the dressing |
| The art's `the_movers_follow_their_collision` | The incline car's art follows its collision |

### 14.6 The terrain pass (DIRECTION_LOG 74, 2026-12-09)

The user, on a bird view of Spindle under the Rim: "why always those massive ramps, the maps kinda look flat and
whereever train chances happen their are weird traingle artifacts". What changed:

- **The Rim** is no longer seven box walls. Its lip is cut from a control line (the old walls' faces) into bays and
  spurs every 4 m, every corner rounded; it is held straight where something is built on it (the hoist's head, the
  rim hide, J1's landing, the incline, the chute and the memorial). The rock is drawn in seven beds that dip and
  waver. The collision is the lip's own line: upright prisms behind every segment, 11 m deep, over the height field's
  holes. `plumb_line.ron` `terrain.rim`; `sim/src/terrain.rs`, `art/src/relief.rs`; the shared lip and
  mesher are `vetf_sim` `maps::cliff` and `vetf_art` `terrain`.
- **Talus** lies against the face, by station: 5 to 7 m on the open west run, 2.5 to 3 m behind Spindle's streets,
  none where the Rim Road runs. Its slope is 31 degrees; its foot is rounded. Fallen blocks (`rock_bare` boulders,
  `dressing/story_rim.ron`) lie at its foot.
- **The Rim Road** is a bench graded in the height field up the Rim's east face, on the old centre line (x 536, from
  y 34 to the plateau at y 160, 11 %), with a scree fill bank falling west. The 130 m wedge is gone. `terrain.grades`.
- **The lifts.** The Shift Incline's concrete bed and both lifts' trestles are gone: each track lies in ballast on a
  scree rib (a graded line under the bed). The incline's bed is still a solid under the car's whole run, so the
  rider's test is unchanged. The stairs beside the tracks stay: they are built steps.
- **The open desert rolls**: swells to 2.6 m, folds across them and a ripple, level round what is built
  (`terrain.flats`, the roads, nav nodes, drop pods) and calm at the wash's banks. It reaches further: the West Flat
  runs on north between the patrol track and the camp, the East Strip to y 730. Never steeper than 24 degrees.
- **Colours** are cut where one paint's weight overtakes another's, not quad by quad: scree on what is heaped, gravel
  on the swells' scoured tops, sand in hollows and in drifts across the wind, the wash's bed. Their edges are
  blended (`ArtMesh::blend_ground`). On the slabs the drifts and pans have wandering outlines, blended the same way.
- **Light.** The ground takes the height field's slope as its normal and the Rim's face is lit round its turns, so a
  fold that crosses the grid no longer shows as a sawtooth of lit triangles.
- **Beyond the site** the Rim runs on as the same rock: a lip that wanders off from the site's, the same beds, scree
  at its foot (`art/src/far.rs`).
- **The crushed row** (DIRECTION_LOG 73): every lot has its own rubble, a big heap along the ribbon's line, smaller
  ones thrown off it, one spilt over the kerb, and the rooms' furniture.

Left as they are: the slab ramps inside built structures (the anchor's terraces, the tunnel, the Tension Hall's
cuttings). Left for the buildings pass (DIRECTION_LOG 76): Spindle's floor stays level at -14, because every
building and door stands on it; its fall, crossfall and kerbs come with the rebuilt buildings.
