# LANTERN REEF: the story layout

**Status: a proposal for the user to approve.** Nothing here is built. It is the story pass of DIRECTION_LOG 66-69
(`design/maps/STORY_PASS_BRIEF.md`) for LANTERN REEF (`deep_city`, code `lantern_reef`). It keeps the city that is
built (domes, tubes, docks, the Undercroft, the movers, the breach, the extracts) and redesigns what lies between and
around it. Every number is a starting value. RIMEWELL's pilot (`design/maps/ice_station/STORY_LAYOUT.md`) did not exist
when this was written, so this document follows the brief's list. Its spacing, view distances and checklist are this
map's own (DIRECTION_LOG 70: RIMEWELL's are a reference, not a standard); sections 4 and 10 say why they fit a
seabed. No drop-pod husks are used anywhere (DIRECTION_LOG 70).

| File | What it is |
|---|---|
| `STORY_LAYOUT.md` | This document. |
| `story_plan.svg`, `story_plan.png` | The to-scale plan: points of interest, roads, perimeter, utilities, air stops, nests and view cones, long lanes, open zones, spawns, extracts. |
| `story_before_after.png` | Today's top-down capture beside the plan. |
| `src/make_story_plan.py` | The layout as data. Draws all three pictures and prints section 5's table. Change the layout there. |

![plan](story_plan.png)

![before and after](story_before_after.png)

## 0. In short

- **The city is fine; the seabed is not.** Inside, the place already reads as a town. Outside, today's map is 376
  pieces on a 24 m grid, 37 loose rocks, four sheet-metal huts and crates every 20 m in the tubes. None has a reason.
- **The seabed becomes a working site.** A service loop round the city (**the Round**), a perimeter (tide fence, drift
  net, edge rail, buoy line) with gates, utilities that run from a source to a user, a construction yard, a crawler
  park, the founders' first habitat, a kelp farm in rows and 27 small stories.
- **Air is the road network.** Deep water wears the frame's seal (DIRECTION_LOG 60: 8 s, then 3 HP a second). A site
  where people worked outside would have air on the way. So the Round has a dry pocket every 50-70 m: a way bell, a
  vehicle's cab, a porch. On the road you are lit, expected and patrolled. Off the road you are unseen and it costs.
- **The water is the weather.** Three phases: GLASS (75 m), BLOOM (40 m) and a SILT STORM that crosses the map down
  the current (18 m). The layout blocks views first: no spot outside sees past its own zone even in GLASS.
- **Five sniper nests**, each a place with a story, a cone, a way up and a counter. Three are outside and have no air
  at the firing spot, so a nest has a timer.

## 1. Research

Principles only; every design here is original (CLAUDE.md). The game sources are mostly search summaries and three
pages read in full; where a claim is thin it is marked.

**Extraction shooters and open maps**

