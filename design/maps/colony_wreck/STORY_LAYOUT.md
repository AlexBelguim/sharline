# HULLFALL: the story layout

**Status: a proposal for the user to approve.** Nothing here is built. It is HULLFALL's story pass (DIRECTION_LOG
66-70, `design/maps/STORY_PASS_BRIEF.md`). It keeps the document shape of the pilot,
`design/maps/ice_station/STORY_LAYOUT.md`, but its checklist, its spacing and its view distances (sections 2-4) are
HULLFALL's own (DIRECTION_LOG 70: the pilot's rules are a reference, not a standard), each with the reason it fits
a forest with a wreck in it. No drop-pod husks are used anywhere (DIRECTION_LOG 70).

The relay is called **the Listener** here (CANON.md, BUILD_NOTES.md); MAP.md still says "the Lantern".

![plan](story_plan.png)

![before and after](story_before_after.png)

| File | What it is |
|---|---|
| `STORY_LAYOUT.md` | This document. |
| `story_plan.svg`, `story_plan.png` | The top-down plan, to scale (2380 px wide, 1.5 px a metre): the forest's stands, roads in use and abandoned, the claim line and its gates, the deer fence, utilities, ropeways, spawns, extracts, main routes, the five nests with their view cones, the long lanes, the open zones, the 21 small places. |
| `story_before_after.png` | Today's in-game top view (`art/mocks/maps/hullfall/capture/top.png`, cropped to the map) beside the plan, at the same scale. |
| `src/make_story_plan.py` | The plan's data and drawing code. It reads the wreck from `layout.py` (unchanged), prints the spacing checks quoted below, renders the PNG with headless Chrome and builds the before/after sheet. |
| `MAP.md`, `plan.png`, `BUILD_NOTES.md` | The first design and what was built from it. The wreck, the movers, the switches, the boss, the extracts and the loot boxes all stand. Where this document differs on the surroundings, this document wins once approved. |

Regenerate: `cd "F:/git/val etf/design/maps/colony_wreck/src" && python make_story_plan.py`

**In short.** The wreck already has a story and stays exactly where it is built: the Tail, the Ember Field, the two
holds, the Furrow, the Bow, the scar, the gorge and the crater do not move. What fails the user's test is everything
round it: an even grid of pines, two rectangles of burnt wood, 326 generated cover pieces (a crate stack, a car or a
rock every 12 m along every road and a piece every 15-20 m round the crater), no perimeter, and a ridge that looks
down the whole scar. This pass turns the surroundings into **a worked forest that a ship fell into, and a salvage
claim that was laid over it**: the forest gets stands (old wood, planted rows, thickets, cut blocks, a wind-shaped
burn), the roads each get a job, the wreck gets a claim line with three gates, the cover comes from 37 places that
each have a reason, and every long view is either blocked by a named thing or kept as a named lane.

---

## 1. Research: what was studied, and what was taken

Principles only. No layout, building or prop here is taken from another game (CLAUDE.md).

### 1.1 Sources

The pilot's research on game maps (Tarkov, Arc Raiders, Hunt: Showdown, DayZ, landmark and spacing articles) is
reused as it stands: `design/maps/ice_station/STORY_LAYOUT.md` section 1. Searched again for this map:

Game maps and level design:

- Arc Raiders: maps are built from real places ("Spaceport was actually done in Tenerife"); the busiest places are
  kept and given more level design, not removed; threat and loot rise together; map conditions change a known map.
  <https://www.pcgamer.com/games/action/huh-arc-raiders-maps-are-heavily-based-on-real-world-locations-spaceport-is-tenerife>,
  <https://kotaku.com/arc-raiders-pvpve-extraction-maps-embark-studios-2000639945>,
  <https://arcraiders.com/en/news/new-map-conditions>,
  <https://www.gamesradar.com/games/third-person-shooter/arc-raiders-electromagnetic-storms>
- Escape from Tarkov's Woods (player guides): players steer by a few named landmarks (the lumber mill, a rock);
  the long-range spot is one named rock by the mill, and the extracts sit on the outskirts.
  <https://ggrecon.com/guides/escape-from-tarkov-woods-map>,
  <https://www.pcgamesn.com/escape-from-tarkov/woods-map-extracts-eft>,
  <https://guided.news/en/guides/escape-from-tarkov-guide-woods-map-spawns-exits-keys/>
- Hunt: Showdown: a compound is sketched, then checked for sightlines from the player's eye before anything is
  placed; forests were trimmed on purpose where scoped rifles should work, and "the best, highest vantage points are
  also the most exposed"; enemies on the roads push players off the fastest route.
  <https://scottsimpson.squarespace.com/huntshowdown>,
  <https://shacknews.com/article/141007/hunt-showdown-1896-mammons-gulch-dev-interview>,
  <https://www.dualshockers.com/hunt-showdown-level-design-dev-diary/>
- DayZ (guides): a crash site is found by its smoke from far off and holds the best loot.
  <https://xgamingserver.com/blog/dayz-helicopter-crash-sites-guide/>
- Landmarks, breadcrumbs and negative space: "The Importance of Nothing" (GDC), the POIs diversity rule, realism
  and legibility in open worlds.
  <https://gdcvault.com/play/1021225/The-Importance-of-Nothing-Using>,
  <https://medium.com/my-games-company/how-to-make-an-exciting-open-world-the-pois-diversity-rule-90de6d748eac>,
  <https://gamedeveloper.com/design/realism-and-legibility-in-open-world-level-design>

Real crash sites in forest, and how they are worked:

- The first swath through the trees is as wide as the aircraft; wreckage lies along one bearing from the first
  contact; investigators chart where the trail begins and ends. A forest crash can leave a fan-shaped field, searched
  in shoulder-to-shoulder lines.
  <https://libraryonline.erau.edu/online-full-text/ntsb/miscellaneous-reports/NTSB-MR-LAX98-FA106-OCR.pdf>,
  <https://www.aafs.org/sites/default/files/media/documents/AAFS-2003-H70.pdf>,
  <https://www.fs.usda.gov/t-d/pubs/htmlpubs/htm05672806/forms/html/exh_9_03.htm>
- A cordon round all scattered wreckage (the ATSB checklist says 50 m), one entry control point, a staging area,
  marked ways in and out, people kept upwind, a hot zone round the debris and a clean zone with the command post.
  <https://www.atsb.gov.au/sites/default/files/2025-08/aviation-accident-site-check-list.pdf>,
  <https://www.icao.int/sites/default/files/APAC/Meetings/2026/2026%20APAC-AIG%20Workshop/Presentations/PPT-03.pdf>,
  <https://gacc.nifc.gov/oscc/logistics/aviation/docs/IAMRGC_PMS503_2016.pdf>

Real worked forests:

- Harvest layout: a landing is a trade between skidding distance and haul-road cost; skid trails are temporary,
  fairly straight and fan into the landing; the truck sets the road's width and curves.
  <https://open.lib.umn.edu/woodlandstewardship/chapter/harvesting-timber/>,
  <https://www.fao.org/4/V6530E/V6530E0a.htm>,
  <https://extension.unh.edu/goodforestry/html/3-3.htm>
- Fire lookouts: a small cab (the standard was 14 x 14 ft) on a timber or steel tower, linked to the dispatch office
  by a single-wire telephone line strung through the forest that falling trees kept breaking.
  <https://en.wikipedia.org/wiki/Fire_lookout_tower>, <https://www.fs.usda.gov/database/acad/lt/>,
  <https://npshistory.com/publications/usfs/region/1/early-days/4/sec1.htm>
- Small sawmills: the log yard feeds the saw from one end, boards leave by a green chain to a drying yard of
  stickered stacks, sawdust piles up at the mill's end; the site is close to the timber and away from homes.
  <https://extension.okstate.edu/fact-sheets/basics-of-softwood-sawmilling.html>,
  <https://www.dnr.state.wi.us/sites/default/files/topic/ForestBusinesses/Sawmill.pdf>

**What the search did not find,** so the points below rest on general knowledge and are marked as such here:
developer statements on how Tarkov or Arc Raiders space small places or treat fog; how a plantation forest is laid
out in blocks, rows, rides and firebreaks, and how far one sees in each kind of stand (general forestry knowledge:
the numbers in section 4 are starting values for the build to measure); radial blowdown round an air burst (the
Tunguska pattern, from general knowledge); timber cribbing and a deadman anchor to hold a wreck (general rigging
practice); river mist lying in a gorge at dawn.

### 1.2 The principles taken

The pilot's nine stand (a place first; a ladder of risk; roads, fences and gates frame a site; cover is what the
place holds; small places between the big ones; landmarks to steer by; long views are designed; weather changes a
known map). For a crash in a forest, four more:

1. **Two sites, one on top of the other.** A crash site is always somebody else's place first. The forest was a
   working district with its own logic (roads, blocks, a mill, a lookout); the wreck cut across it without regard;
   the salvage crew then laid a third logic over both. A player should be able to tell the three layers apart.
2. **A crash has a direction.** Everything the fall did lies along one bearing or downwind of it: topped trees, the
   scar, thrown cargo, the burn. Debris anywhere else is the "how did this get here" the user dislikes.
3. **A forest limits views by its kind of stand, not by how many trees there are.** Old wood, planted rows, young
   thicket, a cut block and a burn each see a different distance. That is the forest's version of buildings.
4. **A salvage site is fenced by a line, entered by gates and worked from a camp upwind.** The cordon, the entry
   point and the staging yard are what make a debris field read as a place someone held.

---

## 2. The real place test (HULLFALL's own)

The pilot's checklist was the starting point. HULLFALL's differs because its site is not one built place: it is a
forest district, a crash across it and a salvage claim on top. So lines 2, 11 and 12 ask for the **layer** of every
object, line 4 is about trees (the thing this map has most of), and two lines are added that an ice station does
not need: 14 (a crash has a direction) and 15 (a height change is crossed by something built or natural, never a
ramp of earth made for players).

| # | The test | HULLFALL after this pass | Fails today |
|---|---|---|---|
| 1 | **Who and why** in one paragraph. | Section 5. | The wreck: no. The forest: yes, "a forest" with no owner. |
| 2 | **Every object has an owner and a job.** | Every place in sections 6 and 7 names its layer: the district's, the fall's, the claim's, or the squatters'. | 326 fill pieces have none. |
| 3 | **Nothing exists to be cover.** | The fill goes; cover is stands, wreckage, the claim's kit and the small places. | `hullfall.ron` `fill` was generated "so that no main-route point is more than 12.5 m from cover". |
| 4 | **No even spacing, no symmetry.** | Trees stand by stand; debris by the throw; small places on the systems they belong to. | The pines are one jittered 9 m grid over the whole map; cover every 12 m on roads; a piece every 15-20 m round the crater. |
| 5 | **Roads go from somewhere to somewhere.** | Section 8.1: the Haul Road (timber out), the Fire Road (lookout and firebreak), the claim's tracks and spurs. | The lookout, the mast and the dish have no road; "Forest Road" and "South Road" have no stated job. |
| 6 | **Buildings face what they serve.** | Cabins face the street, the mill's log deck faces the bridge, the camp's cabins face its yard and its gate faces the Fire Road. | Mostly fine; the camp reads as a grey block and four pillars. |
| 7 | **Safety distances.** | The camp is 150 m upwind-side of the Ember Field, outside the claim line; its fuel bowser and gensets on the yard's east edge, away from the cabins; the dish 300 m from the hamlet's homes. | Not considered. |
| 8 | **Utilities you can follow.** | Section 8.3: the pole line, the fire phone, the claim's cable, four ropeways. | Only the claim's cable (not built). |
| 9 | **The weather has shaped it.** | One wind, from the west: the smoke leans east (MAP.md 14.1), the burn spread east and stopped at the Fire Road, the camp is west of the fires. | The burnt wood is two rectangles either side of the scar. |
| 10 | **Big shapes have a cause.** | Section 10. | The berms are one height for 650 m; the burn's shape. |
| 11 | **The event left one consistent mark.** | The Shear, the scar, the thrown cargo to the south-east (the side the holds rolled to), the blowdown ring, the burn, the cut pole line. | The marks exist but do not agree (a drive fin 180 m off to the north-west with no trace between). |
| 12 | **Who came after left their own layer.** | The claim: yellow stakes, mesh panels, site cabins, ropeways. The squatters: tarps, dead fires. Neither looks like the district's timber and green paint. | The camp only. |
| 13 | **Then gameplay is checked inside it.** | Section 12. | |
| 14 | **The fall has one direction.** Everything it threw lies along its bearing, on the side the hulls rolled to, or downwind; or it has a trace back. | Section 3's throw rule; K1 is the one exception. | The fin; the fill's "torn hull debris" round the crater on all sides. |
| 15 | **Height is crossed by machinery, structures or natural ground.** | Section 10: bridges, the scaffold stair and the claim's hoist at the Anvil, the derrick, four ropeways, the lookout's stair, hull stairs and ladders. The only earth ramps are the three dozer cuts, a crawler wide. | Passes already; the hoist is new. |

**Kept although it fails or strains the test:**

| Mark | What | Why it strains | Why kept |
|---|---|---|---|
| K1 | **The drive fin**, 180 m north-west of the Furrow | Far outside the throw. | It is built, and it is the north-west woods' landmark. It gets three skip gouges in a line back to the Furrow, so the eye can follow how it got there (small place 7). Cheaper alternative: move it to 70 m north of the Furrow. |
| K2 | **The scar's width** (60-68 m for a 32 m hull) | A hull ploughs a trench its own width. | It is the map's main floor and every mover's route. Told as: the hull came in slewing, tail out. |
| K3 | **The Deer Stand as a nest** (N5) | A forester's deer-count hide happens to look at the crater. | The south approach needs one perch that is not the rim, and it is the weakest nest on the map (5 m up, 110 m). |

---

## 3. Small points of interest (HULLFALL's own rule)

What a small place is, is the pilot's: one story read at a glance in three to seven objects, inside 15 x 15 m,
belonging to one of the site's systems, with a small reason to stop and cover by accident. **The spacing is
HULLFALL's own, and tighter than RIMEWELL's 100-140 m,** for two reasons. In a forest you see a place from 60-90 m,
not from 300 m across ice, so a place 140 m away does not exist for a walker until he is half-way there; and the
map's centre is one dense wreck, so the surroundings must not feel like a wait. The measure is therefore taken
**along the ways people walk** (roads, tracks, spawn routes), not as the crow flies.

**Spacing, checked by `make_story_plan.py`:**