- **A map is a composite of real places, zoned.** Battlestate's environment team describes building Terminal from many
  real port references, splitting it into zones with their own dressing, and using big visible structures (cranes, a
  ship) as anchors. They cut a long container zone because it forced a slow out-and-back walk.
  [80.lv: building Terminal](https://80.lv/articles/full-circle-building-terminal-escape-from-tarkov-s-final-location)
- **Navigation is by landmark, not by a map screen.** Tarkov gives no position on a map, so the layout and its
  landmarks carry it. [TechRadar on Ground Zero](https://www.techradar.com/gaming/on-the-fence-about-escape-from-tarkov-ground-zero-is-the-perfect-map-for-newcomers)
- **Arc Raiders bases its maps on real locations**, and its conditions (weather, storms, night) change how one map
  plays from raid to raid. Its developers say they add level design to hot spots rather than remove them. (Headline
  and summaries only.) [PC Gamer](https://www.pcgamer.com/games/action/huh-arc-raiders-maps-are-heavily-based-on-real-world-locations-spaceport-is-tenerife),
  [map conditions guide](https://allthings.how/arc-raiders/map/map-conditions/)
- **Hunt: Showdown builds compounds from the first-person sightline**, places guards by role (high ones watch, heavy
  ones hold entrances), and uses **sound traps** so defenders can tell which way someone came in. Its later maps trim
  compounds on purpose where a long rifle lane is wanted. [Crytek dev diary](https://www.huntshowdown.com/news/hunt-developers-discuss-level-design-in-latest-dev-diary),
  [Shacknews on Mammon's Gulch](https://shacknews.com/article/141007/hunt-showdown-mammons-gulch-dev-interview)
- **Spacing.** The well-known free-roam rule: content at most about a minute's travel apart, and it must be visibly
  different from filler; set dressing alone is not content.
  [Game Developer: content spacing](https://www.gamedeveloper.com/design/the-importance-of-content-spacing-and-level-design-in-free-roam-games-)
- **Small stories are vignettes:** optional, self-contained, read from set dressing alone (Game Maker's Toolkit, "How
  Level Design Can Tell a Story").

**Real underwater sites**

- **Aquarius Reef Base** (Florida): a habitat on a baseplate with a **wet porch** (a moon pool held open by air
  pressure), a **life support buoy** on the surface with generators and compressors, and **way stations** outside,
  named the Gazebo and the Pinnacle: pockets of air where divers stop, refill and talk. Storms have torn the buoy off
  and destroyed the way stations. [FIU: facilities](https://environment.fiu.edu/aquarius/working-with-aquarius/facilities-vessels/),
  [NOAA: meet Aquarius](https://sanctuaries.noaa.gov/missions/2010aquarius/meet_aquarius.html),
  [Wikipedia](https://en.wikipedia.org/wiki/Aquarius_Reef_Base)
- **Conshelf II** (Cousteau, Red Sea, 1963): a small village, not one building: the Starfish House, a domed hangar for
  the diving saucer, a tool shed, and a deep cabin lower down the reef. [Cousteau Society](https://cousteau.org/legacy/technology/conshelf),
  [Wikipedia](https://en.wikipedia.org/wiki/Continental_Shelf_Station_Two)
- **Subsea fields** are laid out as sources, manifolds and users joined by flowlines and umbilicals; lines are routed
  round hazards and protected with rock dump and concrete mattresses.
  [SLB: subsea infrastructure](https://www.slb.com/resource-library/oilfield-review/defining-series/defining-subsea-infrastructure),
  [PetroWiki: subsea systems](https://petrowiki.spe.org/Subsea_systems)
- **Fish farms** set their pens in line with the current on a mooring grid of anchors.
  [NOAA: offshore aquaculture guidance](https://www.fisheries.noaa.gov/s3//dam-migration/technical_guidance_for_offshore_aquaculture_installations.pdf)
- **Visibility under water** is about 20 m and more in clear tropical water and under 8 m in turbid water; plankton
  blooms sit in layers; stirred-up silt hangs as a layer of near-zero visibility.
  [Dive Training: what is visibility](https://dtmag.com/thelibrary/visibility-illuminating-facts-unclear-situation/),
  [Scuba Diving: low viz](https://www.scubadiving.com/theres-magic-in-low-viz-for-divers-that-know-how-to-look)

**What this design takes from it**

1. A site is a village of buildings with different jobs, set by the current: intakes and farms upstream, outfalls and
   noise downstream, homes apart from the plant.
2. People who work outside have air on the way. Way stations are the seabed's bus shelters.
3. Lines (pipes, cables, tracks) join a source to a user and are protected where they are exposed. That protection is
   the cover.
4. Something of interest within about 15 seconds' walk on a road, about 25 off it, and it is never filler.
5. Sound traps become **silt beds**: fine silt that puffs when crossed and hangs for a few seconds.
6. Conditions change a raid: the water's phase is this map's weather.

## 2. The site's story

Tied to `CAMPAIGN_LORE_BIBLE.md` 1 and 6 and `CANON.md`; new names are proposals.

- **Who built it, and why there.** The colony built Lantern Reef on Lisle's warm shelf in years 92-125, where a line
  of volcanic vents meets clear, shallow water. It fed and watered the island towns. A current the colonists called
  **the Set** runs off the reef in the north-west and out over the drop-off in the south-east, and the town is laid
  out by it: the farms, pens and intakes upstream in clean water; the plant, the docks, the brine outfall and the
  dredged channel downstream, so their silt and heat are carried off the shelf; the homes (the Bubbles) in the quiet
  north-east, away from the plant and close to the reef.
- **How it grew.** It is still readable on the ground.
  1. **First Camp** (year 92): a survey crew in one steel habitat by the vents they came to tap. The town kept it as a
     monument.
  2. **The works** (years 93-104): the Ventworks for power and fresh water, then the Dry Dock as the yard where dome
     ribs and tube rings were put together. Its **Laydown Yard** still holds the ribs that were never used, and its
     **Slip** still has a bogie on the rails.
  3. **The town** (years 104-120): the Commons, the spokes, the Greenhouse, the pens, the kelp rows, the Archive cut
     into the reef rock where it is cool and still.
  4. **The Bubbles** (years 118-125), and the **Kittiwake**: the old supply sub, climbing the shelf edge in a silt
     storm in year 119 with the Bubbles' glass on deck, struck the lip, rolled onto the shelf and slid. The colony
     stripped her, left her as a dive site and bought the Mule.
- **What happened.** On the night of the Hush (year 128) everyone left in an hour. A beam carries no baggage. The
  queue rails at the Dry Dock's freight receiver and at the Lift Island are still up, with rows of bags left beside
  them. Nothing says where the people went.
- **Who is there now.** **KEEL**, CAIRN's local hand, runs the town because it feeds Lowhaven: the farms grow, the Mule
  keeps its timetable, the mower still cuts the strip by the Greenhouse, and SKATEs patrol the parts of the Round that
  KEEL still uses. KEEL stopped tending what Lowhaven does not need: the north of the Round is silted and dark, the
  kelp rows are overgrown, a harvester sits where it bogged down eleven years ago. **Claimant** salvage crews (from
  year 133) left a camp in the Kittiwake's lee and a cutting rig at the trunk cable. The
  **Unlinked** squat in a tube ring in the Laydown Yard.
- **Why players drop in.** The seed vault, the plant's parts, the Mule's cargo, and what eleven years of other
  people's failed salvage left lying about.
- **What a player can read without a word of text.** The town was planned, it was left in a hurry, something still
  keeps half of it running, others came before you and did not all get out, and a fat cable signed LISLE DEEP goes
  over the edge to somewhere below.

## 3. Major points of interest

Letters as on the plan. The nine built ones keep their layout, movers and loot tiers from `MAP.md`; what changes is
what stands in them and why. "Cover" lists objects that belong there.

| | Point of interest | Its story | Contents and cover (objects that belong) | Reason to go | Size |
|---|---|---|---|---|---|
| A | **The Commons** | The town square under the big dome: park, pond, the Glass Lift to the buoy, shops in a ring. The lift was half of the way out on the night of the Hush. | The park as built (it is a designed park, so its symmetry is honest). New: the lift's **queue**: belt rails across the north bridge and rows of bags on the island; the café with the chairs pushed back; the Exchange's deposit boxes open and empty; a clinic triage table; the mower's garage in the plinth; the **Warden's Box** on the promenade (nest N5). | X1 Glass Lift; L3 loot (Exchange, clinic, security kiosk) | 100 m dome |
| B | **The Greenhouse** | The farm. Still run by KEEL: the carousels turn and the nursery pool is full, because Lowhaven eats from here. | The racks and beds as built. New: the seed shed dressed as a potting room; one bed that burst its tray and grew across an aisle; crates of **replacement panes** stacked in the west aisle (its glass is the first, greener batch that was due to be changed: this is why the aisle is a breach site). | L2 loot (hydro cabinets); breach site | 76 m dome |
| C | **The Archive** | The seed vault and labs, cut into the reef rock. The vault opens on a clock because the cold cycle was never switched to manual. | Labs, reading hall and vault as built. New: the **Specimen Hoist** under the sea hatch (small point 12) explains the one-way hatch; a field bench of reef samples at the west porch. | L4 loot on the vault's clock | 70 x 36 m |
| D | **The Bubbles** | The homes, the newest part of town, in the quiet corner. | Homes as built. New: the Snug with the last round still on the bar; the school room's unfinished wall painting; laundry left in the machines; the **glazier's caisson** on B6 (small point 15) and a patched pane on the B1-B3 lane, the reason that lane is a breach site; the school's coral garden outside (14). | L2-L3 loot; X4 Capsule Bay | 7 domes over 110 x 90 m |
| E | **The Ventworks** | Power and fresh water from the vents; the first big building. | Turbines, desal racks and the control room as built (the control room overlooks the turbine hall at 40 m: an overlook, not a nest). New: the **trunk cable** leaves its north-east corner; the **brine outfall** leaves its south wall (21). | L3 loot; the purge | 80 x 65 m |
| F | **The Wet Dock** | The harbour: the Mule's berth, the dive lockers, the workshop. | As built, with the cargo sorted the way a dock sorts it: an inbound row and an outbound row by the crane, a customs cage, the harbour office on the mezzanine with the **Pilot Cab** on the roof over the channel (nest N2). | X2 the Mule; L3 loot; the patch rig | 80 x 36 m |
| G | **The Dry Dock** | The yard that built the town, later the research sub's dock. Its freight receiver was the other half of the way out. | The Pelican and the pump room as built. The crates along the walls become work stations: a plate rack by the welding bay, gas bottles in a cage by the door, a bench under the lamp. New: queue rails and bags along the Hangar Link. Outside: the **Slip** and the **Laydown Yard** (1, 2). | X3 drained, X7 flooded (DEEP SEAL); L2-L3 loot | 80 x 32 m |
| H | **The Undercroft** | The ballast ring that keeps the Commons level. One pump was failing when the people left and nobody fixed it, so it floods and drains. | The ring's crates become what a service tunnel holds: valve stations, a hose reel at each stair, a tool trolley left at the bad pump, a tide mark at 2.5 m all the way round, a HOUND charging dock at each node (why the machines come up the stairs). Its four sea gates get **intake houses** outside (26). | L2 loot; the fast loop; UNDERTOW's lair | a 389 m lap |
| I | **The Kittiwake** | The old supply sub, on her side at the shelf edge since year 119. The Claimants' salvage camp is in her lee. | The hull as built, bow to the north. New: the **scar** from the edge and the **spill** of glass crates west of her (16); the Claimants' **salvage tent** (an inflated lift bag staked down: air), a cargo net half filled and tied to lift bags that never went up, cutting gear; the **bow cabin** still holds air; the **sail** (nest N3). | L2-L3 loot (the hold, the net); two air pockets | 58 m hull, 70 x 60 m site |
| J | **The Pens** | Six fish pens in the clean water under the reef, fed by a line from the Greenhouse's nursery. | The six pens. New: the **Net Loft Bell** (8), the **torn pen** and the tipped **feed silo** (9), the mooring grid's anchor blocks (they stop bullets; nets only hide). | L1-L2 loot; the way to the North Bell | 65 x 45 m |
| K | **The Kelp Rows** | The kelp farm: planted in rows along the Set, cut by a harvester, baled and sent to the Greenhouse as feed and to the Dry Dock for shipping. Overgrown since. | Kelp in rows 12 m apart (a row is a wall you can see through only close up; a lane between rows is a corridor). The **West Gate** (4), the **baling station** (3), the **bogged harvester** (5). Wild kelp north and south of the rows. | The quiet western flank; L1-L2 loot | 80 x 155 m of rows |
| L | **First Camp** | The survey crew's habitat, kept as a monument: the school came here on trips. | A steel cylinder 12 x 4 m on legs with a wet porch under it and **dry inside** (bunks, a chart table, the founders' plaque, a visitors' rope), a tool-shed dome, a core rack, survey stakes still in a grid. | L2 loot; air and a room to fight over halfway down the east flank | 30 x 25 m |
| M | **The Crawler Park** | Where the seabed crawlers parked and charged, between the two docks and beside the channel. KEEL still sends one out on the Pipe Road. | A charging canopy with the drivers' **crib** under it (air), two parked crawlers (one on blocks with its tracks off), a stack of track links, charge posts, a wash-down rack. | L1-L2 loot; the south side's hub; next to spawn S5 | 48 x 24 m |

## 4. Small points of interest

Numbers as on the plan. A cyan ring on the plan means it holds air.

| # | What | Its one-line story | Contents and cover | Size |
|---|---|---|---|---|
| 1 | **Laydown Yard and the Squatters' Ring** | Dome ribs and tube rings left over from the build; the Unlinked sealed one ring with tarps and an air bottle and live in it. | Rib stacks (curved cover up to 3 m), a ring on its side with a lamp, bedding, a stash (air; holds 2). | 44 x 50 m |
| 2 | **The Sphere on the Slip** | A spare crew sphere for the Pelican, still on the launch bogie halfway down the rails. | A yellow sphere 3 m across, hatch open underneath (air; holds 1), the bogie, the rails. | 6 x 40 m |
| 3 | **Baling station** | Where kelp was netted into bales and weighed. | Three stacks of bales in cargo nets, a winch frame, a scale, the tally bell (air). | 10 x 8 m |
| 4 | **West Gate** | The kelp crews clocked in here. The barrier arm is up. | The gate bell (air), a barrier, a tally board with eleven tags still hanging, a knife rack. | 8 x 6 m |
| 5 | **Bogged harvester** | It sank to its axles at the head of row 9 with the cutter bar wrapped in kelp, and nobody came. | A crawler 7 x 3 m, half a bale on the bed, a dry cab (air; holds 1), a stash under the seat. | 7 x 3 m |
| 6 | **Mower Dock** | The garage of the machine that keeps kelp off the Greenhouse's light. It still goes out. | A low hood with a charge rail (air), cut kelp in drifts, the mower itself (ambient, harmless). | 6 x 4 m |
| 7 | **Net Winch House and the tear** | The drift net kept kelp and jellies out of the intakes. Something big came through it from outside. | A winch drum under a bell (air), the net 8 m tall on floats, a hole 5 m wide with the net pushed inward. | 8 x 5 m |
| 8 | **Net Loft Bell** | The pen crews' shelter. | A way bell (air; holds 2), net rolls, floats, a mending bench, the feeder drone's perch. | 6 x 6 m |
| 9 | **Torn pen and feed silo** | One pen was opened from the inside and is empty; the feed silo beside it was knocked over. | The pen's net hanging open with tooth marks, a silo on its side, spilled feed and a cloud of fish that gives away anyone who walks through. | 20 x 12 m |
| 10 | **The Reef Light** (nest N1) and the **reef hoist** | The light that marked the reef's edge for the pen boats; the hoist beside it carried nets and feed up the reef face. | A lattice tower 9 m tall with a dry lamp room (air; holds 1) and an outside gallery; a cage on a rail up the 8 m face, a winch house, cut steps beside it. | 12 x 6 m |
| 11 | **The last passenger** | A Claimant frame made it into the North Bell and waited for a beam that never locked. | Its wreck inside the skirt, its pack open (ground loot). | at X5 |
| 12 | **Specimen Hoist** | The Archive's lift for reef samples, under the sea hatch. | A cage on a rail with a sample hood (air; holds 1), trays of sea grass. | 4 x 4 m |
| 13 | **Picnic Bell and the Reef Stair** | The end of the residents' Sunday walk. | A way bell with a bench (air; holds 2), a fish-spotter board, a toy sub, initials in the paint; steps cut in the reef with a hand line. | 6 x 6 m |
| 14 | **Trailhead Hood and the coral garden** | Where the walk began; the school grew coral on tables beside it. | A glass shelter (air; holds 2), a slate with the last names signed out, rows of coral tables 1 m high with name tags. | 16 x 10 m |
| 15 | **Glazier's caisson** | A work chamber clamped to B6 for a pane change that was never finished. | A dry steel box on the dome's side (air; holds 1), a pane in its sling, a sealant cart. | 4 x 3 m |
| 16 | **Torn edge rail, the scar and the spill** | Where the Kittiwake came over the lip: 22 m of rail gone, a furrow, her deck cargo thrown ahead of her. | Glass crates and cargo pods in a fan west of the hull (the drift pods of this corner), broken panes. | 80 x 20 m |
| 17 | **Cable House** | The trunk cable leaves the shelf here. A Claimant crew tried to cut it; SKATEs found them. | A joint housing with LISLE DEEP boards, concrete mattresses over the cable, a cutting rig mid-cut, a scorched frame wreck. | 8 x 6 m |
| 18 | **The pane sled** | In year 119 the town hauled the Kittiwake's glass to the Dry Dock by sled. One sled's tow cable snapped halfway and it was never fetched. | A steel sled with dome panes still racked on edge (tough glass: cover 2 m high), the snapped cable, the furrow behind it. | 6 x 3 m |
| 19 | **Pipe crawler and welding tent** | KEEL's crawler left the Pipe Road to patch a pane on the Pipe Gallery, threw a track and stopped. | The crawler, its ruts from the road, a welding tent against the glass (air; holds 1), a patch plate on the pane (why the gallery is a breach site), two pipe spools with the flanges taken. | 8 x 4 m |
| 20 | **Valve Yard** | Where the pipeline passes under the S spoke: the town's main valves and the bubble curtains' compressor. | A fenced manifold with handwheels, a pig launcher, a chained tool cage. | 16 x 12 m |
| 21 | **Brine outfall** | The Ventworks' waste brine, let go downstream. | A diffuser with risers in a fan of armour rock, a salt crust, warm shimmer, nothing growing. | 14 x 10 m |
| 22 | **Capsized tender and the Anchorage** | A work skiff sank at its mooring and landed upside down. The other moorings hold chains that rise to nothing. | The hull with air trapped under it (holds 2), a dry bag; mooring blocks with chains in a loose field. | 6 x 3 m; field 240 x 30 m |
| 23 | **Blow-off hood** | The west end of the channel curtain's air line. | A steel hood with a standing air pocket (holds 1), a valve pit. | 3 x 3 m |
| 24 | **Dredger and the Channel Bridge** | The dredger that kept the channel open, parked nose down on the west bank; the bridge carries the Round over the channel. | A crawler with a suction head and a dry cab (air; holds 1), its discharge pipe; a steel bridge 24 m long; spoil banks 2 m high along both sides of the channel. | 24 x 6 m |
| 25 | **South Gate** | The channel's mouth. | Two leading-light towers, a boom net on its drum, left open. | 30 x 8 m |
| 26 | **Intake houses** (four) | The Undercroft's sea gates each have a screen house. NW is choked with kelp; NE is clean; SW has a HOUND wreck in its rack; SE was jacked open by Claimants and the jack is still there. | A screen, a rake on rails, a lamp. | 7 x 7 m each |
| 27 | **Washer's Cradle** (nest N4) | The cradle that washed the Commons' glass, parked on the Crown Walk. | A cradle on the ring's rail, brushes, a hose reel. | 4 x 2 m |

**Inside the tubes** (replacing the crates every 20 m): one thing per tube, where it would be. N spoke: a cleaning
cart stopped mid-shift and a lifted floor panel with tools. E spoke: a stretcher and a dropped medical bag on the way
from the homes to the clinic. S spoke: a baggage cart train, half unloaded. W spoke: a trolley of seed trays, tipped.
Hangar Link: the receiver's queue, rails and bags. Pipe Gallery: the patch plate and a water barrier. Reef Gallery: two
benches facing the reef and a child's scooter. Each node keeps its planter island (it is a town's street corner).

**The spacing rule** (this map's own; RIMEWELL's 100-140 m is for dry ground at 7 m/s and a view of hundreds of
metres. Here a frame walks at 4.2 m/s, never sees past 75 m, and has 8 s of seal, so places sit about twice as close.)

- **On a track:** something with a story every 50-70 m (12-17 s at the wet sprint), and it is an air stop. Never
  closer than 40 m to the next, so each still reads as a place.
- **Off the tracks:** one small story about every 80-100 m, and always attached to a line that explains it: a pipe, a
  cable, the fence, the channel, the reef's foot, a scar. Nothing stands alone on open sand unless it fell there, and
  then it shows how (a furrow, a snapped cable, a thrown track).
- **Open zones stay open and are named:** the Anchorage (240 x 30 m, mooring blocks and low sand waves only), the
  Wreck Shelf, the Mown Strip.
- **Natural detail is scatter and follows the ground:** coral on the reef and round the bommies, sand waves across the
  Set on the two open flats, wild kelp at the west edge, growth at the foot of every wall. No rocks on the sand.

## 5. Connections

**Roads and paths**

| Track | What it is | State |
|---|---|---|
| **The Round** | The service loop the crawlers drove to reach every wet porch and footing: a compacted track with a guide line on stakes and a lamp every 20 m. | **South half used:** lit, SKATE-patrolled, from the Ventworks past the Anchorage, over the Channel Bridge, through the Crawler Park to the Laydown Yard. **West, north and east abandoned:** lamps dead, silted over, the guide line still there to follow by hand. |
| **The Footing Walk** | The inner loop round the Commons, joining the four intake houses and the Commons' wet porches. It passes under each spoke at an **underpass**. | Used. |
| **Pipe Road** | The pipeline from the Ventworks to the Dry Dock and its service track. Two **expansion loops** (U-bends) break it, and the Valve Yard sits where it passes under the S spoke. | Used: KEEL's crawler ran it until it broke down (19). |
| **The channel** | The Mule's road: a dredged trench 20 m wide at -8 m, spoil banks on both sides, marker posts, the South Gate. | Used every 6 minutes. |
| **Bell paths** | Guide lines to the North Bell (past the pens and up the reef hoist or its steps) and to the South Bell (from the tender across the Anchorage). | North dark, south lit. |
| **The Reef Trail** | The residents' walk from the Bubbles to the Picnic Bell; today the north-east stretch of the Round. | Abandoned. |
| **Kelp lanes** | The harvest lanes between the rows, and the gate track west to the outer rows. | Overgrown. |

**The perimeter.** A town on the seabed is fenced against drift, not people, but it still has an edge and gates.

- **West: the tide fence.** Lattice masts 8 m tall every 60 m with an amber lamp and a number board (W-01 to W-09),
  joined by a cable on the sand. The kelp farm lies outside it, as fields lie outside a village. The numbers are
  call-outs.
- **North-west: the drift net**, 190 m of net on floats from the fence to the reef, torn at 7.
- **North: the reef**, climbed by the reef hoist, the Specimen Hoist and the east Reef Stair.
- **East: the edge rail**, a chain rail on stanchions along the drop-off's lip, torn where the Kittiwake came over.
- **South: the buoy line**, anchor blocks and marker buoys (as `MAP.md` already has it).
- **Gates:** the West Gate (4), the Yard gate by spawn S4 (a boom left open), the South Gate (25), the reef's hoists and stair, and
  the two holes: the tear in the net and the gap in the rail. Every spawn enters the town through one of them.

**Utilities** (each from a source to a user)

- **The pipeline:** fresh water and heat from the Ventworks to both docks; a branch goes up under the S spoke to the
  Commons at the Valve Yard.
- **The trunk cable:** from the Ventworks' switch room across the north edge of the vent field, under concrete
  mattresses, over the drop-off at the Cable House. Its boards read LISLE DEEP.
- **The brine outfall:** from the Ventworks' south wall to a diffuser downstream.
- **The feed line:** a hose on saddles from the Greenhouse's nursery pool to the pens.
- **The intakes:** the four intake houses on the Undercroft's sea gates.
- **Air lines:** from the Valve Yard's compressor to the three bubble curtains. The curtains are silt screens: C1 and
  C2 keep the Dry Dock's drain water and the Ventworks' silt off the Wet Dock; C3 keeps the channel's silt off the
  Ventworks' south screens.
- **Scour berms:** rock bags 1.5 m high along the stilts of every tube, where the Set would dig the footings out. They
  stop a crouched view under the tubes and can be jumped (2.5 m under water). The gaps are the underpasses.
- **Lamps:** on the used tracks only.

**Air stops.** Every leg between air on a track is at most 70 m. Legs and their cost, printed by
`src/make_story_plan.py` (wet sprint 4.2 m/s; DIRECTION_LOG 60's 3 HP a second after the seal):

| Route | Legs between air (m) | Longest leg | Seal cost at 8 s | at 12 s | Walked straight, no stops |
|---|---|---|---|---|---|
| S1 to the Greenhouse | 42, 64, 46 | 64 m, 15 s | 37 HP | 10 HP | 152 m, 36 s, 85 HP |
| S2 to the Archive | 35, 58, 58 | 58 m, 14 s | 36 HP | 11 HP | 151 m, 36 s, 84 HP |
| S3 to the Bubbles | 41, 64 | 64 m, 15 s | 27 HP | 10 HP | 105 m, 25 s, 51 HP |
| S4 to the Dry Dock's sea door | 69, 66, 24 | 69 m, 17 s | 49 HP | 25 HP | 160 m, 38 s, 90 HP |
| S5 to the moon pool | 42, 60 | 60 m, 14 s | 25 HP | 7 HP | 102 m, 24 s, 49 HP |
| S6 to the Ventworks | 62 | 62 m, 15 s | 20 HP | 8 HP | 62 m, 15 s, 20 HP |
| West flank, Greenhouse to the Dry Dock | 54, 57, 58, 66, 66, 24 | 66 m, 16 s | 95 HP | 35 HP | 325 m, 77 s, 208 HP |
| East flank, Bubbles to the Ventworks | 61, 60, 67 | 67 m, 16 s | 62 HP | 26 HP | 187 m, 45 s, 110 HP |
| North side, Greenhouse to the Bubbles | 64, 64, 58, 58, 57, 48, 56 | 64 m, 15 s | 121 HP | 39 HP | 405 m, 96 s, 265 HP |
| South side, Ventworks to the Dry Dock | 66, 66, 57, 66, 59 | 66 m, 16 s | 104 HP | 44 HP | 313 m, 75 s, 200 HP |
| To the North Bell | 67, 52 | 67 m, 16 s | 37 HP | 13 HP | 119 m, 28 s, 61 HP |
| To the South Bell | 70 | 70 m, 17 s | 26 HP | 14 HP | 70 m, 17 s, 26 HP |

- **What the table shows about today's map.** With today's numbers and no air outside, a spawn's first walk costs
  20-90 HP of a body's 120, and a flank outside costs more than a frame has. The seal rule made the outside close to
  unusable; nobody had added up the walks.
- **With air stops** the tracks cost a third to a half as much, plus 4 s at each stop. Question 1 asks whether the
  seal should also go from 8 s to 12 s, which makes a track nearly free and leaves the straight line deadly.
- **A pocket is small:** one or two frames, open underneath, a tough-glass or steel shell. A frag under the skirt or an
  EMP (radius x 1.25 in water) clears it.

## 6. Sightlines and the water

**The layout blocks first.** At seabed eye height:

- The Commons' plinth (4 m) and the seven Bubbles' plinths cut the centre into quadrants.
- The buildings (10-22 m) wall off the south.
- The scour berms close the views under the tubes, so each quadrant between two spokes is its own room.
- The kelp rows are walls across and corridors along. The drift net hides (it does not stop bullets).
- The channel's spoil banks split the south flats. The rib stacks, the vent pillars and the reef's edge do the rest.

**Longest view per zone in GLASS (clear) water**

| Zone | Longest view | What ends it |
|---|---|---|
| Kelp Rows | 60 m along a lane, 18 m across | the rows |
| Mown Strip | 55 m | the dome's curve, the harvester, the net |
| Pens | 30 m | nets, anchor blocks |
| Reef plateau | 60 m | coral heads, the Light, the edge |
| Reef foot, north-east | 50 m | bommies, the Reef Gallery's berm |
| Bubbles' yard | 35 m | the plinths |
| Wreck Shelf | 60 m, open on purpose | the hull, the spill |
| Vent field | 30 m | pillars, shimmer |
| The Anchorage | 75 m, open on purpose | the fog; spoil bank to the west |
| Channel trench | 75 m along it | its own walls |
| Pipe Road | 60 m | the expansion loops, the Valve Yard |
| Laydown Yard | 30 m | rib stacks |
| Quadrants round the Commons | 45 m | berms, intake houses, the plinth |
| Dry: the park / a spoke / the drained Dry Dock / the quay / the desal gallery / the lab corridor | 100 (44-60 in practice) / 60 / 80 / 80 / 70 / 60 m | trees and the lift cage; node offsets; the Pelican; cargo; racks; benches |

No spot outside sees more than its own zone and the edge of the next. The widest outside view, the Crown Walk, covers
about 3 % of the map.

**Designed long lanes** (the only ones): the channel (75 m, wet), the Pipe Road's middle straight (60 m, wet), one
kelp lane at a time (60 m, wet), and inside the N spoke, the drained Dry Dock, the quay, the desal gallery and the
lab corridor. In water a bullet loses 1.5 % a metre and stops at 60 m, so a wet lane is a 40-60 m rifle lane, never a
sniper's.

**The water's phases** (the map's weather). Bright always: the art rule in `MAP.md` 14 stands. A phase is a colour and
a distance, never darkness.

| Phase | The world is gone at | A frame reads to | Look | When |
|---|---|---|---|---|
| **GLASS** | 75 m (bands at 20 and 45 m, as `MAP.md`) | 50 m | aqua, sunbeams, caustics | about half the raid; always the first 4 minutes, so players learn the landmarks |
| **BLOOM** | 40 m | 28 m | jade green from above, no sunbeams, lamps glow in halos | blocks of 3-5 minutes, about a third of the raid |
| **SILT STORM** | 18 m | 12 m | pale gold, streaming grains, kelp flat to the current | one for certain each raid between 8:00 and 20:00, sometimes a second; 100-150 s |

- **A storm is a front.** It comes down the Set from the north-west at about 4 m/s and takes about three minutes to
  cross the map, so the Greenhouse is in it while the Ventworks is still clear, and you see the wall coming. The tide
  fence's lamps flash amber and a horn sounds in the domes 30 s before it arrives.
- **The phases come from the raid seed and the tick**, like the movers, so every client agrees and nothing is sent.
- **Inside the domes the air is clear**, but the view out through the glass is only as long as the water lets it be.
  In GLASS the city reads the seabed (see, cannot shoot). In a storm the city is blind and the outside is the flank.
- **Light falloff by place, in every phase:** under the kelp 25 m; under the tubes and plinths 30 m (shade); in the
  channel trench 30 m; over the drop-off 35 m (deep blue); in the vents' shimmer 40 m. The lit tracks show a frame in
  silhouette from further than the fog would: a lamp is a reason to be seen.
- **Local silt:** the Mule stirs the channel for 60 s at each docking (12 m); the Dry Dock's drain throws a plume
  south for its 60 s; a frag raises a cloud.
- **Silt beds** (four, in the lee of big shapes) and **shell beds** (two): crossing a silt bed leaves a puff that
  hangs 8 s; a shell bed doubles footstep noise. They sit where a careful player would otherwise slip past a
  building unseen.
- **The current** leans kelp, bubbles, smoke and silt clouds south-east, so every player always has a compass.
  Question 3 asks whether it should also push frames during a storm.

**Clear water never opens the map:** the table above is GLASS. BLOOM and the storm only shorten it.

## 7. Sniper nests

Five. None looks into a spawn zone.

| | Nest | Its story | View | Way up | Counter |
|---|---|---|---|---|---|
| N1 | **The Reef Light** (200, 448) | The pen boats' light on the reef's edge. | South-east, a 70 degree cone, 58 m: the pens, the Net Loft Bell, the Archive's west porch. | The ladder inside the lattice, on the north face, in plain view from the plateau. | Come along the plateau from the west or north (the lamp house blinds that side) or through the pens' nets. The lamp room is the only air: the shooter stands on the gallery for 8 s, then must step in for 4 s. |
| N2 | **The Pilot Cab** (300, 66) | The harbour pilot's lookout on the Wet Dock's roof. | South, a 56 degree cone, 60 m: the channel, the bridge, the South Gate. | Dry by the hatch from the mezzanine; wet by the ladder on the west wall. | Walk in the trench (the lip hides you) or behind a spoil bank; arrive with the Mule's silt. The cab's glass stops bullets, so the shooter is out on the roof's edge with no air. |
| N3 | **The Kittiwake's sail** (538, 250) | The wreck's conning tower, now a ledge 5 m up. | West, a 70 degree cone, 58 m: the spill, the path from the Bubbles to First Camp. | Up the torn ribs from the hold. | The hull blinds it north and east; the route through the hold comes out behind it; the salvage tent's side is in its dead ground. The nearest air is the bow cabin, 25 m back. |
| N4 | **The Washer's Cradle** (331, 271) | The glass-washing cradle on the Crown Walk, 20 m up the Commons' dome. | North-east, a 90 degree cone, 60 m: the NE intake house, the E spoke's underpass. Down through the glass it sees the park and cannot shoot it. | The two rib stairs. | No air at all up there: 8 s, then the seal goes. Everyone in the park sees the silhouette on the glass. The south-west rib stair comes up behind it. |
| N5 | **The Warden's Box** (300, 285), dry | The security kiosk on the promenade's north side, z 12. | South, a 60 degree cone, 46 m: the Lift Island and its north bridge. | Any of the four promenade stairs. | The promenade is a ring: it is reached from both sides. Trees and the lift's cage break the line; the two ziplines pass under it. |

The Greenhouse gantry and the Ventworks' control room stay overlooks of one room each, with moving blockers (the
carousels) or a flank (the catwalks). They are not nests.

## 8. The big shapes today

| Shape | What it is and why that size | Verdict |
|---|---|---|
| Dome plinths, 4 m | A wet porch needs the floor above the sand so the pool can be entered from below; 4 m also clears a crawler. | Keep. |
| Tube stilts, 4 m | The same floor level; crawlers pass under at the underpasses (3.5 m clear). | Keep; add the scour berms. |
| The sub channel, 20 m wide at -8 m | The Mule's beam plus a margin each side, and deep enough to bring her under the dock. | Keep; add spoil banks, markers, the bridge. |
| The reef plateau (z 8) and its slope | Natural. | Keep. The ways up become machinery with a story, not ramps (DIRECTION_LOG 70): in the west the **reef hoist**, an open cage on a rail up the 8 m face beside the Reef Light, which carried net rolls and feed up from the pens (a mover on a slow loop; the cut steps beside it are the quiet way); in the middle the **Specimen Hoist** (12), which also lifts a frame to the plateau; in the east the Picnic Bell's steps stay steps, because that one was a footpath. |
| The moon pool's exit ramp, the wet porches' ramps | A porch is a ramp in real habitats too (you walk up out of the water). The moon pool's ramp is the Mule's loading ramp. | Keep. |
| The reef wall of rock stacks beyond the bounds | Scenery. In the north it reads as a reef. In the west it is a row of like-sized stacks. | North: keep. West: replace the row with wild kelp thickening to a wall and two or three uneven sea stacks. |
| Dunes, 0.9 m, on the 24 m grid | Nothing. | Go. Sand waves return as natural scatter across the Set, only on the Anchorage and the Wreck Shelf. |
| The four sea-gate passages and their mouths | The Undercroft's intakes. | Keep; each gets its intake house. |
| The Dry Dock's barrel roof, 20 m | Clears the Pelican's sail and the overhead crane. | Keep. |
| The Ventworks, 22 m | The turbine hall and the stacks. | Keep. |
| The Kittiwake, 58 m | A supply sub. | Keep; turn her story into ground marks (scar, spill, camp). |
| The four sheet-metal huts | Nothing: a tin hut under water has no use. | Go. First Camp, the Crawler Park and the way bells do their job with a reason. |
| The bommies (11) | Natural coral heads. | Keep. |

## 9. Gameplay

**Kept:** the city, every mover and clock (M1-M13), the breach and its three sites, the six spawn zones, extracts
X1-X6 and their rules, loot tiers by district, the machine groups, UNDERTOW, the 25-minute raid.

**Spawns.** The same six zones. Each now enters through a gate and has a first stop: S1 the tear in the net and the
Net Winch House; S2 the east Reef Stair and the Picnic Bell (it starts on the plateau and comes down); S3 the gap in the edge rail and the glazier's caisson or
the Kittiwake's bow; S4 the Yard gate and the Squatters' Ring; S5 the South Gate side, the Crawler Park or the
dredger; S6 the vent field and the Ventworks' porch.

**Extracts, in the story**

| Extract | In the story | Change |
|---|---|---|
| X1 Glass Lift | The lift to the buoy station's receiver; the queue is still set out. | None. N5 watches the island; the promenade's ring answers it. |
| X2 The Mule | KEEL's supply run. | None. N2 watches the channel, not the dock. |
| X3 Dry Dock (drained) | The freight receiver the town left by. | None. |
| **X7 Flooded Ring** (DEEP SEAL, `FRAME_UPGRADES.md` 7.1) | The same ring under 15 m of water. | Its approach is now a place: through the Yard gate, past the rib stacks, down the Slip's rails to the sea door, with the Sphere as the last air 24 m out. A frame without the upgrade sees the lit ring through the door and its row says NEEDS DEEP SEAL. |
| X4 Capsule Bay | The homes' lifeboats. | None. |
| X5 North Bell | A snorkel bell on the reef. | The bell path, the Reef Light over the last 60 m, the last passenger inside. |
| X6 South Bell | A snorkel bell off the Anchorage. | The approach is the map's one open zone, on purpose; C3 and the tender are the cover. |

**Loot.** Tiers and counts as `MAP.md` 10. The ten drift pods get reasons: four in the Kittiwake's spill, two at the
Anchorage's moorings, two feed pods at the pens, one at the baling station, one under the Channel Bridge. Small points
hold L1, with L2 at First Camp, the Crawler Park, the salvage camp's net and the Squatters' Ring.

**Routes and rotations**

1. **The dry star:** the hub and spokes. Fast, loud, everyone's.
2. **The Undercroft:** the fast loop when dry, the sea's way in when flooded.
3. **The Round:** outside with air. Slower than the tubes, faster and safer than open sand. Its lit south half is
   SKATE ground; its dark half is quiet. North to south outside is now two real flanks: west by the Mown Strip, the
   West Gate and the Yard; east by the Wreck Shelf and First Camp.
4. **Off the tracks:** unseen, and the seal pays for it. The kelp lanes, the trench and the lee of the buildings are
   where it is worth it.
5. **A storm reverses the map:** for two minutes the inside cannot see out, the lamps are no help, and a squad can
   cross open sand to any porch. Players who know the guide lines move; the rest wait.

**What changes for the code and data** (for whoever builds it; nothing here is done)

- A **dry pocket** as a placed thing (the bells already are water cells): about 20 small air volumes.
- The water's **phases** and the storm front as a function of seed and tick; fog distance per phase; the lit lamps.
- **Silt beds** and **shell beds** as tagged ground areas.
- SKATE's lanes re-fitted to the Round's south half, the Pipe Road, the kelp lanes and the Wreck Shelf.
- The route graph, the reachability test, the loot spots and the bots' paths re-walked on the new layout.
- First Camp is a new enterable building; the berms, the bridge, the spoil banks and the rib stacks are new collision.
- The outer fill (`lantern_reef.ron` `pieces`: the grid, the rocks, the huts, the tube crates) is removed.

## 10. The real place test

| # | Question | Today | With this plan |
|---|---|---|---|
| 1 | Can you say who put each thing there and why? | **Fails** outside: grid rocks, pods, pipe runs, huts. Passes inside. | Every piece is on a list above with its owner. |
| 2 | Does every road start and end at a door, a gate or a work place? | **Fails:** there are no roads but the Pipe Road. | The Round links every porch; each spur ends at a place. |
| 3 | Does every pipe and cable run from a source to a user? | **Fails:** loose pipe runs 10-16 m long on the grid. | Five named lines. |
| 4 | Is there an edge, with gates where roads cross it? | **Fails:** clips and a ring of boulders. | Fence, net, reef, rail, buoy line; five gates and two holes. |
| 5 | Does placement follow function (current, noise, clean water, safety)? | Passes for the buildings, by luck of the plan. Not for anything else. | Stated in section 2 and kept for every new piece. |
| 6 | No grid and no symmetry that the architecture does not explain? | **Fails:** a 24 m grid; crates every 20 m; kelp every 30 m. | Symmetry only in the city's plan and its park. |
| 7 | Is cover always some thing from the site's own inventory? | **Fails** outside. | Rib stacks, spoil banks, berms, moorings, vehicles, bales. |
| 8 | Does each small story read on sight, with the mark of how it came to be? | **Fails:** none. | 27, each with its mark (a furrow, a snapped cable, a thrown track). |
| 9 | Is open ground open on purpose, and named? | **Fails:** all of it is evenly half open. | Three named open zones; the rest is rooms. |
| 10 | Does no spot see most of the map in clear water? | Passes only because of the fog. | Passes by layout; the fog is on top. |
| 11 | Is every sniper spot a place with a cone, a way up and a counter? | **Fails:** the Crown Walk sees all round; no others are designed. | Five nests. |
| 12 | Does every big shape have a reason for its size? | **Fails** for the dunes, the huts and the west rock row. | Section 8. |
| 13 | Can you tell used from abandoned? | **Fails:** everything is equally clean. | Lit and swept against dark and silted. |
| 14 | Can you read what happened without text? | Partly, inside (an empty town). | The queues and bags, the yard, the camps. |
| 15 | Does each extract belong to how the place worked? | Passes. | Passes, with approaches that are places. |
| 16 | Under water: is there air within 70 m along every track? | **Fails:** no air outside but the two bells. | Section 5's table. |
| 17 | Is every big height change climbed by something the site would have (a hoist, a lift, a stair where people walked), not a ramp made for players? | Partly: lifts and stairs inside; bare slopes on the reef. | The reef hoist, the Specimen Hoist, the Reef Stair. |

**Why this checklist and these numbers fit this map.** Questions 1-15 are DIRECTION_LOG 66-68 put as tests. Question 16
exists only here: on a seabed the road network is air. The view distances are short (75 m at most) because water sets
them, so the layout's job is to cut 75 m down to rooms of 30-60 m, not to cut kilometres down to hundreds of metres.
Spacing is set by the wet sprint and the seal (a place every 12-17 s on a track), not by a fixed distance.

## 11. Remove and keep

**Remove**

- The outer field: 376 pieces on the 24 m grid (rock outcrops, coral heads, dropped pods, pipe runs, dunes).
- The 37 rocks and four cargo boxes on the sand.
- The four huts (Kelpwatch, Beacon, Shelf, Drift).
- The crates along the tubes and at seven angles round the Ballast Ring.
- Kelp stands every 30 m over the whole field.
- The row of rock stacks along the west edge.
- The Crown Walk as an all-round perch (the walk stays; the cradle is the one firing spot).

**Keep**

- The whole city and its interiors, every mover, the breach, the extracts, the spawn zones, the loot tiers.
- The reef, the bommies, the vent field's pillars, the kelp at the west edge, the Pipe Road, the bells, the Kittiwake.
- The Commons' park and its fittings; the docks' cargo, re-sorted into rows and work stations.
- The art direction: bright water, flat colour, ink.

## 12. Building it with MAP_KIT

**Placed pieces** (`dressing/<zone>.ron`, one file per zone so agents do not collide): every story object above.
**Scatter rules, natural detail only:** coral on the reef and round the bommies; sand waves on the two open flats,
turned across the Set; wild kelp west; barnacles and weed at wall feet; kelp rows by the ROW tool (they are planted,
so a row rule is honest).

**From the catalog as it is:** `pipe_run` (the pipeline, the feed line, the outfall), `boat_hull` (the tender),
`hull_plate_torn`, `hull_breach`, `cargo_pod`, `lashed_crates`, `tent` (the Squatters' tarps), `scrap_heap`,
`mast_lattice` (fence masts, leading lights, the Reef Light's tower), `lamp_post`, `sign_board` (LISLE DEEP, mast
numbers, clearance boards), `tank` (the feed silo, lying), `machine_housing` (intake houses, the Cable House),
`railing` (queue rails, the edge rail), `locker_bank`, `rack_bay`, `gallery`, `stair`, `bridge_deck` (the Channel
Bridge), `stilt_frame`, `road_ribbon` (the tracks, with ruts), `ground_patch` (silt and shell beds, the scar, salt
crust), `floor_marks`, `coral`, `kelp`, `sea_weed`, `barnacles`, `bubble_plume`, `boulder` (armour rock at the outfall
only), `dune` (sand waves), `crate_stack` (inside the docks only), `porthole`, `console_desk`.

**Pieces the kit does not plan** (each needs the user's approval; a setting is asked before a piece, as
`KIT_REQUESTS.md` says; not filed there yet, they wait for this plan's approval):

| # | Proposed id | Kind | What | Stand-in meanwhile | Other maps |
|---|---|---|---|---|---|
| 1 | `way_bell` | piece | An open-bottom air shelter on legs: tough-glass or steel hood, a bench, a lamp; settings `style` (bell, hood, shelter), `seats`. Carries a dry pocket. | `tank` | OPALINE's flooded decks |
| 2 | `seabed_crawler` | piece | A tracked seabed tractor; `kind` (flatbed, harvester, dredger), `bogged`, `track_off`, `load`, `dry_cab`. | `truck` | none known |
| 3 | `scour_berm` | piece (Path) | A line of rock bags or concrete mattresses; `kind`, `h`. Collides. | `snow_drift` | OPALINE, Harbour Front |
| 4 | `net_barrier` and `net_pen` | pieces (Path; round) | Net on floats with anchors; `h`, `torn_at`. Hides, does not stop bullets; the anchors do. | `fence_chain_link` | OPALINE |
| 5 | `guide_line` | setting on `flag_line` | A line on stakes with a lamp now and then: `line: true`, `lamp_every_m`, `lit`. | `flag_line` | RIMEWELL |
| 6 | `mooring_block` | piece | A concrete block with a ring and a chain rising to a float or to nothing; `chain_m`. | `boulder` | Harbour Front, OPALINE |
| 7 | `dome_rib` | piece | A curved dome rib or a tube ring section; `kind`, `stacked`, `lying`. Collides. | `hull_plate_torn` | none known |
| 8 | `habitat_can` | piece | First Camp: a steel cylinder on legs, enterable, with a porch hole in its floor; `length_m`, `portholes`. | `reef_house` | none known |
| 9 | `luggage_row` | piece | Bags and cases in a row or a heap; `count`, `spill`. | `lashed_crates` | OPALINE, CHARTER CROSS |
| 10 | `bale_net` | setting on `lashed_crates` | `load: bale` (kelp bales in a cargo net). | `lashed_crates` | none known |
| 11 | `lift_bag` | piece | A salvage lift bag on a tether; `inflated`, `staked` (as a tent). | `tent` | HULLFALL |
| 12 | `coral_table` | piece | A low frame with coral cuttings and tags. | `rack_bay` | none known |
| 13 | `pane_rack` | piece | Dome panes racked on edge on a sled or a trolley; `count`, `broken`. Tough glass: cover. | `rack_bay` | none known |
| 14 | `reef_hoist` | set piece (a mover) | An open cage on an inclined rail with a winch house at the top; `rise_m`, `loop_s`. | `stair` | RIMEWELL's freight lifts could share the cage |

## 13. Questions for the user

1. **Air on the seabed.** Add about 20 small dry pockets along the tracks (way bells, cabs, an upturned boat), so a
   track costs a little and open sand costs a lot? And the seal: keep 8 s, or raise it to 12 s?
   *Recommended: yes to the pockets, and 12 s. Today a spawn's first walk costs up to 90 HP of 120.*
2. **The water's phases.** GLASS, BLOOM and one certain SILT STORM a raid, drawn from the seed?
   *Recommended: yes.*
3. **The current in a storm.** Should it push frames (slower against it, faster with it), or only lean the kelp, the
   bubbles and the smoke? *Recommended: looks only, first; the push after a playtest.*
4. **Silt beds and shell beds** as tells? *Recommended: yes, six small patches.*
5. **Scour berms under the tubes**, with underpasses, so the seabed round the Commons is rooms and not one field?
   *Recommended: yes.*
6. **The Crown Walk.** Keep it as a nest with a timer (no air), with the cradle as its one firing spot?
   *Recommended: yes.*
7. **The Hush on show.** Queue rails and rows of bags at the lift and at the Dry Dock's receiver, before chapter 6
   explains them? *Recommended: yes; it is a question the player carries, not an answer.*
8. **LISLE DEEP on the trunk cable's boards?** The name is already on Hollow Sun's power. *Recommended: yes.*
9. **The Unlinked's squat.** Props only, or one or two Unlinked scavengers living there in some raids?
   *Recommended: props now; the scavengers when that frame is hooked up.*
10. **First Camp** as a new enterable L2 building on the east flank? *Recommended: yes.*
11. **Remove the grid fill, the huts and the tube crates** in favour of the 27 small points and natural scatter?
    *Recommended: yes.*
12. **Hoists on the reef.** A slow cage hoist beside the Reef Light as the west way up to the North Bell (loud and in
    view, the steps beside it quiet), and the Specimen Hoist carrying frames up by the Archive?
    *Recommended: yes to both; they are this map's version of RIMEWELL's freight lifts.*
13. **Frame wrecks.** There are no drop-pod husks. Two wrecked Claimant frames remain as story (one in the North Bell,
    one at the Cable House). Are frame wrecks fine, or should those go too? *Recommended: keep; they are bodies, not pods.*
14. **Five nests.** Enough, too many, or should the Reef Light move off the North Bell's approach?
    *Recommended: five, as placed; the Light makes the always-open bell a contest.*

**Answered 2026-12-09 (DIRECTION_LOG 72).** The kit requests wait for pictures.