| Rule | HULLFALL's number, and why | Result |
|---|---|---|
| On a road, track or spawn route, a place comes into view about every 12-15 s at a sprint | never more than **170 m** from the nearest place (that is 85 m either side: one old-stand view length); half the way within 50 m | median 50 m to the nearest place, 90 % within 103 m, worst 170 m |
| Off the paths, the woods may be empty | at most **160 m** from every place inside the map; more only on the edge behind a spawn. Deep wood with nothing in it is what a forest is; it is where a team hides. | 160 m (the middle of Block 8's rows); 230 m on the south edge between S3 and S7 |
| Small places keep apart, so each reads alone | at least **60 m**: about the distance at which trunks hide one from the next | closest pair 67 m (the bogged log truck and the Hot Spot) |
| Open zones stay open | at most 1 small place per 2 ha, none in a long lane | West Cut (1.9 ha): 1; the Burn (3.2 ha): 1; Dish Block (1.2 ha): 0 |
| Count | about **45 places per km²**: forest hides places from each other, so it takes more than open ground | 37 on 0.8 km² (16 big, 21 small): 46 per km² |
| Kinds | no kind more than three times; **stranded vehicles at most five on the map** (the roads are empty: people left by beam, DIRECTION_LOG 19) | 21 small places, 17 kinds |
| No drop-pod husks | none as a place or at a spawn (DIRECTION_LOG 70) | none |

**HULLFALL's own rule on top: debris has a direction.** Anything the fall threw lies inside the throw: within 180 m
of the scar on its south-east side (where the holds rolled) or along its bearing, or it has a trace back to the scar
(K1). Anything further out belongs to the district, the claim or the squatters.

The 21 are in section 7.

---

## 4. Sightlines, weather and sniper nests (HULLFALL's own numbers)

**HULLFALL's rules,** set for a forest map with one long open trench through it:

1. **On the ground nobody sees further than 190 m** (the West Cut), and in most of the map 60-90 m. RIMEWELL allows
   290 m because open ice is its nature; here the trees are, and a 300 m ground view would mean the forest is not
   doing its job.
2. **A nest sees at most two big places, and at most one of them inside the claim line:** this map has one centre,
   and a nest that held two parts of the wreck would lock the scar.
3. **The scar floor is never seen from outside the scar.** It is the map's main road and already has movers, fire
   and turrets; whoever wants to shoot into it has to stand on its berm or on a hull.
4. **Every long view is a cut somebody made** (a ropeway's cut, a ride, a road, a felled block, the burn) or the
   gorge. Nothing is "just open".
5. **No nest sees an always-open extract,** and weather only shortens what the layout already limits (as the pilot).
6. **Few nests: five,** against RIMEWELL's nine, because every tall thing in a forest is a nest candidate and the
   crowns must stay a roof.

**The forest is the blocker.** Today every tree is the same pine on the same grid, so every spot in the woods sees the
same distance and the ridge sees over all of it. The district's forest becomes five kinds of stand. These numbers are
general forestry knowledge turned into starting values; the build measures them.

| Stand | What it is | You see | Where |
|---|---|---|---|
| **Old stand** | Mature trees 8-10 m apart, thick trunks, crowns above head height (DIRECTION_LOG 32), ferns | 60-90 m between trunks | the default: the ridge, the west bank, the south woods |
| **Rows** | The district's planting: trees 4 m apart in straight rows, lower branches dead | 130 m along a row, 25-35 m across the rows | Block 4 (north of the Furrow, rows along the scar), Block 8 (west bank, rows along the Haul Road), Block 11 (south-east) |
| **Thicket** | Planted about fifteen years ago and never thinned since the Hush: trees 3-5 m tall, crowns to the ground | 10-20 m. Bullets pass; you hear more than you see. | the Mill Thicket, the Rim Belt, Block 10, the Old Burn on the ridge's face |
| **Cut block** | Felled the season of the Hush: stumps, slash in rows, log decks at the trail | 130-190 m: open on purpose | the West Cut, Dish Block |
| **The Burn** | Snags and ash where the fuel fire ran east before the wind | 120-180 m, less under the smoke | from the Ember Field to the Fire Road |

Two more that are not stands: **the blowdown ring** round the crater (trunks lying away from it, section 9) and
**the Screen**, the strip of old stand the fire did not reach between the camp and the holds.

**How far you see, by weather.** Today HULLFALL has no weather and no lighting entry of its own (MAP.md asks for
fog from 200 m to 700 m). Recommended:

| Phase | You see | Share | What it is |
|---|---|---|---|
| CLEAR | **520 m** (fog from 180 m) | about 45 % of raids | Late morning. The longest nest view is 320 m and the longest ground lane 190 m, so nothing designed is lost; what goes is 500-700 m views down the scar from the ridge. |
| RIVER MIST | **70 m** within 120 m of the river and below z +5; **250 m** elsewhere | about 30 % of raids, thinning out by 10:00 | Mist lies in the gorge and spills over both rims, the Furrow and the Bow. The Bow's bridge (N4) sees nothing; the riverbed route and both bridges become safe to cross. The ridge stands above it. |
| RAIN | **150 m** everywhere | about 25 % of raids | Steady rain. Footsteps carry less. Ember pools burn 25 s of each 90 s (40 s in the dry) and steam when they die. |
| SMOKE-DOWN (in a raid, any phase) | **50 m** on the scar floor between the Tail and Hold Fore | once or twice a raid, 3 minutes, with a 30 s tell (the smoke columns lean over) | The wind turns and lays the Tail's and the Ember Field's smoke down along the scar. N1, N2 and N3 lose the scar. It is the window to cross the Ember Field. |

A raid has one of the three day phases; the smoke-down is an event inside it, a pure function of the tick like the
fires (MV4). All numbers go in `hullfall.ron`. This is a recommendation (question 5) and needs a weather hookup the
map does not have yet.

**Longest view per zone, clear weather, standing on the ground:**

| Zone | Longest view | What ends it |
|---|---|---|
| The Ember Field (scar floor) | 180 m | the Tail at one end, Hold Aft's broken end at the other; the pools' smoke |
| Between and inside the holds | 80 m on a catwalk, 14 m in the Spine Gap | the hulls lie across the scar |
| The Furrow | 126 m | Hold Fore's torn end, the keel spar, the Bow's stern |
| The crater | 70 m rim to rim; from the floor only the rim | it is a bowl |
| The blowdown ring | 95 m along a radius, about 30 m across the trunks at a crouch | the trunks, the rim, the standing wood at 95 m |
| **The West Cut** (open zone) | **190 m** | the rim's rocks to the east, a belt of old stand to the west that hides First Camp |
| **The Burn** (open zone) | 180 m; 125 m along the Fire Road | the Fire Road's unburnt far side, the Tail, the Screen |
| **The Haul Road** (lane) | 145 m west of the bridge; 157 m at most between two bends | bends, Block 8's rows, the Mill Thicket |
| **The Mill Ride** (lane) | 118 m inside the thicket | the Sawmill's drying stacks at one end, the Furrow's south berm at the other |
| Rows (Blocks 4, 8, 11) | 130 m along a row | the block's edge |
| Old stand | 60-90 m | trunks |
| Thickets | 10-20 m | themselves |
| Pinewatch | 90 m along the street | the cabins, the store, the blade house |
| Recovery Camp's yard | 60 m | the cabin stack, the sort yard's rows |
| The riverbed | 120 m | the gorge's bends, gravel bars, the Anvil |
| The ridge's crest | 60-80 m | old stand; the Old Burn's thicket on the face below it |

From the ridge the forest shows only its roof: the Tail's smoke, the derrick's top, the Bow's raised stern, the
Listener's light. Landmarks, never people. The scar floor is hidden from the ridge by its own north berm and by the
standing wood (the Screen, Block 4) between the ridge and the holds.

**The five nests.**

| Nest | Story | Height, cone, longest view | Sees | Way up | Counter |
|---|---|---|---|---|---|
| **N1 Fire Lookout cab** | The district's fire tower. The lookout bolted the storm shutters on three sides the night of the Hush; the claim crew opened one side, toward its own camp, and strung the watch line (Z1) down the cut. | z 40, 20 degrees to the south-east, 320 m | down the watch line's cut and the Recovery Track's cut: the camp's yard, the North Gate, Hold Aft's north rim | the open timber stair inside the legs (four flights, heard and seen); Z1 ridden uphill | blind to the west, north and east; the cab's floor is planks (wood penetration, DIRECTION_LOG 65) and its one open side is glass that breaks; the Lookout Track and the Crest Path both come up on blind sides; a smoke-down or mist ends its view of the hold |
| **N2 Ropeway Head** | The top of the claim's mast ropeway (Z4): a timber platform and a winch where salvage came up from Hold Aft on its way to the Ridge Mast. | z 22, 12 degrees to the south, 230 m | down the ropeway's cut: Hold Aft's top deck and Z4's landing | the Mast Spur; Z4 ridden uphill (21 s, seen from everywhere) | a slit, not a view; no roof and no walls, only the winch; the Old Burn's thicket comes to within 25 m on its west side; Hold Aft's catwalk shoots back from cover |
| **N3 Tail roof hatch** | The blown hatch on the engine section's roof. | z 28, 26 degrees down the scar, 210 m | the Ember Field as far as Hold Aft's broken end | the ladder shaft inside the Tail; Z3 ridden uphill | the pools' smoke crosses the line on a 90 s cycle; a fuel valve (V1, V2) hides half the field for 30 s; blind to both flanks and to the bells behind it; Hold Aft's top deck is level with it |
| **N4 Bow bridge** | The hauler's bridge windows, hanging over the gorge. The Castaway's long-gun lair (30 %). | z 14, 54 degrees to the south-west, 215 m at the start | across the gorge: the West Cut, the Haul Road west of the bridge, the spilled load | the keel walk or the crew deck | each settle tips the windows down: about 170 m after the first, 130 m after the second, 90 m after the third (only the gorge). Blind to the riverbed under its own nose and to the lip breach behind. River mist ends it. It does not see First Camp (E1): 298 m, behind a belt of old stand. |
| **N5 Deer Stand** | A forester's deer-count hide on the edge of the Mill Thicket, from before the fall. | z 5, 42 degrees to the north-east, 110 m | the south blowdown ring, the Cut Gate, the bogged bowser | one ladder | a plank box 5 m up: every gun goes through it; the thicket behind it hides whoever walks up; the crater's floor and rim are out of its sight |

Rule 2 holds: N1 sees the camp (outside the line) and Hold Aft's rim; N2 Hold Aft; N3 the Ember Field; N4 the West
Cut, no big place; N5 the Listener's ring, not its floor. None sees E1 or E5. The cones cover 2.2, 0.7, 1.3, 2.7 and 0.6 % of the map.

Lesser perches, not nests: Hold Fore's high edge over the crater (110 m, MAP.md 5.4), the Ranger Post's deck (z 4,
the footbridge trail, 90 m), the camp's cabin roofs (the camp turret's post).

---

## 5. The site's story

**Who built it and why there.** The valley is the **Silt River forest district**, a colony timber forest on Hesper,
planted and cut in numbered blocks from about colony year 60. It is here because the Silt River's gorge gave the
district a natural west boundary, the north ridge a place for a fire tower that sees the whole district, and the
flat ground between them forty years of pine. The district built **Pinewatch** (its hamlet: forestry families, a
store, a clinic, the district yard), the **Sawmill** by the river, the **Haul Road** from the west bank's blocks
over the **Logging Bridge** past the mill and out through the East Gate, the **Fire Road** along the ridge's foot,
the **Fire Lookout**, the **Ranger Post** on the west bank, and a freight dish in a cut block 300 m from the homes
(the **Freight Pad**: sawn timber went out by beam, like every remote settlement's freight). A deer fence runs round
the young blocks; it is the map's edge.

**What happened, in three layers.**

1. **The Hush (year 128).** The district emptied in one night, like the rest of the colony (lore bible 3.5). The
   feller stopped mid-row in the West Cut, a loaded truck stood at the bridge, the lookout bolted his shutters. Eleven
   winters followed: tracks washed out, the planted thickets were never thinned, the phone line sagged.
2. **The fall (year 138).** CAIRN sent the hauler **_Long Patience_** up to drag the Listener out of orbit and silence
   it; the relay woke on re-entry and the hauler came down across the district from the north-east (lore bible 3.7).
   It topped the pines over the Fire Road (**the Shear**), touched 60 m past the road, shed its Tail, burst its
   tanks (the **Ember Field**; the fire ran east before the west wind and stopped at the Fire Road, which did what a
   firebreak is for), split its holds and rolled them to the south-east, throwing cargo that way (**the Spill**) and
   the Listener 120 m (its field flattened the trees round the crater: **the blowdown ring**). The Bow ploughed on
   to the gorge's rim. An escape capsule fired on the way down, took three poles of the hamlet's power line with it
   and never opened (**the Lifeboat**).
3. **The claim (years 138-139).** A Claimant salvage crew, frames from another House's tug, set up on the west
   bank's log landing (**First Camp**, their first mast: E1; they came and went by beam, and left no pods), strung a ropeway over the gorge to the Furrow, then
   moved to a proper camp north of the holds (**Recovery Camp**), upwind of the fires. They took the district's
   trucks, staked a **claim line** round the wreck with three gates, dozed tracks to it, cut ropeways to carry
   salvage up to a second mast on the ridge (**the Ridge Mast**: E2), ran a cable from the Tail's cells to the crater
   to study the Listener, and chained the Bow's stern to a tractor in the woods to stop it sliding (**the deadman**;
   it is losing). They put the hauler's and the district's machines to work on one order: strip the claim, defend the
   claim. The machines turned on them (lore bible, year 138). The crew left by its own masts in a hurry.

**Who is there now.** The machines, still walking the claim line and working the debris. **The Castaway**, the
Listener's keeper, who thinks the wreck is its ship. **Unlinked** squatters, faded copies left by earlier free
runs, camped where the machines do not go: a tarp at the footbridge, the hamlet's store, the mill's drying shed, the
Ranger Post, the Lifeboat's parachute.

**Why players drop in.** The _Small Hours_ wants the hauler's cargo, the claim crew's half-sorted salvage, and the
Listener, which PELL reads as "one of ours". Frames land at the district's edges, outside the claim line, and work
inward: the edge places are the district's (L1-L2), the claim's camp and yards are L2-L3, the wreck is L3, and the
Listener's vault and the two strongrooms are L4. That is the ladder of risk, and it follows the three layers.

---

## 6. The big points of interest

Loot tiers are MAP.md's and do not change. Sizes are rough footprints. "Cover" lists only things that belong.

| Place | Story | Holds, and why go | Cover that belongs | Size |
|---|---|---|---|---|
| **The Tail** (L3) | The engine section; broke off first. The claim's Tail Gate is at its bells, where the Fire Road passes 60 m away. | Cell racks (FUEL CELLS for E2), SW1a the breaker, valves V1 and V2, the top of the cell ropeway (Z3), nest N3. | Engine casings, pipe runs, the bells; outside, a cutting station at the Tail Spur's end (a scaffold, gas cages, two racks of cut plate). | 75 x 44 m, three decks |
| **Ember Field** (L2) | The burst tanks' debris field. The claim crew gridded it to search it: yellow tape lanes every 25 m, numbered stakes, tagged wreckage laid in **tag rows** on the swept north side. | Five cargo pods (two in fire pools), ground loot spilled downhill of each pod. | Hull plates where they fell (lighter skin near the first touch, heavy frames further along), the crane jib, pods, the tag rows, the windrow of debris the crawler pushed off its lane. | 145 x 60 m |
| **Hold Aft** (L3) | The rear hold, rolled 8 degrees. The mast ropeway (Z4) lifts from its top deck. | Pods, crates, the Spine Gap's ramp. | Pods and racks in the bays, bay walls. Outside its north flank: the ropeway's loading stage and a row of slung pods waiting to go up. | 85 x 30 m |
| **Hold Fore** (L3, L4 strongroom) | The drift deck. The claim's cable junction (SW1b) is spliced on its south flank. | The cargo master's cage, the trolley, the junction. | Everything slid to the low side. Outside: the junction's cable drums and a relay cabinet. | 85 x 30 m |
| **The Furrow** (L2) | Where the bow tore free. The claim's derrick stands here, with timber cribbing under the Bow's stern and the deadman's cable overhead. | Pods, the crew's duffels, the first-camp ropeway (Z2). | The keel spar, the derrick's base, cribbing stacks, spoil heaps from the digging under the stern, pods. | 126 x 64 m |
| **The Bow** (L3, L4 bridge) | Nose-down over the gorge, still sliding. | Crew lockers, the captain's safe, E4, nest N4, a boss lair. | As built (everything slid downhill). | 90 x 32 m |
| **The Listener** (L4 vault, L3 crater) | The House relay in its glass crater, inside a bulge of the claim line. The crew's survey site is on the floor by the Crater Cut. | The vault's ark caches, E3, the boss's main lair. | The spindle and fins, three glass ridges, four relay racks, the survey tents at the Cut Gate; outside, the blowdown ring's trunks. | crater 70 m; ring to 95 m |
| **Recovery Camp** (L2, L3 office) | The claim's camp, 150 m north of the holds, outside the claim line and on the side the smoke does not blow. | Site office (secure box), crawler depot, the watch line's foot (Z1), a sleeping TRESTLE, the camp turret. | A mesh fence on blocks with one gate to the Fire Road; site cabins stacked two high round a yard, doors to the yard; gensets, the bowser and the gas cage on the east edge; toilets by the fence; **the sort yard** on the south side: stripped parts in tagged rows (plate racks, a row of pods, cable reels), light towers at its corners. | 90 x 70 m |
| **Fire Lookout** (L1-L2) | The district's fire tower on the crest, with the keeper's cabin, a woodshed and a fire-tool cache at its foot, at the end of the Lookout Track and the fire phone. | Nest N1, the top of Z1, the keeper's things. | The cabin, the woodshed, the tower's legs and stair. | clearing 40 m |
| **Ridge Mast** (L1) | The claim's second beam mast, on the ridge for open sky. It runs on fuel cells because no cable reaches it. | E2. A hand cart with an empty cell cradle stands halfway up the Mast Spur: it tells you what the mast needs. | The mast's base, two cell crates, the winch shed of the ropeway head 75 m west (N2). | clearing 40 m |
| **Pinewatch** (L2) | The district's hamlet: six cabins along one street, the store with its charging stop, the clinic, the water tower, the district yard (a truck shed, a fuel tank, the crew bus). A hull plate from the Tail stands through the north-east cabin (**the blade house**). | Town loot, the clinic's medical boxes; an Unlinked camp in the store. | Cabins with rooms, woodpiles on back walls, fences, the crew bus at its stop, two cars in the yard (not on the verge every 12 m). | 120 x 100 m |
| **Sawmill** (L2) | The district's mill, by the bridge the logs came over. | Crates, the Mill Ride's south end; an Unlinked camp in the drying shed. | In the order the wood moved: log decks on the bridge side, the mill shed with the saw bench and conveyor, the green chain, the drying yard's stickered stacks on the north side, the sawdust pile at the east end, the substation where the pole line ends. | 100 x 80 m |
| **The Lifeboat** (L3) | The escape capsule that never opened. Its orange drogue hangs in the crowns 40 m short of it (a landmark above the trees), the cut pole line lies across the Haul Road beside it. | Crew lockers, a medical box, **E6** (PRY JAW, FRAME_UPGRADES 7.5); an Unlinked camp under the canopy. | The capsule, the fallen poles, the canopy's lines, the squatters' fire ring. | 30 x 30 m |
| **Ranger Post** (L1-L2) | The west bank ranger's cabin, with the fire phone's last pole, a radio mast and a lookout deck over the footbridge trail. | Crates, a weapon case; an Unlinked camp. | The cabin, the deck's legs, a woodpile, a fuel store. | 40 x 30 m |
| **First Camp** (L1-L2; MAP.md's Logging Landing) | The district's log landing at the Haul Road's end, and the claim crew's first site: a cold camp under a tarp, a generator, their first mast. | E1 (always, east spawns). | Log decks along the landing's edge (as built), the crew hut, the cold camp, the felled-timber barrier at the map's edge. | 80 x 70 m |
| **Freight Pad** (L1; MAP.md's Supply Dish) | The district's beam dish in Dish Block, where sawn timber was loaded out: a concrete apron, a scale shed, three stacks of banded lumber never sent. | E5 (always, west spawns). | The dish's plinth, the scale shed, the lumber stacks. | 40 x 40 m in a 1.2 ha open block |

---

## 7. The 21 small points of interest

Numbers are the plan's. L1 unless marked. "Layer" is who left it: D the district (before the Hush), F the fall,
C the claim, U the Unlinked.

| # | Name | Layer | The one-line story | What stands there (and is cover) | Loot |
|---|---|---|---|---|---|
| 1 | **The Shear** | F | The hauler's belly took the tops off forty pines and two phone poles on its way in. | Topped trunks in a 30 m swath across the Fire Road, a torn antenna blade speared into the verge, the phone wire down. | ground |
| 2 | **Ropeway foot** | C | The cell ropeway (Z3) ends at the Fire Road, where a flatbed trailer was being loaded for the mast. | The anchor frame, a trailer on its legs, six cell crates, two strapped. | 1 crate |
| 3 | **Bogged log truck** | C | A district log truck carrying hull ribs to the Mast Spur sank its back axle in the Fire Road's soft verge. | The truck, tilted; ribs chained on its bunks; planks and a jack under the wheel. | cab, ground |
| 4 | **The Hot Spot** | F | A fuel tank thrown clear landed here and lit the wood: the Burn's start. | The split tank, a ring of glassy ground, the thickest snags. | ground |
| 5 | **Pod in the pines** | F, C | A cargo pod hangs in three snapped pines; the crew leaned a ladder at it and never got it down. | The pod at 4 m, the ladder, what fell out of it. | 1 pod |
| 6 | **Tarp camp** | U | Squatters watch the footbridge from under a tarp tied between two trunks. | A tarp lean-to, a dead fire, a stash under a log, a tripwire of cans. | stash |
| 7 | **The drive fin** | F | A fin sheared off as the bow slewed and skipped like a stone. | The fin, 10 m tall, and three skip gouges in a line back toward the Furrow (K1). | ground |
| 8 | **Bee yard** | D | The district beekeeper's glade: two rows of painted hives, one tipped over and clawed open. | Twelve hives on stands, a honey shed, a handcart, a sagging electric fence. | shed |
| 9 | **Ranger's truck** | D | The ranger's pickup, nose-down where eleven winters washed the West Bank Track out. | The truck, the washout's bank, a fallen sign. | cab |
| 10 | **The feller** | D | The district's harvester stopped mid-row in the West Cut, a trunk still in its head. | The machine, the half-felled row, a log deck at the skid trail. | cab |
| 11 | **Far anchor** | C | The west end of the first-camp ropeway (Z2): what the crew ferried over on day one and left. | The anchor frame, a cargo sled, a stack of crates under a net. | 1 crate |
| 12 | **Spilled load** | D | A loaded log truck was left at the bridge's west end; its stakes rotted and the load rolled. | The truck across half the road, logs down the bank. | cab |
| 13 | **Sunk pod** (L2) | F | A pod rolled off the rim into the river and lies half under on a gravel bar. | The pod, a drift of branches against it. The riverbed route's reward. | 1 pod |
| 14 | **Deer stand** | D | A forester's hide for the deer count, on the thicket's edge (nest N5). | A plank box on four legs, a ladder, a salt lick post. | ground |
| 15 | **Bogged bowser** | C | The camp's second fuel bowser sank on the Crater Cut on its way to the survey racks; its hose is still run out. | The bowser, the hose, two drums. | ground |
| 16 | **The Spill** (L2) | F | Three pods thrown from Hold Aft when it rolled, in a line through a lane of flattened trees. | The pods, 20-30 m apart, the knocked-down trunks pointing away from the hold. | 2 pods |
| 17 | **Survey van** | C | A district service van the crew took to lay a cable from the hamlet's substation toward the crater; the reel ran out here. | The van, an empty cable reel, the cable lying back toward Pinewatch. | van |
| 18 | **East gate** | D | The district's gate on the Haul Road: where the map's story starts for anyone who reads signs. | A gate booth, a boom, the deer fence both ways, the district's map board (the blocks, the roads, the tower). | booth |
| 19 | **Planters' trailer** | D | The last planting crew's caravan at Block 11's edge, trays of seedlings dead in their racks. | The caravan, seedling racks, a water tank. | ground |
| 20 | **The deadman** | C | A tractor chained to three big pines, its winch cable running 100 m to the Bow's stern to hold it. Each settle drags it a metre. | The tractor, the chains, the drag gouges; the cable overhead sings before a settle. | toolbox |
| 21 | **Gauging hut** | D | The district's river gauge on the west rim, its hand cable-car stuck mid-span over the gorge. | The hut, the cable's tower, the car hanging 12 m out (not a crossing). | ground |

Kinds: thrown wreckage (4, 5, 7, 13, 16 are five places of three kinds: tank, pod, fin), stranded vehicles (3, 9,
12, 15, 17), machines stopped at work (10, 20), camps (6, 19), works (2, 8, 11, 21), posts (14, 18), the Shear.

---

## 8. The connections

### 8.1 Roads

| Road | Whose, and what for | State | Length |
|---|---|---|---|
| **Haul Road** (MAP.md's South Road, and the Forest Road's east end) | The district's: First Camp's landing, the Logging Bridge, the Sawmill, Pinewatch, the East Gate. Two trucks wide, ditched. Timber out. | In use by the claim from the bridge east; overgrown west of it. | 1,081 m |
| **Fire Road** (the Forest Road's north part) | The district's: Pinewatch north and west along the ridge's foot to the Lookout Track. One lane with a cleared strip, a firebreak. | Widened and rutted by the claim as far as the camp. | 655 m |
| **Ranger's Trail** | The district's: the Fire Road's continuation to the footbridge, on foot or by quad. | Abandoned; young trees in it. | 309 m |
| **West Bank Track** | The ranger's: footbridge, Ranger Post, First Camp. | Abandoned; washed out at the ranger's truck. | 484 m |
| **Lookout Track** (new) | The district's: Fire Road to the tower. The tower's timber came up it. | Abandoned, walkable. | 147 m |
| **Dish Spur** (new) | The district's: Haul Road to the Freight Pad. | Abandoned. | 252 m |
| **Mill Ride** (new) | The district's: a straight grass ride through the Mill Thicket, a block boundary. | Mown by nobody; open as a lane. | 153 m |
| **Crest Path, Rim Path, skid trails** (new) | The district's: lookout to the far ridge, footbridge to the gauging hut, the West Cut to the landing. | Foot paths and ruts. | 274, 131, 141 m |
| **Recovery Track** | The claim's: camp to the scar through the North Gate. The crawler's way home. | In use (MV3). | 117 m |
| **Mast Spur** (new) | The claim's: Fire Road up to the Ridge Mast. | In use; cart ruts. | 92 m |
| **Tail Spur** (new) | The claim's: Fire Road to the Tail's bells through the Tail Gate. | Dozed. | 98 m |
| **Crater Cut** | The claim's: Haul Road to the crater's floor through the Cut Gate. | Soft; a bowser sank in it. | 116 m |
| **The scar floor** | The crawler's haul lane along the north side from the Tail to Hold Aft and along the south side past the holds (MV3), swept clear, with a windrow of pushed debris beside it. | In use. | 1,021 m loop |

Today's roads keep their lines (they are built); four short ones are added, and each road gets a surface that tells
its state: ruts and fresh gravel where the claim drove, grass and saplings where nobody has for eleven years.

### 8.2 The perimeter

- **The deer fence** (the district's): a 2 m post-and-wire fence on the south and east edges, the felled-timber
  barrier at First Camp, the ridge's far slope on the north. It is the map's boundary, as MAP.md has it, with two
  gates: the **East Gate** (small place 18) and a locked stock gate at the Dish Spur's end.
- **The claim line** (the claim's): lamp stakes every 12 m with a tag flag, 75 m either side of the scar's axis
  (about 45 m outside its berms), round the first touch, bulging out round the crater, ending at the gorge on both
  sides of the Bow. 1,860 m round. Along its inside runs **the patrol's path**, worn by the HOUND pairs: MAP.md's two
  "forest patrols" now walk this line instead of loops through the woods. It is the "road around stuff".
- **Three claim gates**, where a track crosses the line: mesh panels on blocks either side, a light tower, a sentry
  stand, a barrier. **North Gate** (the Recovery Track, 60 m from the camp; the camp's tripwire alarm is here),
  **Tail Gate** (the Tail Spur), **Cut Gate** (the Crater Cut, by the survey tents). The gates are where the worn
  path is easiest and where the machines look; anywhere else you step over a line of lamps (question 3).
- **Watch posts:** the Fire Lookout (N1, the claim's watch post over its own gate), the camp's cabin roofs (the camp
  turret), the Ranger Post's deck, the Deer Stand.

### 8.3 Utilities

| Line | From, to | You can follow it | The break |
|---|---|---|---|
| **Power** (pole line) | East Gate, Pinewatch, along the Haul Road, the Sawmill's substation | poles every 35 m on the road's north side | three poles down at the Lifeboat; the mill is dead |
| **Fire phone** (one wire on short poles and trees) | Pinewatch, along the Fire Road, the Lookout; on along the Ranger's Trail to the Ranger Post | a wire at 4 m beside the road | cut at the Shear |
| **The claim's cable** | the Tail's cells, down the scar's south side, the junction on Hold Fore, the crater's racks | SW1's line of lights (MAP.md 7) | none: it is what SW1 powers |
| **The survey van's cable** | Pinewatch's substation toward the crater | lying on the ground to small place 17 | the reel ran out 190 m short |
| **Ropeways** (the ziplines) | Z1 the watch line (lookout to camp), Z2 the first-camp ropeway (derrick to the west bank), Z3 the cell ropeway (Tail roof to the Fire Road), Z4 the mast ropeway (Hold Aft to the ridge) | each in its own felled cut 12-14 m wide, with an anchor frame at each end | none |
| **Water** | Pinewatch's tower, fed from a well house beside it | a pipe to each cabin's back wall | |
| **The deadman's cable** | small place 20 to the Bow's stern | overhead, 100 m | failing: it is the settle's tell |

All four ziplines now have a job, so none strains the real place test, and each one's cut is a declared lane.

### 8.4 What lies between the places, and why

Forest, by stand (section 4). The stands are the district's block pattern: straight edges along roads and rides,
each block one age. Nothing else stands between the places except the 21 small ones and natural ground detail.

---

## 9. Cover and open ground

**Open on purpose** (hatched blue on the plan): the West Cut, Dish Block; and by their nature the Burn, the Ember
Field, the crater's floor and the gorge. Crossing one is a decision. What a player has there:

| Help | Where | Numbers |
|---|---|---|
| **Slash rows** | the cut blocks, along the felling direction | 1.2 m high, 3 m wide, 20-40 m long, 18-25 m apart: crouch cover from the side, none along the row |
| **Stumps and log decks** | the cut blocks; decks only at a skid trail | stumps 0.5 m (nothing); decks 2.6 m (hard cover) |
| **Snags** | the Burn | thin trunks every 9 m, no crowns: a line breaks behind three or four |
| **Blowdown trunks** | the ring, 45-95 m from the crater's middle | about 45 trunks 0.8-1.0 m thick and 11-15 m long, each lying away from the crater with its root plate (2.5 m, hard cover) at the inner end. You are covered walking along a trunk from the sides, and seen from the rim looking down it. Placed pieces, not scatter. |
| **Wreckage and the tag rows** | the Ember Field, the Furrow | as section 6 |
| **Ditches** | both sides of the Haul Road | 0.8 m deep: a crouched frame is hidden from across the road |
| **The scar's berms** | 650 m each side | section 10 |
| **Movers** | the crawler, the trolley's pods, the fire smoke | as MAP.md 7 |
| **Weather** | mist, rain, the smoke-down | section 4 |

**Where cover is dense, and why:** the camp and its sort yard, the claim gates, the Sawmill's yard, Pinewatch, the
holds' flanks where the claim worked (the junction, the ropeway's loading stage, the cutting station). All are places
where someone kept or handled things.

**Roads are not cover.** A road has its ditches, its bends, the stand beside it and a small place every 100-170 m.
Between two of those it is open. That is the choice the user's maps should offer: the road (fast, seen along its
length) or the stand beside it (slower; how much slower depends on the stand).

---

## 10. The big shapes

| Shape today | What it is now | Why this size |
|---|---|---|
| **The scar** (650 m, 60-68 m wide, floor −4) | Kept (K2). | The hull's trench, widened by its slewing. |
| **The scar's berms** (+3 everywhere, a 12 m fall) | Kept as spoil thrown up by the hull, but no longer one height: nothing at the first touch, 2 m along the Ember Field, 3 m on the north side and 5 m on the south-east side at the holds (they rolled that way and shoved the earth out), 4 m at the Furrow. **Three dozer cuts** through them, 8 m wide, where the claim's tracks come in: at the North Gate, at the Tail, and at the junction opposite the crater. | A berm is as high as what pushed it. The cuts are a crawler wide (7 m) plus a walking lane. |
| **The Furrow** (floor −6) | Kept, with spoil heaps where the crew dug under the stern for the cribbing. | The bow dug in before it rode up the rim. |
| **The crater** (70 m, floor −6, glass) | Kept. The meadow round it becomes the blowdown ring. | The Listener's field, not its weight, made it. |
| **The burnt wood** (two rectangles, 45 m either side of the scar from s 95 to 260) | **The Burn**: 3.2 ha, a fan from the Ember Field east and north-east to the Fire Road, a 50 m strip on the south side. | As far as the fire ran before the wind; the firebreak stopped it. |
| **The gorge, the ridge, the Anvil** | Kept. | Natural. |
| **The camp's cabin block and light towers** | Kept in place; drawn as stacked site cabins round a yard, fenced. | Two cabins high: what a crane-less crew can stack. |
| **The hull plate in Pinewatch, the water tower, the lookout** | Kept. | |
| **The roadside banks of earth at the hulls' breaches** | Kept (BUILD_NOTES: they let you walk in). | Earth shoved up by each hull as it stopped. |
| **The aprons of flat meadow** (camp 48 m, Pinewatch 52 m, Sawmill 34 m clearings as circles) | Each becomes its place's real yard: a fenced rectangle, a street, a log yard. | A clearing is as big as what was worked in it. |

HULLFALL has no ramps to remove. Its outsized shapes are the scar and the crater, and both are the story.

**Height changes, and what crosses them** (DIRECTION_LOG 70: real machinery over ramps):

| Height change | Crossed today by | Story pass |
|---|---|---|
| **The gorge** (12 m deep, 34 m wide) | the footbridge, the Logging Bridge, steps under the bridge, the Anvil's scaffold stair, Z2 | All built things, kept. Added: **the Anvil hoist**, the claim's builder's hoist on the west cliff's scaffold: a caged platform (3 x 2 m, two frames) on a lattice mast, a call button at top and bottom, 12 m in 8 s, a loud ratchet and a lamp while it moves. It is how the crew got salvage up from the riverbed, and it gives the riverbed route a fast, noisy way up beside the slow, quiet stair. A scripted mover on a switch, like the spine ramp (SW3). Question 14. |
| **The gorge at the gauging hut** | nothing | The district's hand cable-car hangs stuck mid-span (small place 21). It could be a fifth crossing, winched by hand; not proposed, because the gorge being a wall for the west spawns is MAP.md's intent. Question 14. |
| **The ridge** (+24) and the lookout (+40) | walkable slopes, the tower's stair, Z1, Z4 | Kept. The mast ropeway (Z4) and the watch line (Z1) are the machinery; the Mast Spur and the Lookout Track are roads, not ramps. |
| **The scar's walls** (4-6 m, 35 degrees) | walkable anywhere | Kept: it is thrown earth. The three dozer cuts are 8 m wide because a crawler is 7. |
| **Hold decks, the Spine Gap, the Bow's stern** | stairs, ladders, the spine ramp (the hold's own cargo ramp), the keel spar, jets | Kept. At Hold Aft the mast ropeway's **loading stage** (a scaffold with a chain hoist) is a new way from the scar floor to the top deck's north rim: a stair, with the hoist as art. |
| **The derrick** (+24) | its ladder | Kept; it is the claim's crane and Z2's head. |

---

## 11. Gameplay

### 11.1 What stays

Everything on the wreck: the hulls and their insides, the Settle (MV1) and its clock, the trolley, the crawler and
its loop, the fires and valves, SW1-SW3, the Castaway with its lairs and patrol, the machine groups, the raid length
(25 minutes), 12 players (16 with S7 and S8), all eight spawn zones, extracts E1-E5 with their conditions, the loot
tiers and the four containers, the five named lanes of MAP.md 6.5.

### 11.2 What changes

1. **Cover.** The 326 fill pieces go. Cover on a route comes from the stand it passes through and from a place about
   every 100 m. The rule "no main-route point more than 12.5 m from cover" is replaced by section 3's spacing table.
2. **The forest plays in five ways,** not one. Rows make fights directional (long along, short across); thickets are
   walls you can walk through; cut blocks are the open ground.
3. **The ridge no longer owns the scar.** MAP.md's L1 (lookout onto Hold Fore, 336 m) and its open view of the scar
   become N1's 20 degree slit onto the camp, the North Gate and Hold Aft's north rim. MAP.md's own first risk ("the
   ridge may be too strong") is answered by the layout, not by a lever.
4. **The claim line** gives the wreck an edge: outside it, the district (quiet, L1-L2, squatters); inside it,
   machines and other teams. The HOUND patrols walk it, so their timing can be learned.
5. **The blowdown ring** makes the crater's approach radial: you choose a trunk to come in along.
6. **Weather** (section 4), if the user wants it.
7. **Unlinked camps:** the five AI starts keep four of their places and the fifth moves from Recovery Camp (which the
   machines hold) to the tarp camp at the footbridge.
8. **E6, the Lifeboat** (PRY JAW; FRAME_UPGRADES 7.5), is drawn in. Its drogue in the crowns makes it findable.

### 11.3 Spawns and their first minute

| Spawn | Lands in | First place (sprint) | Then |
|---|---|---|---|
| S1 North-West Woods | old stand | the gauging hut (25 s) or the Ranger Post (22 s); the bee yard further in | the footbridge, the tarp camp, the Ranger's Trail |
| S2 Gorge West | old stand | the ranger's truck (12 s) | south along the track; the West Cut is under N4 until the mist or the third settle |
| S3 South-West Pines | Block 8's rows | the spilled load (20 s) | the Logging Bridge, the Sawmill, the Mill Ride |
| S7 Far South-West (16) | old stand | First Camp (20 s) | the Haul Road |
| S4 North-East Woods | the ridge's foot | the Shear (18 s) | the Tail Gate, or the Fire Road west |
| S5 East Edge | beside Block 10's thicket | Pinewatch (25 s) | the survey van's cable leads toward the crater |
| S6 South-East Woods | Block 11's rows | the planters' trailer (25 s) or the Lifeboat (28 s) | the Crater Cut |
| S8 Ridge Top (16) | the crest, behind the Old Burn | the Ridge Mast or the pod in the pines (20 s) | the Mast Spur |

No spawn is inside the claim line, in a nest's cone, or closer than 150 m to E6. Spawn zones get no husks or other
dressing (DIRECTION_LOG 70; MAP.md 8.1's pod husks go): a drop zone is a gap in the stand, nothing more.

### 11.4 Extracts in the story

| Extract | Story | Condition (unchanged) |
|---|---|---|
| E1 First Camp | the claim crew's first mast, at the district's log landing | always; east spawns |
| E2 Ridge Mast | the claim's second mast, on the ridge for open sky; no cable reaches it | a FUEL CELL from the Tail; 45 s; open 4 min |
| E3 The Listener | the House relay, the pattern of every station | SW1; 60 s spin-up; 90 s; once |
| E4 Bow crew pad | the hauler's own crew-transfer pad | no backpack; dead after the third settle |
| E5 Freight Pad | the district's timber dish in Dish Block | always; west spawns |
| E6 Lifeboat | the capsule's distress receiver, behind a welded inner seal | PRY JAW; from 5:00; west spawns; one at a time |

### 11.5 Loot tiers

Unchanged by place. The loose ground spots now strewn along the roads move into the 21 small places: one low-tier
container or a couple of ground items each (L1), and pods at the two L2 ones (the sunk pod, the Spill). The total stays about 158 spots. No small place holds more than a big one.

### 11.6 Main routes and rotations

MAP.md's five lanes stand (the scar floor, the north berm, the south woods, the ridge, the riverbed). Three are
added:

6. **The claim line's patrol path:** the fastest way round the wreck without entering it, shared with the HOUNDs.
7. **The Mill Ride:** Sawmill to the Furrow's south berm in 22 s, down a 118 m gun barrel; or through the thicket
   beside it in about twice that, unseen.
8. **The Haul Road and the Fire Road as a ring:** Pinewatch, the Fire Road, the camp, the Ranger's Trail, the
   footbridge, the West Bank Track, First Camp, the Haul Road, the bridge, the mill, Pinewatch. About 2.9 km: the
   district's own circuit, and the way round for a team that never wants to see the scar.

Rotations: after the first settle the west teams come over the bridges, not the Anvil, and meet at the Mill Ride or
the Ranger's Trail; a woken Listener pulls everyone through the three gates and the junction cut, which is where
the ambushes are; E2's beacon pulls teams up the Mast Spur and the Crest Path, on the Old Burn's two sides.

---

## 12. Gameplay checked inside the real place

| Check | Result |
|---|---|
| Every extract reachable from every spawn | Unchanged: no crossing, bridge or hull moves. The thickets are passable. |
| No spawn in a nest's cone or an open zone | S2 was the risk: the West Cut is drawn south of it (y 166-290) and S2 lands in old stand at y 330-430. |
| No nest sees an always-open extract | N4 to E1 is 298 m, beyond its 215 m and behind a belt of old stand; nothing looks at Dish Block. |
| Open zones can be crossed | West Cut: slash rows 18-25 m apart, or round it through Block 8 (+15 s). The Burn: the Fire Road's unburnt side. The Ember Field: the crawler, the smoke, a smoke-down. |
| The Old Burn's thicket does not trap S8 | It is 60 m south of the zone; the Crest Path passes above it. |
| The claim gates are not the only ways in | The line is stakes. The berms are walkable anywhere (35 degrees, MAP.md 5.2); the dozer cuts are only the easy way. |
| The Mill Ride is not a free kill lane | It is 6 m wide inside a thicket: one step sideways ends the line. |
| Trees stay clear of ziplines (BUILD_NOTES: 4 m) | Each ropeway has a 12-14 m cut. |
| Performance (MAP.md 15: 6,000 trees) | Rows and thickets add trees: about 39,000 m² of thicket would be 6,000 saplings alone. The thicket must be one merged Area piece per block, not trees (kit request 1). |

Moved for gameplay, in ways a real site would have it: the West Cut is placed where the Bow's bridge looks (a cut
block has to be somewhere; this one gives N4 a view with a reason); the Screen is the strip the fire missed (it
hides the scar from the camp and the ridge); the Old Burn's thicket sits on the ridge's face (it keeps the crest
from seeing down).

---

## 13. What to remove, what to keep

**Remove:**

- All 326 pieces of `hullfall.ron` `fill`: `hf_fill_road_*` (157), `hf_fill_meadow_*` (77), `hf_fill_rim_*` (24),
  `hf_fill_scar_*` (18), `hf_fill_furrow_*` (17), and the Pinewatch, Sawmill, landing, camp and Listener ones (33).
  The last 33 and the scar's 35 come back as the placed pieces of sections 6 and 7, each with its reason; the road
  and meadow ones do not come back.
- The forest's one grid (`places::trees`: a 9 m jittered grid, 22 % thinned, one trunk size).
- The burnt rectangles (`burnt = s 95..260 and |t| < scar width + 45`).
- The round meadow clearings as the places' ground.
- The test "no main-route point is more than 12.5 m from cover".
- The drop-pod husks left at the spawn zones (MAP.md 8.1), if built (DIRECTION_LOG 70).

**Keep:**

- The wreck and everything built in the scar's frame, the terrain's big forms, both bridges, the gravel route, the
  Anvil and its scaffold, the derrick, the lookout, the mast, the Listener and its art, the camp's office and
  cabins, Pinewatch's cabins with their rooms, the Sawmill's shed and decks, the Ranger Post, the landing's hut and
  log decks, the Lifeboat, the dish, the pod in the pines, the drive fin, the far ring of pine hills.
- All raid data: spawns, extracts, the boss, the machines (the two patrols re-routed onto the claim line), the AI
  starts (one moved).
- The loot file's spots inside places; the loose roadside spots move into the small places.

---

## 14. How to build it with MAP_KIT

The wreck, the terrain and the movers stay code (MAP_KIT 2.7: `hullfall.hull_section`, `hullfall.scar_debris`,
`hullfall.listener`). Everything in this document is data on the kit.

**Terrain (numbers in the map's code today; terrain tools are MAP_KIT phase 7):** the berms' heights by `s` and
side, three dozer cuts, the Furrow's spoil heaps, road ditches on the Haul Road, the washout on the West Bank Track,
the fin's three skip gouges, the deadman's drag gouges. These are edits to `terrain.rs`'s tables by the map's code
agent, and they move walk tests.

**The forest (sim and art):** trees collide, so the stands change `places::trees` (sim) as well as the art. Each
stand becomes an area in the map's dressing with a tree rule: `scatter` for the old stand (spacing 9 m, `mask` for
clumps and glades, `avoid: Routes, Tags(["ropeway_cut"])`), a rows pattern for Blocks 4, 8 and 11 (kit request 2),
`tree_snag` for the Burn, and the thicket Area piece. Trees are natural detail, so scatter is right for them; the
block boundaries are drawn areas, not noise.

**Explicit placed pieces (`placements.ron`, one file per zone), about 420:**

| Zone file | Pieces (kit ids; * = requested below) |
|---|---|
| `claim.ron` | `flag_line` (`stake_lamp`*) along the claim line (Path, with three gate gaps), `fence_chain_link` (`on_blocks`*) at each gate, `light_tower`, `jersey_barrier`, `gate_booth`, `road_ribbon` for the patrol path |
| `camp.ron` | `fence_chain_link`, `site_cabin` (stacked), `genset`, `fuel_bowser`, `gas_cage`, `toilet`, `light_tower`, `scissor_lift`, `cable_reel`; the sort yard as `grid` rules with `missing`: `hull_plate_torn` in `rack_bay`, `cargo_pod`, `cable_reel` |
| `scar.ron` | `flag_line` (tape lanes, numbered stakes), `hull_plate_torn`, `cargo_pod`, `scrap_heap` (the windrow, along the crawler's lane as an `along_path` rule), `log_pile` (`cribbing`*), `gallery` + `stair` (cutting stations, loading stage), `gas_cage`, `cable_reel`, `cable_sag` |
| `ring.ron` | `log_fallen` (`root_plate`*) x about 45, each placed and PINned, `yaw` away from the crater; `tent`, `rack_bay` at the Cut Gate |
| `roads.ron` | `road_ribbon` (Paths: in use with `ruts`, abandoned with grass), `pole_line` + `power_line` (three poles `fallen`), `pole_line` (single wire: the fire phone), `sign_board` (block numbers at each block's corner, the district's map board), `bridge_deck` |
| `district.ron` | `fence_post_rail` (`wire`*, the deer fence), `gate_booth`, `boom_barrier`, `cabin_plank`, `shed`, `woodpile`, `tank`, `car`, `truck`, `saw_bench`, `conveyor`, `log_pile`, `dune` (sawdust, by paint), `crate_stack` (banded lumber), `dish`, `transformer` |
| `ropeways.ron` | `ropeway_tower`* at each zipline end, `cargo_sledge`, `crate_stack` |
| `small.ron` | one `cluster` rule per small place, every piece PINned: `truck` (`kind: log`*), `harvester`*, `service_van`, `fuel_bowser`, `tent` (`tarp_lean`*), `fire_small`, `cargo_pod`, `tank`, `hull_plate_torn`, `gallery` + `stair` (the deer stand, the gauging hut's tower), `chute_canopy`*, `tree_forest_pine` (`topped_at_m`*) |
| `cuts.ron` | `log_pile` (`slash`*) in rows as a `grid` rule along the felling direction, `log_pile` decks at the skid trails |

**Scatter rules, for natural ground detail only** (none is cover): `stump` in the cut blocks and along the ropeway
cuts, `fern` and `stones` in the old stand, `bush` on block edges and in the abandoned tracks, ash `ground_patch`es
in the Burn, `glass_shards` round the crater. `cover_within_m` is not used.

**Tests to change** (in the build): the 12.5 m cover test becomes "no road or route sample is more than 170 m from a
place"; add "no nest's cone holds more than two big places, or more than one inside the claim line", "no nest sees E1 or E5", "thrown
wreckage lies inside the throw or has a trace", "every small place keeps the spacing table", "no tree within 6 m of
a ropeway's line", and a view budget ("from each nest's eye, rays to a 10 m grid of the walkable ground: at most 4 %
visible in clear weather").

### Kit pieces the kit does not plan yet (for `design/maps/KIT_REQUESTS.md`; the user approves each)

Not added to KIT_REQUESTS.md by this design task; listed for the build agent to file. Settings are asked before
pieces.

| # | Proposed id | Kind | What | Fallback meanwhile |
|---|---|---|---|---|
| 1 | `thicket` | piece (Area) | A block of young conifers as one merged mesh per chunk: crowns to the ground, 3-5 m tall, a ragged top and edge; blocks sight, not bullets; a thin trunk collision every 3 m or none (`h`, `density`, `edge_m`). | `bush` scatter at 2.5 m (heavy) |
| 2 | `pattern: Rows` | setting on the `scatter` tool | Candidates on straight rows (`row_m`, `along_m`, `bearing_deg`, `missing`) inside any area, not only `grid`'s rectangle. | `grid` over the block's bounding box with an `avoid` |
| 3 | `topped_at_m` | setting on `tree_forest_*` | The trunk snapped at a height, a splintered end, no crown; the top lying beside it. | `tree_snag` |
| 4 | `root_plate`, `branches` | settings on `log_fallen` | A fallen whole tree: a root plate (hard cover) at one end, branch stubs along it. | plain `log_fallen` + `boulder` |
| 5 | `kind: slash`, `kind: cribbing` | settings on `log_pile` | A long low row of branches; a stack of squared timbers in crossed layers. | `log_pile`, `pallets` |
| 6 | `stake_lamp` | setting on `flag_line` | A yellow stake with a small lamp head and a numbered tag, with or without tape between (`tape`, `lamp`, `numbers_from`). No counters of any kind: the numbers are stake ids. | plain `flag_line` |
| 7 | `on_blocks` | setting on `fence_chain_link` | Temporary mesh panels standing in concrete feet (the camp, the gates). | plain `fence_chain_link` |
| 8 | `wire`, `h` | settings on `fence_post_rail` | A 2 m deer fence: tall posts, wire mesh, a ladder stile now and then. | `fence_post_rail` |
| 9 | `kind: log`, `load` | settings on `truck` | A log truck with bunks and stakes; `load`: logs, hull ribs, none, spilled. | `truck` (flat) + `log_pile` |
| 10 | `harvester` | piece | A forestry felling machine on tracks with a boom and a felling head (`trunk_in_head`). | `truck` (flat) |
| 11 | `kind: tarp_lean` | setting on `tent` | A tarp tied between trunks or poles as a lean-to. | `tent` |
| 12 | `chute_canopy` | piece | An orange drogue canopy draped over tree crowns, its lines hanging. No collision. | none |
| 13 | `ropeway_tower` | piece | A timber or steel A-frame anchor with a winch drum and a cargo sling, for each zipline's ends (`h`, `winch`). SKYFOOT and RIMEWELL have lines that could use it. | `mast_lattice` + `cable_reel` |
| 14 | `hive_row` | piece | A row of box hives on a stand (`count`, `tipped`). Small; only the bee yard uses it. | `crate_stack` |
| 15 | `hoist_mast` | piece | A builder's hoist: a lattice mast tied to a scaffold with a caged platform (the Anvil hoist's art; the moving platform is code, like the trolley). | `mast_lattice` + `gallery` |

A map-wide **wind** value in the header (RIMEWELL asks for the same) would aim the smoke, the Burn's snag lean and
the ash patches from one number.

---

## 15. Open questions for the user

Each with a recommendation.

1. **Approve the story layout as drawn?** *Recommended: yes, then build it zone by zone on the kit: the claim line
   and the camp first, then the forest's stands, then the roads and the small places.*
2. **The forest in stands** (old, rows, thicket, cut, burn), which changes tree collision in the sim and the walk
   tests round the wreck. *Recommended: yes; it is the fix for "evenly scattered" and for the views.*
3. **The claim line: marks only, or an alarm?** As drawn it is lamp stakes and a patrol path; crossing it away from
   a gate does nothing. An option: stepping over it within sight of a lamp calls the nearest HOUND pair.
   *Recommended: marks only for now; the alarm as one data switch after a playtest.*
4. **Thickets hide and do not stop bullets.** DIRECTION_LOG 64 forbids fake cover. *Recommended: allow them; they
   read as foliage, like a bush or smoke, not as a wall, and no solid-looking piece is inside one.*
5. **Weather:** clear 520 m, river mist, rain, and the smoke-down event. *Recommended: 520 m and the smoke-down now
   (two data values and one scripted event beside the fires); mist and rain when a weather hookup exists.*
6. **Who ran the recovery.** MAP.md says "a salvage contractor"; the lore bible says a Claimant salvage crew that put
   colony machines to work. This document follows the bible. *Recommended: the Claimants; it gives the camp, the
   masts and the ropeways one owner.*
7. **The Fire Lookout's bolted shutters** (N1 sees 20 degrees, not the whole scar). *Recommended: yes. Otherwise the
   tower is the map.*
8. **Unlinked squatters as the AI players' starts,** with the Recovery Camp start moved to a tarp camp at the
   footbridge. *Recommended: yes.*
9. **Rename for the story:** Forest Road to Fire Road, South Road to Haul Road, Logging Landing to First Camp,
   Supply Dish to Freight Pad. Callouts change. *Recommended: Fire Road and Haul Road yes; keep "Logging Landing" and
   "Supply Dish" as the callouts if you prefer the names you know, with the story as written.*
10. **The drive fin** (K1): keep it 180 m out with skip gouges, or move it to 70 m north of the Furrow?
    *Recommended: keep it; the gouges are a story and the north-west woods need a landmark.*
11. **The berms' heights and the three dozer cuts** change built terrain. *Recommended: yes, with the claim gates.*
12. **The deadman** as the settle's tell (its cable sings 20 s before each settle, with the groan MAP.md already
    has). *Recommended: yes; it is art and sound only.*
13. **The kit requests** above (6 pieces, 9 settings). *Recommended: approve 1 (`thicket`),
    2 (rows), 4 (fallen trees) and 6 (stakes) first; the map cannot be built without them. The rest have fallbacks.*
14. **Machinery for height** (DIRECTION_LOG 70): add the Anvil hoist (a new switch-driven lift, 12 m, beside the
    scaffold stair)? And should the gauging hut's cable-car work as a hand-winched crossing? *Recommended: the hoist
    yes, after the switches (SW1-SW3) are built, since it is the same kind of code; the cable-car no, keep it stuck,
    so the gorge stays a wall with four crossings.*

**Answered 2026-12-09 (DIRECTION_LOG 72).** The kit requests wait for pictures.

## 16. As built (2026-12-09)

The layout above is built in `game/crates/maps/hullfall/` and `game/assets/maps/hullfall/`, in commits 9a4592a1
(removals, terrain, the claim line, the camp, the stands, roads, utilities, the district, ropeways, cuts, the scar,
the ring and the 21 small places), 9d6dbc25 (gameplay and story tests) and f3bb7fa1 (the wreck's art within its
budgets). The dressing's zone files (`dressing/*.ron`) and `story.ron` are written by
`game/assets/maps/hullfall/gen_dressing.py`: change the tables there and run it, do not edit the zone files by hand.
The sim reads `story.ron` for the stands, the roads, the nests, the claim line and the thrown wreckage.

Tests hold the rules of sections 3, 4, 7 and 9 (`sim/src/story_tests.rs`): a place at least every 170 m along every
road and route; the small places' spacing; each nest's cone holds at most two big places, at most one inside the
claim line, and never E1 or E5; thrown wreckage lies in the throw or has its trace (a gouge, topped pines, the Burn);
no tree within 6 m of a ropeway; each nest sees at most 4 % of the walkable ground within 520 m (trunks, terrain,
built pieces, crowns and thickets stop sight); the dressing is clean and every small place is built. Test counts:
`vetf_map_hullfall` 34, `vetf_map_hullfall_art` 6, `vetf_maps` 10. `kit_check hullfall`: 0 errors, 0 warnings.

**Where the build differs from the sections above, and why:**

| What | In the layout | As built | Why |
|---|---|---|---|
| Bogged log truck (7, 3) | (760, 690) | (808, 694), east of the Burn's lane | At (760, 690) it stood by the Burn's lane and too close to the Hot Spot for section 3's spacing table. |
| Tarp camp (7, 6) | (285, 598) | (285, 592) | A 6 m shift made while placing its dressing. The AI players' tarp-camp start is here. |
| The Hot Spot (7, 4) | a thrown tank | the split tank, with the Burn as its trace | The Burn's edge was moved so the tank lies where the fire started. |
| An Ember plate | none | one hull plate on the scar floor near the Ember Field's Tail end | The Ember Field had no thrown plating; it reads as the first touch. |
| N5 Deer Stand (4) | a plank box at z 5 | the kit watchtower at (572, 222), the eye in its cab 6 m over the ground, shuttered on its north, south and west sides | The open box saw 4.3 % of the map; shuttered, it keeps to its 42 degrees toward the ring. |
| N1 Fire Lookout (4) | three sides bolted | the cab shuttered on all four sides, with one slit toward the camp | So it sees its 20 degrees and not the whole scar (question 7). |
| The claim line (8.2) | the plan's table drew its bulge on the near side of the crater | the bulge goes round the crater's far side | Section 8.2's text and the Cut Gate want the crater and the survey site inside. |
| Route 5 (11.6) | its plan start | starts at (818, 8) | So it passes a place within 170 m of its start. |
| Machine patrols (11.2) | walk the claim line | the patrol path split in two halves at its west end; the machines of each zone walk their own half | Each has a beat it can finish in a raid. |
| The deadman's cable (7, 20) | sings 20 s before each settle, with a groan | drawn from the tractor's winch to the Bow's stern, following the Bow through each settle; it shivers across its line in the 20 s warning | Art only: maps have no audio yet, so the cable is silent and there is no settle groan. |
| Weather (4) | four phases | the clear phase only: fog from 180 m to 520 m (`lighting.ron`) | The game has no weather hookup. |
| The smoke-down (4) | 50 m on the scar floor, once or twice a raid | its schedule and view are data (`hullfall.ron` `weather`) and a pure function of the raid (`sim/src/weather.rs`: `schedule`, `smoke_at`, `view_m`) | Neither drawn nor applied until the game has a weather hookup. |
| Loot (11.5) | each small place's loot column | as section 7's column: a crate, a bag in the cab, booth or shed, pods at the Pod in the pines, the Sunk pod and the Spill (two), the toolbox at the deadman, ground loot elsewhere. 175 spots in all (about 158 before). The old strays at the pod and the fin are gone. | |

**Not built:**
- The Anvil hoist (question 14): it waits for the switches SW1-SW3, which are not in the code.
- River mist and rain (question 5): they need the weather hookup.
- The approved kit pieces lifeboat `hang` and the raised `hoist_mast` are not placed anywhere.

**Unchanged:** the extracts, the boss and the Bow's settles.
